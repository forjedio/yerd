# 站点进程 {#site-processes}

大多数项目在浏览器中运行时需要的不止 PHP：前端需要 Vite 开发服务器，任务需要 Horizon 或队列工作进程，也许还需要调度器。站点进程让 Yerd 替你运行这些命令。每个进程都属于一个站点，在你打开该站点时启动，在你一段时间不再访问后再次停止，因此你没在处理的项目不会占用内存或 CPU。

[Laravel Rust](./laravel-rust) 站点会自动添加其服务器进程 `laravel-rust`，[Laravel Go](./laravel-go) 站点会自动添加 `laravel-go`；你不需要在这里添加它们。

```sh
yerd processes add acme-shop vite "npm run dev" --ready file:public/hot
yerd processes add acme-shop horizon "php artisan horizon"
```

打开 `https://acme-shop.test`，Yerd 会启动这两个进程，等待它们就绪，然后提供页面。最后一个请求过去 15 分钟后，它会停止这些进程。

## 工作原理 {#how-it-works}

每个进程都有一个**模式**，决定它何时运行：

| 模式 | 启动时机 | 停止时机 |
| --- | --- | --- |
| **按请求启动**（默认） | 站点收到第一个请求时。 | 站点空闲达到空闲超时之后（默认 15 分钟）。 |
| **始终运行** | Yerd 启动时。 | 仅在你停止它或 Yerd 停止时。从不因空闲而停止。 |
| **手动启动** | 仅在你启动它时（`yerd processes start` 或播放按钮）。 | 你停止它时，或 Yerd 停止时。 |

还有一个**类型**，决定 Yerd 等待什么：

- **守护进程**（默认）是长时间运行的命令，例如 `npm run dev` 或 `php artisan horizon`。它的就绪检查通过后即视为就绪，崩溃时 Yerd 会重启它。反复崩溃的进程会被标记为失败。
- **运行一次**的进程是一个步骤，例如 `php artisan migrate --force`。它必须以退出码 0 结束，站点才会提供服务。运行一次的进程最先执行，按你添加的顺序逐个运行，之后守护进程一起启动。

### 第一个请求 {#the-first-request}

按请求启动的站点处于冷启动状态时，浏览器第一次加载页面会启动它的进程，并在进程就绪前显示一个加载页面。该页面在后台静默轮询，并自动跳转到你的页面，无需任何点击。

页面上的 **Show output** 会展开一个实时视图，显示站点的按请求启动进程自启动以来输出的内容（每个进程最后 200 行，有多个进程时会标注进程名称）。新的一行到达时视图会自动跟随，除非你向上滚动查看内容。该面板只在本机上显示：局域网设备和共享访问者永远看不到进程输出。

<ThemedImage light="/images/site-process-loading-light.png" dark="/images/site-process-loading-dark.png" alt="acme-shop.test 的加载页面：旋转圆环中的 Yerd 标志、“Starting acme-shop.test”、状态标签“Starting processes 0:04”，以及“Why am I seeing this?”部分，说明站点的进程会在第一个请求时启动并在空闲时停止" />

不是页面加载的请求（`fetch()` 调用、API 客户端、表单提交、静态资源请求）永远不会看到加载页面。Yerd 会挂起这些请求，直到进程就绪，最长等待请求等待时间（默认 30 秒）。如果之后进程仍在启动，请求会收到带 `Retry-After` 响应头的 `503`，以及文本 `Site processes are starting, retry shortly.`

### 进程失败时 {#when-a-process-fails}

如果运行一次的进程以非零退出码结束，或守护进程退出或始终未能就绪，站点会改为显示失败页面。该页面会指明出错的进程，显示其日志末尾，并在失败后重试间隔（默认 10 秒）过后提供 **Try again** 按钮。

<ThemedImage light="/images/site-process-failed-light.png" dark="/images/site-process-failed-dark.png" alt="失败页面：“acme-shop.test couldn't start”、“The vite process failed: vite exited (exit 1)”、vite 日志的最后 11 行（以“Cannot find module @vitejs/plugin-vue”结尾）、“Try again in 7s”按钮、打印完整日志的命令，以及显示此页面原因的说明" />

日志通常会说明出了什么问题：缺少 `npm install`、端口已被占用、命令有拼写错误。修复后再试一次。

通过[共享](./sharing)访问或来自你[网络](./localhost-access)中其他设备的访问者，看到的是一个简单的“is unavailable”页面，其中没有进程名称、命令或日志，因此不会泄露你机器上的任何信息。

## 在桌面应用中管理进程 {#managing-processes-in-the-desktop-app}

打开 **站点**，选择站点，然后在详情面板中滚动到 **进程**。

<ThemedImage light="/images/site-processes-light.webp" dark="/images/site-processes-dark.webp" alt="acme-shop.test 的“进程”卡片，站点处于运行中：migrate（运行一次、按请求启动、已退出 0）、vite（守护进程、按请求启动、运行中、就绪条件为文件 public/hot 已存在）、horizon（守护进程、按请求启动、运行中）和 schedule（守护进程、手动启动、已停止），每行都有日志、编辑和移除按钮，标题栏中有设置、全部启动和全部停止" />

- 标题栏中的 **全部启动** 和 **全部停止** 用于启动或停止整个站点。按请求启动的进程总是一起启动和停止，因为站点需要它们全部就绪才能提供服务。
- **重启**（圆形箭头）单独重启一个正在运行的守护进程，其余进程继续运行。这对 Horizon 或队列工作进程很有用，因为它们只加载一次代码，重启前看不到之后的改动。
- 行上的 **启动** 和 **停止** 只出现在始终运行和手动启动的进程上，这些进程独立运行。
- 每一行都有 **日志**、**编辑** 和 **移除**。

### 添加进程 {#adding-a-process}

**添加进程** 会打开一个对话框。**起点** 会填入一条常用命令，你可以再修改它：Vite、Horizon、队列工作进程、任务调度器、Reverb 或数据库迁移。站点已经使用的预设会显示为灰色。

<ThemedImage light="/images/site-process-add-light.webp" dark="/images/site-process-add-dark.webp" alt="选中“队列工作进程”预设的“添加进程”对话框：名称“queue”，类型为守护进程，命令“php artisan queue:work”，工作目录保留为站点根目录，启动方式为按请求启动，就绪条件为“几秒后仍在运行”，停止信号 SIGTERM，停止宽限期 70 秒" />

| 字段 | 含义 |
| --- | --- |
| **名称** | 小写字母、数字、`-` 和 `_`，最多 32 个字符，在站点内唯一。 |
| **守护进程 / 运行一次** | 进程类型，见上文。 |
| **命令** | 命令行，通过你的登录 Shell 运行（见[运行环境](#the-environment)）。 |
| **工作目录** | 相对于站点根目录。留空则使用根目录。 |
| **启动方式** | 模式：按请求启动、始终运行或手动启动。 |
| **就绪条件** | 守护进程如何证明自己已就绪（见[就绪检查](#readiness-checks)）。 |
| **停止信号** | Yerd 用来停止进程的信号：`SIGTERM`、`SIGINT` 或 `SIGQUIT`。 |
| **停止宽限期** | 发送停止信号后、强制终止前等待的秒数。留空则使用全局默认值。 |

::: tip 队列工作进程与 Horizon
Horizon 和 `queue:work` 把 `SIGTERM` 理解为“完成当前任务后退出”。Horizon 为此最多等待其 supervisor 中最长的 `timeout`，默认 60 秒，因此 Horizon 和队列工作进程预设把停止宽限期设为 70 秒，而不是在任务执行到一半时强制终止。空闲的工作进程仍会立即退出。如果你调大了某个队列的 `timeout`，请相应调大停止宽限期。
:::

### 日志 {#logs}

行上的 **日志** 显示该进程输出的最后 200 行。**刷新** 会重新加载日志。

<ThemedImage light="/images/site-process-logs-light.webp" dark="/images/site-process-logs-dark.webp" alt="vite 的日志对话框，显示 Vite 的启动横幅、本地 URL、Laravel 插件的 APP_URL 行以及三条模块热重载更新" />

日志位于 Yerd 状态目录下的 `site-processes/<site>/<name>.log`。日志达到日志轮转大小（默认 10 MB）时，会被移动到 `<name>.log.1` 并替换之前的文件，然后开始写入新日志。

### 站点设置 {#site-settings}

卡片标题栏中的 **设置** 包含站点可以覆盖的两个值：

<ThemedImage light="/images/site-process-settings-light.webp" dark="/images/site-process-settings-dark.webp" alt="“进程设置”对话框：“停止前的空闲时长（分钟）”显示 15（默认），“允许共享和局域网请求唤醒进程”设为默认（开启）" />

- **停止前的空闲时长** 是站点的空闲超时，单位为分钟。留空则遵循全局默认值。
- **允许共享和局域网请求唤醒进程** 决定通过共享链接或来自其他设备的请求能否启动已停止的进程。关闭时，这些请求会在不启动任何进程的情况下得到处理，因此共享站点前请先自行启动进程。

### 全局默认值 {#global-defaults}

**设置 › 站点进程** 用于设置每个站点默认使用的值，除非站点自行覆盖。每个字段在你修改之前都显示其内置值。

<ThemedImage light="/images/site-process-defaults-light.webp" dark="/images/site-process-defaults-dark.webp" alt="“设置”中的“站点进程”卡片，所有字段均为默认值：空闲超时 15 分钟、请求等待时间 30 秒、失败后重试间隔 10 秒、运行超时 600 秒、存活检查 3 秒、停止宽限期 10 秒、日志轮转 10 MB，允许共享和局域网请求唤醒进程为开启" />

| 设置 | 默认值 | 含义 |
| --- | --- | --- |
| 空闲超时 | 15 分钟 | 站点在没有请求的情况下，经过多长时间后停止其按请求启动的进程。 |
| 请求等待时间 | 30 秒 | 非页面请求等待进程启动的最长时间，超时后返回 `503`。 |
| 失败后重试间隔 | 10 秒 | 失败信息显示多长时间后，下一个请求才会重试。 |
| 运行超时 | 600 秒 | 单个运行一次的进程最多可运行多长时间，超时即视为失败。 |
| 存活检查 | 3 秒 | 没有其他就绪检查的守护进程必须持续运行多长时间才视为就绪。 |
| 停止宽限期 | 10 秒 | 从发送停止信号到强制终止之间的秒数。 |
| 日志轮转 | 10 MB | 进程日志达到此大小时进行轮转。 |
| 允许共享和局域网请求唤醒进程 | 开启 | 共享和局域网请求能否启动进程。 |

更改从下一次启动或停止时生效；正在运行的进程不会重启。

## 就绪检查 {#readiness-checks}

只有所有守护进程都就绪后，Yerd 才会提供站点。请选择与命令行为相符的检查：

| 检查 | CLI | 就绪条件 |
| --- | --- | --- |
| 默认 | `--ready default` | 经过存活检查时长（3 秒）后进程仍在运行。适用于 Horizon 之类的工作进程。 |
| 端口 | `--ready tcp:5173` | 该本地端口可以接受连接。 |
| 文件 | `--ready file:public/hot` | 该文件存在（路径相对于工作目录）。Laravel Vite 插件会在开发服务器启动后写入 `public/hot`，因此这是最适合 Vite 的检查。 |
| 延迟 | `--ready delay:5` | 已经过指定秒数，且进程仍在运行。 |

## 运行环境 {#the-environment}

每条命令都以你的身份、通过你的登录 Shell 运行，因此它看到的 `PATH` 和变量与终端中相同。Yerd 自己的 `php`、`composer`、`node`、`npm` 以及其他[开发工具](./tooling) 命令转发程序（shim）位于 `PATH` 最前面，因此 `php artisan` 使用站点的 PHP 版本，`npm` 使用站点的 [Node 版本](./node)。[出站代理](./corporate-networks)设置也会一并传入。

每个进程都在自己的进程组中运行。停止进程时，停止信号会发送给整个进程组，等待停止宽限期后，再强制终止剩下的进程，因此 esbuild 之类的子进程不会残留。

## 与团队共享进程 {#sharing-processes-with-your-team}

项目的 [`.yerd.toml`](./project-file) 可以声明它的进程，这样 `yerd init` 就会为每个人设置好它们：

```toml
idle_timeout = 30

[[processes]]
name = "migrate"
command = "php artisan migrate --force"
kind = "run"

[[processes]]
name = "vite"
command = "npm run dev"
ready = { file = "public/hot" }

[[processes]]
name = "horizon"
command = "php artisan horizon"
```

由于这些命令会由 Yerd 在你的机器上运行，`yerd init` 会完整打印每一条命令，并在导入前询问。桌面应用也会同样询问。Yerd 会准确记住你批准的内容；如果文件中的进程之后发生变化，它会再次询问。如果你拒绝，或在没有终端的情况下运行 `yerd init`，文件的其余部分仍会应用，进程则会被跳过并给出警告。所有键请参阅[项目文件参考](../reference/project-file#processes)。

## 通过命令行 {#from-the-command-line}

以上所有功能都可以通过 [`yerd processes`](../reference/cli/processes) 使用：

```sh
yerd processes list                       # every site's processes and state
yerd processes start acme-shop            # warm the site up now
yerd processes restart acme-shop horizon  # pick up code changes
yerd processes logs acme-shop vite -n 50  # last 50 lines
yerd processes settings acme-shop --idle-timeout 60
yerd processes defaults --idle-minutes 30
```
