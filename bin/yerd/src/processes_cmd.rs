//! `yerd processes`: on-demand site processes.
//!
//! The mapping and rendering are pure and unit-tested; [`run`] is the thin
//! async edge. Most actions are one request, rendered by [`crate::map::render`].
//! Three need the current state first and are special-cased here: `list
//! <site>` and `settings <site>` with no flags (one `ListSiteProcesses`,
//! narrowed client-side) and `edit` (fetch the definition, apply the flags with
//! [`merge_edit`], send the full replacement).

use std::fmt::Write as _;
use std::process::ExitCode;
use std::str::FromStr;

use yerd_core::site_process::{
    ProcessKind, ProcessMode, Readiness, SiteProcess, SiteProcessDefaultField, StopSignal,
};
use yerd_ipc::{
    ProcessRunState, Request, Response, SiteProcessDefaults, SiteProcessPhase, SiteProcessSpec,
    SiteProcessesEntry,
};

use crate::cli::{ProcessKindArg, ProcessModeArg, ProcessOptions, ProcessesAction};
use crate::error::ClientError;
use crate::map::{self, Rendered};
use crate::transport;

/// A flag value that is either a concrete value or `default`, which clears an
/// override (or restores a built-in value) so the fallback applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrDefault<T> {
    /// An explicit value.
    Value(T),
    /// The keyword `default`.
    Default,
}

impl<T> OrDefault<T> {
    /// The explicit value, or `None` for `default`.
    pub fn value(self) -> Option<T> {
        match self {
            Self::Value(v) => Some(v),
            Self::Default => None,
        }
    }
}

/// One `--reset` argument of `yerd processes defaults`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResetArg {
    /// `--reset` with no value: every field.
    All,
    /// `--reset <field>`.
    Field(SiteProcessDefaultField),
}

fn is_default_keyword(s: &str) -> bool {
    s.trim().eq_ignore_ascii_case("default")
}

/// Parses a positive whole number, or `default`.
pub fn parse_count(s: &str) -> Result<OrDefault<u32>, String> {
    if is_default_keyword(s) {
        return Ok(OrDefault::Default);
    }
    match s.trim().parse::<u32>() {
        Ok(0) => Err(crate::t!("cli-commands-processes-must-be-positive")),
        Ok(n) => Ok(OrDefault::Value(n)),
        Err(_) => Err(crate::t!(
            "cli-commands-processes-not-a-count",
            value = format!("{s:?}")
        )),
    }
}

/// Parses `on`/`true`/`yes`, `off`/`false`/`no` (any case), or `default`.
pub fn parse_switch(s: &str) -> Result<OrDefault<bool>, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "on" | "true" | "yes" => Ok(OrDefault::Value(true)),
        "off" | "false" | "no" => Ok(OrDefault::Value(false)),
        "default" => Ok(OrDefault::Default),
        _ => Err(crate::t!(
            "cli-commands-processes-not-a-switch",
            value = format!("{s:?}")
        )),
    }
}

/// Parses a readiness check: `tcp:<port>`, `file:<path>`, `delay:<secs>`, or
/// `default` (no check: ready once still running after the global
/// `alive_secs`).
pub fn parse_ready(s: &str) -> Result<OrDefault<Readiness>, String> {
    if is_default_keyword(s) {
        return Ok(OrDefault::Default);
    }
    let usage = || {
        crate::t!(
            "cli-commands-processes-not-a-readiness",
            value = format!("{s:?}")
        )
    };
    let (kind, rest) = s.split_once(':').ok_or_else(usage)?;
    let readiness = match kind.trim().to_ascii_lowercase().as_str() {
        "tcp" => match rest.trim().parse::<u16>() {
            Ok(0) => return Err(crate::t!("cli-commands-processes-tcp-port-zero")),
            Ok(port) => Readiness::Tcp(port),
            Err(_) => {
                return Err(crate::t!(
                    "cli-commands-processes-not-a-tcp-port",
                    value = format!("{rest:?}")
                ))
            }
        },
        "file" if !rest.trim().is_empty() => Readiness::File(rest.trim().to_owned()),
        "file" => return Err(crate::t!("cli-commands-processes-file-needs-path")),
        "delay" => match rest.trim().parse::<u32>() {
            Ok(0) => return Err(crate::t!("cli-commands-processes-delay-zero")),
            Ok(secs) => Readiness::Delay(secs),
            Err(_) => {
                return Err(crate::t!(
                    "cli-commands-processes-not-seconds",
                    value = format!("{rest:?}")
                ))
            }
        },
        _ => return Err(usage()),
    };
    Ok(OrDefault::Value(readiness))
}

/// Parses a stop signal: `term`, `int` or `quit`, in any case, with an
/// optional `SIG` prefix.
pub fn parse_stop_signal(s: &str) -> Result<StopSignal, String> {
    StopSignal::from_str(s).map_err(|_| {
        crate::t!(
            "cli-commands-processes-not-a-signal",
            value = format!("{s:?}")
        )
    })
}

/// Parses a `--reset` value: `all` or one defaults field (`idle_minutes` or
/// `idle-minutes`).
pub fn parse_reset(s: &str) -> Result<ResetArg, String> {
    if s.trim().eq_ignore_ascii_case("all") {
        return Ok(ResetArg::All);
    }
    SiteProcessDefaultField::from_str(s)
        .map(ResetArg::Field)
        .map_err(|_| {
            let fields: Vec<&str> = SiteProcessDefaultField::ALL
                .iter()
                .map(|f| f.as_str())
                .collect();
            crate::t!(
                "cli-commands-processes-not-a-field",
                value = format!("{s:?}"),
                fields = fields.join(", ")
            )
        })
}

/// Map a `yerd processes <action>` to its (first) wire request, validating
/// names and definitions client-side for a clean usage error before any
/// connect. `list`, `settings` with no flags and `edit` all start with
/// `ListSiteProcesses`; [`run`] narrows the reply, or for `edit` follows it
/// with the `UpdateSiteProcess` built by [`edit_request`].
#[allow(clippy::too_many_lines)]
pub fn processes_request(action: &ProcessesAction) -> Result<Request, ClientError> {
    Ok(match action {
        ProcessesAction::List { site } => {
            if let Some(site) = site {
                map::validate_name(site)?;
            }
            Request::ListSiteProcesses
        }
        ProcessesAction::Start { site, name } => {
            validate_site_and_process(site, name.as_deref())?;
            Request::StartSiteProcesses {
                site: site.clone(),
                name: name.clone(),
                refuse_manual: false,
            }
        }
        ProcessesAction::Stop { site, name } => {
            validate_site_and_process(site, name.as_deref())?;
            Request::StopSiteProcesses {
                site: site.clone(),
                name: name.clone(),
            }
        }
        ProcessesAction::Restart { site, name } => {
            validate_site_and_process(site, Some(name))?;
            Request::RestartSiteProcess {
                site: site.clone(),
                name: name.clone(),
                refuse_manual: false,
            }
        }
        ProcessesAction::Logs { site, name, lines } => {
            validate_site_and_process(site, Some(name))?;
            Request::SiteProcessLogs {
                site: site.clone(),
                name: name.clone(),
                lines: *lines,
            }
        }
        ProcessesAction::Add {
            site,
            name,
            command,
            options,
        } => {
            map::validate_name(site)?;
            let process = spec_from_options(name, command, options);
            validate_spec(&process)?;
            Request::AddSiteProcess {
                site: site.clone(),
                process,
            }
        }
        ProcessesAction::Edit {
            site,
            name,
            new_name,
            command,
            no_cwd,
            options,
        } => {
            validate_site_and_process(site, Some(name))?;
            if new_name.is_none()
                && command.is_none()
                && !*no_cwd
                && *options == ProcessOptions::default()
            {
                return Err(ClientError::Usage(crate::t!(
                    "cli-commands-processes-nothing-to-change"
                )));
            }
            Request::ListSiteProcesses
        }
        ProcessesAction::Remove { site, name } => {
            validate_site_and_process(site, Some(name))?;
            Request::RemoveSiteProcess {
                site: site.clone(),
                name: name.clone(),
            }
        }
        ProcessesAction::Settings {
            site,
            idle_timeout,
            wake_on_shared,
        } => {
            map::validate_name(site)?;
            if idle_timeout.is_none() && wake_on_shared.is_none() {
                Request::ListSiteProcesses
            } else {
                Request::SetSiteProcessSettings {
                    site: site.clone(),
                    idle_timeout_minutes: idle_timeout.and_then(OrDefault::value),
                    wake_on_shared: wake_on_shared.and_then(OrDefault::value),
                    reset_idle_timeout: *idle_timeout == Some(OrDefault::Default),
                    reset_wake_on_shared: *wake_on_shared == Some(OrDefault::Default),
                }
            }
        }
        ProcessesAction::Defaults {
            idle_minutes,
            hold_secs,
            failure_cooldown_secs,
            run_timeout_secs,
            alive_secs,
            stop_grace_secs,
            log_max_mb,
            wake_on_shared,
            reset,
        } => defaults_request(
            [
                (SiteProcessDefaultField::IdleMinutes, *idle_minutes),
                (SiteProcessDefaultField::HoldSecs, *hold_secs),
                (
                    SiteProcessDefaultField::FailureCooldownSecs,
                    *failure_cooldown_secs,
                ),
                (SiteProcessDefaultField::RunTimeoutSecs, *run_timeout_secs),
                (SiteProcessDefaultField::AliveSecs, *alive_secs),
                (SiteProcessDefaultField::StopGraceSecs, *stop_grace_secs),
                (SiteProcessDefaultField::LogMaxMb, *log_max_mb),
            ],
            *wake_on_shared,
            reset,
        ),
    })
}

/// Map `yerd processes defaults`: no flags reads the defaults; otherwise every
/// `default` keyword and `--reset` becomes a reset field and every value is
/// sent as a patch.
fn defaults_request(
    numeric: [(SiteProcessDefaultField, Option<OrDefault<u32>>); 7],
    wake_on_shared: Option<OrDefault<bool>>,
    reset: &[ResetArg],
) -> Request {
    let mut fields: Vec<SiteProcessDefaultField> = Vec::new();
    for arg in reset {
        match arg {
            ResetArg::All => fields.extend(SiteProcessDefaultField::ALL),
            ResetArg::Field(field) => fields.push(*field),
        }
    }
    for (field, value) in numeric {
        if value == Some(OrDefault::Default) {
            fields.push(field);
        }
    }
    if wake_on_shared == Some(OrDefault::Default) {
        fields.push(SiteProcessDefaultField::WakeOnShared);
    }
    fields.sort();
    fields.dedup();
    let unchanged = fields.is_empty()
        && numeric.iter().all(|(_, value)| value.is_none())
        && wake_on_shared.is_none();
    if unchanged {
        return Request::GetSiteProcessDefaults;
    }
    let value_of = |wanted: SiteProcessDefaultField| {
        numeric
            .iter()
            .find(|(field, _)| *field == wanted)
            .and_then(|(_, value)| value.and_then(OrDefault::value))
    };
    Request::SetSiteProcessDefaults {
        idle_minutes: value_of(SiteProcessDefaultField::IdleMinutes),
        hold_secs: value_of(SiteProcessDefaultField::HoldSecs),
        failure_cooldown_secs: value_of(SiteProcessDefaultField::FailureCooldownSecs),
        run_timeout_secs: value_of(SiteProcessDefaultField::RunTimeoutSecs),
        alive_secs: value_of(SiteProcessDefaultField::AliveSecs),
        stop_grace_secs: value_of(SiteProcessDefaultField::StopGraceSecs),
        wake_on_shared: wake_on_shared.and_then(OrDefault::value),
        log_max_mb: value_of(SiteProcessDefaultField::LogMaxMb),
        reset: fields,
    }
}

fn validate_site_and_process(site: &str, process: Option<&str>) -> Result<(), ClientError> {
    map::validate_name(site)?;
    if let Some(name) = process {
        validate_process_name(name)?;
    }
    Ok(())
}

/// Checks a process name with the daemon's own rule by building a throwaway
/// definition around it.
fn validate_process_name(name: &str) -> Result<(), ClientError> {
    SiteProcess::new(
        name,
        "true",
        None,
        ProcessKind::Daemon,
        ProcessMode::OnRequest,
        None,
        StopSignal::Term,
        None,
    )
    .map(|_| ())
    .map_err(|e| {
        ClientError::Usage(crate::t!(
            "cli-commands-processes-invalid-name",
            name = format!("{name:?}"),
            error = e.to_string()
        ))
    })
}

/// Checks a whole definition with the daemon's own rules.
fn validate_spec(spec: &SiteProcessSpec) -> Result<(), ClientError> {
    SiteProcess::new(
        &spec.name,
        &spec.command,
        spec.cwd.as_deref(),
        spec.kind,
        spec.mode,
        spec.readiness.clone(),
        spec.stop_signal,
        spec.stop_grace_secs,
    )
    .map(|_| ())
    .map_err(|e| {
        ClientError::Usage(crate::t!(
            "cli-commands-processes-invalid-process",
            error = e.to_string()
        ))
    })
}

fn kind_of(arg: ProcessKindArg) -> ProcessKind {
    match arg {
        ProcessKindArg::Run => ProcessKind::Run,
        ProcessKindArg::Daemon => ProcessKind::Daemon,
    }
}

fn mode_of(arg: ProcessModeArg) -> ProcessMode {
    match arg {
        ProcessModeArg::OnRequest => ProcessMode::OnRequest,
        ProcessModeArg::Always => ProcessMode::Always,
        ProcessModeArg::Manual => ProcessMode::Manual,
    }
}

/// The definition `yerd processes add` sends: unset flags take the model's
/// defaults (`daemon`, `on_request`, `term`, no readiness check, the global
/// stop grace).
#[must_use]
pub fn spec_from_options(name: &str, command: &str, options: &ProcessOptions) -> SiteProcessSpec {
    SiteProcessSpec {
        name: name.to_owned(),
        command: command.to_owned(),
        cwd: trimmed_cwd(options),
        kind: options.kind.map(kind_of).unwrap_or_default(),
        mode: options.mode.map(mode_of).unwrap_or_default(),
        readiness: options.ready.clone().and_then(OrDefault::value),
        stop_signal: options.stop_signal.unwrap_or_default(),
        stop_grace_secs: options.stop_grace.and_then(OrDefault::value),
    }
}

/// `--cwd` without surrounding whitespace, as the app trims it.
fn trimmed_cwd(options: &ProcessOptions) -> Option<String> {
    options.cwd.as_deref().map(|dir| dir.trim().to_owned())
}

/// The flags of `yerd processes edit`.
#[derive(Debug, Clone, Copy)]
pub struct EditFlags<'a> {
    /// `--name`.
    pub new_name: Option<&'a str>,
    /// `--command`.
    pub command: Option<&'a str>,
    /// `--no-cwd`.
    pub no_cwd: bool,
    /// The shared definition flags.
    pub options: &'a ProcessOptions,
}

/// Applies the edit flags to the current definition. Switching to `--kind
/// run` without `--ready` drops the readiness check, since only a `daemon` may
/// carry one.
#[must_use]
pub fn merge_edit(current: &SiteProcessSpec, flags: EditFlags<'_>) -> SiteProcessSpec {
    let options = flags.options;
    let kind = options.kind.map_or(current.kind, kind_of);
    let readiness = match &options.ready {
        Some(ready) => ready.clone().value(),
        None if kind == ProcessKind::Run => None,
        None => current.readiness.clone(),
    };
    let cwd = if flags.no_cwd {
        None
    } else {
        trimmed_cwd(options).or_else(|| current.cwd.clone())
    };
    SiteProcessSpec {
        name: flags.new_name.unwrap_or(&current.name).to_owned(),
        command: flags.command.unwrap_or(&current.command).to_owned(),
        cwd,
        kind,
        mode: options.mode.map_or(current.mode, mode_of),
        readiness,
        stop_signal: options.stop_signal.unwrap_or(current.stop_signal),
        stop_grace_secs: match options.stop_grace {
            Some(grace) => grace.value(),
            None => current.stop_grace_secs,
        },
    }
}

/// Builds the `UpdateSiteProcess` for `yerd processes edit` from the daemon's
/// current listing. An unknown site or process renders as a `NotFound` error;
/// a merged definition the model rejects is a usage error.
pub fn edit_request(
    sites: &[SiteProcessesEntry],
    site: &str,
    name: &str,
    flags: EditFlags<'_>,
) -> Result<Request, Rendered> {
    let site_lc = site.to_ascii_lowercase();
    let current = sites
        .iter()
        .find(|entry| entry.site == site_lc)
        .and_then(|entry| entry.processes.iter().find(|p| p.spec.name == name))
        .ok_or_else(|| Rendered {
            stdout: String::new(),
            stderr: format!(
                "error (NotFound): {}",
                crate::t!(
                    "cli-commands-processes-no-such-process",
                    site = &site_lc,
                    name = name
                )
            ),
            code: 1,
        })?;
    let process = merge_edit(&current.spec, flags);
    validate_spec(&process).map_err(|e| Rendered {
        stdout: String::new(),
        stderr: format!("yerd: {}", e.user_message()),
        code: 2,
    })?;
    Ok(Request::UpdateSiteProcess {
        site: site_lc,
        name: name.to_owned(),
        process,
    })
}

/// Render `yerd processes list [site]` (and `settings <site>` with no flags).
/// With `filter`, only that site is shown; the JSON form keeps the
/// `site_processes` envelope so filtered and unfiltered output share a shape.
#[must_use]
pub fn render_site_processes(
    sites: &[SiteProcessesEntry],
    filter: Option<&str>,
    json: bool,
) -> Rendered {
    if json {
        let selected = select_sites(sites, filter).into_iter().cloned().collect();
        return map::render(&Response::SiteProcesses { sites: selected }, true);
    }
    Rendered {
        stdout: format_site_processes(sites, filter),
        stderr: String::new(),
        code: 0,
    }
}

fn select_sites<'a>(
    sites: &'a [SiteProcessesEntry],
    filter: Option<&str>,
) -> Vec<&'a SiteProcessesEntry> {
    match filter {
        Some(f) => {
            let f = f.to_ascii_lowercase();
            sites.iter().filter(|s| s.site == f).collect()
        }
        None => sites.iter().collect(),
    }
}

/// The human `yerd processes list`: per site, a header with its phase and
/// settings, then a table with the full command line last so it is never
/// truncated, and an indented detail line for anything beyond the defaults.
#[must_use]
pub fn format_site_processes(sites: &[SiteProcessesEntry], filter: Option<&str>) -> String {
    let selected = select_sites(sites, filter);
    if selected.is_empty() {
        return match filter {
            Some(site) => crate::t!(
                "cli-commands-processes-none-for-site",
                site = site.to_ascii_lowercase()
            ),
            None => crate::t!("cli-commands-processes-none"),
        };
    }
    let mut out = String::new();
    for (i, entry) in selected.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        format_site(&mut out, entry);
    }
    out.trim_end().to_owned()
}

fn origin_label<T>(override_value: Option<T>) -> String {
    if override_value.is_some() {
        crate::t!("cli-commands-processes-origin-site")
    } else {
        crate::t!("cli-commands-processes-origin-default")
    }
}

fn format_site(out: &mut String, entry: &SiteProcessesEntry) {
    let wake = if entry.wake_on_shared {
        crate::t!("cli-commands-processes-on")
    } else {
        crate::t!("cli-commands-processes-off")
    };
    let _ = writeln!(
        out,
        "{}",
        crate::t!(
            "cli-commands-processes-site-header",
            site = &entry.site,
            phase = phase_label(entry.phase),
            minutes = entry.idle_timeout_minutes.to_string(),
            idle_origin = origin_label(entry.idle_timeout_override),
            wake = wake,
            wake_origin = origin_label(entry.wake_on_shared_override)
        )
    );
    if let Some(error) = entry
        .last_error
        .as_ref()
        .filter(|_| entry.phase == SiteProcessPhase::Failed)
    {
        let _ = writeln!(
            out,
            "  {}",
            crate::t!("cli-commands-processes-error", error = error)
        );
    }
    if entry.processes.is_empty() {
        let _ = writeln!(
            out,
            "  {}",
            crate::t!("cli-commands-processes-none-defined")
        );
        return;
    }
    let header = [
        crate::t!("cli-commands-processes-col-name"),
        crate::t!("cli-commands-processes-col-kind"),
        crate::t!("cli-commands-processes-col-mode"),
        crate::t!("cli-commands-processes-col-state"),
        crate::t!("cli-commands-processes-col-pid"),
        crate::t!("cli-commands-processes-col-command"),
    ];
    let rows: Vec<[String; 6]> = entry
        .processes
        .iter()
        .map(|p| {
            [
                p.spec.name.clone(),
                p.spec.kind.as_str().to_owned(),
                p.spec.mode.as_str().to_owned(),
                state_label(p.state),
                p.pid.map_or_else(|| "-".to_owned(), |pid| pid.to_string()),
                p.spec.command.clone(),
            ]
        })
        .collect();
    let mut widths = header.clone().map(|h| h.chars().count());
    for row in &rows {
        for (width, cell) in widths.iter_mut().zip(row.iter()) {
            *width = (*width).max(cell.chars().count());
        }
    }
    write_row(out, &header, &widths);
    for (row, process) in rows.iter().zip(entry.processes.iter()) {
        write_row(out, row, &widths);
        let details = process_details(process);
        if !details.is_empty() {
            let _ = writeln!(out, "    {}", details.join(", "));
        }
        if let Some(error) = &process.last_error {
            let _ = writeln!(
                out,
                "    {}",
                crate::t!("cli-commands-processes-error", error = error)
            );
        }
    }
}

fn write_row(out: &mut String, cells: &[String; 6], widths: &[usize; 6]) {
    let mut line = String::from("  ");
    let last = cells.len().saturating_sub(1);
    for (i, (cell, width)) in cells.iter().zip(widths.iter()).enumerate() {
        if i == last {
            line.push_str(cell);
        } else {
            let _ = write!(line, "{cell:<width$}  ");
        }
    }
    let _ = writeln!(out, "{}", line.trim_end());
}

fn process_details(p: &yerd_ipc::SiteProcessStatus) -> Vec<String> {
    let mut details = Vec::new();
    if let Some(ready) = &p.spec.readiness {
        details.push(crate::t!(
            "cli-commands-processes-detail-ready",
            ready = format_ready(ready)
        ));
    }
    if let Some(cwd) = &p.spec.cwd {
        details.push(crate::t!("cli-commands-processes-detail-cwd", cwd = cwd));
    }
    if p.spec.stop_signal != StopSignal::default() || p.spec.stop_grace_secs.is_some() {
        details.push(crate::t!(
            "cli-commands-processes-detail-stop",
            signal = p.spec.stop_signal.as_str(),
            secs = p.stop_grace_secs.to_string()
        ));
    }
    if p.restarts > 0 {
        details.push(crate::t!(
            "cli-commands-processes-detail-restarts",
            count = p.restarts.to_string()
        ));
    }
    if let Some(code) = p.exit_code {
        details.push(crate::t!(
            "cli-commands-processes-detail-exit-code",
            code = code.to_string()
        ));
    }
    details
}

/// The `--ready` spelling of a readiness check.
#[must_use]
pub fn format_ready(ready: &Readiness) -> String {
    match ready {
        Readiness::Tcp(port) => format!("tcp:{port}"),
        Readiness::File(path) => format!("file:{path}"),
        Readiness::Delay(secs) => format!("delay:{secs}"),
    }
}

fn phase_label(phase: SiteProcessPhase) -> String {
    match phase {
        SiteProcessPhase::Cold => crate::t!("cli-commands-processes-phase-cold"),
        SiteProcessPhase::WarmingUp => crate::t!("cli-commands-processes-phase-warming-up"),
        SiteProcessPhase::Ready => crate::t!("cli-commands-processes-phase-ready"),
        SiteProcessPhase::Failed => crate::t!("cli-commands-processes-phase-failed"),
        SiteProcessPhase::Stopping => crate::t!("cli-commands-processes-phase-stopping"),
    }
}

fn state_label(state: ProcessRunState) -> String {
    match state {
        ProcessRunState::Stopped => crate::t!("cli-commands-processes-state-stopped"),
        ProcessRunState::Starting => crate::t!("cli-commands-processes-state-starting"),
        ProcessRunState::Running => crate::t!("cli-commands-processes-state-running"),
        ProcessRunState::Exited => crate::t!("cli-commands-processes-state-exited"),
        ProcessRunState::Failed => crate::t!("cli-commands-processes-state-failed"),
        ProcessRunState::Stopping => crate::t!("cli-commands-processes-state-stopping"),
    }
}

/// The human `yerd processes defaults`: one row per field, marking whether it
/// holds its built-in value.
#[must_use]
pub fn format_defaults(defaults: &SiteProcessDefaults, built_in: &SiteProcessDefaults) -> String {
    let width = SiteProcessDefaultField::ALL
        .iter()
        .map(|f| f.as_str().len())
        .max()
        .unwrap_or(0);
    let mut out = format!("{}\n", crate::t!("cli-commands-processes-defaults-title"));
    for field in SiteProcessDefaultField::ALL {
        let value = default_value(defaults, field);
        let original = default_value(built_in, field);
        let mark = if value == original {
            crate::t!("cli-commands-processes-built-in")
        } else {
            crate::t!("cli-commands-processes-built-in-was", value = original)
        };
        let _ = writeln!(out, "  {:<width$}  {value}  {mark}", field.as_str());
    }
    out.trim_end().to_owned()
}

fn default_value(d: &SiteProcessDefaults, field: SiteProcessDefaultField) -> String {
    match field {
        SiteProcessDefaultField::IdleMinutes => d.idle_minutes.to_string(),
        SiteProcessDefaultField::HoldSecs => d.hold_secs.to_string(),
        SiteProcessDefaultField::FailureCooldownSecs => d.failure_cooldown_secs.to_string(),
        SiteProcessDefaultField::RunTimeoutSecs => d.run_timeout_secs.to_string(),
        SiteProcessDefaultField::AliveSecs => d.alive_secs.to_string(),
        SiteProcessDefaultField::StopGraceSecs => d.stop_grace_secs.to_string(),
        SiteProcessDefaultField::WakeOnShared => d.wake_on_shared.to_string(),
        SiteProcessDefaultField::LogMaxMb => d.log_max_mb.to_string(),
    }
}

/// The human `yerd processes logs`.
#[must_use]
pub fn format_logs(lines: &[String]) -> String {
    if lines.is_empty() {
        crate::t!("cli-commands-processes-no-log-output")
    } else {
        lines.join("\n")
    }
}

/// Run `yerd processes <action>` against the daemon and return the exit code.
pub async fn run(action: &ProcessesAction, json: bool) -> ExitCode {
    let req = match processes_request(action) {
        Ok(req) => req,
        Err(e) => {
            eprintln!("yerd: {}", e.user_message());
            return ExitCode::from(2);
        }
    };
    match action {
        ProcessesAction::List { site: Some(site) }
        | ProcessesAction::Settings {
            site,
            idle_timeout: None,
            wake_on_shared: None,
        } => run_list(&req, site, json).await,
        ProcessesAction::Edit {
            site,
            name,
            new_name,
            command,
            no_cwd,
            options,
        } => {
            let flags = EditFlags {
                new_name: new_name.as_deref(),
                command: command.as_deref(),
                no_cwd: *no_cwd,
                options,
            };
            run_edit(&req, site, name, flags, json).await
        }
        ProcessesAction::Start { site, .. } => {
            if !json {
                eprintln!(
                    "{}",
                    crate::t!("cli-commands-processes-starting", site = site)
                );
            }
            exchange_and_print(&req, json).await
        }
        ProcessesAction::Restart { site, name } => {
            if !json {
                eprintln!(
                    "{}",
                    crate::t!(
                        "cli-commands-processes-restarting",
                        name = name,
                        site = site
                    )
                );
            }
            exchange_and_print(&req, json).await
        }
        _ => exchange_and_print(&req, json).await,
    }
}

fn print(r: &Rendered) -> ExitCode {
    if !r.stdout.is_empty() {
        println!("{}", r.stdout);
    }
    if !r.stderr.is_empty() {
        eprintln!("{}", r.stderr);
    }
    ExitCode::from(r.code)
}

fn transport_failure(e: &ClientError) -> ExitCode {
    eprintln!("yerd: {}", e.user_message());
    ExitCode::from(if e.is_daemon_down() { 69 } else { 74 })
}

async fn exchange_and_print(req: &Request, json: bool) -> ExitCode {
    match transport::exchange(req).await {
        Ok(resp) => print(&map::render(&resp, json)),
        Err(e) => transport_failure(&e),
    }
}

async fn run_list(req: &Request, site: &str, json: bool) -> ExitCode {
    match transport::exchange(req).await {
        Ok(Response::SiteProcesses { sites }) => {
            print(&render_site_processes(&sites, Some(site), json))
        }
        Ok(other) => print(&map::render(&other, json)),
        Err(e) => transport_failure(&e),
    }
}

async fn run_edit(
    list: &Request,
    site: &str,
    name: &str,
    flags: EditFlags<'_>,
    json: bool,
) -> ExitCode {
    let sites = match transport::exchange(list).await {
        Ok(Response::SiteProcesses { sites }) => sites,
        Ok(other) => return print(&map::render(&other, json)),
        Err(e) => return transport_failure(&e),
    };
    match edit_request(&sites, site, name, flags) {
        Ok(update) => exchange_and_print(&update, json).await,
        Err(rendered) => print(&rendered),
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

    fn spec(name: &str, command: &str) -> SiteProcessSpec {
        SiteProcessSpec {
            name: name.into(),
            command: command.into(),
            cwd: None,
            kind: ProcessKind::Daemon,
            mode: ProcessMode::OnRequest,
            readiness: None,
            stop_signal: StopSignal::Term,
            stop_grace_secs: None,
        }
    }

    fn status(spec: SiteProcessSpec, state: ProcessRunState) -> yerd_ipc::SiteProcessStatus {
        yerd_ipc::SiteProcessStatus {
            spec,
            state,
            pid: None,
            exit_code: None,
            restarts: 0,
            last_error: None,
            stop_grace_secs: 10,
        }
    }

    fn entry(site: &str, processes: Vec<yerd_ipc::SiteProcessStatus>) -> SiteProcessesEntry {
        SiteProcessesEntry {
            site: site.into(),
            idle_timeout_minutes: 15,
            idle_timeout_override: None,
            wake_on_shared: true,
            wake_on_shared_override: None,
            phase: SiteProcessPhase::Cold,
            last_error: None,
            processes,
        }
    }

    fn defaults_action() -> ProcessesAction {
        ProcessesAction::Defaults {
            idle_minutes: None,
            hold_secs: None,
            failure_cooldown_secs: None,
            run_timeout_secs: None,
            alive_secs: None,
            stop_grace_secs: None,
            log_max_mb: None,
            wake_on_shared: None,
            reset: Vec::new(),
        }
    }

    #[test]
    fn parse_ready_cases() {
        let cases: &[(&str, Result<OrDefault<Readiness>, ()>)] = &[
            ("tcp:5173", Ok(OrDefault::Value(Readiness::Tcp(5173)))),
            ("TCP: 80", Ok(OrDefault::Value(Readiness::Tcp(80)))),
            (
                "file:storage/ready",
                Ok(OrDefault::Value(Readiness::File("storage/ready".into()))),
            ),
            ("delay:5", Ok(OrDefault::Value(Readiness::Delay(5)))),
            ("default", Ok(OrDefault::Default)),
            ("Default", Ok(OrDefault::Default)),
            ("tcp:0", Err(())),
            ("tcp:70000", Err(())),
            ("tcp:", Err(())),
            ("file:", Err(())),
            ("delay:0", Err(())),
            ("delay:x", Err(())),
            ("http:80", Err(())),
            ("5173", Err(())),
        ];
        for (input, want) in cases {
            assert_eq!(&parse_ready(input).map_err(|_| ()), want, "{input}");
        }
    }

    #[test]
    fn parse_count_switch_signal_and_reset_cases() {
        assert_eq!(parse_count("15"), Ok(OrDefault::Value(15)));
        assert_eq!(parse_count("default"), Ok(OrDefault::Default));
        assert!(parse_count("0").is_err());
        assert!(parse_count("-1").is_err());
        assert!(parse_count("ten").is_err());

        for (input, want) in [
            ("on", OrDefault::Value(true)),
            ("TRUE", OrDefault::Value(true)),
            ("yes", OrDefault::Value(true)),
            ("off", OrDefault::Value(false)),
            ("false", OrDefault::Value(false)),
            ("no", OrDefault::Value(false)),
            ("default", OrDefault::Default),
        ] {
            assert_eq!(parse_switch(input), Ok(want), "{input}");
        }
        assert!(parse_switch("maybe").is_err());

        for (input, want) in [
            ("term", StopSignal::Term),
            ("SIGINT", StopSignal::Int),
            ("Quit", StopSignal::Quit),
        ] {
            assert_eq!(parse_stop_signal(input), Ok(want), "{input}");
        }
        assert!(parse_stop_signal("kill").is_err());

        assert_eq!(parse_reset("all"), Ok(ResetArg::All));
        assert_eq!(
            parse_reset("idle-minutes"),
            Ok(ResetArg::Field(SiteProcessDefaultField::IdleMinutes))
        );
        assert_eq!(
            parse_reset("wake_on_shared"),
            Ok(ResetArg::Field(SiteProcessDefaultField::WakeOnShared))
        );
        assert_eq!(
            parse_reset("log-max-mb"),
            Ok(ResetArg::Field(SiteProcessDefaultField::LogMaxMb))
        );
        assert!(parse_reset("bogus").unwrap_err().contains("idle_minutes"));
    }

    #[test]
    fn maps_restart() {
        let req = processes_request(&ProcessesAction::Restart {
            site: "blog".into(),
            name: "horizon".into(),
        })
        .unwrap();
        assert_eq!(
            req,
            Request::RestartSiteProcess {
                site: "blog".into(),
                name: "horizon".into(),
                refuse_manual: false,
            }
        );
        assert!(processes_request(&ProcessesAction::Restart {
            site: "blog".into(),
            name: "Bad Name".into(),
        })
        .is_err());
    }

    #[test]
    fn maps_each_processes_action() {
        let cases: Vec<(ProcessesAction, Request)> = vec![
            (
                ProcessesAction::List { site: None },
                Request::ListSiteProcesses,
            ),
            (
                ProcessesAction::List {
                    site: Some("blog".into()),
                },
                Request::ListSiteProcesses,
            ),
            (
                ProcessesAction::Start {
                    site: "blog".into(),
                    name: None,
                },
                Request::StartSiteProcesses {
                    site: "blog".into(),
                    name: None,
                    refuse_manual: false,
                },
            ),
            (
                ProcessesAction::Stop {
                    site: "blog".into(),
                    name: Some("vite".into()),
                },
                Request::StopSiteProcesses {
                    site: "blog".into(),
                    name: Some("vite".into()),
                },
            ),
            (
                ProcessesAction::Logs {
                    site: "blog".into(),
                    name: "vite".into(),
                    lines: 20,
                },
                Request::SiteProcessLogs {
                    site: "blog".into(),
                    name: "vite".into(),
                    lines: 20,
                },
            ),
            (
                ProcessesAction::Remove {
                    site: "blog".into(),
                    name: "vite".into(),
                },
                Request::RemoveSiteProcess {
                    site: "blog".into(),
                    name: "vite".into(),
                },
            ),
            (
                ProcessesAction::Settings {
                    site: "blog".into(),
                    idle_timeout: None,
                    wake_on_shared: None,
                },
                Request::ListSiteProcesses,
            ),
            (
                ProcessesAction::Settings {
                    site: "blog".into(),
                    idle_timeout: Some(OrDefault::Value(5)),
                    wake_on_shared: Some(OrDefault::Default),
                },
                Request::SetSiteProcessSettings {
                    site: "blog".into(),
                    idle_timeout_minutes: Some(5),
                    wake_on_shared: None,
                    reset_idle_timeout: false,
                    reset_wake_on_shared: true,
                },
            ),
            (
                ProcessesAction::Settings {
                    site: "blog".into(),
                    idle_timeout: Some(OrDefault::Default),
                    wake_on_shared: Some(OrDefault::Value(false)),
                },
                Request::SetSiteProcessSettings {
                    site: "blog".into(),
                    idle_timeout_minutes: None,
                    wake_on_shared: Some(false),
                    reset_idle_timeout: true,
                    reset_wake_on_shared: false,
                },
            ),
            (defaults_action(), Request::GetSiteProcessDefaults),
        ];
        for (action, want) in cases {
            assert_eq!(processes_request(&action).unwrap(), want, "{action:?}");
        }
    }

    #[test]
    fn maps_add_with_every_option_and_with_defaults() {
        let options = ProcessOptions {
            kind: Some(ProcessKindArg::Daemon),
            mode: Some(ProcessModeArg::Always),
            cwd: Some("frontend".into()),
            ready: Some(OrDefault::Value(Readiness::Tcp(5173))),
            stop_signal: Some(StopSignal::Int),
            stop_grace: Some(OrDefault::Value(4)),
        };
        let req = processes_request(&ProcessesAction::Add {
            site: "blog".into(),
            name: "vite".into(),
            command: "npm run dev".into(),
            options,
        })
        .unwrap();
        assert_eq!(
            req,
            Request::AddSiteProcess {
                site: "blog".into(),
                process: SiteProcessSpec {
                    name: "vite".into(),
                    command: "npm run dev".into(),
                    cwd: Some("frontend".into()),
                    kind: ProcessKind::Daemon,
                    mode: ProcessMode::Always,
                    readiness: Some(Readiness::Tcp(5173)),
                    stop_signal: StopSignal::Int,
                    stop_grace_secs: Some(4),
                },
            }
        );
        let req = processes_request(&ProcessesAction::Add {
            site: "blog".into(),
            name: "migrate".into(),
            command: "php artisan migrate --force".into(),
            options: ProcessOptions {
                kind: Some(ProcessKindArg::Run),
                ..ProcessOptions::default()
            },
        })
        .unwrap();
        let Request::AddSiteProcess { process, .. } = req else {
            panic!("expected AddSiteProcess, got {req:?}");
        };
        assert_eq!(process.kind, ProcessKind::Run);
        assert_eq!(process.mode, ProcessMode::OnRequest);
        assert_eq!(process.readiness, None);
        assert_eq!(process.stop_signal, StopSignal::Term);
        assert_eq!(process.stop_grace_secs, None);
    }

    #[test]
    fn rejects_bad_input_before_connecting() {
        let bad: Vec<ProcessesAction> = vec![
            ProcessesAction::List {
                site: Some("bad name".into()),
            },
            ProcessesAction::Start {
                site: "blog".into(),
                name: Some("Vite".into()),
            },
            ProcessesAction::Add {
                site: "blog".into(),
                name: "vite".into(),
                command: "   ".into(),
                options: ProcessOptions::default(),
            },
            ProcessesAction::Add {
                site: "blog".into(),
                name: "migrate".into(),
                command: "php artisan migrate".into(),
                options: ProcessOptions {
                    kind: Some(ProcessKindArg::Run),
                    ready: Some(OrDefault::Value(Readiness::Tcp(80))),
                    ..ProcessOptions::default()
                },
            },
            ProcessesAction::Add {
                site: "blog".into(),
                name: "vite".into(),
                command: "npm run dev".into(),
                options: ProcessOptions {
                    cwd: Some("../elsewhere".into()),
                    ..ProcessOptions::default()
                },
            },
            ProcessesAction::Edit {
                site: "blog".into(),
                name: "vite".into(),
                new_name: None,
                command: None,
                no_cwd: false,
                options: ProcessOptions::default(),
            },
        ];
        for action in bad {
            assert!(
                matches!(processes_request(&action), Err(ClientError::Usage(_))),
                "{action:?}"
            );
        }
    }

    #[test]
    fn maps_defaults_values_resets_and_default_keywords() {
        let action = ProcessesAction::Defaults {
            idle_minutes: Some(OrDefault::Value(20)),
            hold_secs: Some(OrDefault::Default),
            failure_cooldown_secs: None,
            run_timeout_secs: None,
            alive_secs: None,
            stop_grace_secs: Some(OrDefault::Value(5)),
            log_max_mb: Some(OrDefault::Value(25)),
            wake_on_shared: Some(OrDefault::Value(false)),
            reset: vec![ResetArg::Field(SiteProcessDefaultField::AliveSecs)],
        };
        assert_eq!(
            processes_request(&action).unwrap(),
            Request::SetSiteProcessDefaults {
                idle_minutes: Some(20),
                hold_secs: None,
                failure_cooldown_secs: None,
                run_timeout_secs: None,
                alive_secs: None,
                stop_grace_secs: Some(5),
                wake_on_shared: Some(false),
                log_max_mb: Some(25),
                reset: vec![
                    SiteProcessDefaultField::HoldSecs,
                    SiteProcessDefaultField::AliveSecs,
                ],
            }
        );
        let all = ProcessesAction::Defaults {
            idle_minutes: None,
            hold_secs: None,
            failure_cooldown_secs: None,
            run_timeout_secs: None,
            alive_secs: None,
            stop_grace_secs: None,
            log_max_mb: Some(OrDefault::Default),
            wake_on_shared: Some(OrDefault::Default),
            reset: vec![
                ResetArg::All,
                ResetArg::Field(SiteProcessDefaultField::HoldSecs),
            ],
        };
        let Request::SetSiteProcessDefaults { reset, .. } = processes_request(&all).unwrap() else {
            panic!("expected SetSiteProcessDefaults");
        };
        assert_eq!(reset, SiteProcessDefaultField::ALL.to_vec());

        let log_only = ProcessesAction::Defaults {
            idle_minutes: None,
            hold_secs: None,
            failure_cooldown_secs: None,
            run_timeout_secs: None,
            alive_secs: None,
            stop_grace_secs: None,
            log_max_mb: Some(OrDefault::Default),
            wake_on_shared: None,
            reset: vec![],
        };
        assert_eq!(
            processes_request(&log_only).unwrap(),
            Request::SetSiteProcessDefaults {
                idle_minutes: None,
                hold_secs: None,
                failure_cooldown_secs: None,
                run_timeout_secs: None,
                alive_secs: None,
                stop_grace_secs: None,
                wake_on_shared: None,
                log_max_mb: None,
                reset: vec![SiteProcessDefaultField::LogMaxMb],
            }
        );
    }

    #[test]
    fn merge_edit_applies_only_the_given_flags() {
        let mut current = spec("vite", "npm run dev");
        current.cwd = Some("frontend".into());
        current.readiness = Some(Readiness::Tcp(5173));
        current.stop_grace_secs = Some(3);
        let none = ProcessOptions::default();

        let unchanged = merge_edit(
            &current,
            EditFlags {
                new_name: None,
                command: None,
                no_cwd: false,
                options: &none,
            },
        );
        assert_eq!(unchanged, current);

        let renamed = merge_edit(
            &current,
            EditFlags {
                new_name: Some("web"),
                command: Some("npm run dev -- --host"),
                no_cwd: true,
                options: &none,
            },
        );
        assert_eq!(renamed.name, "web");
        assert_eq!(renamed.command, "npm run dev -- --host");
        assert_eq!(renamed.cwd, None);
        assert_eq!(renamed.readiness, Some(Readiness::Tcp(5173)));

        let cleared = ProcessOptions {
            ready: Some(OrDefault::Default),
            stop_grace: Some(OrDefault::Default),
            mode: Some(ProcessModeArg::Manual),
            stop_signal: Some(StopSignal::Quit),
            cwd: Some("app".into()),
            ..ProcessOptions::default()
        };
        let merged = merge_edit(
            &current,
            EditFlags {
                new_name: None,
                command: None,
                no_cwd: false,
                options: &cleared,
            },
        );
        assert_eq!(merged.readiness, None);
        assert_eq!(merged.stop_grace_secs, None);
        assert_eq!(merged.mode, ProcessMode::Manual);
        assert_eq!(merged.stop_signal, StopSignal::Quit);
        assert_eq!(merged.cwd.as_deref(), Some("app"));

        let to_run = ProcessOptions {
            kind: Some(ProcessKindArg::Run),
            ..ProcessOptions::default()
        };
        let run = merge_edit(
            &current,
            EditFlags {
                new_name: None,
                command: None,
                no_cwd: false,
                options: &to_run,
            },
        );
        assert_eq!(run.kind, ProcessKind::Run);
        assert_eq!(run.readiness, None);
    }

    #[test]
    fn edit_request_finds_the_process_or_reports_not_found() {
        let sites = vec![entry(
            "blog",
            vec![status(
                spec("vite", "npm run dev"),
                ProcessRunState::Stopped,
            )],
        )];
        let options = ProcessOptions {
            mode: Some(ProcessModeArg::Manual),
            ..ProcessOptions::default()
        };
        let flags = EditFlags {
            new_name: None,
            command: None,
            no_cwd: false,
            options: &options,
        };
        let Ok(Request::UpdateSiteProcess {
            site,
            name,
            process,
        }) = edit_request(&sites, "Blog", "vite", flags)
        else {
            panic!("expected UpdateSiteProcess");
        };
        assert_eq!(site, "blog");
        assert_eq!(name, "vite");
        assert_eq!(process.mode, ProcessMode::Manual);
        assert_eq!(process.command, "npm run dev");

        let missing = edit_request(&sites, "blog", "horizon", flags).unwrap_err();
        assert_eq!(missing.code, 1);
        assert!(missing.stderr.contains("NotFound"), "{missing:?}");
        assert!(edit_request(&sites, "shop", "vite", flags).is_err());

        let bad = ProcessOptions {
            cwd: Some("/abs".into()),
            ..ProcessOptions::default()
        };
        let invalid = edit_request(
            &sites,
            "blog",
            "vite",
            EditFlags {
                new_name: None,
                command: None,
                no_cwd: false,
                options: &bad,
            },
        )
        .unwrap_err();
        assert_eq!(invalid.code, 2);
    }

    #[test]
    fn renders_site_processes_human_and_json() {
        let long_command = "php artisan horizon --environment=local --memory=512 --timeout=600 \
                            && echo finished with a deliberately long command line";
        let mut vite = status(
            SiteProcessSpec {
                readiness: Some(Readiness::Tcp(5173)),
                cwd: Some("frontend".into()),
                ..spec("vite", "npm run dev")
            },
            ProcessRunState::Running,
        );
        vite.pid = Some(4321);
        let mut horizon = status(spec("horizon", long_command), ProcessRunState::Failed);
        horizon.last_error = Some("exited with code 1".into());
        horizon.restarts = 3;
        let mut blog = entry("blog", vec![vite, horizon]);
        blog.phase = SiteProcessPhase::Ready;
        blog.idle_timeout_minutes = 5;
        blog.idle_timeout_override = Some(5);
        let shop = entry("shop", vec![]);
        let sites = vec![blog, shop];

        let all = render_site_processes(&sites, None, false);
        assert_eq!(all.code, 0);
        let out = &all.stdout;
        assert!(
            out.contains("blog: ready, idle timeout 5 min (site), tunnel/LAN wake on (default)"),
            "{out}"
        );
        assert!(out.contains("NAME"), "{out}");
        assert!(out.contains("COMMAND"), "{out}");
        assert!(out.contains("4321"), "{out}");
        assert!(out.contains(long_command), "{out}");
        assert!(out.contains("ready: tcp:5173, cwd: frontend"), "{out}");
        assert!(out.contains("restarts: 3"), "{out}");
        assert!(out.contains("error: exited with code 1"), "{out}");
        assert!(out.contains("shop: cold"), "{out}");
        assert!(out.contains("no processes defined"), "{out}");

        let one = render_site_processes(&sites, Some("SHOP"), false);
        assert!(one.stdout.starts_with("shop:"), "{one:?}");
        assert!(!one.stdout.contains("blog"), "{one:?}");

        let none = render_site_processes(&sites, Some("ghost"), false);
        assert_eq!(none.stdout, "no processes configured for ghost");
        assert_eq!(
            render_site_processes(&[], None, false).stdout,
            "no processes configured"
        );

        let json = render_site_processes(&sites, Some("blog"), true);
        let value: serde_json::Value = serde_json::from_str(&json.stdout).unwrap();
        assert_eq!(value["type"], "site_processes");
        assert_eq!(value["sites"].as_array().unwrap().len(), 1);
        assert_eq!(value["sites"][0]["site"], "blog");
        assert_eq!(
            value["sites"][0]["processes"][1]["spec"]["command"],
            long_command
        );
    }

    #[test]
    fn renders_defaults_logs_and_errors_through_the_generic_renderer() {
        let built_in = SiteProcessDefaults::default();
        let custom = SiteProcessDefaults {
            hold_secs: 45,
            wake_on_shared: false,
            log_max_mb: 50,
            ..built_in
        };
        let r = map::render(
            &Response::SiteProcessDefaults {
                defaults: custom,
                built_in,
            },
            false,
        );
        assert_eq!(r.code, 0);
        assert!(r.stdout.starts_with("Site process defaults:"), "{r:?}");
        assert!(r.stdout.contains("hold_secs"), "{r:?}");
        assert!(r.stdout.contains("45  (built-in: 30)"), "{r:?}");
        assert!(r.stdout.contains("15  (built-in)"), "{r:?}");
        assert!(r.stdout.contains("false  (built-in: true)"), "{r:?}");
        assert!(r.stdout.contains("log_max_mb"), "{r:?}");
        assert!(r.stdout.contains("50  (built-in: 10)"), "{r:?}");

        let logs = map::render(
            &Response::SiteProcessLogs {
                lines: vec!["one".into(), "two".into()],
            },
            false,
        );
        assert_eq!(logs.stdout, "one\ntwo");
        assert_eq!(
            map::render(&Response::SiteProcessLogs { lines: vec![] }, false).stdout,
            "no log output"
        );

        let list = map::render(
            &Response::SiteProcesses {
                sites: vec![entry("blog", vec![])],
            },
            false,
        );
        assert!(list.stdout.starts_with("blog: cold"), "{list:?}");

        let err = map::render(
            &Response::Error {
                code: yerd_ipc::ErrorCode::InvalidSetting,
                message: "invalid process settings".into(),
            },
            false,
        );
        assert_eq!(err.code, 1);
        assert!(err.stderr.contains("InvalidSetting"), "{err:?}");
    }
}
