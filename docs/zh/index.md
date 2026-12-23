---
layout: HomeLayout
pageClass: home-page

# A descriptive <title> for the homepage (the default would just be "Yerd").
title: Yerd：适用于 macOS 和 Linux 的本地 PHP 开发环境
titleTemplate: false
description: 让目录中的每个项目通过 HTTPS 在各自的 .test 域名上运行，为每个站点使用不同的 PHP 版本，并通过一个不到 32 MB 的 Rust 守护进程管理数据库、邮件和开发工具。免费、采用 MIT 许可证、无需 root，也无需 Docker。

hero:
  pill: 开源 · 无需 ROOT · MIT
  # Shown in place of the pill while set; remove to bring the pill back.
  announce:
    badge: 新版
    text: YERD 2.1.2 · 查看新功能
    link: /zh/releases/v2-1-2
  lines:
    - 本地 PHP 开发
  accent: 轻装上阵。
  tagline: 托管目录中的每个项目都会立即在各自的 .test 域名上运行，并提供 HTTPS、按站点设置的 PHP 版本、数据库和邮件。只需一个小巧的 Rust 守护进程，完全无需 Docker。
  actions:
    - theme: brand
      text: 开始使用 →
      link: /zh/guide/getting-started
    - theme: alt
      text: 在 GitHub 上查看
      link: https://github.com/forjedio/yerd
  platforms: macOS (Apple Silicon) · Debian · Ubuntu · Arch · Fedora
  shot:
    light: /images/sites-light.webp
    dark: /images/sites-dark.webp
    alt: Yerd 桌面应用的“站点”页面，列表旁打开了一个站点的详情

stats:
  - value: < 32 MB
    label: 单个 RUST 守护进程
  - value: '0'
    label: 容器或虚拟机
  - value: 1 条命令
    label: 让目录变成在线站点
  - value: MIT
    label: 免费且开源

footprint:
  eyebrow: 资源占用
  heading: 蓝色细条就是 YERD。
  sub: 下方长条代表 1.6 GB，大约是容器运行时在提供第一个站点之前就要占用的内存。Yerd 的守护进程只是左侧发光的那几个像素。
  scaleMax: 1600
  ticks: ['0', 400 MB, 800 MB, 1.2 GB, 1.6 GB]
  yerd:
    label: YERD · < 32 MB
    mb: 32
  middle:
    label: ELECTRON 应用 · ~180 MB
    mb: 180
  full:
    label: 容器运行时 · ~1.6 GB

capabilities:
  eyebrow: 功能
  heading: 每项功能都有对应的命令。
  sub: 桌面应用和 CLI 驱动的是同一个守护进程。凡是能点击完成的操作，都能写成脚本。
  items:
    - icon: grid
      title: 零配置站点
      details: 把项目放进托管目录，它会立即在自己的 .test 域名上运行。
      command: yerd park ~/Code
      link: /zh/guide/sites
    - icon: lock
      title: 自动 HTTPS
      details: 本地证书颁发机构按需为每个站点签发证书。无需 mkcert，也没有浏览器警告。
      command: yerd secure my-app
      link: /zh/guide/https
    - icon: stack
      title: 按站点设置 PHP
      details: 按需安装任意多个 PHP 版本，设置全局默认版本，再为有不同要求的站点固定版本。
      command: yerd use 8.4
      link: /zh/guide/php-versions
    - icon: database
      title: 数据库与缓存
      details: MySQL、MariaDB、PostgreSQL、MongoDB、Redis 和 Meilisearch 作为原生进程受到监管，并随守护进程一起启动。
      command: yerd db create app
      link: /zh/guide/services
    - icon: mail
      title: 邮件，本地捕获
      details: 项目发送的每封邮件都会在本机被捕获，并可在应用中阅读。不会有任何邮件发出。
      command: yerd mail list
      link: /zh/guide/mail
    - icon: shield
      title: 自我诊断
      details: 状态显示哪些内容正在运行。诊断会准确指出哪里出了问题，并修复可以安全修复的问题。
      command: yerd doctor fix
      link: /zh/guide/diagnostics

steps:
  eyebrow: 从零开始
  heading: 三条命令，站点即可运行。
  items:
    - command: yerd install php 8.5
      details: PHP 并不随 Yerd 附带。Yerd 会按需下载预编译的静态构建，并为你监管它的 FPM 进程池。
    - command: yerd park ~/Code
      details: 目录中的每个项目都会立即在各自的 .test 域名上提供服务，无需任何配置文件。
    - command: yerd secure my-app
      details: 证书由你自己的本地 CA 按需签发。绿色锁形图标，没有浏览器警告，也无需 mkcert。

app:
  eyebrow: 应用
  heading: 一个窗口，掌控整个工具链。
  sub: 站点、PHP 版本、服务、邮件和 Laravel 遥测数据：桌面应用只是一个轻量窗口，背后是 CLI 所驱动的同一个守护进程。
  primary:
    light: /images/overview-light.webp
    dark: /images/overview-dark.webp
    alt: Yerd 桌面应用的“概览”仪表盘
  secondary:
    - light: /images/mail-light.webp
      dark: /images/mail-dark.webp
      alt: Yerd 桌面应用的“邮件”页面，打开了一封捕获的邮件
    - light: /images/services-light.webp
      dark: /images/services-dark.webp
      alt: Yerd 桌面应用的“服务”页面
  captions:
    - 概览 · 所有项目和服务一目了然
    - 邮件 · 服务 · 就地管理
  chipsLabel: 同样支持按需安装
  chips:
    - MySQL
    - MariaDB
    - PostgreSQL
    - MongoDB
    - Redis
    - Meilisearch
    - SMTP 邮件
    - Composer
    - Node
    - Bun
    - pnpm
    - Laravel 调试输出
    - 局域网共享

compare:
  eyebrow: 对比
  heading: YERD 与同类工具的比较。
  sub: 与其他本地 PHP 工具进行客观的并列对比，也会说明它们在哪些方面更合适。
  more: 在一张表中查看所有替代方案

closing:
  lines:
    - 只是做个网站，
    - 何必运行一座数据中心。
  sub: 免费，采用 MIT 许可证。支持 macOS 和 Linux。无需账号，无需订阅。
  actions:
    - theme: brand
      text: 开始使用 →
      link: /zh/guide/getting-started
    - theme: alt
      text: 在 GitHub 上查看
      link: https://github.com/forjedio/yerd
---
