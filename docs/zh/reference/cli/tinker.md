# Tinker

`yerd tinker` 在 Laravel 站点的应用上下文中运行一次 PHP 代码（与 `php artisan tinker` 提供的上下文相同），并打印结果。桌面应用也有同样的运行器：打开 Laravel 站点的 `···` 菜单，选择 **Tinker**。

<ThemedImage light="/images/site-tinker-light.webp" dark="/images/site-tinker-dark.webp" alt="acme-shop 的 Tinker 对话框：编辑器中是按 status 分组的 Order 查询，下方是其结果，一个包含 paid 18、pending 4 和 refunded 1 的集合" />

```sh
yerd tinker [SITE] -e <CODE>
```

| 参数 / 选项 | 说明 |
| --- | --- |
| `SITE` | 站点名称。默认为项目包含当前目录的站点。 |
| `-e`、`--execute <CODE>` | 要运行的代码，不含 `<?php`。传入 `-` 则从 stdin 读取。 |

```sh
cd ~/Sites/my-app
yerd tinker -e 'User::count()'
# 42

yerd tinker my-app -e 'config("app.env")'
# "local"

yerd tinker -e - < scripts/backfill.php
```

## 打印的内容 {#what-gets-printed}

- 代码自己打印的任何内容（`echo`、`dump()`、`print_r`）。
- **最后一个表达式**的值，显示方式与 Tinker REPL 相同，使用 Laravel 的 `dump()` 格式。`User::count()` 无需 `dump()` 就会打印 `42`。如果最后一条语句不是表达式（例如 `foreach`），则不打印值。

异常、解析错误、PHP 错误或 `n` 不为零的 `exit(n)` 都会以退出码 1 结束运行，并打印相应的消息。Ctrl-C 会取消运行；再按一次则停止等待。

使用 [`--json`](./#json-output) 时不会流式输出：`yerd` 会等待运行结束，然后打印最终的 `job_progress` 响应，收集到的输出位于 `log` 中。守护进程会保留一次运行最近的 5,000 行，因此如果一次运行在两次轮询之间打印的行数超过这个数量，最早的行会丢失。退出码与不使用 `--json` 时相同。

## 运行方式 {#how-it-runs}

守护进程在站点的项目根目录中，以**站点的 PHP 版本**及其 CLI 设置运行 `php artisan tinker`。代码通过 stdin 发送给 PHP，因此 PHP 进程的参数中绝不会包含它。使用 `-e '<code>'` 时，`yerd` 进程本身在运行期间的参数中仍包含代码；如果代码不能出现在进程列表中，请使用 `-e -` 并通过管道传入代码。运行 5 分钟后会被停止，代码大小上限为 256 KB。

项目需要安装 `laravel/tinker`，新的 Laravel 应用已包含它。如果缺少它，运行会被拒绝，并提示运行 `composer require laravel/tinker`。

::: info 不向 AI 智能体开放
Tinker 不通过 [MCP](./mcp) 提供：代理已经有 shell，而通过 Yerd 运行代码会成为一个新的入口。运行的输出还可能包含配置值或用户数据，因此守护进程也会在代理的 `job_status` 工具中隐藏 Tinker 运行。
:::

桌面应用会在自己的存储中为每个站点保留最近 20 个代码片段，因此可以从 **历史记录** 中重新运行。代码片段以纯文本存储，因此请避免粘贴不想被保存的机密信息。CLI 不保留历史记录；你的 shell 历史中已经有你运行过的命令。

<ThemedImage light="/images/site-tinker-history-light.webp" dark="/images/site-tinker-history-dark.webp" alt="Tinker 对话框中打开的“历史记录”菜单，列出 acme-shop 最近的六个代码片段，最新的在前" />
