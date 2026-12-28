# 服务与数据库 {#services-databases}

Yerd 以原生的、按用户运行的进程安装并监管本地的**数据库、缓存、搜索和 S3 存储**引擎，方式与 [DBngin](https://dbngin.com) 类似，但它们都整合进了同一个 [`yerdd` 守护进程](./daemon)，也就是已经在运行你的站点、PHP、HTTPS 和 DNS 的那个守护进程。无需 Docker，没有容器，没有虚拟机。一条 `yerd status` 就能显示整个技术栈。

九种引擎：

| 服务 | `id` | 类型 | 默认端口 |
|---|---|---|---|
| Redis (Valkey) | `redis` | 缓存 / 键值存储 | 6379 |
| MySQL | `mysql` | SQL 数据库 | 3306 |
| MariaDB | `mariadb` | SQL 数据库 | 3306 |
| PostgreSQL | `postgres` | SQL 数据库 | 5432 |
| MongoDB | `mongodb` | 文档数据库 | 27017 |
| ClickHouse | `clickhouse` | 分析型（列式）数据库 | 8123（HTTP）、9000（原生） |
| Meilisearch | `meilisearch` | 搜索索引 | 7700 |
| Elasticsearch | `elasticsearch` | 搜索引擎 | 9200 |
| S3 (versitygw) | `versitygw` | 兼容 S3 的对象存储 | 7070 |

::: info Redis 由 Valkey 提供
`redis` 这一项由 **Valkey** 提供，它是采用 BSD 许可证的分支，因为近来的 Redis 版本已无法干净地再分发。它在协议层面兼容，所以你的 Redis 客户端无需任何改动即可使用。Yerd 将其显示为 `Redis (Valkey)`。
:::

::: tip 引擎可用性
全部九种引擎都已完整实现。某个引擎的某个版本能否安装，取决于 Yerd 托管的分发渠道（对 MongoDB 而言则是 [MongoDB 自己的下载](#mongodb)，对 ClickHouse 而言则是 [ClickHouse 的 GitHub 发行版](#clickhouse)，对 Elasticsearch 而言则是 [Elastic 自己的下载](#elasticsearch)）是否为你的平台发布了预构建版本；运行 `yerd service available` 可查看当前能安装哪些版本。MySQL 和 MariaDB 共用 3306 端口，因此同一时间只能启用其中一个。
:::

## 工作原理 {#how-it-works}

服务支持遵循与 [PHP 版本](./php-versions)相同的模式：

- **原生进程，而非 Docker**。预构建的二进制文件按需从 Yerd 自己托管的分发渠道下载，然后以你的用户身份在本地回环地址上运行。MongoDB、ClickHouse 和 Elasticsearch 是例外：Yerd 分别直接从 MongoDB（参见 [MongoDB](#mongodb)）、ClickHouse 的 GitHub 发行版（参见 [ClickHouse](#clickhouse)）和 Elastic（参见 [Elasticsearch](#elasticsearch)）下载它们的官方构建。
- **受监管**。`yerdd` 为每个已启用的服务运行一个进程，崩溃时以退避方式重启它，并报告健康状态，与 PHP 进程池使用的是同一套监管机制（[`yerd-supervise`](/developer/crates/yerd-supervise)）。
- **无需 root**。一切都以你的用户身份运行，无需提权。参见[权限模型](./elevation)。
- **面向本地开发的安全姿态**。引擎只绑定到本地回环地址，数据库和缓存引擎接受来自你的用户的无密码连接。S3 存储是例外：S3 要求请求签名，因此它使用[生成的访问密钥](#access-keys)。这对本地开发很方便，但不应暴露到网络上。

## 在桌面应用中 {#in-the-desktop-app}

[桌面应用](./desktop-app)在侧边栏的**服务**页面中展示所有引擎。

<ThemedImage light="/images/services-light.webp" dark="/images/services-dark.webp" alt="Yerd 桌面应用中的服务页面" />

**添加服务**会打开一个只有一步的对话框：选择一个图块（已安装的引擎显示“已添加”），然后选择版本（只提供每个版本线的最新补丁；对 Reverb 则是 Laravel 站点）、端口（会自动填入下一个可用端口），以及是否随 Yerd 启动。守护进程会自动启动所有设为随 Yerd 启动的引擎，因此你安装的服务在重启后仍会保持运行。

<ThemedImage light="/images/services-add-light.webp" dark="/images/services-add-dark.webp" alt="“添加服务”对话框，选中了 MariaDB，显示其版本、下一个可用端口以及“随 Yerd 启动”" />

列表把服务分为**数据库**、**缓存与搜索**、**存储**和**站点专用**几组，每一行显示其版本、状态、端口，以及（对运行中的 SQL 引擎）其中的数据库数量，或（对运行中的 S3 存储）存储桶数量。选中一项会打开它的详情面板：

- **日志**会打开服务日志的实时尾部视图（最后 500 行，每两秒刷新一次，可复制）。**启动**、**重启**和**停止**会在适用时出现。

  <ThemedImage light="/images/services-logs-light.webp" dark="/images/services-logs-dark.webp" alt="MySQL 日志对话框，实时显示服务日志的尾部，其中一行错误以红色显示" />

- `···` 菜单中，引擎有**卸载**，并带有“同时删除已存储的数据”选项（不勾选时，数据会保留在磁盘上，供重新安装时使用）；站点专用的 Reverb 则有**移除此实例**。
- 信息栏显示**地址**及**编辑端口**（下次启动时生效；对 ClickHouse，该对话框还包含原生端口）、**版本**及**更改**（对 Reverb 则是**站点**及**打开**），以及**随 Yerd 启动**开关。**更改**会安装所选版本，在新版本上重启引擎，并移除旧的二进制文件。已被取代的补丁不会出现在列表中。它会预先选中比当前运行版本更新的最新版本，并且不会为 MySQL、MariaDB 或 PostgreSQL 提供更旧的版本，因为旧引擎无法读取新引擎写入的数据。MySQL、MariaDB 和 Redis 在切换版本时保留数据，PostgreSQL 在同一主版本内切换时也一样。切换到新的 PostgreSQL 主版本时会从一个空集群开始：旧主版本的数据库保留在磁盘上（每个主版本有自己的数据目录），切换回那个主版本时它们就会回来。MongoDB 按版本系列（`8.0`、`8.2` 等）以同样的方式工作：每个版本系列有自己的数据目录（首次使用该版本系列时为空），切换回旧版本系列时它的数据就会回来，因此**更改**也可以把 MongoDB 切换到更旧的版本系列。ClickHouse 按版本系列（`26.3`、`26.8` 等）同样如此。Meilisearch 的索引不会迁移过来，请用 Laravel Scout 重建。

  <ThemedImage light="/images/services-change-version-light.webp" dark="/images/services-change-version-dark.webp" alt="“更改 MySQL 版本”对话框，预先选中了一个更新的版本" />

- 当你正在运行的版本有更新的补丁发布时，该行会在版本旁显示**更新**标记，侧边栏的**服务**一行会统计有可用更新的引擎数量，检查器会在信息栏上方显示一条横幅，注明新版本并提供**更新**按钮。它会像 [`yerd service update`](#updating-a-service) 一样把引擎切换到该补丁，并保留其数据。

- **数据库**（SQL 引擎）：**新建数据库**、**导入**、筛选框，以及**隐藏测试副本**，后者会把 Laravel 并行测试的副本（`app_test_1` 等）折叠到它们的来源数据库下。每一行的 `···` 菜单提供**备份到文件…**、**从文件恢复…**、**快照…**、**选入连接配置**、**在 Adminer 中打开**（安装 [Adminer](./tooling#adminer) 后可用：在浏览器中打开该数据库，并已自动登录）和**删除数据库**；删除和恢复会直接在该行中确认。恢复会先为数据库的当前状态保存一个快照，然后删除并重新创建数据库，再重放文件。**导入**会选择一个 `.sql` 或 `.sql.gz` 文件，并询问要导入到哪个数据库，数据库不存在时会创建它。**快照…**（附带该数据库的快照数量）会打开一个对话框，可以创建快照（可选命名）、恢复或删除快照，以及设置保留多少个未命名快照。导入和快照会显示进度并带有**取消**按钮，其他数据库操作会等到它们完成后再进行。ClickHouse 没有**导入**按钮和**在 Adminer 中打开**菜单项，它的备份是 `.zip` 归档，并且它的 `default` 数据库不能被删除，也不能被恢复覆盖（参见 [ClickHouse](#clickhouse-databases)）。

  <ThemedImage light="/images/manage-databases-light.webp" dark="/images/manage-databases-dark.webp" alt="MySQL 的数据库卡片，打开了某个数据库的菜单：备份到文件、从文件恢复、快照…、选入连接配置、在 Adminer 中打开和删除数据库" />

  <ThemedImage light="/images/database-snapshots-light.webp" dark="/images/database-snapshots-dark.webp" alt="“crm 的快照”对话框：带有“创建快照”的名称输入框，已命名和未命名快照的列表（含日期、大小以及恢复和删除按钮），以及保留的未命名快照数" />

- **连接 Laravel 应用**：该引擎现成的 `.env` 配置块，带有一个数据库选择器，可为 SQL 引擎填入 `DB_DATABASE`，以及**复制 .env 配置**。MongoDB 显示一个固定的配置块（参见 [MongoDB](#mongodb)），ClickHouse 则显示一个通用的 `CLICKHOUSE_*` 配置块（参见 [ClickHouse](#clickhouse-laravel)）。Reverb 实例会并排显示服务端和浏览器（Echo）两部分。

  <ThemedImage light="/images/services-reverb-light.webp" dark="/images/services-reverb-dark.webp" alt="服务详情面板中一个站点专用的 Reverb 实例，服务端和浏览器的 .env 配置块并排显示" />

- **配置覆盖项**：你自己的引擎配置指令（仅限基于配置文件的引擎；参见[下文](#service-configuration-overrides)）。它们在下次重启时生效。
- **存储桶**和**凭证**（仅限 S3 存储；参见 [S3 存储（versitygw）](#s3-storage-versitygw)）。

在较窄的窗口中，列表会变成一个表格（版本、端口、状态、详情），点击某一行时详情面板会以抽屉的形式滑出。

<ThemedImage light="/images/services-compact-light.webp" dark="/images/services-compact-dark.webp" alt="窄窗口中的服务页面，以表格形式列出服务及其版本、端口、状态和详情" />

## 通过命令行 {#from-the-command-line}

### 管理服务 {#managing-services}

```sh
yerd service available            # versions installable for your platform
yerd service install redis 8      # download, install, and start
yerd service install postgres 17-full  # PostGIS build (see below)
yerd services                     # list everything: version, state, port

yerd service start redis        # start it now
yerd service stop redis         # stop now (auto-start unchanged; see set-autostart)
yerd service restart redis

yerd service set-port redis 6380   # change the loopback port (next start)
yerd service logs redis --lines 50 # tail the service log

yerd service set mysql max_allowed_packet 256M  # engine config directive (next start)
yerd service unset mysql max_allowed_packet     # drop it again
yerd service overrides mysql                    # what's currently set

yerd service change-version redis 8.1   # upgrade in place, keep data
yerd service uninstall redis 8          # remove binaries, keep data
yerd service uninstall redis 8 --purge  # remove binaries AND data
```

所有参数参见[服务 CLI 参考](../reference/cli/services)。

### 更新服务 {#updating-a-service}

```sh
yerd services               # the UPDATE column names a newer patch, or -
yerd service update redis   # move to the newest patch of its release line
```

`yerd service update` 会把已安装的引擎切换到其自身发行系列中已发布的最新补丁，例如 Redis `9.1.0` 到 `9.1.5`，或 PostgreSQL `17.10` 到 `17.12`。它绝不会跨越发行系列（MySQL 8.4 仍是 8.4，PostgreSQL 17 仍是 17；跨系列请使用 `change-version`），PostgreSQL 的 `full` 构建也仍是 `full` 构建。

- 数据会被保留：新补丁使用同一个数据目录。
- 只有在引擎原本正在运行时，才会以新补丁重启。已停止的引擎保持停止。
- 如果新补丁无法启动，Yerd 会重启之前的版本，移除新版本，并显示失败原因。

Yerd 每 12 小时检查一次新补丁（与 PHP、Node 和工具的检查一起进行），且从不自动安装。MongoDB 的补丁来自 MongoDB 自己的下载源，ClickHouse 的补丁来自 ClickHouse 的 GitHub 发行版，Elasticsearch 的补丁来自 Elastic 的下载源。Meilisearch 不会提供更新，因为每个 Meilisearch 版本都有自己的数据目录：请使用 `change-version` 并重建索引。

### 管理数据库 {#managing-databases}

对于 SQL 引擎（`mysql`、`mariadb`、`postgres`），Yerd 可以创建、删除、列出、备份、恢复、导入数据库以及为其创建快照，无需另找客户端。引擎必须处于运行状态。ClickHouse（`clickhouse`）支持除 `import` 以外的同样命令，使用 `.zip` 归档而不是 SQL 转储（参见 [ClickHouse](#clickhouse-databases)）。

```sh
yerd db create mysql my_app
yerd db list mysql
yerd db backup mysql my_app ./my_app.sql.gz   # gzip dump (plain SQL without .gz)
yerd db restore mysql my_app ./my_app.sql.gz  # snapshot, drop, recreate, replay (asks first)
yerd db import mysql other ./dump.sql         # create if missing, never drops
yerd db snapshot create mysql my_app before-upgrade
yerd db snapshot list mysql my_app
yerd db drop mysql my_app
```

数据库名称会按严格的白名单校验（字母、数字和下划线；必须以字母或 `_` 开头；最多 63 个字符），因此生成的 SQL 不会受到注入攻击。引擎内部的数据库受到保护，无法删除。`backup` 会先写入临时文件，再以原子方式重命名，因此失败的转储绝不会覆盖已有的转储文件。`restore` 会替换数据库，所以会先确认（在脚本中请传入 `--yes`），并在删除任何内容之前把当前状态保存为一个未命名快照（`--no-snapshot` 可跳过）。`import` 从不删除数据库，但文件自身的 `DROP` 或 `CREATE` 语句仍会执行。快照是 gzip 转储，存放在 `<data>/snapshots/<service>/<database>/` 下（名称中如果含有小写字母、数字和 `_` 以外的字符，会以十六进制编码存为 `x-<hex>`，过长时则存为 `h-<sha256>`）；每个数据库保留最新的 10 个未命名快照（可配置，恢复时自动创建的安全快照也计入其中），已命名的快照永远不会被清理，恢复操作也绝不会清理它所恢复的那个快照。详细信息参见[数据库 CLI 参考](../reference/cli/db)。

要在 [Adminer](./tooling#adminer) 中浏览数据库，请运行 `yerd adminer open mysql my_app`：它会打开浏览器，并已自动登录。

## S3 存储（versitygw） {#s3-storage-versitygw}

`versitygw` 服务是一个本地的、兼容 S3 的对象存储，供与 Amazon S3 通信的代码使用，例如 Laravel 的 `s3` 文件系统磁盘、AWS SDK 或任何其他 S3 客户端。它运行 [Versity S3 Gateway](https://github.com/versity/versitygw)，并使用其 POSIX 后端：每个存储桶都是一个普通目录，每个对象都是服务数据目录下的一个普通文件。

```sh
yerd service available                  # find the published versitygw version
yerd service install versitygw 1.7.0    # download, generate keys, start
yerd s3 create-bucket user-uploads
yerd s3 creds --show-secret             # endpoint + keys for your .env
```

| | |
|---|---|
| 端点 | `http://127.0.0.1:7070`（用 `yerd service set-port versitygw <port>` 更改） |
| 区域 | `us-east-1` |
| 寻址方式 | 路径风格（`http://127.0.0.1:7070/<bucket>/<key>`） |
| 磁盘上的存储桶 | `<data>/services/versitygw/data/<bucket>/` |
| 访问密钥 | `<state>/services/versitygw/credentials` |

`<data>` 在 macOS 上是 `~/Library/Application Support/io.yerd.Yerd`，在 Linux 上是 `~/.local/share/yerd`；`<state>` 在 macOS 上是 `~/Library/Application Support/io.yerd.Yerd`，在 Linux 上是 `~/.local/state/yerd`。网关只绑定到 `127.0.0.1`，不提供 Web 界面或管理端口。

### 访问密钥 {#access-keys}

Yerd 会在首次启动网关时，或你首次通过 `yerd s3 creds` 请求时，生成一个访问密钥 ID（`yerd_` 后跟 10 个字母和数字）和一个 40 个字符的私密访问密钥。它们会写入上面的 `credentials` 文件，只有你的用户可读（权限 `0600`），并通过环境变量传给网关：它们绝不会出现在 `yerd.toml`、进程命令行或日志中。每次启动、重启和更改版本时都会复用同一对密钥。

`yerd s3 creds` 会打印端点和访问密钥 ID；加上 `--show-secret` 即可同时显示私密访问密钥。如果你手动编辑该文件并把它弄坏了，Yerd 会拒绝启动网关并指出这个文件，而不是悄悄轮换密钥：删除该文件并重启 `versitygw` 即可生成一对新密钥。

### 连接 Laravel 应用 {#connect-a-laravel-app}

Laravel 的 S3 驱动需要 Flysystem 适配器：

```sh
composer require league/flysystem-aws-s3-v3 "^3.0"
```

然后让 `s3` 磁盘指向 Yerd：

```ini
FILESYSTEM_DISK=s3
AWS_ACCESS_KEY_ID=yerd_7Kq2XH9PmA
AWS_SECRET_ACCESS_KEY=your_secret_key
AWS_DEFAULT_REGION=us-east-1
AWS_BUCKET=user-uploads
AWS_ENDPOINT=http://127.0.0.1:7070
AWS_USE_PATH_STYLE_ENDPOINT=true
```

必须设置 `AWS_USE_PATH_STYLE_ENDPOINT=true`：`<bucket>.127.0.0.1` 这样的主机名无法解析。Yerd 不会替你创建存储桶，所以请先创建你在 `AWS_BUCKET` 中指定的那个存储桶。

### 管理存储桶 {#managing-buckets}

[`yerd s3`](../reference/cli/s3) 命令可以列出、创建和删除存储桶，并显示存储桶的对象数量和大小。它们通过 S3 API 与网关通信，因此 versitygw 必须处于**运行中**状态；网关停止时会返回 `start S3 (versitygw) first`。删除存储桶时会先逐个删除其中的所有对象，因此对象很多的存储桶需要一段时间。

在桌面应用中，S3 详情面板包含三张卡片：

- **存储桶**：**新建存储桶**（输入时即检查名称）、筛选框，以及每个存储桶一行，显示其对象数量和大小，页脚还有合计。每一行的 `···` 菜单提供**选入连接配置**和**删除存储桶**，后者会直接在该行中确认。网关停止时，卡片会提示这一点并提供**启动 S3**；你的存储桶仍保留在磁盘上。
- **连接 Laravel 应用**：上面的 `.env` 配置块，带有一个存储桶选择器。私密访问密钥在屏幕上会被遮盖；**复制 .env 配置**会复制完整内容。
- **凭证**：端点、访问密钥 ID 和私密访问密钥，各带一个复制按钮。私密访问密钥在你选择显示之前始终被遮盖。

### 卸载 {#uninstalling}

`yerd service uninstall versitygw <version>`（或详情面板中的**卸载**）会移除二进制文件，并保留你的存储桶和访问密钥，因此重新安装后两者都会恢复。`--purge`（应用中的“同时删除所有存储桶”）还会删除所有存储桶和 `credentials` 文件；下次安装会生成新的密钥，所以请更新所有使用旧密钥的 `.env`。如果另一个已安装的 versitygw 版本仍在使用同样的存储桶，则会拒绝清除，不会移除任何内容。

::: info 文件系统要求
POSIX 后端把对象元数据存放在扩展属性中，因此数据目录必须位于支持用户 xattr 的文件系统上（APFS、ext4、btrfs 和 XFS 都支持；某些 tmpfs 和网络挂载不支持）。如果不支持，网关将无法启动，`yerd service logs versitygw` 会显示原因。
:::

## PATH 中的客户端命令 {#client-commands-on-your-path}

安装某个引擎后，Yerd 会把该引擎构建自带的命令行客户端放进 `{data}/bin`，也就是存放托管的 `php` 和 `composer` 命令的同一个目录：

| 服务 | 命令 |
|---|---|
| MySQL | `mysql`、`mysqldump` |
| MariaDB | `mariadb`、`mariadb-dump` |
| PostgreSQL | `psql`、`pg_dump`、`pg_dumpall`、`pg_restore`、`createdb` |
| Redis (Valkey) | `valkey-cli` |
| MongoDB | `mongosh` |
| ClickHouse | `clickhouse-client` |

每个命令都会运行 Yerd 当前所用版本的客户端：如果已配置的版本已安装，就用它，否则使用已安装的最新版本。更改或升级服务版本后无需重新链接，卸载引擎的最后一个版本会移除它的命令。运行一次 `yerd path install`，即可把 `{data}/bin` 加入 `PATH`。

这些客户端默认连接到 Yerd 的实例：

- **MySQL / MariaDB** 通过 Yerd 的 Unix 套接字连接（命令转发程序（shim）会设置 `MYSQL_UNIX_PORT`），因此无论使用哪个端口都能工作。
- **PostgreSQL** 会获得 `PGHOST=127.0.0.1`、设为服务端口的 `PGPORT`，以及 `PGUSER=postgres`（Yerd 创建的超级用户）；但如果你自己指定了主机（`-h`、`host=` 或 `service=` 连接字符串、带主机的 URI，或环境中的 `PGHOST`/`PGHOSTADDR`/`PGSERVICE`），则一个都不会添加。
- **Valkey** 在服务不使用默认的 6379 端口时会获得 `-p <port>`。
- **mongosh** 在服务不使用默认的 27017 端口时会获得 `--port <port>`，除非你自己指定了服务器（`--host`、`--port`，或者第一个既不是参数也不是 `.js`/`.mongodb` 脚本的实参是 `mongodb://` URI、`mongodb+srv://` URI 或 `host:port/db` 地址）。`--eval`、`--file` 或 `--password` 等参数后面的值永远不会被当作地址，因此 `mongosh --eval 'db.t.find({a: 1})'` 仍会连接到 Yerd 的端口。`--nodb` 也会关闭端口设置。由于它可以连接远程服务器，它还会获得 Yerd 的[出站代理](./corporate-networks)设置。
- **clickhouse-client** 会获得 `--host 127.0.0.1 --port <native port>`（默认为 9000），除非你自己用 `--host`、`-h`、`--port` 或 `--connection` 指定了服务器。`--query` 或 `-q` 后面的文本永远不会被当作参数，因此 `clickhouse-client --query 'SELECT 1'` 仍会连接到 Yerd 的实例。

你自己的设置始终优先：显式的 `-h`、`-S` 或 `--protocol` 参数，`~/.my.cnf` 中 `[client]` 的 `host` 或 `socket`，Postgres 的 `-U`/`--username` 或连接字符串、URI 中的用户，以及你自己设置的 `MYSQL_UNIX_PORT`、`PGHOST`、`PGPORT` 或 `PGUSER`。注意，让 MySQL/MariaDB 客户端改用 TCP（通过 `-h` 或 `MYSQL_HOST`）会停用默认套接字，因此此时非默认端口还需要 `-P` 或 `MYSQL_TCP_PORT`。

密码永远不会被注入。MySQL 和 MariaDB 照常指定用户，而 Postgres 会以 `postgres` 超级用户身份连接 Yerd 的实例，除非你传入 `-U` 或设置 `PGUSER`：

```sh
mysql -u root my_app
mysqldump -u root my_app > my_app.sql
psql my_app
valkey-cli ping
mongosh --eval 'db.runCommand({ ping: 1 })'
clickhouse-client --query 'SELECT version()'
```

如果你创建过与操作系统用户名同名的 Postgres 角色，并依赖默认以该角色连接，请用该名称导出 `PGUSER`，以保持原有行为。

::: warning 遮蔽其他客户端
一旦 `{data}/bin` 加入了 `PATH`，在 `{data}/bin` 排在前面的地方，Yerd 的 `mysql`、`psql` 等命令会优先于通过其他方式（例如 Homebrew）安装的客户端。
:::

## 配置 {#configuration}

已安装的服务记录在你的[配置文件](../reference/configuration)中，位于每个服务各自的 `[services.<id>]` 表下，每个表包含固定的 `version`、`port` 和一个 `enabled` 标志（守护进程启动时是否启动它；参见 `yerd service set-autostart`）：

```toml
[services.redis]
version = "8"
port = 6379
enabled = true
```

通常不需要手动编辑这些内容，请通过 CLI（或[桌面应用](./desktop-app)）操作，它们会让配置与正在运行的进程保持同步。你自己的引擎指令与之并列，放在 `[services.<id>.overrides]` 子表中；参见下文的[服务配置覆盖项](#service-configuration-overrides)。

### 开机自动启动 {#auto-start-on-boot}

守护进程启动时，会自动启动**所有开启了自动启动（`enabled`）的服务**（在后台进行，因此数据库冷启动再慢也不会拖延代理或 DNS）。只要 Yerd 为某个引擎保存了设置（添加或安装它、首次启动它，或更改端口或覆盖项），它的自动启动就默认开启，除非你是用 `yerd service add --autostart off` 添加的。站点专用的应用服务器在添加时默认关闭自动启动，但如果某个服务器还没有已保存的条目，首次启动它（或保存任何其他设置）会开启自动启动。`stop` 不会改变这一设置：停止的服务只有在自动启动开启时，才会在守护进程下次启动时恢复运行。要让某个服务保持关闭，请运行 `yerd service set-autostart <id> off`。

::: tip MySQL 和 MariaDB 共用 3306 端口
同一时间只有一个能监听 `3306`。如果两者都已安装，先绑定端口的那个胜出，另一个会记录一条非致命的“port in use”日志并保持停止。请只运行一个 SQL 引擎，或者为其中一个设置不同的 `port`。
:::

## 服务配置覆盖项 {#service-configuration-overrides}

Yerd 掌管每个基于配置文件的引擎的配置文件，并**在每次启动时重新生成它**，正是这一点让端口、数据目录、套接字、日志路径以及仅限本地回环的绑定与 Yerd 的其他部分保持一致。代价曾经是：你手动加入该文件的任何指令，都会在服务下次启动时消失。

现在不会了。每个带配置文件的引擎现在都会从旁边的 `conf.d/` 目录中额外读取两个文件，并且两者都在 Yerd 自己的设置**之后**读取：

```text
<state>/services/mysql/
├─ mysql.conf                # generated by Yerd on every start - don't edit
└─ conf.d/
   ├─ 10-yerd.cnf            # your `yerd service set` overrides - regenerated on every start
   └─ 50-local.cnf           # yours - created once, never rewritten
```

`<state>` 在 macOS 上是 `~/Library/Application Support/io.yerd.Yerd`，在 Linux 上是 `~/.local/state/yerd`。MySQL/MariaDB 的扩展名是 `.cnf`，ClickHouse 的是 `.xml`，Elasticsearch 的是 `.yml`，PostgreSQL 和 Redis 的扩展名是 `.conf`，因为 MySQL 的 include 指令只读取 `*.cnf`。

生成的配置以引擎自己的原生 include 结尾：MySQL/MariaDB 用 `!includedir`，PostgreSQL 用 `include_dir`，而 Redis/Valkey 没有目录形式，所以用两行显式的 `include` 按顺序指定这两个文件。这些方式都会最后读取它们的文件，并按名称顺序读取，优先级正是由此而来。ClickHouse 不需要 include 行：它会自行按名称顺序合并其配置旁边的所有 `conf.d/*.xml`。Elasticsearch 根本没有 include 指令，因此 Yerd 会把这两个文件复制到它生成的 `elasticsearch.yml` 中，放在它自己的设置之后（参见 [Elasticsearch](#elasticsearch-overrides)）。

**优先级**：`50-local` 高于 `10-yerd`，`10-yerd` 又高于 Yerd 自己的默认值。Elasticsearch 是例外：设置出现两次时它会拒绝启动，因此一个设置只应出现在这两个文件之一中（参见 [Elasticsearch](#elasticsearch-overrides)）。

::: info 哪些引擎支持此功能
`mysql`、`mariadb`、`postgres`、`redis`、`clickhouse` 和 `elasticsearch`（ClickHouse 只接受顶层服务器设置；参见 [ClickHouse](#clickhouse-overrides)；Elasticsearch 请参见 [Elasticsearch](#elasticsearch-overrides)）。Meilisearch、MongoDB 和 S3（versitygw）通过命令行参数和环境变量而不是配置文件获取设置，因此它们会以 `does not support configuration overrides` 拒绝（Reverb 等站点专用的应用服务器也一样）。在桌面应用中，它们根本不会显示**配置覆盖项**卡片。
:::

### 设置覆盖项 {#setting-an-override}

最常见的情况是让设置与你的应用实际连接的生产环境 MySQL 服务器保持一致：

```sh
yerd service set mysql max_allowed_packet 256M
yerd service set mysql max_connections 500
yerd service set mysql sql_mode STRICT_TRANS_TABLES,NO_ZERO_DATE

yerd service overrides mysql
#   max_allowed_packet = 256M
#   max_connections = 500
#   sql_mode = STRICT_TRANS_TABLES,NO_ZERO_DATE

yerd service restart mysql
```

`yerd service unset mysql sql_mode` 可以再次删除某个覆盖项。每个覆盖项都存储在 `yerd.toml` 中（因此在重启、升级和 `change-version` 后都会保留），并在每次启动时写入 `10-yerd.cnf`。桌面应用在服务详情面板的**配置覆盖项**卡片中提供同样的功能。

::: warning 重启后生效
设置覆盖项从不会重启任何东西，这与 `yerd service set-port` 完全一样。引擎会在下次启动时应用它；准备好后请运行 `yerd service restart <service>`。
:::

### 应该编辑哪个文件？ {#which-file-should-i-edit}

| 你想要的 | 放在哪里 |
|---|---|
| 一个有名称和值的指令，例如 `max_connections`、`maxmemory`、`work_mem` | `yerd service set`，它会写入 `10-yerd.<ext>` |
| 注释、分组的段落、较长的配置块，或任何你想保持自己格式的内容 | 用你的编辑器写入 `conf.d/50-local.<ext>` |
| 端口、数据目录、套接字、pid 文件、日志路径或本地回环绑定 | 哪里都不放：这些由 Yerd 管理（端口请用 `yerd service set-port`） |

`50-local.<ext>` 只创建一次，内容是一个全部由注释组成、说明规则的模板，并且**永远不会被改写**：它属于你，所以你放进去的内容在每次重启后都会保留。它最后被读取，因此也会覆盖通过 `yerd service set` 设置的任何内容。如果你删除它，Yerd 会在下次启动时重新创建这个模板。

由 Yerd 自己管理的指令，在你通过 `yerd service set` 或桌面应用设置时会被拒绝，并附带一条提示，指出真正负责它的命令：

```sh
yerd service set mysql port 3307
# error: port is managed by Yerd: the port is managed with `yerd service set-port <service>`
```

这项检查在所有引擎中都忽略字母大小写，对于 MySQL/MariaDB 还把 `-` 和 `_` 视为相同，因此 `Bind_Address` 和 `bind-address` 一样会被拦下：引擎本身就是这么宽松的，而一条漏网的覆盖项可能会解除仅限本地回环的绑定。

`50-local.<ext>` 则是另一回事。Yerd 从不改写这个文件，引擎直接读取它，所以没有任何东西能*拒绝*你放进去的内容：其中的保留指令确实会生效。`yerd doctor` 是安全网，它会报告每一条这样的指令，并附上文件、行号和同样的提示：

```sh
yerd doctor
# ⚠ Service override needs attention
#     …/services/mysql/conf.d/50-local.cnf line 20: bind-address - this directive
#     is managed by Yerd: Yerd pins this service to loopback
```

手动编辑后请运行它。这只是警告，而不是阻止，所以解除本地回环绑定的指令会一直生效，直到你删除它并重启。

::: tip 有些指令会累加而不是替换
“最后一个生效”适用于普通的标量指令。有少数指令是累加的：MySQL 的 `plugin-load-add` 以及 Redis 的 `save` / `client-output-buffer-limit` 会**追加**到 Yerd 的值上，而不是替换它。另外在 PostgreSQL 中，`ALTER SYSTEM` 写入的任何内容都会进入 `postgresql.auto.conf`，它在所有 include 之后读取，因此优先级高于这两个文件。`50-local.<ext>` 中的模板注释会针对你正在查看的引擎重复这一注意事项。
:::

### 指令写错时 {#getting-a-directive-wrong}

Yerd 会检查名称和值的**格式**：名称以字母或 `_` 开头，只使用字母、数字、`.`、`_`、`-`；值不包含控制字符、`;` 或 `#`，并且小于 512 字节。它不检查含义：Yerd 没有一张涵盖所有引擎全部指令的表，所以引擎不认识的、格式正确的指令会在这里被接受，在引擎那里被拒绝。

大多数引擎遇到未知选项时根本无法启动，并且会在解析文件时报告这一点。因此，如果设置覆盖项后重启失败，错误信息会附带引擎自身日志的尾部，以及手动编辑文件的路径：

```sh
yerd service restart mysql
# error: mysql crashed repeatedly (last exit: exit status 1)
# last lines of the service log:
# [ERROR] [MY-000067] unknown variable 'max_allowd_packet=256M'
# check ~/Library/Application Support/io.yerd.Yerd/services/mysql/conf.d/50-local.cnf and `yerd service logs mysql`
```

错误信息总是会指出手动编辑文件，因为 Yerd 无法替你检查那个文件。如果出问题的那一行其实来自 `yerd service set`，`yerd service overrides mysql` 会列出已设置的内容；用 `yerd service unset` 删除它，然后再次重启。

`yerd doctor` 还会读取每个支持覆盖项的引擎的 `50-local.<ext>`，对每一行指定了 Yerd 管理的指令或根本不是指令的内容发出警告，并附上文件和行号。它从不编辑这个文件：那个文件属于你，这正是它存在的意义。

## MongoDB {#mongodb}

`mongodb` 服务在 `127.0.0.1:27017` 上运行 **MongoDB Community Server**，并把 `mongosh` shell 放进你的 PATH。

```sh
yerd service available               # MongoDB's current patch of each release line
yerd service install mongodb 8.0.38  # download, verify, install and start
mongosh                              # connects to Yerd's instance
```

::: info 许可：SSPL，从 MongoDB 下载
MongoDB Community Server 由 MongoDB, Inc. 依据 [Server Side Public License（SSPL）](https://www.mongodb.com/legal/licensing/server-side-public-license)授权。Yerd 不为它托管或再分发任何内容：每次安装都会通过 Yerd 的[出站代理](./corporate-networks)设置，直接从 MongoDB 的服务器（服务器从 `fastdl.mongodb.org`，`mongosh` 从 `downloads.mongodb.com`）下载 MongoDB 官方未经修改的归档，并在解压前根据 MongoDB 发布的 SHA-256 逐一校验。如果最新的 `mongosh` 未通过校验（MongoDB 的下载源以前就为新版本列出过错误的摘要），Yerd 会改为尝试最多两个更旧的 `mongosh` 版本，而不是跳过校验；服务器归档未通过校验则会中止安装。安装 MongoDB 时会显示一行说明：CLI 会在 `install`、`change-version` 和 `add` 时打印它，桌面应用会在**添加服务**对话框中显示它，`yerd init` 会把它加入应用输出中。
:::

<ThemedImage light="/images/services-add-mongodb-light.webp" dark="/images/services-add-mongodb-dark.webp" alt="“添加服务”对话框，选中了 MongoDB，版本 8.0.38，端口 27017，开启了“随 Yerd 启动”，下方是 SSPL 许可说明" />

### 版本 {#versions}

版本列表来自 MongoDB 的下载源，其中只列出**每个版本系列的当前补丁版本**（例如 `8.0.38`、`7.0.48`）。一旦 MongoDB 发布了 `8.0.39`，就无法再新装 `8.0.38`。你已有的副本会继续运行，并且仍然满足与之匹配的 `.yerd.toml` 固定版本，因为已安装的版本会先于下载源被检查。在 CLI 中，`install`、`change-version` 和 `add` 接受来自 `yerd service available` 的确切版本号；`8` 这样的前缀在那里不会被解析。在 [`.yerd.toml`](./project-file) 中则应固定一个前缀：

```toml
[services]
mongodb = "8"   # or "8.0"
```

当没有安装任何匹配的版本时，它会解析为下载源提供的最新匹配版本。没有适用于你的平台的构建的版本系列不会列出（例如，下载源中的 MongoDB 6.0 没有 macOS 构建）。

### Yerd 选择哪个构建 {#which-build-yerd-picks}

- **macOS**：适用于你的 Mac 的 `arm64` 或 `x86_64` 构建。
- **Linux**：Yerd 读取 `/etc/os-release`，如果下载源中有适用于你的发行版及其版本的 MongoDB 构建，就使用它：Ubuntu、Debian、RHEL 及其重构版（CentOS、Rocky、AlmaLinux、Oracle Linux）、Amazon Linux 和 SUSE。对于 RHEL 系主机，它会选择不高于你的次版本的最接近的 `rhel` 构建。如果适用于你的主版本的所有 `rhel` 构建都比你的次版本新（例如在 RHEL 9.1 主机上只有 `rhel93`），它会选择该主版本中最低的那个，而这个构建可能需要比你现有的更新的系统库。在没有专属构建的 Ubuntu 22.04 及更高版本和 Debian 12 及更高版本上、在 Linux Mint 等衍生发行版上，以及任何其他发行版（Arch、Fedora 等）上，它会回退到 **Ubuntu 22.04 构建**，或者该版本系列提供的、比它新的最旧的 Ubuntu 构建。
- **无回退**：RHEL 及其重构版、Amazon Linux、SUSE、22.04 之前的 Ubuntu 和 12 之前的 Debian 永远不会获得 Ubuntu 构建，因为它需要比这些系统自带的更新的 glibc 和 OpenSSL 3。MongoDB 没有为你的发行版版本构建的版本系列，干脆不会提供。

::: warning Ubuntu 回退构建需要 OpenSSL 3 和 libcurl
MongoDB 的 Linux 构建会链接系统的 OpenSSL 和 libcurl。Ubuntu 回退构建需要安装 **OpenSSL 3**（`libssl.so.3`）和 **libcurl**。如果缺少它们，安装会成功，但 `mongod` 无法启动，`yerd service logs mongodb` 会显示加载器错误。
:::

MongoDB 自身的硬件要求同样适用：MongoDB 5.0 及更高版本在 x86_64 上需要支持 AVX 的 CPU，在 aarch64 上需要 ARMv8.2-A（Raspberry Pi 4 无法运行它）。

在 Linux 上，shell 使用独立的 `mongosh` 构建，因此无论选中的是哪个服务器构建都能运行。

### 数据与版本更改 {#data-and-version-changes}

数据按版本系列各存放在一个目录中（`<data>/services/mongodb/` 下的 `data-8.0`、`data-8.2`、`data-7.0` 等），因为 MongoDB 的数据目录与其版本系列绑定。切换到另一个版本系列（无论更新还是更旧）时，会使用该版本系列自己的数据目录，除非你以前运行过这个版本系列，否则它是空的；旧版本系列的数据保留在磁盘上，切换回那个版本系列时就会回来，CLI 和桌面应用在你切换时都会提示这一点。Yerd 不会在版本系列之间迁移数据，也不会改动 `featureCompatibilityVersion`；请使用 `mongodump` 和 `mongorestore`（MongoDB Database Tools，需另行安装）迁移数据。同一版本系列中更新的补丁版本会保留数据。

`yerd service uninstall mongodb <version>` 会保留数据目录；`--purge` 会删除该版本系列的数据目录，但如果同一版本系列的另一个已安装版本仍在使用它，则会拒绝清除，不会移除任何内容。

MongoDB 没有 SQL 数据库，因此 `yerd db` 命令和桌面应用的**数据库**卡片不适用于它：MongoDB 会在你首次写入某个数据库时创建它。它没有身份验证；与其他所有引擎一样，`mongod` 只绑定到 `127.0.0.1`。

### 连接 Laravel 应用 {#connect-a-laravel-app-1}

Laravel 通过 [`mongodb/laravel-mongodb`](https://www.mongodb.com/docs/drivers/php/laravel-mongodb/) 包与 MongoDB 通信，该包需要 `mongodb` PHP 扩展。Yerd 不内置这个扩展：请构建或安装 `mongodb.so`（例如通过 PECL），并用 [`yerd php ext add`](./php-versions#custom-extensions) 把它加载到某个 PHP 版本中：

```sh
yerd php ext add 8.4 /path/to/mongodb.so
composer require mongodb/laravel-mongodb
```

Laravel 默认的 `config/database.php` 中没有 `mongodb` 连接，因此请添加一个读取下面两个变量的连接：

```php
'connections' => [
    // ...
    'mongodb' => [
        'driver' => 'mongodb',
        'dsn' => env('MONGODB_URI', 'mongodb://127.0.0.1:27017'),
        'database' => env('MONGODB_DATABASE', 'laravel'),
    ],
],
```

然后让 Laravel 指向 Yerd 的实例（桌面应用的**连接 Laravel 应用**卡片会显示这个配置块，并填入你的端口）：

```ini
DB_CONNECTION=mongodb
MONGODB_URI=mongodb://127.0.0.1:27017
MONGODB_DATABASE=your_database
```

<ThemedImage light="/images/services-mongodb-light.webp" dark="/images/services-mongodb-dark.webp" alt="服务页面中选中了 MongoDB 8.0.38，其详情面板显示地址 127.0.0.1:27017，以及带有 laravel-mongodb .env 配置块的连接卡片" />

## ClickHouse {#clickhouse}

`clickhouse` 服务在 `127.0.0.1` 上运行 **ClickHouse** 服务器，这是一个用于分析的列式数据库：它的 HTTP 接口使用 `8123` 端口，原生协议使用 `9000` 端口。安装会把 `clickhouse-client` 放进你的 PATH。

```sh
yerd service available                     # every LTS line plus the newest stable line
yerd service install clickhouse 26.8.78.4  # download, verify, install and start
clickhouse-client --query 'SELECT version()'
```

::: info 从 ClickHouse 的 GitHub 发行版下载
Yerd 不为 ClickHouse 托管任何内容。每次安装都会通过 Yerd 的[出站代理](./corporate-networks)设置，直接从 ClickHouse 的 GitHub 发行版下载其官方未经修改的构建（版本列表来自 `api.github.com`，下载来自 `github.com` 和 `release-assets.githubusercontent.com`），并在安装前根据 GitHub 为其发布的 SHA-256 摘要进行校验。未通过校验的构建会中止安装。
:::

### 版本 {#clickhouse-versions}

版本列表提供**所有 LTS 版本系列加上最新的稳定版本系列**，每个系列都是其最新补丁（例如 `26.3` 和 `26.8` LTS，以及 `26.12` 稳定版）。Yerd 从 ClickHouse 的 GitHub 发行版的第一页读取这份列表，并缓存 15 分钟。GitHub 允许同一网络每小时发出 60 次未经身份验证的请求；额度用完时，Yerd 会继续显示上次缓存的列表（即使已超过 15 分钟），只有在没有缓存列表时才会提示已达到限制。第一页大约涵盖最近几周的发行版，因此在这段时间内没有新补丁的版本系列会从列表中消失，直到它发布下一个补丁。你已有的版本会继续运行，其数据也不会受影响。

在 CLI 中，`install`、`change-version` 和 `add` 接受来自 `yerd service available` 的确切版本号。在 [`.yerd.toml`](./project-file) 中则应固定一个版本系列：

```toml
[services]
clickhouse = "26.8"
```

每个已安装的版本在 macOS 上约占 **770 MB**，在 Linux 上约占 **550 MB**。在 macOS 上，下载的二进制文件会在首次运行时自行解压，因此 Yerd 会在安装期间运行它一次，安装过程中会短暂需要约 **1.7 GB** 空间。

### 端口 {#clickhouse-ports}

ClickHouse 监听两个本地回环端口，每个端口都是独立的设置：

- **HTTP**（`8123`）：服务的端口，用 `yerd service set-port clickhouse <port>` 更改。Laravel 应用和大多数 HTTP 客户端库使用这个端口。
- **原生**（`9000`）：`clickhouse-client` 和 `yerd db` 命令使用的端口，用 `yerd service set-port clickhouse <port> --native` 更改。它以 `secondary_port` 的形式存储在[配置文件](../reference/configuration#services-id)中。

添加 ClickHouse 时，如果 `9000` 已被占用，Yerd 会改为选择下一个可用端口，与 HTTP 端口的处理方式相同。在桌面应用中，**编辑端口**会同时显示这两个端口。与任何端口更改一样，新端口在下次启动时生效。`yerd services` 会把两个端口显示为 `8123/9000`。ClickHouse 的 MySQL 和 PostgreSQL 线路协议端口永远不会打开。

### 数据与版本更改 {#clickhouse-data}

数据按版本系列各存放在一个目录中（`<data>/services/clickhouse/` 下的 `data-26.3`、`data-26.8` 等）。切换到另一个版本系列（无论更新还是更旧）时，会使用该版本系列自己的数据目录，除非你以前运行过这个版本系列，否则它是空的；旧版本系列的数据保留在磁盘上，切换回那个版本系列时就会回来。Yerd 不会在版本系列之间迁移数据。同一版本系列中更新的补丁版本会保留数据。

`yerd service uninstall clickhouse <version>` 会保留数据目录；`--purge` 会删除该版本系列的数据目录。

### 内存 {#clickhouse-memory}

ClickHouse 默认按服务器的规格来分配自身资源，因此 Yerd 为笔记本电脑设置了上限：

| 设置 | Yerd 的默认值 |
|---|---|
| `max_server_memory_usage` | 2 GiB（`2147483648`） |
| `mark_cache_size` | 256 MiB（`268435456`） |
| `index_mark_cache_size` | 64 MiB（`67108864`） |
| `uncompressed_cache_size` | 16 MiB（`16777216`） |

要给它更多空间，请以字节为单位设置一个值，然后重启：

```sh
yerd service set clickhouse max_server_memory_usage 4294967296
yerd service restart clickhouse
```

### 配置覆盖项 {#clickhouse-overrides}

ClickHouse 以 XML 形式接受[配置覆盖项](#service-configuration-overrides)：`yerd service set` 会渲染到 `conf.d/10-yerd.xml`，你自己的手动编辑则放在 `conf.d/50-local.xml` 中。ClickHouse 会在 Yerd 的配置之后，按这个顺序自行合并这两个文件。

`yerd service set` **只接受顶层服务器设置**，每个设置渲染为一个 `<name>value</name>` 元素。带点的名称会被拒绝：`logger.level`（以及 `logger` 下的任何其他设置）是因为日志由 Yerd 管理；其他的，例如 `merge_tree.parts_to_throw_insert`，则会附带一条提示，建议改为以嵌套 XML 的形式写入 `50-local.xml`：

```xml
<clickhouse>
    <merge_tree>
        <parts_to_throw_insert>500</parts_to_throw_insert>
    </merge_tree>
    <profiles>
        <default>
            <max_threads>2</max_threads>
        </default>
    </profiles>
</clickhouse>
```

查询级和用户级设置（`max_memory_usage`、`max_threads` 等）应像上面那样放在 `50-local.xml` 的 `<profiles><default>` 下：如果设置在顶层，ClickHouse 会拒绝启动。

以下顶层名称由 Yerd 管理，因此 `yerd service set` 会拒绝它们，`50-local.xml` 设置了其中之一时 `yerd doctor` 会发出警告：`http_port`、`tcp_port`、`https_port`、`tcp_port_secure`、`mysql_port`、`postgresql_port`、`interserver_http_port`、`interserver_https_port`、`grpc_port`、`prometheus`、`keeper_server`、`listen_host`、`interserver_listen_host`、`path`、`tmp_path`、`user_files_path`、`format_schema_path`、`logger`、`users`、`users_config`、`user_directories`、`include_from` 和 `backups`。`50-local.xml` 中的嵌套不平衡时，`yerd doctor` 也会发出警告。

### 数据库与备份 {#clickhouse-databases}

ClickHouse 无需设置用户或密码：Yerd 的实例有一个密码为空的 `default` 用户，只能从 `127.0.0.1` 访问。

::: warning 本机上的任何程序都能查询它
HTTP 端口（`8123`）绑定在 `127.0.0.1` 上，且 `default` 用户没有密码，因此本机的任何进程都能在上面执行查询。浏览器中打开的网页也能向它发送请求，因为 ClickHouse 接受普通 POST 请求体中的 SQL。不要载入无法承受丢失的生产数据或机密，不使用时请让 ClickHouse 保持停止。
:::

[`yerd db`](../reference/cli/db) 命令和桌面应用的**数据库**卡片可以列出、创建和删除 ClickHouse 数据库。`system`、`information_schema` 和 `INFORMATION_SCHEMA` 会被隐藏。`default` 会被列出，但不能被删除，也不能被恢复覆盖（你可以为它创建快照或备份它）。以 `__yerd_old` 结尾的名称保留给恢复使用，创建和恢复时会被拒绝；中断的恢复遗留下的 `<name>__yerd_old` 会像其他数据库一样列出，可以正常删除。

快照、备份到文件和从文件恢复都使用 ClickHouse 自己的 `BACKUP` 和 `RESTORE`，因此它们是 `.zip` 归档，而不是 SQL 转储：

```sh
yerd db snapshot create clickhouse app before-upgrade
yerd db backup clickhouse app ./app.zip
yerd db restore clickhouse app2 ./app.zip   # any Yerd archive restores under any name
```

与 SQL 引擎一样，恢复会先为数据库的当前状态保存一个快照，然后替换数据库。Yerd 会把现有数据库重命名为 `<name>__yerd_old`，用真实名称恢复归档，然后删除旧副本。如果 ClickHouse 拒绝该归档或恢复失败，Yerd 会删除不完整的副本，并把旧数据库改回原名。如果改回原名失败（例如又存在名为 `<name>` 的数据库），旧数据库会保留为 `<name>__yerd_old`，错误信息会指明它。恢复不会复用已存在的 `<name>`，因此在恢复创建它时已经以该名称存在的数据库不会被改动；但如果另一个客户端恰好在恢复失败与 Yerd 清理之间创建了 `<name>`，它仍可能被删除，所以在恢复期间不要创建 `<name>`。快照恢复（在桌面应用中或通过 `yerd db snapshot restore`）以任务形式运行，如果删除 `<name>__yerd_old` 失败，任务日志会给出警告。从文件恢复（桌面应用中的**从文件恢复…** 或 `yerd db restore`）没有任务日志：它仍会报告成功，失败只会出现在守护进程日志中，因此从文件恢复后，请在数据库列表中（或用 `yerd db list`）检查是否留下了 `<name>__yerd_old`。如果已经存在 `<name>__yerd_old`（被取消的恢复会在警告中指明它），下一次恢复 `<name>` 会在保存任何快照之前被拒绝；如果需要其中的数据，请先用 `yerd db backup` 备份它，然后用 `yerd db drop` 删除它，再重试恢复。引擎不支持重命名的数据库（例如 `Memory`）不能被恢复覆盖，也不会有任何改动。恢复只接受由 Yerd 自己的 ClickHouse 备份或快照生成的 `.zip` 归档：任何其他 zip（例如在 Yerd 之外创建的 ClickHouse `BACKUP`）都会在改动数据库之前被拒绝。没有 `.sql` 导入（`yerd db import` 会拒绝 ClickHouse），[Adminer](./tooling#adminer) 也不会打开 ClickHouse 数据库。

### 连接 Laravel 应用 {#clickhouse-laravel}

Laravel 没有内置的 ClickHouse 驱动，因此你需要通过自己选择的 ClickHouse 客户端包与它通信。桌面应用的**连接 Laravel 应用**卡片会显示一个用于 HTTP 接口的通用配置块，并填入你选择的数据库：

```ini
CLICKHOUSE_HOST=127.0.0.1
CLICKHOUSE_PORT=8123
CLICKHOUSE_USERNAME=default
CLICKHOUSE_PASSWORD=
CLICKHOUSE_DATABASE=default
```

请查阅你所用包的文档，确认它读取哪些变量名。

## Elasticsearch {#elasticsearch}

`elasticsearch` 服务在 `127.0.0.1:9200` 上以单节点集群的形式运行 **Elasticsearch**。可以用任何 Elasticsearch 客户端通过 `http://127.0.0.1:9200` 连接。Yerd 不会为你安装 Laravel Scout 驱动或 PHP 客户端，Elasticsearch 也没有可以放进你的 PATH 的命令行客户端。

```sh
yerd service available                        # the newest 9.x and the newest 8.19.x
yerd service install elasticsearch 9.6.0      # download, verify, install and start
curl -s http://127.0.0.1:9200/                # the node answers with its version
```

::: info 许可：Elastic License 2.0，从 Elastic 下载
Elasticsearch 由 Elasticsearch B.V. 依据 [Elastic License 2.0](https://www.elastic.co/licensing/elastic-license) 授权。Yerd 不为它托管或再分发任何内容：每次安装都会通过 Yerd 的[出站代理](./corporate-networks)设置，直接从 Elastic 的服务器（版本列表来自 `artifacts-api.elastic.co`，下载来自 `artifacts.elastic.co`）下载 Elastic 官方未经修改的 tarball，并在解压前根据 Elastic 在其旁边发布的 SHA-512 进行校验。未通过校验的 tarball 会中止安装。安装 Elasticsearch 时会显示一行说明：CLI 会在 `install`、`change-version`、`update` 和 `add` 时打印它，桌面应用会在**添加服务**对话框中显示它，`yerd init` 会把它加入应用输出中。
:::

### 版本 {#elasticsearch-versions}

版本列表提供**最新发布的 9.x 和最新发布的 8.19.x**。Yerd 读取 Elastic 的版本列表，并在提供每个候选版本之前检查它的下载是否确实已为你的平台发布，因此 Elastic 已宣布但尚未上传的版本会被跳过，改为提供它之前的那个版本。Elastic 只为 **Apple 芯片的 macOS** 以及 **x86_64 和 arm64 的 Linux** 发布构建；它已不再为 Intel Mac 发布构建，因此无法在 Intel Mac 上安装 Elasticsearch。

在 CLI 中，`install`、`change-version` 和 `add` 接受来自 `yerd service available` 的确切版本号。在 [`.yerd.toml`](./project-file) 中则应固定一个主版本或 8.19 版本系列：

```toml
[services]
elasticsearch = "9"   # or "8.19"
```

下载大小约为 **500-850 MB**，取决于版本和平台；每个已安装的版本约占 **950 MB**；安装期间 tarball 和解压后的副本会同时存在，因此需要短暂占用约 **1.8 GB** 的可用空间。

### 安全 {#elasticsearch-security}

::: danger 安全功能已关闭
Yerd 运行 Elasticsearch 时关闭了它的安全功能：纯 HTTP，没有密码也没有 TLS，只绑定到 `127.0.0.1`。本机上运行的任何程序都能读取和更改每一个索引。切勿把端口 `9200`（或传输端口）转发或暴露到网络上，也不要载入生产数据或机密。
:::

不支持重新开启安全功能：`yerd service set` 会拒绝所有 `xpack.security.` 设置，`50-local.yml` 设置了其中之一时 `yerd doctor` 会发出警告。

### 内存 {#elasticsearch-memory}

Elasticsearch 默认把 JVM 堆大小设为机器内存的一半，因此 Yerd 把它限制为 **1 GiB**（`-Xms1g` 和 `-Xmx1g`），实际占用的内存约为 **1.5 GB**。机器学习已关闭，因此不会启动额外的 ML 进程；GeoIP 数据库下载器也已关闭，因此 Elasticsearch 自身不会发起任何出站连接。

要给它更多堆内存，请在 Yerd 配置目录的 `jvm.options.d/`（`<state>/services/elasticsearch/config/jvm.options.d/`，其中 `<state>` 与[服务配置覆盖项](#service-configuration-overrides)中的相同）里，在 Yerd 的文件旁边添加你自己的文件，例如 `50-local.options`：

```text
-Xms2g
-Xmx2g
```

Elasticsearch 按名称顺序读取那里的文件，后读取的优先，因此 `50-local.options` 高于 Yerd 的 `10-yerd-heap.options`。重启即可生效：`yerd service restart elasticsearch`。Yerd 每次启动时只重写它自己的文件，从不改动你的文件。环境变量 `ES_JAVA_OPTS` 中的堆设置会被忽略。

### 数据与版本更改 {#elasticsearch-data}

数据按主版本各存放在一个目录中（`<data>/services/elasticsearch/` 下的 `data-8` 和 `data-9`）。更新的 9.x 补丁版本或次版本（例如从 9.5 到 9.6）会保留数据：`yerd service update elasticsearch` 会提供它。在 8.19 和 9.x 之间切换时，会使用另一个主版本自己的数据目录，除非你以前运行过那个主版本，否则它是空的；旧主版本的索引保留在磁盘上，切换回去时就会回来，桌面应用在你切换时会提示这一点。Elasticsearch 拒绝打开由更新版本写入的数据，因此 Yerd 会在停止或安装任何内容之前，拒绝改用同一主版本上更旧的版本（例如从 9.6.0 到 9.5.9）：请安装该主版本更新的补丁版本，或者改为切换到另一个主版本。

节点自己的日志和临时文件与它的配置一起放在状态目录中，从不放在安装目录内，`yerd service logs elasticsearch` 会显示节点日志。`yerd service uninstall elasticsearch <version>` 会保留数据目录；`--purge` 会删除该主版本的数据目录，清除最后一个已安装的版本时还会移除配置目录（连同其中的密钥库）和日志。

### 配置覆盖项 {#elasticsearch-overrides}

Elasticsearch 以 `elasticsearch.yml` 设置的形式接受[配置覆盖项](#service-configuration-overrides)。例如，要阻止 Elasticsearch 在笔记本电脑磁盘快满时把索引设为只读：

```sh
yerd service set elasticsearch cluster.routing.allocation.disk.threshold_enabled false
yerd service restart elasticsearch
```

`yerd service set` 会渲染到 `conf.d/10-yerd.yml`，每个设置一行 `name: "value"`，你自己的手动编辑则放在 `conf.d/50-local.yml` 中，那里也可以使用嵌套的 YAML 块。Elasticsearch 没有 include 指令，因此 Yerd 每次启动时都会把这两个文件复制到它生成的 `elasticsearch.yml` 中，放在它自己的设置之后。每个设置在 Yerd 的设置、`yerd service set` 和 `50-local.yml` 中只能出现一次：遇到重复的键时，Elasticsearch 会拒绝启动，服务日志会指出是哪一个。因此 `50-local.yml` 不会像对其他引擎那样覆盖 `yerd service set` 的值：要把某个设置移到 `50-local.yml` 中，请先用 `yerd service unset elasticsearch <name>` 删除它（或在桌面应用的**配置覆盖项**卡片中删除）。

以下设置由 Yerd 管理，因此 `yerd service set` 会拒绝它们，`50-local.yml` 设置了其中之一时 `yerd doctor` 会发出警告：`cluster.name`、`node.name`、`path.data`、`path.logs`、`network.host`、`network.bind_host`、`network.publish_host`、`http.host`、`http.bind_host`、`http.publish_host`、`transport.host`、`transport.bind_host`、`transport.publish_host`、`http.port`、`transport.port`、`discovery.type`、`discovery.seed_hosts`、`cluster.initial_master_nodes`、`xpack.ml.enabled`、`ingest.geoip.downloader.enabled`，`xpack.security.` 和 `transport.profiles.` 下的所有设置，以及这些名称的列表项形式，例如 `http.bind_host.0`。`yerd doctor` 逐行读取 `50-local.yml`，不会检查以嵌套 YAML 块形式写入的设置。

## PostgreSQL：基础构建与 PostGIS（`full`）构建 {#postgresql-base-and-postgis-full-builds}

PostgreSQL 提供**两种变体**，你通过版本标签来选择安装哪一种。`full` 是 PostGIS 变体，以 `<version>-full` 标签的形式附加在版本号后：

| 标签 | 包含的内容 | 压缩后大小 | 许可证 |
|---|---|---|---|
| `17` | 精简的基础构建。 | ≈ 6.5 MB | 100% PostgreSQL License（宽松许可） |
| `17-full` | 基础构建加上 **PostGIS** 及其地理空间技术栈。 | ≈ 60-64 MB | 受 GPL 约束（见下文） |

```sh
yerd service install postgres 17        # lean base
yerd service install postgres 17-full   # PostGIS build
```

两者都会作为不同的可安装版本出现在 `yerd service available` 和桌面应用的版本选择器中。每次安装时构建只下载一次，并会被缓存。

### 各构建包含的内容 {#what-each-build-bundles}

两种构建都自带标准的 contrib 扩展：`pg_stat_statements`、`pg_trgm`、`citext`、`unaccent`、`hstore`、`ltree`、`btree_gin`、`btree_gist`、`fuzzystrmatch`、`tablefunc`、`intarray`、`cube`、`earthdistance`、`postgres_fdw`、`dblink`、`pageinspect`、`amcheck`、`pgstattuple`、`pg_buffercache`，外加 **`pgvector`**（Linux 和 macOS）。

**`full`** 构建在此基础上增加了地理空间和加密技术栈：

- 带有栅格和拓扑功能的 **PostGIS**：`postgis`、`postgis_raster`、`postgis_topology`、`postgis_tiger_geocoder`、`address_standardizer`。
- `pgcrypto`、`uuid-ossp`、`sslinfo` 和 `xml2`。

### 基础构建与 `full` 共用一个数据目录，可自由切换 {#base-and-full-share-one-datadir-switch-between-them-freely}

`17` 和 `17-full` 是两个独立的*安装*，但**共用同一个数据目录**（Postgres 的数据目录与主版本绑定，而 `full` 变体对应同一个主版本）。因此你可以先安装基础构建并创建数据库，然后用 `yerd service change-version postgres 17-full` 切换过去（或切换回来），**而不会丢失数据**：数据库会随切换一起保留。

有一点需要注意：在运行 `full` 时创建的 PostGIS 对象，需要 PostGIS 的 `.so` 才能*使用*。基础构建仍然能基于共用的数据目录启动，你的普通表也没有问题，但涉及 PostGIS 类型或函数的查询只有在运行 `full` 时才能工作，所以请在开始使用 PostGIS 之前启用 `full`。

由于两种变体共用数据目录，只要另一种变体（或同一主版本的另一个版本）仍处于安装状态，`yerd service uninstall postgres <label> --purge` 就会被拒绝，因此它的数据库永远不会被意外删除。请先卸载另一个，或者不带 `--purge` 卸载以保留数据。

::: warning `full` 受 GPL 约束
基础构建始终是 **100% PostgreSQL License**（宽松许可）。`full` 构建捆绑了 GPL/LGPL 组件：**PostGIS** 采用 GPLv2，**GEOS** 采用 LGPL-2.1（PROJ、GDAL、json-c 和 protobuf-c 采用宽松许可）。只有在这些许可条款适合你的项目时，才安装 `full`。每个组件的许可声明都随下载的 tarball 一起提供（`LICENSE-postgis`、`LICENSE-geos`、`LICENSE-proj`、`LICENSE-gdal` 等）。
:::

备份和恢复没有变化：两种构建都自带相同的 `pg_dump` / `pg_restore` / `psql` 工具，所以 [`yerd db backup` / `restore`](../reference/cli/db) 的行为完全相同。使用了 PostGIS 对象的转储只能恢复到 `full` 目标中，因为这些对象需要 PostGIS 的 `.so`。

## Windows 与 Redis 许可 {#windows-and-redis-licensing}

[Windows 上的服务支持仍在路线图中](/developer/cross-platform)，与 Windows 平台的其他工作一同进行。在 macOS 和 Linux 上，所有引擎现在都能运行（前提是有适用于你的架构的已发布构建）。

## 另请参阅 {#see-also}

- [服务 CLI 参考](../reference/cli/services)、[数据库 CLI 参考](../reference/cli/db)和 [S3 CLI 参考](../reference/cli/s3)
- [PHP 版本](./php-versions)：服务共用的监管模式
- [配置参考](../reference/configuration)：`[services.<id>]` 表
- [yerd-services](/developer/crates/yerd-services) 和 [yerd-supervise](/developer/crates/yerd-supervise)：背后的 crate
