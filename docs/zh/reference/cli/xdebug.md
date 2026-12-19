# Xdebug {#xdebug}

`yerd xdebug` 为单个已安装的 PHP 版本开启或关闭**内置的 Xdebug**。第一次为某个版本开启时，Yerd 会下载预构建且经过 SHA-256 验证的 `xdebug.so`，并且只在开关打开期间将其加载到该版本的 FPM（Web）进程池中。关闭时，Xdebug 完全不会被加载。`phpdebug` / `php<version>debug` 命令转发程序（shim）会为单条 CLI 命令加载它。

完整的操作说明（IDE 设置、触发模式、性能分析、故障排除）请参阅[使用 Xdebug 调试](../../guide/xdebug)指南。

## 概要 {#synopsis}

```sh
yerd xdebug on [VERSION] [--mode <MODE>[,<MODE>...]] [--trigger | --always]
yerd xdebug off [VERSION]
yerd xdebug status
```

| 命令 | 说明 |
| --- | --- |
| `yerd xdebug on [VERSION]` | 为某个版本的 Web 进程池开启 Xdebug，必要时先下载。 |
| `yerd xdebug off [VERSION]` | 关闭 Xdebug。进程池会在不加载 Xdebug 的情况下重启；已下载的文件会保留。 |
| `yerd xdebug status` | 将每个已安装版本显示为 `已开启`、`已关闭` 或 `不可用`，并显示其模式和启动触发方式。 |

`VERSION` 为 `major.minor` 形式（例如 `8.4`），且必须已安装。省略时默认为你的[全局默认](../../guide/php-versions#the-global-default)版本。

## `on` 的标志 {#flags-for-on}

| 标志 | 说明 |
| --- | --- |
| `--mode <MODES>` | 以逗号分隔的 `xdebug.mode` 列表，可选 `debug`、`develop`、`coverage`、`profile`、`trace`、`gcstats`。`off` 会被拒绝（请使用 `yerd xdebug off`），空列表也会被拒绝。只有当每个请求都启动会话时，Xdebug 才会自动收集 GC 统计信息，因此同时使用 `gcstats` 和 `--trigger` 开启 Xdebug 会被拒绝（在代码中显式调用 `xdebug_start_gcstats()` 是另一种途径）。即使保存了这一组合，`yerd xdebug off` 也始终可用。 |
| `--trigger` | 只在存在触发器时启动会话（`xdebug.start_with_request = trigger`），触发器可以是 Cookie、查询参数或 POST 参数。`XDEBUG_TRIGGER` 会启动所有模式；`XDEBUG_SESSION` 只启动单步调试（`debug`），不启动性能分析或跟踪。 |
| `--always` | 在每个请求上都启动会话（`xdebug.start_with_request = yes`）。与 `--trigger` 冲突。 |

省略的标志会保留该版本的当前值，因此在 `yerd xdebug off` 之后运行 `yerd xdebug on`，会恢复你上次选择的模式和启动方式。从未配置过的版本从默认值开始：`--mode debug` 和 `--always`。

```sh
yerd xdebug on                              # default PHP, step debugging on every request
yerd xdebug on 8.4 --trigger                # only when the browser sends a trigger
yerd xdebug on 8.4 --mode debug,develop     # debugging plus Xdebug's dev helpers
yerd xdebug on 8.3 --mode profile --trigger # profile the requests you trigger
yerd xdebug off 8.4
yerd xdebug status
```

## `on` 设置了什么 {#what-on-sets}

版本处于开启状态时，其 FPM 进程池启动时会在命令行上带有 `zend_extension=<xdebug.so>` 和以下指令：

| 指令 | 值 |
| --- | --- |
| `xdebug.mode` | 所选模式，以逗号连接（默认 `debug`） |
| `xdebug.start_with_request` | `yes`（`--always`）或 `trigger`（`--trigger`） |
| `xdebug.client_host` | `127.0.0.1` |
| `xdebug.client_port` | `9003`（默认值；如有覆盖，你的 IDE 必须与之一致） |
| `xdebug.log_level` | `0`（没有 IDE 监听时，不会出现“Could not connect to debugging client”之类的干扰信息） |
| `opcache.jit` | `disable`（Xdebug 与 JIT 无法同时运行） |
| `xdebug.output_dir` | `{data}/xdebug`，仅在选择了 `profile`、`trace` 或 `gcstats` 时设置 |

`client_host`、`client_port`、`log_level` 和 `output_dir` 可以通过 [`yerd php ini set`](./php#custom-ini-directives) 按版本覆盖，例如 `yerd php ini set 8.4 xdebug.client_port 9000`。`xdebug.mode`、`xdebug.start_with_request` 和 `opcache.jit` 归开关管理：Xdebug 开启期间，使用这些名称的自由格式指令不会被渲染到进程池中。

## 行为 {#behaviour}

- **只重启该版本的进程池**。开启或关闭某个版本，或在开启状态下修改其模式或启动方式，只会重启该版本正在运行的进程池，不影响其他版本。没有任何变化的请求不会保存或重启任何东西。（在桌面应用中，你可以修改处于关闭状态的版本的模式，这只会将它们保存以供下次使用。应用中的**应用**只会发送你编辑过的字段，绝不会改变 Xdebug 是否开启。）
- **有限的等待时间**。下载和加载探测共有 90 秒。超过这个时间，守护进程会以 `xdebug_unavailable`（“超时”）放弃，不会保存、重启或替换任何内容。
- **首次使用时下载并进行加载探测**。某个版本第一次执行 `on` 时，会从 [`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext) 发布版下载其 `xdebug.so`，验证其 SHA-256，将其存储在 `{data}/php-ext/php-<version>/xdebug.so`，并在保存任何内容之前用该版本的 PHP 进行加载探测。版本处于开启状态时，Yerd 会在每次守护进程启动时对照发布版重新检查该文件。卸载该 PHP 版本会删除该文件及其设置。
- **绝不加载两次**。如果你为该版本通过 [`yerd php ext`](./php#custom-extensions) 注册了 Xdebug（名为 `xdebug`，或任何 `xdebug.so`），`on` 会拒绝执行；托管的 Xdebug 开启期间，`yerd php ext add` 也会拒绝注册 Xdebug。
- **普通 CLI 不受影响**。`php`、`php<version>`、`composer`、`laravel`、`wp` 和 `yerd exec` 永远不会加载 Xdebug。请使用下文的调试命令转发程序。

`--json` 会输出守护进程的 `PhpVersions` 回复，其中 `xdebug` 映射包含每个已配置版本的 `{enabled, modes, start}`，`xdebug_versions` 列表包含可使用 Xdebug 的已安装版本。三个子命令都会以此回复。

## 可用性 {#availability}

Xdebug 为 **macOS（Apple 芯片）** 和 **Linux（x86_64 和 aarch64）** 上的 **PHP 8.2、8.3、8.4 和 8.5** 发布。它不适用于[旧版 PHP](../../guide/php-versions#legacy-php-versions)（7.4 / 8.0 / 8.1），也不适用于 Intel Mac。`yerd xdebug status` 会将这些版本显示为 `不可用`。

## 错误 {#errors}

| 情况 | 错误 |
| --- | --- |
| 该版本未安装 | `not_found`：请先用 `yerd install php <version>` 安装。 |
| 为旧版本开启 Xdebug | `legacy_restricted`：“Xdebug 不支持旧版 PHP …”。*关闭*旧版本会成功，但不做任何更改。 |
| 没有适用于此版本或平台的构建 | `xdebug_unavailable`：“在 … 上没有适用于 PHP … 的 Xdebug 构建”。 |
| 下载失败（离线、代理、发布版中缺少该文件） | `xdebug_unavailable`：“无法下载适用于 PHP … 的 Xdebug”。不会保存任何内容。 |
| 该版本已加载手动注册的 Xdebug | `already_exists`：请用 `yerd php ext remove <version> <name>` 删除它。 |
| 下载或加载探测超过 90 秒 | `xdebug_unavailable`，说明已超时。不会保存任何内容。 |
| 下载的 `.so` 无法加载 | `extension_load_failed`。不会保存任何内容。 |
| 守护进程拒绝的设置，例如空的模式列表 | `invalid_setting`。不会保存任何内容。 |
| 开启 `profile`、`trace` 或 `gcstats` 时无法创建 `{data}/xdebug`（例如该路径上已有一个文件） | 一条指出该目录及修复方法的错误。不会保存任何内容；修复路径后重复请求即可创建该目录。 |
| `--mode off`、未知的模式，或 `--trigger` 与 `--always` 同时使用 | 用法错误（退出码 `2`），在联系守护进程之前给出。 |

## 调试命令转发程序：`phpdebug` 和 `php<version>debug` {#debug-shims-phpdebug-and-php-version-debug}

调试命令转发程序会在加载 Xdebug 的情况下运行一条 CLI 命令，无论 Web 开关如何设置。它们位于 `{data}/bin` 中，与 `php` 和 `phpcover` 命令转发程序放在一起：

- **`phpdebug`** 跟随你的全局默认版本。
- **`php<version>debug`**（例如 `php8.4debug`）为每个在本平台上发布了 Xdebug 的已安装版本提供（旧版本和 Intel Mac 上没有）。

Yerd 只管理指向 `yerd` 包装二进制文件的链接形式的调试别名，无论该二进制文件是当前的，还是旧的副本（例如应用移动位置之后）。如果 `{data}/bin/phpdebug`（或带版本号的别名）是其他任何东西，包括指向其他程序的链接，或指向其他不存在目标的悬空链接，Yerd 都会保留原样，并记录一条警告，而不是覆盖它。指向 `yerd` 二进制文件的链接在需要时会被重新指向当前的二进制文件。

```sh
phpdebug artisan migrate                         # step-debug an artisan command
php8.4debug vendor/bin/phpunit --filter MyTest   # step-debug a single test
XDEBUG_MODE=coverage phpdebug vendor/bin/phpunit --coverage-text
phpdebug -m | grep -i xdebug                     # prints Xdebug
```

它们使用与开关相同的默认值（`debug` 模式、每次运行都启动、`127.0.0.1:9003`、静默日志、禁用 JIT），然后在此基础上应用你按版本设置的 CLI 指令，因此 `yerd php ini set` 的覆盖值在这里同样生效。Xdebug 自身的 `XDEBUG_MODE` 环境变量可为单次运行覆盖模式。

调试命令转发程序需要该版本的 `xdebug.so` 存在于磁盘上。如果尚未下载，命令转发程序会提示你运行一次 `yerd xdebug on <version>`；如果你只想进行 CLI 调试，可以随后立即将其 `off`，已下载的文件会保留。命令转发程序宁可失败也不会在没有 Xdebug 的情况下运行；如果该版本已加载手动注册的 Xdebug，它们也会拒绝运行。它们只存在于 macOS 和 Linux 上。

关于 `phpcover`（更快的、基于 pcov 的覆盖率命令转发程序），请参阅[代码覆盖率](../../guide/code-coverage)。

## 另请参阅 {#see-also}

- [使用 Xdebug 调试](../../guide/xdebug)：IDE 设置、触发模式、性能分析和故障排除。
- [PHP](./php)：自定义扩展和按版本的 ini 指令。
- [配置参考](../configuration#php)：`[php.xdebug]` 表。
