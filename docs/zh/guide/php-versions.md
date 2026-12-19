# PHP 版本 {#php-versions}

Yerd 可以**同时运行任意数量的 PHP 版本**，并让你为每个站点选择使用哪一个。PHP 不随安装包附带，因此安装体积很小。首次请求某个版本时，Yerd 会下载由 Yerd 自行发布的预编译、静态链接的 PHP 构建（经过签名和校验和验证），并在[反向代理](./sites)之后为每个版本管理一个 PHP-FPM 进程池。

## 在桌面应用中 {#in-the-desktop-app}

管理 PHP 最快的方式是[桌面应用](./desktop-app#php)中的 **PHP** 页面。它实时显示每个已安装的版本，并提供修改它们的控件，无需记忆任何命令。

<ThemedImage light="/images/php-light.webp" dark="/images/php-dark.webp" alt="PHP 页面：列表中有共享默认设置以及 PHP 8.4、8.3 和 7.4，8.3 的更新横幅，以及 PHP 8.4 的详情面板，包含设置网格、额外扩展、ini 指令和 Xdebug 开关" />

- 列表的第一行是**共享默认设置**，之后是已安装的版本，最新的在前。每个版本显示**默认**或**旧版**标签、补丁版本号、FPM 进程池的实时状态（运行中、空闲或失败）、进程池加载 [Xdebug](./xdebug) 时显示的**已启用 Xdebug**，以及更新标签（例如 `↑ 8.4.15`）或该版本有自己的配置时显示的浅色**已自定义**标记。列表末尾是**安装其他版本**。窗口较窄时，列表会变成表格（包含补丁版本、FPM、内存（RSS）、Xdebug 和更新列），点击某一行会在抽屉中打开其详情。

  <ThemedImage light="/images/php-compact-light.webp" dark="/images/php-compact-dark.webp" alt="窗口较窄时的 PHP 页面：一个表格，每个版本都有补丁版本、FPM、内存、Xdebug 和更新列" />

- **检查更新**会重新检查补丁更新。有待安装的更新时，列表下方的横幅会提供**更新**（单个版本）或**全部更新**，[更新只做通知](#updates-are-notify-only)。
- **安装 PHP** 会打开一个可安装版本的列表：先是受支持的版本，然后是[旧版次版本](#legacy-php-versions)（7.4 / 8.0 / 8.1），已安装的版本会被标出。选择旧版 PHP 会显示已停止支持的警告，以及一个**我已了解，继续安装**复选框，勾选后**安装**才会启用。进度对话框会显示下载情况；关闭它后，Yerd 会在后台继续安装（侧边栏会显示安装进度，完成时会弹出通知）。

  <ThemedImage light="/images/php-install-light.webp" dark="/images/php-install-dark.webp" alt="安装 PHP 对话框：受支持的版本 8.5 到 8.2 位于旧版 8.1、8.0 和 7.4 之上，已选择旧版 8.1，并显示其停止支持警告和确认复选框" />

- 选择一个版本会显示其详情面板：状态、**重启进程池**（进程池运行中或失败时显示），以及一个 `···` 菜单，其中包含**设为默认**（对默认版本和旧版 PHP 禁用）、**更新至 …**（有更新时）和**卸载 PHP …**。
- 详情面板中的**设置**网格会为该版本覆盖[共享默认设置](#tuning-php-settings)（留空的字段继承共享值；参见[按版本配置](#per-version-configuration)）。修改过的行会带一个蓝点，**恢复共享设置**会清空所有修改。网格中还有 **FPM 工作进程数**（该版本最多可同时运行多少个 PHP 工作进程），以及构建包含 FFI 时的 **Web 请求中的 FFI**。固定在详情面板底部栏中的**保存更改**会应用你修改的字段（期间通过 CLI 设置的内容会保留），并且只重启该版本的进程池。

  <ThemedImage light="/images/php-version-settings-light.webp" dark="/images/php-version-settings-dark.webp" alt="PHP 8.3 的详情面板，有两处未保存的更改：内存上限 1G 和 FPM 工作进程数 24 带有蓝点标记，其他字段显示继承的共享值，底部是固定的保存更改栏" />

- 网格下方，**额外扩展**用于注册[自定义扩展](#custom-extensions)，**其他 ini 指令**用于编辑自由格式的指令（例如 `apc.shm_size = 128M`）；两者在添加、编辑或删除时立即生效。**Xdebug** 区域包含[内置 Xdebug](./xdebug) 的开关、模式和启动触发方式。
- **共享默认设置**面板用于编辑应用到每个版本的[全局 ini 默认值](#tuning-php-settings)，以及 FFI 开关和**重启所有进程池**。字段留空则使用 PHP 的内置默认值；固定在底部的**保存更改**只应用你修改的字段，并重启所有运行中的进程池。

  <ThemedImage light="/images/php-shared-defaults-light.webp" dark="/images/php-shared-defaults-dark.webp" alt="共享默认设置面板：应用到每个版本的内存、上传、执行和错误设置，Web 请求中的 FFI 开关，以及重启所有进程池" />

- 未保存的修改会在列表中标出，并在切换版本时保留；有未保存的修改时关闭抽屉会先询问。

## 通过命令行 {#from-the-command-line}

### 安装版本 {#installing-a-version}

```sh
yerd install php 8.5
```

Yerd 会检测你的平台（`linux`/`macos`、`x86_64`/`aarch64`），获取 Yerd 签名的 `php.json` 清单，解析出适用于你的平台和次版本的唯一已发布构建，下载 CLI 和 FPM 压缩包，逐一对照已发布的 SHA-256 进行校验，然后以原子方式替换到位。清单是可安装内容的唯一依据，因此 Yerd 的构建流水线一发布新的 PHP 补丁版本，就可以安装。

安装是**幂等的**：再次运行会用当前构建的全新下载替换该目录。如果该版本没有为你的平台发布，安装会干净地失败，不写入任何内容。运行中的守护进程会自动识别新版本，无需重启。

::: info 版本始终是 major.minor
“PHP 版本”指的是 `8.5` 这样的 `major.minor` 组合，而不是 `8.3.12` 这样的完整补丁版本。Yerd 会安装并跟踪你所请求的次版本的最新补丁版本，更新会把你移到同一次版本的更新补丁版本。输入为 `8.5`（或 `php8.5`）；主版本号必须在 `5..=9` 之间，次版本号在 `0..=99` 之间。
:::

::: info 下载经过签名和哈希校验
`php.json` 清单使用专用的 minisign 密钥签名，其公钥内置在 Yerd 中；守护进程在信任清单之前会验证该签名，然后对照清单列出的 SHA-256 校验每个下载的压缩包。由于 PHP 以你的身份运行，这项校验位于安装的关键路径上，而不仅仅用于更新。
:::

### 旧版 PHP 版本 {#legacy-php-versions}

Yerd 还提供三个**已停止支持**的次版本，即 **7.4**、**8.0** 和 **8.1**，它们来自一个单独、独立签名的 `php-legacy.json` 清单。它使用与 `php.json` 相同的 minisign 密钥和相同的逐个压缩包 SHA-256 校验，只是列表不同。

这些版本已超过上游的生命周期终点，可能包含**未修补的安全漏洞**，因此安装时需要明确选择启用：

```sh
yerd install php 7.4 --legacy
```

不带 `--legacy` 运行 `yerd install php 7.4` 会拒绝安装，并打印已停止支持的警告。在桌面应用中，**安装 PHP** 对话框会把旧版次版本列在单独的**旧版**标题下；选择其中一个会显示已停止支持的警告和一个必选的确认复选框（“我已了解，继续安装”），勾选后“安装”按钮才会启用。

旧版 PHP 安装后有严格的限制：

- **不能作为全局默认版本。** `yerd use 7.4` 会被拒绝；桌面应用会对旧版 PHP 禁用**设为默认**。
- **没有代码覆盖率。** `phpcover`、`php7.4cover` / `php8.0cover` / `php8.1cover` 和 `yerd coverage` 都会报错而不是运行，参见[代码覆盖率](./code-coverage)。
- **Insights 只记录耗时。** 请求仍会计时，但没有查询、调试输出或冷启动数据；Insights 设置会把旧版行标为**版本过旧，仅记录耗时**，参见 [Insights](./laravel-dumps)。
- **没有 `pcov` 或 `yerd-dump` 的 `.so` 构建。** 这两个扩展都不会为已停止支持的 PHP 构建，因此覆盖率和 Insights 的扩展数据在旧版 PHP 上无法使用。

旧版 PHP**仍然可以**分配给单个站点（`yerd use my-app 7.4`），只是不能作为全局默认版本。参见[按站点设置版本](#per-site-versions)。

### 内置扩展 {#bundled-extensions}

Yerd 的构建附带 **bulk** 扩展集，因此一个真实的 Laravel 应用开箱即可获得所需的一切，重点包括 **`intl`**（ICU，Laravel 的 `Number` 辅助函数需要它）、**`sodium`**、**`mysqli`**、**`gd`**、**`imagick`**、**`redis`**、**`opcache`** 和 **`swoole`**。数据库访问由 **`pdo_mysql`**、**`pdo_pgsql`** 和 **`pdo_sqlite`** 这些 PDO 驱动（因此 `PDO::getAvailableDrivers()` 会返回全部三个）以及原生的 `mysqli`、`pgsql` 和 `sqlite3` 扩展提供。覆盖率由 `pcov` 单独提供，参见[代码覆盖率](./code-coverage)。

任何一次安装的权威列表都是 `php -m`（通过 [`php` 命令转发程序 ](#the-global-default)）；当前构建的完整扩展集如下。补丁更新之间它很少变化。

<details>
<summary><b>完整的内置扩展列表</b>（PHP 8.5；8.4 与之相同，但没有 <code>lexbor</code> 和 <code>uri</code>）</summary>

标记为 *(core)* 的条目是每个标准 PHP 构建都包含的部分；其余是 Yerd 的 “bulk” 构建额外添加的。有两个扩展是 **PHP 8.5 新增的**，8.4 上没有，已在表中注明。

| 扩展 | 作用 |
| --- | --- |
| `apcu` | 进程内共享内存缓存（APCu），用于在进程池的多个请求之间保存用户数据。 |
| `bcmath` | 任意精度的十进制运算，适用于金额等需要精确计算的场景。 |
| `bz2` | bzip2 流压缩和解压缩。 |
| `calendar` | 不同历法之间的转换（儒略日数、格里高利历、犹太历、法国共和历）。 |
| `Core` | *(core)* PHP 引擎本身：语言结构和内置函数。 |
| `ctype` | *(core)* 快速的字符类检查，例如 `ctype_digit()` 和 `ctype_alpha()`。 |
| `curl` | 通过 libcurl 进行网络传输（HTTP/S、FTP 等）；Guzzle 的默认后端。 |
| `date` | *(core)* 日期和时间处理，包括 `DateTime` 和时区数据。 |
| `dba` | 基于 dbm 类引擎（GDBM 等）的键值数据库抽象层。 |
| `dom` | *(core)* 基于树的 DOM API，用于读取和操作 XML 和 HTML 文档。 |
| `event` | libevent 绑定，用于事件驱动的非阻塞 I/O 循环。 |
| `exif` | 读取图像文件中嵌入的 EXIF 元数据（相机、方向、GPS）。 |
| `ffi` | 外部函数接口：从 PHP 调用原生 C 库，php-vips 就是这样调用 libvips 的。参见 [FFI 与 php-vips](#ffi-and-php-vips)。 |
| `fileinfo` | *(core)* 根据文件内容而不是文件名检测 MIME 类型。 |
| `filter` | *(core)* 使用 `filter_var()` 验证和清理数据（邮箱、URL、整数等）。 |
| `ftp` | 客户端 FTP 协议支持。 |
| `gd` | 图像创建和处理：缩放、裁剪、绘制，以及常见格式之间的转换。 |
| `gmp` | 通过 GNU MP 进行任意精度的整数运算，处理大整数时比 `bcmath` 更快。 |
| `hash` | *(core)* 通用哈希框架（`hash()`、HMAC），支持多种算法。 |
| `iconv` | *(core)* 不同文本编码之间的字符集转换。 |
| `imagick` | ImageMagick 绑定，用于高级图像处理，支持多种格式。 |
| `imap` | 访问 IMAP、POP3 和 NNTP 邮箱。 |
| `intl` | Unicode/ICU 国际化：数字和日期格式化、排序规则、音译，Laravel 的 `Number` 辅助函数需要它。 |
| `json` | *(core)* JSON 编码和解码。 |
| `ldap` | LDAP 目录客户端（OpenLDAP），包括用于 Active Directory 及类似服务器的分页结果控制。 |
| `lexbor` | **PHP 8.5 新增。** Lexbor HTML5 引擎，为新的 `\Dom\HTMLDocument` 解析器提供支持。 |
| `libxml` | *(core)* 其他 XML 扩展所依赖的共享 libxml2 基础库。 |
| `mbstring` | 支持多字节的字符串函数，适用于 UTF-8 和其他编码。 |
| `mysqli` | 改进且功能完整的 MySQL/MariaDB 驱动。 |
| `mysqlnd` | `mysqli` 和 PDO 的 MySQL 驱动所基于的原生驱动后端。 |
| `openssl` | TLS、对称/非对称加密、签名和 X.509 证书处理。 |
| `opentelemetry` | 引擎钩子，让 OpenTelemetry 自动插桩代码以收集追踪和指标。 |
| `pcntl` | Unix 进程控制（fork、信号、`waitpid`），用于 CLI 工作进程。 |
| `pcre` | *(core)* Perl 兼容正则表达式，即 `preg_*` 函数。 |
| `PDO` | *(core)* 数据库访问抽象层；内置驱动覆盖 MySQL、PostgreSQL 和 SQLite。 |
| `pdo_mysql` | 适用于 MySQL/MariaDB 的 PDO 驱动。 |
| `pdo_pgsql` | 适用于 PostgreSQL 的 PDO 驱动。 |
| `pdo_sqlite` | 适用于 SQLite 的 PDO 驱动。 |
| `pgsql` | 原生 PostgreSQL 客户端库（基于 libpq 的 `pg_*` 函数）。 |
| `Phar` | *(core)* PHP 归档支持：把整个应用打包成一个可分发的文件。 |
| `posix` | Unix 上的 POSIX 系统调用绑定（用户、组、进程信息）。 |
| `protobuf` | Google Protocol Buffers 运行时，用于紧凑、快速的二进制序列化和反序列化。 |
| `random` | *(core)* 现代随机数 API（`Randomizer` 引擎、`random_int()`）。 |
| `readline` | 为 CLI 和 REPL 程序提供交互式行编辑和历史记录。 |
| `redis` | Redis / Valkey 内存数据存储的客户端（phpredis）。 |
| `Reflection` | *(core)* 在运行时检查类、函数和属性。 |
| `session` | *(core)* 服务器端会话状态管理。 |
| `shmop` | 直接读写共享内存段。 |
| `SimpleXML` | *(core)* 以简单的面向对象方式访问 XML 文档。 |
| `soap` | 用于 XML Web 服务的 SOAP 客户端和服务器。 |
| `sockets` | 底层 BSD 套接字 API，用于构建自定义网络协议。 |
| `sodium` | *(core)* 现代 libsodium 密码学：认证加密、签名和哈希。 |
| `SPL` | *(core)* 标准 PHP 库：数据结构类、迭代器和接口。 |
| `sqlite3` | 自包含的嵌入式 SQLite 数据库引擎。 |
| `standard` | *(core)* PHP 的标准函数库（字符串、数组、数学、文件、URL 等）。 |
| `swoole` | 基于协程的异步运行时和高性能服务器框架。 |
| `sysvmsg` | System V 消息队列进程间通信。 |
| `sysvsem` | 用于协调进程的 System V 信号量。 |
| `sysvshm` | System V 共享内存进程间通信。 |
| `tokenizer` | *(core)* 对 PHP 源代码进行词法分析；被代码检查器和静态分析工具使用。 |
| `uri` | **PHP 8.5 新增。** 内置的、符合规范的 URI 解析器（RFC 3986 和 WHATWG）。 |
| `xml` | *(core)* 基于事件（SAX/Expat）的 XML 解析。 |
| `xmlreader` | *(core)* 基于拉取的流式读取器，适用于大型 XML 文档。 |
| `xmlwriter` | *(core)* 用于生成 XML 的流式写入器。 |
| `xsl` | 基于 DOM 的 XSLT 1.0 样式表转换。 |
| `Zend OPcache` | 把编译后的 PHP 字节码缓存在共享内存中，避免每次请求都重新解析脚本（一个 Zend 扩展）。JIT 可与 `swoole` 同时使用。 |
| `zip` | 读写 ZIP 归档。 |
| `zlib` | gzip / deflate 流压缩。 |

</details>

需要这个集合中没有的扩展？可以通过 [`yerd php ext`](#custom-extensions) 注册你自己的扩展。

[旧版 PHP](#legacy-php-versions)（7.4 / 8.0 / 8.1）附带一个更小、统一的扩展集，为这三个已停止支持的次版本统一构建一次，去掉了 `ffi` 以及几个需要 PHP 8.0+ 或比 7.4 能运行的版本更新的 `swoole` 的扩展。

<details>
<summary><b>旧版构建的扩展列表</b>（7.4 / 8.0 / 8.1，三者完全相同）</summary>

| 扩展 | 作用 |
| --- | --- |
| `apcu` | 进程内共享内存缓存（APCu），用于在进程池的多个请求之间保存用户数据。 |
| `bcmath` | 任意精度的十进制运算，适用于金额等需要精确计算的场景。 |
| `bz2` | bzip2 流压缩和解压缩。 |
| `calendar` | 不同历法之间的转换（儒略日数、格里高利历、犹太历、法国共和历）。 |
| `ctype` | 快速的字符类检查，例如 `ctype_digit()` 和 `ctype_alpha()`。 |
| `curl` | 通过 libcurl 进行网络传输（HTTP/S、FTP 等）；Guzzle 的默认后端。 |
| `dba` | 基于 dbm 类引擎（GDBM 等）的键值数据库抽象层。 |
| `dom` | 基于树的 DOM API，用于读取和操作 XML 和 HTML 文档。 |
| `event` | libevent 绑定，用于事件驱动的非阻塞 I/O 循环。 |
| `exif` | 读取图像文件中嵌入的 EXIF 元数据（相机、方向、GPS）。 |
| `fileinfo` | 根据文件内容而不是文件名检测 MIME 类型。 |
| `filter` | 使用 `filter_var()` 验证和清理数据（邮箱、URL、整数等）。 |
| `ftp` | 客户端 FTP 协议支持。 |
| `gd` | 图像创建和处理：缩放、裁剪、绘制，以及常见格式之间的转换。 |
| `gmp` | 通过 GNU MP 进行任意精度的整数运算，处理大整数时比 `bcmath` 更快。 |
| `iconv` | 不同文本编码之间的字符集转换。 |
| `imagick` | ImageMagick 绑定，用于高级图像处理，支持多种格式。 |
| `imap` | 访问 IMAP、POP3 和 NNTP 邮箱。 |
| `intl` | Unicode/ICU 国际化：数字和日期格式化、排序规则、音译。 |
| `ldap` | LDAP 目录客户端（OpenLDAP），包括用于 Active Directory 及类似服务器的分页结果控制。 |
| `mbregex` | 支持多字节的正则表达式（`mb_ereg*` 函数）。 |
| `mbstring` | 支持多字节的字符串函数，适用于 UTF-8 和其他编码。 |
| `mysqli` | 改进且功能完整的 MySQL/MariaDB 驱动。 |
| `mysqlnd` | `mysqli` 和 PDO 的 MySQL 驱动所基于的原生驱动后端。 |
| `opcache` | 把编译后的 PHP 字节码缓存在共享内存中，避免每次请求都重新解析脚本。 |
| `openssl` | TLS、对称/非对称加密、签名和 X.509 证书处理。 |
| `pcntl` | Unix 进程控制（fork、信号、`waitpid`），用于 CLI 工作进程。 |
| `pdo` | 数据库访问抽象层。 |
| `pdo_mysql` | 适用于 MySQL/MariaDB 的 PDO 驱动。 |
| `pdo_pgsql` | 适用于 PostgreSQL 的 PDO 驱动。 |
| `pdo_sqlite` | 适用于 SQLite 的 PDO 驱动。 |
| `pgsql` | 原生 PostgreSQL 客户端库（基于 libpq 的 `pg_*` 函数）。 |
| `phar` | PHP 归档支持：把整个应用打包成一个可分发的文件。 |
| `posix` | Unix 上的 POSIX 系统调用绑定（用户、组、进程信息）。 |
| `protobuf` | Google Protocol Buffers 运行时，用于紧凑、快速的二进制序列化和反序列化。 |
| `readline` | 为 CLI 和 REPL 程序提供交互式行编辑和历史记录。 |
| `redis` | Redis / Valkey 内存数据存储的客户端（phpredis）。 |
| `session` | 服务器端会话状态管理。 |
| `shmop` | 直接读写共享内存段。 |
| `simplexml` | 以简单的面向对象方式访问 XML 文档。 |
| `soap` | 用于 XML Web 服务的 SOAP 客户端和服务器。 |
| `sockets` | 底层 BSD 套接字 API，用于构建自定义网络协议。 |
| `sodium` | 现代 libsodium 密码学：认证加密、签名和哈希。 |
| `sqlite3` | 自包含的嵌入式 SQLite 数据库引擎。 |
| `sysvmsg` | System V 消息队列进程间通信。 |
| `sysvsem` | 用于协调进程的 System V 信号量。 |
| `sysvshm` | System V 共享内存进程间通信。 |
| `tokenizer` | 对 PHP 源代码进行词法分析；被代码检查器和静态分析工具使用。 |
| `xml` | 基于事件（SAX/Expat）的 XML 解析。 |
| `xmlreader` | 基于拉取的流式读取器，适用于大型 XML 文档。 |
| `xmlwriter` | 用于生成 XML 的流式写入器。 |
| `xsl` | 基于 DOM 的 XSLT 1.0 样式表转换。 |
| `zip` | 读写 ZIP 归档。 |
| `zlib` | gzip / deflate 流压缩。 |

与稳定版构建相比去掉的扩展：

- **`opentelemetry`**：需要 PHP 8.0+，会直接导致 7.4 构建失败。
- **`swoole`**：固定的 `swoole` 构建需要比 7.4 更新的 PHP，而且会在三个已停止支持的次版本之间产生分歧，因此去掉它以保持统一的旧版扩展集。
- **`swoole-hook-mysql`**：依赖 `swoole`。
- **`ffi`**：只有稳定版构建附带它，因此[允许 Web 请求使用 FFI](#ffi-and-php-vips) 设置不适用于旧版 PHP。
- **`pcov` 和 `yerd-dump`**：来自 [`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext) 的外部 `.so` 配套扩展不会为已停止支持的 PHP 构建，因此[覆盖率](./code-coverage)以及 [Insights](./laravel-dumps) 的查询和调试输出在旧版 PHP 上无法使用。

</details>

### 自定义扩展 {#custom-extensions}

当你需要 Yerd 的构建没有附带的扩展（例如 `scrypt` 这样的 PECL 模块，或你自己编译的 `.so`）时，可以用 `yerd php ext` 注册它。Yerd 会把它同时加载到该版本的 Web（FPM）运行时**和** CLI 中，因此在 `.test` 路由上 `extension_loaded()` 会返回 `true`，`php -m` 也会列出它，而过去这两者并不一致。Composer 和 Laravel 安装器使用相同的按版本 CLI ini 运行，因此 Composer 的平台检查也能看到该扩展。

```sh
yerd php ext add 8.5 /opt/homebrew/lib/php/pecl/20250925/scrypt.so
yerd php ext list
yerd php ext remove 8.5 scrypt
```

在桌面应用中，版本详情面板里的**添加扩展**可以完成同样的操作：选择 `.so`，可选地为它命名，对于 Zend 扩展则打开**作为 Zend 扩展加载**。

<ThemedImage light="/images/php-add-extension-light.webp" dark="/images/php-add-extension-dark.webp" alt="为 PHP 8.4 添加扩展的对话框，已选择 swoole.so 路径，名称为 swoole，Zend 扩展开关处于关闭状态" />

- **扩展与 PHP 版本绑定。** 原生 `.so` 是针对某一个 PHP *次版本*编译的，因此要在它所对应的版本下注册（上例中为 `8.5`）；它只会为该版本加载。
- **每次添加都会进行加载探测。** 保存之前，Yerd 会实际把 `.so` 加载到该版本的 PHP 中，无法加载时会拒绝它。版本不匹配的构建、缺少依赖，或者注册 Zend 扩展时没有加 `--zend`，都会给出清晰的错误信息，而不是悄悄弄坏你的进程池。
- **Zend 扩展**（类似 opcache 的扩展）使用 `--zend`：`yerd php ext add 8.5 /path/ioncube_loader.so --zend`。
- **Xdebug 已内置。** 不要注册你自己的 `xdebug.so`：用 `yerd xdebug on` 打开内置的 Xdebug（参见[使用 Xdebug 调试](./xdebug)）。Yerd 会拒绝为同一版本加载两次 Xdebug。
- **命名。** 用于删除的名称默认是 `.so` 的文件名（上例中为 `scrypt`）；可以用 `--name` 覆盖。
- **文件缺失**会被妥善处理：如果已注册的 `.so` 之后不见了（例如 Homebrew 升级时更换了 PECL 目录），Yerd 会跳过它并给出警告，而不是让进程池启动失败，`yerd php ext list` 会把它标为 `（缺失！）`。
- **现在已经内置了？** 如果你曾为某个 Yerd 现在已附带的扩展（例如 `ldap` 或 `ffi`）注册过自己的构建，请用 `yerd php ext remove` 删除它。加载两次会让 PHP 警告 `Module "ldap" is already loaded`。

添加或删除扩展会重启该版本正在运行的 FPM 进程池以使其生效。在桌面应用中，同样的注册表位于 **PHP** 页面上版本详情面板的**额外扩展**卡片中：在列表中选择版本，然后点击**添加扩展**和**选择**来浏览 `.so` 文件。文件已缺失的扩展会被标记出来，它的 `⋯` 菜单可以预填一条相应的 ini 指令。已注册的扩展按版本保存在配置文件中，参见[配置参考](../reference/configuration#php)。

### 版本的存储方式 {#how-versions-are-stored}

每次安装都位于每个用户的数据目录下：

```text
{data}/php/php-8.5/bin/php          # the CLI interpreter
{data}/php/php-8.5/sbin/php-fpm     # the FastCGI process manager
{data}/php/php-8.5/.yerd-version    # the exact patch installed, e.g. "8.5.6"
{data}/bin/php                      # the default-version CLI shim
{data}/bin/php8.5                   # a per-version CLI shim
```

目录以 **major.minor** 命名（`php-8.5`）；`.yerd-version` 记录确切的补丁版本（`8.5.6`）。更新检查会读取这个标记来判断是否有更新的补丁版本。守护进程在启动时遍历这个目录并找到每个 `sbin/php-fpm`，以此发现已安装的版本。

### 全局默认版本 {#the-global-default}

Yerd 有一个**全局默认**版本，用于 `{data}/bin/php` 处的 `php` 命令转发程序（shim），也是所有未固定版本的站点的回退版本。用一个参数设置它：

```sh
yerd install php 8.5
yerd use 8.5
```

全新的配置默认使用 **PHP 8.3**，但你通常会在安装后立即设置自己的默认版本。

::: warning 旧版 PHP 不能作为默认版本
[旧版 PHP](#legacy-php-versions)（7.4 / 8.0 / 8.1）不能作为全局默认版本：`yerd use 7.4` 会在客户端被拒绝，桌面应用也会对旧版 PHP 禁用**设为默认**。它仍然可以固定到单个站点。
:::

::: tip 把命令转发程序目录加入 PATH
把 `{data}/bin`（Yerd 会打印确切路径）加入你的 `PATH`，这样直接运行 `php` 就会使用与站点相同的版本。`php` 命令转发程序会在运行时解析当前的默认版本，因此 `yerd use` 会立即生效，无需重新指向。
:::

除了默认的 `php` 命令转发程序，Yerd 还为每个已安装的版本维护一个 `php<version>` 命令转发程序（`php8.4`、`php8.3` 等），让你可以直接使用特定版本，此外还有 `phpcover` / `php<version>cover` 命令转发程序，它们在启用 pcov 覆盖率驱动的情况下运行 PHP。参见[代码覆盖率](./code-coverage)。每个命令转发程序都会用该版本的 ini 和你注册的任何[自定义扩展](#custom-extensions)来运行正确的 PHP。

### 按站点设置版本 {#per-site-versions}

任何站点都可以固定自己的版本。给 `yerd use` 传两个参数，即站点名称和版本：

```sh
yerd use my-app 8.3
```

现在 `my-app.test` 运行在 8.3 上，而其他所有站点仍跟随全局默认版本。

| 站点设置 | 实际使用的版本 |
|---|---|
| 已固定（`yerd use <site> 8.3`） | `8.3` |
| 未固定 | 全局默认版本 |

清除固定（`yerd use <site> --default`）会让站点恢复使用当时的全局默认版本。托管站点和关联站点的行为相同：`yerd link` 不会固定版本。

在桌面应用中，站点详情面板中的 **PHP 版本**行可以完成同样的操作：选择一个版本即可固定，选择**默认**则清除固定。

用 `yerd sites` 查看每个站点解析到的版本，它会列出每个站点的类型、PHP 版本、HTTPS 状态和文档根目录。托管和关联的说明参见[站点](./sites)。

::: warning 固定已安装的版本
把站点（或默认版本）固定到未安装的版本，意味着请求到达时没有 FPM 可执行文件可以启动。请先安装（`yerd install php 8.3`），再固定。`yerd doctor` 会标出无法启动的进程池。
:::

### 感知站点的 CLI：`yerd exec` 和 `yerd which` {#site-aware-cli-yerd-exec-and-yerd-which}

站点的版本决定了它如何被**提供服务**，但 `php` 和 `composer` 命令转发程序始终使用**全局默认**版本。因此，如果你在一个使用 8.3 的站点中，而默认版本是 8.5，`php artisan` 和 `composer install` 就会在 8.5 上运行，与站点自己的 Web 请求使用的版本不同。

`yerd exec` 弥补了这一差距。它在包含当前目录的站点所用的版本下运行工具：

```sh
cd ~/Sites/my-app     # served on 8.3
yerd exec php -v      # PHP 8.3.x
yerd exec php artisan migrate
yerd exec composer install
```

工具之后的所有内容都会原样传递，因此不需要 `--` 分隔符，这也意味着 yerd 自己的参数（`--site`、`--json`）必须放在工具**之前**：

```sh
yerd exec --site my-app php -v      # from anywhere
yerd exec composer show --json      # --json here belongs to Composer
```

`yerd which php` 会打印 `yerd exec` 将要使用的可执行文件的绝对路径，解析方式完全相同：

```sh
$ cd ~/Sites/my-app && yerd which php
/Users/you/Library/Application Support/io.yerd.Yerd/php/php-8.3/bin/php

$ yerd --json which php
{"path":"…/php-8.3/bin/php","version":"8.3","site":"my-app","source":"site"}
```

版本来自站点时 `source` 为 `site`，否则为 `default`（此时 `site` 为 `null`），因此脚本可以区分这两种情况。跟随全局默认版本的站点仍会报告 `site`，版本为默认版本。

解析规则如下：

| 运行位置 | 使用哪个 PHP |
|---|---|
| 在已注册的站点内 | 该站点保存的版本 |
| 在所有站点之外 | 全局默认版本 |
| 使用 `--site <name>` | 该站点保存的版本，在任何位置都适用 |

有两条刻意设计的失败规则：

- **已保存但未安装的版本会报错**，而不是悄悄回退：在一个无关的默认 PHP 下运行且不给出任何原因，比直接停止更糟。请安装它（`yerd install php 8.3`）后重试。
- **`--site` 从不回退。** 你指定了站点，因此未知的名称，或者守护进程未运行而无法解析，都会报错，而不是悄悄切换到默认版本。不带 `--site` 时，无法连接守护进程只意味着“不在站点内”，会使用全局默认版本，并在 stderr 上给出警告，因为在站点内这原本会悄悄运行错误的版本。

`yerd exec composer` 运行的是与 `composer` 命令转发程序相同的内置 phar，只是使用站点的 PHP（以及该版本的 CLI ini）。

::: tip 命令转发程序保持不变
`php`、`php<version>` 和 `composer` 的行为与以前完全相同，`php` 在任何地方仍然表示全局默认版本。`yerd exec` 是新增的功能，不会改变你现有命令的行为。
:::

由于工具之后的所有内容都会被转发，`-h`/`--help` 也会传给工具：`yerd exec composer --help` 会打印 Composer 的帮助。要查看该命令自己的帮助，请使用 `yerd help exec`。完整的参数和退出码参见 [Exec 和 Which 参考](../reference/cli/exec)。

### 列出版本 {#listing-versions}

```sh
yerd list php
```

这会显示每个已安装的版本，标出默认版本，并标记有更新补丁版本可用的版本。更新标记默认来自**守护进程的缓存**，因此不会发起网络请求，命令会立即返回。

| 命令 | 得到的结果 |
|---|---|
| `yerd list php` | 已安装的版本、默认版本、缓存的更新标记（不联网） |
| `yerd list php --check` | 同上，但会立即查询发布源以刷新更新标记 |
| `yerd list php --available` | 可从发布源安装的版本，并标出已安装的版本 |

`--available` 优先于 `--check`。加上 `--json`（全局参数）可获得机器可读的输出。

### 更新只做通知 {#updates-are-notify-only}

Yerd 会检查你已有的次版本是否有更新的**补丁版本**并告诉你，但从不自行安装。守护进程会定期查询发布源，将每个已安装次版本的最新补丁版本与其 `.yerd-version` 标记进行比较，发现更新的补丁版本时会记录：

```text
a newer PHP patch is available (run `yerd update php`)
```

它会把结果记录在 `yerd list php` 读取的缓存中。查询能容忍失败：网络或平台故障只会被安静地记录，缓存的状态保持不变。

按你自己的节奏更新：

```sh
yerd update php 8.5     # update just 8.5 to its latest patch
yerd update php         # update every installed version
```

更新使用相同的原子安装流程：它把 `8.5.4` 移到 `8.5.6`，从不跳到其他次版本。要切换次版本，请显式运行 `yerd install php 8.6` 和 `yerd use 8.6`。

::: tip 不会在背后自动更新
更新严格只做通知。唯一的自动网络请求是轻量级的更新检查，它只下载一份目录列表。只有在你运行 `yerd update php` 时，Yerd 才会下载或替换 PHP 版本。
:::

### 调整 PHP 设置 {#tuning-php-settings}

Yerd 维护一小组**全局 PHP ini 默认值**，应用到*每个*已安装版本的 FPM 进程池。用 `set` / `unset` 设置和清除它们：

```sh
yerd set php memory_limit 512M
yerd set php upload_max_filesize 64M
yerd unset php memory_limit          # reset to PHP's built-in default
```

只接受允许列表中的指令（例如 `memory_limit`、`max_execution_time`、`upload_max_filesize`、`post_max_size`、`display_errors`、`error_reporting`），并且值会在发送前于客户端验证，因此拼写错误只会产生一个明确的错误，而不会弄坏进程池。配置的值会由 `yerd list php` 在 `设置：` 块下回显。完整列表参见 [PHP CLI 参考](../reference/cli/php#global-php-ini-settings)，它们如何存储并写入 FPM 配置参见[配置参考](../reference/configuration#php)。

#### FFI 与 php-vips {#ffi-and-php-vips}

稳定版构建（8.2+）包含 `ffi` 扩展，因此 [php-vips](https://github.com/libvips/php-vips) 等 FFI 库可以正常工作。PHP 默认的 `ffi.enable=preload` 已经允许在 CLI 中使用 FFI（artisan、队列工作进程、测试），但 php-vips 不支持预加载，因此在打开**允许 Web 请求使用 FFI**之前，Web 请求会失败：

```sh
yerd set php ffi.enable on               # every version whose build has FFI
yerd set php ffi.enable on --only 8.5    # just one version
yerd unset php ffi.enable                # back to PHP's preload default
```

它默认关闭。打开后，Yerd 会把 `php_admin_value[ffi.enable] = true` 写入包含 FFI 的 8.2+ 版本的 FPM 进程池，但从不写入[旧版](#legacy-php-versions)进程池。打开它会让站点代码可以调用原生 C 库，因此除非需要，请保持关闭。桌面应用的 **PHP** 页面上也有同样的开关，AI 智能体可以通过 MCP 的 `set_php_setting` 工具全局设置它。

原生库不随附。请自行安装 libvips：macOS 上用 `brew install vips`，Debian/Ubuntu 上用 `libvips42`（或 `libvips42t64`），Fedora 上用 `vips`，Arch 上用 `libvips`。FFI 已打开但找不到 libvips 时，桌面应用会显示提示。

### 按版本配置 {#per-version-configuration}

每个设置都可以用 `--only` 参数固定到**单个**已安装的版本。该覆盖值仅对这个版本优先于全局默认值，并同时应用到它的 FPM 进程池和 CLI：

```sh
yerd set php memory_limit 1G --only 8.3   # only PHP 8.3 gets 1G
yerd unset php memory_limit --only 8.3    # 8.3 inherits the global value again
```

除了允许列表，`yerd php ini` 还可以按版本设置**自由格式的 ini 指令**，通常是自定义扩展的设置。加载并配置一个扩展只需两条命令：

```sh
yerd php ext add 8.3 /opt/php/pecl/mongodb.so   # load the extension
yerd php ini set 8.3 mongodb.debug stderr       # configure it
```

对于 Xdebug，请改用内置开关：`yerd xdebug on 8.3` 会下载并以合理的默认值加载它，只有在需要覆盖这些默认值时才需要 `yerd php ini`（参见[使用 Xdebug 调试](./xdebug#changing-the-port-and-other-settings)）。

指令的名称和值会经过格式检查，因此永远不会破坏生成的配置，但 Yerd 不会揣测它们的含义：PHP 不认识的指令会被 PHP 直接忽略。按版本的修改只会重启该版本的进程池，并且按版本的配置在卸载并重新安装该版本后仍会保留。

#### 进程池大小 {#pool-size}

`yerd php pool` 设置一个版本最多可同时运行多少个 PHP 工作进程，即 FPM 的 `pm.max_children`，只应用到该版本的 Web 进程池：

```sh
yerd php pool set 8.4 max_children 32   # raise the ceiling for PHP 8.4
yerd php pool unset 8.4 max_children    # back to the default of 16
```

默认值为 16，范围是 1 到 1024。Yerd 按需运行进程池，工作进程在请求到达时才启动，而不是一直保持打开：进程池空闲时，更高的上限不会带来任何开销。当请求开始排在长时间运行的任务后面时（队列工作进程、并行测试，或大量打开的标签页同时访问同一站点），请调高它。注意 `pm.*` 名称是进程池设置而不是 ini 指令，因此 `yerd php ini` 会拒绝它们并引导你使用这里的命令。

在桌面应用中，同样的设置位于 PHP 页面的版本详情面板中：从列表中选择一个版本，即可看到它的**设置**网格（留空的字段继承共享默认设置，**FPM 工作进程数**就是进程池大小）、**额外扩展**和**其他 ini 指令**。卸载后仍注册有扩展的版本会保留在列表中，以便删除这些注册。规则以及 Yerd 在别处管理的指令拒绝列表参见 [PHP CLI 参考](../reference/cli/php#custom-ini-directives)。

### 命令汇总 {#command-summary}

| 命令 | 作用 |
|---|---|
| `yerd install php <version>` | 下载并安装某个次版本的最新补丁版本。 |
| `yerd use <version>` | 设置全局默认版本（以及 `php` 命令转发程序）。 |
| `yerd use <site> <version>` | 把一个站点固定到某个版本。 |
| `yerd exec [--site <name>] <php\|composer> [args…]` | 在站点自己的版本而不是全局默认版本下运行工具。 |
| `yerd which [--site <name>] php` | 打印 `yerd exec` 将使用的 PHP 可执行文件。 |
| `yerd list php [--check]` | 列出已安装的版本；`--check` 会刷新更新标记。 |
| `yerd list php --available` | 列出可从发布源安装的版本。 |
| `yerd update php [<version>]` | 把一个（或所有）版本更新到最新补丁版本。 |
| `yerd uninstall php <version>` | 删除某个版本的文件（有站点使用时会被阻止）。 |
| `yerd restart php [<version>]` | 重启一个（或所有）运行中的 FPM 进程池。 |
| `yerd set php <setting> <value> [--only <version>]` | 设置全局 PHP ini 默认值，或用 `--only` 设置按版本的覆盖值。 |
| `yerd unset php <setting> [--only <version>]` | 把全局设置恢复为 PHP 的内置值。使用 `--only` 时，删除某个版本的覆盖值，使全局值重新生效。 |
| `yerd php ini set <version> <name> <value>` | 为一个版本设置自由格式的 ini 指令（例如 `apc.shm_size`）。 |
| `yerd php ini unset <version> <name>` | 删除一条自由格式的 ini 指令。 |
| `yerd php ini list` | 显示按版本的覆盖值、指令和进程池大小。 |
| `yerd php pool set <version> max_children <n>` | 设置该版本最多可同时运行多少个 PHP 工作进程（1-1024，默认 16）。 |
| `yerd php pool unset <version> max_children` | 把工作进程上限恢复为默认值。 |
| `yerd php pool list` | 显示按版本的覆盖值、指令和进程池大小。 |
| `yerd php ext add <version> <path> [--zend] [--name <name>]` | 为一个版本注册自定义扩展（会进行加载探测）。 |
| `yerd php ext remove <version> <name>` | 删除已注册的扩展。 |
| `yerd php ext list` | 按版本分组列出已注册的自定义扩展。 |
| `yerd xdebug on [<version>] [--mode …] [--trigger\|--always]` | 为一个版本打开[内置 Xdebug](./xdebug)（省略时为默认 PHP）。 |
| `yerd xdebug off [<version>]` | 再次关闭它。 |
| `yerd xdebug status` | 显示每个已安装版本的 Xdebug 状态。 |

在任何命令后加上 `--json` 可获得机器可读的输出。

## 相关内容 {#related}

- [站点](./sites)：托管、关联，以及请求如何到达 FPM 进程池。
- [HTTPS 与证书](./https)：每个站点的受信任 HTTPS。
- [诊断](./diagnostics)：进程池无法启动时使用 `yerd status` 和 `yerd doctor`。
- [CLI 参考](../reference/cli/)：每条命令和每个参数。
- [配置参考](../reference/configuration)：默认版本和按站点固定的版本在磁盘上的存储位置。
- [yerd-php crate](/developer/crates/yerd-php)：进程管理器、版本解析和下载的内部实现。
