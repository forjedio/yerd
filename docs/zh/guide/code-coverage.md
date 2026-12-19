# 代码覆盖率 {#code-coverage}

Yerd 为它安装的每个 PHP 版本都内置了 [**pcov**](https://github.com/krakjoe/pcov)，一个快速的行覆盖率驱动，因此你无需自行安装或配置扩展，就能带覆盖率运行测试套件（PHPUnit、Pest、`artisan test --coverage`）。

最方便的入口是 **`yerd coverage`** 子命令：它在启用 pcov 的情况下运行你的**默认** PHP 版本，并把 `coverage` 子命令之后的所有内容直接转发给 PHP。它与 `phpcover` 命令转发程序使用相同的覆盖率机制，但可以通过 `yerd --help` 发现，并且不需要把命令转发程序目录加入 `PATH`。

在底层，覆盖率通过专用的**覆盖率命令转发程序**（cover shim）提供：`phpcover` 对应你的默认 PHP 版本，`php<version>cover`（例如 `php8.4cover`）对应特定版本。它们与普通的 `php` 命令转发程序位于同一个 `{data}/bin` 目录中。`yerd coverage` 与 `phpcover` 使用相同的覆盖率机制（默认 PHP + pcov）；需要把覆盖率固定到特定版本时，请使用 `php<version>cover` 命令转发程序。

::: info 不主动使用就没有任何开销
普通的 `php` 和 `php<version>` 命令转发程序本身不会加载 pcov，因此普通的 CLI 脚本和你的 `.test` 站点运行时没有任何覆盖率插桩。只有在你调用 `…cover` 命令转发程序时，或者环境中带有 [`YERD_COVER=1`](#enabling-coverage-with-yerd-cover) 时，才会加载 pcov。这些命令转发程序会导出该变量，让嵌套的 PHP 运行保留覆盖率，你也可以自己设置它。无论哪种方式，覆盖率都需要选择启用：除非有东西请求，否则不会加载 pcov。
:::

## 带覆盖率运行测试 {#running-tests-with-coverage}

在平时使用 `php` 的任何地方，都可以改用 `yerd coverage`（或覆盖率命令转发程序）：

```sh
# Default PHP version, via the subcommand - args pass straight through to PHP
yerd coverage artisan test --coverage
yerd coverage vendor/bin/phpunit --coverage-text

# The same coverage mechanism, via the shim
phpcover artisan test --coverage

# Pin coverage to a specific PHP version with a versioned shim
php8.4cover vendor/bin/pest --coverage
```

::: tip `yerd coverage` 只做原样转发
`coverage` 子命令之后的所有内容都会原样交给 PHP，因此 `--coverage` 这样的参数属于你的测试运行器，而不属于 `yerd`。有两个小的边界情况：开头的 `yerd coverage --help` 会打印 `yerd` 自己关于该命令的帮助（要转发它，请把 `--help` 放在脚本之后，例如 `yerd coverage artisan --help`）；全局的 `--json` 参数在这里不起作用，它和其他所有参数一样会被传给 PHP，而不会产生 JSON 响应。
:::

每个覆盖率命令转发程序都会把 `PHPRC` 指向 Yerd CLI ini 的一个启用了 pcov 的副本，然后把控制权交给你的脚本。由于 `PHPRC` 是环境变量而不是 CLI 参数，你的脚本**通过解释器绝对路径**启动的任何 PHP 进程都会继承它。这就是 Symfony 的 `Process`、paratest 以及 `artisan test` 的子 PHPUnit/Pest 运行所使用的 `PHP_BINARY` 方式，因此这些进程也能看到覆盖率驱动，而不仅仅是顶层的 `artisan` 进程。

而通过 `PATH` 解析 `php` 的子进程，例如 `#!/usr/bin/env php` shebang、phpunit-watcher、或者交给 `Process` 的裸 `php`，会重新进入 Yerd 自己的 `php` 命令转发程序。它会设置自己的 `PHPRC`，否则会在途中丢掉覆盖率驱动。针对这些情况，覆盖率命令转发程序还会导出 `YERD_COVER=1`，下文会介绍。

::: tip 把命令转发程序目录加入 PATH
覆盖率命令转发程序与 `php` 位于同一个 `{data}/bin` 目录中（Yerd 会打印确切路径）。把它加入 `PATH` 后，`phpcover` 和 `php<version>cover` 就能在任何地方使用，它们就在 [PHP 版本](./php-versions)中介绍的版本命令转发程序旁边。
:::

## 使用 `YERD_COVER` 启用覆盖率 {#enabling-coverage-with-yerd-cover}

`yerd coverage` 以及 `phpcover` / `php<version>cover` 命令转发程序会在它们 exec 的 PHP 进程的环境中设置 `YERD_COVER=1`，该进程启动的每个进程都会继承它。普通的 `php` 和 `php<version>` 命令转发程序会读取它：当环境中的值恰好是 `1` 时，命令转发程序会为**它自己**解析出的 PHP 版本加载 pcov，而不是使用通常那份干净的按版本 ini。因此覆盖率在经过 `PATH` 跳转后依然保留，运行在不同 PHP 版本上的子进程也会使用该版本自己的 pcov 构建。

你也可以自己设置它，对于自行启动 PHP 进程、而不是在覆盖率命令转发程序下启动的测试运行器，这正是解决办法：

```sh
# Pest / PHPUnit watch mode - the watcher spawns the php runs itself
YERD_COVER=1 vendor/bin/phpunit-watcher watch

# Or turn it on for a whole shell session
export YERD_COVER=1
```

::: warning 只能是 `1`
只有字面值 `1` 会启用覆盖率。未设置、空值、`0`、`true` 或其他任何值都表示关闭，因此一个误设的 `YERD_COVER` 不会悄悄给你运行的所有东西加上插桩。
:::

有两点限制值得了解：

- **它只适用于 `php` 和 `php<version>` 命令转发程序。** `wp`、`composer` 和 `laravel` 命令转发程序以及 `yerd exec` 无论如何都会把 `PHPRC` 指向干净的按版本 ini，因此它们不会读取 `YERD_COVER`。所以嵌套在覆盖率命令转发程序中的 `composer` 运行不带覆盖率，不过它从 `PATH` 启动的任何 `php` 仍会遵循继承来的 `YERD_COVER`。
- **它从不让你的命令失败。** 如果命令转发程序解析出的版本没有可用的 pcov，例如[旧版 PHP](./php-versions#legacy-php-versions)，或者尚未获取的构建，命令转发程序会在 stderr 上打印一行提示，然后照常运行你的命令，只是不带覆盖率。

## 自动按版本提供 {#automatic-per-version}

你无需安装或启用任何东西。每当你安装一个 PHP 版本时，Yerd 都会在后台获取与之匹配的 pcov 构建，并（重新）创建它的覆盖率命令转发程序。该扩展从 [`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext) 的发布中下载，经过 SHA-256 校验，并与你的 PHP 安装一起存放在 `{data}/php-ext/php-<version>/pcov.so`。它位于安装目录之外，因此 PHP **补丁版本**更新不会删除它。

- **`phpcover`** 始终跟随你的[全局默认](./php-versions#the-global-default)版本，在运行时解析：用 `yerd use` 更改默认版本后，`phpcover` 也会随之改变。
- **`php<version>cover`** 会为每个已安装的版本创建，并在卸载该版本时删除。

::: info 需要匹配的已发布构建
与 [`yerd-dump` 扩展](./laravel-dumps#the-php-extension)一样，pcov 与 ABI 相关：每个 PHP 次版本、每个操作系统、每种架构各有一个构建。如果你的确切 PHP 版本和平台的构建尚未发布，覆盖率命令转发程序会报告该版本没有安装 pcov，而不是在没有覆盖率的情况下运行。获取过程尽力而为，从不阻塞 PHP 的安装。
:::

::: warning 旧版 PHP 不支持覆盖率
pcov 不会为[旧版 PHP](./php-versions#legacy-php-versions)（7.4 / 8.0 / 8.1，即 PHP < 8.2）构建。在旧版 PHP 上，`phpcover`、`php7.4cover` / `php8.0cover` / `php8.1cover` 和 `yerd coverage` 都会**报错**而不是运行。
:::

::: warning 仅限 Unix
覆盖率命令转发程序只在 macOS 和 Linux 上创建。其他平台上不会生成。
:::

## 工作原理 {#how-it-works}

`yerd` 可执行文件是一个**多调用**（multi-call）程序：在解析任何 CLI 参数之前，它会检查自己被调用时的名称。`{data}/bin` 中的 `phpcover` 和 `php<version>cover` 条目是指回 `yerd` 本身的符号链接；当 `yerd` 看到这些名称之一时，它会解析出正确的 PHP CLI 可执行文件以及该版本的 `pcov.so`，写入一份追加了 pcov 的 `extension`/`pcov.enabled` 指令的 Yerd CLI ini 副本，然后以指向该副本的 `PHPRC` 来 `exec` PHP。以其他任何名称调用时，它会回落到普通的 CLI，因此干净的 `php`/`php<version>` 命令转发程序不受影响。

`yerd coverage` 从另一个方向到达**同一条**代码路径：该子命令不是根据调用名称来区分，而是把它转发的参数交给针对默认版本的同一套覆盖率命令转发程序逻辑。因此子命令和命令转发程序这两个入口共享同一个实现。

## 另请参阅 {#see-also}

- [PHP 版本](./php-versions)：安装版本，以及 `php`/`php<version>` 命令转发程序。
- [Insights](./laravel-dumps)：使用 `yerd-php-ext` 提供的另一个扩展。
- [使用 Xdebug 调试](./xdebug#code-coverage-with-xdebug)：通过 `XDEBUG_MODE=coverage phpdebug` 获取分支和路径覆盖率。
