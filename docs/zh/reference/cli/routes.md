# 路由规则 {#routing-rules}

**路由规则**的含义是：某个路径前缀下、没有对应真实文件的 URI 由*站点内部*的某个目标处理。它是[代理路径规则](./proxies)在本地文件上的对应物，后者会转发到一个单独运行的服务。

两种形式，同一种机制：

- **嵌套前端控制器**：`/api` → `api/index.php`，适用于后来长出了 API 的旧 PHP 门户（挂载在子目录中的 Yii、CodeIgniter 或 Slim 应用）。像 `POST /api/user/login` 这样的请求会携带原始 URI 到达嵌套应用，由它自己的路由器处理。
- **JavaScript SPA**：`/` → `index.html`，这样 `/dashboard/settings` 之类的 History API 深层链接会返回应用外壳，而不是 404。

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd route add <SITE> <PREFIX> <TARGET>` | 添加规则：`<PREFIX>` 下没有真实文件的 URI 由 `<TARGET>` 处理。 | `yerd route add portal /api api/index.php` |
| `yerd route remove <SITE> <PREFIX>` | 按路径前缀删除规则。 | `yerd route remove portal /api` |
| `yerd route list [SITE]` | 列出路由规则，可只列出某个站点的规则。 | `yerd route list portal` |

```sh
# A legacy portal with a Yii API mounted at /api
yerd route add portal /api api/index.php
curl -X POST http://portal.test/api/user/login   # → api/index.php

# A Vite/Vue/React build: deep links serve the app shell
yerd route add dashboard / index.html
curl http://dashboard.test/settings/profile      # → index.html

yerd route list
yerd route remove portal /api
```

## 规则如何应用 {#how-a-rule-is-applied}

与 nginx 的 `try_files $uri $uri/ <target>` 完全相同：

1. **真实文件**优先。只要磁盘上存在 `portal.test/api/openapi.json`，无论有没有规则，都会直接返回该文件。
2. **真实目录**仍会得到末尾斜杠重定向，以及其自身的 `index.php` 或 `index.html`。
3. 只有在此之后规则才会生效，由目标处理请求。

`<TARGET>` 是相对于站点 Web 根目录的路径，不能是绝对路径，也不能包含 `..`。每次请求都会对照真实文件系统检查它，因此解析到站点文档根目录之外的符号链接会被拒绝，而不会被返回或执行。

前缀匹配遵循路径边界，并且最长前缀优先：`/api` 匹配 `/api` 和 `/api/user`，但不匹配 `/apix`；同时拥有 `/` 和 `/api` 规则的站点会把 `/api/user` 交给 `/api` 规则。前缀 `/` 表示匹配所有请求。

`.php` 目标会作为前端控制器通过 PHP-FPM 运行，并接受**所有** HTTP 方法，这正是 `POST /api/user/login` 能够工作的原因。其他目标作为静态文件提供，只响应 `GET` 和 `HEAD`；其他方法会得到 `405 Method Not Allowed`。

::: warning `/` 规则下缺失的资源返回 200 而不是 404
有了匹配所有请求的 `/` → `index.html` 规则后，请求一个确实不存在的 `/assets/app.js` 会以 `200` 返回 `index.html`，因此浏览器报告的是 JavaScript 语法错误，而不是干净的 404。这是有意为之，也是 `try_files` 和 Vite 自带预览服务器的行为：如果不根据文件扩展名猜测，规则就无法区分“由 SPA 处理的路由”和“本应构建出来的资源”。如果某个脚本无法解析，请检查该资源是否已构建。
:::

## 自动 SPA 路由 {#automatic-spa-routing}

Web 根目录中有 `index.html` 但**没有** `index.php` 的站点会自动获得 History API 路由，无需配置任何规则。关联一个已构建的 Vue、React 或 Svelte 应用，其深层链接即可立即使用。

添加 `index.php` 会关闭此行为，因此 PHP 应用永远不会被零散的 `index.html` 遮蔽。

## 与其他路由命令的比较 {#compared-with-the-other-routing-commands}

| | 作用 |
| --- | --- |
| `yerd route` | 某个前缀下未匹配的 URI → **站点内部的文件**。 |
| [`yerd proxy`](./proxies) | 整个主机或某个路径前缀 → 通过 HTTP 访问的**单独运行的服务**。 |
| `yerd front-controller <site> on\|off` | 请求是否可以直接执行指定的 `.php`，还是必须全部经由站点唯一的 `index.php`。 |

路由规则在两种前端控制器模式下都能工作。如果站点在同一前缀上既有代理路径规则又有路由规则，代理规则优先：它在 PHP 解析运行之前就会拦截请求。

## 规则的存储位置 {#where-rules-are-stored}

规则存储在 `yerd.toml` 的 `[route_rules]` 表中（schema v21+）；关联的站点以站点名称为键，托管的站点以文档根目录为键，与 [`[proxy_rules]`](./proxies) 和 `[domains]` 的划分方式相同。站点被关联或取消关联后规则仍会保留，而托管根目录被取消托管时规则会被删除。更改立即生效，无需重启。
