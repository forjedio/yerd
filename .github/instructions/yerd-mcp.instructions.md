---
applyTo: "crates/yerd-mcp/**/*.rs"
---

# yerd-mcp — the MCP server logic

The tool catalog agents call, the JSON-RPC state machine that drives a session,
and the rendering of daemon answers into tool results.

**Layer:** pure and **sans-io**. No stdin/stdout, no socket, no clock, no env,
no async runtime. `handle_line(&str) -> Outgoing` describes what the caller
should do; the caller does it. The stdio loop and the daemon exchange live in
`bin/yerd`'s `mcp_cmd`.

## Owns

- `Server` / `Outgoing` / `PendingCall` / `Availability` — the session machine.
- `protocol.rs` — the JSON-RPC envelope, the handshake, method dispatch.
- `tools.rs` — the catalog: one entry per tool, each mapping to exactly one
  `yerd_ipc::Request`.
- `render.rs` — `Response` → tool result, including the `status` trim and the
  job-polling hint.

## Must not

- Depend on `yerd-ipc`'s `transport` feature, or on tokio, directly or
  transitively. `tests/no_runtime_deps.rs` guards the manifest.
- Reimplement daemon logic. A tool that needs a new capability needs a new
  `Request` in `yerd-ipc` and a daemon handler — not logic here.
- Expose a destructive tool (drop/uninstall/unlink/unpark/clear/delete/stop).
  That exclusion is the feature's safety story, and `tests/tools.rs` pins it.
  Start and restart of services and site processes are allowed: they only run
  what Yerd would run on its own, and a restart is recoverable.
  The sole exception is `remove_worktree`, pinned by
  `remove_worktree_is_the_only_destructive_exception`: agents need to clean up
  the worktrees they make. The daemon limits it to worktrees Yerd created,
  refuses uncommitted changes without `force`, and keeps the branch and the
  database unless `drop_database` is given. Don't add a second exception, and
  don't offer the worktree database modes `reset` and `reseed`, which replace
  a database that may hold data.
- Let an agent choose where or under what name a database is written.
  `snapshot_database` maps to `CreateDbSnapshot` with no `snapshot_name`, so
  it writes into Yerd's snapshot folder and rotates under the keep-count;
  named snapshots are never pruned, so agent-named ones would grow the disk
  without bound. `BackupDatabase` (caller-chosen path), snapshot restore and
  delete, and the keep-count setting stay out.
- Start or restart a `manual` site process. Those are arbitrary user commands
  (a deploy, a data sync), so they can be an egress path. The process tools
  map to the agent-only `AgentStartSiteProcesses`/`AgentRestartSiteProcess`
  requests, and the daemon enforces the rule: a named `manual` process is
  refused with `ProcessRefused`, and an unnamed start skips them. Keep these
  as separate variants rather than a flag on the user requests: a daemon
  that predates them rejects an unknown variant, but would silently drop an
  unknown field and run the process. Don't filter on the MCP side instead,
  since `yerd-mcp` can't see a process's mode.
- Run user code or read a private job. `RunTinker` is never mapped: agents
  already have a shell, and running code over MCP is a new attack surface.
  Tinker runs are private jobs whose output can hold secrets, so `job_status`
  maps to the agent-only `AgentJobStatus`, which the daemon answers with
  `NotFound` for a private job, exactly as for an unknown id. Never map
  `job_status` back to the plain `JobStatus`.
- Add an **egress** path — anything that can send a developer's data off the
  machine. Tunnels are excluded for this reason, and proxy upstreams are
  loopback-only (`req_local_url`) even though the CLI allows any host. An agent
  can be talked into things a user cannot; a proxy rule aimed at a remote host
  hands over a trusted origin's cookies with no TLS warning.

## Protocol rules (easy to get wrong)

- **Never answer a notification.** Branch on the presence of `id` *before*
  dispatching a method. No `id` → consume and return `Outgoing::None`, whatever
  the method. No `method` → a stray response → also ignore.
- **`-32xxx` is for protocol faults, not policy.** A disabled toggle or an
  unreachable daemon is a failed *tool result* (`isError: true`). `initialize`
  always succeeds — a server that fails its handshake looks broken rather than
  switched off.
- **`initialize` and `ping` answer at any time**; only `tools/*` require that
  `initialize` has been answered. "Initialized" means *the server answered
  `initialize`*, not that the client sent `notifications/initialized`.
- **Validate before gating.** Unknown tool / bad args → `-32602` even while
  gated, or the agent is sent to fix the wrong thing.
- **Wire casing is exact**: `protocolVersion`, `serverInfo`, `inputSchema`,
  `isError`. A snake_case `inputSchema` is silently ignored by clients.
- **Replies are single-line.** stdout is newline-framed; an embedded newline
  desynchronises the client.

## Tests / invariants

- `tests/tools.rs` — the catalog name list is **pinned**, every entry is
  well-formed and builds its request, and no destructive tool appears. Treat a
  pin failure as a contract alarm: agents build their calls against this list.
- `tests/protocol.rs` — handshake matrix, notification/request split, error
  codes, the gate, single-line framing.
- `tests/render.rs` — content shape, error mapping, status trim, job hints.
- `tests/no_runtime_deps.rs` — the manifest declares no runtime.

## Review checklist

- [ ] Still pure: no I/O, no clock, no env, no tokio; MSRV 1.77 (no async
      closures — use a generic future bound).
- [ ] New/changed tool: catalog pin, schema, builder arm, and render path all
      updated together; description reads as one sentence.
- [ ] Nothing destructive added beyond `remove_worktree`.
- [ ] Notifications still unanswered; policy still not reported as `-32xxx`.
- [ ] Typed (`thiserror`) errors; no `unwrap`/`expect`/panic/indexing.
