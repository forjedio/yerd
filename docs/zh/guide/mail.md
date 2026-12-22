# 邮件捕获 {#mail-capture}

Yerd 内置了一个**邮件捕获 SMTP 服务器**：这是一个本地接收端，会拦下应用“发送”的每一封邮件并保留下来供你查看，用法与 Herd 类似。把应用的邮件发送器指向它，密码重置、订单确认和队列通知就会落入 Yerd，而不是真实的收件箱。邮件从不转发：**捕获的邮件永远不会离开你的电脑**。

它是本地开发中 Mailpit、MailHog、Mailtrap 的替代品，只是无需安装或运行任何东西：它就是 [`yerdd` 守护进程](./daemon)的一部分，而这个守护进程本来就在运行你的站点、PHP、HTTPS 和 DNS。

## 在桌面应用中 {#in-the-desktop-app}

<ThemedImage light="/images/mail-light.webp" dark="/images/mail-dark.webp" alt="邮件页面：收件箱旁边是在预览标签页中打开的 HTML 订单确认邮件，带有 PDF 附件和一张已拦截的远程图片" />

[桌面应用](./desktop-app)在侧边栏中为邮件捕获提供了单独的**邮件**页面。这是控制捕获、阅读已捕获邮件功能最全的方式。

- 这个页面就是**收件箱**：左侧是已捕获的邮件（未读邮件带有圆点标记，数量显示在**收件箱**旁边），右侧是当前打开的邮件。窗口较窄时，列表变为表格，邮件在抽屉中打开。
- 工具栏显示**捕获状态**：监听器已启动时显示**正在监听端口 2525**，捕获已开启但启动时端口被占用则显示**端口 2525 已被占用**，否则显示**捕获已关闭**。切换捕获后，在守护进程重启之前会显示**重启 Yerd 后生效**。
- **配置**中有**捕获发出的邮件**开关、SMTP 地址（附带指向“设置 › 应用端口”的**更改端口**链接，两项更改都在守护进程下次重启时生效），以及可直接复制的 Laravel `.env` 邮件配置项（`MAIL_HOST`、`MAIL_PORT` 等），其中发件人名称和地址可以编辑。
- **所有应用**可将收件箱筛选为某一个发送应用（依次取发件人显示名称、发送邮件的站点或邮件地址），垃圾桶按钮会清空所有已捕获的邮件。
- 弹出按钮会打开独立的**邮件**窗口，其中有同样的收件箱和阅读器，方便你把捕获的邮件放在编辑器和浏览器旁边。

<ThemedImage light="/images/mail-setup-light.webp" dark="/images/mail-setup-dark.webp" alt="邮件配置对话框：捕获开关、带有更改端口链接的 SMTP 地址，以及根据发件人名称和地址填好的 Laravel .env 配置项" />

窗口较窄时，收件箱变为显示发送应用、收件人和时间的表格，邮件在覆盖其上的抽屉中打开：

<ThemedImage light="/images/mail-compact-light.webp" dark="/images/mail-compact-dark.webp" alt="窄窗口中的邮件页面，以表格列出已捕获的邮件" />

捕获的邮件会记录**已读或未读**状态。新邮件计入未读徽标，徽标显示在三个位置：侧边栏**邮件**项上的胶囊标记（点击可打开邮件窗口）、托盘图标上的橙色圆点，以及托盘菜单中的“**邮件（N）**”标签。点击邮件即标记为已读，未读邮件在列表中高亮显示（打开时自动选中的邮件在你点击之前仍保持未读），因此徽标始终反映你尚未查看的内容。

## 通过命令行 {#from-the-command-line}

```sh
# Mail capture is already on (loopback SMTP on 127.0.0.1:2525).
# Point your app's mailer at it, send a mail, then:

yerd mail list          # newest-first table of captured emails
yerd mail show 000003   # one email's headers + body
yerd mail clear         # delete everything captured so far
```

## 默认开启 {#on-by-default}

邮件捕获**默认开启**。守护进程在启动时于 `127.0.0.1:2525`（即 `DEFAULT_MAIL_PORT`）绑定一个小型 SMTP 监听器：无需配置，无需提权，也不需要 `.test` 域名解析。它只实现开发用邮件发送器所需的 SMTP 命令（`EHLO`、`MAIL FROM`、`RCPT TO`、`DATA`、`QUIT`）；**没有 AUTH，也没有 TLS**，并接受所有收件人。

::: info 仅限本地，从不转发
这个服务器是一个*接收端*，而不是中继。捕获的邮件会写入磁盘并供你查看，但永远不会转发到真实的邮件服务器，因此你可以放心测试应用的邮件流程，不必担心有邮件误发给真实的人。
:::

::: tip 绑定失败不会导致崩溃
如果端口 `2525` 已被占用（例如被另一个捕获工具占用），守护进程会记录一条警告，并在捕获*未监听*的状态下继续运行：邮件端口被占用永远不会导致你的站点下线。`yerd status` 会报告监听器是否真正绑定成功。
:::

## 将应用指向 Yerd {#pointing-an-app-at-yerd}

将应用的邮件发送器配置为以纯 SMTP 连接 `127.0.0.1:2525`，不使用认证，也不加密。对于 Laravel 应用，只需在 `.env` 中改四行：

```ini
MAIL_MAILER=smtp
MAIL_HOST=127.0.0.1
MAIL_PORT=2525
MAIL_ENCRYPTION=null
# No MAIL_USERNAME / MAIL_PASSWORD - the capture server has no auth.
```

发送一封邮件（密码重置、`php artisan tinker` + `Mail::raw(...)`、队列任务），它会立即被捕获。任何框架或语言都同样适用：只要能在不认证、不使用 TLS 的情况下向本机回环端口发送 SMTP 即可。

::: warning 不要让生产环境指向它
这只是一个开发便利工具，没有认证，也没有传输安全。它只绑定本机回环地址，不应从网络访问。请只在本地 `.env` 中使用这些设置。
:::

## 在 CLI 中阅读捕获的邮件 {#reading-captured-mail-from-the-cli}

三个子命令涵盖了常见的操作。确切的输出格式见[邮件 CLI 参考](../reference/cli/mail)。

```sh
yerd mail list
# ID      FROM                        SUBJECT
# 000003  Example <hi@example.com>    Password Reset
# 000002  shop@acme.test              Your order shipped
# 000001  no-reply@acme.test          Welcome
```

`yerd mail list` 按从新到旧的顺序打印一张包含 `ID`、`FROM` 和 `SUBJECT` 的表格。将 ID 传给 `yerd mail show` 即可阅读单封邮件：

```sh
yerd mail show 000003
# From:    Example <hi@example.com>
# To:      you@app.test
# Subject: Password Reset
#
# Your OTP is 416063.
```

`show` 会打印邮件头和**纯文本正文**。只有 HTML 正文（没有纯文本部分）的邮件会显示一条简短提示，引导你到能渲染它的 GUI 阅读器中查看。`yerd mail clear` 会删除所有已捕获的邮件。

::: tip 机器可读的输出
与所有 `yerd` 命令一样，邮件命令支持用于脚本的全局 `--json` 参数：`yerd mail list --json` 以 JSON 输出已捕获邮件的元数据，`yerd mail show <id> --json` 输出完整解码后的邮件（邮件头和两种正文）。
:::

## 阅读器 {#the-viewer}

[桌面应用](./desktop-app)**邮件**页面中的阅读器，以及独立的**邮件**窗口（通过邮件页面的弹出按钮、侧边栏未读徽标、托盘的**邮件**菜单项或 ⇧⌘M 打开）中的阅读器，都会为你解码每封邮件：**预览**标签页显示渲染后的 **HTML** 正文，**HTML** 标签页以文本形式显示原始 HTML 源码，**纯文本**标签页显示纯文本正文，**邮件头**标签页列出所有邮件头。在 GUI 中，你可以阅读邮件、删除单封邮件、清空全部邮件、打开**文件附件**，并点击 HTML 和纯文本正文中的 **http(s)、mailto、tel** 链接（它们会在系统浏览器或对应的处理程序中打开）。

<ThemedImage light="/images/mails-light.webp" dark="/images/mails-dark.webp" alt="独立的邮件窗口，其中打开了一封密码重置邮件" />

HTML 正文经过 **DOMPurify** 清理，并在阅读器中的 **Shadow DOM** 里渲染（这样在 macOS WKWebView 上点击链接也能可靠生效）。可打开的 `http(s)`、`mailto`、`tel` 链接会被标记，并通过系统浏览器或处理程序打开；页内 `#section` 链接会滚动邮件，其他链接则不起作用，因此邮件永远无法让应用跳转。邮件被限制在自己的窗格内：它的样式无法把任何内容定位到窗口其余部分之上。通过 `cid:` 引用的内嵌图片会以 `data:` URL 形式嵌入。远程图片、样式表、CSS 背景（包括 `image-set()`）以及表格的 `background` 属性（例如通过 `https://` 提供的徽标）**默认会被拦截**，因此仅仅打开邮件不会向外发送请求。本地资源始终会加载：你的 Yerd 顶级域名下的任何内容（例如 `https://shop.test/logo.png` 上的徽标）、`localhost` 或回环地址都由你自己的电脑提供。标签页旁边的提示条会说明拦截了什么（例如“已拦截 1 张远程图片”）；需要时点击**加载**，点击**隐藏**可再次拦截。**邮件头**标签页会在**远程内容**下列出这些 URL。

打开**预览**时，标签页旁边的**自动 / 浅色 / 深色**切换只改变邮件本身的显示方式，不会改变应用主题，并且会记住你的选择。**自动**跟随系统；**浅色**和**深色**会应用邮件自带的浅色或深色样式。没有深色样式的邮件在各个模式下看起来都一样。

<ThemedImage light="/images/mail-headers-light.webp" dark="/images/mail-headers-dark.webp" alt="已捕获邮件的邮件头标签页，列出了所有邮件头，并在远程内容下列出被拦截的跟踪图片" />

非内嵌附件显示在邮件头下方的一栏中，并用系统默认应用打开；**删除**会在确认后删除当前打开的邮件。正文无法读取的邮件（例如 `.eml` 文件丢失）在阅读器中仍会提供**删除**。

## 配置 {#configuration}

邮件捕获设置位于[配置文件](../reference/configuration)的 `[mail]` 表中：

```toml
[mail]
enabled = true
port = 2525
```

两个键都有默认值（开启，端口 `2525`），因此在邮件捕获功能出现之前写入的配置仍然可用，而默认安装根本不会生成 `[mail]` 表。通常不需要手动编辑它；请通过[桌面应用](./desktop-app)来设置，它会保持配置同步。

::: warning 更改在守护进程下次重启时生效
更改端口或开关捕获会立即保存，但要到**守护进程下次启动或重启**时才生效：不支持热重新绑定。运行 `yerd restart daemon` 可立即应用更改。
:::

捕获的邮件存储在守护进程数据目录下的 `<data>/mail` 中，每封邮件一个 `.eml` 文件，另有一个 `index.json` 元数据缓存。存储只保留有限数量的最近邮件（超过上限时删除最旧的邮件），并且始终可用：即使关闭了捕获，已捕获的邮件仍然可以列出和清空。

## 另请参阅 {#see-also}

- [邮件 CLI 参考](../reference/cli/mail)：`list`、`show`、`clear` 的详细说明
- [桌面应用](./desktop-app)：邮件视图和邮件阅读器所在之处
- [配置参考](../reference/configuration)：`[mail]` 表
- [守护进程](./daemon)：`yerdd` 如何绑定捕获服务器
- 开发者深入解读：[yerd-mail](/developer/crates/yerd-mail)
