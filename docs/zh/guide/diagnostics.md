# 诊断 {#diagnostics}

两个命令几乎涵盖了一切：

- **`yerd status`**：守护进程的实时快照，包括端口、DNS、CA、PHP 进程池（PID 和内存）以及负载。
- **`yerd doctor`**：运行所有健康检查，按严重程度对结果排序，并为每一项打印确切的修复命令。**`yerd doctor fix`** 随后会自动修复其中安全且无需特权的问题。

两者都从守护进程读取信息，而守护进程拥有所有运行时状态。CLI 是轻量客户端，因此 `status`、`doctor` 和桌面应用对正在运行的内容永远不会有分歧。

## 在桌面应用中 {#in-the-desktop-app}

**诊断**页面（固定在侧边栏底部）以列表加旁边的详情面板的形式，呈现与 CLI 相同的诊断结果。列表把每条结果归入**问题**、**警告**和**信息**三组；选中一条即可查看完整详情和可复制的修复命令。工具栏中的**执行安全修复**会应用安全的一键修复（重启失败的 PHP-FPM 进程池，或清除服务的残留设置），**重新检查**会重新运行诊断。在健康的机器上，面板显示**未发现问题**；如果守护进程无法运行诊断，则会显示**健康检查不可用**，并提供**重新检查**按钮。

<ThemedImage light="/images/doctor-light.webp" dark="/images/doctor-dark.webp" alt="Yerd 桌面应用中的诊断页面，选中了一条 PHP 更新警告及其修复命令" />

在诊断结果下方，**系统权限**列出操作系统级别的状态，每一项都有一个经由操作系统提示执行的一键操作（图形界面从不以 root 运行）：

- **信任本地 CA**：HTTPS 站点是否已在系统存储中受信任。
- **安装 `.<tld>` 解析器**：操作系统是否把 `*.<tld>` 路由到 Yerd 的 DNS，其中 `<tld>` 是你提供站点所用的 TLD（默认是 `.test`）。
- **特权端口 80/443**：守护进程能否绑定标准端口。

选中一项尚未授予的权限，**修复**会执行相应的特权操作；Yerd 授予该权限后，**撤销**会在应用内确认和操作系统提示之后将其撤销。当有两项或更多需要修复时，“系统权限”标签上会出现**修复全部**。在 macOS 上，撤销解析器会还原你之前的解析器；撤销端口仅限 macOS。

<ThemedImage light="/images/doctor-permissions-light.webp" dark="/images/doctor-permissions-dark.webp" alt="诊断页面显示两个问题和两个警告，选中了本地 CA 权限及其修复按钮" />

图形界面的其他部分请参阅[功能](./desktop-app#doctor)。

### 守护进程无法启动时 {#when-the-daemon-won-t-start}

如果应用无法启动守护进程，它会显示一个诊断面板，其中包含根据守护进程自身日志得出的提示，以及 macOS 自我修复记录的最后几行（`yerd-gui-repair.log`，见[守护进程](./daemon#autostart)）。它能识别的一种情况是：正在运行的守护进程的配置架构版本比该守护进程构建所能理解的更新（升级没有完全生效）。面板会明确指出这一点，并建议在设置中先关闭再打开守护进程的登录项以强制重新注册，或删除残留的旧 `Yerd.app` 副本。

<ThemedImage light="/images/overview-start-failed-light.webp" dark="/images/overview-start-failed-dark.webp" alt="守护进程启动失败后的概览页面：提示、启动日志摘录和复制诊断信息按钮" />

该面板中的“复制诊断信息”会把守护进程日志的末尾内容、修复日志的末尾内容和检测到的提示打包在一起，这样一次粘贴就能让错误报告包含全部信息。

## 通过命令行 {#from-the-command-line}

::: tip 提示
给任一命令加上 `--json` 即可获得机器可读的输出。退出码同样重要：`yerd doctor` 在出现任何严重失败时以 `1` 退出，否则以 `0` 退出。
:::

### `yerd status` {#yerd-status}

一个只读快照，以单个文本块呈现。除全局的 `--json` 外没有其他参数。

```sh
yerd status
```

健康的机器大致如下：

```text
daemon    running (pid 4821, up 2h 13m, rss 6.2 MB)
version   2.0.2
tld       .test
http      80
https     443
dns       127.0.0.1:1053
ca        trusted: yes  (/Users/you/Library/Application Support/io.yerd.Yerd/ca/ca.cert.pem)
resolver  installed: yes
load      0.42 0.51 0.48
sites     3 parked, 1 linked, 2 secured

php
  8.5 (default)  running  pid 4830  /run/user/501/yerd/fpm-8.5.sock  rss 18.4 MB
  8.3            running  pid 4844  /run/user/501/yerd/fpm-8.3.sock  rss 17.1 MB
```

### 每一行的含义 {#what-each-line-means}

| 行 | 说明 |
|---|---|
| `daemon` | PID、运行时长、RSS。反向代理和 DNS 服务都在守护进程内部运行，因此一个 RSS 数值涵盖了这三者。无法读取时（非 Linux 系统或临时故障）省略。 |
| `version` | 正在运行的守护进程的版本。对于早于版本报告功能的守护进程，显示 `未知`。 |
| `tld` | 所提供的 TLD，例如 `.test`。 |
| `http` / `https` | 绑定的端口。回退到非特权端口时显示 `80 → 8080 (备用)`；macOS 上重定向生效时显示 `80 → 8080 (已重定向)`。无论哪种情况，都可以通过请求的端口访问。如果特权端口及其回退端口都无法绑定，这一行会改为显示 `未提供服务，无法绑定 8080（请运行 yerd doctor）`：守护进程已启动，但没有提供任何站点。请参阅 `doctor` 的 `WebPortsUnbound`。 |
| `ports`（冲突） | 仅当有**非 Yerd** 进程占用 80/443 时显示。Yerd 会确认重定向确实到达了*它自己的*代理（通过 `Server: yerd` 标记），因此其他 Web 服务器会被报告为冲突，而不会被误认为是生效的重定向。请运行 `yerd doctor`。 |
| `dns` | 内嵌 DNS 服务绑定的地址；如果该端口已被其他程序占用，则显示 `未提供域名解析，无法绑定端口 1053（请运行 yerd doctor）`。这是软失败：守护进程仍在运行（代理、PHP 进程池、IPC），只是没有 `.test` 名称解析。请参阅 `doctor` 的 `DnsPortUnbound`。 |
| `ca` | `受信任：是 / 否 / 未知`，以及 CA 证书路径。`未知` 表示探测无法确定，不会被视为未受信任。 |
| `resolver` | 操作系统解析器是否把 `*.<tld>` 路由到 Yerd。三种状态（`是` / `否` / `未知`）。 |
| `load` | 1/5/15 分钟平均负载。不可用时省略。 |
| `sites` | 托管、关联和已启用 HTTPS 的站点数量。 |
| `php` | 每个已安装的版本一行：状态（`运行中` / `已停止` / `失败`）、FPM 主进程 `pid`、监听套接字、RSS，以及存在更新的补丁版本时显示的 `update→<patch>`。默认版本标有 `（默认）`。 |

::: info 为什么端口显示“备用”
绑定 80 和 443 需要提权。不提权时，守护进程会回退到无需 root 的 `8080`/`8443`。在 macOS 上，`sudo yerd elevate ports` 会安装一个 launchd 端口转发器，让 80/443 仍能到达无需 root 的监听器；`status` 显示 `(已重定向)`，`doctor` 也将其视为已满足。请参阅[提权与权限](./elevation)和 [HTTPS 与证书](./https)。
:::

### `yerd doctor` {#yerd-doctor}

运行完整的检查，并为每条结果打印严重程度标记、说明，以及适用时的修复命令。

```sh
yerd doctor
```

```text
⚠ Local CA not trusted
    HTTPS sites will show certificate warnings until the CA is trusted.
    → sudo yerd elevate trust
✗ PHP-FPM pool failed
    The PHP 8.5 FPM pool is not running.
    → fixed automatically by `yerd doctor fix`, or restart with `yerd use 8.5`
```

没有任何问题时：

```text
✓ All checks passed
    Daemon, ports, DNS, CA, and PHP look healthy.
```

#### 严重程度 {#severities}

| 标记 | 严重程度 | 含义 |
|---|---|---|
| `✓` | `Ok` | 仅供参考或状态健康。从不影响退出码。 |
| `⚠` | `Warn` | 值得处理的非致命问题（例如 CA 未受信任）。 |
| `✗` | `Fail` | 破坏预期行为（例如没有 PHP、进程池已停止运行）。任何 `Fail` 都会以 `1` 退出。 |

#### doctor 检查哪些内容 {#what-doctor-checks}

| 代码 | 严重程度 | 含义 | 解决方法 |
|---|---|---|---|
| `DaemonDown` | `Fail` | CLI 无法通过 IPC 连接到守护进程。 | `yerdd` |
| `WebPortsUnbound` | `Fail` | 特权 Web 端口及其无需 root 的回退端口都无法绑定（两者都被其他程序占用）：守护进程已启动，但没有提供任何站点。取代 `PortFallback`。 | 释放端口，或在“设置 › 应用端口”中修改回退端口，然后重启守护进程 |
| `PortFallback` | `Warn` | 某个特权端口（低于 1024）回退到了非特权端口，无法通过请求的端口访问。在 macOS 上，这也涵盖 Yerd 端口转发器（或旧版 Yerd 的旧 pf 重定向）已安装但无法到达 Yerd 的情况，这通常意味着另一个 Web 服务器占用了 80/443。 | `sudo yerd elevate ports` |
| `ForeignWebListener` | `Warn` | 有一个**非 Yerd** 的进程正在监听 80/443（通过代理的 `Server` 标记确认，因此永远不会把 Yerd 误认为占用者）。跨平台。取代 `PortFallback`（除非已安装 Yerd 端口转发器），因为提权无法绑定被其他程序占用的端口。 | 停止另一个 Web 服务器，然后运行 `sudo yerd elevate ports` |
| `PortRedirectStale` | `Warn` | macOS：已安装的端口转发器把 80/443 发往 Yerd 已不再监听的端口，因此即使守护进程正在运行，这台 Mac 上的 `.test` 站点也会失败。 | 如果守护进程最近更改了端口，请先重启它，然后运行 `sudo yerd elevate ports`（如果已启用局域网模式，再运行 `sudo yerd elevate lan`） |
| `LanRedirectStale` | `Warn` | macOS，已启用局域网模式：局域网端口转发器把 80/443 发往 Yerd 已不再监听的端口，因此其他设备访问的是一个无效的端口。 | `sudo yerd elevate lan` |
| `LegacyPortRedirect` | `Warn` | macOS：80/443 端口仍经过旧版 Yerd 安装的 pf 重定向。它可能仍然有效，但 OrbStack、Docker 或互联网共享可能会破坏它，而且它会导致 iCloud 专用代理无法工作。 | `sudo yerd elevate ports`（如果已启用局域网模式，再运行 `sudo yerd elevate lan`） |
| `DnsPortUnbound` | `Warn` | DNS 端口（`dns_port`）被另一个进程占用。守护进程仍在运行，只是没有 `*.test` 解析；它独立于上面的 Web 端口检查，因此即使同时出现 `WebPortsUnbound` 也会报告。 | 释放该端口，或在“设置 › 应用端口”中修改它，然后重启。如果端口发生了变化，请重新运行 `sudo yerd elevate resolver` |
| `CaNotTrusted` | `Warn` | 本地 CA 不在系统信任存储中，因此 HTTPS 会显示警告。 | `sudo yerd elevate trust` |
| `PhpCaNotTrusted` | `Warn` | 内置 PHP 的 CA 证书包（`cacert.pem`）缺失或已过期，因此 PHP 向 `.test` 发起的 HTTPS 请求会因 cURL 错误 60 失败。**可自动修复**。 | `yerd doctor fix`（重建证书包；如果问题仍然存在，请重启 Yerd） |
| `ResolverNotInstalled` | `Warn` | 操作系统解析器没有把 `*.<tld>` 路由到 Yerd 的 DNS。 | `sudo yerd elevate resolver` |
| `ResolverPointsElsewhere` | `Warn` | 已安装 `*.<tld>` 的解析器，但它把查询发往 Yerd DNS 地址以外的地方（例如 Valet 或 Herd 遗留的、指向 53 端口的配置）。报告此项而不是 `ResolverNotInstalled`。 | `sudo yerd elevate resolver` |
| `StaleResolver` | `Warn` | 仍安装着一个针对你已不再使用的 TLD 的 Yerd 解析器，通常是更改 TLD 时未能将其删除而遗留下来的。每个文件对应一条结果，并给出其路径。 | 该结果会打印确切的命令：`sudo rm <path>`，以及该文件需要时的 systemd-resolved 或 NetworkManager 重新加载命令。在 NetworkManager 上，当没有 Yerd TLD 再需要 Yerd 的 dnsmasq 开关时，也会将其删除 |
| `TldNotResolving` | `Warn` | 你的 TLD 的解析器指向 Yerd，但其下的探测名称仍无法解析到本机。重新安装解析器无济于事：在 macOS 上，原因通常是缓存的应答或 VPN、DNS 描述文件；在 Linux 上，则是绕过了 systemd-resolved（`/etc/resolv.conf` 应指向 `127.0.0.53`）或 NetworkManager 的 dnsmasq 的系统解析器，或者 VPN、自定义 DNS 设置。 | macOS：`sudo dscacheutil -flushcache; sudo killall -HUP mDNSResponder`。Linux：检查 `cat /etc/resolv.conf` |
| `NoPhpInstalled` | `Fail` | 没有安装任何 PHP 版本。 | `yerd install php <default>` |
| `DefaultPhpNotInstalled` | `Fail` | 默认 PHP 版本未安装（但安装了其他版本）。 | `yerd install php <default>` |
| `FpmPoolFailed` | `Fail` | 某个受监管的 FPM 主进程已退出。**可自动修复**。 | `yerd doctor fix`，或 `yerd use <version>` |
| `PhpUpdateAvailable` | `Ok` | 存在更新的补丁版本（仅通知；Yerd 从不静默更新）。 | `yerd update php <version>` |
| `ResolverBackupSaved` | `Ok` | 安装解析器时替换了已有的 `/etc/resolver/<tld>`（例如 Valet/Herd 的遗留文件），并保存了一份带时间戳的备份。`sudo yerd unelevate resolver` 会自动还原它。 | _（无）_ |
| `NoSites` | `Ok` | 尚未配置任何站点。 | `yerd park <dir>` 或 `yerd link <name> <dir>` |
| `DomainShadowed` | `Warn` | 两个站点声明了同一个域名，因此其中一个被从路由中移除。哪个站点胜出可能取决于目录扫描顺序，因此重启后可能会变化（通常是手动编辑配置导致的）。 | 使用 `yerd domain remove` 或 `yerd domain primary`，让每个站点的域名都唯一 |
| `ServiceOverrideInvalid` | `Warn` | 某个服务的手动编辑文件 `conf.d/50-local.<ext>` 中，有一行指定了由 Yerd 自己管理的指令，或者根本无法识别为指令。每个有问题的行对应一条结果，并给出文件和行号。 | 编辑该文件（Yerd 从不重写它），然后运行 `yerd service restart <SVC>` |
| `StaleServiceEntry` | `Warn` | 某个服务没有已安装的版本，但 Yerd 仍保留着它的设置（通常是旧版 Yerd 卸载时遗留的），因此“添加服务”会拒绝添加它。**可自动修复**，数据会保留。 | `yerd doctor fix` |
| `OutboundProxyUnreachable` | `Warn` | Yerd 正在使用的出站代理（手动设置或自动检测）不接受 TCP 连接，因此下载和更新检查都会失败。消息会给出代理（隐去密码）及其来源。 | 运行 `yerd network proxy test`，然后修复代理，或运行 `yerd network proxy off` |
| `OutboundProxyPacUnsupported` | `Warn` | 自动检测模式发现了 PAC 脚本或 WPAD，但没有固定的代理。Yerd 无法执行 PAC，因此会直接连接。请参阅[出站代理](./corporate-networks)。 | 手动设置代理，或运行一个支持 PAC 的本地代理（例如 px）：`yerd network proxy set http://127.0.0.1:3128` |
| `AllGood` | `Ok` | 没有其他问题。 | _（无）_ |

::: tip 不会误报
有几项探测是三态的。只有当守护进程确定 CA 信任和解析器缺失时，才会标记它们；`未知` 结果不会报告。同样，`NoPhpInstalled` 会抑制 `DefaultPhpNotInstalled`，macOS 上生效的端口重定向会抑制 `PortFallback`，`ForeignWebListener` 冲突也会抑制 `PortFallback`（其他进程的警告才是准确且可操作的结果：只要其他进程占用着端口，提权就无济于事）。
:::

### `yerd doctor fix` {#yerd-doctor-fix}

执行安全且无需特权的修复，然后重新诊断，并列出仍需你处理的内容。

```sh
yerd doctor fix
```

```text
applied fixes:
  ✓ restarted PHP 8.5 FPM pool

still needs attention:
  ⚠ Local CA not trusted
      → sudo yerd elevate trust
```

如果没有可以自动修复的内容：

```text
no automatic fixes were applicable
```

#### 自动修复只做安全的操作 {#auto-fixes-are-safe-only}

`doctor fix` 只会自行执行快速、幂等且无需特权的修复：**重启失败的 PHP-FPM 进程池**、在内置 PHP 的 CA 证书包（`cacert.pem`）缺失或过期时**重建该证书包**，以及**清除服务的残留设置**（数据会保留）。所有需要特权或影响较大的操作都留给你来执行，并在“仍需处理”下给出确切的命令：

- 信任 CA（`sudo yerd elevate trust`）
- 安装 DNS 解析器（`sudo yerd elevate resolver`）
- 授予端口能力或配置重定向（`sudo yerd elevate ports`）
- 安装或更新 PHP（`yerd install php …`、`yerd update php …`）

::: warning 警告
`yerd doctor fix` 不会替你运行 `sudo`。特权修复始终需要你自己运行建议的 `sudo yerd elevate …` 命令。请参阅[提权与权限](./elevation)。
:::

#### fix 的工作方式 {#how-fix-works}

```text
1. daemon builds a StatusReport
2. plan_auto_fixes(report)  ->  failed FPM pools become RestartFpm; a stale PHP CA bundle becomes RebuildPhpCaBundle; a stale service entry becomes ClearStaleServiceEntry
3. daemon performs each restart, recording success/failure  ->  "applied fixes"
4. daemon re-builds a fresh StatusReport and re-diagnoses
5. remaining Warn/Fail findings  ->  "still needs attention"
```

第 4 步会针对修复后的状态重新诊断，因此成功重启的进程池不会再次出现；重启失败时，会在“已应用的修复”下显示 `✗`，该结果也会保留。退出码取决于剩下的结果：只有仍存在 `Fail` 时才为 `1`。

### 综合运用 {#putting-it-together}

典型的故障排除流程：

```sh
yerd status          # what's the daemon doing now?
yerd doctor          # what's wrong and how do I fix it?
yerd doctor fix      # repair the safe stuff
sudo yerd elevate trust   # run any privileged command doctor surfaced
yerd doctor          # confirm everything is green
```

## 相关内容 {#related}

- [守护进程](./daemon)：`yerdd` 监管哪些内容，以及 `status` 是如何汇总的。
- [提权与权限](./elevation)：doctor 提示的特权修复。
- [PHP 版本](./php-versions)：安装、默认版本和 FPM 进程池。
- [HTTPS 与证书](./https)和 [DNS 与 .test 域名](./dns)：CA 信任和解析器检查。
- [CLI 参考](../reference/cli/)：所有命令和参数。
- 诊断逻辑请参阅 [yerd-doctor crate](/developer/crates/yerd-doctor) 及其 [GitHub 源代码](https://github.com/forjedio/yerd)。
