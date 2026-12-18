# Laravel Go {#laravel-go}

`yerd laravel-go` 创建 [Laravel Go](../../guide/laravel-go) 站点，并控制 Yerd 如何提供这些站点：是否由 Yerd 为你运行应用的开发服务器，以及站点的端口、设置和 Go 的情况。默认情况下，Yerd 会为每个检测到的站点运行它，因此只有在想自己运行应用时才需要 `off`。

## 概要 {#synopsis}

```sh
yerd laravel-go new <NAME> [--path DIR] [--database sqlite|postgres|mysql] [--secure]
yerd laravel-go on <SITE>
yerd laravel-go off <SITE>
yerd laravel-go status <SITE>
```

| 命令 | 说明 |
| --- | --- |
| `yerd laravel-go new <NAME>` | 使用官方 Laravel CLI 创建新的 Laravel Go 应用并提供服务。参见[创建站点](#create-a-site)。 |
| `yerd laravel-go on <SITE>` | 重新添加站点的 `laravel-go` 进程：在第一个请求到来时，如果缺少 `node_modules` 就先运行 `npm install`，然后在站点文件夹中运行 `SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev`。同时让站点 `.env` 中生效的 `APP_URL=` 保持同步。 |
| `yerd laravel-go off <SITE>` | 移除 `laravel-go` 进程（并停止它），并在重新扫描和重启后保持关闭。之后请自己运行应用。 |
| `yerd laravel-go status <SITE>` | 显示站点的端口、是否由 Yerd 运行应用、手动运行的命令；当 Go 缺失、版本过旧或无法检查时显示一行说明；当 `bootstrap/app.go` 中没有 `m.Proxies` 行时显示警告。 |

`on` 会用当前端口替换已有的 `laravel-go` 进程。对没有该进程的站点运行 `off` 会成功，且不做任何更改。

```sh
$ yerd laravel-go status shop
shop: Laravel Go app on 127.0.0.1:8101
Go needs attention: Go 1.26.1 installed at /usr/local/go/bin/go, needs 1.27 or newer. Run `yerd install tool go`, or click Install Go on the Go card in Yerd's Tooling; Yerd's Go goes ahead of it on the PATH.

Yerd runs `npm run dev` on the first request (process laravel-go), after a one-time `npm install` when node_modules is missing. Run it yourself instead: yerd laravel-go off shop

warning: bootstrap/app.go doesn't set m.Proxies, so the app ignores Yerd's X-Forwarded-* headers and builds http:// URLs on HTTPS. Add inside the Middleware func:
  m.Proxies = []string{"127.0.0.1", "::1"}
```

`status` 运行的 Go 检查与 Yerd 启动进程前运行的检查相同；所有消息参见 [Go 1.27](../../guide/laravel-go#go-1-27)。

`--json` 打印守护进程的回复：`on` 和 `off` 回复 `{"type":"ok"}`，`status` 回复

```json
{
  "type": "laravel_go_status",
  "status": {
    "site": "shop",
    "port": 8101,
    "managed": true,
    "manual_command": "SERVER_HOST=127.0.0.1 SERVER_PORT=8101 npm run dev",
    "trust_proxies_hint": "m.Proxies = []string{\"127.0.0.1\", \"::1\"}",
    "go_problem": "Go 1.26.1 installed at /usr/local/go/bin/go, needs 1.27 or newer. ..."
  }
}
```

当 `bootstrap/app.go` 设置了 `m.Proxies` 或无法读取时，会省略 `trust_proxies_hint`；当 Go 没有问题时，会省略 `go_problem`。

## 创建站点 {#create-a-site}

`yerd laravel-go new <NAME>` 在目标文件夹中运行 `laravel new <NAME> --go`，把应用连接到所选的数据库，运行 `laravel migrate`，并注册站点。它会在运行时打印作业日志。`<NAME>` 是应用和站点的名称：以字母开头，后跟字母、数字或 `-`；名称会被转为小写，因此 `Shop` 会创建 `shop`。它需要 Go 1.27 或更新版本，并且在已安装 Laravel CLI 时需要 0.5.0 或更新版本；首次使用时会下载最新的 Laravel CLI。

| 选项 | 默认值 | 说明 |
| --- | --- | --- |
| `--path <DIR>` | 当前目录 | 创建项目的文件夹。托管目录会自动提供它；其他文件夹则会关联它。 |
| `--database <DB>` | `sqlite` | `sqlite`、`postgres` 或 `mysql`。`postgres` 和 `mysql` 会在需要时安装并启动 Yerd 的服务，并创建一个以站点命名的数据库。`sqlite` 和 `mysql` 会切换 `bootstrap/app.go` 中的驱动并运行 `go mod tidy`。 |
| `--secure` | 关闭 | 通过 HTTPS 提供新站点。 |

```sh
$ yerd laravel-go new storefront --path ~/Sites --database mysql
Creating storefront in /Users/me/Sites
$ laravel new storefront --go
...
$ go mod tidy
...
$ laravel migrate --no-interaction
...
serving http://storefront.test
```

`--json` 在作业结束时打印一个对象 `{"state", "log", "error"}`；名称无效或无法解析文件夹时也打印相同结构的对象。站点创建成功时命令以 `0` 退出，作业失败或被取消时以 `1` 退出，名称无效或无法解析文件夹时以 `2` 退出。

Ctrl-C 会请求 Yerd 取消创建，并继续跟踪进度。如果在 `laravel migrate` 完成之前取消，创建会停止，新文件夹及其创建的任何数据库都会被移除（退出码 `1`）。迁移完成后再取消就太晚了：Yerd 仍会注册站点并设置 `APP_URL`，命令以 `0` 退出。再按一次 Ctrl-C 会停止等待（退出码 `130`）；无论哪种情况，创建都会在后台继续。

## 错误 {#errors}

| 情况 | 错误 |
| --- | --- |
| 站点不存在或不是 Laravel Go 站点 | `not_found`：“`<site>` is not a Laravel Go site”。 |
| 运行 `on` 时，站点的另一个进程已在等待其端口 | `invalid_path`：“进程 `<name>` 已将端口 `<port>` 用作就绪条件，请移除该进程或将其名称改回 laravel-go”。 |
| 站点名称无效 | 用法错误（退出码 `2`），在连接守护进程之前报告。 |
| `new` 的名称不以字母开头，或使用了字母、数字和 `-` 以外的字符 | 用法错误（退出码 `2`），在连接守护进程之前报告：“Laravel Go app names must start with a letter ...”。 |
| 运行 `new` 时缺少 Go | “尚未安装 Go。Laravel Go 需要 Go 1.27 或更新版本。请在‘新建站点’中或‘开发工具’的 Go 卡片上点击‘安装 Go’，也可运行 `yerd install tool go`。” |
| 运行 `new` 时 Go 版本低于 1.27 | “已安装 Go `<version>`，需要 1.27 或更新版本。……”，并提示使用“更新 Go”（Yerd 管理的 Go）或“安装 Go”（你自己的 Go）以及 `yerd install tool go`。Go 版本未知或无法读取登录 `PATH` 时，也会以同样的方式被拒绝。 |
| 运行 `new` 时 Laravel CLI 版本低于 0.5.0 | “已安装 Laravel CLI `<version>`。Laravel Go 需要 0.5.0 或更新版本。请在‘新建站点’中点击‘更新 Laravel CLI’，或运行 `yerd install tool laravel-cli`。也可在 Yerd 的‘开发工具’中等待出现可用版本后，点击 Laravel CLI 项的‘更新’。” |
| 使用 `postgres`/`mysql` 运行 `new` 时，已存在与站点同名的数据库 | 报告数据库错误；不会创建任何内容。 |
| `new` 的名称已被某个站点使用，或目标文件夹不为空 | “名为‘...’的站点已存在”或“... 已存在，目录中已有内容”。 |

## 另请参阅 {#see-also}

- [Laravel Go 指南](../../guide/laravel-go)：检测、端口、Go 1.27 和 `APP_URL`。
- [进程](./processes)：用 `yerd processes logs <SITE> laravel-go` 查看构建输出。
- [开发工具](./tooling)：`yerd install tool go` 和 `yerd install tool laravel-cli`。
- [配置参考](../configuration#laravel-go)：`[laravel_go]` 表。
