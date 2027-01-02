# Git 工作树 {#git-worktrees}

[git 工作树](https://git-scm.com/docs/git-worktree)（worktree）是同一个仓库的第二份检出，位于自己的文件夹中，并处于自己的分支上。Yerd 会把 **Laravel** 站点的每个工作树都作为独立的站点提供服务，因此你可以在浏览器中同时打开多个分支；它还会补齐一份全新检出所缺少的东西：`.env`、依赖、数据库和前端构建。

```sh
cd ~/code/shop
yerd worktree add feature/a
# → https://feature-a.shop.test
```

以其他任何方式创建的工作树同样适用。手动运行 `git worktree add`，或者让编辑器或 AI 智能体来创建，Yerd 都会发现新文件夹，为它提供服务并完成配置。

::: info 不包含的功能
Yerd 不会碰你的 git 工作。它没有查看差异、暂存、提交、推送或切换分支的功能：工作树就是一份普通的检出，因此请继续使用你已经在用的工具。
:::

## 要求 {#requirements}

- 站点是一个 Laravel 应用，并且其根文件夹是仓库的**主检出目录**。位于仓库子目录中的 Laravel 应用，以及旁边放着工作树的裸仓库，都不会被检测到。
- 已安装 `git`。

## 地址 {#addresses}

工作树通过 `<branch>.<site>.test` 提供服务。分支名会变成一个小写的标签，其中所有不是字母或数字的字符都会变成 `-`：

| 分支 | 地址 |
| --- | --- |
| `feature/a` | `feature-a.shop.test` |
| `JIRA-123_Fix` | `jira-123-fix.shop.test` |

如果该名称已被占用，会加上一个数字（`feature-a-2`）。分支名过长、放不进一个标签时，会被截断并加上一段短哈希。地址在 Yerd 第一次为工作树提供服务时就确定下来：之后你在其中切换或重命名分支，地址都不会改变。

工作树一开始沿用主站点的 PHP 版本、Node.js 版本、HTTPS 设置和 Web 目录。此后它就是一个和其他站点一样的站点，你可以更改这些设置。

如果工作树的文件夹**本来就是一个独立的站点**（你关联过它，或者它位于某个托管文件夹中并且你更改过它的设置），它会保留自己的名称、设置和进程，只是多出一个地址。

## 添加工作树 {#add-a-worktree}

::: code-group

```text [App]
Sites → the site's menu → Add worktree…
```

```sh [Terminal]
yerd worktree add feature/a                # check out the branch, or create it
yerd worktree add feature/a develop        # create it from develop
yerd worktree add feature/a --db clone-main
```

:::

<ThemedImage light="/images/worktrees-add-light.webp" dark="/images/worktrees-add-dark.webp" alt="“为 acme-shop 添加工作树”对话框：分支为 feature/reports，基点为 develop，数据库选择主站点数据库的副本，构建为自动" />

Yerd 会检出该分支，分支不存在时则创建它，然后：

1. 在其地址上为该文件夹提供服务，
2. 复制主站点的 `.env`，并更改必须不同的内容，
3. 准备[数据库](#databases)，
4. 安装 Composer 和 JavaScript 依赖（只有项目带有锁文件时才安装 JavaScript 依赖），
5. 在工作树拥有自己的数据库时运行迁移，
6. 构建前端。

<ThemedImage light="/images/worktrees-add-progress-light.webp" dark="/images/worktrees-add-progress-dark.webp" alt="“正在配置 feature/reports”进度视图：创建工作树、注册、复制文件、配置和准备数据库已完成，正在安装依赖，迁移和构建尚未开始，下方是日志" />

在应用中，工作树列在其主站点之下，并显示分支和状态。

<ThemedImage light="/images/worktrees-sites-light.webp" dark="/images/worktrees-sites-dark.webp" alt="站点页面中，三个工作树缩进显示在 acme-shop.test 之下，各自显示分支和状态：需要配置、已就绪和配置失败" />

除非你另行选择，否则构建方式为**自动**：如果工作树有一个会自行启动的 Vite 进程，就什么都不做；否则在存在 `build` 脚本时运行它。你也可以跳过构建，从 `build`、`prod`、`build:prod`、`build-prod` 和 `production` 这些脚本中选择一个，或者改为启动工作树的某个进程。

::: warning 配置会运行该分支中的脚本
安装依赖时会运行所检出分支中的 Composer 和 npm 脚本，就像你自己在那里运行 `composer install` 一样。Yerd 自行发现的工作树也是如此，因此请只检出你信任的分支。
:::

### 工作树的位置 {#where-worktrees-go}

默认情况下，新工作树放在项目**内部**，即 `shop/shop-feature-a`。Yerd 会把该文件夹添加到 `.git/info/exclude`，因此它绝不会出现在 `git status` 中。如果想把它们放在项目**旁边**，即与 `shop` 并列的 `shop-feature-a`，请更改**设置 › Git 工作树**，或运行：

```sh
yerd worktree location sibling
```

<ThemedImage light="/images/worktrees-location-light.webp" dark="/images/worktrees-location-dark.webp" alt="设置中的“Git 工作树”分组，“新工作树的位置”设为“项目内部”" />

你已有的工作树会留在原处。

### `.env` 文件 {#the-env-file}

工作树没有 `.env` 时，Yerd 会复制主站点的 `.env`。然后它把 `APP_URL` 设置为工作树的地址，并为 `REDIS_PREFIX` 和 `HORIZON_PREFIX` 设置各自的值，这样两个站点就不会共用 Redis 中的缓存条目或队列。

已经存在的 `.env` 会保留其内容。只有 `APP_URL`（如果它仍然是主站点的地址）、这两个前缀，以及在你选择了数据库时的 `DB_DATABASE` 会被更改。

**已被 git 跟踪**的 `.env` 绝不会被编辑。此时工作树使用该文件指定的数据库，无法拥有自己的数据库。

## 数据库 {#databases}

在 MySQL、MariaDB 和 PostgreSQL 上，除非你另有要求，否则工作树会**共享**主站点的数据库。这样一来，你在工作树中运行的迁移也会更改主站点的数据库，因此请为带有新迁移的分支提供它自己的数据库。

| 选项 | CLI | 结果 |
| --- | --- | --- |
| 共享 | `share` | 主站点的数据库。 |
| 自动 | `auto` | Yerd 比较两份检出的迁移，并在共享、副本和空数据库之间选择。 |
| 空 | `empty` | 一个新数据库，已迁移。 |
| 填充 | `reseed` | 一个新数据库，已迁移并填充数据。会替换工作树现有的数据库。 |
| 主站点数据库的副本 | `clone-main` | 带有全部数据的副本，随后迁移。 |
| 另一个工作树数据库的副本 | `clone-<branch>` | 同上，来源是那个工作树。 |
| 保留的数据库 | `reuse` | 该分支先前的工作树保留下来的数据库。 |
| 重新开始 | `reset` | 删除工作树的数据库或保留下来的数据库并重新创建，随后迁移。其中的数据会丢失。 |

之后想改变主意，可以运行：

```sh
yerd worktree db isolate --db clone-main   # its own database
yerd worktree db share                     # back to the main site's
```

<ThemedImage light="/images/worktrees-inspector-light.webp" dark="/images/worktrees-inspector-dark.webp" alt="feature-checkout.acme-shop.test 的检查器，显示分支 feature/checkout、“acme-shop 的工作树”、独立数据库 acme_shop_feature_checkout 以及状态“已就绪”" />

重新共享时会保留工作树自己的数据库。只有 `reset` 和 `reseed` 会替换工作树或其分支已有的数据库。其他任何选项如果会导致替换，Yerd 都会停下来，让你在使用它、重置它和共享之间选择。

<ThemedImage light="/images/worktrees-add-kept-light.webp" dark="/images/worktrees-add-kept-dark.webp" alt="为分支 feature/search 添加工作树的对话框，提示数据库 acme_shop_feature_search 是先前的工作树保留下来的，并已选择“使用保留的数据库”" />

这适用于 Yerd 自己的[服务](./services)上的数据库。在迁移之前，Yerd 会再次读取工作树的 `.env`，如果它指向的不是工作树自己的数据库，就会停止。

### SQLite {#sqlite}

数据库是检出目录中的一个文件，因此默认情况下没有什么可共享的：

- 不指定选项，或使用 `auto`、`clone-main`、`clone-<branch>` 或 `reuse` 时，工作树会得到该文件的一份**副本**，除非它已经有了。副本上**不会**运行迁移。分支需要时，请自行运行 `php artisan migrate`。
- `share` 让工作树指向主站点的文件。
- `empty`、`reseed` 和 `reset` 从一个新文件开始，并运行迁移。

位于项目文件夹**之外**的数据库文件会保持共享，并且 `empty`、`reseed` 和 `reset` 会被拒绝。

如果复制文件时主站点正在写入，副本可能会损坏。请删除它并重新复制：

```sh
rm database/database.sqlite
yerd worktree setup --db clone-main
```

## Vite、队列和其他进程 {#vite-queues-and-other-processes}

工作树会得到主站点[进程](./site-processes)的副本，它们来自你已经在主站点上批准的定义。只在该分支的 `.yerd.toml` 中定义的进程绝不会被启动。

- **Vite** 会得到一个自己的端口，范围是 5200 到 5999，因此主站点和任意数量的工作树可以同时运行它。
- **队列工作进程、Horizon、调度器**以及其他所有进程都会以 `manual` 模式复制，因此在你启动之前什么都不会启动。这也包括 `composer run dev` 和被其他工具包装的 Vite，因为 Yerd 无法为它们分配端口。出现这种情况时，配置日志会加以说明。
- **Reverb** 不会被复制。工作树使用为主站点运行的那一个。

需要时启动其中一个，或者让它随站点一起启动：

```sh
yerd processes start shop-feature-a horizon
yerd processes edit shop-feature-a horizon --mode on-request
```

::: warning 共享数据库上的队列
使用 `database` 队列驱动且共享数据库时，工作树中的工作进程也会取走主站点的任务。启动工作进程之前，请先为工作树提供它自己的数据库。
:::

## 共享 {#sharing}

工作树就是一个站点，因此[隧道](./sharing)和[局域网共享](../reference/cli/lan)的用法与其他任何站点相同。

## 项目设置 {#project-settings}

项目的 [`.yerd.toml`](../reference/project-file#worktrees) 中有两个键，用来说明新工作树还需要什么：要复制的被 git 忽略的文件，以及要写入其 `.env` 的值。

```toml
[worktrees]
include = ["auth.json", "storage/keys"]

[worktrees.env]
SESSION_DOMAIN = ".{{domain}}"
```

值中可以使用 <code v-pre>{{domain}}</code>、<code v-pre>{{scheme}}</code>、<code v-pre>{{branch}}</code>、<code v-pre>{{parent}}</code> 和 <code v-pre>{{site}}</code>。Yerd 只从主检出目录读取这些键，因此分支无法更改它们。工作树拥有自己的数据库时，这里的 `DB_DATABASE` 会被忽略。

工作树自己的 `.yerd.toml` 中的其余内容照常应用于它，但 `name`、`domains` 和 `processes` 除外。代理规则按原样应用，因此它们指向与主站点相同的目标。

## 配置未完成时 {#when-setup-doesn-t-finish}

配置失败或被取消时，工作树会保留下来并继续提供服务，同时被标记为失败。修复原因后，在应用中用**配置**继续，或者运行：

```sh
yerd worktree setup
```

它会记住你之前的要求，并且不会再次复制或填充已经完成的数据库。对于标记为**需要配置**的工作树，也使用同一个命令。

::: warning 原本就存在的工作树
Yerd **第一次扫描项目**时已经存在的工作树会被提供服务，但不会被配置：Yerd 不会碰它们的文件、依赖或数据库。在你对它们运行 `setup` 之前，它们会一直被标记为需要配置。更新到第一个支持工作树的 Yerd 版本之后，以及关联或托管一个已经带有工作树的项目时，都属于这种情况。
:::

<ThemedImage light="/images/worktrees-needs-setup-light.webp" dark="/images/worktrees-needs-setup-dark.webp" alt="一个不是由 Yerd 创建的工作树的检查器，标记为“需要配置”并带有“配置”按钮，另有一条提示给出应改为运行的 git worktree remove 命令" />

常见原因：

- **配置已被缓存**。只要 `bootstrap/cache/config.php` 存在，Laravel 就会忽略 `.env`，因此 Yerd 会拒绝更改数据库。请在工作树中运行 `php artisan config:clear`。
- **数据库用户没有访问权限**。当 `.env` 使用的数据库用户不是服务的默认用户时，该用户可能无权打开新数据库，迁移会失败并给出数据库引擎的错误信息。请授予它访问权限，然后再次运行 `setup`。

如果失败或被取消的 `add` 根本没有留下工作树，新分支可能仍然已经创建。再次运行 `add` 会检出它。

## 移除工作树 {#remove-a-worktree}

在应用中，选择**移除工作树…**。在终端中：

```sh
yerd worktree remove
```

这会删除该文件夹，并移除站点及其设置。**分支会保留**，Yerd 创建的数据库也会保留，下次你为该分支添加工作树时会再次提供它。有两个选项，除非你打开，否则都是关闭的：

- **放弃未提交的更改**。不启用它时，带有更改的工作树不会被移除。
- **同时删除数据库**。只对 Yerd 创建的数据库提供。

<ThemedImage light="/images/worktrees-remove-light.webp" dark="/images/worktrees-remove-dark.webp" alt="“移除 feature-checkout.acme-shop.test？”对话框，带有“放弃未提交的更改”和“同时删除数据库 acme_shop_feature_checkout”两个开关，均为关闭" />

::: danger SQLite 文件会随文件夹一起删除
工作树中的 SQLite 数据库是其文件夹中的一个文件，因此移除工作树会删除它。它无法保留。
:::

Yerd 只移除**它创建的**工作树。对于你用 git 创建的工作树，请在项目中运行 Yerd 显示给你的命令：

```sh
git worktree remove /path/to/shop-feature-a
```

Yerd 会发现这一变化，并移除该站点。

如果工作树的文件夹只是缺失了（因为你手动删除了它，或者磁盘没有连接），Yerd 会停止为它提供服务，但保留其设置。文件夹回来后，它会再次被提供服务。`yerd worktree list` 会把它显示为 missing。

## 限制 {#limits}

- **你自己重新创建的数据库不会被发现**。如果你在外部客户端中删除了工作树的数据库，又创建了一个同名的数据库，Yerd 仍可能把它当作自己创建的。此时 `reset` 或选择删除数据库就会删掉你的数据库。应用和 CLI 在询问时会给出数据库的名称，请确认它就是你所指的那个。
- **不会跟踪 `git worktree move`**。被移动的文件夹会被当作一个不是由 Yerd 创建的新工作树。
- **刚刚关联的项目的新工作树**最多可能需要一分钟才会出现。

## 另请参阅 {#see-also}

- [`yerd worktree`](../reference/cli/worktree)：所有命令和标志。
- [AI 智能体](./ai-agents)：供智能体使用的工作树工具。
- [站点进程](./site-processes)
- [项目文件](../reference/project-file#worktrees)
