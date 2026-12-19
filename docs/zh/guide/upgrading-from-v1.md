# 升级指南 {#upgrade-guide}

从最初基于 Go 的 Yerd（`LumoSolutions/yerd`，即“v1”）迁移过来？本页介绍有哪些变化，以及如何将本地站点迁移到 v2。

::: warning 这是替换，而不是就地升级。
Yerd v2（`forjedio/yerd`）是用 Rust 从零重写的版本。二进制文件不同，磁盘布局不同，配置格式不兼容，命令集也经过重新设计。没有自动迁移。你需要卸载 v1，然后全新设置 v2。
:::

## 有哪些变化 {#what-changed}

| 方面 | v1（Go） | v2（Rust） |
|---|---|---|
| 权限 | 大多数操作依赖 `sudo` | 无需 root；只需提权一次，之后以你的用户身份运行 |
| PHP | 从源码构建 | 按需下载预编译、已签名的静态构建 |
| 平台 | - | 目前支持 macOS + Linux（Windows 已列入[路线图](./services)） |
| 配置与布局 | v1 的格式 | 全新的、不兼容的 TOML 配置和布局 |
| 命令 | v1 的命令名 | 重新设计；不要假定命令名沿用 |

因此 v2 安装包小、安装快（PHP 无需编译器），不会在你每次操作站点时都要求输入密码，并且在各个操作系统上的行为一致。

::: info 天生无需 root
`sudo` 只出现在两个地方：安装系统软件包（任何 `.deb`/`.pkg.tar.zst` 都是如此），以及一次性的 `sudo yerd elevate`。此后，日常使用从不涉及 root。请参阅[提权与权限](./elevation)。
:::

## 哪些内容不会沿用 {#what-does-not-carry-over}

- **不读取 v1 配置。** v2 使用自己的 TOML 配置；请参阅[配置参考](../reference/configuration)。
- **不复用 PHP 版本。** 请重新安装所需的版本（速度很快，无需编译）。
- **不迁移站点。** 请使用下面的 v2 命令重新托管和关联它们。
- **命令名可能不同。** 请使用 [CLI 参考](../reference/cli/)或 `yerd --help`。
- **重新生成本地 CA。** 你需要在设置期间信任一次新的 CA。

## 逐步迁移 {#migration-step-by-step}

### 1. 停止并移除 v1 安装 {#_1-stop-and-remove-the-v1-install}

关闭 v1 正在运行的一切，以免它与 v2 争夺 80/443 端口、DNS 解析器或你的 `.test` 域名。停止它的守护进程或服务，然后卸载 Go 二进制文件及其文件。

如果 v1 更改过你的系统 DNS 解析器，或者在信任存储中安装过 CA，也请一并撤销（用 v1 自带的卸载功能最合适）。残留的解析器或受信任的 CA 是切换后出现“只有一半能用”症状的最常见原因。

::: tip 提示
移除 v1 后，请重启或刷新 DNS，让系统在 v2 安装自己的解析器之前忘掉 v1 的解析器。
:::

### 2. 安装 Yerd v2 {#_2-install-yerd-v2}

按照 **[快速上手](./getting-started)** 安装应用，并完成首次运行的引导流程：它会替你安装并启动守护进程。你也可以在那里安装 PHP 版本并托管项目目录，或者先不做，在下面针对迁移的步骤中显式完成。

### 3. 运行一次性特权设置 {#_3-run-the-one-time-privileged-setup}

这是正常使用中唯一需要 root 的命令。它会信任本地 CA，将 `*.test` 路由到 Yerd 的 DNS 响应程序，并允许守护进程绑定 80/443 端口：

```sh
sudo yerd elevate
```

你也可以分别授予各项权限：

```sh
sudo yerd elevate trust       # trust the local CA in the system store
sudo yerd elevate resolver    # route *.test queries to Yerd's DNS responder
sudo yerd elevate ports       # allow the daemon to bind ports 80/443
```

用 `sudo yerd unelevate`（可选 `trust`、`resolver` 或 `ports`）撤销其中任何一项。请参阅[提权与权限](./elevation)。

::: tip 不提权时的端口
跳过 `sudo yerd elevate ports`，守护进程就会回退到 `8080`/`8443`。`yerd doctor` 会报告当前生效的端口。
:::

### 4. 重新安装所需的 PHP 版本 {#_4-reinstall-the-php-versions-you-need}

这些命令会下载预编译的静态构建，因此很快：

```sh
yerd install php 8.5
yerd install php 8.3
```

设置全局默认版本（终端中的 `php` 命令转发程序（shim）和站点的回退版本都以它为准）：

```sh
yerd use 8.5
```

查看已安装的版本以及可用的更新：

```sh
yerd list php                 # installed versions + the global default
yerd list php --available     # versions installable from the distribution
yerd list php --check         # refresh "update available" status (polls now)
```

关于安装、更新和按站点固定版本，请参阅 [PHP 版本](./php-versions)。

### 5. 重新托管和关联站点 {#_5-re-park-and-re-link-your-sites}

要让某个目录的每个子目录都成为一个 `.test` 站点，请**托管**它：

```sh
yerd park ~/Sites
#   ~/Sites/blog  ->  http://blog.test
```

要以你选择的名称提供单个项目，请**关联**它：

```sh
yerd link my-app ~/code/my-app
#   ->  http://my-app.test
```

验证：

```sh
yerd sites                    # every parked or linked site
yerd list parked              # the registered parked directory roots
```

之后，`yerd unlink <name>` 会移除关联的站点，`yerd unpark <path>` 会取消托管目录。请参阅[站点](./sites)。

### 6. 为站点重新开启 HTTPS {#_6-turn-https-back-on-per-site}

HTTPS 默认不开启。为需要它的站点开启：

```sh
yerd secure my-app
#   ->  https://my-app.test  (trusted, via the local CA)
```

使用 `yerd unsecure <name>` 关闭它。由于第 3 步已经信任了 CA，启用安全连接的站点会显示绿色锁标，没有浏览器警告。请参阅 [HTTPS 与证书](./https)。

### 7. 按站点固定 PHP 版本（可选） {#_7-pin-per-site-php-versions-optional}

`yerd use` 的双参数形式针对单个站点：

```sh
yerd use my-app 8.3
```

### 8. 确认一切正常 {#_8-confirm-everything-is-healthy}

```sh
yerd status                   # daemon, proxy, DNS, ports, CA, PHP health
yerd doctor                   # diagnose common problems
yerd doctor fix               # attempt safe, unprivileged repairs
```

`yerd doctor` 在迁移后立即运行最有用：它会标出残留的 v1 解析器、端口冲突或不受信任的 CA，并告诉你该怎么做。添加 `--json` 可获得机器可读的输出。请参阅[诊断](./diagnostics)。

## 命令对照 {#command-map}

迁移过程中最常用的命令。其余命令请参阅 `yerd --help` 和 [CLI 参考](../reference/cli/)。

| 任务 | v2 命令 |
|---|---|
| 托管一个项目目录 | `yerd park <dir>` |
| 将一个项目关联为具名站点 | `yerd link <name> <dir>` |
| 移除关联的站点 | `yerd unlink <name>` |
| 取消托管目录 | `yerd unpark <dir>` |
| 列出站点 | `yerd sites` |
| 列出托管根目录 | `yerd list parked` |
| 安装 PHP 版本 | `yerd install php <version>` |
| 设置全局默认 PHP | `yerd use <version>` |
| 固定站点的 PHP 版本 | `yerd use <site> <version>` |
| 列出或更新 PHP | `yerd list php` · `yerd update php [<version>]` |
| 开启或关闭 HTTPS | `yerd secure <site>` · `yerd unsecure <site>` |
| 管理站点的域名 | `yerd domain list\|add\|remove\|primary\|reset <site>` |
| 一次性特权设置 | `sudo yerd elevate [trust\|resolver\|ports]` |
| 撤销设置 | `sudo yerd unelevate [...]` |
| 健康检查与修复 | `yerd status` · `yerd doctor` · `yerd doctor fix` |

v2 允许站点通过 `yerd domain` 响应多个域名、子域名和通配符（参阅[域名参考](../reference/cli/domains)）。与某些环境不同，子域名需要显式添加：在你添加更多域名之前，站点只响应其确切的根域名。

::: details 渊源
Yerd v2 是对我们自己的 v1 软件包（[`LumoSolutions/yerd`](https://github.com/LumoSolutions/yerd)）的从零重写。v1 仅供参考：命令接口和配置格式都不兼容。完整项目位于 [github.com/forjedio/yerd](https://github.com/forjedio/yerd)。
:::

## 后续步骤 {#where-to-go-next}

- 刚接触这些概念？请参阅[简介](./introduction)和[功能](./desktop-app)。
- 从零开始设置：[快速上手](./getting-started)。
- 完整的命令列表：[CLI 参考](../reference/cli/)。
- 新的配置格式和布局：[配置参考](../reference/configuration)。
