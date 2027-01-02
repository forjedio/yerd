# AI 智能体 {#ai-agents}

Yerd 自带一个 [MCP](https://modelcontextprotocol.io) 服务器，因此 AI 编程智能体（Claude Code、Cursor、VS Code Copilot，以及其他支持该协议的工具）可以直接操作你的本地环境：列出和创建站点、设置 PHP 版本、配置代理、创建数据库，以及读取应用产生的邮件和调试输出。

它**默认关闭**。在你开启之前，不会暴露任何内容。

## 启用 {#enable-it}

打开 Yerd，进入**设置 › 集成与安全 › AI 智能体（MCP）**，然后打开开关。

这个开关会把 `mcp_enabled` 写入你的配置；Yerd 的守护进程并不会为此运行服务器。每个智能体会话都会运行一个短暂的 `yerd mcp` 进程，由它读取该设置，并通过自己的 stdin/stdout 提供工具。

这意味着：

- **开启**会作用于已经在运行的智能体会话：它们的下一次工具调用即可成功。无需重启。
- **关闭**只作用于之后启动的会话。已经在使用 Yerd 的会话会继续工作，直到它重启。

::: warning 并非安全边界
这个开关只是一个便利控制，而不是沙箱。任何以你的用户身份运行的程序本来就可以通过套接字与 Yerd 的守护进程通信，`yerd` CLI 正是这样工作的。关闭它只会让智能体无法*发现* Yerd 的工具，并不能将 Yerd 与本地软件隔离开来。
:::

## 在智能体中注册 Yerd {#register-yerd-with-your-agent}

这一步只需做一次。`yerd` 可执行文件必须在你的 `PATH` 中：在 macOS 上，可以通过“设置 › 集成与安全 › **命令行工具** › 安装”把它放进去。MCP 服务器开启时，同一行中的**连接智能体**会显示下面的命令，并附带复制按钮。

对于 Claude Code：

```sh
claude mcp add --scope user yerd -- yerd mcp
```

对于使用 JSON 配置文件的智能体（Cursor、VS Code 以及大多数其他工具）：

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

服务器启用后，GUI 卡片会同时显示这两种方式，并附带复制按钮。

要在 Claude Code 中确认是否成功，运行 `/mcp`：`yerd` 应显示为已连接，并且其工具可用。

## 智能体能做什么 {#what-agents-can-do}

| 领域 | 工具 |
| --- | --- |
| 站点 | `list_sites`、`create_site`、`link_site`、`park_directory`、`list_parked`、`set_site_php`、`set_site_secure` |
| 域名 | `add_domain`、`remove_domain` |
| 代理 | `add_proxy`、`remove_proxy`、`add_proxy_rule`、`remove_proxy_rule`、`list_proxies`（上游必须是本地地址） |
| PHP | `list_php`、`list_available_php`、`install_php`、`set_default_php`、`set_php_setting`、`set_xdebug`（为某个版本开启或关闭 Xdebug，可选择模式以及 always/trigger 启动方式；省略 `enabled` 则只更改模式或启动方式，并保留当前的开关状态；`enabled`、`modes`、`start` 至少需要提供一个） |
| 服务 | `list_services`、`list_databases`、`create_database`、`snapshot_database`（将[快照](../reference/cli/db#snapshots)保存到 Yerd 自己的快照目录）、`start_service`、`restart_service` |
| 站点进程 | `list_site_processes`、`start_site_processes`、`restart_site_process` |
| 工作树 | `list_worktrees`、`add_worktree`、`wait_worktree`、`isolate_worktree_database`、`share_worktree_database`、`remove_worktree`（参见 [Git 工作树](./worktrees)） |
| 日志 | `read_logs`（服务日志、站点进程日志或某个 PHP 版本的 [FPM 日志](../reference/cli/php#fpm-log)的末尾部分；最多 500 行） |
| 邮件 | `set_mail_enabled`、`list_mails`、`get_mail` |
| 调试输出 | `set_dumps_enabled`（全局开启或关闭扩展捕获；按站点记录需在 [Insights](./laravel-dumps) 中启用）、`dumps_status`、`list_dumps` |
| Insights | `insights_requests`（某个站点已记录的请求，按最新或最慢排序）、`get_insights_request`（单个请求的查询、调试输出和日志） |
| 健康状态 | `status`、`diagnose`、`job_status` |

### 智能体不能做什么 {#what-agents-cannot-do}

**只有一个破坏性工具**，即下文介绍的 `remove_worktree`。除此之外，智能体可以创建和配置，但不能删除数据库、卸载 PHP 或服务、取消关联或取消托管站点、清除已捕获的邮件、调试输出或 Insights 数据，也不能通过隧道公开共享站点。它可以启动和重启服务及站点进程，但不能停止它们，也不能启动或重启站点的 `manual` 进程：这些进程只有在你手动启动时才会运行。

`remove_worktree` 的存在是为了让智能体能够清理它工作时使用的检出目录。它只移除 Yerd 创建的 [git 工作树](./worktrees)，绝不会移除你的主检出目录或你用 git 创建的工作树。它会删除工作树的文件夹（包括其中的任何 SQLite 数据库文件），并保留分支。存在未提交的更改时它会停止，除非智能体要求丢弃这些更改；工作树自己的数据库会被保留，除非智能体要求删除它。智能体不能重置工作树现有的数据库，也不能为其重新填充数据。该工具被标注为会更改内容，因此你的客户端可以先征求你的确认。

智能体可以为数据库创建快照，但不能恢复、删除或重命名快照，也不能把数据库备份到它自己选择的路径。它创建的快照始终是未命名的，因此会计入每个数据库的保留数量，达到上限后最早的未命名快照会被清理；你命名的快照永远不会被清理。

每个工具都带有 MCP 注解（是否只读、是否具有破坏性，以及是否访问互联网），因此客户端可以让读取操作无需询问直接运行，同时在更改之前仍然征求确认。

**除一个例外，智能体能做的任何事都不会把你的数据发送到本机以外**。这个例外是 `add_worktree`：它会不经询问运行该分支的 Composer 和 npm 脚本（[配置工作树](./worktrees)时总是如此），而脚本可以连接任何服务器。代理上游被限制在本机（`localhost`、`127.0.0.0/8`、`::1`），尽管 `yerd proxy add` 本身接受任何主机。如果代理规则把某个 `.test` 站点指向远程服务器，浏览器就会通过系统已经信任的源，把该站点的 Cookie 和令牌交给那台服务器，因此智能体不能创建这样的规则，原因与它不能打开隧道相同。

这两项限制之所以存在，是因为智能体会根据读到的内容行动，而它读到的内容可能有误，甚至带有恶意。上述列表中的任何操作，请由你本人有意识地使用 `yerd` 或应用来完成。

## 长时间运行的任务 {#long-running-work}

`create_site`、`install_php`、`snapshot_database` 以及两个工作树数据库工具的耗时远超单次调用，因此它们会启动一个后台任务，并立即返回 `job_id`。随后智能体用这个 ID 轮询 `job_status`（每次轮询时传入上一次返回的 `next_cursor`，只获取新的日志行），直到 `state` 变为 `succeeded`、`failed` 或 `cancelled`。Yerd 在工具自身的描述中告诉了智能体这一点，因此智能体会自行处理这个流程。

`set_xdebug` 在单次调用中返回结果：开启 Xdebug 可能需要先下载几 MB 的文件，因此该调用最多允许两分钟，而不是通常的十秒。启动或重启服务或站点进程同样在单次调用中返回，可能需要最多两分半钟，因为数据库首次启动可能较慢；Insights 读取则有三十秒。

`add_worktree` 会自行等待配置完成，最长五分钟，除非智能体要求其他时限。如果时间不够，配置会继续进行，智能体再调用 `wait_worktree`。

任务保存在内存中。如果守护进程在任务进行中重启，该 ID 就会失效：智能体会收到相应提示，并被要求直接核实结果（使用 `list_sites` 或 `list_php`），而不是假定任务已失败。

## 故障排查 {#troubleshooting}

**服务器显示为已连接，但每个工具都提示已禁用**。开关处于关闭状态。请在“设置 › 集成与安全”中打开它；正在运行的会话会在下一次调用时生效。

**服务器无法启动或显示为红色**。智能体无法运行 `yerd mcp`，几乎总是因为 `yerd` 不在智能体继承的 `PATH` 中。请安装命令行工具（“设置 › 集成与安全”），然后重启智能体，使其获取新的 `PATH`。

**工具报告守护进程未运行**。Yerd 本身已停止。打开 Yerd 应用（或运行 `yerdd`）后重试。

## 另请参阅 {#see-also}

- [`yerd mcp`](../reference/cli/mcp)：命令参考及其 stdio 约定。
- [Git 工作树](./worktrees)：工作树工具会配置哪些内容。
- [邮件捕获](./mail)和 [Insights](./laravel-dumps)：邮件和调试输出工具背后的功能。
- [守护进程](./daemon)：智能体实际通信的对象。
