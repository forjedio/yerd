# 状态与诊断 {#status-diagnostics}

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd ping` | 检查守护进程是否存活（打印 `pong`）。 | `yerd ping` |
| `yerd status` | 显示守护进程、代理、DNS、端口、CA 和 PHP 健康状况的快照。 | `yerd status` |
| `yerd doctor` | 诊断常见问题并报告发现项。 | `yerd doctor` |
| `yerd doctor fix` | 尝试安全的、无需特权的修复（例如重启崩溃的 FPM 池）。 | `yerd doctor fix` |

```sh
yerd ping            # pong, if the daemon is up
yerd status          # one-screen health snapshot
yerd doctor          # report problems and remedies
yerd doctor fix      # apply safe automatic fixes, then list what still needs you
```

`yerd status` 会报告守护进程的 PID、运行时长和 RSS、版本、TLD、已绑定的 HTTP/HTTPS 端口（标出无 root 回退或正在运行的 macOS 端口转发器）、DNS 应答器地址、CA 信任状态和路径、解析器安装状态、平均负载、站点数量，以及按版本列出的 PHP 池（状态、PID、监听套接字、RSS、可用更新）。

`yerd doctor` 打印每个发现项时会带上严重程度标记（`✓` 正常、`⚠` 警告、`✗` 失败）、一行详情，以及在有补救措施时以 `→` 标出的补救措施。`yerd doctor fix` 先列出已应用的修复，再列出仍需手动处理的问题。

其中一个发现项是 `DomainShadowed`（`Warn`）：两个站点声明了同一个域名，因此一个站点的顶级域名被另一个站点遮蔽。补救方法是用 `yerd domain remove` 删除重复项，或用 `yerd domain primary` 把被遮蔽的站点改到一个空闲的域名上。

::: info 诊断的退出码
如果有任何发现项是 `Fail` 级别，`yerd doctor`（以及 `yerd doctor fix`）以 `1` 退出，否则以 `0` 退出。仅有 `Warn` **不会**导致退出码失败。这在文本模式和 `--json` 模式下都成立，因此 doctor 可以放心用于 CI 检查。

如果无法连接守护进程，`yerd doctor` 会做特殊处理：它不会报告通用的“无法连接守护进程”错误，而是给出一个合成的“守护进程未运行” **Fail** 发现项并以 `1` 退出，这样守护进程宕机会在 `--json` 和退出码中一致地显示为 doctor 失败。
:::

关于每项检查的说明，参见[诊断指南](../../guide/diagnostics)。
