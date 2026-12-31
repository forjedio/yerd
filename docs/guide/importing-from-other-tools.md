---
description: Import per-site settings from Laravel Herd, Laravel Valet, Lerd, Flock and EnvKit into a .yerd.toml, one project at a time or every site at once, without changing the other tool.
---

# Importing from Other Tools

Moving from [Laravel Herd](https://herd.laravel.com), [Laravel Valet](https://laravel.com/docs/valet),
[Lerd](https://github.com/lerd-env/lerd), Flock or EnvKit? Yerd reads the settings those tools keep for each project (its PHP version,
HTTPS, extra domains, services and, where they map cleanly, its processes) and writes them to the
project's [`.yerd.toml`](./project-file), then applies that file. The other tool's own files are
only read: Yerd never edits, stops or uninstalls it, so you can keep it installed while you try
Yerd, and switch back at any time.

There are two ways in:

- **One project at a time**, from the Link dialog, a site's ··· menu or `yerd init`.
- **Everything a tool knows**, with the **Import from…** button on the Sites page or
  `yerd migrate <herd|valet|lerd|flock>`. This parks the tool's parked folders, links its sites,
  writes each project's settings and recreates its proxies.

Either way you see a preview first, and nothing is written until you accept it.

::: tip Import before you uninstall
Run the import while the other tool's files are still on disk. Stopping the tool (see
[Switching to Yerd](./switching-to-yerd)) is fine; deleting its settings folder is not.
:::

## What each tool's import reads

| Tool | Per project | Machine-wide (bulk import) |
| --- | --- | --- |
| Laravel Herd (macOS) | `herd.yml`, `.valetrc`, `.valetphprc` | Herd's Valet folder: `config.json` (TLD and parked folders), its `Sites` links, `Certificates`, and the isolated PHP and proxy markers in `Nginx` |
| Laravel Valet (macOS) | `.valetrc`, `.valetphprc` | `~/.config/valet`: `config.json` (TLD and parked folders), its `Sites` links, `Certificates`, and the isolated PHP and proxy markers in `Nginx` |
| Lerd | `.lerd.yaml` with `.lerd.local.yaml` on top, `.php-version` | `config.yaml` (TLD and parked folders) and `sites.yaml` (linked sites) |
| Flock | `.flockrc` in the folder and its parents | `config.json` (TLD, parked folders, sites and proxies) |
| EnvKit | `envkit.json` with `envkit.local.json` on top | Not read: EnvKit is imported one project at a time |

Yerd finds those files where each tool keeps them by default. Lerd's honour `XDG_CONFIG_HOME` and
`XDG_DATA_HOME`, and Flock's honour `FLOCK_HOME`, as seen by the Yerd daemon.

`.valetrc` and `.valetphprc` count for Herd only when Herd knows the folder (a link, a parked
folder or a `herd.yml`); otherwise they count for Valet. Herd's and Valet's machine registries,
and so their bulk import (**Import from…** and `yerd migrate`), are read on macOS only. Finding a
single project from `herd.yml`, `.valetrc` or `.valetphprc` works on any OS.

### What maps and what doesn't

Each tool's own precedence is kept. For Herd, an isolated PHP version wins over `herd.yml`, which
wins over `.valetphprc` and `.valetrc`. For Valet, an isolated PHP version wins over
`.valetphprc`, which wins over `.valetrc`. For Lerd, `.lerd.yaml` wins over `.php-version`, which
wins over `sites.yaml`. Domains lose the other tool's TLD and become Yerd [extra
domains](./sites), so `admin.shop.test` becomes `admin.shop`.

| Tool | Imported | Listed as not imported |
| --- | --- | --- |
| Herd | Site name, PHP, HTTPS, aliases and extra links, services from `herd.yml` | `integrations`, `workspaces`, `app_server` and other `herd.yml` keys Yerd has no equivalent for |
| Valet | Site name, PHP, HTTPS, extra links | A custom `LocalValetDriver.php` |
| Lerd | PHP, Node, HTTPS, domains, services, Laravel `queue`, `schedule` and `horizon` workers, custom workers | Custom service definitions, `reverb` and `stripe` workers, `public_dir`, FrankenPHP and container settings, `db` (databases are not created) |
| Flock | PHP, Node, HTTPS, aliases and subdomains | Non-PHP site types, `server`, `worker`, `reverb`, `root` |
| EnvKit | PHP, extensions, domain and aliases, database engines as services, processes, the scheduler, queue workers | `php.ini` values, `tasks`, `hooks`, `web_server`, databases themselves, unsafe queue arguments |

Every setting that isn't imported is listed with the reason, so nothing disappears silently. A
`.nvmrc` or `.node-version` in the project always wins over a Node version from another tool,
because Yerd reads those files itself.

::: info An existing `.yerd.toml` always wins
A folder that already has a `.yerd.toml` is never offered an import. Edit or delete the file
first if you want to replace it. A bulk import applies the existing file as it is instead.
:::

## One project at a time

### In the desktop app

Open **New site** → **Existing folder** (or the command palette's **Link site**) and choose the
project. When another tool has settings
for it, a banner says so, with an **Import them** switch that is on by default. **Show what is
imported** opens the preview: the `.yerd.toml` Yerd will write, and the settings it leaves out.
When more than one tool knows the folder, pick one first. Turning the switch off links the folder
the usual way.

<ThemedImage light="/images/site-link-import-light.webp" dark="/images/site-link-import-dark.webp" alt="The Link dialog with a banner saying the folder has settings from Herd, the Import them switch on, and the preview of the .yerd.toml it will write" />

A site Yerd already serves (a parked folder, say) shows a small **Import** tag in the list when
another tool has settings for it. Its ··· menu then has **Import settings from {tool}…**, which
opens the same preview and writes and applies the file when you accept.

<ThemedImage light="/images/site-import-settings-light.webp" dark="/images/site-import-settings-dark.webp" alt="The Import settings dialog for a site, showing the .yerd.toml translated from Lerd and the settings that are not imported" />

After you park a folder, a notice tells you how many of its projects other tools know, and offers
the bulk import when that tool's setup was found on this machine.

### From the terminal

In a folder without a `.yerd.toml`, [`yerd init`](../reference/cli/init) offers the import
before its wizard:

```sh
cd ~/code/shop
yerd init
```

It prints the file it would write and the settings it leaves out, then asks. Answering no starts
the usual wizard instead. `yerd link` and `yerd park` print a one-line hint when the folder has
another tool's settings.

## Every site at once

**Import from…** on the Sites page, or `yerd migrate`, imports every site the tool knows on this
machine. Herd and Valet are only offered on macOS.

```sh
yerd migrate lerd
```

You first see the plan:

- **Parked folders** that Yerd will park (or already parks).
- **Sites**, each with what happens to it: linked, already a site, or served from its parked
  folder, and whether a `.yerd.toml` is written, or the one already in the folder is applied.
- **Proxies**, recreated as Yerd [reverse proxies](./proxies), with HTTPS when the tool had it.
- **Conflicts**, such as a name another Yerd site already uses. Those sites are skipped with a
  warning; everything else still runs.

<ThemedImage light="/images/sites-bulk-import-light.webp" dark="/images/sites-bulk-import-dark.webp" alt="The Import from another tool dialog showing Lerd's parked folder, its sites with what happens to each, a proxy and the processes switch" />

Nothing changes until you confirm. Without a terminal, `yerd migrate` only prints the plan; add
`--yes` to import without asking. `--json` prints the plan, or the job's result with `--yes`. See
the [command reference](../reference/cli/sites#yerd-migrate).

## Processes need your permission

Some settings become [site processes](./site-processes), such as Lerd's queue worker or EnvKit's
scheduler. Yerd runs those commands as you, so they are imported only when you allow them, the
same way as for a committed `.yerd.toml`:

- For one project, the process trust dialog lists every command before anything is written.
- For a bulk import, one **Allow these processes** switch (off by default) covers the sites that
  declare them. The CLI asks once, and defaults to no.
- `yerd migrate --yes` never allows processes; the rest of each site is still imported.

Commands such as Lerd's `custom_workers` and EnvKit's `processes` are copied as written. None of
them runs until you approve it through the process trust prompt.

## See also

- [Switching to Yerd](./switching-to-yerd) - stop the other tool and hand Yerd the ports
- [Project File](./project-file) - what `.yerd.toml` holds and where your local changes go
- [Sites](./sites) - parked and linked sites
- [`yerd init`](../reference/cli/init) and [`yerd migrate`](../reference/cli/sites#yerd-migrate)
