//! Running things in a worktree: dependency installs, artisan and builds.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use yerd_core::site_process::{ProcessMode, Readiness, SiteProcessSet};
use yerd_core::worktree::deps::{PackageManager, WorktreeBuild, COMPOSER_INSTALL_ARGS};
use yerd_core::worktree::processes::{worktree_processes, VITE_PORT_RANGE};
use yerd_core::worktree::WorktreeAddition;
use yerd_i18n::tr;
use yerd_ipc::Response;

use super::files::{has_seeded_packages, package_manager};
use super::ports::{Step, StepError, StepJob};
use super::Checkout;
use crate::create_site::{build_job_bin, composed_path, resolve_composer, Composer};
use crate::state::DaemonState;
use crate::tools;

/// Variables no command in a worktree inherits from the daemon, because Laravel
/// prefers them to `.env`, reads another `.env` for `APP_ENV` and another
/// cached config for `APP_CONFIG_CACHE`.
pub(super) const LARAVEL_ENV: [&str; 11] = [
    "DB_DATABASE",
    "DB_URL",
    "DB_HOST",
    "DB_PORT",
    "DB_CONNECTION",
    "DB_USERNAME",
    "DB_PASSWORD",
    "DB_SOCKET",
    "DATABASE_URL",
    "APP_ENV",
    "APP_CONFIG_CACHE",
];

/// The PHP, Composer and `PATH` a worktree's commands run with: the site's own
/// PHP and Node versions.
pub(super) struct Toolchain {
    php_cli: PathBuf,
    composer: Option<Composer>,
    env: Vec<(OsString, OsString)>,
}

impl Toolchain {
    /// Resolves the tools for the worktree's site, with a `php` link in
    /// `job_dir` so that everything the commands start uses the same PHP.
    pub(super) async fn resolve(
        job: &StepJob,
        checkout: &Checkout,
        job_dir: &Path,
    ) -> Result<Self, String> {
        let state = &job.state;
        let lang = state.lang();
        let dirs = &state.dirs;
        let php = checkout.site.php();
        let php_cli = crate::php_install::cli_binary_path(dirs, php);
        if !php_cli.is_file() {
            return Err(tr!(
                lang,
                "daemon-create-php-not-installed",
                version = format!("{}.{}", php.major, php.minor)
            ));
        }
        let user_dirs = state.worktrees.user_path.dirs().await;
        let data_bin = tools::bin_dir(dirs);
        let phar = tools::composer::phar_path(dirs);
        let composer = resolve_composer(&phar, &user_dirs, &data_bin, &dirs.data);
        let managed_phar = composer.as_ref().and_then(Composer::managed_phar);
        let job_bin = build_job_bin(lang, job_dir, &php_cli, managed_phar)?;
        let node_bin = node_bin(state, checkout).await?;
        let path = composed_path(
            &job_bin,
            node_bin.as_deref(),
            &data_bin,
            &user_dirs,
            tools::rustup::cargo_bin_if_present().as_deref(),
        );
        let mut env = vec![
            ("PATH".into(), path),
            (
                "COMPOSER_HOME".into(),
                tools::laravel::composer_home(dirs).into(),
            ),
            ("COMPOSER_NO_INTERACTION".into(), "1".into()),
        ];
        if let Some(phprc) = crate::php_install::cli_phprc(dirs, php) {
            env.push(("PHPRC".into(), phprc.into()));
        }
        Ok(Self {
            php_cli,
            composer,
            env,
        })
    }

    async fn run(
        &self,
        job: &mut StepJob,
        root: &Path,
        label: String,
        program: &Path,
        args: Vec<OsString>,
    ) -> Result<(), StepError> {
        job.log(format!("$ {label}")).await;
        let step = Step {
            label,
            program: program.to_path_buf(),
            args,
            cwd: root.to_path_buf(),
            env: self.env.clone(),
            remove_env: LARAVEL_ENV.to_vec(),
        };
        let steps = Arc::clone(&job.state.worktrees.steps);
        steps.run(step, job).await
    }

    /// Runs `php artisan <args>`.
    pub(super) async fn artisan(
        &self,
        job: &mut StepJob,
        root: &Path,
        args: &[&str],
    ) -> Result<(), StepError> {
        let label = format!("php artisan {}", args.join(" "));
        let args = std::iter::once(&"artisan").chain(args).map(OsString::from);
        self.run(job, root, label, &self.php_cli, args.collect())
            .await
    }

    async fn composer_install(&self, job: &mut StepJob, root: &Path) -> Result<(), StepError> {
        let label = format!("composer {}", COMPOSER_INSTALL_ARGS.join(" "));
        let mut args: Vec<OsString> = COMPOSER_INSTALL_ARGS.iter().map(OsString::from).collect();
        let program = match &self.composer {
            None => return Err(tr!(job.state.lang(), "daemon-create-composer-missing").into()),
            Some(Composer::External(composer)) => composer,
            Some(Composer::Managed(phar)) => {
                args.insert(0, phar.into());
                &self.php_cli
            }
        };
        self.run(job, root, label, program, args).await
    }

    async fn js(
        &self,
        job: &mut StepJob,
        root: &Path,
        manager: PackageManager,
        args: &[&str],
    ) -> Result<(), StepError> {
        let program = manager.program();
        let label = format!("{program} {}", args.join(" "));
        let args = args.iter().map(OsString::from).collect();
        self.run(job, root, label, Path::new(program), args).await
    }
}

/// The `bin` folder of the Node release the worktree uses. `None` leaves Node
/// to the `PATH`, when nothing chose a version.
async fn node_bin(state: &DaemonState, checkout: &Checkout) -> Result<Option<PathBuf>, String> {
    let root = &checkout.root;
    let (preference, default) = {
        let cfg = state.config.lock().await;
        (
            cfg.node.sites.get(&checkout.key).cloned(),
            yerd_platform::node::default_selector(&state.dirs, cfg.node.default.as_deref()),
        )
    };
    let selected = yerd_platform::node::select(
        &state.dirs,
        root,
        Some(root),
        preference.as_deref(),
        default.as_deref(),
    );
    let chosen = preference.is_some()
        || !matches!(
            yerd_platform::node::project_file(root, Some(root)),
            Ok(None)
        );
    match selected {
        Ok(selected) => Ok(Some(selected.installed.bin)),
        Err(e) if chosen => Err(e),
        Err(_) => Ok(None),
    }
}

/// Installs the worktree's Composer and JS packages as its lockfiles name
/// them.
pub(super) async fn install(
    job: &mut StepJob,
    checkout: &Checkout,
    tools: &Toolchain,
) -> Result<(), StepError> {
    let root = &checkout.root;
    if root.join("composer.json").is_file() {
        tools.composer_install(job, root).await?;
    }
    if !root.join("package.json").is_file() {
        return Ok(());
    }
    let Some(manager) = package_manager(root) else {
        job.log(tr!(job.state.lang(), "daemon-worktree-no-js-lockfile"))
            .await;
        return Ok(());
    };
    match manager.install_args(has_seeded_packages(checkout, manager)) {
        Some(args) => tools.js(job, root, manager, args).await,
        None => Ok(()),
    }
}

/// A script in the worktree's `package.json`.
fn package_script(root: &Path, name: &str) -> Option<String> {
    let text = std::fs::read_to_string(root.join("package.json")).ok()?;
    let package: serde_json::Value = serde_json::from_str(&text).ok()?;
    package
        .get("scripts")?
        .get(name)?
        .as_str()
        .map(str::to_owned)
}

/// The processes stored for the site served from `root`.
fn stored_processes(
    cfg: &yerd_config::Config,
    site: &yerd_core::Site,
    root: &str,
) -> SiteProcessSet {
    let entry = match site.kind() {
        yerd_core::SiteKind::Linked => cfg.site_processes.linked.get(site.name()),
        yerd_core::SiteKind::Parked => cfg.site_processes.parked.get(root),
    };
    entry.map(|entry| entry.set.clone()).unwrap_or_default()
}

/// Copies the main checkout's processes to a worktree that was not adopted,
/// once. Vite gets a port of its own; everything else waits to be started. The
/// config stays locked from reading the taken ports to saving the new one, so
/// two worktrees never get the same port.
pub(super) async fn copy_processes(job: &StepJob, checkout: &Checkout) -> Result<(), StepError> {
    let state = &job.state;
    let lang = state.lang();
    let added = &checkout.entry.added;
    if !added.contains(&WorktreeAddition::Primary) || added.contains(&WorktreeAddition::Processes) {
        return Ok(());
    }
    let parent_root = checkout.parent.document_root().to_string_lossy();
    let dev_script = package_script(&checkout.root, "dev");
    let cfg = state.config.lock().await;
    let mut taken = crate::services::reserved_ports(&cfg);
    taken.insert(cfg.lan_setup_port);
    taken.extend(crate::laravel_app::local_proxy_ports(&cfg));
    taken.extend(crate::laravel_app::process_ready_ports(&cfg));
    let stored = stored_processes(&cfg, &checkout.parent, &parent_root);
    let port = yerd_core::laravel_app::allocate_port_in(
        VITE_PORT_RANGE,
        &taken,
        crate::laravel_app::port_is_free,
    );
    let copied = worktree_processes(&stored, port, dev_script.as_deref())
        .map_err(|e| StepError::Failed(e.to_string()))?;
    if copied.set.is_empty() {
        return Ok(());
    }
    let mut new = cfg.clone();
    let stored = {
        let router = state.router.read().await;
        crate::mutate::apply_worktree_processes(&mut new, &router, &checkout.key, copied.set)
    };
    if !stored {
        return Ok(());
    }
    crate::ipc_server::commit_config(cfg, new, state, |_| None)
        .await
        .map_err(super::message_of)?;
    for name in copied.manual {
        job.log(tr!(lang, "daemon-worktree-process-manual", name = name))
            .await;
    }
    for name in copied.skipped {
        job.log(tr!(lang, "daemon-worktree-process-skipped", name = name))
            .await;
    }
    Ok(())
}

/// Whether the worktree's site starts a Vite server by itself, so assets need
/// no build.
async fn has_automatic_vite(job: &StepJob, checkout: &Checkout) -> bool {
    let cfg = job.state.config.lock().await;
    let stored = stored_processes(&cfg, &checkout.site, &checkout.key);
    drop(cfg);
    let dev_script = package_script(&checkout.root, "dev");
    let plain = worktree_processes(
        &stored,
        Some(*VITE_PORT_RANGE.start()),
        dev_script.as_deref(),
    )
    .ok()
    .and_then(|processes| processes.vite);
    stored.processes().iter().any(|process| {
        let ours = matches!(process.readiness(), Some(Readiness::Tcp(port)) if VITE_PORT_RANGE.contains(port));
        process.mode() != ProcessMode::Manual && (ours || plain.as_deref() == Some(process.name()))
    })
}

/// Builds the frontend as `build` says.
pub(super) async fn build(
    job: &mut StepJob,
    checkout: &Checkout,
    tools: &Toolchain,
    build: &WorktreeBuild,
) -> Result<(), StepError> {
    let root = &checkout.root;
    let manager = package_manager(root);
    match build {
        WorktreeBuild::Skip => Ok(()),
        WorktreeBuild::Auto => match manager {
            Some(manager)
                if package_script(root, "build").is_some()
                    && !has_automatic_vite(job, checkout).await =>
            {
                tools.js(job, root, manager, &["run", "build"]).await
            }
            _ => Ok(()),
        },
        WorktreeBuild::Script(name) => {
            if package_script(root, name).is_none() {
                return Err(tr!(
                    job.state.lang(),
                    "daemon-worktree-no-script",
                    name = name.as_str()
                )
                .into());
            }
            let manager = manager.unwrap_or(PackageManager::Npm);
            tools.js(job, root, manager, &["run", name]).await
        }
        WorktreeBuild::Worker(name) => {
            let state = Arc::clone(&job.state);
            let site = checkout.site.name();
            let started = state
                .site_processes
                .start(&state, site, Some(name), false)
                .await;
            match started {
                Response::Error { message, .. } => Err(StepError::Failed(message)),
                _ => Ok(()),
            }
        }
    }
}
