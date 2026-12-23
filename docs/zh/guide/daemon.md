# 守护进程 {#the-daemon}

`yerdd` 是一个非特权、按用户运行的后台进程，拥有 Yerd 运行时所做的一切：响应 `.test` 请求的反向代理、为 `*.test` 应答的内嵌 DNS 服务，以及受监管的 PHP-FPM 进程池。`yerd` CLI 和桌面应用都是通过本地套接字与它通信的轻量客户端，从不重新实现它的逻辑。

::: info 唯一的事实来源
守护进程拥有配置和实时路由表。当你运行 `yerd link` 或 `yerd secure` 时，CLI 发送请求，守护进程验证请求、将其保存到 `yerd.toml`，并替换内存中的路由器。因此 CLI 和图形界面不可能出现不一致。请参阅[站点](./sites)和 [IPC 协议](/developer/ipc-protocol)。
:::

内部架构（任务连接、关闭通道、锁顺序）请参阅 [yerdd 内部实现](/developer/binaries/yerdd)。

## 守护进程负责什么 {#what-the-daemon-owns}

`yerdd serve` 会启动并监管：

| 子系统 | 作用 |
|---|---|
| 反向代理 | 在 HTTP/HTTPS 端口上运行的 `hyper` + `tokio-rustls` 代理，把每个 `.test` 主机路由到对应的站点和 PHP 进程池。请参阅 [HTTPS 与证书](./https)。 |
| DNS 服务 | 仅监听回环地址、为 `*.test` 应答的解析器。请参阅 [DNS 与 .test 域名](./dns)。 |
| PHP-FPM 进程池 | 每个已安装的 PHP 版本对应一个受监管的进程池，按需启动。请参阅 [PHP 版本](./php-versions)。 |
| IPC 服务器 | 供 CLI 和桌面应用连接的 Unix 套接字监听器。请参阅[桌面应用](./desktop-app)。 |
| 更新检查器 | 每 12 小时检查一次较新的 PHP 补丁版本（只要安装了任何 Node 版本，也会按同一计时器检查较新的 Node 补丁版本），并大约每 4 小时检查一次较新的 Yerd 版本（桌面应用启动时，如果检查结果已过期，会立即检查）。只发通知，从不安装任何东西。 |
| 本地 CA | 加载（或在首次运行时生成）用于签发各站点证书的本地证书颁发机构。 |

这一切都以你的身份运行，从不以 root 运行。仅有的几项需要特权的操作（信任 CA、配置系统解析器、授予端口能力）由一个单独的、经过审计的辅助程序一次性完成。请参阅[提权与权限](./elevation)。

## 运行守护进程 {#running-the-daemon}

只有一个命令：`serve`，它在前台运行。

```sh
yerdd serve
```

两个参数：

| 参数 | 效果 |
|---|---|
| `-v`、`--verbose` | 提高日志详细程度。`-v` 为 debug，`-vv` 为 trace。可重复使用。 |
| `-c`、`--config <PATH>` | 使用自定义路径下的配置文件，而不是默认的 `yerd.toml`。 |

```sh
# Debug logging and a custom config
yerdd serve -v --config ~/my-yerd.toml
```

不带子命令运行 `yerdd` 等同于使用默认值运行 `yerdd serve`。

::: tip 通常无需手动运行 yerdd
在一般的安装中，让应用（或操作系统的服务管理器）保持它运行即可（见下文）。直接使用 `yerdd serve &` 适合从源代码运行和调试，此时它绑定 `8080`/`8443`。
:::

### CLI 不会自动启动它 {#the-cli-does-not-auto-start-it}

`yerd` CLI 是纯客户端。如果守护进程没有运行，命令会立即失败，而不是悄悄启动它：

```text
daemon not running - start `yerdd`
```

使用 CLI 之前，请先启动 `yerdd`（通过服务管理器或 `yerdd serve &`）。`yerd doctor` 也会标记已停止的守护进程。请参阅[诊断](./diagnostics)。

## 自动启动 {#autostart}

自动启动的配置方式取决于你的平台，以及你安装的是桌面应用还是[无界面安装](./headless)。以下各节介绍桌面应用的情况；无界面安装会通过 `yerd daemon install` 自行注册守护进程（见[无界面安装](#headless-installs)）。

::: tip 从应用启动守护进程有时间限制
桌面应用启动守护进程时（登录时，或通过托盘的启动按钮），会把底层服务调用的时间限制在 15 秒以内。卡住的 `launchctl` 或 `systemctl` 调用不会让应用无限期挂起；超时后，应用会报告超时，而不是一直转圈。
:::

### Linux：systemd 用户服务 {#linux-systemd-user-service}

Yerd 使用一个名为 `yerd` 的 systemd `--user` 单元。当你启动守护进程或启用“登录时运行 Yerd 守护进程”时，应用会把它写入 `~/.config/systemd/user/yerd.service`，无需手动安装。它的内容如下：

```ini
[Unit]
Description=Yerd local PHP development daemon

[Service]
Type=simple
ExecStart=/usr/bin/yerdd serve
Restart=on-failure

[Install]
WantedBy=default.target
```

以你的用户身份启用并启动它（不要使用 `sudo`）：

```sh
systemctl --user daemon-reload      # only for a freshly-dropped unit
systemctl --user enable --now yerd
```

`Restart=on-failure` 会在守护进程崩溃后让它重新运行，但在正常退出（例如有意停止）后不会。

::: tip 注销后保持运行
除非启用了 lingering，否则用户服务会在你的最后一个会话结束时停止：

```sh
loginctl enable-linger "$USER"
```
:::

::: info 以非特权方式绑定 80/443
通过 Linux 软件包安装时（`.deb` 的安装后脚本，或 Arch 软件包的 `.install` 脚本），这一步会为 `yerdd` 授予 `cap_net_bind_service` 能力，让非特权守护进程可以绑定 80/443，并在每次升级时重新授予（包管理器替换二进制文件时会清除文件能力）。没有该能力时，守护进程会回退到 `8080`/`8443`，`yerd doctor` 会提示你。请参阅[提权与权限](./elevation)。
:::

#### 来自系统配置的单元 {#a-unit-from-the-system-configuration}

如果 `/etc/systemd/user/yerd.service` 存在（由管理员或 NixOS 等声明式系统提供），Yerd 会使用该单元。应用不会写入自己的单元，因为 `~/.config/systemd/user` 中的单元会遮盖它。当你从应用启动守护进程或运行 `yerd daemon install` 时，Yerd 还会删除它之前在那里写入的单元，但会保留你修改过的单元。

你修改过的单元仍会遮盖系统单元，因此 systemd 不会运行 `/etc/systemd/user/yerd.service`。应用不会管理你的单元：其**登录时运行 Yerd 守护进程**设置保持只读，你需要用 `systemctl --user` 启用或禁用该单元。要使用系统单元，请删除或移走 `~/.config/systemd/user/yerd.service`，然后重新加载 systemd 并重启守护进程：

```sh
systemctl --user daemon-reload
systemctl --user restart yerd
```

当 systemd 运行系统单元时，守护进程是否在登录时启动由系统配置决定（在 NixOS 上通过 `wantedBy`），因此应用中的**登录时运行 Yerd 守护进程**设置为只读。`yerd daemon install` 则不同：它会运行 `systemctl --user enable --now yerd`。如果单元的 `[Install]` 部分把它关联到登录目标（例如 `WantedBy=default.target`，或带有此类目标的 `RequiredBy=`），守护进程就会在你的用户登录时启动。如果单元没有这样的行（NixOS 单元没有 `[Install]` 部分），该命令只会启动守护进程。

如果每个 Yerd 版本都安装在新的目录中，还要在单元中把 `YERD_CLI` 设为一个不会改变的路径，例如 `/run/current-system/sw/bin/yerd`。这样，受管理的 `php`、`node` 和 `composer` 命令会链接到该路径，删除旧版本后仍能正常使用。它必须是指向名为 `yerd` 的现有文件的绝对路径。否则，守护进程会记录一条警告，并把它们链接到 `yerdd` 旁边的 `yerd`。

### macOS {#macos}

应用**内置了守护进程**，并将其注册为后台 **`SMAppService`** 代理，因此它会以 **Yerd** 的名称出现在“系统设置 › 通用 › 登录项 › 允许在后台”中（归属于应用并显示其图标，而不是签名团队）。请在应用的**设置 › 登录时运行 Yerd 守护进程**中管理它；托盘菜单中的启动、停止、重启用于控制当前会话中正在运行的进程。

::: tip 首次授权
守护进程首次注册时，macOS 可能会要求你在登录项中启用 Yerd。应用会显示一个横幅，其中的按钮可以直接带你过去。LaunchAgent 以你的用户身份运行，符合 Yerd 无需 root 的模型。
:::

::: info 升级后的自我修复
原地升级或自动升级应用会替换整个应用包，但本身不会更新 launchd 的注册信息；如果不加处理，launchd 会继续运行升级前的 `yerdd`。因此，应用每次启动时都会把自己的版本与上次注册守护进程的版本进行比较：

- 如果应用版本更新了，它会强制重新进行指向新应用包的 `SMAppService` 注册（先注销，再重新注册），让 launchd 使用升级后的二进制文件。
- 如果注册信息已是最新，但 launchd 仍然丢失了该任务（`SMAppService` 仍报告其为 `.enabled`，但崩溃或手动 `bootout` 导致没有对应的活动任务），即使版本没有变化，应用也会强制重新注册，因为单纯的 kickstart 无法重建 launchd 已丢失的任务。
- 如果正在运行的应用版本*低于*注册守护进程的版本，它会拒绝重新配置或注销守护进程，因此过期或降级的应用版本永远不会让较新的守护进程倒退。

自我修复的尝试及其结果会追加到 `{cache}/yerd-gui-repair.log` 中，桌面应用的诊断面板会显示该文件的末尾内容，并在“复制诊断信息”中将其与守护进程自身的日志一起包含进去。请参阅[诊断](./diagnostics)。
:::

如果从源代码运行或在终端中运行而不使用应用，请直接启动守护进程：

```sh
yerdd serve &
```

### 无界面安装 {#headless-installs}

[无界面安装](./headless)没有应用来注册守护进程，因此由 CLI 完成：

```sh
yerd daemon install                      # Linux, as your user
sudo ~/.yerd/bin/yerd daemon install     # macOS
```

- **Linux** 会写入上面所示的同一个 `~/.config/systemd/user/yerd.service` 单元（指向无界面安装的 `yerdd`），运行 `systemctl --user enable --now yerd`，并启用 lingering，让它在无人登录时也能随开机启动。如果你的发行版只允许管理员启用 lingering，命令会打印需要运行的 `sudo loginctl enable-linger <user>`。
- **macOS** 无法使用 LaunchAgent，因为它只在有人登录 Mac 后才会运行。`yerd-helper` 会改为写入一个归 root 所有的 LaunchDaemon，即 `/Library/LaunchDaemons/dev.yerd.daemon.plist`，并把 `UserName` 设为你，这样 launchd 会在开机时启动它，而 `yerdd` 仍以你的用户身份运行。

之后用 `yerd daemon start` 和 `yerd daemon stop` 控制它（在 macOS 上，`start` 需要 `sudo`，因为该任务位于 launchd 的系统域中）。请参阅[守护进程控制](../reference/cli/daemon)。

## 生命周期：启动、停止、重启 {#lifecycle-start-stop-restart}

在 systemd（Linux）下：

```sh
systemctl --user start yerd        # start
systemctl --user stop yerd         # stop
systemctl --user restart yerd      # restart
systemctl --user status yerd       # is it running?
```

手动运行时，守护进程会在收到 `Ctrl-C`（`SIGINT`）或 `SIGTERM` 时正常关闭：它向每个子系统广播关闭信号，给每个子系统一小段收尾时间，停止 PHP-FPM 进程池，释放锁，然后退出。

```sh
# Foreground: press Ctrl-C
# Backgrounded with `yerdd serve &`:
kill "$(pgrep -x yerdd)"           # sends SIGTERM
```

### 通过 CLI 重启 {#restarting-via-the-cli}

不借助服务管理器重启守护进程：

```sh
yerd restart daemon
```

这会短暂中断所有站点（以及该命令自身的连接）。守护进程会正常关闭，然后原地重新执行自身（相同的 PID，相同的参数），因此无论是否受监管，它的效果都一样。

::: tip 重新加载配置与重启
日常更改很少需要完全重启。站点、PHP 版本和 HTTPS 的更改都通过 IPC 完成并立即生效，因为守护进程会重新扫描托管目录并实时替换路由器。当你更改只在启动时读取的设置时，例如 `dns_port`（它必须保持固定，这样已安装的解析器配置才能一直指向它），请使用 `yerd restart daemon`。请参阅[配置参考](../reference/configuration)。
:::

## 单实例保护 {#single-instance-protection}

每个用户只运行一个 `yerdd`。启动时，它会把运行时目录的权限收紧为 `0o700`，并对 `<runtime>/yerd.lock` 获取排他性的建议锁（在 Linux/macOS 上采用 `flock` 方式）。该锁在守护进程的整个生命周期内保持，并在退出时释放。

第二个实例会立即失败，而不是去抢占套接字：

```text
another yerdd is already running (lock held at …/yerd.lock)
```

这对应退出码 75（`EX_TEMPFAIL`）。其他启动失败使用 sysexits 风格的退出码：

| 退出码 | 含义 | 原因 |
|---|---|---|
| `0` | 成功 | 正常关闭 |
| `70` | `EX_SOFTWARE` | 一般性失败（DNS/代理/PHP/IPC） |
| `71` | `EX_OSERR` | 平台或 TLS 错误 |
| `74` | `EX_IOERR` | 文件系统 I/O 错误 |
| `75` | `EX_TEMPFAIL` | 另一个 `yerdd` 已在运行 |
| `78` | `EX_CONFIG` | 配置或核心验证错误 |

::: tip 提示“已在运行”，却没有任何服务？
有一个旧进程仍然持有锁。请检查 `pgrep -x yerdd`，停止它，然后重新启动。运行时目录中还存放着 IPC 套接字（`yerd.sock`），它仅限你的用户访问，以此作为访问边界。
:::

## 日志 {#logging}

`yerdd` 使用 `tracing`，同时写入两个输出目标：一个是输出到 stderr 的紧凑日志流，另一个是按天滚动的持久日志文件 `{cache}/yerdd.<date>.log`（见[守护进程的文件存放位置](#where-the-daemon-keeps-its-files)）。文件输出是无条件的：每次运行都会写入，无论守护进程以何种方式启动，也无论是否有程序捕获 stderr。滚动最多保留 3 天的文件，更早的文件会被自动清理。日志详细程度对应 `-v` 参数，并同时作用于两个输出目标：

| 参数 | 级别 |
|---|---|
| （无） | `INFO` |
| `-v` | `DEBUG` |
| `-vv` | `TRACE` |

在默认级别下，DNS 服务器的逐条查询日志上限为 `WARN`。否则它会记录每一次入站查询（包括操作系统转发过来的非 `.test` 名称的例行 `NXDomain` 结果），导致日志泛滥。提高详细程度会解除这一上限，以便你观察 DNS 流量。

stderr 的去向取决于守护进程的启动方式：

- 在 systemd（Linux）下，stderr 会写入日志系统（journal）：

  ```sh
  journalctl --user -u yerd -f
  ```

- 手动运行时，stderr 会输出到你的终端。如需持久保存，请重定向：

  ```sh
  yerdd serve > ~/yerd.log 2>&1 &
  ```

::: tip 即使 stderr 丢失，文件日志也会保留
在 launchd 或 systemd 下，启动失败时 stderr 中可能没有任何有用信息。`yerdd.<date>.log` 无论如何都会写入，因此应该首先查看它：即使没有程序捕获进程的 stderr，崩溃或启动错误（错误的配置、无法构建的运行时）也会记录在那里。如果无法解析或创建缓存目录，守护进程会降级为只输出到 stderr，而不是启动失败。
:::

::: info 优先使用诊断而不是原始日志
要快速了解健康状况，与其阅读日志，不如使用 `yerd status`（守护进程、端口、DNS、CA 信任、带有 PID/内存的 PHP 进程池、负载）或 `yerd doctor`。两者都通过 IPC 查询正在运行的守护进程。请参阅[诊断](./diagnostics)。
:::

## 守护进程的文件存放位置 {#where-the-daemon-keeps-its-files}

`yerdd` 在启动时会确定一小组按用户划分的目录（Linux 上基于 XDG，macOS 上使用对应的目录）：

| 目录 | 存放内容 |
|---|---|
| config | `yerd.toml`（权威配置） |
| data | 本地 CA（`ca.cert.pem`、`ca.key.pem`）和已签发的叶证书 |
| state | 长期状态 |
| cache | 下载内容、其他可重新生成的文件，以及滚动的 `yerdd.<date>.log` |
| runtime | IPC 套接字（`yerd.sock`）和单实例锁（`yerd.lock`） |

运行时目录涉及安全：它被强制设为 `0o700`，IPC 套接字仅限你的用户访问，因为目录和套接字的权限是该套接字唯一的访问控制。CA 私钥仅限其所有者访问；CA 证书对所有人可读，但组用户和其他用户都永远不可写，因此信任辅助程序会接受它。

::: warning 切勿以 root 运行 yerdd
Yerd 在设计上无需 root。以 root 运行会在你的配置、数据和运行时目录中创建归 root 所有的文件，并破坏特权边界。当某个命令需要特权时，Yerd 只会为那一步提升一个经过审计的小型辅助程序的权限。请参阅[提权与权限](./elevation)。
:::

## 另请参阅 {#see-also}

- [快速上手](./getting-started)：安装和首次运行
- [诊断](./diagnostics)：`status` 和 `doctor`
- [配置参考](../reference/configuration)：`yerd.toml` 的每个键
- [CLI 参考](../reference/cli/)：完整的 `yerd` 命令集
- [yerdd 内部实现](/developer/binaries/yerdd)：启动连接、关闭通道、锁顺序
- [IPC 协议](/developer/ipc-protocol)：客户端如何与守护进程通信
- 源代码：[GitHub 上的 `bin/yerdd`](https://github.com/forjedio/yerd/tree/main/bin/yerdd)
