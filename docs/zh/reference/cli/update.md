# 自我更新 {#self-update}

不带子命令的 `yerd update` 会检查 Yerd 本身是否有新版本，并可选择安装。`yerd update php` 是另一个命令，用于更新已安装的 PHP 版本，请参阅 [PHP](./php)。

| 命令 | 说明 |
| --- | --- |
| `yerd update` | 在你配置的渠道上检查是否有更新的 Yerd 并报告结果。不安装任何内容。 |
| `yerd update --yes` | 检查，然后下载、验证并安装更新，再重启守护进程。 |
| `yerd update --edge` / `--stable` | 本次运行针对 edge 或 stable 渠道进行检查（加上 `--yes` 时则应用更新）。 |
| `yerd update --edge --yes` / `--stable --yes` | 同时将指定的渠道保存为你的默认渠道。 |
| `yerd update --yes --force` | 允许降级（例如从较新的预发布版回到稳定版）。 |

```sh
yerd update                    # check only, using your saved channel
yerd update --edge              # check against edge, without changing your saved channel
yerd update --yes               # check and install on your saved channel
yerd update --edge --yes        # switch to (and install from) the edge channel
```

## 渠道 {#channels}

Yerd 提供两个发布渠道，以 `update_channel` 的形式保存在 [`yerd.toml`](../configuration) 中（默认为 `"stable"`）：

- **`stable`**：不是预发布版的最高发布版本。
- **`edge`**：包括预发布版和候选发布版在内的最高发布版本。

`--edge`/`--stable` **仅在本次调用中**覆盖已保存的渠道。加上 `--yes` 后，该覆盖还会成为新的默认渠道；仅检查的运行（不加 `--yes`）永远不会改动你保存的偏好设置，但会提醒你当前显示的渠道与下次将使用的渠道不同。

stable 渠道永远不会安装**降级**版本：如果你正在运行的预发布版已经比最新的稳定版更新，`yerd update --yes`（不加 `--edge`）会报告你已领先于稳定版并保持不变。`--force`（需要配合 `--yes`）是针对这种情况的应急手段，不过自动降级尚未实现，目前它只会说明这一点。

## `--yes` 做了什么 {#what-yes-does}

1. 如果指定了 `--edge`/`--stable`，保存该渠道覆盖。
2. 请求守护进程检查渠道（`yerd_ipc::Request::CheckUpdate`）。如果没有可用更新，它会报告并以 `0` 退出，不进行任何下载。如果更新服务器的数据与其签名不匹配（例如某个 CDN 边缘节点尚未同步某个发布版），它会报告无法验证更新信息，并以 `1` 退出，不下载任何内容。请几分钟后重试。
3. 否则，请求守护进程下载并验证目标发布版的构件（`Request::StageUpdate`）：守护进程获取对应平台的资源文件（macOS 的 `.app.tar.gz`，Linux 的 `.deb`/`.pkg.tar.zst`/`.rpm`，或[无界面安装](../../guide/headless)的 `.headless.tar.gz`），对照发布版的 `SHA256SUMS` 清单检查其 SHA-256，并使用内嵌的公钥验证分离式 minisign 签名（`<artifact>.minisig` 资源文件，旧版的 `<artifact>.sig` 作为后备也会被接受）。
4. 在本地再次验证签名（以消除守护进程验证与安装之间的时间窗口），然后安装构件并重启守护进程，使其以新版本重新运行。

`--yes` 与 `--json` 不兼容：应用更新的过程输出的是交互式进度，而不是单个结构化响应。

::: warning Yerd 必须安装在哪里
在 macOS 上，只有当桌面应用安装在 `/Applications/Yerd.app` 并且你对该位置有写权限时，它才会自我更新。安装在其他位置（例如开发构建）会被拒绝并给出明确的错误，而不会悄无声息地失败。[无界面安装](#headless-installs)没有应用包，会在你安装二进制文件的位置原地更新它们。
:::

## 无界面安装 {#headless-installs}

[无界面安装](../../guide/headless)通过其二进制文件旁的 `yerd-install-receipt` 文件识别。守护进程会读取该文件，并为你的平台暂存无界面安装的 tar 包（`Yerd_<OS>_<Arch>_v<ver>.headless.tar.gz`），而不是桌面应用的软件包，同样会进行 SHA-256 和 minisign 检查。然后 CLI 会：

1. 获取安装目录的更新锁（同时运行的第二个更新会在不做任何更改的情况下停止），将 tar 包复制到安装目录内的暂存目录中，再次检查副本的签名，然后解压该副本。接着检查结果中是否包含必需的文件（`yerd`、`yerdd`、`yerd-helper`、macOS 上的 `yerd-forward`，以及一个注明 `headless` 的安装凭据）。较新发布版添加的额外文件也会被接受并安装，前提是每个文件都是直接位于 `yerd/` 内的普通文件，名称为 `yerd-` 后跟至少一个字符，只使用 ASCII 字母、数字、`.`、`_` 和 `-`，并且不包含 `.yerd-old-`（保留给备份使用）。其他任何内容（符号链接、目录、隐藏或嵌套的名称、其他字符）都会导致整个归档被拒绝。
2. 通过原子重命名替换每个文件，并保留备份，直到所有文件都就位；如果任何步骤失败，已替换的文件会被恢复，新增的文件会被删除。如果恢复本身失败，错误信息会说明这一点，并列出留在磁盘上的备份文件。
3. 重启守护进程：在 Linux 上通过 `yerd` systemd 用户服务（或停止再启动的后备方式），在 macOS 上原地重启，与 `yerd restart daemon` 相同，因为没有 root 权限无法重启系统 LaunchDaemon。如果守护进程未运行，新版本会在下次启动时生效。如果重启失败，命令会以 `1` 退出，并说明新文件已安装（不会回滚任何内容）；运行 `yerd restart daemon` 即可加载它们。

不需要 `sudo`：安装目录属于你。在 Linux 上，替换 `yerdd` 会使其失去端口能力。如果你使用 80/443 端口，请随后运行 `sudo ~/.yerd/bin/yerd elevate ports`，再运行 `~/.yerd/bin/yerd restart daemon`：该能力只在 `yerdd` 下次启动时生效。如果你通过 `YERD_INSTALL_DIR` 安装到了其他位置，请在两条命令中都使用该目录下的 `yerd`。当 `yerdd` 原本具有该能力，或 `getcap` 无法判断时，更新程序会输出带有你安装路径的这两条命令。

如果守护进程属于与你所运行的 `yerd` 不同的另一个无界面安装，CLI 也会在做任何更改之前拒绝执行：要么正在运行的守护进程在暂存更新时报告了不同的目录，要么已注册的守护进程服务（systemd 单元的 `ExecStart=`，或 macOS LaunchDaemon 的程序）运行的是另一个目录中的 `yerdd`。更新本安装的文件会让那个守护进程停留在旧版本上。

在 Linux 上，`~/.config/systemd/user` 中的单元是已注册的服务，因为它会覆盖系统配置提供的单元。没有该单元时，检查会通过 systemd 已加载的命令（`systemctl --user show yerd`）使用 `/etc/systemd/user/yerd.service`，因此替换 `ExecStart=` 的 drop-in 也会被计入。指向本安装 `yerdd` 的符号链接注册路径可以通过检查。当没有 systemd 用户管理器响应，或其命令不是指向 `yerdd` 的普通路径（例如 `env` 这样的包装器）时，不会检查系统单元，因为没有可比较的内容。

CLI 会拒绝应用属于另一种安装类型的更新：与无界面守护进程通信的桌面应用 `yerd` 会被告知运行无界面安装的 `yerd update --yes`，而与桌面应用守护进程通信的无界面 `yerd` 会被告知使用应用的更新程序。在 Linux 上，除非 `yerd` 本身位于软件包放置它的位置，即 `/usr/bin/yerd` 或 Debian 软件包的 `/usr/lib/<dir>/yerd` 后备位置，否则软件包路径（`dpkg`/`pacman`/`rpm`）也会拒绝运行。tar 包安装永远不会拉取桌面软件包。Yerd 无法读取或无法识别的安装凭据会被视为错误，而不会回退处理：请使用[安装脚本](../../guide/headless#install)重新安装。

## 平台支持 {#platform-support}

| 平台 | 安装机制 |
| --- | --- |
| macOS（Apple 芯片） | 解压 `.app.tar.gz`，将其替换到 `/Applications` 中，并通过 `launchctl kickstart -k` 重启守护进程。 |
| Linux（`.deb` 构建） | 通过 `dpkg -i` 重新安装，必要时使用 `pkexec` 提权；通过 `systemctl --user restart` 重启守护进程（没有 systemd 用户实例时使用停止再启动的后备方式）。 |
| Linux（Arch `.pkg.tar.zst` 构建） | 通过 `pacman -U` 重新安装，提权和重启方式与 `.deb` 构建相同。 |
| Linux（Fedora `.rpm` 构建） | 通过 `rpm -U --oldpackage` 重新安装，提权和重启方式与 `.deb` 构建相同。 |
| 无界面安装（Linux x86-64/arm64、macOS Apple 芯片） | 用 `.headless.tar.gz` 中的二进制文件原地替换，无需提权；按[上文](#headless-installs)所述重启守护进程。 |
| Intel macOS、其他平台 | 不发布自我更新构件；`yerd update` 会报告没有可用更新。 |

## 另请参阅 {#see-also}

- [PHP](./php)：与此无关的 `yerd update php [VERSION]` 命令。
- [配置参考](../configuration)：持久保存的 `update_channel` 键。
- [yerd-update](/developer/crates/yerd-update)：渠道解析以及构件选择和验证逻辑。
- [yerd-service-ctl](/developer/crates/yerd-service-ctl)：更新应用程序中重启守护进程的步骤。
- [守护进程控制](./daemon)：独立的 `yerd restart daemon` 命令。
