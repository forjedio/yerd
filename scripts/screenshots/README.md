# Docs screenshots

Takes the GUI screenshots used on [yerd.app](https://yerd.app). It runs the real GUI
(`apps/yerd-gui`) on a Vite dev server in a plain Chromium, with the Tauri IPC
mocked by `mock.js`, so no daemon and no Tauri build is needed. Every shot is
captured in dark and light for each docs language (en, fr, es, de, nl, zh).

This is opt-in: nothing here is installed by the root project, the GUI or the
Cargo workspace.

## Setup

```sh
(cd apps/yerd-gui && npm ci)               # the harness uses the GUI's own Vite
npm --prefix scripts/screenshots run setup # installs Playwright + sharp, then Chromium
```

Set `CHROME=/path/to/chromium` to use another Chromium binary.

## Run

```sh
npm --prefix scripts/screenshots run shoot                            # everything
npm --prefix scripts/screenshots run shoot -- --project=fr-dark       # one language and theme
npm --prefix scripts/screenshots run shoot -- --project='*-light'     # one theme
npm --prefix scripts/screenshots run shoot -- --project='de-*'        # one language
SHOT=sites,mail npm --prefix scripts/screenshots run shoot            # chosen shot ids
```

Filters combine. The harness starts Vite on port 1430 (so a running `tauri dev`
on 1420 is not touched), loads every route once to warm it up, captures with 4
workers, then stops Vite. If a shot is flaky under load, add `-- --workers=1`.

## Outputs

- **Images:** `docs/public/images/<id>-<theme>.webp` for English and
  `docs/public/images/<lang>/<id>-<theme>.webp` for the others, as WebP (quality 90).
- **Contact sheet:** `scripts/screenshots/output/report/index.html`, rewritten after
  every run. It shows every shot in the manifest from the images on disk, one
  section per language (with a sticky nav), three images per row, each shot dark
  then light. Shots this run captured are marked written, failed ones show their
  error, warnings are listed under the image, and the rest read "not run this
  time", so a filtered run never hides the others. `output/` is gitignored.
- **Summary:** printed at the end: images written, failures, then warnings grouped
  by shot, or "No shots ran." (and the warm-up error) when nothing was captured.

Warnings never fail the run:

- `unmocked IPC: <cmd> <args>`: the screen called a command `mock.js` does not
  answer. It got `{ type: "ok" }`, which may render an empty state. Add the
  command to the mock if the shot needs it. The welcome journey always reports
  `set_autostart_daemon`, `set_autostart_gui` and `set_gui_minimized`; they are
  harmless.
- `console error: ...` and `page error: ...` from the app's own origin. Errors from
  other origins (the mocked contributor avatars, the tracking pixel in a fixture
  email) are ignored.

A failed step (timeout, a selector that matches nothing or more than one element,
a missing catalog or Fluent key, an unknown custom step) fails that shot and the
run exits non-zero.

## Adding a shot

Add an entry to `shots` in `shots.ts`; its `id` is the output file name.

| Field | Meaning |
| --- | --- |
| `id` | Output base name: `<id>-<theme>.webp`. |
| `route` | GUI route, loaded as `/#<route>`, e.g. `/sites`. |
| `mock` | `window.__SHOT` options for `mock.js` (`gui`, `daemon`, `onboarding`, `settings`, `shares`, `diagnoses`, `toolUpdates`, `serviceUpdates`, `worktrees`, `mailScheme: "opposite"`, ...), or a function of `{ lang, L, ftl }` for language-dependent data (see the doctor shots). Most GUI shots want `gui: true`. |
| `viewport` | CSS size, default 1312x860. |
| `dsf` | Device scale factor, default 1.25 (1640px wide). Dialog crops use 2. |
| `steps` | Actions, run in order after the page settles. |
| `crop` | `"dialog"` captures only the topmost `[role="dialog"]`. |
| `keepMouse` | Leave the mouse where the last step put it (for hover states). |

Steps:

| Step | Does |
| --- | --- |
| `{ click: T }`, `{ hover: T }`, `{ focus: T }` | The action on the target. |
| `{ fill: T, value }` | Types `value` into an input. |
| `{ press: "Meta+k", on?: T }` | A key press, on the page or on a target. |
| `{ select: T, value }` / `{ select: T, labelContains }` | Picks an `<option>` by value, or the first whose label contains the text. |
| `{ check: T }` | Clicks a switch unless `aria-checked` is already `"true"`. |
| `{ scroll: T, block?, closest? }` | `scrollIntoView` on the target, or on `target.closest(closest)`. |
| `{ waitFor: T }` | Waits for the target to be visible. |
| `{ wait: ms }` | A fixed pause. |
| `{ clock: ms }` | Moves the frozen clock to 2026-11-27 11:03:20 + `ms`. |
| `{ custom: name, args }` | A procedural step from `custom-steps.ts`. |

Targets (`T`):

- A string is a Playwright selector that must match exactly one element. `{t:key}`
  inserts the GUI catalog string for `key` in the shot language, and
  `{t:key|name=value}` fills its placeholders:
  `[aria-label="{t:sites.actions.moreLabel|site=acme-shop}"]`.
- `{ css, text?, visible?, nth? }` filters `css` by text, optionally to visible
  elements, then picks `nth` (`-1` is the last). Use it whenever a selector can
  match more than one element.
- `text` is a catalog key (`"sites.view.newSite"`), `{ key, params }`, or
  `{ raw: "Rust" }` for literals that are not translated.

Always match text through catalog keys (`apps/yerd-gui/src/i18n/locales/en.json`),
never English, so one entry works in every language. Reach for a `custom` step only
when the flow needs logic (loops, conditionals); repeated sequences are plain
`Step[]` helpers in `shots.ts`.

Try a new shot with `SHOT=<id> npm --prefix scripts/screenshots run shoot -- --project=en-dark`,
then check it in the contact sheet.

### Gotchas

- **App version:** the mock reports the app and daemon as `2.x.x` on purpose, so a
  release does not need every shot retaken just to change the version label. Keep it
  that way; do not put a real version in `mock.js`.
- **Daemon status:** the sidebar's Running state, version and badges come from the
  `status` report in `mock.js`. A missing field there reads as "daemon down". For a
  daemon-down shot use `daemon: "down"`, which keeps the first two status calls
  reachable so the app does not auto-start the daemon.
- **Tall dialogs:** a dialog taller than the viewport scrolls. Give that shot a
  taller `viewport`, as `php-install` and `insights-settings` do (1000).
- **Window controls:** `get_title_bar_style: "auto"` and a focused window in the
  mock make the macOS traffic lights render in colour.
- **Shortcuts:** the browser reports macOS as its platform (`page-setup.ts`), so
  shortcut hints read Command and `Meta+k` opens the command palette on any host.
- **Time:** the clock is frozen and the timezone is Europe/London, so relative
  times are stable on any machine.

## Embedding

```md
<ThemedImage light="/images/<id>-light.webp" dark="/images/<id>-dark.webp" alt="..." />
```

Localised pages pick up `images/<lang>/` variants automatically when they exist.
