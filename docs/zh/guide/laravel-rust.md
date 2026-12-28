# Laravel Rust {#laravel-rust}

Laravel Rust 应用不是 PHP 应用：每个应用都运行自己的 HTTP 服务器。Yerd 仍然为它们提供 `.test` 域名、HTTPS、额外域名、响应头、共享和局域网访问。它把站点的请求转发到应用所在的本地端口，而不是 PHP-FPM，并且可以在你打开站点时替你启动应用。

## 创建新的 Laravel Rust 站点 {#create-a-new-laravel-rust-site}

Yerd 可以使用官方 Laravel CLI（`laravel new <name> --rust`）为你创建一个新的 Laravel Rust 应用，配置其数据库，注册并立即提供服务。之后无需再运行任何命令：第一次访问时就会构建并启动应用（见[运行应用](#running-the-app)）。

### 准备工作 {#what-you-need}

- **通过 rustup 安装的 Rust 1.99 或更新版本。** Yerd 会在创建任何内容之前进行检查，如果 Rust 缺失、版本过旧或 rustup 没有可用的工具链，就会停止并给出提示。可以在[开发工具](./tooling)中的 rustup 一行安装或更新它，也可以运行 `yerd install tool rustup`，在已安装 rustup 时它会运行 `rustup update stable`。如果你的默认工具链被固定到某个版本或是 nightly，请先运行 `rustup default stable`。Yerd 使用 rustup 自己位于 `~/.cargo/bin` 中的 `rustc`，即使 Homebrew 或发行版提供的 Rust 在你的 `PATH` 中排在更前面也是如此。
- **C 工具链**，用于构建应用：macOS 上需要 Xcode Command Line Tools（`xcode-select --install`），Linux 上需要 C 链接器（`cc`，例如来自 `build-essential`），以及 `curl` 和 `tar`。
- **Node。** 缺失时 Yerd 会安装它。
- **Laravel CLI。** Yerd 会在首次使用时把它下载到自己的数据目录中。它不会被添加到你的 `PATH`，通过 Composer 安装的 `laravel` 也不受影响。

### 在桌面应用中 {#in-the-desktop-app}

1. 在 **站点** 页面上点击 **新建站点**，然后选择 **Laravel** 卡片。输入 **项目名称**：它必须以字母开头，只能包含字母、数字和 `-`。然后在 **语言** 下选择 **Rust**。这里没有 PHP 版本选择器，因为应用运行自己的服务器。选择 **位置** 以及是否启用 **HTTPS**，然后点击 **下一步：配置选项**。

   <ThemedImage light="/images/create-laravel-rust-1-light.webp" dark="/images/create-laravel-rust-1-dark.webp" alt="“新建站点”对话框的“项目”步骤：选中了 Laravel 卡片，“语言”下选择了 Rust，项目名称为 orders，位置为 ~/Sites，HTTPS 已开启，没有 PHP 版本选择器" />

   如果缺少 rustup，会出现一个缺少工具的步骤，提示先安装它。如果已有 rustup 但 Rust 版本低于 1.99，该行会显示你当前的版本，并提供 **更新 Rust**，它会运行 `rustup update stable`（**安装缺少的工具** 的作用相同）。对应的 CLI 命令是 `yerd install tool rustup`。如果你的默认工具链被固定到某个版本或是 nightly 版本，更新稳定版不会改变它：这时该行会提示你运行 `rustup default stable`。

2. **选项** 步骤只询问 **数据库**。**Yerd 将执行的操作** 一栏会列出任务要运行的命令。点击 **创建站点**。

   <ThemedImage light="/images/create-laravel-rust-2-light.webp" dark="/images/create-laravel-rust-2-dark.webp" alt="新建 Laravel Rust 站点的“选项”步骤：“数据库”选择了 SQLite（旁边是 PostgreSQL 和 MySQL），“Yerd 将执行的操作”一栏列出了 laravel new orders --rust 和 laravel migrate" />

3. 进度视图会逐一勾选完成的阶段，并在正在运行的阶段下方显示最新输出。**正在生成项目骨架** 阶段会下载入门应用、运行 `npm install` 并编译，因此第一次创建可能需要几分钟。你可以关闭对话框：创建会在后台继续进行。

   <ThemedImage light="/images/create-laravel-rust-3-light.webp" dark="/images/create-laravel-rust-3-dark.webp" alt="“新建站点”对话框正在创建 orders.test，已用时 1 分 35 秒：预检已完成，正在生成项目骨架，下方日志中显示 cargo build 输出，配置、迁移、向 Yerd 注册和就绪阶段尚未开始" />

4. 完成后，对话框会显示站点地址，以及 **在编辑器中打开**、**Finder** 和 **打开站点**。

   <ThemedImage light="/images/create-laravel-rust-4-light.webp" dark="/images/create-laravel-rust-4-dark.webp" alt="新建 Laravel Rust 站点对话框已完成：orders.test 已就绪，地址为 https://orders.test，Laravel Rust 搭配 SQLite，耗时 4 分 12 秒，并提供“在编辑器中打开”“Finder”和“打开站点”" />

### 通过 CLI {#from-the-cli}

```sh
yerd laravel-rust new orders
yerd laravel-rust new storefront --path ~/Sites --database postgres --secure
```

除非用 `--path` 指定其他目录，否则应用会创建在当前目录中；`--database` 选择数据库，`--secure` 启用 HTTPS。该命令会持续输出任务日志，直到任务完成。请参阅 [`yerd laravel-rust new`](../reference/cli/laravel-rust#create-a-site)。

### 数据库 {#the-database}

**数据库**默认使用 **SQLite**：项目中的一个文件，无需运行任何服务。**PostgreSQL** 和 **MySQL** 使用 Yerd 自己的服务，按需安装并启动，并创建一个以站点命名的数据库（连字符会变成下划线）。Yerd 会相应地切换应用的 `laravel-rust` Cargo 特性以及 `.env` 中的 `DB_CONNECTION` 和 `DATABASE_URL` 行，然后运行 `laravel migrate`，让第一个页面可以正常工作。

### 执行过程 {#what-happens}

| 阶段 | Yerd 执行的操作 |
| --- | --- |
| 正在预检 | 检查名称和目录，检查 Rust，按需安装 Node 并获取 Laravel CLI。此时尚未创建任何内容。 |
| 正在配置数据库 | 仅限 PostgreSQL 和 MySQL：启动服务并创建数据库。 |
| 正在生成项目骨架 | 运行 `laravel new <name> --rust`：下载入门应用，运行 `npm install`，编译并生成 `APP_KEY`。 |
| 正在配置 | 将 Cargo 特性和 `.env` 切换到所选数据库。 |
| 正在迁移 | 运行 `laravel migrate`。 |
| 正在向 Yerd 注册 | 将该目录作为站点提供服务。它会被识别为 Laravel Rust，获得自己的端口和 `laravel-rust` 进程，并把 `APP_URL` 设置为站点地址。 |

构建和迁移最多可用一小时，以应对较慢的首次编译。如果迁移完成之前（含迁移）的某一步失败或被取消，Yerd 会删除新建的目录，并删除它创建的数据库。迁移完成后再取消就来不及了：Yerd 仍会注册站点并设置 `APP_URL`，同时保留目录和数据库。Yerd 拒绝在已有文件的目录中创建项目。已存在的空目录会被替换：在 Laravel CLI 重新创建它之前会先删除它，创建失败时也不会恢复。Laravel CLI 可能会在 `~/.laravel/` 中保留一个用于更新检查的小缓存。

在 CLI 中，按 Ctrl-C 会以同样的方式取消创建：在迁移完成之前，Yerd 会停止构建，删除新建的目录，并删除它创建的数据库；在此之后，创建会正常完成。再次按 Ctrl-C 可停止等待。

## 检测 {#detection}

如果托管或关联目录的 `Cargo.toml` 在 `[dependencies]` 下列出了 `laravel-rust`，它就是一个 Laravel Rust 站点。Yerd 在桌面应用中将该站点标记为 **Laravel Rust**，在 `yerd sites` 的 PHP 列中显示为 `laravel-rust`，并且从不使用 PHP 提供它。托管目录中出现的新目录会被立即识别；关联站点或 Yerd 已知的托管站点，会在下一次站点变更、重新扫描或守护进程重启时重新检测。

重命名的依赖（`framework = { package = "laravel-rust", ... }`）同样有效。仅通过 `[workspace.dependencies]` 声明的依赖不会被检测到。

在桌面应用中，在 **站点** 页面上选择该站点。详情面板会将框架显示为 **Laravel Rust**，并隐藏仅适用于 PHP 的设置。它的 **Laravel Rust** 卡片显示 Yerd 转发到的地址、**通过 Yerd 运行** 开关，以及在应用尚未信任 Yerd 的代理时显示的警告（见[信任 Yerd 的代理请求头](#trusting-yerd-s-proxy-headers)）。

<ThemedImage light="/images/laravel-rust-site-light.webp" dark="/images/laravel-rust-site-dark.webp" alt="选中 storefront.test 的“站点”页面：列表中将其标记为 Laravel Rust，没有 PHP 版本；详情面板中框架显示为“Laravel Rust，使用自有服务器”，下方是 Laravel Rust 卡片，地址为 127.0.0.1:8100，“通过 Yerd 运行”开关已开启，并显示“代理未受信任”警告和可复制的 trust_proxies 代码行" />

## 端口 {#the-port}

每个 Laravel Rust 站点都会从 `8100`-`8999` 范围内获得一个独立的回环端口。Yerd 会选择一个空闲的、且没有被其他 Yerd 设置（服务、邮件、Web、DNS 或局域网设置端口，或本地代理目标）使用的端口，保存到配置中并一直沿用：重启后站点仍使用同一个端口。发往站点各域名的每个请求，无论 HTTP 还是 HTTPS，都会转发到 `127.0.0.1:<port>`（应用只监听 IPv6 时为 `[::1]:<port>`），保留 `Host` 请求头，添加 `X-Forwarded-For`、`X-Forwarded-Host` 和 `X-Forwarded-Proto`，并透传 WebSocket 升级请求。

查看端口：

```sh
yerd laravel-rust status my-app
```

## 运行应用 {#running-the-app}

### Yerd 替你运行 {#yerd-runs-it-for-you}

无需任何设置。Yerd 第一次检测到 Laravel Rust 站点时，会添加一个名为 `laravel-rust` 的[站点进程](./site-processes)，它会在第一个请求到来时在站点目录中运行

```sh
[ -d node_modules ] || npm install && SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev
```

因此，新克隆的项目会先运行一次 `npm install`，已安装依赖的项目则直接启动。应用构建和启动期间，Yerd 会显示加载页面；你使用站点期间，它会保持应用运行；空闲 30 分钟后（如果全局空闲超时更长，则以全局值为准）停止应用，因为冷启动可能意味着一次缓慢的 `cargo build`。在站点 **进程** 卡片上设置的按站点空闲超时优先于这两者。

如果想自己运行应用，请关闭它：

```sh
yerd laravel-rust off my-app
```

或者在桌面应用中关闭站点 **Laravel Rust** 卡片上的 **通过 Yerd 运行**。Yerd 会记住这一选择：重新扫描或重启时不会再添加该进程。移除站点（取消关联，或取消托管其目录）会清除这一设置，因此重新添加站点后服务器会重新开启。`yerd laravel-rust on my-app` 可以重新开启它。

### 自行运行 {#run-it-yourself}

当 Yerd 没有运行应用时，`yerd laravel-rust status` 和桌面应用会显示需要在站点目录中运行的命令，并填好站点的端口：

```sh
SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev
```

## 首次构建与重新构建 {#the-first-build-and-rebuilds}

冷启动的 `cargo build` 可能需要几分钟，因此受管理的 `laravel-rust` 进程最多有 20 分钟时间开始监听其端口，而不是通常的一分钟。打开加载页面上的 **Show output** 可以实时查看构建过程。应用编译期间，或保存文件后重启期间，端口上没有任何程序在监听。在这段时间里，Yerd 会向浏览器显示自动刷新的加载页面，向其他请求返回带 `Retry-After` 的 `503`，而不是报错，并在应用恢复后自动跳转到你的页面。

<ThemedImage light="/images/laravel-rust-loading-light.png" dark="/images/laravel-rust-loading-dark.png" alt="storefront.test 的加载页面：“Starting processes 1:05”，展开的 Show output 面板显示本次运行的输出：服务器的 cargo build 正在编译 crate（标记为 [server]），以及 Vite 开发服务器的就绪信息（标记为 [vite]）" />

输出面板会自动跟随最新到达的行，除非你向上滚动查看内容。它只在来自本机的请求中显示：局域网中的手机或共享链接的访问者看到的加载页面不包含该面板。

当你自行运行应用但它没有在运行时，也会出现加载页面。如果加载页面一直不消失，请检查构建输出：

```sh
yerd processes logs my-app laravel-rust
```

或者点击站点 **进程** 卡片中 `laravel-rust` 一行的 **日志**。

## cargo 与 node {#cargo-and-node}

和所有站点进程一样，该进程通过你的登录 Shell 运行。Yerd 管理的 `node` 和 `npm` 排在 `PATH` 最前面，其次是 `~/.cargo/bin`（rustup 将 `cargo` 安装在这里，如果该目录存在），然后才是你登录时的 `PATH`。因此，应用使用 rustup 的工具链构建，也就是 Yerd 创建应用时检查的同一个工具链，即使 Homebrew 或发行版提供的 Rust 在你登录时的 `PATH` 中排在更前面也是如此。其他站点进程则把 `~/.cargo/bin` 放在最后。你可以在桌面应用的[开发工具](./tooling)页面安装 rustup。

## 信任 Yerd 的代理请求头 {#trusting-yerd-s-proxy-headers}

只有在被告知信任代理时，应用才会采信 `X-Forwarded-*` 请求头。否则，它会在 HTTPS 站点上生成 `http://` 链接。当 `src/app.rs` 中没有 `trust_proxies` 调用时，`yerd laravel-rust status` 和桌面应用会显示一条警告，并给出需要添加到中间件配置中的代码行：

```rust
middleware.trust_proxies(["127.0.0.1", "::1"]);
```

Yerd 从不修改你的源代码。

## APP_URL {#app-url}

当站点的 `.env` 中有一行生效的 `APP_URL=` 时，Yerd 会让它与站点地址保持一致：Yerd 首次检测到站点、开启或关闭 HTTPS、更改主域名，或开启 **通过 Yerd 运行** 时，都会把它改写为 `https://my-app.test`（或当前的协议和域名）。被注释掉或缺失的 `APP_URL` 不受影响。

## 须知 {#good-to-know}

- 使用 `yerd processes edit` 重命名 `laravel-rust` 进程后，它会变成一个普通进程：失去 20 分钟的启动时限，开关也会显示为关闭。此时只要该进程还在等待站点的端口，`yerd laravel-rust on` 就会拒绝执行；请移除它，或将它改回 `laravel-rust`。
- 你自己命名为 `laravel-rust` 的进程会被 `on` 替换，并被 `off` 移除。只有 Yerd 写入的那条确切命令才享有 20 分钟的启动时限。
- Laravel Rust 站点不接受路由规则（`yerd route add`）：所有路由都由它自己的服务器处理。
- `laravel-rust` 进程永远不会被写入[项目文件](./project-file)导出，因为它的命令包含本机的端口。
- PHP 设置、Xdebug 和 Insights 不适用于 Laravel Rust 站点。

## 另请参阅 {#see-also}

- [`yerd laravel-rust`](../reference/cli/laravel-rust) - 命令参考。
- [创建新站点](./sites#create-a-new-site) - “新建站点”对话框。
- [站点进程](./site-processes) - 按需进程如何启动、等待和停止。
- [配置参考](../reference/configuration#laravel-rust) - `[laravel_rust]` 表。
