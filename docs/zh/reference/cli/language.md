# 语言 {#language}

`yerd language` 显示或设置界面语言。由守护进程存储在 [`yerd.toml`](../configuration#language) 中的同一个设置，决定 `yerd` CLI、桌面应用（窗口、托盘和菜单）以及守护进程自身消息所用的语言。

## 命令 {#commands}

| 命令 | 说明 |
| --- | --- |
| `yerd language` | 打印当前语言。守护进程停止时也可使用。 |
| `yerd language <en\|fr\|es\|nl\|de\|zh>` | 切换为英语、法语、西班牙语、荷兰语、德语或简体中文。需要守护进程正在运行。 |

两者都接受 `--json`，此时打印 `{"language":"fr"}`。

## 示例 {#examples}

```sh
yerd language          # Language: English (en)
yerd language fr       # Langue définie sur Français (fr).
yerd language es       # Idioma cambiado a Español (es).
yerd language nl       # Taal ingesteld op Nederlands (nl).
yerd language de       # Sprache auf Deutsch (de) gesetzt.
yerd language zh       # 已将语言设为简体中文（zh）。
```

确认信息会以新语言打印。桌面应用会在几秒内跟随更改；下一个 `yerd` 命令会立即使用新语言。

## 语言的选择方式 {#how-the-language-is-chosen}

- **已保存的偏好**。`yerd.toml` 中的 `language` 优先。
- **自动选择**。首次启动时，如果 Yerd 支持操作系统的语言，守护进程会保存该语言。例如，`fr_CA` 会选择法语。在 macOS 上，shell 中中性的 `LANG=C` 或 `LC_ALL=C` 会回退到系统语言。
- **中文区域设置**。显式的书写系统优先于地区。`Hans` 选择简体中文（即使是 `zh-Hans-TW`），`Hant` 表示繁体中文（即使是 `zh-Hant-CN`）。没有书写系统时，只有 `zh`、`zh-CN`（包括 `zh_CN.UTF-8`）、`zh-SG` 和 `zh-MY` 会选择简体中文。对于繁体中文（包括 `zh-TW`、`zh-HK` 和 `zh-MO`）以及其他不受支持的区域设置，Yerd 使用英语，并保持 `language` 未设置，以便在之后的启动中选用受支持的语言。
- **从没有语言功能的版本升级**：Yerd 保持英语。可以用 `yerd language` 或在设置中更改。
- **提权命令**（`sudo yerd …`、`pkexec yerd …`）读取调用者用户的设置，而不是 root 的设置。

也可以在桌面应用的 **设置 › 外观 › 语言** 中更改语言，或者在守护进程运行之前，在首次运行引导的第一个页面上更改（守护进程启动后会保存该选择）。

## 保持英文的内容 {#what-stays-english}

翻译后的文本是给人看的，因此脚本可能解析的内容都保持原样：`--json` 输出、错误 `code`、MCP 工具名称、日志文件、作业输出中的 `warning:` / `failed:` / `error:` 前缀，以及 `yerd sites` 和 `yerd services` 等制表符分隔列表的列标题和状态值（这些列表中的自由文本备注会被翻译）。Yerd 运行的其他工具（Composer、npm、PHP、cloudflared 等）的输出不会被翻译，消息中引用的技术原因（例如操作系统错误）也保持英文。`clap` 自身的 `--help` 选项说明、`[possible values: …]` 标签和参数解析错误也保持英文。
