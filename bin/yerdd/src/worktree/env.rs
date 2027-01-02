//! The worktree's `.env`.

use std::fs::Permissions;
use std::path::Path;

use yerd_config::{ProjectFile, PROJECT_FILE_NAME};
use yerd_core::dotenv::{env_value, set_env_values};
use yerd_core::worktree::names::redis_prefixes;
use yerd_core::worktree::plan::{render_env_override, EnvOverrideContext};
use yerd_i18n::tr;

use super::files::Staging;
use super::ports::{StepError, StepJob};
use super::{resolves_inside, Checkout};

const ENV_FILE: &str = ".env";

/// The text of the `.env` in `root`, or `None` when there is none.
pub(super) fn read(root: &Path) -> Result<Option<String>, String> {
    let path = root.join(ENV_FILE);
    match std::fs::read_to_string(&path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// Whether the worktree's `.env` is committed, so Yerd must not edit it.
pub(super) async fn is_tracked(job: &StepJob, checkout: &Checkout) -> Result<bool, String> {
    let git = &job.state.worktrees.git;
    git.is_tracked(&checkout.root, ENV_FILE, &job.state).await
}

/// Writes `values` into the worktree's own `.env`. Refuses one that is a
/// symlink out of the worktree, which would be someone else's file.
pub(super) async fn set(
    job: &StepJob,
    checkout: &Checkout,
    values: &[(&str, &str)],
) -> Result<(), String> {
    let text = read(&checkout.root)?.unwrap_or_default();
    let new = set_env_values(&text, values);
    if new == text {
        return Ok(());
    }
    let path = checkout.root.join(ENV_FILE);
    if !resolves_inside(&checkout.root, &path) {
        return Err(tr!(
            job.state.lang(),
            "daemon-worktree-env-outside",
            path = path.display().to_string()
        ));
    }
    let replaced = async {
        let target = std::fs::canonicalize(&path)?;
        let permissions = std::fs::metadata(&target)?.permissions();
        write(&target, permissions, &new).await
    };
    replaced
        .await
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Gives the worktree its `.env`: a copy of the main checkout's with the URL,
/// the Redis prefixes and the project's overrides set. One that is already
/// there keeps its content, except for a URL or prefix it took from the main
/// checkout, and a committed one is never edited. With `isolating`, an override
/// of `DB_DATABASE` is ignored, since the worktree gets its own.
pub(super) async fn configure(
    job: &StepJob,
    checkout: &Checkout,
    isolating: bool,
) -> Result<(), StepError> {
    let lang = job.state.lang();
    if is_tracked(job, checkout).await? {
        job.warn(&tr!(lang, "daemon-worktree-env-tracked")).await;
        return Ok(());
    }
    let parent = read(&checkout.repo)?;
    let url = crate::public_url::site_url(&job.state, &checkout.host, checkout.site.secure()).await;
    let prefixes = redis_prefixes(checkout.entry.domain.as_str());
    if let Some(own) = read(&checkout.root)? {
        let inherited = |key: &str| {
            let from_parent = parent.as_deref().and_then(|env| env_value(env, key));
            from_parent.is_some() && env_value(&own, key) == from_parent
        };
        let mut values: Vec<(&str, &str)> = Vec::new();
        if inherited("APP_URL") {
            values.push(("APP_URL", &url));
        }
        for (key, value) in &prefixes {
            if env_value(&own, key).is_none() || inherited(key) {
                values.push((key, value));
            }
        }
        return Ok(set(job, checkout, &values).await?);
    }
    let Some(parent) = parent else {
        job.warn(&tr!(lang, "daemon-worktree-env-missing")).await;
        return Ok(());
    };
    let mut values = vec![("APP_URL".to_owned(), url)];
    values.extend(prefixes.map(|(key, value)| (key.to_owned(), value)));
    values.extend(overrides(job, checkout, isolating).await?);
    let pairs: Vec<(&str, &str)> = values
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect();
    create(checkout, &set_env_values(&parent, &pairs))
        .await
        .map_err(|e| StepError::Failed(format!("{ENV_FILE}: {e}")))
}

/// The main checkout's `[worktrees.env]`, filled in for this worktree.
async fn overrides(
    job: &StepJob,
    checkout: &Checkout,
    isolating: bool,
) -> Result<Vec<(String, String)>, StepError> {
    let file = ProjectFile::load(&checkout.repo.join(PROJECT_FILE_NAME))
        .map_err(|e| StepError::Failed(e.to_string()))?
        .unwrap_or_default();
    let domain = checkout.entry.domain.as_str();
    let context = EnvOverrideContext {
        domain: &checkout.host,
        secure: checkout.site.secure(),
        label: domain.split_once('.').map_or(domain, |(label, _)| label),
        parent: checkout.parent.name(),
    };
    let mut values = Vec::new();
    for (key, template) in &file.worktrees.env {
        if isolating && key == "DB_DATABASE" {
            job.warn(&tr!(
                job.state.lang(),
                "daemon-worktree-env-database-ignored"
            ))
            .await;
            continue;
        }
        let value = render_env_override(template, &context)
            .map_err(|e| StepError::Failed(e.to_string()))?;
        values.push((key.clone(), value));
    }
    Ok(values)
}

/// Creates the worktree's `.env` in one rename, with the permissions of the
/// main checkout's.
async fn create(checkout: &Checkout, text: &str) -> std::io::Result<()> {
    let permissions = std::fs::metadata(checkout.repo.join(ENV_FILE))?.permissions();
    write(&checkout.root.join(ENV_FILE), permissions, text).await
}

/// Writes `target` in one rename, through a [`Staging`] folder.
async fn write(target: &Path, permissions: Permissions, text: &str) -> std::io::Result<()> {
    let staging = Staging::beside(target).await?;
    let partial = staging.path("env");
    let written = std::fs::write(&partial, text)
        .and_then(|()| std::fs::set_permissions(&partial, permissions))
        .and_then(|()| std::fs::rename(&partial, target));
    let _ = staging.clear().await;
    written
}
