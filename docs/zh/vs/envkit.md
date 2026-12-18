---
layout: CompareLayout
pageClass: compare-page
slug: envkit
title: EnvKit 替代方案：Yerd vs EnvKit
description: 在比较 EnvKit 和 Yerd？两者都是免费的本地 PHP 环境。Yerd 基于 MIT 许可证开源，小巧且原生，提供 arm64 Linux 构建和无界面安装。一份客观的 Yerd 与 EnvKit 对比。

hero:
  pill: 对比 · 2026 年 12 月更新
  lines:
    - YERD VS ENVKIT：
  accent: 生来开源。
  tagline: EnvKit 和 Yerd 都是免费的一体化本地 PHP 技术栈。EnvKit 是闭源的。Yerd 采用 MIT 许可证，基于一个小巧的 Rust 守护进程构建，代码可以从头读到尾。
  actions:
    - theme: brand
      text: 开始使用 →
      link: /zh/guide/getting-started
    - theme: alt
      text: 对比功能
      link: '#features'

verdict:
  yerd:
    title: 以下情况选择 Yerd
    points:
      - 想要获得源代码，并且许可证允许 fork 和分发。
      - 在 arm64 上运行 Linux，或想在服务器上以无界面模式运行 Yerd。
      - 想通过自己的域名，或通过 ngrok 或 zrok 共享站点。
      - 想要一个可以从头读到尾的小巧 Rust 守护进程。
  them:
    title: 以下情况选择 EnvKit
    points:
      - 使用 Windows。EnvKit 可以在 Windows 上运行，而 Yerd 目前还不支持。
      - 需要 Typesense、Memcached、Apache 或 FrankenPHP，或者一键使用 phpMyAdmin 和 pgAdmin。
      - 想在应用内使用 Git 面板。
      - 正在从 Laragon、XAMPP 或 WampServer 迁移，需要导入工具。

table:
  eyebrow: 逐项对比
  heading: 都免费，只有一个开源。
  sub: 两者都为每个项目提供受信任的 .test 域名、独立的 PHP 版本、数据库和邮件捕获。以下是它们的区别。
  caption: Yerd 与 EnvKit 的功能对比
  columns:
    - name: Yerd
      primary: true
    - name: EnvKit
  groups:
    - name: 平台与许可证
      rows:
        - feature: 价格
          cells: [免费, 免费]
        - feature: 开源（MIT）
          cells: [yes, 'no: 闭源']
        - feature: macOS（Apple Silicon）
          cells: [yes, yes]
        - feature: Linux
          cells: ['yes: x86-64 和 arm64', 'partial: 仅 x86-64']
        - feature: Windows
          cells: ['no: 计划中', yes]
        - feature: 面向服务器和 CI 的无界面安装
          cells: [yes, '未见文档说明']
    - name: 站点与运行时
      rows:
        - feature: 带受信任 HTTPS 的 .test 域名
          cells: [yes, yes]
        - feature: 按站点设置 PHP 版本
          cells: [yes, yes]
        - feature: 按站点设置 Node 版本
          cells: [yes, yes]
        - feature: 可选择 Web 服务器
          cells: ['no: 内置代理', 'yes: nginx、Apache、Caddy、FrankenPHP']
        - feature: 按站点运行队列工作进程、调度器和 Vite
          cells: ['yes: 收到请求时启动，空闲时停止', yes]
        - feature: Laravel Rust 和 Laravel Go 应用
          cells: [yes, 'yes: 测试版']
        - feature: 命令行
          cells: [yes, yes]
        - feature: 可提交的项目文件
          cells: ['yes: .yerd.toml', 'yes: envkit.json']
        - feature: 导入 envkit.json 设置
          cells: ['yes: 一次导入一个项目', '不适用']
    - name: 服务与调试
      rows:
        - feature: MySQL、MariaDB、PostgreSQL、Redis
          cells: [yes, yes]
        - feature: Meilisearch 和 S3 存储
          cells: [yes, yes]
        - feature: MongoDB
          cells: [yes, yes]
        - feature: Typesense、Memcached
          cells: [no, yes]
        - feature: phpMyAdmin、pgAdmin
          cells: [no, yes]
        - feature: 邮件捕获
          cells: [yes, yes]
        - feature: 调试输出、查询和 N+1 检测
          cells: [yes, yes]
        - feature: Xdebug
          cells: [yes, yes]
        - feature: 应用内 Git 面板
          cells: [no, yes]
        - feature: 应用内 Tinker
          cells: [yes, yes]
    - name: 共享与 AI
      rows:
        - feature: 公开共享链接
          cells: ['yes: Cloudflare、ngrok、zrok', 'yes: Cloudflare']
        - feature: 通过自己的域名共享
          cells: [yes, 'partial: envkit.net 子域名']
        - feature: 手机通过局域网访问
          cells: ['yes: 一条命令完成设备设置（测试版）', 'partial: 手动复制 hosts 文件条目']
        - feature: 面向 AI 智能体的 MCP 服务器
          cells: [yes, yes]
  checked: EnvKit 相关信息于 2026 年 12 月 4 日核对，来源：
  sources:
    - text: envkit.net
      link: https://envkit.net
    - text: EnvKit 官方的 Yerd 对比
      link: https://envkit.net/vs/yerd

gains:
  eyebrow: 你将获得
  heading: 为什么开源在这里很重要。
  items:
    - title: 了解以你的身份运行的代码
      text: 本地开发工具会安装证书颁发机构并修改 DNS 设置。使用 Yerd，你可以在一个公开仓库中准确了解它是怎么做的。
      link: /zh/guide/elevation
    - title: 可以放心构建的许可证
      text: MIT 意味着你可以 fork Yerd、为团队打补丁，或将它集成到自己的工具中分发。闭源软件无法做出这样的承诺。
      link: https://github.com/forjedio/yerd
    - title: 小巧且原生
      text: 一个不到 32 MB 的 Rust 守护进程，PHP 和服务只在你需要时才会下载。没有捆绑用不到的运行时。
      link: /zh/guide/introduction
    - title: 更多共享方式
      text: Cloudflare 快捷链接或使用自己域名的命名隧道、ngrok 和 zrok，还有一条命令完成的设置，让手机通过局域网信任 Yerd。
      link: /zh/guide/sharing
    - title: arm64 Linux 与服务器
      text: 提供 x86-64 和 arm64 的 Debian、Ubuntu 和 Fedora 安装包、Arch 安装包，以及面向服务器和 CI 的无界面安装。
      link: /zh/guide/headless
    - title: 天生无需 root
      text: 只需在设置时运行一次 sudo yerd elevate，之后守护进程、CLI 和应用都以你的用户身份运行。只有一个很小的辅助程序会接触系统。
      link: /zh/guide/elevation

fits:
  eyebrow: 客观地说
  heading: ENVKIT 更合适的情况。
  sub: EnvKit 在一个免费应用中集成了大量功能，对于某些环境，它更为合适。
  items:
    - title: 使用 Windows
      text: EnvKit 可以在 Windows 10 和 11 上运行。Yerd 目前仅支持 macOS 和 Linux。
    - title: 需要 Typesense 或 Apache
      text: EnvKit 内置 Typesense 和 Memcached，并允许选择 nginx、Apache、Caddy 或 FrankenPHP。Yerd 这些都不支持。
    - title: 想要内置管理界面
      text: 在 EnvKit 中，phpMyAdmin、pgAdmin 和 mongo-express 一键即可打开。使用 Yerd 则需要自备数据库客户端。
    - title: 正在从 Laragon 或 XAMPP 迁移
      text: EnvKit 可以从 Laragon、XAMPP、WampServer 和 Herd 导入站点。Yerd 只能从 Herd、Valet、Lerd、Flock 和 EnvKit 导入。

switching:
  eyebrow: 从 ENVKIT 切换
  heading: 同样的项目，如今基于开源软件。
  text: 停止 EnvKit 以释放 80 和 443 端口，安装 Yerd，然后托管存放项目的目录。每个项目都会回到各自的 .test 域名上，Yerd 还会提议将每个 envkit.json 转换为 .yerd.toml。也可以先不提权，在 8080 和 8443 端口上试用 Yerd。
  link:
    text: 阅读切换指南
    href: /zh/guide/switching-to-yerd

faq:
  head:
    eyebrow: 常见问题
    heading: YERD VS ENVKIT 问答。
  items:
    - q: EnvKit 是开源的吗？
      a: 不是。EnvKit 可以免费使用，但源代码并未公开。Yerd 基于 MIT 许可证开源。
    - q: Yerd 和 EnvKit 都免费吗？
      a: 是的。两者都没有付费档位，也都无需账号。
    - q: Yerd 能在 Windows 上运行吗？
      a: 暂时不能。Yerd 可在 Apple Silicon Mac 以及 Debian、Ubuntu、Arch 和 Fedora Linux 上运行。Windows 支持已在计划中。
    - q: 可以在同一台机器上同时运行 Yerd 和 EnvKit 吗？
      a: 两者不能同时使用 80 和 443 端口。请先停止 EnvKit，或在试用期间以未提权状态在 8080 和 8443 端口上运行 Yerd。

others:
  eyebrow: 更多对比
  heading: 将 YERD 与其他工具对比。

closing:
  lines:
    - 完整的 PHP 技术栈，
    - 连同全部源代码。
  sub: 免费，采用 MIT 许可证。支持 macOS 和 Linux。无需账号，无需订阅。
  actions:
    - theme: brand
      text: 开始使用 →
      link: /zh/guide/getting-started
    - theme: alt
      text: 在 GitHub 上查看
      link: https://github.com/forjedio/yerd
---
