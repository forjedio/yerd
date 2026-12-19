# 代理 {#proxies}

**反向代理**为一个已经在运行的服务提供 Yerd 的 `.test` 地址，使它获得与 PHP 站点相同的 DNS、HTTPS 和浏览器体验，而服务本身并不由 Yerd 运行。它有两种形式：

- **整域代理**将一个新主机名映射到某个服务：`reverb.test` → 某个端口上的 Reverb、Node、Vite 或 Docker 服务。
- **路径规则**将*现有站点上*的某个路径映射到某个服务：`myapp.test/app` → 某个服务，而 `myapp.test` 上的其他路径仍由 PHP 提供服务。这正是 Laravel Reverb 所需的同源配置（`wss://myapp.test/app`），因此 Cookie 和 CORS 都能直接正常工作。

`yerd proxy add` 的两种形式按参数个数区分：两个参数创建整域代理，三个参数为站点添加路径规则。`yerd proxy edit` 遵循同样的约定来修改现有代理的上游。

::: tip 想把路径映射到*文件*？
代理路径规则会转发到一个单独运行的服务。要将某个前缀下未匹配的 URI 发送到**站点内部**的文件（例如嵌套的 `api/index.php`，或 JavaScript SPA 的 `index.html`），请改用 [`yerd route`](./routes)。如果站点在同一前缀上两者都有，代理规则优先。
:::

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd proxy add <NAME> <URL>` | 创建整域代理（`<NAME>.test` → `<URL>`）。 | `yerd proxy add reverb http://localhost:8080` |
| `yerd proxy add <SITE> <PREFIX> <URL>` | 添加路径规则：`<SITE>.test` 上 `<PREFIX>` 之下的请求会代理到 `<URL>`。 | `yerd proxy add myapp /app http://127.0.0.1:8080` |
| `yerd proxy edit <NAME> <URL>` | 修改整域代理的上游；其域名、通配符和 HTTPS 设置保持不变。 | `yerd proxy edit reverb http://localhost:8081` |
| `yerd proxy edit <SITE> <PREFIX> <URL>` | 修改路径规则的上游。 | `yerd proxy edit myapp /app http://127.0.0.1:8081` |
| `yerd proxy remove <NAME>` | 删除整域代理。 | `yerd proxy remove reverb` |
| `yerd proxy remove <SITE> <PREFIX>` | 从站点删除路径规则。 | `yerd proxy remove myapp /app` |
| `yerd proxy list` | 列出所有整域代理和各站点的路径规则。 | `yerd proxy list` |

```sh
# Whole-host: front a Reverb server on its own .test domain
yerd proxy add reverb http://localhost:8080
curl http://reverb.test/          # → the Reverb service

# Serve it over HTTPS - a proxy secures exactly like a site
yerd secure reverb
curl https://reverb.test/

# Path rule (the Reverb same-origin case): /app on an existing Laravel site
yerd proxy add myapp /app http://127.0.0.1:8080
# https://myapp.test/        → PHP (Laravel)
# https://myapp.test/app     → Reverb (websockets included)

# Point the path rule at a different port, keeping everything else
yerd proxy edit myapp /app http://127.0.0.1:8081

# List, then remove
yerd proxy list
yerd proxy remove myapp /app
yerd proxy remove reverb
```

路径规则继承其所属站点的 TLS：为 `myapp` 启用 HTTPS（`yerd secure myapp`）也会为其 `/app` 规则启用 HTTPS。整域代理则按自己的名称启用 HTTPS（`yerd secure reverb` / `yerd unsecure reverb`），与站点完全相同。

## 名称和域名 {#names-and-domains}

整域代理的名称可以**包含点**，这样代理自身的地址就可以是一个子域名。除了这个地址之外，代理还可以像站点一样拥有额外的域名、子域名和通配符，使用的是同一组 [`yerd domain`](./domains) 命令，只需在原本填写站点名称的位置填写代理名称。

```sh
# A dotted name gives the proxy a subdomain address of its own
yerd proxy add api.account http://127.0.0.1:9011
curl http://api.account.test/

# Extra domains and wildcards, exactly as for a site
yerd proxy add account-dev http://127.0.0.1:48087
yerd domain add account-dev custom-domain.test
yerd domain add account-dev '*.account-dev.test'
yerd domain primary account-dev custom-domain.test
```

`yerd proxy list` 会在自定义过的代理下方缩进一行显示其域名；如果你把主域名设为了默认 `<name>.<tld>` 以外的域名，还会标出主域名。`yerd domain list` 仍然只针对站点。

## 上游 {#upstreams}

上游 `<URL>` 为 `http://host:port` 或 `https://host:port`。除默认端口（`80`/`443`）外，必须指定端口。对于 `https://` 上游，如果是真正的公网主机，Yerd 会验证证书；但**对本地主机会跳过验证**（`localhost`、环回或私有 IP，或 `.test` 名称），因为本地的开发后端通常使用自签名证书。

请求路径会**原样**传递给上游（相当于不带尾部路径的 nginx `proxy_pass`），因此路径规则的前缀也会到达上游：`myapp.test/app/foo` → `<URL>/app/foo`。Yerd 会保留原始的 `Host` 头，并添加常见的 `X-Forwarded-For`、`X-Forwarded-Proto`、`X-Forwarded-Host` 和 `X-Real-IP` 头。WebSocket（`Connection: Upgrade`）流量会被透传，因此 Reverb 和 Vite HMR 都能正常工作。

如果上游不可用，被代理的请求会返回 **`502 Bad Gateway`**，而不会一直挂起。

## 请求如何路由 {#how-a-request-routes}

对于传入的主机名，Yerd 先将其解析为某个站点或整域代理，然后：

- **整域代理**将所有请求转发到其上游（不经过 PHP）；
- 带有匹配**路径规则**的**站点**会将该请求转发到规则的上游；其他路径照常由 PHP 提供服务。匹配采用按路径边界的最长前缀匹配，因此 `/app` 匹配 `/app` 和 `/app/x`，但**不**匹配 `/apple`。

如果整域代理的名称与某个真实站点的根域名冲突，站点优先，该代理会被丢弃。其他所有存在争用的域名都逐个裁决：显式添加的域名优先于对默认根域名的占用；同等的占用中，先声明者优先：所有站点都排在任何代理之前，代理之间则按配置顺序。失去某个域名的代理会保留其他域名。[`yerd doctor`](./diagnostics) 会报告每个存在争用的域名，以及胜出者和落败的声明者。

::: details 客户端校验与防护
`proxy add` 会在连接前校验上游 URL；对于路径规则，还会校验前缀是否以 `/` 开头。格式错误的值会以用法错误失败（退出码 `2`）。守护进程会拒绝会**回环到 Yerd 自身**的目标：`.test` 主机，或位于 Yerd 自己绑定的某个代理端口上的环回主机。与现有站点或代理冲突的代理名称会被拒绝，提示已存在。

`proxy edit` 的校验方式与 `add` 完全相同。未知的代理或路径规则会报告为找不到，被拒绝的修改会保留现有上游。由服务管理的规则（例如 Reverb 的 `/app`）跟随该服务的端口，无法直接编辑；请改用 `yerd service set-port <service> <port>`。`proxy list` 会将它们标记为 `（由 <service> 管理）`。
:::

## 另请参阅 {#see-also}

- [HTTPS 与证书](../../guide/https)：`secure` 如何签发受信任的证书。
- [反向代理](../../guide/proxies)：指南层面的完整介绍。
- [域名](./domains)：为代理或站点添加更多 `.test` 名称。
- [响应头](./headers)：为整域代理添加 `Access-Control-Allow-Origin` 等响应头。
