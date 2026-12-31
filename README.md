<div align="center">

<a href="https://yerd.app">
  <img src="https://yerd.app/images/social-card.png?v=2" alt="Yerd - Local PHP, without the weight. Every project in a parked folder is live on its own .test domain - HTTPS, per-site PHP, databases and mail. One tiny Rust daemon, and no Docker anywhere." width="840" />
</a>

<br />
<br />

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)
[![Platforms: macOS · Linux](https://img.shields.io/badge/platforms-macOS%20%C2%B7%20Linux-success.svg)](#-install)
[![Built with Rust](https://img.shields.io/badge/built%20with-Rust-orange.svg)](https://www.rust-lang.org)
[![Latest release](https://img.shields.io/github/v/release/forjedio/yerd?color=3a63ee&label=release)](https://github.com/forjedio/yerd/releases/latest)
[![Docs deploy](https://github.com/forjedio/yerd/actions/workflows/docs.yml/badge.svg)](https://github.com/forjedio/yerd/actions/workflows/docs.yml)

### Local PHP, without the weight.

**Free · open source · rootless · no Docker · one Rust daemon under 32 MB**

[**Website**](https://yerd.app) ·
[**Get started**](https://yerd.app/guide/getting-started) ·
[**Download**](https://github.com/forjedio/yerd/releases/latest) ·
[**What's new in 2.1.3**](https://yerd.app/releases/v2-1-3) ·
[**Compare**](https://yerd.app/vs/)

📖 Docs in
[English](https://yerd.app) ·
[Français](https://yerd.app/fr/) ·
[Español](https://yerd.app/es/) ·
[Nederlands](https://yerd.app/nl/) ·
[Deutsch](https://yerd.app/de/) ·
[简体中文](https://yerd.app/zh/)

</div>

---

Yerd is a local PHP development environment for **macOS and Linux**. Park a
folder and every project in it is live on its own `.test` domain, over trusted
HTTPS, with its own PHP and Node versions. Databases, caches, S3 storage, mail
capture, request insights, dev processes and public share links come with it,
all running as native processes under one small daemon.

It ships as a **single desktop app**, and the `yerd` CLI comes inside it. The
app and the CLI are both clients of the same daemon, so anything you click you
can also script, and the two never disagree.

<div align="center">
<a href="https://yerd.app/guide/desktop-app">
<picture>
  <source media="(prefers-color-scheme: light)" srcset="https://yerd.app/images/overview-light.webp" />
  <img src="https://yerd.app/images/overview-dark.webp" alt="The Overview dashboard in the Yerd desktop app: sites, services and PHP versions at a glance" width="840" />
</picture>
</a>
</div>

## ✨ Highlights

<table>
<tr>
<td width="50%" valign="top">

**🚀 Zero-config sites**<br />
Drop a project in a parked folder and it's live at `<name>.test`, with the
framework and web root detected. Add extra domains, subdomains and wildcards per
site.

</td>
<td width="50%" valign="top">

**🔒 Trusted HTTPS**<br />
A local certificate authority issues a certificate per site on demand. No
`mkcert`, no browser warnings, no OpenSSL anywhere.

</td>
</tr>
<tr>
<td valign="top">

**🐘 PHP per site**<br />
PHP 8.2 to 8.5 (plus opt-in legacy 7.4, 8.0 and 8.1), pinned per site, with
per-version ini settings, custom extensions, pcov coverage and a one-click
Xdebug toggle.

</td>
<td valign="top">

**🟢 Node, Composer and friends**<br />
Node per project from `.nvmrc`, plus Composer, Bun, pnpm, the Laravel
installer, WP-CLI, rustup and Go, installed on demand as standalone binaries.

</td>
</tr>
<tr>
<td valign="top">

**🗄️ Native services**<br />
MySQL, MariaDB, PostgreSQL, MongoDB, ClickHouse, Redis (Valkey), Meilisearch, Elasticsearch, S3-compatible
storage and Laravel Reverb. Create databases, back them up, and snapshot them
before a risky migration.

</td>
<td valign="top">

**📊 Insights**<br />
Latency, throughput and where each request spends its time, with N+1 queries
detected for you and a live feed of dumps, queries and logs.

</td>
</tr>
<tr>
<td valign="top">

**⚙️ Processes on demand**<br />
Vite, Horizon, queue workers and the scheduler start on a site's first request
and stop when it goes idle, with rotated logs.

</td>
<td valign="top">

**📬 Mail capture and Tinker**<br />
Every email your apps send is caught locally and readable in the app. Run a
Tinker snippet against any Laravel site from the app or the terminal.

</td>
</tr>
<tr>
<td valign="top">

**🌍 Share and LAN**<br />
Share a site publicly through Cloudflare Tunnel, ngrok or zrok, optionally with
a password, or open your `.test` sites from a phone on your network.

</td>
<td valign="top">

**🔀 Proxies and routing**<br />
Reverse-proxy any local port to a `.test` domain, route path prefixes for nested
front controllers and SPAs, and set custom response headers.

</td>
</tr>
<tr>
<td valign="top">

**🦀 Laravel, in PHP, Rust and Go**<br />
Create Laravel, WordPress and Composer projects in a few clicks, and serve
Laravel Rust and Laravel Go apps with their dev servers managed for you.

</td>
<td valign="top">

**🤖 Built for AI agents**<br />
A built-in MCP server lets Claude Code, Cursor and others manage sites,
databases, mail, insights and processes.

</td>
</tr>
<tr>
<td valign="top">

**🌐 Speaks your language**<br />
The app, CLI and docs support English, French, Spanish, Dutch, German and
Simplified Chinese.

</td>
<td valign="top">

**🛡️ Rootless and self-diagnosing**<br />
Setup elevates once and daily use never does. `yerd doctor` explains what's
wrong and fixes the safe problems for you.

</td>
</tr>
</table>

## 🖼️ A look inside

<table>
<tr>
<td width="50%" align="center">
<a href="https://yerd.app/guide/sites">
<picture>
  <source media="(prefers-color-scheme: light)" srcset="https://yerd.app/images/sites-light.webp" />
  <img src="https://yerd.app/images/sites-dark.webp" alt="The Sites page: parked and linked sites beside the selected site's PHP and Node versions, HTTPS and domains" />
</picture>
</a>
<br /><sub><b>Sites</b> · every project, its PHP, Node, HTTPS and domains</sub>
</td>
<td width="50%" align="center">
<a href="https://yerd.app/guide/laravel-dumps">
<picture>
  <source media="(prefers-color-scheme: light)" srcset="https://yerd.app/images/insights-overview-light.webp" />
  <img src="https://yerd.app/images/insights-overview-dark.webp" alt="The Insights overview for a site: latency, throughput, where the time goes and detected issues" />
</picture>
</a>
<br /><sub><b>Insights</b> · latency, time breakdown and N+1 detection</sub>
</td>
</tr>
<tr>
<td align="center">
<a href="https://yerd.app/guide/site-processes">
<picture>
  <source media="(prefers-color-scheme: light)" srcset="https://yerd.app/images/site-processes-light.webp" />
  <img src="https://yerd.app/images/site-processes-dark.webp" alt="The Processes card for a site with Vite, Horizon and a scheduler" />
</picture>
</a>
<br /><sub><b>Processes</b> · Vite and Horizon, started only when you need them</sub>
</td>
<td align="center">
<a href="https://yerd.app/guide/services">
<picture>
  <source media="(prefers-color-scheme: light)" srcset="https://yerd.app/images/services-light.webp" />
  <img src="https://yerd.app/images/services-dark.webp" alt="The Services page with databases, caches and storage" />
</picture>
</a>
<br /><sub><b>Services</b> · databases, caches and S3, all native</sub>
</td>
</tr>
<tr>
<td align="center">
<a href="https://yerd.app/guide/mail">
<picture>
  <source media="(prefers-color-scheme: light)" srcset="https://yerd.app/images/mail-light.webp" />
  <img src="https://yerd.app/images/mail-dark.webp" alt="The Mail page with a captured email open" />
</picture>
</a>
<br /><sub><b>Mail</b> · every outgoing email, caught locally</sub>
</td>
<td align="center">
<a href="https://yerd.app/guide/php-versions">
<picture>
  <source media="(prefers-color-scheme: light)" srcset="https://yerd.app/images/php-light.webp" />
  <img src="https://yerd.app/images/php-dark.webp" alt="The PHP page: installed versions beside a version's settings, extensions and Xdebug switch" />
</picture>
</a>
<br /><sub><b>PHP</b> · versions, ini settings, extensions and Xdebug</sub>
</td>
</tr>
</table>

## 🆕 New in 2.1.3

ClickHouse and Elasticsearch as managed services · a local `.yerd.local.toml`
that keeps your own changes out of the committed `.yerd.toml` · your preferred
editor and terminal, plus `yerd edit` and `yerd term` · install on macOS with
Homebrew.

**[Read the 2.1.3 release notes →](https://yerd.app/releases/v2-1-3)**

## 🚀 New in 2.1.2

Per-site LAN ports with QR codes for your phone · Adminer as a one-click
database manager · patch updates for installed services · your own TLD instead
of `.test` · import sites from Herd, Valet, Lerd, Flock and EnvKit · a quick
site panel in the macOS menu bar · NixOS support · the app and docs in
Simplified Chinese.

**[Read the 2.1.2 release notes →](https://yerd.app/releases/v2-1-2)**

## ✨ New in 2.1.1

Insights for request performance and N+1 detection · on-demand site processes ·
Laravel Rust and Laravel Go sites · S3-compatible storage · MongoDB · database
snapshots · Tinker from the app and the CLI · the app and docs in French,
Spanish, Dutch and German.

**[Read the 2.1.1 release notes →](https://yerd.app/releases/v2-1-1)**

## 🎨 New in 2.1.0

A fully redesigned desktop app with ⌘K search · per-project Node versions ·
built-in Xdebug · a committed `.yerd.toml` with `yerd init` · routing rules and
custom response headers · Cloudflare, ngrok and zrok sharing · service config
overrides and client tools on your `PATH` · headless server installs ·
corporate proxy support.

**[Read the 2.1.0 release notes →](https://yerd.app/releases/v2-1-0)**

## ⚖️ How Yerd compares

Every tool below serves `.test` sites over trusted HTTPS with a PHP version per
project. These are the rows where they differ.

|  | **Yerd** | Laravel Herd | Lerd | Flock | EnvKit |
|---|:---:|:---:|:---:|:---:|:---:|
| Price | **Free** | Free<br />Pro $99/yr | Free | Free | Free |
| Open source | ✅<br />MIT | ❌ | ✅<br />MIT | 🟡<br />AGPL-3.0 | ❌ |
| macOS | ✅ | ✅ | 🟡<br />Podman VM | ✅ | ✅ |
| Linux | ✅ | ❌ | ✅ | ✅ | ✅ |
| Windows | ⏳<br />Planned | ✅ | 🟡<br />WSL2 | ✅ | ✅ |
| Runs without containers | ✅ | ✅ | ❌ | ✅ | ✅ |
| MySQL, PostgreSQL, Redis free | ✅ | 🟡<br />Pro | ✅ | ✅ | ✅ |
| Mail capture free | ✅ | 🟡<br />Pro | ✅ | ✅ | ✅ |
| Dumps and query capture free | ✅ | 🟡<br />Pro | ✅ | ✅ | ✅ |
| Queue and Vite processes per site | ✅ | ✅ | ✅ | ❌ | ✅ |
| Public share links | ✅<br />Cloudflare, ngrok, zrok | ✅<br />Expose | ✅<br />Six providers | ✅<br />Cloudflare | ✅ |

<sub>From each project's own documentation, December 2026. The full,
honest write-ups, including where the others are the better pick:
[all alternatives](https://yerd.app/vs/) ·
[vs Laravel Herd](https://yerd.app/vs/laravel-herd) ·
[vs Lerd](https://yerd.app/vs/lerd) ·
[vs Flock](https://yerd.app/vs/flock) ·
[vs EnvKit](https://yerd.app/vs/envkit)</sub>

## 📦 Install

On macOS (Apple Silicon), install with [Homebrew](https://brew.sh):

```sh
brew install --cask forjedio/tap/yerd
```

Switching from the `.dmg`? Use `brew install --cask --adopt forjedio/tap/yerd`.

Otherwise, grab the latest release from the
[releases page](https://github.com/forjedio/yerd/releases/latest). PHP,
services and tools are downloaded on demand, only when you ask for them.

| Platform | Download | Install |
|---|---|---|
| macOS (Apple Silicon), without Homebrew | `Yerd_MacOS_AppleSilicon_v<ver>.dmg` | Open it, drag Yerd to Applications |
| Debian / Ubuntu (x86-64, arm64) | `Yerd_Linux_<arch>_v<ver>.deb` | `sudo apt install ./Yerd_Linux_<arch>_v<ver>.deb` |
| Fedora (x86-64, arm64) | `Yerd_Linux_<arch>_v<ver>.rpm` | `sudo dnf install ./Yerd_Linux_<arch>_v<ver>.rpm` |
| Arch (x86-64) | `Yerd_Linux_x86_64_v<ver>.pkg.tar.zst` | `sudo pacman -U ./Yerd_Linux_x86_64_v<ver>.pkg.tar.zst` |
| Servers (no GUI) | headless tarball | `curl -fsSL https://yerd.app/install.sh \| sh` |

<sub>`<ver>` is the version with dashes, such as `2-1-1`; `<arch>` is `x86_64`
or `Arm64`.</sub>

On first launch a short onboarding walks you through a **one-time** elevation
that trusts the local CA, routes `*.test` and allows ports 80 and 443.
Everything after that runs as your user. On macOS, enable the `yerd` command
from *Settings → Integrations and security → Terminal CLI*; on Linux it's
already on your `PATH`.

<details>
<summary><b>Headless servers, Arch notes and more</b></summary>

<br />

**Headless.** On a server you only reach over SSH, install just the CLI, daemon
and helper, with no GUI and no login session:

```bash
curl -fsSL https://yerd.app/install.sh | sh   # installs into ~/.yerd/bin, as your user
yerd daemon install                           # Linux: systemd user service
sudo ~/.yerd/bin/yerd daemon install          # macOS: LaunchDaemon that runs yerdd as you
```

Supports Linux x86-64 and arm64 (glibc 2.34+ and systemd; the bundled database
and search engines need glibc 2.38+) and Apple Silicon macOS. `yerd update`
updates it in place, and `yerd lan enable` with `yerd remote-setup` lets other
machines browse its sites over trusted HTTPS. See
[Headless install](https://yerd.app/guide/headless).

**Arch.** Remove any leftover `/usr/bin/yerd` from the old v1 (Go) project
first, and run `pacman -Syu` before installing so the WebKit and GTK libraries
match.

**Can't elevate?** On a locked-down machine, every site is still reachable at
`http://localhost:8080/~<name>.test`. See
[Localhost access](https://yerd.app/guide/localhost-access).

**Coming from Herd, Valet or Lerd?** See
[Switching to Yerd](https://yerd.app/guide/switching-to-yerd).

</details>

## ⚡ Quick start

The app does all of this in a few clicks. In the terminal:

```bash
yerd install php 8.5                # download a prebuilt PHP and make it the default
yerd park ~/Sites                   # ~/Sites/blog -> http://blog.test
yerd secure blog                    # -> https://blog.test, trusted
```

And a little further:

```bash
yerd use blog 8.4                               # pin one site to a PHP version
yerd domain add blog '*.blog.test'              # wildcard subdomains
yerd proxy add reverb http://127.0.0.1:8080     # -> http://reverb.test
yerd db create mysql blog
yerd db snapshot create mysql blog before-upgrade
yerd processes add blog vite "npm run dev"      # started on the first request
yerd tinker blog -e 'User::count()'
yerd tunnel share blog                          # a public link in one command
yerd language fr                                # the app and CLI, in French
yerd doctor                                     # what's wrong, and how to fix it
```

Add `--json` to any command for machine-readable output. Commit a `.yerd.toml`
with `yerd init` so teammates get the same PHP, domains and processes. Every
command is in the [CLI reference](https://yerd.app/reference/cli/).

## 🤖 AI agents

`yerd mcp` is a built-in [MCP](https://modelcontextprotocol.io) server. Point
Claude Code, Cursor or any MCP client at it and your agent can create and link
sites, install PHP, manage databases and snapshots, read captured mail, inspect
slow requests and restart processes, all through the same daemon you use. Turn
it on in *Settings → Integrations and security → AI agents (MCP)*, then see
[AI agents](https://yerd.app/guide/ai-agents).

## 🧩 How it's built

```text
 ┌─────────────┐   ┌─────────────┐   ┌─────────────┐
 │ Desktop app │   │  yerd CLI   │   │ MCP server  │      thin clients
 └──────┬──────┘   └──────┬──────┘   └──────┬──────┘
        └─────────────────┼─────────────────┘
                          ▼  per-user socket
               ┌─────────────────────┐
               │   yerdd (your user) │   proxy · TLS · DNS · PHP-FPM
               │      < 32 MB        │   services · mail · insights
               └─────────────────────┘
                          ▲  only during setup
               ┌─────────────────────┐
               │     yerd-helper     │   one-shot, typed, auditable
               └─────────────────────┘
```

- **Rootless.** The daemon, the app and the CLI never run as root. The only
  privileged piece is `yerd-helper`, a one-shot binary that trusts the CA, routes
  `.test` and allows ports 80/443, then exits. It never shells out and never
  touches the network.
- **One source of truth.** The daemon owns all state; the app, the CLI and the
  MCP server are clients that never reimplement its logic.
- **Pure core, I/O at the edges.** Business logic lives in library crates tested
  with in-memory fakes; filesystem, network, process and OS calls sit behind
  traits with one implementation per OS.
- **Rust all the way down.** A hand-rolled `rustls` reverse proxy, its own DNS
  responder, and no OpenSSL, nginx, Homebrew or Valet.
- **Local and quiet.** Yerd only reaches the network for what you ask it to
  download and for update checks. Updates are notify-only, and every download
  respects your [corporate proxy](https://yerd.app/guide/corporate-networks).

The [developer docs](https://yerd.app/developer/architecture) cover the crate
layout, the IPC protocol and the cross-platform rules.

## 🤝 Contributing

Contributions are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md), then
[building from source](docs/developer/building.md). Please read the
[code of conduct](CODE_OF_CONDUCT.md), and report security issues as described
in [SECURITY.md](SECURITY.md).

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## 📜 Lineage and license

Yerd v2 is a ground-up Rust rewrite of our own Go tool,
[`LumoSolutions/yerd`](https://github.com/LumoSolutions/yerd). v2 ships prebuilt
PHP, runs unprivileged and works on Linux as well as macOS; it shares no
commands or config with v1
([upgrading from v1](https://yerd.app/guide/upgrading-from-v1)).

Licensed under the [MIT License](LICENSE.md).

<div align="center">
<br />
<sub>A <a href="https://forjed.io">Forjed</a> project · <a href="https://yerd.app">yerd.app</a></sub>
</div>
