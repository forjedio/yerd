# 守护进程控制 {#daemon-control}

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd restart daemon` | 重启守护进程本身。 | `yerd restart daemon` |
| `yerd daemon install` | 注册守护进程以便开机启动，并立即启动它（仅限[无界面安装](../../guide/headless)）。 | `yerd daemon install` |
| `yerd daemon start` | 启动已注册的守护进程。 | `yerd daemon start` |
| `yerd daemon stop` | 停止正在运行的守护进程。 | `yerd daemon stop` |

## `restart daemon` {#restart-daemon}

```sh
yerd restart daemon
```

::: warning 警告
`yerd restart daemon` 会短暂中断所有站点，以及这个命令本身，因为它是正在重启的守护进程的客户端。
:::

`yerd update --yes`（参见[自我更新](./update)）在安装新的 Yerd 版本的最后一步也会重启守护进程。该重启与 `restart daemon` 使用相同的操作系统服务机制，而不是从头启动一个新的 `yerdd` 进程。

## `daemon install|start|stop` {#daemon-install-start-stop}

使用桌面应用时，由应用注册并控制守护进程（`yerdd` 的启动和监管方式参见[守护进程](../../guide/daemon)，内部细节参见 [yerdd 二进制文件页面](/developer/binaries/yerdd)）。[无界面安装](../../guide/headless)没有应用，因此由这三个本地命令完成同样的工作。它们不与守护进程通信，所以在守护进程停止时也能使用。

```sh
# Linux: as your user, never with sudo
yerd daemon install
yerd daemon stop
yerd daemon start

# macOS: install and start need root (the job is a system LaunchDaemon)
sudo ~/.yerd/bin/yerd daemon install
yerd daemon stop
sudo ~/.yerd/bin/yerd daemon start
```

| 动作 | Linux | macOS |
| --- | --- | --- |
| `install` | 写入 systemd 用户单元 `yerd.service`（位于 `$XDG_CONFIG_HOME/systemd/user` 或 `~/.config/systemd/user` 下），运行 `systemctl --user enable --now yerd`，并启用 lingering，使其在无人登录时也能开机启动。会先停止手动启动的 `yerdd`，如果注册单元失败，会重新启动它。在 `sudo` 下会拒绝执行。如果系统配置提供了 `/etc/systemd/user/yerd.service`，则不写入用户单元：删除 Yerd 之前写入的单元，然后启用并启动系统单元。你修改过的单元会被保留，并且由于它会遮盖系统单元，被启用和启动的是它（见[来自系统配置的单元](../../guide/daemon#a-unit-from-the-system-configuration)）。 | 使用 `sudo` 运行。让 `yerd-helper` 写入 `/Library/LaunchDaemons/dev.yerd.daemon.plist`（属主为 root，`UserName` 为你）并加载它，使其立即启动，并在开机时以你的用户身份启动。手动启动的 `yerdd` 正在运行时会拒绝执行。 |
| `start` | 启动 `yerd` 用户服务。 | 使用 `sudo` 运行：重新加载 LaunchDaemon，从而启动它。如果已注册的任务运行的是另一个 `yerdd` 或另一个账号，会拒绝执行，而不是接管它。在没有 `sudo` 且尚未 `install` 时，会拒绝执行并提示你运行 `sudo <path>/yerd daemon install`。 |
| `stop` | 停止守护进程。它会保持停止，直到被启动或下次开机。 | 相同。不使用 `sudo` 运行。 |

与 `sudo` 一起使用时请写绝对路径：它的 `secure_path` 不包含 `~/.yerd/bin`。

`yerd daemon install` 只能在无界面安装中运行（二进制文件旁有 `yerd-install-receipt` 的安装）。在以下情况下，它会拒绝执行，且不做任何更改：

- 你运行的 `yerd` 属于桌面应用，由桌面应用自行管理守护进程；
- 存在桌面应用（位于 `/Applications` 或 `~/Applications`）或它的守护进程注册（已加载的 launchd 代理或其 plist）；
- 在 macOS 上，LaunchDaemon 已为另一个账号注册；
- 在 Linux 上，你的单元目录中已存在 `yerd.service` 并运行另一个 `yerdd`，或者不是由 Yerd 写入的（如果系统配置提供了该单元，Yerd 写入的单元会被删除，而不是拒绝执行）；
- 在 Linux 上，安装路径包含空白字符、`%`、`$`、引号或反斜杠（systemd 的 `ExecStart=` 会改写它），此时请把 `YERD_INSTALL_DIR` 设为普通路径后重新安装；
- 在 Linux 上，无法连接 systemd 用户管理器，或单元目录不可写。这些检查在停止正在运行的守护进程之前进行，因此守护进程会继续运行。

没有 `daemon uninstall`：[`yerd uninstall`](./uninstall) 会连同其他所有内容一起移除注册。

| 退出码 | 含义 |
| --- | --- |
| `0` | 完成。 |
| `1` | 服务管理器失败。`yerd-helper` 失败时（macOS）以 helper 自身的退出码退出。 |
| `64` | 在 `sudo` 下运行了 `stop`（或 Linux 上的 `start`）。 |
| `75` | 守护进程未能及时退出（`stop`，或 Linux 上 `install` 停止手动启动的守护进程时）。 |
| `77` | 需要 root（macOS 上不带 `sudo` 运行 `install`/`start`），或不能是 root（Linux 上在 `sudo` 下运行 `install`）。 |
| `78` | 不是无界面安装；桌面应用的安装或注册造成阻碍；macOS 任务属于另一个安装或账号；尚未注册任务（macOS `start`）；或者 Linux 注册无法进行（路径中有不支持的字符、没有 systemd 用户管理器、单元目录不可写）。 |
