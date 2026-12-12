---
applyTo: "crates/yerd-i18n/**/*.rs"
---

# yerd-i18n — Rust-side translation catalogs

Project Fluent catalogs (English, French, Spanish, Dutch, German, Simplified Chinese)
for every Rust surface that shows text to a user: the daemon, the CLI, the
doctor and the Tauri bridge.

**Layer:** strictly pure. Sync, no I/O, no async. Depends only on `yerd-core`
(for `Language`) and the Fluent crates. Crate root carries
`#![forbid(unsafe_code)]`.

## Owns

- The `.ftl` catalogs under `locales/<lang>/*.ftl`, one file per surface area
  (daemon messages are split by area into `daemon*.ftl`; the list lives in
  `CATALOG_FILES`), embedded with `include_str!` and parsed once into one
  bundle per language.
- `tr(lang, id, args)` and the `tr!` macro, `has_message`, `resolve_language`,
  and the `LanguageCell` type.

## Must not

- Read catalogs, the environment or the OS locale at runtime. Catalogs are
  compiled in; the OS locale is read behind `yerd-platform`'s `LocaleSource`.
- Keep a global mutable language. Callers pass the `Language` they render in;
  a binary that needs a process-wide language owns its own `LanguageCell`.
- Panic on a missing message or a formatting problem: fall back to English,
  then to the id.

## Conventions

- Keys are `<area>-<module>-<slug>` with areas `common`, `daemon`, `doctor`,
  `cli`, `help`, `desktop`. Fluent ids allow only `[a-zA-Z][a-zA-Z0-9_-]*`.
- Keys are string literals at every call site (`tr!(lang, "daemon-...")`), so
  the key-usage test can find them. Enum-to-text goes through a `match` that
  returns literal keys. The CLI help walker is the only computed-key exception.
- English text moves into the catalog verbatim. Every key added to `en` must
  exist in fr, es, nl, de and zh in the same change with the same `$variables`
  (the parity tests require it). Translations use French (formal "vous"),
  Spanish ("tú"), Dutch (informal "je"), German (informal "du") and
  Simplified Chinese. A contributor who can't translate copies the English
  text and leaves that locale unticked in the PR template's Maintainers
  section; a maintainer translates it before merge.
- French puts an ASCII space before `:`, `?` and `!`; German puts none and
  quotes prose with „…“.
- Ports, versions, PIDs and paths are passed as text; only counts that select a
  plural form are passed as numbers. Bundles never use Unicode isolation marks.
- Job-log wire prefixes (`warning:`, `failed:`, `error: `, `{site}: `) never go
  in a catalog; only the text after them is translated.
- Other wire tokens stay English Rust literals too: job phase names (every
  `jobs.set_phase(..)` argument, which the GUI matches against its phase lists)
  and the PHP install `Downloading {file}: X MB / Y MB` progress line, which
  the GUI parses.
- Column headers and status values of the CLI's tab-separated lists render
  through `map.rs`'s `en!` macro (always English) so scripts can match them;
  free text in those lists uses `t!`. Daemon log-only text (such as
  `mutate::Applied.summary`) is built with `Language::En`.

## Tests / invariants

- `tests/catalogs.rs` — every file parses with no duplicate ids; fr, es, nl,
  de and zh define exactly the en ids (per-command `help-*` ids excepted, those are
  checked against the clap tree by the CLI); every id uses the same
  `$variables` in every language.
- `tests/keys_used_exist.rs` — every literal id used by the daemon, CLI, doctor
  and desktop bridge exists in `en`.

## Review checklist

- [ ] No I/O, env read or global mutable state added.
- [ ] New keys exist in en, fr, es, nl, de and zh with the same variables
      (English copies allowed until a maintainer translates).
- [ ] Call sites use literal keys; wire prefixes stay outside the catalogs.
- [ ] `cargo test -p yerd-i18n` passes.
