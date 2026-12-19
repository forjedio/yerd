# HTTPS {#https}

`secure` 会把托管站点提升为关联条目，并使用本地证书颁发机构通过 HTTPS 提供该站点；`unsecure` 则停止通过 HTTPS 提供它。参见 [HTTPS 与证书](../../guide/https)。

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `yerd secure <NAME>` | 通过 HTTPS 提供站点（会把托管站点提升为关联条目）。 | `yerd secure blog` |
| `yerd unsecure <NAME>` | 停止通过 HTTPS 提供站点。 | `yerd unsecure blog` |

```sh
yerd secure blog      # https://blog.test is now served with a trusted cert
yerd unsecure blog    # back to http only
```

::: tip 提示
要让浏览器信任证书，本地 CA 必须安装到操作系统的信任存储中。运行一次 `sudo yerd elevate trust`（参见[提权](./elevation)）。
:::
