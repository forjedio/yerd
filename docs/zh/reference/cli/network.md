# 网络 {#network}

`yerd network proxy` 控制 Yerd 自身下载、更新检查以及它所运行的工具使用的出站 HTTP 代理。检测机制、绕过列表和凭据的工作方式请参阅[出站代理指南](/zh/guide/corporate-networks)。

## 命令 {#commands}

| 命令 | 说明 |
| --- | --- |
| `yerd network proxy status` | 显示模式、正在使用的代理（密码已隐去）及其来源，以及绕过列表。 |
| `yerd network proxy set <URL> [--https <URL>] [--no-proxy <HOSTS>]` | 使用手动代理。除非指定 `--https`，否则 HTTPS 使用同一个代理。`--no-proxy` 接受以逗号分隔的列表，并替换你的绕过条目。 |
| `yerd network proxy system` | 自动检测代理（默认）。已保存的手动 URL 会保留。 |
| `yerd network proxy off` | 直接连接，忽略代理环境变量。已保存的手动 URL 会保留。 |
| `yerd network proxy test` | 重新检测代理（包括你的登录 shell），并通过它获取 `https://files.yerd.app/latest.json`。失败时以 `1` 退出。 |

所有命令都接受 `--json`，以 JSON 格式输出守护进程的响应。

## 示例 {#examples}

```sh
yerd network proxy set http://proxy.corp:3128 --no-proxy corp.com,10.0.0.0/8
yerd network proxy set http://alice:s3cret@proxy.corp:3128
yerd network proxy set http://127.0.0.1:3128      # a local px or cntlm
yerd network proxy status
yerd network proxy test
```

`URL` 为 `http://` 或 `https://`，可带可选的 `user:password@` 和端口。协议默认为 `http`，端口默认为 80 或 443。路径、查询字符串和 SOCKS URL 会被拒绝。
