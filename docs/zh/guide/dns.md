# DNS 与 .test 域名 {#dns-test-domains}

打开 `http://blog.test` 时，总得有东西把这个名称转换成本机正在监听的地址。Yerd 用一个小型内嵌 DNS 解析器来处理：它只为一个 TLD（默认是 `.test`）应答，再加上一次性的配置，让操作系统把查询指向它。

## 简要说明 {#the-short-version}

- `yerdd` 守护进程运行一个内嵌 DNS 服务器。它对 `*.test` 应答 `127.0.0.1`（`A`）和 `::1`（`AAAA`）。
- 你只需配置一次，让操作系统把 `.test` 查询发送到那里：`sudo yerd elevate resolver`。
- 之后一切自动完成。托管或关联一个项目，`<name>.test` 就会解析到回环地址，Yerd 的反向代理正在那里等待。

```mermaid
flowchart TD
    B1["浏览器"] -->|"blog.test?"| OS["操作系统解析器<br/>（.test 路由到 Yerd）"]
    OS --> DNS["yerdd 内嵌 DNS"]
    DNS -->|应答| IP["A 127.0.0.1 / AAAA ::1"]
    B2["浏览器"] -->|HTTP/HTTPS| Proxy["127.0.0.1 上的 yerdd 反向代理"]
```

::: tip 为什么是 `.test`？
`.test` 是保留域名（RFC 6761），永远不会出现在公共互联网上，因此把它路由到本机不会遮蔽真实的网站。TLD 可以配置，请参阅[配置参考](../reference/configuration)。
:::

## 内嵌解析器 {#the-embedded-resolver}

解析器位于 `yerd-dns` crate 中，基于 `hickory-dns` 构建。它只对一个区域（你的 TLD）具有权威性，不处理其他任何内容：它从不转发、不缓存，也不访问网络。

| 查询 | 线上响应 |
|---|---|
| `app.test`，`A` | `NOERROR`，`A 127.0.0.1` |
| `app.test`，`AAAA` | `NOERROR`，`AAAA ::1` |
| `app.test`，其他任何查询类型（MX、TXT 等） | `NOERROR`，空应答 |
| `test`（裸 TLD 根域名） | `NOERROR`，空应答 |
| 区域内格式错误的标签（`.test`、`app..test`） | 权威 `NXDOMAIN` |
| 区域外（`app.com`、`testify`） | `REFUSED`，清除 `AA` 位 |

值得了解的几点：

- 任意深度的子域名都能解析。`a.b.c.app.test` 和 `app.test` 一样映射到回环地址，且匹配不区分大小写。名称解析到回环地址，并不等于有站点会响应它：路由是反向代理的工作，而从 v2 开始，站点只响应为其注册的域名，因此在 DNS 中能解析的名称，在你用 `yerd domain add` 关联之前，仍可能在代理处返回 404。
- 记录的 TTL 为 60 秒（`ANSWER_TTL_SECS`），因此当你的配置变化时，解析器不会一直保留过期的应答。
- 区域外查询返回 `REFUSED` 并清除 `AA` 位。如果操作系统误把非 `.test` 查询路由到这里，清除的标志位会告诉它去别处查询，而不是信任一个虚假的应答。
- `NXDOMAIN`/`NODATA` 响应的权威部分不包含 `SOA`。

::: info 设计上只读
DNS 服务器不包含任何关于站点的逻辑。它对整个区域都回答“那是回环地址”；路由到正确的项目和 PHP 版本，是之后在反向代理中完成的。请参阅[站点](./sites)和[守护进程](./daemon)。
:::

### 守护进程如何绑定解析器 {#how-the-daemon-binds-it}

守护进程在 `127.0.0.1` 上按 `yerd.toml` 中的 [`dns_port`](../reference/configuration) 绑定解析器。默认端口是 **1053**（`DEFAULT_DNS_PORT`）：既不是 mDNS 争用的 `5353`，也不是特权端口 `53`，因此非特权守护进程可以绑定它。

UDP 和 TCP 都绑定在同一地址上。设置 `dns_port = 0` 时，内核会选择一个临时端口，并不断重试直到 UDP 和 TCP 一致。不过固定端口更好，因为操作系统保存的解析器配置会写死 `127.0.0.1:<port>`，端口稳定才能让该文件在重启后保持有效。

::: warning 保持端口稳定
如果 `dns_port` 发生变化（或者你使用了 `0`），`yerd elevate resolver` 写入的配置可能会指向一个没有任何程序监听的端口。`yerd doctor` 会将该配置与守护进程当前的 DNS 地址进行比对，从而发现这个问题。请重启 Yerd，让它绑定配置的端口，然后重新运行 `sudo yerd elevate resolver`。
:::

::: warning 绑定失败不是致命错误
如果另一个进程已经占用了 `dns_port`，守护进程**不会**中止，而是以降级模式启动：没有 `*.test` 解析，但反向代理、PHP 进程池和 IPC 服务器都照常工作。`yerd status` 会在原本显示绑定地址的位置显示 `dns       未提供域名解析，无法绑定端口 <port>（请运行 yerd doctor）`，`yerd doctor` 会报告 `DnsPortUnbound` 警告。请释放该端口，或在“设置 › 应用端口”中修改 `dns_port`，然后重启守护进程。请参阅[诊断](./diagnostics)。
:::

## 将操作系统指向 Yerd {#pointing-the-os-at-yerd}

配置操作系统解析器需要 root，因此由可审计的 `yerd-helper` 二进制文件完成，只需一次：

```sh
sudo yerd elevate resolver
```

这是一次性设置的一部分。完整命令还会完成 CA 信任和端口授权：

```sh
sudo yerd elevate            # trust + resolver + ports, in one go
```

日常使用再也不会涉及 root。要撤销：

```sh
sudo yerd unelevate resolver
```

在 macOS 上，撤销即**还原**：如果 Yerd 接管时备份了之前的解析器（见下文），`unelevate resolver` 会把它放回去并清除保存的备份；没有备份时，则删除 Yerd 的文件。在 Linux 上，它会从两个后端中删除该 TLD 的配置片段（systemd-resolved 的 drop-in 配置和 NetworkManager 的 dnsmasq 规则），并删除共享的 NetworkManager 开关 `yerd-dnsmasq.conf`，除非另一个 Yerd TLD 仍在 `dnsmasq.d` 中有规则。

安装和卸载都是幂等的：重新安装一个已正确的配置不会做任何更改（也不会写入备份），卸载不存在的内容会静默成功。

特权模型请参阅[提权与权限](./elevation)，所有参数请参阅 [CLI 参考](../reference/cli/)。

### 各平台机制 {#per-platform-mechanism}

| 平台 | 机制 | 写入的文件 | 重新加载 |
|---|---|---|---|
| **macOS** | `resolver(5)` 按 TLD 的文件 | `/etc/resolver/<tld>` | 无（下次查询时读取） |
| **Linux**（systemd-resolved） | drop-in 配置 | `/etc/systemd/resolved.conf.d/yerd-<tld>.conf` | `systemctl reload-or-restart systemd-resolved` |
| **Linux**（NetworkManager） | dnsmasq 插件和按域名的路由 | `/etc/NetworkManager/conf.d/yerd-dnsmasq.conf`、`/etc/NetworkManager/dnsmasq.d/yerd-<tld>.conf` | `nmcli general reload conf,dns-full` |
| **Linux**（其他解析器） | 拒绝 | - | - |
| **Windows** | NRPT 规则 | - | *计划中* |

#### macOS {#macos}

Yerd 写入一个以 TLD 命名的文件（例如 `/etc/resolver/test`），其中包含一条标记注释和两条指令：

```text
# Managed by Yerd.
nameserver 127.0.0.1
port 1053
```

当这里的文件带有该标记，或者（对于标记出现之前写入的文件）指向 Yerd 的 DNS 地址时，Yerd 会将其视为自己的文件。

macOS 会在下次查询时读取它，因此无需重新加载。

如果那里已经存在一个文件（Valet 或 Herd 留下的），且没有指向 Yerd，辅助程序会在覆盖前备份它。较旧的 Yerd 文件（带有标记的）会被直接覆盖，因此以后永远不会被还原。备份保存在 `/Library/Application Support/io.yerd.Yerd/resolver-backups/` 中，文件名为 `<tld>-<unix-seconds>.conf`，`yerd doctor` 会报告最新的一份。已经正确的文件则保持不变。

`sudo yerd unelevate resolver` 会撤销这些操作：它用最新的备份还原 `/etc/resolver/<tld>`，然后删除保存的备份。还原过程受到保护：辅助程序只会写回归 root 所有、不是符号链接且能解析为有效解析器文件的备份，因此被篡改或无效的备份会被跳过，改为直接删除。

::: tip `port` 这一行至关重要
仅有 `nameserver 127.0.0.1`（Valet/Herd 留下的内容）时默认使用端口 `53`，而 Yerd 不在那里监听。`is_installed` 探测要求 nameserver 和端口都与正在运行的守护进程一致，因此过期的文件会被视为“未安装”，并在下次提权时被重写。
:::

#### Linux：systemd-resolved drop-in 配置 {#linux-systemd-resolved-drop-in}

在使用 systemd-resolved 的系统上，Yerd 写入 `/etc/systemd/resolved.conf.d/yerd-<tld>.conf`：

```ini
[Resolve]
DNS=127.0.0.1:1053
Domains=~test
```

`~` 前缀是 systemd 的“仅路由”标记：只对 `test` 下的名称使用此服务器，而不会让 Yerd 成为全局解析器。辅助程序随后运行：

```sh
systemctl reload-or-restart systemd-resolved
```

检测是保守的。只有当 `/run/systemd/resolve` 存在，或 `/etc/resolv.conf` 的前几行带有 `systemd-resolved` 标记时，Yerd 才认为由 systemd-resolved 负责解析。

只有当活动后端把该 TLD 发送到 Yerd 的 DNS 地址和端口时，路由才算已安装。Yerd 的 NetworkManager 开关打开时，由其 dnsmasq 规则决定；否则由 systemd-resolved 的 drop-in 配置决定，因此非活动后端遗留的文件永远不会被计入。没有 drop-in 配置时，Yerd 也接受由系统配置提供的 `/etc/systemd/dns-delegate.d/yerd-<tld>.dns-delegate` 文件（见[声明式系统](./elevation#declarative-systems-nixos)）。Yerd 从不写入或删除该文件。

#### Linux：NetworkManager 与 dnsmasq {#linux-networkmanager-with-dnsmasq}

当没有 resolved 而检测到 NetworkManager 时，Yerd 会写入一个 `[main] dns=dnsmasq` 覆盖配置和一条范围很窄的规则，例如 `server=/test/127.0.0.1#1053`。`dnsmasq` 和 `nmcli` 可执行文件必须已经安装；Yerd 不会安装系统软件包。仅重新加载 DNS 后，Yerd 会最多轮询五秒，直到 NetworkManager 的本地解析器响应一个 `.test` 探测，而普通 DNS 和 VPN 的上游 DNS 继续通过 NetworkManager 处理。

如果重新加载失败，辅助程序会还原之前的两个配置片段，并尝试重新加载先前的配置。撤销提权会删除该 TLD 在 `dnsmasq.d` 中的规则。只要另一个 Yerd TLD 仍在那里有规则，共享的 `[main] dns=dnsmasq` 开关就会保留，并随最后一条规则一起删除，恢复 NetworkManager 之前的 DNS 模式。其他解析器管理器仍不受支持；Yerd 从不直接编辑 `/etc/resolv.conf`，因为它通常会被重新生成。

#### Windows：NRPT（计划中） {#windows-nrpt-planned}

Windows 已在[路线图](./services)中。计划通过名称解析策略表（NRPT）路由 `.test`，这是 Windows 原生的按后缀机制，同时配合命名管道 IPC 和系统证书存储。目前尚未实现；在不支持的平台上，解析器操作会返回 `Unsupported` 错误。

## 更改 TLD {#changing-the-tld}

Yerd 默认使用 `.test`。你可以在桌面应用的**设置 › 域名后缀**中，或在终端中，切换到另一个单标签 TLD，例如 `.yerd`：

```sh
sudo yerd tld set yerd    # serve sites on *.yerd
sudo yerd tld reset       # back to *.test
```

更改需要 root，因为它会替换操作系统解析器。Yerd 会为新 TLD 安装解析器，删除旧 TLD 的解析器，然后保存新 TLD 并让守护进程以新 TLD 重启。如果任何一步失败，或者你取消了密码提示，Yerd 会回滚之前的步骤并保留旧 TLD。如果无法确认回滚或重启成功，`yerd tld set` 会以退出码 `74` 退出；运行 `yerd doctor` 查看需要修复的内容。同一时间只能进行一次更改：期间从应用或终端启动的第二个 `yerd tld set` 会被拒绝。按 Ctrl-C 或关闭终端不会让更改停在一半；Yerd 会先完成它或将其回滚。从 `.test` 切换到其他 TLD 之前，需要先安装其解析器（`sudo yerd elevate resolver`）；重置为 `.test` 则始终可行。

Yerd 会拒绝：

- 公共 TLD，即所有 ICANN TLD，例如 `com`、`dev` 或 `app`，因为把它们路由到本机会遮蔽真实的网站；
- `local`、`localhost`、`onion` 和 `invalid`，网络、Tor 和浏览器会对它们做特殊处理；
- 看起来像数字的名称，例如 `123` 或 `0x1f`，因为浏览器会把以它们结尾的主机名当作 IP 地址；
- `xn--`（Punycode）标签，除非能解码为有效的国际化名称，否则浏览器会拒绝它们；
- 包含多个标签的名称（`dev.test`），或包含 DNS 标签中无效字符的名称。

::: warning 更改 TLD 可能导致意外问题
Yerd 会迁移它自己的名称：站点、代理和隧道会在新 TLD 上响应，HTTPS 证书也会按需为新名称签发。Yerd 之外的任何内容都不会更新。项目 URL（例如 `.env` 中的 `APP_URL` 或 WordPress 的 `siteurl`）、浏览器书签，以及你为访问 Yerd 而配置的其他设备，在你修改之前都会保留旧 TLD。
:::

更改之后，`yerd doctor` 会检查新 TLD 下的名称是否解析到 Yerd，并报告为旧 TLD 遗留的任何 Yerd 解析器（无论它指向什么地址），同时给出删除它的命令。`sudo yerd uninstall` 也会删除它们。

## 验证是否生效 {#verifying-it-works}

`yerd status` 会显示守护进程绑定的 DNS 地址，以及操作系统是否指向它：

```sh
yerd status
# …
# dns       127.0.0.1:1053
```

解析出问题时，`yerd doctor` 会标记出来并给出修复方法（通常是 `sudo yerd elevate resolver`）：

```sh
yerd doctor
yerd doctor fix     # auto-repairs the safe ones
```

你可以直接查询解析器。它对整个区域具有权威性，因此任何 `.test` 名称都会返回回环地址：

```sh
# Ask Yerd's resolver on its port:
dig @127.0.0.1 -p 1053 anything.test A
#   anything.test.   60   IN   A   127.0.0.1

dig @127.0.0.1 -p 1053 anything.test AAAA
#   anything.test.   60   IN   AAAA   ::1
```

要确认操作系统确实路由了 `.test`（而不只是 Yerd 的端口能响应）：在 macOS 上，`dscacheutil -q host -a name app.test` 返回 `127.0.0.1`；在使用 systemd-resolved 的 Linux 上，`resolvectl query app.test` 会显示来自 `127.0.0.1:1053` 的应答。

## 相关内容 {#related}

- [HTTPS 与证书](./https)：信任本地 CA，让 `.test` 站点显示安全锁
- [站点](./sites)：把项目托管和关联到 `.test` 名称上
- [本地主机访问](./localhost-access)：在无法路由 `.test` 时访问站点
- [提权与权限](./elevation)：一次性的 `sudo` 及其涉及的内容
- [守护进程](./daemon)：`yerdd` 如何绑定和监管解析器
- [配置参考](../reference/configuration)：`dns_port` 和 TLD
- 面向开发者的深入介绍：[yerd-dns](/developer/crates/yerd-dns) 和 [yerd-platform](/developer/crates/yerd-platform)

源代码：[github.com/forjedio/yerd](https://github.com/forjedio/yerd)。
