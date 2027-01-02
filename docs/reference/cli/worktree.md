# Worktrees

`yerd worktree` creates, sets up and removes git worktrees of a Laravel site. Each
one is served at `<branch>.<site>.test`. The [Git Worktrees
guide](../../guide/worktrees) explains how they behave; this page lists every
command and flag.

| Command | Description | Example |
| --- | --- | --- |
| `yerd worktree add <BRANCH> [BASE]` | Create a worktree and set it up. | `yerd worktree add feature/a` |
| `yerd worktree list` | List the worktrees Yerd serves, and the databases kept from removed ones. | `yerd worktree list` |
| `yerd worktree remove [PATH]` | Remove a worktree Yerd created, with its site. | `yerd worktree remove --drop-database` |
| `yerd worktree wait [PATH]` | Wait until a worktree is set up. | `yerd worktree wait --timeout 600` |
| `yerd worktree setup [PATH]` | Set up a worktree, or carry on with an unfinished setup. | `yerd worktree setup --build skip` |
| `yerd worktree db isolate [PATH]` | Give a worktree its own database. | `yerd worktree db isolate --db clone-main` |
| `yerd worktree db share [PATH]` | Use the main site's database again. | `yerd worktree db share` |
| `yerd worktree location [LOCATION]` | Show or set where new worktrees go. | `yerd worktree location sibling` |

`PATH` is the worktree's folder, and defaults to the one around the current
directory. Every command takes `--json`.

## add

```sh
yerd worktree add feature/a                  # check out the branch, or create it
yerd worktree add feature/a develop          # create it from develop
yerd worktree add --site shop feature/a      # from outside the project
yerd worktree add -b feature/a ../shop-a     # arguments for git worktree add
```

With only a branch, and optionally a base to create it from, the folder is chosen
by the [location](#location). Any other arguments are passed to `git worktree
add`, and the path may still be left out.

Yerd's own options can come anywhere before `--`:

| Flag | Meaning |
| --- | --- |
| `--site <NAME>` | The Laravel site. Defaults to the one around the current directory, or to the main site when that is a worktree. |
| `--db <MODE>` | The [database](#database-modes). |
| `--build <BUILD>` | The [frontend build](#builds). Default `auto`. |
| `--no-migrate` | Don't run migrations. |
| `--json` | Print the result as JSON. |

`add` prints the setup log as it runs. Ctrl-C cancels the setup. A worktree that
was already checked out stays, and `setup` carries on with it.

If a database was kept from an earlier worktree of the branch and the mode would
replace it, `add` asks whether to reuse it, reset it, or share the main site's.
Without a terminal it fails and names the modes instead.

### Database modes

| `--db` | Result |
| --- | --- |
| left out | The main site's database. With SQLite, a copy of its file. |
| `share` | The main site's database. |
| `auto` | Shared, a copy or empty, by comparing migrations. With SQLite, a copy. |
| `empty` | A new database, migrated. |
| `clone-main` | A copy of the main site's database, migrated. |
| `clone-<branch>` | A copy of that worktree's database, migrated. |
| `reuse` | The database kept for this branch. |
| `reset` | Drop and create the worktree's database again, then migrate. |
| `reseed` | A fresh database, migrated and seeded. Replaces an existing one. |

Copies of a SQLite file are not migrated. See [Databases](../../guide/worktrees#databases)
in the guide.

### Builds

| `--build` | Result |
| --- | --- |
| `auto` | Nothing when the worktree has a Vite process that starts by itself, else the `build` script when there is one. |
| `skip` | No build. |
| `script:<name>` | Run `build`, `prod`, `build:prod`, `build-prod` or `production` from `package.json`. |
| `worker:<name>` | Start that process of the worktree instead. |

## list

Shows each worktree with its main site, branch, state, database and folder.

| State | Meaning |
| --- | --- |
| `adding` | Git is creating it. |
| `pending` | Served, and being set up or waiting to be. |
| `provisioned` | Dependencies are installed; migrations and the build are still to come. |
| `ready` | Set up. |
| `failed` | The setup failed or was cancelled. Run `setup`. |
| `needs_setup` | It was already there when Yerd first scanned the project. Run `setup`. |
| `missing` | Its folder is gone. It is not served, and its settings are kept. |

## remove

| Flag | Meaning |
| --- | --- |
| `--force` | Discard uncommitted changes. |
| `--drop-database` | Also drop the worktree's own database, if Yerd created it. |

On a terminal, `remove` asks for confirmation, and asks about the database and
about uncommitted changes when there are any. Each flag only answers its own
question.

Without a terminal, or with `--json`, nothing is asked: a worktree with
uncommitted changes is refused unless `--force` is given, and the database is kept
unless `--drop-database` is given.

The branch is always kept. Any SQLite database file in the folder is **deleted
with it**.

A worktree Yerd didn't create is refused, whatever the flags. The error shows the
`git worktree remove` command to run instead.

## wait

Waits for a setup that is running or about to start, for example right after a
plain `git worktree add` in a script.

| Flag | Meaning |
| --- | --- |
| `--timeout <SECONDS>` | The longest to wait, from 1 to 1800. Default 300. |

| Exit code | Meaning |
| --- | --- |
| `0` | The worktree is ready. |
| `3` | The folder is not a worktree Yerd manages. |
| `4` | The setup failed or has not been run, or the folder is missing. |
| `5` | The time is up. The setup goes on. |

Other failures use the [usual exit codes](./#exit-codes).

```sh
git worktree add ../shop-a feature/a
yerd worktree wait ../shop-a && open https://feature-a.shop.test
```

## setup

| Flag | Meaning |
| --- | --- |
| `--db <MODE>` | A [database mode](#database-modes). |
| `--build <BUILD>` | A [build](#builds). |
| `--migrate` | Run migrations, also when they were turned off before. |
| `--no-migrate` | Don't run migrations. |

An option you leave out keeps what was asked for before. A database that was
already copied or seeded isn't prepared again unless you give `--db`.

## db

`db isolate` takes `--db <MODE>`, any mode but `share` (default `empty`), and
`--no-migrate`. `db share` keeps the worktree's own database, so `db isolate --db
reuse` brings it back.

On a worktree that isn't ready yet, both store the choice and run the whole setup.

## location

`inside` (the default) puts new worktrees in the project, at
`<project>/<project>-<branch>`. `sibling` puts them beside it, at
`<project>-<branch>`. Without an argument, the command prints the current
location. Existing worktrees don't move.

## See also

- [Git Worktrees](../../guide/worktrees)
- [Processes](./processes): starting a worktree's workers.
- [Project file](../project-file#worktrees): files and `.env` values for new worktrees.
