---
description: Install the Yerd desktop app and use its first-run onboarding journey to get from a clean machine to your first site live at https://my-app.test.
---

# Getting Started

This guide takes you from a clean machine to your first site live at
`https://my-app.test`, using the **Yerd desktop app** - the recommended,
GUI-first way to run Yerd.

Yerd runs entirely **as your user**. `sudo` shows up in exactly two
non-ongoing places: installing the system package (standard for any
`.deb`/`.pkg.tar.zst`/`.rpm`), and a single, optional, **one-time** privileged
setup step that the app walks you through. Day-to-day use never touches root.

::: info Supported platforms
Yerd ships a single desktop app for **macOS** (Apple Silicon) and **Linux**
(Debian/Ubuntu `.deb` for x86-64 and arm64, an Arch `.pkg.tar.zst` for x86-64,
and a Fedora `.rpm` for x86-64 and arm64). The daemon, the `yerd` CLI, and the
privileged
helper are all bundled inside it - there is nothing else to install. PHP itself is
**not** bundled - Yerd downloads prebuilt static PHP builds on demand once you
pick a version, so the install stays tiny and fast.
:::

::: warning Intel Macs not supported
Yerd supports Apple Silicon (arm64) Macs only. There are no Intel (x86-64)
macOS builds.
:::

::: tip Installing on a server?
On a machine you only reach over SSH, skip the desktop app and use the
[headless install](./headless): just the CLI, daemon and helper, set up with one
`curl | sh` command, with the daemon starting at boot.
:::

## Install

On macOS, install with [Homebrew](https://brew.sh):

```sh
brew install --cask forjedio/tap/yerd
```

Homebrew installs the latest stable release. After that, Yerd updates itself
from inside the app, the same as a `.dmg` install.

Already installed Yerd from the `.dmg`? Run
`brew install --cask --adopt forjedio/tap/yerd` instead, so Homebrew takes over
the existing app rather than stopping because `/Applications/Yerd.app` already
exists.

Without Homebrew, or on Linux, grab the latest **stable release** from the
[releases page](https://github.com/forjedio/yerd/releases):

| Platform | Architecture | Download |
|---|---|---|
| macOS | Apple Silicon | `Yerd_MacOS_AppleSilicon_v<ver>.dmg` |
| Debian / Ubuntu | x86-64 | `Yerd_Linux_x86_64_v<ver>.deb` |
| Debian / Ubuntu | arm64 | `Yerd_Linux_Arm64_v<ver>.deb` |
| Arch | x86-64 | `Yerd_Linux_x86_64_v<ver>.pkg.tar.zst` |
| Fedora | x86-64 | `Yerd_Linux_x86_64_v<ver>.rpm` |
| Fedora | arm64 | `Yerd_Linux_Arm64_v<ver>.rpm` |

Then install it. On macOS, open the `.dmg` and drag Yerd to Applications. On
Linux, install the package with your package manager (use `Arm64` in place of
`x86_64` on an arm64 machine):

::: code-group

```sh [Debian / Ubuntu]
sudo apt install ./Yerd_Linux_x86_64_v<ver>.deb
```

```sh [Arch]
sudo pacman -U ./Yerd_Linux_x86_64_v<ver>.pkg.tar.zst
```

```sh [Fedora]
sudo dnf install ./Yerd_Linux_x86_64_v<ver>.rpm
```

:::

::: tip Arch Linux
Remove any leftover `/usr/bin/yerd` from the old v1 (Go) project first - pacman
won't install over a file it doesn't own - and `pacman -Syu` before installing so
the bundled GUI's WebKit/GTK libraries match your system.

If you are upgrading from Yerd v2.0.3 or earlier, in-app update cannot see this
release, so reinstall once by hand with the same
`sudo pacman -U ./Yerd_Linux_x86_64_v<ver>.pkg.tar.zst` command from the
[releases page](https://github.com/forjedio/yerd/releases); your settings and
sites are preserved, since it is a normal package upgrade, and in-app updates
work again from this version on.
:::

<ThemedImage light="/images/dmg-install.png" dark="/images/dmg-install.png" alt="macOS .dmg installer window: drag Yerd into the Applications folder" />

The macOS `.dmg` installer window - drag **Yerd** onto **Applications** to install.

On macOS that makes setup a **single command**, or a drag-and-drop with the
`.dmg`: install Yerd and launch it. On Linux the package puts `yerd` on your `PATH`
automatically. Everything else below happens inside the app.

::: tip Prefer the terminal, or building from source?
Everything in this guide has a `yerd` CLI equivalent - see the [CLI Reference](../reference/cli/).
The app comes with the CLI bundled: open **Settings → Terminal CLI** and click
**Install** on macOS (the Linux package puts it on `PATH` automatically). To
build and run from source instead, see [Building from Source](../developer/building).
:::

## First launch: the onboarding journey

The first time you open Yerd on a fresh machine, it greets you with a short,
guided **onboarding journey** instead of dropping you straight into the
dashboard. It walks you through the handful of one-time steps that turn a
clean install into a working `.test` environment: starting the daemon,
installing a PHP version, pointing Yerd at your projects, and granting the OS
privileges for HTTPS and ports 80/443.

The journey opens in your system's language when Yerd speaks it (English,
French, Spanish, Dutch, German or Simplified Chinese), and the first screen
has a language picker. The daemon saves your choice when it starts, and the
`yerd` CLI uses it too. You can change it later under **Settings › Appearance › Language** (see [`yerd language`](../reference/cli/language)).

Every step except the daemon install has a **Skip for now**, and you can move
**Back** at any point - nothing you skip is lost, it just lives on its normal
page in the app. Following it end to end gets you from install to serving
sites in a couple of minutes.

### Step 1 - Install the daemon

<ThemedImage light="/images/welcome1-light.webp" dark="/images/welcome1-dark.webp" alt="Welcome journey step 1: install and start the Yerd daemon" />

The journey opens by introducing **`yerdd`**, the small background service that
does all the real work - it supervises PHP-FPM, serves your `.test` sites over
HTTP/HTTPS, answers DNS, and runs databases. The app is just a client of it and
**never runs as root**.

Click **Install & start daemon**. The button keeps spinning until the daemon
actually connects, then turns into a green **Running** badge and **Continue**
unlocks. This is the one required step - everything after it is skippable.

Installing the daemon here also sets sensible login defaults: the **daemon and
the app both start at login**, with the **app started minimized** to the tray.
Change any of the three later under **Settings → Startup**.

::: tip macOS background approval
On macOS the daemon registers as a background **SMAppService** login item (it
shows as "Yerd" in System Settings → Login Items). If macOS asks you to
approve it first, the step shows an **Open Login Items** button to take you
there; once approved it connects automatically.
:::

### Step 2 - Install a PHP version

<ThemedImage light="/images/welcome2-light.webp" dark="/images/welcome2-dark.webp" alt="Welcome journey step 2: install a PHP version" />

Pick a PHP version to install - the **latest** is selected for you, and the
**first version you install automatically becomes your default**. It downloads
a prebuilt, self-contained build (this can take a minute or two with no
progress bar). Add or change versions any time later on the [PHP page](./php-versions).

Not ready? Click **Skip for now** and install one later.

### Step 3 - Park a projects folder

<ThemedImage light="/images/welcome3-light.webp" dark="/images/welcome3-dark.webp" alt="Welcome journey step 3: park a projects folder" />

Point Yerd at a folder of projects and every subfolder is served automatically
at `<name>.test`. Click **Choose a folder…**, pick your `~/Sites` (or wherever
your projects live), and you're done. This is the fastest way to get many
sites at once; you can also link individual projects later. See [Sites](./sites)
for the difference between parking and linking.

Skippable - park a folder whenever you're ready.

### Step 4 - Trust &amp; system access

<ThemedImage light="/images/welcome4-light.webp" dark="/images/welcome4-dark.webp" alt="Welcome journey step 4: trust the local CA, install the .test resolver, and bind privileged ports" />

For HTTPS on `.test` and serving on the standard ports 80/443, Yerd needs three
OS-level privileges:

- **Trust the local CA** so browsers accept your `.test` HTTPS certificates
  without warnings.
- **Install the `.test` resolver** so `*.test` names resolve to Yerd.
- **Bind privileged ports 80/443** (otherwise Yerd falls back to `8080`/`8443`).

Use **Fix all** to grant them in one go - you'll be asked for your password by
the OS. This step is optional; you can do it later from the [Doctor page](./diagnostics),
and Yerd works on high ports until you do. For exactly what runs and why it's
safe, see [Elevation &amp; Privileges](./elevation).

::: tip Reverting later
Anything you grant here is reversible from Doctor (or `sudo yerd unelevate`).
See [Elevation & Privileges](./elevation) for details.
:::

### Step 5 - You're all set

<ThemedImage light="/images/welcome5-light.webp" dark="/images/welcome5-dark.webp" alt="Welcome journey step 5: setup complete" />

That's it. Click **Get started** and Yerd marks setup complete and drops you on
the **Overview** dashboard.

<ThemedImage light="/images/overview-light.webp" dark="/images/overview-dark.webp" alt="The Yerd desktop app, landed on the Overview dashboard" />

The journey won't show again on this machine - next time the app opens
straight into the dashboard, or the **Start Yerd** screen if the daemon happens
to be stopped. If you ever want to see it again, run
[`yerd uninstall`](../reference/cli/uninstall) to reset to a clean state, then
reopen the app. See the [Features](./desktop-app) guide for the full tour of
every page.

## Serve, secure, and check on your first site

Whatever you skipped in the journey lives on its normal page in the app:

- **PHP** - install or switch versions, set a global default, or pin one site.
- **Sites** - park a folder, link a single project, and toggle HTTPS per site.
- **Doctor** - grant or revert the CA/resolver/ports privileges, and see a
  health check with one-click fixes.

Open `https://my-app.test` once it's parked or linked and secured - that's it.

## Uninstall

To remove Yerd completely, run the bare `uninstall` command (no subcommand)
from a terminal. It prompts for confirmation, then tears down the daemon, the
PATH entry, all config/data/downloads, and the binaries:

```sh
sudo yerd uninstall      # recommended - also reverts the one-time elevate changes
yerd uninstall           # without root - removes everything except the elevate changes
```

Run it with **`sudo`** so it can also reverse the `elevate` system changes (the
CA in your trust store, the `*.test` resolver, and the macOS port redirect).
Those need root to undo, and they **can't** be undone once the binaries are
gone - so without `sudo`, yerd warns you and prints the exact manual commands to
clean them up later. Add `--yes` to skip the prompt in scripts. A `.deb` install
is removed the usual way (`sudo apt purge yerd`); the macOS app is dragged to the
Trash. If you installed with Homebrew, run `brew uninstall --cask yerd` after
`sudo yerd uninstall` instead; add `--zap` to also remove the app's caches and
preferences, its background daemon job and its data folder. `--zap` can't undo
the system changes, so run `sudo yerd uninstall` first. Full details in the [Uninstall reference](../reference/cli/uninstall).

## Where to next

- [Features](./desktop-app) - a tour of every page in the app.
- [Sites](./sites) - parking, linking, and per-site settings in depth.
- [PHP Versions](./php-versions) - pools, ini defaults, and updates.
- [HTTPS & Certificates](./https) and [DNS & .test Domains](./dns).
- [Elevation & Privileges](./elevation) - exactly what the one-time setup grants.
- [Headless Install](./headless) - running Yerd on a server without the app.
- [CLI Reference](../reference/cli/) and
  [Configuration Reference](../reference/configuration) for the full surface.
