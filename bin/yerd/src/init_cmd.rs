//! `yerd init`: apply the current directory's `.yerd.toml`, or create one with
//! a short wizard first. `yerd init --export` writes the site's current
//! settings to the file instead.
//!
//! The daemon drafts, writes and applies the file; this module only asks the
//! questions (through the [`Prompter`] seam so the wizard is testable without a
//! terminal) and follows the apply job. Every answer is validated by the pure
//! `yerd_config::ProjectFile` rules before the file is sent.

use std::collections::BTreeMap;
use std::future::Future;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::str::FromStr;
use std::time::Duration;

use tokio::sync::mpsc::UnboundedReceiver;

use yerd_config::{ProjectFile, ANY_SERVICE_VERSION, PROJECT_FILE_NAME};
use yerd_core::{Domain, PhpVersion};
use yerd_ipc::{JobState, MigrationNote, MigrationTool, Request, Response, SiteProcessSpec};

use crate::transport;

/// The answer that clears an optional, prefilled field.
pub const CLEAR_ANSWER: &str = "none";

/// Asks the wizard's questions. The real implementation reads stdin; tests
/// script the answers.
pub trait Prompter {
    /// Show `label` (with `default` when non-empty) and return the raw answer.
    /// An empty answer means "keep the default".
    ///
    /// # Errors
    /// An I/O error, including `UnexpectedEof` when input ends.
    fn ask(&mut self, label: &str, default: &str) -> io::Result<String>;

    /// Ask a yes/no question; an empty answer means `default`.
    ///
    /// # Errors
    /// An I/O error, including `UnexpectedEof` when input ends.
    fn confirm(&mut self, label: &str, default: bool) -> io::Result<bool>;

    /// Show a line of text (a note, a validation error or the preview).
    ///
    /// # Errors
    /// An I/O error writing the text.
    fn say(&mut self, text: &str) -> io::Result<()>;
}

/// A [`Prompter`] over the process's stdin and stdout.
pub struct StdPrompter;

impl StdPrompter {
    fn read_answer(prompt: &str) -> io::Result<String> {
        let mut out = io::stdout().lock();
        write!(out, "{prompt}")?;
        out.flush()?;
        let mut line = String::new();
        if io::stdin().lock().read_line(&mut line)? == 0 {
            return Err(io::Error::from(io::ErrorKind::UnexpectedEof));
        }
        Ok(line.trim().to_owned())
    }
}

impl Prompter for StdPrompter {
    fn ask(&mut self, label: &str, default: &str) -> io::Result<String> {
        if default.is_empty() {
            Self::read_answer(&format!("{label}: "))
        } else {
            Self::read_answer(&format!("{label} [{default}]: "))
        }
    }

    fn confirm(&mut self, label: &str, default: bool) -> io::Result<bool> {
        let hint = if default {
            crate::t!("cli-prompt-hint-default-yes")
        } else {
            crate::t!("cli-prompt-hint-default-no")
        };
        let lang = crate::i18n::lang();
        loop {
            let answer = Self::read_answer(&format!("{label} [{hint}]: "))?;
            if answer.is_empty() {
                return Ok(default);
            }
            if crate::i18n::is_affirmative(lang, &answer) {
                return Ok(true);
            }
            if crate::i18n::is_negative(lang, &answer) {
                return Ok(false);
            }
            self.say(&format!(
                "  {}",
                crate::t!("cli-commands-init-answer-yes-or-no")
            ))?;
        }
    }

    fn say(&mut self, text: &str) -> io::Result<()> {
        writeln!(io::stdout().lock(), "{text}")
    }
}

/// Run `yerd init` in the current directory and return the process exit code:
/// `0` success, `1` a failed or aborted apply or export, `2` usage (no file and
/// no terminal, or `--json` without a file), `69` daemon down, `74` transport.
/// With `export` the site's settings are written to the file instead.
pub async fn run(json: bool, export: bool) -> ExitCode {
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(e) => {
            return fail(
                json,
                &[],
                &crate::t!("cli-commands-init-no-cwd", error = e.to_string()),
                2,
            )
        }
    };
    let reply = transport::exchange(&Request::ProjectConfigDraft { path: cwd.clone() }).await;
    let info = match draft_reply(reply) {
        Ok(info) => info,
        Err((message, code)) => return fail(json, &[], &message, code),
    };
    if export {
        return run_export(&info, cwd, json).await;
    }
    if info.exists {
        let interactive = !json && io::stdin().is_terminal();
        let trust_processes = match confirm_processes(&mut StdPrompter, &info, interactive) {
            Ok(trust) => trust,
            Err(e) => {
                eprintln!(
                    "\nyerd: {}",
                    crate::t!("cli-commands-init-aborted", error = e.to_string())
                );
                return ExitCode::from(1);
            }
        };
        if !json {
            println!(
                "{}",
                crate::t!(
                    "cli-commands-init-applying",
                    file = info.file.display().to_string()
                )
            );
        }
        return follow(
            Request::ApplyProjectConfig {
                path: cwd,
                contents: None,
                trust_processes,
            },
            json,
            "apply",
        )
        .await;
    }
    if let Some(code) = offer_detected_import(&cwd, json).await {
        return code;
    }
    let contents = info.contents;
    if json || !io::stdin().is_terminal() {
        return fail(
            json,
            &[],
            &crate::t!("cli-commands-init-no-file", file = PROJECT_FILE_NAME),
            2,
        );
    }
    let draft = match ProjectFile::from_toml(&contents) {
        Ok(draft) => draft,
        Err(e) => {
            eprintln!("yerd: {e}");
            return ExitCode::from(1);
        }
    };
    let note = node_pin_note(&cwd);
    let tld = daemon_tld().await;
    match wizard(&mut StdPrompter, draft, note.as_deref(), tld.as_deref()) {
        Ok(Some(request)) => follow(request.into_request(cwd), json, "apply").await,
        Ok(None) => {
            println!("{}", crate::t!("cli-commands-init-nothing-written"));
            ExitCode::from(1)
        }
        Err(e) => {
            eprintln!(
                "\nyerd: {}",
                crate::t!("cli-commands-init-aborted", error = e.to_string())
            );
            ExitCode::from(1)
        }
    }
}

/// Export the site serving the current directory and print one line, or the
/// `--json` summary holding that line.
async fn run_export(info: &DraftInfo, dir: PathBuf, json: bool) -> ExitCode {
    let request = match export_request(info, dir) {
        Ok(request) => request,
        Err((message, code)) => return fail(json, &[], &message, code),
    };
    let written = match draft_reply(transport::exchange(&request).await) {
        Ok(written) => written,
        Err((message, code)) => return fail(json, &[], &message, code),
    };
    let line = crate::t!(
        "cli-commands-init-exported",
        site = written.site.unwrap_or_default(),
        file = written.file.display().to_string()
    );
    if json {
        println!("{}", summary_json(JobState::Succeeded, &[line], None));
    } else {
        println!("{line}");
    }
    ExitCode::SUCCESS
}

/// The export request for the site in the draft of `dir`. It carries `dir` so
/// the daemon refuses if the site has moved to another folder since the draft.
///
/// # Errors
/// The message and exit code `1` when no site serves the folder.
pub fn export_request(info: &DraftInfo, dir: PathBuf) -> Result<Request, (String, u8)> {
    match &info.site {
        Some(site) => Ok(Request::ExportProjectConfig {
            site: site.clone(),
            dir: Some(dir),
        }),
        None => Err((crate::t!("cli-commands-init-export-no-site"), 1)),
    }
}

/// When another tool has settings for `cwd`, offer to import them: `Some`
/// with the exit code when the import ran or cannot be offered (no terminal or
/// `--json`), `None` to continue with the wizard.
async fn offer_detected_import(cwd: &Path, json: bool) -> Option<ExitCode> {
    let found = preview_reply(
        transport::exchange(&Request::MigrationPreview {
            path: cwd.to_path_buf(),
            tool: None,
        })
        .await,
    )
    .filter(|preview| !preview.detected.is_empty())?;
    if json || !io::stdin().is_terminal() {
        let message = crate::t!(
            "cli-commands-init-no-file-detected",
            file = PROJECT_FILE_NAME,
            tools = crate::migrate_cmd::tools_list(&found.detected)
        );
        return Some(fail(json, &[], &message, 2));
    }
    import_flow(cwd, found).await
}

/// The parts of a `MigrationPreview` reply `yerd init` acts on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportPreview {
    /// The `.yerd.toml` path.
    pub file: PathBuf,
    /// Every tool with settings for the folder.
    pub detected: Vec<MigrationTool>,
    /// The tool translated, when one was chosen.
    pub tool: Option<MigrationTool>,
    /// The `.yerd.toml` text the settings translate to.
    pub contents: Option<String>,
    /// Settings that are not imported.
    pub unmapped: Vec<MigrationNote>,
    /// The translated processes, their digest and whether the site trusts them.
    pub processes: yerd_ipc::ProjectProcesses,
}

/// The preview in a `MigrationPreview` reply; `None` for any other reply or a
/// failed request (an older daemon without the request, say), so `yerd init`
/// falls back to its usual flow.
#[must_use]
pub fn preview_reply(reply: Result<Response, crate::ClientError>) -> Option<ImportPreview> {
    let Ok(Response::MigrationPreview {
        file,
        project_file_exists: false,
        detected,
        tool,
        translation,
        ..
    }) = reply
    else {
        return None;
    };
    let yerd_ipc::MigrationTranslation {
        contents,
        unmapped,
        project_processes,
    } = *translation;
    Some(ImportPreview {
        file,
        detected,
        tool,
        contents,
        unmapped,
        processes: project_processes,
    })
}

/// Ask which detected tool to import from, by number.
///
/// # Errors
/// The prompter's I/O error, including `UnexpectedEof` when input ends.
pub fn pick_tool(p: &mut dyn Prompter, detected: &[MigrationTool]) -> io::Result<MigrationTool> {
    p.say(&crate::t!(
        "cli-commands-init-import-found",
        tools = crate::migrate_cmd::tools_list(detected)
    ))?;
    for (n, tool) in detected.iter().enumerate() {
        p.say(&format!(
            "  {}) {}",
            n + 1,
            crate::migrate_cmd::tool_name(*tool)
        ))?;
    }
    loop {
        let answer = p.ask(&crate::t!("cli-commands-init-import-pick"), "1")?;
        let answer = if answer.is_empty() { "1" } else { &answer };
        let chosen = answer
            .parse::<usize>()
            .ok()
            .and_then(|n| n.checked_sub(1))
            .and_then(|n| detected.get(n));
        if let Some(tool) = chosen {
            return Ok(*tool);
        }
        p.say(&format!(
            "  {}",
            crate::t!(
                "cli-commands-init-import-pick-invalid",
                count = detected.len()
            )
        ))?;
    }
}

/// Show the translated `.yerd.toml` and what is not imported, and ask
/// whether to import it. `Ok(None)` when there is nothing to import or the
/// user declines (the wizard runs instead); otherwise the contents and the
/// process digest the user confirmed.
///
/// # Errors
/// The prompter's I/O error, including `UnexpectedEof` when input ends.
pub fn offer_import(
    p: &mut dyn Prompter,
    preview: &ImportPreview,
) -> io::Result<Option<(String, Option<String>)>> {
    let Some(tool) = preview.tool else {
        return Ok(None);
    };
    if preview.contents.is_none() && preview.unmapped.is_empty() {
        return Ok(None);
    }
    p.say(&crate::t!(
        "cli-commands-init-import-found",
        tools = crate::migrate_cmd::tool_name(tool)
    ))?;
    if let Some(contents) = &preview.contents {
        p.say("")?;
        p.say(&crate::t!(
            "cli-commands-init-import-preview",
            file = PROJECT_FILE_NAME
        ))?;
        p.say(contents.trim_end())?;
    }
    if !preview.unmapped.is_empty() {
        p.say("")?;
        p.say(&crate::t!("cli-commands-migrate-notes-heading"))?;
        for note in &preview.unmapped {
            p.say(&format!("  {}", crate::migrate_cmd::note_line(note)))?;
        }
    }
    p.say("")?;
    let Some(contents) = &preview.contents else {
        return Ok(None);
    };
    if !p.confirm(&crate::t!("cli-commands-init-import-confirm"), true)? {
        return Ok(None);
    }
    let info = DraftInfo {
        file: preview.file.clone(),
        exists: false,
        site: None,
        contents: contents.clone(),
        processes: preview.processes.processes.clone(),
        processes_digest: preview.processes.processes_digest.clone(),
        processes_trusted: preview.processes.processes_trusted,
    };
    let trust = confirm_processes(p, &info, true)?;
    Ok(Some((contents.clone(), trust)))
}

/// The preview for a tool the user picked. Unlike the first, optional
/// discovery request, a failure is reported: the message and exit code, `1`
/// for a daemon error reply, else the transport's code.
///
/// # Errors
/// The message and exit code to report.
pub fn picked_preview_reply(
    reply: Result<Response, crate::ClientError>,
) -> Result<Option<ImportPreview>, (String, u8)> {
    match reply {
        Ok(Response::Error { message, .. }) => Err((message, 1)),
        Err(e) => Err((e.user_message(), transport_code(&e))),
        ok => Ok(preview_reply(ok)),
    }
}

/// The interactive import: pick a tool when several match, show the preview
/// and apply it. `None` falls through to the wizard.
async fn import_flow(cwd: &Path, found: ImportPreview) -> Option<ExitCode> {
    let mut p = StdPrompter;
    let preview = if found.tool.is_none() {
        let tool = match pick_tool(&mut p, &found.detected) {
            Ok(tool) => tool,
            Err(e) => return Some(aborted(&e)),
        };
        let req = Request::MigrationPreview {
            path: cwd.to_path_buf(),
            tool: Some(tool),
        };
        match picked_preview_reply(transport::exchange(&req).await) {
            Ok(preview) => preview?,
            Err((message, code)) => return Some(fail(false, &[], &message, code)),
        }
    } else {
        found
    };
    match offer_import(&mut p, &preview) {
        Ok(Some((contents, trust_processes))) => {
            let req = Request::ApplyProjectConfig {
                path: cwd.to_path_buf(),
                contents: Some(contents),
                trust_processes,
            };
            Some(follow(req, false, "apply").await)
        }
        Ok(None) => None,
        Err(e) => Some(aborted(&e)),
    }
}

fn aborted(e: &io::Error) -> ExitCode {
    eprintln!(
        "\nyerd: {}",
        crate::t!("cli-commands-init-aborted", error = e.to_string())
    );
    ExitCode::from(1)
}

/// The parts of a `ProjectConfig` reply `yerd init` acts on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftInfo {
    /// The `.yerd.toml` path.
    pub file: PathBuf,
    /// Whether the file exists on disk.
    pub exists: bool,
    /// The site serving the folder, if any.
    pub site: Option<String>,
    /// The file's TOML text, or a rendered draft.
    pub contents: String,
    /// The file's `[[processes]]` definitions, in declaration order.
    pub processes: Vec<SiteProcessSpec>,
    /// The digest to echo once the user confirms the processes.
    pub processes_digest: Option<String>,
    /// Whether the site already trusts exactly these processes.
    pub processes_trusted: bool,
}

/// The draft's [`DraftInfo`], or the failure message and exit code for a
/// draft request that failed: `1` for a daemon error reply, `69` daemon down,
/// `74` an unexpected reply or other transport error.
///
/// # Errors
/// The message and exit code to report.
pub fn draft_reply(reply: Result<Response, crate::ClientError>) -> Result<DraftInfo, (String, u8)> {
    match reply {
        Ok(Response::ProjectConfig {
            file,
            exists,
            site,
            contents,
            project_processes,
            ..
        }) => {
            let yerd_ipc::ProjectProcesses {
                processes,
                processes_digest,
                processes_trusted,
            } = *project_processes;
            Ok(DraftInfo {
                file,
                exists,
                site,
                contents,
                processes,
                processes_digest,
                processes_trusted,
            })
        }
        Ok(Response::Error { message, .. }) => Err((message, 1)),
        Ok(_) => Err((
            crate::t!(
                "cli-commands-init-unexpected-reading",
                file = PROJECT_FILE_NAME
            ),
            74,
        )),
        Err(e) => Err((e.user_message(), transport_code(&e))),
    }
}

/// Decide whether this apply may import the file's `[[processes]]`, returning
/// the digest to send as `trust_processes`. When the file declares processes
/// the site does not already trust and `interactive` is set, every process is
/// shown in full (name, kind, mode, working directory and the whole command
/// on its own line, never truncated) before asking. A decline, a
/// non-interactive run or an already trusted file returns `None`; the daemon
/// then applies the rest of the file and, unless trusted, warns that the
/// processes were skipped.
///
/// # Errors
/// The prompter's I/O error, including `UnexpectedEof` when input ends.
pub fn confirm_processes(
    p: &mut dyn Prompter,
    draft: &DraftInfo,
    interactive: bool,
) -> io::Result<Option<String>> {
    if draft.processes.is_empty() || draft.processes_trusted || !interactive {
        return Ok(None);
    }
    let Some(digest) = &draft.processes_digest else {
        return Ok(None);
    };
    p.say(&crate::t!(
        "cli-commands-init-processes-intro",
        file = PROJECT_FILE_NAME,
        count = draft.processes.len()
    ))?;
    let site_root = crate::t!("cli-commands-init-site-root");
    for process in &draft.processes {
        p.say("")?;
        p.say(&format!(
            "  {}",
            crate::t!(
                "cli-commands-init-process-line",
                name = &process.name,
                kind = process.kind.as_str(),
                mode = process.mode.as_str(),
                cwd = process.cwd.as_deref().unwrap_or(&site_root)
            )
        ))?;
        p.say(&format!("    {}", process.command))?;
    }
    p.say("")?;
    if p.confirm(&crate::t!("cli-commands-init-allow-processes"), false)? {
        Ok(Some(digest.clone()))
    } else {
        Ok(None)
    }
}

async fn daemon_tld() -> Option<String> {
    match transport::exchange(&Request::DaemonInfo).await {
        Ok(Response::Info { tld, .. }) => Some(tld),
        _ => None,
    }
}

fn node_pin_note(dir: &Path) -> Option<String> {
    let pinned = yerd_platform::node::project_file(dir, Some(dir)).ok()??;
    Some(crate::t!(
        "cli-commands-init-node-pin-note",
        file = pinned.kind.file_name(),
        selector = pinned.selector
    ))
}

/// The wizard's result: the file to write and apply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WizardResult {
    /// The rendered `.yerd.toml` text.
    pub contents: String,
}

impl WizardResult {
    /// The `ApplyProjectConfig` request that writes and applies the file in `dir`.
    #[must_use]
    pub fn into_request(self, dir: PathBuf) -> Request {
        Request::ApplyProjectConfig {
            path: dir,
            contents: Some(self.contents),
            trust_processes: None,
        }
    }
}

/// Ask the wizard's questions over `draft` (headers, proxy rules and the idle
/// timeout carry over unprompted), show the rendered file, and confirm.
/// `Ok(None)` when the user declines. `node_note` is shown before the Node question. With the daemon's
/// `tld` known, an extra domain that already ends in `.<tld>` is asked again.
///
/// # Errors
/// The prompter's I/O error, including `UnexpectedEof` when input ends.
pub fn wizard(
    p: &mut dyn Prompter,
    draft: ProjectFile,
    node_note: Option<&str>,
    tld: Option<&str>,
) -> io::Result<Option<WizardResult>> {
    let mut file = draft;
    let name = ask_until(
        p,
        &crate::t!("cli-commands-init-ask-site-name"),
        file.name.as_deref().unwrap_or(""),
        |a| {
            yerd_core::normalize_site_name(a).ok_or_else(|| {
                crate::t!(
                    "cli-commands-init-invalid-site-name",
                    name = format!("{a:?}")
                )
            })
        },
    )?;
    file.name = Some(name);
    let php_default = file.php.map(|v| v.to_string()).unwrap_or_default();
    let php = ask_until(
        p,
        &crate::t!("cli-commands-init-ask-php"),
        &php_default,
        |a| PhpVersion::from_str(a).map_err(|e| e.to_string()),
    )?;
    file.php = Some(php);
    file.secure = Some(p.confirm(
        &crate::t!("cli-commands-init-ask-https"),
        file.secure.unwrap_or(false),
    )?);
    if let Some(note) = node_note {
        p.say(note)?;
    }
    let node_label = crate::t!("cli-commands-init-ask-node", clear = CLEAR_ANSWER);
    file.node = ask_until(p, &node_label, file.node.as_deref().unwrap_or(""), |a| {
        optional(a).map_or(Ok(None), |sel| {
            yerd_core::node::validate_selector(sel).map(|()| Some(sel.to_owned()))
        })
    })?;
    let services_default = render_services(&file.services);
    file.services = ask_until(
        p,
        &crate::t!("cli-commands-init-ask-services"),
        &services_default,
        |a| {
            let services = parse_services(a)?;
            check(ProjectFile {
                services: services.clone(),
                ..ProjectFile::default()
            })?;
            Ok(services)
        },
    )?;
    let domains_default = join(file.domains.iter().map(Domain::as_str));
    file.domains = ask_until(
        p,
        &crate::t!("cli-commands-init-ask-domains"),
        &domains_default,
        |a| {
            let mut domains = list(a)
                .map(|d| extra_domain(d, tld))
                .collect::<Result<Vec<_>, _>>()?;
            domains.sort();
            domains.dedup();
            Ok(domains)
        },
    )?;
    let extensions_default = join(file.extensions.iter().map(String::as_str));
    file.extensions = ask_until(
        p,
        &crate::t!("cli-commands-init-ask-extensions"),
        &extensions_default,
        |a| {
            let mut extensions: Vec<String> = list(a).map(str::to_ascii_lowercase).collect();
            extensions.sort();
            extensions.dedup();
            check(ProjectFile {
                extensions: extensions.clone(),
                ..ProjectFile::default()
            })?;
            Ok(extensions)
        },
    )?;
    if let Err(e) = file.validate() {
        p.say(&format!("  {e}"))?;
        return Ok(None);
    }
    let contents = file.to_toml();
    p.say("")?;
    p.say(&contents)?;
    if p.confirm(
        &crate::t!("cli-commands-init-confirm-write", file = PROJECT_FILE_NAME),
        true,
    )? {
        Ok(Some(WizardResult { contents }))
    } else {
        Ok(None)
    }
}

fn extra_domain(answer: &str, tld: Option<&str>) -> Result<Domain, String> {
    let domain = Domain::parse_subpart(answer).map_err(|e| e.to_string())?;
    match tld {
        Some(tld) if yerd_config::ends_with_tld(&domain, tld) => Err(crate::t!(
            "cli-commands-init-domain-has-tld",
            domain = answer,
            tld = tld
        )),
        _ => Ok(domain),
    }
}

fn ask_until<T>(
    p: &mut dyn Prompter,
    label: &str,
    default: &str,
    parse: impl Fn(&str) -> Result<T, String>,
) -> io::Result<T> {
    loop {
        let answer = p.ask(label, default)?;
        let answer = answer.trim();
        let effective = if answer.is_empty() { default } else { answer };
        match parse(effective) {
            Ok(value) => return Ok(value),
            Err(e) => p.say(&format!("  {e}"))?,
        }
    }
}

fn optional(answer: &str) -> Option<&str> {
    let answer = answer.trim();
    (!answer.is_empty() && !answer.eq_ignore_ascii_case(CLEAR_ANSWER)).then_some(answer)
}

fn list(answer: &str) -> impl Iterator<Item = &str> {
    optional(answer)
        .unwrap_or("")
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

fn join<'a>(items: impl Iterator<Item = &'a str>) -> String {
    items.collect::<Vec<_>>().join(", ")
}

fn check(file: ProjectFile) -> Result<(), String> {
    file.validate().map_err(|e| e.to_string())
}

fn render_services(services: &BTreeMap<String, String>) -> String {
    services
        .iter()
        .map(|(engine, version)| {
            if version == ANY_SERVICE_VERSION {
                engine.clone()
            } else {
                format!("{engine}@{version}")
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn parse_services(answer: &str) -> Result<BTreeMap<String, String>, String> {
    let mut services = BTreeMap::new();
    for item in list(answer) {
        let (engine, version) = item.split_once('@').unwrap_or((item, ANY_SERVICE_VERSION));
        let engine = engine.trim().to_ascii_lowercase();
        let version = version.trim();
        if services
            .insert(engine.clone(), version.to_owned())
            .is_some()
        {
            return Err(crate::t!(
                "cli-commands-init-service-listed-twice",
                engine = engine
            ));
        }
    }
    Ok(services)
}

pub(crate) fn transport_code(e: &crate::ClientError) -> u8 {
    if e.is_daemon_down() {
        69
    } else {
        74
    }
}

/// What a failed start or poll of the apply job prints: the stdout line (the
/// one `--json` object, `None` in human mode) and the stderr line.
#[must_use]
pub fn failure_output(json: bool, collected: &[String], message: &str) -> (Option<String>, String) {
    (
        json.then(|| summary_json(JobState::Failed, collected, Some(message))),
        format!("yerd: {message}"),
    )
}

pub(crate) fn fail(json: bool, collected: &[String], message: &str, code: u8) -> ExitCode {
    let (stdout, stderr) = failure_output(json, collected, message);
    if let Some(line) = stdout {
        println!("{line}");
    }
    eprintln!("{stderr}");
    ExitCode::from(code)
}

/// Start the job with `start` and follow it to the end. Human mode prints each
/// log line as it arrives; `--json` prints one object
/// `{ "state", "log", "error" }` once the job ends, or when starting or
/// polling it fails. `what` names the job in messages (`apply`, `create`).
///
/// The first Ctrl-C asks the daemon to cancel the job and keeps following it;
/// a second exits `130`. Both are honoured while a request to the daemon is in
/// flight, not only between polls. The handler is installed before the job is
/// started, so a Ctrl-C while it starts cancels it once its id is known.
pub(crate) async fn follow(start: Request, json: bool, what: &str) -> ExitCode {
    let mut interrupts = ctrl_c_presses().await;
    let job_id = match transport::exchange(&start).await {
        Ok(Response::JobStarted { job_id }) => job_id,
        other => {
            return reply_failure(json, &[], other, || {
                crate::t!("cli-commands-init-unexpected-starting", what = what)
            })
        }
    };
    follow_job(&job_id, json, what, &mut interrupts).await
}

/// Follow a job that is already running to the end, as [`follow`] does.
pub(crate) async fn follow_started(job_id: &yerd_ipc::JobId, json: bool, what: &str) -> ExitCode {
    let mut interrupts = ctrl_c_presses().await;
    follow_job(job_id, json, what, &mut interrupts).await
}

async fn follow_job(
    job_id: &yerd_ipc::JobId,
    json: bool,
    what: &str,
    interrupts: &mut UnboundedReceiver<()>,
) -> ExitCode {
    let mut cursor = 0u64;
    let mut collected: Vec<String> = Vec::new();
    let mut last_line: Option<String> = None;
    let mut cancel_sent = false;
    loop {
        let poll = Request::JobStatus {
            job_id: job_id.clone(),
            cursor,
        };
        let Some(reply) = interruptible(transport::exchange(&poll), interrupts).await else {
            if !request_cancel(job_id, what, &mut cancel_sent, interrupts).await {
                return ExitCode::from(130);
            }
            continue;
        };
        let (state, log, next_cursor, error) = match reply {
            Ok(Response::JobProgress {
                state,
                log,
                next_cursor,
                error,
                ..
            }) => (state, log, next_cursor, error),
            other => {
                return reply_failure(json, &collected, other, || {
                    crate::t!("cli-commands-init-unexpected-polling", what = what)
                })
            }
        };
        cursor = next_cursor;
        record_log(json, log, &mut collected, &mut last_line);
        if state == JobState::Running {
            if !wait_before_next_poll(job_id, what, &mut cancel_sent, interrupts).await {
                return ExitCode::from(130);
            }
            continue;
        }
        return report_job_end(
            json,
            state,
            &collected,
            error.as_deref(),
            last_line.as_deref(),
            what,
        );
    }
}

/// The exit for a start or poll reply that is not the expected one: a daemon
/// error exits `1`, any other reply `74`, and a transport failure its own code.
fn reply_failure(
    json: bool,
    collected: &[String],
    reply: Result<Response, crate::ClientError>,
    unexpected: impl FnOnce() -> String,
) -> ExitCode {
    match reply {
        Ok(Response::Error { message, .. }) => fail(json, collected, &message, 1),
        Ok(_) => fail(json, collected, &unexpected(), 74),
        Err(e) => fail(json, collected, &e.user_message(), transport_code(&e)),
    }
}

fn record_log(
    json: bool,
    log: Vec<String>,
    collected: &mut Vec<String>,
    last_line: &mut Option<String>,
) {
    if json {
        collected.extend(log);
        return;
    }
    for line in &log {
        println!("{line}");
    }
    if let Some(line) = log.last() {
        *last_line = Some(line.clone());
    }
}

/// Sleep before the next poll. `false` when a Ctrl-C during the pause should
/// exit `130` (see [`request_cancel`]).
async fn wait_before_next_poll(
    job_id: &yerd_ipc::JobId,
    what: &str,
    cancel_sent: &mut bool,
    interrupts: &mut UnboundedReceiver<()>,
) -> bool {
    let pause = tokio::time::sleep(Duration::from_millis(400));
    interruptible(pause, interrupts).await.is_some()
        || request_cancel(job_id, what, cancel_sent, interrupts).await
}

fn report_job_end(
    json: bool,
    state: JobState,
    collected: &[String],
    error: Option<&str>,
    last_line: Option<&str>,
    what: &str,
) -> ExitCode {
    if json {
        println!("{}", summary_json(state, collected, error));
    } else if let Some(e) = error {
        if !already_logged(last_line, e) {
            eprintln!("yerd: {e}");
        }
    } else if state == JobState::Cancelled {
        eprintln!(
            "yerd: {}",
            crate::t!("cli-commands-init-job-cancelled", what = what)
        );
    }
    if state == JobState::Succeeded {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// Every Ctrl-C press from now on, one message each. The channel closes if
/// the handler can't be installed, which [`interruptible`] treats as a press.
/// The yield lets the listener (on the CLI's current-thread runtime) reach
/// `ctrl_c()`, which installs the handler, before this returns.
async fn ctrl_c_presses() -> UnboundedReceiver<()> {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    tokio::spawn(async move {
        while tokio::signal::ctrl_c().await.is_ok() {
            if tx.send(()).is_err() {
                break;
            }
        }
    });
    tokio::task::yield_now().await;
    rx
}

/// `work`'s output, or `None` when a Ctrl-C arrives (or the press channel
/// closes) first. A finished `work` wins over a pending press, which stays
/// queued for the next wait.
async fn interruptible<T>(
    work: impl Future<Output = T>,
    interrupts: &mut UnboundedReceiver<()>,
) -> Option<T> {
    tokio::select! {
        biased;
        value = work => Some(value),
        _ = interrupts.recv() => None,
    }
}

/// Handle a Ctrl-C: the first sends `JobCancel` and returns `true` to keep
/// following, reporting a refused or failed cancel; a repeat, or a new Ctrl-C
/// while the cancel is in flight, returns `false` so the caller exits `130`.
/// Presses already queued when the cancel starts count as the same press.
async fn request_cancel(
    job_id: &yerd_ipc::JobId,
    what: &str,
    cancel_sent: &mut bool,
    interrupts: &mut UnboundedReceiver<()>,
) -> bool {
    if *cancel_sent {
        return false;
    }
    *cancel_sent = true;
    while interrupts.try_recv().is_ok() {}
    eprintln!(
        "yerd: {}",
        crate::t!("cli-commands-init-cancelling", what = what)
    );
    let cancel = Request::JobCancel {
        job_id: job_id.clone(),
    };
    let Some(reply) = interruptible(transport::exchange(&cancel), interrupts).await else {
        return false;
    };
    if let Some(problem) = cancel_problem(reply) {
        eprintln!(
            "yerd: {}",
            crate::t!(
                "cli-commands-init-cancel-failed",
                what = what,
                problem = problem
            )
        );
    }
    true
}

/// Why a `JobCancel` didn't go through, or `None` when the daemon accepted it.
fn cancel_problem(reply: Result<Response, crate::ClientError>) -> Option<String> {
    match reply {
        Ok(Response::Ok) => None,
        Ok(Response::Error { message, .. }) => Some(message),
        Ok(_) => Some(crate::t!("cli-commands-init-unexpected-response")),
        Err(e) => Some(e.user_message()),
    }
}

/// Whether the job log's last line already reported `error`, as jobs push
/// `error: <message>` before they fail, so it isn't printed twice.
fn already_logged(last_line: Option<&str>, error: &str) -> bool {
    last_line.and_then(|l| l.strip_prefix("error: ")) == Some(error)
}

/// The `--json` summary of a finished apply job.
#[must_use]
pub fn summary_json(state: JobState, log: &[String], error: Option<&str>) -> String {
    serde_json::json!({ "state": state, "log": log, "error": error }).to_string()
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
    use std::collections::VecDeque;

    #[derive(Default)]
    struct Scripted {
        answers: VecDeque<&'static str>,
        asked: Vec<String>,
        said: Vec<String>,
    }

    impl Scripted {
        fn new(answers: &[&'static str]) -> Self {
            Self {
                answers: answers.iter().copied().collect(),
                ..Self::default()
            }
        }

        fn next(&mut self) -> io::Result<&'static str> {
            self.answers
                .pop_front()
                .ok_or_else(|| io::Error::from(io::ErrorKind::UnexpectedEof))
        }
    }

    impl Prompter for Scripted {
        fn ask(&mut self, label: &str, _default: &str) -> io::Result<String> {
            self.asked.push(label.to_owned());
            self.next().map(str::to_owned)
        }

        fn confirm(&mut self, label: &str, default: bool) -> io::Result<bool> {
            self.asked.push(label.to_owned());
            Ok(match self.next()? {
                "" => default,
                answer => answer == "y",
            })
        }

        fn say(&mut self, text: &str) -> io::Result<()> {
            self.said.push(text.to_owned());
            Ok(())
        }
    }

    fn draft() -> ProjectFile {
        ProjectFile::from_toml(
            "name = \"acme\"\nphp = \"8.3\"\nsecure = false\n\n[headers]\nX-A = \"1\"\n",
        )
        .unwrap()
    }

    fn run_wizard(answers: &[&'static str], note: Option<&str>) -> (Option<String>, Scripted) {
        let mut p = Scripted::new(answers);
        let out = wizard(&mut p, draft(), note, None).unwrap();
        (out.map(|r| r.contents), p)
    }

    #[test]
    fn accepting_every_default_renders_the_draft() {
        let (contents, _) = run_wizard(&["", "", "", "", "", "", "", ""], None);
        assert_eq!(contents.unwrap(), draft().to_toml());
    }

    #[test]
    fn invalid_answers_are_asked_again() {
        let (contents, p) = run_wizard(&["", "banana", "8.4", "", "", "", "", "", ""], None);
        let contents = contents.unwrap();
        assert!(contents.contains("php = \"8.4\""), "{contents}");
        assert_eq!(p.asked.iter().filter(|l| *l == "PHP version").count(), 2);
        assert!(p.said.iter().any(|s| s.contains("banana")), "{:?}", p.said);
    }

    #[test]
    fn answers_build_the_file() {
        let (contents, p) = run_wizard(
            &[
                "Shop",
                "8.4",
                "y",
                "22",
                "mysql@8.4, redis",
                "admin.shop, *.shop",
                "Redis",
                "y",
            ],
            Some("an .nvmrc pins Node 20"),
        );
        let file = ProjectFile::from_toml(&contents.unwrap()).unwrap();
        assert_eq!(file.name.as_deref(), Some("shop"));
        assert_eq!(file.secure, Some(true));
        assert_eq!(file.node.as_deref(), Some("22"));
        assert_eq!(file.services["mysql"], "8.4");
        assert_eq!(file.services["redis"], "*");
        assert_eq!(file.domains.len(), 2);
        assert_eq!(file.extensions, vec!["redis".to_owned()]);
        assert_eq!(file.headers.len(), 1);
        assert!(p.said.contains(&"an .nvmrc pins Node 20".to_owned()));
    }

    #[test]
    fn blank_node_omits_the_key_and_none_clears_it() {
        let (contents, _) = run_wizard(&["", "", "", "", "", "", "", ""], None);
        assert!(!contents.unwrap().contains("node ="));

        let mut p = Scripted::new(&["", "", "", "none", "", "", "", ""]);
        let mut with_node = draft();
        with_node.node = Some("22".to_owned());
        let contents = wizard(&mut p, with_node, None, None)
            .unwrap()
            .unwrap()
            .contents;
        assert!(!contents.contains("node ="), "{contents}");
    }

    #[test]
    fn unknown_service_is_asked_again() {
        let (contents, p) = run_wizard(&["", "", "", "", "couchdb", "redis@7", "", "", ""], None);
        assert!(contents.unwrap().contains("redis = \"7\""));
        assert_eq!(
            p.asked.iter().filter(|l| l.starts_with("Services")).count(),
            2
        );
    }

    #[test]
    fn declining_builds_no_request() {
        let (contents, _) = run_wizard(&["", "", "", "", "", "", "", "n"], None);
        assert_eq!(contents, None);
    }

    #[test]
    fn end_of_input_aborts() {
        let mut p = Scripted::new(&["", ""]);
        let err = wizard(&mut p, draft(), None, None).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::UnexpectedEof);
    }

    #[test]
    fn service_lists_round_trip() {
        let cases: &[(&str, &[(&str, &str)])] = &[
            ("", &[]),
            ("none", &[]),
            ("mysql@8.4", &[("mysql", "8.4")]),
            ("mongodb@7", &[("mongodb", "7")]),
            ("clickhouse@26.8", &[("clickhouse", "26.8")]),
            ("elasticsearch@9", &[("elasticsearch", "9")]),
            (
                " Redis , postgres@17 ",
                &[("postgres", "17"), ("redis", "*")],
            ),
        ];
        for (input, want) in cases {
            let got = parse_services(input).unwrap();
            let want: BTreeMap<String, String> = want
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect();
            assert_eq!(got, want, "{input:?}");
        }
        assert!(parse_services("redis, redis@7").is_err());
        let services = parse_services("mysql@8.4, redis").unwrap();
        assert_eq!(render_services(&services), "mysql@8.4, redis");
    }

    #[test]
    fn wizard_result_maps_to_an_apply_request() {
        let req = WizardResult {
            contents: "php = \"8.4\"\n".to_owned(),
        }
        .into_request(PathBuf::from("/p/acme"));
        assert_eq!(
            req,
            Request::ApplyProjectConfig {
                path: PathBuf::from("/p/acme"),
                contents: Some("php = \"8.4\"\n".to_owned()),
                trust_processes: None,
            }
        );
    }

    #[tokio::test]
    async fn interruptible_returns_the_work_or_stops_on_a_press() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        assert_eq!(interruptible(async { 7 }, &mut rx).await, Some(7));

        tx.send(()).unwrap();
        assert_eq!(
            interruptible(std::future::pending::<u8>(), &mut rx).await,
            None
        );

        drop(tx);
        assert_eq!(
            interruptible(std::future::pending::<u8>(), &mut rx).await,
            None
        );
    }

    #[tokio::test]
    async fn a_finished_request_wins_over_a_queued_press() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        tx.send(()).unwrap();
        assert_eq!(interruptible(async { 7 }, &mut rx).await, Some(7));
        assert_eq!(rx.try_recv(), Ok(()));
    }

    #[test]
    fn cancel_problem_reports_refused_and_failed_cancels() {
        let cases: Vec<(Result<Response, crate::ClientError>, Option<&str>)> = vec![
            (Ok(Response::Ok), None),
            (
                Ok(Response::Error {
                    code: yerd_ipc::ErrorCode::NotFound,
                    message: "no such job".to_owned(),
                }),
                Some("no such job"),
            ),
            (Ok(Response::Pong), Some("unexpected response")),
            (
                Err(crate::ClientError::DaemonUnreachable("refused".to_owned())),
                Some("daemon not running"),
            ),
        ];
        for (reply, want) in cases {
            let got = cancel_problem(reply);
            match want {
                None => assert_eq!(got, None),
                Some(want) => assert!(got.as_deref().is_some_and(|g| g.contains(want)), "{got:?}"),
            }
        }
    }

    #[tokio::test]
    async fn a_repeat_interrupt_stops_following_without_another_cancel() {
        let (_tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut cancel_sent = true;
        let job_id: yerd_ipc::JobId = "job-1".to_owned();
        assert!(!request_cancel(&job_id, "create", &mut cancel_sent, &mut rx).await);
        assert!(cancel_sent);
    }

    #[test]
    fn already_logged_matches_only_the_jobs_own_error_line() {
        let cases: &[(Option<&str>, &str, bool)] = &[
            (Some("error: boom"), "boom", true),
            (Some("error: boom"), "other", false),
            (Some("boom"), "boom", false),
            (None, "boom", false),
        ];
        for (last, error, want) in cases {
            assert_eq!(already_logged(*last, error), *want, "{last:?} {error}");
        }
    }

    #[test]
    fn failure_output_prints_one_json_object_only_in_json_mode() {
        let collected = vec!["applied: linked acme".to_owned()];
        let cases: &[(bool, &[String], Option<&str>)] = &[
            (false, &collected, None),
            (
                true,
                &[],
                Some(r#"{"error":"boom","log":[],"state":"failed"}"#),
            ),
            (
                true,
                &collected,
                Some(r#"{"error":"boom","log":["applied: linked acme"],"state":"failed"}"#),
            ),
        ];
        for (json, log, want) in cases {
            let (stdout, stderr) = failure_output(*json, log, "boom");
            assert_eq!(stderr, "yerd: boom");
            let got = stdout.map(|s| serde_json::from_str::<serde_json::Value>(&s).unwrap());
            let want = want.map(|s| serde_json::from_str::<serde_json::Value>(s).unwrap());
            assert_eq!(got, want, "json={json}");
        }
    }

    #[test]
    fn summary_json_shape() {
        let json = summary_json(JobState::Failed, &["failed: x".to_owned()], Some("1 item"));
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["state"], "failed");
        assert_eq!(value["log"][0], "failed: x");
        assert_eq!(value["error"], "1 item");
    }

    #[test]
    fn extra_domains_with_the_tld_are_asked_again() {
        let mut p = Scripted::new(&["", "", "", "", "", "admin.acme.test", "admin.acme", "", ""]);
        let contents = wizard(&mut p, draft(), None, Some("test"))
            .unwrap()
            .unwrap()
            .contents;
        assert!(
            contents.contains("domains = [\"admin.acme\"]"),
            "{contents}"
        );
        assert_eq!(
            p.asked
                .iter()
                .filter(|l| l.starts_with("Extra domains"))
                .count(),
            2
        );
        assert!(
            p.said.iter().any(|s| s.contains("already ends in .test")),
            "{:?}",
            p.said
        );
    }

    fn spec(name: &str, command: &str) -> SiteProcessSpec {
        SiteProcessSpec {
            name: name.to_owned(),
            command: command.to_owned(),
            cwd: None,
            kind: yerd_ipc::types::ProcessKind::Daemon,
            mode: yerd_ipc::types::ProcessMode::OnRequest,
            readiness: None,
            stop_signal: yerd_ipc::types::StopSignal::Term,
            stop_grace_secs: None,
        }
    }

    fn info(processes: Vec<SiteProcessSpec>, trusted: bool) -> DraftInfo {
        DraftInfo {
            file: PathBuf::from("/p/.yerd.toml"),
            exists: true,
            site: None,
            contents: String::new(),
            processes,
            processes_digest: Some("sha256:abc".to_owned()),
            processes_trusted: trusted,
        }
    }

    #[test]
    fn confirm_processes_shows_every_command_in_full() {
        let long = format!("php artisan {}", "x".repeat(300));
        let mut migrate = spec("migrate", "php artisan migrate --force");
        migrate.kind = yerd_ipc::types::ProcessKind::Run;
        migrate.cwd = Some("backend".to_owned());
        let draft = info(vec![migrate, spec("long", &long)], false);
        let mut p = Scripted::new(&["y"]);
        let got = confirm_processes(&mut p, &draft, true).unwrap();
        assert_eq!(got.as_deref(), Some("sha256:abc"));
        assert!(
            p.said
                .contains(&"    php artisan migrate --force".to_owned()),
            "{:?}",
            p.said
        );
        assert!(p.said.contains(&format!("    {long}")), "{:?}", p.said);
        assert!(
            p.said
                .contains(&"  migrate (run, on_request, in backend)".to_owned()),
            "{:?}",
            p.said
        );
        assert!(
            p.said
                .contains(&"  long (daemon, on_request, in the site root)".to_owned()),
            "{:?}",
            p.said
        );
        assert_eq!(
            p.asked,
            vec!["Allow these commands to run for this site?".to_owned()]
        );
    }

    #[test]
    fn confirm_processes_returns_none_without_consent() {
        let cases: Vec<(DraftInfo, bool, &[&'static str], bool)> = vec![
            (
                info(vec![spec("vite", "npm run dev")], false),
                true,
                &["n"],
                true,
            ),
            (
                info(vec![spec("vite", "npm run dev")], false),
                true,
                &[""],
                true,
            ),
            (
                info(vec![spec("vite", "npm run dev")], false),
                false,
                &[],
                false,
            ),
            (
                info(vec![spec("vite", "npm run dev")], true),
                true,
                &[],
                false,
            ),
            (info(vec![], false), true, &[], false),
        ];
        for (draft, interactive, answers, prompted) in cases {
            let mut p = Scripted::new(answers);
            let got = confirm_processes(&mut p, &draft, interactive).unwrap();
            assert_eq!(got, None, "{draft:?} interactive={interactive}");
            assert_eq!(!p.asked.is_empty(), prompted, "{draft:?}");
            assert_eq!(!p.said.is_empty(), prompted, "{draft:?}");
        }
    }

    #[test]
    fn confirm_processes_end_of_input_aborts() {
        let mut p = Scripted::new(&[]);
        let draft = info(vec![spec("vite", "npm run dev")], false);
        let err = confirm_processes(&mut p, &draft, true).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::UnexpectedEof);
    }

    #[test]
    fn draft_reply_maps_each_failure_to_a_message_and_exit_code() {
        let ok = draft_reply(Ok(Response::ProjectConfig {
            file: PathBuf::from("/p/.yerd.toml"),
            exists: true,
            site: Some("acme".to_owned()),
            name: None,
            contents: "php = \"8.4\"\n".to_owned(),
            project_processes: Box::new(yerd_ipc::ProjectProcesses {
                processes: vec![spec("vite", "npm run dev")],
                processes_digest: Some("sha256:abc".to_owned()),
                processes_trusted: true,
            }),
        }));
        assert_eq!(
            ok,
            Ok(DraftInfo {
                file: PathBuf::from("/p/.yerd.toml"),
                exists: true,
                site: Some("acme".to_owned()),
                contents: "php = \"8.4\"\n".to_owned(),
                processes: vec![spec("vite", "npm run dev")],
                processes_digest: Some("sha256:abc".to_owned()),
                processes_trusted: true,
            })
        );
        let cases: Vec<(Result<Response, crate::ClientError>, &str, u8)> = vec![
            (
                Ok(Response::Error {
                    code: yerd_ipc::ErrorCode::ProjectFileInvalid,
                    message: "bad key".to_owned(),
                }),
                "bad key",
                1,
            ),
            (
                Ok(Response::Error {
                    code: yerd_ipc::ErrorCode::NotFound,
                    message: "no such dir".to_owned(),
                }),
                "no such dir",
                1,
            ),
            (Ok(Response::Ok), "unexpected response", 74),
            (
                Err(crate::ClientError::DaemonUnreachable("refused".to_owned())),
                "daemon not running",
                69,
            ),
            (Err(crate::ClientError::Usage("odd".to_owned())), "odd", 74),
        ];
        for (reply, want_message, want_code) in cases {
            let (message, code) = draft_reply(reply).unwrap_err();
            assert!(message.contains(want_message), "{message}");
            assert_eq!(code, want_code, "{message}");
            let (stdout, _) = failure_output(true, &[], &message);
            let value: serde_json::Value = serde_json::from_str(&stdout.unwrap()).unwrap();
            assert_eq!(value["state"], "failed");
            assert_eq!(value["error"], message.as_str());
        }
    }

    #[test]
    fn export_request_names_the_site_or_refuses() {
        let mut draft = info(vec![], false);
        let dir = PathBuf::from("/p/acme");
        let (message, code) = export_request(&draft, dir.clone()).unwrap_err();
        assert_eq!(code, 1);
        assert!(message.contains("no site"), "{message}");
        draft.site = Some("acme".to_owned());
        assert_eq!(
            export_request(&draft, dir.clone()),
            Ok(Request::ExportProjectConfig {
                site: "acme".to_owned(),
                dir: Some(dir),
            })
        );
    }

    fn import_preview(
        tool: Option<MigrationTool>,
        processes: Vec<SiteProcessSpec>,
    ) -> ImportPreview {
        let digest = (!processes.is_empty()).then(|| "sha256:aa".to_owned());
        ImportPreview {
            file: PathBuf::from("/p/acme/.yerd.toml"),
            detected: vec![MigrationTool::Herd, MigrationTool::Lerd],
            tool,
            contents: Some("php = \"8.3\"\n".into()),
            unmapped: vec![MigrationNote {
                setting: "integrations".into(),
                value: String::new(),
                reason: "no key".into(),
            }],
            processes: yerd_ipc::ProjectProcesses {
                processes,
                processes_digest: digest,
                processes_trusted: false,
            },
        }
    }

    #[test]
    fn one_tool_accepted_imports_its_contents() {
        let mut p = Scripted::new(&[""]);
        let preview = import_preview(Some(MigrationTool::Herd), vec![]);
        let chosen = offer_import(&mut p, &preview).unwrap();
        assert_eq!(chosen, Some(("php = \"8.3\"\n".to_owned(), None)));
        assert!(
            p.said.iter().any(|l| l.contains("php = \"8.3\"")),
            "{:?}",
            p.said
        );
        assert!(p.said.iter().any(|l| l.contains("integrations: no key")));
    }

    #[test]
    fn two_tools_pick_the_second() {
        let mut p = Scripted::new(&["9", "2"]);
        let tool = pick_tool(&mut p, &[MigrationTool::Herd, MigrationTool::Lerd]).unwrap();
        assert_eq!(tool, MigrationTool::Lerd);
        assert_eq!(p.asked.len(), 2);
        assert!(p.said.iter().any(|l| l.contains("2) Lerd")), "{:?}", p.said);
        let mut p = Scripted::new(&[""]);
        let tool = pick_tool(&mut p, &[MigrationTool::Herd, MigrationTool::Lerd]).unwrap();
        assert_eq!(tool, MigrationTool::Herd);
    }

    #[test]
    fn declining_the_import_falls_through_to_the_wizard() {
        let mut p = Scripted::new(&["n"]);
        let preview = import_preview(Some(MigrationTool::Herd), vec![spec("vite", "npm run dev")]);
        assert_eq!(offer_import(&mut p, &preview).unwrap(), None);
        assert!(
            !p.said.iter().any(|l| l.contains("npm run dev")),
            "{:?}",
            p.said
        );
        let mut p = Scripted::new(&[]);
        assert_eq!(
            offer_import(&mut p, &import_preview(None, vec![])).unwrap(),
            None
        );
    }

    #[test]
    fn notes_without_contents_offer_no_write() {
        let mut preview = import_preview(Some(MigrationTool::Herd), vec![]);
        preview.contents = None;
        let mut p = Scripted::new(&[]);
        assert_eq!(offer_import(&mut p, &preview).unwrap(), None);
        assert!(
            p.said.iter().any(|l| l.contains("integrations: no key")),
            "{:?}",
            p.said
        );
        assert!(!p.said.iter().any(|l| l.contains("php =")), "{:?}", p.said);
    }

    #[test]
    fn processes_are_shown_and_confirmed_only_on_yes() {
        let preview = import_preview(Some(MigrationTool::Herd), vec![spec("vite", "npm run dev")]);
        let mut p = Scripted::new(&["", "y"]);
        let chosen = offer_import(&mut p, &preview).unwrap().unwrap();
        assert_eq!(chosen.1.as_deref(), Some("sha256:aa"));
        assert!(
            p.said.iter().any(|l| l.contains("npm run dev")),
            "{:?}",
            p.said
        );
        let mut p = Scripted::new(&["", ""]);
        let chosen = offer_import(&mut p, &preview).unwrap().unwrap();
        assert_eq!(chosen.1, None);
    }

    #[test]
    fn picked_preview_reply_reports_failures() {
        let error = Ok(Response::Error {
            code: yerd_ipc::ErrorCode::Internal,
            message: "refused".into(),
        });
        assert_eq!(picked_preview_reply(error), Err(("refused".to_owned(), 1)));
        let down = Err(crate::ClientError::DaemonUnreachable("refused".into()));
        let (_, code) = picked_preview_reply(down).unwrap_err();
        assert_eq!(code, 69);
        let found = Ok(Response::MigrationPreview {
            file: PathBuf::from("/p/.yerd.toml"),
            project_file_exists: false,
            site: None,
            detected: vec![MigrationTool::Herd],
            tool: Some(MigrationTool::Herd),
            translation: Box::default(),
        });
        let preview = picked_preview_reply(found).unwrap().unwrap();
        assert_eq!(preview.tool, Some(MigrationTool::Herd));
    }

    #[test]
    fn preview_reply_ignores_errors_and_existing_files() {
        let error = Ok(Response::Error {
            code: yerd_ipc::ErrorCode::Internal,
            message: "unknown request".into(),
        });
        assert_eq!(preview_reply(error), None);
        let exists = Ok(Response::MigrationPreview {
            file: PathBuf::from("/p/.yerd.toml"),
            project_file_exists: true,
            site: None,
            detected: vec![MigrationTool::Herd],
            tool: None,
            translation: Box::default(),
        });
        assert_eq!(preview_reply(exists), None);
    }
}
