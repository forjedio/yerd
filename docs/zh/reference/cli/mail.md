# 邮件 {#mail}

`yerd mail` 命令用于查看 Yerd 内置邮件捕获 SMTP 服务器所捕获的邮件。该服务器运行在 [`yerdd` 守护进程](../../guide/daemon)中，默认在 `127.0.0.1:2525` 上启用；把应用的邮件发送器指向它，应用发出的每封邮件都会保存在本地供你查看。[邮件捕获指南](../../guide/mail)介绍了其工作模型以及如何接入应用；本页是命令参考。

::: info 捕获的邮件仅保存在本地
捕获服务器只接收不转发，它不是中继，任何邮件都不会被转发出去。即使捕获已禁用，已保存的邮件仍然可以列出和清除，因此无论监听器当前是否已绑定，这些命令都能使用。
:::

## 命令 {#commands}

| 命令 | 说明 |
| --- | --- |
| `yerd mail list` | 列出已捕获的邮件（最新的在前）。 |
| `yerd mail show <ID>` | 显示一封已捕获邮件的邮件头和正文。 |
| `yerd mail clear` | 删除所有已捕获的邮件。 |

```sh
yerd mail list
yerd mail show 000003
yerd mail clear
```

## `yerd mail list` {#yerd-mail-list}

以制表符分隔的表格输出所有已捕获的邮件，**最新的在前**，共三列：`ID`、`FROM` 和 `SUBJECT`。

```sh
yerd mail list
# ID      FROM                        SUBJECT
# 000003  Example <hi@example.com>    Password Reset
# 000002  shop@acme.test              Your order shipped
# 000001  no-reply@acme.test          Welcome
```

- `ID` 是一个补零的单调递增计数器（即磁盘上 `<id>.eml` 文件名去掉扩展名的部分）。ID 永不重复使用，即使执行 `clear` 之后也是如此，因此只要邮件仍被保留，一个 ID 始终指向同一封邮件。
- 没有主题的邮件显示为 `（无主题）`。
- 邮件头中的制表符、回车符和换行符会被替换为空格，因此折叠或多行的邮件头不会破坏表格。
- 如果没有捕获到任何邮件，命令会输出 `暂无捕获的邮件`。

## `yerd mail show <ID>` {#yerd-mail-show-id}

按 ID 显示一封已捕获的邮件。`<ID>` 是 `yerd mail list` 中 `ID` 列的值。

```sh
yerd mail show 000003
# From:    Example <hi@example.com>
# To:      you@app.test
# Subject: Password Reset
#
# Your OTP is 416063.
```

输出依次为 `发件人：`、`收件人：` 和 `主题：` 邮件头，一个空行，然后是邮件解码后的**文本正文**。正文已经过 MIME 解码（字符集和传输编码均已处理）。

| 邮件内容 | `show` 的输出 |
| --- | --- |
| 包含纯文本正文 | 解码后的文本正文。 |
| 仅含 HTML（没有文本部分） | `（仅含 HTML 的邮件，请在桌面应用中打开）` |
| 两种正文都没有 | `（空邮件）` |

::: tip HTML 正文在桌面应用中渲染
CLI 有意不输出原始 HTML。要阅读仅含 HTML 的邮件（包括内嵌图片等全部内容），请在[桌面应用](../../guide/desktop-app)的**邮件**视图中打开它，该视图会在沙盒查看器中渲染邮件。
:::

## `yerd mail clear` {#yerd-mail-clear}

删除**所有**已捕获的邮件并输出 `ok`。

```sh
yerd mail clear
```

这会删除所有已保存的 `.eml` 文件。ID 计数器**不会**重置，因此之后捕获的邮件绝不会复用已清除邮件的 ID。

::: warning CLI 不支持逐封删除
`yerd mail clear` 要么全部删除，要么不删除。要删除单封邮件，请使用[桌面应用](../../guide/desktop-app)中的**邮件**视图。
:::

## JSON 输出 {#json-output}

每个命令都接受全局 `--json` 标志，以输出机器可读的结果：

```sh
yerd mail list --json          # {"type":"mails","mails":[ ... ]}
yerd mail show 000003 --json   # {"type":"mail","mail":{ ... }}
```

`yerd mail list --json` 输出 IPC 响应信封 `{"type":"mails","mails":[ ... ]}`，其中 `mails` 的每个元素是一封已捕获邮件的元数据（`id`、`from`、`to`、`subject`、`date_epoch`、`read`）。`yerd mail show <id> --json` 输出 `{"type":"mail","mail":{ ... }}`，其中 `mail` 是完整解码后的邮件，包括所有 `headers`、`html_body` 和 `text_body`（视邮件包含哪种而定），以及邮件含有非内嵌文件部分时的 `attachments`（为空时省略）。`date_epoch` 是邮件的 `Date:`，以 Unix 纪元秒表示；缺失或无法解析时为 `0`。

## 另请参阅 {#see-also}

- [邮件捕获指南](../../guide/mail)：什么是邮件捕获，以及如何让应用指向它
- [配置参考](../configuration)：`[mail]` 表（`enabled`、`port`）
- [yerd-mail](/developer/crates/yerd-mail)：这些命令背后的 crate
