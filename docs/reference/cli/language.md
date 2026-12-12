# Language

`yerd language` shows or sets the interface language. One setting, stored by
the daemon in [`yerd.toml`](../configuration#language), drives the `yerd` CLI,
the desktop app (windows, tray and menus) and the daemon's own messages.

## Commands

| Command | Description |
| --- | --- |
| `yerd language` | Print the current language. Works with the daemon stopped. |
| `yerd language <en\|fr\|es\|nl\|de\|zh>` | Switch to English, French, Spanish, Dutch, German or Simplified Chinese. Needs the daemon running. |

Both accept `--json`, which prints `{"language":"fr"}`.

## Examples

```sh
yerd language          # Language: English (en)
yerd language fr       # Langue définie sur Français (fr).
yerd language es       # Idioma cambiado a Español (es).
yerd language nl       # Taal ingesteld op Nederlands (nl).
yerd language de       # Sprache auf Deutsch (de) gesetzt.
yerd language zh       # 已将语言设为简体中文（zh）。
```

The confirmation is printed in the new language. The desktop app follows within
a few seconds; the next `yerd` command uses the new language straight away.

## How the language is chosen

- **Saved preference.** The `language` in `yerd.toml` takes priority.
- **Automatic selection.** On first start, the daemon saves the OS language
  when Yerd supports it. For example, `fr_CA` selects French. On macOS a
  neutral `LANG=C` or `LC_ALL=C` in your shell falls through to the system language.
- **Chinese locales.** An explicit script takes priority over the region.
  `Hans` selects Simplified Chinese (even `zh-Hans-TW`) and `Hant` identifies
  Traditional Chinese (even `zh-Hant-CN`). Without a script, only `zh`, `zh-CN`
  (including `zh_CN.UTF-8`), `zh-SG` and `zh-MY` select Simplified Chinese.
  For Traditional Chinese (including `zh-TW`, `zh-HK` and `zh-MO`) and other
  unsupported locales, Yerd uses English and leaves `language` unset so it
  can pick up a supported language on a later start.
- **Upgrading from a release without languages:** Yerd stays in English.
  Change it with `yerd language` or in Settings.
- **Elevated commands** (`sudo yerd …`, `pkexec yerd …`) read the invoking
  user's setting, not root's.

The language can also be changed in the desktop app under **Settings › Appearance › Language**, or on the first screen of the first-run onboarding,
before the daemon is running (the choice is saved once it starts).

## What stays English

Translated text is for people, so anything a script might parse stays as it
is: `--json` output, error `code`s, MCP tool names, log files, the
`warning:` / `failed:` / `error:` prefixes on job output, and the column
headers and status values of tab-separated lists such as `yerd sites` and
`yerd services` (free-text notes in those lists are translated). Output from other
tools Yerd runs (Composer, npm, PHP, cloudflared, …) is not translated, and
technical causes quoted inside a message (such as an OS error) stay in English.
`clap`'s own `--help` flag descriptions, `[possible values: …]` labels and
argument-parsing errors also stay English.
