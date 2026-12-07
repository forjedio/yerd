---
layout: CompareLayout
pageClass: compare-page
title: 'Laravel Herd Alternatives Compared: Yerd, Lerd, Flock and EnvKit'
description: The best Laravel Herd alternatives for macOS and Linux, compared side by side. Yerd, Lerd, Flock and EnvKit on price, licence, platforms, services and features, including when each is the right pick.

hero:
  pill: COMPARISON · UPDATED DECEMBER 2026
  lines:
    - LARAVEL HERD ALTERNATIVES,
  accent: SIDE BY SIDE.
  tagline: Herd set the bar for local PHP. Today there are several ways to get .test sites, trusted HTTPS and per-site PHP. Here is how Yerd, Herd, Lerd, Flock and EnvKit compare, and which one suits you.
  actions:
    - theme: brand
      text: Get started with Yerd →
      link: /es/guide/getting-started
    - theme: alt
      text: See the table
      link: '#features'

table:
  eyebrow: ALL FIVE, ONE TABLE
  heading: THE SHORT VERSION.
  sub: Every tool here serves .test sites over trusted HTTPS with a PHP version per project, and all of them have an MCP server for AI agents. These are the rows where they differ.
  caption: Feature comparison of Yerd, Laravel Herd, Lerd, Flock and EnvKit
  columns:
    - name: Yerd
      primary: true
    - name: Herd
    - name: Lerd
    - name: Flock
    - name: EnvKit
  groups:
    - name: Platform and licence
      rows:
        - feature: Price
          cells: [Free, 'Free, Pro $99/yr', Free, Free, Free]
        - feature: Open source (MIT)
          cells: [yes, no, yes, 'partial: AGPL-3.0', no]
        - feature: macOS
          cells: [yes, yes, 'partial: Podman VM', yes, yes]
        - feature: Linux
          cells: [yes, no, yes, yes, yes]
        - feature: Windows
          cells: ['no: Planned', yes, 'partial: WSL2', yes, yes]
        - feature: Runs without containers
          cells: [yes, yes, no, yes, yes]
    - name: Included free
      rows:
        - feature: MySQL, PostgreSQL, Redis
          cells: [yes, 'partial: Pro', yes, yes, yes]
        - feature: Mail capture
          cells: [yes, 'partial: Pro', yes, yes, yes]
        - feature: Dumps and query capture
          cells: [yes, 'partial: Pro', yes, yes, yes]
    - name: Workflow
      rows:
        - feature: Queue and Vite processes per site
          cells: [yes, yes, yes, no, yes]
        - feature: Public share links
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Expose', 'yes: Six providers', 'yes: Cloudflare', yes]
  checked: Checked on 4 December 2026 against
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
  eyebrow: THE QUICK ANSWER
  heading: WHICH ONE SHOULD YOU PICK?
  sub: There is no single best tool for everyone. This is our honest take, including where Yerd isn't the answer.
  items:
    - title: Free, open source, macOS and Linux - Yerd
      text: Native processes from one daemon under 32 MB, a desktop app and a full CLI, with databases, mail and Insights included. MIT-licensed, rootless in daily use.
    - title: Windows - Herd, Flock or EnvKit
      text: Yerd doesn't run on Windows yet. Herd is the most polished there, Flock is open source and native, and EnvKit is free and closed source.
    - title: Deploying with Forge or Laravel Cloud - Herd
      text: Herd deploys, syncs .env files and opens SSH sessions from the app. None of the others integrate with Laravel's hosting.
    - title: Unusual services or full isolation - Lerd
      text: Lerd's container store covers OpenSearch, Solr, Kafka and LocalStack, at the cost of running Podman, and a VM on macOS.

faq:
  head:
    eyebrow: QUESTIONS
    heading: HERD ALTERNATIVES, ANSWERED.
  items:
    - q: What is the best Laravel Herd alternative for Linux?
      a: Herd has no Linux build. Yerd, Lerd and Flock all run on Linux. Yerd and Flock run natively with no containers; Lerd uses rootless Podman. Yerd is MIT-licensed, ships packages for Debian, Ubuntu, Arch and Fedora on x86-64 and arm64, and includes a desktop app and a full CLI.
    - q: Is there a free alternative to Herd Pro?
      a: Yes. Yerd, Lerd, Flock and EnvKit are all free. Yerd includes MySQL, MariaDB, PostgreSQL, MongoDB, Redis, Meilisearch, S3 storage, mail capture and Insights with no paid tier.
    - q: Which Herd alternatives are open source?
      a: Yerd and Lerd are MIT-licensed, and Flock is AGPL-3.0. Laravel Herd and EnvKit are closed source.
    - q: Which alternatives avoid Docker?
      a: Yerd, Flock, EnvKit and Herd run PHP and services as native processes. Lerd uses rootless Podman containers rather than Docker.

others:
  eyebrow: IN DEPTH
  heading: READ A FULL COMPARISON.

closing:
  lines:
    - LOCAL PHP,
    - WITHOUT THE WEIGHT.
  sub: Free and MIT-licensed. macOS and Linux. No account, no subscription.
  actions:
    - theme: brand
      text: Get started →
      link: /es/guide/getting-started
    - theme: alt
      text: View on GitHub
      link: https://github.com/forjedio/yerd
---
<!-- i18n:seed -->
