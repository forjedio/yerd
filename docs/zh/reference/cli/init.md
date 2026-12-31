# Init {#init}

`yerd init` 应用当前目录的 [`.yerd.toml`](../project-file)，或者通过一个简短的向导创建该文件后再应用它。使用 `--export` 时，则会把站点当前的设置写入该文件。[项目文件指南](../../guide/project-file)介绍了工作流程；本页是命令参考。

## 命令 {#commands}

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd init` | 应用 `./.yerd.toml`；如果没有该文件，则运行向导创建它。 | `cd ~/code/shop && yerd init` |
| `yerd init --export` | 把站点当前的设置写入 `./.yerd.toml`，并删除 `./.yerd.local.toml`。 | `yerd init --export` |

```sh
# A teammate's clone: the file is committed, so this just applies it
git clone git@github.com:acme/shop.git && cd shop
yerd init

# Run it again at any time; anything already in place is "unchanged"
yerd init

# In CI or a script: apply and get one JSON object back
yerd --json init

# Share this machine's settings: write them to .yerd.toml, then commit it
yerd init --export
```

## `yerd init` {#yerd-init}

它始终作用于当前目录。由守护进程读取、写入并应用该文件，因此结果与在桌面应用中应用它相同。

### 存在 `.yerd.toml` 时 {#with-a-yerd-toml}

应用该文件，并在其上叠加这台机器在 `.yerd.local.toml` 中的[本地覆盖](../project-file#local-overrides)；重叠之处以本地文件为准。

先打印 `正在应用 <path>`，然后在守护进程应用每一项时各打印一行：

| 前缀 | 含义 |
| --- | --- |
| `已应用:` | 该项已按文件进行更改（包括 `已关联 <name>`）。 |
| `已安装:` | 安装了缺失的 PHP 版本、Node 版本或服务引擎。 |
| `已启动:` | 启动了一个已安装的服务。 |
| `保持原样:` | 该项已经与文件一致。 |
| `warning:` | 该项未被改动，例如另一个站点正在提供服务的域名（`...。已跳过`）、以其他版本安装的服务，或缺失的扩展。命令仍然成功。 |
| `failed:` | 该项无法应用，例如下载失败。其他项仍会继续执行。 |

最后一行是摘要，例如 `已完成：应用 3 项，保持原样 5 项，警告 1 条，失败 0 项`。任何 `failed:` 项都会让这次运行以 `yerd: 有 N 项无法应用` 结束，退出码为 `1`。许多行会附带修复它的命令，例如 `yerd install php 8.1 --legacy`、`yerd service change-version mysql <version>`、`yerd xdebug on 8.4` 或 `yerd php ext add 8.4 <path-to.so>`。

无效、是符号链接或超过 64 KiB 的 `.yerd.toml` 或 `.yerd.local.toml` 会在应用任何内容之前被拒绝，并给出原因（退出码 `1`）。

### 不存在 `.yerd.toml` 时 {#without-a-yerd-toml}

在终端中运行向导。每个问题都会在括号中显示默认值；按 Enter 保留它。默认值来自已在提供该文件夹的站点；如果是新站点，则来自文件夹名称和你的默认 PHP 版本。

| 问题 | 接受的输入 |
| --- | --- |
| `站点名称` | 站点名称；它会像托管文件夹的名称一样被规范化。 |
| `PHP 版本` | `major.minor`，例如 `8.4`。 |
| `通过 HTTPS 提供服务？` | `y` 或 `n`。 |
| ``Node 版本（留空表示不管理，输入 `none` 清除设置）`` | Node 选择器，例如 `22` 或 `lts/*`。留空保留默认值；`none` 让 Node 不受管理。 |
| `服务（用逗号分隔的 engine[@version] 列表，例如 mysql@8.4, redis）` | 引擎，可带版本前缀；不带版本表示任意版本（`*`）。 |
| `额外域名（省略顶级域名，用逗号分隔，例如 admin.acme, *.acme）` | 不带 `.test` 的域名、子域名和通配符；以你的 TLD 结尾的回答会被要求重新输入。 |
| `所需的 PHP 扩展（用逗号分隔，例如 redis, imagick）` | 模块名称。 |

对于每个列表，`none` 会清除预填的值。无效的回答会打印原因并重新提问。当文件夹中有 `.nvmrc` 或 `.node-version` 时，Node 问题之前会有一条提示，说明它优先于这里设置的版本。站点现有的响应头、路径代理规则和空闲超时会直接包含在内，不会提问。

然后向导会打印文件内容并询问 `写入并应用 .yerd.toml？ [Y/n]`。回答是会写入文件并按上文所述应用它。回答否会打印 `没有写入任何内容。` 并以 `1` 退出。

文件夹中已有的 `.yerd.local.toml` 会被保留，在向导或导入完成后，其中的覆盖仍然优先于新文件。

### 导入其他工具的设置 {#importing-another-tool-s-settings}

当文件夹中没有 `.yerd.toml`，但 Herd、Valet、Lerd、Flock 或 EnvKit 有它的设置时，`yerd init` 会在向导之前提供导入这些设置的选项。当有多个工具匹配时，它会先询问用哪一个。然后它会打印这些设置转换成的 `.yerd.toml` 以及不会被导入的设置，并询问 `导入这些设置？（选择否会启动向导）`。回答是会写入文件，并在询问它声明的进程之后按上文所述应用；回答否则运行向导。参见[从其他工具导入](../../guide/importing-from-other-tools)。

没有终端或使用 `--json` 时，它会打印 ``yerd: 当前目录没有 .yerd.toml，但此文件夹包含来自 <tools> 的设置。请在终端运行 `yerd init` 导入，或运行 `yerd migrate <工具>` 导入某个工具知道的所有站点。`` 并以 `2` 退出。

### 没有终端时 {#without-a-terminal}

向导需要交互式终端。当 stdin 不是终端或使用 `--json` 时，在没有 `.yerd.toml` 的文件夹中运行 `yerd init` 会向 stderr 打印 ``yerd: 当前目录没有 .yerd.toml。请在终端运行 `yerd init` 创建。`` 并以 `2` 退出（使用 `--json` 时，下面的失败对象也会打印到 stdout）。提前结束输入（Ctrl-D）会中止，不写入任何内容。

### 导出站点 {#exporting-a-site}

`yerd init --export` 会把当前目录所属站点的当前设置写入 `.yerd.toml`：PHP 版本、HTTPS、域名、响应头、路径规则、Node 偏好和空闲超时（站点没有自己的空闲超时时不写入）。如果没有该文件则创建它；如果已有文件，则保留其中的 `name`、`services`、`extensions` 和 `[[processes]]`。随后它会删除 `.yerd.local.toml`，不提出任何问题，并打印一行：

```text
$ yerd init --export
Exported the settings of shop to /Users/me/Code/shop/.yerd.toml
```

如果没有站点使用该文件夹，或任一文件被拒绝，则以 `1` 退出；这两种情况下都不会更改任何内容。如果 `.yerd.toml` 已写入但无法删除 `.yerd.local.toml`，它同样以 `1` 退出，并指明本地文件。可以放心地再次运行。

### JSON 输出 {#json-output}

`yerd --json init`（仅在已有文件时）运行期间不打印任何内容，作业结束时打印一个对象：

```json
{
  "state": "succeeded",
  "log": [
    "unchanged: site shop",
    "unchanged: PHP 8.4",
    "done: 0 applied, 2 unchanged, 0 warning(s), 0 failed"
  ],
  "error": null
}
```

`state` 为 `succeeded`、`failed` 或 `cancelled`；`error` 是作业的错误消息或 `null`。其他任何失败也只打印一个对象，其中 `state` 为 `failed`，`error` 中是原因，`log` 中是失败之前收到的所有行（如果应用从未开始则为空），然后以下面的退出码退出。这包括读取文件（无效的 `.yerd.toml`，或不存在的文件夹）、守护进程未运行或连接中断、文件夹中没有 `.yerd.toml`，以及守护进程拒绝启动或跟踪应用过程。同样的原因还会以 `yerd: <reason>` 的形式打印到 stderr。

```json
{ "state": "failed", "log": [], "error": "<reason>" }
```

`yerd --json init --export` 打印相同的对象，`log` 中是那一行成功信息：

```json
{
  "state": "succeeded",
  "log": ["Exported the settings of shop to /Users/me/Code/shop/.yerd.toml"],
  "error": null
}
```

### 退出码 {#exit-codes}

| 退出码 | 含义 |
| --- | --- |
| `0` | 文件已应用（包括有警告的情况）或已导出。 |
| `1` | 某一项失败、作业被取消、守护进程拒绝了某个文件（包括无效的 `.yerd.toml` 或 `.yerd.local.toml`）、向导被拒绝或中止，或者导出失败或找不到该文件夹对应的站点。 |
| `2` | 没有 `.yerd.toml`，也没有可以运行向导或导入的终端（或使用了 `--json`）。 |
| `69` | 守护进程未运行。 |
| `74` | 其他传输或 I/O 故障。 |

## 另请参阅 {#see-also}

- [项目文件指南](../../guide/project-file)：工作流程、本地更改和限制。
- [`.yerd.toml` 参考](../project-file)：每个键和规则。
- [站点](./sites)：`yerd link` 及相关命令。
