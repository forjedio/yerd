# 域名 {#domains}

默认情况下，每个站点都在其 `{name}.test` **根域名**上响应。`yerd domain` 命令可以让一个站点拥有**多个**域名、使用**子域名**和**通配符**，并**更改**哪个域名是主域名，而无需重命名站点。

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd domain list` | 列出每个站点的有效域名（标出主域名）。 | `yerd domain list` |
| `yerd domain list <SITE>` | 列出一个站点的域名。 | `yerd domain list blog` |
| `yerd domain add <SITE> <FQDN>` | 添加一个精确主机名或单级通配符。 | `yerd domain add blog corp.test` |
| `yerd domain remove <SITE> <FQDN>` | 移除一个域名（站点必须保留一个精确域名）。 | `yerd domain remove blog blog.test` |
| `yerd domain primary <SITE> <FQDN>` | 设置规范域名（不存在时会添加；必须是精确域名）。 | `yerd domain primary blog corp.test` |
| `yerd domain reset <SITE>` | 把站点重置为默认的仅根域名状态。 | `yerd domain reset blog` |

`add`、`remove`、`primary` 和 `reset` 中的 `<SITE>` 也可以是一个整站[代理](./proxies)：代理可以像站点一样拥有额外的域名、子域名和通配符。`yerd domain list` 仍然只列出站点，代理的域名由 [`yerd proxy list`](./proxies) 显示。

```sh
# Give one app several apex domains (multi-tenant: all served from one project)
yerd domain add app acme.test
yerd domain add app globex.test

# A single-label wildcard: every foo.test subdomain (one level) routes to blog
yerd domain add blog '*.blog.test'

# Point a specific subdomain at a *different* site (exact beats wildcard)
yerd link api ~/code/api
yerd domain add api api.blog.test

# Move a site to a new primary domain and drop the old apex
yerd domain add blog corp.test
yerd domain primary blog corp.test
yerd domain remove blog blog.test

# A whole-host proxy takes domains too - pass its name where a site name goes
yerd proxy add account-dev http://127.0.0.1:48087
yerd domain add account-dev custom-domain.test
yerd domain add account-dev '*.account-dev.test'
```

`domain list` 会标出每个站点的主域名，并在根域名标签被另一个站点占用的站点后面追加 `[根域名被 <site> 覆盖]`，这与 doctor 的 `DomainShadowed` 检查报告的是同一种情况。使用 `--json` 时，每个站点为 `{name, primary, domains, apex_shadowed_by}`。

## 解析方式 {#how-resolution-works}

对于传入的主机名，yerd 先尝试**精确**域名匹配，再尝试**单级通配符**（把主机名最左边的标签替换为 `*`）。精确匹配总是优先。

- `*.blog.test` 只匹配恰好一级标签：匹配 `api.blog.test`，不匹配 `x.api.blog.test`。要路由更深的层级，请同时注册那一级的通配符：`yerd domain add deep '*.api.blog.test'`。
- `blog.test` 和 `*.blog.test` 可以属于**不同**的站点。
- 一个域名只能被一个站点或代理占用；添加已被其他站点或代理占用的域名会失败，并报“已路由至”错误。

::: warning 子域名现在需要显式添加
早期版本会把站点的**所有**子域名（`anything.blog.test`）自动路由到该站点。这种隐式兜底已被**移除**：在你添加域名之前，站点只响应其根域名。如果你依赖子域名（例如子域名模式的 WordPress 多站点），请显式重新启用：

```sh
yerd domain add blog '*.blog.test'
```
:::

::: details 客户端校验
`domain add/remove/primary` 会在连接守护进程之前，在客户端校验站点名称和域名的格式（ASCII `[a-z0-9.*-]`，`*` 只能作为最左边的标签）：格式错误的域名会以用法错误和退出码 `2` 失败。守护进程会校验域名是否位于所配置的 TLD 之下。
:::
