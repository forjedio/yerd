# 反向代理 {#reverse-proxies}

Yerd 可以为一个不由它运行的服务配上 `.test` 地址，例如 Reverb 服务器、Node 或 Vite 开发服务器、Docker 容器，或任何已经在某个端口上监听的程序。该服务会获得 Yerd 的 DNS、受信任的 HTTPS 和一个简洁的 `.test` 主机名，服务一侧无需任何额外配置。

代理有两种形式，做 Laravel 开发时通常需要第二种：

- **整域代理**为服务分配独立的主机名：`reverb.test` → `localhost:8080` 上的服务。
- **路径规则**把*现有站点上*的某个路径路由到服务：`myapp.test/app` → 某个服务，而 `myapp.test` 上的其他路径仍由 PHP 提供。这样一切都保持**同源**，这正是 Laravel Reverb 所需要的（`wss://myapp.test/app`），因此 Cookie 和 CORS 无需第二个域名即可正常工作。

[Herd](https://herd.laravel.com) 会写入 nginx 虚拟主机配置，而 Yerd 的代理内置在它自己的请求路径中，既不需要配置，也没有需要重新加载的 Web 服务器。

## 整域代理 {#whole-host-proxies}

将一个新的 `.test` 主机指向正在运行的服务：

```sh
yerd proxy add reverb http://localhost:8080
```

现在 `http://reverb.test/` 就能访问该服务。启用 HTTPS 的方式与站点相同，代理以它自己的名称启用 HTTPS：

```sh
yerd secure reverb
# https://reverb.test/  (trusted cert, HTTP redirects to HTTPS)
```

使用 `yerd proxy edit reverb http://localhost:8081` 将它指向其他地址，其额外域名、通配符和 HTTPS 设置保持不变。使用 `yerd proxy remove reverb` 移除它。

### 名称与额外域名 {#names-and-extra-domains}

代理名称可以**包含点**，因此它自己的地址可以是一个子域名：

```sh
yerd proxy add api.account http://127.0.0.1:9011
# http://api.account.test/
```

除了这个地址，整域代理还可以像站点一样拥有额外域名、子域名和通配符，使用的是相同的 [`yerd domain`](../reference/cli/domains) 命令，只需把站点名称换成代理名称：

```sh
yerd proxy add account-dev http://127.0.0.1:48087
yerd domain add account-dev custom-domain.test
yerd domain add account-dev '*.account-dev.test'
yerd domain primary account-dev custom-domain.test
```

`yerd proxy list` 会在自定义过的代理下方列出它的域名并标出主域名；`yerd domain list` 仍然只列出站点。在桌面应用中，相同的控件位于“代理”页面中代理详情面板的 **域名** 卡片里。

<ThemedImage light="/images/proxies-light.webp" dark="/images/proxies-dark.webp" alt="“代理”页面：整域代理和站点路径，详情面板中显示代理的路由（“转发至”及其“编辑”按钮）、HTTPS 开关和域名" />

一个域名只能由一个站点或代理占用。如果两者声明了同一个域名，所有**站点**都会先于任何代理被考虑，并且显式添加的域名优先于对默认根域名的声明。失去某个域名的代理仍保留其他域名，[`yerd doctor`](../reference/cli/diagnostics) 会报告每个有争议的域名及其归属方。

## 路径规则（Reverb 的情况） {#path-rules-the-reverb-case}

将一个路径附加到现有站点上。假设 `myapp` 是一个 Laravel 应用，Reverb 运行在 `:8080` 上：

```sh
yerd proxy add myapp /app http://127.0.0.1:8080
```

- `https://myapp.test/` 及其他所有路径 → **PHP**（Laravel），保持不变。
- `https://myapp.test/app`（以及 `/app/...`）→ **Reverb**，包括 WebSocket。

规则继承站点的 TLS，因此 `myapp` 启用 HTTPS 后，`/app` 路径也随之启用。你的 JS 客户端会以同源方式连接到 `wss://myapp.test/app`。完整路径会原样传给上游（`/app/...` 到达 Reverb 时仍是 `/app/...`），这正是 Reverb 所期望的。

使用 `yerd proxy edit myapp /app http://127.0.0.1:8081` 将规则指向其他上游，站点和路径保持不变。由服务管理的规则（例如站点的 Reverb 服务添加的 `/app` 规则）会跟随该服务的端口，不能直接编辑：请改用 `yerd service set-port reverb:myapp <port>` 更改端口。使用 `yerd proxy remove myapp /app` 移除规则。

在桌面应用中，“代理”页面上的 **新建代理** 可以添加这两种形式：选择 **整个域名** 或 **站点路径**，然后填写名称或站点与路径，以及上游地址。

<ThemedImage light="/images/proxies-new-light.webp" dark="/images/proxies-new-dark.webp" alt="“新建代理”对话框处于“站点路径”模式，将 invoicing.test/app 转发至 127.0.0.1:8081" />

如需更改现有代理或路径的上游，请选中它，然后使用详情面板中“转发至”行上的 **编辑** 按钮。该对话框接受与“新建代理”相同的 `http://` 地址，在地址真正改变之前，**保存** 按钮一直处于禁用状态。由服务管理的路径会在按钮的位置显示“由…管理”。

<ThemedImage light="/images/proxies-edit-light.webp" dark="/images/proxies-edit-dark.webp" alt="account.test 的“编辑上游地址”对话框，将“转发至”地址从 127.0.0.1:48087 改为 127.0.0.1:48088" />

## 上游与请求头 {#upstreams-and-headers}

上游的格式为 `http://host:port` 或 `https://host:port`。在桌面应用中，省略协议表示 `http://`，只填端口（`3000`）表示 `127.0.0.1` 上的该端口。对于 `https://` 上游，Yerd 会为真实的公共主机验证证书，但**对本地主机跳过验证**（`localhost`、回环或私有 IP，或 `.test` 名称），因为在这些地方，自签名的开发后端是常态。

Yerd 会保留原始的 `Host` 请求头（许多上游根据它区分虚拟主机），并添加 `X-Forwarded-For`、`X-Forwarded-Proto`、`X-Forwarded-Host` 和 `X-Real-IP`。WebSocket 升级请求会透传。如果上游已停止，请求会返回 **`502 Bad Gateway`**，而不是一直挂起。

::: warning 不能代理到 Yerd 自身
指回 Yerd 的目标（`.test` 主机，或 Yerd 自己的代理所监听端口上的 `localhost`）会被拒绝，因为它会造成无限循环。请把目标指向服务的真实端口。在无需 root 的模式下，Yerd 绑定 `8080`/`8443`，因此使用这两个端口之一的开发服务器需要换一个端口。
:::

## 响应头 {#response-headers}

整域代理可以添加自己的响应头，方式与[站点相同](./sites#response-headers)。常见场景是为另一个本地站点调用的前端开发服务器或 Node 应用设置 CORS。站点名称优先于代理名称：如果还有一个名为 `frontend` 的站点，下面的命令会修改该站点的响应头，在该站点被移除或重命名之前，无法通过这个名称访问代理。

```sh
yerd header set frontend Access-Control-Allow-Origin https://app.test
```

响应头会添加到该代理所有域名上的每个响应中：上游的响应、上游停止时 Yerd 返回的 `502`、HTTPS 重定向以及 WebSocket 握手。上游发送的同名响应头会被替换。在桌面应用中，整域代理的详情面板有一张 **响应头** 卡片，其中包含 **添加响应头**、**编辑** 和 **移除**。路径规则不支持响应头。校验规则请参阅[响应头](../reference/cli/headers)。

<ThemedImage light="/images/proxies-header-dialog-light.webp" dark="/images/proxies-header-dialog-dark.webp" alt="frontend.test 代理的“添加响应头”对话框，名称为 Access-Control-Allow-Origin，值为 https://app.test" />

## 列出已有配置 {#listing-what-s-configured}

```sh
yerd proxy list
```

会显示所有整域代理和所有按站点设置的路径规则。`yerd --json proxy list` 以 JSON 格式提供相同的数据，供脚本或桌面应用使用。

完整的命令、参数和校验规则，请参阅[代理 CLI 参考](../reference/cli/proxies)。
