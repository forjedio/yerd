# 配置参考 {#configuration-reference}

Yerd 把所有持久状态保存在一个 TOML 文件中：`yerd.toml`。本页说明该文件的位置、架构中的每个字段、默认值、架构版本与迁移的工作方式，以及保存如何保持安全。这里的所有内容都以 [`yerd-config`](/developer/crates/yerd-config) crate 为准。

::: tip 你很少需要手动编辑它
`yerd.toml` 归守护进程（`yerdd`）所有。日常使用中，你通过 [CLI](./cli/) 或[桌面应用](../guide/desktop-app)修改它，守护进程会以原子方式重写该文件。手动编辑也可以（Yerd 每次加载时都会重新解析并校验文件），但 CLI 更稳妥。
:::

::: tip 在找 `.yerd.toml`？
本页介绍的是 Yerd 自己的、按用户存放的 `yerd.toml`。你在项目中提交的 `.yerd.toml`（供 `yerd init` 使用的站点名称、PHP、服务等）在[项目文件参考](./project-file)中说明。
:::

## 配置文件的位置 {#where-the-config-file-lives}

该文件始终名为 `yerd.toml`，位于各操作系统下归当前用户所有的配置目录中：

| 操作系统 | 配置目录                                  | 完整路径                                               |
| ----- | ----------------------------------------- | ------------------------------------------------------ |
| macOS | `~/Library/Application Support/io.yerd.Yerd` | `~/Library/Application Support/io.yerd.Yerd/yerd.toml` |
| Linux | `$XDG_CONFIG_HOME/yerd`（默认 `~/.config/yerd`） | `~/.config/yerd/yerd.toml`                       |

这些路径来自 [`yerd-platform`](/developer/crates/yerd-platform) 的目录解析器，它使用 `directories` crate，限定符为 `io` / `yerd` / `Yerd`。该目录在守护进程第一次保存时按需创建，在此之前不保证存在。

守护进程在启动时解析一次路径；除非 `yerdd serve` 命令行传入了明确的路径，否则使用 `<config dir>/yerd.toml`。如果文件不存在，守护进程会从内置默认值启动，并在第一次更改时写入文件。

::: info 配置、数据与运行时
`yerd.toml` 是*配置*目录中唯一的文件。证书位于*数据*目录，日志位于*缓存*目录，IPC 套接字位于*运行时*目录。完整布局见 [Architecture](/developer/architecture) 和[守护进程](../guide/daemon)。
:::

## 顶层架构 {#top-level-schema}

下面的每个字段都与 `schema.rs` 中的字段一一对应。磁盘上的文件总是以 `version` 行开头，然后是标量键，最后是子表。

| 键          | TOML 类型            | 含义                                                               | 默认值         |
| ----------- | -------------------- | ----------------------------------------------------------------- | -------------- |
| `version`   | 整数                 | 磁盘上的架构版本。**必填**；本版本写入 `46`。 | `n/a (required)` |
| `tld`       | 字符串               | Yerd 的解析器所服务的 TLD。                                       | `"test"`       |
| `dns_port`  | 整数（u16）          | 内置 `.test` DNS 应答器使用的回环端口。                           | `1053`         |
| `update_channel` | 字符串          | 自我更新渠道：`"stable"` 或 `"edge"`。                            | `"stable"`     |
| `symlink_protection` | 布尔值      | 拒绝提供通过符号链接访问、且解析到站点文档根目录之外的资源或脚本。 | `true` |
| `mcp_enabled` | 布尔值             | 通过 MCP（`yerd mcp`）向本地 AI 智能体提供 Yerd 的工具。             | `false`        |
| `lan_enabled` | 布尔值             | 向局域网中的其他设备开放 `.test` 站点（[`yerd lan`](cli/lan)）。 | `false`   |
| `lan_setup_port` | 整数（u16）     | 局域网远程设备引导端点使用的端口。                                 | `7073`         |
| `language`  | 字符串               | CLI 和桌面应用的界面语言：`"en"`、`"fr"`、`"es"`、`"nl"`、`"de"` 或 `"zh"`（[`yerd language`](cli/language)）。 | 根据操作系统区域设置初始化（升级时为 `"en"`） |
| `db_snapshot_keep` | 整数（u32）   | 每个数据库保留多少个未命名的数据库快照（[`yerd db snapshot keep`](cli/db)）。必须为 1 或更大。 | `10` |
| `worktree_location` | 字符串        | Yerd 创建 git 工作树的位置：项目 `"inside"`（内部），或作为项目的 `"sibling"`（并列文件夹）。 | `"inside"` |
| `scanned_repos` | 字符串数组      | Yerd 已经扫描过其工作树的主检出目录。由守护进程维护。 | 空 |
| `ports`     | 表                   | HTTP / HTTPS 监听端口。                                           | `80` / `443`   |
| `php`       | 表                   | PHP 默认值、全局 ini 设置、按版本覆盖项和进程池设置。              | 见下文         |
| `parked`    | 表                   | 托管目录路径。                                                    | 空             |
| `linked`    | 表数组               | 明确关联的站点。                                                  | 空             |
| `overrides` | 表数组               | **托管**站点的按站点覆盖项。                                      | 空             |
| `services`  | 表                   | 每个服务一个 `[services.<id>]` 表；只有 `enabled` 开启的服务会在启动时运行。 | 空    |
| `mail`      | 表                   | 内置的邮件捕获 SMTP 服务器。                                      | 开启 / `2525`  |
| `dumps`     | 表                   | 扩展遥测设置：全局捕获开关、端口和捕获的信号。                    | 开启 / `2304`  |
| `tunnel`    | 表                   | 站点共享：Cloudflare 命名隧道、共享密码、隧道提供商。             | 空             |
| `groups`    | 表                   | 用户定义的站点分组和每个站点的分组归属。                          | 空             |
| `domains`   | 表                   | 每个站点和每个代理的域名集合（主域名、别名、子域名、通配符）。    | 空             |
| `proxies`   | 表数组               | 整站反向代理（`reverb.test` → 上游 URL）。                         | 空             |
| `proxy_rules` | 表                 | 按站点的路径前缀反向代理规则。                                    | 空             |
| `route_rules` | 表                 | 按站点的路径前缀路由规则（前缀 → 站点内的文件）。                  | 空             |
| `response_headers` | 表            | 每个站点和每个代理的自定义响应头（名称 + 值），添加到每个响应中。 | 空             |
| `network`   | 表                   | Yerd 下载及其运行的工具所用的出站 HTTP 代理。                      | 系统检测       |
| `favourites` | 表                  | 在桌面应用中收藏的站点。                                          | 空             |
| `added`     | 表                   | 每个站点的添加时间，供桌面应用的“最近添加”列表使用。              | 空             |
| `insights`  | 表                   | 开启 Insights 记录的站点，以及问题检测阈值。                      | 空 / 见下文    |
| `laravel_rust` | 表                | Laravel Rust 站点的回环端口。                                     | 空             |
| `laravel_go` | 表                  | Laravel Go 站点的回环端口。                                       | 空             |
| `web_tools` | 表                   | Yerd 自己提供的 Web 工具（Adminer）的域名。                        | 空             |
| `lan_ports` | 表                   | 通过 [`yerd lan open`](cli/lan) 打开的每个站点各自的局域网端口。 | 空             |
| `external_apps` | 表                   | 桌面应用和 `yerd edit` / `yerd term` 使用的首选编辑器和终端。 | 空             |

::: warning 未知键会被拒绝
解析器在每一层都使用 `deny_unknown_fields`。拼错或多余的键（无论在顶层，还是在 `[ports]`、`[php]`、`[parked]`、`[parked.claims."<docroot>"]` 条目、`[mail]`、`[dumps]`、`[dumps.features]`、`[domains]`、`[domains.linked.<name>]` / `[domains.parked."<docroot>"]` / `[domains.proxy.<name>]` 条目、`[proxy_rules]`、`[route_rules]`、`[response_headers]`、`[network]`、`[favourites]`、`[added]`、`[insights]`、`[insights.thresholds]`、`[laravel_rust]`、`[laravel_go]`、`[web_tools]`、`[web_tools.adminer]`、`[lan_ports]`、`[external_apps]`、`[external_apps.editor]`、`[external_apps.terminal]`、`[external_apps.site_editors.<name>]`、`[[proxies]]` 条目、`[services.<id>]` 表、`[[linked]]` 条目、`[[overrides]]` 条目或 `[[php.extensions.<version>]]` 条目中）都是严重的解析错误：守护进程会拒绝加载该文件，而不是默默忽略。

自由格式的映射是例外，因为它们的键*就是*数据。`[services.<id>.overrides]`（与 `[php.directives."<version>"]` 一样）接受任意指令名称，因此 `deny_unknown_fields` 不适用于其*内部*：这些键改为做格式检查，不合格的键会被丢弃，而不会导致加载失败。外层的 `[services.<id>]` 表仍然适用该规则。
:::

### `version` {#version}

架构版本。此键是**必填**的：缺少 `version` 是严重错误（`MissingVersion`），非整数或负数的值会被拒绝（`NonIntegerVersion`）。当前架构版本为 `46`，Yerd 总是写入 `version = 46`。较旧的 `version = 1` 到 `version = 45` 文件会在加载时自动向前迁移。见下文的[架构版本](#schema-versioning-and-migration)。

### `tld` {#tld}

Yerd 的解析器所应答的顶级域名，不带前导点。默认值为 `test`，因此你会得到 `myapp.test`。该值由 `yerd-core` 校验：空白字符会被拒绝，末尾的点会被静默去掉（`"test."` 变为 `"test"`）。见 [DNS 与 .test 域名](../guide/dns)。

要更改它，请使用 `sudo yerd tld set <name>`（或桌面应用的设置），而不是编辑文件：该命令还会切换操作系统解析器，并重写 Yerd 存储的名称。新的 TLD 必须是单个标签，且不能是公共 TLD、`local`、`localhost`、`onion`、`invalid`、数字（`123`、`0x1f`）或 `xn--` 标签。见[更改 TLD](../guide/dns#changing-the-tld)。

### `dns_port` {#dns-port}

内置 `.test` DNS 应答器绑定的回环 UDP/TCP 端口。默认值为 `1053`。固定（非临时）端口能让 `yerd elevate resolver` 安装的解析器配置在守护进程重启后依然有效。值为 `0` 表示“临时端口”，仅用于开发和测试：它在重启之间不会保持不变。

::: tip 端口已被占用？
如果另一个进程占用了 `dns_port`，守护进程将无法绑定，并提示你修改 `yerd.toml` 中的 `dns_port` 或释放该端口。
:::

### `symlink_protection` {#symlink-protection}

默认情况下（`true`），如果静态资源是通过符号链接访问的，而该链接的目标解析到所请求站点自身文档根目录**之外**，代理会拒绝提供该资源（或解析该脚本），并明确返回 `403`。这是一项安全防护：否则站点内的符号链接可能让服务器指向主机上其他位置的任意文件。

将其设为 `false` 即可允许这类符号链接。典型场景是一个共享的 WordPress 父/子主题，它放在站点旁边自己的目录中，并通过符号链接接入 `wp-content/themes/`：开启保护时，它的资源返回 403；关闭保护后，它们会被正常提供。该设置是全局的（作用于所有站点），可以在桌面应用的**设置 › 集成与安全 › 符号链接保护**中切换；更改立即生效，无需重启守护进程。

::: warning 关闭后会信任目录树中的每个符号链接
关闭期间，符号链接无论解析到哪里都会被跟随，而不仅限于托管目录之内。与公共隧道（`yerd-tunnel`）结合时，这可能暴露站点根目录之外的文件。除非你确实需要像上面共享主题那样的跨目录符号链接，否则请保持开启。
:::

### `mcp_enabled` {#mcp-enabled}

`yerd mcp` 是否通过 Model Context Protocol 向本地 AI 智能体提供 Yerd 的工具。默认值为 `false`：向智能体开放 Yerd 需要明确选择启用，可在桌面应用中切换（**设置 › 集成与安全 › AI 智能体（MCP）**）。

守护进程自己不运行 MCP 服务器：它只存储此标志，并在状态中报告。每个智能体会话都会运行一个短暂的 `yerd mcp` 进程来读取它，因此**开启**会作用于已在运行的智能体会话（在它们下一次调用工具时），而**关闭**只作用于之后启动的会话。见 [AI 智能体指南](../guide/ai-agents)。

::: warning 这不是安全边界
该标志控制的是工具的*发现*，而不是访问。任何以你的用户身份运行的进程本来就能通过套接字与 Yerd 的守护进程通信（`yerd` CLI 正是这样工作的），因此关闭它并不能把 Yerd 与本地软件隔离开。
:::

### `language` {#language}

`yerd` CLI、桌面应用（窗口、托盘和菜单）以及守护进程自身消息所使用的界面语言：`"en"`（英语）、`"fr"`（法语）、`"es"`（西班牙语）、`"nl"`（荷兰语）、`"de"`（德语）或 `"zh"`（简体中文）。可以用 [`yerd language`](cli/language) 或在桌面应用的**设置 › 外观 › 语言**中更改；两者都立即生效，另一个客户端也会随之切换。

已保存的 `language` 优先。首次启动时，如果 Yerd 支持操作系统的语言，守护进程会保存该语言。

对于中文，文字（script）优先于地区。`Hans` 选择简体中文（`zh-Hans-TW`），而 `Hant` 表示繁体中文（`zh-Hant-CN`）。不带文字时，只有 `zh`、`zh-CN`、`zh-SG` 和 `zh-MY` 会选择简体中文。对于繁体中文（包括 `zh-TW`、`zh-HK` 和 `zh-MO`）和其他不支持的区域设置，Yerd 使用英语，并且不设置 `language`。

从不支持多语言的版本升级的现有用户会继续使用英语：升级后的安装读取为 `"en"`，它会在下一次配置更改时（如果旧安装从未写入过，则在启动时）保存到 `yerd.toml`，你可以用 `yerd language` 或在设置中更改它。在它被初始化之前，CLI 和桌面应用会自行回退到操作系统的区域设置。

翻译后的文本仅用于显示。机器可读的输出（`--json`、错误 `code`、MCP 工具名称）和日志行保持英语，来自 Yerd 所运行的其他工具的消息也是如此。

### `db_snapshot_keep` {#db-snapshot-keep}

每个数据库保留多少个未命名的[数据库快照](cli/db)。每次 `yerd db snapshot create` 成功后，该数据库超出此数量的最旧的未命名快照会被删除；带名称的快照永远不会被清理。一个值适用于所有数据库。可以用 `yerd db snapshot keep <count>` 或在桌面应用的数据库卡片中设置。在设置之前该键不存在，表示 `10`；`0` 会被拒绝。

### `worktree_location` {#worktree-location}

未给出路径时，Yerd 创建 git 工作树的位置。`"inside"` 把它放在项目文件夹内，即 `<project>/<project>-<branch>`；`"sibling"` 把它放在项目旁边，即 `<project>-<branch>`。现有的工作树会留在原处。该键为默认值 `"inside"` 时不存在。

### `scanned_repos` {#scanned-repos}

Yerd 至少成功读取过一次其工作树的主检出目录。仓库第一次被扫描时已经存在的工作树会被提供服务，但不会被初始化；之后出现的工作树则会被完整初始化。由守护进程维护；你应该不需要编辑它。

### `[ports]` {#ports}

代理的 HTTP 和 HTTPS 监听端口，以及守护进程无法绑定特权端口时回退使用的无需 root 的端口。

| 键               | TOML 类型     | 含义                                                                              | 默认值  |
| ---------------- | ------------- | --------------------------------------------------------------------------------- | ------- |
| `http`           | 整数（u16）   | HTTP 监听端口。                                                                  | `80`    |
| `https`          | 整数（u16）   | HTTPS 监听端口。                                                                 | `443`   |
| `fallback_http`  | 整数（u16）   | `http` 在不提权时无法绑定，守护进程改用的无需 root 的 HTTP 端口。                | `8080`  |
| `fallback_https` | 整数（u16）   | `https` 在不提权时无法绑定，守护进程改用的无需 root 的 HTTPS 端口。              | `8443`  |

默认值是 IANA 知名端口对 `80 / 443`。在 macOS 和 Linux 上绑定这些特权端口可能需要提权，见[提权与权限](../guide/elevation)。如果你想避免提权，可以改用非特权的备用端口对 `8080 / 8443`：

```toml
[ports]
http = 8080
https = 8443
```

`fallback_http` 和 `fallback_https` 是守护进程在降级模式下启动（不提权就无法获得特权端口）时代替 `http`/`https` 绑定的端口，这样代理仍能运行，而不是启动失败。它们既可以在桌面应用设置中的**应用端口**卡片中编辑，也可以手动修改。

校验规则（由 `Config::validate` 执行）：`http` 和 `https` 都不能为 `0`，且两者必须不同（`HttpPortZero`、`HttpsPortZero`、`HttpHttpsPortsEqual`）。两个备用端口都必须 `>= 1024`：备用端口的存在就是为了避免提权，因此特权备用端口会被拒绝（`FallbackPortPrivileged`）；并且 `fallback_http`/`fallback_https` 必须互不相同（`FallbackPortsEqual`）。

### `[php]` {#php}

应用于所有站点的 PHP 默认值。

| 键                 | TOML 类型 | 含义                                                         | 默认值  |
| ------------------ | --------- | ------------------------------------------------------------ | ------- |
| `default`          | 字符串    | 新站点的默认 PHP 版本（例如 `"8.3"`）。                       | `"8.3"` |
| `settings`         | 表        | 应用到每个已安装版本 FPM 进程池的全局 PHP ini 指令。          | 空      |
| `version_settings` | 表        | 对 `settings` 的稀疏按版本覆盖，以 PHP 版本为键。              | 空      |
| `directives`       | 表        | 自由格式的按版本 ini 指令，以 PHP 版本为键。                  | 空      |
| `pool`             | 表        | 按版本的 FPM 进程池设置，以 PHP 版本为键。                    | 空      |
| `xdebug`           | 表        | 按版本的内置 Xdebug 设置，以 PHP 版本为键。                   | 空      |
| `extensions`       | 表        | 要加载的自定义 `.so` 扩展，以 PHP 版本为键。                  | 空      |

`default` 是 `MAJOR.MINOR` 格式的版本字符串，由 `yerd-core` 的 `PhpVersion` 校验；超出范围的次版本号或非数字值会被拒绝。见 [PHP 版本](../guide/php-versions)。

`[php.settings]` 是一个字符串到字符串的 PHP ini 指令映射，会写入**每个**已安装版本的 FPM 进程池。空映射表示“使用 PHP 的默认值”，此时该表完全不会写入文件。只接受允许列表中的指令，并且每个值都作为安全边界进行校验（不含控制字符，不含 FPM/ini 元字符 `[ ] = ; #`，长度 ≤ 256 字节）。支持的指令有：

| 指令                  | 值的格式                                                      |
| --------------------- | ------------------------------------------------------------- |
| `memory_limit`        | 字节大小（`512M`）；也接受 `-1` 表示不限制                    |
| `max_execution_time`  | 非负整数                                                      |
| `max_input_time`      | 非负整数                                                      |
| `max_file_uploads`    | 非负整数                                                      |
| `upload_max_filesize` | 字节大小（`64M`）                                             |
| `post_max_size`       | 字节大小（`64M`）                                             |
| `display_errors`      | 布尔标志（`On` / `Off`，渲染为 `php_flag`）                   |
| `error_reporting`     | 整数或常量表达式（例如 `E_ALL & ~E_DEPRECATED`）              |
| `ffi.enable`          | 开/关；默认不存在（即 PHP 的 `preload`）。开启时只在 FPM 进程池中渲染 `php_admin_value[ffi.enable] = true`，绝不写入旧版（< 8.2）进程池 |

```toml
[php.settings]
memory_limit = "512M"
max_execution_time = "300"
upload_max_filesize = "64M"
```

`ffi.enable` 含有一个点，因此它的 TOML 键必须加引号：`"ffi.enable" = "On"`。Yerd 自己也是这样写入的。

::: warning 设置不受支持的指令会导致加载失败
未知的指令名称或格式错误的值会使整个配置无效（`InvalidPhpSetting`）。请只使用上表中的指令。
:::

`[php.version_settings."<version>"]`（架构 v16）保存同一批允许列表设置的**按版本覆盖项**，以 PHP 版本字符串为键。某个版本的有效值是：存在覆盖项时取覆盖项，否则取全局 `[php.settings]` 的值，再否则取 PHP 的内置默认值。没有设置覆盖项时完全省略。

`[php.directives."<version>"]`（架构 v18）保存每个版本的**自由格式 ini 指令**，通常是允许列表未涵盖的扩展设置（`xdebug.mode`、`opcache.*` 等）。名称必须以字母或 `_` 开头，只能使用字母、数字、`.`、`_`、`-`；值遵循与 `[php.settings]` 相同的防注入规则（不含控制字符或 `[ ] = ; #`，≤ 256 字节）。Yerd 通过类型化路径管理的指令是保留的：八个允许列表设置、`extension` / `zend_extension`，以及 `openssl.cafile` / `curl.cainfo`。

`[php.pool."<version>"]`（架构 v20）保存该版本工作进程池的 **FPM 进程池设置**。唯一的键是 `max_children`，即并发 PHP 工作进程数的上限，接受 `1` 到 `1024` 之间的值，不存在时默认为 `16`。这些是进程池块设置，而不是 ini 指令，因此只作用于 FPM 进程池，绝不会进入该版本 CLI 的 `php.ini`。进程池以 `ondemand` 模式运行，所以较高的上限在空闲时没有任何开销。由于 `pm.*` 名称在 `[php.directives]` 中是保留的，这里是唯一可以设置进程池设置的地方。

```toml
[php.version_settings."8.3"]
memory_limit = "1G"

[php.directives."8.3"]
"xdebug.mode" = "debug"

[php.pool."8.3"]
max_children = "32"
```

::: tip 这三个表以宽松方式加载
与 `[php.settings]` 不同，`version_settings` / `directives` / `pool` 中手动编辑出的无效或保留条目永远不会导致加载失败：它会被静默丢弃，而有效的同级条目会保留下来，因此一次错误的编辑不会让守护进程停止运行。通过 CLI/GUI 设置值时仍会严格校验。格式错误的*版本键*（例如 `"eight"`）仍然是严重错误。
:::

使用 [`yerd set php --only <version>`、`yerd php ini` 和 `yerd php pool`](cli/php#custom-ini-directives) 或桌面应用的“按版本配置”卡片管理它们。

`[php.xdebug."<version>"]`（架构 v29）保存某个已安装版本的[内置 Xdebug](../guide/xdebug) 开关的设置。

| 键        | TOML 类型       | 含义                                                                    |
| --------- | --------------- | ----------------------------------------------------------------------- |
| `enabled` | 布尔值          | 该版本的 FPM 进程池是否加载 Xdebug。                                   |
| `modes`   | 字符串数组      | `xdebug.mode` 列表：`debug`、`develop`、`coverage`、`profile`、`trace`、`gcstats` 中的任意项。不能为空；`off` 不是一种模式。 |
| `start`   | 字符串          | `always`（`xdebug.start_with_request = yes`）或 `trigger`（`= trigger`）。 |

```toml
[php.xdebug."8.4"]
enabled = true
modes = ["debug"]
start = "always"
```

只有与默认值（关闭、`["debug"]`、`always`）不同时才会写入条目，因此在默认模式下关闭 Xdebug 会删除该版本的表，未改动过的配置中完全没有 `[php.xdebug]`。模式会排序并去重后存储。与上面三个表一样，此表以宽松方式加载：模式列表未知或为空、`start` 未知或缺失、缺少 `modes`，或者版本键是[旧版](../guide/php-versions#legacy-php-versions)版本的条目会被静默丢弃（缺少 `enabled` 视为 `false`）。格式错误的版本键，或条目中出现这三个之外的键，仍然是严重错误。卸载某个版本会删除它的条目。

某个版本的 Xdebug 开启期间，Yerd 会在 FPM 命令行上传入 `xdebug.mode`、`xdebug.start_with_request` 和 `opcache.jit`，因此任何使用这三个名称之一的自由格式 `[php.directives]` 条目都**不会渲染**到该版本的进程池中（关闭 Xdebug 后会恢复）。其他 `xdebug.*` 指令，例如 `xdebug.client_port` 或 `xdebug.idekey`，仍然生效，并会覆盖托管的值。使用 [`yerd xdebug`](cli/xdebug) 或桌面应用“按版本配置”卡片中的 Xdebug 部分管理此表。

`[php.extensions]` 把 **PHP 版本字符串**映射到一个自定义扩展数组，这些扩展会同时加载到该版本的 FPM 进程池和 CLI 中。它按版本写成表数组，为空时完全省略。由于原生 `.so` 与 PHP 次版本的 ABI 绑定，条目只作用于它所在键对应的版本。

| 字段   | TOML 类型 | 含义                                                                    |
| ------ | --------- | ----------------------------------------------------------------------- |
| `name` | 字符串    | 用于移除和显示的名称（添加时默认为 `.so` 的文件基本名）。               |
| `path` | 字符串    | `.so` 的绝对路径。作为安全边界进行校验：必须是绝对路径、以 `.so` 结尾，且不含控制字符、NUL、`"` 或 `$`（允许空格，因为渲染出的 ini 值带双引号；拒绝 `$` 是因为 PHP 会在其中插值 `${VAR}`）。 |
| `zend` | 布尔值    | 作为 `zend_extension` 而不是普通 `extension` 加载。                     |

```toml
[[php.extensions."8.5"]]
name = "scrypt"
path = "/opt/homebrew/lib/php/pecl/20250925/scrypt.so"
zend = false
```

请使用 [`yerd php ext`](cli/php#custom-extensions) 或桌面应用“按版本配置”卡片中的扩展部分管理它，而不是手动编辑：CLI/守护进程会在保存前对每个 `.so` 进行**加载探测**。同一版本内的名称必须唯一；重复的名称或无效的路径会使整个配置无效。

### `[parked]` {#parked}

你“托管”的目录：其中每个直接子目录都会成为一个站点，以 `<dirname>.<tld>` 提供服务。见[站点](../guide/sites)。

| 键      | TOML 类型        | 含义                                 | 默认值  |
| ------- | ---------------- | ------------------------------------ | ------- |
| `paths` | 字符串数组       | 托管目录路径。                       | `[]`    |
| `claims` | 表（`docroot → claim`） | 托管目录占用的、去除后缀后的名称。由守护进程维护。 | 空 |

路径以 UTF-8 字符串**原样**存储，配置层**不会对其规范化**：`"/srv/foo"` 和 `"/srv/foo/"` 是两个不同的条目。它们按排序存储，且没有重复。空字符串路径会被拒绝（`ParkedPathEmpty`）。

```toml
[parked]
paths = ["/Users/you/Sites", "/Users/you/work"]
```

`claims` 由守护进程写入，而不是手动编辑。以域名命名的目录（`laravel.com`）会以去除后缀的名称（`laravel`）提供服务，每个这样的目录都会获得一个 `[parked.claims."<docroot>"]` 条目，以其逐字节精确的文档根目录为键，包含它占用的 `name` 和 `url_synced`（仅当升级时被重命名的站点仍在等待一次性的 `WordPress`/`CodeIgniter` URL 更新时为 `false`）。当之后另一个目录也想使用该名称时，占用会让名称留在原目录；守护进程在每次扫描后添加和清理条目。`name` 无效的条目会在加载时被丢弃。见[站点](../guide/sites#parking-a-directory)。

```toml
[parked.claims."/Users/you/Sites/laravel.com"]
name = "laravel"
url_synced = true
```

### `[[linked]]` {#linked}

明确注册的站点，每个都是一个独立的表数组条目。往返读写时保留顺序。

| 键              | TOML 类型 | 含义                                               |
| --------------- | --------- | -------------------------------------------------- |
| `name`          | 字符串    | 站点名称（TLD 下的子域名）。                       |
| `document_root` | 字符串    | 站点项目目录的路径。                               |
| `web_subpath`   | 字符串    | 提供服务的 Web 根目录，相对于 `document_root`。可选。 |
| `php`           | 字符串    | 为该站点固定的 PHP 版本（例如 `"8.3"`）。可选：不存在时站点跟随 `[php] default`。 |
| `secure`        | 布尔值    | 该站点是否启用 HTTPS。                             |
| `kind`          | 字符串    | `"linked"` 或 `"parked"`。                         |

每个条目都必须有 `name`、`document_root`、`secure` 和 `kind`。只有固定了版本的站点（`yerd use <site> <version>`）才会写入 `php`；`yerd link` 不写入它，`yerd use <site> --default` 会删除它。`name`、`php` 和 `kind` 由 `yerd-core` 校验，例如 `"FOO.BAR"` 这样的无效站点名称会被拒绝。关联站点的名称必须唯一，重复会产生 `DuplicateLinkedSite`。

`web_subpath` 是实际提供服务的目录，相对于 `document_root`（例如 Laravel 为 `"public"`；为空或不存在表示“直接提供文档根目录”）。它是**可选的，为空时不写入文件**，因此从项目根目录提供服务的站点没有 `web_subpath` 行。它必须是普通的相对路径：绝对路径或包含 `..` 的路径会被拒绝（`WebRootEscapes`），这样手动编辑的值永远无法逃出项目。Yerd 通常会通过框架检测为你设置它；见 [Web 根目录](../guide/sites#web-root-the-served-directory)。

```toml
[[linked]]
name = "api"
document_root = "/Users/you/projects/api"
web_subpath = "public"
php = "8.3"
secure = true
kind = "linked"
```

### `[[overrides]]` {#overrides}

**托管**站点的按站点覆盖项，每个都是独立的表数组条目。托管站点本来完全由目录列表推导而来，因此没有地方保存自定义的 PHP 版本或 HTTPS 标志。守护进程不会把它提升为关联站点（那会改变它的类型），而是把覆盖项记录在这里，并在目录扫描时重新应用，站点仍然保持托管。

| 键         | TOML 类型 | 含义                                                          |
| ---------- | --------- | ------------------------------------------------------------- |
| `path`     | 字符串    | 托管站点的文档根目录路径。**必填。**                          |
| `php`      | 字符串    | 固定的 PHP 版本。省略则继承全局默认值。                       |
| `secure`   | 布尔值    | 固定的 HTTPS 标志。省略则继承（关闭）。                       |
| `web_root` | 字符串    | 固定的 Web 根目录，相对于 `path`。省略则自动检测。            |
| `front_controller` | 布尔值 | 固定的前端控制器模式。省略则根据检测自动推导。 |

`php`、`secure`、`web_root` 和 `front_controller` 都是可选的：省略某个键表示“继承”（对于 `web_root`/`front_controller`，则是“每次扫描时自动推导”）。一个条目可以固定一个、多个或（没什么用地）一个都不固定。序列化时会跳过省略的键，因此部分覆盖在磁盘上也保持整洁。与关联站点的 `web_subpath` 一样，`web_root` 必须是项目内的普通相对路径（否则为 `WebRootEscapes`）。设置 `web_root` 就是 `yerd root <parked-site> <path>` 所做的事；设置 `front_controller` 就是 `yerd front-controller <parked-site> on|off` 所做的事。

`front_controller = true` 会把每个请求都交给站点根目录的 `index.php`（这适合 Laravel 或 Symfony 这类单一前端控制器框架）；`false` 会直接执行所提供根目录下指定的 `.php`（传统的多页面 PHP）。省略时，模式会自动推导：从子目录提供服务的框架（`web_root`/`web_subpath` 非空）默认使用前端控制器模式，而 WordPress（任何布局）和从根目录提供服务的普通站点默认直接执行。`[[linked]]` 条目中也接受同一个键。

::: warning 直接执行会暴露所提供根目录中的每个 `.php`
在直接执行模式下（从根目录提供服务的普通站点的默认模式），所提供根目录下的任何真实 `.php` 文件都可以通过 URL 执行，包括遗留的 `phpinfo.php` 或残留的管理工具。如果站点通过隧道暴露到回环之外，这些文件就可以被远程访问。请设置 `front_controller = true`（或把 `web_root` 指向一个干净的 public 目录），让所有请求都经过 `index.php`。
:::

```toml
# Pin PHP, HTTPS, and the served web root for one parked site...
[[overrides]]
path = "/Users/you/Sites/blog"
php = "8.4"
secure = true
web_root = "public"

# ...and only HTTPS for another (PHP and web root inherit / auto-detect).
[[overrides]]
path = "/Users/you/Sites/wiki"
secure = false
```

::: warning `path` 必须逐字节匹配
`path` 键是托管站点的文档根目录字符串，以**逐字节精确、从不规范化**的方式存储：它必须与守护进程目录扫描产生的路径完全一致。不要手动规范化、裁剪或添加末尾斜杠，否则覆盖项不会被应用。空的 `path` 会被拒绝（`OverridePathEmpty`）。
:::

### `[services.<id>]` {#services-id}

已安装的服务，每个引擎一个表，以其 `id`（`mysql`、`mariadb`、`postgres`、`mongodb`、`clickhouse`、`redis`、`meilisearch`、`elasticsearch` 或 `versitygw`）为键。未知的服务 id 无法通过校验（`UnknownService`）。见[服务与数据库](../guide/services)。

| 键          | TOML 类型      | 含义                                               | 默认值  |
| ----------- | -------------- | -------------------------------------------------- | ------- |
| `version`   | 字符串         | 该引擎固定使用的已安装版本。                       | 未设置  |
| `port`      | 整数（u16）    | 引擎监听的回环端口。                               | 未设置  |
| `secondary_port` | 整数（u16） | 第二个回环端口，供绑定两个端口的引擎使用。目前只有 ClickHouse 使用它：作为其原生协议端口（`yerd service set-port clickhouse <port> --native`）。架构 v44。 | 该类型的默认值（ClickHouse 为 `9000`），未设置时省略 |
| `enabled`   | 布尔值         | 守护进程是否在启动时运行该服务（`yerd service set-autostart`）。 | `true`（按站点的 `[services."reverb:<site>"]` 为 `false`） |
| `overrides` | 表             | 自由格式的引擎配置指令（见下文）。                 | 空      |

`version`、`port` 和 `secondary_port` 未设置时不会出现在传输数据中；`enabled` 总是有值。

::: tip 提示
`enabled` 决定守护进程是否在启动时自动运行该服务。`stop` 不会改变它；`yerd service set-autostart <id> off` 会让引擎在启动时保持关闭，但如果它正在运行，并不会停止它。见[服务与数据库](../guide/services#auto-start-on-boot)。
:::

```toml
[services.mysql]
version = "8.4"
port = 3306
enabled = true

[services.redis]
version = "8"
port = 6379
enabled = true

[services.clickhouse]
version = "26.8.78.4"
port = 8123
secondary_port = 9000
enabled = true
```

通常你会通过 [`yerd service`](../reference/cli/services) 命令管理它们，而不是手动编辑。

`[services.<id>.overrides]`（架构 v22）是一个字符串到字符串的映射，保存**引擎自身配置文件的自由格式指令**。每次启动时，Yerd 会把它们渲染到该服务的 `conf.d/10-yerd.<ext>` 附加文件中，Yerd 管理的配置会在自身设置*之后*包含该文件，因此对同一指令，覆盖项优先于 Yerd 的默认值。默认为空，为空时完全不写入文件。设置覆盖项不会重启任何东西：它在下一次启动/重启时生效，与 `port` 完全一样。

只有基于配置文件的引擎接受覆盖项：`mysql`、`mariadb`、`postgres`、`redis`、`clickhouse` 和 `elasticsearch`。每个引擎都有自己的方言：MySQL/MariaDB 用 `my.cnf` 行（`.cnf`），PostgreSQL 用 `postgresql.conf` 行，Redis 用 `redis.conf` 行（`.conf`），ClickHouse 则用 `<clickhouse>` 的顶层 XML 元素（`.xml`）；ClickHouse 只接受顶层服务器设置，因此带点的名称会被拒绝（见 [ClickHouse](../guide/services#clickhouse-overrides)）；Elasticsearch 则用扁平的 `elasticsearch.yml` 设置（`.yml`），由于 Elasticsearch 没有 include 指令，Yerd 会把它们复制到它生成的 `elasticsearch.yml` 中（见 [Elasticsearch](../guide/services#elasticsearch-overrides)）。Meilisearch、MongoDB 和 Reverb 由命令行参数/环境变量驱动，没有可覆盖的配置文件，因此不保存覆盖项。

名称必须以字母或 `_` 开头，只能使用字母、数字、`.`、`_`、`-`。值不超过 512 字节，不含控制字符、`;` 或 `#`（并且除 PostgreSQL、ClickHouse 和 Elasticsearch 外不含引号字符，因为未配对的引号会中止整个配置的加载）。校验**只检查格式**：引擎是否接受某个指令由引擎自己决定。Yerd 通过类型化路径管理的指令是保留的：端口、数据目录、套接字、pid 文件、日志、MySQL/MariaDB 引导用的 `init-file`、回环绑定，以及引擎自身的 `include` 指令（对 ClickHouse 还包括它的其他监听器、用户和备份设置；对 Elasticsearch 还包括集群和节点名称、发现、机器学习、GeoIP 下载器、所有 `xpack.security.` 和 `transport.profiles.` 设置，以及 `http.bind_host.0` 这样的列表项形式）。所有方言中的匹配都不区分大小写，MySQL 系列还会把 `-` 和 `_` 视为等同，因此 `Bind_Address` 与 `bind-address` 一样会被拒绝。

```toml
[services.mysql.overrides]
max_allowed_packet = "256M"
max_connections = "500"
sql_mode = "STRICT_TRANS_TABLES,NO_ZERO_IN_DATE,NO_ZERO_DATE"

[services.redis.overrides]
maxmemory = "256mb"
maxmemory-policy = "allkeys-lru"
```

::: tip 此表以宽松方式加载
与 `[php.directives]` 一样，这里手动编辑出的无效或保留条目永远不会导致加载失败：它会被静默丢弃，而有效的同级条目会保留下来，因此一次错误的编辑不会让守护进程停止运行。不接受覆盖项的服务（`meilisearch`、`mongodb`、`versitygw`、`reverb:<site>`）下的覆盖项表不起作用，但也不会导致错误。通过 CLI 或桌面应用设置值时仍会严格校验，并会拒绝保留指令，同时提示负责管理它的命令。
:::

使用 [`yerd service set` / `unset` / `overrides`](cli/services#configuration) 或桌面应用的**配置覆盖项**对话框管理它们。需要原样保留的手动编辑应放在服务自己的 `conf.d/50-local.<ext>` 文件中，而不是这里，见[服务配置覆盖](../guide/services#service-configuration-overrides)。

### `[mail]` {#mail}

内置的邮件捕获 SMTP 服务器：一个类似 Herd 的接收端，在回环端口上接收邮件并存储起来，供你在桌面应用中查看。**捕获默认开启。**

| 键        | TOML 类型     | 含义                                                   | 默认值  |
| --------- | ------------- | ------------------------------------------------------ | ------- |
| `enabled` | 布尔值        | 守护进程是否在启动时运行捕获服务器。                   | `true`  |
| `port`    | 整数（u16）   | 捕获服务器在 `127.0.0.1` 上绑定的回环端口。            | `2525`  |

启用时，守护进程在 `127.0.0.1` 上绑定 `port`；端口被占用不是致命错误，守护进程会记录日志并在捕获未监听的状态下继续运行。校验会拒绝 `port = 0`（`MailPortZero`）。

由于该部分的默认值（启用、端口 `2525`）是常见情况，**序列化时如果与默认值一致，会完全省略 `[mail]`**，因此默认文件中根本没有 `[mail]` 表。只有某个值与默认值不同时才会写入该表。

```toml
[mail]
enabled = true
port = 2525
```

### `[dumps]` {#dumps}

[Insights](../guide/laravel-dumps) 及其实时输出共用的扩展遥测设置。调试输出服务器从 `yerd-php-ext` 扩展接收每个请求的遥测帧；此部分是持久化的唯一可信来源。**默认启用**：`enabled` 是全局捕获开关，而实际记录哪些站点则在 [`[insights]`](#insights) 中按站点选择。

| 键        | TOML 类型     | 含义                                                                | 默认值  |
| --------- | ------------- | ------------------------------------------------------------------- | ------- |
| `enabled` | 布尔值        | 全局扩展捕获开关。为 `false` 时，没有站点会向扩展发送跟踪参数，因此只记录请求耗时。 | `true`  |
| `port`    | 整数（u16）   | 调试输出服务器监听、扩展连接的回环端口。                            | `2304`  |
| `persist` | 布尔值        | 为 `false` 时，每个新请求都会清空缓冲区（只看最新请求）；为 `true` 时跨请求累积。 | `false` |
| `features`| 表            | 按功能的捕获开关（见下文）。                                        | 空      |

校验会拒绝 `port = 0`（`DumpsPortZero`）。

`[dumps.features]` 是功能名称 → 布尔值的映射。键有 `dumps`、`queries`、`jobs`、`views`、`requests`、`logs`、`cache` 和 `http`。**不存在的键即视为开启**（`http` 除外，它默认关闭），因此该表只需包含你修改过的功能。空映射不会写入文件；当整个 `[dumps]` 表与默认值一致（启用、端口 `2304`、没有覆盖）时，它也不会写入。

守护进程仍会为旧版扩展写入一个运行时的 `{state}/dumps/state.json` 镜像，但其中的 `enabled` 始终为 `false`：当前的扩展从代理按请求获取指令，旧版扩展则保持不活动，而不会捕获每个站点。

```toml
[dumps]
enabled = false   # only written when capture is switched off
port = 2304
persist = false

[dumps.features]
queries = false   # absent keys default to on; only the off ones need listing
```

### `[tunnel]` {#tunnel}

[共享站点](../guide/sharing)的持久化状态：Cloudflare 命名隧道、共享密码和[隧道提供商](../guide/sharing#tunnel-providers)。所有内容**默认为空或默认值**：在你创建命名隧道、公开站点、设置共享密码、选择默认提供商或配置 ngrok 之前，整个 `[tunnel]` 表都不会写入文件。快速隧道的状态从不持久化（它只存在于运行中的守护进程里）。

| 键 / 子表        | 格式                      | 含义                                                          |
| ---------------- | ------------------------- | ------------------------------------------------------------- |
| `default_provider` | `cloudflare` \| `ngrok` \| `zrok` | 新共享使用的提供商。默认为 `cloudflare`（保持默认时不写入文件）。 |
| `[tunnel.named]` | 映射 `name → uuid`        | 在你的 Cloudflare 账号上创建的命名隧道。                      |
| `[tunnel.sites]` | 映射 `site → hostname`    | 通过命名隧道公开的每个站点的公共主机名。                      |
| `[tunnel.passwords]` | 映射 `site → password` | 每个站点的共享密码（HTTP 基本认证，用户名任意），适用于每种隧道。 |
| `[tunnel.ngrok]` | `authtoken`、`domain`（均为可选字符串） | ngrok 代理的 authtoken，以及一个可选的静态域名，写成纯主机名（`name.ngrok-free.app`）。 |

校验会拒绝空的键/值（`TunnelEntryEmpty`）、不是合理 DNS 名称的 `[tunnel.sites]` 主机名（`TunnelHostnameInvalid`）、包含路径或 YAML 不安全字符的任何键或 UUID（`TunnelKeyInvalid`），以及为空、超过 128 字节或包含控制字符的密码（`TunnelPasswordInvalid`）。密码以明文存储在权限为 `0600` 的配置文件中，从不通过 IPC 返回；请用 `yerd tunnel password` 设置，而不是手动编辑。`[tunnel.ngrok]` 的 authtoken 必须是 1 到 256 个可见 ASCII 字符，不含空白且不以 `-` 开头（`TunnelNgrokAuthtokenInvalid`），其域名必须是合理的 DNS 名称（`TunnelNgrokDomainInvalid`）。authtoken 以明文存储在权限为 `0600` 的配置文件中，通过 IPC 只会以掩码形式返回；请用 `yerd tunnel ngrok token` 设置，而不是手动编辑。zrok 的账号令牌不存储在这里：zrok 把它保存在数据目录下自己的环境中。账号证书和每个隧道的凭据**不**存储在这里：它们位于守护进程拥有的、权限为 `0700` 的目录中，从不写入配置文件。

```toml
[tunnel]
default_provider = "ngrok"

[tunnel.named]
my-tunnel = "6ff42ae2-765d-4adf-8112-31c55c1551ef"

[tunnel.sites]
app = "app.example.com"

[tunnel.passwords]
app = "let-me-in"

[tunnel.ngrok]
authtoken = "2fXk..."
domain = "demo.ngrok-free.app"
```

只要存在至少一个 `[tunnel.sites]` 条目（并且你已登录且创建了隧道），守护进程每次启动时都会启动命名隧道。清除最后一个主机名会停止它，并在重启后保持关闭。

### `[groups]` {#groups}

桌面应用站点视图中用户定义的站点分组。这纯粹是组织层面的叠加：分组不影响路由。两个字段**默认都为空**，因此在你创建分组之前，整个 `[groups]` 表都不会写入文件。

| 键        | TOML 类型         | 含义                                                            |
| --------- | ----------------- | --------------------------------------------------------------- |
| `order`   | 字符串数组        | 分组显示名称，按显示顺序排列。                                |
| `members` | 表（`site → group`） | 每个站点的分组归属，以站点名称为键。                         |

归属以**站点名称**为键，而不是文档根目录，因此分组同样适用于托管站点和关联站点，且不会改动任一站点自身的记录。不在 `members` 中的站点不属于任何分组：GUI 会把它列在其托管目录的区域中，或列在“已关联”下。`Unallocated` 仍然是保留的分组名称。

校验规则（由 `Config::validate` 执行）：`order` 中的每个名称都必须非空（`GroupNameEmpty`）且唯一（按 ASCII 不区分大小写比较，`GroupDuplicate`）；名称 `Unallocated` 以任何大小写形式都是保留的，会被拒绝（`GroupNameReserved`）；每个 `members` 值都必须引用 `order` 中存在的分组，同样不区分大小写（`GroupMemberDangling`）。不会检查键对应的站点是否仍然存在：托管站点在每次扫描时从磁盘发现，没有可供核对的配置记录。

```toml
[groups]
order = ["Blog", "Shop"]

[groups.members]
api = "Blog"
```

### `[favourites]` {#favourites}

在桌面应用中收藏的站点。这纯粹是组织层面的叠加：收藏不影响路由。**默认为空**，因此在你收藏站点之前，整个 `[favourites]` 表都不会写入文件。

| 键      | TOML 类型        | 含义                                            |
| ------- | ---------------- | ----------------------------------------------- |
| `sites` | 字符串数组       | 收藏站点的小写名称。                            |

与 `[groups]` 的归属一样，条目以**站点名称**为键，且不会与实际站点核对，因此对已经取消关联或取消托管的站点的收藏会被直接忽略。

```toml
[favourites]
sites = ["blog"]
```

### `[added]` {#added}

每个站点添加到 Yerd 的时间，以 Unix 秒数表示。桌面应用的概览用它生成**最近添加**列表；它不影响路由。它由守护进程维护，你永远不需要编辑它：关联或创建站点时会记录时间（关联一个托管目录会保留其托管时间），托管站点会在扫描第一次发现它时被记录。**默认为空**，因此在记录任何内容之前，整个 `[added]` 表都不会写入文件。

| 键                 | TOML 类型                     | 含义                                                                    |
| ------------------ | ----------------------------- | ----------------------------------------------------------------------- |
| `baseline_pending` | 字符串数组                    | 其中现有站点仍待记录为无日期的托管根目录。由 v33 → v34 迁移设置；扫描在某个根目录下发现站点后，该根目录即被移除。为空时省略。 |
| `[added.linked]`   | 表（`name → seconds`）        | **关联**站点的添加时间，以站点名称为键。                                |
| `[added.parked]`   | 表（`docroot → seconds`）     | **托管**站点首次发现的时间，以逐字节精确的文档根目录为键。              |

值为 `0` 表示该站点在 Yerd 开始记录添加时间之前就已存在。它显示为无日期，保留该条目可以防止站点之后被打上时间戳。升级到 v34 时，已经在提供服务的每个托管站点都会被记录为 `0`，这样现有项目不会挤满“最近添加”列表；现有的关联站点则只是没有条目。

与 `[domains]` 一样，托管站点以文档根目录为键，因此重命名目录会让站点获得新的时间。站点被取消关联或不再提供服务时，其条目会被删除，但托管目录缺失时（例如驱动器未挂载）除外，这样时间会一直保留到它重新出现。取消关联位于托管目录中的站点时，它的时间会转移到托管条目上。

```toml
[added.linked]
blog = 1764100000

[added.parked]
"/Users/you/Sites/api" = 0
```

### `[insights]` {#insights}

[Insights](../guide/laravel-dumps) 设置。**默认为空**：在某个站点开始记录或某个阈值被修改之前，整个表都会省略；所有阈值都是默认值时，`[insights.thresholds]` 也会省略。

| 键      | TOML 类型        | 含义                                                       |
| ------- | ---------------- | ---------------------------------------------------------- |
| `sites` | 字符串数组       | 开启 Insights 记录的站点的小写名称。与 `[favourites]` 一样，条目以站点名称为键，且不会与实际站点核对。为空时省略。 |

`[insights.thresholds]` 用于调节问题检测。每个键都独立取默认值，修改只作用于之后记录的请求。

| 键                | TOML 类型     | 含义                                                                | 默认值  |
| ----------------- | ------------- | ------------------------------------------------------------------- | ------- |
| `n_plus_one_min`  | 整数（u32）   | 同一调用位置的同一种查询重复多少次算作 N+1。                        | `5`     |
| `duplicate_min`   | 整数（u32）   | 多少条完全相同的查询（SQL 和绑定都相同）算作重复。                  | `2`     |
| `slow_query_ms`   | 整数（u32）   | 查询耗时超过此毫秒数即为慢查询。                                    | `100`   |
| `large_read_rows` | 整数（u32）   | 不带 `LIMIT` 的读取返回至少这么多行即为大读取。                     | `1000` |
| `max_queries`     | 整数（u32）   | 一个请求执行的查询超过此数量就会被标记。                            | `50`    |

校验会拒绝为 `0` 的阈值，以及小于 `2` 的 `duplicate_min`（`InsightsThresholdInvalid`）。

```toml
[insights]
sites = ["blog"]

[insights.thresholds]
n_plus_one_min = 5
duplicate_min = 2
slow_query_ms = 250
large_read_rows = 1000
max_queries = 50
```

### `[domains]` {#domains}

站点**或整域代理**的域名定制：主（规范）域名，加上它所应答的额外别名、子域名和通配符。**默认为空**：在你用 [`yerd domain`](./cli/domains) 定制之前，整个 `[domains]` 表都会省略。未定制的站点或代理只应答其默认的根域名 `<name>.<tld>`；子域名**不会**被隐式解析。

该表按占用者类别拆分，前两类与 `[[overrides]]` 对应：

| 键                 | TOML 类型                 | 含义                                                            |
| ------------------ | ------------------------- | --------------------------------------------------------------- |
| `[domains.linked]` | 表（`name → delta`）      | **关联**站点的增量，以站点名称为键。                            |
| `[domains.parked]` | 表（`docroot → delta`）   | **托管**站点的增量，以逐字节精确的文档根目录为键。              |
| `[domains.proxy]`  | 表（`name → delta`）      | **整域代理**的增量，以代理名称为键。                            |

关联站点以名称为键、托管站点以文档根目录为键，这与 `[[overrides]]` 一致，因此路由在目录重命名后依然有效，托管站点也无需自己的配置记录就能保留其域名。

每个条目都是相对于默认根域名的一个**增量**，包含三个可选字段：

| 字段         | TOML 类型        | 含义                                                                 |
| ------------ | ---------------- | -------------------------------------------------------------------- |
| `added`      | 字符串数组       | 站点额外应答的域名（精确域名或单标签通配符）。                       |
| `suppressed` | 字符串数组       | 要去掉的默认域名（只可能是根域名）。                               |
| `primary`    | 字符串           | 规范域名（必须是精确域名，不能是通配符）。                           |

值以**子部分**的形式存储，即 TLD 左侧的部分，与路由器的匹配方式完全一致，而不是完整的 FQDN。在 TLD `test` 下，`corp.test` 存储为 `corp`，`*.blog.test` 存储为 `*.blog`，根域名 `blog.test` 存储为 `blog`。最左侧的 `*` 是单标签通配符（`*.blog` 匹配 `api.blog.test`，但绝不匹配 `x.api.blog.test`）。

`Config::validate` 只执行结构性规则（`added` 中无重复；`added` 与 `suppressed` 不相交；`primary` 不是通配符）。TLD 归属、跨站点唯一性以及“至少保留一个精确域名”由守护进程执行，因为只有它能看到磁盘上的托管站点。

```toml
[domains.linked.blog]
added = ["corp", "*.blog"]
suppressed = ["blog"]
primary = "corp"

[domains.parked."/Users/me/Sites/shop"]
added = ["shop-staging"]
```

### `[[proxies]]` {#proxies}

整站反向代理：把 `<name>.<tld>` 主机整体转发到一个正在运行的服务，不涉及 PHP 或文档根目录。**默认为空**（该数组不写入文件），直到你用 [`yerd proxy`](./cli/proxies) 添加一个。往返读写时保留顺序。

| 字段     | TOML 类型 | 含义                                                            |
| -------- | --------- | --------------------------------------------------------------- |
| `name`   | 字符串    | 一个或多个以点分隔的 DNS 标签（`reverb`、`api.account`）。`<name>.<tld>` 是它的**默认**域名；[`[domains.proxy]`](#domains) 可以添加更多域名，并在存在另一个精确域名后替换或去掉默认域名。 |
| `target` | 字符串    | 上游 URL，`http://host:port` 或 `https://host:port`。           |
| `secure` | 布尔值    | 代理是否通过 HTTPS 提供服务（由 `yerd secure` 切换）。          |

```toml
[[proxies]]
name = "reverb"
target = "http://127.0.0.1:8080"
secure = true
```

### `[proxy_rules]` {#proxy-rules}

按站点的路径前缀代理规则：把现有站点上的某个路径转发到一个服务，而其他所有路径仍由 PHP 提供服务。**默认为空**（整个表都省略），直到你添加规则。与 `[domains]` 一样按站点类别拆分：关联站点的规则以站点名称为键，托管站点的规则以逐字节精确的文档根目录为键，因此路由在目录重命名后依然有效。

| 键                     | TOML 类型                       | 含义                                          |
| ---------------------- | ------------------------------- | --------------------------------------------- |
| `[proxy_rules.linked]` | 表（`name → array of rules`）   | **关联**站点的规则，以名称为键。              |
| `[proxy_rules.parked]` | 表（`docroot → array`）         | **托管**站点的规则，以文档根目录为键。        |

每条规则都是一个 `{ prefix, target }` 表。删除站点的最后一条规则会彻底删除它的键，因此文件往返读写后逐字节相同。

```toml
[[proxy_rules.linked.myapp]]
prefix = "/app"
target = "http://127.0.0.1:8080"
```

`Config::validate` 执行它能看到的结构性规则（代理名称在代理之间以及与关联站点之间唯一；同一站点的规则前缀唯一；目标不能指向 `.<tld>` 主机）。与托管站点的冲突以及“回环到自身端口”的循环防护由守护进程执行，因为只有它知道实际绑定的端口，并能看到磁盘上的托管站点。

### `[route_rules]` {#route-rules}

按站点的路径前缀**路由**规则（架构 v21）：某个前缀下没有匹配到真实文件的 URI，由*站点内部*的一个目标处理。**默认为空**（整个表都省略），直到你添加规则。与 `[proxy_rules]` 和 `[domains]` 一样按站点类别拆分：关联站点的规则以站点名称为键，托管站点的规则以逐字节精确的文档根目录为键，因此路由在目录重命名后依然有效。

| 键                     | TOML 类型                       | 含义                                          |
| ---------------------- | ------------------------------- | --------------------------------------------- |
| `[route_rules.linked]` | 表（`name → array of rules`）   | **关联**站点的规则，以名称为键。              |
| `[route_rules.parked]` | 表（`docroot → array`）         | **托管**站点的规则，以文档根目录为键。        |

每条规则都是一个 `{ prefix, target }` 表，其中 `target` 是**相对于站点所提供根目录**的路径。删除站点的最后一条规则会彻底删除它的键，因此文件往返读写后逐字节相同。

```toml
# A legacy portal with a nested Yii/CodeIgniter API at /api
[[route_rules.linked.portal]]
prefix = "/api"
target = "api/index.php"

# A JavaScript SPA: history-API deep links serve the app shell
[[route_rules.linked.dashboard]]
prefix = "/"
target = "index.html"
```

规则只在请求没有匹配到真实文件时生效，与 nginx 的 `try_files $uri $uri/ <target>` 完全一致。`.php` 目标作为嵌套的前端控制器运行，接受所有 HTTP 方法；其他目标作为静态文档提供，只应答 `GET`/`HEAD`。`target` 在加载时会被校验为**安全的相对路径**，因此手动编辑出的绝对路径或包含 `..` 的路径会成为严重的解析错误，而不是悄无声息的安全漏洞。

::: warning 与 `[proxy_rules]` 不同
代理规则转发到一个单独运行的 HTTP 服务；路由规则则解析到站点自身目录树中的一个文件。当一个站点在同一前缀上同时有这两种规则时，代理规则优先：它会在 PHP 解析运行之前就拦截请求。
:::

管理这些规则可以使用 [`yerd route`](cli/routes)，或桌面应用站点详情面板中的**路由规则…**。Web 根目录中有 `index.html` 而没有 `index.php` 的站点会自动获得 SPA 路由，这里不会存储任何规则。

### `[response_headers]` {#response-headers}

按站点（架构 v25）和按代理（架构 v33）的自定义**响应头**：每个响应头都会添加到 Yerd 为该站点或整域代理生成的每个响应中，并替换任何同名的响应头。**默认为空**（整个表都省略），直到你设置响应头。站点响应头与 `[route_rules]` 一样按站点类别拆分：关联站点的响应头以站点名称为键，托管站点的响应头以逐字节精确的文档根目录为键。代理响应头以代理名称为键。

| 键                          | TOML 类型                         | 含义                                            |
| --------------------------- | --------------------------------- | ----------------------------------------------- |
| `[response_headers.linked]` | 表（`name → array of headers`）   | **关联**站点的响应头，以名称为键。              |
| `[response_headers.parked]` | 表（`docroot → array`）           | **托管**站点的响应头，以文档根目录为键。        |
| `[response_headers.proxy]`  | 表（`name → array of headers`）   | **整域代理**的响应头，以代理名称为键。          |

每个响应头都是一个 `{ name, value }` 表，按设置的顺序保存。删除站点的最后一个响应头会彻底删除它的键，因此文件往返读写后逐字节相同。

```toml
# CORS for a frontend on app.test calling the api site
[[response_headers.linked.api]]
name = "Access-Control-Allow-Origin"
value = "https://app.test"
```

每个条目都会在加载时校验：名称必须是有效的 HTTP 响应头名称，且不能是 Yerd 管理的响应头（`Connection`、`Keep-Alive`、`Transfer-Encoding`、`Upgrade`、`TE`、`Trailer`、`Content-Length`、`Host` 或任何 `Proxy-*`），值必须非空且不含控制字符。手动编辑出的不合格条目是严重的解析错误，同一站点的两个条目名称相同（不区分大小写）时无法通过校验。指向不存在代理的代理键会被忽略，删除代理会删除它的键。

使用 [`yerd header`](cli/headers) 或桌面应用站点和代理详情面板中的**响应头**卡片管理它们。

### `[site_processes]` {#site-processes}

按站点的[进程](../guide/site-processes)定义和覆盖项（架构 v36）。在站点拥有进程或覆盖项之前**省略**。与 `[route_rules]` 一样按站点类别拆分：关联站点以名称为键，托管站点以逐字节精确的文档根目录为键。

| 键 | TOML 类型 | 含义 |
| --- | --- | --- |
| `idle_timeout` | 整数 | 站点的空闲超时（分钟），覆盖 `[site_process_defaults].idle_minutes`。不存在时跟随默认值。 |
| `wake_on_shared` | 布尔值 | 共享和局域网请求能否启动站点的进程，覆盖默认值。不存在时跟随默认值。 |
| `project_trust` | 字符串 | 你最近一次批准的 `.yerd.toml` `[[processes]]` 块的 `sha256:<hex>`。由 Yerd 写入。 |
| `[[...processes]]` | 表数组 | 按顺序排列的定义。键与[项目文件的 `[[processes]]`](./project-file#processes) 相同：`name`、`command`、`cwd`、`kind`、`mode`、`ready`、`stop_signal`、`stop_grace`。默认值会省略。 |

```toml
[site_processes.linked.acme-shop]
idle_timeout = 60

[[site_processes.linked.acme-shop.processes]]
name = "vite"
command = "npm run dev"
ready = { file = "public/hot" }

[[site_processes.linked.acme-shop.processes]]
name = "horizon"
command = "php artisan horizon"
stop_grace = 70
```

定义会在加载时校验（名称、命令、工作目录和就绪检查）；不合格的定义是严重的解析错误。删除站点的最后一个进程和覆盖项会删除它的键。使用 [`yerd processes`](cli/processes) 或桌面应用站点详情面板中的**进程**卡片管理它们。

### `[site_process_defaults]` {#site-process-defaults}

所有站点的进程在站点未覆盖时使用的全局默认值（架构 v36）。所有值都是内置值时**省略**，每个键只在与其内置值不同时写入。每个数字都必须至少为 1。

| 键 | TOML 类型 | 含义 | 内置值 |
| --- | --- | --- | --- |
| `idle_minutes` | 整数 | 多少分钟没有请求后停止 `on_request` 进程。 | `15` |
| `hold_secs` | 整数 | 进程启动期间，非页面请求最多等待多少秒，超时则返回 `503`。 | `30` |
| `failure_cooldown_secs` | 整数 | 启动失败后显示错误多少秒，之后的下一个请求才会重试。 | `10` |
| `run_timeout_secs` | 整数 | 一个 `run` 进程最多可以运行多少秒。 | `600` |
| `alive_secs` | 整数 | 没有就绪检查的守护型进程必须保持运行多少秒才算就绪。 | `3` |
| `stop_grace_secs` | 整数 | 从发送停止信号到强制终止之间的秒数。 | `10` |
| `wake_on_shared` | 布尔值 | 共享和局域网请求能否启动进程。 | `true` |
| `log_max_mb` | 整数 | 进程日志达到多少 MiB 后轮转为 `<name>.log.1`。 | `10` |

```toml
[site_process_defaults]
idle_minutes = 30
stop_grace_secs = 20
```

使用 [`yerd processes defaults`](cli/processes#defaults) 或桌面应用设置中的**站点进程**卡片管理它们。

### `[laravel_rust]` {#laravel-rust}

每个 [Laravel Rust](../guide/laravel-rust) 站点的回环端口（架构 v37）。在 Yerd 检测到 Laravel Rust 站点之前**省略**。与 `[site_processes]` 一样按站点类别拆分：关联站点以名称为键，托管站点以逐字节精确的文档根目录为键。Yerd 在第一次发现站点时从 `8100`-`8999` 中分配一个端口，此后不再更改；发往该站点域名的请求会被转发到 `127.0.0.1:<port>`。与此同时，Yerd 会把站点托管的 `laravel-rust` 进程添加到 `[site_processes]`，因此应用会在第一个请求到来时启动。这里已有的端口表示 Yerd 已经见过该站点，因此删除该进程（`yerd laravel-rust off`）不会在下一次扫描时被撤销。

```toml
# Laravel Rust app ports, assigned by Yerd.
[laravel_rust.linked]
my-app = 8100

[laravel_rust.parked]
"/Users/you/Sites/shop" = 8101
```

端口必须非零，且在两个映射之间唯一；关联站点的键必须指向一个 `[[linked]]` 站点；否则无法通过校验。删除目录时条目会保留，关联、取消关联和取消托管会像 `[site_processes]` 一样带上这些条目。Yerd 是否运行应用不存储在这里：这取决于站点在 `[site_processes]` 中的 `laravel-rust` 进程，使用 [`yerd laravel-rust`](cli/laravel-rust) 管理。

### `[laravel_go]` {#laravel-go}

每个 [Laravel Go](../guide/laravel-go) 站点的回环端口（架构 v38），格式与 `[laravel_rust]` 完全相同。在 Yerd 检测到 Laravel Go 站点之前**省略**。端口来自同一个 `8100`-`8999` 端口池，并且必须在两个表之间唯一。`[site_processes]` 中对应的托管进程是 `laravel-go`，使用 [`yerd laravel-go`](cli/laravel-go) 管理。

```toml
# Laravel Go app ports, assigned by Yerd.
[laravel_go.linked]
api = 8102

[laravel_go.parked]
"/Users/you/Sites/shop" = 8103
```

### `[web_tools]` {#web-tools}

Yerd 自己提供的 Web 工具（架构 v41）。目前只有 [Adminer](../guide/tooling#adminer)，安装后在 `adminer.<tld>` 上提供服务。未设置域名时**省略**（明确写出的 `domain = "adminer"` 会保留）。

| 键                   | TOML 类型 | 含义                                                                    | 默认值      |
| -------------------- | --------- | ----------------------------------------------------------------------- | ----------- |
| `adminer.domain`     | 字符串    | Adminer 应答的域名，不含 TLD（`"db"` 表示 `db.test`）。不能是通配符。   | `"adminer"` |

```toml
[web_tools.adminer]
domain = "db"
```

通配符域名是严重的加载错误（`WebToolWildcardDomain`）。占用同一域名的站点或代理总是优先；占用解除后，Adminer 即可重新访问。使用 [`yerd adminer domain`](cli/tooling#adminer) 或桌面应用开发工具中 Adminer 一行的**更改**管理它。

### `[lan_ports]` {#lan-ports}

每个[在局域网上打开](cli/lan#opening-a-site-on-its-own-port)的站点所使用的端口（架构 v42），格式与 `[laravel_rust]` 相同：关联站点以名称为键，托管站点以文档根目录为键。没有站点打开时**省略**。打开站点时，Yerd 会选择 `7400`-`7599` 中第一个空闲端口，并一直保留到你关闭该站点，因此加入书签的 URL 或扫描过的二维码始终有效。

```toml
# Sites served on their own LAN port, assigned by Yerd.
[lan_ports.linked]
shop = 7400

[lan_ports.parked]
"/Users/you/Sites/blog" = 7401
```

端口必须为 1024 或更大、唯一，且不能被其他设置占用（Web 端口和备用端口、`dns_port`、`lan_setup_port`、`mail.port`、`dumps.port`、服务明确设置的 `port`、`[laravel_rust]` 和 `[laravel_go]`）。关联站点的键必须指向一个 `[[linked]]` 站点。关联、取消关联和取消托管会带上这些条目。端口只在局域网模式（`lan_enabled`）开启时提供服务。

### `[network]` {#network}

Yerd 自身下载、更新检查及其运行的工具所使用的出站 HTTP 代理（架构 v28）。保持默认值（系统检测、无手动 URL、无绕过条目）时**省略**。见[出站代理指南](../guide/corporate-networks)。

| 键            | TOML 类型        | 含义                                                                    | 默认值     |
| ------------- | ---------------- | ----------------------------------------------------------------------- | ---------- |
| `mode`        | 字符串           | `"system"`（检测）、`"manual"`（使用下面的 URL）或 `"off"`（直接连接）。 | `"system"` |
| `http_proxy`  | 字符串           | `http://` 请求的手动代理，例如 `"http://user:pass@proxy.corp:3128"`。   | 不存在     |
| `https_proxy` | 字符串           | `https://` 请求的手动代理。不存在时回退到 `http_proxy`。                | 不存在     |
| `no_proxy`    | 字符串数组       | 你的绕过条目，以规范化形式存储（`*.corp.com` 变为 `.corp.com`，端口会被去掉）。回环地址和 `.<tld>` 始终绕过，不存储在这里。 | `[]` |

```toml
[network]
mode = "manual"
http_proxy = "http://alice:s3cret@proxy.corp:3128"
no_proxy = [".corp.com", "10.0.0.0/8"]
```

URL 必须是不带路径的 `http://` 或 `https://`；错误的 URL 是严重的加载错误，且错误信息从不回显该 URL。`mode = "manual"` 但两个 URL 都未设置时无法通过校验（`ManualProxyMissingUrl`）。URL 连同其凭据一起保存，这也是该文件只允许所有者读写的原因之一（见[原子保存](#atomic-saves)）。使用 [`yerd network proxy`](cli/network) 或桌面应用设置中的**网络**卡片管理它。

### `[external_apps]` {#external-apps}

首选编辑器和终端（架构 v45），在桌面应用的 设置 › 外部应用 中设置。**编辑器** 和 **终端** 按钮、快捷面板以及 [`yerd edit` / `yerd term`](cli/sites#yerd-edit-and-yerd-term) 都会使用它们。未设置任何内容时**省略**。

| 键 | 含义 |
| --- | --- |
| `editor` | 首选编辑器。缺省表示自动检测。 |
| `terminal` | 首选终端。缺省表示系统默认终端。 |
| `site_editors.<name>` | 单个站点的编辑器，以小写站点名为键。 |

每个条目都是一个带 `kind` 的表：

| `kind` | 其他键 | 含义 |
| --- | --- | --- |
| `system` | 无 | 系统默认：编辑器为文件管理器，终端为默认终端。 |
| `known` | `id` | Yerd 已知的应用，例如 `phpstorm`、`zed`、`nova`、`iterm2` 或 `ghostty`。 |
| `custom` | `target`、`name` | 你自己选择的应用。`target` 是 `.app` 应用包的绝对路径（macOS），或 `.desktop` 文件的 id，例如 `org.gnome.Ptyxis.desktop`（Linux）；`name` 最多 128 个字符，是 Yerd 显示的名称。 |

```toml
[external_apps.editor]
kind = "known"
id = "phpstorm"

[external_apps.terminal]
kind = "custom"
target = "/Applications/Ghostty.app"
name = "Ghostty"

[external_apps.site_editors.blog]
kind = "system"
```

与 `[favourites]` 一样，站点键不会与现有站点核对；重命名托管站点时，其编辑器设置会随之迁移。本机未安装的应用不算错误：Yerd 会将其显示为未安装，并回退到下一个选择。格式错误的 `target`（相对路径，或既不是 `.app` 路径也不是 `.desktop` id 的名称）无法通过校验。

### `[worktrees]` {#worktrees}

Yerd 提供服务的 git 工作树（架构 v46），每个工作树一个表，以其文件夹的绝对路径为键。**由守护进程维护**，没有工作树时省略。

| 键 | 含义 |
| --- | --- |
| `repo` | 主检出目录的绝对路径。 |
| `branch` | 上次扫描时检出的分支。 |
| `domain` | 工作树不带 TLD 的域名，例如 `feature-a.shop`。 |
| `created` | 该工作树是否由 Yerd 创建。Yerd 只会移除它自己创建的工作树。 |
| `added` | Yerd 为提供该工作树的站点添加了什么：`link`、`domain`、`primary`、`php`、`node`、`secure`、`web_root`、`processes`。工作树移除时只撤销这些。 |
| `state` | `adding`、`pending`、`provisioned`、`ready`、`failed`、`needs_setup` 或 `missing`。 |
| `state_before_missing` | `missing` 的文件夹回来后要恢复到的状态。 |
| `failure` | 上次初始化失败的原因。 |
| `service`、`database` | 它使用的独立数据库，两者一起设置。共享父站点的数据库或使用 SQLite 时不存在。 |
| `db`、`build`、`migrate`、`database_done`、`seed_done` | 未完成的初始化被要求做什么，以及进行到了哪一步。 |

```toml
[worktrees."/Users/you/code/shop/shop-feature-a"]
repo = "/Users/you/code/shop"
branch = "feature/a"
domain = "feature-a.shop"
created = true
added = ["link", "domain", "primary"]
state = "ready"
```

### `[[worktree_databases]]` {#worktree-databases}

Yerd 为工作树创建的数据库（架构 v46）：`service`、`name`、`repo`、`branch` 和 `complete`。条目的存续时间比其工作树更长，因此分支回来时可以再次提供保留下来的数据库。Yerd 绝不会删除未在此列出或不是 `complete` 的工作树数据库。**由守护进程维护**，没有条目时省略。

## 架构版本与迁移 {#schema-versioning-and-migration}

每个配置文件都**必须**带有顶层的 `version = N` 键：它是触发向前迁移的唯一依据。当前架构版本为 `46`。

守护进程加载文件时，会根据读到的版本决定处理方式：

```text
found  > CURRENT (46)   →  error (UnsupportedVersion) - a newer Yerd wrote this file
found == CURRENT (46)   →  parse directly
found  < CURRENT (46)   →  walk forward migration steps, then parse
```

由比你正在运行的版本*更新*的 Yerd 写入的文件会被拒绝，而不会被误读。较旧的文件会在常规的反序列化和校验运行之前，逐个版本地原地向前迁移：

- **`v1 → v2`** 只是版本号递增：v2 只**添加**了可选的 `web_subpath`（`[[linked]]`）和 `web_root`（`[[overrides]]`）键，它们不存在时取默认值，因此 v1 文件无需结构性重写。
- **`v2 → v3`** 是第一次*结构性*迁移：它把旧的 `[services]` 格式（扁平的 `enabled = ["redis", ...]` 标识符数组）重写为每个服务一个 `[services.<id>]` 表，并把之前已启用的每个 id 迁移为 `enabled = true` 的实例。
- **`v3 → v4`** 只是版本号递增：v4 只**添加**了可选的 `[mail]` 部分，它不存在时取默认值，因此 v3 文件无需结构性重写。这次递增的目的是让*较旧*的程序以 `UnsupportedVersion` 干净地拒绝使用 `[mail]` 的文件，而不是在遇到未知表时失败。
- **`v4 → v5`** 同样只是版本号递增：v5 只**添加**了可选的 `[dumps]` 表，它不存在时取默认值。理由相同：这次递增让较旧的程序干净地拒绝带有 `[dumps]` 的文件，而不是触发 `deny_unknown_fields`。
- **`v5 → v6`** 只是版本号递增：v6 只**添加**了顶层标量 `update_channel`（不存在时默认为 `"stable"`）。
- **`v6 → v7`** 只是版本号递增：v7 只**添加**了 `[ports]` 的 `fallback_http` / `fallback_https` 键（默认为 `8080` / `8443`）。
- **`v7 → v8`** 只是版本号递增：v8 只**添加**了可选的 `[tunnel]` 表，它不存在时默认为空。理由相同：这次递增让较旧的程序干净地拒绝带有 `[tunnel]` 的文件，而不是触发 `deny_unknown_fields`。
- **`v8 → v9`** 只是版本号递增：v9 只**添加**了可选的 `[groups]` 表，它不存在时默认为空。理由相同：这次递增让较旧的程序干净地拒绝带有 `[groups]` 的文件，而不是触发 `deny_unknown_fields`。
- **`v9 → v10`** 只是版本号递增：v10 **添加**了可选的 `[php.extensions]` 注册表，以及 `wp_auto_login` / `wp_auto_login_user` 键（位于 `[[linked]]` 和 `[[overrides]]` 中，用于一键登录 `WordPress` 后台），它们不存在时都取默认值。理由相同：这次递增让较旧的程序干净地拒绝使用它们的文件，而不是触发 `deny_unknown_fields`。
- **`v10 → v11`** 只是版本号递增：v11 只**添加**了可选的 `[domains]` 表（每个站点的域名集合），它不存在时默认为空。理由相同：这次递增让较旧的程序干净地拒绝带有 `[domains]` 的文件，而不是触发 `deny_unknown_fields`。现有的键都没有变化，因此 v10 文件无需结构性重写。
- **`v11 → v12`** 只是版本号递增：v12 只**添加**了顶层标量 `symlink_protection`（不存在时默认为 `true`）。
- **`v12 → v13`** 只是版本号递增：v13 只**添加**了可选的按站点 `front_controller` 键（位于 `[[linked]]` 和 `[[overrides]]` 中），它不存在时默认为自动。
- **`v13 → v14`** 只是版本号递增：v14 只**添加**了可选的 `[[proxies]]` 数组和 `[proxy_rules]` 表（反向代理和按站点的路径规则），它们不存在时都默认为空。理由相同：这次递增让较旧的程序干净地拒绝带有代理的文件，而不是触发 `deny_unknown_fields`。
- **`v14 → v15`** 是多实例服务的重构：v15 **添加**了可选的按实例 `site` 字段和 `"{type}:{site}"` 传输 id（两者都是增量添加），并让 `enabled` 标志真正控制启动时的自动运行。迁移会把每个现有的单实例引擎标记为 `enabled = true`，使之前已安装的引擎在升级后仍随 Yerd 启动。
- **`v15 → v16`** 只是版本号递增：v16 只**添加**了可选的 `[php.version_settings]` 表（全局 PHP 设置的按版本覆盖），它不存在时默认为空。
- **`v16 → v17`** 只是版本号递增：v17 只**添加**了顶层标量 `mcp_enabled`（不存在时默认为 `false`）。
- **`v17 → v18`** 只是版本号递增：v18 只**添加**了可选的 `[php.directives]` 表（自由格式的按版本 ini 指令），它不存在时默认为空。
- **`v18 → v19`** 只是版本号递增：v19 只**添加**了顶层标量 `lan_enabled` 和 `lan_setup_port`（局域网开放及其远程设置端口），它们不存在时默认为 `false` / `7073`。
- **`v19 → v20`** 只是版本号递增：v20 只**添加**了可选的 `[php.pool]` 表（按版本的 FPM 进程池设置），它不存在时默认为空。
- **`v20 → v21`** 只是版本号递增：v21 只**添加**了可选的 `[route_rules]` 表（按站点的路径前缀路由规则），它不存在时默认为空。
- **`v21 → v22`** 只是版本号递增：v22 只**添加**了可选的 `[services.<id>.overrides]` 子表（自由格式的引擎配置指令），它不存在时默认为空。
- **`v22 → v23`** 只是版本号递增：v23 只**添加**了可选的 `[domains.proxy]` 表（整域代理的可路由域名增量），它不存在时默认为空。
- **`v23 → v24`** 只是版本号递增：v24 只**添加**了可选的 `[tunnel.passwords]` 表（每个站点的共享密码），它不存在时默认为空。
- **`v24 → v25`** 只是版本号递增：v25 只**添加**了可选的 `[response_headers]` 表（按站点的自定义响应头），它不存在时默认为空。
- **`v25 → v26`** 只是版本号递增：v26 只**添加**了 `[php.settings]` 和 `[php.version_settings."<version>"]` 中可选的 `"ffi.enable"` 键（即“允许 Web 请求使用 FFI”开关），除非设置，否则不存在。
- **`v26 → v27`** 只是版本号递增：v27 只**添加**了可选的 `[node]` 表（全局 Node 默认版本）和 `[node.sites]`（按项目的 Node 偏好），它们不存在时默认为空。
- **`v27 → v28`** 只是版本号递增：v28 只**添加**了可选的 `[network]` 表（出站代理），它不存在时默认为系统检测。
- **`v28 → v29`** 只是版本号递增：v29 只**添加**了可选的 `[php.xdebug]` 表（按版本的内置 Xdebug 设置），它不存在时默认为空。
- **`v29 → v30`** 只是版本号递增：v30 只**添加**了可选的 `[favourites]` 表（收藏的站点），它不存在时默认为空。
- **`v30 → v31`** 只是版本号递增：v31 只**添加**了可选的 `[parked.claims]` 映射（托管目录占用的、去除后缀后的名称），它不存在时默认为空。
- **`v31 → v32`** 只是版本号递增：v32 只**添加**了 `[tunnel] default_provider` 和可选的 `[tunnel.ngrok]` 表，它们不存在时都取默认值。
- **`v32 → v33`** 只是版本号递增：v33 只**添加**了可选的 `[response_headers.proxy]` 表（整域代理的响应头），它不存在时默认为空。
- **`v33 → v34`** 是一次小的*结构性*迁移：v34 **添加**了可选的 `[added]` 表（每个站点的添加时间），迁移会把托管根目录复制到 `[added] baseline_pending` 中，使守护进程把已经存在的托管站点记录为无日期，而不是最近添加。
- **`v34 → v35`** 是一次小的*结构性*迁移：v35 **添加**了可选的 `[insights]` 表（记录的站点和阈值），并让 `[dumps] enabled` 成为全局扩展捕获开关，默认开启。迁移会一次性设置 `[dumps] enabled = true`（`[dumps]` 不存在时会创建它），因为旧版中明确的 `false` 表示“任何地方都不捕获调试输出”，而 v35 通过让所有站点的 Insights 保持关闭来表达这一点。
- **`v35 → v36`** 只是版本号递增：v36 **添加**了可选的 `[site_processes]` 表（按站点的按需进程定义）和可选的 `[site_process_defaults]` 表（它们的全局默认值）。两者不存在时都取默认值。
- **`v36 → v37`** 只是版本号递增：v37 **添加**了可选的 `[laravel_rust]` 表（Laravel Rust 站点端口），它不存在时默认为空。
- **`v37 → v38`** 只是版本号递增：v38 **添加**了可选的 `[laravel_go]` 表（Laravel Go 站点端口），它不存在时默认为空。
- **`v38 → v39`** 在 `language = "en"` 不存在时添加它：v39 **添加**了可选的顶层标量 `language`，全新安装会在守护进程首次启动时根据操作系统区域设置初始化它，而升级的安装则保持英语。
- **`v39 → v40`** 只是版本号递增：v40 **添加**了可选的顶层标量 `db_snapshot_keep`（未命名数据库快照的保留数量），不存在时表示 10。
- **`v40 → v41`** 只是版本号递增：v41 **添加**了可选的 `[web_tools]` 表（提供 Adminer 的域名），它不存在时默认为空。
- **`v41 → v42`** 只是版本号递增：v42 **添加**了可选的 `[lan_ports]` 表（每个在局域网上打开的站点各自的局域网端口），它不存在时默认为空。
- **`v42 → v43`** 只是版本号递增：v43 让 `[[linked]]` 条目中的 `php` 变为**可选**，没有它的站点跟随 `[php] default`。现有条目保留其 `php`，仍然保持固定。
- **`v43 → v44`** 只是版本号递增：v44 在 `[services.<id>]` 条目上**添加**了可选的 `secondary_port` 键（ClickHouse 的原生端口），缺省时表示该类型的默认值。
- **`v44 → v45`** 只是版本号递增：v45 **添加**了可选的 `[external_apps]` 表（首选编辑器、首选终端以及各站点的编辑器），缺省时为空。
- **`v45 → v46`** 只是版本号递增：v46 **添加**了 git 工作树：可选的顶层键 `worktree_location` 和 `scanned_repos`、`[worktrees]` 表以及 `[[worktree_databases]]` 数组，它们缺省时都取默认值。

磁盘上的架构版本有意与 IPC 协议版本解耦，两者各自独立演进。

::: warning 降级会被拒绝，而不会被误读
由于后续版本改变了解析器严格检查的格式（v2 中 `[[linked]]` / `[[overrides]]` *内部*的键，以及 v3 中整个 `[services]` 的格式），较旧的守护进程读取较新的文件会失败。版本路由把这种情况变成一个干净的 `UnsupportedVersion` 错误：没有自动的向后迁移，但它会明确报错，而不会损坏状态。关于逐个版本手动降级文件所需的具体编辑，见 [Config Schema History](/developer/config-schema-history#downgrading-in-practice)。
:::

::: tip 设计上向前兼容
解析器能容忍较旧的格式：在 `web_subpath`/`web_root` 出现之前写入的 v1 文件会迁移到 v2 并正常解析（新字段取默认值）。新的可选字段以增量方式添加，因此升级不会破坏你现有的配置。
:::

## Node 偏好 {#node-preferences}

可选的 `[node]` 部分存储全局默认版本。`[node.sites]` 存储关联项目和托管项目的偏好，以项目规范化后的绝对根目录为键。使用 `yerd node use` 时，守护进程会保存确切的已安装版本。

```toml
[node]
default = "24.2.0"

[node.sites]
"/srv/example" = "22.9.0"
```

项目中的 `.nvmrc` 或 `.node-version` 会覆盖其保存的偏好。没有偏好时使用全局默认版本；在保存偏好之前，旧的单版本 Node 安装仍然是默认版本。存储的选择器必须是数字，项目键必须是绝对路径。值可以是部分选择器（`"22"` 或 `"22.9"`），使用时会解析为匹配的最高已安装版本。

卸载某个版本（通过桌面应用的 Node 页面或 `yerd node uninstall`）会清除只能解析到该版本的任何偏好；当还有其他版本时，如果卸载会导致 `default` 无法解析到任何版本，则会拒绝卸载。`yerd node unset --site <name>` 删除单个站点的偏好。`yerd uninstall tool node` 删除所有版本，并清除 `default` 和整个 `[node.sites]`。“更新”会替换该主版本的旧补丁版本：只能解析到被删除补丁版本的 `default` 和偏好会移到新的补丁版本，其他选择器保持不变。升级后首次启动时，每个主版本只保留最新安装的补丁版本，删除所有并存的旧补丁版本，并把指向已删除补丁版本的 `default` 和偏好重新指向保留的版本。普通的 `yerd install tool node` 只在不存在 `default` 时设置它。见 [Node 解析](./cli/exec#node-resolution)。

## 原子保存 {#atomic-saves}

保存是原子的。守护进程会序列化配置，把它写入同一目录中的临时文件，然后用 `rename` 覆盖 `yerd.toml`。由于临时文件与目标位于同一文件系统，在 Unix 上重命名是原子操作：读取者永远不会看到写了一半的文件，保存过程中崩溃也会保留之前的配置。失败时临时文件会被自动清理，因此不会留下孤立文件。

在 Unix 上，文件以模式 `0600`（仅所有者可读写）创建：守护进程是唯一预期的写入者。中间的父目录会按需创建。

::: info 持久性的取舍
Yerd 在保存后不会对文件或其父目录执行 `fsync`。对于只供开发者使用的配置文件，可移植性的代价超过了持久性的收益，因此按设计接受突然断电时可能丢失数据。
:::

## 完整的带注释示例 {#a-complete-annotated-example}

下面是一个有效的 `yerd.toml`，涵盖核心字段（较新的可选表，即 `update_channel`、`[tunnel]`、`[groups]`、`[php.extensions]`、`[php.pool]`、`[domains]`、`[[proxies]]`、`[proxy_rules]`、`[route_rules]`、`[response_headers]`、`[services.<id>.overrides]`、`wp_auto_login`，为简洁起见在此省略，见上文各部分）：

```toml
# Schema version - mandatory, always written as 24 by this release.
version = 24

# TLD served by the resolver; sites resolve as <name>.test
tld = "test"

# Loopback port for the embedded .test DNS responder (default 1053).
dns_port = 1053

# Proxy listen ports. Defaults are 80 / 443 (may need elevation).
# Swap for the rootless 8080 / 8443 pair to avoid privileged binds.
[ports]
http = 80
https = 443

[php]
# Default PHP version applied to new sites.
default = "8.3"

# Global ini directives written into every installed version's FPM pool.
# Allowlisted directives only; values are validated as a security boundary.
[php.settings]
memory_limit = "512M"
upload_max_filesize = "64M"
post_max_size = "64M"

# Parked directories: each immediate subdirectory becomes a site.
# Paths are stored verbatim and are NOT canonicalised.
[parked]
paths = ["/Users/you/Sites"]

# Explicitly linked sites (order preserved). web_subpath is optional (the
# served web root relative to document_root; omitted when the root is served).
[[linked]]
name = "api"
document_root = "/Users/you/projects/api"
web_subpath = "public"
php = "8.3"
secure = true
kind = "linked"

# Per-site overrides for PARKED sites, keyed by exact document-root path.
# Omit php / secure / web_root to inherit / auto-detect. `path` must match the
# scan byte-for-byte.
[[overrides]]
path = "/Users/you/Sites/blog"
php = "8.4"
secure = true
web_root = "public"

# Installed services, one table per engine.
# Known ids: mysql, mariadb, postgres, mongodb, clickhouse, redis, meilisearch, elasticsearch, versitygw. Usually managed via `yerd service`.
[services.redis]
version = "8"
port = 6379
enabled = true

# Built-in mail-capture SMTP server. ON by default - this table is written only
# when a value differs from the default (enabled, port 2525); a default config
# omits [mail] entirely. Shown here for completeness.
[mail]
enabled = true
port = 2525

# Extension telemetry. Capture is ON by default - omitted from a default file.
# When present, absent [dumps.features] keys take their defaults, so only
# changed features need listing.
[dumps]
enabled = true
port = 2304
persist = false

[dumps.features]
queries = false

# Insights. Omitted until a site records or a threshold changes.
[insights]
sites = ["blog"]

[insights.thresholds]
n_plus_one_min = 5
duplicate_min = 2
slow_query_ms = 250
large_read_rows = 1000
max_queries = 50
```

## 相关页面 {#related-pages}

- [站点](../guide/sites)：托管与关联详解
- [PHP 版本](../guide/php-versions)：管理已安装版本和按站点设置的 PHP 版本
- [HTTPS 与证书](../guide/https)：`secure` 会开启什么
- [DNS 与 .test 域名](../guide/dns)：`tld` 和 `dns_port` 的用途
- [CLI 参考](./cli/)：替你编辑此文件的命令
- [yerd-config crate](/developer/crates/yerd-config)：此架构背后的实现
