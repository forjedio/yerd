# HTTPS 与证书 {#https-certificates}

Yerd 为每个 `.test` 站点提供真实且受信任的 HTTPS 证书，无需任何手动操作：不用 OpenSSL，不用 `mkcert`，也不用到处复制 `.pem` 文件。你只需在设置时信任一次本地证书颁发机构（CA），此后你启用 HTTPS 的每个站点都会在需要时立即获得一张新的、浏览器认可的证书。

本页说明其工作原理、如何按站点开关 HTTPS，以及一次性提权步骤中你授予的那一小部分信任。

## 简要说明 {#the-short-version}

```sh
# One-time: trust Yerd's local CA in your OS trust store (run via sudo).
sudo yerd elevate trust

# Per site: turn HTTPS on, then off.
yerd secure my-app      # -> https://my-app.test  (green padlock)
yerd unsecure my-app    # -> back to http://my-app.test only
```

运行 `elevate trust` 之后，`https://my-app.test` 在浏览器中会以有效证书加载：没有警告，也不需要点击添加例外。

## 自动 HTTPS 的工作原理 {#how-automatic-https-works}

Yerd 的 TLS 实现位于 `yerd-tls` crate 中，完全基于纯 Rust 库构建：

- **[rcgen](https://github.com/rustls/rcgen)** 负责生成并签署证书。
- **[rustls](https://github.com/rustls/rustls)** 在反向代理中终止 TLS。

整个技术栈中**没有任何 OpenSSL**，也不会调用 `mkcert`。签发证书只是一次库函数调用，而不是外部进程。

证书分为两层：

```mermaid
flowchart TD
    CA["Yerd Local CA<br/>（自签名根证书，只需信任一次）"] -->|签署| Leaf["按站点签发的叶证书<br/>（例如 my-app.test）"]
    Leaf -->|提供方| Proxy["rustls 反向代理"]
    Proxy --> Browser["你的浏览器（绿色锁形图标）"]
```

### 1. 本地证书颁发机构 {#_1-the-local-certificate-authority}

守护进程（`yerdd`）首次启动时，会生成唯一的本地 CA，即一张名为 **Yerd Local CA** 的自签名根证书，并将其证书和私钥保存在守护进程的数据目录中。私钥仅限你的用户账号访问（`0600`），公开证书则对所有人可读，但组用户和其他用户都*不可写*，这样信任辅助程序就能拒绝被篡改的文件。

这个 CA 刻意具备以下特性：

- 它使用 **ECDSA P-256** 密钥（显式固定，而不是沿用库的默认值）。
- 它被标记为 CA，且**路径长度约束为 0**，因此只能签署叶证书，永远不能签署中间 CA。
- 它的有效期约为自生成起 **10 年**。

CA 会基于其证书 DER 提供一个稳定的 **SHA-256 指纹**。凡是安装或检查信任的地方，都以这个指纹作为安全边界；磁盘上的文件名和任何显示值都只是便于阅读的标签。

::: info 一个 CA，多个站点
你永远不需要为每个站点生成 CA。每台机器只有一个 CA，所有站点证书都由它签署。这就是你只需信任一次的原因。
:::

### 2. 按站点签发的叶证书 {#_2-per-site-leaf-certificates}

Yerd **不会**为你尚未访问的站点预先签发证书。代理会在某个主机名**收到第一个 HTTPS 请求时按需**签发叶证书。守护进程证书存储内部的流程如下：

1. 一次 TLS 握手带着 SNI 主机名（例如 `my-app.test`）到达。
2. 存储先检查内存缓存。命中时，复用缓存的密钥。
3. **未命中**时，它请求 CA 为该主机名签发一张新的叶证书，把叶证书和密钥以 PEM 文件的形式保存在 CA 旁边，解析为 rustls 签名密钥并缓存，然后完成握手。

SNI 主机名会先经过规范化（去掉末尾的点并转为小写），因此 `my-app.test`、`MY-APP.TEST` 和 `my-app.test.` 都对应同一张缓存的证书。

每张叶证书都是现代的、仅使用 SAN 的证书：

- **没有通用名称（Common Name）**：身份完全由主体备用名称（SAN）表示，符合当前浏览器的要求。
- **扩展密钥用法：`serverAuth`**，以及 `digitalSignature` 和 `keyEncipherment` 密钥用法。
- 一个**颁发机构密钥标识符**，将其关联回 CA。
- 较短的有效期（略长于一年），起始时间略微提前，以容忍时钟偏差。
- 拥有**自己新生成的私钥**：叶证书的密钥从不与 CA 共享，也不在叶证书之间共享。

### 通配符 SAN {#wildcard-sans}

签发层除了接受裸主机名，也接受 `*.my-app.test` 这样的**通配符 DNS 名称**作为主体备用名称。SAN 条目会按 `IA5String`（ASCII）DNS 名称进行验证；非 ASCII 名称会被拒绝，并给出指向出错条目的明确错误。正因如此，一张证书就能在需要时同时覆盖一个站点及其子主机。使用 `yerd domain add <site> '*.<site>.test'` 为站点注册通配符域名时，就会签发通配符叶证书。

::: tip 为什么每个主机一张叶证书，而不是一张大证书
按需签发让证书的范围恰好限定在你实际使用的主机名上，也意味着添加新站点永远不需要重新信任任何东西：新的叶证书已经由你第一天就信任的 CA 签署。
:::

## 信任 CA（一次） {#trusting-the-ca-once}

在你把自签名 CA 加入信任存储之前，操作系统和浏览器都不会信任它。这个操作就是那个一次性步骤：

```sh
sudo yerd elevate trust
```

这是 HTTPS 中**唯一**需要 root 的部分，也是更大范围的一次性设置的一部分。哪些操作以特权运行以及原因，请参阅[提权与权限](./elevation)。

在底层，`yerd elevate trust` 自己并不执行特权操作。它向守护进程询问 CA 证书路径，验证该文件归你的用户所有且其他用户不可写，然后调用小巧、可审计的 **`yerd-helper`** 二进制文件，把 CA 安装到系统信任存储中。辅助程序只接收类型化参数，从不调用 shell，从不访问网络，只做一件事，然后退出。

CA 如何进入系统存储取决于平台：

| 平台 | `yerd-helper` 的操作 |
|---|---|
| macOS | `security add-trusted-cert -d -r trustRoot -k /Library/Keychains/System.keychain`（与 `mkcert` 的做法相同） |
| Debian / Ubuntu / Alpine | 写入 `/usr/local/share/ca-certificates`，然后运行 `update-ca-certificates` |
| RHEL / Fedora / CentOS | 写入 `/etc/pki/ca-trust/source/anchors`，然后运行 `update-ca-trust extract` |
| Arch | 写入 `/etc/ca-certificates/trust-source/anchors`，然后运行 `trust extract-compat` |

安装是**幂等**的。在 macOS 上，如果证书已经存在，`security` 会返回一个无害的非零退出码；Yerd 能识别这种情况（通过确认指纹确实在系统钥匙串中），并将其视为成功。真正的失败，例如取消了授权提示或钥匙串已锁定，仍会作为错误报告。

### Firefox 和其他 NSS 应用 {#firefox-and-other-nss-apps}

Firefox（以及其他一些工具）**不使用操作系统的信任存储**。它们为每个配置文件维护自己的 NSS 证书数据库。Yerd 会单独处理这一点：它可以使用 `certutil` 把 CA 安装到发现的每个 NSS 数据库中，包括 Firefox 配置文件和 `~/.pki/nssdb`。

这一步是**尽力而为**的：

- 如果 `PATH` 中没有 `certutil`，Yerd 会记录日志并继续，而不是让整个操作失败。（安装发行版的 NSS 工具，通常是 `libnss3-tools`，即可启用 Firefox 信任。）
- 每个配置文件的结果单独记录，因此缺少某个数据库不会影响其他数据库。

::: warning Firefox 仍然警告？请安装 certutil
如果 Chrome/Safari 显示正常，而 Firefox 显示证书警告，几乎可以肯定是因为没有 `certutil`，NSS 安装被跳过了。安装它，然后重新执行信任步骤。
:::

## PHP 与本地 CA {#php-and-the-local-ca}

运行 `sudo yerd elevate trust` 后，浏览器和 shell 中的 `curl` 会立即信任 `.test` 的 HTTPS，因为它们读取操作系统的信任存储。**内置的 PHP 则不同**：它根据自己的 OpenSSL 证书包来验证 TLS，而不是系统钥匙串。如果不加处理，即使浏览器一切正常，PHP 向启用了 HTTPS 的 `.test` 站点发起的 HTTPS 调用也会失败：

```php
Http::get('https://site-b.test/api/example');
// cURL error 60: SSL certificate problem: unable to get local issuer certificate
```

Yerd 会自动解决这个问题。守护进程启动时，会在数据目录中写入一个托管的证书包 `cacert.pem`，其中包含主机的公共根证书**以及** Yerd CA，并通过 `openssl.cafile` 和 `curl.cainfo` 让内置 PHP 使用它，FPM（提供服务的应用）和 CLI（`artisan`、`tinker`、`composer`）都会生效。之后，Laravel 的 `Http`/Guzzle、`file_get_contents('https://…')` 和 curl 都会像浏览器一样验证 `.test` 证书。

::: info 绝不牺牲公共 HTTPS
托管的证书包始终包含主机的公共根证书，因此 PHP 仍能验证真实互联网上的 HTTPS（Composer、外部 API）。如果 Yerd 找不到任何主机根证书，它会刻意保持 PHP 的默认信任存储不变，以免破坏公共 HTTPS，`yerd doctor` 也会将此标记出来。
:::

如果 Yerd 升级后，PHP 向 `.test` 站点发起的 HTTPS 调用仍然报 `cURL error 60`，最可能的原因是守护进程尚未重启（证书包在启动时写入）。运行 `yerd doctor`：它会检测到缺失或过期的证书包，并可以重建它：

```sh
yerd doctor        # reports "PHP doesn't trust the local CA" if wrong
yerd doctor fix    # rebuilds cacert.pem
```

如果要在 shell 中直接调用 `php`，请运行 `yerd path install` 确保 Yerd 的环境已配置好（它会导出 `PHPRC`，让 CLI 读取 Yerd 的 `php.ini`）。

## 按站点开关 HTTPS {#turning-https-on-and-off-per-site}

HTTPS 是按站点设置的开关。两个命令都接收站点**名称**（而不是 URL）：

```sh
yerd secure my-app      # serve my-app over HTTPS
yerd unsecure my-app    # stop serving my-app over HTTPS
```

| 命令 | 效果 |
|---|---|
| `yerd secure <site>` | 将站点标记为启用 HTTPS。（对于托管站点，这会把它转为一个显式的关联条目，让该标记有地方保存。） |
| `yerd unsecure <site>` | 清除 HTTPS 标记，站点只通过普通 HTTP 提供服务。 |

两者都是普通的**非特权**命令：它们只是轻量的 CLI 调用，由守护进程应用到其站点配置上。启用或关闭站点的 HTTPS 不需要 `sudo`；唯一的特权步骤是信任 CA，而你已经做过一次了。

你可以一眼看出哪些站点已启用 HTTPS：

```sh
yerd sites
```

站点列表会显示每个站点的类型、PHP 版本、文档根目录，以及是否已启用 HTTPS。要获取守护进程的完整快照（包括 CA 是否已在系统存储中受信任），请使用：

```sh
yerd status
```

如果 `yerd status` 报告 CA 未受信任，就该运行 `sudo yerd elevate trust` 了。Yerd 的诊断也会提示你这样做：

```sh
yerd doctor
```

::: tip 任何地方都可以加 --json
每个命令都接受 `--json` 以输出机器可读的结果，便于编写站点设置脚本或将 Yerd 接入 CI。
:::

## 移除信任 {#removing-trust}

如果你想把 CA 从信任存储中移除，撤销提权即可：

```sh
sudo yerd unelevate trust
```

这同样是幂等的：如果在系统存储中找不到 CA 的指纹，就没有需要移除的内容，命令会静默成功。

## 另请参阅 {#see-also}

- [提权与权限](./elevation)：完整的一次性设置模型，以及 `yerd-helper` 的特权边界。
- [站点](./sites)：托管、关联和管理你启用 HTTPS 的站点。
- [DNS 与 .test 域名](./dns)：`*.test` 最初是如何到达代理的。
- [CLI 参考](../reference/cli/)：所有命令和参数。
- 源代码：GitHub 上的 [`yerd-tls`](https://github.com/forjedio/yerd/tree/main/crates/yerd-tls) 和 [`yerd-helper`](https://github.com/forjedio/yerd/tree/main/bin/yerd-helper)。
