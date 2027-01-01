# 项目文件参考（.yerd.toml） {#project-file-reference-yerd-toml}

`.yerd.toml` 是可提交的按项目文件，由 [`yerd init`](./cli/init) 和桌面应用读取。它位于项目的根目录中（即你关联的文件夹，而不是其 `public/` Web 根目录）。本页列出每个键和规则；[项目文件指南](../guide/project-file)解释了工作流程。

::: tip 与 `yerd.toml` 不同
[`yerd.toml`](./configuration) 是 Yerd 自己的按用户状态，由守护进程拥有。`.yerd.toml` 是一个你提交到代码库的小型项目文件。应用它会写入 `yerd.toml` 中该站点的状态；请求始终根据 `yerd.toml` 提供，绝不会根据项目文件提供。
:::

## 示例 {#example}

```toml
# Yerd project file. Commit it, then teammates run `yerd init`.
# Reference: https://yerd.app/reference/project-file

name = "acme"
php = "8.4"
secure = true
node = "22"
domains = ["*.acme", "admin.acme"]
extensions = ["imagick", "redis"]

[headers]
Access-Control-Allow-Origin = "*"

[proxy_rules]
"/app" = "http://127.0.0.1:3000"

[services]
mysql = "8.4"
redis = "*"

[[processes]]
name = "vite"
command = "npm run dev"
ready = { file = "public/hot" }
```

## 字段 {#fields}

每个键都是可选的。空文件也是有效的，会以文件夹名称关联该文件夹。

| 键 | 类型 | 校验 | 应用时 | 由谁保存到本地文件 |
| --- | --- | --- | --- | --- |
| `name` | 字符串 | 一个[站点名称](../guide/sites#site-name-rules)。它会像托管文件夹的名称一样被规范化（转为小写，其他字符变为连字符），规范化后不剩任何有效字符的名称会被拒绝。 | 以该名称关联新文件夹；缺省时使用文件夹名称。名称不同的托管文件夹会以该名称关联。已经以其他名称关联的文件夹保持不变，并给出警告。 | 从不保存。它不能在本地设置；导出只在它缺省时填写。 |
| `php` | 字符串 | PHP 版本，格式为 `"major.minor"`（例如 `"8.3"`）。 | 如果缺少该版本则安装它（旧版本除外），然后为站点设置该版本。缺省时不改动站点的 PHP。 | `yerd use` |
| `secure` | 布尔值 | | 开启或关闭 HTTPS。缺省时保持原样。 | `yerd secure` / `yerd unsecure` |
| `node` | 字符串 | Node 选择器：主版本（`"22"`）、次版本或完整版本（`"22.12.0"`）、`"node"`（最新）、`"lts/*"` 或 `"lts/<codename>"`。 | 如果没有已安装的匹配版本，则安装一个，然后将其保存为站点的 Node 偏好。缺省表示 Yerd 不为该项目管理 Node。 | `yerd node use <v> --site` 设置它；`yerd node unset --site` 移除它。 |
| `domains` | 字符串数组 | **不带 TLD** 的域名：`"admin.acme"`、`"*.acme"`、`"acme-api"`。重复项会被丢弃。以你的 TLD 结尾的域名（`"admin.acme.test"`）会在应用任何内容之前被拒绝。 | 每个域名都会追加你的 TLD 后添加到站点。另一个站点正在提供的域名会产生警告。 | `yerd domain add` / `remove` / `reset`；`yerd domain primary` 会添加新域名（不存储哪个是主域名） |
| `extensions` | 字符串数组 | 由小写字母、数字和 `_` 组成的 PHP 模块名称。重复项会被丢弃。 | 只针对站点的 PHP 版本进行检查。缺少的扩展会产生警告。 | 不保存。 |
| `[headers]` | 表，名称 = 值 | 每一项都必须是有效的[响应头](./cli/headers#validation)；仅大小写不同的两个名称会被拒绝。 | 每一项都会设置到站点上，替换同名的响应头。 | `yerd header set` / `remove` |
| `[proxy_rules]` | 表，路径前缀 = URL | 以 `/` 开头的路径前缀和 `http://` 或 `https://` 上游，与 [`yerd proxy add`](./cli/proxies) 相同。两条规则不能共用一个前缀。 | 每一条都会被添加；站点已有、但上游不同的前缀会被改为指向新上游。 | 对路径规则执行 `yerd proxy add` / `edit` / `remove` |
| `[services]` | 表，引擎 = 版本 | 引擎为 `mysql`、`mariadb`、`postgres`、`mongodb`、`clickhouse`、`redis`、`meilisearch`、`elasticsearch` 之一。版本为 `"*"` 或带点的前缀，例如 `"8.4"`。 | 参见[服务版本](#service-versions)。 | 不保存。 |
| `idle_timeout` | 整数 | 分钟数，至少为 1。 | 设置站点[进程](../guide/site-processes)的空闲超时。缺省时不改动。 | `yerd processes settings --idle-timeout <MINUTES>` 设置它；`--idle-timeout default` 移除它。 |
| `[[processes]]` | 表数组 | 参见[进程](#processes)。 | 在你确认命令后添加或更新每个进程，然后按文件中的顺序排列它们，因为 `run` 进程按该顺序运行。站点有而文件中没有的进程保持不变，排在它们之后。 | 不保存。导出会保留文件中已声明的进程，不会添加站点自身的进程。 |
| `[worktrees]` | 表 | 参见[工作树](#worktrees)。 | 不应用。Yerd 在初始化项目的 git 工作树时，从主检出目录读取它。 | 不保存。 |

最后一列列出会把该键保存到 [`.yerd.local.toml`](#local-overrides) 的命令（或桌面应用中的相同更改）。它们从不更改 `.yerd.toml` 本身。

其他任何键都会报错并指出该键，因此像 `phpp` 这样的拼写错误会明确失败，而不会被忽略。没有表示 schema 版本的键。

### 服务版本 {#service-versions}

版本会与确切的已发布标签（`8.4.9`、`17.10`）**逐段**匹配：

| 值 | 匹配 | 不匹配 |
| --- | --- | --- |
| `"8.4"` | `8.4.0`、`8.4.9` | `8.40.1`、`8.3.2` |
| `"8"` | `8.0.2`、`8.4.9` | `9.0.0` |
| `"*"` | 任何版本 | |

应用时，对每个服务：

- 已安装匹配的版本：如果它没有运行，则启动它；
- 未安装任何版本：安装并启动与该值匹配的最新可用版本；
- 只安装了不匹配的版本：给出包含 `yerd service change-version <engine> <version>` 命令的警告，不做任何更改；
- 服务被设置为运行一个不匹配的版本：给出同样的警告，即使磁盘上也有匹配的版本（只有它正在运行的版本才算数）；
- 未安装任何版本，且没有匹配的可用版本：该项失败。

MongoDB 的可用版本只有每个发布系列的当前补丁版本（参见 [MongoDB](../guide/services#mongodb)），因此请固定主版本或次版本（`"8"`、`"8.0"`），它会解析为最新的匹配版本，而不要固定完整的补丁版本，因为一旦 MongoDB 发布了下一个补丁版本，就无法再新安装它。已安装的匹配版本仍然满足固定要求，因为会先检查已安装的版本，再检查版本源。安装 MongoDB 时，应用输出中会加入其 SSPL 许可证声明。

ClickHouse 同样只提供它所列出的每个发布系列的最新补丁版本（参见 [ClickHouse](../guide/services#clickhouse-versions)），因此请固定一个发布系列，例如 `clickhouse = "26.8"`。

Elasticsearch 只提供最新发布的 9.x 和 8.19.x（参见 [Elasticsearch](../guide/services#elasticsearch-versions)），因此请固定一个主版本或 8.19 发布系列：`elasticsearch = "9"` 或 `elasticsearch = "8.19"`。安装 Elasticsearch 时，应用输出中会加入其 Elastic License 2.0 许可证声明。

### 进程 {#processes}

每个 `[[processes]]` 表就是一个[站点进程](../guide/site-processes)，字段与 [`yerd processes add`](./cli/processes#add-and-edit) 相同：

| 键 | 类型 | 必需 | 含义 |
| --- | --- | --- | --- |
| `name` | 字符串 | 是 | `[a-z0-9][a-z0-9_-]*`，最多 32 个字符，在文件中唯一。 |
| `command` | 字符串 | 是 | 命令行，通过用户的登录 shell 运行。 |
| `cwd` | 字符串 | | 相对于项目根目录的工作目录。必须位于项目根目录之内。 |
| `kind` | 字符串 | | `"daemon"`（默认）或 `"run"`。 |
| `mode` | 字符串 | | `"on_request"`（默认）、`"always"` 或 `"manual"`。 |
| `ready` | 内联表 | | `{ tcp = 5173 }`、`{ file = "public/hot" }` 或 `{ delay = 5 }`。缺省表示在全局存活检查之后仍在运行即可。 |
| `stop_signal` | 字符串 | | `"term"`（默认）、`"int"` 或 `"quit"`。 |
| `stop_grace` | 整数 | | 从发送停止信号到强制终止之间的秒数。缺省时使用全局默认值。 |

```toml
idle_timeout = 30

[[processes]]
name = "migrate"
command = "php artisan migrate --force"
kind = "run"

[[processes]]
name = "horizon"
command = "php artisan horizon"
stop_grace = 70
```

进程表中的其他任何键都会报错。

**确认**。项目文件中的进程是会在应用它的人的机器上运行的命令，因此绝不会被悄悄导入。`yerd init` 会完整打印每个进程（名称、类型、模式、工作目录和完整命令）并先询问；桌面应用显示同样的列表。Yerd 会存储你批准的这组进程的摘要，因此之后应用相同的进程时不会再次询问，而对它们的任何更改（命令、选项、顺序）都会再次询问。拒绝，或在没有终端的情况下运行 `yerd init`，会应用文件的其余部分，并跳过这些进程，同时给出警告。

### 工作树 {#worktrees}

`[worktrees]` 说明项目的新 git 工作树除了自己的检出内容之外还会得到什么。Yerd 只从主检出目录的 `.yerd.toml` 读取它。

```toml
[worktrees]
include = ["auth.json", "storage/keys"]

[worktrees.env]
SESSION_DOMAIN = ".{{domain}}"
```

| 键 | 类型 | 校验 | 含义 |
| --- | --- | --- | --- |
| `include` | 字符串数组 | 相对于项目根目录且位于其内部的路径，并且不能是 `.git`、`vendor` 或 `node_modules`。 | 要从主检出目录复制的、被 git 忽略的文件和文件夹。 |
| `[worktrees.env]` | 表，变量 = 值 | 有效的变量名，以及单行的值，其中除下列占位符外不含其他占位符。 | 要写入工作树 `.env` 的值。 |

值中可以使用以下占位符，示例对应 `shop.test` 的 `feature/a` 分支：

| 占位符 | 替换为 | 示例 |
| --- | --- | --- |
| <code v-pre>{{domain}}</code> | 工作树的域名。 | `feature-a.shop.test` |
| <code v-pre>{{scheme}}</code> | `http` 或 `https`。 | `https` |
| <code v-pre>{{branch}}</code> | 分支在域名中的形式。 | `feature-a` |
| <code v-pre>{{parent}}</code> | 主站点的名称。 | `shop` |
| <code v-pre>{{site}}</code> | 工作树的域名，各部分之间以 `_` 连接，可安全用于数据库名称。 | `feature_a_shop_test` |

工作树中的 `.yerd.toml` 也会在那里应用，但 `name`、`domains` 和 `processes` 除外，它们属于主站点。

### 扩展 {#extensions}

比较模块名称时不区分大小写，空格视为 `_`，并去掉开头的 `zend_`，因此 `opcache` 能匹配 PHP 的 `Zend OPcache`。满足以下条件之一的扩展视为可用：编译进了站点的 PHP 构建；是为该版本注册的[自定义扩展](./cli/php)；是 `xdebug` 且该版本已开启 Xdebug；或是 `pcov` 且该版本存在 Yerd 捆绑的 pcov。pcov 仅限 CLI：它通过 `phpcover` / `php<version>cover` 命令加载，不会在 `php` 或 PHP-FPM 中加载，应用时会对此给出说明。以其他方式加载的扩展（你自己添加到 `php.ini` 中的 `extension=` 行）不会被检测到，因为检查时运行的 PHP 不加载 ini 文件。否则，应用时会给出包含修复方法的警告：对于 `xdebug` 是 `yerd xdebug on <version>`，其他扩展是 `yerd php ext add <version> <path-to.so>`。

## 本地覆盖 {#local-overrides}

同一文件夹中的 `.yerd.local.toml` 保存这台机器与 `.yerd.toml` 的差异。项目已有 `.yerd.toml` 后，当你更改站点时，Yerd 会创建该文件，你也可以手动编辑它。请不要将它纳入版本控制：把 `.yerd.local.toml` 添加到你的 `.gitignore`。

此示例展示了所有键。实际文件只包含有差异的内容，并且绝不会同时包含 `php` 和 `removed.php`：

```toml
# Yerd local overrides for this machine. Add .yerd.local.toml to .gitignore; do not commit it.
# These win over .yerd.toml. Reference: https://yerd.app/reference/project-file#local-overrides

db_isolated = true

php = "8.3"
secure = false
node = "20"
domains = ["api.acme"]
idle_timeout = 60

[headers]
X-Debug = "1"

[proxy_rules]
"/app" = "http://127.0.0.1:4000"

[removed]
php = true
node = true
domains = ["admin.acme"]
idle_timeout = true
headers = ["X-Frame-Options"]
proxy_rules = ["/ws"]
```

各个值的语法和校验规则与 `.yerd.toml` 相同。应用项目时会以 `.yerd.toml` 为基础合并这两个文件：

| 键 | 在本地文件中设置 | 仅列在 `[removed]` 下 |
| --- | --- | --- |
| `php`、`node`、`idle_timeout` | 使用本地值。 | 忽略该键，因此应用时不改动站点的值。 |
| `secure` | 使用本地值。 | 不能移除。 |
| `domains` | 添加到已提交的域名中。 | 排除。 |
| `db_isolated` | 该检出是一个拥有自己数据库的 git 工作树。由 Yerd 写入；请不要手动设置。 | 不能移除。 |
| `[headers]` | 添加，或替换已提交的同名响应头（不区分大小写）。 | 排除。 |
| `[proxy_rules]` | 添加，或替换该前缀已提交的规则。 | 排除。 |

- 既已设置又列在 `[removed]` 下的项，视为已设置。
- 在 `.yerd.toml` 中没有对应内容的移除条目不起作用，但会保留下来，因此当该项重新出现时（例如切换分支后）仍然有效。
- 移除条目会阻止应用操作添加该项。如果站点上已经有该项，则不会将其去掉。

无论在顶层还是在 `[removed]` 下，任何其他键都是错误，并会指明该键。这包括 `name`、`extensions`、`services`、`processes` 和 `worktrees`，它们只能在 `.yerd.toml` 中设置。因此，本地文件不能添加或更改[进程](#processes)，也不影响确认步骤。

只有 `.yerd.local.toml` 而没有 `.yerd.toml` 时不起任何作用：`yerd init` 会将该文件夹视为没有项目文件。

## Yerd 如何写入这些文件 {#how-yerd-writes-the-files}

只有在你要求时，Yerd 才会写入 `.yerd.toml`：由 `yerd init` 向导或[导入](../guide/importing-from-other-tools)创建时，以及你使用 [`yerd init --export`](./cli/init#exporting-a-site) 或从桌面应用导出站点时。每次写入都以相同的方式渲染整个文件：

- 两行的头部注释；
- `name`、`php`、`secure`、`node`、`domains`、`extensions`、`idle_timeout`，按此顺序；
- 然后是 `[headers]`、`[proxy_rules]`、`[services]` 和 `[worktrees]` 表，最后是按声明顺序排列的 `[[processes]]` 表；
- 数组和表的键会排序，空的键和表会被省略。

`.yerd.local.toml` 以相同的方式渲染，带有自己的标题注释，`[removed]` 排在最后。只有当 `.yerd.toml` 存在，且对站点的更改改变了本地文件解析后的内容时，Yerd 才会写入它。如果某次更改使所有内容都恢复为已提交的值，已有的本地文件就只剩下标题注释。写入 `.yerd.toml` 后，导出会删除本地文件。

你自己添加的注释和格式在这两个文件中都不会被保留。文件以原子方式写入（先在同一文件夹中写入临时文件，再重命名），权限模式为 `0644`。

## 被拒绝的文件 {#refused-files}

Yerd 既不会读取也不会写入以下 `.yerd.toml` 或 `.yerd.local.toml`：

- 是符号链接或不是普通文件；
- 大于 64 KiB；
- 无法解析或校验失败。

`yerd init` 和桌面应用会把这样的文件报告为无效，并给出原因。被拒绝的 `.yerd.local.toml` 会在更改任何内容之前中止应用和导出；只要任一文件被拒绝，对站点的更改就不会保存到本地文件。

## 另请参阅 {#see-also}

- [项目文件指南](../guide/project-file)：工作流程、本地更改和限制。
- [`yerd init`](./cli/init)：该命令。
- [配置参考](./configuration)：Yerd 自己的 `yerd.toml`。
