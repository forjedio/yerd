---
layout: CompareLayout
pageClass: compare-page
slug: flock
title: 'Flock PHP Alternative: Yerd vs Flock'
description: Comparing Flock and Yerd for local Laravel and PHP development? Both run natively with no Docker. Yerd adds MIT licensing, PHP 7.4 to 8.5 on every OS, LAN sharing and per-site workers. An honest comparison.

hero:
  pill: COMPARISON · UPDATED DECEMBER 2026
  lines:
    - YERD VS FLOCK.
  accent: TWO NATIVE TOOLS, COMPARED.
  tagline: Flock and Yerd agree on the big things - native processes, no Docker, no paid tier, open source. Where they differ is the licence, the reach of the CLI and the day-to-day Laravel workflow.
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
      - You want a permissive MIT licence rather than AGPL-3.0.
      - You maintain older apps on PHP 7.4 or 8.0 on a Mac or Linux.
      - You want queue workers, Horizon and Vite started per site and stopped when idle.
      - You test on your phone over the LAN, or share through ngrok or zrok as well as Cloudflare.
  them:
    title: Choose Flock if
    points:
      - You are on Windows. Flock runs there natively and Yerd doesn't yet.
      - You need Typesense, pgvector or TimescaleDB.
      - You use git worktrees and want each branch served automatically.
      - You want FrankenPHP or Octane, or a fully native UI on each OS.

table:
  eyebrow: FEATURE BY FEATURE
  heading: CLOSE COUSINS, DIFFERENT STRENGTHS.
  sub: Both serve .test sites over trusted HTTPS from native processes, with no containers and no account. Here is where they part ways.
  caption: Feature comparison between Yerd and Flock
  columns:
    - name: Yerd
      primary: true
    - name: Flock
  groups:
    - name: Platform and licence
      rows:
        - feature: Price
          cells: [Free, Free]
        - feature: Open source (MIT)
          cells: [yes, 'partial: AGPL-3.0']
        - feature: macOS (Apple Silicon)
          cells: [yes, 'yes: macOS 15 or newer']
        - feature: Linux
          cells: ['yes: Debian, Ubuntu, Arch, Fedora', 'yes: Ubuntu 24.04+, Fedora, Arch']
        - feature: Windows
          cells: ['no: Planned', yes]
    - name: Sites and runtimes
      rows:
        - feature: Native processes, no Docker or VM
          cells: [yes, yes]
        - feature: .test domains with trusted HTTPS
          cells: [yes, yes]
        - feature: PHP version per site
          cells: ['yes: 7.4 to 8.5', 'partial: 8.1 to 8.5 on macOS and Linux']
        - feature: Node version per site
          cells: [yes, yes]
        - feature: Imports your Flock sites and settings
          cells: ['yes: One project or all at once', 'Not applicable']
        - feature: Queue, Horizon and Vite processes per site
          cells: ['yes: Start on request, stop when idle', no]
        - feature: Reverse proxies with path rules
          cells: [yes, 'partial: Whole host']
        - feature: Laravel Rust and Laravel Go apps
          cells: [yes, 'partial: Laravel Rust only']
        - feature: FrankenPHP and Octane worker mode
          cells: [no, yes]
        - feature: Git worktree sites
          cells: [no, yes]
    - name: Services and debugging
      rows:
        - feature: MySQL, MariaDB, PostgreSQL, Redis (Valkey)
          cells: [yes, yes]
        - feature: Meilisearch and S3 storage
          cells: [yes, yes]
        - feature: PostGIS
          cells: [yes, yes]
        - feature: MongoDB
          cells: [yes, yes]
        - feature: Typesense, pgvector, TimescaleDB
          cells: [no, yes]
        - feature: Mail capture
          cells: [yes, yes]
        - feature: Dumps and queries, no package needed
          cells: [yes, yes]
        - feature: Automatic N+1 and slow query flags
          cells: ['yes: Insights', no]
        - feature: Xdebug
          cells: [yes, yes]
        - feature: Code coverage
          cells: ['yes: pcov', 'yes: pcov']
    - name: Sharing and AI
      rows:
        - feature: Public share links
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Cloudflare']
        - feature: Cloudflare tunnel on your own domain
          cells: [yes, no]
        - feature: LAN access from your phone
          cells: ['yes: Beta', no]
        - feature: MCP server for AI agents
          cells: [yes, yes]
  checked: Flock details checked on 4 December 2026 against
  sources:
    - text: flockphp.com
      link: https://flockphp.com
    - text: the Flock repository and docs
      link: https://github.com/flock-php/flock

gains:
  eyebrow: WHAT YOU GAIN
  heading: WHY PICK YERD OVER FLOCK.
  items:
    - title: A permissive licence
      text: Yerd is MIT. Use it, fork it or build on it inside your company without AGPL's network-use obligations.
      link: https://github.com/forjedio/yerd
    - title: Legacy PHP, everywhere
      text: PHP 7.4, 8.0 and 8.1 install on macOS and Linux behind an explicit opt-in, next to every supported release.
      link: /guide/php-versions#legacy-php-versions
    - title: Workers that sleep
      text: Add Vite, Horizon or a queue worker to a site. Yerd starts them on the first request and stops them after 15 idle minutes.
      link: /guide/site-processes
    - title: More ways to share
      text: Cloudflare quick links and named tunnels on your own domain, ngrok, zrok, and LAN access with a one-command phone setup.
      link: /guide/sharing
    - title: Insights, not just dumps
      text: Per-route request timings, with N+1, duplicate and slow queries flagged for you, alongside the live dump and query feed.
      link: /guide/laravel-dumps
    - title: Servers and CI too
      text: A CLI-only tarball and install script run Yerd headless on a server, with the same commands as the desktop.
      link: /guide/headless

fits:
  eyebrow: TO BE FAIR
  heading: WHERE FLOCK IS THE BETTER CHOICE.
  sub: Flock is a well-built tool with a clear focus, and in a few areas it is ahead.
  items:
    - title: You're on Windows
      text: Flock runs natively on Windows 10 and 11 with a WinUI app. Yerd is macOS and Linux only for now.
    - title: You need a wider service catalogue
      text: Flock ships Typesense, pgvector and TimescaleDB. Yerd does not.
    - title: You work in git worktrees
      text: Flock serves each worktree at its branch subdomain and sets up dependencies, .env and the database for you.
    - title: You want hardened public shares
      text: Flock's shares turn debug off, block tools like Telescope and Horizon, and can require an email one-time code. Its CA is also name-constrained to your local TLD.

switching:
  eyebrow: MOVING FROM FLOCK
  heading: SAME FOLDERS, SAME .TEST NAMES.
  text: Stop Flock so it releases ports 80 and 443, install Yerd, and run yerd migrate flock to park the same folders, link the same sites and recreate your proxies, with each site's PHP, Node and HTTPS. Flock's files are only read. To try first, skip elevation and use ports 8080 and 8443.
  link:
    text: Read the switching guide
    href: /guide/switching-to-yerd

faq:
  head:
    eyebrow: QUESTIONS
    heading: YERD VS FLOCK, ANSWERED.
  items:
    - q: Are Yerd and Flock both free?
      a: Yes. Neither has a paid tier or needs an account. Yerd is MIT-licensed and Flock is AGPL-3.0.
    - q: Do Yerd and Flock use Docker?
      a: Neither does. Both run PHP, the web server and databases as native processes on your machine.
    - q: Which one supports older PHP versions?
      a: Yerd installs PHP 7.4, 8.0 and 8.1 on macOS and Linux as an opt-in legacy channel, as well as 8.2 to 8.5. Flock supports 8.1 to 8.5 on macOS and Linux, and adds 7.4 and 8.0 on Windows.
    - q: Can Yerd run Laravel queue workers and Vite for me?
      a: Yes. Site processes start Vite, Horizon, queue workers or any command when you open the site, wait until they are ready, and stop them when the site goes idle.
    - q: Can I run Yerd and Flock together?
      a: Not both on ports 80 and 443. Stop one before elevating the other, or run Yerd unelevated on ports 8080 and 8443.

others:
  eyebrow: MORE COMPARISONS
  heading: COMPARE YERD WITH OTHER TOOLS.

closing:
  lines:
    - NATIVE PHP DEVELOPMENT,
    - MIT-LICENSED AND COMPLETE.
  sub: Free and MIT-licensed. macOS and Linux. No account, no subscription.
  actions:
    - theme: brand
      text: Get started →
      link: /guide/getting-started
    - theme: alt
      text: View on GitHub
      link: https://github.com/forjedio/yerd
---
