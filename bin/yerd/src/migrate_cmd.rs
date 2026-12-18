//! `yerd migrate <tool>` and the import hints after `yerd link` and
//! `yerd park`.
//!
//! The daemon reads the other tool's files, plans and applies the import; this
//! module renders the plan, asks before applying, and follows the job. The
//! render helpers are pure so they are tested without a daemon.

use std::collections::BTreeMap;
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use yerd_config::PROJECT_FILE_NAME;
use yerd_ipc::{
    MigrationNote, MigrationPlan, MigrationPlanSite, MigrationSiteAction, MigrationTool, Request,
    Response,
};

use crate::cli::MigrateTool;
use crate::init_cmd::{self, Prompter, StdPrompter};
use crate::transport;

/// The tool's display name.
#[must_use]
pub fn tool_name(tool: MigrationTool) -> &'static str {
    match tool {
        MigrationTool::Herd => "Herd",
        MigrationTool::Valet => "Valet",
        MigrationTool::Lerd => "Lerd",
        MigrationTool::Flock => "Flock",
        MigrationTool::Envkit => "EnvKit",
    }
}

/// The tools' display names, comma-separated.
#[must_use]
pub fn tools_list(tools: &[MigrationTool]) -> String {
    tools
        .iter()
        .map(|t| tool_name(*t))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The hint after `yerd link`, from its follow-up `MigrationPreview` reply:
/// `None` when no tool has settings for the folder, it already has a
/// `.yerd.toml`, or the reply is not a preview.
#[must_use]
pub fn link_hint(resp: &Response, linked: &Path) -> Option<String> {
    let Response::MigrationPreview {
        detected,
        project_file_exists,
        ..
    } = resp
    else {
        return None;
    };
    if detected.is_empty() || *project_file_exists {
        return None;
    }
    Some(crate::t!(
        "cli-commands-link-import-hint",
        path = linked.display().to_string(),
        tools = tools_list(detected)
    ))
}

/// The hint after `yerd park`, from its follow-up `MigrationCandidates` reply:
/// `None` when no parked project has settings from another tool, or the
/// reply is not a candidate list.
#[must_use]
pub fn park_hint(resp: &Response) -> Option<String> {
    let Response::MigrationCandidates {
        candidates,
        bulk_available,
    } = resp
    else {
        return None;
    };
    if candidates.is_empty() {
        return None;
    }
    let tools: Vec<MigrationTool> = MigrationTool::ALL
        .into_iter()
        .filter(|t| candidates.iter().any(|c| c.tools.contains(t)))
        .collect();
    let mut lines = vec![crate::t!(
        "cli-commands-park-import-hint",
        count = candidates.len(),
        tools = tools_list(&tools)
    )];
    let mut per_project = false;
    for tool in &tools {
        if bulk_available.contains(tool) {
            lines.push(crate::t!(
                "cli-commands-park-import-bulk",
                tool = tool.as_str(),
                name = tool_name(*tool)
            ));
        } else {
            per_project = true;
        }
    }
    if per_project {
        lines.push(crate::t!("cli-commands-park-import-each"));
    }
    Some(lines.join("\n"))
}

/// After a successful `yerd link` in human mode, print the import hint for
/// `path` to stderr. A failed follow-up request prints nothing.
pub(crate) async fn print_link_hint(path: &Path) {
    let req = Request::MigrationPreview {
        path: path.to_path_buf(),
        tool: None,
    };
    if let Ok(resp) = transport::exchange(&req).await {
        if let Some(hint) = link_hint(&resp, path) {
            eprintln!("{hint}");
        }
    }
}

/// After a successful `yerd park` in human mode, print the import hint for
/// the projects under `root` to stderr. A failed follow-up request prints
/// nothing.
pub(crate) async fn print_park_hint(root: &Path) {
    let req = Request::MigrationCandidates {
        root: Some(root.to_path_buf()),
    };
    if let Ok(resp) = transport::exchange(&req).await {
        if let Some(hint) = park_hint(&resp) {
            eprintln!("{hint}");
        }
    }
}

pub(crate) fn note_line(note: &MigrationNote) -> String {
    if note.value.is_empty() {
        format!("{}: {}", note.setting, note.reason)
    } else {
        format!("{} = {}: {}", note.setting, note.value, note.reason)
    }
}

fn site_status(site: &MigrationPlanSite) -> String {
    if let Some(conflict) = &site.conflict {
        return crate::t!("cli-commands-migrate-skipped", reason = conflict.as_str());
    }
    if site.project_file_exists && site.action == MigrationSiteAction::AlreadySite {
        return crate::t!("cli-commands-migrate-has-file", file = PROJECT_FILE_NAME);
    }
    let mut parts = vec![match site.action {
        MigrationSiteAction::Link => crate::t!("cli-commands-migrate-action-link"),
        MigrationSiteAction::AlreadySite => crate::t!("cli-commands-migrate-action-already"),
        MigrationSiteAction::Skip => crate::t!("cli-commands-migrate-action-parked"),
    }];
    if site.project_file_exists {
        parts.push(crate::t!(
            "cli-commands-migrate-applies-file",
            file = PROJECT_FILE_NAME
        ));
    } else if site.contents.is_some() {
        parts.push(crate::t!(
            "cli-commands-migrate-writes",
            file = PROJECT_FILE_NAME
        ));
    }
    parts.join("; ")
}

/// The dry run as text: parked folders, sites with what happens to each,
/// proxies, and the settings that are not imported.
#[must_use]
pub fn render_plan(plan: &MigrationPlan) -> String {
    let mut out: Vec<String> = Vec::new();
    if !plan.parked.is_empty() {
        out.push(crate::t!("cli-commands-migrate-parked-heading"));
        for dir in &plan.parked {
            let path = dir.path.display();
            if dir.already_parked {
                let already = crate::t!("cli-commands-migrate-already-parked");
                out.push(format!("  {path} ({already})"));
            } else {
                out.push(format!("  {path}"));
            }
        }
    }
    if !plan.sites.is_empty() {
        out.push(crate::t!("cli-commands-migrate-sites-heading"));
        for site in &plan.sites {
            out.push(format!("  {}  {}", site.name, site.path.display()));
            out.push(format!("    {}", site_status(site)));
            if !site.unmapped.is_empty() {
                out.push(format!(
                    "    {}",
                    crate::t!("cli-commands-migrate-not-imported")
                ));
                out.extend(
                    site.unmapped
                        .iter()
                        .map(|n| format!("      {}", note_line(n))),
                );
            }
        }
    }
    if !plan.proxies.is_empty() {
        out.push(crate::t!("cli-commands-migrate-proxies-heading"));
        for proxy in &plan.proxies {
            let https = if proxy.secure {
                format!(" ({})", crate::t!("cli-commands-migrate-https"))
            } else {
                String::new()
            };
            out.push(format!("  {}  {}{https}", proxy.name, proxy.url));
            if let Some(conflict) = &proxy.conflict {
                out.push(format!(
                    "    {}",
                    crate::t!("cli-commands-migrate-skipped", reason = conflict.as_str())
                ));
            }
            out.extend(
                proxy
                    .unmapped
                    .iter()
                    .map(|n| format!("    {}", note_line(n))),
            );
        }
    }
    if !plan.unmapped.is_empty() {
        out.push(crate::t!("cli-commands-migrate-notes-heading"));
        out.extend(plan.unmapped.iter().map(|n| format!("  {}", note_line(n))));
    }
    if out.is_empty() {
        out.push(crate::t!("cli-commands-migrate-nothing"));
    }
    out.join("\n")
}

/// Whether the import changes the site: links it, writes its translated
/// `.yerd.toml`, or applies the one already in its folder.
fn importable(site: &MigrationPlanSite) -> bool {
    site.conflict.is_none()
        && (site.action == MigrationSiteAction::Link
            || site.contents.is_some()
            || (site.project_file_exists && site.action != MigrationSiteAction::AlreadySite))
}

/// Per folder, the process digest to confirm: only sites the import writes
/// that declare processes.
#[must_use]
pub fn trust_map(plan: &MigrationPlan) -> BTreeMap<PathBuf, String> {
    plan.sites
        .iter()
        .filter(|s| importable(s) && !s.project_file_exists && !s.processes.is_empty())
        .filter_map(|s| Some((s.path.clone(), s.processes_digest.clone()?)))
        .collect()
}

/// How many sites, parked folders and proxies the import changes.
fn counts(plan: &MigrationPlan) -> (usize, usize, usize) {
    let sites = plan.sites.iter().filter(|s| importable(s)).count();
    let parked = plan.parked.iter().filter(|p| !p.already_parked).count();
    let proxies = plan.proxies.iter().filter(|p| p.conflict.is_none()).count();
    (sites, parked, proxies)
}

/// Ask before importing, then about the declared processes. `Ok(None)` when
/// the user declines the import; otherwise the digest map to send (empty
/// when the processes were not allowed).
///
/// # Errors
/// The prompter's I/O error, including `UnexpectedEof` when input ends.
pub fn confirm_plan(
    p: &mut dyn Prompter,
    plan: &MigrationPlan,
) -> io::Result<Option<BTreeMap<PathBuf, String>>> {
    let (sites, parked, proxies) = counts(plan);
    let question = crate::t!(
        "cli-commands-migrate-confirm",
        sites = sites,
        parked = parked,
        proxies = proxies
    );
    if !p.confirm(&question, true)? {
        return Ok(None);
    }
    let trust = trust_map(plan);
    if trust.is_empty() {
        return Ok(Some(trust));
    }
    p.say(&crate::t!(
        "cli-commands-migrate-processes-intro",
        count = trust.len()
    ))?;
    let site_root = crate::t!("cli-commands-init-site-root");
    for site in plan.sites.iter().filter(|s| trust.contains_key(&s.path)) {
        p.say("")?;
        p.say(&format!("  {}  {}", site.name, site.path.display()))?;
        for process in &site.processes {
            p.say(&format!(
                "    {}",
                crate::t!(
                    "cli-commands-init-process-line",
                    name = &process.name,
                    kind = process.kind.as_str(),
                    mode = process.mode.as_str(),
                    cwd = process.cwd.as_deref().unwrap_or(&site_root)
                )
            ))?;
            p.say(&format!("      {}", process.command))?;
        }
    }
    p.say("")?;
    if p.confirm(&crate::t!("cli-commands-migrate-allow-processes"), false)? {
        Ok(Some(trust))
    } else {
        Ok(Some(BTreeMap::new()))
    }
}

/// Run `yerd migrate <tool>`: show the plan, then apply it when confirmed or
/// with `--yes`. Without a terminal and without `--yes` it is a dry run that
/// changes nothing. Exit codes follow `yerd init`.
pub async fn run(tool: MigrateTool, yes: bool, json: bool) -> ExitCode {
    let wire = tool.wire();
    let plan = match transport::exchange(&Request::MigrationPlan { tool: wire }).await {
        Ok(Response::MigrationPlan { plan }) => *plan,
        Ok(Response::Error { message, .. }) => return init_cmd::fail(json, &[], &message, 1),
        Ok(_) => {
            let message = crate::t!("cli-commands-migrate-unexpected");
            return init_cmd::fail(json, &[], &message, 74);
        }
        Err(e) => {
            return init_cmd::fail(json, &[], &e.user_message(), init_cmd::transport_code(&e))
        }
    };
    let interactive = !json && io::stdin().is_terminal();
    if !plan.source_found || (!yes && !interactive) {
        print_dry_run(&plan, json, wire);
        return ExitCode::SUCCESS;
    }
    if !json {
        println!("{}", render_plan(&plan));
    }
    let trust = if yes {
        BTreeMap::new()
    } else {
        if counts(&plan) == (0, 0, 0) {
            return ExitCode::SUCCESS;
        }
        match confirm_plan(&mut StdPrompter, &plan) {
            Ok(Some(trust)) => trust,
            Ok(None) => {
                println!("{}", crate::t!("cli-commands-migrate-declined"));
                return ExitCode::from(1);
            }
            Err(e) => {
                eprintln!(
                    "\nyerd: {}",
                    crate::t!("cli-commands-init-aborted", error = e.to_string())
                );
                return ExitCode::from(1);
            }
        }
    };
    let req = Request::ApplyMigration {
        tool: wire,
        trust_processes: trust,
    };
    init_cmd::follow(req, json, "migrate").await
}

/// The reply when the tool's site list is missing: "not found", or, when the
/// daemon left notes, that it was found but could not be read, with why.
#[must_use]
pub fn render_not_found(plan: &MigrationPlan, tool: MigrationTool) -> String {
    if plan.unmapped.is_empty() {
        return crate::t!("cli-commands-migrate-not-found", tool = tool_name(tool));
    }
    let mut out = vec![crate::t!(
        "cli-commands-migrate-unreadable",
        tool = tool_name(tool)
    )];
    out.extend(plan.unmapped.iter().map(|n| format!("  {}", note_line(n))));
    out.join("\n")
}

fn print_dry_run(plan: &MigrationPlan, json: bool, tool: MigrationTool) {
    if json {
        match serde_json::to_string(plan) {
            Ok(text) => println!("{text}"),
            Err(e) => eprintln!("yerd: {e}"),
        }
        return;
    }
    if !plan.source_found {
        println!("{}", render_not_found(plan, tool));
        return;
    }
    println!("{}", render_plan(plan));
    println!();
    println!(
        "{}",
        crate::t!("cli-commands-migrate-dry-run", tool = tool.as_str())
    );
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests;
