# PHP {#php}

Yerd 下载预构建的静态 PHP 版本，并为每个已安装版本运行一个 FPM 进程池。[PHP 版本指南](../../guide/php-versions)对此有深入介绍。

## 选择版本 {#choosing-the-version}

`use` 命令根据参数个数有不同含义：

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd use <VERSION>` | 设置**全局**默认版本：终端中的 `php` 命令转发程序（shim）以及站点的回退版本。 | `yerd use 8.5` |
| `yerd use <SITE> <VERSION>` | 为单个指定站点设置 PHP 版本。 | `yerd use blog 8.3` |
| `yerd use <SITE> --default` | 取消站点固定的版本，使其跟随全局默认版本。 | `yerd use blog --default` |

```sh
yerd use 8.5          # global default for the `php` shim and new sites
yerd use blog 8.3     # pin one site to 8.3
```

全局 `yerd use <version>` 成功后（仅限人类可读输出），`yerd` 会输出提示，告诉你托管的 `php` 命令转发程序位于哪个目录；如果 `PATH` 中更靠前的位置有另一个 `php` 会遮蔽它，还会发出警告。

::: warning `yerd use` 拒绝将旧版本设为默认版本
对于已停止支持的[旧版本](../../guide/php-versions#legacy-php-versions)（7.4 / 8.0 / 8.1），`yerd use <VERSION>` 会被拒绝：旧版本不能作为全局默认版本。`yerd use <SITE> <VERSION>` 仍然接受旧版本，只将其固定到该站点。
:::

## 管理已安装的版本 {#managing-installed-versions}

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd install php <VERSION> [--legacy]` | 安装一个 PHP 版本（下载预构建的静态版本）。 | `yerd install php 8.5` |
| `yerd uninstall php <VERSION>` | 卸载一个 PHP 版本（删除其文件；正在使用时会被阻止）。 | `yerd uninstall php 8.3` |
| `yerd update php [VERSION]` | 将 PHP 版本更新到最新发布。省略版本则更新所有已安装的版本。 | `yerd update php` |
| `yerd restart php [VERSION]` | 重启 PHP FPM 进程池。省略版本则重启所有正在运行的进程池。 | `yerd restart php 8.5` |
| `yerd list php [--check] [--available]` | 列出已安装的 PHP 版本和全局默认版本。 | `yerd list php` |

```sh
yerd install php 8.5      # download + run an 8.5 FPM pool
yerd update php           # update all installed versions to latest
yerd update php 8.5       # update just 8.5
yerd restart php          # restart every running pool
yerd uninstall php 8.3    # remove 8.3 (refused if a site still uses it)
```

### `--legacy` 标志 {#the-legacy-flag}

`7.4`、`8.0` 和 `8.1` 是已停止支持的[旧版本](../../guide/php-versions#legacy-php-versions)，由单独的清单提供。安装它们需要显式加上 `--legacy` 标志：

```sh
yerd install php 7.4 --legacy
```

不加 `--legacy` 时，`yerd install php 7.4` 会输出停止支持警告并拒绝安装。对于受支持的版本，`--legacy` 不起任何作用（会被接受，但没有必要）。

### `yerd list php` 标志 {#yerd-list-php-flags}

| 标志 | 说明 |
| --- | --- |
| `--check` | 立即查询发行源，刷新“有可用更新”状态。不加此标志时，状态来自守护进程的缓存（不访问网络）。 |
| `--available` | 改为列出可从发行源安装的版本，并标记已安装的版本。**优先于 `--check`**。 |

```sh
yerd list php                 # installed versions, from cache (no network)
yerd list php --check         # installed versions, freshly checking for updates
yerd list php --available     # everything installable, tagging what you have
```

已安装的版本每行输出一个；当前默认版本标记为 `（默认）`，有更新发布的版本会显示 `有可用更新：<installed> → <latest>`。随后每个已安装版本都有一个 `PHP <version>:` 小节，列出其按版本覆盖项、自定义 ini 指令和 [FPM 进程池大小](#fpm-pool-size)；进程池这一行总会输出，对于你没有改动过的版本显示 `（默认）`。如果没有安装任何版本，`yerd list php` 会建议运行 `yerd install php <default>`。

`yerd list php --available` 还会在末尾输出 **旧版（已停止支持，缺少代码覆盖率和调试输出，无法设为默认）** 小节，列出可安装的[旧版本](../../guide/php-versions#legacy-php-versions)，并标记已安装的版本；没有旧版本时省略该小节。

## 全局 PHP ini 设置 {#global-php-ini-settings}

`set` 和 `unset` 管理应用于**每个**已安装版本的全局 PHP ini 默认值。`set` 写入一个值；`unset` 将设置重置为 PHP 的内置默认值（通信约定是一个空值）。

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd set php <SETTING> <VALUE> [--only <VERSION>]` | 设置 PHP ini 默认值。加上 `--only` 时，只影响该已安装版本（按版本覆盖）。 | `yerd set php memory_limit 512M` |
| `yerd unset php <SETTING> [--only <VERSION>]` | 将设置重置为 PHP 的内置值。加上 `--only` 时，只删除该版本的覆盖值（重新使用全局默认值）。 | `yerd unset php memory_limit` |

```sh
yerd set php memory_limit 512M
yerd set php display_errors On
yerd unset php memory_limit
yerd set php memory_limit 1G --only 8.3    # only PHP 8.3 gets 1G
yerd unset php memory_limit --only 8.3     # 8.3 inherits the global value again
```

**优先级**：版本的生效值在设置了 `--only` 覆盖时为该覆盖值，否则为全局值，再否则为 PHP 的内置默认值。修改按版本的值**只会**重启该版本的进程池；修改全局值会重启所有正在运行的进程池。按版本的值在卸载并重新安装该版本后仍会保留。

设置名称（对于 `set` 还包括值）会在连接前于客户端校验，因此拼写错误或格式不对的值会直接给出清晰的用法错误，而无需往返守护进程。支持的设置如下：

| 设置 | 格式 |
| --- | --- |
| `memory_limit` | 字节大小（例如 `512M`），或 `-1` 表示不限制 |
| `max_execution_time` | 整数 |
| `max_input_time` | 整数 |
| `max_file_uploads` | 整数 |
| `upload_max_filesize` | 字节大小（例如 `64M`） |
| `post_max_size` | 字节大小（例如 `64M`） |
| `display_errors` | 布尔开关（例如 `On` / `Off`） |
| `error_reporting` | 一个 `error_reporting` 表达式 |
| `ffi.enable` | 开/关（例如 `on` / `off`）；默认关闭。仅限 Web（FPM）：`on` 会写入 `php_admin_value[ffi.enable] = true`，使 FFI 可在 Web 请求中使用（php-vips 需要）；`off` 或未设置时保持 PHP 的 `preload` 默认值。CLI 已允许使用 FFI。libvips 需要另行安装 |

::: tip 提示
`yerd list php` 会在 `设置：` 块下回显已配置的设置，每个版本的覆盖项、指令和进程池大小随后列在 `PHP <version>:` 小节中，方便你确认当前生效的配置。这些设置如何存储以及如何渲染到 FPM 配置中，请参阅[配置参考](../configuration)。
:::

## 自定义扩展 {#custom-extensions}

`yerd php ext` 用于注册 Yerd 构建中未附带的额外 PHP 扩展（`.so`）。已注册的扩展会同时加载到对应版本的 FPM（Web）运行时**和** CLI 中。原生扩展与 PHP 次版本的 ABI 绑定，因此每个扩展都注册在某一个版本下。

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd php ext add <VERSION> <PATH> [--zend] [--name <NAME>]` | 为某个版本注册扩展。 | `yerd php ext add 8.5 /opt/php/pecl/scrypt.so` |
| `yerd php ext remove <VERSION> <NAME>` | 按名称删除已注册的扩展。 | `yerd php ext remove 8.5 scrypt` |
| `yerd php ext list` | 按版本分组列出已注册的扩展。 | `yerd php ext list` |

```sh
yerd php ext add 8.5 /opt/homebrew/lib/php/pecl/20250925/scrypt.so
yerd php ext add 8.5 /opt/php/ioncube_loader.so --zend --name ioncube
yerd php ext list
yerd php ext remove 8.5 scrypt
```

- `VERSION` 为 `major.minor` 形式（例如 `8.5`），且必须已安装。
- `PATH` 必须是以 `.so` 结尾的绝对路径，不能包含控制字符、NUL、`"` 或 `$`（允许空格）。它会在连接前于客户端校验，因此错误的路径会直接给出清晰的用法错误，而无需往返守护进程。
- `--zend` 将其作为 `zend_extension`（类似 opcache）加载，而不是普通的 `extension`。
- `--name` 设置用于删除和显示的名称；默认为 `.so` 文件的基本名称。

执行 `add` 时，守护进程会用该版本的 PHP 对 `.so` 进行**加载探测**，如果无法加载（为其他版本构建、缺少依赖，或者 Zend 扩展注册时没有加 `--zend`）就拒绝注册，因此有问题的扩展会给出明确的错误，而不是导致进程池损坏。`add`/`remove` 会重启该版本正在运行的 FPM 进程池。

::: tip Xdebug 已内置
无需自行注册 Xdebug：Yerd 为 PHP 8.2-8.5 附带了 Xdebug，可通过 [`yerd xdebug on`](./xdebug) 按版本启用。某个版本的托管 Xdebug 处于开启状态时，`add` 会拒绝为该版本注册 `xdebug.so`；手动注册的 Xdebug 已加载时，`yerd xdebug on` 也会拒绝执行，因此 Xdebug 绝不会被加载两次。请参阅[使用 Xdebug 调试](../../guide/xdebug)。
:::
`yerd php ext list` 会为 `.so` 在磁盘上缺失的扩展加上 `（缺失！）` 标记。扩展注册表的存储方式请参阅[配置参考](../configuration#php)。

## 自定义 ini 指令 {#custom-ini-directives}

`yerd php ini` 为**单个**已安装版本设置自由格式的 ini 指令，即 Yerd 类型化允许列表未涵盖的指令，通常是 `apc.shm_size` 或 `opcache.jit_buffer_size` 之类的扩展设置。它们会应用于该版本的 FPM（Web）进程池及其 CLI。

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd php ini set <VERSION> <NAME> <VALUE>` | 为单个已安装版本设置一条指令。 | `yerd php ini set 8.3 apc.shm_size 128M` |
| `yerd php ini unset <VERSION> <NAME>` | 删除一条指令。 | `yerd php ini unset 8.3 apc.shm_size` |
| `yerd php ini list` | 列出按版本覆盖项、指令和进程池大小（输出与 `yerd list php` 相同）。 | `yerd php ini list` |

```sh
yerd php ext add 8.3 /opt/php/pecl/mongodb.so          # 1. load the extension
yerd php ini set 8.3 mongodb.debug stderr               # 2. configure it
yerd php ini list
yerd php ini unset 8.3 mongodb.debug
```

名称和值会进行**格式校验**（不能包含控制字符或 ini 元字符 `[ ] = ; #`），但不做语义校验：PHP 无法识别的格式正确的指令会被 PHP 直接忽略。Yerd 通过类型化途径管理的指令会被拒绝，并提示应使用的命令：八个[允许列表中的设置](#global-php-ini-settings)（使用 `yerd set php`，可加 `--only`）、`extension`/`zend_extension`（使用 `yerd php ext`），以及 `openssl.cafile`/`curl.cainfo`（由 Yerd 管理 CA 证书包）。

在 FPM 进程池配置中，指令渲染为 `php_value[name] = value`（FPM 会转换布尔值指令）；在该版本的 CLI ini 中，渲染为普通的 `name = value` 行。设置或删除指令只会重启该版本的进程池，指令在卸载并重新安装该版本后仍会保留。

某个版本的[托管 Xdebug](./xdebug) 处于开启状态时，此处设置的 `xdebug.mode`、`xdebug.start_with_request` 和 `opcache.jit` 指令不会渲染到该版本的进程池中（Yerd 在 FPM 命令行上设置它们）。其他任何 `xdebug.*` 指令（例如 `xdebug.client_port`）仍然生效，并覆盖 Yerd 的值。

FPM 自身的进程池块设置（任何以 `pm.` 开头的设置）**不是** ini 指令，在此处会被拒绝，并提示改用 [`yerd php pool`](#fpm-pool-size)。

## FPM 进程池大小 {#fpm-pool-size}

`yerd php pool` 设置单个已安装版本可同时运行多少个 PHP 工作进程。这就是 FPM 的 `pm.max_children`，它只应用于该版本的 Web（FPM）进程池，绝不影响其 CLI。

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd php pool set <VERSION> max_children <N>` | 为单个已安装版本设置工作进程数上限。 | `yerd php pool set 8.4 max_children 32` |
| `yerd php pool unset <VERSION> max_children` | 将上限重置为默认值 16。 | `yerd php pool unset 8.4 max_children` |
| `yerd php pool list` | 列出按版本覆盖项、指令和进程池大小（输出与 `yerd list php` 相同）。 | `yerd php pool list` |

```sh
yerd php pool set 8.4 max_children 32
yerd php pool list
#   pm.max_children = 32  (overrides default 16)
yerd php pool unset 8.4 max_children
```

默认值为 **16**，可接受的范围是 **1 到 1024**。Yerd 以 FPM 的 `ondemand` 模式运行每个进程池，因此工作进程在请求到达时才启动，而不是预先分配：进程池空闲时，提高上限不会带来任何开销。空闲的工作进程会保留十分钟后才退出，因此在一次工作会话中重新加载页面时会复用已预热的工作进程。当请求开始排在长时间运行的任务之后时，请提高上限，例如队列工作进程、并行测试运行，或针对同一站点打开了许多浏览器标签页。

设置或重置上限只会重启该版本的进程池，该值在卸载并重新安装该版本后仍会保留。在桌面应用中，同样的控件位于该版本的按版本配置中，即 **FPM 工作进程数**。

## FPM 日志 {#fpm-log}

`yerd php logs` 输出某个版本 FPM 日志的末尾部分。其中记录的是 PHP 自身写入的内容，而不是你的应用记录的日志：致命错误和解析错误、“Allowed memory size exhausted”、`max_execution_time` 超时、警告、崩溃的工作进程，以及 FPM 自身的进程池消息。当页面返回空白的 500 错误，而你的应用日志和 [Insights](../../guide/laravel-dumps) 中都没有任何记录时，就应该查看这里。

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd php logs <VERSION> [-n N]` | 输出最后 `N` 行（默认 100）。 | `yerd php logs 8.4 -n 50` |

日志涵盖当前运行的守护进程：守护进程每次全新启动都会写入一个新文件，因此不会出现之前运行的日志行。`yerd restart daemon` 会原地重启，并继续写入同一个文件。日志行取自文件最后的 64 KiB，因此较大的 `-n` 输出的行数可能少于请求的行数。进程池尚未启动的版本会输出 `暂无日志输出`。在桌面应用中，打开 PHP 站点的 **···** 菜单并选择 **PHP 日志**，即可实时跟踪该站点所用版本的日志（Laravel Rust 和 Laravel Go 站点没有此项）。
