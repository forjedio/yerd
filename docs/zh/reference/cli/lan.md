# 局域网共享 <Badge type="warning" text="测试版" /> {#lan-sharing}

::: info 测试版功能
局域网共享是新功能，仍在完善中。如果遇到问题，请[在 GitHub 上报告](https://github.com/forjedio/yerd/issues/new)，并附上你的操作系统、`yerd lan status` 的输出以及你预期的结果。
:::

默认情况下，Yerd 只向运行它的那台机器提供 `.test` 站点：每个监听器都绑定 `127.0.0.1`。`yerd lan` 可以选择通过相同的 80/443 端口，把站点开放给**本地网络中的其他设备**（手机、平板、另一台笔记本电脑），`yerd remote-setup` 则为设备进行配置，使其信任 Yerd 的 CA 并能解析 `.test`。

::: warning 这会把你的开发站点暴露到网络上
局域网共享会把 Web 代理和 DNS 应答器绑定到 `0.0.0.0`，因此任何能路由到你机器的设备都能访问你的站点（受对端过滤器和主机防火墙限制）。它需要选择启用，默认关闭。用完后请用 `yerd lan disable` 关闭它。不要在不受信任的网络上启用它。
:::

## 命令 {#commands}

| 命令 | 说明 |
| --- | --- |
| `yerd lan enable` | 把 `.test` 站点开放给局域网，然后重启守护进程以重新绑定。 |
| `yerd lan disable` | 恢复为仅回环访问，然后重启守护进程。 |
| `yerd lan status` | 显示配置状态与实际生效状态、局域网 IP、已开放的站点（每个附带二维码）以及下一步操作。 |
| `yerd lan open <site>` | 在独立端口上以 `http://<lan-ip>:<port>` 提供单个站点，并打印二维码。 |
| `yerd lan close <site>` | 停止在独立端口上提供该站点，并释放该端口。 |
| `yerd remote-setup` | 生成一次性命令，用于配置另一台设备。 |

在桌面应用中，**局域网**页面可以完成同样的操作：开启和关闭局域网模式、显示局域网地址、创建远程配置代码，并列出已开放的站点及其二维码。站点的 `···` 菜单中有 **在局域网中打开…**。

## 在独立端口上开放站点 {#opening-a-site-on-its-own-port}

未经[配置](#provisioning-a-device-—-yerd-remote-setup)的手机无法解析 `.test` 名称，也无法信任 Yerd 的 CA，而只是想快速看一眼时，配置往往过于麻烦。`yerd lan open` 改为在你的局域网 IP 上用独立端口提供单个站点，网络中的任何设备都可以通过地址打开它：

```sh
$ yerd lan open shop
shop is open on the LAN at http://192.168.1.42:7400

Scan this on a phone on the same network:
  █▀▀▀▀▀█ ▄▀ ▄ █▀▀▀▀▀█
  …
```

- **每个站点保留自己的端口**。Yerd 在 `7400`-`7599` 中选择第一个空闲端口，并保存到 [`[lan_ports]`](../configuration#lan-ports) 中，因此书签或扫描过的二维码在重启后仍然有效。对已开放的站点运行 `yerd lan open` 会再次打印同一个 URL。
- **只有你开放的站点**会通过这些端口暴露，并且仅在局域网模式开启期间。在局域网模式关闭时开放站点会保存端口，并在 `yerd lan enable` 之后提供服务。与 80/443 一样，私有地址段对端过滤器同样适用。
- **普通 HTTP，无需提权**。在 macOS 和 Linux 上，守护进程都自行绑定该端口，因此没有转发器，也没有 `sudo` 步骤，PHP 在 `REMOTE_ADDR` 中看到的是设备的真实地址。请求保留设备发送的 `Host`（`192.168.1.42:7400`）；应用服务器会收到 `X-Forwarded-Host` 和 `X-Forwarded-Proto: http`，WordPress 则会把局域网 URL 作为其公开 URL。
- **注意应用中的 `.test` URL**。如果站点 `.env` 中的 `APP_URL` 或 `ASSET_URL` 指向 `.test` 主机，由它们构建的链接和资源在设备上将无法加载。Yerd 会打印警告；测试期间请把它们设为局域网 URL，或根据请求构建 URL。
- **Vite 开发服务器仍只在本地**。实时重载和 `@vite` 开发资源指向你机器上的 Vite 服务器，设备无法访问。请先停止开发服务器（`npm run dev`）：它运行时，它的 `hot` 文件会让 `@vite` 继续指向它。然后运行 `npm run build` 以提供构建好的资源。Yerd 在发现 `vite.config.*` 文件时会给出提示。
- **通过 IP 地址访问**。该端口响应 `Host` 为 IP 地址（或站点自己的 `.test` 名称）的请求，并以 `421 Misdirected Request` 拒绝其他任何名称，因此网页无法利用 DNS 重绑定读取该站点。关闭站点也会断开设备与它的已打开连接。

`--json` 会打印站点的端口、URL、是否正在监听以及警告。

## 工作原理 {#how-it-works}

- 局域网模式开启期间，**Web 代理、DNS 应答器以及用 `yerd lan open` 开放的站点端口都绑定 `0.0.0.0`**。对端过滤器会丢弃源地址不是私有地址（RFC 1918、链路本地或回环）的任何连接：这只是缩小影响范围的措施，**不是**身份验证，因此仍建议使用主机防火墙。
- **DNS 按水平分割方式应答**。你自己的机器仍把 `.test` 解析为 `127.0.0.1`；其他局域网设备得到的是你机器的局域网 IP。局域网模式下不提供 IPv6（`AAAA`）。
- **数据库、邮件捕获、调试输出和 IPC 套接字仍只在回环上**。只有 Web、DNS、引导端点以及用 `yerd lan open` 开放的站点端口会离开回环。
- 启用或禁用都会**重启守护进程**（监听套接字的绑定地址在打开时就已固定），因此更改会被实际执行，而不只是保存。

## 端口 80/443 的特权设置 {#privileged-setup-for-ports-80-443}

局域网设备期望使用众所周知的端口。绑定这些端口需要每台机器执行一次特权步骤，与平常使用 Yerd 的机制相同：

- **macOS**：运行 `sudo yerd elevate ports`（如果之前没有运行过）**以及** `sudo yerd elevate lan`。前者安装用于本机访问的回环端口转发器；后者安装局域网端口转发器，把局域网入站的 80/443 转发到你局域网 IP 上的 Yerd。之后可以用 `sudo yerd unelevate lan` 移除它。

  局域网转发器监听 `0.0.0.0:80`/`443`（通配地址，因此它在开机时、网络就绪之前就能加载，并且在局域网 IP 变化后依然有效）。它会丢弃指向回环的连接，以及来自非私有或非局域网地址段（`10/8`、`172.16/12`、`192.168/16`、`169.254/16`）的连接。它转发到你局域网 IP 上的 Yerd，因此在 `yerd lan disable` 之后，局域网连接会被拒绝。如果你在较旧的、基于 `pf` 的 Yerd 中用过局域网访问，升级后请重新运行 `sudo yerd elevate ports`，再运行 `sudo yerd elevate lan`（任一命令都会移除两个旧的 pf 重定向）。
- **Linux**：运行一次 `sudo yerd elevate ports`（它授予 `cap_net_bind_service`，涵盖 `0.0.0.0` 绑定）。没有单独的局域网步骤。

`yerd lan status` 会告诉你这些是否已就绪。

::: info macOS 上的 `REMOTE_ADDR`
macOS 转发器是 TCP 中继，因此对于来自其他设备的请求，PHP 的 `REMOTE_ADDR` 显示的是你 Mac 自己的局域网地址，而不是客户端设备的地址。本机请求不受影响。
:::

## 防火墙 {#firewall}

Yerd 不会配置你的防火墙。请只允许来自局域网子网的以下访问：

| 端口 | 协议 | 用途 |
| --- | --- | --- |
| 80、443 | TCP | Web 代理 |
| 1053 | UDP + TCP | `.test` DNS 应答器（或你配置的 `dns_port`） |
| 7073 | TCP | 远程配置引导（或你配置的 `lan_setup_port`） |
| 7400-7599 | TCP | 用 `yerd lan open` 开放的站点 |

示例（`ufw`，请替换子网）：

```sh
sudo ufw allow from 192.168.1.0/24 to any port 80,443,7073 proto tcp
sudo ufw allow from 192.168.1.0/24 to any port 7400:7599 proto tcp
sudo ufw allow from 192.168.1.0/24 to any port 1053
```

在 macOS 上，应用程序防火墙会询问一次是否允许 `yerdd` 接受传入连接；请允许。

::: info IPv6
Yerd 只绑定 IPv4（`0.0.0.0`）监听器，因此目前没有可以通过 IPv6 访问的内容。只需注意，IPv4 防火墙规则通常不涵盖 IPv6。
:::

## 配置设备：`yerd remote-setup` {#provisioning-a-device-—-yerd-remote-setup}

远程设备要使用你的 `.test` 站点需要两件事：它必须**信任 Yerd 的 CA**（用于 HTTPS），并把 **`.test` 解析**到你的机器。`yerd remote-setup` 会打印一条同时完成这两件事的命令。它只在局域网模式开启时有效。

```sh
$ yerd remote-setup
Run this on the OTHER device (needs sudo, curl, and openssl):

  curl -fsS --retry 3 -o yerd-setup.sh 'http://192.168.1.42:7073/remote-setup?code=…' && [ "$(openssl dgst -sha256 -r yerd-setup.sh | cut -d' ' -f1)" = "<sha256>" ] && sudo bash yerd-setup.sh
```

它只有一行：下载自包含的安装程序，检查其 SHA-256 是否匹配，然后运行它。安装程序内嵌了 Yerd 的 CA，因此不需要再获取其他内容。

::: danger 哈希值是信任锚点，请核对
安装程序通过普通 HTTP 提供，因此它的完整性完全依赖于**屏幕上打印的 SHA-256**。粘贴的命令会根据该哈希值检查下载内容，一旦不匹配，`&&` 链会在 `sudo` 运行之前停止。哈希值通过你的眼睛传递，而不是通过网络传输，这正是它安全的原因。不要把它删掉。该代码只能使用一次，15 分钟后过期。
:::

支持的设备：**macOS** 以及**带有 dnsmasq 或 NetworkManager 的 Linux**。**只使用 systemd-resolved** 的 Linux 机器不受支持（它无法把单个域名转发到自定义端口），请安装 dnsmasq 或使用 NetworkManager。在 Linux 上，CA 会安装到发行版提供的信任锚点目录（Debian/Ubuntu、RHEL/Fedora 或 Arch）中，**并且**安装到桌面用户的 NSS 数据库中，因此 Firefox、Chromium 和 Brave 也会信任它（尽力而为，需要存在来自 `nss` / `libnss3-tools` 的 `certutil`）。

**不支持 Windows 设备**。Windows 没有内置方法把单个域名转发到非标准端口上的域名服务器：它的 NRPT 规则（`Add-DnsClientNrptRule`）接受服务器地址但不接受端口，而 `hosts` 文件无法表示通配符。让 Windows 机器使用 Yerd 需要手动配置本地 DNS 代理（例如 Acrylic），因此没有为它提供引导脚本。

### 在设备上撤销配置 {#undoing-it-on-a-device}

Yerd 无法撤销它不控制的设备上的配置。在每台已配置的设备上，运行安装程序的卸载模式，移除 CA（系统存储和浏览器 NSS 数据库）以及解析器条目：

```sh
sudo bash yerd-setup.sh uninstall
```

## 无界面或常开主机 {#headless-always-on-hosts}

如果你从一台不会一直保持登录的机器上共享，请启用持久的用户会话，让 `yerdd` 保持运行（Linux）：

```sh
sudo loginctl enable-linger "$(whoami)"
```

详细信息参见[守护进程指南](./daemon)。

## 关闭 {#turning-it-off}

```sh
yerd lan disable
```

这会让守护进程重启并恢复为仅回环。在 macOS 上，局域网端口转发器是单独的特权状态：在你运行 `sudo yerd unelevate lan` 之前，`yerd lan status` 会把它标记为残留项。完整的 `yerd uninstall` 也会移除它。
