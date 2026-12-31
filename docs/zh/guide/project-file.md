# 项目文件（.yerd.toml） {#project-file-yerd-toml}

项目根目录中的 `.yerd.toml` 描述 Yerd 应如何提供该项目：站点名称、PHP 版本、HTTPS、可选的 Node 版本、额外域名、响应头、路径代理规则、所需的服务以及预期的 PHP 扩展。提交这个文件后，队友只需两条命令即可获得一个可用的站点：

```sh
git clone git@github.com:acme/shop.git && cd shop
yerd init
```

`yerd init` 读取该文件，关联目录，在缺少时安装文件要求的 PHP 和 Node 版本，安装并启动所需服务，并在执行过程中逐项报告。再次运行不会改动任何已经一致的内容。

```toml
# Yerd project file. Commit it, then teammates run `yerd init`.
# Reference: https://yerd.app/reference/project-file

name = "acme"
php = "8.4"
secure = true
node = "22"
domains = ["*.acme", "admin.acme"]
extensions = ["imagick", "redis"]

[headers]
Access-Control-Allow-Origin = "*"

[proxy_rules]
"/app" = "http://127.0.0.1:3000"

[services]
mysql = "8.4"
redis = "*"
```

每个键都是可选的。各字段的含义、校验规则以及写入方式，请参阅 [`.yerd.toml` 参考](../reference/project-file)。

::: tip `.yerd.toml` 不是 `yerd.toml`
[`yerd.toml`](../reference/configuration) 是 Yerd 自己的按用户状态文件，归守护进程所有。`.yerd.toml`（带前导点）是提交在项目中的一个小文件。Yerd 只在你应用它时读取它，提供请求时从不参考它。
:::

## 创建项目文件 {#creating-one}

在没有 `.yerd.toml` 的项目目录中运行 `yerd init`。一个简短的向导会依次询问站点名称、PHP 版本、HTTPS、Node 版本、服务、额外域名和所需的 PHP 扩展，每一项都预先填入当前提供该目录的站点的设置（新站点则使用目录名和默认 PHP 版本）。随后它会显示将要写入的文件，并在写入前确认：

```text
$ yerd init
Site name [shop]:
PHP version [8.4]:
Serve over HTTPS? [y/N]: y
Node version (blank = not managed, `none` clears): 22
Services (comma list of engine[@version], e.g. mysql@8.4, redis): mysql@8.4, redis
Extra domains without the TLD (comma list, e.g. admin.acme, *.acme): admin.shop
Required PHP extensions (comma list, e.g. redis, imagick): redis

# Yerd project file. Commit it, then teammates run `yerd init`.
...
Write .yerd.toml and apply it? [Y/n]:
```

站点现有的响应头、路径代理规则和空闲超时会直接写入文件，不再询问。守护进程写入文件后会立即应用它。向导需要终端：没有终端时（或使用 `--json` 时），在没有项目文件的目录中运行 `yerd init` 会以用法错误退出。

如需不经任何提问、直接根据站点当前设置写入文件，请运行 `yerd init --export`，或使用桌面应用中的 **导出到 .yerd.toml**（见[下文](#sharing-your-changes)）。

## 应用项目文件 {#applying-one}

存在 `.yerd.toml` 时，`yerd init` 会应用它以及你的[本地更改](#local-changes)（如果有），并为每一项打印一行。它唯一会问的问题是是否运行文件中的 [`[[processes]]`](./site-processes#sharing-processes-with-your-team)，而且只在其中声明了你尚未批准的命令时才会询问：

```text
$ yerd init
Applying /Users/me/Code/shop/.yerd.toml
applied: linked shop
installed: PHP 8.4
applied: PHP 8.4
applied: HTTPS on
applied: domain admin.shop.test
installed: Node 22
applied: Node 22
installed: mysql 8.4.9
unchanged: redis *
unchanged: extension redis
done: 8 applied, 2 unchanged, 0 warning(s), 0 failed
```

每一行都以发生的操作开头：`applied:`、`installed:`、`started:`、`unchanged:`、`warning:` 或 `failed:`。该任务在守护进程中运行，因此桌面应用和 CLI 应用文件的方式完全相同。

应用过程依次执行以下操作：

1. **站点。** 尚未成为站点的目录会以 `name` 关联（没有 `name` 时使用目录名，与 `yerd link` 的规则相同）。已经关联的目录保留原有名称。名称与 `name` 不同的托管目录会以 `name` 关联；除非文件另有设置，它在托管时的 PHP 版本和 HTTPS 设置会沿用过来，手动设置的 Web 根目录也一样（否则关联后的站点会自动检测 Web 根目录）。
2. **PHP、HTTPS、域名、响应头和路径规则。** 每个声明的值都会设置到站点上。域名会追加你的 TLD，因此 `admin.acme` 会变成 `admin.acme.test`。如果站点已有相同前缀但上游不同的路径规则，该规则会改为指向新的上游。
3. **Node。** `node` 选择器成为站点保存的 Node 偏好。
4. **进程。** 每个 `[[processes]]` 条目都会添加到站点，或替换同名进程，然后站点的进程按文件中的顺序排列（你在本地添加的排在后面），并设置 `idle_timeout`。由于这些命令会在你的机器上运行，应用前会先完整显示每条命令并询问；请参阅[站点进程](./site-processes#sharing-processes-with-your-team)。
5. **服务。** 按需安装并启动每个服务。
6. **扩展。** 根据站点的 PHP 版本检查每个扩展。

应用只会**添加和更新**。文件中没有的内容不会被删除：你在本地添加的域名、响应头或路径规则都会保留。

### 安装 {#installs}

应用会安装文件需要而你尚未拥有的内容：PHP 版本、与 `node` 匹配的 Node 版本以及服务引擎。每次安装各占一行 `installed:`，并且只在你运行 `yerd init` 或从应用中应用文件时进行。旧版 PHP（8.2 之前）永远不会通过这种方式安装：该项会失败，并给出需要先运行的 `yerd install php <version> --legacy` 命令。

### 警告与失败 {#warnings-and-failures}

应用从不覆盖属于其他地方的设置。以下情况会以 `warning:` 行报告，任务仍然成功：

- 某个域名已由另一个站点提供（`...; skipped`）；
- 目录已以不同于 `name` 的名称关联；
- 某个服务只安装了声明范围之外的版本（附带用于切换版本的 `yerd service change-version` 命令）；
- 所需的扩展不可用（附带用于修复的 `yerd xdebug on` 或 `yerd php ext add` 命令）；
- `.nvmrc` 或 `.node-version` 固定了不同的 Node 版本。

`failed:` 行表示某一项无法应用，例如离线时下载失败，或旧版 PHP 版本尚未安装。其他项仍会执行，站点保持关联状态，任务最终以失败结束，并显示“有 N 项无法应用”。此时 `yerd init` 以 `1` 退出。解决问题后再次运行 `yerd init` 即可。

## 服务与版本前缀 {#services-and-version-prefixes}

服务的值是一个版本**前缀**，按段逐一比较：`"8.4"` 匹配 `8.4.9`，但不匹配 `8.40.1`；`"8"` 匹配任意 `8.x`；`"*"` 匹配任意版本。

- 已安装匹配的版本：如果它未在运行，就启动它。
- 未安装任何版本：安装并启动与前缀匹配的最新可用版本。
- 只安装了其他版本，或服务被设置为运行一个不匹配的版本：给出警告，不做任何切换。

可用的引擎有 `mysql`、`mariadb`、`postgres`、`mongodb`、`clickhouse`、`redis`、`meilisearch` 和 `elasticsearch`。对于 `mongodb`，请固定主版本或次版本（`mongodb = "8"`）：MongoDB 只提供每条发布线的当前补丁版本，因此下一个补丁发布后，就无法再全新安装完整的补丁版本。已经安装的匹配版本仍然满足固定要求，因为会先检查已安装的版本。对于 `clickhouse`，请固定一个发布线（`clickhouse = "26.8"`）：ClickHouse 只提供它所列出的每条发布线的最新补丁版本。对于 `elasticsearch`，请固定一个主版本或 8.19 发布线（`elasticsearch = "9"` 或 `"8.19"`）：Elasticsearch 只提供最新发布的 9.x 和 8.19.x。应用不会创建数据库；请使用 [`yerd db create`](../reference/cli/db)。

## 本地更改 {#local-changes}

`.yerd.toml` 保存团队共享的内容。项目一旦有了该文件，通过常用命令或在桌面应用中修改站点时，不会改动这个文件，而是把改动保存到它旁边的 `.yerd.local.toml`：

| 改动 | 在 `.yerd.local.toml` 中保存为 |
| --- | --- |
| `yerd use`、PHP 选择器 | `php` |
| `yerd secure` / `unsecure`、HTTPS 开关 | `secure` |
| `yerd domain add` / `remove` / `primary` / `reset` | `domains` |
| `yerd header set` / `remove` | `[headers]` |
| 针对路径规则的 `yerd proxy add` / `edit` / `remove` | `[proxy_rules]` |
| `yerd node use <v> --site`、`yerd node unset --site` | `node` |
| `yerd processes settings <SITE> --idle-timeout`、应用中的**停止前的空闲时长** | `idle_timeout` |

本地文件只属于你的机器。Yerd 不会修改你的 `.gitignore`，因此请自行将该文件添加进去，只需添加一次：

```txt
.yerd.local.toml
```

它只保存与 `.yerd.toml` 不同的内容，因此其余设置都会继续跟随已提交的文件。把某个值改回已提交的值，它就会从本地文件中移除。应用项目时（`yerd init`，或应用中的 **应用 .yerd.toml**）会读取这两个文件，重叠之处以本地文件为准。

Yerd 只会在已有 `.yerd.toml` 的目录中创建本地文件。将新域名设为主域名时，它会被添加到 `domains`（不会存储哪个域名是主域名）。对服务、扩展和进程的改动不会保存到任何一个文件中。

### 移除 {#removals}

当你移除 `.yerd.toml` 中声明的内容（例如某个域名或响应头）时，本地文件会把它列在 `[removed]` 下，这样再次应用项目时就不会恢复它。重新添加后，该条目会被清除。

移除条目只会阻止应用操作添加该项。应用操作从不从站点上去掉任何内容，因此你手动列在 `[removed]` 下的项，如果站点上已经存在，就会一直保留，直到你在站点上也将其移除。

### 分享你的更改 {#sharing-your-changes}

要把站点当前的设置变成团队的设置，请将其导出：在桌面应用中选择 **导出到 .yerd.toml**，或在项目目录中运行：

```sh
yerd init --export
```

导出会把设置写入 `.yerd.toml`，然后删除 `.yerd.local.toml`。如果无法删除本地文件，导出会报告错误，但 `.yerd.toml` 此时已经写入；可以放心地再次导出。

只有导出会删除本地文件。如果 `yerd init` 向导或[导入](./importing-from-other-tools)创建 `.yerd.toml` 时，目录中已经有本地文件，它会被保留，并且仍然优先于新文件。

::: warning 注释不会保留
Yerd 写入任一文件时都会重新生成整个文件：键按固定顺序排列，数组和表格经过排序，顶部是两行标题注释。导出会丢失你在 `.yerd.toml` 中自己添加的注释和格式；之后的本地更改会丢失 `.yerd.local.toml` 中的注释和格式。
:::

如果任一文件是符号链接、大于 64 KiB 或内容无效，`yerd init` 会拒绝应用项目，并且在你修复之前，之后对站点的更改都不会保存。所有键请参见[本地覆盖参考](../reference/project-file#local-overrides)。

## Node 优先级 {#node-precedence}

`node` 键设置站点**保存的 Node 偏好**，与 `yerd node use <version> --site` 设置的是同一项。Node 的常规顺序仍然适用：

1. 最近的 `.nvmrc` 或 `.node-version`，先查找当前目录，再逐级向上查找各父目录，直到项目目录为止（同一目录中两者都有时，`.nvmrc` 优先；离当前目录更近的文件优先于更上层的文件，无论它是哪一种），
2. 然后是保存的偏好（即 `node` 设置的值），
3. 最后是全局默认版本。

因此，指定了不同版本的 `.nvmrc` 会优先于 `node`；应用时会对此发出警告，向导也会在询问 Node 之前提到这一点。如果完全不想让 Yerd 管理该项目的 Node，请省略 `node`。请参阅 [Node.js](./node#per-site-versions)。

## 在桌面应用中 {#in-the-desktop-app}

- **关联已有文件夹** 会在你选择目录或输入其路径后立即查找 `.yerd.toml`。如果找到，它会显示 **此文件夹中有 .yerd.toml。**，以及默认开启的 **关联后应用此文件** 开关。此时站点名称取自文件，PHP 和 HTTPS 控件会隐藏；**关联站点** 会应用文件，并通过一条通知报告结果和警告数量。关闭该开关后，可以用你自己选择的名称关联目录，并使用默认 PHP 版本、关闭 HTTPS；PHP 和 HTTPS 控件仍然隐藏，之后对其中任何一项的更改都会保存到 `.yerd.local.toml`。无效的文件会在对话框中报告，你仍然可以正常关联。如果在查找完成前点击 **关联站点**，而查找随后找到了文件，则此时还不会关联任何内容：对话框会显示该文件，并等待你再次点击。
- 站点的 **···** 菜单中有 **应用 .yerd.toml**，用于应用站点目录中的文件（对托管站点很有用，因为它们从不经过关联对话框），还有 **导出到 .yerd.toml**，用于把站点当前的 PHP、HTTPS、域名、响应头、路径规则、Node 偏好和空闲超时写入文件，然后删除 `.yerd.local.toml`。站点遵循全局默认值时，不会写入空闲超时。导出会保留文件中的 `name`、`[services]`、`extensions` 和 `[[processes]]`，以及与保存的偏好相匹配的 `node` 选择器（因此安装了更新的 22.x 后，`node = "22"` 仍会保留）。它不会添加文件中尚未声明的进程。如果某个托管目录还以另一个名称关联过，文件归属于关联的站点：导出托管站点会被拒绝，并在错误中指明应改为导出的关联站点。

## 限制 {#limitations}

- **托管目录也会保留其托管名称。** 应用一个 `name` 与托管目录名称不同的文件时，目录会以 `name` 关联，但在你取消托管父目录或重命名该目录之前，托管主机名也仍然会路由到它。
- **不支持整域代理。** `[proxy_rules]` 涵盖站点上的路径规则，包括 Reverb 的情况；整域代理是不绑定到任何项目的全局名称，因此请使用 [`yerd proxy add`](../reference/cli/proxies) 添加。
- **扩展只做检查。** Xdebug、FFI 和自定义扩展作用于某个 PHP 版本上的所有站点，而且自定义扩展是某台机器上的一个路径，因此应用只会报告缺少的内容，从不更改它们。它能识别编译进 PHP 的扩展、已注册的自定义扩展、已开启的 Xdebug，以及捆绑的 pcov（仅限 CLI，请使用 `phpcover`）。
- **仅支持 Node。** Bun 在 Yerd 中是单一的全局工具，没有按站点的版本，因此无法声明。
- **不支持按站点的服务。** 站点的 Reverb 服务（`reverb:<site>`）和其他按站点的服务不属于该文件。
- **主域名**和被隐藏的默认域名不会在文件中体现。
- **拒绝符号链接。** 符号链接形式的 `.yerd.toml` 或 `.yerd.local.toml` 不会被读取、应用或重写。
- **注释会丢失。** Yerd 重写任一文件时，注释不会保留（见上文）。

## 另请参阅 {#see-also}

- [`.yerd.toml` 参考](../reference/project-file) - 所有字段和规则。
- [`yerd init`](../reference/cli/init) - 该命令及其输出和退出码。
- [站点](./sites) - 托管、关联和域名。
- [服务与数据库](./services) - 安装和运行引擎。
