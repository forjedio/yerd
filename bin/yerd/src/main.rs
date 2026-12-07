//! `yerd` CLI entry point. Parses args, builds a single-threaded tokio
//! runtime, and delegates to [`yerd::run`].

use std::process::ExitCode;

use clap::{CommandFactory, FromArgMatches};

use yerd::cli::Cli;

fn main() -> ExitCode {
    #[cfg(unix)]
    if let Some(code) = yerd::composer_shim::dispatch() {
        return code;
    }
    #[cfg(unix)]
    if let Some(code) = yerd::cover_shim::dispatch() {
        return code;
    }
    #[cfg(unix)]
    if let Some(code) = yerd::debug_shim::dispatch() {
        return code;
    }
    #[cfg(unix)]
    if let Some(code) = yerd::laravel_shim::dispatch() {
        return code;
    }
    #[cfg(unix)]
    if let Some(code) = yerd::cli_shim::dispatch() {
        return code;
    }
    #[cfg(unix)]
    if let Some(code) = yerd::wp_shim::dispatch() {
        return code;
    }
    #[cfg(unix)]
    if let Some(code) = yerd::tool_shim::dispatch() {
        return code;
    }
    #[cfg(unix)]
    if let Some(code) = yerd::service_client_shim::dispatch() {
        return code;
    }
    yerd::i18n::ensure_init();
    if let Some(code) = yerd::apply::run_from_env() {
        return code;
    }
    if let Some(code) = yerd::apply::run_install_deb_from_args() {
        return code;
    }
    if let Some(code) = yerd::apply::run_install_pacman_from_args() {
        return code;
    }
    if let Some(code) = yerd::apply::run_install_rpm_from_args() {
        return code;
    }

    let args: Vec<std::ffi::OsString> = std::env::args_os().collect();
    let mut command =
        yerd::i18n::localize_command(Cli::command(), yerd::i18n::help_language(&args));
    let matches = command
        .try_get_matches_from_mut(args)
        .unwrap_or_else(|e| e.exit());
    let cli = match Cli::from_arg_matches(&matches) {
        Ok(cli) => cli,
        Err(e) => e.format(&mut command).exit(),
    };
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!(
                "yerd: {}",
                yerd::t!("cli-main-runtime-failed", cause = e.to_string())
            );
            return ExitCode::from(70);
        }
    };
    runtime.block_on(yerd::run(cli))
}
