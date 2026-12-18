---
layout: CompareLayout
pageClass: compare-page
slug: lerd
title: 无需容器的 Lerd 替代方案：Yerd vs Lerd
description: 在寻找 Lerd 的替代方案？Yerd 以原生进程在 Linux 和 macOS 上提供 .test 站点、受信任的 HTTPS 和按站点设置的 PHP 版本，无需 Podman，无需虚拟机，也无需修改系统级端口设置。一份客观的 Yerd 与 Lerd 对比。

hero:
  pill: 对比 · 2026 年 12 月更新
  lines:
    - YERD VS LERD：
  accent: 原生进程，而非容器。
  tagline: Lerd 和 Yerd 都为 Linux 带来了 .test 站点和受信任的 HTTPS，并且都采用 MIT 许可证。Lerd 在 rootless 模式的 Podman 容器中运行你的技术栈。Yerd 则由一个小巧的守护进程以普通原生进程运行它，上层还有一个桌面应用。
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
      - 不想要 Podman、容器镜像，也不想在 Mac 上让一台 Linux 虚拟机占用数 GB 内存。
      - 希望在 macOS 上获得全速文件访问，而无需切换运行时。
      - 宁愿只让一个二进制文件获得低端口访问权限，而不是开放给机器上的所有用户。
      - 既想要原生桌面应用，也想要完整的 CLI。
  them:
    title: 以下情况选择 Lerd
    points:
      - 需要 Yerd 未提供的服务，例如 OpenSearch、Solr、Kafka 或 LocalStack。
      - 使用 git 工作树，并希望每个分支都作为独立站点提供服务。
      - 想要按站点使用 FrankenPHP 或 Octane worker 模式。
      - 喜欢可以从另一台机器访问的浏览器仪表盘。

table:
  eyebrow: 逐项对比
  heading: 目标相同，基础不同。
  sub: 两者都免费、开源，都能通过受信任的 HTTPS 提供 .test 站点，并为每个项目使用各自的 PHP 版本。真正的区别在于底层的运行方式。
  caption: Yerd 与 Lerd 的功能对比
  columns:
    - name: Yerd
      primary: true
    - name: Lerd
  groups:
    - name: 平台与许可证
      rows:
        - feature: 价格
          cells: [免费, 免费]
        - feature: 开源（MIT）
          cells: [yes, yes]
        - feature: Linux
          cells: [yes, yes]
        - feature: macOS
          cells: ['yes: 原生进程', 'partial: Podman 虚拟机，可选原生运行时']
        - feature: Windows
          cells: ['no: 计划中', 'partial: 通过 WSL2']
    - name: 运行方式
      rows:
        - feature: 技术栈的运行方式
          cells: ['原生进程', 'Rootless Podman 容器']
        - feature: 无需容器运行时
          cells: [yes, no]
        - feature: 低端口访问仅限一个二进制文件
          hint: Lerd 会为整个系统降低非特权端口的下限
          cells: ['yes: setcap 或 launchd 套接字', no]
        - feature: 原生桌面应用
          cells: [yes, 'partial: Web 仪表盘，Electron 封装']
        - feature: 完整的命令行
          cells: [yes, yes]
    - name: 站点与运行时
      rows:
        - feature: 带受信任 HTTPS 的 .test 域名
          cells: [yes, yes]
        - feature: 按站点设置 PHP 版本
          cells: ['yes: 7.4 至 8.5', 'yes: 7.4 至 8.6']
        - feature: 按站点设置 Node 版本
          cells: [yes, yes]
        - feature: 可提交的项目文件
          cells: ['yes: .yerd.toml', 'yes: .lerd.yaml']
        - feature: 导入 Lerd 站点和设置
          cells: ['yes: 单个项目或一次性全部导入', '不适用']
        - feature: 按站点运行队列、Horizon 和 Vite 进程
          cells: ['yes: 收到请求时启动，空闲时停止', yes]
        - feature: Laravel Rust 和 Laravel Go 应用
          cells: [yes, 'yes: 通用开发服务器']
        - feature: FrankenPHP 和 Octane worker 模式
          cells: [no, yes]
        - feature: Git 工作树站点
          cells: [no, yes]
    - name: 服务与调试
      rows:
        - feature: MySQL、MariaDB、PostgreSQL、Redis
          cells: [yes, yes]
        - feature: Meilisearch 和 S3 存储
          cells: [yes, yes]
        - feature: OpenSearch、Solr、Kafka、LocalStack
          cells: [no, yes]
        - feature: 邮件捕获
          cells: [yes, yes]
        - feature: 调试输出与查询捕获
          cells: ['yes: Insights，含 N+1 检测', yes]
        - feature: Xdebug
          cells: [yes, yes]
    - name: 共享与 AI
      rows:
        - feature: 公开共享链接
          cells: ['yes: Cloudflare、ngrok、zrok', 'yes: 六个提供商']
        - feature: 手机通过局域网访问
          cells: ['yes: 测试版', yes]
        - feature: 面向 AI 智能体的 MCP 服务器
          cells: ['yes: 不含破坏性工具', yes]
  checked: Lerd 相关信息于 2026 年 12 月 4 日核对，来源：
  sources:
    - text: lerd.sh
      link: https://lerd.sh
    - text: Lerd 仓库和文档
      link: https://github.com/lerd-env/lerd

gains:
  eyebrow: 你将获得
  heading: 为什么选择原生进程而不是容器。
  items:
    - title: 你与 PHP 之间别无他物
      text: 没有 Podman，没有需要拉取或重建的镜像，也没有虚拟机。PHP-FPM、数据库和代理都是普通进程，可以在进程列表中看到。
      link: /zh/guide/daemon
    - title: 在 Mac 上默认就很快
      text: 项目文件直接从磁盘读取。没有拖慢请求的虚拟机文件挂载，也不需要再开启第二个运行时。
      link: /zh/guide/php-versions
    - title: 最小化的权限
      text: 在 Linux 上通过 setcap、在 macOS 上通过 launchd 套接字，将 80 和 443 端口交给 Yerd 自己的守护进程。系统的其余部分保留原有的端口规则。
      link: /zh/guide/elevation
    - title: 真正的桌面应用
      text: 一个原生托盘应用，包含“站点”“PHP”“服务”“邮件”和 Insights 页面，驱动的是与 CLI 相同的守护进程。
      link: /zh/guide/desktop-app
    - title: 内置 Insights
      text: 按路由统计请求耗时，并检测 N+1、重复和慢查询，无需在应用中安装任何包。
      link: /zh/guide/laravel-dumps
    - title: 谨慎的代理
      text: Yerd 的 MCP 服务器可以创建和配置，但不含破坏性工具，也无法将你的数据发送到本机之外。
      link: /zh/guide/ai-agents

fits:
  eyebrow: 客观地说
  heading: LERD 更合适的情况。
  sub: Lerd 是一个快速迭代、功能丰富的项目，容器为它带来了真正的灵活性。
  items:
    - title: 需要特殊服务
      text: Lerd 的服务商店涵盖 OpenSearch、Solr、Kafka、LocalStack、Selenium 等，而且无需发布新版 Lerd 即可更新。Yerd 提供七种引擎。
    - title: 长期在 git 工作树中工作
      text: Lerd 会在各自的分支域名上为每个工作树提供服务，并配备独立的数据库。Yerd 不支持工作树。
    - title: 想要 FrankenPHP 或 Octane
      text: Lerd 可以在 FrankenPHP 上运行站点，包括 worker 模式。Yerd 只通过 PHP-FPM 提供 PHP。
    - title: 使用 Windows
      text: Lerd 现在可以通过 WSL2 在 Windows 上运行。Yerd 目前还不支持 Windows。

switching:
  eyebrow: 从 LERD 切换
  heading: 停止容器，托管目录。
  text: 运行 lerd stop 让它的容器释放 80 和 443 端口，安装 Yerd，然后运行 yerd migrate lerd。它会托管相同的目录、关联相同的站点，并将每个 .lerd.yaml 转换为 .yerd.toml，让站点以原生方式在原来的 .test 名称上恢复运行。Yerd 只会读取 Lerd 的文件，因此在你做出决定之前，Lerd 可以继续保留安装。
  link:
    text: 阅读切换指南
    href: /zh/guide/switching-to-yerd

faq:
  head:
    eyebrow: 常见问题
    heading: YERD VS LERD 问答。
  items:
    - q: Yerd 和 Lerd 的主要区别是什么？
      a: Lerd 以 rootless 模式的 Podman 容器运行 nginx、PHP-FPM 和你的服务，在 macOS 上则运行在 Podman 虚拟机中。Yerd 以原生进程运行这些组件，由一个小巧的 Rust 守护进程统一监管，因此完全不需要容器运行时。
    - q: Yerd 和 Lerd 都免费且开源吗？
      a: 是的。两者都采用 MIT 许可证，没有付费档位。
    - q: Yerd 是 Linux 上不错的 Herd 替代方案吗？
      a: 是的。Herd 没有 Linux 版本，而 Yerd 在 Debian、Ubuntu、Arch 和 Fedora 上提供同样的 .test 域名、受信任的 HTTPS 和按站点设置的 PHP 版本，并附带桌面应用和 CLI。
    - q: Yerd 需要 sudo 吗？
      a: 只需一次。sudo yerd elevate 会信任 Yerd 的证书颁发机构，将 .test 路由到 Yerd 的 DNS，并允许 Yerd 的守护进程绑定 80 和 443 端口。之后，守护进程、CLI 和应用都以你的用户身份运行。
    - q: 可以同时运行 Yerd 和 Lerd 吗？
      a: 两者不能同时使用 80 和 443 端口。请先停止 Lerd，或者先不提权试用 Yerd，通过 8080 和 8443 端口访问它的站点。

others:
  eyebrow: 更多对比
  heading: 将 YERD 与其他工具对比。

closing:
  lines:
    - 本地 PHP 开发，
    - 无需容器。
  sub: 免费，采用 MIT 许可证。支持 macOS 和 Linux。无需账号，无需订阅。
  actions:
    - theme: brand
      text: 开始使用 →
      link: /zh/guide/getting-started
    - theme: alt
      text: 在 GitHub 上查看
      link: https://github.com/forjedio/yerd
---
