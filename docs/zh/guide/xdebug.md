# 使用 Xdebug 调试 {#debugging-with-xdebug}

Yerd 为 PHP 8.2-8.5 附带了 [**Xdebug**](https://xdebug.org) 3.5，因此你无需自行构建或注册扩展，就能对 `.test` 站点进行单步调试、分析慢请求或调试 CLI 命令。它是一个**按版本的开关**：为你正在调试的 PHP 版本打开它，其他所有版本仍会全速运行。

::: info 关闭时没有任何开销
某个版本的 Xdebug 关闭时，Yerd 完全不会加载它：该版本的 PHP-FPM 进程池启动时与不支持 Xdebug 时完全相同。普通的 `php`、`composer` 和 `laravel` 也从不加载它。Xdebug 只会在你要求的地方加载。
:::

## 打开 Xdebug {#turning-it-on}

### 在桌面应用中 {#in-the-desktop-app}

打开 **PHP** 页面，在列表中选择一个版本，然后切换其详情面板中 **Xdebug** 区域的开关。开关会立即生效：首次打开时，Yerd 会为该版本下载 Xdebug，检查它能否加载，然后带着它重启该版本的进程池。之后列表会为该版本显示**已启用 Xdebug**。

<ThemedImage light="/images/xdebug-settings-light.webp" dark="/images/xdebug-settings-dark.webp" alt="选中 PHP 8.4 并滚动到其 Xdebug 区域的 PHP 页面：开关已打开，已选择单步调试和开发辅助模式，启动选项为仅在收到触发信号时启动并带有应用按钮，下方是 IDE 端口提示；列表中 8.4 显示已启用 Xdebug" />

同一区域还可以选择[模式](#modes)，并选择 Xdebug 是**每次请求时启动**还是**仅在收到触发信号时启动**。这些修改是暂存的：修改后按**应用**。应用只会保存你修改的内容，不改变开关状态，因此你可以在 Xdebug 关闭时设置某个版本的模式。如果在打开开关时还有未应用的修改，它们会随之一起保存，不需要再按**应用**。关闭开关时，这些修改仍保持暂存。

首次为某个版本打开时，下载和加载检查可能需要一点时间。如果 90 秒内没有完成，Yerd 会放弃，告诉你已超时，并且不做任何更改；请检查网络连接后重试。

### 通过命令行 {#from-the-command-line}

```sh
yerd xdebug on          # your default PHP version
yerd xdebug on 8.4      # a specific version
yerd xdebug status      # which versions have it on
yerd xdebug off 8.4     # back to full speed
```

只有该版本的进程池会重启。使用其他版本的站点不受影响。所有参数参见 [`yerd xdebug` 参考](../reference/cli/xdebug)。

通过 [`yerd mcp`](./ai-agents) 连接的 AI 智能体可以用 `set_xdebug` 工具完成同样的操作。它的 `enabled` 参数是可选的：省略它即可只修改模式或启动方式，并保持 Xdebug 当前的开关状态。

## Yerd 的默认配置 {#what-yerd-sets-up}

开箱即用，打开 Xdebug 后你会得到：

| 设置 | 值 | 原因 |
| --- | --- | --- |
| 模式 | `debug` | 单步调试。 |
| 启动 | 每次请求（`xdebug.start_with_request = yes`） | 页面一加载，IDE 就会收到连接。 |
| IDE 地址 | `127.0.0.1:9003` | Xdebug 3 在本机上的默认端口。 |
| 日志 | 静默（`xdebug.log_level = 0`） | IDE 未监听时，不会在每个请求中都出现 “Could not connect to debugging client” 消息。 |
| JIT | 停用（`opcache.jit = disable`） | Xdebug 和 OPcache JIT 不能同时运行。OPcache 本身保持开启。 |

因此剩下唯一要做的就是让 IDE 监听 9003 端口（或者你[覆盖后](#changing-the-port-and-other-settings)的 `xdebug.client_port`）。

::: tip 用完后关闭它
即使没有任何程序在监听，Xdebug 也会拖慢它所加载到的每个请求。调试结束后请关闭它，或者切换到[触发模式](#trigger-mode)，让它只在你要求时启动。
:::

## 配置 IDE {#setting-up-your-ide}

你的站点直接从项目目录提供服务，因此 Xdebug 和编辑器看到的文件路径相同，**不需要路径映射**。

### VS Code {#vs-code}

安装 [PHP Debug](https://marketplace.visualstudio.com/items?itemName=xdebug.php-debug) 扩展，然后在项目中添加 `.vscode/launch.json`：

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "name": "Listen for Xdebug",
      "type": "php",
      "request": "launch",
      "port": 9003
    }
  ]
}
```

在 Run and Debug 面板中启动 **Listen for Xdebug**，设置断点，然后在浏览器中加载页面。

### PhpStorm {#phpstorm}

1. 在 **Settings → PHP → Debug** 中，确保 Xdebug 的 **Debug port** 包含 `9003`（默认值为 `9000,9003`）。
2. 点击工具栏中的 **Start Listening for PHP Debug Connections**。
3. 设置断点并加载页面。首次加载时，PhpStorm 会请你接受来自站点的传入连接；接受后，它会为该 `.test` 主机创建一个服务器条目。

::: info 通过符号链接打开了项目？
如果你在编辑器中打开项目时使用的路径与 Yerd 提供服务的路径不同（例如通过符号链接），Xdebug 会报告真实路径，断点将无法匹配。请打开真实的目录，或添加路径映射。
:::

## 触发模式 {#trigger-mode}

每次请求都启动是最简单的入门方式，但这意味着每次页面加载（包括由 PHP 提供的静态资源和后台的 `fetch` 调用）都会尝试启动会话。**触发模式**只在请求要求时才启动会话：

```sh
yerd xdebug on 8.4 --trigger
```

或者在桌面应用的 Xdebug 区域中选择触发选项，然后按**应用**。

触发器可以是 cookie、查询参数或 POST 参数，哪一个有效取决于模式：

- **`XDEBUG_TRIGGER`** 会启动所有模式：调试、性能分析和跟踪。在 URL 后加上 `?XDEBUG_TRIGGER=1`，或者把它设为 cookie。
- **`XDEBUG_SESSION`** 只会启动**单步调试**。它不会生成性能分析文件或跟踪文件。

设置触发器最简单的方法是使用浏览器的 Xdebug 辅助扩展（在浏览器的扩展商店中搜索 “Xdebug helper”）：点击它的图标，选择 **Debug**（或 **Profile** / **Trace**），然后重新加载。用 `yerd xdebug on 8.4 --always` 可以回到每次请求都启动的模式。

## 模式 {#modes}

Xdebug 能做的不止单步调试。用 `--mode`（或桌面应用中的复选框）选择任意组合：

| 模式 | 作用 |
| --- | --- |
| `debug` | 配合 IDE 进行单步调试（默认）。 |
| `develop` | 开发辅助：更丰富的 `var_dump()` 输出，以及出错时的堆栈跟踪。 |
| `coverage` | 代码覆盖率，包括分支和路径覆盖率。 |
| `profile` | 为每个请求写入一份 cachegrind 性能分析文件。 |
| `trace` | 为每个请求写入一份函数跟踪文件。 |
| `gcstats` | 垃圾回收统计，从每个请求开始时自动收集。这种自动收集只在每个请求都启动会话时才会发生，从不由触发器启动，因此 Yerd 不会在 `gcstats` 与触发模式同时选中时打开 Xdebug。（在你自己的代码中调用 `xdebug_start_gcstats()` 则会显式开始收集，与启动设置无关。）即使保存了这一组合，关闭 Xdebug 也始终是允许的。 |

```sh
yerd xdebug on 8.4 --mode debug,develop
```

至少需要选择一个模式。要关闭 Xdebug，请使用 `yerd xdebug off`（`off` 不是一种模式）。你的选择会被记住，因此先 `yerd xdebug off` 再 `yerd xdebug on`，会恢复相同的模式和启动方式。

::: warning 性能分析和跟踪开销很大
`profile` 和 `trace` 会为它们运行的**每个**请求写入一个文件，并显著拖慢这些请求。请把它们与 `--trigger` 搭配使用，只分析你选择的请求。
:::

### 性能分析和跟踪的输出 {#profile-and-trace-output}

选中 `profile`、`trace` 或 `gcstats` 时，Yerd 会把 `xdebug.output_dir` 指向其数据目录中的 `xdebug` 文件夹，并为你创建它：

| 操作系统 | 输出目录 |
| --- | --- |
| macOS | `~/Library/Application Support/io.yerd.Yerd/xdebug` |
| Linux | `~/.local/share/yerd/xdebug`（或 `$XDG_DATA_HOME/yerd/xdebug`） |

性能分析文件命名为 `cachegrind.out.<pid>`，可以在 KCachegrind、QCachegrind 或 PhpStorm 的性能分析查看器中打开。这个目录不会自动清理，用完后请删除旧文件。要写入其他位置，请覆盖该目录（见下一节）。

如果在 Xdebug 以这些模式之一打开时 Yerd 无法创建该目录（例如该路径上已经有一个文件），请求会失败，并给出一条指明该目录以及修复方法的错误，且不会保存任何内容。修复路径后再次发送相同的请求：即使设置本身没有变化，Yerd 这时也会创建该目录。

## 修改端口和其他设置 {#changing-the-port-and-other-settings}

默认值适合本地 IDE，但你可以用 [`yerd php ini`](../reference/cli/php#custom-ini-directives) 按版本覆盖它们。例如，要保留一个监听 Xdebug 2 端口的旧 IDE 配置：

```sh
yerd php ini set 8.4 xdebug.client_port 9000
```

你自己的 `xdebug.client_host`、`xdebug.client_port`、`xdebug.log_level`、`xdebug.output_dir`、`xdebug.idekey` 以及其他 `xdebug.*` 指令会优先于 Yerd 的值。有三项设置属于开关本身，只能通过开关修改：`xdebug.mode` 和 `xdebug.start_with_request`（使用 `--mode` 和 `--trigger` / `--always`），以及 `opcache.jit`，它在 Xdebug 打开期间保持停用。你用这些名称设置的指令，在关闭 Xdebug 之前会被该版本的进程池忽略。

Xdebug 打开期间，版本的进程池还会忽略守护进程环境中的 `XDEBUG_MODE`、`XDEBUG_CONFIG` 以及触发变量（例如 `XDEBUG_SESSION`），因此 shell 变量无法悄悄改变开关的设置。原本要放进 `XDEBUG_CONFIG` 的内容，请改用 `yerd php ini` 设置。

## 使用 `phpdebug` 调试 CLI 命令 {#debugging-cli-commands-with-phpdebug}

Web 开关只影响你的站点。要调试 artisan 命令、手动运行的队列任务或单个测试，请通过**调试命令转发程序**（debug shim）运行它：

```sh
phpdebug artisan migrate:fresh --seed
php8.4debug vendor/bin/phpunit --filter InvoiceTest
```

- **`phpdebug`** 在加载 Xdebug 的情况下运行你的[默认](./php-versions#the-global-default) PHP 版本。
- **`php<version>debug`**（例如 `php8.4debug`）固定一个版本。你的平台上每个已发布 Xdebug 的已安装版本都有一个，因此旧版 PHP 和 Intel Mac 上没有。

Yerd 只管理指向 `yerd` 包装程序的链接形式的调试别名，包括应用迁移位置后留下的旧副本。如果 `{data}/bin/phpdebug`（或某个带版本号的调试别名）处已经有其他东西，包括指向其他程序的链接，或者指向其他不存在目标的失效链接，Yerd 会保持原样并记录一条警告，而不是替换它。请重命名或删除该文件，然后重启 Yerd 以获得调试命令转发程序。

它们位于 `{data}/bin` 中，与 `php` 和 `phpcover` 命令转发程序放在一起，因此只要该目录在你的 `PATH` 中，它们就能在任何地方使用。它们使用与 Web 开关相同的默认值，并会读取你按版本设置的 `yerd php ini` 指令，无论该版本的 Web 开关是否打开。你的 `xdebug.*` 指令会覆盖调试命令转发程序的默认值，但在调试命令转发程序下 OPcache JIT 始终保持停用。

调试命令转发程序需要该版本的 Xdebug 下载。如果尚未下载，它会提示你运行一次 `yerd xdebug on <version>`。这也会为你的站点打开调试；如果你只需要 CLI，请紧接着运行 `yerd xdebug off <version>`。下载的文件会保留。

::: info 更新跟随 Web 开关
当某个版本的 Web 开关打开时，Yerd 每次守护进程启动都会将其 `xdebug.so` 与最新发布版本进行比较，并在需要时更新。只通过 `phpdebug` 使用的版本会保留它已下载的副本；把它的开关打开一次即可刷新。
:::

只有调试命令转发程序自己的进程（以及它通过绝对路径启动的 PHP 进程，例如 PHPUnit 的子进程）会加载 Xdebug。从 `PATH` 运行 `php` 的子进程会使用普通的 `php` 命令转发程序，不带 Xdebug。

### 使用 Xdebug 获取代码覆盖率 {#code-coverage-with-xdebug}

Yerd 还内置了 pcov，它是获取行覆盖率更快的方式：参见[代码覆盖率](./code-coverage)和 `phpcover`。当你需要 pcov 不支持的**分支或路径覆盖率**时，请使用 Xdebug 的覆盖率。Xdebug 自己的 `XDEBUG_MODE` 变量可以让调试命令转发程序在一次运行中从调试切换到覆盖率：

```sh
XDEBUG_MODE=coverage phpdebug vendor/bin/phpunit --coverage-text
XDEBUG_MODE=coverage phpdebug vendor/bin/phpunit --path-coverage --coverage-html coverage
```

| | `phpcover`（pcov） | `XDEBUG_MODE=coverage phpdebug` |
| --- | --- | --- |
| 行覆盖率 | 是 | 是 |
| 分支 / 路径覆盖率 | 否 | 是 |
| 速度 | 快 | 明显较慢 |
| 下载 | 每次安装 PHP 时自动下载 | 首次运行 `yerd xdebug on <version>` 时 |

## 可用范围 {#where-it-s-available}

Xdebug 为 **PHP 8.2、8.3、8.4 和 8.5** 构建，适用于：

- Apple Silicon 上的 **macOS**
- x86_64 和 aarch64 上的 **Linux**

它不适用于[旧版 PHP](./php-versions#legacy-php-versions)（7.4、8.0、8.1）或 Intel Mac。这些版本在 `yerd xdebug status` 和桌面应用中显示为**不可用**，`yerd xdebug on` 会说明原因。`.so` 从 [`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext) 的发布中下载，经过 SHA-256 校验，存放在 `{data}/php-ext/php-<version>/xdebug.so`。卸载 PHP 版本会删除它的副本及其 Xdebug 设置。

## 故障排除 {#troubleshooting}

**断点从未命中。**

- 检查 IDE 是否确实在监听 Xdebug 的端口：默认是 **9003**，或者你为该版本设置的 `xdebug.client_port`。`lsof -nP -iTCP:9003 -sTCP:LISTEN`（把 9003 换成你的端口）应该会显示你的编辑器。如果有其他程序占用了该端口，请停止它，或者[把 Xdebug 移到其他端口](#changing-the-port-and-other-settings)。
- 检查该站点所用的版本是否已打开 Xdebug：运行 `yerd xdebug status`，并用 `yerd sites` 查看站点的 PHP 版本。
- 在[触发模式](#trigger-mode)下，确保辅助扩展设为 **Debug**，然后重新加载页面。
- Xdebug 通过 `127.0.0.1` 从 PHP 连接到 IDE，因此防火墙很少会造成阻碍。如果你的 IDE 运行在其他地方（虚拟机、容器、远程机器），请用 `yerd php ini set` 把 `xdebug.client_host` 设为它的地址，并在该机器的防火墙中允许该端口（除非你修改了 `xdebug.client_port`，否则为 9003）的入站连接。
- 要查看 Xdebug 在做什么，可以把它的日志指向一个你可写入的文件，并临时提高日志级别，加载页面后再读取该文件：`yerd php ini set 8.4 xdebug.log /tmp/xdebug.log` 和 `yerd php ini set 8.4 xdebug.log_level 7`。只设置级别不会写入任何内容，因为 Xdebug 默认没有日志文件。之后请 `unset` 这两项。

**Composer 或某个工具在 `phpdebug` 下运行时丢掉了 Xdebug。** Composer、PHPStan、Psalm 等工具使用 [`composer/xdebug-handler`](https://github.com/composer/xdebug-handler)，它会在不加载 Xdebug 的情况下重启进程以保持速度。要调试其中某个工具，请设置该工具的退出变量，例如对 Composer 使用 `COMPOSER_ALLOW_XDEBUG=1 phpdebug path/to/composer.phar install`（其他工具会在文档中说明它们自己的 `<TOOL>_ALLOW_XDEBUG` 变量或参数）。普通的 `composer` 命令转发程序从不加载 Xdebug，因此正常的 Composer 运行不受影响。

“**PHP … 已加载手动注册的 Xdebug**”。你在 Xdebug 内置之前用 `yerd php ext add` 注册过自己的 `xdebug.so`。加载两份副本会破坏 PHP，因此 Yerd 会拒绝。请删除你自己的副本，改用内置的 Xdebug：

```sh
yerd php ext list                  # find the name, e.g. xdebug
yerd php ext remove 8.4 xdebug
yerd xdebug on 8.4
```

如果你还用 `yerd php ini` 设置过 `xdebug.mode`，也可以把它删除（`yerd php ini unset 8.4 xdebug.mode`）：现在由开关来设置它。

“**在 … 上没有适用于 PHP … 的 Xdebug 构建**”。该版本或你的平台不在[支持范围](#where-it-s-available)内。请为你正在调试的站点使用受支持的版本。

“**无法下载适用于 PHP … 的 Xdebug**”。首次 `on` 需要下载扩展。请检查网络连接，如果你在[出站代理](./corporate-networks)之后，也请检查代理设置，然后重试。下载失败时不会保存任何内容。

**打开 Xdebug 时超时。** 下载和加载检查有 90 秒的时间完成。未能完成时，Yerd 会停止并返回一个说明已超时的 `xdebug_unavailable` 错误，且不做任何更改：Xdebug 保持原来的状态。通常是因为网络连接缓慢或卡住；请重试。

**即使没有打开 IDE，页面也很慢。** 这是因为 Xdebug 在每个请求中都会启动会话。请关闭它，或者切换到[触发模式](#trigger-mode)。

## 相关内容 {#related}

- [`yerd xdebug` 参考](../reference/cli/xdebug)：每条命令、参数和错误。
- [PHP 版本](./php-versions)：按版本设置、自定义扩展和 ini 指令。
- [代码覆盖率](./code-coverage)：pcov 和 `phpcover` 命令转发程序。
- [配置参考](../reference/configuration#php)：`[php.xdebug]` 的存储方式。
