# 出站代理 {#outbound-proxy}

在企业网络中，访问互联网的流量通常必须经过 HTTP 代理。Yerd 自己会发起出站请求（下载 PHP、Node、pnpm、Bun、Composer、服务引擎、cloudflared、ngrok 和 zrok，检查更新，创建站点），并且可以让所有这些请求都经过代理。

## 模式 {#modes}

| 模式 | Yerd 的行为 |
| --- | --- |
| **自动检测**（默认） | 自动检测代理（见下文）。 |
| **手动设置代理** | 使用你输入的代理 URL。 |
| **无代理** | 直接连接，并忽略所有代理环境变量。 |

在桌面应用的**设置 › 网络**中，或通过 CLI 切换模式：

```sh
yerd network proxy status                          # mode, proxy in use, where it came from
yerd network proxy set http://proxy.corp:3128      # manual proxy for HTTP and HTTPS
yerd network proxy set http://a:3128 --https http://b:3129 --no-proxy corp.com,10.0.0.0/8
yerd network proxy system                          # back to automatic detection
yerd network proxy off                             # direct connections only
yerd network proxy test                            # fetch Yerd's release manifest through the proxy
```

## 自动检测模式如何检测代理 {#how-system-mode-detects-the-proxy}

Yerd 按顺序检查以下来源，并使用第一个指定了代理的来源：

1. **守护进程自身的环境**：`http_proxy`、`https_proxy`、`all_proxy` 和 `no_proxy`，小写或大写均可（小写优先）。`all_proxy` 只用于补充未另行设置的协议。
2. **操作系统的设置**：macOS 的**系统设置 › 网络 › 代理**（Web 代理和安全 Web 代理，以及绕过列表），或 Linux 上的 GNOME 代理设置（`gsettings org.gnome.system.proxy`）。
3. **你的登录 shell**：shell 启动文件（`~/.zshrc`、`~/.bashrc`、`~/.config/fish/config.fish` 等）导出的 `*_proxy` 变量。

最终采用的来源会显示在 `yerd network proxy status` 和网络卡片中，例如 `http://proxy.corp:8080 (macOS System Settings)`。

环境变量和操作系统设置最多每分钟重新读取一次，因此 VPN 切换系统代理后，大约一分钟内就会生效。登录 shell 只在 Yerd 启动、你保存网络设置以及运行连接测试时读取。

::: tip 修改了 shell 中导出的代理变量？
在 shell 启动文件中编辑代理变量后，请在网络卡片中点击**测试连接**（或运行 `yerd network proxy test`），或者重启 Yerd，让它重新读取这些变量。
:::

不会读取 KDE 的代理设置；请改为手动设置代理。

## 哪些流量经过代理 {#what-goes-through-the-proxy}

- 守护进程发起的每一次下载和更新检查：PHP（包括旧版构建和扩展）、Node、pnpm、Bun、Composer、服务引擎（包括从 MongoDB 自己的服务器和数据源获取的 MongoDB 和 `mongosh`、从 ClickHouse 的 GitHub 发行版获取的 ClickHouse：`api.github.com`、`github.com` 和 `release-assets.githubusercontent.com`，以及从 Elastic 获取的 Elasticsearch：`artifacts-api.elastic.co` 和 `artifacts.elastic.co`）、cloudflared、ngrok、zrok、WordPress 版本列表、Yerd 自身的更新，以及命名隧道背后的 Cloudflare API 调用。
- 守护进程在创建站点或安装工具时运行的工具：Composer、Laravel 安装器、WP-CLI、npm、pnpm、Bun 和 git 会获得 `HTTP_PROXY`、`HTTPS_PROXY`、`NO_PROXY`（大小写两种形式）以及 `NODE_USE_ENV_PROXY=1`。
- Yerd bin 目录中的命令（`php`、`composer`、`laravel`、`wp`、`node`、`npm`、`npx`、`pnpm`、`pnpx`、`bun`、`bunx`、`ngrok`、`zrok2` 和 `mongosh`），在你自己运行它们时。Yerd 会把解析出的代理写入数据目录中的 `network.env`，这些命令会自动填入它，**但仅限你的 shell 没有指定自己的代理时**。如果你的环境中设置了 `http_proxy`、`https_proxy` 或 `all_proxy` 中的任何一个（大小写均可），Yerd 不会添加任何内容，以你的设置为准。如果你只设置了 `no_proxy`，Yerd 仍会添加它的代理，并把 `no_proxy` 和 `NO_PROXY` 都设为你的条目加上它自己的条目（回环地址和 `.test`），因此你的绕过列表会被保留。

通过代理运行 ngrok 代理程序是 ngrok 的付费功能：在免费套餐中，一旦 Yerd 填入代理，`ngrok` 就会拒绝启动（`ERR_NGROK_9009`）。免费套餐需要直接连接 ngrok：请在允许 ngrok 不经代理出站的网络上，把代理模式设为无代理。在 shell 中设置自己的代理变量也无济于事，因为 ngrok 仍然会经过代理。

你的站点自身的 PHP 代码（你正在开发的应用发出的请求）不受影响。

## 绕过列表 {#bypass-list}

有些主机始终直接访问：`localhost`、`127.0.0.1`、`127.0.0.0/8`、`::1`，以及 Yerd TLD（`.test`）下的每个站点。你自己的绕过条目会添加到这些条目中，同时还会加入检测到的来源中的条目（例如 macOS 的“忽略这些主机与域的代理设置”列表）。

条目会规范化为 curl、Node 和 Composer 都能理解的形式：

| 你输入的 | Yerd 使用的 |
| --- | --- |
| `corp.com` | `corp.com`（该域名及其所有子域名） |
| `*.corp.com` | `.corp.com`（该域名及其所有子域名） |
| `.corp.com` | `.corp.com`（保持原样） |
| `intranet` | `intranet` |
| `169.254/16` | `169.254.0.0/16` |
| `host.corp:8080` | `host.corp`（端口会被去掉） |

macOS 的**排除简单主机名**复选框不会生效；如有需要，请把这些名称添加到绕过列表中。

## 凭据 {#credentials}

使用 **Basic** 认证的代理，可以把用户名和密码放在 URL 中：

```sh
yerd network proxy set http://alice:s3cret@proxy.corp:3128
```

密码中的特殊字符需要进行百分号编码（`@` 编码为 `%40`，`:` 编码为 `%3A`，`/` 编码为 `%2F`）。URL 保存在 `yerd.toml` 中，Yerd 写入该文件时只允许你的用户读取。在其他所有地方（`status`、桌面应用、日志、错误消息），密码都显示为 `***`。

在应用中编辑设置时，密码字段会一直显示 `***`；不更改主机就保存时，会保留已存储的密码。如果你更改了协议、用户名、主机或端口，请重新输入密码。

不会读取 macOS 系统设置（保存在钥匙串中）和 GNOME 中的凭据。如果你的代理需要密码，请使用手动设置代理模式。

## PAC 文件、NTLM 和 Kerberos {#pac-files-ntlm-and-kerberos}

Yerd 不会执行代理自动配置（PAC）脚本或 WPAD，也不支持 NTLM、Kerberos 或 Negotiate 认证。在这些环境中，请运行一个支持它们的小型本地代理，并让 Yerd 指向它：

- [px](https://github.com/genotrance/px) 支持 PAC 和 NTLM/Kerberos，默认监听 `127.0.0.1:3128`。
- [cntlm](https://cntlm.sourceforge.net/) 支持 NTLM。

```sh
yerd network proxy set http://127.0.0.1:3128
```

当自动检测模式发现了 PAC 脚本或 WPAD，但没有固定的代理时，`yerd doctor` 会报告 `OutboundProxyPacUnsupported`。

不支持 SOCKS 代理。

## 企业证书 {#corporate-certificates}

许多企业代理会用自己的根证书检查 HTTPS 流量。Yerd 信任操作系统所信任的证书，因此只要 IT 部门已把该根证书安装到系统存储中，通过代理的下载无需额外设置即可正常工作。

## Cloudflare 隧道 {#cloudflare-tunnels}

使用 `yerd tunnel` 共享站点时会用到 cloudflared，而它与 Cloudflare 边缘网络的连接从不经过 HTTP 代理，因此隧道需要直接的出站访问。cloudflared 的管理命令（`tunnel login`、`tunnel create`、`tunnel route`）目前也还不会获得代理设置。下载 cloudflared 以及 Yerd 自己发起的 Cloudflare API 查询则会使用代理。

## 故障排除 {#troubleshooting}

- `yerd network proxy test` 会重新检测代理，并通过它获取 Yerd 的发布清单，打印 HTTP 状态和所走的路由。失败时以状态码 1 退出。
- 当正在使用的代理不接受连接时，`yerd doctor` 会发出 `OutboundProxyUnreachable` 警告。
- 如果检测到的代理有误，`yerd network proxy off` 会立即关闭该功能。
