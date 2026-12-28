# 数据库 {#databases}

`yerd db` 命令管理正在运行的 SQL 服务*内部*的数据库。它们适用于 SQL 引擎（`mysql`、`mariadb` 和 `postgres`），以及支持除 `import` 以外所有命令的 `clickhouse`（参见 [ClickHouse](#clickhouse)）。（Redis 是缓存，没有 SQL 数据库。）要安装、启动或停止引擎本身，参见[服务](./services)。

::: tip 引擎必须处于运行状态
每个 `yerd db` 命令都会连接到正在运行的服务器，因此必须先安装并启动目标服务（`yerd service start <svc>`）。数据库操作不需要提权：它们以无密码的本地开发超级用户身份，通过本地套接字或回环地址连接。
:::

## 命令 {#commands}

| 命令 | 说明 |
| --- | --- |
| `yerd db list <SVC>` | 列出服务中的数据库（会过滤掉系统数据库）。 |
| `yerd db create <SVC> <NAME>` | 创建新数据库。 |
| `yerd db drop <SVC> <NAME> [--yes]` | 删除数据库（不可撤销）。 |
| `yerd db backup <SVC> <NAME> <FILE>` | 把数据库导出为 `.sql` 文件；当 `<FILE>` 以 `.gz` 结尾时导出为 gzip 压缩文件。 |
| `yerd db restore <SVC> <NAME> <FILE> [--yes] [--no-snapshot]` | 用 `.sql` 或 `.sql.gz` 文件替换数据库：先为其当前状态保存快照，删除数据库，重新创建，再重放文件。 |
| `yerd db import <SVC> <NAME> <FILE>` | 把 `.sql` 或 `.sql.gz` 文件导入数据库；数据库不存在时会先创建。 |
| `yerd db snapshot create <SVC> <NAME> [SNAPSHOT_NAME]` | 为数据库创建 gzip 快照，可选择命名。 |
| `yerd db snapshot list <SVC> <NAME>` | 列出数据库的快照，最新的在前。 |
| `yerd db snapshot restore <SVC> <NAME> <ID> [--yes] [--no-snapshot]` | 用数据库的某个快照替换该数据库，并先为其当前状态保存快照。 |
| `yerd db snapshot delete <SVC> <NAME> <ID> [--yes]` | 删除一个快照。 |
| `yerd db snapshot keep <COUNT>` | 设置每个数据库保留多少个未命名快照。 |

```sh
yerd db create mysql my_app
yerd db list mysql
yerd db backup mysql my_app ./my_app.sql.gz
yerd db restore mysql my_app ./my_app.sql.gz
yerd db snapshot create mysql my_app before-upgrade
yerd db drop mysql my_app
```

`drop` 和 `snapshot delete` 无法撤销，因此与 `restore` 一样，它们会先请求确认：在终端中，它们会在 stderr 上提示，只有回答 `yes` 才会继续；没有终端时（脚本、CI），除非传入 `--yes`（`-y`），否则会拒绝执行。

## 数据库名称 {#database-names}

`create` 使用 Yerd 的可移植命名规则。守护进程会在构建 SQL 之前校验名称。新创建的名称必须：

- 非空，且最多 **63 个字符**（各引擎中最低的上限）；
- 以 ASCII 字母或下划线（`_`）开头；
- 只包含字母、数字和下划线。

对于 `drop`、`backup`、`restore`、`import` 和 `snapshot`，名称指向的通常是已经存在的数据库。这些操作会原样接受引擎认可的名称，包括空白字符、标点、Unicode、引号、反引号、句点和开头的连字符。只有空名称和包含 NUL 的名称会被拒绝。SQL 标识符会按各引擎的规则加引号并转义，备份和恢复的名称会作为单个进程参数直接传递，不经过 shell。当 `restore`、`import` 或 `snapshot restore` 需要创建尚不存在的数据库时，新名称必须符合上面的创建规则。

::: warning 系统数据库受保护
引擎内部的数据库（`mysql`、`information_schema`、`performance_schema`、`sys`、`postgres`、`template0`、`template1`，以及 ClickHouse 的 `system` 和 `information_schema` / `INFORMATION_SCHEMA`）会从 `db list` 中过滤掉，并且不能被删除、被恢复覆盖或被导入。ClickHouse 的 `default` 数据库会被列出，但同样不能被删除或被恢复覆盖。以 `__yerd_old` 结尾的 ClickHouse 名称保留给恢复使用，`create` 和 `restore` 会拒绝它们。
:::

## 备份与恢复 {#backup-restore}

`backup` 运行引擎的导出工具（`mysqldump`、`mariadb-dump` 或 `pg_dump`）并写出 SQL。输出以流的方式写入目标旁边的临时文件，再以原子方式重命名到位，因此导出失败绝不会截断已有文件。相对路径的 `<FILE>` 以当前目录为基准解析。

当 `<FILE>` 以 `.gz` 结尾时，导出内容会在写入时进行 gzip 压缩；其他文件名则得到普通 SQL。

`restore` 会**替换**数据库：先删除它，再重新创建一个空数据库，然后通过引擎的交互式客户端（`mysql`、`mariadb` 或 `psql`）重放文件。结果与文件内容完全一致。不存在的数据库会直接创建。以 `.gz` 结尾的源文件会即时解压；在删除任何内容之前，会先根据扩展名检查文件，并要求文件开头是 SQL 文本，因此命名错误、空的或二进制的文件会被拒绝，数据库不受影响。这项检查只是对文件开头的启发式判断：它能发现上述错误，但不能证明文件是有效的 SQL。文件后部的无效 SQL 仍会在数据库被删除后导致重放失败，此时错误信息会附带警告，提示数据库可能只恢复了一部分。

由于恢复具有破坏性，它会请求确认：

- 在终端中，它会提示（在 stderr 上，以保持 `--json` 输出干净），只有回答 `yes` 才会继续。
- 没有终端时（脚本、CI），除非传入 `--yes`（`-y`），否则会拒绝执行。

```sh
# round-trip a database
yerd db backup postgres shop ./shop-$(date +%F).sql.gz
yerd db restore postgres shop ./shop-2026-12-09.sql.gz --yes
```

在删除已有数据库之前，`restore` 会把它的当前状态保存为未命名的[快照](#snapshots)，因此用错文件进行的恢复可以通过 `yerd db snapshot restore` 撤销：它是 `yerd db snapshot list` 中最新的未命名快照，而且如果恢复在拍摄快照之后失败，错误信息会给出它的名称。如果无法拍摄快照，恢复会在删除任何内容之前停止，并说明没有做任何更改。不存在的数据库没有需要保存的内容，因此不会拍摄快照。传入 `--no-snapshot` 可以跳过快照，例如对于已经备份过的大型数据库。

删除并重新创建时，新数据库使用服务器的默认设置，因此与默认值不同的数据库级设置（MySQL 的默认字符集或排序规则、Postgres 的属主或编码）不会被保留。导出文件中的表级设置则会保留。

## 导入 {#import}

`import` 把 `.sql` 或 `.sql.gz` 文件加载到数据库中。Yerd 自身绝不会删除数据库：不存在的数据库会先被创建，已有的数据库则按原样导入。不过文件自身的语句仍会执行，因此其中包含的任何 `DROP` 或 `CREATE`（例如 mysqldump 的 `DROP TABLE IF EXISTS`）都会替换相应的表。

```sh
yerd db import mysql shop ./shop-from-production.sql.gz
```

导入以作业形式运行：它会打印进度（已读取的字节数和文件大小），并且可以用 Ctrl-C 取消（再按一次 Ctrl-C 会直接退出，不等待取消完成）。被取消或失败的导入可能会让数据库处于部分导入的状态。

## 快照 {#snapshots}

快照是由 Yerd 为你存储和跟踪的 gzip 压缩导出文件，因此可以在有风险的迁移之前保存数据库的状态，之后再回滚到该状态。

```sh
yerd db snapshot create mysql shop                  # unnamed
yerd db snapshot create mysql shop before-upgrade   # named
yerd db snapshot list mysql shop
yerd db snapshot restore mysql shop 20261209T143005123Z-before-upgrade
yerd db snapshot delete mysql shop 20261209T143005123Z
yerd db snapshot keep 20
```

- **ID**。快照的 ID 是精确到毫秒的 UTC 创建时间 `YYYYMMDDTHHMMSSmmmZ`，有名称时后接 `-<name>`。`snapshot list` 会显示 ID、名称、创建时间（UTC）和压缩后的大小。同一数据库在同一毫秒内的两个快照会被拒绝。
- **名称**。可选；1 到 64 个字符，由字母、数字、`-` 和 `_` 组成，以字母或数字开头。
- **存储**。快照存放在 Yerd 数据目录下的 `<data>/snapshots/<service>/<database>/<id>.sql.gz`（`<data>` 在 macOS 上是 `~/Library/Application Support/io.yerd.Yerd`，在 Linux 上是 `~/.local/share/yerd`）。只由小写字母、数字和 `_` 组成的数据库名称会原样用作文件夹名；其他名称则存储为 `x-` 加上其 UTF-8 字节的十六进制表示（`App` 变为 `x-417070`），如果这样会超过 255 字节，则存储为 `h-` 加上名称的十六进制 SHA-256。因此，仅大小写不同的名称在不区分大小写的磁盘上绝不会共用文件夹。这些目录仅你的用户可访问。删除数据库的最后一个快照后，该文件夹一旦变空也会被移除。残留的空数据库文件夹会在守护进程下次启动时被移除。每个文件都是普通的 gzip SQL 导出文件，因此也可以手动恢复（`gunzip -c <file> | mysql <db>`）。
- **保留**。每次 `snapshot create` 成功之后，以及恢复操作拍摄安全快照之后，该数据库中超出保留数量的最旧*未命名*快照会被删除。安全快照是未命名的，因此计入保留数量。命名快照绝不会被清理，正在恢复的快照也不会，即使它是最旧的。保留数量是一个全局设置，默认为 `10`，可以用 `yerd db snapshot keep <COUNT>`（1 或更大）或在桌面应用中设置，并存储为 [`db_snapshot_keep`](../configuration#db-snapshot-keep)。新值在下一次拍摄快照时生效。
- **恢复**。与 `yerd db restore` 的工作方式相同：先把当前状态保存为未命名快照（用 `--no-snapshot` 跳过），然后删除、重新创建数据库并重放，同样适用确认和 `--yes` 规则。不能用恢复覆盖系统数据库。不过可以为系统数据库拍摄快照。
- **作业**。`snapshot create` 和 `snapshot restore` 以作业形式运行，带有进度，可用 Ctrl-C 取消。被取消的创建不会留下文件。在保存安全快照期间被取消的恢复不会留下文件，数据库也不受影响；在之后阶段被取消或失败的恢复可能会让数据库处于部分恢复的状态，而快照本身不受影响，因此可以再次运行恢复。

在桌面应用中，打开“数据库”卡片上某个数据库的 `···` 菜单，选择 **快照…**，即可拍摄、恢复和删除快照，并更改保留数量。

## ClickHouse {#clickhouse}

ClickHouse 没有转储工具，因此它的快照、备份和恢复使用 ClickHouse 自己的 `BACKUP` 和 `RESTORE`，每个归档都是 `.zip` 文件，而不是 SQL：

```sh
yerd db create clickhouse app
yerd db list clickhouse                     # app and default
yerd db snapshot create clickhouse app before-upgrade
yerd db backup clickhouse app ./app.zip
yerd db restore clickhouse app2 ./app.zip   # restores under a new name
```

- **归档**。快照存储为 `<data>/snapshots/clickhouse/<database>/<id>.zip`。`backup` 写入一个 `.zip` 文件，`restore` 读取一个 `.zip` 文件。Yerd 写入的任何归档都可以恢复到任意数据库名称下，因此你可以把备份恢复为一个使用新名称的副本。不支持在 Yerd 之外创建的归档（例如用你自己的 `BACKUP` 语句创建的）。
- **恢复**会先为数据库的当前状态保存快照（确认、`--yes` 和 `--no-snapshot` 规则与 SQL 引擎相同），然后把数据库重命名为 `<name>__yerd_old`，用真实名称恢复归档，再删除旧副本。如果 ClickHouse 拒绝该归档或恢复失败，Yerd 会删除不完整的副本，并把旧数据库改回原名。如果改回原名失败（例如又存在名为 `<name>` 的数据库），旧数据库会保留为 `<name>__yerd_old`，错误信息会指明它。恢复不会复用已存在的 `<name>`，因此在恢复创建它时已经以该名称存在的数据库不会被改动；但如果另一个客户端恰好在恢复失败与 Yerd 清理之间创建了 `<name>`，它仍可能被删除，所以在恢复期间不要创建 `<name>`。快照恢复（在桌面应用中或通过 `yerd db snapshot restore`）以任务形式运行，如果删除 `<name>__yerd_old` 失败，任务日志会给出警告。从文件恢复（桌面应用中的**从文件恢复…** 或 `yerd db restore`）没有任务日志：它仍会报告成功，失败只会出现在守护进程日志中，因此从文件恢复后，请在数据库列表中（或用 `yerd db list`）检查是否留下了 `<name>__yerd_old`。已存在的 `<name>__yerd_old`（被取消的恢复会在警告中指明它）会让下一次恢复 `<name>` 在保存任何快照之前失败；如果需要其中的数据，请先对它执行 `backup`，然后执行 `drop`，再重试恢复。引擎不支持重命名的数据库（例如 `Memory`）不能被恢复覆盖；不会有任何改动。
- **`default`** 会被列出，你可以为它拍摄快照或备份它，但它不能被删除，也不能被恢复覆盖。`system`、`information_schema` 和 `INFORMATION_SCHEMA` 会被隐藏。以 `__yerd_old` 结尾的名称会被 `create` 和 `restore` 拒绝；遗留的此类数据库会被列出，可以删除。
- **不支持导入**。`import` 会被拒绝：ClickHouse 没有 `.sql` 转储。

参见服务指南中的 [ClickHouse](../../guide/services#clickhouse-databases)。

## 另请参阅 {#see-also}

- [服务](./services)：安装和监管引擎
- [服务与数据库指南](../../guide/services)：完整模型
- [yerd-services](/developer/crates/yerd-services)：`database.rs`，纯 SQL 管理边界
