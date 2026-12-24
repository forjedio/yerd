---
description: 安装 Yerd 桌面应用，借助首次运行的引导流程，从一台全新的机器开始，让你的第一个站点在 https://my-app.test 上线。
---

# 快速上手 {#getting-started}

本指南使用 **Yerd 桌面应用**（推荐的、以图形界面为主的 Yerd 使用方式），带你从一台全新的机器开始，让你的第一个站点在 `https://my-app.test` 上线。

Yerd 完全**以你的用户身份**运行。`sudo` 只在两个一次性的地方出现：安装系统软件包（任何 `.deb`/`.pkg.tar.zst`/`.rpm` 都是如此），以及应用会引导你完成的一个可选的**一次性**特权设置步骤。日常使用从不涉及 root。

::: info 支持的平台
Yerd 为 **macOS**（Apple Silicon）和 **Linux**（适用于 x86-64 和 arm64 的 Debian/Ubuntu `.deb`、适用于 x86-64 的 Arch `.pkg.tar.zst`，以及适用于 x86-64 和 arm64 的 Fedora `.rpm`）提供同一个桌面应用。守护进程、`yerd` CLI 和特权助手都已内置其中，无需再安装其他东西。PHP 本身**不**内置：选定版本后，Yerd 会按需下载预编译的静态 PHP 构建，因此安装包始终小巧、安装迅速。
:::

::: warning 不支持 Intel Mac
Yerd 仅支持 Apple Silicon（arm64）Mac。没有面向 Intel（x86-64）的 macOS 构建。
:::

::: tip 要在服务器上安装？
在只能通过 SSH 访问的机器上，请跳过桌面应用，改用[无界面安装](./headless)：只包含 CLI、守护进程和助手，用一条 `curl | sh` 命令完成设置，守护进程随开机启动。
:::

## 安装 {#install}

在 macOS 上，用 [Homebrew](https://brew.sh) 安装：

```sh
brew install --cask forjedio/tap/yerd
```

Homebrew 会安装最新的稳定版本。之后，Yerd 会在应用内自行更新，与通过 `.dmg` 安装时相同。

已经通过 `.dmg` 安装了 Yerd？请改为运行 `brew install --cask --adopt forjedio/tap/yerd`，让 Homebrew 接管现有的应用，而不是因为 `/Applications/Yerd.app` 已存在而停止。

不使用 Homebrew，或在 Linux 上，请从[发布页面](https://github.com/forjedio/yerd/releases)获取最新的**稳定版本**：

| 平台 | 架构 | 下载 |
|---|---|---|
| macOS | Apple Silicon | `Yerd_MacOS_AppleSilicon_v<ver>.dmg` |
| Debian / Ubuntu | x86-64 | `Yerd_Linux_x86_64_v<ver>.deb` |
| Debian / Ubuntu | arm64 | `Yerd_Linux_Arm64_v<ver>.deb` |
| Arch | x86-64 | `Yerd_Linux_x86_64_v<ver>.pkg.tar.zst` |
| Fedora | x86-64 | `Yerd_Linux_x86_64_v<ver>.rpm` |
| Fedora | arm64 | `Yerd_Linux_Arm64_v<ver>.rpm` |

然后安装。在 macOS 上，打开 `.dmg` 并将 Yerd 拖到“应用程序”文件夹。在 Linux 上，用你的包管理器安装软件包（在 arm64 机器上，用 `Arm64` 替换 `x86_64`）：

::: code-group

```sh [Debian / Ubuntu]
sudo apt install ./Yerd_Linux_x86_64_v<ver>.deb
```

```sh [Arch]
sudo pacman -U ./Yerd_Linux_x86_64_v<ver>.pkg.tar.zst
```

```sh [Fedora]
sudo dnf install ./Yerd_Linux_x86_64_v<ver>.rpm
```

:::

::: tip Arch Linux
请先删除旧版 v1（Go）项目遗留的 `/usr/bin/yerd`（pacman 不会覆盖不属于它的文件），并在安装前运行 `pacman -Syu`，让内置图形界面使用的 WebKit/GTK 库与系统保持一致。

如果你是从 Yerd v2.0.3 或更早版本升级，应用内更新无法发现这个版本，因此请从[发布页面](https://github.com/forjedio/yerd/releases)获取软件包，用同样的 `sudo pacman -U ./Yerd_Linux_x86_64_v<ver>.pkg.tar.zst` 命令手动重新安装一次。这是一次普通的软件包升级，你的设置和站点都会保留，并且从这个版本起应用内更新将恢复正常。
:::

<ThemedImage light="/images/dmg-install.png" dark="/images/dmg-install.png" alt="macOS .dmg 安装窗口：将 Yerd 拖入“应用程序”文件夹" />

macOS 的 `.dmg` 安装窗口：将 **Yerd** 拖到 **Applications** 上即可安装。

因此在 macOS 上，设置只需**一条命令**，或者使用 `.dmg` 拖放：安装 Yerd 并启动它。在 Linux 上，软件包会自动把 `yerd` 放到你的 `PATH` 中。下面的其余步骤都在应用内完成。

::: tip 更喜欢终端，或想从源码构建？
本指南中的所有操作都有对应的 `yerd` CLI 命令，请参阅 [CLI 参考](../reference/cli/)。应用内置了 CLI：打开 **设置 › 命令行工具**，在 macOS 上点击**安装**（Linux 软件包会自动将其放到 `PATH` 中）。如需改为从源码构建并运行，请参阅[从源码构建](/developer/building)。
:::

## 首次启动：引导流程 {#first-launch-the-onboarding-journey}

在全新的机器上首次打开 Yerd 时，它不会直接把你带到仪表盘，而是用一段简短的**引导流程**来欢迎你。它会带你完成几个一次性步骤，把一次全新安装变成可用的 `.test` 环境：启动守护进程、安装 PHP 版本、让 Yerd 找到你的项目，以及授予 HTTPS 和 80/443 端口所需的系统权限。

如果 Yerd 支持你的系统语言（英语、法语、西班牙语、荷兰语、德语或简体中文），引导流程会以该语言打开，并且第一个界面上有语言选择器。守护进程启动后会保存你的选择，`yerd` CLI 也会使用它。之后可以在 **设置 › 外观 › 语言** 中更改（参阅 [`yerd language`](../reference/cli/language)）。

除安装守护进程外，每一步都有**暂时跳过**，而且你随时可以**返回**：跳过的内容不会丢失，它只是留在应用中对应的常规页面上。完整走一遍，几分钟内就能从安装到提供站点。

### 第 1 步：安装守护进程 {#step-1-install-the-daemon}

<ThemedImage light="/images/welcome1-light.webp" dark="/images/welcome1-dark.webp" alt="引导流程第 1 步：安装并启动 Yerd 守护进程" />

引导流程首先介绍 **`yerdd`**，这个小巧的后台服务承担所有实际工作：它监管 PHP-FPM，通过 HTTP/HTTPS 提供你的 `.test` 站点，响应 DNS 请求，并运行数据库。应用只是它的客户端，**从不以 root 身份运行**。

点击**安装并启动守护进程**。按钮会一直转圈，直到守护进程真正连上，随后变成绿色的**运行中**徽标，**继续**按钮也随之可用。这是唯一必需的步骤，之后的步骤都可以跳过。

在这里安装守护进程还会设置合理的登录默认值：**守护进程和应用都会在登录时启动**，并且**应用启动后最小化**到托盘。之后可以在 **设置 › 启动** 中更改这三项中的任何一项。

::: tip macOS 后台运行许可
在 macOS 上，守护进程会注册为 **SMAppService** 后台登录项（它在“系统设置 › 登录项”中显示为“Yerd”）。如果 macOS 先要求你批准，这一步会显示**打开登录项**按钮，带你前往该处；批准后会自动连接。
:::

### 第 2 步：安装 PHP 版本 {#step-2-install-a-php-version}

<ThemedImage light="/images/welcome2-light.webp" dark="/images/welcome2-dark.webp" alt="引导流程第 2 步：安装 PHP 版本" />

选择要安装的 PHP 版本：默认已选中**最新**版本，并且**你安装的第一个版本会自动成为默认版本**。它会下载一个预编译的独立构建（这可能需要一两分钟，且没有进度条）。之后随时可以在 [PHP 页面](./php-versions)添加或更换版本。

还没准备好？点击**暂时跳过**，稍后再安装。

### 第 3 步：托管项目目录 {#step-3-park-a-projects-folder}

<ThemedImage light="/images/welcome3-light.webp" dark="/images/welcome3-dark.webp" alt="引导流程第 3 步：托管项目目录" />

让 Yerd 指向一个存放项目的目录，其中每个子目录都会自动在 `<name>.test` 上提供服务。点击**选择目录…**，选择你的 `~/Sites`（或项目所在的任何位置），就完成了。这是一次获得大量站点的最快方式；之后你也可以关联单个项目。托管与关联的区别请参阅[站点](./sites)。

可以跳过，准备好后随时托管目录即可。

### 第 4 步：证书信任与系统权限 {#step-4-trust-amp-system-access}

<ThemedImage light="/images/welcome4-light.webp" dark="/images/welcome4-dark.webp" alt="引导流程第 4 步：信任本地 CA、安装 .test 解析器并绑定特权端口" />

要在 `.test` 上使用 HTTPS 并在标准端口 80/443 上提供服务，Yerd 需要三项系统级权限：

- **信任本地 CA**，让浏览器无警告地接受你的 `.test` HTTPS 证书。
- **安装 `.test` 解析器**，让 `*.test` 名称解析到 Yerd。
- **绑定特权端口 80/443**（否则 Yerd 会回退到 `8080`/`8443`）。

使用**修复全部**一次性授予这些权限，系统会要求你输入密码。这一步是可选的；你可以稍后在[诊断页面](./diagnostics)完成，在此之前 Yerd 会在高位端口上工作。具体会运行什么以及为什么它是安全的，请参阅[提权与权限](./elevation)。

::: tip 之后撤销
在这里授予的任何权限都可以在“诊断”中撤销（或使用 `sudo yerd unelevate`）。详情请参阅[提权与权限](./elevation)。
:::

### 第 5 步：设置完成 {#step-5-you-re-all-set}

<ThemedImage light="/images/welcome5-light.webp" dark="/images/welcome5-dark.webp" alt="引导流程第 5 步：设置完成" />

就是这样。点击**开始使用**，Yerd 会将设置标记为已完成，并带你进入**概览**仪表盘。

<ThemedImage light="/images/overview-light.webp" dark="/images/overview-dark.webp" alt="Yerd 桌面应用，已进入概览仪表盘" />

在这台机器上，引导流程不会再次出现：下次打开应用会直接进入仪表盘；如果守护进程恰好处于停止状态，则进入**启动 Yerd** 界面。如果想再看一次，请运行 [`yerd uninstall`](../reference/cli/uninstall) 恢复到干净状态，然后重新打开应用。完整的逐页浏览请参阅[功能](./desktop-app)指南。

## 提供站点、启用安全连接并检查状态 {#serve-secure-and-check-on-your-first-site}

在引导流程中跳过的内容，都留在应用中对应的常规页面上：

- **PHP**：安装或切换版本、设置全局默认版本，或为某个站点固定版本。
- **站点**：托管一个目录、关联单个项目，并按站点开关 HTTPS。
- **诊断**：授予或撤销 CA、解析器和端口权限，并查看带一键修复的健康检查。

站点托管或关联并启用安全连接后，打开 `https://my-app.test` 即可。

## 卸载 {#uninstall}

要彻底移除 Yerd，请在终端中运行不带子命令的 `uninstall` 命令。它会请求确认，然后移除守护进程、PATH 条目、所有配置、数据和下载内容，以及二进制文件：

```sh
sudo yerd uninstall      # recommended - also reverts the one-time elevate changes
yerd uninstall           # without root - removes everything except the elevate changes
```

请使用 **`sudo`** 运行，这样它还能撤销 `elevate` 所做的系统更改（信任存储中的 CA、`*.test` 解析器以及 macOS 端口重定向）。撤销这些更改需要 root，而且二进制文件一旦删除，它们就**无法**再被撤销；因此在没有 `sudo` 时，yerd 会发出警告，并打印之后手动清理所需的确切命令。在脚本中添加 `--yes` 可跳过确认提示。`.deb` 安装按常规方式移除（`sudo apt purge yerd`）；macOS 应用则拖到废纸篓即可。如果你是用 Homebrew 安装的，请在 `sudo yerd uninstall` 之后改为运行 `brew uninstall --cask yerd`；添加 `--zap` 可同时移除应用的缓存和偏好设置、后台守护进程任务以及数据文件夹。`--zap` 无法撤销系统更改，因此请先运行 `sudo yerd uninstall`。完整详情请参阅[卸载参考](../reference/cli/uninstall)。

## 后续步骤 {#where-to-next}

- [功能](./desktop-app)：逐一浏览应用中的每个页面。
- [站点](./sites)：深入了解托管、关联和站点设置。
- [PHP 版本](./php-versions)：进程池、ini 默认值和更新。
- [HTTPS 与证书](./https)和 [DNS 与 .test 域名](./dns)。
- [提权与权限](./elevation)：一次性设置具体授予了哪些权限。
- [无界面安装](./headless)：在服务器上不使用应用运行 Yerd。
- [CLI 参考](../reference/cli/)和[配置参考](../reference/configuration)，了解全部功能。
