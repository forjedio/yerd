//! Schema-versioning machinery: read the `version` key and walk forward
//! migration steps.

use toml::Value;

use crate::error::MigrationErrorReason;
use crate::ConfigError;

/// A forward migration step: `v_N → v_{N+1}`, applied in place to the
/// parsed [`toml::Value`]. The step is responsible for leaving the
/// `version` key set to `N + 1` on success.
///
/// Migrations need not produce a *valid* config - the parser unconditionally
/// runs wire-mirror deserialisation (per-field invariants via `yerd-core`)
/// and [`crate::Config::validate`] (cross-field invariants) after the final
/// migration step, so the validator is the gate.
pub(crate) type MigrationStep = fn(&mut Value) -> Result<(), ConfigError>;

/// Forward-migration steps, indexed so that **`STEPS[N]` walks `vN → v(N+1)`**.
/// This matches [`up`], which indexes `STEPS[current]` (== the version being
/// migrated *from*). Example: a v1 file is migrated by `STEPS[1]`. When
/// `CURRENT_VERSION == 18`, `STEPS = [v0→v1, …, v16→v17, v17→v18]`, length 18.
///
/// `STEPS[0]` (v0→v1) is only reachable via a hand-crafted `version = 0` file -
/// v0 was never written to disk - but it must exist so that `STEPS[1]` does.
pub(crate) const STEPS: &[MigrationStep] = &[
    migrate_v0_to_v1,
    migrate_v1_to_v2,
    migrate_v2_to_v3,
    migrate_v3_to_v4,
    migrate_v4_to_v5,
    migrate_v5_to_v6,
    migrate_v6_to_v7,
    migrate_v7_to_v8,
    migrate_v8_to_v9,
    migrate_v9_to_v10,
    migrate_v10_to_v11,
    migrate_v11_to_v12,
    migrate_v12_to_v13,
    migrate_v13_to_v14,
    migrate_v14_to_v15,
    migrate_v15_to_v16,
    migrate_v16_to_v17,
    migrate_v17_to_v18,
    migrate_v18_to_v19,
    migrate_v19_to_v20,
    migrate_v20_to_v21,
    migrate_v21_to_v22,
    migrate_v22_to_v23,
    migrate_v23_to_v24,
    migrate_v24_to_v25,
    migrate_v25_to_v26,
    migrate_v26_to_v27,
    migrate_v27_to_v28,
    migrate_v28_to_v29,
    migrate_v29_to_v30,
    migrate_v30_to_v31,
    migrate_v31_to_v32,
    migrate_v32_to_v33,
    migrate_v33_to_v34,
    migrate_v34_to_v35,
    migrate_v35_to_v36,
    migrate_v36_to_v37,
    migrate_v37_to_v38,
    migrate_v38_to_v39,
    migrate_v39_to_v40,
    migrate_v40_to_v41,
    migrate_v41_to_v42,
    migrate_v42_to_v43,
    migrate_v43_to_v44,
    migrate_v44_to_v45,
    migrate_v45_to_v46,
];

/// `v0 → v1`: bump the version. v0 predates any shipped config, so there is no
/// structural change to apply.
fn migrate_v0_to_v1(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 1)
}

/// `v1 → v2`: bump the version. v2 added the optional `web_subpath`
/// (`[[linked]]`) and `web_root` (`[[overrides]]`) keys, both of which default
/// when absent, so an in-place version bump is the entire migration.
fn migrate_v1_to_v2(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 2)
}

/// `v2 → v3`: the first *structural* migration. v2 stored enabled services as
/// `[services]\nenabled = ["redis", "mysql"]`; v3 stores per-service tables
/// `[services.redis]\nenabled = true`. Rewrite the `enabled` array (if present)
/// into those tables, then drop the `enabled` key. Anything else under
/// `[services]` is left untouched so a genuinely malformed table still fails the
/// (`deny_unknown_fields`) wire deserialisation that runs after migration.
fn migrate_v2_to_v3(value: &mut Value) -> Result<(), ConfigError> {
    if let Some(services) = value
        .as_table_mut()
        .and_then(|t| t.get_mut("services"))
        .and_then(Value::as_table_mut)
    {
        if let Some(Value::Array(enabled)) = services.remove("enabled") {
            for entry in enabled {
                if let Value::String(name) = entry {
                    let mut inst = toml::value::Table::new();
                    inst.insert("enabled".to_string(), Value::Boolean(true));
                    services.insert(name, Value::Table(inst));
                }
            }
        }
    }
    set_version(value, 3)
}

/// `v3 → v4`: bump the version. v4 added the optional `[mail]` section, which
/// defaults when absent, so an in-place version bump is the entire migration.
fn migrate_v3_to_v4(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 4)
}

/// `v4 → v5`: bump the version. v5 added the optional `[dumps]` table, which
/// defaults when absent, so an in-place version bump is the entire migration.
fn migrate_v4_to_v5(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 5)
}

/// `v5 → v6`: bump the version. v6 added the top-level `update_channel` scalar,
/// which defaults to `"stable"` when absent, so an in-place version bump is the
/// entire migration.
fn migrate_v5_to_v6(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 6)
}

/// `v6 → v7`: bump the version. v7 added the `[ports] fallback_http`/
/// `fallback_https` keys, which default to `8080`/`8443` when absent, so an
/// in-place version bump is the entire migration.
fn migrate_v6_to_v7(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 7)
}

/// `v7 → v8`: bump the version. v8 added the optional `[tunnel]` table, which
/// defaults (empty) when absent, so an in-place version bump is the entire
/// migration.
fn migrate_v7_to_v8(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 8)
}

/// `v8 → v9`: bump the version. v9 added the optional `[groups]` table, which
/// defaults (empty) when absent, so an in-place version bump is the entire
/// migration.
fn migrate_v8_to_v9(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 9)
}

/// `v9 → v10`: bump the version. v10 added the optional `[php.extensions]`
/// registry and the `wp_auto_login`/`wp_auto_login_user` keys (inside
/// `[[linked]]` and `[[overrides]]`), all of which default when absent, so an
/// in-place version bump is the entire migration.
fn migrate_v9_to_v10(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 10)
}

/// `v10 → v11`: bump the version. v11 added the optional `[domains]` table, which
/// defaults (empty) when absent, so an in-place version bump is the entire
/// migration.
fn migrate_v10_to_v11(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 11)
}

/// `v11 → v12`: bump the version. v12 added the top-level `symlink_protection`
/// scalar, which defaults to `true` when absent, so an in-place version bump is
/// the entire migration.
fn migrate_v11_to_v12(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 12)
}

/// `v12 → v13`: bump the version. v13 added the optional per-site
/// `front_controller` key (`[[linked]]` and `[[overrides]]`), which defaults to
/// auto when absent, so an in-place version bump is the entire migration.
fn migrate_v12_to_v13(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 13)
}

/// `v13 → v14`: bump the version. v14 added the optional `[[proxies]]` array and
/// `[proxy_rules]` table, both of which default to empty when absent, so an
/// in-place version bump is the entire migration.
fn migrate_v13_to_v14(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 14)
}

/// `v14 → v15`: the multi-instance services rework. v15 added the optional
/// per-instance `site` field and the `"{type}:{site}"` wire ids (both additive),
/// and made the `enabled` flag actually gate boot autostart. Before v15 the
/// daemon auto-started *every installed* engine regardless of `enabled`; to keep
/// a user's previously-installed engines (redis, the databases) starting with
/// Yerd across the upgrade, mark every existing single-instance engine
/// (colon-free key) `enabled = true`. Per-site entries don't exist yet at v14, so
/// none are affected.
fn migrate_v14_to_v15(value: &mut Value) -> Result<(), ConfigError> {
    if let Some(services) = value.get_mut("services").and_then(Value::as_table_mut) {
        for (key, inst) in services.iter_mut() {
            if !key.contains(':') {
                if let Some(table) = inst.as_table_mut() {
                    table.insert("enabled".to_string(), Value::Boolean(true));
                }
            }
        }
    }
    set_version(value, 15)
}

/// `v15 → v16`: bump the version. v16 added the optional
/// `[php.version_settings]` table, which defaults (empty) when absent, so an
/// in-place version bump is the entire migration. Installed versions are
/// discovered from disk, invisible to this pure step, so per-version tables
/// cannot (and need not) be seeded here.
fn migrate_v15_to_v16(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 16)
}

/// `v16 → v17`: bump the version. v17 added the top-level `mcp_enabled` scalar,
/// which defaults to `false` when absent, so an in-place version bump is the
/// entire migration.
fn migrate_v16_to_v17(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 17)
}

/// `v17 → v18`: bump the version. v18 added the optional `[php.directives]`
/// table, which defaults (empty) when absent, so an in-place version bump is
/// the entire migration. Installed versions are discovered from disk,
/// invisible to this pure step, so per-version tables cannot (and need not)
/// be seeded here.
fn migrate_v17_to_v18(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 18)
}

/// `v18 → v19`: bump the version. v19 added the top-level `lan_enabled` and
/// `lan_setup_port` scalars, which default when absent, so an in-place version
/// bump is the entire migration.
fn migrate_v18_to_v19(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 19)
}

/// `v19 → v20`: bump the version. v20 added the optional `[php.pool]` table
/// of per-version FPM pool settings, which defaults (empty) when absent, so an
/// in-place version bump is the entire migration. As with `[php.directives]`,
/// per-version tables cannot be seeded from a pure step.
fn migrate_v19_to_v20(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 20)
}

/// `v20 → v21`: bump the version. v21 added the optional `[route_rules]` table,
/// which defaults to empty when absent, so an in-place version bump is the
/// entire migration.
fn migrate_v20_to_v21(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 21)
}

/// `v21 → v22`: bump the version. v22 added the optional
/// `[services.<id>.overrides]` table of free-form service configuration
/// overrides, which defaults (empty) when absent, so an in-place version bump
/// is the entire migration.
fn migrate_v21_to_v22(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 22)
}

/// `v22 → v23`: bump the version. v23 added the optional `[domains.proxy]`
/// table of whole-host proxy domain deltas, which defaults to empty when
/// absent, so an in-place version bump is the entire migration.
fn migrate_v22_to_v23(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 23)
}

/// `v23 → v24`: bump the version. v24 added the optional `[tunnel.passwords]`
/// table of per-site share passwords, which defaults to empty when absent, so
/// an in-place version bump is the entire migration.
fn migrate_v23_to_v24(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 24)
}

/// `v24 → v25`: bump the version. v25 added the optional `[response_headers]`
/// table of per-site custom response headers, which defaults to empty when
/// absent, so an in-place version bump is the entire migration.
fn migrate_v24_to_v25(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 25)
}

/// `v25 → v26`: bump the version. v26 added the optional, unseeded
/// `ffi.enable` PHP setting, which is absent unless the user sets it, so an
/// in-place version bump is the entire migration.
fn migrate_v25_to_v26(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 26)
}

/// `v26 → v27`: bump the version. v27 added the optional `[node]` defaults and
/// `[node.sites]` per-project preferences, which default to empty when absent,
/// so an in-place version bump is the entire migration.
fn migrate_v26_to_v27(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 27)
}

/// `v27 → v28`: bump the version. v28 added the optional `[network]` outbound
/// proxy table, which defaults to system detection when absent, so an in-place
/// version bump is the entire migration.
fn migrate_v27_to_v28(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 28)
}

/// `v28 → v29`: bump the version. v29 added the optional `[php.xdebug]`
/// per-version table, which defaults to empty when absent, so an in-place
/// version bump is the entire migration.
fn migrate_v28_to_v29(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 29)
}

/// `v29 → v30`: bump the version. v30 added the optional `[favourites]` table,
/// which defaults to empty when absent, so an in-place version bump is the
/// entire migration.
fn migrate_v29_to_v30(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 30)
}

/// `v30 → v31`: bump the version. v31 added the optional `[parked.claims]` map,
/// which defaults to empty when absent, so an in-place version bump is the
/// entire migration.
fn migrate_v30_to_v31(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 31)
}

/// `v31 → v32`: bare version bump. v32 added `[tunnel] default_provider` and
/// the optional `[tunnel.ngrok]` table; both default when absent.
fn migrate_v31_to_v32(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 32)
}

/// `v32 → v33`: bare version bump. v33 added the optional
/// `[response_headers.proxy]` table of whole-host proxy headers, which
/// defaults to empty when absent.
fn migrate_v32_to_v33(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 33)
}

/// `v33 → v34`: a structural step, like [`migrate_v14_to_v15`]. v34 added the
/// optional `[added]` table of per-site added times. Upgrading copies
/// `[parked] paths` into `[added] baseline_pending` so the daemon records the
/// sites already under those roots as undated rather than stamping them "now",
/// which would make an upgrade look like a burst of recently added sites. This
/// is an upgrade baseline, not a backfill: no times are invented. A config with
/// no parked roots gains nothing, other keys under `[added]` are left
/// untouched, and a non-table `added` value is left for the wire
/// deserialisation to reject.
fn migrate_v33_to_v34(value: &mut Value) -> Result<(), ConfigError> {
    let root = value.as_table_mut().ok_or(ConfigError::Migration {
        reason: MigrationErrorReason::MissingVersion,
    })?;
    let roots: Vec<Value> = root
        .get("parked")
        .and_then(|p| p.get("paths"))
        .and_then(Value::as_array)
        .map(|paths| paths.iter().filter(|p| p.is_str()).cloned().collect())
        .unwrap_or_default();
    if !roots.is_empty() {
        let added = root
            .entry("added")
            .or_insert_with(|| Value::Table(toml::Table::new()));
        if let Some(table) = added.as_table_mut() {
            table.insert("baseline_pending".to_string(), Value::Array(roots));
        }
    }
    set_version(value, 34)
}

/// `v34 → v35`: a structural step. v35 added the optional `[insights]` table
/// (empty when absent) and made `[dumps] enabled` the global extension-capture
/// switch, on by default, with per-site recording chosen in Insights. An older
/// config's explicit `enabled = false` meant "no dumps anywhere", which v35
/// expresses by leaving every Insights site off, so upgrading sets
/// `dumps.enabled = true` once, creating `[dumps]` when absent. A non-table
/// `dumps` value is left for the wire deserialisation to reject.
fn migrate_v34_to_v35(value: &mut Value) -> Result<(), ConfigError> {
    let root = value.as_table_mut().ok_or(ConfigError::Migration {
        reason: MigrationErrorReason::MissingVersion,
    })?;
    let dumps = root
        .entry("dumps")
        .or_insert_with(|| Value::Table(toml::Table::new()));
    if let Some(table) = dumps.as_table_mut() {
        table.insert("enabled".to_string(), Value::Boolean(true));
    }
    set_version(value, 35)
}

/// `v35 → v36`: bump the version. v36 added the optional `[site_processes]`
/// and `[site_process_defaults]` tables, both default when absent.
fn migrate_v35_to_v36(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 36)
}

/// `v36 → v37`: bump the version. v37 added the optional `[laravel_rust]`
/// table, empty when absent.
fn migrate_v36_to_v37(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 37)
}

/// `v37 → v38`: bump the version. v38 added the optional `[laravel_go]`
/// table, empty when absent.
fn migrate_v37_to_v38(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 38)
}

/// `v38 → v39`: a structural step. v39 added the optional top-level `language`
/// scalar. A pre-v39 file comes from an install that predates translations,
/// so upgrading pins it to English (`language = "en"`) rather than switching
/// it to the OS language. Only a fresh install, which has no file, seeds the
/// language from the OS locale. An existing `language` key is left untouched.
fn migrate_v38_to_v39(value: &mut Value) -> Result<(), ConfigError> {
    let root = value.as_table_mut().ok_or(ConfigError::Migration {
        reason: MigrationErrorReason::MissingVersion,
    })?;
    root.entry("language")
        .or_insert_with(|| Value::String("en".to_string()));
    set_version(value, 39)
}

/// `v39 → v40`: bump the version. v40 added the optional top-level
/// `db_snapshot_keep` scalar, `None` when absent.
fn migrate_v39_to_v40(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 40)
}

/// `v40 → v41`: bump the version. v41 added the optional `[web_tools]` table.
fn migrate_v40_to_v41(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 41)
}

/// `v41 → v42`: bump the version. v42 added the optional `[lan_ports]`
/// table, empty when absent.
fn migrate_v41_to_v42(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 42)
}

/// `v42 → v43`: bump the version. v43 made `php` optional on `[[linked]]`;
/// existing entries keep theirs and stay pinned.
fn migrate_v42_to_v43(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 43)
}

/// `v43 → v44`: bump the version. v44 added the optional per-instance
/// `secondary_port`, which defaults to the type's second port when absent.
fn migrate_v43_to_v44(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 44)
}

/// `v44 → v45`: bump the version. v45 added the optional `[external_apps]`
/// table, empty when absent.
fn migrate_v44_to_v45(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 45)
}

/// `v45 → v46`: bump the version. v46 added the optional `worktree_location`,
/// `scanned_repos`, `[worktrees]` and `[[worktree_databases]]`, all empty or
/// default when absent.
fn migrate_v45_to_v46(value: &mut Value) -> Result<(), ConfigError> {
    set_version(value, 46)
}

/// Set the top-level `version` key, erroring if the root is not a table.
fn set_version(value: &mut Value, n: i64) -> Result<(), ConfigError> {
    let table = value.as_table_mut().ok_or(ConfigError::Migration {
        reason: MigrationErrorReason::MissingVersion,
    })?;
    table.insert("version".to_string(), Value::Integer(n));
    Ok(())
}

/// Reads the top-level `version` key.
///
/// TOML's grammar guarantees a table root, so the non-table branch is
/// unreachable through [`toml::from_str`]. It still exists as a defensive
/// `as_table()` check; tests in `mod tests` construct a non-table
/// [`Value`] directly to exercise it.
pub(crate) fn read_version(value: &Value) -> Result<u32, ConfigError> {
    let table = value.as_table().ok_or(ConfigError::Migration {
        reason: MigrationErrorReason::MissingVersion,
    })?;
    let v = table.get("version").ok_or(ConfigError::Migration {
        reason: MigrationErrorReason::MissingVersion,
    })?;
    let n = v.as_integer().ok_or(ConfigError::Migration {
        reason: MigrationErrorReason::NonIntegerVersion,
    })?;
    u32::try_from(n).map_err(|_| ConfigError::Migration {
        reason: MigrationErrorReason::NonIntegerVersion,
    })
}

/// Walks [`STEPS`] from `found` up to [`crate::CURRENT_VERSION`].
///
/// Caller has already verified `found < CURRENT_VERSION`.
pub(crate) fn up(value: &mut Value, found: u32) -> Result<(), ConfigError> {
    let mut current = found;
    while current < crate::CURRENT_VERSION {
        let idx = usize::try_from(current).map_err(|_| ConfigError::Migration {
            reason: MigrationErrorReason::MissingStep { from: current },
        })?;
        let step = STEPS.get(idx).ok_or(ConfigError::Migration {
            reason: MigrationErrorReason::MissingStep { from: current },
        })?;
        step(value)?;
        current = current.checked_add(1).ok_or(ConfigError::Migration {
            reason: MigrationErrorReason::MissingStep { from: current },
        })?;
    }
    Ok(())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use toml::Value;

    use super::*;

    #[test]
    fn steps_cover_every_version_below_current() {
        assert_eq!(STEPS.len(), crate::CURRENT_VERSION as usize);
    }

    #[test]
    fn current_version_pinned() {
        assert_eq!(crate::CURRENT_VERSION, 46);
    }

    #[test]
    fn v38_to_v39_pins_language_to_english() {
        let cases = [
            ("version = 38\n", "en"),
            ("version = 38\ntld = \"test\"\n", "en"),
            ("version = 38\nlanguage = \"fr\"\n", "fr"),
        ];
        for (src, want) in cases {
            let mut v: Value = toml::from_str(src).unwrap();
            migrate_v38_to_v39(&mut v).unwrap();
            assert_eq!(read_version(&v).unwrap(), 39, "{src}");
            assert_eq!(v["language"].as_str(), Some(want), "{src}");
        }
        let mut v: Value = toml::from_str("version = 38\ntld = \"test\"\n").unwrap();
        migrate_v38_to_v39(&mut v).unwrap();
        assert_eq!(v["tld"].as_str(), Some("test"));
    }

    #[test]
    fn v34_to_v35_forces_dumps_enabled() {
        let cases = [
            "version = 34\n",
            "version = 34\n[dumps]\nenabled = false\nport = 9000\n",
            "version = 34\n[dumps]\nenabled = true\n",
        ];
        for src in cases {
            let mut v: Value = toml::from_str(src).unwrap();
            migrate_v34_to_v35(&mut v).unwrap();
            assert_eq!(read_version(&v).unwrap(), 35, "{src}");
            assert_eq!(
                v.get("dumps")
                    .and_then(|d| d.get("enabled"))
                    .and_then(Value::as_bool),
                Some(true),
                "{src}"
            );
        }
    }

    #[test]
    fn v34_to_v35_keeps_other_dumps_keys() {
        let mut v: Value =
            toml::from_str("version = 34\n[dumps]\nenabled = false\nport = 9000\n").unwrap();
        migrate_v34_to_v35(&mut v).unwrap();
        assert_eq!(
            v.get("dumps")
                .and_then(|d| d.get("port"))
                .and_then(Value::as_integer),
            Some(9000)
        );
    }

    #[test]
    fn v33_to_v34_baselines_the_parked_roots() {
        let mut v: Value =
            toml::from_str("version = 33\n[parked]\npaths = [\"/a\", \"/srv\"]\n").unwrap();
        migrate_v33_to_v34(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 34);
        let pending: Vec<&str> = v
            .get("added")
            .and_then(|a| a.get("baseline_pending"))
            .and_then(Value::as_array)
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert_eq!(pending, ["/a", "/srv"]);
        assert!(v.get("parked").and_then(|p| p.get("paths")).is_some());
    }

    #[test]
    fn v33_to_v34_without_parked_roots_adds_nothing() {
        let mut v: Value = toml::from_str("version = 33\n").unwrap();
        migrate_v33_to_v34(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 34);
        assert!(v.get("added").is_none());
    }

    #[test]
    fn v33_to_v34_keeps_existing_added_keys() {
        let mut v: Value = toml::from_str(
            "version = 33\n[parked]\npaths = [\"/srv\"]\n[added.linked]\nblog = 5\n",
        )
        .unwrap();
        migrate_v33_to_v34(&mut v).unwrap();
        let added = v.get("added").unwrap();
        assert!(added
            .get("baseline_pending")
            .and_then(Value::as_array)
            .is_some());
        assert_eq!(
            added
                .get("linked")
                .and_then(|l| l.get("blog"))
                .and_then(Value::as_integer),
            Some(5)
        );
    }

    #[test]
    fn v16_to_v17_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 16\n").unwrap();
        migrate_v16_to_v17(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 17);
    }

    #[test]
    fn v17_to_v18_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 17\n").unwrap();
        migrate_v17_to_v18(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 18);
    }

    #[test]
    fn v18_to_v19_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 18\n").unwrap();
        migrate_v18_to_v19(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 19);
    }

    #[test]
    fn v19_to_v20_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 19\n").unwrap();
        migrate_v19_to_v20(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 20);
    }

    #[test]
    fn v20_to_v21_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 20\n").unwrap();
        migrate_v20_to_v21(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 21);
    }

    #[test]
    fn v21_to_v22_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 21\n").unwrap();
        migrate_v21_to_v22(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 22);
    }

    #[test]
    fn v22_to_v23_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 22\n").unwrap();
        migrate_v22_to_v23(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 23);
    }

    #[test]
    fn v23_to_v24_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 23\n").unwrap();
        migrate_v23_to_v24(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 24);
    }

    #[test]
    fn v24_to_v25_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str(
            "version = 24
",
        )
        .unwrap();
        migrate_v24_to_v25(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 25);
    }

    #[test]
    fn v25_to_v26_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 25\n").unwrap();
        migrate_v25_to_v26(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 26);
    }

    #[test]
    fn v26_to_v27_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 26\n").unwrap();
        migrate_v26_to_v27(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 27);
    }

    #[test]
    fn v27_to_v28_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 27\n").unwrap();
        migrate_v27_to_v28(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 28);
    }

    #[test]
    fn v28_to_v29_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 28\n[php]\ndefault = \"8.4\"\n").unwrap();
        migrate_v28_to_v29(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 29);
        assert_eq!(v["php"]["default"].as_str(), Some("8.4"));
    }

    #[test]
    fn v43_to_v44_is_a_bare_version_bump() {
        let mut v: Value =
            toml::from_str("version = 43\n[services.clickhouse]\nport = 8123\n").unwrap();
        migrate_v43_to_v44(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 44);
        assert_eq!(v["services"]["clickhouse"]["port"].as_integer(), Some(8123));
    }

    #[test]
    fn v44_to_v45_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 44\n[php]\ndefault = \"8.4\"\n").unwrap();
        migrate_v44_to_v45(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 45);
        assert_eq!(v["php"]["default"].as_str(), Some("8.4"));
    }

    #[test]
    fn v45_to_v46_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 45\n[php]\ndefault = \"8.4\"\n").unwrap();
        migrate_v45_to_v46(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 46);
        assert_eq!(v["php"]["default"].as_str(), Some("8.4"));
        assert_eq!(v.as_table().unwrap().len(), 2);
    }

    #[test]
    fn v32_to_v33_is_a_bare_version_bump() {
        let mut v: Value =
            toml::from_str("version = 32\n[tunnel]\ndefault_provider = \"ngrok\"\n").unwrap();
        migrate_v32_to_v33(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 33);
        assert_eq!(v["tunnel"]["default_provider"].as_str(), Some("ngrok"));
    }

    #[test]
    fn v31_to_v32_is_a_bare_version_bump() {
        let mut v: Value =
            toml::from_str("version = 31\n[tunnel.passwords]\nblog = \"pw\"\n").unwrap();
        migrate_v31_to_v32(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 32);
        assert_eq!(v["tunnel"]["passwords"]["blog"].as_str(), Some("pw"));
    }

    #[test]
    fn v30_to_v31_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 30\n[parked]\npaths = [\"/srv\"]\n").unwrap();
        migrate_v30_to_v31(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 31);
        assert_eq!(v["parked"]["paths"][0].as_str(), Some("/srv"));
    }

    #[test]
    fn v29_to_v30_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 29\n[php]\ndefault = \"8.4\"\n").unwrap();
        migrate_v29_to_v30(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 30);
        assert_eq!(v["php"]["default"].as_str(), Some("8.4"));
    }

    #[test]
    fn v27_file_loads_with_default_network() {
        let c = crate::Config::from_toml("version = 27\n").unwrap();
        assert_eq!(c.network, crate::NetworkSection::default());
    }

    #[test]
    fn v13_to_v14_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 13\n").unwrap();
        migrate_v13_to_v14(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 14);
    }

    #[test]
    fn v15_to_v16_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 15\n").unwrap();
        migrate_v15_to_v16(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 16);
    }

    #[test]
    fn v3_to_v4_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 3\n").unwrap();
        migrate_v3_to_v4(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 4);
    }

    #[test]
    fn v4_to_v5_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 4\n").unwrap();
        migrate_v4_to_v5(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 5);
    }

    #[test]
    fn v5_to_v6_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 5\n").unwrap();
        migrate_v5_to_v6(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 6);
    }

    #[test]
    fn v6_to_v7_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 6\n").unwrap();
        migrate_v6_to_v7(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 7);
    }

    #[test]
    fn v8_to_v9_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 8\n").unwrap();
        migrate_v8_to_v9(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 9);
    }

    #[test]
    fn v9_to_v10_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 9\n").unwrap();
        migrate_v9_to_v10(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 10);
    }

    #[test]
    fn v10_to_v11_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 10\n").unwrap();
        migrate_v10_to_v11(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 11);
    }

    #[test]
    fn v11_to_v12_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 11\n").unwrap();
        migrate_v11_to_v12(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 12);
    }

    #[test]
    fn v12_to_v13_is_a_bare_version_bump() {
        let mut v: Value = toml::from_str("version = 12\n").unwrap();
        migrate_v12_to_v13(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 13);
    }

    #[test]
    fn v14_to_v15_bumps_version_with_no_services_section() {
        let mut v: Value = toml::from_str("version = 14\n").unwrap();
        migrate_v14_to_v15(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 15);
    }

    #[test]
    fn v14_to_v15_enables_existing_single_instance_engines() {
        let mut v: Value = toml::from_str(
            "version = 14\n[services.redis]\nenabled = false\n[services.mysql]\nversion = \"8.4\"\n",
        )
        .unwrap();
        migrate_v14_to_v15(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 15);
        // A stopped-at-upgrade engine and an engine with no explicit flag both
        // become enabled, so they keep starting with Yerd after the upgrade.
        assert_eq!(v["services"]["redis"]["enabled"].as_bool(), Some(true));
        assert_eq!(v["services"]["mysql"]["enabled"].as_bool(), Some(true));
    }

    #[test]
    fn v2_to_v3_rewrites_enabled_array_into_service_tables() {
        let mut v: Value =
            toml::from_str("version = 2\n[services]\nenabled = [\"redis\", \"mysql\"]\n").unwrap();
        migrate_v2_to_v3(&mut v).unwrap();
        assert_eq!(read_version(&v).unwrap(), 3);
        let services = v.get("services").and_then(Value::as_table).unwrap();
        assert!(
            services.get("enabled").is_none(),
            "enabled array must be removed"
        );
        for name in ["redis", "mysql"] {
            let inst = services.get(name).and_then(Value::as_table).unwrap();
            assert_eq!(inst.get("enabled"), Some(&Value::Boolean(true)));
        }
    }

    #[test]
    fn read_version_accepts_canonical() {
        let v: Value = toml::from_str("version = 1").unwrap();
        assert_eq!(read_version(&v).unwrap(), 1);
    }

    #[test]
    fn read_version_rejects_missing_key() {
        let v: Value = toml::from_str("tld = \"test\"").unwrap();
        match read_version(&v) {
            Err(ConfigError::Migration {
                reason: MigrationErrorReason::MissingVersion,
            }) => {}
            other => panic!("expected MissingVersion, got {other:?}"),
        }
    }

    #[test]
    fn read_version_rejects_non_integer() {
        let v: Value = toml::from_str("version = \"1\"").unwrap();
        match read_version(&v) {
            Err(ConfigError::Migration {
                reason: MigrationErrorReason::NonIntegerVersion,
            }) => {}
            other => panic!("expected NonIntegerVersion, got {other:?}"),
        }
    }

    #[test]
    fn read_version_rejects_negative() {
        let v: Value = toml::from_str("version = -1").unwrap();
        match read_version(&v) {
            Err(ConfigError::Migration {
                reason: MigrationErrorReason::NonIntegerVersion,
            }) => {}
            other => panic!("expected NonIntegerVersion for negative, got {other:?}"),
        }
    }

    /// Pins the defensive non-table branch via a hand-constructed
    /// `Value::Integer(42)` - unreachable through `toml::from_str`
    /// (TOML's grammar guarantees a table root).
    #[test]
    fn read_version_rejects_non_table_root_via_constructed_value() {
        let v = Value::Integer(42);
        match read_version(&v) {
            Err(ConfigError::Migration {
                reason: MigrationErrorReason::MissingVersion,
            }) => {}
            other => panic!("expected MissingVersion via non-table branch, got {other:?}"),
        }
    }

    #[test]
    fn up_migrates_v1_to_current_via_steps_index_one() {
        let mut v: Value = toml::from_str("version = 1").unwrap();
        up(&mut v, 1).unwrap();
        assert_eq!(read_version(&v).unwrap(), crate::CURRENT_VERSION);
    }

    #[test]
    fn up_walks_v0_all_the_way_to_current() {
        let mut v: Value = toml::from_str("version = 0").unwrap();
        up(&mut v, 0).unwrap();
        assert_eq!(read_version(&v).unwrap(), crate::CURRENT_VERSION);
    }
}
