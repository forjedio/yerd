# 隧道 {#tunnel}

`yerd tunnel` 命令通过隧道提供商将本地站点发布到公共互联网：[Cloudflare Tunnel](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/)（`cloudflared`）、ngrok 或 zrok。连接只有出站方向，无需开放入站端口，也无需 `sudo`。[共享站点指南](../../guide/sharing)介绍了其工作模型、Cloudflare 的两个层级（快速隧道和命名隧道）以及其他提供商；本页是命令参考。

::: info 每个提供商都需要对应的二进制文件
共享需要对应提供商的代理程序：`cloudflared`（2023.3.0 或更高版本）、`ngrok` 或 `zrok2`。Yerd 会使用 `PATH` 中已有的程序，或者由 `yerd install tool cloudflared|ngrok|zrok`（参见[开发工具](./tooling)）将官方构建（经过校验和验证）下载到守护进程的数据目录中；Yerd 不捆绑任何一个。安装后，Yerd 的副本优先于 `PATH` 中的程序。Cloudflare 快速共享无需账号；命名隧道需要执行一次 `yerd tunnel login`，ngrok 需要 authtoken（`yerd tunnel ngrok token`），zrok 需要为本机启用（`yerd tunnel zrok enable`）。
:::

## 命令 {#commands}

| 命令 | 说明 |
| --- | --- |
| `yerd tunnel share <SITE> [--provider P] [--random-url]` | 通过默认提供商或 `P`（`cloudflare`、`ngrok`、`zrok`）共享站点。 |
| `yerd tunnel stop <SITE> [--provider P]` | 停止共享站点（该站点的所有共享，或仅通过 `P` 的共享）。 |
| `yerd tunnel status [--qr]` | 显示正在进行的共享及其提供商，以及 `cloudflared` 的安装状态。`--qr` 会为每个共享 URL 添加二维码。 |
| `yerd tunnel login` | 登录 Cloudflare 账号（会打开浏览器），用于命名隧道。 |
| `yerd tunnel create <NAME>` | 在已登录的账号上创建命名隧道。 |
| `yerd tunnel delete <NAME>` | 删除命名隧道，并在本地忘记它。 |
| `yerd tunnel list` | 列出命名隧道、已公开的站点和授权域名。 |
| `yerd tunnel route <TUNNEL> <HOSTNAME>` | 为主机名创建经过代理的 DNS 记录。 |
| `yerd tunnel set-host <SITE> [HOSTNAME] [--clear]` | 设置或清除站点的公共主机名（必要时启动命名隧道）。 |
| `yerd tunnel password <SITE> [PASSWORD] [--clear]` | 设置或清除站点的共享密码。 |
| `yerd tunnel publish` | 如果命名隧道未运行，则启动它。绝不重启正在运行的隧道。 |
| `yerd tunnel unpublish` | 停止命名隧道，直到下一次更改主机名或守护进程启动。 |
| `yerd tunnel providers` | 显示隧道提供商、其就绪状态和设置。 |
| `yerd tunnel ngrok token [TOKEN] [--clear]` | 保存或清除 ngrok authtoken（省略时从 stdin 读取）。 |
| `yerd tunnel ngrok domain <DOMAIN> \| --clear` | 保存或清除 ngrok 静态域名。 |
| `yerd tunnel zrok enable [TOKEN]` | 为本机启用 zrok（省略令牌时从 stdin 读取）。 |
| `yerd tunnel zrok disable` | 禁用 Yerd 的 zrok 环境。 |
| `yerd tunnel default <cloudflare\|ngrok\|zrok>` | 设置新建共享默认使用的提供商。 |

```sh
yerd install tool cloudflared
yerd tunnel share app
yerd tunnel status
yerd tunnel stop app
```

## 快速隧道 {#quick-tunnels}

### `yerd tunnel share <SITE> [--provider P] [--random-url]` {#yerd-tunnel-share-site-provider-p-random-url}

通过[默认提供商](#yerd-tunnel-default-cloudflare-ngrok-zrok)或 `--provider` 指定的提供商发布 `<SITE>`（`app` 这样的站点名称，或其主机名 `app.test`），并输出 URL 以及任何[预检警告](../../guide/sharing#preflight-warnings)。一个站点可以同时为每个提供商各保有一个共享。

| 选项 | 说明 |
| --- | --- |
| `--provider <cloudflare\|ngrok\|zrok>` | 通过此提供商共享，而不是默认提供商。 |
| `--random-url` | 仅限 ngrok：不使用已保存的静态域名，而是使用 ngrok 为你的账号分配的地址。如果已保存的静态域名就是你账号的开发域名，结果会落在同一个域名上，因此无法与已在该域名上运行的共享同时运行；要进行第二个共享，请使用其他提供商或另一个 ngrok 域名。 |

通过 Cloudflare 共享时，站点会获得一个随机的 `https://<name>.trycloudflare.com` URL。命令会等待 Cloudflare 边缘报告隧道上线；如果隧道没有上线，共享会被停止，命令以 `无法为 <site> 启动 tunnel：<reason>` 失败。需要 `cloudflared`（运行 `yerd install tool cloudflared`，除非 `PATH` 中已有兼容版本）。

通过 ngrok 共享时，除非指定 `--random-url`，否则共享使用已保存的静态域名，并等待 ngrok 在日志中输出其公共 URL。它需要安装 ngrok 并保存 authtoken（`yerd tunnel ngrok token`）；失败时显示 `无法为 <site> 启动 ngrok share：<reason>`。通过 zrok 共享时，必须先为本机启用 zrok（`yerd tunnel zrok enable`）。未就绪的提供商会报错，并说明需要配置什么；不会回退到其他提供商。

每个共享都会在 `stop` 或守护进程关闭时被拆除。临时 URL（Cloudflare 快捷链接或 zrok）在下次共享时会改变；崩溃的共享会自动重启，但会获得一个**新的** URL。使用已保存静态域名的 ngrok 共享在多次共享和重启之间都会保持该域名。没有保存静态域名或加了 `--random-url` 的 ngrok 共享，会使用 ngrok 为你的账号分配的地址：免费套餐下，这是一个在多次共享之间不变的固定开发域名；付费套餐下则取决于账号设置。守护进程重启后，共享永远不会恢复。共享一个已在共享中的站点（即使它正在重试）会保留现有隧道。

### `yerd tunnel stop <SITE> [--provider P]` {#yerd-tunnel-stop-site-provider-p}

不加 `--provider` 时，会拆除该站点的所有共享（Cloudflare 快捷链接、ngrok、zrok）；命名隧道上该站点自有域名的映射不受影响（要清除它，请使用 `set-host --clear`）。加上 `--provider` 时，只停止通过该提供商的共享，其他共享继续运行。如果站点没有被共享，则不执行任何操作。

### `yerd tunnel status` {#yerd-tunnel-status}

列出正在进行的共享（站点、提供商、状态、URL 或主机名）以及已安装的 `cloudflared` 版本（或其未安装）。使用已保存静态域名的 ngrok 共享显示为 `ngrok (static domain)`；命名隧道所在行显示为 `Cloudflare`。`--json` 输出还会说明你是否已登录，以及 `cloudflared` 的来源：`managed`（Yerd 自己下载的）或 `system`（在你的 `PATH` 中找到的）。

`STATE` 为以下之一：

| 状态 | 含义 |
| --- | --- |
| `connecting` | 正在启动；尚未连接到提供商的边缘。 |
| `online` | 已连接并正在提供服务。（在 `--json` 输出中为 `running`。） |
| `reconnecting` | 曾经在线；与边缘的连接已断开，正在恢复。 |
| `failed` | 进程已退出或从未连接成功。输出为 `failed, retrying`，因为它会在最多 30 秒的退避后重启。完全无法启动的快速共享会被删除，并改为报告错误。 |

受密码保护的共享会标记为 `(password)`。每一行下方，`error: …` 行显示提供商代理程序最近的错误，`warning: …` 行显示该共享的预检警告（在命名隧道上，每条警告前都会加上其所适用的站点）。

`--qr` 会在表格之后输出每个共享的公共 URL，并附上可用手机扫描的二维码。仍在等待 URL 的共享没有二维码。桌面应用的共享详情中，**显示二维码**按钮背后是同样的二维码。

```text
cloudflared: 2026.6.1

SITE	PROVIDER	STATE	URL
app	Cloudflare	online	https://calm-river-1234.trycloudflare.com	(password)
  warning: Vite dev server is running (the web root has a `hot` file), ...
app	ngrok (static domain)	online	https://name.ngrok-free.app	(password)
blog	zrok	connecting	-
```

## 命名隧道 {#named-tunnels}

命名隧道在你于 Cloudflare 中管理的域名上提供稳定的主机名。所有公开的站点共用一条合并的隧道。

### `yerd tunnel login` {#yerd-tunnel-login}

打开浏览器，授权 Yerd 访问一个 Cloudflare 区域。账号证书存储在守护进程的数据目录中。每台机器运行一次即可。

### `yerd tunnel create <NAME>` {#yerd-tunnel-create-name}

在已登录的账号上创建命名隧道，并在本地记录它。Yerd 同一时间只支持一条命名隧道；要创建其他名称的隧道，请先 `delete` 现有隧道。

### `yerd tunnel set-host <SITE> [HOSTNAME] [--clear]` {#yerd-tunnel-set-host-site-hostname-clear}

将 `<SITE>` 映射到你的授权域名上的公共 `HOSTNAME`，并记录该映射，使合并的隧道为其提供服务。使用 [`route`](#yerd-tunnel-route-tunnel-hostname) 为主机名创建 DNS 记录（桌面应用会一步完成这两件事）。**除非**指定 `--clear`，否则 `HOSTNAME` 是**必需的**；`--clear` 会删除站点的映射（两者互斥，因此忘记填写主机名不会悄悄清除映射）。

设置主机名时，如果命名隧道未运行（且你已登录并拥有隧道），会在后台启动它；它绝不会重启正在运行的隧道，因此其他公开的站点保持在线。清除**最后一个**主机名会停止命名隧道，并且在守护进程重启后仍保持关闭，直到再次设置主机名。

```sh
yerd tunnel set-host app app.example.com
yerd tunnel set-host app --clear
```

### `yerd tunnel publish` / `yerd tunnel unpublish` {#yerd-tunnel-publish-yerd-tunnel-unpublish}

如果合并的命名隧道未运行，`publish` 会启动它，为所有设置了主机名的站点提供服务，并等待它上线。此操作是幂等的：正在运行（或正在重试）的隧道不受影响。如果隧道无法连接，`publish` 仍然成功，状态会显示 `failed, retrying` 和错误，因为守护进程会一直重试。只有在缺少某些东西时它才会直接失败：未安装 `cloudflared`、未登录、尚未创建隧道、没有站点设置了主机名，或隧道源站监听器未运行。

`unpublish` 会停止命名隧道，使所有命名站点下线，**直到下一次更改主机名或守护进程启动**。只要有任何站点设置了主机名，再设置另一个主机名或重启守护进程都会再次启动它；要让它保持下线，请清除这些主机名。

### `yerd tunnel password <SITE> [PASSWORD] [--clear]` {#yerd-tunnel-password-site-password-clear}

用共享密码保护 `<SITE>`。通过隧道访问的访客（快速隧道或命名隧道）会通过 HTTP 基本认证被要求输入密码；任意用户名均可。本地 `.test` 访问不受影响。**除非**指定 `--clear`，否则 `PASSWORD` 是**必需的**；`--clear` 会删除密码（两者互斥）。密码长度为 1 到 128 字节，不能包含控制字符，在下一个请求时生效，并存储在权限为 `0600` 的配置文件中。受保护的站点在 `status` 和 `list` 中会标记为 `(password)`。

```sh
yerd tunnel password app 's3cret'
yerd tunnel password app --clear
```

::: tip 不要让密码留在 shell 历史中
密码是位置参数，因此会留在你的 shell 历史中。请在命令前加一个空格（bash 中需设置 `HISTCONTROL=ignorespace`，zsh 中需设置 `setopt HIST_IGNORE_SPACE`），或者改在桌面应用中设置。
:::

### `yerd tunnel route <TUNNEL> <HOSTNAME>` {#yerd-tunnel-route-tunnel-hostname}

在你的 Cloudflare 区域上创建经过代理的 CNAME，将 `HOSTNAME` 路由到 `TUNNEL`。在 `set-host` 之前（或之后）为每个主机名运行一次。

### `yerd tunnel list` {#yerd-tunnel-list}

显示已记录的命名隧道、已公开的各站点主机名映射（受保护的站点标记为 `(password)`），以及从你的账号解析出的**授权域名**。

### `yerd tunnel delete <NAME>` {#yerd-tunnel-delete-name}

从你的 Cloudflare 账号中删除命名隧道，并在本地忘记它：停止进程、删除凭据，并清除已公开站点的映射。只能删除已配置的那一条隧道。由 `set-host`/`route` 创建的 DNS 记录会保留在你的账号中；如果不再需要，请在 Cloudflare 控制台中删除它们。

## 提供商 {#providers}

这些命令用于配置[隧道提供商](../../guide/sharing#tunnel-providers)。令牌永远不会被回显：回复中的 ngrok authtoken 会被掩码处理。

### `yerd tunnel providers` {#yerd-tunnel-providers}

显示每个提供商的状态（`ready`、`needs setup`、`not installed`）、正在使用的二进制文件（Yerd 的副本显示 `(Yerd)`，在 `PATH` 中找到的显示 `(PATH <path>)`，以及开发工具中等待中的更新）及其设置，然后显示新建共享的默认提供商。`--json` 会原样输出守护进程的回复。

```text
PROVIDER    STATUS       BINARY                                  SETTINGS
Cloudflare  ready        cloudflared 2026.6.1 (Yerd)             account connected
ngrok       ready        ngrok 3.18.4 (PATH /opt/homebrew/bin/ngrok)  token 2fXk••••••••Qa, domain demo.ngrok-free.app
zrok        needs setup  zrok2 2.0.11 (Yerd)                     not enabled

default for new shares: Cloudflare
```

### `yerd tunnel ngrok token [TOKEN] [--clear]` {#yerd-tunnel-ngrok-token-token-clear}

将 ngrok authtoken 保存到 Yerd 的配置中，之后会以 `NGROK_AUTHTOKEN` 的形式交给 ngrok。省略令牌时会从 stdin 读取，这样它就不会留在你的 shell 历史中（在终端中，Yerd 会提示你输入，且不回显输入内容）：

```sh
pbpaste | yerd tunnel ngrok token
yerd tunnel ngrok token 2fXk...
yerd tunnel ngrok token --clear
```

令牌必须由 1-256 个可见 ASCII 字符组成，不能包含空格。

### `yerd tunnel ngrok domain <DOMAIN> | --clear` {#yerd-tunnel-ngrok-domain-domain-clear}

将可选的静态域名保存为纯主机名：粘贴进来的 `https://` 和末尾的 `/` 会被去掉，空值会清除它。`--clear` 会删除它。

```sh
yerd tunnel ngrok domain name.ngrok-free.app
yerd tunnel ngrok domain --clear
```

### `yerd tunnel zrok enable [TOKEN]` {#yerd-tunnel-zrok-enable-token}

在 Yerd 自己的 zrok 环境（`{data}/tunnel/zrok`）中，使用你的 zrok 账号令牌运行 `zrok2 enable`，因此 `~/.zrok2` 不受影响。省略令牌时会从 stdin 读取。如果本机已启用（请先禁用）或未安装 zrok，则会失败。

```sh
pbpaste | yerd tunnel zrok enable
```

### `yerd tunnel zrok disable` {#yerd-tunnel-zrok-disable}

运行 `zrok2 disable`，将本机从 zrok 账号中释放。如果 zrok 拒绝（例如令牌已被吊销），本地环境会被保留，并输出原因。有 zrok 共享正在运行时，此命令会被拒绝；请先停止该共享（`yerd tunnel stop <SITE> --provider zrok`）。

### `yerd tunnel default <cloudflare|ngrok|zrok>` {#yerd-tunnel-default-cloudflare-ngrok-zrok}

设置新建共享在未另行选择时使用的提供商。

::: tip 桌面应用
桌面应用的**共享**页面通过可搜索的站点选择器、按站点的公开开关、实时的隧道健康状态以及按站点的共享密码来完成上述所有操作。请参阅[共享站点指南](../../guide/sharing)。
:::
