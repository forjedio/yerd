# 开发工具 {#tooling}

Yerd 可以安装典型 PHP、Laravel 或 WordPress 项目会用到的**开发者工具**：[Composer](https://getcomposer.org)、[Bun](https://bun.sh)、[pnpm](https://pnpm.io)、**Laravel 安装器**、**WP-CLI**、**cloudflared**（用于[共享](./sharing)的 Cloudflare Tunnel 连接器）、**ngrok** 和 **zrok** 隧道代理、**Go**，以及 **Adminer** 数据库管理工具。安装方式与 [PHP 版本](./php-versions)相同：按需获取独立的二进制文件（Laravel 安装器和 WP-CLI 通过 Composer 构建），并放到你的 `PATH` 中。无需系统包管理器，无需全局安装，也无需手动卸载任何东西。已经在别处装过某个工具？Yerd 会[检测到它](#external-tools)，并且对大多数工具会直接使用它。

Node.js 有单独的页面，介绍并排安装的版本、全局默认版本和站点偏好：参见 [Node.js](./node)。

| 工具 | `id` | 提供的命令 | 来源 |
|---|---|---|---|
| Composer | `composer` | `composer` | getcomposer.org（phar） |
| Bun | `bun` | `bun`、`bunx` | github.com/oven-sh/bun |
| pnpm | `pnpm` | `pnpm`、`pnpx` | github.com/pnpm/pnpm |
| Laravel 安装器 | `laravel` | `laravel` | Composer（`laravel/installer`） |
| WP-CLI | `wp-cli` | `wp` | Composer（`wp-cli/wp-cli-bundle`） |
| cloudflared | `cloudflared` | `cloudflared` | github.com/cloudflare/cloudflared |
| ngrok | `ngrok` | `ngrok` | ngrok.com（官方下载归档） |
| zrok | `zrok` | `zrok2` | github.com/openziti/zrok |
| rustup | `rustup` | `rustup`、`cargo`、`rustc` | static.rust-lang.org（官方 `rustup-init`，安装到 `~/.cargo`） |
| Go | `go` | `go`、`gofmt` | go.dev（官方发布 tarball） |
| Laravel CLI | `laravel-cli` | 无（不在 `PATH` 中） | github.com/laravel/cli-releases |
| Adminer | `adminer` | 无：`adminer.test` 上的一个网页（参见 [Adminer](#adminer)） | github.com/vrana/adminer |

rustup 提供 [Laravel Rust](./laravel-rust) 站点构建所用的 `cargo`。[Laravel Go](./laravel-go) 站点需要 1.27 或更新版本的 Go。在 `laravel-go` 进程的 `PATH` 中，Yerd 的 Go 排在最前面，优先于你已有的任何其他 Go。

::: tip 为什么要内置这些工具？
一台装了 Yerd 的新机器，不应该只为了运行一个带 Vite 前端的 Laravel 应用，还要再装 Homebrew、`nvm` 或全局 Composer。Yerd 把这些工具放在自己的数据目录中，与系统中的其他内容隔离，并在卸载时干净地移除它们。
:::

## 在桌面应用中 {#in-the-desktop-app}

从侧边栏打开**开发工具**页面。工具上方是一行工具栏，工具本身按分区分组显示：

<ThemedImage light="/images/tooling-light.webp" dark="/images/tooling-dark.webp" alt="开发工具页面的“已安装”标签页：PHP 分区下有 Composer（有更新至 2.9.1 的版本）、Laravel 安装器和 WP-CLI，共享隧道分区下有 cloudflared、ngrok 和 zrok，通用工具分区下有 Adminer（位于 adminer.test），侧边栏的“开发工具”项上显示 1" />

- **已安装**、**可更新**、**可安装**和**全部**这几个标签页都会显示其中工具的数量，**可更新**的数量以琥珀色显示。页面始终从**已安装**打开。**筛选工具**可按名称筛选卡片。
- 工具分为五个分区，顺序为：**PHP**（Composer、Laravel 安装器、Laravel CLI、WP-CLI）、**JavaScript**（pnpm、Bun）、**编程语言**（Rust、Go）、**共享隧道**（cloudflared、ngrok、zrok）和**通用工具**（Adminer）。在当前标签页中没有内容的分区会被隐藏。
- 已安装工具的卡片显示工具的版本和它提供的命令。当 Yerd 知道有更新的版本时，卡片会加上琥珀色边框，新版本以琥珀色显示在当前版本旁边，卡片上的**更新**按钮会安装新版本。否则，**更新**会以不可用状态放在卡片的 **…** 菜单中，并在下方注明原因（例如“已是最新版本”）。**…** 菜单中还有**卸载**，会在确认后移除该工具；隧道运行期间无法卸载 `cloudflared`。`yerd install tool <id>` 则始终获取最新版本。
- **Rust** 即 rustup，位于 `~/.cargo` 中。它的卡片显示你默认 `rustc` 的版本。当更新检查发现比你默认 `rustc` 更新的 stable Rust 时，卡片会变为琥珀色，其**更新**按钮会运行 `rustup update stable --no-self-update`；否则，**更新**会像其他工具一样以不可用状态放在 **…** 菜单中。该菜单没有**卸载**：Yerd 从不更新 rustup 本身，也从不卸载它。
- **Adminer** 的卡片把它的域名显示为链接，点击会在浏览器中打开，并提供**更改**用于更换域名（参见 [Adminer](#adminer)）。
- **安装工具**会切换到**可安装**标签页，每个尚未安装的工具都有一个**安装**按钮，用于获取最新版本。
- 你自己安装的工具会显示**外部安装**提示、它在 `PATH` 中被发现的位置（带有一个显示该位置的按钮），以及**安装 Yerd 提供的版本**，参见下文的[外部工具](#external-tools)。
- Laravel 安装器和 WP-CLI 由 Composer 构建，因此在安装 Yerd 自己的 Composer 之前，它们的卡片会显示“需要 Composer · 先安装 Composer”（点击会安装 Composer），**安装**保持不可用。
- 工具安装期间，它的卡片会显示进度和**查看日志**；如果安装失败，卡片会显示错误以及**查看日志**和**重试**。关闭日志不会停止安装。

  <ThemedImage light="/images/tooling-install-log-light.webp" dark="/images/tooling-install-log-dark.webp" alt="“正在更新 Composer”日志对话框，实时显示下载、校验和安装步骤，并提示“关闭窗口后仍会继续”" />

- Yerd 每 12 小时检查一次已安装工具是否有新版本。**检查更新**会立即检查，**全部更新**（有可用更新时显示）会依次更新这些工具。没有可更新的工具时，**可更新**标签页会说明这一点，显示上次检查的时间，并提供同一个按钮。
- 侧边栏的**开发工具**项会显示有多少已安装工具有可用更新，全部为最新版本时则不显示。

- 除 Laravel CLI 外，每个工具都与 PHP 一同放进你的 `PATH`，完全由 Yerd 管理，因此不会与系统安装冲突。Laravel CLI 没有 `PATH` 命令转发程序（shim）：终端中的 `laravel` 是 Laravel 安装器，而不是这个 CLI（参见 [Laravel CLI](#laravel-cli)）。

## 通过命令行 {#from-the-command-line}

```sh
yerd tools                      # list the tools and their install status
yerd install tool bun
yerd install tool composer
yerd install tool laravel       # build the Laravel installer (needs Composer)
yerd install tool wp-cli        # build WP-CLI (needs Composer)
yerd install tool go            # go + gofmt
yerd install tool laravel-cli   # the official Laravel CLI, for New site
yerd install tool adminer       # the Adminer database manager, on adminer.test
yerd uninstall tool bun         # remove a tool and its PATH commands
```

`yerd install tool <id>` 是幂等的：再次运行即可更新到当前的最新版本。确切的命令用法参见[开发工具 CLI 参考](../reference/cli/tooling)。

::: tip 更新 WP-CLI
Yerd 的 `wp-cli` 是通过 Composer 安装的，而不是 phar，所以 WP-CLI 自带的 `wp cli update`（它的 phar 自我更新子命令）不适用，并且会报错。请改用 `yerd install tool wp-cli`（或开发工具页面上的**更新**），就像你不会对 Yerd 管理的 Composer 运行 `composer self-update` 一样。
:::

::: tip 更新 Rust
点击 rustup 这一行的**更新**，或运行 `yerd install tool rustup`，即可把 stable Rust 工具链更新到最新。如果你的默认工具链被固定到某个版本或是 nightly，请先用 `rustup default stable` 切换；当你的默认工具链跟随 stable 且有更新的 stable 版本时，**更新**才会出现。
:::

::: tip 更新 ngrok
请通过开发工具页面上的**更新**或 `yerd install tool ngrok` 更新 ngrok，而不是 `ngrok update`：ngrok 的自我更新会绕过 Yerd 改写它管理的二进制文件，导致开发工具页面一直显示旧版本。
:::

::: tip Go
Yerd 只安装一个 Go，即最新的稳定版本，并且不设置 `GOPATH`、`GOMODCACHE`、`GOTOOLCHAIN` 或 `GOPROXY`。模块和下载的工具链照常放在 `~/go` 中；如果项目的 `go.mod` 要求更新的 Go，`go` 会自行获取那个工具链。请通过开发工具页面上的**更新**或 `yerd install tool go` 更新 Yerd 的 Go，而不是替换它的文件。Yerd 的 `go` 和 `gofmt` 会忽略你在 shell 中设置的 `GOROOT`，因此另一个 Go 安装遗留的 `export GOROOT=...` 不会让它们指向错误的标准库。
:::

## Laravel CLI {#laravel-cli}

**Laravel CLI**（`laravel-cli`）是 Laravel 官方的命令行工具，[新建站点](./sites#create-a-new-site)会运行它来创建 [Laravel Rust](./laravel-rust) 和 [Laravel Go](./laravel-go) 应用。Yerd 会在首次使用时，或在你从这里安装它时下载它，并在安装前根据 GitHub 发布的 `digest` 和发布附带的 `sha256.sum` 进行校验。它不会被放进 `PATH`，所以 `laravel` 仍然是 [Laravel 安装器](#from-the-command-line)（或你自己通过 Composer 安装的 `laravel`）；它在开发工具页面的那一行不显示命令，而是显示“用于新建站点，当前未加入 PATH”。Laravel Go 需要 0.5.0 或更新版本：它这一行的**更新**、新建站点中的**更新 Laravel CLI**，或 `yerd install tool laravel-cli` 都会获取最新版本。卸载会把它从 Yerd 的数据目录中移除；下次创建时会再次下载。

## Adminer {#adminer}

[Adminer](https://www.adminer.org) 是一个基于 Web 的数据库管理工具。通过它在开发工具页面上的卡片中的**安装**，或运行 `yerd install tool adminer` 安装：Yerd 会从 GitHub 下载单文件版本，并根据发布的 `sha256` 摘要进行校验。随后 Yerd 自己在 **`adminer.test`** 上提供它，使用你的[默认 PHP 版本](./php-versions)（必须已安装），不需要管理任何站点、目录或 `PATH` 命令。

- **打开数据库**。在[服务](./services#in-the-desktop-app)中，数据库所在行的菜单里有**在 Adminer 中打开**，也可以运行 `yerd adminer open mysql app`（或 `postgres`、`mariadb`；省略数据库则打开服务器概览）。Yerd 会打开浏览器并自动登录，身份是该服务的无密码超级用户。链接只能使用一次，有效期 30 秒。
- **仅限本机访问**。`adminer.test` 只响应本地回环请求：通过[局域网访问](../reference/cli/lan)或[共享](./sharing) URL 访问的设备会收到 `403`。直接访问 `adminer.test` 会显示 Adminer 的常规登录表单，而 Adminer 照常拒绝空密码，因此对于无密码的 Yerd 服务，请使用**在 Adminer 中打开**。
- **你的站点和代理优先**。如果某个站点或代理使用了 `adminer.test`（或覆盖它的通配符域名），打开的将是那个站点或代理，Adminer 在开发工具页面的那一行会给出警告。可以通过那一行的**更改**或 `yerd adminer domain db.test` 更换 Adminer 的域名；`yerd adminer domain` 显示当前域名。再次设置为 `adminer.test` 即恢复默认。
- **更新**。Yerd 像检查其他工具一样检查 Adminer 的新版本；通过**更新**或 `yerd install tool adminer` 更新。卸载会移除 Adminer，并停止提供它的域名。

## 外部工具 {#external-tools}

大多数工具并不一定要交给 Yerd 管理。如果你的 `PATH` 中已经有 `composer`、`node`、`bun`、`pnpm`、`laravel` 安装器、`ngrok`、`zrok2` 或 `go`（来自 Homebrew、`nvm`/`fnm`、全局 `composer require` 等），Yerd 会**检测**到它，并视为已经可用：

- 在**开发工具**页面上，该工具会显示**外部安装**标签，以及终端运行它的位置：它由你自己管理，而不是 Yerd。你仍然可以点击**安装 Yerd 提供的版本**，它在 `PATH` 中会排在你的版本之前；如果你想让 Yerd 构建 Laravel 安装器或 WP-CLI，就需要它。
- [Laravel 站点向导](./sites#create-a-new-laravel-site)和站点脚手架会把外部安装的 Composer、Node、Bun、pnpm 和 Laravel 视为满足前置条件，所以不会要求你再装一份。外部安装的 Composer 和 Laravel 安装器仍在**你选择的 Yerd PHP 版本**下运行，因此版本保持一致。

有几点需要了解：

- **WP-CLI 是例外：外部的 `wp` 不算数**。Yerd 运行 WP-CLI 时直接执行自己的构建，而不是调用 `PATH` 中的 `wp`，所以它总是需要自己的副本，也从不把你自己安装的版本报告为“外部安装”。你的 `wp` 照常可用；[WordPress 站点向导](./sites#create-a-new-wordpress-site)只会提议安装 Yerd 的 WP-CLI 作为前置条件。
- **托管的工具优先**。如果某个工具既由 Yerd 安装，又在你的 `PATH` 中，以 Yerd 管理的那个为准（它的 `{data}/bin` 命令转发程序在 `PATH` 中更靠前）。`composer` 也不例外，所以安装 Yerd 的副本会改变你其他项目所用的 `composer`。
- **构建*托管的* Laravel 安装器或 WP-CLI 需要 Yerd 自己的 Composer**。外部 Composer 足以用于*生成项目脚手架*，但无法构建 Yerd 托管的 `laravel`/`wp-cli` 工具，所以在你安装 Yerd 的 Composer 之前，它们的**安装**保持不可用。对于 Laravel 安装器，你完全可以跳过这一步，继续使用外部副本；按照上面的例外，WP-CLI 没有这样的退路。
- **外部的 Go 只有在 1.27 或更新版本时才算数**。Yerd 运行你的 `go version` 来读取版本。较旧的 Go 不会显示为“外部安装”：它的卡片显示“Go 1.26.1 已安装在 …，需要 1.27 或更新版本”，并提供**安装 Go**，也可以运行 `yerd install tool go`。Yerd 的 Go 在 `PATH` 中排在你的版本之前，所以终端中的 `go` 会变成新版本；你的版本保留原处，由你自己更新或移除。即使你的 `go env -w GOTOOLCHAIN` 会选择更新的工具链，这一规则同样适用：Yerd 只看 `go` 二进制文件本身。`yerd tools` 会将其显示为 `not installed (found 1.26.1, needs 1.27+)`。
- **zrok 以 `zrok2` 的名称检测**。zrok v2 的官方二进制文件名为 `zrok2`，Yerd 查找的正是这个名称。Homebrew 的 `zrok` formula 把它安装为 `zrok`，不会被检测为外部安装；请安装 Yerd 的副本以获得 `zrok2`。

::: tip 检测的工作方式
由于守护进程以最小化的环境运行，Yerd 会读取你的登录 shell 的 `PATH`，以找到终端能看到的工具（Homebrew、`fnm`、全局 Composer bin 目录等）。它只在自己的 `{data}/bin` **之外**查找，因此不会把 Yerd 的命令转发程序误认为外部安装。
:::

## 工作原理 {#how-it-works}

这一模式与 [PHP 版本](./php-versions)和[服务](./services)相同：

- **独立的二进制文件**。每个工具都是可重定位的构建：Bun、cloudflared、ngrok 和 zrok 是单个二进制文件，pnpm 是附带 `dist/` 的原生二进制文件，Go 是官方工具链目录树，Composer 是由 Yerd 管理的 PHP 运行的 phar。不编译任何东西，也不触碰系统路径。
- **经过校验的下载**。每个文件在安装前都会经过校验：Bun 对照发布者的 `SHASUMS256.txt`，pnpm、cloudflared 和 zrok 对照 GitHub 发布的 `digest`，ngrok 对照其官方下载归档中列出的 SHA256，Go 对照 go.dev 下载源中的 sha256，Composer 对照 `composer.phar.sha256sum`。缺少校验和时会拒绝安装。
- **安装在 Yerd 的数据目录下**。工具位于 `{data}/tools/<id>/`（例如 macOS 上的 `~/Library/Application Support/io.yerd.Yerd/tools`），与 PHP 安装目录同级，因此 PHP 更新不会影响它们。
- **通过 `PATH` 提供**。它们的命令以符号链接的形式放在 `{data}/bin` 中，也就是存放 `php`/`php<ver>` 命令转发程序的同一个目录。把该目录加入 `PATH` 一次（见下文），`composer`、`node`、`npm`、`bun` 等就能直接使用。
- **支持代理**。每个命令都经由 Yerd 运行，当你的 shell 没有指定自己的代理时，Yerd 会填入[出站代理](./corporate-networks)；`ngrok`、`zrok2` 和 `go` 也包括在内。`cloudflared` 是例外：Yerd 通过代理下载它，但它的命令直接链接到二进制文件，隧道运行时不带代理设置。
- **无需 root**。一切都以你的用户身份运行，无需提权。

## 把 Yerd 的 bin 目录加入 PATH {#put-yerd-s-bin-directory-on-your-path}

工具命令位于 Yerd 的 `{data}/bin` 目录中。通过 CLI 安装第一个工具时，会**自动把它加入你的 shell**，所以通常什么都不用做。如果你是通过桌面应用安装的，或者想自己管理这一项，请运行一次：

```sh
yerd path install     # adds {data}/bin to your shell startup file
```

之后打开一个新终端（或 `source` 你的 shell 文件）。然后：

```sh
which composer        # → …/io.yerd.Yerd/bin/composer
node --version
npm --version
bun --version
```

`yerd path install` 会在 shell 的启动文件中写入一小段带保护的代码块（`.zshrc`、`config.fish`；对于 Bash，则是 `.bashrc` 加上 Bash 实际读取的登录文件：`.bash_profile`，没有则 `.bash_login`，再没有则 `.profile`，只有在这些都不存在时才创建 `.bash_profile`）。`yerd path uninstall` 会移除它；`yerd path print` 只显示这段代码，不改动任何文件。

::: info 与 Herd、Homebrew 或 nvm 共存
Yerd 的 `bin` 目录会被**添加到** `PATH` 的最前面，因此它的 `node`/`composer` 优先于机器上的其他副本。如果你希望现有的工具优先，请在 shell 文件中把它们的目录放得更靠前。Yerd 安装的任何东西都不会遮蔽你没有让它管理的工具。
:::

## Composer 需要 PHP {#composer-needs-php}

Composer 是一个 phar，所以它在 Yerd 管理的 PHP 下运行：`composer` 会解析到你的[默认 PHP 版本](./php-versions)。请先至少安装一个 PHP 版本（`yerd install php 8.4`）；否则 `composer` 会报告没有可用的 PHP。Node、Bun 和 pnpm 是独立的，没有这样的依赖。

`composer` 命令转发程序始终使用**全局默认版本**，即使在固定了另一个版本的站点中也是如此。如果要在站点固定的版本下运行 Composer，请使用 `yerd exec composer …`：它会在该站点的 PHP 下运行同一个 phar。参见[感知站点的 CLI](./php-versions#site-aware-cli-yerd-exec-and-yerd-which)。命令转发程序本身保持不变。

::: tip ext-intl 等扩展
Yerd 的 PHP 构建自带 **bulk** 扩展集，包括 `intl`、`sodium`、`mysqli` 等，因此依赖这些扩展的 Composer 包无需额外步骤即可安装。内置扩展列表参见 [PHP 版本](./php-versions)。
:::

## 文件位置 {#where-things-live}

| 路径 | 内容 |
|---|---|
| `{data}/tools/composer/composer.phar` | Composer phar。 |
| `{data}/tools/bun/bun-<os>-<arch>/bun` | Bun 二进制文件。 |
| `{data}/tools/pnpm/pnpm-<os>-<arch>/pnpm` | pnpm 二进制文件（`pnpx` 在它旁边）。 |
| `{data}/tools/laravel/bin/laravel` | Laravel 安装器（通过 Composer 构建）。 |
| `{data}/tools/wp-cli/vendor/wp-cli/wp-cli/php/boot-fs.php` | WP-CLI（通过 Composer 构建）。 |
| `{data}/tools/cloudflared/cloudflared` | cloudflared 二进制文件。 |
| `{data}/tools/ngrok/ngrok` | ngrok 二进制文件。 |
| `{data}/tools/zrok/zrok2` | zrok 二进制文件。 |
| `{data}/tools/go/go/bin/{go,gofmt}` | Go 工具链。 |
| `{data}/tools/laravel-cli/laravel` | Laravel CLI（没有 `PATH` 命令转发程序）。 |
| `{data}/tools/adminer/adminer.php` | Adminer 发布文件。 |
| `{data}/web-tools/adminer/` | Yerd 用来提供 Adminer 的小型入口脚本和插件，每次启动时重新写入。 |
| `{data}/bin/{composer,bun,bunx,pnpm,pnpx,laravel,wp,cloudflared,ngrok,zrok2,go,gofmt}` | `PATH` 命令转发程序（Node 的命令转发程序见 [Node.js](./node#where-things-live) 页面）。`cloudflared` 直接链接到托管的二进制文件。 |
| `{data}/bin/{mysql,mysqldump,mariadb,mariadb-dump,psql,pg_dump,pg_dumpall,pg_restore,createdb,valkey-cli}` | 服务客户端命令，在对应引擎安装期间存在。参见[服务与数据库](./services#client-commands-on-your-path)。 |

`{data}` 是 Yerd 的每用户数据目录（`yerd status` 和 `yerd path print` 都会显示它在你的平台上的确切路径）。

## 另请参阅 {#see-also}

- [开发工具 CLI 参考](../reference/cli/tooling)：所有命令和参数。
- [Node.js](./node)：Node 版本、默认版本和站点偏好。
- [PHP 版本](./php-versions)：这些工具所遵循的版本模式。
- [服务与数据库](./services)：数据库和缓存也采用同样的按需安装方式。
