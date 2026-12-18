# Laravel Go {#laravel-go}

Laravel Go 应用（Laravel for Go）不是 PHP 应用：每个应用都运行自己的 HTTP 服务器。与 [Laravel Rust](./laravel-rust) 应用一样，Yerd 仍然为它们提供 `.test` 域名、HTTPS、额外域名、响应头、共享和局域网访问。它把站点的请求转发到应用所在的本地端口，而不是 PHP-FPM，并在你打开站点时替你启动应用。

## 创建新的 Laravel Go 站点 {#create-a-new-laravel-go-site}

Yerd 可以使用官方 Laravel CLI（`laravel new <name> --go`）为你创建一个新的 Laravel Go 应用，配置其数据库，注册并立即提供服务。之后无需再运行任何命令：第一次访问时就会构建并启动应用（见[运行应用](#running-the-app)）。

### 准备工作 {#what-you-need}

- **Go 1.27 或更新版本。** Yerd 会在创建任何内容之前，检查创建时将使用的 Go（先找 Yerd 自己的 Go，再找登录 Shell 的 `PATH` 中的第一个 `go`，见 [Go 1.27](#go-1-27)），如果 Go 缺失、版本过旧或无法读取其版本，就会停止并给出提示。可以在“新建站点”中点击 **安装 Go**（Yerd 的 Go 版本较旧时为 **更新 Go**），使用[开发工具](./tooling)中的 Go 一行，或者运行 `yerd install tool go`。
- **Node。** 缺失时 Yerd 会安装它。
- **Laravel CLI 0.5.0 或更新版本。** Yerd 会在首次使用时下载最新版本。如果已安装的版本较旧，“新建站点”会显示 **更新 Laravel CLI**；`yerd install tool laravel-cli` 的作用相同。它不会被添加到你的 `PATH`，通过 Composer 安装的 `laravel` 也不受影响（见[开发工具](./tooling#laravel-cli)）。

### 在桌面应用中 {#in-the-desktop-app}

1. 在 **站点** 页面上点击 **新建站点**，然后选择 **Laravel** 卡片。输入 **项目名称**：它必须以字母开头，只能包含字母、数字和 `-`。然后在 **语言** 下选择 **Go**。这里没有 PHP 版本选择器，因为应用运行自己的服务器。选择 **位置** 以及是否启用 **HTTPS**，然后点击 **下一步：配置选项**。

   <ThemedImage light="/images/create-laravel-go-1-light.webp" dark="/images/create-laravel-go-1-dark.webp" alt="“新建站点”对话框的“项目”步骤：选中了 Laravel 卡片，“语言”下选择了 Go，项目名称为 orders，位置为 ~/Sites，HTTPS 已开启，没有 PHP 版本选择器" />

   如果 Go 缺失或版本过旧，或已安装的 Laravel CLI 低于 0.5.0，会出现一个缺少工具的步骤，列出需要处理的项目，并提供 **安装 Go**、**更新 Go** 或 **更新 Laravel CLI** 按钮（**安装缺少的工具** 会全部执行）。

2. **选项** 步骤只询问 **数据库**。**Yerd 将执行的操作** 一栏会列出任务要运行的命令。点击 **创建站点**。

   <ThemedImage light="/images/create-laravel-go-2-light.webp" dark="/images/create-laravel-go-2-dark.webp" alt="新建 Laravel Go 站点的“选项”步骤：“数据库”选择了 SQLite（旁边是 PostgreSQL 和 MySQL），“Yerd 将执行的操作”一栏列出了 laravel new orders --go、go mod tidy 和 laravel migrate" />

3. 进度视图会逐一勾选完成的阶段，并在正在运行的阶段下方显示最新输出。**正在生成项目骨架** 阶段会下载入门应用、运行 `npm install` 并编译。你可以关闭对话框：创建会在后台继续进行。

   <ThemedImage light="/images/create-laravel-go-3-light.webp" dark="/images/create-laravel-go-3-dark.webp" alt="“新建站点”对话框正在创建 orders.test，已用时 25 秒：预检已完成，正在生成项目骨架，下方日志中显示 npm 和 Go 模块的下载输出，配置、迁移、向 Yerd 注册和就绪阶段尚未开始" />

4. 完成后，对话框会显示站点地址，以及 **在编辑器中打开**、**Finder** 和 **打开站点**。

   <ThemedImage light="/images/create-laravel-go-4-light.webp" dark="/images/create-laravel-go-4-dark.webp" alt="新建 Laravel Go 站点对话框已完成：orders.test 已就绪，地址为 https://orders.test，Laravel Go 搭配 SQLite，耗时 48 秒，并提供“在编辑器中打开”“Finder”和“打开站点”" />

### 通过 CLI {#from-the-cli}

```sh
yerd laravel-go new shop
yerd laravel-go new storefront --path ~/Sites --database postgres --secure
```

除非用 `--path` 指定其他目录，否则应用会创建在当前目录中；`--database` 选择数据库，`--secure` 启用 HTTPS。该命令会持续输出任务日志，直到任务完成。请参阅 [`yerd laravel-go new`](../reference/cli/laravel-go#create-a-site)。

### 数据库 {#the-database}

**数据库**默认使用 **SQLite**：项目 `storage/` 目录中的一个文件，无需运行任何服务。**PostgreSQL** 和 **MySQL** 使用 Yerd 自己的服务，按需安装并启动，并创建一个以站点命名的数据库（连字符会变成下划线）。Yerd 会相应地设置 `.env` 中的 `DATABASE_URL`；应用根据这个 URL 选择数据库驱动，因此没有 `DB_CONNECTION`。入门应用默认配置为 PostgreSQL，因此对于 SQLite 和 MySQL，Yerd 还会切换 `bootstrap/app.go` 中的驱动（即 import 和 `Drivers` 条目，与框架安装指南中的说明一致），并运行 `go mod tidy`。然后它运行 `laravel migrate`，让第一个页面可以正常工作。

### 执行过程 {#what-happens}

| 阶段 | Yerd 执行的操作 |
| --- | --- |
| 正在预检 | 检查名称和目录，检查 Go，按需安装 Node，并获取或检查 Laravel CLI。此时尚未创建任何内容。 |
| 正在配置数据库 | 仅限 PostgreSQL 和 MySQL：启动服务并创建数据库。 |
| 正在生成项目骨架 | 运行 `laravel new <name> --go`：下载入门应用，运行 `npm install`，编译并生成 `APP_KEY`。 |
| 正在配置 | 设置 `DATABASE_URL`；对于 SQLite 和 MySQL，还会切换 `bootstrap/app.go` 中的驱动并运行 `go mod tidy`。 |
| 正在迁移 | 运行 `laravel migrate`。 |
| 正在向 Yerd 注册 | 将该目录作为站点提供服务。它会被识别为 Laravel Go，获得自己的端口和 `laravel-go` 进程，并把 `APP_URL` 设置为站点地址。 |

`go mod tidy` 使用预检阶段检查过的同一个 Go 运行，并遵循 Yerd 的[出站代理](./corporate-networks)设置；Yerd 不会设置 `GOTOOLCHAIN` 或 `GOFLAGS`。如果迁移完成之前（含迁移）的某一步失败或被取消，Yerd 会删除新建的目录，并删除它创建的数据库。迁移完成后再取消就来不及了：Yerd 仍会注册站点并设置 `APP_URL`。Yerd 拒绝在已有文件的目录中创建项目。在 CLI 中，按 Ctrl-C 会以同样的方式取消创建。

## 检测 {#detection}

如果托管或关联目录根部的 `go.mod` 在单行 `require` 或 `require ( ... )` 块中依赖 `go.laravel.com` 或其某个主版本（例如 `go.laravel.com/v2`），它就是一个 Laravel Go 站点。该路径下的其他模块（例如 `go.laravel.com/inertia`）、`replace` 行或 `go.work` 工作区都不算。Yerd 在桌面应用中将该站点标记为 **Laravel Go**，在 `yerd sites` 的 PHP 列中显示为 `laravel-go`，并且从不使用 PHP 提供它。托管目录中出现的新目录会被立即识别，对 `go.mod` 的修改会在下一次重新扫描时被发现。

在桌面应用中，在 **站点** 页面上选择该站点。详情面板会将框架显示为 **Laravel Go**，并隐藏仅适用于 PHP 的设置。它的 **Laravel Go** 卡片显示 Yerd 转发到的地址、**通过 Yerd 运行** 开关、Go 需要处理时的警告（见 [Go 1.27](#go-1-27)），以及应用尚未信任 Yerd 的代理时的警告（见[信任 Yerd 的代理请求头](#trusting-yerd-s-proxy-headers)）。

## 端口 {#the-port}

每个 Laravel Go 站点都会获得一个独立的回环端口，范围和规则与 Laravel Rust 站点相同，即 `8100`-`8999`：一个空闲的、且没有被其他 Yerd 设置或站点使用的端口。Yerd 会将它保存到配置中，重启后仍然沿用。发往站点各域名的每个请求，无论 HTTP 还是 HTTPS，都会转发到 `127.0.0.1:<port>`，保留 `Host` 请求头，添加 `X-Forwarded-For`、`X-Forwarded-Host` 和 `X-Forwarded-Proto`，并透传 WebSocket 升级请求。

```sh
yerd laravel-go status shop
```

## 运行应用 {#running-the-app}

### Yerd 替你运行 {#yerd-runs-it-for-you}

Yerd 第一次检测到 Laravel Go 站点时，会添加一个名为 `laravel-go` 的[站点进程](./site-processes)，它会在第一个请求到来时在站点目录中运行

```sh
[ -d node_modules ] || npm install && SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev
```

`npm install` 只在缺少 `node_modules` 时运行一次。应用的 `npm run dev` 会启动 air 和 Vite；air 负责构建并运行 Go 服务器，并在你保存 `.go` 文件、`go.mod`、`go.sum` 或 `.env` 时重新构建。

应用构建和启动期间，Yerd 会显示加载页面。首次 `go build` 会下载应用的模块，因此 `laravel-go` 进程最多有 20 分钟时间开始监听其端口。打开加载页面上的 **Show output** 可以查看这一过程。你使用站点期间，Yerd 会保持应用运行，空闲 30 分钟后（如果全局空闲超时更长，则以全局值为准）停止它。在站点 **进程** 卡片上设置的按站点空闲超时优先于这两者。

如果想自己运行应用，请关闭它：

```sh
yerd laravel-go off shop
```

或者关闭站点 **Laravel Go** 卡片上的 **通过 Yerd 运行**。Yerd 会在重新扫描和重启后记住这一选择。`yerd laravel-go on shop` 可以重新开启它。

### 自行运行 {#run-it-yourself}

当 Yerd 没有运行应用时，`yerd laravel-go status` 和桌面应用会显示需要在站点目录中运行的命令，并填好站点的端口：

```sh
SERVER_HOST=127.0.0.1 SERVER_PORT=8101 npm run dev
```

### 项目骨架中的队列工作进程 {#the-skeleton-s-queue-worker}

新应用骨架的 `npm run dev` 还会通过 `concurrently --kill-others` 启动一个队列工作进程。骨架的 `.env` 指向 PostgreSQL，因此如果数据库无法访问，工作进程可能会退出，并连带关闭服务器。请让 `.env` 指向一个正在运行的数据库（例如 Yerd 的某个[服务](./services)），或者从 `package.json` 的 `dev` 脚本中移除 `dev:queue`。

### 日志 {#logs}

```sh
yerd processes logs shop laravel-go
```

或者点击站点 **进程** 卡片中 `laravel-go` 一行的 **日志**。

## Go 1.27 {#go-1-27}

Laravel Go 需要 Go 1.27 或更新版本。`laravel-go` 进程运行其 `PATH` 中的第一个 `go`：

1. Yerd 自己的 Go，前提是你已经从[开发工具](./tooling)或通过 `yerd install tool go` 安装了它。它排在最前面。
2. 否则，使用登录 Shell 的 `PATH` 中的第一个 `go`。

在启动进程之前，Yerd 会在站点目录中以 `GOTOOLCHAIN=local` 运行同一个 `go` 的 `go version`，这样版本管理器（asdf、mise、goenv）会像为服务器选择版本时一样，选出你项目固定的 Go，并且不会下载任何工具链。如果 Go 缺失或版本过旧，Yerd 会停止启动。此时加载页面会说明原因并给出解决办法，**进程** 卡片、**Laravel Go** 卡片和 `yerd laravel-go status` 也会显示相同的信息：

| Yerd 的发现 | 消息 |
| --- | --- |
| 完全没有 Go | 尚未安装 Go。Laravel Go 需要 Go 1.27 或更新版本，请运行 `yerd install tool go`，或在 Yerd 的“开发工具”中点击 Go 卡片上的“安装”。 |
| 你的 Go 版本较旧 | 已在 /usr/local/go/bin/go 安装 Go 1.26.1，需要 1.27 或更新版本。请运行 `yerd install tool go`，或在 Yerd 的“开发工具”中点击 Go 卡片上的“安装 Go”。Yerd 管理的 Go 会在 PATH 中优先使用。 |
| Yerd 的 Go 版本较旧 | Yerd 的 Go 1.26.1 低于 Laravel Go 要求的版本 1.27。请运行 `yerd install tool go` 更新，也可在 Yerd 的“开发工具”中等待出现可用版本后，点击 Go 项的“更新”。 |

安装 Yerd 的 Go 不会影响你自己的 Go：它只在 Yerd 运行的进程中排在前面。失败后，下一个请求会在失败后重试间隔过后再次尝试。

有时 Yerd 无法判断。当它无法读取登录 Shell 的 `PATH`，或某个 `go` 没有报告其版本时，卡片和 `yerd laravel-go status` 会说明这一点，但进程仍会启动。如果随后启动失败，加载页面上的输出会说明原因，而 `yerd install tool go` 可以为你安装一个始终排在最前面的 Go。

**Laravel Go** 卡片会在你选择站点时检查 Go。安装 Go 后，请重新选择该站点以刷新卡片。

### GOTOOLCHAIN {#gotoolchain}

Yerd 不会改动 `GOTOOLCHAIN`：进程继承你的设置，因此 Go 1.27 或更新版本仍然可以下载项目 `go.mod` 要求的更新工具链。不过，版本检查只看已安装的 Go（`GOTOOLCHAIN=local`），即使较旧的 Go 本可以自行切换到更新的工具链，也会被阻止。它能否切换取决于其打包方式（某些 Linux 软件包会设置 `GOTOOLCHAIN=local`）、网络访问以及校验和数据库，而且不在你的项目中运行 `go` 就无法安全地检查。安装 Yerd 的 Go 即可确保无误。

## 信任 Yerd 的代理请求头 {#trusting-yerd-s-proxy-headers}

Laravel Go 应用会忽略来自未列出代理的 `X-Forwarded-*` 请求头，并且没有可以改变这一点的环境变量。没有这些请求头，它会在 HTTPS 站点上生成 `http://` 链接。主机名本身已经正确，因为 Yerd 保留了原始的 `Host` 请求头。

当 `bootstrap/app.go` 中没有 `m.Proxies` 行时，`yerd laravel-go status` 和桌面应用会显示一条警告，并给出需要添加到 `Middleware` 函数内的代码行：

```go
Middleware: func(m *laravel.Middleware, cfg *config.Config) {
	m.Proxies = []string{"127.0.0.1", "::1"}
	// ...
},
```

Yerd 从不修改你的源代码。

## APP_URL {#app-url}

当站点的 `.env` 中有一行生效的 `APP_URL=` 时，Yerd 会让它与站点地址保持一致：Yerd 首次检测到站点、开启或关闭 HTTPS、更改主域名，或开启 **通过 Yerd 运行** 时，都会把它改写为 `https://shop.test`（或当前的协议和域名）。被注释掉或缺失的 `APP_URL` 不受影响。

## 须知 {#good-to-know}

- 重命名 `laravel-go` 进程后，它会变成一个普通进程：失去 20 分钟的启动时限和 Go 检查，并且只要它还在等待站点的端口，`yerd laravel-go on` 就会拒绝执行。
- Laravel Go 站点不接受路由规则（`yerd route add`）：所有路由都由它自己的服务器处理。
- `laravel-go` 进程永远不会被写入[项目文件](./project-file)导出。
- PHP 设置、Xdebug 和 Insights 不适用于 Laravel Go 站点。

## 另请参阅 {#see-also}

- [`yerd laravel-go`](../reference/cli/laravel-go) - 命令参考。
- [Laravel Rust](./laravel-rust) - Laravel Rust 应用使用相同的服务模式。
- [站点进程](./site-processes) - 按需进程如何启动、等待和停止。
- [开发工具](./tooling) - 安装 Yerd 的 Go。
- [配置参考](../reference/configuration#laravel-go) - `[laravel_go]` 表。
