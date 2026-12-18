# 代码覆盖率 {#coverage}

`yerd coverage` 会在启用捆绑的 [pcov](../../guide/code-coverage) 行覆盖率驱动的情况下运行你的**默认** PHP 版本，然后把 `coverage` 子命令之后的所有内容原样转发给 PHP。它是 `phpcover` 命令转发程序（shim）的显式入口：覆盖率机制相同，但无需把命令转发程序目录加入 `PATH`，就能在 `yerd --help` 中找到。

与 `elevate`/`path` 一样，它**不**对应任何 IPC 请求：它直接在你的终端中 `exec` PHP（继承你的 stdin/stdout/stderr、参数和退出码），而不是请守护进程做任何事。（尝试通过 IPC 路由它会被视为明确的用法错误。）

```sh
yerd coverage [ARGS...]
```

| 命令 | 说明 |
| --- | --- |
| `yerd coverage [ARGS...]` | 在启用 pcov 的情况下运行默认 PHP 版本，并把 `ARGS` 传给 PHP。 |

```sh
yerd coverage artisan test --coverage         # Laravel / Pest / PHPUnit
yerd coverage vendor/bin/phpunit --coverage-text
yerd coverage -r 'var_dump(extension_loaded("pcov"));'   # prints bool(true)
```

进程退出码就是 PHP 自己的退出码，因此 `yerd coverage` 在 CI 中的组合方式与它所包装的解释器完全相同。

::: tip 需要 Xdebug 的覆盖率驱动？
pcov 只提供行覆盖率。如需路径或分支覆盖率，请在调试命令转发程序下运行测试套件：`XDEBUG_MODE=coverage phpdebug vendor/bin/phpunit --path-coverage`。它比 pcov 慢；参见[使用 Xdebug 调试](../../guide/xdebug#code-coverage-with-xdebug)和 [`yerd xdebug`](./xdebug)。
:::

## 固定版本 {#pinning-a-version}

`yerd coverage` 始终跟随你的[全局默认](../../guide/php-versions#the-global-default)版本。要把覆盖率固定到特定版本，请直接使用该版本的覆盖率命令转发程序：

```sh
php8.4cover vendor/bin/pest --coverage
php8.5cover artisan test --coverage
```

## 透传行为 {#passthrough-behaviour}

`coverage` 子命令之后的所有内容都直接交给 PHP，因此选项属于你的脚本或测试运行器，而不属于 `yerd`：

- **位于开头**的 `yerd coverage --help`（或 `-h`）会打印 `yerd` 自己关于该命令的帮助，因为 `--help` 是 `yerd` 的内置选项。要把 `--help` 转发给你的脚本，请把它放在脚本名之后：`yerd coverage artisan --help`。
- 其他所有选项（包括 `--version` 和全局的 `--json`）都会透传给 PHP。因此 `yerd coverage` 输出的是 PHP 的输出，绝不会是守护进程的 JSON 响应，`--json` 也不起作用。[概览](./)中“每个命令都支持 `--json`”的说明唯独不适用于这个命令。

## 环境变量 {#environment}

三个覆盖率入口（`yerd coverage`、`phpcover` 和 `php<version>cover`）会在它们 `exec` 的 PHP 进程的环境中设置 `YERD_COVER=1`，该进程派生的所有进程都会继承它。

| 变量 | 值 | 效果 |
| --- | --- | --- |
| `YERD_COVER` | `1` | 普通的 `php` / `php<version>` 命令转发程序会为**它们自己**解析出的版本加载 pcov，而不是使用干净的按版本 ini。 |
| `YERD_COVER` | 未设置、空、`0` 或其他任何值 | 不起作用：普通命令转发程序照常工作。 |

只有字面值 `1` 会启用覆盖率；判断特意收得很窄，以免一个误设的值悄悄地给每次 PHP 运行加上插桩。对于自行派生 PHP 进程、而不在覆盖率命令转发程序下运行的测试运行器，请自己设置它：

```sh
YERD_COVER=1 vendor/bin/phpunit-watcher watch
```

如果普通命令转发程序解析出的版本没有可用的 pcov（旧版本，或尚未获取的构建），命令转发程序会在 stderr 上打印一行提示，并**照常运行命令，不收集覆盖率**。它不会失败。只有 `php` / `php<version>` 命令转发程序会读取这个变量：`wp`、`composer` 和 `laravel` 命令转发程序以及 `yerd exec` 无论如何都会设置自己的 `PHPRC`。参见[代码覆盖率 · 使用 `YERD_COVER` 启用覆盖率](../../guide/code-coverage#enabling-coverage-with-yerd-cover)。

## 失败情形 {#failure-modes}

以下情形适用于覆盖率入口（`yerd coverage` 以及 `phpcover` / `php<version>cover` 命令转发程序），它们会直接失败，而不是在没有覆盖率的情况下运行。它们**不**描述上文的 `YERD_COVER` 路径，在那条路径上，普通命令转发程序会回退为正常运行。

- 如果解析出的默认版本还没有适用于你的操作系统和架构的已发布 pcov 构建，`yerd coverage` 会报告该版本未安装 pcov，而不是在没有覆盖率的情况下运行。后台获取尽力而为，绝不会阻塞 PHP 安装。
- **不支持旧版本**。pcov 不为[旧版 PHP](../../guide/php-versions#legacy-php-versions)（7.4 / 8.0 / 8.1，即 PHP < 8.2）构建。`yerd coverage`、`phpcover` 以及带版本号的 `php7.4cover` / `php8.0cover` / `php8.1cover` 命令转发程序遇到旧版本时都会报错，而不会运行。
- **仅限 Unix**。覆盖率在 macOS 和 Linux 上可用；其他平台不会生成覆盖率。

## 另请参阅 {#see-also}

- [代码覆盖率指南](../../guide/code-coverage)：pcov 如何捆绑，以及覆盖率命令转发程序如何工作。
- [PHP](./php)：安装版本，以及设置 `yerd coverage` 所跟随的全局默认版本。
- [Xdebug](./xdebug)：用于基于 Xdebug 的覆盖率的 `phpdebug` 命令转发程序。
