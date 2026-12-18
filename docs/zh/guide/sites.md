# 站点 {#sites}

**站点**是 Yerd 在 `.test` 顶级域上提供服务的目标。每个站点都有名称、文档根目录、**实际提供服务的 Web 根目录**（按框架自动检测）、PHP 版本和 HTTPS 标志。守护进程维护一份站点注册表，并把每个请求的 `Host:` 头解析到唯一一个站点。

注册站点有两种方式：

- **托管**让 Yerd 指向一个*父*目录，其中的每个子文件夹都会成为一个站点（`<folder>.test`）。适合经常新增项目的 `~/Sites` 工作目录。
- **关联**以你选定的名称注册*一个*目录。适合托管工作目录之外的项目，或者站点名称不应与文件夹名称相同的情况。

两种方式的路由完全相同，区别只在注册方式。

[Laravel Rust](./laravel-rust) 或 [Laravel Go](./laravel-go) 项目同样是站点，但它没有 PHP 版本，也没有 Web 根目录：Yerd 把请求转发给应用自己的服务器，并替你运行这个服务器。

## 在桌面应用中 {#in-the-desktop-app}

侧边栏中的**站点**页面是管理站点的大本营。它按分区列出每个 `.test` 站点，旁边是所选站点的详情面板，工具栏中有**托管目录**、**新建分组**和**新建站点**。日常的大部分站点操作都可以在这里完成，无需打开终端。

<ThemedImage light="/images/sites-light.webp" dark="/images/sites-dark.webp" alt="Yerd 桌面应用中的站点页面" />

- **托管目录**会打开目录选择器并托管所选目录；**新建分组**会创建一个空[分组](#site-groups)；**新建站点**会打开[新建站点](#create-a-new-site)对话框。
- 工具栏下方的**琥珀色提示条**会标出所有让站点更难访问的问题：Web 端口 80/443 被占用或尚未转发（因此 URL 需要带端口），或者 Yerd 的本地 CA 尚未受信任（浏览器访问 HTTPS 时会显示警告）。提示条上的**运行诊断** / **立即信任**操作会打开诊断（参见[诊断](./diagnostics)）。
- 顶部的**筛选标签**用于缩小列表范围：**全部**、**HTTPS**、**已关联**、每个检测到的框架各一个标签（Laravel、WordPress 等），以及**未使用**默认 PHP 版本，每个标签都显示数量。旁边的筛选框（⌘F / Ctrl+F）会搜索名称、路径以及站点响应的所有域名。没有匹配结果时，可以用这个名称**创建**站点，或者**清除筛选**。
- 列表按**分区**显示：先是你的[分组](#site-groups)，然后每个托管目录一个分区（包含其中未分组的站点），最后是**已关联**站点。分区可以折叠，站点很多的分区只显示前十个站点，并在末尾显示一行“还有 N 个站点”。托管目录分区的标题上有**显示文件夹**和**取消托管目录…**（悬停时显示）。
- 每一行显示站点的域名和路径；站点响应额外域名时显示 `+N 个别名` 计数，通过 HTTPS 提供服务时显示锁形图标，还会显示 PHP 版本（与默认版本不同时显示为琥珀色）。
- 列表获得焦点时，按 **↑/↓** 移动选择，按**回车**在浏览器中打开站点，按 **⌘E** / **Ctrl+E** 在编辑器中打开，按 **⌘T** / **Ctrl+T** 在终端中打开；按 **⌘C** / **Ctrl+C** 复制站点 URL。在窄表格中，按**空格**或 **→** 会打开所选站点的详情面板。这些按键只作用于列表中可见的站点。

在宽窗口中（默认大小），详情面板位于列表旁边。即使筛选条件或某项更改（比如在 **HTTPS** 筛选标签下关闭 HTTPS）让站点从列表中隐藏，详情面板仍会显示你选中的站点。在较窄的窗口中，列表会变为带有 **PHP**、**Node**、**框架**和 **TLS** 列的表格，点击某一行时详情面板会从右侧滑入（按 Esc 或点击背景即可关闭）。参见[较小的窗口](./desktop-app#smaller-windows)。

### 站点详情面板 {#the-site-inspector}

- **打开站点**、**星标**（把站点加入概览的收藏）、**编辑器**、**终端**和 **Finder**（Linux 上为**文件**），以及 **⋯** 菜单。
- 站点的 **URL** 和复制按钮；非标准端口会高亮显示。
- **环境**：**PHP 版本**、站点的 **Node 版本**（参见 [Node](./node#per-site-versions)）、**HTTPS**、WordPress 站点的 **WordPress 自动登录**、检测到的**框架**，以及站点是**已托管**还是**已关联**。使用键盘时，方向键会在 PHP 或 Node 版本之间移动，按**空格**切换到当前聚焦的版本。
- **域名**：站点响应的每个域名，并标注主域名或通配符。每一行都有**设为主域名**（星标）、**编辑**和**移除**；**添加域名**和“编辑”会打开一个小对话框，标题旁的**恢复默认**会让站点只保留根域名。
- **响应头**：站点的自定义响应头，每一项都有**编辑**和**移除**；**添加响应头**会打开一个对话框。
- 底部是**取消托管目录…**（托管站点）或**移除站点…**（关联站点）。取消托管会停止为整个托管目录提供服务，也就是其中的每个站点，而不只是当前站点；确认对话框会说明涉及多少个站点。两者都需要确认，你的文件永远不会被删除。

<ThemedImage light="/images/site-inspector-domains-light.webp" dark="/images/site-inspector-domains-dark.webp" alt="站点详情面板滚动到域名卡片（一个主域名、一个别名、一个子域名和一个通配符）和响应头卡片" />

<ThemedImage light="/images/site-unpark-confirm-light.webp" dark="/images/site-unpark-confirm-dark.webp" alt="“取消托管 ~/Sites？”确认对话框，说明该目录中的 8 个站点将停止提供服务" />

**⋯** 菜单中有**复制 URL**、**公开共享…**、**在局域网中打开…**（在站点自己的[局域网端口](../reference/cli/lan#opening-a-site-on-its-own-port)上提供服务，并显示二维码）、**更改 Web 根目录…**（WordPress 站点没有）、**移至分组**、**路由规则…**（包括前端控制器开关）、**编辑器**（按站点覆盖编辑器设置）、WordPress 站点的 **WP Admin** 或其他站点的 **Insights**（打开该站点的 Insights 页面），以及**取消托管**或**移除站点…**。

<ThemedImage light="/images/site-actions-menu-light.webp" dark="/images/site-actions-menu-dark.webp" alt="站点详情面板的 ⋯ 菜单已打开，移至分组子菜单中显示无分组、Client work 和新建分组…" />

完整的应用导览请参见[功能](./desktop-app#sites)。

### 站点分组 {#site-groups}

站点可以整理到命名分组中。分组只存在于 GUI，是一个纯展示层，便于浏览很长的站点列表（客户项目、个人项目，或任何对你有意义的分组方式）。分组不影响路由、PHP 或 HTTPS；CLI 中也没有分组的概念。

- **创建分组并把站点移入其中**：在站点的 **⋯** 菜单中选择**移至分组** → **新建分组…**，然后点击**创建并移入**。工具栏中的**新建分组**会创建一个空分组。
- **在分组之间移动站点**，或用**无分组**将其移出分组，都在同一个**移至分组**菜单中完成。
- **调整分组顺序**：使用分组名称旁的上移/下移箭头（悬停时显示）。
- **重命名或删除分组**：点击分组旁的铅笔图标，打开**编辑分组**对话框。修改名称后点击**保存**，或点击**删除分组**进入第二步确认，确认时会显示分组名称。删除分组不会移除其中的站点，这些站点会回到所在文件夹的分区（或**已关联**）。
- 分组排在最前面，并且和其他分区一样可以折叠；折叠状态会被记住。
- 没有分组或分组已被删除的站点，会显示在其托管目录的分区或**已关联**中。

分组名称不区分大小写且必须唯一（与站点名称相同），并且不能是 `Unallocated`，这个名称保留给系统使用。

<ThemedImage light="/images/site-new-group-light.webp" dark="/images/site-new-group-dark.webp" alt="从移至分组打开的新建分组弹出框，正在把新分组命名为 Side projects，并带有创建并移入按钮" />

### 关联已有文件夹 {#link-an-existing-folder}

**新建站点** → **已有文件夹**（或命令面板中的**关联站点**）会打开**关联已有文件夹**：选择项目文件夹，为站点命名（默认取文件夹名），然后选择 PHP 版本和 HTTPS。**关联站点**会把它注册为[关联](#linking-a-directory)站点。

如果文件夹中有已提交的 [`.yerd.toml`](./project-file)，对话框会提议改为应用这个文件：站点名称、PHP、HTTPS 等设置都来自该文件。

<ThemedImage light="/images/site-link-folder-light.webp" dark="/images/site-link-folder-dark.webp" alt="关联已有文件夹对话框，已选择 ~/Code/storefront，站点名称为 storefront，PHP 8.4，以及 HTTPS 开关" />

## 新建站点 {#create-a-new-site}

除了注册已有文件夹，应用还能为你**生成全新的项目**。**新建站点**会打开一个分为**项目**和**选项**两步的对话框，它使用你选择的 PHP 版本运行框架的安装程序，并自动把结果注册为 `.test` 站点。

**项目**这一步需要填写：

- **选择项目模板**：**Laravel**（PHP、Rust 或 Go）、**WordPress** 或 **Slim**，或者从可搜索列表中选择**其他项目模板**（CodeIgniter、CakePHP）。**已有文件夹**则会关联你已经有的文件夹。切换项目模板时，已填写的其他内容都会保留。
- **项目名称**：站点在 `<name>.test` 上提供服务；下方一行会显示 URL 和即将创建的文件夹。已有站点使用的名称（无论是关联还是托管，也不论大小写）会被拒绝。
- **语言**：选择 **Laravel** 时，在项目名称之后询问：**PHP**（默认）、[Laravel Rust](#laravel-rust) 应用选 **Rust**，[Laravel Go](#laravel-go) 应用选 **Go**。再次点击 Laravel 图块会保留你的选择；从其他项目模板切换回来时会选中 PHP。
- **位置**：选择父文件夹。如果它是[托管](#parking-a-directory)根目录，新站点会自动提供服务；**选择其他文件夹…** 可以选择任意其他文件夹，站点会以项目名称[关联](#linking-a-directory)到那里。
- **PHP 版本**：站点（以及安装程序）使用的版本。只会列出项目模板支持的版本。Laravel Rust 和 Laravel Go 没有 PHP 选择器，因为应用运行自己的服务器。
- **HTTPS**：从第一天起就通过 TLS 提供服务（之后也可以随时切换）。

<ThemedImage light="/images/create-laravel-1-light.webp" dark="/images/create-laravel-1-dark.webp" alt="新建站点对话框的项目步骤：选中 Laravel 图块，语言选择 PHP，项目名称为 bookings，位置为 ~/Sites，PHP 8.4，HTTPS 已开启" />

**下一步**会检查项目模板所需的工具链。如果缺少工具，**缺少的工具**这一步会列出每个工具，**安装缺少的工具**会安装它们（只安装一次，不改动你的 Shell 配置文件；Laravel Rust 所需的 rustup 是例外，它会把 `~/.cargo/bin` 加入配置文件）。对于 Laravel Go，它会列出 Go，提供**安装 Go**，或者在 Yerd 的 Go 低于 1.27 时提供**更新 Go**；已安装的 Laravel CLI 低于 0.5.0 时提供**更新 Laravel CLI**，然后继续进入**选项**。你已经[在外部安装](./tooling#external-tools)的工具（例如全局 Composer）也算数。

**创建站点**会把对话框切换为进度视图：每个阶段完成后会打勾，正在运行的阶段下方显示安装程序的最新输出，**隐藏日志** / **显示日志**用于切换完整日志。运行期间可以关闭对话框或离开站点页面，创建会在后台继续，侧边栏的活动指示器会显示进度，完成或失败时会有通知；重新打开**新建站点**会显示其进度。同一时间只能创建一个站点。同样，在**安装缺少的工具**运行时关闭对话框，安装也会继续，重新打开时会显示进度。完成后，对话框会显示 URL 和摘要，并提供**在编辑器中打开**、**Finder** 和**打开站点**。如果失败，**返回**会回到“选项”，并保留你的选择。

<ThemedImage light="/images/create-laravel-3-light.webp" dark="/images/create-laravel-3-dark.webp" alt="新建站点对话框正在创建 storefront.test：预检已完成，正在生成项目骨架，下方是安装程序的日志" />

### Laravel {#laravel}

::: tip 前提条件
创建 Laravel 站点需要 8.3 到 8.5 之间的 PHP 版本、**Composer** 和 **Laravel 安装器**，后者由 Yerd 自己的 Composer 构建。缺少 Node、Bun 或 pnpm 时，前端构建会自动安装。pnpm 还需要 Node，因此选择 pnpm 时会安装两者中缺少的那一个（`PATH` 中已有的 Node 也算数）。
:::

Laravel 的**选项**：

- **入门套件**：**无**（基础项目骨架，不含身份验证脚手架）、官方的 **React**、**Vue** 或 **Svelte** 套件（Inertia + TypeScript）、**Livewire**（Blade + PHP），或者用**社区套件**从任意 `--using <package>` 生成项目。
- **身份验证**（选择了套件时）：**内置**、**WorkOS** 或**无**（仅限官方套件：安装不含身份验证脚手架的空白版本，因此会隐藏“团队功能”和类组件选项），另外还有**团队功能**，以及 Livewire 专用的**独立的 Livewire 类组件**。
- **测试**：**Pest** 或 **PHPUnit**。
- **数据库**：SQLite、MySQL、MariaDB、PostgreSQL 或 SQL Server。
- **前端依赖**：前端的安装和构建方式，适用于所有套件（每个套件都带有 Vite 构建）：**npm**（默认）、**Bun**、**pnpm**，或者选择**稍后安装**跳过这一步。
- **Node 版本**：安装了两个或更多 Yerd [Node 版本](./node)且没有跳过前端时显示，可选**默认**或某个具体版本，用于构建并保存为新站点的 [Node 版本](./node#per-site-versions)。
- **初始化 Git** 和 **Laravel Boost**（安装 [Boost](https://laravel.com/docs) 以使用 AI 辅助编码）。

**Yerd 将执行的操作**提示条会显示由你的选择生成的 `laravel new` 命令，以及 Yerd 会在其前后安装的内容。进度阶段依次为**正在预检** → **正在生成项目骨架** → **正在向 Yerd 注册** → **已就绪**。

<ThemedImage light="/images/create-laravel-2-light.webp" dark="/images/create-laravel-2-dark.webp" alt="新建 Laravel 站点的选项步骤：Vue 入门套件、内置身份验证、Pest、SQLite、npm、Node 版本选择器，以及“Yerd 将执行的操作”提示条" />

<ThemedImage light="/images/create-laravel-4-light.webp" dark="/images/create-laravel-4-dark.webp" alt="已完成的新建 Laravel 站点对话框：storefront.test 已就绪，带有在编辑器中打开、Finder 和打开站点" />

### WordPress {#wordpress}

::: tip 前提条件
创建 WordPress 站点需要一个 PHP 版本和 **WP-CLI**。WP-CLI 必须是 Yerd 自己构建的版本：Yerd 直接运行它，而不是通过 `PATH` 中的 `wp`，因此[在外部安装](./tooling#external-tools)的 `wp` 不算数，你自己的副本也不会被改动。WP-CLI 由 Yerd 的 **Composer** 构建，所以在 WP-CLI 尚需安装时，Composer 也会列出，参见[开发工具](./tooling)。
:::

在“项目”这一步的**选择项目模板**中选择 **WordPress**；只会列出 WordPress 支持的 PHP 版本。

<ThemedImage light="/images/create-wordpress-1-light.webp" dark="/images/create-wordpress-1-dark.webp" alt="新建站点对话框的项目步骤，选中 WordPress，项目名称为 journal" />

WordPress 的**选项**：

- **站点标题**：WordPress 自己的站点名称，在安装时设置。
- **管理员用户名** / **管理员邮箱** / **管理员密码**：第一个管理员账号。**生成**会填入随机密码；无论对话框发送了什么，守护进程都会在服务器端重新验证这三项。
- **核心版本**：与所选 PHP 兼容的某个 WordPress 版本，或者**最新版**；以及**语言和地区**（例如 `en_US`、`en_GB`）。
- **数据库引擎**：**MySQL** 或 **MariaDB**（WordPress 核心本身只支持这两种），会预先选中已在运行的那一个。
- **数据库名称**和**数据表前缀**：在你修改之前，数据库名称由项目名称推导而来。

Yerd 会在创建站点的过程中配置数据库，如果所选引擎尚未运行，会先安装并启动它，参见[服务与数据库](./services)。然后它运行 WP-CLI 的 `core download`/`config create`/`core install`，并设置固定链接。阶段依次为**正在预检** → **正在配置数据库** → **正在下载 WordPress** → **正在配置** → **正在安装** → **正在向 Yerd 注册** → **已就绪**，完成界面还会增加 **WP Admin**，用于以刚创建的管理员身份登录（见下文）。

<ThemedImage light="/images/create-wordpress-2-light.webp" dark="/images/create-wordpress-2-dark.webp" alt="新建 WordPress 站点的选项步骤：站点标题、管理员用户名、邮箱和密码、核心版本、语言和地区，以及 MySQL 数据库设置" />

<ThemedImage light="/images/create-wordpress-3-light.webp" dark="/images/create-wordpress-3-dark.webp" alt="新建站点对话框正在创建 journal.test：数据库已配置，WordPress 已下载，正在配置" />

<ThemedImage light="/images/create-wordpress-4-light.webp" dark="/images/create-wordpress-4-dark.webp" alt="已完成的新建 WordPress 站点对话框：journal.test 已就绪，带有在编辑器中打开、Finder、WP Admin 和打开站点" />

### Laravel Rust {#laravel-rust}

::: tip 前提条件
创建 Laravel Rust 站点需要 **rustup** 和 **Rust 1.99 或更新版本**。缺少 Node 时 Yerd 会安装它，并在首次使用时下载 Laravel CLI。
:::

在**选择项目模板**中选择 **Laravel**，输入**项目名称**，然后在**语言**中选择 **Rust**。“项目”这一步不再显示 PHP 选择器，因为应用运行自己的服务器；名称必须以字母开头，只能包含字母、数字和 `-`。

<ThemedImage light="/images/create-laravel-rust-1-light.webp" dark="/images/create-laravel-rust-1-dark.webp" alt="新建站点对话框的项目步骤：选中 Laravel 图块，语言选择 Rust，项目名称为 orders，位置为 ~/Sites，HTTPS 已开启，没有 PHP 版本选择器" />

Laravel Rust 的**选项**只有**数据库**：**SQLite**（默认）、**PostgreSQL** 或 **MySQL**，后两者使用 Yerd 的服务，并创建以站点命名的数据库。阶段依次为**正在预检** → **正在配置数据库**（仅限 PostgreSQL 和 MySQL）→ **正在生成项目骨架** → **正在配置** → **正在迁移** → **正在向 Yerd 注册** → **已就绪**。包含每一步说明的完整演练，参见[新建 Laravel Rust 站点](./laravel-rust#create-a-new-laravel-rust-site)。

### Laravel Go {#laravel-go}

::: tip 前提条件
创建 Laravel Go 站点需要 **Go 1.27 或更新版本**，并且在已安装 Laravel CLI 的情况下，需要 0.5.0 或更新版本的 **Laravel CLI**。缺少 Node 时 Yerd 会安装它，并在首次使用时下载最新的 Laravel CLI。
:::

在**选择项目模板**中选择 **Laravel**，输入**项目名称**，然后在**语言**中选择 **Go**。与 Laravel Rust 一样，没有 PHP 选择器，名称必须以字母开头，只能包含字母、数字和 `-`。**选项**只有**数据库**：**SQLite**（默认）、**PostgreSQL** 或 **MySQL**。完整演练参见[新建 Laravel Go 站点](./laravel-go#create-a-new-laravel-go-site)。

<ThemedImage light="/images/create-laravel-go-1-light.webp" dark="/images/create-laravel-go-1-dark.webp" alt="新建站点对话框的项目步骤：选中 Laravel 图块，语言选择 Go，项目名称为 orders，位置为 ~/Sites，HTTPS 已开启，没有 PHP 版本选择器" />

### CodeIgniter、CakePHP 和 Slim {#codeigniter-cakephp-and-slim}

这些框架通过 `composer create-project` 从框架的官方 Composer 模板生成；除了“项目”这一步之外没有其他选项。

| 框架 | 模板 | PHP |
|---|---|---|
| CodeIgniter 4 | `codeigniter4/appstarter` | 8.1+ |
| CakePHP | `cakephp/app` | 8.1+ |
| Slim 4 | `slim/skeleton` | 7.4+ |

::: tip 前提条件
需要框架支持的 PHP 版本和 **Composer**。[在外部安装](./tooling#external-tools)的 Composer 也可以。
:::

Web 根目录会自动检测：CodeIgniter 和 Slim 为 `public/`，CakePHP 为 `webroot/`。新建的 CodeIgniter 站点还会根据其 `env` 模板创建 `.env`，其中 `CI_ENVIRONMENT = development`，`app.baseURL` 设为站点的 URL，以便在开发时显示错误。之后切换 HTTPS 或更改站点的主域名时，Yerd 会同步更新生效中的 `app.baseURL`。已被注释掉的则保持不变。不会创建数据库。请像往常一样在项目中配置数据库，参见[服务与数据库](./services)。

## WordPress 一键管理员登录 {#wordpress-one-click-admin-login}

通过**新建站点**创建的 WordPress 站点默认开启**一键管理员登录**：打开 **WP Admin** 会直接以站点管理员身份登录，而不是显示 WordPress 自己的登录界面。已有或托管的 WordPress 站点也可以用同样的方式选择启用。

- WordPress 站点的详情面板在 **⋯** 菜单中有 **WP Admin**，一键登录开启时，它会以已登录状态打开站点的 `/wp-admin/`。
- 在详情面板的**环境**卡片中开启或关闭此功能，并选择以**谁**的身份登录：**WordPress 自动登录**开关和**登录身份**选择器（默认为最早创建的管理员）。如果无法读取管理员列表（例如站点的数据库已停止），卡片会说明情况并提供**重试**链接，你的设置保持不变。

<ThemedImage light="/images/site-wordpress-light.webp" dark="/images/site-wordpress-dark.webp" alt="WordPress 站点 blog.test 的详情面板，WordPress 自动登录开关已开启，登录身份设为 Alex Morgan" />

::: info 工作原理
打开 **WP Admin** 时会生成一个短时有效、只能使用一次的登录令牌，并附加到 `/wp-admin/` URL 上。代理在第一个请求中识别并消耗该令牌，先完成登录再重定向；令牌永远不能第二次使用，在那个请求之外也不起任何作用。如果解析器已关闭（[本地主机访问](./localhost-access)），或者令牌因任何原因生成失败，**WP Admin** 会退回到 WordPress 的普通登录界面。
:::

## 通过命令行 {#from-the-command-line}

站点页面中的每项操作都对应一条 `yerd` 命令。它们是针对同一个守护进程的相同操作，因此你在这里做的任何更改都会立即显示在应用中。

### 托管目录 {#parking-a-directory}

`yerd park <dir>` 把一个目录注册为**托管根目录**。它的每个直接子目录都会成为一个以文件夹命名的站点：

```sh
yerd park ~/Sites
#   ~/Sites/blog      ->  http://blog.test
#   ~/Sites/shop      ->  http://shop.test
#   ~/Sites/my-app    ->  http://my-app.test
#   ~/Sites/laravel.com          ->  http://laravel.test
#   ~/Sites/example.mysite.com   ->  http://example-mysite.test
```

新增一个文件夹，它的站点就会上线；删除文件夹，站点就会消失。子文件夹就是文档根目录。

以域名命名的文件夹会去掉其公共后缀：`.com`、`.co.uk`、`.app`、`.github.io`，以及[公共后缀列表](https://publicsuffix.org/)（Public Suffix List）中的所有其他后缀（包括 `.us.com` 或 `.netlify.app` 这类托管服务后缀）。剩下的点以及站点名称不能包含的其他字符都会变为 `-`。没有已知后缀的文件夹保留通常的名称（`foo.local` 会变为 `foo-local.test`），只由后缀构成的文件夹（`com`）也一样。

如果较短的名称已被占用，无论是被另一个文件夹、[关联](#linking-a-directory)站点、[代理](./proxies)还是你为其他站点添加的域名占用，该文件夹都会改用完整名称。如果两个或更多文件夹会缩短成同一个名称，它们都不会获得这个名称：同时托管 `laravel.com` 和 `laravel.org` 时，它们分别是 `laravel-com.test` 和 `laravel-org.test`，只剩一个时才会恢复短名称。文件夹一旦以较短名称提供服务，Yerd 就会记住它占用了这个名称，因此之后新增的文件夹不会把名称抢走：在已有的 `laravel.com`（以 `laravel.test` 提供服务）旁边新增 `laravel.app`，它会成为 `laravel-app.test`；新增一个普通的 `laravel` 文件夹则会被隐藏（守护进程日志会说明是哪个文件夹占用了这个名称）。移除或重命名占用名称的文件夹即可释放它。

::: info 从早期版本升级
以域名命名的文件夹中的托管站点，会在新版本首次启动时更改名称（`laravel-com.test` 会变为 `laravel.test`）。Yerd 会把它们的收藏星标、分组、共享主机名和密码、站点级服务以及域名设置迁移到新名称，并在服务运行后，把 WordPress 站点的地址和 CodeIgniter 的 `app.baseURL` 指向新 URL。请更新书签以及应用中保存的其他 URL，例如 Laravel 的 `APP_URL`。以前被这类文件夹遮蔽的[代理](./proxies)（`laravel.com` 文件夹旁边的 `laravel-com` 代理），会在文件夹改用较短名称后开始提供服务。
:::

::: tip 提示
可以托管多个根目录。它们的子文件夹共同组成一个扁平的 `.test` 名称空间。
:::

要停止为某个托管根目录提供服务，请取消托管。这只会移除托管根目录，不会影响任何关联站点：

```sh
yerd unpark ~/Sites
```

取消托管时会精确匹配保存的路径。如果不确定注册的是什么，请先列出托管根目录：

```sh
yerd list parked
```

::: info 信息
`yerd list parked` 会显示每个托管根目录，包括空目录。空的根目录不会产生站点，因此不会出现在 `yerd sites` 中，但它仍处于托管状态。
:::

### 关联目录 {#linking-a-directory}

`yerd link <name> <dir>` 把单个目录注册为一个命名站点。名称会成为 `<name>.test`，该目录就是它的文档根目录：

```sh
yerd link my-app ~/code/my-app
#   ->  http://my-app.test
```

名称和目录都是可选的，省略时表示当前目录：

```sh
cd ~/code/my-app

yerd link              # links the cwd, named "my-app" after its folder
yerd link my-app       # same, with an explicit name
yerd link ../other-app # links a relative path, named "other-app" after its folder
```

由文件夹推导出的名称遵循与托管相同的规则，因此 `~/code/laravel.com` 会关联为 `laravel`。只提供一个位置参数时，如果它包含路径分隔符或者是 `.`/`..`，就会被视为目录（名称由其文件夹推导）；否则会被视为纯名称，并关联当前目录。Web 根目录检测（Laravel 为 `public/` 等，参见 [Web 根目录](#web-root-the-served-directory)）会在站点首次关联时自动运行，因此 Laravel 应用的 `SERVED` 目录通常已经正确，无需额外执行 `yerd root`。

要移除站点，请按名称取消关联：

```sh
yerd unlink my-app
```

对于带有已提交 [`.yerd.toml`](./project-file) 的项目，请改为运行 [`yerd init`](../reference/cli/init)：它会关联文件夹，并应用文件中声明的 PHP 版本、HTTPS、域名和服务。

### 站点名称规则 {#site-name-rules}

站点名称是单个 DNS 标签，在发送到守护进程之前会先经过验证并转为小写（无效名称会作为用法错误失败，不会建立连接）：

- 只能包含 ASCII 字母、数字和连字符（`[a-z0-9-]`）。
- 不能包含点；名称是一个标签，而不是域名。
- 不能以连字符开头或结尾。
- 长度为 1-63 个字符。
- 不区分大小写：`My-App` 会以 `my-app` 保存和提供服务。

有效：`my-app`、`api2`、`wp-site`。无效：`my.app`、`my_app`、`-app`、`app-`。

::: warning 警告
名称必须唯一。由于名称会先转为小写，`Foo` 和 `foo` 会冲突，第二次注册会被视为重复。
:::

### 列出站点 {#listing-your-sites}

`yerd sites` 会列出每个站点（托管和关联），包括类型、PHP 版本、HTTPS 标志、实际提供服务的子目录和文档根目录：

```sh
yerd sites
```

```
NAME     KIND     PHP   SECURE   SERVED   DOCROOT
blog     parked   8.5   false    public   /Users/you/Sites/blog
my-app   linked   8.3   true     /        /Users/you/code/my-app
shop     parked   8.5   false    public   /Users/you/Sites/shop
```

`SERVED` 列是相对于文档根目录的 Web 根目录；`/` 表示直接使用项目根目录提供服务。

站点按名称排序输出；注册表为空时输出“暂无站点”。添加 `--json` 可获得机器可读的输出：

```sh
yerd sites --json
```

### 命令参考 {#command-reference}

| 命令 | 作用 |
|---|---|
| `yerd park <dir>` | 托管一个目录；每个子文件夹都在 `<name>.test` 上提供服务。 |
| `yerd unpark <dir>` | 取消托管一个目录。关联站点不受影响。 |
| `yerd link [name] [dir]` | 把一个目录作为命名站点提供服务；两个参数都是可选的，省略时表示当前目录。 |
| `yerd unlink <name>` | 按名称移除站点。 |
| `yerd sites` | 列出每个站点（名称、类型、PHP、HTTPS 标志、实际提供服务的路径、文档根目录）。 |
| `yerd list parked` | 列出托管根目录，包括空目录。 |
| `yerd secure <name>` / `yerd unsecure <name>` | 为站点开启 / 关闭 HTTPS。 |
| `yerd root <name> <path>` | 设置站点实际提供服务的目录（Web 根目录）。 |
| `yerd root <name> --auto` | 让站点恢复自动检测 Web 根目录。 |
| `yerd domain <list\|add\|remove\|primary\|reset>` | 管理站点的域名（主域名、别名、子域名、通配符）。参见[域名](../reference/cli/domains)。 |

按站点设置 PHP 版本，请参见 [PHP 版本](./php-versions)。完整命令参见 [CLI 参考](../reference/cli/sites)。

## 路由的工作方式 {#how-routing-works}

Yerd 会规范化 `Host:` 头，并按以下规则将其解析到某个站点。

### `.test` 顶级域 {#the-test-tld}

Yerd 默认在 `.test` 上提供服务，这是一个保留的顶级域，可以安全地用于本地开发。只有以配置的顶级域结尾的主机才会被解析：

```
blog.test        ->  site "blog"
blog.example     ->  no match (wrong TLD)
blog.notthetest  ->  no match (suffix collision doesn't count)
```

单独的顶级域（`test` 或 `test.`）没有站点标签，永远不会被解析。

::: info 信息
顶级域可以配置（例如 `dev.local`）；默认是 `.test`，`yerd status` 会显示当前生效的顶级域。关于 `*.test` 请求如何到达守护进程，参见 [DNS 与 .test 域名](./dns)。
:::

### 主机清理 {#host-cleanup}

匹配不区分大小写，并能容忍客户端发送的一些表面差异。匹配之前，Yerd 会：

- 把主机转为小写（`FOO.TEST` 匹配 `foo`）。
- 去掉端口（`foo.test:8443` 会变为 `foo.test`；末尾单独的 `:` 也没问题）。
- 去掉一个末尾的 FQDN 点（`foo.test.` 会变为 `foo.test`）。

不可能是 `.test` 名称的主机永远不会匹配：IPv6 字面量（`[::1]`）、非 ASCII 字符（`föö.test`）、空主机、以点开头的主机，或者端口格式错误的主机（`foo.test:abc`）。

### 域名、子域名和通配符 {#domains-subdomains-and-wildcards}

默认情况下，站点**只**响应一个主机：它的根域名 `<name>.test`。站点可以拥有多个域名，也可以响应子域名和通配符，但每一个都必须**显式**注册，即通过 [`yerd domain`](../reference/cli/domains) 注册。确认主机以 `.test` 结尾后，Yerd 会先进行一次精确查找，再进行一次单级通配符查找：

```text
foo.test          ->  foo            (exact apex)
corp.test         ->  foo            (only if `corp` was added to foo)
api.foo.test      ->  no match       (404 by default; subdomains are not implicit)
api.foo.test      ->  foo            (once `*.foo.test` is added to foo)
x.api.foo.test    ->  no match       (a wildcard matches one label; needs `*.api.foo.test`)
```

**这一点在 v2 中有所改变**。早期版本会让每个子域名隐式回落到其父站点。这种兜底行为已经取消：在注册之前，`api.foo.test` 会返回 404。要为某个站点恢复旧行为，请运行 `yerd domain add foo '*.foo.test'`。好处是 `foo.test` 和 `*.foo.test` 现在可以是**两个不同的站点**。

**精确匹配优先于通配符**。精确查找先运行，因此已注册的 `api.foo.test`（精确）会胜过另一个站点上的 `*.foo.test` 通配符。通配符永远不能作为站点的主（规范）域名，只有精确域名才能设为主域名。

通过 CLI 管理站点的域名：

```sh
yerd domain list blog                  # show blog's domains, primary marked
yerd domain add blog corp.test         # add an alias
yerd domain add blog '*.blog.test'     # add a wildcard (quote it for the shell)
yerd domain primary blog corp.test     # make corp.test the canonical address
yerd domain remove blog blog.test      # drop a domain (a site keeps >=1 exact)
yerd domain reset blog                 # back to the default apex only
```

对于 WordPress 站点，更改主域名还会改写其 `siteurl`/`home`。在桌面应用中，同样的功能位于站点详情面板的**域名**卡片，**添加域名**和每一行的**编辑**都会打开这个对话框：

<ThemedImage light="/images/site-domain-dialog-light.webp" dark="/images/site-domain-dialog-dark.webp" alt="添加域名对话框，已输入 api.acme-shop.test" />

完整的命令和规则参见[域名参考](../reference/cli/domains)。

### 文档根目录与实际提供服务的 Web 根目录 {#document-roots-and-the-served-web-root}

**文档根目录**是站点对应的项目目录：托管站点为其子文件夹，关联站点为你传给 `yerd link` 的路径。它会显示在 `yerd sites` 中。

实际提供给浏览器的目录是文档根目录下的 **Web 根目录**，对大多数现代框架来说，这是一个子目录，而不是项目根目录本身。Yerd 会自动检测它（参见下文的 [Web 根目录](#web-root-the-served-directory)），因此托管在 `~/Sites/blog` 的 Laravel 应用无需任何配置就会从 `~/Sites/blog/public` 提供服务。

### HTTPS 标志 {#the-secure-https-flag}

站点初始为不安全状态（仅 HTTP）。启用 HTTPS 后，站点会使用 Yerd 本地 CA 签发的证书通过 HTTPS 提供服务：

```sh
yerd secure my-app      # serve over HTTPS
yerd unsecure my-app    # back to HTTP only
```

::: tip 提示
`yerd secure` 会先把托管站点提升为受跟踪的（关联）条目，让标志有地方保存，然后再切换它。关于 CA 和站点证书的工作方式，参见 [HTTPS 与证书](./https)。
:::

## Web 根目录（实际提供服务的目录） {#web-root-the-served-directory}

大多数 PHP 框架并不从项目根目录提供服务，而是把前端控制器放在子目录中，让应用代码留在文档根目录之外。Yerd 会自动检测正确的目录并以它提供服务，因此你无需手动配置 Web 服务器：

| 框架 | 提供服务的目录 |
|---|---|
| Laravel、Symfony（4+）、CodeIgniter 4 | `public/` |
| CakePHP | `webroot/` |
| Drupal（Composer）、Yii2 | `web/` |
| Magento 2 | `pub/` |
| WordPress、纯 PHP | 项目根目录 |

检测在守护进程中进行，会在站点注册时以及项目发生变化时运行：它读取 `composer.json`，查找框架标志文件（`artisan`、`wp-config.php`、`bin/console` 等），并在常规子目录中探测前端控制器（`index.php`）。暂时没有可检测内容的站点（空文件夹）会先从项目根目录提供服务，Yerd 会持续监视它，因此**把项目克隆到托管目录中后，大约一秒内它就会从正确的目录提供服务，无需重启，也无需刷新**。

实际提供服务的路径会显示在 `yerd sites` 中（`SERVED` 列，`/` 表示项目根目录本身）。

::: info 静态文件直接提供
解析到所服务根目录下真实文件的请求（样式表、图片、`favicon.ico`、编译后的 JS 等）会由代理直接从磁盘返回，并附带推测出的 `Content-Type`，完全不经过 PHP。对目录的请求（包括站点根目录）在该目录中没有 `index.php` 时，会退回到该目录中的 `index.html` 或 `index.htm`，因此纯静态站点（完全不用 PHP）无需额外配置即可运行。其他所有请求都交给框架的前端控制器（`index.php`）处理。PHP 源文件永远不会作为静态内容返回。符号链接可以指向站点项目目录内的任何位置，因此 Laravel 的 `public/storage -> ../storage/app/public` 链接无需额外设置即可使用；但完全跳出项目目录的符号链接会被拒绝，并返回一个注明所请求路径的明确 `403 Forbidden`，而不是悄悄交给 PHP 处理。在 PHP 站点上，路径中带有以点开头片段的请求（`.git`、`.env`、`.htpasswd` 等，但不包括 `.well-known`）会得到 `403 Forbidden`，而不是静态文件、目录索引或前端控制器；符号链接解析到隐藏文件或目录的静态文件也会被拒绝。不过，这类符号链接仍可以解析到直接位于 `node_modules` 下的包管理器存储目录（例如 `.pnpm`）。`.php` 片段之后的文本（`PATH_INFO`）会原样传递。
:::

::: info 目录请求会重定向到带斜杠的地址
在以**直接**模式运行的站点上（关闭前端控制器，可以通过 URL 直接执行指定的 `.php` 文件），对真实目录的 `GET /sub` 请求会返回 `301`，重定向到 `/sub/`，与 Apache 的 `DirectorySlash` 和 nginx 的 `try_files $uri $uri/` 完全一致。带斜杠的地址随后照常解析：有 `sub/index.php` 时使用它，否则使用 `sub/index.html`。这正是让多目录的旧式 PHP 应用正常运行的关键：没有这一机制时，`/sub` 会回落到*根目录*的 `index.php`，而根脚本会重定向到子目录的应用就会一直循环，直到浏览器放弃。

前端控制器站点有意不受影响：在这类站点中，`/sub` 是框架路由，而不是目录。重定向也只限于 `GET` 和 `HEAD`，因此 `POST` 永远不会被重定向。
:::

### 覆盖实际提供服务的路径 {#overriding-the-served-path}

当检测结果有误，或者项目布局不同寻常时，可以显式设置实际提供服务的目录：

```sh
yerd root my-app public      # serve my-app.test from <docroot>/public
yerd root my-app web/app     # a nested directory is fine
yerd root my-app --auto      # forget the override; go back to auto-detection
```

不带路径的 `yerd root <site>` 同样会恢复自动检测。路径相对于站点目录（也可以使用该目录内的绝对路径）；Yerd 会验证它解析到项目**内部**的目录，并拒绝任何跳出项目的路径。手动覆盖始终优先，重新检测也永远不会覆盖它。

::: tip 在桌面应用中
[站点视图](./desktop-app#sites)会在站点详情面板中显示实际提供服务的路径，其 **⋯** 菜单 → **更改 Web 根目录…** 可以直接设置该路径；把输入框留空即可恢复自动检测。
:::

<ThemedImage light="/images/site-web-root-light.webp" dark="/images/site-web-root-dark.webp" alt="更改 Web 根目录对话框，Web 根目录为 public" />

## 路由规则 {#routing-rules}

检测和 Web 根目录覆盖了常见的项目布局，但有两种结构需要规则。

**带有嵌套应用的旧式门户**，即在子目录中长出 Yii 或 CodeIgniter API 的旧 PHP 站点，有*两个*前端控制器，但只有根目录的那个会被自动找到。一条规则可以把其余请求指向嵌套的前端控制器：

```sh
yerd route add portal /api api/index.php
# portal.test/api/user/login  → api/index.php (POST included)
# portal.test/anything-else   → the root index.php
```

**JavaScript 单页应用**（SPA）需要让 History API 深层链接返回应用外壳：

```sh
yerd route add dashboard / index.html
# dashboard.test/settings/profile → index.html
```

规则只在请求没有匹配到真实文件时才生效，因此资源文件和真实目录始终优先。Web 根目录中有 `index.html` 而没有 `index.php` 的站点，无需任何规则就会自动获得 SPA 行为。

在桌面应用中，站点的 **⋯** 菜单 → **路由规则…** 会列出规则，可以添加和移除规则，其中还有**通过前端控制器路由**开关：

<ThemedImage light="/images/site-routing-rules-light.webp" dark="/images/site-routing-rules-dark.webp" alt="portal.test 的路由规则对话框，前端控制器开关已开启，规则把 /api 发送到 api/index.php，把 /reports 发送到 reports/index.html" />

完整语义参见[路由规则](../reference/cli/routes)。请注意，这与[反向代理路径规则](./proxies)不同，后者转发到另一个正在运行的服务，而不是站点内的某个文件。

## 响应头 {#response-headers}

站点可以在每个响应中发送额外的 HTTP 头。最常见的情况是两个本地站点之间的 CORS，即 `app.test` 上的前端调用 `api.test` 上的后端：

```sh
yerd header set api Access-Control-Allow-Origin https://app.test
# every api.test response now carries Access-Control-Allow-Origin: https://app.test
```

配置的响应头会替换应用发送的同名响应头，并且同样适用于 PHP 响应、静态文件、Yerd 自己的错误页面和重定向。可以在桌面应用站点详情面板的**响应头**卡片中设置（每一行都有**编辑**和**移除**；**添加响应头**会打开一个对话框），完整语义参见[响应头](../reference/cli/headers)。

<ThemedImage light="/images/site-header-dialog-light.webp" dark="/images/site-header-dialog-dark.webp" alt="添加响应头对话框，名称为 Access-Control-Allow-Credentials，值为 true" />

## 流式响应（SSE / Livewire `wire:stream`） {#streaming-responses-sse-livewire-wire-stream}

流式响应会在 PHP 刷新输出时直接透传：服务器发送事件（SSE）、`response()->stream()`、Livewire 的 `wire:stream` 以及逐 token 输出的 AI 内容都会增量到达浏览器。无需开启任何设置，也无需发送任何头：`X-Accel-Buffering: no` 没有必要（Yerd 会消耗它而不是转发），未设置 `Content-Length` 的响应会以分块方式发送。

每个打开的流在保持打开期间都会占用一个 PHP-FPM 工作进程，因此一个持有多个事件流的页面，或者在同一页面上打开的几个标签页，都可能达到每个版本 16 个工作进程的上限，导致后续请求排队等待。如果经常使用流式响应，请用 [`yerd php pool`](./php-versions#pool-size) 调高上限。

如果流仍然一次性到达，说明缓冲发生在应用一侧。请检查 `output_buffering`、框架安装的所有 `ob_*` 处理程序，以及会为压缩而缓冲的 `zlib.output_compression`：

```php
while (ob_get_level() > 0) {
    ob_end_flush();
}
flush();
```

## 相关内容 {#related}

- [项目文件](./project-file)：提交 `.yerd.toml`，让 `yerd init` 在克隆后完成项目设置。
- [PHP 版本](./php-versions)：设置全局默认版本，并把站点固定到某个版本。
- [路由规则](../reference/cli/routes)：嵌套前端控制器和 SPA 深层链接。
- [响应头](../reference/cli/headers)：在每个响应中添加自定义响应头，例如 CORS。
- [HTTPS 与证书](./https)：本地 CA 和 `secure` 标志。
- [DNS 与 .test 域名](./dns)：`*.test` 请求如何到达守护进程。
- [配置参考](../reference/configuration)：站点和顶级域的存储位置。
