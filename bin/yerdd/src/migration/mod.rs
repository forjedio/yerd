//! Importing per-site settings from Herd, Valet, Lerd, Flock and `EnvKit`: the
//! preview, candidate and plan replies, and the bulk import job.
//!
//! Translation is pure (`yerd_config::import`); this module gathers the inputs
//! through [`yerd_platform::ImportFs`], snapshots Yerd's own sites, and applies
//! the result with the same handlers the `.yerd.toml` apply job uses. It writes
//! only Yerd's config and the project folders' `.yerd.toml`, never the other
//! tool's files.

mod gather;
mod notes;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio::sync::watch;
use yerd_config::import::bulk::{
    plan_bulk, BulkPlan, BulkProxy, BulkSite, ExistingSite, ExistingYerd, SiteAction,
};
use yerd_config::import::{self, has_settings, Ctx, Tool};
use yerd_config::PROJECT_FILE_NAME;
use yerd_core::{Language, SiteKind, SiteRouter};
use yerd_i18n::tr;
use yerd_ipc::{
    ErrorCode, JobState, MigrationCandidate, MigrationParkedDir, MigrationPlan, MigrationPlanProxy,
    MigrationPlanSite, MigrationSiteAction, MigrationTool, MigrationTranslation, Request, Response,
};
use yerd_php::Downloader;

use crate::ipc_server::{handle_mutation, proxy_mutation};
use crate::project_file::{
    apply_in_job, blocking, find_site_for_dir, folder_slug, labelled, link, prepare_named,
    processes_digest, processes_for, resolve_dir, Outcome, FAILED_PREFIX, WARNING_PREFIX,
};
use crate::state::DaemonState;

/// The pure tool for a wire tool.
pub(crate) fn to_pure(tool: MigrationTool) -> Tool {
    match tool {
        MigrationTool::Herd => Tool::Herd,
        MigrationTool::Valet => Tool::Valet,
        MigrationTool::Lerd => Tool::Lerd,
        MigrationTool::Flock => Tool::Flock,
        MigrationTool::Envkit => Tool::Envkit,
    }
}

/// The wire tool for a pure tool.
pub(crate) fn to_wire(tool: Tool) -> MigrationTool {
    match tool {
        Tool::Herd => MigrationTool::Herd,
        Tool::Valet => MigrationTool::Valet,
        Tool::Lerd => MigrationTool::Lerd,
        Tool::Flock => MigrationTool::Flock,
        Tool::Envkit => MigrationTool::Envkit,
    }
}

fn tool_label(tool: Tool) -> &'static str {
    match tool {
        Tool::Herd => "Herd",
        Tool::Valet => "Valet",
        Tool::Lerd => "Lerd",
        Tool::Flock => "Flock",
        Tool::Envkit => "EnvKit",
    }
}

fn domains_of(router: &SiteRouter, name: &str) -> Vec<String> {
    router
        .effective_domains(name)
        .map(|domains| domains.iter().map(|d| d.as_str().to_owned()).collect())
        .unwrap_or_default()
}

/// A Yerd site or proxy as read from the router: whether it is linked, its
/// name, its folder (`None` for a proxy) and its domain sub-parts.
type RawSite = (bool, String, Option<PathBuf>, Vec<String>);

/// Yerd's live TLD and its sites, proxies and parked roots, with canonical
/// folders. Linked sites come before parked twins at the same folder.
async fn existing(state: &DaemonState) -> Result<(String, ExistingYerd), Response> {
    let (tld, mut raw): (String, Vec<RawSite>) = {
        let router = state.router.read().await;
        let tld = router.config().tld().to_owned();
        let sites = router.iter().map(|s| {
            (
                s.kind() == SiteKind::Linked,
                s.name().to_owned(),
                Some(s.document_root().to_path_buf()),
                domains_of(&router, s.name()),
            )
        });
        let proxies = router.proxy_iter().map(|p| {
            (
                true,
                p.name().to_owned(),
                None,
                domains_of(&router, p.name()),
            )
        });
        (tld, sites.chain(proxies).collect())
    };
    raw.sort_by_key(|(linked, ..)| !*linked);
    let parked: Vec<String> = state
        .config
        .lock()
        .await
        .parked
        .paths
        .iter()
        .cloned()
        .collect();
    let fs = state.import_fs.clone();
    let existing = blocking(move || {
        let canonical = |p: PathBuf| fs.canonicalize(&p).unwrap_or(p);
        ExistingYerd {
            parked_roots: parked
                .into_iter()
                .map(|p| canonical(PathBuf::from(p)))
                .collect(),
            sites: raw
                .into_iter()
                .map(|(_, name, dir, domains)| ExistingSite {
                    name,
                    dir: dir.map(canonical),
                    domains,
                })
                .collect(),
        }
    })
    .await?;
    Ok((tld, existing))
}

/// Reply to `MigrationPreview`: the tools that know the folder and, when one
/// is chosen, the `.yerd.toml` its settings translate to.
pub(crate) async fn preview(
    path: &Path,
    tool: Option<MigrationTool>,
    state: &DaemonState,
) -> Response {
    let lang = state.lang();
    let dir = match resolve_dir(path, lang).await {
        Ok(dir) => dir,
        Err(resp) => return resp,
    };
    let site = find_site_for_dir(state, &dir).await;
    let (tld, existing) = match existing(state).await {
        Ok(found) => found,
        Err(resp) => return resp,
    };
    let derived = site
        .as_ref()
        .map(|s| s.name().to_owned())
        .or_else(|| folder_slug(&dir))
        .unwrap_or_default();
    let fs = state.import_fs.clone();
    let work_dir = dir.clone();
    let worked = blocking(move || {
        let dir = work_dir;
        let inputs = gather::folder_inputs(fs.as_ref(), &dir, lang);
        let registries = gather::registries(fs.as_ref(), lang);
        let claims = |label: &str| existing.claim(label, &dir);
        let ctx = Ctx {
            yerd_tld: &tld,
            derived_name: &derived,
            claims: &claims,
        };
        let detected = import::detect(&dir, &inputs, &registries, &ctx);
        let chosen = match (tool, detected.as_slice()) {
            (Some(named), _) => Some(to_pure(named)),
            (None, [only]) => Some(*only),
            (None, _) => None,
        };
        let translation = chosen.filter(|_| !inputs.has_project_file).and_then(|t| {
            import::translate(t, &dir, &inputs, &registries, &ctx).map(|mut found| {
                if detected.contains(&t) {
                    if let Some(extra) = registries.unreadable.get(&t) {
                        found.unmapped.extend(extra.iter().cloned());
                    }
                }
                (t, found)
            })
        });
        (inputs.has_project_file, detected, translation)
    })
    .await;
    let (has_project_file, detected, translation) = match worked {
        Ok(worked) => worked,
        Err(resp) => return resp,
    };
    let file = dir.join(PROJECT_FILE_NAME);
    let site_name = site.as_ref().map(|s| s.name().to_owned());
    let detected_wire = detected.iter().map(|t| to_wire(*t)).collect();
    let Some((chosen, translation)) = translation else {
        return Response::MigrationPreview {
            file,
            project_file_exists: has_project_file,
            site: site_name,
            detected: detected_wire,
            tool: None,
            translation: Box::default(),
        };
    };
    let unmapped = translation.unmapped;
    let processes = processes_for(state, site.as_ref(), &translation.file).await;
    Response::MigrationPreview {
        file,
        project_file_exists: false,
        site: site_name,
        detected: detected_wire,
        tool: Some(to_wire(chosen)),
        translation: Box::new(MigrationTranslation {
            contents: (has_settings(&translation.file) || translation.file.name.is_some())
                .then(|| translation.file.to_toml()),
            unmapped: notes::notes(lang, &unmapped),
            project_processes: processes,
        }),
    }
}

/// Reply to `MigrationCandidates`: the sites without a `.yerd.toml` whose
/// settings another tool can import, and the tools a bulk import is offered
/// for.
pub(crate) async fn candidates(root: Option<&Path>, state: &DaemonState) -> Response {
    let lang = state.lang();
    let root = match root {
        Some(root) => match resolve_dir(root, lang).await {
            Ok(root) => Some(root),
            Err(resp) => return resp,
        },
        None => None,
    };
    let (tld, existing) = match existing(state).await {
        Ok(found) => found,
        Err(resp) => return resp,
    };
    let fs = state.import_fs.clone();
    let found = blocking(move || {
        let registries = gather::registries(fs.as_ref(), lang);
        let mut seen: Vec<PathBuf> = Vec::new();
        let mut out = Vec::new();
        for site in &existing.sites {
            let Some(dir) = &site.dir else {
                continue;
            };
            if seen.contains(dir) || root.as_ref().is_some_and(|r| !dir.starts_with(r)) {
                continue;
            }
            seen.push(dir.clone());
            let inputs = gather::folder_inputs(fs.as_ref(), dir, lang);
            if inputs.has_project_file {
                continue;
            }
            let claims = |label: &str| existing.claim(label, dir);
            let ctx = Ctx {
                yerd_tld: &tld,
                derived_name: &site.name,
                claims: &claims,
            };
            let tools = import::detect(dir, &inputs, &registries, &ctx);
            if !tools.is_empty() {
                out.push(MigrationCandidate {
                    site: site.name.clone(),
                    path: dir.clone(),
                    tools: tools.into_iter().map(to_wire).collect(),
                });
            }
        }
        let bulk = Tool::ALL
            .into_iter()
            .filter(|t| t.has_registry() && registries.found(*t))
            .map(to_wire)
            .collect();
        (out, bulk)
    })
    .await;
    match found {
        Ok((candidates, bulk_available)) => Response::MigrationCandidates {
            candidates,
            bulk_available,
        },
        Err(resp) => resp,
    }
}

fn no_registry(lang: Language, tool: Tool) -> Response {
    Response::Error {
        code: ErrorCode::InvalidSetting,
        message: tr!(lang, "daemon-migrate-no-registry", tool = tool_label(tool)),
    }
}

/// The bulk plan for `tool` against Yerd's current state, and whether the
/// tool's registry was found.
async fn bulk_plan(tool: Tool, state: &DaemonState) -> Result<(BulkPlan, bool), Response> {
    let lang = state.lang();
    if !tool.has_registry() {
        return Err(no_registry(lang, tool));
    }
    let (tld, existing) = existing(state).await?;
    let fs = state.import_fs.clone();
    blocking(move || {
        let registries = gather::registries(fs.as_ref(), lang);
        let inputs = |dir: &Path| gather::folder_inputs(fs.as_ref(), dir, lang);
        let plan = plan_bulk(tool, &registries, &inputs, &existing, &tld);
        (plan, registries.found(tool))
    })
    .await
}

fn wire_site(lang: Language, site: &BulkSite) -> MigrationPlanSite {
    let action = match site.action {
        SiteAction::Link => MigrationSiteAction::Link,
        SiteAction::AlreadySite { .. } => MigrationSiteAction::AlreadySite,
        SiteAction::Skip => MigrationSiteAction::Skip,
    };
    let file = site
        .translation
        .as_ref()
        .map(|t| &t.file)
        .filter(|f| has_settings(f));
    MigrationPlanSite {
        name: site.name.clone(),
        path: site.dir.clone(),
        action,
        conflict: site
            .conflict
            .as_ref()
            .map(|c| notes::conflict_text(lang, c)),
        project_file_exists: site.project_file_exists,
        contents: file.map(yerd_config::ProjectFile::to_toml),
        unmapped: site
            .translation
            .as_ref()
            .map(|t| notes::notes(lang, &t.unmapped))
            .unwrap_or_default(),
        processes: file
            .map(|f| {
                f.processes
                    .iter()
                    .map(crate::site_processes::spec_of)
                    .collect()
            })
            .unwrap_or_default(),
        processes_digest: file.and_then(processes_digest),
    }
}

fn wire_proxy(lang: Language, proxy: &BulkProxy) -> MigrationPlanProxy {
    MigrationPlanProxy {
        name: proxy.name.clone(),
        url: proxy.url.clone(),
        secure: proxy.secure,
        conflict: proxy
            .conflict
            .as_ref()
            .map(|c| notes::conflict_text(lang, c)),
        unmapped: notes::notes(lang, &proxy.unmapped),
    }
}

fn wire_plan(lang: Language, tool: Tool, plan: &BulkPlan, source_found: bool) -> MigrationPlan {
    MigrationPlan {
        tool: to_wire(tool),
        source_found,
        parked: plan
            .parked
            .iter()
            .map(|p| MigrationParkedDir {
                path: p.path.clone(),
                already_parked: p.already_parked,
            })
            .collect(),
        sites: plan.sites.iter().map(|s| wire_site(lang, s)).collect(),
        proxies: plan.proxies.iter().map(|p| wire_proxy(lang, p)).collect(),
        unmapped: notes::notes(lang, &plan.unmapped),
    }
}

/// Reply to `MigrationPlan`: a dry run of the bulk import.
pub(crate) async fn plan(tool: MigrationTool, state: &DaemonState) -> Response {
    let tool = to_pure(tool);
    match bulk_plan(tool, state).await {
        Ok((plan, found)) => Response::MigrationPlan {
            plan: Box::new(wire_plan(state.lang(), tool, &plan, found)),
        },
        Err(resp) => resp,
    }
}

/// Reply to `ApplyMigration`: start the bulk import job. The job recomputes
/// the plan; the client only confirms process digests per folder.
pub(crate) async fn start_apply(
    tool: MigrationTool,
    trust: BTreeMap<PathBuf, String>,
    state: Arc<DaemonState>,
) -> Response {
    let tool = to_pure(tool);
    if !tool.has_registry() {
        return no_registry(state.lang(), tool);
    }
    let dl: Arc<dyn Downloader> = Arc::new(crate::network::downloader(&state).await);
    let (job_id, cancel_rx) = state.jobs.create().await;
    let id = job_id.clone();
    tokio::spawn(async move {
        run_job(&id, tool, &trust, &state, &dl, &cancel_rx).await;
    });
    Response::JobStarted { job_id }
}

#[derive(Default)]
struct Tally {
    sites: usize,
    proxies: usize,
    warnings: usize,
    failed: usize,
}

struct Job<'a> {
    id: &'a str,
    state: &'a Arc<DaemonState>,
    dl: &'a Arc<dyn Downloader>,
    cancel_rx: &'a watch::Receiver<bool>,
    tally: Tally,
    failed_roots: Vec<PathBuf>,
}

impl Job<'_> {
    fn lang(&self) -> Language {
        self.state.lang()
    }

    fn cancelled(&self) -> bool {
        *self.cancel_rx.borrow()
    }

    async fn line(&self, label: Option<&str>, prefix: &str, text: &str) {
        self.state
            .jobs
            .push_log(self.id, labelled(label, prefix, text))
            .await;
    }

    async fn warn(&mut self, label: &str, text: &str) {
        self.tally.warnings += 1;
        self.line(Some(label), WARNING_PREFIX, text).await;
    }

    async fn fail(&mut self, label: &str, text: &str) {
        self.tally.failed += 1;
        self.line(Some(label), FAILED_PREFIX, text).await;
    }

    async fn mutation(&mut self, label: &str, req: Request) -> bool {
        let resp = match req {
            Request::AddProxy { .. } => proxy_mutation(req, self.state).await,
            other => handle_mutation(other, self.state).await,
        };
        match resp {
            Response::Ok => true,
            Response::Error { message, .. } => {
                self.fail(label, &message).await;
                false
            }
            other => {
                let message = tr!(
                    self.lang(),
                    "daemon-project-unexpected",
                    reply = format!("{other:?}")
                );
                self.fail(label, &message).await;
                false
            }
        }
    }

    async fn park(&mut self, path: &Path) {
        let label = path.display().to_string();
        let req = Request::Park {
            path: path.to_path_buf(),
        };
        if self.mutation(&label, req).await {
            let text = tr!(self.lang(), "daemon-migrate-parked", path = label.as_str());
            self.line(None, "", &text).await;
        } else {
            self.failed_roots.push(path.to_path_buf());
        }
    }

    async fn link_site(&mut self, name: &str, dir: &Path) {
        match link(self.state, name, dir).await {
            Ok(()) => {
                self.tally.sites += 1;
                let text = tr!(self.lang(), "daemon-migrate-linked");
                self.line(Some(name), "", &text).await;
            }
            Err(message) => self.fail(name, &message).await,
        }
    }

    /// Imports one site; `false` when the job was cancelled mid-site.
    async fn site(&mut self, site: BulkSite, trust: &BTreeMap<PathBuf, String>) -> bool {
        let lang = self.lang();
        let name = site.name.as_str();
        if let Some(conflict) = &site.conflict {
            let text = tr!(
                lang,
                "daemon-migrate-skipped-conflict",
                reason = notes::conflict_text(lang, conflict)
            );
            self.warn(name, &text).await;
            return true;
        }
        let under_failed_root = site
            .parked_root
            .as_ref()
            .is_some_and(|root| self.failed_roots.contains(root));
        if under_failed_root {
            let text = tr!(lang, "daemon-migrate-skipped-park-failed");
            self.warn(name, &text).await;
            return true;
        }
        if site.project_file_exists {
            if let SiteAction::AlreadySite { .. } = site.action {
                let text = tr!(
                    lang,
                    "daemon-migrate-has-project-file",
                    file = PROJECT_FILE_NAME
                );
                self.warn(name, &text).await;
                return true;
            }
            let fallback = (site.action == SiteAction::Link).then(|| site.name.clone());
            return self.apply(name, &site.dir, None, fallback, trust).await;
        }
        let contents = site
            .translation
            .as_ref()
            .filter(|t| has_settings(&t.file))
            .map(|t| t.file.to_toml());
        let Some(contents) = contents else {
            if site.action == SiteAction::Link {
                self.link_site(name, &site.dir).await;
            }
            return true;
        };
        let fallback = (site.action == SiteAction::Link).then(|| site.name.clone());
        self.apply(name, &site.dir, Some(contents), fallback, trust)
            .await
    }

    /// Writes `contents` as the folder's `.yerd.toml` (or, with `None`, reads
    /// the one already there) and applies it, logging under `name`. A file
    /// without a `name` links under `fallback` when given. `false` when the
    /// job was cancelled mid-apply.
    async fn apply(
        &mut self,
        name: &str,
        dir: &Path,
        contents: Option<String>,
        fallback: Option<String>,
        trust: &BTreeMap<PathBuf, String>,
    ) -> bool {
        let confirmed = trust.get(dir).cloned();
        let prepared = match prepare_named(dir, contents, confirmed, fallback, self.state).await {
            Ok(prepared) => prepared,
            Err(resp) => {
                let message = match resp {
                    Response::Error { message, .. } => message,
                    other => format!("{other:?}"),
                };
                self.fail(name, &message).await;
                return true;
            }
        };
        let outcome = apply_in_job(
            self.id,
            prepared,
            self.state,
            self.dl,
            self.cancel_rx,
            Some(name),
        )
        .await;
        match outcome {
            Outcome::Done { failed: 0 } => self.tally.sites += 1,
            Outcome::Done { failed } => self.tally.failed += failed,
            Outcome::Cancelled => return false,
            Outcome::Fatal(message) => self.fail(name, &message).await,
        }
        true
    }

    /// Recreates one proxy. When HTTPS cannot be turned on, the proxy just
    /// added is removed again, so a retry does not find it as a conflict.
    async fn proxy(&mut self, proxy: BulkProxy) {
        let name = proxy.name.as_str();
        if let Some(conflict) = &proxy.conflict {
            let lang = self.lang();
            let text = tr!(
                lang,
                "daemon-migrate-skipped-conflict",
                reason = notes::conflict_text(lang, conflict)
            );
            self.warn(name, &text).await;
            return;
        }
        let add = Request::AddProxy {
            name: name.to_owned(),
            url: proxy.url.clone(),
        };
        if !self.mutation(name, add).await {
            return;
        }
        if proxy.secure {
            let secure = Request::SetSecure {
                name: name.to_owned(),
                secure: true,
            };
            if !self.mutation(name, secure).await {
                let undo = Request::RemoveProxy {
                    name: name.to_owned(),
                };
                let _ = handle_mutation(undo, self.state).await;
                return;
            }
        }
        self.tally.proxies += 1;
        let text = tr!(
            self.lang(),
            "daemon-migrate-proxy-added",
            url = proxy.url.as_str()
        );
        self.line(Some(name), "", &text).await;
    }
}

async fn finish_cancelled(state: &DaemonState, id: &str) {
    state
        .jobs
        .push_log(id, tr!(state.lang(), "daemon-project-cancelled"))
        .await;
    state.jobs.finish(id, JobState::Cancelled, None).await;
}

async fn run_job(
    id: &str,
    tool: Tool,
    trust: &BTreeMap<PathBuf, String>,
    state: &Arc<DaemonState>,
    dl: &Arc<dyn Downloader>,
    cancel_rx: &watch::Receiver<bool>,
) {
    state.jobs.set_phase(id, "Planning").await;
    let planned = match bulk_plan(tool, state).await {
        Ok((plan, true)) => Ok(plan),
        Ok((_, false)) => Err(tr!(
            state.lang(),
            "daemon-migrate-source-missing",
            tool = tool_label(tool)
        )),
        Err(Response::Error { message, .. }) => Err(message),
        Err(other) => Err(format!("{other:?}")),
    };
    let plan = match planned {
        Ok(plan) => plan,
        Err(message) => {
            state.jobs.push_log(id, format!("error: {message}")).await;
            state.jobs.finish(id, JobState::Failed, Some(message)).await;
            return;
        }
    };
    let mut job = Job {
        id,
        state,
        dl,
        cancel_rx,
        tally: Tally::default(),
        failed_roots: Vec::new(),
    };
    state.jobs.set_phase(id, "Parking").await;
    for parked in plan.parked.iter().filter(|p| !p.already_parked) {
        if job.cancelled() {
            return finish_cancelled(state, id).await;
        }
        job.park(&parked.path).await;
    }
    state.jobs.set_phase(id, "Importing").await;
    for site in plan.sites {
        if job.cancelled() || !job.site(site, trust).await {
            return finish_cancelled(state, id).await;
        }
    }
    for proxy in plan.proxies {
        if job.cancelled() {
            return finish_cancelled(state, id).await;
        }
        job.proxy(proxy).await;
    }
    let t = &job.tally;
    let summary = tr!(
        state.lang(),
        "daemon-migrate-done",
        sites = t.sites,
        proxies = t.proxies,
        warnings = t.warnings,
        failed = t.failed
    );
    state.jobs.push_log(id, summary).await;
    if t.failed == 0 {
        state.jobs.set_phase(id, "Done").await;
        state.jobs.finish(id, JobState::Succeeded, None).await;
    } else {
        let message = tr!(
            state.lang(),
            "daemon-project-items-failed",
            count = t.failed
        );
        state.jobs.finish(id, JobState::Failed, Some(message)).await;
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests;
