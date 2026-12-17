---
layout: CompareLayout
pageClass: compare-page
slug: envkit
title: 'EnvKit Alternative: Yerd vs EnvKit'
description: Comparing EnvKit and Yerd? Both are free local PHP environments. Yerd is open source under MIT, small and native, with arm64 Linux builds and a headless install. An honest Yerd vs EnvKit comparison.

hero:
  pill: COMPARISON · UPDATED DECEMBER 2026
  lines:
    - YERD VS ENVKIT.
  accent: OPEN SOURCE, BY DESIGN.
  tagline: EnvKit and Yerd are both free, all-in-one local stacks for PHP. EnvKit's source is closed. Yerd's is MIT-licensed, built from one small Rust daemon you can read end to end.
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
      - You want the source code, under a licence that lets you fork it and ship it.
      - You run Linux on arm64, or want Yerd headless on a server.
      - You want to share sites on your own domain, or through ngrok or zrok.
      - You want one small Rust daemon you can read end to end.
  them:
    title: Choose EnvKit if
    points:
      - You are on Windows. EnvKit runs there and Yerd doesn't yet.
      - You need Typesense, Memcached, Apache or FrankenPHP, or phpMyAdmin and pgAdmin in one click.
      - You want a Git panel inside the app.
      - You are moving from Laragon, XAMPP or WampServer and want an importer.

table:
  eyebrow: FEATURE BY FEATURE
  heading: BOTH FREE. ONLY ONE IS OPEN.
  sub: Both give every project a trusted .test domain, a PHP version of its own, databases and mail capture. Here is how they differ.
  caption: Feature comparison between Yerd and EnvKit
  columns:
    - name: Yerd
      primary: true
    - name: EnvKit
  groups:
    - name: Platform and licence
      rows:
        - feature: Price
          cells: [Free, Free]
        - feature: Open source (MIT)
          cells: [yes, 'no: Closed source']
        - feature: macOS (Apple Silicon)
          cells: [yes, yes]
        - feature: Linux
          cells: ['yes: x86-64 and arm64', 'partial: x86-64 only']
        - feature: Windows
          cells: ['no: Planned', yes]
        - feature: Headless install for servers and CI
          cells: [yes, 'Not documented']
    - name: Sites and runtimes
      rows:
        - feature: .test domains with trusted HTTPS
          cells: [yes, yes]
        - feature: PHP version per site
          cells: [yes, yes]
        - feature: Node version per site
          cells: [yes, yes]
        - feature: Choice of web server
          cells: ['no: Built-in proxy', 'yes: nginx, Apache, Caddy, FrankenPHP']
        - feature: Queue workers, scheduler and Vite per site
          cells: ['yes: Start on request, stop when idle', yes]
        - feature: Laravel Rust and Laravel Go apps
          cells: [yes, 'yes: Beta']
        - feature: Command line
          cells: [yes, yes]
        - feature: Committed project file
          cells: ['yes: .yerd.toml', 'yes: envkit.json']
        - feature: Imports your envkit.json settings
          cells: ['yes: One project at a time', 'Not applicable']
    - name: Services and debugging
      rows:
        - feature: MySQL, MariaDB, PostgreSQL, Redis
          cells: [yes, yes]
        - feature: Meilisearch and S3 storage
          cells: [yes, yes]
        - feature: MongoDB
          cells: [yes, yes]
        - feature: Typesense, Memcached
          cells: [no, yes]
        - feature: phpMyAdmin, pgAdmin
          cells: [no, yes]
        - feature: Mail capture
          cells: [yes, yes]
        - feature: Dumps, queries and N+1 detection
          cells: [yes, yes]
        - feature: Xdebug
          cells: [yes, yes]
        - feature: Git panel in the app
          cells: [no, yes]
        - feature: Tinker in the app
          cells: [yes, yes]
    - name: Sharing and AI
      rows:
        - feature: Public share links
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Cloudflare']
        - feature: Share on your own domain
          cells: [yes, 'partial: envkit.net subdomains']
        - feature: LAN access from your phone
          cells: ['yes: One-command device setup (beta)', 'partial: Copy hosts-file lines by hand']
        - feature: MCP server for AI agents
          cells: [yes, yes]
  checked: EnvKit details checked on 4 December 2026 against
  sources:
    - text: envkit.net
      link: https://envkit.net
    - text: EnvKit's own Yerd comparison
      link: https://envkit.net/vs/yerd

gains:
  eyebrow: WHAT YOU GAIN
  heading: WHY OPEN SOURCE MATTERS HERE.
  items:
    - title: Read what runs as you
      text: A local dev tool installs a certificate authority and edits your DNS. With Yerd you can read exactly how, in one public repository.
      link: /guide/elevation
    - title: A licence you can build on
      text: MIT means you can fork Yerd, patch it for your team, or ship it inside your own tooling. Closed source can't promise that.
      link: https://github.com/forjedio/yerd
    - title: Small and native
      text: One Rust daemon under 32 MB, with PHP and services downloaded only when you ask for them. No bundled runtimes you never use.
      link: /guide/introduction
    - title: More ways to share
      text: Cloudflare quick links or a named tunnel on your own domain, ngrok and zrok, plus a one-command setup that lets your phone trust Yerd over the LAN.
      link: /guide/sharing
    - title: Linux on arm64, and servers
      text: Packages for x86-64 and arm64 Debian, Ubuntu and Fedora, an Arch package, and a headless install for servers and CI.
      link: /guide/headless
    - title: Rootless by design
      text: One sudo yerd elevate at setup, then the daemon, CLI and app all run as you. Only one tiny helper ever touches the system.
      link: /guide/elevation

fits:
  eyebrow: TO BE FAIR
  heading: WHERE ENVKIT IS THE BETTER CHOICE.
  sub: EnvKit packs a lot into one free app, and for some setups it fits better.
  items:
    - title: You're on Windows
      text: EnvKit runs on Windows 10 and 11. Yerd is macOS and Linux only for now.
    - title: You need Typesense or Apache
      text: EnvKit bundles Typesense and Memcached, and lets you pick nginx, Apache, Caddy or FrankenPHP. Yerd does none of these.
    - title: You want admin UIs built in
      text: phpMyAdmin, pgAdmin and mongo-express are one click away in EnvKit. With Yerd you bring your own database client.
    - title: You're leaving Laragon or XAMPP
      text: EnvKit can import your sites from Laragon, XAMPP, WampServer and Herd. Yerd imports from Herd, Valet, Lerd, Flock and EnvKit only.

switching:
  eyebrow: MOVING FROM ENVKIT
  heading: SAME PROJECTS, NOW ON OPEN SOURCE.
  text: Stop EnvKit so it releases ports 80 and 443, install Yerd and park the folder your projects live in. Every project comes back on its own .test domain, and Yerd offers to turn each envkit.json into a .yerd.toml. You can try Yerd first on ports 8080 and 8443 without elevating.
  link:
    text: Read the switching guide
    href: /guide/switching-to-yerd

faq:
  head:
    eyebrow: QUESTIONS
    heading: YERD VS ENVKIT, ANSWERED.
  items:
    - q: Is EnvKit open source?
      a: No. EnvKit is free to use, but its source code is not public. Yerd is open source under the MIT licence.
    - q: Are Yerd and EnvKit both free?
      a: Yes. Neither has a paid tier or needs an account.
    - q: Does Yerd run on Windows?
      a: Not yet. Yerd runs on Apple Silicon Macs and on Debian, Ubuntu, Arch and Fedora Linux. Windows support is planned.
    - q: Can I run Yerd and EnvKit on the same machine?
      a: Not both on ports 80 and 443. Stop EnvKit first, or run Yerd unelevated on ports 8080 and 8443 while you try it.

others:
  eyebrow: MORE COMPARISONS
  heading: COMPARE YERD WITH OTHER TOOLS.

closing:
  lines:
    - YOUR WHOLE PHP STACK,
    - AND THE SOURCE TO GO WITH IT.
  sub: Free and MIT-licensed. macOS and Linux. No account, no subscription.
  actions:
    - theme: brand
      text: Get started →
      link: /guide/getting-started
    - theme: alt
      text: View on GitHub
      link: https://github.com/forjedio/yerd
---
