---
layout: CompareLayout
pageClass: compare-page
title: 'Alternatieven voor Laravel Herd vergeleken: Yerd, Lerd, Flock en EnvKit'
description: De beste alternatieven voor Laravel Herd op macOS en Linux, naast elkaar vergeleken. Yerd, Lerd, Flock en EnvKit op prijs, licentie, platforms, services en functies, inclusief wanneer elk de juiste keuze is.

hero:
  pill: VERGELIJKING · BIJGEWERKT IN DECEMBER 2026
  lines:
    - ALTERNATIEVEN VOOR LARAVEL HERD,
  accent: NAAST ELKAAR.
  tagline: Herd legde de lat voor lokaal PHP. Inmiddels zijn er meerdere manieren om .test-sites, vertrouwd HTTPS en PHP per site te krijgen. Zo verhouden Yerd, Herd, Lerd, Flock en EnvKit zich tot elkaar, en zo zie je welke bij je past.
  actions:
    - theme: brand
      text: Aan de slag met Yerd →
      link: /nl/guide/getting-started
    - theme: alt
      text: Bekijk de tabel
      link: '#features'

table:
  eyebrow: ALLE VIJF, ÉÉN TABEL
  heading: DE KORTE VERSIE.
  sub: Elke tool hier serveert .test-sites via vertrouwd HTTPS met een PHP-versie per project, en ze hebben allemaal een MCP-server voor AI-agents. Dit zijn de rijen waarop ze verschillen.
  caption: Functievergelijking van Yerd, Laravel Herd, Lerd, Flock en EnvKit
  columns:
    - name: Yerd
      primary: true
    - name: Herd
    - name: Lerd
    - name: Flock
    - name: EnvKit
  groups:
    - name: Platform en licentie
      rows:
        - feature: Prijs
          cells: [Gratis, 'Gratis, Pro $99/jaar', Gratis, Gratis, Gratis]
        - feature: Open source (MIT)
          cells: [yes, no, yes, 'partial: AGPL-3.0', no]
        - feature: macOS
          cells: [yes, yes, 'partial: Podman-VM', yes, yes]
        - feature: Linux
          cells: [yes, no, yes, yes, yes]
        - feature: Windows
          cells: ['no: Gepland', yes, 'partial: WSL2', yes, yes]
        - feature: Werkt zonder containers
          cells: [yes, yes, no, yes, yes]
    - name: Gratis inbegrepen
      rows:
        - feature: MySQL, PostgreSQL, Redis
          cells: [yes, 'partial: Pro', yes, yes, yes]
        - feature: Mail opvangen
          cells: [yes, 'partial: Pro', yes, yes, yes]
        - feature: Dumps en queries vastleggen
          cells: [yes, 'partial: Pro', yes, yes, yes]
    - name: Workflow
      rows:
        - feature: Queue- en Vite-processen per site
          cells: [yes, yes, yes, no, yes]
        - feature: Openbare deellinks
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Expose', 'yes: Zes providers', 'yes: Cloudflare', yes]
  checked: Gecontroleerd op 4 december 2026 aan de hand van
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
  eyebrow: HET KORTE ANTWOORD
  heading: WELKE MOET JE KIEZEN?
  sub: Er is geen beste tool voor iedereen. Dit is onze eerlijke mening, inclusief waar Yerd niet het antwoord is.
  items:
    - title: Gratis, open source, macOS en Linux - Yerd
      text: Native processen vanuit één daemon van minder dan 32 MB, een desktop-app en een volledige CLI, met databases, mail en Insights inbegrepen. MIT-licentie, in dagelijks gebruik zonder root.
    - title: Windows - Herd, Flock of EnvKit
      text: Yerd draait nog niet op Windows. Herd is daar het meest uitgewerkt, Flock is open source en native, en EnvKit is gratis en closed source.
    - title: Deployen met Forge of Laravel Cloud - Herd
      text: Herd deployt, synchroniseert .env-bestanden en opent SSH-sessies vanuit de app. Geen van de andere integreert met de hosting van Laravel.
    - title: Ongebruikelijke services of volledige isolatie - Lerd
      text: De containerstore van Lerd dekt OpenSearch, Solr, Kafka en LocalStack, ten koste van het draaien van Podman, en een VM op macOS.

faq:
  head:
    eyebrow: VRAGEN
    heading: HERD-ALTERNATIEVEN, BEANTWOORD.
  items:
    - q: Wat is het beste alternatief voor Laravel Herd op Linux?
      a: Herd heeft geen Linux-build. Yerd, Lerd en Flock draaien allemaal op Linux. Yerd en Flock draaien native zonder containers; Lerd gebruikt rootless Podman. Yerd heeft een MIT-licentie, levert pakketten voor Debian, Ubuntu, Arch en Fedora op x86-64 en arm64, en bevat een desktop-app en een volledige CLI.
    - q: Is er een gratis alternatief voor Herd Pro?
      a: Ja. Yerd, Lerd, Flock en EnvKit zijn allemaal gratis. Yerd bevat MySQL, MariaDB, PostgreSQL, MongoDB, Redis, Meilisearch, S3-opslag, mail opvangen en Insights, zonder betaalde versie.
    - q: Welke Herd-alternatieven zijn open source?
      a: Yerd en Lerd hebben een MIT-licentie en Flock heeft AGPL-3.0. Laravel Herd en EnvKit zijn closed source.
    - q: Welke alternatieven werken zonder Docker?
      a: Yerd, Flock, EnvKit en Herd draaien PHP en services als native processen. Lerd gebruikt rootless Podman-containers in plaats van Docker.

others:
  eyebrow: IN DETAIL
  heading: LEES EEN VOLLEDIGE VERGELIJKING.

closing:
  lines:
    - LOKAAL PHP,
    - ZONDER DE BALLAST.
  sub: Gratis en met MIT-licentie. macOS en Linux. Geen account, geen abonnement.
  actions:
    - theme: brand
      text: Aan de slag →
      link: /nl/guide/getting-started
    - theme: alt
      text: Bekijk op GitHub
      link: https://github.com/forjedio/yerd
---
