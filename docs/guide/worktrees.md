# Git Worktrees

A [git worktree](https://git-scm.com/docs/git-worktree) is a second checkout of
the same repository, in its own folder and on its own branch. Yerd serves every
worktree of a **Laravel** site as its own site, so you can have several branches
open in the browser at once, and sets up what a fresh checkout is missing: the
`.env`, the dependencies, the database and the frontend build.

```sh
cd ~/code/shop
yerd worktree add feature/a
# → https://feature-a.shop.test
```

It also works with worktrees made any other way. Run `git worktree add` by hand,
or let an editor or an AI agent do it, and Yerd notices the new folder, serves it
and sets it up.

::: info What is not covered
Yerd doesn't touch your git work. It has no diff, stage, commit, push or branch
switching: a worktree is an ordinary checkout, so use the tools you already use.
:::

## Requirements

- The site is a Laravel app, and its root folder is the **main checkout** of the
  repository. A Laravel app in a subdirectory of its repository, and a bare
  repository with worktrees beside it, are not detected.
- `git` is installed.

## Addresses

A worktree is served at `<branch>.<site>.test`. The branch becomes one lowercase
label, with everything that isn't a letter or a digit turned into `-`:

| Branch | Address |
| --- | --- |
| `feature/a` | `feature-a.shop.test` |
| `JIRA-123_Fix` | `jira-123-fix.shop.test` |

If the name is taken, a number is added (`feature-a-2`). A branch name too long
for one label is cut and given a short hash. The address is fixed when Yerd first
serves the worktree: it does not change when you switch or rename the branch
inside it.

The worktree starts with the main site's PHP version, Node.js version, HTTPS
setting and web folder. After that it is a site like any other, and you can
change them.

A worktree folder that was **already a site of its own** (you linked it, or it
sits in a parked folder and you have changed its settings) keeps its name, its
settings and its processes. It only gains the extra address.

## Add a worktree

::: code-group

```text [App]
Sites → the site's menu → Add worktree…
```

```sh [Terminal]
yerd worktree add feature/a                # check out the branch, or create it
yerd worktree add feature/a develop        # create it from develop
yerd worktree add feature/a --db clone-main
```

:::

<ThemedImage light="/images/worktrees-add-light.webp" dark="/images/worktrees-add-dark.webp" alt="The Add a worktree to acme-shop dialog with branch feature/reports, base develop, the database set to a copy of the main site's and the build on Automatic" />

Yerd checks out the branch, or creates it when it doesn't exist, then:

1. serves the folder at its address,
2. copies the main site's `.env` and changes what has to differ,
3. prepares the [database](#databases),
4. installs Composer and JavaScript dependencies (JavaScript ones only when the
   project has a lockfile),
5. runs migrations, when the worktree has a database of its own,
6. builds the frontend.

<ThemedImage light="/images/worktrees-add-progress-light.webp" dark="/images/worktrees-add-progress-dark.webp" alt="The Setting up feature/reports progress view: creating the worktree, registering, copying files, configuring and preparing the database are done, installing dependencies is running, migrating and building are still to come, with the log below" />

In the app, worktrees are listed under their main site with their branch and
state.

<ThemedImage light="/images/worktrees-sites-light.webp" dark="/images/worktrees-sites-dark.webp" alt="The Sites page with three worktrees indented under acme-shop.test, each showing its branch and state: Needs setup, Ready and Setup failed" />

The build is **Automatic** unless you choose otherwise: nothing when the worktree
has a Vite process that starts by itself, else the `build` script when there is
one. You can also skip it, pick one of the scripts `build`, `prod`, `build:prod`,
`build-prod` or `production`, or start one of the worktree's processes instead.

::: warning Setting up runs the branch's scripts
Installing dependencies runs the Composer and npm scripts in the branch that was
checked out, as you would by running `composer install` there. This also happens
for a worktree Yerd notices by itself, so only check out branches you trust.
:::

### Where worktrees go

By default a new worktree goes **inside** the project, at
`shop/shop-feature-a`. Yerd adds the folder to `.git/info/exclude`, so it never
shows up in `git status`. To put them **beside** the project instead, at
`shop-feature-a` next to `shop`, change **Settings → Git worktrees**, or run:

```sh
yerd worktree location sibling
```

<ThemedImage light="/images/worktrees-location-light.webp" dark="/images/worktrees-location-dark.webp" alt="The Git worktrees group in Settings, with Location of new worktrees set to Inside the project" />

Worktrees you already have stay where they are.

### The `.env` file

When the worktree has no `.env`, Yerd copies the main site's. It then sets
`APP_URL` to the worktree's address, and gives `REDIS_PREFIX` and
`HORIZON_PREFIX` values of their own, so the two sites don't share cache entries
or queues in Redis.

An `.env` that is already there keeps its content. Only `APP_URL`, if it still
holds the main site's address, the two prefixes and, when you choose a database,
`DB_DATABASE` are changed.

An `.env` that is **tracked by git** is never edited. The worktree then uses the
database that file names, and can't be given one of its own.

## Databases

On MySQL, MariaDB and PostgreSQL, a worktree **shares** the main site's database
unless you ask for something else. A migration you run in the worktree then
changes the main site's database too, so give a branch with new migrations its
own.

| Choice | CLI | What you get |
| --- | --- | --- |
| Shared | `share` | The main site's database. |
| Automatic | `auto` | Yerd compares the migrations of both checkouts and picks shared, a copy or an empty database. |
| Empty | `empty` | A new database, migrated. |
| Seeded | `reseed` | A new database, migrated and seeded. Replaces the worktree's existing one. |
| Copy of the main site's | `clone-main` | A copy with all its data, then migrated. |
| Copy of another worktree's | `clone-<branch>` | The same, from that worktree. |
| Kept | `reuse` | The database kept from an earlier worktree of this branch. |
| Start over | `reset` | The worktree's database, or the kept one, dropped and created again, then migrated. Its data is lost. |

Change your mind later with:

```sh
yerd worktree db isolate --db clone-main   # its own database
yerd worktree db share                     # back to the main site's
```

<ThemedImage light="/images/worktrees-inspector-light.webp" dark="/images/worktrees-inspector-dark.webp" alt="The inspector of feature-checkout.acme-shop.test showing its branch feature/checkout, Worktree of acme-shop, its own database acme_shop_feature_checkout and the state Ready" />

Sharing again keeps the worktree's own database. Only `reset` and `reseed` replace
a database the worktree or its branch already has. With any other choice that
would, Yerd stops and lets you pick between using it, resetting it and sharing.

<ThemedImage light="/images/worktrees-add-kept-light.webp" dark="/images/worktrees-add-kept-dark.webp" alt="The Add worktree dialog for branch feature/search, saying the database acme_shop_feature_search was kept from an earlier worktree, with Use the kept database selected" />

This works for databases on Yerd's own [services](./services). Just before
migrating, Yerd reads the worktree's `.env` again and stops if it doesn't point
at the worktree's own database.

### SQLite

The database is a file in the checkout, so there is nothing to share by default:

- With no choice, and with `auto`, `clone-main`, `clone-<branch>` or `reuse`, the
  worktree gets a **copy** of the file, unless it already has one. Migrations are
  **not** run on a copy. Run `php artisan migrate` yourself when the branch needs
  it.
- `share` points the worktree at the main site's file.
- `empty`, `reseed` and `reset` start with a new file and run migrations.

A database file that lives **outside** the project folder stays shared, and
`empty`, `reseed` and `reset` are refused.

If the main site was writing while the file was copied, the copy can be damaged.
Delete it and copy again:

```sh
rm database/database.sqlite
yerd worktree setup --db clone-main
```

## Vite, queues and other processes

A worktree gets copies of the main site's [processes](./site-processes), from the
definitions you already approved there. Processes that only the branch's
`.yerd.toml` defines are never started.

- **Vite** gets a port of its own, from 5200 to 5999, so the main site and any
  number of worktrees can run it at once.
- **Queue workers, Horizon, the scheduler** and everything else are copied as
  `manual`, so nothing starts until you start it. That includes `composer run dev`
  and Vite wrapped in another tool, because Yerd can't give those a port. The
  setup log says so when it happens.
- **Reverb** is not copied. The worktree uses the one that runs for the main
  site.

Start one when you need it, or make it start with the site:

```sh
yerd processes start shop-feature-a horizon
yerd processes edit shop-feature-a horizon --mode on-request
```

::: warning Queues on a shared database
With the `database` queue driver and a shared database, a worker in the worktree
takes the main site's jobs as well. Give the worktree its own database before you
start one.
:::

## Sharing

A worktree is a site, so [tunnels](./sharing) and [LAN sharing](../reference/cli/lan)
work as they do for any other.

## Project settings

Two keys in the project's [`.yerd.toml`](../reference/project-file#worktrees) say
what else a new worktree needs: git-ignored files to copy, and values for its
`.env`.

```toml
[worktrees]
include = ["auth.json", "storage/keys"]

[worktrees.env]
SESSION_DOMAIN = ".{{domain}}"
```

Values can use <code v-pre>{{domain}}</code>, <code v-pre>{{scheme}}</code>,
<code v-pre>{{branch}}</code>, <code v-pre>{{parent}}</code> and
<code v-pre>{{site}}</code>. Yerd reads these keys from the main checkout only,
so a branch can't change them. While the worktree has its own database, a
`DB_DATABASE` here is ignored.

The rest of the worktree's own `.yerd.toml` applies to it as usual, except
`name`, `domains` and `processes`. Proxy rules are applied as written, so they
point at the same target as the main site's.

## When setup doesn't finish

A setup that fails or is cancelled leaves the worktree in place and served, marked
as failed. Fix the cause, then carry on with **Set up** in the app, or:

```sh
yerd worktree setup
```

It remembers what you asked for and doesn't copy or seed a finished database
again. Use the same command for a worktree marked **Needs setup**.

::: warning Worktrees that were already there
Worktrees that exist when Yerd **first scans a project** are served, but not set
up: Yerd doesn't touch their files, dependencies or database. They are marked as
needing setup until you run `setup` on them. This applies after you update to the
first Yerd version with worktrees, and when you link or park a project that
already has some.
:::

<ThemedImage light="/images/worktrees-needs-setup-light.webp" dark="/images/worktrees-needs-setup-dark.webp" alt="The inspector of a worktree Yerd did not create, marked Needs setup with a Set up button, and a note giving the git worktree remove command to run instead" />

Common causes:

- **The config is cached.** Laravel ignores `.env` while
  `bootstrap/cache/config.php` exists, so Yerd refuses to change the database.
  Run `php artisan config:clear` in the worktree.
- **The database user has no access.** When `.env` uses a database user other
  than the service's default one, that user may not be allowed to open the new
  database, and migrations fail with the engine's message. Grant it access, then
  run `setup` again.

If a failed or cancelled `add` leaves no worktree at all, a new branch may still
have been created. Running `add` again checks it out.

## Remove a worktree

In the app, choose **Remove worktree…**. In a terminal:

```sh
yerd worktree remove
```

This deletes the folder and removes the site with its settings. The **branch is
kept**, and so is a database Yerd created, which is offered again the next time
you add a worktree of that branch. Two choices, both off unless you turn them on:

- **Discard uncommitted changes.** Without it, a worktree with changes is not
  removed.
- **Also drop the database.** Only offered for one Yerd created.

<ThemedImage light="/images/worktrees-remove-light.webp" dark="/images/worktrees-remove-dark.webp" alt="The Remove feature-checkout.acme-shop.test? dialog, with switches for Discard uncommitted changes and Also drop the database acme_shop_feature_checkout, both off" />

::: danger SQLite files go with the folder
A SQLite database in the worktree is a file in its folder, so removing the
worktree deletes it. It can't be kept.
:::

Yerd only removes worktrees **it created**. For one you made with git, run the
command Yerd shows you, in the project:

```sh
git worktree remove /path/to/shop-feature-a
```

Yerd notices, and takes the site away.

If a worktree's folder is only missing, because you deleted it by hand or a disk
isn't connected, Yerd stops serving it but keeps its settings. It is served again
when the folder comes back. `yerd worktree list` shows it as missing.

## Limits

- **A database you recreate yourself isn't noticed.** If you drop a worktree's
  database in an external client and create another with the same name, Yerd may
  still take it for its own. `reset`, or choosing to drop the database, would then
  delete yours. The app and the CLI name the database when they ask, so check it is
  the one you mean.
- **`git worktree move` isn't followed.** The moved folder is treated as a new
  worktree that Yerd didn't create.
- **New worktrees of a project you have just linked** can take up to a minute to
  appear.

## See also

- [`yerd worktree`](../reference/cli/worktree): every command and flag.
- [AI Agents](./ai-agents): the worktree tools for agents.
- [Site Processes](./site-processes)
- [Project file](../reference/project-file#worktrees)
