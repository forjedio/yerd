# CLI 参考 {#cli-reference}

`yerd` 命令是一个轻量客户端，通过本地 IPC 套接字与 `yerdd` 守护进程通信。几乎每个子命令都恰好对应一个守护进程请求：`yerd` 在本地校验参数，发送请求，然后把守护进程的回复渲染为便于阅读的文本块或机器可读的 JSON。

本参考完全按照 CLI 的定义，记录每个命令、子命令、位置参数和选项。如果某个选项没有列在这里，它就不存在。

::: tip 提示
`yerd --help` 和 `yerd <command> --help` 始终会打印与已安装版本匹配的权威用法。本参考与这些用法保持一致，并解释每个命令在幕后做了什么。
:::

## 概要 {#synopsis}

```sh
yerd [--json] <COMMAND> [ARGS...]
```

### 全局选项 {#global-flags}

| 选项 | 说明 |
| --- | --- |
| `--json` | 输出机器可读的 JSON，而不是便于阅读的文本。除 [`coverage`](./coverage) 和 [`exec`](./exec) 外的所有命令都可用；这两个命令会把其后的所有内容（包括 `--json`）转发给它们运行的工具。 |
| `--help`、`-h` | 打印命令的帮助。 |
| `--version`、`-V` | 打印 `yerd` 的版本。 |

`--json` 是全局选项，因此可以放在子命令之前或之后：`yerd --json status` 和 `yerd status --json` 等效。在 JSON 模式下，整个守护进程响应会以格式化的 JSON 打印；进程退出码仍然反映成功或失败（参见[退出码](#exit-codes)）。

例外是两个透传命令。[`coverage`](./coverage) 之后的所有内容（包括 `--json`）都会交给 PHP，[`exec`](./exec) 的工具之后的所有内容都会交给该工具，因此 `yerd exec composer show --json` 输出的是 Composer 的 JSON，而不是守护进程响应。`yerd which --json` *不是*例外：`which` 不运行任何东西，所以那里的 `--json` 属于 `yerd`。

::: info 信息
`yerd` 是命令行前端。真正的工作由守护进程（`yerdd`）完成：运行代理、DNS 应答器、PHP-FPM 池和证书颁发机构。它的运行方式参见[守护进程](../../guide/daemon)，请求/响应的传输格式参见 [IPC 协议](/developer/ipc-protocol)。
:::

## 命令 {#commands}

| 分组 | 命令 |
| --- | --- |
| [站点](./sites) | `sites`、`park`、`unpark`、`link`、`unlink`、`root`、`edit`、`term` |
| [Init](./init) | `init`（应用、创建或导出项目的 `.yerd.toml`） |
| [域名](./domains) | `domain list`、`domain add`、`domain remove`、`domain primary`、`domain reset` |
| [代理](./proxies) | `proxy add`、`proxy edit`、`proxy remove`、`proxy list` |
| [路由规则](./routes) | `route add`、`route remove`、`route list` |
| [响应头](./headers) | `header set`、`header remove`、`header list` |
| [进程](./processes) | `processes list`、`add`、`edit`、`remove`、`start`、`stop`、`restart`、`logs`、`settings`、`defaults` |
| [工作树](./worktree) | `worktree add`、`worktree list`、`worktree remove`、`worktree wait`、`worktree setup`、`worktree db isolate`、`worktree db share`、`worktree location` |
| [Laravel Rust](./laravel-rust) | `laravel-rust new`、`laravel-rust on`、`laravel-rust off`、`laravel-rust status` |
| [Laravel Go](./laravel-go) | `laravel-go new`、`laravel-go on`、`laravel-go off`、`laravel-go status` |
| [HTTPS](./https) | `secure`、`unsecure` |
| [PHP](./php) | `use`、`install php`、`uninstall php`、`update php`、`restart php`、`list php`、`list parked`、`set php`、`unset php`、`php ext add`/`remove`/`list`、`php ini set`/`unset`/`list`、`php pool set`/`unset`/`list`、[`coverage`](./coverage) |
| [Xdebug](./xdebug) | `xdebug on`、`xdebug off`、`xdebug status`，以及 `phpdebug` / `php<version>debug` 命令转发程序（shim）|
| [Exec 与 Which](./exec) | `exec php`、`exec composer`、`which php` |
| [Tinker](./tinker) | `tinker -e` |
| [开发工具](./tooling) | `tools`、`install tool`、`uninstall tool`、`adminer open`、`adminer domain`、`path install`、`path uninstall`、`path print` |
| [服务](./services) | `services`、`service available`、`service install`、`service change-version`、`service uninstall`、`service start`、`service stop`、`service restart`、`service set-port`、`service set`、`service unset`、`service overrides`、`service logs`、`service add`、`service remove`、`service set-autostart`、`service set-site` |
| [数据库](./db) | `db list`、`db create`、`db drop`、`db backup`、`db restore`、`db import`、`db snapshot create`/`list`/`restore`/`delete`/`keep` |
| [S3 存储](./s3) | `s3 buckets`、`s3 create-bucket`、`s3 drop-bucket`、`s3 bucket-stats`、`s3 creds` |
| [邮件](./mail) | `mail list`、`mail show`、`mail clear` |
| [局域网共享](./lan) | `lan enable`、`lan disable`、`lan status`、`lan open`、`lan close`、`remote-setup` |
| [网络](./network) | `network proxy status`、`network proxy set`、`network proxy system`、`network proxy off`、`network proxy test` |
| [语言](./language) | `language`（显示或设置界面语言） |
| [隧道](./tunnel) | `tunnel share`、`tunnel stop`、`tunnel status`、`tunnel login`、`tunnel create`、`tunnel delete`、`tunnel list`、`tunnel route`、`tunnel set-host`、`tunnel password`、`tunnel publish`、`tunnel unpublish` |
| [诊断](./diagnostics) | `ping`、`status`、`doctor`、`doctor fix` |
| [提权](./elevation) | `elevate`、`unelevate`、`tld set`、`tld reset` |
| [守护进程控制](./daemon) | `restart daemon`、`daemon install`、`daemon start`、`daemon stop` |
| [自我更新](./update) | `update`（检查或应用 Yerd 自我更新） |
| [卸载](./uninstall) | `uninstall`（完整自我卸载）、`uninstall php`、`uninstall tool` |

## 退出码 {#exit-codes}

`yerd` 会返回有意义的进程退出码，便于在脚本和 CI 中组合使用：

| 退出码 | 含义 |
| --- | --- |
| `0` | 成功。 |
| `1` | 守护进程返回了错误响应，或 `doctor` 运行时出现了 `Fail` 级别的发现项。 |
| `2` | 客户端用法错误（站点名称有误、域名无效、PHP 版本无效、PHP 设置未知或无效）。 |
| `69` | 无法连接守护进程（适用于 `doctor` 以外的命令）。 |
| `74` | 其他传输或 I/O 故障。 |

`yerd worktree wait` 另外增加三个退出码：文件夹不是 Yerd 管理的工作树时为 `3`，初始化失败或尚未运行时为 `4`，时间已到时为 `5`；参见 [`worktree wait`](./worktree#wait)。

在 `elevate`/`unelevate` 路径上可能出现更多退出码：未以 root 运行时为 `77`，无法获取守护进程信息时为 `69`，找不到同目录下的 helper/守护进程二进制文件时为 `74`，任何特权步骤失败时为 `1`。`yerd tld` 使用相同的退出码，另外在 TLD 无效时返回 `2`，在需要检查变更结果时返回 `74`；参见[更改 TLD](./elevation#changing-the-tld)。

```sh
# Use the exit code in a script
if yerd doctor; then
  echo "yerd is healthy"
else
  echo "yerd reported problems (exit $?)"
fi
```

## JSON 输出 {#json-output}

传入 `--json` 可以获得以格式化 JSON 打印的原始守护进程响应，非常适合脚本，也适合[桌面应用](../../guide/desktop-app)和其他工具使用：

```sh
yerd --json status
yerd --json list php --available
yerd --json sites
```

JSON 模式下的退出码与文本模式完全一致，包括 doctor 对 `Fail` 的处理，因此可以分别根据退出码分支并解析响应内容。

## 另请参阅 {#see-also}

- [站点](../../guide/sites)：托管与关联
- [PHP 版本](../../guide/php-versions)：安装、切换和调整 PHP
- [服务与数据库](../../guide/services)：原生 MySQL · MariaDB · Postgres · Redis
- [HTTPS 与证书](../../guide/https)：为站点启用 HTTPS
- [共享站点](../../guide/sharing)：通过 Cloudflare Tunnel 以公开 URL 发布站点
- [提权与权限](../../guide/elevation)：`sudo yerd elevate` 做了什么
- [配置参考](../configuration)：配置文件的键和位置
- [IPC 协议](/developer/ipc-protocol)：每个命令对应的请求/响应接口
- 源代码：[`forjedio/yerd`](https://github.com/forjedio/yerd)
