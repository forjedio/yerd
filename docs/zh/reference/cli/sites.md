# 站点 {#sites}

目录树可以通过两种方式之一提供服务：**托管**一个父目录，使其中的每个子目录自动成为 `<child>.test` 站点；或者以明确的名称**关联**单个目录。完整的模型请参阅[站点指南](../../guide/sites)。

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd sites` | 列出所有托管或关联的站点。 | `yerd sites` |
| `yerd park <PATH>` | 托管一个目录：其中的每个子目录都会成为一个 `.test` 站点。 | `yerd park ~/Sites` |
| `yerd unpark <PATH>` | 取消托管一个目录，使其子目录不再提供服务。关联的站点不受影响。 | `yerd unpark ~/Sites` |
| `yerd link` | 关联当前目录，以其目录名命名。 | `yerd link` |
| `yerd link <NAME>` | 以明确的名称关联当前目录。 | `yerd link blog` |
| `yerd link <PATH>` | 关联一个目录，以其目录名命名。 | `yerd link ~/code/blog` |
| `yerd link <NAME> <PATH>` | 以明确的名称关联一个目录。 | `yerd link blog ~/code/blog` |
| `yerd unlink <NAME>` | 按名称删除关联的站点。 | `yerd unlink blog` |
| `yerd root <NAME> <PATH>` | 设置站点提供服务的目录（Web 根目录），相对于其目录。 | `yerd root blog public` |
| `yerd root <NAME> --auto` | 将站点重置为自动检测 Web 根目录。 | `yerd root blog --auto` |
| `yerd migrate <TOOL>` | 导入本机上 Herd、Valet、Lerd 或 Flock 已知的所有站点。 | `yerd migrate lerd` |
| `yerd edit [NAME]` | 在首选编辑器中打开站点文件夹。不指定名称时，使用包含当前目录的站点。 | `yerd edit blog` |
| `yerd term [NAME]` | 在首选终端中打开站点文件夹。 | `yerd term` |

```sh
# Park a folder of projects: every subdirectory is reachable at <name>.test
yerd park ~/Sites

# Link one project under a specific name (serves https://blog.test once secured)
yerd link blog ~/code/blog

# Link the current project, named after its folder
cd ~/code/blog && yerd link

# See everything yerd is serving
yerd sites
```

`yerd sites` 输出一个表格，列为 `NAME`、`KIND`（`parked` 或 `linked`）、`PHP`（版本号；如果站点跟随全局默认版本而不是固定的版本，后面会加上 ` (default)`）、`SECURE`、`SERVED` 和 `DOCROOT`。`SERVED` 是相对于文档根目录的 Web 根目录（`/` 表示直接以项目根目录提供服务）。没有站点时，输出 `暂无站点`。只有当至少一个站点自定义了主域名或根域名被覆盖时，才会出现 `DOMAIN` 列；每个单元格包含站点的主 FQDN，或者在另一个站点占用其根域名时显示 `根域名被 <site> 覆盖`，否则为 `-`。要查看每个站点完整的域名集合（包括子域名和通配符），请使用 [`yerd domain list`](./domains)。

当你关联的目录，或你托管的目录中的某个项目，带有来自 Herd、Valet、Lerd、Flock 或 EnvKit 的设置时，`link` 和 `park` 会在成功后输出提示。`link` 会指向该目录中的 [`yerd init`](./init#importing-another-tool-s-settings)；`park` 会统计项目数量，如果在本机上找到了该工具的安装，还会提到 `yerd migrate <tool>`。使用 `--json` 时从不输出该提示。

::: details 站点名称如何校验
`link`、`unlink`、`secure`、`unsecure` 和 `root` 会在连接前于客户端校验名称：名称必须是单个有效的 DNS 标签。错误的名称（例如 `bad name` 或 `bad/name`）会立即以用法错误和退出码 `2` 失败，请求不会到达守护进程。

`link` 接受的单个位置参数既可以是名称，也可以是路径：包含路径分隔符（或 `.`/`..`）的参数被视为目录，站点名称从其目录名派生（先去掉 `.com` 或 `.co.uk` 之类的末尾公共后缀，再转为小写，连续的无效字符合并为单个 `-`，因此 `laravel.com` 会关联为 `laravel`）；单独的单词始终被视为名称，即使恰好存在同名的子目录也是如此。完全不带参数时，会关联当前目录，并以其自身的目录名命名。
:::

::: tip Web 根目录检测
Yerd 会自动检测每个站点提供服务的目录（例如 Laravel 的 `public/`，WordPress 的项目根目录）。对于**托管**的站点，它会随着项目变化持续重新检测。对于**关联**的站点，检测只在站点首次关联时运行一次，之后不会自动重新运行。`yerd root <name> <path>` 可为任一类站点明确固定该目录。`yerd root <name> --auto`（或不带路径）会恢复自动检测：对于关联的站点，它会立即重新运行一次性检测并固定新的结果；对于托管的站点，它会清除固定值，把站点交还给持续监视的检测。路径必须解析为站点目录内的某个目录。请参阅[站点指南](../../guide/sites#web-root-the-served-directory)。
:::

::: warning 关于 `unpark`
守护进程按规范路径存储托管根目录，并将 `unpark` 与存储的字符串进行**精确**匹配。`yerd` 会尽力将你输入的路径规范化（解析符号链接和相对路径），使其能够匹配。如果该目录已从磁盘上删除，就无法规范化，此时请传入存储的确切路径。运行 `yerd list parked` 可查看守护进程保存的规范路径，其中包括不产生任何站点、因而不会出现在 `yerd sites` 中的空根目录。
:::

## `yerd edit` 和 `yerd term` {#yerd-edit-and-yerd-term}

```sh
yerd edit            # the site containing the current directory
yerd edit blog       # a named site
yerd term
yerd term blog
```

`yerd edit` 在首选编辑器中打开站点文件夹，`yerd term` 在首选终端中打开该文件夹。两者都使用你在桌面应用 [设置 › 外部应用](../../guide/desktop-app#settings) 中做出的选择，这些选择由守护进程保存（见 [`[external_apps]`](../configuration#external-apps)）；CLI 没有用于更改它们的命令。

| 参数 | 含义 |
| --- | --- |
| `NAME` | 要打开的站点，不区分大小写。不指定时，使用其文件夹包含当前目录的站点（站点嵌套时取最深的一个）。 |

编辑器的选择方式与桌面应用的 **编辑器** 按钮相同：先用站点自己的编辑器，再用首选编辑器，再用 Yerd 检测到的最佳编辑器，最后用系统的文件管理器。终端为首选终端；未设置时使用系统默认终端。应用由 CLI 在你的电脑上启动，并与当前 shell 分离，因此关闭 shell 或按 Ctrl-C 都不会关闭它。

如果所选应用已不再安装，会按上述顺序打开下一个应用，并在 stderr 上给出提示，说明缺少哪个应用，例如 `yerd: Nova 未安装，已改用 Zed；可在设置中选择其他应用`。

使用 `--json` 时，会输出站点、其文件夹、实际打开的应用（系统默认时为 `null`）以及缺少的应用（如有）：

```json
{
  "site": "blog",
  "path": "/Users/you/code/blog",
  "app": "Zed",
  "missing": null
}
```

| 代码 | 含义 |
| --- | --- |
| `0` | 已打开。 |
| `1` | 没有该名称的站点、守护进程返回了错误，或应用无法启动。 |
| `2` | 未指定名称，且当前目录不在任何站点内。 |
| `69` | 守护进程未运行。 |
| `74` | 其他传输或 I/O 故障。 |

## `yerd migrate` {#yerd-migrate}

```sh
yerd migrate herd          # macOS only
yerd migrate valet         # macOS only
yerd migrate lerd
yerd migrate flock --yes   # import without asking
```

导入该工具在本机上已知的所有站点：托管其托管目录，关联其关联的站点，将每个项目的设置写入新的 `.yerd.toml` 并应用，还会重新创建其整域代理（如果该工具以 HTTPS 提供它们，则同样启用 HTTPS）。另一个工具的文件只会被读取。每个工具的导入会读取哪些内容，请参阅[从其他工具导入](../../guide/importing-from-other-tools)。

它会先输出计划：托管目录、每个站点及其处理方式（将被关联、已是 Yerd 站点，或由其托管目录提供服务；以及是写入 `.yerd.toml`，还是应用目录中已有的文件）、代理、导致某项被跳过的冲突，以及不会导入的设置。然后它会询问 `导入 N 个站点、N 个停放的文件夹和 N 个代理？`。如果站点声明了进程，它会列出这些命令并询问 `允许运行这些命令？`（默认为否）；拒绝后其余内容仍会导入，只是不包含这些进程。

| 标志 | 含义 |
| --- | --- |
| `--yes` | 不询问直接导入。这种方式从不允许运行进程。 |

没有终端且未加 `--yes` 时，它会输出计划，并以 `试运行：未做任何更改。` 结束。加上 `--json` 时，计划以一个 JSON 对象输出；如果同时加上 `--yes`，则与 [`yerd init`](./init#json-output) 一样输出任务结果。导入运行期间，每一行都会在发生时输出，被跳过的项（例如名称已被另一个站点使用）以 `warning:` 开头。

| 退出码 | 含义 |
| --- | --- |
| `0` | 已导入（包括有警告的情况），或者是试运行。 |
| `1` | 某项失败、计划被拒绝，或守护进程拒绝了导入。 |
| `69` | 守护进程未运行。 |
| `74` | 其他传输或 I/O 失败。 |
