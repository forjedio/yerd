# Yerd 是什么？ {#what-is-yerd}

Yerd 是一个快速、无需 root 的开源本地 PHP 开发环境。它通过 HTTP 和 HTTPS 在 `.test` 域名上提供你的项目，为每个站点运行不同的 PHP 版本，并由一个小巧的后台守护进程统一管理一切。无需 Docker，日常工作无需 `sudo`，无需订阅。

如果用过 [Laravel Herd](https://herd.laravel.com)，你一定明白它的吸引力：打开 `https://my-app.test` 就能直接用，PHP 版本正确，证书受信任，毫不费事。Yerd 做的是同样的事，支持 macOS 和 Linux，而且完全开源。

<ThemedImage light="/images/overview-light.webp" dark="/images/overview-dark.webp" alt="Yerd 桌面应用的概览仪表盘" />

## 为什么选择 Yerd？ {#why-yerd}

用传统方式搭建本地 PHP 环境，意味着要把 Web 服务器、DNS 工具、证书流程以及某种切换 PHP 版本的方法拼凑在一起。Docker 隐藏了这些连线，代价却是拉取镜像和一台你并不想要的虚拟机。Yerd 用普通的原生进程给你同样的结果：

- **零配置站点。** 把项目放进托管目录，它立即就能通过 `<name>.test` 访问，无需配置文件，无需虚拟主机。[站点 →](./sites)
- **开箱即用的 HTTPS。** Yerd 按需为每个站点签发受信任的证书：绿色锁标，没有浏览器警告，也不用折腾 `mkcert`。[HTTPS →](./https)
- **任意 PHP 版本，按站点设置。** 需要多少版本就安装多少，并让每个项目使用它需要的那个版本。[PHP 版本 →](./php-versions)
- **天生无需 root。** 完成一次性设置后，不再有任何东西以管理员身份运行：守护进程、CLI 和应用都以你的身份运行。[提权 →](./elevation)
- **小巧且原生。** 一个小巧的守护进程（不到 32 MB），没有容器，没有虚拟机，没有 Electron。PHP 构建只在你需要时才下载。
- **功能齐全。** 数据库、缓存和搜索（MySQL、MariaDB、PostgreSQL、MongoDB、通过 Valkey 提供的 Redis、Meilisearch）、邮件捕获、Laravel 调试输出实时推送，以及通过 Cloudflare Tunnel 一键公开[共享](./sharing)，都是内置功能，而非外挂插件。
- **同样支持 Laravel Rust 应用。** [Laravel Rust](./laravel-rust) 项目同样获得 `.test` 域名和 HTTPS。打开站点时，Yerd 会构建并运行应用自带的服务器，无需任何设置。[Laravel Rust →](./laravel-rust) [Laravel Go](./laravel-go) 应用也以同样的方式提供服务。
- **自我诊断。** 内置健康检查会显示哪里出了问题，并替你修复安全的问题。[诊断 →](./diagnostics)

## 一个工具，两种操控方式 {#one-tool-two-ways-to-drive-it}

Yerd 的内部是一个掌管一切的后台守护进程：你的站点、PHP、HTTPS 和 DNS。你可以随意选择操控方式：

- **[桌面应用](./desktop-app)**：一个原生托盘应用（如上图所示），或
- **[`yerd` 命令行](../reference/cli/)**：一等公民，完全可脚本化。

两者都只是同一个守护进程的客户端，因此在一处所做的更改会立即在另一处显示出来，它们对正在运行的内容永远不会有分歧。

## 工作原理 {#how-it-works}

当你打开 `https://my-app.test` 时：

1. Yerd 内置的 DNS 将 `*.test` 解析到你自己的机器（`127.0.0.1`）。
2. 它的反向代理将地址匹配到某个站点，并把请求交给正确的 PHP 版本。
3. 对于已启用安全连接的站点，它使用 Yerd 自己的本地证书颁发机构签发的证书提供 HTTPS：信任一次，处处有效。

这就是完整的路径，而且全部都在这一个守护进程之内。对内部实现感兴趣？请参阅[架构](/developer/architecture)概述。

## 快速体验 {#a-quick-taste}

```sh
yerd install php 8.5          # grab a PHP version
yerd park ~/Sites             # serve every project in a folder
yerd secure my-app            # turn on trusted HTTPS
# open https://my-app.test - done
```

[快速上手](./getting-started)指南会从一台全新的机器开始，带你走完整个过程。

## Yerd 适合谁 {#who-yerd-is-for}

- **PHP 和 Laravel 开发者**，希望在 macOS 或 Linux 上获得 Herd 风格的 `.test` 站点和受信任的 HTTPS。
- **需要同时使用多个 PHP 版本的人**，每个项目需要特定的版本。
- **不想为本地开发运行 Docker 的人**，更喜欢轻量的原生进程。
- **崇尚开源的开发者**，想要一个可以阅读、审计并参与贡献的工具。

## 后续步骤 {#next-steps}

- [快速上手](./getting-started)：安装 Yerd 并提供你的第一个站点。
- [功能](./desktop-app)：逐个界面浏览 Yerd 的全部功能。
- [对比](/zh/vs/)：Yerd 与 [Laravel Herd](/zh/vs/laravel-herd)、[Lerd](/zh/vs/lerd)、[Flock](/zh/vs/flock) 和 [EnvKit](/zh/vs/envkit) 的比较。
