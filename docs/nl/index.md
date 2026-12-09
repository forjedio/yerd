---
layout: HomeLayout
pageClass: home-page

# A descriptive <title> for the homepage (the default would just be "Yerd").
title: Yerd - Lokale PHP-ontwikkelomgeving voor macOS en Linux
titleTemplate: false
description: Serveer elk project in een map op een eigen .test-domein via HTTPS, draai per site een andere PHP-versie en beheer databases, mail en tools vanuit één Rust-daemon van minder dan 32 MB. Gratis, MIT-licentie, zonder root en zonder Docker.

hero:
  pill: OPEN SOURCE · ZONDER ROOT · MIT
  # Shown in place of the pill while set; remove to bring the pill back.
  announce:
    badge: NIEUW
    text: YERD 2.1.1 · BEKIJK WAT ER NIEUW IS
    link: /nl/releases/v2-1-1
  lines:
    - LOKAAL PHP,
    - ZONDER DE
  accent: BALLAST.
  tagline: Elk project in een geparkeerde map draait direct op een eigen .test-domein - HTTPS, PHP per site, databases en mail. Eén kleine Rust-daemon, en nergens Docker.
  actions:
    - theme: brand
      text: Aan de slag →
      link: /nl/guide/getting-started
    - theme: alt
      text: Bekijk op GitHub
      link: https://github.com/forjedio/yerd
  platforms: macOS (Apple Silicon) · Debian · Ubuntu · Arch · Fedora
  shot:
    light: /images/sites-light.webp
    dark: /images/sites-dark.webp
    alt: De pagina Sites in de Yerd-desktop-app, met de details van een site geopend naast de lijst

stats:
  - value: < 32 MB
    label: ÉÉN RUST-DAEMON
  - value: '0'
    label: CONTAINERS OF VM'S
  - value: 1 CMD
    label: VAN MAP NAAR LIVE SITES
  - value: MIT
    label: GRATIS EN OPEN SOURCE

footprint:
  eyebrow: VOETAFDRUK
  heading: DAT BLAUWE RANDJE IS YERD.
  sub: De balk hieronder staat voor 1,6 GB - ongeveer wat een container-runtime je kost voordat er ook maar één site draait. De daemon van Yerd is die paar pixels die links oplichten.
  scaleMax: 1600
  ticks: ['0', 400 MB, 800 MB, '1,2 GB', '1,6 GB']
  yerd:
    label: YERD · < 32 MB
    mb: 32
  middle:
    label: ELECTRON-APP · ~180 MB
    mb: 180
  full:
    label: CONTAINER-RUNTIME · ~1,6 GB

capabilities:
  eyebrow: WAT HET DOET
  heading: ELKE FUNCTIE HEEFT EEN COMMANDO.
  sub: De desktop-app en de CLI sturen dezelfde daemon aan. Alles wat je kunt aanklikken, kun je ook scripten.
  items:
    - icon: grid
      title: Sites zonder configuratie
      details: Zet een project in een geparkeerde map en het draait meteen op een eigen .test-domein.
      command: yerd park ~/Code
      link: /nl/guide/sites
    - icon: lock
      title: Automatisch HTTPS
      details: Een lokale certificaatautoriteit geeft op verzoek een certificaat per site uit. Geen mkcert, geen browserwaarschuwingen.
      command: yerd secure my-app
      link: /nl/guide/https
    - icon: stack
      title: PHP per site
      details: Installeer zoveel PHP-versies als je nodig hebt, stel een globale standaard in en pin de sites die afwijken.
      command: yerd use 8.4
      link: /nl/guide/php-versions
    - icon: database
      title: Databases en caches
      details: MySQL, MariaDB, PostgreSQL, MongoDB, Redis en Meilisearch, bewaakt als native processen en gestart met de daemon.
      command: yerd db create app
      link: /nl/guide/services
    - icon: mail
      title: Mail, lokaal opgevangen
      details: Elk bericht dat je apps versturen, wordt op je machine opgevangen en is leesbaar in de app. Er ontsnapt niets.
      command: yerd mail list
      link: /nl/guide/mail
    - icon: shield
      title: Stelt zelf de diagnose
      details: Status laat zien wat er draait. Diagnose vertelt je precies wat er kapot is en repareert de veilige problemen.
      command: yerd doctor fix
      link: /nl/guide/diagnostics

steps:
  eyebrow: VANAF NUL
  heading: DRIE COMMANDO'S NAAR EEN WERKENDE SITE.
  items:
    - command: yerd install php 8.5
      details: PHP wordt niet meegeleverd. Yerd downloadt op verzoek een kant-en-klare statische build en bewaakt de FPM-pool voor je.
    - command: yerd park ~/Code
      details: Elk project in de map wordt geserveerd op een eigen .test-domein, direct en zonder configuratiebestand.
    - command: yerd secure my-app
      details: Een certificaat dat op verzoek wordt uitgegeven door je eigen lokale CA. Groen slotje, geen browserwaarschuwingen, geen mkcert.

app:
  eyebrow: DE APP
  heading: ÉÉN VENSTER OP JE HELE TOOLCHAIN.
  sub: Sites, PHP-versies, services, mail en Laravel-telemetrie - de desktop-app is een dun venster op dezelfde daemon die de CLI aanstuurt.
  primary:
    light: /images/overview-light.webp
    dark: /images/overview-dark.webp
    alt: Het Overzicht-dashboard van de Yerd-desktop-app
  secondary:
    - light: /images/mail-light.webp
      dark: /images/mail-dark.webp
      alt: De pagina Mail in de Yerd-desktop-app, met een opgevangen e-mail geopend
    - light: /images/services-light.webp
      dark: /images/services-dark.webp
      alt: De pagina Services in de Yerd-desktop-app
  captions:
    - OVERZICHT · al je projecten en services in één oogopslag
    - MAIL · SERVICES · ter plekke beheerd
  chipsLabel: OOK OP VERZOEK GEÏNSTALLEERD
  chips:
    - MySQL
    - MariaDB
    - PostgreSQL
    - MongoDB
    - Redis
    - Meilisearch
    - SMTP-mail
    - Composer
    - Node
    - Bun
    - pnpm
    - Laravel-dumps
    - Delen via LAN

compare:
  eyebrow: VERGELIJKEN
  heading: HOE YERD ZICH VERHOUDT.
  sub: Eerlijke vergelijkingen naast elkaar met de andere lokale PHP-tools, inclusief waar zij de betere keuze zijn.
  more: Bekijk alle alternatieven in één tabel

closing:
  lines:
    - STOP MET EEN HEEL DATACENTER
    - VOOR EEN WEBSITE.
  sub: Gratis en met MIT-licentie. macOS en Linux. Geen account, geen abonnement.
  actions:
    - theme: brand
      text: Aan de slag →
      link: /nl/guide/getting-started
    - theme: alt
      text: Bekijk op GitHub
      link: https://github.com/forjedio/yerd
---
