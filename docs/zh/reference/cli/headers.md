# 响应头 {#response-headers}

**响应头**是 Yerd 添加到站点或[整域代理](./proxies)所提供的每个响应中的名称和值。常见的原因是 CORS：`app.test` 上的前端调用 `api.test` 上的 API 时，需要 API 在响应中带上 `Access-Control-Allow-Origin`。

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd header set <SITE> <NAME> <VALUE>` | 为站点或整域代理的每个响应设置一个响应头。设置已存在的名称会替换它。 | `yerd header set api Access-Control-Allow-Origin https://app.test` |
| `yerd header remove <SITE> <NAME>` | 按名称移除响应头（不区分大小写）。 | `yerd header remove api Access-Control-Allow-Origin` |
| `yerd header list [SITE]` | 列出自定义响应头，可只列出一个站点或代理的。 | `yerd header list api` |

`<SITE>` 是站点名称或整域代理名称（`api.account` 这样带点的名称也可以）。如果关联或托管的站点与某个代理同名，站点会接管该名称：命令随后作用于站点，代理已存储的响应头会保持隐藏，直到该站点被移除。

```sh
# A frontend on app.test calling a backend on api.test
yerd header set api Access-Control-Allow-Origin https://app.test
yerd header set api Access-Control-Allow-Credentials true
curl -sI http://api.test/ | grep -i access-control

yerd header list api
yerd header remove api access-control-allow-credentials
```

在 shell 中，包含空格的值需要加引号：`yerd header set api Access-Control-Allow-Headers "Content-Type, Authorization"`。

## 响应头的应用方式 {#how-headers-are-applied}

配置的响应头会**替换**响应中已有的同名响应头，因此它只会以你设置的值出现一次。它会应用于 Yerd 为该站点生成的每个响应，覆盖站点响应的每个域名，也包括经由公开共享隧道的访问：

- PHP 响应，无论状态码如何（包括应用自己的 `404` 以及它对 `OPTIONS` 请求的应答）；
- 静态文件和目录索引页；
- Yerd 为该站点生成的错误页，例如无法连接 PHP 时显示的 `500`；
- Yerd 的重定向，包括安全站点从 HTTP 到 HTTPS 的重定向；
- WebSocket 握手。

[受密码保护的共享](../../guide/sharing#password-protection)的 `401` 密码提示只会带上你的 `Access-Control-*` 响应头，以便跨源调用方能读取该 `401`；其他所有响应头都留在密码之后。CORS 预检请求（`OPTIONS`）不带凭据发送，因此在受保护的共享上它仍然会收到 `401`，浏览器会阻止该请求。

由[代理路径规则](./proxies)转发到独立服务的响应不会被改动。在受密码保护的共享上，每个响应（包括代理路径规则的响应）的缓存响应头都会被调整，使共享的 CDN 绝不会存储它。Yerd 也绝不会自行应答 CORS 预检（`OPTIONS`）请求；由你的应用应答，配置的响应头会添加到该应答中。

::: warning 只在一处配置 CORS
由于配置的响应头会替换应用自己的值，已经设置了同名响应头的应用（例如 Laravel 的 `HandleCors` 中间件设置的 `Access-Control-Allow-Origin`）的值会被替换。请在 Yerd 和应用之间选一个地方配置 CORS，不要两处都配置。
:::

## 整域代理 {#whole-host-proxies}

[整域代理](./proxies)以同样的方式接受响应头，例如另一个本地站点调用的、运行在 `frontend.test` 上的 Vite 或 Node 开发服务器：

```sh
yerd proxy add frontend http://localhost:5173
yerd header set frontend Access-Control-Allow-Origin https://app.test
curl -sI http://frontend.test/ | grep -i access-control
```

响应头会添加到该代理的每个响应中，覆盖它响应的每个域名、别名和通配符：上游自身的响应（无论状态码如何）、上游宕机时 Yerd 返回的 `502`、安全代理从 HTTP 到 HTTPS 的重定向，以及 WebSocket 握手。上游发送的同名响应头会被替换。下面的校验规则与站点相同。移除代理会同时移除它的响应头。

## 校验 {#validation}

名称必须是有效的 HTTP 响应头名称，值必须非空且不含控制字符（允许制表符）；首尾空格会被去除。Yerd 自行管理的响应头会被拒绝：`Connection`、`Keep-Alive`、`Transfer-Encoding`、`Upgrade`、`TE`、`Trailer`、`Content-Length`、`Host`，以及任何以 `Proxy-` 开头的名称。替换后会破坏响应的响应头也会被拒绝：`Set-Cookie`（它会丢弃应用设置的所有 cookie）、`Content-Encoding` 和 `Content-Range`（它们描述的是响应体的字节），以及 `Location`（它会劫持重定向）。

## 响应头的存储位置 {#where-headers-are-stored}

存储在 `yerd.toml` 的 `[response_headers]` 表中（schema v25+），关联站点以站点名称为键，托管站点以文档根目录为键，与 [`yerd route`](./routes) 的划分方式相同。整域代理的响应头（schema v33+）存放在 `[response_headers.proxy]` 下，以代理名称为键。响应头在站点被关联或取消关联后依然保留，在其托管根目录被取消托管时被删除。更改立即生效，无需重启。
