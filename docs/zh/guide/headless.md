---
description: 在 Linux 或 macOS 服务器上不安装桌面应用、只安装 CLI 和守护进程来使用 Yerd，并让守护进程在无人登录时也随开机运行。
---

# 无界面模式（服务器） {#headless-install-servers}

在你自己的机器上，[桌面应用](./getting-started)是运行 Yerd 的推荐方式。在**服务器**上（一台 Linux 虚拟机、机架里的一台主机，或一台只能通过 SSH 访问的 Mac mini），你不需要图形界面及其 WebKit/GTK 依赖，也不需要登录会话。**无界面安装**只提供真正干活的部分：

| 二进制文件 | 作用 |
|---|---|
| `yerdd` | [守护进程](./daemon)：代理、DNS、PHP-FPM 进程池、服务。 |
| `yerd` | [CLI](../reference/cli/)：在终端中完成应用能做的一切。 |
| `yerd-helper` | 经过审计的一次性助手，用于少数[特权步骤](./elevation)。 |
| `yerd-forward` | 仅限 macOS：`sudo yerd elevate ports` 背后的端口转发器。 |

它的运行方式与桌面安装相同：**无需 root**。守护进程以你的用户身份运行；`sudo` 只在一次性设置步骤中出现。

::: info 支持的平台
支持带有 **glibc 2.34 或更新版本**和 `systemd` 的 Linux **x86-64** 和 **arm64**（例如 Ubuntu 22.04、Debian 12、RHEL/Rocky 9、Fedora、Arch 或更新版本），以及 **Apple Silicon** 上的 macOS。不支持 Alpine 等 musl 发行版、较旧的 glibc（Debian 11、Ubuntu 20.04）、Intel Mac 和 Windows。安装脚本会在下载任何内容之前检查 glibc 版本。
:::

## 安装 {#install}

以**你的普通用户**（而非 root）身份运行安装脚本：

```sh
curl -fsSL https://yerd.app/install.sh | sh
```

它会：

1. 检测你的操作系统和架构。
2. 下载最新**稳定**版本中对应的无界面 tarball。
3. 根据该版本的 `SHA256SUMS` 校验下载内容。
4. 将二进制文件安装到 `~/.yerd/bin`。
5. 如果你是为了升级而重新运行脚本，且此安装的守护进程正在运行，则将其重启到新版本：在 Linux 上通过它的 `yerd` systemd 单元，在 macOS 上就地重启。在 Linux 上手动启动的守护进程会保持运行，请自行重启。
6. 运行 `yerd path install`，让 `yerd` 以及 `php`/`composer` 命令转发程序（shim）出现在你的 `PATH` 中。打开新的 shell，或 `source` 你的 shell 配置文件，即可生效。

它拒绝以 root 身份运行，在没有 glibc 2.34+ 的 Linux 上拒绝运行，在已安装桌面应用时也会拒绝运行（参阅[与桌面应用共存](#coexisting-with-the-desktop-app)）。

### 选项 {#options}

在管道的 `sh` 一侧设置以下环境变量：

| 变量 | 效果 |
|---|---|
| `YERD_VERSION=<tag>` | 安装指定版本（例如 `v2.2.0`，或 `v2.2.0-rc.1` 这样的候选版本；开头的 `v` 可省略），而不是最新的稳定版本。下载来自 `files.yerd.app`。 |
| `YERD_INSTALL_DIR=<dir>` | 安装到 `~/.yerd/bin` 以外的位置。请选择你拥有的目录，这样自我更新就永远不需要 root。路径中不能包含空格、`%`、`$`、引号或反斜杠（systemd 会在服务的命令行中改写它们），否则脚本会拒绝。 |
| `YERD_NO_MODIFY_PATH=1` | 不修改你的 shell 配置文件；请自行将安装目录添加到 `PATH`。 |

```sh
curl -fsSL https://yerd.app/install.sh | YERD_VERSION=v2.2.0 sh
```

::: tip 还没有稳定的无界面构建？
未设置 `YERD_VERSION` 时，脚本只查看最新的**稳定**版本，绝不会回退到候选版本。如果该版本没有适用于你的平台的无界面 tarball，脚本会停止并提示你设置 `YERD_VERSION`。
:::

### 手动安装 {#installing-by-hand}

[发布页面](https://github.com/forjedio/yerd/releases)上的每个版本都为每个平台提供一个 tarball：

| 平台 | Tarball |
|---|---|
| Linux（x86-64） | `Yerd_Linux_x86_64_v<ver>.headless.tar.gz` |
| Linux（arm64） | `Yerd_Linux_Arm64_v<ver>.headless.tar.gz` |
| macOS（Apple Silicon） | `Yerd_MacOS_AppleSilicon_v<ver>.headless.tar.gz` |

每个 tarball 都会解压为一个 `yerd/` 目录，其中包含二进制文件和一个小小的 `yerd-install-receipt` 文件。根据 `SHA256SUMS`（如果你有 [minisign](https://jedisct1.github.io/minisign/)，还可以用它的 `.minisig`）校验后，将**整个**目录的内容（包括 receipt）复制到你拥有的目录中：

```sh
tar -xzf Yerd_Linux_x86_64_v<ver>.headless.tar.gz
mkdir -p ~/.yerd/bin
cp yerd/* ~/.yerd/bin/
~/.yerd/bin/yerd path install
```

::: warning 保留 receipt 文件
Yerd 依靠 `yerd-install-receipt` 知道这是一个无界面安装。自我更新用它来获取无界面 tarball 而不是桌面应用的软件包，`yerd daemon install` 没有它也会拒绝运行。请将它与二进制文件放在一起。没有它，Yerd 会假定这是桌面安装，`yerd update` 会拒绝更新，而不是在你的无界面二进制文件上安装桌面软件包。用脚本重新安装即可恢复它。
:::

## 将守护进程作为服务运行 {#run-the-daemon-as-a-service}

CLI 不会自行启动守护进程。将它注册为服务一次后，它会立即启动，**并在每次开机时**启动，无论是否有人登录。

### Linux {#linux}

```sh
yerd daemon install
```

以你的用户身份（切勿使用 `sudo`）运行，它会：

- 写入 systemd 用户单元 `~/.config/systemd/user/yerd.service`，
- 运行 `systemctl --user enable --now yerd`，
- 为你的账号启用 **lingering**（`loginctl enable-linger`），让你的用户服务随开机启动，并在你注销后继续运行。

如果手动启动的 `yerdd` 已在运行，会先将其停止。

有些发行版只允许管理员启用 lingering。遇到这种情况，命令会给出提示；请运行它打印的那一行：

```sh
sudo loginctl enable-linger "$USER"
```

像管理任何用户服务一样管理它：

```sh
systemctl --user status yerd
journalctl --user -u yerd -f
```

### macOS {#macos}

```sh
sudo ~/.yerd/bin/yerd daemon install
```

登录会话 LaunchAgent（桌面应用所用的方式）要等有人在 Mac 上登录后才会运行。因此无界面安装改为注册一个 **LaunchDaemon**：由经过审计的 `yerd-helper` 写入、归 root 所有的 `/Library/LaunchDaemons/dev.yerd.daemon.plist`，其中 `UserName` 设置为**你**。launchd 在开机时启动它，但 `yerdd` 仍以你的用户身份运行，从不以 root 运行。`sudo` 只用于写入该 plist，与 `sudo yerd elevate ports` 的模式相同。

如果手动启动的 `yerdd` 仍在运行，该命令会拒绝执行。请先以你自己的身份（不加 `sudo`）运行 `yerd daemon stop`。

::: tip 为什么用绝对路径？
`sudo` 会将 `PATH` 重置为固定的 `secure_path`，其中不包含 `~/.yerd/bin`，因此 `sudo yerd …` 找不到该二进制文件。本页中的每条 `sudo` 命令都请使用完整路径。
:::

::: warning FileVault 会阻止无人值守开机
开启 FileVault（新 Mac 的默认设置）时，Apple Silicon Mac 重启后会等待磁盘解锁，守护进程在解锁前无法启动。在开启了“远程登录”的 macOS 26 或更新版本上，可以通过 SSH 登录来远程解锁。在较旧的 macOS 上，在有人到 Mac 前解锁之前，任何东西都不会运行，连 SSH 也不例外。无论哪种情况都需要有人解锁，因此对于真正无人值守的服务器，请关闭 FileVault。如果要保持开启，请用 `sudo fdesetup authrestart` 重启，它会为下次开机解锁一次磁盘。
:::

::: warning 不要把站点放在受保护的文件夹中
macOS 隐私控制（TCC）保护 `~/Documents`、`~/Desktop` 和 `~/Downloads`。后台守护进程无法显示“允许访问”提示，因此这些文件夹中的站点会因权限错误而失败。请把项目放在其他位置（例如 `~/Sites`），或在“系统设置 › 隐私与安全性”中授予 `yerdd` **完全磁盘访问权限**。
:::

### 启动与停止 {#start-and-stop}

```sh
yerd daemon stop                     # stop it (it stays down until started)
yerd daemon start                    # Linux
sudo ~/.yerd/bin/yerd daemon start   # macOS: starting a LaunchDaemon needs root
yerd restart daemon                  # restart in place, no sudo on either OS
```

`yerd daemon stop` 始终以你的身份运行，不需要 `sudo`。服务在下次开机时仍会启动。在 macOS 上，`sudo … daemon start` 只启动为本次安装和你的账号注册的任务；其他安装的任务不受影响。

## 设置 PHP 和站点 {#set-up-php-and-sites}

从这里开始，一切都是常规的 CLI 操作。最简单的首次运行：

```sh
yerd install php 8.5
yerd use 8.5
yerd park ~/Sites
yerd status
```

其余内容请参阅 [CLI 参考](../reference/cli/)。

## 通过 SSH 提权 {#elevation-over-ssh}

`sudo yerd elevate` 可以通过 SSH 使用，需使用绝对路径：

```sh
sudo ~/.yerd/bin/yerd elevate            # trust, resolver, ports
sudo ~/.yerd/bin/yerd elevate ports      # just 80/443
```

每个步骤的作用请参阅[提权与权限](./elevation)。有几点是服务器特有的：

- **Linux 上的端口。** `elevate ports` 会授予 `~/.yerd/bin/yerdd` `cap_net_bind_service` 能力。每当二进制文件被替换，文件能力都会被清除，因此**每次自我更新后**，守护进程都会回退到 `8080`/`8443`，直到你重新运行 `sudo ~/.yerd/bin/yerd elevate ports`，再运行 `yerd restart daemon`（该能力在 `yerdd` 下次启动时生效）。如果守护进程在更新前拥有该能力，更新程序会提醒你。
- **`nosuid` 主目录。** 如果 `/home` 以 `nosuid` 挂载，内核会忽略其中的文件能力，守护进程会停留在 `8080`/`8443`。要么接受高位端口，要么使用 `YERD_INSTALL_DIR` 安装到不带 `nosuid` 的文件系统上的目录。
- **macOS 上的 CA 信任需要本地会话。** 从 macOS 11 起，信任证书会弹出确认对话框，而 SSH 会话没有可显示它的屏幕，因此 `elevate trust` 无法在那里完成。这只影响*在服务器本机上*发出的 HTTPS 请求。可以在本地或屏幕共享会话中信任一次 CA，也可以跳过这一步。

### 从其他机器访问站点 {#reaching-sites-from-other-machines}

无界面服务器通常是从另一台机器上浏览的。使用[局域网共享](../reference/cli/lan)将 `.test` 站点开放给你的网络，并用 `yerd remote-setup` 让每台客户端设备信任 Yerd 的 CA 并解析 `.test`。无论服务器本身信任什么，客户端都能借此获得没有浏览器警告的 HTTPS。

## 更新 {#updating}

```sh
yerd update          # check
yerd update --yes    # download, verify, install, restart
```

无界面安装会**就地**更新。守护进程下载适用于你的平台的无界面 tarball，并检查其 SHA-256 和 minisign 签名。CLI 再次检查签名，在安装目录中逐个以原子方式替换二进制文件（保留备份，任何步骤失败都会回滚），然后重启守护进程。如果新版本在 tarball 中新增了文件，它会与其余文件一起安装。安装目录归你所有，因此不需要 `sudo`。通道（`--edge`/`--stable`）的用法如[自我更新](../reference/cli/update)中所述。

在 Linux 上，如果你使用 80/443 端口，之后请运行 `sudo ~/.yerd/bin/yerd elevate ports`，再运行 `yerd restart daemon`（[原因](#elevation-over-ssh)）。

## 与桌面应用共存 {#coexisting-with-the-desktop-app}

在一台机器上，**要么**使用无界面安装，**要么**使用桌面应用，不能两者都用。它们共享同一个守护进程、套接字和配置，因此 Yerd 宁可拒绝混用，也不去猜测：

- 当 `Yerd.app` 位于 `/Applications` 或 `~/Applications`（macOS），或 `/usr/bin/yerdd` 存在（Linux）时，`install.sh` 会拒绝运行。
- 当桌面应用或其守护进程注册存在时，`yerd daemon install` 会拒绝运行。
- 如果你运行的 CLI 与守护进程属于不同的安装，`yerd update` 会拒绝运行，并告诉你应使用哪个 `yerd`。

要切换，请先[卸载](#uninstall)其中一个，再安装另一个。

## 卸载 {#uninstall}

```sh
sudo ~/.yerd/bin/yerd uninstall
```

与桌面版卸载一样，它会停止守护进程，并删除你的配置、数据以及 `~/.yerd/bin` 中的二进制文件（包括 receipt）。在 Linux 上，它还会移除 `yerd` systemd 用户单元。使用 `sudo` 运行时，它还会撤销所有 `elevate` 更改，并在 macOS 上移除 `dev.yerd.daemon` LaunchDaemon。

在 Linux 上，你可以不加 `sudo` 运行 `yerd uninstall`。它会删除能删除的一切，并打印自行撤销 `elevate` 更改所需的命令。在 macOS 上，一旦 `yerd daemon install` 注册了 LaunchDaemon，卸载就**需要** `sudo`。没有它，该命令会在做任何更改之前拒绝执行，因为在删除守护进程文件的同时，launchd 会不断重启守护进程。

在 Linux 上，lingering 会保持启用，因为其他用户服务可能依赖它。如果没有其他东西需要它，请自行关闭：

```sh
sudo loginctl disable-linger "$USER"
```

完整列表请参阅[卸载参考](../reference/cli/uninstall)。
