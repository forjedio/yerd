//! Patch-update decisions: which published label, if any, an installed service
//! version can move to without changing its release line or its datadir, and
//! which labels the version pickers offer.
//!
//! Published labels are exact upstream patches (`17.10`, `17.12`), so an update
//! means moving to a newer label on the same patch line. The patch line comes
//! from the engine's [`DatadirScope`] and is never wider than its datadir key, so
//! every candidate shares the installed version's datadir.

use crate::service::DatadirScope;
use crate::version::ServiceVersion;

/// The patch line `v` belongs to under `scope`: the major for
/// [`DatadirScope::Major`], `major.minor` for [`DatadirScope::Shared`] and
/// [`DatadirScope::ReleaseLine`], and the whole label for
/// [`DatadirScope::Version`] (so per-version datadirs never get updates).
///
/// A variant suffix (`-full`) is ignored here; [`newer_patch`] compares it
/// separately.
#[must_use]
pub fn patch_line(scope: DatadirScope, v: &ServiceVersion) -> String {
    match scope {
        DatadirScope::Major => v.major().to_owned(),
        DatadirScope::Shared | DatadirScope::ReleaseLine => v.release_line().to_owned(),
        DatadirScope::Version => v.as_str().to_owned(),
    }
}

/// The text after the first `-`, or empty for a label with no variant.
fn variant(v: &ServiceVersion) -> &str {
    v.as_str().split_once('-').map_or("", |(_, rest)| rest)
}

/// The greatest label in `published` that shares `installed`'s patch line and
/// variant suffix and is strictly newer, or `None` when `installed` is already
/// the newest patch of its line.
#[must_use]
pub fn newer_patch(
    scope: DatadirScope,
    installed: &ServiceVersion,
    published: &[ServiceVersion],
) -> Option<ServiceVersion> {
    let line = patch_line(scope, installed);
    let suffix = variant(installed);
    published
        .iter()
        .filter(|p| *p > installed)
        .filter(|p| variant(p) == suffix && patch_line(scope, p) == line)
        .max()
        .cloned()
}

/// The labels in `published` that no other label supersedes: the newest of
/// each patch line and variant under `scope`, in their original order.
#[must_use]
pub fn latest_patches(scope: DatadirScope, published: &[ServiceVersion]) -> Vec<ServiceVersion> {
    published
        .iter()
        .filter(|p| newer_patch(scope, p, published).is_none())
        .cloned()
        .collect()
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
    use crate::version::versions_sharing_datadir;

    fn v(s: &str) -> ServiceVersion {
        s.parse().unwrap()
    }

    fn vs(list: &[&str]) -> Vec<ServiceVersion> {
        list.iter().map(|s| v(s)).collect()
    }

    const POSTGRES: &[&str] = &[
        "17.10",
        "17.10-full",
        "17.12",
        "17.12-full",
        "18.4",
        "18.4-full",
    ];
    const MYSQL: &[&str] = &["8.4.9", "8.4.13.1", "9.7.1", "9.7.4.1"];
    const REDIS: &[&str] = &["9.1.0", "9.2.2"];
    const MONGODB: &[&str] = &["7.0.20", "8.0.4", "8.0.15", "8.2.1"];
    const MEILI: &[&str] = &["1.49.0", "1.49.1", "1.60.0"];

    fn cases() -> Vec<(
        DatadirScope,
        &'static str,
        &'static [&'static str],
        Option<&'static str>,
    )> {
        vec![
            (DatadirScope::Major, "17.10", POSTGRES, Some("17.12")),
            (
                DatadirScope::Major,
                "17.10-full",
                POSTGRES,
                Some("17.12-full"),
            ),
            (DatadirScope::Major, "17.12", POSTGRES, None),
            (DatadirScope::Major, "17.12-full", POSTGRES, None),
            (DatadirScope::Shared, "8.4.9", MYSQL, Some("8.4.13.1")),
            (DatadirScope::Shared, "9.7.1", MYSQL, Some("9.7.4.1")),
            (DatadirScope::Shared, "8.4.13.1", MYSQL, None),
            (DatadirScope::Shared, "9.1.0", REDIS, None),
            (DatadirScope::Shared, "9.2.2", REDIS, None),
            (DatadirScope::ReleaseLine, "8.0.4", MONGODB, Some("8.0.15")),
            (DatadirScope::ReleaseLine, "8.0.15", MONGODB, None),
            (DatadirScope::ReleaseLine, "7.0.20", MONGODB, None),
            (DatadirScope::Version, "1.49.0", MEILI, None),
            (DatadirScope::Version, "1.60.0", MEILI, None),
            (DatadirScope::Shared, "9.1.0", &[], None),
        ]
    }

    #[test]
    fn newer_patch_picks_the_newest_label_on_the_same_line() {
        for (scope, installed, published, want) in cases() {
            assert_eq!(
                newer_patch(scope, &v(installed), &vs(published)),
                want.map(v),
                "{scope:?} {installed} in {published:?}"
            );
        }
    }

    #[test]
    fn every_update_shares_the_installed_datadir() {
        for (scope, installed, published, _) in cases() {
            let installed = v(installed);
            if let Some(target) = newer_patch(scope, &installed, &vs(published)) {
                assert!(
                    versions_sharing_datadir(scope, &installed, std::slice::from_ref(&target))
                        .contains(&target),
                    "{scope:?} {installed} -> {target}"
                );
            }
        }
    }

    #[test]
    fn latest_patches_keeps_the_newest_label_of_each_line_and_variant() {
        let cases: [(DatadirScope, &[&str], &[&str]); 6] = [
            (
                DatadirScope::Major,
                POSTGRES,
                &["17.12", "17.12-full", "18.4", "18.4-full"],
            ),
            (DatadirScope::Shared, MYSQL, &["8.4.13.1", "9.7.4.1"]),
            (DatadirScope::Shared, REDIS, &["9.1.0", "9.2.2"]),
            (
                DatadirScope::ReleaseLine,
                MONGODB,
                &["7.0.20", "8.0.15", "8.2.1"],
            ),
            (DatadirScope::Version, MEILI, MEILI),
            (DatadirScope::Shared, &[], &[]),
        ];
        for (scope, published, want) in cases {
            assert_eq!(
                latest_patches(scope, &vs(published)),
                vs(want),
                "{scope:?} {published:?}"
            );
        }
    }

    #[test]
    fn patch_line_follows_the_datadir_scope() {
        let cases = [
            (DatadirScope::Major, "17.10-full", "17"),
            (DatadirScope::Shared, "8.4.13.1", "8.4"),
            (DatadirScope::ReleaseLine, "8.0.15", "8.0"),
            (DatadirScope::Version, "1.49.0", "1.49.0"),
        ];
        for (scope, label, want) in cases {
            assert_eq!(patch_line(scope, &v(label)), want, "{scope:?} {label}");
        }
    }
}
