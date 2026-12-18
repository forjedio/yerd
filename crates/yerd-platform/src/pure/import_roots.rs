//! Where other local PHP tools keep their machine registries, per OS.
//!
//! Pure: the OS, home and environment are passed in. The daemon picks the
//! `HostOs` with `cfg`, so the table is tested on every CI runner.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::shell_profile::HostOs;

/// The registry roots of each tool; `None` when the tool does not run here.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SourceRoots {
    /// Herd's Valet directory (`config.json`, `Sites`, `Certificates`, `Nginx`).
    pub herd: Option<PathBuf>,
    /// Valet's home (`~/.config/valet`; `XDG_CONFIG_HOME` is not honoured).
    pub valet: Option<PathBuf>,
    /// Lerd's config directory (`config.yaml`).
    pub lerd_config: Option<PathBuf>,
    /// Lerd's data directory (`sites.yaml`).
    pub lerd_data: Option<PathBuf>,
    /// Flock's data directory (`config.json`).
    pub flock: Option<PathBuf>,
}

fn non_empty(value: Option<OsString>) -> Option<PathBuf> {
    value.filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// The registry roots for `os`. `None` (any other target) has no roots.
/// Lerd honours `XDG_CONFIG_HOME`/`XDG_DATA_HOME`; Flock honours `FLOCK_HOME`
/// and, on Linux, an absolute `XDG_DATA_HOME`.
#[must_use]
pub fn source_roots(
    os: Option<HostOs>,
    home: &Path,
    env: impl Fn(&str) -> Option<OsString>,
) -> SourceRoots {
    let Some(os) = os else {
        return SourceRoots::default();
    };
    let config_home = non_empty(env("XDG_CONFIG_HOME")).unwrap_or_else(|| home.join(".config"));
    let data_home = non_empty(env("XDG_DATA_HOME"));
    let lerd_data = data_home
        .clone()
        .unwrap_or_else(|| home.join(".local/share"))
        .join("lerd");
    let flock = non_empty(env("FLOCK_HOME")).unwrap_or_else(|| match os {
        HostOs::MacOs => home.join("Library/Application Support/Flock"),
        HostOs::Linux => data_home
            .filter(|d| d.is_absolute())
            .unwrap_or_else(|| home.join(".local/share"))
            .join("flock"),
    });
    SourceRoots {
        herd: matches!(os, HostOs::MacOs)
            .then(|| home.join("Library/Application Support/Herd/config/valet")),
        valet: matches!(os, HostOs::MacOs).then(|| home.join(".config/valet")),
        lerd_config: Some(config_home.join("lerd")),
        lerd_data: Some(lerd_data),
        flock: Some(flock),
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
    use std::collections::BTreeMap;

    use super::*;

    fn roots(os: Option<HostOs>, vars: &[(&str, &str)]) -> SourceRoots {
        let map: BTreeMap<String, OsString> = vars
            .iter()
            .map(|(k, v)| ((*k).to_owned(), OsString::from(v)))
            .collect();
        source_roots(os, Path::new("/home/u"), |k| map.get(k).cloned())
    }

    #[test]
    fn import_roots_table() {
        let mac = roots(Some(HostOs::MacOs), &[]);
        assert_eq!(
            mac.herd,
            Some(PathBuf::from(
                "/home/u/Library/Application Support/Herd/config/valet"
            ))
        );
        assert_eq!(mac.lerd_config, Some(PathBuf::from("/home/u/.config/lerd")));
        assert_eq!(
            mac.lerd_data,
            Some(PathBuf::from("/home/u/.local/share/lerd"))
        );
        assert_eq!(
            mac.flock,
            Some(PathBuf::from("/home/u/Library/Application Support/Flock"))
        );

        assert_eq!(mac.valet, Some(PathBuf::from("/home/u/.config/valet")));
        let mac_xdg = roots(Some(HostOs::MacOs), &[("XDG_CONFIG_HOME", "/cfg")]);
        assert_eq!(mac_xdg.valet, Some(PathBuf::from("/home/u/.config/valet")));

        let linux = roots(Some(HostOs::Linux), &[]);
        assert_eq!(linux.herd, None);
        assert_eq!(linux.valet, None);
        assert_eq!(
            linux.flock,
            Some(PathBuf::from("/home/u/.local/share/flock"))
        );

        let xdg = roots(
            Some(HostOs::Linux),
            &[("XDG_CONFIG_HOME", "/cfg"), ("XDG_DATA_HOME", "/data")],
        );
        assert_eq!(xdg.lerd_config, Some(PathBuf::from("/cfg/lerd")));
        assert_eq!(xdg.lerd_data, Some(PathBuf::from("/data/lerd")));
        assert_eq!(xdg.flock, Some(PathBuf::from("/data/flock")));

        let relative = roots(Some(HostOs::Linux), &[("XDG_DATA_HOME", "rel")]);
        assert_eq!(
            relative.flock,
            Some(PathBuf::from("/home/u/.local/share/flock"))
        );

        let empty = roots(Some(HostOs::Linux), &[("XDG_CONFIG_HOME", "")]);
        assert_eq!(
            empty.lerd_config,
            Some(PathBuf::from("/home/u/.config/lerd"))
        );

        let flock_home = roots(Some(HostOs::MacOs), &[("FLOCK_HOME", "/opt/flock")]);
        assert_eq!(flock_home.flock, Some(PathBuf::from("/opt/flock")));
        let flock_home = roots(Some(HostOs::Linux), &[("FLOCK_HOME", "/opt/flock")]);
        assert_eq!(flock_home.flock, Some(PathBuf::from("/opt/flock")));

        assert_eq!(roots(None, &[("FLOCK_HOME", "/x")]), SourceRoots::default());
    }
}
