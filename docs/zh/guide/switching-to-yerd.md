---
description: 从 Laravel Herd、Valet 或 Lerd 切换到 Yerd 的分步指南：先停止其他工具的服务，再为 Yerd 提权、进行验证，以及如何干净地切换回去。
---

# 切换到 Yerd {#switching-to-yerd}

Yerd、[Laravel Herd](https://herd.laravel.com)、[Valet](https://laravel.com/docs/valet) 和 [Lerd](https://github.com/lerd-env/lerd) 都为本地开发承担同样的系统级工作，这意味着它们都要使用**同样的三项系统资源**：

- **80 和 443 端口**：每个端口同一时间只能由一个进程监听。
- **`*.test` 解析器**：每个 TLD 只有一条系统解析器路由（macOS 上是 `/etc/resolver/test`，Linux 上是 systemd-resolved/NetworkManager 配置片段）。
- **受信任的本地 CA**：每个工具都会把自己的 CA 安装到系统信任存储中。

由于这些资源都只能有一个所有者，**两个工具无法同时运行**，否则会争夺端口和 DNS。因此，切换主要就是干净地交接这三样东西：停止旧工具，让 Yerd 接管端口和解析器，并且（如果你以后要切换回去）再把它们交还。

::: tip 唯一的规则
**在运行 `sudo yerd elevate` 之前，先停止其他工具的服务**。其余都是细节。
:::

还在犹豫？看看 Yerd [与 Herd、Lerd、Flock 和 EnvKit 的对比](/zh/vs/)。

本指南适用于切换*你已经用于 PHP 开发的机器*。在全新的机器上没有什么需要迁移的，只需按照[快速上手](./getting-started)操作即可。

## 开始之前 {#before-you-start}

- **你的项目代码是安全的。** 这些工具都不拥有你的源代码，它们只是提供目录。切换改变的是*由谁提供* `*.test`，而不是你的文件。你无需移动或复制任何项目。
- **PHP 版本不会沿用。** Yerd 安装自己的[预编译 PHP 构建](./php-versions)；它不会复用 Herd、Valet 或 Homebrew 的 PHP。[快速上手](./getting-started)会带你安装所需的版本。
- **可以保留旧工具。** 试用 Yerd 不必卸载 Herd、Valet 或 Lerd，只是不能让两者同时*提供服务*。保留旧工具能让切换回去变得轻而易举。
- **站点设置可以一起带过来。** Yerd 可以从 Herd、Valet、Lerd、Flock 和 EnvKit [导入](./importing-from-other-tools)每个项目的 PHP 版本、HTTPS、域名和服务，写入 `.yerd.toml`。它只读取其他工具的文件，因此请在卸载该工具之前运行导入。

::: warning 子域名默认只匹配根域名
如果你依赖 Valet 或 Herd 隐式解析站点的*任意*子域名（`api.my-app.test`、`admin.my-app.test` 等），请注意在 Yerd 中，站点默认只响应其确切的根域名 `my-app.test`。请显式注册你需要的子域名，或用 `yerd domain add my-app '*.my-app.test'` 恢复以前的通配行为。请参阅[域名参考](../reference/cli/domains)。
:::

## 第 1 步：停止其他工具 {#step-1-stop-the-other-tool}

停止当前提供 `*.test` 的工具，让它释放 80/443 端口并停止响应 `.test` DNS。选择你的工具：

### 从 Laravel Herd 切换 {#from-laravel-herd}

Herd 以后台服务的形式运行 `nginx` + `dnsmasq`。

- **退出 Herd**（或在应用中暂停或停止它的服务），**或者**在终端中运行：
  ```sh
  herd stop          # stop Herd's nginx/php/dnsmasq services
  ```
- Herd 可能会在登录时重新启动它的服务。如果你打算彻底切换，请完全退出 Herd（并考虑将它从登录项中移除），以免下次重启时它再次占用 80 端口。

### 从 Laravel Valet 切换 {#from-laravel-valet}

Valet 通过 Homebrew 运行 `nginx` + `dnsmasq`。

```sh
valet stop         # stop nginx + dnsmasq (releases 80/443 and *.test DNS)
```

如果想更进一步，让 Valet 也移除它自己的 DNS 和回环钩子：

```sh
valet uninstall    # removes Valet's nginx/dnsmasq config (keeps your sites list)
```

`valet stop` 足以完成切换；`valet uninstall` 用于永久迁移。请在 `valet uninstall --force` 之前运行 `yerd migrate valet`，因为前者会删除 `~/.config/valet`，连同 Yerd 导入所需的站点列表一起删除。

### 从 Lerd 切换 {#from-lerd}

Lerd 在 **rootless Podman 容器**中运行你的技术栈。

```sh
lerd stop          # stop Lerd's containers (frees 80/443)
```

如果仍有残留容器占用端口，直接用 `podman stop <name>` 停止它（可用 `podman ps` 找到它）。

### 其他工具 {#any-other-tool}

原则相同：**停止所有监听 80/443 并响应 `*.test` 的程序**。要找出占用端口的程序：

```sh
# macOS / Linux - who holds 80 and 443?
sudo lsof -nP -iTCP:80 -sTCP:LISTEN
sudo lsof -nP -iTCP:443 -sTCP:LISTEN
```

## 第 2 步：安装 Yerd {#step-2-install-yerd}

停止其他工具后，按照 **[快速上手](./getting-started)** 安装 Yerd，并完成首次运行的引导流程：它会在应用中安装并启动守护进程、安装 PHP 版本并托管一个项目目录。

然后把你的站点迁移过来：站点页面上的**从…导入**，或 `yerd migrate herd`（或 `valet`、`lerd`、`flock`），会托管同样的目录、关联同样的站点，并写入每个项目的设置。请参阅[从其他工具导入](./importing-from-other-tools)。

所有这些都可以在提权**之前**完成：未提权时，Yerd 在[无需 root 的回退端口](./elevation#the-rootless-fallback) `8080`/`8443` 上提供服务，因此你可以在旧工具停止期间进行检查（`http://my-app.test:8080`）。

## 第 3 步：为 Yerd 提权 {#step-3-elevate-yerd}

把这三个系统钩子交给 Yerd。在桌面应用中，这就是 **诊断 › 修复全部** 按钮；在终端中运行：

```sh
sudo yerd elevate          # trust the CA · route *.test · allow 80/443
```

这会信任 Yerd 的本地 CA，将 `*.test` 解析器指向 Yerd 的 DNS，并让守护进程在 80/443 上提供服务（macOS 上使用 launchd 端口转发器，Linux 上使用 `setcap`）。每个步骤的具体作用请参阅[提权与权限](./elevation)。

::: tip macOS 会备份你原来的解析器
在 macOS 上，如果 `/etc/resolver/test` 已经存在（Valet 或 Herd 的遗留文件），`yerd elevate resolver` 会在替换前**保存备份**，这样[切换回去](#switching-back)时就能精确恢复你之前的 DNS。Linux 没有备份机制；配置片段只是被添加或移除。
:::

## 第 4 步：验证 {#step-4-verify}

```sh
yerd doctor        # checks CA trust, the *.test resolver, ports, PHP, and sites
```

`doctor` 是判断切换是否干净的依据。请留意：

- **`ForeignWebListener`**：*Yerd 以外*的程序仍占用着 80 或 443 端口。这说明旧工具没有完全停止（回到[第 1 步](#step-1-stop-the-other-tool)）。Yerd 通过检查端口上是否有自己的 `Server: yerd` 标记来发现这种情况。
- **端口回退到了 8080/8443**：提权没有拿到特权端口（通常也是同样的原因）。请再次停止其他工具，并重新运行 `sudo yerd elevate ports`。
- **解析器或 CA 未配置**：重新运行对应的 `sudo yerd elevate <target>`。

然后打开 `https://my-app.test`，锁标一应俱全。

::: warning 刷新 DNS 或重启浏览器
解析器更改后，你的系统或浏览器可能仍缓存着旧的结果（或者上一个工具留下的 HSTS 或重定向）。如果 `.test` 站点无法解析或显示证书警告：

```sh
# macOS - flush the DNS cache
sudo dscacheutil -flushcache; sudo killall -HUP mDNSResponder
```

在 Linux 上，Yerd 会替你重新加载检测到的受支持解析器管理器。如果某个站点卡在旧的 CA 或 HTTPS 重定向上，请重启浏览器。
:::

## 并行运行（不切换） {#running-side-by-side-without-switching}

如果你只想*试用* Yerd 而不放弃当前的工具，**请不要提权**。让其他工具继续占有 80/443 和 `*.test`，并通过 Yerd 的无需 root 端口访问它的站点：

- `http://my-app.test:8080` / `https://my-app.test:8443`

这样可以避免任何冲突，但这只是试用模式，而不是“直接输入网址就行”的体验。要让 Yerd 成为默认工具，请停止其他工具并提权。

## 切换回去 {#switching-back}

切换回去就是反向操作：把这三个钩子交还给其他工具。

1. **撤销 Yerd 的提权**，让它释放解析器、CA 信任和端口：
   ```sh
   sudo yerd unelevate        # revert all three
   ```
   - 在 **macOS** 上，`unelevate resolver` 会**恢复第 3 步中创建的解析器备份**（让 DNS 回到使用 Yerd 之前的状态），`unelevate ports` 会移除端口转发器。如果你使用过[局域网访问](../reference/cli/lan)，还要运行 `sudo yerd unelevate lan`，否则局域网转发器会继续占用 80/443，其他工具就无法绑定它们。
   - 在 **Linux** 上，它会移除该 TLD 的 systemd-resolved 和 NetworkManager 解析器配置片段，但只要另一个 Yerd TLD 仍在使用共享的 NetworkManager 开关，就会保留它。`setcap` 没有干净的逆操作，因此 `unelevate ports` 只会打印手动命令（`sudo setcap -r <path-to-yerdd>`）；保留它无害，但如果想彻底移除，请运行该命令。

2. **停止 Yerd 的守护进程**，以免其他工具启动时它仍占用端口：
   ```sh
   yerd stop          # or quit the desktop app (which stops the daemon)
   ```

3. **重新启动其他工具的服务**，让它重新接管端口、DNS 和它自己的 CA：
   ```sh
   valet start        # Valet  (or `valet install` if you uninstalled it)
   # herd start / launch Herd
   # lerd start
   ```

4. **刷新 DNS**（参阅上面的警告）并重启浏览器。

::: tip 同时信任两个 CA 没有问题
切换回去并*不要求*移除 Yerd 的 CA：系统存储中有多个受信任的本地 CA 是无害的（浏览器会信任其中任何一个签发的证书）。如果想让存储保持整洁，`sudo yerd unelevate trust` 会移除 Yerd 的 CA；助手只会移除主题为 `Yerd Local CA` 的证书，绝不会动其他任何人的根证书。
:::

## 彻底移除 Yerd {#removing-yerd-entirely}

如果你不打算回来，请执行完整卸载：它会在删除二进制文件**之前**运行同样的 `unelevate`（全部三个目标），这样在 `yerd-helper` 仍然存在时就能撤销这些系统更改：

```sh
sudo yerd uninstall        # un-elevates, then removes daemon, config, data, binaries
```

请**使用 `sudo`** 运行：助手一旦删除，信任、解析器和端口的更改就无法撤销。请参阅[卸载参考](../reference/cli/uninstall)。

## 另请参阅 {#see-also}

- [快速上手](./getting-started)：安装与第一个站点
- [从其他工具导入](./importing-from-other-tools)：迁移每个站点的设置
- [提权与权限](./elevation)：`elevate`/`unelevate` 具体更改了什么
- [DNS 与 .test 域名](./dns)：`*.test` 解析的工作原理
- [HTTPS 与证书](./https)：本地 CA 和按站点签发的证书
- [诊断](./diagnostics)：`yerd doctor` 及其检查内容
