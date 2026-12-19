# 共享站点 {#sharing-sites}

Yerd 可以通过安全的 HTTPS URL **将本地站点发布到公网**，让你无需部署任何东西，就能直接在自己的电脑上分享开发中的成果、测试 Webhook 或进行演示。它通过隧道提供商实现：[Cloudflare Tunnel](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/)（`cloudflared`）、[ngrok](https://ngrok.com) 或 [zrok](https://zrok.io)。所有连接都是**仅出站**的：无需入站端口，无需配置路由器，也无需 `sudo`，这与 Yerd 无需 root 的设计相符。

共享需要主动启用，并且按站点设置。在你明确共享某个站点之前，它绝不会被公网访问到。一个站点可以**同时通过多个提供商**共享：每个共享都有各自的公开 URL，停止其中一个不会影响其他共享。

Cloudflare 有两种方式，你可以任选其一：

- **快速共享**：一键即可获得一个随机的 `https://<name>.trycloudflare.com` URL。无需 Cloudflare 账号，无需配置，什么都不用设置。最适合快速演示或一次性的 Webhook 测试。
- **命名隧道**：在**你自己的** Cloudflare 托管域名上使用固定主机名（例如 `app.example.com`），由你账号下的一条隧道提供支持。最适合需要固定 URL 的场景。

::: warning 任何拿到 URL 的人都能访问你的站点
共享会原样提供你的本地站点。隧道运行期间，除非你[设置了共享密码](#password-protection)，否则任何拿到 URL 的人都能打开它。用完后请停止隧道。快速隧道的 URL 无法猜到，但它是公开的；命名主机名则由你自己决定。
:::

## 共享之前 {#before-you-share}

每个提供商都运行各自的代理程序，一个共享只需要它所用提供商的那一个：

| 提供商 | 可执行文件 | 所需账号 |
| --- | --- | --- |
| Cloudflare | `cloudflared`（2023.3.0 或更新版本） | 快捷链接无需账号；使用[自有域名](#named-tunnels)需要 Cloudflare 账号 |
| ngrok | `ngrok`（使用静态域名需要 3.16.0 或更新版本） | 一个 ngrok authtoken |
| zrok | `zrok2`（zrok v2） | 一个 zrok 账号令牌，仅在为本机启用时使用一次 |

这三者都是受管理的[开发工具](./tooling)：Yerd 会**按需下载**它们（官方构建，经校验和验证）到 `{data}/tools/`，不随 Yerd 捆绑，也不会改动你的系统。如果 `PATH` 中已经有一份，Yerd 会检测到并使用它；一旦你安装了 Yerd 自己的副本，则优先使用 Yerd 的副本。

```sh
yerd install tool cloudflared
yerd install tool ngrok
yerd install tool zrok
```

已安装的工具也会作为命令放在 `{data}/bin` 中，因此运行 `yerd path install` 后它们就在你的 `PATH` 里。更新会像其他工具一样显示在**开发工具**中（在 CLI 中重新运行 `yerd install tool <name>` 即可更新）。如果某个工具正被一个运行中的共享使用，则会拒绝卸载它。

在桌面应用中，可以在**开发工具**中安装、更新和卸载它们。**共享**页面的[提供商](#tunnel-providers)面板会显示每个提供商使用的可执行文件（**由 Yerd 管理**或**在 PATH 中找到**），缺失时显示**打开开发工具**，有可用更新时显示**更新**。

## 隧道提供商 {#tunnel-providers}

Yerd 通过三个隧道提供商共享：Cloudflare、[ngrok](https://ngrok.com) 和 [zrok](https://zrok.io)。每个提供商都有自己的账号和 URL。在**共享**页面上，点击**提供商**会打开**隧道提供商**面板：左侧列出各提供商及其状态，右侧是所选提供商的设置，列表下方是**新共享的默认提供商**。

| 状态 | 含义 |
| --- | --- |
| **已就绪** | 该提供商可以共享。 |
| **需要配置** | 可执行文件已就位，但账号步骤尚未完成（ngrok：未保存 authtoken；zrok：本机尚未启用）。 |
| **未安装** | 未找到可执行文件。请在**开发工具**中安装（或运行 `yerd install tool ngrok` / `yerd install tool zrok`）。 |

每个设置面板顶部都会显示正在使用的可执行文件（见[共享之前](#before-you-share)），并提供**重新检查**，供你安装后使用。

在 CLI 中，`yerd tunnel providers` 会打印同样的概览。

### Cloudflare {#cloudflare}

Cloudflare 设置面板显示 `cloudflared` 可执行文件，用于连接你的 Cloudflare 账号，以及为你的域名创建、重启或移除隧道（见[命名隧道](#named-tunnels)）。快捷链接无需账号，因此只要安装了 `cloudflared`，Cloudflare 就已就绪。

卸载 `cloudflared` 会保留你的 Cloudflare 登录状态和隧道。

<ThemedImage light="/images/share-setup-light.webp" dark="/images/share-setup-dark.webp" alt="提供商面板中的 Cloudflare 部分：已安装由 Yerd 管理的 cloudflared，已连接 Cloudflare 账号，域名隧道正在为两个站点提供服务" />

### ngrok {#ngrok}

1. 在**开发工具**中安装 ngrok。
2. 从 [dashboard.ngrok.com](https://dashboard.ngrok.com) 复制你的 authtoken，粘贴到**身份验证令牌**字段中，然后点击**保存**。
3. 可以选择填写你的**静态域名**（免费套餐包含一个），例如 `name.ngrok-free.app`。粘贴时带上的 `https://` 和末尾的 `/` 会被去掉。留空则使用 ngrok 分配给你账号的地址（免费套餐中是一个固定的开发域名，每次共享都不会变）。

authtoken 存储在 Yerd 的[配置文件](../reference/configuration#tunnel)中（只有你的用户可以读取），并以 `NGROK_AUTHTOKEN` 的形式传给 ngrok。它永远不会写入你的 shell 配置文件或 ngrok 自己的配置，Yerd 也只会以掩码形式显示它（`2fXk••••••••Qa`）。**替换**会更换令牌，**移除令牌**会删除它。ngrok 会在共享启动时才检查令牌，因此在那之前，即使令牌输错了也会显示为**已就绪**。

<ThemedImage light="/images/share-providers-ngrok-light.webp" dark="/images/share-providers-ngrok-dark.webp" alt="提供商面板中的 ngrok 部分：由 Yerd 管理的 ngrok 3.39.13，以掩码显示的已保存 authtoken，以及静态域名 acme-demo.ngrok-free.app" />

```sh
pbpaste | yerd tunnel ngrok token          # read the token from stdin
yerd tunnel ngrok domain name.ngrok-free.app
yerd tunnel ngrok token --clear
```

### zrok {#zrok}

zrok 需要用 zrok 账号令牌为每台设备启用一次：

1. 在**开发工具**中安装 zrok。
2. 从 [zrok.io](https://zrok.io) 复制你的账号令牌，粘贴到**为此设备启用**中，然后点击**启用**。

Yerd 在数据目录下**它自己的 zrok 环境**（`{data}/tunnel/zrok`）中运行 `zrok2 enable`，因此永远不会改动你自己的 `~/.zrok2`，你自己启用的 zrok 也不会影响 Yerd。zrok 将账号令牌保存在该环境中；Yerd 不会另存一份。在 `zrok2 enable` 运行期间（几秒钟），令牌通过命令行传递，因此同一台电脑上的其他用户可能会在进程列表中短暂看到它。

**停用**会运行 `zrok2 disable`，将本机从你的 zrok 账号中解除，之后你可以用任意账号令牌重新启用。如果 zrok 拒绝停用（例如账号令牌已被吊销），本地环境会被保留，并显示错误信息。

<ThemedImage light="/images/share-providers-zrok-light.webp" dark="/images/share-providers-zrok-dark.webp" alt="提供商面板中的 zrok 部分：由 Yerd 管理的 zrok2 2.0.11，本机已启用，并带有停用按钮" />

```sh
pbpaste | yerd tunnel zrok enable
yerd tunnel zrok disable
```

### 默认提供商 {#default-provider}

**新共享的默认提供商**（或 `yerd tunnel default <cloudflare|ngrok|zrok>`）决定新共享在你未另行选择时使用的提供商。初始值为 Cloudflare。

## 快速共享 {#quick-share}

让站点上线的最快方式：

```sh
yerd tunnel share app        # -> https://calm-river-1234.trycloudflare.com
yerd tunnel status           # see live shares, their provider and URLs
yerd tunnel status --qr      # ... with a QR code under each URL, for a phone
yerd tunnel stop app         # take it back offline
```

`share` 使用[默认提供商](#default-provider)（除非你更改过，否则是 Cloudflare）；`--provider cloudflare|ngrok|zrok` 可选择其他提供商。如果提供商尚未就绪，会报错并说明需要配置什么；Yerd 永远不会回退到其他提供商。不带 `--provider` 的 `stop` 会停止该站点的所有共享（其自有域名映射保持不变）；带 `--provider` 时只停止那一个。

`share` 会等到提供商报告共享已上线后再打印 URL。如果无法上线（例如没有网络），共享会被停止，命令失败并给出原因，因此报告为失败的共享之后绝不会意外上线。

快速隧道是**临时的**：

- 每次启动时 URL 都会变化，停止它们或守护进程退出时，它们就会被关闭。守护进程重启时，它们永远不会被恢复。
- 上线之后，如果快速隧道的 `cloudflared` 崩溃，它会自动重启，但 Cloudflare 每次重启都会分配一个**新 URL**。请查看 `yerd tunnel status`（或共享页面）获取当前 URL。
- 它们受 Cloudflare 快速隧道的限制（约 200 个并发请求，且不支持服务器发送事件），因此只适用于开发，不适用于生产流量。

::: tip 看到“Server IP address could not be found”？
这是你电脑的 DNS 解析器的问题，而不是 Yerd 的问题：有些运营商的解析器无法解析新生成的 `*.trycloudflare.com` 名称。将系统 DNS 改为 `1.1.1.1` 或 `8.8.8.8`，URL 就能立即解析。
:::

## 通过 ngrok 共享 {#share-through-ngrok}

```sh
yerd tunnel share app --provider ngrok                 # your static domain, if saved
yerd tunnel share blog --provider ngrok --random-url   # your account's ngrok address
yerd tunnel stop app --provider ngrok
```

- 在**开发工具**中安装 ngrok（或运行 `yerd install tool ngrok`）。`PATH` 中的副本也可以使用，但要使用静态域名，它必须是 **ngrok 3.16.0 或更新版本**（旧版代理程序不认识 `--url` 参数）。
- 在**提供商**面板中保存你的 authtoken（或运行 `yerd tunnel ngrok token`）。
- 保存了[静态域名](#ngrok)后，共享会使用它，除非你选择**账号 URL**（`--random-url`）。同一时间只能有一个共享占用静态域名；当另一个站点的共享正在使用它时，桌面应用会禁用该选项，在 CLI 中则由 ngrok 自己的错误信息告诉你。只有当你账号的地址与已保存的静态域名不同时，`--random-url` 才有用。如果已保存的域名**就是**你账号的开发域名（免费套餐通常如此），`--random-url` 会落到同一个域名上并以同样的方式失败，因此请改用其他提供商或另一个 ngrok 域名来共享第二个站点。
- 没有静态域名或使用 `--random-url` 时，共享会使用 ngrok 分配给你账号的地址。免费套餐中这是一个固定的开发域名，因此每次共享都不会变；`--random-url` 只表示“不使用 Yerd 保存的静态域名”，而不是“给我一个新地址”。
- 免费套餐限制同时运行的代理程序数量，因此第二个 ngrok 共享可能会因 ngrok 自己的错误而失败（例如 `ERR_NGROK_108`）。Yerd 会原样显示该错误。
- ngrok 免费套餐会在浏览器打开你的站点前显示一次性警告页面；Webhook 和 API 客户端不受影响。
- Yerd 的共享会关闭 ngrok 的本地 Web 检查器（端口 4040），因此多个代理程序永远不会争用它。

## 通过 zrok 共享 {#share-through-zrok}

```sh
yerd tunnel share app --provider zrok
yerd tunnel stop app --provider zrok
```

- 先在**开发工具**中安装 zrok 并[为本机启用](#zrok)。在此之前，zrok 共享会被拒绝，并提示你运行 `yerd tunnel zrok enable`。
- 每个 zrok 共享都是公开共享，**每次启动都会获得新 URL**。
- 停止共享会将其从你的 zrok 账号中删除。如果某个共享必须被强制终止（它在五秒内没有响应停止信号），它可能会在 zrok 控制台中残留，直到 zrok 将其过期。
- 有 zrok 共享正在运行时，会拒绝停用 zrok；有共享正在通过 ngrok 或 zrok 运行时，也会拒绝卸载它们。

通过 ngrok 和 zrok 的共享会在守护进程退出时关闭，并且在守护进程再次启动时不会恢复。更改后的[出站代理](./corporate-networks)只对更改之后启动的共享生效；重启共享即可使用新设置。

## Cloudflare 命名隧道（自有域名） {#named-tunnels}

命名隧道会在**你已在 Cloudflare 中管理的域名上，以固定主机名**发布站点。它们需要在浏览器中登录一次你的 Cloudflare 账号。

::: tip 仅限 Cloudflare
只有 Cloudflare 提供命名隧道。ngrok 最接近的对应功能是[静态域名](#ngrok)：每个 ngrok 共享都使用同一个地址，但它位于 ngrok 的域名下（例如 `name.ngrok-free.app`），而不是你自己的域名，并且同一时间只能有一个站点占用它。zrok 共享每次启动都会获得新 URL。
:::

Yerd 使用一条合并的隧道来提供你公开的所有站点（一个进程，一份配置），因此你只需创建一次隧道，之后只需切换哪些站点上线即可。

### 1. 连接你的 Cloudflare 账号 {#_1-connect-your-cloudflare-account}

```sh
yerd tunnel login
```

这会打开浏览器，让你授权 Yerd 访问你的某个 Cloudflare 区域。账号证书存储在守护进程的数据目录中，永远不会离开你的电脑。登录后，Yerd 会解析并显示**已授权域名**（例如 `example.com`），让你知道可以使用哪些主机名。

### 2. 创建隧道 {#_2-create-a-tunnel}

```sh
yerd tunnel create my-tunnel
```

Yerd 同一时间只支持一条命名隧道；创建另一条之前，请先移除现有的。

### 3. 公开站点 {#_3-expose-a-site}

在已授权的域名上为公开主机名创建 DNS 记录，然后将站点映射到该主机名：

```sh
yerd tunnel route my-tunnel app.example.com   # create the proxied DNS record
yerd tunnel set-host app app.example.com      # record the mapping, go live
yerd tunnel list                              # show the tunnel, exposed sites, and domain
```

设置主机名就够了：如果命名隧道尚未运行，守护进程会启动它。添加或移除站点永远不会重启隧道，因此在你更改其他站点时，已公开的站点会保持在线。

要停止公开某个站点：

```sh
yerd tunnel set-host app --clear           # remove the mapping
```

清除**最后一个**主机名会停止命名隧道。

### 保持在线 {#staying-online}

只要至少有一个站点设置了主机名，守护进程就会监管命名隧道：

- **自动重启**。如果 `cloudflared` 退出或与 Cloudflare 断开连接，它会以最长 30 秒的退避间隔重启，并且无论需要多久都会一直重试（包括长达数小时的中断）。不存在放弃重试的状态。
- **启动时恢复**。守护进程启动时，如果有任何站点设置了主机名（并且你已登录且创建了隧道），它会重新启动命名隧道。崩溃的守护进程遗留下来的 `cloudflared` 会先被停止，因此旧的连接器无法继续提供过时的配置。
- **停止**。`yerd tunnel unpublish` 会停止隧道，直到下一次主机名变更或守护进程启动。要让命名隧道在重启后仍保持离线，请清除它的主机名（`set-host <site> --clear`）。`yerd tunnel publish` 会再次启动它（它永远不会重启正在运行的隧道）。

### 隧道状态 {#tunnel-states}

`yerd tunnel status` 和共享页面报告的是真实的边缘节点连接状况，而不仅仅是进程是否存在：

| 状态 | 含义 |
| --- | --- |
| `connecting` | `cloudflared` 正在启动，尚未连接到 Cloudflare 边缘节点。 |
| `online` | 已连接到边缘节点并正在处理请求。 |
| `reconnecting` | 曾经在线，但与边缘节点的连接已断开；`cloudflared` 正在恢复。 |
| `failed` | 进程已退出或从未连接成功。显示为 `failed, retrying`，因为它会在退避间隔后重启。完全无法启动的快速共享则会被移除，并以错误形式报告。 |

出现问题时，`cloudflared` 最近的一条错误会显示在隧道下方（在 CLI 中显示为 `error:` 行）。

## 在桌面应用中 {#in-the-desktop-app}

[桌面应用](./desktop-app)的侧边栏中有一个**共享**页面（也可以通过命令面板打开）。有站点被共享时，侧边栏项会显示数量。

- 顶部的**提供商**卡片显示每个提供商的状态（Cloudflare **已连接**、ngrok **令牌已保存**、zrok **已启用**，或**未安装** / **未配置**）；**管理**会打开提供商面板。
- 卡片下方的**共享**列出每个共享，包括提供商图标、站点、提供商和类型（Cloudflare **快捷链接**或**自有域名**，ngrok **预留域名**或**账号 URL**，zrok **公开共享**）、一个状态圆点及其公开地址。**全部 / Cloudflare / ngrok / zrok** 筛选器可以缩小列表范围。窗口较窄时，列表变为表格（站点、提供商、公开 URL 和状态），共享详情在抽屉中打开。

  <ThemedImage light="/images/share-light.webp" dark="/images/share-dark.webp" alt="共享页面，显示 Cloudflare、ngrok 和 zrok 提供商卡片、全部 / Cloudflare / ngrok / zrok 筛选器，以及一个选中的受密码保护的 Cloudflare 快捷链接，该站点同时也通过 ngrok 共享" />

- 选择一个共享会显示其详情：提供商徽标；带有**复制**、**打开**和二维码按钮的**公开 URL**（二维码按钮会显示可用手机扫描的二维码，共享失败时隐藏）；一个**提供商** / **本地站点** / **状态**信息栏，显示共享状态（正在连接、运行中、正在重新连接、连接失败，正在重试）、最近的错误和正在使用的可执行文件；“**{site} 还通过以下方式共享**”下列出该站点的其他共享（每个都带有**打开**），以及针对尚未用于共享该站点的提供商的“同时通过 {provider} 共享”；任何[预检警告](#preflight-warnings)以琥珀色显示；还有关于 Cloudflare 快捷链接限制或 ngrok 浏览器警告页的说明。按站点的共享有**停止共享**；域名共享有**从域名移除**，当有站点已公开但根本没有隧道在运行时（例如运行 `yerd tunnel unpublish` 之后）还有**启动隧道**，隧道失败时则有**重启隧道**。失败的隧道本来就会自行重试；重启它可以用上新安装的 `cloudflared`。其他已公开的站点永远不会被中断。
- 钥匙按钮用于设置或移除共享的[共享密码](#password-protection)。受保护的共享会在列表中显示钥匙图标。
- **共享站点**会打开一个对话框：选择站点，选择**提供商**（默认提供商已预先选中；尚未就绪的提供商会提供“配置 {provider}”，点击后打开提供商面板并定位到该提供商），然后选择 URL。对于已保存静态域名的 ngrok，选择**静态域名**或**账号 URL**。如果该站点已通过其他提供商共享，会有提示说明新共享将增加第二个公开 URL。对于 Cloudflare，选择**快捷链接**或**自有域名**。使用自有域名时，**公开主机名**会预先填入 `{site}.{your-domain}`，并且必须保持在该域名下；在 Yerd 获知你的已授权域名之前，该字段保持为空，**共享**按钮也保持禁用。共享会创建 DNS 记录，守护进程会启动隧道。移除最后一个站点后，隧道会再次关闭。

  <ThemedImage light="/images/share-new-light.webp" dark="/images/share-new-dark.webp" alt="共享站点对话框正在通过 ngrok 共享 portal，显示 Cloudflare、ngrok 和 zrok 提供商卡片，并选中了静态域名选项" />

- **提供商**会打开[隧道提供商](#tunnel-providers)面板。其中的 Cloudflare 部分包含其余功能：正在使用哪个 `cloudflared`（附带指向开发工具的链接，用于安装或更新它）、连接你的 Cloudflare 账号，以及为你的域名创建、启动或移除隧道。ngrok 和 zrok 部分用于配置这两个提供商，**新共享的默认提供商**用于选择默认提供商。如果在浏览器中完成授权之前关闭连接对话框，登录会被取消。
- [站点页面](./sites)上每个站点的 `⋯` 菜单中也有一个“**公开共享…**”快捷方式，可以直接跳转到共享该站点，而无需先进入共享页面：

  <ThemedImage light="/images/share-site-light.webp" dark="/images/share-site-dark.webp" alt="站点页面上站点详情面板的 ··· 菜单，其中公开共享…已高亮显示" />

## 请求如何到达你的站点 {#how-requests-reach-your-site}

无论使用哪个提供商，每条隧道都连接到守护进程内一个专用的、仅限回环地址的监听器，而不是提供 `.test` 流量的端口，因此在共享期间更改端口重定向或[提权](./elevation)不会破坏隧道。该监听器会查找**公开**主机名，找到它所属的站点，并通过与本地请求相同的处理流程提供服务（代理规则、静态文件、路由规则、PHP）。Cloudflare、ngrok 和 zrok 都会原样转发公开主机名，因此同一个站点及其[共享密码](#password-protection)在每个提供商上都适用。未映射到任何站点的公开主机名会得到 `404`。

对你的应用来说，经过隧道的请求是这样的：

- `HTTP_HOST` 和 `SERVER_NAME` 是**公开**主机名（例如 `app.example.com` 或 `calm-river-1234.trycloudflare.com`），绝不会是 `.test` 名称，因此应用生成的 URL 会指向公开地址。
- `HTTPS=on` 且 `SERVER_PORT=443`，因为访问者在提供商的边缘节点使用 HTTPS。不会有 HTTP 到 HTTPS 的重定向，框架也无需配置 `TrustProxies` 就能得到正确的主机和协议。
- 对每个访问者来说，`REMOTE_ADDR` 都是 `127.0.0.1`。

::: danger 仅限本机的工具会被公开
由于每个经过隧道的访问者看起来都来自 `127.0.0.1`，应用中任何只对本地请求启用的功能（Laravel Debugbar、Telescope、Clockwork、Symfony 的性能分析器、按 IP 限制的管理页面）都会被任何拿到共享 URL 的人看到。站点共享期间，请禁用这些工具（或设置[共享密码](#password-protection)）。
:::

### Laravel {#laravel}

Laravel 站点大多可以直接通过共享访问：Yerd 会把公开主机、`HTTPS=on` 和端口 443 交给它，因此无需设置 `TrustProxies`，`url()`、`route()`、重定向和 `asset()` 都会指向公开地址，Livewire、Inertia 和普通表单也能继续工作。不过，有几件事需要事先注意。

::: warning 构建 Vite 资源
Vite 开发服务器（`npm run dev`）运行在你电脑上的 `localhost:5173`，访问者无法通过共享访问它，因此页面加载时会缺少 CSS 和 JS。共享前请停止开发服务器并运行 `npm run build`，修改前端代码后也要重新构建。共享启动时，如果开发服务器正在运行（Web 根目录中有 `hot` 文件），或者 Laravel 站点有 Vite 配置但没有生产构建（缺少 `public/build/manifest.json`），Yerd 会发出警告。页面没有使用 `@vite` 的站点（例如新应用的欢迎页）可以忽略第二条警告。
:::

::: warning 不要将 SESSION_DOMAIN 固定为 .test
如果 `.env` 将 `SESSION_DOMAIN` 设为 `.app.test`，浏览器会在公开主机名上拒绝会话 Cookie，导致登录和受 CSRF 保护的表单失败。共享期间请取消设置它，或将其设为 `null`。共享启动时，Yerd 会就此发出警告。
:::

::: info 读取 APP_URL 的内容仍会指向 .test
任何根据 `APP_URL` 而非当前请求构建 URL 的内容都会继续使用 `.test` 地址：队列邮件和通知中的链接、计划任务和 `artisan` 命令、`public` 磁盘上的 `Storage::url()`、你设置的 `ASSET_URL`，以及在队列中生成的签名 URL。测试这些内容时，请将 `APP_URL`（以及 `ASSET_URL`，如果使用了的话）设为共享的 URL，测试完再改回来。
:::

::: info WebSocket 和 SPA 认证需要单独配置
Laravel Reverb 和其他 WebSocket 服务器不会经过共享传输：Echo 会连接到构建进 JS 包中的主机（例如 `VITE_REVERB_HOST`），因此实时功能只能在本地使用。Sanctum 基于 Cookie 的 SPA 认证需要将共享的主机名加入 `SANCTUM_STATEFUL_DOMAINS`。
:::

::: info 仅限本地的工具会被公开
Debugbar、Telescope、Horizon 的本地访问限制、Clockwork 以及按 IP 限制的页面都会把每个经过隧道的访问者当作 `127.0.0.1`（见上面的警告）。站点共享期间，请关闭它们或设置[共享密码](#password-protection)。共享受密码保护期间，应用自己的 Basic 或 Bearer 令牌认证将收不到 `Authorization` 头。
:::

### WordPress {#wordpress}

WordPress 根据其存储的 `home` 和 `siteurl` 选项构建链接，因此一个以 `https://app.test` 安装的站点通常会把公网访问者重定向回 `.test`。对于发往 WordPress 站点的隧道请求，Yerd 会注入一个小型 `auto_prepend_file` 脚本，仅针对该请求将 `home` 和 `siteurl` 中的主机替换为公开主机（保留每个 URL 的路径）。本地 `.test` 请求不受影响，站点文件也不会有任何改动。

这种覆盖方式的限制：

- **不会向数据库写入任何内容**。通过隧道保存 WordPress 的**设置 › 常规**时，仍会保留已存储的本地 URL，因此之后站点在 `.test` 上照常工作。已存储在文章内容中的绝对 URL（图片、链接）不会被改写，仍然指向 `.test`。
- **与 `auto_prepend_file` 的相互影响**。该覆盖以每个请求的 `PHP_VALUE` 形式传给 PHP-FPM，而 FPM 会将其保留在处理该请求的工作进程上。在该工作进程被回收之前，它可能会覆盖你在自己的 `php.ini` 中为同一工作进程上后续请求设置的 `auto_prepend_file`（该脚本本身在非隧道请求中不做任何事）。站点级 `.user.ini` 中的 `auto_prepend_file`（例如来自安全插件）则优先生效，在这种情况下公开 URL 覆盖不会生效。[WordPress 一键登录](./sites#wordpress-one-click-admin-login)使用相同的机制，也有同样的特性。

## 密码保护 {#password-protection}

任何共享的站点都可以要求输入密码。访问者会收到浏览器的提示（HTTP 基本认证）；只要密码正确，**任何用户名**都可以。

```sh
yerd tunnel password app 's3cret'   # protect app on every tunnel
yerd tunnel password app --clear    # remove it
```

- 密码对该站点的所有共享（快速、命名、ngrok 和 zrok）都生效，并在下一个请求时生效，无需重启任何东西。
- 本地 `.test` 访问永远不会要求输入密码。
- Yerd 自己检查密码，并在请求到达 PHP 之前去掉 `Authorization` 头。共享受保护期间，应用永远不会从隧道请求中收到 `Authorization` 头，因此应用自己的 Basic 或 Bearer 令牌认证（例如 API）无法通过该共享使用。
- 密码以明文形式存储在权限为 `0600` 的[配置文件](../reference/configuration#tunnel)中，永远不会回传给 CLI 或桌面应用。请把它当作开发共享的轻量门禁，而不是生产环境的认证。它不会限制尝试频率。
- 密码保护下返回的响应不会进入 Cloudflare 的共享缓存：Yerd 会将它们标记为 `Cache-Control: private`（去掉 `public` 和 `s-maxage`），并移除 `CDN-Cache-Control` 一类的响应头，因为边缘缓存不会以密码作为缓存键。浏览器仍会按照应用或[响应头](../reference/cli/headers)的设置进行缓存。共享未加密码期间被边缘节点缓存的页面在过期之前仍可能被返回，因此请在共享任何被应用标记为可公开缓存的内容之前设置密码。

## 预检警告 {#preflight-warnings}

共享启动时（`share`、`set-host`、`publish`，或守护进程恢复命名隧道时），Yerd 会检查站点是否存在会让公网访问者出错的配置，并显示警告：在 CLI 的共享和状态输出中显示为 `warning:` 行，在桌面应用中则在共享启动时以通知形式显示，并在共享详情中以琥珀色显示。警告永远不会阻止共享。

- **Vite 开发服务器正在运行**。Web 根目录中有 `hot` 文件，因此访问者的浏览器会尝试从他们自己电脑上的 `localhost` 加载资源。共享前请停止 `npm run dev` 并运行 `npm run build`。
- **没有 Vite 生产构建**。一个 Laravel 站点（有 `artisan` 文件）有 `vite.config.*`，但没有 `public/build/manifest.json`。用 `@vite` 加载资源的页面会缺少 CSS 和 JS，因此共享前请运行 `npm run build`。
- **`SESSION_DOMAIN` 固定为本地顶级域名**。如果 `.env` 将 `SESSION_DOMAIN` 设为 `.app.test`（或你的顶级域名下的任何值），会话 Cookie 会在公开主机名上被拒绝，导致登录失败。共享期间请取消设置它，或将其设为 `null`。

警告只在共享启动时计算一次。修复原因后，警告会在下次启动共享时消失（停止后重新共享，或重新设置主机名）。

## 移除命名隧道 {#removing-a-named-tunnel}

```sh
yerd tunnel delete my-tunnel
```

这会停止隧道，从你的 Cloudflare 账号中删除它，移除其本地凭据，并清除已公开站点的映射，让一切恢复干净。你用 `set-host`/`route` 创建的 **DNS 记录**并*不会*被移除；如果不再需要，请在 Cloudflare 控制台中删除它们。

## 安全保障 {#how-it-stays-safe}

- 每个隧道代理程序都以守护进程用户身份**无特权**运行。共享永远不会调用特权辅助程序，也永远不会打开公开的监听端口：隧道向外拨出连接，它所连接的源监听器只绑定在 `127.0.0.1` 上。
- 账号证书和每条隧道的凭据存放在守护进程所有、权限为 `0700` 的目录中；桌面应用永远不会读取它们。
- 在你要求之前不会共享任何内容，快速隧道、ngrok 和 zrok 共享会在守护进程关闭时被关闭。
- ngrok authtoken 只以 `NGROK_AUTHTOKEN` 的形式交给 ngrok，绝不出现在其命令行中，并且 Yerd 使用自己的配置文件运行 ngrok，因此永远不会读取你的 `ngrok.yml`。如果 ngrok 在错误信息中回显了令牌，当共享失败、崩溃或停止时，Yerd 会在报告的错误和共享日志中将其替换为 `***`。回显令牌后仍在运行的共享（例如令牌被吊销之后）会把令牌保留在日志中（只有你的用户可以读取），直到共享停止。

## 命令参考 {#command-reference}

每个命令和参数的说明见 [`yerd tunnel` CLI 参考](../reference/cli/tunnel)。持久化的映射位于[配置文件](../reference/configuration#tunnel)的 `[tunnel]` 部分。
