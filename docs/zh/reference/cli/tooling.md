# 开发工具 {#tooling}

Yerd 以自包含二进制文件的形式将以下开发工具安装到你的 `PATH` 中：**Composer**、**Node.js**（`node`/`npm`/`npx`）、**Bun**（`bun`/`bunx`）、**pnpm**（`pnpm`/`pnpx`）、**Laravel 安装器**（`laravel`）、**WP-CLI**（`wp`）、**cloudflared**（[共享站点](../../guide/sharing)所用的 Cloudflare Tunnel 连接器）、**ngrok**（`ngrok`）和 **zrok**（`zrok2`）隧道代理程序，以及 **Go**（`go`/`gofmt`）。此外还有官方 **Laravel CLI**，**新建站点**用它创建 Laravel Rust 和 Go 站点，它不会加入你的 `PATH`；以及 **Adminer** 数据库管理器，由 Yerd 在 `adminer.test` 上提供服务。每个工具都由一个简短的 `id` 标识：`composer`、`node`、`bun`、`pnpm`、`laravel`、`wp-cli`、`cloudflared`、`ngrok`、`zrok`、`go`、`laravel-cli` 或 `adminer`。[开发工具指南](../../guide/tooling)深入介绍了其工作模型；本页是命令参考。

::: info 托管版本
Node 的各个版本并存保留。其他工具安装其最新版本。从 CLI 安装第一个工具时，会自动将 Yerd 的 bin 目录加入你的 `PATH`；你也可以运行 [`yerd path install`](#path-setup)。
:::

## 列出工具 {#listing}

| 命令 | 说明 |
| --- | --- |
| `yerd tools` | 列出所有工具：安装状态、已安装的版本，以及它提供的命令。 |

```sh
yerd tools
```

```text
TOOL         STATUS                               COMMANDS            LOCATION
composer     2.10.1                               composer            -
node         external                             node,npm,npx        /opt/homebrew/bin/node
bun          not installed                        bun,bunx            -
pnpm         not installed                        pnpm,pnpx           -
cloudflared  2025.11.1                            cloudflared         -
ngrok        not installed                        ngrok               -
zrok         not installed                        zrok2               -
rustup       1.29.0 (cargo 1.96.0, rustc 1.96.0)  rustup,cargo,rustc  -
go           external 1.27.4                      go,gofmt            /usr/local/go/bin/go
laravel-cli  0.5.0                                -                   -
adminer      v6.3.2                               -                   -
```

`laravel-cli` 和 `adminer` 不提供命令，因此 `COMMANDS` 显示 `-`。

`LOCATION` 会为 `external` 工具填写，即已经从 Yerd 以外的来源（Homebrew、`nvm`/`fnm`、全局 Composer 等）出现在你 `PATH` 中的工具；找到但版本过旧的 `go` 也会填写。这意味着什么，以及为什么它们没有安装或更新操作，请参阅[开发工具指南](../../guide/tooling#external-tools)。

`PATH` 中的 `go` 只有在 Go 1.27 或更高版本时才算作 `external`，其状态会显示它报告的版本（`external 1.27.4`）。较旧的版本显示为 `not installed (found 1.26.1, needs 1.27+)`，并附带其位置；运行 `yerd install tool go` 可安装 Yerd 自己的副本，它在你的 `PATH` 中排在旧版本之前。再次运行同一命令可将 Yerd 的 Go 更新到最新版本。

加上 `--json` 可输出机器可读的结果。

## 安装与更新 {#installing-updating}

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd install tool <ID>` | 安装工具的最新版本，然后将其命令暴露到 `PATH` 中：`node` / `bun` / `pnpm` / `composer` / `cloudflared` / `ngrok` / `zrok` / `go` 使用**经过验证的发布版下载**，`laravel` / `wp-cli` 使用 **Composer 构建**（`create-project`）。此操作是**幂等的**：再次运行即可更新到当前最新版本。对于 `node`，新版本会安装在旧版本旁边，并保留现有的默认版本，因此请用 `yerd node use <version>` 选择它，以切换 `node`/`npm`/`npx` 命令转发程序（shim）。 | `yerd install tool node` |
| `yerd uninstall tool <ID>` | 删除工具的文件及其 `PATH` 命令。有隧道正在运行时，`cloudflared` 的卸载会被拒绝；卸载后会保留你的 Cloudflare 登录和隧道。 | `yerd uninstall tool bun` |

```sh
yerd install tool composer    # PHP dependency manager (needs a PHP version)
yerd install tool node        # latest Node LTS - node, npm, npx
yerd install tool bun         # bun + bunx
yerd install tool pnpm        # pnpm + pnpx
yerd install tool laravel     # the laravel new installer (needs Composer)
yerd install tool wp-cli      # the wp command for WordPress (needs Composer)
yerd install tool cloudflared # the Cloudflare Tunnel connector for sharing
yerd install tool ngrok       # the ngrok agent
yerd install tool zrok        # the zrok agent (zrok2)
yerd install tool go          # go + gofmt (run again to update)
yerd install tool adminer     # Adminer, served on adminer.test
yerd install tool node        # run again to add the newest LTS beside the old one
yerd node use 24              # then select it; the default isn't moved for you
yerd uninstall tool bun       # remove bun and prune its shims
```

`<ID>` 为 `composer`、`node`、`bun`、`pnpm`、`laravel`、`wp-cli`、`cloudflared`、`ngrok`、`zrok`、`rustup`、`go`、`laravel-cli` 或 `adminer` 之一。未知的 ID 会返回 `not_found` 错误。

`yerd install tool laravel-cli` 会将最新的官方 Laravel CLI 发布版（已对照其 GitHub `digest` 和 `sha256.sum` 验证）下载到 Yerd 的数据目录中，不会向你的 `PATH` 添加任何内容；`laravel` 仍然是 Laravel 安装器。Laravel Go 需要 0.5.0 或更高版本。

对于机器上已有的 rustup，`yerd install tool rustup` 会运行 `rustup update stable --no-self-update` 来更新稳定版 Rust 工具链，而 `yerd uninstall tool rustup` 会被拒绝（请使用 `rustup self uninstall`）。

::: warning Composer 需要 PHP
`composer` 在 Yerd 托管的 PHP 下运行，因此请先安装至少一个 [PHP 版本](./php)。Node、Bun 和 pnpm 是独立的。Laravel 安装器和 WP-CLI 是 Composer 包，因此还需要先安装 Yerd 自己的 Composer。
:::

::: tip WP-CLI 不支持 phar 自我更新
Yerd 的 `wp-cli` 是通过 Composer 安装的，因此 WP-CLI 自带的 `wp cli update` 子命令不适用，运行会报错；请改为再次运行 `yerd install tool wp-cli` 来更新。
:::

## Node 版本 {#node-versions}

```sh
yerd install tool node 24       # latest available 24.x release
yerd install tool node v22.9.0  # exact release
yerd install tool node lts/iron # newest release of the Iron LTS line
yerd node list                  # installed releases and global default
yerd node use 24                # select highest installed 24.x globally
yerd node use 22 --site blog    # save a preference for blog
yerd node unset --site blog     # clear blog's saved preference
yerd node uninstall 22.9.0      # remove one installed release
yerd exec npm install           # use the project's selected Node and npm
yerd which --json node          # show version, path, site, and source
```

| 命令 | 说明 |
| --- | --- |
| `yerd node list` | 列出已安装的版本，并用 `（默认）` 标记全局默认版本解析到的那个版本（`22` 这样的部分默认值会标记已安装的最高 22.x 版本）。 |
| `yerd node use <SELECTOR> [--site <NAME>]` | 将选择器与已安装的版本进行匹配，并将确切版本保存为全局默认版本或站点的偏好设置。 |
| `yerd node unset --site <NAME>` | 清除站点保存的偏好设置，使其跟随项目文件或全局默认版本。此操作是幂等的。 |
| `yerd node uninstall <VERSION>` | 删除一个确切的已安装版本，并输出剩余的版本。如果全局默认版本只能解析到该版本，则会被拒绝；会因此失效的站点偏好设置会被清除。 |

数字选择器接受主版本、主版本.次版本，或确切的主版本.次版本.补丁版本，可带可选的 `v` 前缀。部分选择器会选择匹配的最高版本。`node` 选择最新版本，`lts/*` 选择最新的 LTS 版本，`lts/<codename>`（例如 `lts/iron`，不区分大小写）选择该 LTS 线的最新版本。在 zsh 中请为 `'lts/*'` 加上引号。安装时根据 Node 上游的发布索引进行解析；`node use`、`exec` 和 `which` 只根据完整安装的版本进行解析，并将 `lts/<codename>` 与安装时记录的代号匹配。执行命令时不会下载任何运行时。

`yerd install tool node [<SELECTOR>]` 会像其他工具安装一样流式输出进度（加上 `--json` 时会阻塞并输出结果）。指定版本的安装会保留现有的全局默认版本。如果还没有默认版本，第一次安装的版本会成为默认版本。`yerd install tool node` 安装最新的 LTS 版本，并保留之前安装的版本；只有在没有默认版本时它才会成为默认版本，因此现有的默认版本会被保留。主版本低于 9 的版本无法安装，包括 `yerd install tool node 8`。在桌面应用中，可以在 [Node 页面](../../guide/node)浏览、安装、更新和卸载单个版本。

`yerd exec node`、`npm` 和 `npx` 会依次选择最近的项目 `.nvmrc` 或 `.node-version`、站点保存的偏好设置，然后是全局默认版本。请参阅 [Node 解析](./exec#node-resolution)。Yerd `PATH` 中直接运行的 `node`、`npm` 和 `npx` 命令仍然使用全局默认版本。`yerd tools` 显示该默认版本的版本号；桌面应用的 Node 页面会为它加上星标。

`yerd uninstall tool node` 会删除所有托管的 Node 版本及其命令，并清除全局默认版本和所有已保存的站点偏好设置。`{data}/tools/node` 中的现有安装无需迁移即可继续使用。新版本位于 `{data}/tools/node-versions/<version>`。

## Adminer {#adminer}

`yerd install tool adminer` 会下载最新的 Adminer 发布版（已对照其 GitHub `digest` 验证），之后 Yerd 会在 `adminer.test` 上使用你的默认 PHP 版本提供它，且只允许本机访问。请参阅[开发工具指南](../../guide/tooling#adminer)。

| 命令 | 说明 |
| --- | --- |
| `yerd adminer open <SERVICE> [<DATABASE>]` | 在浏览器中打开 Adminer，以无密码超级用户身份登录到一个正在运行的 SQL 服务（`mysql`、`mariadb` 或 `postgres`），进入 `<DATABASE>` 或服务器概览。输出一次性登录 URL，有效期 30 秒；如果无法打开浏览器，请自行打开该 URL。 |
| `yerd adminer domain` | 输出 Adminer 响应的域名，以及正在使用该域名的站点或代理（如果有；站点或代理始终优先）。 |
| `yerd adminer domain <DOMAIN>` | 将 Adminer 移到你的 TLD 下的另一个域名，例如 `db.test`。通配符以及已被站点或代理使用的域名会被拒绝。`adminer.test` 可恢复默认值。 |

```sh
yerd adminer open mysql app     # sign in to MySQL and open the app database
yerd adminer open postgres      # the PostgreSQL server overview
yerd adminer domain db.test     # serve Adminer on db.test instead
yerd adminer domain             # show the current domain
```

在以下情况下，`open` 会失败并给出清晰的消息：Adminer 未安装、站点或代理正在使用其域名、你的默认 PHP 版本未安装、Yerd 的 Web 代理未运行或 `.test` 名称无法解析，或者该服务不是正在运行的 SQL 引擎。加上 `--json` 时，`open` 会输出 `adminer_url` 响应而不打开浏览器，因为登录链接只能使用一次；`domain` 会输出 `{"domain": …, "conflict": …}`。

## PATH 设置 {#path-setup}

工具命令位于 Yerd 的 `{data}/bin` 目录中。使用 `yerd path` 管理 shell 中该目录的 `PATH` 条目：

| 命令 | 说明 |
| --- | --- |
| `yerd path install` | 将 `{data}/bin` 加入你的 shell 启动文件（幂等；支持 zsh、bash 和 fish）。 |
| `yerd path uninstall` | 从 shell 启动文件中删除 Yerd 的 `PATH` 块。 |
| `yerd path print` | 输出 shell 代码片段，不修改任何文件（用于 `eval` 或手动配置）。 |

```sh
yerd path install     # then open a new terminal
```

## 退出码 {#exit-codes}

这些命令遵循标准的 CLI [退出码](./#exit-codes)：成功时为 `0`，守护进程出错时为 `1`（例如未知的工具 ID、下载失败或校验和不匹配），无法连接守护进程时为 `69`。

## 另请参阅 {#see-also}

- [开发工具指南](../../guide/tooling)：完整的模型以及文件的存放位置。
- [PHP 参考](./php)：这些工具所遵循的版本模型。
- [服务参考](./services)：同样的按需安装方式。
