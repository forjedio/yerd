# 工作树 {#worktrees}

`yerd worktree` 用于创建、配置和移除 Laravel 站点的 git 工作树。每个工作树都通过 `<branch>.<site>.test` 提供服务。[Git 工作树指南](../../guide/worktrees)解释了它们的行为方式；本页列出所有命令和标志。

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd worktree add <BRANCH> [BASE]` | 创建工作树并完成配置。 | `yerd worktree add feature/a` |
| `yerd worktree list` | 列出 Yerd 提供服务的工作树，以及已移除的工作树保留下来的数据库。 | `yerd worktree list` |
| `yerd worktree remove [PATH]` | 移除 Yerd 创建的工作树及其站点。 | `yerd worktree remove --drop-database` |
| `yerd worktree wait [PATH]` | 等待工作树配置完成。 | `yerd worktree wait --timeout 600` |
| `yerd worktree setup [PATH]` | 配置工作树，或继续未完成的配置。 | `yerd worktree setup --build skip` |
| `yerd worktree db isolate [PATH]` | 为工作树提供它自己的数据库。 | `yerd worktree db isolate --db clone-main` |
| `yerd worktree db share [PATH]` | 重新使用主站点的数据库。 | `yerd worktree db share` |
| `yerd worktree location [LOCATION]` | 查看或设置新工作树的位置。 | `yerd worktree location sibling` |

`PATH` 是工作树的文件夹，默认为当前目录所在的工作树。每个命令都接受 `--json`。

## add {#add}

```sh
yerd worktree add feature/a                  # check out the branch, or create it
yerd worktree add feature/a develop          # create it from develop
yerd worktree add --site shop feature/a      # from outside the project
yerd worktree add -b feature/a ../shop-a     # arguments for git worktree add
```

只给出分支（以及可选的、用来创建该分支的基准）时，文件夹由[位置](#location)决定。其他任何参数都会传给 `git worktree add`，此时路径仍然可以省略。

Yerd 自己的选项可以出现在 `--` 之前的任何位置：

| 标志 | 含义 |
| --- | --- |
| `--site <NAME>` | Laravel 站点。默认为当前目录所在的站点；如果那是一个工作树，则为其主站点。 |
| `--db <MODE>` | [数据库](#database-modes)。 |
| `--build <BUILD>` | [前端构建](#builds)。默认为 `auto`。 |
| `--no-migrate` | 不运行迁移。 |
| `--json` | 以 JSON 输出结果。 |

`add` 会在运行时输出配置日志。按 Ctrl-C 会取消配置。已经检出的工作树会保留下来，`setup` 可以接着继续。

如果该分支先前的工作树保留了数据库，而所选模式会替换它，`add` 会询问是复用它、重置它，还是共享主站点的数据库。没有终端时，它会失败并列出这些模式。

### 数据库模式 {#database-modes}

| `--db` | 结果 |
| --- | --- |
| 省略 | 主站点的数据库。使用 SQLite 时，为其文件的副本。 |
| `share` | 主站点的数据库。 |
| `auto` | 通过比较迁移，在共享、副本和空数据库之间选择。使用 SQLite 时，为副本。 |
| `empty` | 一个新数据库，已迁移。 |
| `clone-main` | 主站点数据库的副本，已迁移。 |
| `clone-<branch>` | 那个工作树的数据库的副本，已迁移。 |
| `reuse` | 为该分支保留的数据库。 |
| `reset` | 删除并重新创建工作树的数据库，然后迁移。 |
| `reseed` | 一个全新的数据库，已迁移并填充数据。会替换现有的数据库。 |

SQLite 文件的副本不会被迁移。参见指南中的[数据库](../../guide/worktrees#databases)。

### 构建 {#builds}

| `--build` | 结果 |
| --- | --- |
| `auto` | 如果工作树有一个会自行启动的 Vite 进程，就什么都不做；否则在存在 `build` 脚本时运行它。 |
| `skip` | 不构建。 |
| `script:<name>` | 运行 `package.json` 中的 `build`、`prod`、`build:prod`、`build-prod` 或 `production`。 |
| `worker:<name>` | 改为启动工作树的那个进程。 |

## list {#list}

显示每个工作树及其主站点、分支、状态、数据库和文件夹。

| 状态 | 含义 |
| --- | --- |
| `adding` | Git 正在创建它。 |
| `pending` | 已提供服务，正在配置或等待配置。 |
| `provisioned` | 依赖已安装；迁移和构建尚未进行。 |
| `ready` | 配置完成。 |
| `failed` | 配置失败或被取消。请运行 `setup`。 |
| `needs_setup` | Yerd 第一次扫描项目时它就已经存在。请运行 `setup`。 |
| `missing` | 它的文件夹不见了。它不再被提供服务，其设置会保留。 |

## remove {#remove}

| 标志 | 含义 |
| --- | --- |
| `--force` | 放弃未提交的更改。 |
| `--drop-database` | 同时删除工作树自己的数据库（如果它是 Yerd 创建的）。 |

在终端中，`remove` 会要求确认，并在有数据库或未提交的更改时分别询问。每个标志只回答它自己对应的问题。

没有终端或使用 `--json` 时，不会询问任何问题：带有未提交更改的工作树会被拒绝，除非给出 `--force`；数据库会被保留，除非给出 `--drop-database`。

分支始终会保留。文件夹中的任何 SQLite 数据库文件都会**随之删除**。

不是由 Yerd 创建的工作树会被拒绝，无论使用什么标志。错误信息会给出应改为运行的 `git worktree remove` 命令。

## wait {#wait}

等待正在运行或即将开始的配置，例如在脚本中刚执行完普通的 `git worktree add` 之后。

| 标志 | 含义 |
| --- | --- |
| `--timeout <SECONDS>` | 最长等待时间，从 1 到 1800。默认为 300。 |

| 退出码 | 含义 |
| --- | --- |
| `0` | 工作树已就绪。 |
| `3` | 该文件夹不是 Yerd 管理的工作树。 |
| `4` | 配置失败或尚未运行，或者文件夹缺失。 |
| `5` | 时间已到。配置仍在继续。 |

其他失败使用[通常的退出码](./#exit-codes)。

```sh
git worktree add ../shop-a feature/a
yerd worktree wait ../shop-a && open https://feature-a.shop.test
```

## setup {#setup}

| 标志 | 含义 |
| --- | --- |
| `--db <MODE>` | 一种[数据库模式](#database-modes)。 |
| `--build <BUILD>` | 一种[构建](#builds)。 |
| `--migrate` | 运行迁移，即使之前已将其关闭。 |
| `--no-migrate` | 不运行迁移。 |

省略的选项会沿用之前的要求。已经复制或填充过的数据库不会再次准备，除非你给出 `--db`。

## db {#db}

`db isolate` 接受 `--db <MODE>`（除 `share` 之外的任何模式，默认为 `empty`）和 `--no-migrate`。`db share` 会保留工作树自己的数据库，因此 `db isolate --db reuse` 可以把它找回来。

对于尚未就绪的工作树，这两个命令都会保存所做的选择，并运行整个配置。

## location {#location}

`inside`（默认）把新工作树放在项目内部，即 `<project>/<project>-<branch>`。`sibling` 把它们放在项目旁边，即 `<project>-<branch>`。不带参数时，该命令输出当前的位置。现有的工作树不会移动。

## 另请参阅 {#see-also}

- [Git 工作树](../../guide/worktrees)
- [进程](./processes)：启动工作树的工作进程。
- [项目文件](../project-file#worktrees)：新工作树的文件和 `.env` 值。
