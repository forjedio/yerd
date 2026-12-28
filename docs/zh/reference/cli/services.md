# 服务 {#services}

Yerd 以原生的按用户进程安装和监管本地数据库、缓存、搜索和 S3 存储引擎，无需 Docker。每个服务都由一个简短的 `id` 标识：`redis`、`mysql`、`mariadb`、`postgres`、`mongodb`、`clickhouse`、`meilisearch`、`elasticsearch`、`versitygw`，或者按站点的 `reverb:<site>`（参见[实例](#instances)）。[服务与数据库指南](../../guide/services)深入介绍了其工作模型；本页是命令参考。要在 SQL 引擎*内部*创建和管理数据库，请参阅[数据库](./db)；要管理 S3 存储中的存储桶，请参阅 [S3 存储](./s3)。

::: info Redis 即 Valkey
`redis` 槽位由 **Valkey**（采用 BSD 许可证、协议兼容的分支）提供。它显示为 `Redis (Valkey)`，你的客户端不受影响。
:::

## 列出服务 {#listing}

| 命令 | 说明 |
| --- | --- |
| `yerd services` | 列出所有已知服务：已安装的版本、运行状态（运行中 / 已停止 / 失败）、端口（ClickHouse 以 `8123/9000` 的形式显示其 HTTP 端口和原生端口），以及是否承载数据库。 当已安装的发行系列发布了更新的补丁时，`UPDATE` 列会显示该版本，否则显示 `-`。 |
| `yerd service available` | 列出可从 Yerd 托管的发行源为你的平台安装的版本（MongoDB 的版本来自 MongoDB 自己的下载源，ClickHouse 的版本来自其 GitHub 发行版，Elasticsearch 的版本来自 Elastic 的下载源），并标记已安装的版本。 |

```sh
yerd services             # what's installed and running
yerd service available    # what you could install
```

## 安装与版本 {#installing-versioning}

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd service install <SVC> <VERSION>` | 下载并安装服务构建，然后启动并启用它。 | `yerd service install redis 8` |
| `yerd service change-version <SVC> <VERSION>` | 将已安装的服务切换到另一个版本。数据目录会保留，但跨 PostgreSQL 和 Elasticsearch 主版本以及 MongoDB 和 ClickHouse 发布线时除外：每个 PostgreSQL 或 Elasticsearch 主版本和每条 MongoDB 或 ClickHouse 发布线（`8.0`、`26.8`）都有自己的数据目录，因此新版本从空数据开始，旧数据目录保留在磁盘上，方便切换回去（MongoDB 切换跨越发布线时，CLI 会输出提示）。引擎无法打开由更新版本写入的数据，因此不要降级 MySQL、MariaDB 或 PostgreSQL；Yerd 会拒绝把 Elasticsearch 改为同一主版本上更旧的版本。 | `yerd service change-version postgres 16.2` |
| `yerd service update <SVC>` | 把已安装的服务切换到其发行系列的最新补丁，并保留数据。只有原本正在运行时才会重启；如果新补丁无法启动，会恢复之前的版本。它绝不会跨越发行系列，Meilisearch 也不会以这种方式更新。每 12 小时检查一次更新，且从不自动安装。参见[更新服务](../../guide/services#updating-a-service)。 | `yerd service update redis` |
| `yerd service uninstall <SVC> <VERSION> [--purge]` | 删除一个已安装的版本。加上 `--purge` 还会删除引擎存储的数据（破坏性操作）；如果另一个已安装版本仍在使用同一数据目录，清除会被拒绝，且不做任何更改。 | `yerd service uninstall mysql 8.4 --purge` |

```sh
yerd service install redis 8           # install + start + enable
yerd service change-version redis 8.1  # upgrade in place, keep data
yerd service update redis              # newest patch of the same line, keep data
yerd service uninstall redis 8         # remove binaries, keep data
yerd service uninstall redis 8 --purge # remove binaries AND data
```

::: warning `--purge` 会删除数据
不加 `--purge` 时，卸载会保留数据目录，之后重新安装即可从上次中断的地方继续。加上 `--purge` 后，引擎存储的数据会被删除，且无法撤销。对于 `versitygw`，`--purge` 还会删除生成的访问密钥，因此重新安装后会得到新的密钥。如果该服务的另一个已安装版本仍在使用同一数据目录，清除会被拒绝，且不做任何更改；请先卸载那个版本，或者不加 `--purge` 卸载。卸载引擎的最后一个已安装版本还会删除其设置（端口、自动启动、配置覆盖项），加上 `--purge` 时还会删除其日志和配置文件。
:::

::: info MongoDB 来自 MongoDB 官方，采用 SSPL
`mongodb` 直接从 MongoDB 的服务器安装 MongoDB Community Server；Yerd 不为它托管任何内容。`install`、`change-version`、`update` 和 `add --type mongodb` 会在下载前向 stderr 输出一行 SSPL 许可证声明（输出到 stderr，使 `--json` 输出保持干净）。每条发布线只有当前的补丁版本，并且 `install`、`change-version` 和 `add` 需要使用 `yerd service available` 中的确切版本（CLI 不会解析 `8` 这样的前缀）。要在项目中固定某条发布线，请在 `.yerd.toml` 的 `[services]` 表中写入 `mongodb = "8"`，它会解析为匹配的最新版本。安装还会把 `mongosh` 放到你的 PATH 中。Linux 上的构建选择及所需的系统库，请参阅 [MongoDB](../../guide/services#mongodb)。
:::

::: info ClickHouse 来自 ClickHouse 的 GitHub 发行版
`clickhouse` 直接从 ClickHouse 的 GitHub 发行版安装其官方未经修改的构建，并根据 GitHub 发布的 SHA-256 摘要进行校验；Yerd 不为它托管任何内容。`yerd service available` 提供所有 LTS 发布线加上最新的稳定发布线，每条都是最新补丁，列表缓存 15 分钟（GitHub 每小时允许 60 次未经身份验证的请求）。`install`、`change-version` 和 `add` 需要使用 `yerd service available` 中的确切版本；在项目中，请在 `.yerd.toml` 中写入 `clickhouse = "26.8"` 来固定一条发布线。它监听 HTTP 端口 `8123` 和原生端口 `9000`（用 `set-port --native` 更改原生端口），安装还会把 `clickhouse-client` 放到你的 PATH 中。内存默认值、覆盖项和备份请参阅 [ClickHouse](../../guide/services#clickhouse)。
:::

::: info Elasticsearch 来自 Elastic，采用 Elastic License 2.0
`elasticsearch` 直接从 Elastic 的服务器安装 Elastic 官方未经修改的 tarball，并根据 Elastic 在其旁边发布的 SHA-512 进行校验；Yerd 不为它托管任何内容。`install`、`change-version`、`update` 和 `add --type elasticsearch` 会在下载前向 stderr 打印一行 Elastic License 2.0 许可说明。`yerd service available` 提供最新发布的 9.x 和 8.19.x，且仅适用于 Apple 芯片的 macOS 以及 x86_64 和 arm64 的 Linux（Elastic 已不再为当前发行版发布 Intel Mac 构建）。`install`、`change-version` 和 `add` 需要使用确切版本；在项目中，请在 `.yerd.toml` 中写入 `elasticsearch = "9"` 或 `"8.19"` 来固定版本。它监听端口 `9200`，且安全功能已关闭（纯 HTTP，没有密码），因此切勿暴露该端口。堆内存、数据目录和覆盖项请参阅 [Elasticsearch](../../guide/services#elasticsearch)。
:::

::: info PostgreSQL 提供 `full`（PostGIS）变体
`postgres` 每个主版本发布两个构建：精简的基础版（`17`）和 PostGIS 版（`17-full`）。按标签安装其中任一个，例如 `yerd service install postgres 17-full`。两者是独立的安装，但**共享同一个数据目录**（固定到数字主版本），因此在两者之间 `change-version` 会保留你的数据库；扩展列表、共享数据目录的行为以及 `full` 的 GPL 许可立场，请参阅 [PostgreSQL：基础版和 PostGIS 版](../../guide/services#postgresql-base-and-postgis-full-builds)。
:::

## 生命周期 {#lifecycle}

| 命令 | 说明 |
| --- | --- |
| `yerd service start <SVC>` | 立即启动服务。 |
| `yerd service stop <SVC>` | 立即停止服务。自动启动设置不变，因此设为随 Yerd 启动的引擎会在守护进程下次启动时再次运行；`yerd service set-autostart <SVC> off` 可让它保持停止。 |
| `yerd service restart <SVC>` | 重启正在运行的服务。 |

```sh
yerd service start postgres
yerd service stop postgres
yerd service restart postgres
```

## 配置 {#configuration}

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd service set-port <SVC> <PORT> [--native]` | 设置服务监听的环回端口。在下次启动或重启时生效。`--native` 改为设置 ClickHouse 的原生协议端口，而不是其 HTTP 端口；其他服务都会拒绝该参数。 | `yerd service set-port clickhouse 9100 --native` |
| `yerd service set <SVC> <KEY> <VALUE>` | 为引擎设置一条自由格式的配置指令。在下次启动或重启时生效。 | `yerd service set mysql max_allowed_packet 256M` |
| `yerd service unset <SVC> <KEY>` | 删除 Yerd 正在覆盖的指令，使引擎自身的默认值重新生效。 | `yerd service unset mysql max_allowed_packet` |
| `yerd service overrides <SVC>` | 列出当前为服务设置的指令（没有时显示 `暂无配置覆盖项`）。 | `yerd service overrides mysql` |
| `yerd service logs <SVC> [--lines <N>]` | 输出服务日志的末尾内容。`--lines` 默认为 100。 | `yerd service logs mysql --lines 200` |

`set-port`、`set` / `unset` 和 `set-autostart` 需要先安装该引擎：对没有任何已安装版本的引擎，这些命令会被拒绝，并给出需要运行的 `yerd service install` 命令。

```sh
yerd service set-port redis 6380
yerd service set-port clickhouse 9100 --native  # ClickHouse's native port
yerd service logs mysql              # last 100 lines
yerd service logs mysql --lines 50
```

默认端口：Redis `6379`，MySQL / MariaDB `3306`（两者共用此端口，因此同一时间只能有一个在该端口上启用），PostgreSQL `5432`，MongoDB `27017`，ClickHouse `8123`（HTTP）和 `9000`（原生），Meilisearch `7700`，Elasticsearch `9200`。添加 ClickHouse 时，如果 `9000` 已被占用，Yerd 会为原生端口选择下一个空闲端口。

### 配置覆盖项 {#configuration-overrides}

`set` / `unset` / `overrides` 管理引擎*自身*配置文件的自由格式指令，就像 `yerd php ini` 为 PHP 版本所做的那样。Yerd 会将它们渲染到一个附加文件中，引擎在读取 Yerd 自己的设置之后再读取它，因此覆盖项优先：

```sh
yerd service set mysql max_allowed_packet 256M
yerd service set mysql sql_mode STRICT_TRANS_TABLES,NO_ZERO_DATE
yerd service overrides mysql
#   max_allowed_packet = 256M
#   sql_mode = STRICT_TRANS_TABLES,NO_ZERO_DATE
yerd service unset mysql sql_mode
yerd service restart mysql           # overrides apply on the next start
```

只有基于配置文件的引擎支持此功能：`mysql`、`mariadb`、`postgres`、`redis`、`clickhouse` 和 `elasticsearch`。ClickHouse 只接受顶层服务器设置，因此 `merge_tree.parts_to_throw_insert` 这样带点的名称会被拒绝，并提示改用 `conf.d/50-local.xml`（参见 [ClickHouse](../../guide/services#clickhouse-overrides)）。Elasticsearch 接受 `elasticsearch.yml` 设置，Yerd 会把它们复制到它生成的配置中（参见 [Elasticsearch](../../guide/services#elasticsearch-overrides)）。Meilisearch、MongoDB 和 Reverb 由命令行参数和环境变量驱动，因此会回复 `<service> 不支持配置覆盖项。`。

名称和值会在连接前于客户端进行**格式校验**（守护进程会再校验一次），但不做语义校验：引擎是否接受某条指令由引擎决定，错误的指令会在服务下次启动时暴露出来。Yerd 通过类型化途径管理的指令会被拒绝，并提示应使用的命令：端口（使用 `yerd service set-port`）、数据目录、套接字、pid 文件、日志（用 `yerd service logs` 查看）、MySQL/MariaDB 引导用的 `init-file`、环回绑定，以及引擎自身的 `include` 指令。检查在所有方言中都不区分大小写，对 MySQL/MariaDB 还将 `-` 和 `_` 视为相同，因此 `Bind_Address` 与 `bind-address` 一样会被拒绝。

::: warning 重启后才会生效
与 `set-port` 一样，设置覆盖项不会重启任何服务。准备好让它生效时，运行 `yerd service restart <SVC>`。如果引擎随后拒绝启动，错误信息会附带其自身日志的末尾内容，以及手动编辑文件的路径，请参阅[服务与数据库指南](../../guide/services#getting-a-directive-wrong)。
:::

Yerd 绝不能改动的手动编辑应写入服务的 `conf.d/50-local.<ext>` 文件，该文件只创建一次，永不重写。`yerd doctor` 会扫描它，并对保留的或格式错误的行发出警告。双文件模型请参阅[服务配置覆盖项](../../guide/services#service-configuration-overrides)，覆盖项的存储方式请参阅[配置参考](../configuration#services-id)。

## 实例 {#instances}

上面的命令通过服务的**通信 ID** 来指定服务。对于只会有一个实例的引擎，ID 就是类型本身（`mysql`、`redis`）。按站点的类型（目前是 Laravel Reverb）每个站点可以有一个实例，其 ID 带有站点名：`reverb:blog`。

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd service add --type <TYPE> [--site <SITE>] [--port <PORT>] [--version <VERSION>] [--autostart on\|off]` | 添加某个服务类型的新实例。 | `yerd service add --type reverb --site blog` |
| `yerd service remove <SVC> [--purge]` | 删除按站点的实例。加上 `--purge` 还会删除其存储的状态。 | `yerd service remove reverb:blog` |
| `yerd service set-autostart <SVC> on\|off` | 设置实例是否随 Yerd 启动。 | `yerd service set-autostart redis off` |
| `yerd service set-site <SVC> <SITE>` | 将按站点的实例重新关联到另一个站点。 | `yerd service set-site reverb:blog shop` |

```sh
yerd service add --type reverb --site blog     # reverb:blog, on the next free port
yerd service add --type postgres --version 17  # an engine instance, explicit version
yerd service set-autostart reverb:blog on
yerd service set-site reverb:blog shop         # becomes reverb:shop
yerd service remove reverb:blog --purge
```

- `--type` 是类型 ID（`redis`、`mysql`、`mariadb`、`postgres`、`mongodb`、`clickhouse`、`meilisearch`、`elasticsearch`、`versitygw`、`reverb`），而不是通信 ID。
- 对于按站点的类型，`--site` 是**必需的**，并且必须指定一个**已关联的 Laravel** 站点（带有 `artisan` 文件的站点）。实例使用该站点的 PHP 和文档根目录运行，因此 `--version` 对它不适用。
- 对于有版本的类型，`--version` 是必需的：`add` 会在这次调用中安装该版本。
- `--port` 默认为不低于该类型默认端口的下一个空闲环回端口。显式指定的端口如果已被另一个实例预留，会被拒绝。
- `--autostart` 的默认值因类型而异：引擎随 Yerd 启动，按站点的应用服务器不随 Yerd 启动。
- `remove` 用于按站点的实例。删除引擎的*已安装版本*请使用 [`yerd service uninstall`](#installing-versioning)。

## 另请参阅 {#see-also}

- [服务与数据库指南](../../guide/services)：监管模型和运行方式
- [数据库](./db)：在 SQL 引擎内部创建、删除和备份数据库
- [S3 存储](./s3)：管理 `versitygw` 中的存储桶
- [配置参考](../configuration)：`[services.<id>]` 配置表
- [yerd-services](/developer/crates/yerd-services)：这些命令背后的 crate
