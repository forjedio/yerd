---
layout: CompareLayout
pageClass: compare-page
slug: laravel-herd
title: 适用于 macOS 和 Linux 的 Laravel Herd 替代方案：Yerd vs Herd
description: 在寻找 Laravel Herd 的替代方案？Yerd 免费、采用 MIT 许可证，可在 Linux 和 macOS 上运行，并免费包含数据库、邮件捕获和 Insights。一份客观的 Yerd 与 Herd 对比。

hero:
  pill: 对比 · 2026 年 12 月更新
  lines:
    - YERD VS LARAVEL HERD：
  accent: 开源替代方案。
  tagline: Herd 让 .test 域名和一键配置 PHP 变得轻而易举。Yerd 在 macOS 和 Linux 上都能提供同样的体验，免费且采用 MIT 许可证，并包含 Herd 只在 Pro 版中提供的数据库、邮件和 Insights。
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
      - 在 Linux 上开发，或经常在 Mac 和 Linux 机器之间切换。
      - 想要 MySQL、PostgreSQL、Redis、邮件捕获和 N+1 检测，又不想支付 99 美元的订阅费。
      - 想要一款可以阅读、审计、fork 并参与贡献的工具。
      - 希望日常工作中没有任何东西以管理员身份运行。
  them:
    title: 以下情况选择 Laravel Herd
    points:
      - 使用 Windows。Yerd 目前还不支持 Windows。
      - 使用 Forge 或 Laravel Cloud 部署，并希望在同一个应用中完成。
      - 需要 Typesense 或内置的 SPX 性能分析器。
      - 想要由 Laravel 团队开发并推荐的工具。

table:
  eyebrow: 逐项对比
  heading: 差异在哪里，相同在哪里。
  sub: 两者都能通过受信任的 HTTPS 提供 .test 站点，并为每个项目使用不同的 PHP 版本。差异在于平台、价格以及免费提供的内容。
  caption: Yerd 与 Laravel Herd 的功能对比
  columns:
    - name: Yerd
      primary: true
    - name: Laravel Herd
  groups:
    - name: 平台与许可证
      rows:
        - feature: 价格
          cells: ['免费，包含全部功能', '提供免费版，Pro 版 99 美元/年起']
        - feature: 开源（MIT）
          cells: [yes, 'no: 专有软件']
        - feature: macOS（Apple Silicon）
          cells: [yes, yes]
        - feature: Linux
          hint: 提供 Debian、Ubuntu、Arch 和 Fedora 安装包
          cells: [yes, 'no: 尚未提供']
        - feature: Windows
          cells: ['no: 计划中', yes]
        - feature: 面向服务器和 CI 的无界面安装
          cells: [yes, no]
    - name: 站点与运行时
      rows:
        - feature: 带受信任 HTTPS 的 .test 域名
          cells: [yes, yes]
        - feature: 按站点设置 PHP 版本
          cells: ['yes: 7.4 至 8.5', 'yes: 7.4 至 8.5']
        - feature: 按站点设置 Node 版本
          cells: [yes, yes]
        - feature: 日常使用无需 root
          hint: 后台没有以管理员身份运行的服务
          cells: [yes, 'no: 管理员辅助服务']
        - feature: 反向代理
          cells: ['yes: 整个主机和路径规则', 'yes: 整个主机']
        - feature: 可提交的项目文件
          cells: ['yes: .yerd.toml', 'yes: herd.yml']
        - feature: 导入 Herd 站点和设置
          cells: ['yes: 单个项目或一次性全部导入', '不适用']
        - feature: Laravel Rust 和 Laravel Go 应用
          cells: [yes, 'partial: 仅限 macOS']
        - feature: 按站点运行队列、Horizon 和 Vite 进程
          cells: ['yes: 收到请求时启动，空闲时停止', 'yes: artisan dev']
    - name: 服务
      rows:
        - feature: MySQL、MariaDB、PostgreSQL、Redis
          cells: ['yes: 免费', 'partial: Pro 版']
        - feature: Meilisearch
          cells: ['yes: 免费', 'partial: Pro 版']
        - feature: S3 兼容存储
          cells: ['yes: 免费', 'partial: Pro 版']
        - feature: Laravel Reverb
          cells: ['yes: 免费', 'partial: Pro 版']
        - feature: MongoDB
          cells: ['yes: 免费', 'partial: Pro 版']
        - feature: Typesense
          cells: [no, 'partial: Pro 版']
    - name: 调试
      rows:
        - feature: 邮件捕获
          cells: ['yes: 免费', 'partial: Pro 版']
        - feature: 调试输出、查询和 N+1 检测
          cells: ['yes: Insights，免费', 'partial: Insights，Pro 版']
        - feature: Xdebug
          cells: ['yes: 按版本开关', 'yes: Pro 版自动检测']
        - feature: 代码覆盖率
          cells: ['yes: pcov', yes]
        - feature: 性能分析器
          cells: [no, 'yes: SPX']
        - feature: 应用内 Tinker
          cells: ['yes: 免费', 'partial: Pro 版']
    - name: 共享、AI 与部署
      rows:
        - feature: 公开共享链接
          cells: ['yes: Cloudflare、ngrok、zrok', 'yes: Expose']
        - feature: 面向 AI 智能体的 MCP 服务器
          cells: [yes, yes]
        - feature: 内置代理工作区
          cells: [no, 'yes: Herd Studio']
        - feature: 通过 Forge 和 Laravel Cloud 部署
          cells: [no, yes]
  checked: Herd 相关信息于 2026 年 12 月 4 日核对，来源：
  sources:
    - text: herd.laravel.com
      link: https://herd.laravel.com
    - text: Herd 文档
      link: https://herd.laravel.com/docs
    - text: Herd 2 发布公告
      link: https://laravel-news.com/laravel-herd-2

gains:
  eyebrow: 你将获得
  heading: HERD 用户为何转向 YERD。
  items:
    - title: 终于支持 Linux
      text: Herd 没有 Linux 版本。Yerd 为 x86-64 和 arm64 提供 .deb、.rpm 和 Arch 安装包，应用和 CLI 与 Mac 上完全相同。
      link: /zh/guide/getting-started
    - title: 没有 Pro 版
      text: 数据库、MongoDB、Redis、Meilisearch、S3 存储、Reverb、邮件和 Insights 全部免费。没有任何功能被锁定，也不会过期。
      link: /zh/guide/services
    - title: 天生无需 root
      text: 只需在设置时运行一次 sudo yerd elevate，之后守护进程、CLI 和应用都以你的用户身份运行。只有一个很小的辅助程序会接触系统。
      link: /zh/guide/elevation
    - title: 开放且可审计
      text: 采用 MIT 许可证的 Rust 代码，整个技术栈都在一个公开仓库中。可以阅读、fork，或提交拉取请求。
      link: https://github.com/forjedio/yerd
    - title: 三个隧道提供商
      text: 通过 Cloudflare、ngrok 或 zrok 共享，包括使用自己域名的 Cloudflare 命名隧道，还可以在手机上通过局域网打开站点。
      link: /zh/guide/sharing
    - title: 小巧且原生
      text: 一个不到 32 MB 的 Rust 守护进程，没有 Electron，没有容器。PHP 构建只在你需要时才会下载。
      link: /zh/guide/introduction

fits:
  eyebrow: 客观地说
  heading: HERD 更合适的情况。
  sub: Herd 是 Laravel 团队打造的一款精良工具，对一些人来说，它就是正确的选择。
  items:
    - title: 在 Windows 上工作
      text: Herd 可以在 Windows 10 和 11 上原生运行。Yerd 目前仅支持 macOS 和 Linux。
    - title: 使用 Forge 或 Laravel Cloud 部署
      text: Herd 可以在同一个窗口中通过 Forge 部署、使用 SSH、同步 .env 文件，并推送到 Laravel Cloud。Yerd 没有部署集成。
    - title: 需要 Typesense 或性能分析器
      text: Herd Pro 版内置 Typesense，并且所有档位都包含 SPX 性能分析器。Yerd 目前两者都不提供。
    - title: 想要 AI 工作区和工作树站点
      text: Herd Studio 为代理提供聊天、差异视图和终端，Workspaces 则为每个 git 工作树提供独立的站点和数据库副本。

switching:
  eyebrow: 从 HERD 切换
  heading: 一个下午完成切换，或者先试试看。
  text: 你的项目保持原位不动。停止 Herd 以释放 80 和 443 端口，安装 Yerd，然后运行 yerd migrate herd，即可托管相同的目录、关联相同的站点，并沿用每个站点的 PHP 版本、HTTPS 和 herd.yml 设置。Yerd 只会读取 Herd 的文件。也可以让 Yerd 在 8080 和 8443 端口上与 Herd 并行运行，无需做任何更改。
  link:
    text: 阅读切换指南
    href: /zh/guide/switching-to-yerd

faq:
  head:
    eyebrow: 常见问题
    heading: YERD VS HERD 问答。
  items:
    - q: Yerd 是 Laravel Herd Pro 的免费替代方案吗？
      a: 是的。Yerd 没有付费档位。MySQL、MariaDB、PostgreSQL、MongoDB、Redis（Valkey）、Meilisearch、S3 存储、Reverb、邮件捕获以及能标记 N+1 和慢查询的 Insights 全部免费提供。
    - q: Laravel Herd 能在 Linux 上运行吗？
      a: 截至 2026 年 12 月还不能。Herd 官网表示 Linux 支持正在开发中，但尚未就绪。Yerd 如今已可在 Debian、Ubuntu、Arch 和 Fedora 以及 Apple Silicon Mac 上运行。
    - q: 可以在同一台 Mac 上同时运行 Yerd 和 Herd 吗？
      a: 两者不能同时使用 80 和 443 端口。在为 Yerd 提权之前先停止 Herd，或者让 Herd 继续运行，在试用期间通过 8080 和 8443 端口访问 Yerd 的站点。
    - q: 我的 Herd 项目需要修改才能在 Yerd 中运行吗？
      a: 不需要。Yerd 以目录为单位提供站点，因此托管同一个目录后，站点会保留原来的 .test 名称。Yerd 会安装自己的 PHP 构建，所以请安装项目所用的版本。
    - q: Yerd 是 Laravel 团队开发的吗？
      a: 不是。Yerd 是由 Forjed 开发的独立开源项目。它与 Laravel 或 Beyond Code 没有任何关联。

others:
  eyebrow: 更多对比
  heading: 将 YERD 与其他工具对比。

closing:
  lines:
    - HERD 般的体验，
    - 在 MAC 和 LINUX 上免费使用。
  sub: 免费，采用 MIT 许可证。支持 macOS 和 Linux。无需账号，无需订阅。
  actions:
    - theme: brand
      text: 开始使用 →
      link: /zh/guide/getting-started
    - theme: alt
      text: 在 GitHub 上查看
      link: https://github.com/forjedio/yerd
---
