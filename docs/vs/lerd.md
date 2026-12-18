---
layout: CompareLayout
pageClass: compare-page
slug: lerd
title: 'Lerd Alternative Without Containers: Yerd vs Lerd'
description: Looking for a Lerd alternative? Yerd gives you .test sites, trusted HTTPS and per-site PHP on Linux and macOS as native processes, with no Podman, no VM and no system-wide port changes. An honest Yerd vs Lerd comparison.

hero:
  pill: COMPARISON · UPDATED DECEMBER 2026
  lines:
    - YERD VS LERD.
  accent: NATIVE, NOT CONTAINERS.
  tagline: Lerd and Yerd both bring .test sites and trusted HTTPS to Linux, and both are MIT-licensed. Lerd runs your stack in rootless Podman containers. Yerd runs it as plain native processes from one small daemon, with a desktop app on top.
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
      - You don't want Podman, container images or, on a Mac, a Linux VM holding gigabytes of RAM.
      - You want full-speed file access on macOS without switching runtimes.
      - You'd rather low-port access went to one binary than to every user on the machine.
      - You want a native desktop app as well as a complete CLI.
  them:
    title: Choose Lerd if
    points:
      - You need services Yerd doesn't ship, such as OpenSearch, Solr, Kafka or LocalStack.
      - You use git worktrees and want each branch served as its own site.
      - You want FrankenPHP or Octane worker mode per site.
      - You like a browser dashboard you can reach from another machine.

table:
  eyebrow: FEATURE BY FEATURE
  heading: SAME GOAL, DIFFERENT FOUNDATIONS.
  sub: Both are free, open source and serve .test sites over trusted HTTPS with a PHP version per project. The real difference is what runs underneath.
  caption: Feature comparison between Yerd and Lerd
  columns:
    - name: Yerd
      primary: true
    - name: Lerd
  groups:
    - name: Platform and licence
      rows:
        - feature: Price
          cells: [Free, Free]
        - feature: Open source (MIT)
          cells: [yes, yes]
        - feature: Linux
          cells: [yes, yes]
        - feature: macOS
          cells: ['yes: Native processes', 'partial: Podman VM, optional native runtime']
        - feature: Windows
          cells: ['no: Planned', 'partial: Through WSL2']
    - name: How it runs
      rows:
        - feature: How the stack runs
          cells: ['Native processes', 'Rootless Podman containers']
        - feature: No container runtime required
          cells: [yes, no]
        - feature: Low-port access scoped to one binary
          hint: Lerd lowers the unprivileged port floor for the whole system
          cells: ['yes: setcap or launchd sockets', no]
        - feature: Native desktop app
          cells: [yes, 'partial: Web dashboard, Electron wrapper']
        - feature: Full command line
          cells: [yes, yes]
    - name: Sites and runtimes
      rows:
        - feature: .test domains with trusted HTTPS
          cells: [yes, yes]
        - feature: PHP version per site
          cells: ['yes: 7.4 to 8.5', 'yes: 7.4 to 8.6']
        - feature: Node version per site
          cells: [yes, yes]
        - feature: Committed project file
          cells: ['yes: .yerd.toml', 'yes: .lerd.yaml']
        - feature: Imports your Lerd sites and settings
          cells: ['yes: One project or all at once', 'Not applicable']
        - feature: Queue, Horizon and Vite processes per site
          cells: ['yes: Start on request, stop when idle', yes]
        - feature: Laravel Rust and Laravel Go apps
          cells: [yes, 'yes: Generic dev server']
        - feature: FrankenPHP and Octane worker mode
          cells: [no, yes]
        - feature: Git worktree sites
          cells: [no, yes]
    - name: Services and debugging
      rows:
        - feature: MySQL, MariaDB, PostgreSQL, Redis
          cells: [yes, yes]
        - feature: Meilisearch and S3 storage
          cells: [yes, yes]
        - feature: OpenSearch, Solr, Kafka, LocalStack
          cells: [no, yes]
        - feature: Mail capture
          cells: [yes, yes]
        - feature: Dumps and query capture
          cells: ['yes: Insights, with N+1 detection', yes]
        - feature: Xdebug
          cells: [yes, yes]
    - name: Sharing and AI
      rows:
        - feature: Public share links
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Six providers']
        - feature: LAN access from your phone
          cells: ['yes: Beta', yes]
        - feature: MCP server for AI agents
          cells: ['yes: No destructive tools', yes]
  checked: Lerd details checked on 4 December 2026 against
  sources:
    - text: lerd.sh
      link: https://lerd.sh
    - text: the Lerd repository and docs
      link: https://github.com/lerd-env/lerd

gains:
  eyebrow: WHAT YOU GAIN
  heading: WHY CHOOSE NATIVE OVER CONTAINERS.
  items:
    - title: Nothing between you and PHP
      text: No Podman, no images to pull or rebuild, no VM. PHP-FPM, databases and the proxy are ordinary processes you can see in your process list.
      link: /guide/daemon
    - title: Fast on a Mac, by default
      text: Your project files are read straight from disk. There is no VM file mount to slow requests down and no second runtime to switch on.
      link: /guide/php-versions
    - title: Narrow privileges
      text: Ports 80 and 443 go to Yerd's own daemon through setcap on Linux and launchd sockets on macOS. The rest of the system keeps its port rules.
      link: /guide/elevation
    - title: A real desktop app
      text: A native tray app with Sites, PHP, Services, Mail and Insights pages, driving the same daemon as the CLI.
      link: /guide/desktop-app
    - title: Insights built in
      text: Request timings per route, plus N+1, duplicate and slow query detection, with no package to install in your app.
      link: /guide/laravel-dumps
    - title: Careful agents
      text: Yerd's MCP server can create and configure, but has no destructive tools and cannot send your data off the machine.
      link: /guide/ai-agents

fits:
  eyebrow: TO BE FAIR
  heading: WHERE LERD IS THE BETTER CHOICE.
  sub: Lerd is a fast-moving, feature-rich project, and containers buy it real flexibility.
  items:
    - title: You need unusual services
      text: Lerd's service store covers OpenSearch, Solr, Kafka, LocalStack, Selenium and more, and updates without a Lerd release. Yerd ships seven engines.
    - title: You live in git worktrees
      text: Lerd serves each worktree on its own branch domain with its own database. Yerd has no worktree support.
    - title: You want FrankenPHP or Octane
      text: Lerd can run a site on FrankenPHP, including worker mode. Yerd serves PHP through PHP-FPM only.
    - title: You're on Windows
      text: Lerd runs on Windows through WSL2 today. Yerd does not run on Windows yet.

switching:
  eyebrow: MOVING FROM LERD
  heading: STOP THE CONTAINERS, PARK THE FOLDER.
  text: Run lerd stop so its containers release ports 80 and 443, install Yerd and run yerd migrate lerd. It parks the same folders, links the same sites and turns each .lerd.yaml into a .yerd.toml, so your sites come back on the same .test names, served natively. Lerd's files are only read, so it can stay installed while you decide.
  link:
    text: Read the switching guide
    href: /guide/switching-to-yerd

faq:
  head:
    eyebrow: QUESTIONS
    heading: YERD VS LERD, ANSWERED.
  items:
    - q: What is the main difference between Yerd and Lerd?
      a: Lerd runs nginx, PHP-FPM and your services as rootless Podman containers, and on macOS inside a Podman VM. Yerd runs the same pieces as native processes supervised by one small Rust daemon, so there is no container runtime at all.
    - q: Are Yerd and Lerd both free and open source?
      a: Yes. Both are MIT-licensed with no paid tier.
    - q: Is Yerd a good Herd alternative for Linux?
      a: Yes. Herd has no Linux build, and Yerd gives you the same .test domains, trusted HTTPS and per-site PHP on Debian, Ubuntu, Arch and Fedora, with a desktop app and a CLI.
    - q: Does Yerd need sudo?
      a: Once. sudo yerd elevate trusts Yerd's certificate authority, routes .test to Yerd's DNS and lets Yerd's daemon bind ports 80 and 443. After that, the daemon, CLI and app all run as you.
    - q: Can I run Yerd and Lerd at the same time?
      a: Not both on ports 80 and 443. Stop Lerd first, or try Yerd without elevating and reach its sites on ports 8080 and 8443.

others:
  eyebrow: MORE COMPARISONS
  heading: COMPARE YERD WITH OTHER TOOLS.

closing:
  lines:
    - LOCAL PHP,
    - WITHOUT THE CONTAINERS.
  sub: Free and MIT-licensed. macOS and Linux. No account, no subscription.
  actions:
    - theme: brand
      text: Get started →
      link: /guide/getting-started
    - theme: alt
      text: View on GitHub
      link: https://github.com/forjedio/yerd
---
