---
layout: CompareLayout
pageClass: compare-page
slug: flock
title: 'Alternatief voor Flock PHP: Yerd vs Flock'
description: Vergelijk je Flock en Yerd voor lokale Laravel- en PHP-ontwikkeling? Beide draaien native zonder Docker. Yerd voegt een MIT-licentie toe, PHP 7.4 t/m 8.5 op elk OS, delen via LAN en workers per site. Een eerlijke vergelijking.

hero:
  pill: VERGELIJKING · BIJGEWERKT IN DECEMBER 2026
  lines:
    - YERD VS FLOCK.
  accent: TWEE NATIVE TOOLS, VERGELEKEN.
  tagline: Flock en Yerd zijn het eens over de grote dingen - native processen, geen Docker, geen betaalde versie, open source. Ze verschillen in licentie, in wat de CLI kan en in de dagelijkse Laravel-workflow.
  actions:
    - theme: brand
      text: Aan de slag →
      link: /nl/guide/getting-started
    - theme: alt
      text: Functies vergelijken
      link: '#features'

verdict:
  yerd:
    title: Kies Yerd als
    points:
      - Je een permissieve MIT-licentie wilt in plaats van AGPL-3.0.
      - Je oudere apps op PHP 7.4 of 8.0 onderhoudt op een Mac of Linux.
      - Je queue-workers, Horizon en Vite per site wilt laten starten en bij inactiviteit wilt laten stoppen.
      - Je op je telefoon test via het LAN, of deelt via ngrok of zrok naast Cloudflare.
  them:
    title: Kies Flock als
    points:
      - Je op Windows werkt. Flock draait daar native en Yerd nog niet.
      - Je Typesense, pgvector of TimescaleDB nodig hebt.
      - Je git-worktrees gebruikt en elke branch automatisch geserveerd wilt hebben.
      - Je FrankenPHP of Octane wilt, of een volledig native UI op elk OS.

table:
  eyebrow: FUNCTIE VOOR FUNCTIE
  heading: NAUW VERWANT, ANDERE STERKE PUNTEN.
  sub: Beide serveren .test-sites via vertrouwd HTTPS vanuit native processen, zonder containers en zonder account. Hier gaan ze uit elkaar.
  caption: Functievergelijking tussen Yerd en Flock
  columns:
    - name: Yerd
      primary: true
    - name: Flock
  groups:
    - name: Platform en licentie
      rows:
        - feature: Prijs
          cells: [Gratis, Gratis]
        - feature: Open source (MIT)
          cells: [yes, 'partial: AGPL-3.0']
        - feature: macOS (Apple Silicon)
          cells: [yes, 'yes: macOS 15 of nieuwer']
        - feature: Linux
          cells: ['yes: Debian, Ubuntu, Arch, Fedora', 'yes: Ubuntu 24.04+, Fedora, Arch']
        - feature: Windows
          cells: ['no: Gepland', yes]
    - name: Sites en runtimes
      rows:
        - feature: Native processen, geen Docker of VM
          cells: [yes, yes]
        - feature: .test-domeinen met vertrouwd HTTPS
          cells: [yes, yes]
        - feature: PHP-versie per site
          cells: ['yes: 7.4 t/m 8.5', 'partial: 8.1 t/m 8.5 op macOS en Linux']
        - feature: Node-versie per site
          cells: [yes, yes]
        - feature: Importeert je Flock-sites en -instellingen
          cells: ['yes: Eén project of alles tegelijk', 'Niet van toepassing']
        - feature: Queue-, Horizon- en Vite-processen per site
          cells: ['yes: Starten op verzoek, stoppen bij inactiviteit', no]
        - feature: Reverse proxy's met padregels
          cells: [yes, 'partial: Hele host']
        - feature: Laravel Rust- en Laravel Go-apps
          cells: [yes, 'partial: Alleen Laravel Rust']
        - feature: FrankenPHP en de worker-modus van Octane
          cells: [no, yes]
        - feature: Sites per git-worktree
          cells: [no, yes]
    - name: Services en debuggen
      rows:
        - feature: MySQL, MariaDB, PostgreSQL, Redis (Valkey)
          cells: [yes, yes]
        - feature: Meilisearch en S3-opslag
          cells: [yes, yes]
        - feature: PostGIS
          cells: [yes, yes]
        - feature: MongoDB
          cells: [yes, yes]
        - feature: Typesense, pgvector, TimescaleDB
          cells: [no, yes]
        - feature: Mail opvangen
          cells: [yes, yes]
        - feature: Dumps en queries, zonder package
          cells: [yes, yes]
        - feature: Automatische signalering van N+1- en trage queries
          cells: ['yes: Insights', no]
        - feature: Xdebug
          cells: [yes, yes]
        - feature: Codedekking
          cells: ['yes: pcov', 'yes: pcov']
    - name: Delen en AI
      rows:
        - feature: Openbare deellinks
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Cloudflare']
        - feature: Cloudflare-tunnel op je eigen domein
          cells: [yes, no]
        - feature: LAN-toegang vanaf je telefoon
          cells: ['yes: Bèta', no]
        - feature: MCP-server voor AI-agents
          cells: [yes, yes]
  checked: Gegevens over Flock gecontroleerd op 4 december 2026 aan de hand van
  sources:
    - text: flockphp.com
      link: https://flockphp.com
    - text: de repository en documentatie van Flock
      link: https://github.com/flock-php/flock

gains:
  eyebrow: WAT JE WINT
  heading: WAAROM YERD BOVEN FLOCK.
  items:
    - title: Een permissieve licentie
      text: Yerd is MIT. Gebruik het, fork het of bouw erop voort binnen je bedrijf, zonder de verplichtingen die AGPL stelt aan gebruik via een netwerk.
      link: https://github.com/forjedio/yerd
    - title: Legacy PHP, overal
      text: PHP 7.4, 8.0 en 8.1 installeer je op macOS en Linux na expliciete opt-in, naast elke ondersteunde release.
      link: /nl/guide/php-versions#legacy-php-versions
    - title: Workers die slapen
      text: Voeg Vite, Horizon of een queue-worker toe aan een site. Yerd start ze bij het eerste request en stopt ze na 15 minuten inactiviteit.
      link: /nl/guide/site-processes
    - title: Meer manieren om te delen
      text: Snelle Cloudflare-links en benoemde tunnels op je eigen domein, ngrok, zrok, en LAN-toegang met een telefoonsetup in één commando.
      link: /nl/guide/sharing
    - title: Insights, niet alleen dumps
      text: Requesttijden per route, waarbij N+1-, dubbele en trage queries voor je worden gesignaleerd, naast de live feed van dumps en queries.
      link: /nl/guide/laravel-dumps
    - title: Ook voor servers en CI
      text: Met een tarball met alleen de CLI en een installatiescript draai je Yerd zonder interface op een server, met dezelfde commando's als op de desktop.
      link: /nl/guide/headless

fits:
  eyebrow: EERLIJK IS EERLIJK
  heading: WAAR FLOCK DE BETERE KEUZE IS.
  sub: Flock is een goed gebouwde tool met een duidelijke focus, en op een paar punten loopt het voor.
  items:
    - title: Je werkt op Windows
      text: Flock draait native op Windows 10 en 11 met een WinUI-app. Yerd is voorlopig alleen voor macOS en Linux.
    - title: Je hebt een uitgebreidere servicecatalogus nodig
      text: Flock levert Typesense, pgvector en TimescaleDB. Yerd niet.
    - title: Je werkt in git-worktrees
      text: Flock serveert elke worktree op het subdomein van zijn branch en regelt de dependencies, .env en de database voor je.
    - title: Je wilt extra beveiligde openbare delingen
      text: Delingen van Flock zetten debug uit, blokkeren tools als Telescope en Horizon en kunnen een eenmalige code per e-mail vereisen. Ook is de CA beperkt tot namen in je lokale TLD.

switching:
  eyebrow: OVERSTAPPEN VAN FLOCK
  heading: DEZELFDE MAPPEN, DEZELFDE .TEST-NAMEN.
  text: Stop Flock zodat het poort 80 en 443 vrijgeeft, installeer Yerd en voer yerd migrate flock uit om dezelfde mappen te parkeren, dezelfde sites te koppelen en je proxy's opnieuw aan te maken, met per site PHP, Node en HTTPS. De bestanden van Flock worden alleen gelezen. Wil je eerst proberen, sla de verhoging dan over en gebruik poort 8080 en 8443.
  link:
    text: Lees de overstapgids
    href: /nl/guide/switching-to-yerd

faq:
  head:
    eyebrow: VRAGEN
    heading: YERD VS FLOCK, BEANTWOORD.
  items:
    - q: Zijn Yerd en Flock allebei gratis?
      a: Ja. Geen van beide heeft een betaalde versie of vereist een account. Yerd heeft een MIT-licentie en Flock AGPL-3.0.
    - q: Gebruiken Yerd en Flock Docker?
      a: Geen van beide. Beide draaien PHP, de webserver en databases als native processen op je machine.
    - q: Welke ondersteunt oudere PHP-versies?
      a: Yerd installeert PHP 7.4, 8.0 en 8.1 op macOS en Linux via een opt-in legacykanaal, naast 8.2 t/m 8.5. Flock ondersteunt 8.1 t/m 8.5 op macOS en Linux, en voegt op Windows 7.4 en 8.0 toe.
    - q: Kan Yerd Laravel-queue-workers en Vite voor me draaien?
      a: Ja. Siteprocessen starten Vite, Horizon, queue-workers of elk ander commando als je de site opent, wachten tot ze klaar zijn en stoppen ze als de site inactief wordt.
    - q: Kan ik Yerd en Flock samen draaien?
      a: Niet allebei op poort 80 en 443. Stop de ene voordat je de andere verhoogde rechten geeft, of draai Yerd zonder verhoging op poort 8080 en 8443.

others:
  eyebrow: MEER VERGELIJKINGEN
  heading: VERGELIJK YERD MET ANDERE TOOLS.

closing:
  lines:
    - NATIVE PHP-ONTWIKKELING,
    - MET MIT-LICENTIE EN COMPLEET.
  sub: Gratis en met MIT-licentie. macOS en Linux. Geen account, geen abonnement.
  actions:
    - theme: brand
      text: Aan de slag →
      link: /nl/guide/getting-started
    - theme: alt
      text: Bekijk op GitHub
      link: https://github.com/forjedio/yerd
---
