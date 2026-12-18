---
layout: CompareLayout
pageClass: compare-page
title: Laravel Herd 替代方案对比：Yerd、Lerd、Flock 和 EnvKit
description: 适用于 macOS 和 Linux 的最佳 Laravel Herd 替代方案并列对比。从价格、许可证、平台、服务和功能等方面比较 Yerd、Lerd、Flock 和 EnvKit，并说明各自适合的场景。

hero:
  pill: 对比 · 2026 年 12 月更新
  lines:
    - LARAVEL HERD 替代方案，
  accent: 并列对比。
  tagline: Herd 为本地 PHP 开发树立了标杆。如今，获得 .test 站点、受信任的 HTTPS 和按站点设置的 PHP 版本已有多种方式。下面对比 Yerd、Herd、Lerd、Flock 和 EnvKit，看看哪一款适合你。
  actions:
    - theme: brand
      text: 开始使用 Yerd →
      link: /zh/guide/getting-started
    - theme: alt
      text: 查看对比表
      link: '#features'

table:
  eyebrow: 五款工具，一张表
  heading: 简要对比。
  sub: 这里的每款工具都能通过受信任的 HTTPS 提供 .test 站点，每个项目使用各自的 PHP 版本，并且都提供面向 AI 智能体的 MCP 服务器。下表只列出它们存在差异的方面。
  caption: Yerd、Laravel Herd、Lerd、Flock 和 EnvKit 的功能对比
  columns:
    - name: Yerd
      primary: true
    - name: Herd
    - name: Lerd
    - name: Flock
    - name: EnvKit
  groups:
    - name: 平台与许可证
      rows:
        - feature: 价格
          cells: [免费, '免费，Pro 版 99 美元/年', 免费, 免费, 免费]
        - feature: 开源（MIT）
          cells: [yes, no, yes, 'partial: AGPL-3.0', no]
        - feature: macOS
          cells: [yes, yes, 'partial: Podman 虚拟机', yes, yes]
        - feature: Linux
          cells: [yes, no, yes, yes, yes]
        - feature: Windows
          cells: ['no: 计划中', yes, 'partial: WSL2', yes, yes]
        - feature: 无需容器即可运行
          cells: [yes, yes, no, yes, yes]
    - name: 免费包含
      rows:
        - feature: MySQL、PostgreSQL、Redis
          cells: [yes, 'partial: Pro 版', yes, yes, yes]
        - feature: 邮件捕获
          cells: [yes, 'partial: Pro 版', yes, yes, yes]
        - feature: 调试输出与查询捕获
          cells: [yes, 'partial: Pro 版', yes, yes, yes]
    - name: 工作流
      rows:
        - feature: 按站点运行队列和 Vite 进程
          cells: [yes, yes, yes, no, yes]
        - feature: 公开共享链接
          cells: ['yes: Cloudflare、ngrok、zrok', 'yes: Expose', 'yes: 六个提供商', 'yes: Cloudflare', yes]
  checked: 以上信息于 2026 年 12 月 4 日核对，来源：
  sources:
    - text: herd.laravel.com
      link: https://herd.laravel.com
    - text: lerd.sh
      link: https://lerd.sh
    - text: flockphp.com
      link: https://flockphp.com
    - text: envkit.net
      link: https://envkit.net

fits:
  eyebrow: 快速回答
  heading: 应该选哪一款？
  sub: 没有一款工具适合所有人。以下是我们的客观看法，也包括 Yerd 并非最佳答案的情况。
  items:
    - title: 免费、开源、支持 macOS 和 Linux：Yerd
      text: 由一个不到 32 MB 的守护进程管理原生进程，提供桌面应用和完整的 CLI，并包含数据库、邮件和 Insights。采用 MIT 许可证，日常使用无需 root。
    - title: Windows：Herd、Flock 或 EnvKit
      text: Yerd 目前还不支持 Windows。在 Windows 上，Herd 最为成熟，Flock 开源且为原生应用，EnvKit 免费但闭源。
    - title: 使用 Forge 或 Laravel Cloud 部署：Herd
      text: Herd 可以直接在应用中部署、同步 .env 文件并打开 SSH 会话。其他工具都没有与 Laravel 的托管服务集成。
    - title: 特殊服务或完全隔离：Lerd
      text: Lerd 的容器商店涵盖 OpenSearch、Solr、Kafka 和 LocalStack，代价是需要运行 Podman，在 macOS 上还需要一台虚拟机。

faq:
  head:
    eyebrow: 常见问题
    heading: 关于 HERD 替代方案的解答。
  items:
    - q: Linux 上最好的 Laravel Herd 替代方案是什么？
      a: Herd 没有 Linux 版本。Yerd、Lerd 和 Flock 都能在 Linux 上运行。Yerd 和 Flock 以原生方式运行，不使用容器；Lerd 使用 rootless 模式的 Podman。Yerd 采用 MIT 许可证，为 x86-64 和 arm64 上的 Debian、Ubuntu、Arch 和 Fedora 提供安装包，并包含桌面应用和完整的 CLI。
    - q: 有没有 Herd Pro 的免费替代方案？
      a: 有。Yerd、Lerd、Flock 和 EnvKit 都是免费的。Yerd 包含 MySQL、MariaDB、PostgreSQL、MongoDB、Redis、Meilisearch、S3 存储、邮件捕获和 Insights，没有任何付费档位。
    - q: 哪些 Herd 替代方案是开源的？
      a: Yerd 和 Lerd 采用 MIT 许可证，Flock 采用 AGPL-3.0。Laravel Herd 和 EnvKit 是闭源的。
    - q: 哪些替代方案无需 Docker？
      a: Yerd、Flock、EnvKit 和 Herd 以原生进程运行 PHP 和服务。Lerd 使用 rootless 模式的 Podman 容器，而不是 Docker。

others:
  eyebrow: 深入了解
  heading: 阅读完整对比。

closing:
  lines:
    - 本地 PHP 开发，
    - 轻装上阵。
  sub: 免费，采用 MIT 许可证。支持 macOS 和 Linux。无需账号，无需订阅。
  actions:
    - theme: brand
      text: 开始使用 →
      link: /zh/guide/getting-started
    - theme: alt
      text: 在 GitHub 上查看
      link: https://github.com/forjedio/yerd
---
