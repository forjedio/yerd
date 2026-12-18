# 进程 {#processes}

`yerd processes` 管理站点的**按需进程**：例如 `npm run dev` 或 `php artisan horizon` 这类命令，Yerd 会在站点首次收到请求时启动它们，在它们就绪之前挂起该请求，并在站点空闲一段时间后停止它们。[站点进程指南](../../guide/site-processes)解释了它们的行为方式；本页列出所有命令和标志。

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd processes list [SITE]` | 列出所有站点或某个站点的进程及其状态。 | `yerd processes list acme-shop` |
| `yerd processes add <SITE> <NAME> <COMMAND>` | 为站点添加进程。 | `yerd processes add acme-shop vite "npm run dev" --ready file:public/hot` |
| `yerd processes edit <SITE> <NAME>` | 修改进程。只修改所传标志对应的字段。 | `yerd processes edit acme-shop vite --ready tcp:5173` |
| `yerd processes remove <SITE> <NAME>` | 先停止进程，再将其删除。 | `yerd processes remove acme-shop vite` |
| `yerd processes start <SITE> [NAME]` | 启动站点的进程并等待就绪（最长两分钟）。 | `yerd processes start acme-shop` |
| `yerd processes stop <SITE> [NAME]` | 停止站点的进程。 | `yerd processes stop acme-shop` |
| `yerd processes restart <SITE> <NAME>` | 单独重启一个正在运行的进程。 | `yerd processes restart acme-shop horizon` |
| `yerd processes logs <SITE> <NAME>` | 输出进程日志的末尾内容。 | `yerd processes logs acme-shop vite -n 50` |
| `yerd processes settings <SITE>` | 查看或修改站点的空闲超时和唤醒设置。 | `yerd processes settings acme-shop --idle-timeout 60` |
| `yerd processes defaults` | 查看或修改全局默认设置。 | `yerd processes defaults --idle-minutes 30` |

每个命令都接受 `--json`，以输出机器可读的结果。

```sh
$ yerd processes list
acme-shop: ready, idle timeout 15 min (default), tunnel/LAN wake on (default)
  NAME     KIND    MODE        STATE    PID    COMMAND
  vite     daemon  on_request  running  48213  npm run dev
    ready: file:public/hot
  horizon  daemon  on_request  running  48231  php artisan horizon
```

## add 和 edit {#add-and-edit}

`add` 接受站点、进程名称和命令。名称由小写字母、数字、`-` 和 `_` 组成（以字母或数字开头），最多 32 个字符，并且在站点内必须唯一。请用引号括起命令：它会以你的身份通过你的登录 shell 运行，并且 Yerd 的 PHP、Node 和 Composer 命令转发程序（shim）位于 `PATH` 的最前面。

`edit` 接受站点和当前名称，并且只修改你传入的标志。

| 标志 | `add` | `edit` | 含义 |
| --- | --- | --- | --- |
| `--kind <run\|daemon>` | 是 | 是 | `daemon`（默认）在站点保持预热期间持续运行；`run` 必须以 0 退出，站点才会开始提供服务。 |
| `--mode <on-request\|always\|manual>` | 是 | 是 | `on-request`（默认）在收到第一个请求时启动，空闲时停止；`always` 随 Yerd 启动；`manual` 只通过 `yerd processes start` 启动。 |
| `--cwd <DIR>` | 是 | 是 | 工作目录，相对于站点根目录。 |
| `--no-cwd` | | 是 | 改回从站点根目录运行。 |
| `--ready <CHECK>` | 是 | 是 | daemon 证明自己已就绪的方式：`tcp:<port>`、`file:<path>`、`delay:<secs>` 或 `default`（持续运行超过全局 `alive_secs` 后仍在运行）。 |
| `--stop-signal <SIGNAL>` | 是 | 是 | 用于正常停止的信号：`term`（默认）、`int` 或 `quit`。不区分大小写，`SIG` 前缀可选。 |
| `--stop-grace <SECS\|default>` | 是 | 是 | 从发送停止信号到强制终止之间的秒数，或使用 `default` 采用全局 `stop_grace_secs`。 |
| `--name <NEW_NAME>` | | 是 | 重命名进程。 |
| `--command <COMMAND>` | | 是 | 替换命令行。 |

```sh
yerd processes add acme-shop migrate "php artisan migrate --force" --kind run
yerd processes add acme-shop horizon "php artisan horizon" --stop-grace 70
yerd processes add acme-shop vite "npm run dev" --cwd frontend --ready tcp:5173 --stop-signal int
yerd processes edit acme-shop vite --no-cwd --ready file:public/hot
```

Horizon 和 `queue:work` 收到 `SIGTERM` 时会先完成当前任务，这最多可能需要队列的 `timeout` 时长（默认 60 秒）。请为它们设置比这更长的 `--stop-grace`，以免停止操作在任务进行到一半时将其终止。

添加、修改或删除进程会立即生效。如果站点的按需进程正在运行，整组进程会停止，并在下一个请求到来时重新启动。修改过的 `always` 进程会重启，修改过的 `manual` 进程会停止，直到你再次启动它。

## start、stop 和 restart {#start-stop-and-restart}

- `start <SITE>` 像站点收到第一个请求时那样预热站点，同时还会启动其 `always` 和 `manual` 进程。`start <SITE> <NAME>` 启动一个进程；指定一个 `on_request` 进程会启动站点的整组按需进程，因为它们一起预热。两种方式都会等待进程就绪，最长两分钟；如果某个进程失败，则以该进程的错误失败。
- `stop <SITE>` 停止站点的所有进程。指定一个 `on_request` 进程会停止整组按需进程；指定 `always` 或 `manual` 进程则只停止该进程。
- `restart <SITE> <NAME>` 重启一个正在运行的进程，站点的其他进程继续运行，例如在修改代码后重启 Horizon。已停止的进程会被直接启动。`run` 进程无法重启，因为它在每次预热时只运行一次。该命令会等待新进程就绪。

## logs {#logs}

```sh
yerd processes logs acme-shop vite        # last 100 lines
yerd processes logs acme-shop vite -n 500
```

`-n, --lines <LINES>` 设置要输出的末尾行数（默认 100）。日志位于 Yerd 状态目录下的 `site-processes/<site>/<name>.log`，达到全局 `log_max_mb` 时会轮转为 `<name>.log.1`。

## settings {#settings}

不带标志时，`settings` 显示站点的进程及其两项设置。每个标志接受一个值或 `default`；`default` 会清除站点的覆盖值，使全局默认值生效。

| 标志 | 含义 |
| --- | --- |
| `--idle-timeout <MINUTES\|default>` | 没有请求多少分钟后停止 `on_request` 进程。别名 `--idle-minutes`。 |
| `--wake-on-shared <on\|off\|default>` | 共享和局域网请求是否可以启动已停止的进程。别名 `--wake-on-share`。 |

```sh
yerd processes settings acme-shop --idle-timeout 60 --wake-on-shared off
yerd processes settings acme-shop --idle-timeout default
```

## defaults {#defaults}

不带标志时，`defaults` 显示全局默认设置，以及每项是否为内置值。每个标志接受一个数字（或 `true`/`false`），或使用 `default` 恢复内置值。

```sh
$ yerd processes defaults
Site process defaults:
  idle_minutes           15  (built-in)
  hold_secs              30  (built-in)
  failure_cooldown_secs  10  (built-in)
  run_timeout_secs       600  (built-in)
  alive_secs             3  (built-in)
  stop_grace_secs        10  (built-in)
  wake_on_shared         true  (built-in)
  log_max_mb             10  (built-in)
```

| 标志 | 内置值 | 含义 |
| --- | --- | --- |
| `--idle-minutes <N\|default>` | 15 | 空闲多少分钟后停止 `on_request` 进程。 |
| `--hold-secs <N\|default>` | 30 | 进程启动期间，非浏览器请求被挂起的秒数。 |
| `--failure-cooldown-secs <N\|default>` | 10 | 启动失败后显示错误的秒数，之后请求才会重试启动。 |
| `--run-timeout-secs <N\|default>` | 600 | 单个 `run` 进程允许运行的秒数。 |
| `--alive-secs <N\|default>` | 3 | 没有就绪检查的 daemon 必须保持运行多少秒才算就绪。 |
| `--stop-grace-secs <N\|default>` | 10 | 从发送停止信号到强制终止之间的秒数。 |
| `--log-max-mb <N\|default>` | 10 | 进程日志在轮转前可达到的大小（MiB）。 |
| `--wake-on-shared <true\|false\|default>` | true | 共享和局域网请求是否可以启动进程。 |
| `--reset [<FIELD>]` | | 恢复内置值：不带值时恢复所有字段，或只恢复一个字段（`--reset idle-minutes`）。可重复使用。 |

站点自身的空闲超时和唤醒设置（参见 [settings](#settings)）会覆盖对应的默认值。更改从下一次启动或停止时开始生效。

## 另请参阅 {#see-also}

- [站点进程指南](../../guide/site-processes)
- [项目文件 `[[processes]]`](../project-file#processes)：将进程随项目一起提交
- [配置文件 `[site_processes]`](../configuration#site-processes)：进程的存储方式
