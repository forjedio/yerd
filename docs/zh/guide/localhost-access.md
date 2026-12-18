# 本地主机访问 {#localhost-access}

Yerd 那种“直接输入 `app.test`”的体验，需要把操作系统解析器路由到它的 DNS（`sudo yerd elevate resolver`）。在受限的机器上，如果你**无法**这样做，`*.test` 名称就完全无法解析，通常你就会卡住。

本页就是出路。Yerd 会通过普通的 `http://localhost` 提供**每一个**站点，并让你选择要访问哪一个，因此你无需任何管理员权限也能继续工作。

## 简要说明 {#the-short-version}

- `*.test` 无法解析？打开 **`http://localhost:8080/~app.test`**，Yerd 会把该源固定到 `app.test`，你就能访问了。
- 不记得 URL？打开 **`http://localhost:8080/`**，从列表中选择一个站点。
- 固定到了错误的站点？打开 **`http://localhost:8080/~`** 清除固定，重新显示站点选择器。
- 要在脚本中调用？发送 **`X-Yerd-Site: app.test`**，省去处理 Cookie 的麻烦。
- 它**仅支持 HTTP**，并且**每个浏览器同一时间只能访问一个站点**（见[注意事项](#the-caveats)）。

::: tip 这是回退方案，而不是默认方式
如果能安装解析器，就请安装，`.test` 的体验更好。本页适用于你确实无法安装的情况。（`8080` 是*无需 root 的 HTTP 端口*；它是默认值，但[可以配置](../reference/configuration)，因此请在全文中替换为你实际的端口。）
:::

## 为什么需要它 {#why-you-d-need-it}

访问 `app.test` 需要两项操作系统级别的更改，各需一次 `sudo`：把 `.test` 路由到 Yerd 的 DNS，以及（可选）绑定 80/443 端口。请参阅[提权与权限](./elevation)。如果你无法运行 `sudo yerd elevate resolver`（例如受管理的笔记本电脑、CI 机器或容器），那么：

- 浏览器无法解析 `app.test`，地址栏就走不通了。
- 但守护进程的代理**确实**在 `127.0.0.1:8080`（[无需 root 的端口](./elevation#the-rootless-fallback)）上监听。
- 发往 `http://localhost:8080` 的请求带有 `Host: localhost`，它不匹配任何站点，因此 Yerd 需要另一种方式来知道你指的是*哪个*站点。

这里的“另一种方式”就是下面三种机制。

## 访问站点的三种方式 {#three-ways-to-reach-a-site}

### 1. `/~` 切换 URL（推荐） {#_1-the-switch-url-recommended}

打开：

```
http://localhost:8080/~app.test
```

Yerd 会识别 `/~<domain>` 前缀，（通过 Cookie）把 `localhost:8080` 源**固定**到 `app.test`，然后把你重定向到 `/`。此后，每个 `http://localhost:8080/...` 请求都由 `app.test` 提供服务，包括应用自身的绝对链接和静态资源（`/css/app.css`、`redirect('/dashboard')`），因为浏览器的源确实*就是* `localhost:8080`。

要**切换**到另一个站点，只需打开它的 `/~` URL（`http://localhost:8080/~blog.test`），固定就会随之转移。域名后面的路径会在重定向中保留，因此 `…/~app.test/orders/42` 会把你带到 `app.test` 的 `/orders/42`。

```mermaid
sequenceDiagram
    participant B as 浏览器
    participant P as yerdd 代理（127.0.0.1:8080）
    B->>P: GET /~app.test/orders/42
    P-->>B: 303 → /orders/42  (Set-Cookie: yerd-site=app)
    B->>P: GET /orders/42  (Cookie: yerd-site=app)
    P-->>B: 200（由 app.test 提供）
```

**裸标签**同样可用：`http://localhost:8080/~app` 与 `/~app.test` 一样会固定 `app`。

**返回站点选择器**：打开 `http://localhost:8080/~`（不带域名）即可清除固定并重定向到 `/`，再次显示站点选择器。

### 2. 站点选择器 {#_2-the-site-picker}

不记得名称？在浏览器中打开裸源（或任意路径）：

```
http://localhost:8080/
```

在尚未固定任何站点时，Yerd 会返回一个列出你所有站点的小型**选择页面**。点击其中一个，Yerd 就会固定该站点，并把你转到最初请求的路径。选择器是普通的浏览器页面，只会在页面导航（HTML 请求）时出现，因此不会干扰静态资源或 API 调用。

### 3. `X-Yerd-Site` 请求头（用于 API 客户端） {#_3-the-x-yerd-site-header-for-api-clients}

脚本和 API 客户端不应该被迫跟随重定向并携带 Cookie。改为发送一个请求头：

```sh
curl -H 'X-Yerd-Site: app.test' http://localhost:8080/api/orders
```

该请求（且仅该请求）由 `app.test` 提供服务。没有重定向，没有 Cookie，也没有状态。裸标签（`X-Yerd-Site: app`）和不带连字符的别名 `X-Yerdsite` 都可以使用。

## 在桌面应用和 CLI 中 {#in-the-desktop-app-cli}

你很少需要手动输入这些 URL。未安装解析器时，Yerd 会自动给出正确的链接：

- **桌面应用**中的“打开”按钮（站点、概览和新建站点向导）会指向 `http://localhost:8080/~<name>.test` 而不是 `https://<name>.test`，其工具提示也会说明仅支持 HTTP 的限制。
- **`yerd status`** 会打印一行提示：`未安装解析器。请通过 http://localhost:8080/~<name>.test 访问站点。`

因此这些按钮可以直接使用；上面的机制适用于你手动操作或通过脚本调用的情况。

## 注意事项 {#the-caveats}

::: warning 仅支持 HTTP
`localhost` 没有 TLS 证书（Yerd 的证书是按 `.test` 站点签发的），因此这种方式只能使用普通的 `http://`。代理在这里不会把已启用 HTTPS 的站点重定向到 HTTPS。

**自行固定协议或主机名**的应用仍可能出现问题：

- `URL::forceScheme('https')` 或强制 HTTPS 的中间件会把你跳转到一个没有监听的 `https://localhost`。
- 固定的 `APP_URL=http://app.test`（用于生成 URL、邮件等）或存储在数据库中的绝对 URL（WordPress）会指向 `localhost` 以外的地方。

解决方法是在此期间把它们指向 localhost 源（例如 `APP_URL=http://localhost:8080`），或者安装解析器。
:::

::: warning 每个浏览器同一时间只能访问一个站点
固定信息是 `localhost` 源上的一个 Cookie，因此一个浏览器同一时间只能提供**一个**固定的站点。切换只需点击一次（另一个 `/~` 链接或站点选择器）；`http://localhost:8080/~` 会直接清除固定并把你带回站点选择器。要同时访问不同站点，就需要使用不同的浏览器或配置文件，或者安装解析器。使用 `X-Yerd-Site` 的 API 客户端不受影响，每个请求都是独立的。
:::

::: info 没有任何服务？
如果 `yerd doctor` 报告守护进程完全无法绑定其 Web 端口（另一个进程占用了它们），就没有可访问的源，这些链接也无济于事。请先释放端口，或修改 Yerd [配置的端口](../reference/configuration)。请参阅[诊断](./diagnostics)。
:::

## 另请参阅 {#see-also}

- [DNS 与 .test 域名](./dns)：在*可以*提权时 `.test` 解析如何工作
- [提权与权限](./elevation)：一次性的 `sudo` 设置和无需 root 的端口回退
- [HTTPS 与证书](./https)：为什么没有 `localhost` 证书
- [诊断](./diagnostics)：`yerd doctor` 和端口状态
