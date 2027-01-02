//! Names derived from a worktree's branch, and where Yerd puts a worktree.
//!
//! Every name that has a length limit is cut with a hash of the full input
//! appended, so two long branches that differ only at the end never share one
//! silently.

use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, WorktreeErrorReason};

/// Longest DNS label, site name and database name, in bytes.
const MAX_LEN: usize = 63;

/// Where Yerd creates a worktree when no path is given.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorktreeLocation {
    /// Inside the project, at `<project>/<project>-<label>`.
    #[default]
    Inside,
    /// Beside the project, at `<project>-<label>`.
    Sibling,
}

impl WorktreeLocation {
    /// The config and wire spelling.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Inside => "inside",
            Self::Sibling => "sibling",
        }
    }

    /// The folder for a worktree labelled `label` of the project at `project`.
    /// `None` when `project` has no folder name, or no parent folder to be a
    /// sibling in.
    #[must_use]
    pub fn worktree_path(self, project: &Path, label: &str) -> Option<PathBuf> {
        let folder = folder_name(project.file_name()?.to_str()?, label);
        match self {
            Self::Inside => Some(project.join(folder)),
            Self::Sibling => Some(project.parent()?.join(folder)),
        }
    }
}

impl fmt::Display for WorktreeLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for WorktreeLocation {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        [Self::Inside, Self::Sibling]
            .into_iter()
            .find(|location| location.as_str() == s)
            .ok_or_else(|| CoreError::InvalidWorktree {
                input: s.to_owned(),
                reason: WorktreeErrorReason::UnknownLocation,
            })
    }
}

/// The DNS label for `branch`: lower-case, with every run of other characters
/// turned into one `-`. A detached worktree passes its folder name instead.
///
/// A label over 63 bytes is cut and given a hash of the whole branch, and a
/// branch with no usable characters becomes `worktree-<hash>`.
#[must_use]
pub fn branch_label(branch: &str) -> String {
    let label = slug(branch, '-');
    if label.is_empty() {
        return format!("worktree-{}", hash(branch));
    }
    capped(&label, branch, '-')
}

/// `base`, or `base-2`, `base-3`, ... : the first that `is_taken` accepts as
/// free. The predicate decides for everything derived from the label, so one
/// suffix satisfies the domain, the site name and the folder together. The
/// result never exceeds 63 bytes.
#[must_use]
pub fn unique_label(base: &str, is_taken: impl Fn(&str) -> bool) -> String {
    unique(base, '-', is_taken)
}

/// The name of the site Yerd links for the worktree `label` of `site`:
/// `<site>-<label>`, cut with a hash when over 63 bytes.
#[must_use]
pub fn linked_site_name(site: &str, label: &str) -> String {
    let name = format!("{site}-{label}");
    capped(&name, &name, '-')
}

/// The folder name for the worktree `label` of a project folder named
/// `project`.
#[must_use]
pub fn folder_name(project: &str, label: &str) -> String {
    format!("{project}-{label}")
}

/// The isolated database name for `branch`: `<parent_db>_<branch>` in lower
/// case, holding only letters, digits and `_`, and at most 63 bytes.
#[must_use]
pub fn database_name(parent_db: &str, branch: &str) -> String {
    let branch_part = match slug(branch, '_') {
        part if part.is_empty() => format!("worktree_{}", hash(branch)),
        part => part,
    };
    let parent_part = slug(parent_db, '_');
    let name = if parent_part.is_empty() {
        branch_part
    } else {
        format!("{parent_part}_{branch_part}")
    };
    let name = if name.starts_with(|c: char| c.is_ascii_digit()) {
        format!("_{name}")
    } else {
        name
    };
    capped(&name, &format!("{parent_db}/{branch}"), '_')
}

/// `base`, or `base_2`, `base_3`, ... : the first database name `is_taken`
/// accepts as free, never over 63 bytes.
#[must_use]
pub fn unique_database_name(base: &str, is_taken: impl Fn(&str) -> bool) -> String {
    unique(base, '_', is_taken)
}

/// The `.env` prefixes that keep a worktree's queues and Horizon apart from
/// its parent's on a shared Redis. `domain` is the worktree's own domain
/// without the TLD (`feature-a.shop`), used as it is because it is unique.
#[must_use]
pub fn redis_prefixes(domain: &str) -> [(&'static str, String); 2] {
    [
        ("REDIS_PREFIX", format!("{domain}_database_")),
        ("HORIZON_PREFIX", format!("{domain}_horizon:")),
    ]
}

/// `raw` in lower case with every run of non-alphanumeric characters turned
/// into one `separator`, and none at either end.
pub(super) fn slug(raw: &str, separator: char) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with(separator) {
            out.push(separator);
        }
    }
    if out.ends_with(separator) {
        out.pop();
    }
    out
}

fn capped(name: &str, hashed: &str, separator: char) -> String {
    if name.len() <= MAX_LEN {
        return name.to_owned();
    }
    with_suffix(name, separator, &hash(hashed))
}

fn unique(base: &str, separator: char, is_taken: impl Fn(&str) -> bool) -> String {
    if !is_taken(base) {
        return base.to_owned();
    }
    (2..=u32::MAX)
        .map(|n| with_suffix(base, separator, &n.to_string()))
        .find(|name| !is_taken(name))
        .unwrap_or_else(|| base.to_owned())
}

/// `<name><separator><suffix>`, with `name` cut so the whole fits
/// [`MAX_LEN`] and no separator is doubled at the join.
fn with_suffix(name: &str, separator: char, suffix: &str) -> String {
    let room = MAX_LEN.saturating_sub(suffix.len() + 1);
    let cut: String = name.chars().take(room).collect();
    format!("{}{separator}{suffix}", cut.trim_end_matches(separator))
}

/// FNV-1a (32-bit) of `input` as 8 hex digits. Stable across releases, unlike
/// the standard library's hasher.
fn hash(input: &str) -> String {
    let hash = input.bytes().fold(0x811c_9dc5_u32, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    });
    format!("{hash:08x}")
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::{Domain, PhpVersion, Site};

    #[test]
    fn hash_is_fnv1a() {
        for (input, want) in [("", "811c9dc5"), ("a", "e40c292c"), ("foobar", "bf9cf968")] {
            assert_eq!(hash(input), want, "{input:?}");
        }
    }

    #[test]
    fn branch_label_table() {
        let cases = [
            ("main", "main"),
            ("feature/a", "feature-a"),
            ("feature-a", "feature-a"),
            ("Feature_X.1", "feature-x-1"),
            ("feat//__x", "feat-x"),
            ("-x-", "x"),
            ("feature/日本", "feature"),
        ];
        for (branch, want) in cases {
            assert_eq!(branch_label(branch), want, "{branch}");
        }
    }

    #[test]
    fn branch_label_without_usable_characters_is_hashed() {
        let japan = branch_label("日本");
        let china = branch_label("中国");
        assert!(japan.starts_with("worktree-"), "{japan}");
        assert_eq!(japan.len(), "worktree-".len() + 8);
        assert_ne!(japan, china);
    }

    #[test]
    fn long_branches_differing_at_the_end_stay_apart() {
        let stem = "x".repeat(79);
        let (a, b) = (format!("{stem}a"), format!("{stem}b"));
        for (one, two) in [
            (branch_label(&a), branch_label(&b)),
            (database_name("shop", &a), database_name("shop", &b)),
            (
                linked_site_name("shop", &branch_label(&a)),
                linked_site_name("shop", &branch_label(&b)),
            ),
        ] {
            assert_ne!(one, two);
            assert_eq!(one.len(), 63, "{one}");
            assert_eq!(two.len(), 63, "{two}");
        }
    }

    #[test]
    fn labels_and_site_names_are_always_valid() {
        let long = format!("{}/{}", "a".repeat(53), "b".repeat(40));
        for branch in ["feature/a", "日本", "---", "", &long, &"z".repeat(300)] {
            let label = branch_label(branch);
            let php: PhpVersion = "8.3".parse().unwrap();
            Site::linked(&linked_site_name("shop", &label), "/p", php).unwrap();
            Domain::parse_subpart(&format!("{label}.shop")).unwrap();
        }
    }

    #[test]
    fn unique_label_adds_the_first_free_suffix() {
        let cases: &[(&[&str], &str)] = &[
            (&[], "feature-a"),
            (&["feature-a"], "feature-a-2"),
            (&["feature-a", "feature-a-2"], "feature-a-3"),
        ];
        for (taken, want) in cases {
            let got = unique_label("feature-a", |l| taken.contains(&l));
            assert_eq!(got, *want);
        }
    }

    #[test]
    fn unique_label_satisfies_domain_and_site_name_together() {
        let domains = ["feature-a.shop"];
        let sites = ["shop-feature-a-2"];
        let label = unique_label(&branch_label("feature/a"), |label| {
            domains.contains(&format!("{label}.shop").as_str())
                || sites.contains(&linked_site_name("shop", label).as_str())
        });
        assert_eq!(label, "feature-a-3");
    }

    #[test]
    fn unique_label_stays_within_the_limit() {
        let base = branch_label(&"x".repeat(80));
        let got = unique_label(&base, |l| l == base);
        assert_eq!(got.len(), 63);
        assert!(got.ends_with("-2"), "{got}");
    }

    #[test]
    fn colliding_branches_get_two_folders_and_site_names() {
        let project = Path::new("/code/shop");
        let first = branch_label("feature/a");
        let path = WorktreeLocation::Inside
            .worktree_path(project, &first)
            .unwrap();
        let second = unique_label(&branch_label("feature-a"), |label| {
            WorktreeLocation::Inside.worktree_path(project, label) == Some(path.clone())
        });
        assert_eq!(path, Path::new("/code/shop/shop-feature-a"));
        assert_eq!(
            WorktreeLocation::Inside.worktree_path(project, &second),
            Some(PathBuf::from("/code/shop/shop-feature-a-2"))
        );
        assert_ne!(
            linked_site_name("shop", &first),
            linked_site_name("shop", &second)
        );
    }

    #[test]
    fn worktree_path_follows_the_location() {
        let project = Path::new("/code/My Shop");
        let cases = [
            (
                WorktreeLocation::Inside,
                project,
                Some("/code/My Shop/My Shop-x"),
            ),
            (WorktreeLocation::Sibling, project, Some("/code/My Shop-x")),
            (WorktreeLocation::Inside, Path::new("/"), None),
            (WorktreeLocation::Sibling, Path::new("/"), None),
        ];
        for (location, project, want) in cases {
            assert_eq!(
                location.worktree_path(project, "x"),
                want.map(PathBuf::from),
                "{location}"
            );
        }
    }

    #[test]
    fn location_round_trips_through_its_spelling() {
        for location in [WorktreeLocation::Inside, WorktreeLocation::Sibling] {
            assert_eq!(location.to_string().parse(), Ok(location));
            assert_eq!(
                serde_json::to_string(&location).unwrap(),
                format!("\"{location}\"")
            );
        }
        assert!("outside".parse::<WorktreeLocation>().is_err());
    }

    #[test]
    fn database_name_table() {
        let cases = [
            ("shop", "feature/a", "shop_feature_a"),
            ("My-Shop", "Fix.1", "my_shop_fix_1"),
            ("2shop", "a", "_2shop_a"),
            ("", "a", "a"),
        ];
        for (parent, branch, want) in cases {
            assert_eq!(database_name(parent, branch), want, "{parent} {branch}");
        }
        assert!(database_name("shop", "日本").starts_with("shop_worktree_"));
    }

    #[test]
    fn unique_database_name_uses_an_underscore() {
        assert_eq!(unique_database_name("shop_a", |_| false), "shop_a");
        assert_eq!(
            unique_database_name("shop_a", |n| n == "shop_a"),
            "shop_a_2"
        );
    }

    #[test]
    fn redis_prefixes_keep_similar_domains_apart() {
        let [redis, horizon] = redis_prefixes("feature-a.shop");
        assert_eq!(
            redis,
            ("REDIS_PREFIX", "feature-a.shop_database_".to_owned())
        );
        assert_eq!(
            horizon,
            ("HORIZON_PREFIX", "feature-a.shop_horizon:".to_owned())
        );
        assert_ne!(
            redis_prefixes("feature-a.shop"),
            redis_prefixes("feature.a-shop")
        );
    }
}
