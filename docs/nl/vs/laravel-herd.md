---
layout: CompareLayout
pageClass: compare-page
slug: laravel-herd
title: 'Alternatief voor Laravel Herd op macOS en Linux: Yerd vs Herd'
description: Op zoek naar een alternatief voor Laravel Herd? Yerd is gratis, heeft een MIT-licentie en draait op Linux en macOS, met databases, mail opvangen en Insights gratis inbegrepen. Een eerlijke vergelijking tussen Yerd en Herd.

hero:
  pill: VERGELIJKING · BIJGEWERKT IN DECEMBER 2026
  lines:
    - YERD VS LARAVEL HERD.
  accent: HET OPEN-SOURCE ALTERNATIEF.
  tagline: Herd maakte .test-domeinen en PHP met één klik moeiteloos. Yerd geeft je dezelfde ervaring op zowel Linux als macOS, gratis en met MIT-licentie, met de databases, mail en Insights die Herd achter Pro houdt.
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
      - Je ontwikkelt op Linux, of wisselt tussen een Mac en een Linux-machine.
      - Je MySQL, PostgreSQL, Redis, mail opvangen en N+1-detectie wilt zonder abonnement van $99.
      - Je een tool wilt die je kunt lezen, controleren, forken en waaraan je kunt bijdragen.
      - Je liever hebt dat er bij dagelijks werk niets als beheerder draait.
  them:
    title: Kies Laravel Herd als
    points:
      - Je op Windows werkt. Daar draait Yerd nog niet.
      - Je deployt met Forge of Laravel Cloud en dat in dezelfde app wilt.
      - Je Typesense of een ingebouwde SPX-profiler nodig hebt.
      - Je de tool wilt die het Laravel-team bouwt en aanraadt.

table:
  eyebrow: FUNCTIE VOOR FUNCTIE
  heading: WAAR ZE VERSCHILLEN, EN WAAR NIET.
  sub: Beide serveren .test-sites via vertrouwd HTTPS met een andere PHP-versie per project. De verschillen zitten in platforms, prijs en wat je gratis krijgt.
  caption: Functievergelijking tussen Yerd en Laravel Herd
  columns:
    - name: Yerd
      primary: true
    - name: Laravel Herd
  groups:
    - name: Platform en licentie
      rows:
        - feature: Prijs
          cells: ['Gratis, alles inbegrepen', 'Gratis versie, Pro vanaf $99/jaar']
        - feature: Open source (MIT)
          cells: [yes, 'no: Propriëtair']
        - feature: macOS (Apple Silicon)
          cells: [yes, yes]
        - feature: Linux
          hint: Pakketten voor Debian, Ubuntu, Arch en Fedora
          cells: [yes, 'no: Nog niet beschikbaar']
        - feature: Windows
          cells: ['no: Gepland', yes]
        - feature: Installatie zonder interface voor servers en CI
          cells: [yes, no]
    - name: Sites en runtimes
      rows:
        - feature: .test-domeinen met vertrouwd HTTPS
          cells: [yes, yes]
        - feature: PHP-versie per site
          cells: ['yes: 7.4 t/m 8.5', 'yes: 7.4 t/m 8.5']
        - feature: Node-versie per site
          cells: [yes, yes]
        - feature: Zonder root in dagelijks gebruik
          hint: Geen beheerdersservice die op de achtergrond draait
          cells: [yes, 'no: Beheerdershelperservice']
        - feature: Reverse proxy's
          cells: ['yes: Hele host en padregels', 'yes: Hele host']
        - feature: Projectbestand in versiebeheer
          cells: ['yes: .yerd.toml', 'yes: herd.yml']
        - feature: Importeert je Herd-sites en -instellingen
          cells: ['yes: Eén project of alles tegelijk', 'Niet van toepassing']
        - feature: Laravel Rust- en Laravel Go-apps
          cells: [yes, 'partial: Alleen macOS']
        - feature: Queue-, Horizon- en Vite-processen per site
          cells: ['yes: Starten op verzoek, stoppen bij inactiviteit', 'yes: artisan dev']
    - name: Services
      rows:
        - feature: MySQL, MariaDB, PostgreSQL, Redis
          cells: ['yes: Gratis', 'partial: Pro']
        - feature: Meilisearch
          cells: ['yes: Gratis', 'partial: Pro']
        - feature: S3-compatibele opslag
          cells: ['yes: Gratis', 'partial: Pro']
        - feature: Laravel Reverb
          cells: ['yes: Gratis', 'partial: Pro']
        - feature: MongoDB
          cells: ['yes: Gratis', 'partial: Pro']
        - feature: Typesense
          cells: [no, 'partial: Pro']
    - name: Debuggen
      rows:
        - feature: Mail opvangen
          cells: ['yes: Gratis', 'partial: Pro']
        - feature: Dumps, queries en N+1-detectie
          cells: ['yes: Insights, gratis', 'partial: Insights, Pro']
        - feature: Xdebug
          cells: ['yes: Schakelaar per versie', 'yes: Automatische detectie met Pro']
        - feature: Codedekking
          cells: ['yes: pcov', yes]
        - feature: Profiler
          cells: [no, 'yes: SPX']
        - feature: Tinker in de app
          cells: ['yes: Gratis', 'partial: Pro']
    - name: Delen, AI en deploys
      rows:
        - feature: Openbare deellinks
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Expose']
        - feature: MCP-server voor AI-agents
          cells: [yes, yes]
        - feature: Ingebouwde werkruimte voor agents
          cells: [no, 'yes: Herd Studio']
        - feature: Deploys naar Forge en Laravel Cloud
          cells: [no, yes]
  checked: Gegevens over Herd gecontroleerd op 4 december 2026 aan de hand van
  sources:
    - text: herd.laravel.com
      link: https://herd.laravel.com
    - text: de documentatie van Herd
      link: https://herd.laravel.com/docs
    - text: de aankondiging van Herd 2
      link: https://laravel-news.com/laravel-herd-2

gains:
  eyebrow: WAT JE WINT
  heading: WAAROM HERD-GEBRUIKERS OVERSTAPPEN OP YERD.
  items:
    - title: Eindelijk Linux
      text: Herd heeft geen Linux-build. Yerd levert .deb-, .rpm- en Arch-pakketten voor x86-64 en arm64, met dezelfde app en CLI als op de Mac.
      link: /nl/guide/getting-started
    - title: Geen Pro-versie
      text: Databases, MongoDB, Redis, Meilisearch, S3-opslag, Reverb, mail en Insights zijn allemaal gratis. Niets zit op slot, niets verloopt.
      link: /nl/guide/services
    - title: Zonder root, by design
      text: Eén keer sudo yerd elevate tijdens de installatie, daarna draaien de daemon, de CLI en de app allemaal als jij. Alleen één kleine helper raakt ooit het systeem aan.
      link: /nl/guide/elevation
    - title: Open en controleerbaar
      text: Rust met MIT-licentie, met de hele stack in één openbare repository. Lees het, fork het of stuur een pull request.
      link: https://github.com/forjedio/yerd
    - title: Drie tunnelproviders
      text: Deel via Cloudflare, ngrok of zrok, ook met een benoemde Cloudflare-tunnel op je eigen domein, en open sites op je telefoon via het LAN.
      link: /nl/guide/sharing
    - title: Klein en native
      text: Eén Rust-daemon van minder dan 32 MB, geen Electron, geen containers. PHP-builds worden pas gedownload als je erom vraagt.
      link: /nl/guide/introduction

fits:
  eyebrow: EERLIJK IS EERLIJK
  heading: WAAR HERD DE BETERE KEUZE IS.
  sub: Herd is een verzorgde tool van het Laravel-team, en voor sommige mensen is het de juiste.
  items:
    - title: Je werkt op Windows
      text: Herd draait native op Windows 10 en 11. Yerd is voorlopig alleen voor macOS en Linux.
    - title: Je deployt met Forge of Laravel Cloud
      text: Herd kan vanuit hetzelfde venster deployen, een SSH-sessie openen en .env-bestanden synchroniseren met Forge, en pushen naar Laravel Cloud. Yerd heeft geen deploy-integratie.
    - title: Je hebt Typesense of een profiler nodig
      text: Herd Pro levert Typesense mee, en elke versie bevat een SPX-profiler. Yerd biedt nog geen van beide.
    - title: Je wilt een AI-werkruimte en sites per worktree
      text: Herd Studio geeft agents een chat, een diff-weergave en een terminal, en Workspaces geven elke git-worktree een eigen site en een eigen kopie van de database.

switching:
  eyebrow: OVERSTAPPEN VAN HERD
  heading: STAP IN EEN MIDDAG OVER, OF PROBEER HET GEWOON.
  text: Je projecten blijven waar ze zijn. Stop Herd zodat het poort 80 en 443 vrijgeeft, installeer Yerd en voer yerd migrate herd uit om dezelfde mappen te parkeren, dezelfde sites te koppelen en per site de PHP-versie, HTTPS en herd.yml-instellingen over te nemen. De bestanden van Herd worden alleen gelezen. Je kunt Yerd ook naast Herd draaien op poort 8080 en 8443 zonder iets te veranderen.
  link:
    text: Lees de overstapgids
    href: /nl/guide/switching-to-yerd

faq:
  head:
    eyebrow: VRAGEN
    heading: YERD VS HERD, BEANTWOORD.
  items:
    - q: Is Yerd een gratis alternatief voor Laravel Herd Pro?
      a: Ja. Yerd heeft geen betaalde versie. MySQL, MariaDB, PostgreSQL, MongoDB, Redis (Valkey), Meilisearch, S3-opslag, Reverb, mail opvangen en Insights, dat N+1- en trage queries signaleert, zijn allemaal gratis inbegrepen.
    - q: Draait Laravel Herd op Linux?
      a: Niet per december 2026. Volgens de site van Herd wordt er aan Linux-ondersteuning gewerkt, maar is die nog niet klaar. Yerd draait vandaag al op Debian, Ubuntu, Arch en Fedora, en op Macs met Apple Silicon.
    - q: Kan ik Yerd en Herd op dezelfde Mac draaien?
      a: Niet allebei tegelijk op poort 80 en 443. Stop Herd voordat je de rechten van Yerd verhoogt, of laat Herd draaien en bereik de sites van Yerd op poort 8080 en 8443 terwijl je het uitprobeert.
    - q: Moet ik mijn Herd-projecten aanpassen om ze in Yerd te draaien?
      a: Nee. Yerd serveert mappen, dus parkeer dezelfde map en je sites houden hun .test-namen. Yerd installeert zijn eigen PHP-builds, dus installeer de versies die je projecten gebruiken.
    - q: Wordt Yerd gemaakt door het Laravel-team?
      a: Nee. Yerd is een onafhankelijk open-sourceproject van Forjed. Het is niet verbonden aan Laravel of Beyond Code.

others:
  eyebrow: MEER VERGELIJKINGEN
  heading: VERGELIJK YERD MET ANDERE TOOLS.

closing:
  lines:
    - DE HERD-ERVARING,
    - GRATIS OP MAC EN LINUX.
  sub: Gratis en met MIT-licentie. macOS en Linux. Geen account, geen abonnement.
  actions:
    - theme: brand
      text: Aan de slag →
      link: /nl/guide/getting-started
    - theme: alt
      text: Bekijk op GitHub
      link: https://github.com/forjedio/yerd
---
