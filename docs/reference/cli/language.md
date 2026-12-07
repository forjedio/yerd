# Language

`yerd language` shows or sets the interface language. One setting, stored by
the daemon in [`yerd.toml`](../configuration#language), drives the `yerd` CLI,
the desktop app (windows, tray and menus) and the daemon's own messages.

## Commands

| Command | Description |
| --- | --- |
| `yerd language` | Print the current language. Works with the daemon stopped. |
| `yerd language <en\|fr\|es\|nl\|de>` | Switch to English, French, Spanish, Dutch or German. Needs the daemon running. |

Both accept `--json`, which prints `{"language":"fr"}`.

## Examples

```sh
yerd language          # Language: English (en)
yerd language fr       # Langue définie sur Français (fr).
yerd language es       # Idioma cambiado a Español (es).
yerd language nl       # Taal ingesteld op Nederlands (nl).
yerd language de       # Sprache auf Deutsch (de) gesetzt.
```

The confirmation is printed in the new language. The desktop app follows within
a few seconds; the next `yerd` command uses the new language straight away.

## How the language is chosen

- **After the daemon's first start:** the `language` saved in `yerd.toml`.
- **Before that:** the OS locale. A `fr*` locale picks French, `es*` picks
  Spanish, `nl*` picks Dutch, `de*` picks German, anything else English. The
  daemon seeds the setting from the same locale on its first start and saves
  it, but only when the locale is English, French, Spanish, Dutch or German: on
  any other locale it stays unset, so Yerd picks the
  language up later if you switch the OS to one it ships. On macOS a neutral
  `LANG=C` or `LC_ALL=C` in your shell falls through to the system language.
- **Upgrading from a release without the setting:** the first start after the
  upgrade counts as a first start, so on a French, Spanish, Dutch or German OS
  Yerd switches to that language. The same goes for a German OS whose language
  was never set because German had not shipped yet: the first start after
  upgrading to a release with German switches Yerd to German. Run
  `yerd language en` to switch back.
- **Elevated commands** (`sudo yerd …`, `pkexec yerd …`) read the invoking
  user's setting, not root's.

The language can also be changed in the desktop app under **Settings › General
› Appearance › Language**, or on the first screen of the first-run onboarding,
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
