# Exec 与 Which {#exec-and-which}

`yerd exec` 在**站点**所用的 PHP 版本下运行 PHP 工具，而不是在[全局默认](../../guide/php-versions#the-global-default)版本下运行；它还会在项目所选的 Node 版本下运行 Node 工具（`node`、`npm`、`npx`）（参见 [Node 解析](#node-resolution)）。`yerd which` 报告将会使用哪个二进制文件，而不运行任何东西。

站点的版本决定了它如何被**提供服务**，但裸的 `php` 和 `composer` 命令转发程序（shim）始终解析为全局默认版本。因此，当你的默认版本是 8.5 时，在使用 8.3 的站点内运行的 `php artisan` 和 `composer install` 所用的 PHP，与站点自身的 Web 请求不同。这两个命令弥补了这一差距；命令转发程序本身保持不变。

与 `coverage`、`path` 和 `elevate` 一样，这两个命令都不对应 IPC 请求：`exec` 直接用 PHP 替换自身（继承你的 stdin/stdout/stderr、参数和退出码），`which` 只打印一个路径。（尝试通过 IPC 路由任一命令都会被视为明确的用法错误。）唯一一次与守护进程的往返，是在幕后查找站点。

```sh
yerd exec [--site <NAME>] <php|composer|node|npm|npx> [ARGS...]
yerd which [--json] [--site <NAME>] <php|node|npm|npx>
```

| 命令 | 说明 |
| --- | --- |
| `yerd exec php [ARGS...]` | 运行站点的 PHP CLI，并把 `ARGS` 传给 PHP。 |
| `yerd exec composer [ARGS...]` | 在站点的 PHP 下运行捆绑的 Composer phar。 |
| `yerd exec --site <NAME> …` | 使用指定站点的版本，而不是当前目录的版本。 |
| `yerd which php` | 打印 `yerd exec` 将会使用的 PHP 二进制文件的绝对路径。 |
| `yerd which --json php` | 打印该二进制文件的 `{path, version, site, source}`。 |

| 选项 | 说明 |
| --- | --- |
| `--site <NAME>` | 根据该站点而不是当前目录进行解析。绝不回退：未知名称会报错。 |
| `--json` | 仅限 `which`。以 JSON 输出解析出的路径及其版本和来源。 |

```sh
cd ~/Sites/my-app                # served on 8.3
yerd exec php -v                 # PHP 8.3.x
yerd exec php artisan migrate
yerd exec composer install       # the bundled phar, under 8.3
yerd exec --site blog php -v     # blog's version, from anywhere

yerd which php                   # /…/php/php-8.3/bin/php
yerd --json which php            # {"path":"…","version":"8.3","site":"my-app","source":"site"}
```

`which` 与 `exec` 的解析路径完全相同，因此它绝不会打印一个 `exec` 实际上不会运行的路径。

## 解析 {#resolution}

| 运行位置 | 使用哪个 PHP |
| --- | --- |
| 在已注册的站点内 | 该站点存储的版本 |
| 在所有站点之外 | 全局默认版本 |
| 使用 `--site <NAME>` | 该站点存储的版本，可在任何位置运行 |

嵌套站点解析为**最具体**的匹配，并且匹配依据是站点的项目根目录，而不是其提供服务的根目录。因此，从 `public/` 提供服务的 Laravel 站点仍然从项目根目录（`artisan` 和 `composer.json` 所在之处）解析。

每个已注册的站点都会解析为一个具体版本，因此即使是从未固定版本的站点，`source` 也是 `site`：未固定版本的站点（无论关联还是托管）解析为当前的全局默认版本，并在你更改默认版本时随之变化。用 `yerd use <site> <version>` 固定版本的站点会保持该版本，直到你用 `yerd use <site> --default` 清除固定。原因以及如何有意地更改站点版本，参见[站点感知的 CLI](../../guide/php-versions#site-aware-cli-yerd-exec-and-yerd-which)。

在 `--json` 模式下，版本来自站点时 `source` 为 `site`，否则为 `default`，此时 `site` 为 `null`。

## Node 解析 {#node-resolution}

对于 `node`、`npm` 和 `npx`，两个命令都遵循以下优先级：

1. 当前目录或其上级目录中最近的 `.nvmrc` 或 `.node-version`，搜索到已注册项目的根目录为止。在同一目录中 `.nvmrc` 优先；否则最近的目录优先。
2. 通过 `yerd node use <version> --site <name>` 保存的偏好。
3. 通过 `yerd node use <version>` 设置的全局默认版本。

在已注册的站点之外，任何上级目录中最近的项目文件都会生效。使用 `--site` 时，搜索从该站点的项目根目录开始，因此无论从哪个目录调用，都会使用其根目录的项目文件。嵌套的已注册站点使用最具体的根目录。在同一项目内，子目录中的项目文件会覆盖根目录中的文件，因此更近的 `.node-version` 优先于更远的 `.nvmrc`。

`.nvmrc` 和 `.node-version` 接受单个数字形式的主版本、次版本或精确版本（可带 `v` 前缀），以及 `node`（已安装的最新版本）、`lts/*`（已安装的、记录为 LTS 的最新版本）和 `lts/<codename>`，例如 `lts/iron`（该 LTS 系列中已安装的最新版本，代号不区分大小写）。开头和结尾的空白字符会被忽略。`default`、注释和其他 nvm 语法不受支持，并会明确报错。旧式的单版本安装（`{data}/tools/node`）算作 LTS，因为该安装程序只会获取最新的 LTS，所以 `lts/*` 也能选中它；它没有记录代号，所以 `lts/<codename>` 无法选中它。这些别名也可用于 `yerd install tool node <alias>` 和 `yerd node use <alias>`。

空的、无法读取的、不受支持的或没有匹配项的项目文件会报错（退出码 `2`）；它绝不会回退到站点偏好或默认版本。未安装的版本也会失败，并给出安装提示。缺少 `yerd.toml` 视为空配置；其他配置 I/O 失败以 `74` 退出。Node 项目解析需要守护进程的实时站点列表：无法连接守护进程时以 `69` 退出，在站点之外也是如此。PHP 现有的警告和默认回退行为保持不变。

npm 和 npx 通过所选的 Node 解释器运行它们捆绑的入口点。所选版本的 bin 目录会被添加到 `PATH` 的开头，因此派生的 `node`、`npm` 和 `npx` 进程使用同一个版本。`which` 报告 node 二进制文件或 npm/npx 入口点；使用 `--json` 时，还会报告精确版本以及取值为 `nvmrc`、`node-version`、`site` 或 `default` 的 `source`。

桌面应用的站点详情面板会设置同一个保存的偏好，并在项目文件覆盖它时发出警告。

## 透传行为 {#passthrough-behaviour}

工具之后的所有内容都直接交给该工具，因此不需要 `--` 分隔符，而 yerd 自己的选项必须放在工具**之前**：

```sh
yerd exec --site blog php -v     # --site is yerd's
yerd exec composer show --json   # --json is Composer's
yerd exec php -r 'echo PHP_VERSION;'
```

- **`-h` / `--help` 会交给工具**，因此 `yerd exec composer --help` 打印的是 Composer 的帮助，而不是 yerd 的帮助。使用 `yerd help exec` 查看此命令自身的帮助。这与 [`coverage`](./coverage) 不同，在那里，位于开头的 `--help` 属于 yerd。
- 全局的 `--json` **不会**被 `yerd exec` 解释，而是交给工具，因为 `yerd exec composer show --json` 必须输出 Composer 的 JSON。与 `coverage` 一样，这是[概览](./)中“每个命令都支持 `--json`”这一说明的例外。`yerd which --json` 不受影响：`which` 不运行任何东西，所以那里的 `--json` 属于 yerd。
- `yerd exec` 以工具自己的退出码退出，因此它在 CI 中的组合方式与它所包装的解释器完全相同。

`yerd exec composer` 运行的是与 `composer` 命令转发程序相同的捆绑 phar，只是在站点的 PHP 下运行，并且还会把 `PHPRC` 指向该版本生成的 CLI ini。

## 失败情形 {#failure-modes}

两个命令都会直接失败，而不是悄悄运行错误的 PHP：

- **已存储但未安装的版本会报错**（退出码 `2`），而不是悄悄回退到默认版本：这些命令存在的意义正是防止这种无声的不匹配。安装该版本（`yerd install php 8.3`）后重试。
- **`--site` 绝不回退**。未知名称是用法错误（退出码 `2`）；如果守护进程未运行、无法解析该名称，则以 `69` 退出。指定站点是一条指令，而不是一个提示。
- **不使用 `--site` 时，无法连接守护进程对 PHP（`php`、`composer`）而言只意味着不在站点内**：会使用全局默认版本，并在 stderr 上发出警告，因为在站点内这原本会悄悄解析为错误的版本。Node 命令（`yerd exec node|npm|npx`、`yerd which node|npm|npx`）需要守护进程的站点列表，因此会以 `69` 退出，即使在站点之外也是如此。
- **仅限 Unix**。两个命令都可在 macOS 和 Linux 上使用。

完整的表格参见[退出码](./#exit-codes)。

## 另请参阅 {#see-also}

- [PHP 版本指南](../../guide/php-versions#site-aware-cli-yerd-exec-and-yerd-which)：本页内容的叙述版本。
- [PHP](./php)：安装版本、全局默认版本，以及为站点固定版本。
- [开发工具](./tooling)：`composer` 命令转发程序以及命令转发程序目录中的其他内容。
- [代码覆盖率](./coverage)：另一个透传命令。
