# yerd-i18n

`yerd-i18n` holds the translation catalogs for every Rust surface that shows
text to a person: the daemon ([yerdd](../binaries/yerdd)), the CLI
([yerd](../binaries/yerd)), [yerd-doctor](./yerd-doctor) and the desktop app's
Tauri bridge (tray, native menus and window titles). The Vue frontend has its
own vue-i18n catalogs under `apps/yerd-gui/src/i18n/`; the two sets of strings
don't overlap.

The crate is pure: no I/O, no async, no global mutable state. Catalogs are
[Project Fluent](https://projectfluent.org/) `.ftl` files embedded at build
time with `include_str!` and parsed once into one bundle per language.

```toml
# crates/yerd-i18n/Cargo.toml
[dependencies]
yerd-core     = { path = "../yerd-core" }
fluent-bundle = { workspace = true }
unic-langid   = { workspace = true }
thiserror     = { workspace = true }
```

## Why Fluent

Fluent handles CLDR plural rules (French treats `0` as singular, which naive
`{n} site(s)` code gets wrong), parses resources from `&str` so the catalogs
can be compiled in, and reports problems as error values rather than panics.
`rust-i18n`, `fluent-templates`, `gettext-rs` and a hand-rolled JSON map were
rejected: a process-global locale that races in parallel tests, extra build
machinery, a C dependency, or no plural support.

## File map

| Path | Contents |
| --- | --- |
| `src/lib.rs` | `tr`, the `tr!` macro, `has_message`, `resolve_language`, `LanguageCell`, `Arg`, the embedded catalogs and the bundle cache. |
| `src/error.rs` | `I18nError`. |
| `locales/<lang>/*.ftl` | One file per area: `common`, `daemon` (split into `daemon`, `daemon-sites`, `daemon-services`, `daemon-tools`, `daemon-tunnel`, `daemon-create`), `doctor`, `cli`, `help`, `desktop`. The list is `CATALOG_FILES` in `src/lib.rs`. |
| `tests/catalogs.rs` | Parse, duplicate, en/fr/es/nl/de parity and per-message variable parity checks. |
| `tests/keys_used_exist.rs` | Scans the daemon, CLI, doctor and Tauri sources for `tr!(lang, "…")` / `t!("…")` and checks each id exists in English. |

## Public API

- `tr(lang, id, args) -> String` and `tr!(lang, "id", name = value, …)`. Lookup
  order is the requested language, then English, then the raw id. Nothing
  panics.
- `Arg::{Text, Number}` with `From` impls for strings and integers. Pass
  ports, versions, PIDs and paths as text; only plural-selecting counts as
  numbers.
- `has_message(lang, id)`: whether that language's own catalog has the id.
- `resolve_language(configured, os_tag)`: the configured language, else the OS
  locale tag mapped by `Language::from_locale_tag`, else English.
- `LanguageCell`: a lock-free holder a binary uses for its process-wide
  language. The CLI and the Tauri bridge each own a `static` one; the daemon
  keeps one per `DaemonState` so tests never share it.

## Where the language comes from

The daemon owns the `language` key in [`yerd.toml`](../../reference/configuration#language)
and seeds it from the OS locale (behind `yerd-platform`'s `LocaleSource`) on
start whenever it is unset: on a fresh install, and on an existing v39
`yerd.toml` without a `language` key. Pre-translation installs are pinned to
English instead: a pre-v39 file by the v38→v39 migration, and an install with a
CA but no `yerd.toml` by the daemon (`is_pre_translation_install`). The CLI
reads it from `yerd.toml` before parsing arguments, falling back to the OS
locale. The CLI and the desktop app apply the same pre-translation check before
their own OS-locale fallback, so such an install renders in English before the
daemon has saved it. The Tauri bridge seeds the same way and then follows
`StatusReport.language`. A daemon run with the dev-only `yerdd --config <path>`
writes elsewhere, so the CLI's language lookup does not see it.

## Adding a message

1. Pick a key `<area>-<module>-<slug>` (for example `daemon-config-save-failed`)
   and add it to `locales/en/<area>.ftl` with the English text moved verbatim.
2. Add the French (formal "vous"), Spanish ("tú"), Dutch (informal "je") and
   German (informal "du") translations with the same `$variables` to
   `locales/fr/<area>.ftl`, `locales/es/<area>.ftl`, `locales/nl/<area>.ftl`
   and `locales/de/<area>.ftl`. The key must exist in every locale, but if you
   can't translate, copy the English text and leave that locale unticked in the
   PR template's Maintainers section; a maintainer translates it before merge.
3. Call it with a literal key: `tr!(lang, "daemon-config-save-failed", error = e.to_string())`,
   or `t!("cli-…")` inside the CLI.
4. Run `cargo test -p yerd-i18n`.

## Translation rules

- Product names, commands, flags, paths, `.test` and code in backticks are
  never translated.
- French puts an ASCII space before `:`, `?` and `!`; Spanish uses opening `¿`
  and `¡`; Dutch uses no space before `:`, `?` and `!`; German puts no space
  before them either and quotes prose with „…“.
- Job-log wire prefixes (`warning:`, `failed:`, `error: `, `{site}: `) are
  parsed by clients, so they stay outside the catalogs; only the text after
  them is translated.
- Job phase names (every `jobs.set_phase(..)` argument) and the PHP install
  `Downloading {file}: X MB / Y MB` progress line are also matched or parsed by
  the GUI, so they stay English literals.
- Technical causes interpolated into a message (library error text, OS errors)
  stay English.
- Fluent ids allow only `[a-zA-Z][a-zA-Z0-9_-]*`. Quote leading or trailing
  spaces and text starting with `[`, `*` or `.` as `{" "}`-style literals, and
  escape braces as `{"{"}`.

## MSRV

The crate keeps the workspace's 1.77 MSRV. `tinystr` (pulled in through
`unic-langid`) is held at 0.8.0 in `Cargo.lock`, because later 0.8 releases
need rustc 1.81 or newer; see the MSRV pin notes in the root `Cargo.toml`.
