# Laravel Rust {#laravel-rust}

`yerd laravel-rust` 创建 [Laravel Rust](../../guide/laravel-rust) 站点，并控制 Yerd 如何提供这些站点：是否由 Yerd 为你运行应用的开发服务器，以及站点的端口和设置。默认情况下，Yerd 会为每个检测到的站点运行它，因此只有在想自己运行应用时才需要 `off`。

## 概要 {#synopsis}

```sh
yerd laravel-rust new <NAME> [--path DIR] [--database sqlite|postgres|mysql] [--secure]
yerd laravel-rust on <SITE>
yerd laravel-rust off <SITE>
yerd laravel-rust status <SITE>
```

| 命令 | 说明 |
| --- | --- |
| `yerd laravel-rust new <NAME>` | 使用官方 Laravel CLI 创建新的 Laravel Rust 应用并提供服务。参见[创建站点](#create-a-site)。 |
| `yerd laravel-rust on <SITE>` | 重新添加站点的 `laravel-rust` 进程：在第一个请求到来时，如果缺少 `node_modules` 就先运行 `npm install`，然后在站点文件夹中运行 `SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev`。同时让站点 `.env` 中生效的 `APP_URL=` 保持同步。 |
| `yerd laravel-rust off <SITE>` | 移除 `laravel-rust` 进程（并停止它），并在重新扫描和重启后保持关闭。之后请自己运行应用。 |
| `yerd laravel-rust status <SITE>` | 显示站点的端口、是否由 Yerd 运行应用、手动运行的命令；当 `src/app.rs` 中没有 `trust_proxies` 调用时显示警告。 |

`on` 会用当前端口替换已有的 `laravel-rust` 进程，因此再次运行它可以修复端口被手动修改过的定义。对没有该进程的站点运行 `off` 会成功，且不做任何更改。

```sh
$ yerd laravel-rust status my-app
my-app: Laravel Rust app on 127.0.0.1:8100
Yerd does not run it. Start it in the site folder with:
  SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev
or let Yerd run it: yerd laravel-rust on my-app

warning: src/app.rs has no trust_proxies call, so the app will not trust Yerd's X-Forwarded-* headers (HTTPS and host). Add:
  middleware.trust_proxies(["127.0.0.1", "::1"]);
```

`--json` 打印守护进程的回复：`on` 和 `off` 回复 `{"type":"ok"}`，`status` 回复

```json
{
  "type": "laravel_rust_status",
  "status": {
    "site": "my-app",
    "port": 8100,
    "managed": false,
    "manual_command": "SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev",
    "trust_proxies_hint": "middleware.trust_proxies([\"127.0.0.1\", \"::1\"]);"
  }
}
```

当 `src/app.rs` 调用了 `trust_proxies` 或无法读取时，会省略 `trust_proxies_hint`。

## 创建站点 {#create-a-site}

`yerd laravel-rust new <NAME>` 在目标文件夹中运行 `laravel new <NAME> --rust`，把应用连接到所选的数据库，运行 `laravel migrate`，并注册站点。它会在运行时打印作业日志。`<NAME>` 是应用和站点的名称：以字母开头，后跟字母、数字或 `-`；名称会被转为小写，因此 `Blog` 会创建 `blog`。构建和迁移步骤各自最多可运行一小时。

| 选项 | 默认值 | 说明 |
| --- | --- | --- |
| `--path <DIR>` | 当前目录 | 创建项目的文件夹。托管目录会自动提供它；其他文件夹则会关联它。 |
| `--database <DB>` | `sqlite` | `sqlite`、`postgres` 或 `mysql`。`postgres` 和 `mysql` 会在需要时安装并启动 Yerd 的服务，并创建一个以站点命名的数据库。 |
| `--secure` | 关闭 | 通过 HTTPS 提供新站点。 |

```sh
$ yerd laravel-rust new storefront --path ~/Sites --database postgres
Creating storefront in /Users/me/Sites
$ laravel new storefront --rust
...
$ laravel migrate --no-interaction
...
serving http://storefront.test
```

`--json` 在作业结束时打印一个对象 `{"state", "log", "error"}`；名称无效或无法解析文件夹时也打印相同结构的对象。站点创建成功时命令以 `0` 退出，作业失败或被取消时以 `1` 退出，名称无效或无法解析文件夹时以 `2` 退出。

Ctrl-C 会请求 Yerd 取消创建，并继续跟踪进度。如果在 `laravel migrate` 完成之前取消，创建会停止，新文件夹及其创建的任何数据库都会被移除（退出码 `1`）。迁移完成后再取消就太晚了：Yerd 仍会注册站点并设置 `APP_URL`，保留文件夹和数据库，命令以 `0` 退出。再按一次 Ctrl-C 会停止等待（退出码 `130`）；无论哪种情况，创建都会在后台继续。

## 错误 {#errors}

| 情况 | 错误 |
| --- | --- |
| 站点不存在或不是 Laravel Rust 站点 | `not_found`：“`<site>` is not a Laravel Rust site”。 |
| 运行 `on` 时，站点的另一个进程已在等待其端口 | `invalid_path`：“进程 `<name>` 已将端口 `<port>` 用作就绪条件，请移除该进程或将其名称改回 laravel-rust”。 |
| 站点名称无效 | 用法错误（退出码 `2`），在连接守护进程之前报告。 |
| `new` 的名称不以字母开头，或使用了字母、数字和 `-` 以外的字符 | 用法错误（退出码 `2`），在连接守护进程之前报告：“Laravel Rust app names must start with a letter ...”。 |
| 运行 `new` 时缺少 Rust 或版本低于 1.99 | “Laravel Rust 需要 Rust 1.99 或更新版本（检测到 `<version>`）。请在‘开发工具’的 rustup 项中点击‘更新’，或运行 `yerd install tool rustup`。若默认工具链固定为特定版本，请再运行 `rustup default stable`”（或说明如何安装 rustup）。 |
| 运行 `new` 时 `rustc` 存在但无法运行（rustup 没有默认工具链，或固定的工具链未安装） | “rustc 无法运行（`<rustc's message>`）。请在‘开发工具’的 rustup 项中设置稳定版工具链，或运行 `yerd install tool rustup`，也可安装报错中指定的工具链”。 |
| 使用 `postgres`/`mysql` 运行 `new` 时，已存在与站点同名的数据库 | 报告数据库错误；不会创建任何内容。 |
| `new` 的名称已被某个站点使用，或目标文件夹不为空 | “名为‘...’的站点已存在”或“... 已存在，目录中已有内容”。 |

## 另请参阅 {#see-also}

- [Laravel Rust 指南](../../guide/laravel-rust)：检测、端口、重新构建和 `APP_URL`。
- [进程](./processes)：用 `yerd processes logs <SITE> laravel-rust` 查看构建输出。
- [配置参考](../configuration#laravel-rust)：`[laravel_rust]` 表。
