# 提权与权限 {#elevation-privileges}

Yerd 在设计上无需 root。守护进程（`yerdd`）、CLI（`yerd`）和桌面应用都以你的普通用户身份运行。只有一个步骤需要管理员权限：一次性设置，把 Yerd 接入你的账号无法单独修改的三个操作系统子系统。此后的一切（托管站点、切换 PHP、为站点启用 HTTPS、重启进程池）都以非特权方式运行。

## 为什么需要提权 {#why-elevation-is-needed}

在任何操作系统上，有三件事都无法以非特权用户完成：

1. **信任本地 CA**。 Yerd 用本地 CA 为每个站点签发证书。要让浏览器显示锁形图标，这个 CA 必须加入归 root 所有的系统信任存储。
2. **配置系统解析器**。 把 `*.test` 路由到 Yerd 的 DNS 服务，需要编辑 `/etc` 下的操作系统解析器配置（macOS 上是 `/etc/resolver/<tld>`，Linux 上是 Yerd 所属的 systemd-resolved/NetworkManager 配置片段）。
3. **绑定 80 和 443 端口**。 这些是特权端口；非特权进程在没有帮助的情况下无法绑定它们。

Herd 和 Valet 出于同样的原因，也需要同样的管理员步骤。

::: tip 你不一定要提权
跳过设置，Yerd 仍然可以工作：它会回退到[无需 root 的端口 `8080`/`8443`](#the-rootless-fallback)，通过 `http://...:8080` 提供服务（或者由你自己信任 CA）。提权带来的是“直接输入网址即可”的体验，而不是基本功能。
:::

## 一条命令 {#the-one-command}

运行一次即可获得完整体验。这是唯一需要 root 的 Yerd 命令（macOS 上的[无界面安装](./headless)还会用 `sudo` 运行一次 `yerd daemon install`）：

```sh
sudo yerd elevate
```

不带子命令时，`elevate` 会按顺序完成全部三个步骤（trust、resolver、ports）。每个步骤独立运行，因此某一步失败或被跳过不会中止其余步骤。

你也可以一次只运行一部分：

```sh
sudo yerd elevate trust       # add the local CA to the system trust store
sudo yerd elevate resolver    # route *.test to yerd's DNS responder
sudo yerd elevate ports       # allow the daemon to serve on 80/443
```

::: tip 无界面安装：请使用绝对路径
`sudo` 会把 `PATH` 重置为固定的 `secure_path`，其中不包含[无界面安装](./headless)的 `~/.yerd/bin`，因此 `sudo yerd ...` 会报告 `command not found`。本页的每条 `sudo` 命令都请改用完整路径：

```sh
sudo ~/.yerd/bin/yerd elevate
```
:::

配置解析器的提权会先检查守护进程的 DNS 健康状况。如果 Yerd 无法绑定配置的 DNS 端口，命令会在修改操作系统解析器文件之前停止，并指出需要释放（或修改）的端口；修正后重启 Yerd，再重试。

| 目标 | 配置内容 |
|---|---|
| `trust` | 把 Yerd 的本地 CA 加入操作系统的系统信任存储。 |
| `resolver` | 把 `*.<tld>`（例如 `*.test`）查询路由到 Yerd 的 DNS 服务。 |
| `ports` | 让守护进程在特权端口 80/443 上提供服务。 |

::: tip 或者使用图形界面
桌面应用的**诊断**页面与此完全对应：每一行（CA 信任、`.test` 解析器、特权端口）都有一个**修复**按钮，会在操作系统提示下运行同一个 `yerd elevate` 辅助程序；某一行配置完成后，会出现**撤销**按钮来还原它。
:::

<ThemedImage light="/images/doctor-permissions-light.webp" dark="/images/doctor-permissions-dark.webp" alt="诊断页面的系统权限：本地 CA 和 .test 解析器尚未授权，并显示修复和修复全部按钮" />

使用 `unelevate` 加相同的目标即可撤销任何一项：

```sh
sudo yerd unelevate           # revert everything elevate configured
sudo yerd unelevate trust     # remove the CA from the system trust store
sudo yerd unelevate resolver  # restore the prior resolver (macOS) / remove the route
```

::: tip unelevate 会还原你之前的解析器
在 macOS 上，如果 `elevate resolver` 替换了已有的 `/etc/resolver/<tld>`（Valet/Herd 的遗留文件），它会保存一份备份。`unelevate resolver` 会**还原该备份**，让 DNS 回到使用 Yerd 之前的状态，然后清除保存的备份；没有备份时，只会删除 Yerd 的文件。在 Linux 上，它会删除该 TLD 的 systemd-resolved 和 NetworkManager 配置片段，只要另一个 Yerd TLD 仍在使用共享的 NetworkManager 开关，就会保留该开关。`unelevate ports` 只在 macOS 上可以撤销（见[端口](#ports)）。
:::

::: tip 完全移除 yerd
`sudo yerd uninstall` 会在完整移除过程中运行同样的 `unelevate`（全部三个目标），然后删除守护进程、配置、数据和二进制文件。请**使用 `sudo`** 运行它，这样信任、解析器和端口的更改才会被撤销；一旦 `yerd-helper` 二进制文件被删除，这些更改就无法再撤销了。请参阅[卸载参考](../reference/cli/uninstall)。
:::

::: info 辅助程序只会移除自己的 CA
`unelevate trust`（以及完整卸载）会请求 `yerd-helper` **按指纹**从系统信任存储中移除 CA。删除之前，辅助程序会确认匹配的证书确实属于 Yerd（其主体 CN 为 `Yerd Local CA`），因此一个错误或误传的指纹永远不会让特权辅助程序删除无关的受信任根证书。如果无法确认所有权，它会拒绝操作并保留证书。
:::

::: warning 请先启动守护进程
`elevate` 会通过按用户划分的套接字，从正在运行的守护进程读取信息（CA 路径和指纹、TLD、DNS 地址、无需 root 的端口）。如果守护进程没有运行，你会看到提示 `请先启动 Yerd 守护进程，再重新运行。`，此时请以你的用户身份启动 `yerdd`，然后重新运行 `sudo yerd elevate`。
:::

## 各目标在不同操作系统上的操作 {#what-each-target-does-per-os}

各平台的实现机制不同，但目的完全一致。

### 信任 {#trust}

CA 证书会被加入系统存储，然后刷新存储：

- **macOS**：作为受信任的根证书加入 `/Library/Keychains/System.keychain`（`security add-trusted-cert ... -r trustRoot`）。
- **Linux**：复制到发行版的锚点目录，然后重建存储：
  - `/usr/local/share/ca-certificates`，然后运行 `update-ca-certificates`（Debian/Ubuntu）
  - `/etc/pki/ca-trust/source/anchors`，然后运行 `update-ca-trust extract`（RHEL/Fedora）
  - `/etc/ca-certificates/trust-source/anchors`，然后运行 `trust extract-compat`（Arch）

`elevate trust` 随后还会更新你的**浏览器**。在 Linux 上（以及 macOS 上的 Firefox），Chromium 系浏览器（Brave、Chrome、Chromium、Edge）和 Firefox 都维护**自己的**按用户证书存储（NSS），并忽略上述系统存储，因此仅完成系统存储这一步对它们来说不够。Yerd 会把 CA 加入 `~/.pki/nssdb`（Chromium 系浏览器共用）以及每个 Firefox 配置文件，包括 Snap 和 Flatpak 版本。这一步以你的用户身份非特权运行，因此浏览器存储仍归你的用户所有。

::: warning 浏览器需要 `certutil`
更新浏览器存储需要 `certutil`，而许多发行版**默认没有安装**它。如果 Yerd 报告缺少它（并且 `yerd doctor` 发出 `CaNotTrustedByBrowsers` 警告），请安装后重新运行 `sudo yerd elevate trust`：

- Debian/Ubuntu/Zorin：`sudo apt install libnss3-tools`
- Fedora：`sudo dnf install nss-tools`
- Arch：`sudo pacman -S nss`
- macOS（仅 Firefox 需要；Safari/Chrome/Brave 使用钥匙串）：`brew install nss`

新安装且从未启动过的浏览器还没有证书存储；请先启动一次，再重新运行 `sudo yerd elevate trust`。
:::

CA 和叶证书的生成方式，请参阅 [HTTPS 与证书](./https)。

### 解析器 {#resolver}

- **macOS**：写入指向 Yerd DNS 地址的 `/etc/resolver/<tld>`，在下次查询时生效（无需重启）。已有的文件会先备份，`unelevate resolver` 会还原该备份。
- **Linux**：优先使用 `systemd-resolved` 的 drop-in 配置。当 `/etc/resolv.conf` 明确表明其由 NetworkManager 生成时，Yerd 也可以改为启用 NetworkManager 的 dnsmasq 插件，并添加按 TLD 的转发规则；这需要 `dnsmasq` 和 `nmcli`。其他解析器配置会被跳过，Yerd 也从不直接编辑 `/etc/resolv.conf`。

解析模型请参阅 [DNS 与 .test 域名](./dns)。

### 端口 {#ports}

各平台在这里差异最大。

- **Linux**：通过 `setcap` 为 `yerdd` 二进制文件授予 `cap_net_bind_service=+ep`。非特权守护进程随后就能直接绑定 80/443。请（以你的用户身份）重启守护进程使其生效。

  ::: warning 升级会重置 setcap
  该能力保存在二进制文件上，因此替换该文件（软件包升级）会将其清除。Linux 软件包在每次升级时都会重新应用它（`.deb` 的安装后脚本和 Arch 软件包的 `.install` 脚本）；其他安装方式在升级后需要再次运行 `sudo yerd elevate ports`。这也包括[无界面安装](./headless)：`yerd update --yes` 会在没有 root 的情况下换上新的 `yerdd`，因此在你重新运行 `sudo ~/.yerd/bin/yerd elevate ports` 之前，守护进程会回退到 `8080`/`8443`（更新程序会打印这条命令）。如果 `/home` 以 `nosuid` 方式挂载，内核会完全忽略该能力；请参阅无界面安装页面。这一操作无法干净地撤销，因此 `sudo yerd unelevate ports` 只会打印需要手动运行的命令（`sudo setcap -r <path-to-yerdd>`）。
  :::

- **macOS**：不使用 `setcap`。辅助程序会在 `/Library/LaunchDaemons` 中安装两个归 root 所有的 LaunchDaemon，即 `dev.yerd.forward.http` 和 `dev.yerd.forward.https`，它们的套接字让 **launchd** 监听 `127.0.0.1:80` 和 `127.0.0.1:443`。收到第一个连接时，launchd 会**以你的用户身份**（绝不是 root）启动 `yerd-forward`（一个随附在 `Yerd.app/Contents/MacOS/` 中、位于 `yerd-helper` 旁边的小型转发器），并把监听套接字交给它。转发器把每个连接转发到守护进程已经绑定的无需 root 的端口（默认是 `8080`/`8443`）。守护进程保留其高位端口，特权端口由转发器负责。launchd 在开机时加载这些任务，因此该设置在重启后依然有效。它会立即生效（无需重启），并可通过 `sudo yerd unelevate ports` 完全撤销。守护进程还会每隔几秒轮询一次重定向状态，因此在你提权后不久，已启用 HTTPS 的站点的 `http://` → `https://` 重定向就会从 URL 中去掉 `:8443` 这样的端口（如果你运行 `unelevate`，则会恢复），这同样不需要重启。

  安装后，`elevate ports` 会检查 80 端口是否确实能到达 Yerd。如果不能，它会打印 `端口转发器已安装，80/443 的流量尚未到达 Yerd`：很可能是另一个 Web 服务器（Apache、nginx、Valet）占用了 80/443。请停止它，重新运行 `sudo yerd elevate ports`，并查看 `yerd doctor`。

  ::: warning 会让 macOS 转发器失效的情况
  - 请在你自己的账号下用 `sudo` 运行 `sudo yerd elevate ports`，而不是在 root 登录下运行：转发器以调用 `sudo` 的用户身份运行。
  - 转发器任务在“系统设置 › 通用 › 登录项 › 允许在后台”中显示为“Yerd”。如果你关闭它，这些任务可能无法加载。（由 Yerd 2.1.1 或更早版本安装的转发器可能会显示为开发者名称，直到你重新运行 `sudo yerd elevate ports`；如果你使用局域网访问，还需运行 `sudo yerd elevate lan`。）
  - 如果你移动或删除了 `Yerd.app`，这些任务会指向一个不存在的转发器：发往 80/443 的请求会挂起而不是失败，`yerd doctor` 会报告重定向已安装但无法到达 Yerd。请从应用的新位置重新运行 `sudo yerd elevate ports`。
  :::

  ::: info 从基于 pf 的 Yerd 升级
  旧版 Yerd 使用 `pf` 重定向（锚点 `dev.yerd` 和 `dev.yerd.lan`，以及开机任务 `dev.yerd.pf.plist` / `dev.yerd.lan.pf.plist`）。当 OrbStack、Docker 或互联网共享重新加载 pf 时，它可能失效，而且启用 pf 会破坏 iCloud 专用代理。Yerd 已不再使用 pf。升级后，请重新运行一次 `sudo yerd elevate ports`（如果你使用过[局域网访问](../reference/cli/lan)，还需运行 `sudo yerd elevate lan`）。在此之前，`yerd doctor`（以及应用的诊断）会显示 `LegacyPortRedirect` 警告。

  macOS 上每次运行 `elevate` / `unelevate`（ports 或 lan）以及 `sudo yerd uninstall`，都会一次性移除所有旧的 pf 状态（`elevate` 只在新的转发器运行之后才会这样做，因此失败的 `elevate` 会保留这些状态，直到之后某次运行成功）：旧的开机任务、Yerd 在 `/etc/pf.conf` 中添加的行、已加载的锚点（这样无需重启即可恢复专用代理），以及锚点文件。Yerd 从不使用 `pfctl -d` 关闭 pf；它只释放通过 `pfctl` 获取的启用引用，而且仅当剩余的 pf 状态只有 Apple 的默认配置时才会这样做（这样就没有其他东西依赖 pf，例如 VPN 断网保护或互联网共享）。否则它会打印 `pf may stay enabled until the next reboot`。之后 `sudo pfctl -s info` 可能仍显示 pf 已启用，因为 macOS 会为自身用途启用它（由 `pfd` 持有的引用）；这是正常现象，不会影响 Yerd。

  由于这次清理会同时移除两个旧的重定向，只运行两条命令中的一条时，会打印提醒你运行另一条：`elevate ports` 会提醒你运行 `sudo yerd elevate lan`，`elevate lan` 会提醒你运行 `sudo yerd elevate ports`。桌面应用的**修复**按钮不会显示这类消息，因此如果你使用过局域网访问，在应用中修复端口后，请在终端中运行 `sudo yerd elevate lan`。
  :::

  手动移除转发器（例如在降级到基于 pf 的 Yerd 之前）：

  ```sh
  sudo launchctl bootout system/dev.yerd.forward.http
  sudo launchctl bootout system/dev.yerd.forward.https
  sudo launchctl bootout system/dev.yerd.lan.forward.http
  sudo launchctl bootout system/dev.yerd.lan.forward.https
  sudo rm -f /Library/LaunchDaemons/dev.yerd.forward.http.plist /Library/LaunchDaemons/dev.yerd.forward.https.plist \
    /Library/LaunchDaemons/dev.yerd.lan.forward.http.plist /Library/LaunchDaemons/dev.yerd.lan.forward.https.plist
  sudo launchctl bootout system/dev.yerd.ports.http
  sudo launchctl bootout system/dev.yerd.ports.https
  sudo launchctl bootout system/dev.yerd.lan.ports.http
  sudo launchctl bootout system/dev.yerd.lan.ports.https
  sudo rm -f /Library/LaunchDaemons/dev.yerd.ports.http.plist /Library/LaunchDaemons/dev.yerd.ports.https.plist \
    /Library/LaunchDaemons/dev.yerd.lan.ports.http.plist /Library/LaunchDaemons/dev.yerd.lan.ports.https.plist
  ```

## 声明式系统（NixOS） {#declarative-systems-nixos}

有些 Linux 系统根据配置生成 `/etc`，并把程序放在只读存储中，因此 `yerd-helper` 无处可写。在这样的系统上，请让系统配置提供同样的三项内容：

| 目标 | 系统提供的内容 |
|---|---|
| `trust` | 系统根证书包中的 Yerd CA 证书（[数据目录](./daemon#where-the-daemon-keeps-its-files)中的 `ca.cert.pem`）。仅当所有[锚点目录](#trust)都不存在时才计入。 |
| `resolver` | 一个 [`systemd.dns-delegate`](https://www.freedesktop.org/software/systemd/man/latest/systemd.dns-delegate.html) 文件 `/etc/systemd/dns-delegate.d/yerd-<tld>.dns-delegate`，把 `~<tld>` 发送到 Yerd 的 DNS 地址。 |
| `ports` | 设为 `80` 或更低的 sysctl `net.ipv4.ip_unprivileged_port_start`。 |

Yerd 会逐项检测。随后，`yerd status` 和 `yerd doctor` 会将该项报告为已设置，`sudo yerd elevate` 会为该项打印 `已由系统配置提供`，而不是运行 helper。`elevate trust` 仍会更新你的浏览器。

在 NixOS 上，相应设置如下：

```nix
{
  security.pki.certificateFiles = [ ./yerd-ca.cert.pem ];
  services.resolved = {
    enable = true;
    dnsDelegates.yerd-test.Delegate = {
      DNS = "127.0.0.1:1053";
      Domains = [ "~test" ];
    };
  };
  boot.kernel.sysctl."net.ipv4.ip_unprivileged_port_start" = 80;
}
```

`unelevate` 无法撤销来自系统配置的设置，请在系统配置中移除它们。对应的 systemd 单元请参阅[守护进程](./daemon#a-unit-from-the-system-configuration)。

## 无需 root 的回退方案 {#the-rootless-fallback}

如果你从未运行 `elevate ports`（或者它无法生效），守护进程会回退到高位端口。当绑定期望的端口对时遇到可恢复的错误（`PermissionDenied`、`AddrInUse` 或 `AddrNotAvailable`），它会丢弃所有部分建立的监听器，并改用回退端口重试：

| 服务 | 特权端口 | 无需 root 的回退端口 |
|---|---|---|
| HTTP | 80 | 8080 |
| HTTPS | 443 | 8443 |

因此，不提权时，你可以通过 `http://my-app.test:8080` 访问站点，**前提是**已安装解析器。

::: tip 完全无法安装解析器？
如果你没有管理员权限来路由 `.test`，这些名称在任何地方都无法解析。Yerd 仍会通过普通的 `localhost` 提供每个站点：打开 `http://localhost:8080/~my-app.test`，或者直接打开 `http://localhost:8080/` 并从列表中选择。完整说明（`/~` 切换、站点选择器、`X-Yerd-Site` API 请求头以及注意事项）请参阅[本地主机访问](./localhost-access)。
:::

运行 [`yerd doctor`](./diagnostics) 查看哪些端口处于活动状态以及应如何处理。

::: warning 如果连回退端口也无法绑定
这种情况很少见，但如果其他程序也已经占用了无需 root 的端口，就可能发生：守护进程启动时完全没有 Web 监听器。`yerd status` 会对两个端口都报告“未提供服务”，`yerd doctor` 会报告严重的 `WebPortsUnbound` 失败。此时在 macOS 上，`sudo yerd elevate ports` 会**拒绝**执行：端口转发器需要一个已绑定的活动端口作为目标，而现在没有。请释放一个端口，或在“设置 › 应用端口”中修改回退端口对，然后在提权前重启守护进程。请参阅[诊断](./diagnostics)。
:::

::: info macOS 端口状态
macOS 守护进程始终绑定其高位端口（80/443 的转发由 launchd 端口转发器完成），因此 Yerd 会探测可达性，而不是只看配置文件是否存在。探测还会**确认能够到达 Yerd 自己的代理**：它向 `127.0.0.1:80` 发送 HTTP 请求并检查代理的 `Server: yerd` 标记，因此已被拆除的重定向（或占用该端口的其他 Web 服务器）会被正确报告为*未*重定向。如果有非 Yerd 的程序占用了 80/443，`doctor` 会报告 [`ForeignWebListener`](./diagnostics) 警告；如果 Yerd 转发器已安装但 80 端口仍无法到达 Yerd，则会报告 `PortFallback`。
:::

## 安全模型 {#the-security-model}

提权的范围很小，边界也很严格。Yerd 拆分为三个权限不同的二进制文件（在 macOS 上还有一个小型端口转发器）：

```mermaid
flowchart LR
    CLI["yerd（CLI，你的用户）"] -->|IPC 套接字| D["yerdd（守护进程，你的用户）"]
    Elev["sudo yerd elevate"] -->|"每个目标启动一次"| H["yerd-helper（root，一次性）"]
```

- **`yerdd`** 拥有所有运行时状态、代理、DNS 和 PHP-FPM 进程池。从不以 root 运行。
- **`yerd`** 是轻量客户端。在 `sudo yerd elevate` 下，它以 root 运行只是为了协调流程，从不亲自执行特权操作。
- **`yerd-helper`** 是严格的一次性二进制文件。每次调用只执行一个经过验证的操作，并以 `sysexits.h` 风格的退出码退出。
- **`yerd-forward`**（仅 macOS）是 launchd 为[端口转发器](#ports)启动的小型 TCP 中继。它以你的用户身份运行，拒绝以 root 运行，只在 80/443 与守护进程的无需 root 的端口之间复制字节。

桌面应用同样只是守护进程的客户端，从不以 root 运行；它的“修复”操作会像你一样调用 `sudo yerd elevate ...`，对应的**撤销**按钮会调用 `sudo yerd unelevate ...`（先经过应用内确认和操作系统提示）。请参阅[功能](./desktop-app)。

### `yerd-helper` 为何安全 {#what-makes-yerd-helper-safe}

辅助程序不信任任何调用方，甚至包括守护进程：

- **有效 UID 检查**。除非有效 UID 为 0，否则拒绝运行（Linux 读取 `/proc/self/status`；macOS 通过绝对路径调用 `/usr/bin/id`）。如果 `/proc` 不存在，它会报告“not root”，而不是假定拥有特权。
- **固定的类型化 argv 约定**。CLI 只交给它一个类型化操作（`install-ca`、`uninstall-ca`、`install-resolver`、`uninstall-resolver`、`setcap`、`install-port-redirect`、`uninstall-port-redirect`、`install-lan-port-redirect`、`uninstall-lan-port-redirect`，以及 macOS 无界面安装中的 `install-daemon-job`、`uninstall-daemon-job`），别无其他。
- **重新验证**。在产生任何副作用之前，每个参数都会重新解析：路径必须是绝对路径且必须存在，TLD 要经过 `yerd-core` 的 `Tld` 类型校验，对任何文件名不是 `yerdd` 的二进制文件都拒绝执行 `setcap`，端口转发器和守护进程任务操作接收的是调用用户的 uid（绝不是 `0`），因此 `yerd-forward` 和 `yerdd` 都永远不会以 root 运行。
- **按指纹固定的 CA 安装**。辅助程序读取 PEM，要求其中恰好有一个 `CERTIFICATE` 块，并验证其 SHA-256 与 argv 中传入的指纹一致。这可以防止被换成另一个 PEM。
- **加固的子进程**。它运行的任何工具（`security`、`launchctl`、`update-ca-certificates`、`systemctl` 等）都使用 `env_clear()` 和固定的 `PATH`（`/usr/sbin:/usr/bin:/sbin:/bin`）启动，工作目录设为 `/`。它从不访问网络。
- **原子写入**。文件先写入同目录下的临时文件，经过 `fsync`，再通过 `rename(2)` 放到目标位置，且权限在创建时就已设定，因此不存在先创建再 chmod 的竞态。

在协调一侧，`sudo yerd elevate` 增加了两道防护：

- 它根据自身可信的 `current_exe` 同级文件推导 `yerd-helper` 和 `yerdd` 的路径，从不采用守护进程提供的任何信息，因此伪造的守护进程无法让 root 的 `setcap` 指向任意二进制文件。
- 在信任守护进程给出的 CA 路径之前，它会检查该路径归调用用户所有（通过 `SUDO_UID`），且组用户和其他用户都不可写。

::: tip 阅读源代码
请参阅 [`bin/yerd/src/elevate.rs`](https://github.com/forjedio/yerd/blob/main/bin/yerd/src/elevate.rs) 以及 [`bin/yerd-helper/src`](https://github.com/forjedio/yerd/tree/main/bin/yerd-helper/src) 下的辅助程序。面向开发者的详细说明，请参阅 [yerd-helper（特权）](/developer/binaries/yerd-helper)和[跨平台模型](/developer/cross-platform)。
:::

## 理解输出 {#reading-the-output}

`elevate` 会逐步说明每个步骤。一次完整的运行如下：

```
==> trust: trusting the local CA in the system store
    ok
==> resolver: routing *.test → 127.0.0.1:1053
    ok
==> ports: granting cap_net_bind_service to yerdd
    ok
    restart the yerd daemon (as your user) for 80/443 to take effect.
```

结果：

- **`ok`**：成功（操作是幂等的，因此可以放心重新运行）。
- **`已由系统配置提供`**：没有需要安装的内容（见[声明式系统](#declarative-systems-nixos)）。
- **`已跳过（此主机不支持）`**：该目标在此处不适用（例如 Linux 上没有明确检测到受支持的管理器时的 `resolver`）。运行会继续。
- **`失败：...`**：真正的错误；会报告该目标的退出状态，命令以非零状态退出，但其他目标仍会运行。

## 另请参阅 {#see-also}

- [HTTPS 与证书](./https)：本地 CA 和按站点签发的证书
- [DNS 与 .test 域名](./dns)：`*.test` 解析的工作原理
- [诊断](./diagnostics)：`yerd doctor` 及其检查内容
- [CLI 参考](../reference/cli/)：完整的 `elevate` / `unelevate` 语法
- [yerd-helper（特权）](/developer/binaries/yerd-helper)：辅助程序的内部实现
