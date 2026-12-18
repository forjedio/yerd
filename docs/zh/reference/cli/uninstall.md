# 卸载 {#uninstall}

`uninstall` 有两种形式：卸载单个**组件**，或卸载 **yerd 本身**。

| 命令 | 说明 |
| --- | --- |
| `yerd uninstall php <VERSION>` | 卸载一个 PHP 版本（删除其文件；有站点在使用时会被阻止）。请参阅 [PHP](./php)。 |
| `yerd uninstall tool <ID>` | 卸载一个开发工具（`composer`、`node`、`bun`、`pnpm`、`laravel`、`wp-cli`、`cloudflared`、`ngrok`、`zrok`）。有隧道正在运行时，`cloudflared` 的卸载会被拒绝；卸载后会保留你的 Cloudflare 登录和隧道。请参阅[开发工具](./tooling)。 |
| `yerd uninstall` | **完全卸载**：从本机彻底删除 yerd。 |
| `yerd uninstall --yes`、`-y` | 完全卸载，不显示确认提示（用于脚本或桌面应用）。 |

组件形式（`php` / `tool`）通过守护进程执行，在各自的页面中有说明。本页其余部分介绍**不带参数的 `yerd uninstall`**，即完全的自我卸载。

## 完全卸载 {#full-uninstall}

不带子命令的 `yerd uninstall` 会删除 yerd 在本机上放置的所有内容。它在**本地**执行（不经过守护进程，而是在拆除过程中停止守护进程），并且在改动任何内容之前都会**请求确认**。

```sh
sudo yerd uninstall          # recommended: also reverts the elevate system changes
yerd uninstall               # without root: removes everything except the elevate changes
yerd uninstall --yes         # skip the prompt (non-interactive)
```

它按以下顺序删除：

1. **[`elevate`](./elevation) 所做的系统更改**：系统信任库中的 CA、所有 Yerd DNS 解析器条目（当前配置的 TLD 的条目，以及以前的 TLD 遗留的条目），以及（macOS）launchd 端口转发程序，还有旧版 Yerd 遗留的 `pf` 重定向。**仅限 root**，请参阅[使用 `sudo` 运行](#run-it-with-sudo)。
2. **守护进程**：停止并禁用按用户的服务（systemd `--user` / launchd），并回收正在运行的 `yerdd`（它会随之停止其 PHP-FPM 进程池和所有托管服务）。
3. **PATH 条目**：从 shell 启动文件中删除 yerd 块（即 [`yerd path`](./tooling) 管理的那个块）。
4. **配置、数据和缓存**：`yerd.toml` 配置、已安装的 PHP 版本、开发工具、下载内容、本地 CA，以及运行时套接字目录。
5. **二进制文件**：`yerd`、`yerdd`、`yerd-helper`，以及（macOS）`yerd-forward`。通过软件包安装的文件则留给你的包管理器处理（Debian/Ubuntu 上为 `sudo apt purge yerd`，Arch 上为 `sudo pacman -R yerd`，Fedora 上为 `sudo dnf remove yerd`）：yerd 绝不会 `rm` 由包管理器管理的文件。

无法自动删除的内容会在最后作为残留项列出，需要你手动处理。

## 无界面安装 {#headless-installs}

对于[无界面安装](../../guide/headless)，请使用绝对路径运行，因为 `sudo` 不会在其 `PATH` 中找到 `~/.yerd/bin`：

```sh
sudo ~/.yerd/bin/yerd uninstall
```

在上述步骤之外：

- **macOS**：在 `sudo` 下，helper 会先删除 `yerd daemon install` 注册的开机启动 LaunchDaemon（`system/dev.yerd.daemon`、`/Library/LaunchDaemons/dev.yerd.daemon.plist`）。如果删除失败，卸载会在此停止（退出码 `1`），不删除其他任何内容，这样 helper 仍然存在，可以重试。没有 root 权限时无法删除该任务，而 launchd 会重启被终止的守护进程，因此 `yerd uninstall` 会直接拒绝（退出码 `77`，不做任何更改），并提示你运行 `sudo <path>/yerd uninstall`。
- **Linux**：`yerd` systemd 用户单元会像桌面应用的单元一样被停止、禁用和删除，涉及 systemd 加载它的位置（禁用之前会先询问，因此即使在 `sudo` 下也能找到自定义的 `$XDG_CONFIG_HOME`）、`$XDG_CONFIG_HOME/systemd/user`（如果已设置）和 `~/.config/systemd/user`。无法删除的单元文件会在摘要中列出。lingering 会保持启用，因为其他用户服务可能依赖它；命令会提醒你，运行 `sudo loginctl disable-linger <user>` 可将其关闭。
- `yerd-install-receipt` 会随二进制文件一起删除，之后更新在那里添加的其他 `yerd-*` 文件也会一并删除；安装目录（`~/.yerd/bin`）变空后也会被删除。没有 `yerd-` 前缀的文件不受影响，因此共享的 `YERD_INSTALL_DIR` 会保留你自己的文件。

## 使用 `sudo` 运行 {#run-it-with-sudo}

`elevate` 所做的更改（信任库、解析器、端口）需要 root 权限才能还原，而且**卸载 yerd 之后就无法再还原**，因为 `yerd-helper` 二进制文件已经不在了。因此：

- **`sudo yerd uninstall`** 会还原这些系统更改，然后删除其他所有内容（即使在 `sudo` 下，也会针对你的真实用户解析）。
- **`yerd uninstall`**（不带 root）会输出明确的警告，列出之后撤销系统更改所需的确切手动命令，然后删除其他所有内容。

::: tip 先撤销提权，或者直接使用 sudo
如果你一开始没有使用 root，最简单的方法是运行 `sudo yerd uninstall`，这样信任库、解析器和端口的更改都会被自动清理。否则，请按照输出的手动步骤操作（其中包含你的 TLD 和 CA 指纹，以便识别遗留的 CA）。请参阅[提权与权限](../../guide/elevation)。
:::

## 确认与非交互式使用 {#confirmation-non-interactive-use}

在删除任何内容之前，都会要求你确认。在脚本中传入 `--yes`（`-y`）可跳过提示。没有 TTY 且未加 `--yes` 时，命令会拒绝执行，而不会悄悄地删除任何内容。

## 平台支持 {#platform-support}

**macOS** 和 **Linux** 都支持完全卸载。桌面应用本身（`.app` / `.deb` / `.pkg.tar.zst` / `.rpm`）按你所在平台的常规方式删除：macOS 上拖到废纸篓，Linux 上运行 `sudo apt purge yerd`（Debian/Ubuntu）/ `sudo pacman -R yerd`（Arch）/ `sudo dnf remove yerd`（Fedora）。

## 另请参阅 {#see-also}

- [提权](./elevation)：完全卸载在 `sudo` 下会还原的 `elevate` / `unelevate` 更改。
- [PHP](./php) 和[开发工具](./tooling)：组件形式的 `uninstall php` / `uninstall tool`。
- [快速上手 → 卸载](../../guide/getting-started#uninstall)。
