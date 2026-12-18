---
layout: CompareLayout
pageClass: compare-page
slug: flock
title: Flock PHP 替代方案：Yerd vs Flock
description: 在为本地 Laravel 和 PHP 开发比较 Flock 和 Yerd？两者都以原生方式运行，无需 Docker。Yerd 还提供 MIT 许可证、在所有系统上支持 PHP 7.4 至 8.5、局域网共享以及按站点运行的工作进程。一份客观的对比。

hero:
  pill: 对比 · 2026 年 12 月更新
  lines:
    - YERD VS FLOCK：
  accent: 两款原生工具的对比。
  tagline: Flock 和 Yerd 在大方向上一致：原生进程、无需 Docker、没有付费档位、开源。它们的区别在于许可证、CLI 的覆盖范围以及日常的 Laravel 工作流。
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
      - 想要宽松的 MIT 许可证，而不是 AGPL-3.0。
      - 在 Mac 或 Linux 上维护基于 PHP 7.4 或 8.0 的旧应用。
      - 希望队列工作进程、Horizon 和 Vite 按站点启动，并在空闲时停止。
      - 需要在手机上通过局域网测试，或者除了 Cloudflare 之外还要通过 ngrok 或 zrok 共享。
  them:
    title: 以下情况选择 Flock
    points:
      - 使用 Windows。Flock 可以在 Windows 上原生运行，而 Yerd 目前还不支持。
      - 需要 Typesense、pgvector 或 TimescaleDB。
      - 使用 git 工作树，并希望每个分支都能自动提供服务。
      - 想要 FrankenPHP 或 Octane，或者在每个系统上都使用完全原生的界面。

table:
  eyebrow: 逐项对比
  heading: 近亲工具，各有所长。
  sub: 两者都通过原生进程以受信任的 HTTPS 提供 .test 站点，无需容器，也无需账号。以下是它们的分歧所在。
  caption: Yerd 与 Flock 的功能对比
  columns:
    - name: Yerd
      primary: true
    - name: Flock
  groups:
    - name: 平台与许可证
      rows:
        - feature: 价格
          cells: [免费, 免费]
        - feature: 开源（MIT）
          cells: [yes, 'partial: AGPL-3.0']
        - feature: macOS（Apple Silicon）
          cells: [yes, 'yes: macOS 15 或更高版本']
        - feature: Linux
          cells: ['yes: Debian、Ubuntu、Arch、Fedora', 'yes: Ubuntu 24.04+、Fedora、Arch']
        - feature: Windows
          cells: ['no: 计划中', yes]
    - name: 站点与运行时
      rows:
        - feature: 原生进程，无需 Docker 或虚拟机
          cells: [yes, yes]
        - feature: 带受信任 HTTPS 的 .test 域名
          cells: [yes, yes]
        - feature: 按站点设置 PHP 版本
          cells: ['yes: 7.4 至 8.5', 'partial: macOS 和 Linux 上为 8.1 至 8.5']
        - feature: 按站点设置 Node 版本
          cells: [yes, yes]
        - feature: 导入 Flock 站点和设置
          cells: ['yes: 单个项目或一次性全部导入', '不适用']
        - feature: 按站点运行队列、Horizon 和 Vite 进程
          cells: ['yes: 收到请求时启动，空闲时停止', no]
        - feature: 带路径规则的反向代理
          cells: [yes, 'partial: 整个主机']
        - feature: Laravel Rust 和 Laravel Go 应用
          cells: [yes, 'partial: 仅 Laravel Rust']
        - feature: FrankenPHP 和 Octane worker 模式
          cells: [no, yes]
        - feature: Git 工作树站点
          cells: [no, yes]
    - name: 服务与调试
      rows:
        - feature: MySQL、MariaDB、PostgreSQL、Redis（Valkey）
          cells: [yes, yes]
        - feature: Meilisearch 和 S3 存储
          cells: [yes, yes]
        - feature: PostGIS
          cells: [yes, yes]
        - feature: MongoDB
          cells: [yes, yes]
        - feature: Typesense、pgvector、TimescaleDB
          cells: [no, yes]
        - feature: 邮件捕获
          cells: [yes, yes]
        - feature: 调试输出和查询，无需安装包
          cells: [yes, yes]
        - feature: 自动标记 N+1 和慢查询
          cells: ['yes: Insights', no]
        - feature: Xdebug
          cells: [yes, yes]
        - feature: 代码覆盖率
          cells: ['yes: pcov', 'yes: pcov']
    - name: 共享与 AI
      rows:
        - feature: 公开共享链接
          cells: ['yes: Cloudflare、ngrok、zrok', 'yes: Cloudflare']
        - feature: 使用自己域名的 Cloudflare 隧道
          cells: [yes, no]
        - feature: 手机通过局域网访问
          cells: ['yes: 测试版', no]
        - feature: 面向 AI 智能体的 MCP 服务器
          cells: [yes, yes]
  checked: Flock 相关信息于 2026 年 12 月 4 日核对，来源：
  sources:
    - text: flockphp.com
      link: https://flockphp.com
    - text: Flock 仓库和文档
      link: https://github.com/flock-php/flock

gains:
  eyebrow: 你将获得
  heading: 为什么选择 YERD 而不是 FLOCK。
  items:
    - title: 宽松的许可证
      text: Yerd 采用 MIT 许可证。可以在公司内部使用、fork 或基于它进行构建，而无需承担 AGPL 的网络使用义务。
      link: https://github.com/forjedio/yerd
    - title: 旧版 PHP，处处可用
      text: 在 macOS 和 Linux 上明确选择启用后，即可安装 PHP 7.4、8.0 和 8.1，与所有受支持的版本并存。
      link: /zh/guide/php-versions#legacy-php-versions
    - title: 会休眠的工作进程
      text: 为站点添加 Vite、Horizon 或队列工作进程。Yerd 会在第一个请求到来时启动它们，并在空闲 15 分钟后停止。
      link: /zh/guide/site-processes
    - title: 更多共享方式
      text: Cloudflare 快捷链接和使用自己域名的命名隧道、ngrok、zrok，以及只需一条命令即可完成手机设置的局域网访问。
      link: /zh/guide/sharing
    - title: 不只是调试输出，还有 Insights
      text: 按路由统计请求耗时，并自动标记 N+1、重复和慢查询，同时提供实时的调试输出和查询流。
      link: /zh/guide/laravel-dumps
    - title: 也适用于服务器和 CI
      text: 仅含 CLI 的压缩包和安装脚本可以让 Yerd 以无界面模式在服务器上运行，命令与桌面版完全相同。
      link: /zh/guide/headless

fits:
  eyebrow: 客观地说
  heading: FLOCK 更合适的情况。
  sub: Flock 是一款定位清晰、做工扎实的工具，在少数方面处于领先。
  items:
    - title: 使用 Windows
      text: Flock 可以在 Windows 10 和 11 上通过 WinUI 应用原生运行。Yerd 目前仅支持 macOS 和 Linux。
    - title: 需要更丰富的服务目录
      text: Flock 提供 Typesense、pgvector 和 TimescaleDB。Yerd 不提供。
    - title: 在 git 工作树中工作
      text: Flock 会在每个工作树对应的分支子域名上提供服务，并为你设置依赖、.env 和数据库。
    - title: 想要更安全的公开共享
      text: Flock 的共享会关闭调试模式、屏蔽 Telescope 和 Horizon 等工具，并可要求输入邮件一次性验证码。它的 CA 还通过名称约束限定在你的本地顶级域名上。

switching:
  eyebrow: 从 FLOCK 切换
  heading: 同样的目录，同样的 .TEST 名称。
  text: 停止 Flock 以释放 80 和 443 端口，安装 Yerd，然后运行 yerd migrate flock，即可托管相同的目录、关联相同的站点并重建代理，同时保留每个站点的 PHP、Node 和 HTTPS 设置。Yerd 只会读取 Flock 的文件。如果想先试用，可以跳过提权，使用 8080 和 8443 端口。
  link:
    text: 阅读切换指南
    href: /zh/guide/switching-to-yerd

faq:
  head:
    eyebrow: 常见问题
    heading: YERD VS FLOCK 问答。
  items:
    - q: Yerd 和 Flock 都免费吗？
      a: 是的。两者都没有付费档位，也都无需账号。Yerd 采用 MIT 许可证，Flock 采用 AGPL-3.0。
    - q: Yerd 和 Flock 使用 Docker 吗？
      a: 都不使用。两者都在你的机器上以原生进程运行 PHP、Web 服务器和数据库。
    - q: 哪一款支持较旧的 PHP 版本？
      a: 除了 8.2 至 8.5，Yerd 还可以通过需选择启用的旧版通道在 macOS 和 Linux 上安装 PHP 7.4、8.0 和 8.1。Flock 在 macOS 和 Linux 上支持 8.1 至 8.5，在 Windows 上还支持 7.4 和 8.0。
    - q: Yerd 能替我运行 Laravel 队列工作进程和 Vite 吗？
      a: 能。打开站点时，站点进程会启动 Vite、Horizon、队列工作进程或任意命令，等待它们就绪，并在站点空闲时将其停止。
    - q: 可以同时运行 Yerd 和 Flock 吗？
      a: 两者不能同时使用 80 和 443 端口。在为其中一个提权之前先停止另一个，或者以未提权状态在 8080 和 8443 端口上运行 Yerd。

others:
  eyebrow: 更多对比
  heading: 将 YERD 与其他工具对比。

closing:
  lines:
    - 原生 PHP 开发，
    - 采用 MIT 许可证，功能完整。
  sub: 免费，采用 MIT 许可证。支持 macOS 和 Linux。无需账号，无需订阅。
  actions:
    - theme: brand
      text: 开始使用 →
      link: /zh/guide/getting-started
    - theme: alt
      text: 在 GitHub 上查看
      link: https://github.com/forjedio/yerd
---
