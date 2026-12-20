# 提权 {#elevation}

`elevate` 和 `unelevate` 执行一次性的操作系统级特权设置，必须使用 `sudo` 运行。与其他所有命令不同，它们**不**对应单个 IPC 请求：CLI 先从正在运行的守护进程获取只读信息，然后为每个特权操作启动经过审计的 `yerd-helper`。（尝试通过 IPC 路由它们会被视为明确的用法错误。）

| 命令 | 说明 |
| --- | --- |
| `sudo yerd elevate [TARGET]` | 授予 yerd 操作系统级特权。不指定目标即全部授予。 |
| `sudo yerd unelevate [TARGET]` | 撤销 `elevate` 所做的配置。不指定目标即全部撤销。 |

## 目标 {#targets}

| 目标 | 说明 |
| --- | --- |
| `trust` | 在操作系统的系统存储中信任本地 CA。 |
| `resolver` | 把 `*.<tld>` 查询路由到 yerd 的 DNS 应答器。 |
| `ports` | 允许守护进程绑定特权端口 80/443。 |
| `lan` | 让局域网中的**其他设备**访问 80/443（参见[局域网共享](./lan)）。 |

```sh
sudo yerd elevate            # grant all three, in order: trust -> resolver -> ports
sudo yerd elevate trust      # just trust the local CA
sudo yerd elevate resolver   # just route *.test to the yerd DNS responder
sudo yerd elevate ports      # just allow binding 80/443
sudo yerd elevate lan        # allow LAN devices to reach 80/443 (after `yerd lan enable`)
sudo yerd unelevate          # revert everything
sudo yerd unelevate trust    # just untrust the CA
sudo yerd unelevate lan      # remove the LAN port forwarder (macOS)
```

不指定目标时，`elevate`/`unelevate` **只**按 `trust -> resolver -> ports` 的顺序处理三个核心目标。`lan` 是单独的选择启用项：它**不**属于不指定目标时的“全部”，并且只应在 `yerd lan enable` 之后运行，因此不指定目标的 `unelevate` 不会移除局域网重定向。完整的 [`yerd uninstall`](./uninstall) 还会额外拆除局域网端口转发器，因此完全卸载后不会留下任何东西。

::: warning 平台差异
- **Linux**：`ports` 是对 `yerdd` 的一次性 `setcap cap_net_bind_service` 授权。授权后，需要重启守护进程，80/443 才会生效。没有干净的反向操作，因此 `unelevate ports` 只会打印手动执行的 `setcap -r` 命令，而不会运行它。软件包升级会重置 `setcap`，因此升级后请重新运行 `elevate ports`。`lan` 复用同一个 `setcap` 授权（通配地址绑定需要相同的能力），因此在 Linux 上 `elevate lan` 等同于 `elevate ports`。如果 sysctl `net.ipv4.ip_unprivileged_port_start` 已经是 `80` 或更低，`ports` 不会运行 `setcap`，而是报告 `已由系统配置提供`；对于系统根证书包中的 CA 和 `systemd.dns-delegate(5)` 文件，`trust` 和 `resolver` 也同样如此。请参阅[声明式系统（NixOS）](../../guide/elevation#declarative-systems-nixos)。
- **macOS**：`ports` 会安装两个属主为 root 的 LaunchDaemon（`dev.yerd.forward.http` / `dev.yerd.forward.https`），让 launchd 监听 `127.0.0.1:80`/`443`，并以你的用户身份启动 `yerd-forward` 中继，把 80 转发到守护进程的无 root HTTP 端口，把 443 转发到其 HTTPS 端口。它立即生效（无需重启守护进程），重启系统后依然有效，`unelevate ports` 会移除它。请在你自己的账号下通过 `sudo` 运行，而不是以 root 登录运行。之后它会检查端口 80 是否能到达 Yerd，如果不能，会提示你停止其他 Web 服务器（Apache、nginx、Valet）后重新运行。`lan` 会在 `0.0.0.0:80`/`443` 上安装**另一对**（`dev.yerd.lan.forward.http` / `dev.yerd.lan.forward.https`），让其他设备访问 80/443；它要求先完成 `ports`，以便本机访问，`unelevate lan` 只移除局域网这一对。
- **在 macOS 上升级**：旧版本使用 `pf` 重定向。在 macOS 上，每次针对 `ports` 或 `lan` 的 `elevate`/`unelevate` 也会移除这些旧版 pf 状态（回环和局域网重定向都会移除；`elevate` 只在新的转发器运行之后才这样做，因此失败的 `elevate` 会保留它们），所以升级后请重新运行一次 `sudo yerd elevate ports`，如果用过局域网访问，再运行 `sudo yerd elevate lan`。如果某次运行移除了一个它不会替换的旧重定向（例如 `elevate lan` 移除了旧的回环重定向），CLI 会告诉你用哪个命令恢复它。详细信息和手动移除命令参见[提权与权限](../../guide/elevation#ports)。

在不支持某个目标的主机上（例如没有 systemd-resolved 或 NetworkManager 时的 `resolver`），该步骤会被**跳过**而不是失败，并打印指导信息。NetworkManager 支持需要 `dnsmasq` 和 `nmcli`。
:::

`sudo yerd uninstall` 在完全移除 yerd 的过程中会撤销这三项（它运行同样的 `unelevate`），参见[卸载](./uninstall)。从信任存储中移除 CA 时，`yerd-helper` 会先确认匹配的证书是 Yerd 自己的（Subject CN 为 `Yerd Local CA`），否则拒绝执行，因此错误的指纹不会删除无关的受信任根证书。

## 更改 TLD {#changing-the-tld}

`yerd tld` 更改 Yerd 提供站点所用的 TLD。与 `elevate` 一样，它必须使用 `sudo` 运行：它通过 `yerd-helper` 为新 TLD 安装解析器并移除旧的解析器，然后让守护进程保存新 TLD 并以它重启。

| 命令 | 说明 |
| --- | --- |
| `sudo yerd tld set <NAME>` | 在 `*.<NAME>` 上提供站点，而不是当前的 TLD。 |
| `sudo yerd tld reset` | 恢复为默认的 `.test` TLD。 |

```sh
sudo yerd tld set yerd    # serve sites on *.yerd
sudo yerd tld reset       # back to *.test
```

`<NAME>` 必须是单个标签，并且不能是公共 TLD（任何 ICANN TLD，例如 `com` 或 `dev`）、`local`、`localhost`、`onion`、`invalid`、`123` 或 `0x1f` 这样的数字（浏览器会把这类名称当作 IP 地址），也不能是 `xn--`（Punycode）标签。如果某个步骤失败，Yerd 会回滚之前的步骤，让旧 TLD 保持不变。如果无法确认回滚或最后的重启，命令会以 `74` 退出：运行 `yerd doctor` 查看需要修复的内容。同一时间只运行一个变更，Ctrl-C 或关闭终端都不会把变更中断在半途。项目 URL 和其他设备不会被更新；参见[更改 TLD](../../guide/dns#changing-the-tld)。

| 退出码 | 含义 |
| --- | --- |
| `0` | TLD 已更改，守护进程已以它重启，包括另一次运行已经把守护进程切换到该 TLD 之后某个步骤失败的情况。 |
| `1` | 变更被拒绝（包括另一个 TLD 变更正在运行时），或者变更失败且没有任何更改或已回滚。 |
| `2` | 名称不是有效的 TLD。 |
| `69` | 无法连接守护进程，或无法读取其 DNS 健康状况。没有做任何更改。 |
| `74` | 找不到 `yerd-helper` 二进制文件，或无法获取 TLD 变更锁（没有做任何更改）；或者结果需要检查：变更已保存但无法确认重启、结果未知，或回滚未完成。请运行 `yerd doctor`。 |
| `77` | 未以 root 运行。 |

[提权与权限指南](../../guide/elevation)详细解释了安全模型和 `yerd-helper` 边界。
