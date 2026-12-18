---
layout: CompareLayout
pageClass: compare-page
slug: laravel-herd
title: 'Laravel Herd Alternative for macOS & Linux: Yerd vs Herd'
description: Looking for a Laravel Herd alternative? Yerd is free, MIT-licensed and runs on Linux and macOS, with databases, mail capture and Insights included at no cost. An honest Yerd vs Herd comparison.

hero:
  pill: COMPARISON · UPDATED DECEMBER 2026
  lines:
    - YERD VS LARAVEL HERD.
  accent: THE OPEN-SOURCE ALTERNATIVE.
  tagline: Herd made .test domains and one-click PHP feel effortless. Yerd gives you the same experience on Linux as well as macOS, free and MIT-licensed, with the databases, mail and Insights that Herd keeps behind Pro.
  actions:
    - theme: brand
      text: Get started →
      link: /guide/getting-started
    - theme: alt
      text: Compare features
      link: '#features'

verdict:
  yerd:
    title: Choose Yerd if
    points:
      - You develop on Linux, or switch between a Mac and a Linux machine.
      - You want MySQL, PostgreSQL, Redis, mail capture and N+1 detection without a $99 subscription.
      - You want a tool you can read, audit, fork and contribute to.
      - You would rather nothing runs as administrator in day-to-day work.
  them:
    title: Choose Laravel Herd if
    points:
      - You are on Windows. Yerd does not run there yet.
      - You deploy with Forge or Laravel Cloud and want it in the same app.
      - You need Typesense or a built-in SPX profiler.
      - You want the tool the Laravel team builds and recommends.

table:
  eyebrow: FEATURE BY FEATURE
  heading: WHERE THEY DIFFER, AND WHERE THEY DON'T.
  sub: Both serve .test sites over trusted HTTPS with a different PHP version per project. The differences are platforms, price and what you get for free.
  caption: Feature comparison between Yerd and Laravel Herd
  columns:
    - name: Yerd
      primary: true
    - name: Laravel Herd
  groups:
    - name: Platform and licence
      rows:
        - feature: Price
          cells: ['Free, everything included', 'Free tier, Pro from $99/yr']
        - feature: Open source (MIT)
          cells: [yes, 'no: Proprietary']
        - feature: macOS (Apple Silicon)
          cells: [yes, yes]
        - feature: Linux
          hint: Debian, Ubuntu, Arch and Fedora packages
          cells: [yes, 'no: Not available yet']
        - feature: Windows
          cells: ['no: Planned', yes]
        - feature: Headless install for servers and CI
          cells: [yes, no]
    - name: Sites and runtimes
      rows:
        - feature: .test domains with trusted HTTPS
          cells: [yes, yes]
        - feature: PHP version per site
          cells: ['yes: 7.4 to 8.5', 'yes: 7.4 to 8.5']
        - feature: Node version per site
          cells: [yes, yes]
        - feature: Rootless in daily use
          hint: No administrator service running in the background
          cells: [yes, 'no: Admin helper service']
        - feature: Reverse proxies
          cells: ['yes: Whole host and path rules', 'yes: Whole host']
        - feature: Committed project file
          cells: ['yes: .yerd.toml', 'yes: herd.yml']
        - feature: Imports your Herd sites and settings
          cells: ['yes: One project or all at once', 'Not applicable']
        - feature: Laravel Rust and Laravel Go apps
          cells: [yes, 'partial: macOS only']
        - feature: Queue, Horizon and Vite processes per site
          cells: ['yes: Start on request, stop when idle', 'yes: artisan dev']
    - name: Services
      rows:
        - feature: MySQL, MariaDB, PostgreSQL, Redis
          cells: ['yes: Free', 'partial: Pro']
        - feature: Meilisearch
          cells: ['yes: Free', 'partial: Pro']
        - feature: S3-compatible storage
          cells: ['yes: Free', 'partial: Pro']
        - feature: Laravel Reverb
          cells: ['yes: Free', 'partial: Pro']
        - feature: MongoDB
          cells: ['yes: Free', 'partial: Pro']
        - feature: Typesense
          cells: [no, 'partial: Pro']
    - name: Debugging
      rows:
        - feature: Mail capture
          cells: ['yes: Free', 'partial: Pro']
        - feature: Dumps, queries and N+1 detection
          cells: ['yes: Insights, free', 'partial: Insights, Pro']
        - feature: Xdebug
          cells: ['yes: Per-version switch', 'yes: Auto-detection on Pro']
        - feature: Code coverage
          cells: ['yes: pcov', yes]
        - feature: Profiler
          cells: [no, 'yes: SPX']
        - feature: Tinker in the app
          cells: ['yes: Free', 'partial: Pro']
    - name: Sharing, AI and deploys
      rows:
        - feature: Public share links
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Expose']
        - feature: MCP server for AI agents
          cells: [yes, yes]
        - feature: Built-in agent workspace
          cells: [no, 'yes: Herd Studio']
        - feature: Forge and Laravel Cloud deploys
          cells: [no, yes]
  checked: Herd details checked on 4 December 2026 against
  sources:
    - text: herd.laravel.com
      link: https://herd.laravel.com
    - text: the Herd docs
      link: https://herd.laravel.com/docs
    - text: the Herd 2 announcement
      link: https://laravel-news.com/laravel-herd-2

gains:
  eyebrow: WHAT YOU GAIN
  heading: WHY HERD USERS MOVE TO YERD.
  items:
    - title: Linux, finally
      text: Herd has no Linux build. Yerd ships .deb, .rpm and Arch packages for x86-64 and arm64, with the same app and CLI as on the Mac.
      link: /guide/getting-started
    - title: No Pro tier
      text: Databases, MongoDB, Redis, Meilisearch, S3 storage, Reverb, mail and Insights are all free. Nothing is locked, nothing expires.
      link: /guide/services
    - title: Rootless by design
      text: One sudo yerd elevate at setup, then the daemon, CLI and app all run as you. Only one tiny helper ever touches the system.
      link: /guide/elevation
    - title: Open and auditable
      text: MIT-licensed Rust, with the whole stack in one public repository. Read it, fork it, or send a pull request.
      link: https://github.com/forjedio/yerd
    - title: Three tunnel providers
      text: Share through Cloudflare, ngrok or zrok, including a named Cloudflare tunnel on your own domain, and open sites on your phone over the LAN.
      link: /guide/sharing
    - title: Small and native
      text: One Rust daemon under 32 MB, no Electron, no containers. PHP builds download only when you ask for them.
      link: /guide/introduction

fits:
  eyebrow: TO BE FAIR
  heading: WHERE HERD IS THE BETTER CHOICE.
  sub: Herd is a polished tool from the Laravel team, and for some people it is the right one.
  items:
    - title: You work on Windows
      text: Herd runs natively on Windows 10 and 11. Yerd is macOS and Linux only for now.
    - title: You deploy with Forge or Laravel Cloud
      text: Herd can deploy, SSH and sync .env files with Forge, and push to Laravel Cloud, from the same window. Yerd has no deploy integration.
    - title: You need Typesense or a profiler
      text: Herd Pro bundles Typesense, and every tier includes an SPX profiler. Yerd offers neither yet.
    - title: You want an AI workspace and worktree sites
      text: Herd Studio gives agents a chat, diff view and terminal, and Workspaces give each git worktree its own site and database copy.

switching:
  eyebrow: MOVING FROM HERD
  heading: SWITCH IN AN AFTERNOON, OR JUST TRY IT.
  text: Your projects stay where they are. Stop Herd so it releases ports 80 and 443, install Yerd, and run yerd migrate herd to park the same folders, link the same sites and carry over each site's PHP version, HTTPS and herd.yml settings. Herd's files are only read. You can also run Yerd beside Herd on ports 8080 and 8443 without changing anything.
  link:
    text: Read the switching guide
    href: /guide/switching-to-yerd

faq:
  head:
    eyebrow: QUESTIONS
    heading: YERD VS HERD, ANSWERED.
  items:
    - q: Is Yerd a free alternative to Laravel Herd Pro?
      a: Yes. Yerd has no paid tier. MySQL, MariaDB, PostgreSQL, MongoDB, Redis (Valkey), Meilisearch, S3 storage, Reverb, mail capture and Insights, which flags N+1 and slow queries, are all included for free.
    - q: Does Laravel Herd run on Linux?
      a: Not as of December 2026. Herd's site says Linux support is being worked on but is not ready. Yerd runs on Debian, Ubuntu, Arch and Fedora today, as well as on Apple Silicon Macs.
    - q: Can I run Yerd and Herd on the same Mac?
      a: Not both on ports 80 and 443 at once. Stop Herd before you elevate Yerd, or leave Herd running and reach Yerd's sites on ports 8080 and 8443 while you try it.
    - q: Do my Herd projects need changes to run in Yerd?
      a: No. Yerd serves folders, so park the same directory and your sites keep their .test names. Yerd installs its own PHP builds, so install the versions your projects use.
    - q: Is Yerd made by the Laravel team?
      a: No. Yerd is an independent open-source project by Forjed. It is not affiliated with Laravel or Beyond Code.

others:
  eyebrow: MORE COMPARISONS
  heading: COMPARE YERD WITH OTHER TOOLS.

closing:
  lines:
    - THE HERD EXPERIENCE,
    - FREE ON MAC AND LINUX.
  sub: Free and MIT-licensed. macOS and Linux. No account, no subscription.
  actions:
    - theme: brand
      text: Get started →
      link: /guide/getting-started
    - theme: alt
      text: View on GitHub
      link: https://github.com/forjedio/yerd
---
