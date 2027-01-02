# AI Agents

Yerd ships an [MCP](https://modelcontextprotocol.io) server, so AI coding agents
— Claude Code, Cursor, VS Code Copilot, and anything else that speaks the
protocol — can drive your local environment directly: list and create sites, set
PHP versions, wire up proxies, create databases, and read the mail and dumps your
apps produce.

It is **off by default**. Nothing is exposed until you turn it on.

## Enable it

Open Yerd → **Settings** → **Integrations and security** → **AI agents (MCP)** and turn on
the switch.

The switch writes `mcp_enabled` to your config; Yerd's daemon does not run a
server for it. Each agent session runs a short-lived `yerd mcp` process that
reads the setting and serves tools over its own stdin/stdout.

That means:

- **Turning it on** reaches agent sessions that are already running — their next
  tool call goes through. No restart needed.
- **Turning it off** applies to sessions started afterwards. A session already
  using Yerd keeps working until it restarts.

::: warning Not a security boundary
The toggle is a convenience control, not a sandbox. Any program running as your
user can already talk to Yerd's daemon through its socket — that is how the
`yerd` CLI works. Turning this off stops agents from *discovering* Yerd's tools;
it does not isolate Yerd from local software.
:::

## Register Yerd with your agent

You only do this once. The `yerd` binary must be on your `PATH` — on macOS use
Settings → Integrations and security → **Terminal CLI** → Install to put it there.
While the MCP server is on, **Connect an agent** on the same row shows the
commands below with copy buttons.

For Claude Code:

```sh
claude mcp add --scope user yerd -- yerd mcp
```

For agents that use a JSON config file (Cursor, VS Code, and most others):

```json
{
  "mcpServers": {
    "yerd": {
      "command": "yerd",
      "args": ["mcp"]
    }
  }
}
```

The GUI card shows both, with a copy button, once the server is enabled.

To check it worked in Claude Code, run `/mcp` — `yerd` should be listed as
connected, with its tools available.

## What agents can do

| Area | Tools |
| --- | --- |
| Sites | `list_sites`, `create_site`, `link_site`, `park_directory`, `list_parked`, `set_site_php`, `set_site_secure` |
| Domains | `add_domain`, `remove_domain` |
| Proxies | `add_proxy`, `remove_proxy`, `add_proxy_rule`, `remove_proxy_rule`, `list_proxies` (upstreams must be local) |
| PHP | `list_php`, `list_available_php`, `install_php`, `set_default_php`, `set_php_setting`, `set_xdebug` (turn Xdebug on/off for a version, with optional modes and always/trigger start; leave out `enabled` to change only modes or start and keep the current on/off state; at least one of `enabled`, `modes` or `start` is required) |
| Services | `list_services`, `list_databases`, `create_database`, `snapshot_database` (save a [snapshot](../reference/cli/db#snapshots) into Yerd's own snapshot folder), `start_service`, `restart_service` |
| Site processes | `list_site_processes`, `start_site_processes`, `restart_site_process` |
| Worktrees | `list_worktrees`, `add_worktree`, `wait_worktree`, `isolate_worktree_database`, `share_worktree_database`, `remove_worktree` (see [Git Worktrees](./worktrees)) |
| Logs | `read_logs` (the tail of a service's log, a site process's log, or a PHP version's [FPM log](../reference/cli/php#fpm-log); up to 500 lines) |
| Mail | `set_mail_enabled`, `list_mails`, `get_mail` |
| Dumps | `set_dumps_enabled` (turns extension capture on or off globally; per-site recording is enabled in [Insights](./laravel-dumps)), `dumps_status`, `list_dumps` |
| Insights | `insights_requests` (recorded requests for a site, newest or slowest first), `get_insights_request` (one request's queries, dumps and logs) |
| Health | `status`, `diagnose`, `job_status` |

### What agents cannot do

There is **one destructive tool**, `remove_worktree`, described below. Apart from
that, an agent can create and configure, but it cannot drop a database, uninstall PHP or a service, unlink or unpark a site,
clear your captured mail, dumps or Insights data, or share a site publicly
through a tunnel. It can start and restart services and site processes, but it
cannot stop them, and it cannot start or restart a site's `manual` processes:
those run only when you start them.

`remove_worktree` exists so an agent can clean up the checkouts it works in. It
only removes a [git worktree](./worktrees) that Yerd created, never your main
checkout or a worktree you made with git. It deletes the worktree's folder,
including any SQLite database file in it, and keeps the branch. Uncommitted
changes stop it unless the agent asks to discard them, and the worktree's own
database is kept unless the agent asks to drop it. An agent can't reset or reseed
a worktree's existing database. The tool is labelled as changing things, so your
client can ask you first.

An agent can snapshot a database but not restore, delete or rename a snapshot,
or back a database up to a path of its choosing. Its snapshots are always
unnamed, so they count toward the per-database keep-count and the oldest unnamed
snapshot is pruned once that is reached; your named snapshots are never pruned.

Every tool is labelled with MCP annotations (read-only or not, destructive or
not, and whether it reaches the internet), so a client can let reads run without asking while still
asking before a change.

**With one exception, nothing an agent can do sends your data off the machine.**
The exception is `add_worktree`: it runs the Composer and npm scripts of the
branch without asking, as [setting up a worktree](./worktrees) always does, and
a script can contact any server. Proxy upstreams are
restricted to this machine (`localhost`, `127.0.0.0/8`, `::1`), even though
`yerd proxy add` itself accepts any host. A proxy rule pointing a `.test` site at
a remote server would make your browser hand that server the site's cookies and
tokens, over an origin your system already trusts — so an agent may not create
one, for the same reason it may not open a tunnel.

Both limits exist because an agent acts on what it reads, and what it reads can
be wrong or hostile. Use `yerd` or the app for anything on these lists — as a
human, deliberately.

## Long-running work

`create_site`, `install_php`, `snapshot_database` and the two worktree database tools take far longer than a single call, so they start
a background job and return a `job_id` straight away. The agent then polls
`job_status` with that id — passing the `next_cursor` from each poll to get only
new log lines — until `state` reads `succeeded`, `failed`, or `cancelled`. Yerd
tells the agent this in the tool's own description, so it handles the flow
itself.

`set_xdebug` answers in a single call: turning Xdebug
on may first download a few MB, so that call is allowed up to two minutes
instead of the usual ten seconds. Starting or restarting a service or site
process also answers in one call and may take up to two and a half minutes,
since a database's first start can be slow, and Insights reads get thirty
seconds.

`add_worktree` waits for the setup itself, up to five minutes unless the agent
asks for another limit. If that isn't enough, the setup goes on and the agent
calls `wait_worktree`.

Jobs are held in memory. If the daemon restarts mid-job, the id is gone: the
agent is told as much and asked to verify the outcome directly (with
`list_sites` or `list_php`) rather than assuming it failed.

## Troubleshooting

**The server shows as connected but every tool says it is disabled.** The toggle
is off. Turn it on in Settings → Integrations and security; the running session picks it up on its
next call.

**The server fails to start / shows red.** The agent could not run `yerd mcp` —
almost always `yerd` not being on the `PATH` the agent inherits. Install the
Terminal CLI (Settings → Integrations and security), then restart the agent so it picks up the new
`PATH`.

**Tools report the daemon is not running.** Yerd itself is stopped. Open the Yerd
app (or run `yerdd`) and retry.

## See also

- [`yerd mcp`](../reference/cli/mcp) - the command reference and its stdio contract.
- [Git Worktrees](./worktrees) - what the worktree tools set up.
- [Mail Capture](./mail) and [Insights](./laravel-dumps) - the features
  behind the mail and dump tools.
- [The Daemon](./daemon) - what agents are actually talking to.
