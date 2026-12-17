---
layout: CompareLayout
pageClass: compare-page
slug: lerd
title: 'Alternatief voor Lerd zonder containers: Yerd vs Lerd'
description: Op zoek naar een alternatief voor Lerd? Yerd geeft je .test-sites, vertrouwd HTTPS en PHP per site op Linux en macOS als native processen, zonder Podman, zonder VM en zonder systeembrede poortwijzigingen. Een eerlijke vergelijking tussen Yerd en Lerd.

hero:
  pill: VERGELIJKING · BIJGEWERKT IN DECEMBER 2026
  lines:
    - YERD VS LERD.
  accent: NATIVE, GEEN CONTAINERS.
  tagline: Lerd en Yerd brengen allebei .test-sites en vertrouwd HTTPS naar Linux, en hebben allebei een MIT-licentie. Lerd draait je stack in rootless Podman-containers. Yerd draait hem als gewone native processen vanuit één kleine daemon, met een desktop-app erbovenop.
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
      - Je geen Podman wilt, geen container-images en op een Mac geen Linux-VM die gigabytes RAM vasthoudt.
      - Je op macOS bestanden op volle snelheid wilt benaderen zonder van runtime te wisselen.
      - Je toegang tot lage poorten liever aan één binary geeft dan aan elke gebruiker op de machine.
      - Je naast een volledige CLI ook een native desktop-app wilt.
  them:
    title: Kies Lerd als
    points:
      - Je services nodig hebt die Yerd niet meelevert, zoals OpenSearch, Solr, Kafka of LocalStack.
      - Je git-worktrees gebruikt en elke branch als eigen site geserveerd wilt hebben.
      - Je per site FrankenPHP of de worker-modus van Octane wilt.
      - Je een browserdashboard wilt dat je vanaf een andere machine kunt openen.

table:
  eyebrow: FUNCTIE VOOR FUNCTIE
  heading: HETZELFDE DOEL, EEN ANDER FUNDAMENT.
  sub: Beide zijn gratis en open source en serveren .test-sites via vertrouwd HTTPS met een PHP-versie per project. Het echte verschil is wat eronder draait.
  caption: Functievergelijking tussen Yerd en Lerd
  columns:
    - name: Yerd
      primary: true
    - name: Lerd
  groups:
    - name: Platform en licentie
      rows:
        - feature: Prijs
          cells: [Gratis, Gratis]
        - feature: Open source (MIT)
          cells: [yes, yes]
        - feature: Linux
          cells: [yes, yes]
        - feature: macOS
          cells: ['yes: Native processen', 'partial: Podman-VM, optionele native runtime']
        - feature: Windows
          cells: ['no: Gepland', 'partial: Via WSL2']
    - name: Hoe het draait
      rows:
        - feature: Hoe de stack draait
          cells: ['Native processen', 'Rootless Podman-containers']
        - feature: Geen container-runtime nodig
          cells: [yes, no]
        - feature: Toegang tot lage poorten beperkt tot één binary
          hint: Lerd verlaagt de grens voor onbevoorrechte poorten voor het hele systeem
          cells: ['yes: setcap of launchd-sockets', no]
        - feature: Native desktop-app
          cells: [yes, 'partial: Webdashboard, Electron-wrapper']
        - feature: Volledige opdrachtregel
          cells: [yes, yes]
    - name: Sites en runtimes
      rows:
        - feature: .test-domeinen met vertrouwd HTTPS
          cells: [yes, yes]
        - feature: PHP-versie per site
          cells: ['yes: 7.4 t/m 8.5', 'yes: 7.4 t/m 8.6']
        - feature: Node-versie per site
          cells: [yes, yes]
        - feature: Projectbestand in versiebeheer
          cells: ['yes: .yerd.toml', 'yes: .lerd.yaml']
        - feature: Importeert je Lerd-sites en -instellingen
          cells: ['yes: Eén project of alles tegelijk', 'Niet van toepassing']
        - feature: Queue-, Horizon- en Vite-processen per site
          cells: ['yes: Starten op verzoek, stoppen bij inactiviteit', yes]
        - feature: Laravel Rust- en Laravel Go-apps
          cells: [yes, 'yes: Generieke dev-server']
        - feature: FrankenPHP en de worker-modus van Octane
          cells: [no, yes]
        - feature: Sites per git-worktree
          cells: [no, yes]
    - name: Services en debuggen
      rows:
        - feature: MySQL, MariaDB, PostgreSQL, Redis
          cells: [yes, yes]
        - feature: Meilisearch en S3-opslag
          cells: [yes, yes]
        - feature: OpenSearch, Solr, Kafka, LocalStack
          cells: [no, yes]
        - feature: Mail opvangen
          cells: [yes, yes]
        - feature: Dumps en queries vastleggen
          cells: ['yes: Insights, met N+1-detectie', yes]
        - feature: Xdebug
          cells: [yes, yes]
    - name: Delen en AI
      rows:
        - feature: Openbare deellinks
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Zes providers']
        - feature: LAN-toegang vanaf je telefoon
          cells: ['yes: Bèta', yes]
        - feature: MCP-server voor AI-agents
          cells: ['yes: Geen destructieve tools', yes]
  checked: Gegevens over Lerd gecontroleerd op 4 december 2026 aan de hand van
  sources:
    - text: lerd.sh
      link: https://lerd.sh
    - text: de repository en documentatie van Lerd
      link: https://github.com/lerd-env/lerd

gains:
  eyebrow: WAT JE WINT
  heading: WAAROM NATIVE BOVEN CONTAINERS.
  items:
    - title: Niets tussen jou en PHP
      text: Geen Podman, geen images om te pullen of opnieuw te bouwen, geen VM. PHP-FPM, databases en de proxy zijn gewone processen die je in je proceslijst ziet.
      link: /nl/guide/daemon
    - title: Standaard snel op een Mac
      text: Je projectbestanden worden rechtstreeks van schijf gelezen. Er is geen VM-mount die requests vertraagt en geen tweede runtime om aan te zetten.
      link: /nl/guide/php-versions
    - title: Beperkte rechten
      text: Poort 80 en 443 gaan naar de eigen daemon van Yerd, via setcap op Linux en launchd-sockets op macOS. De rest van het systeem houdt zijn poortregels.
      link: /nl/guide/elevation
    - title: Een echte desktop-app
      text: Een native tray-app met pagina's voor Sites, PHP, Services, Mail en Insights, die dezelfde daemon aanstuurt als de CLI.
      link: /nl/guide/desktop-app
    - title: Insights ingebouwd
      text: Requesttijden per route, plus detectie van N+1-, dubbele en trage queries, zonder dat je een package in je app hoeft te installeren.
      link: /nl/guide/laravel-dumps
    - title: Voorzichtige agents
      text: De MCP-server van Yerd kan aanmaken en configureren, maar heeft geen destructieve tools en kan je gegevens niet van je machine afsturen.
      link: /nl/guide/ai-agents

fits:
  eyebrow: EERLIJK IS EERLIJK
  heading: WAAR LERD DE BETERE KEUZE IS.
  sub: Lerd is een snel ontwikkelend project met veel functies, en containers geven het echte flexibiliteit.
  items:
    - title: Je hebt ongebruikelijke services nodig
      text: De servicestore van Lerd dekt OpenSearch, Solr, Kafka, LocalStack, Selenium en meer, en wordt bijgewerkt zonder nieuwe Lerd-release. Yerd levert zeven engines.
    - title: Je leeft in git-worktrees
      text: Lerd serveert elke worktree op een eigen branchdomein met een eigen database. Yerd heeft geen ondersteuning voor worktrees.
    - title: Je wilt FrankenPHP of Octane
      text: Lerd kan een site op FrankenPHP draaien, inclusief worker-modus. Yerd serveert PHP alleen via PHP-FPM.
    - title: Je werkt op Windows
      text: Lerd draait vandaag al op Windows via WSL2. Yerd draait nog niet op Windows.

switching:
  eyebrow: OVERSTAPPEN VAN LERD
  heading: STOP DE CONTAINERS, PARKEER DE MAP.
  text: Voer lerd stop uit zodat de containers poort 80 en 443 vrijgeven, installeer Yerd en voer yerd migrate lerd uit. Dat parkeert dezelfde mappen, koppelt dezelfde sites en zet elke .lerd.yaml om in een .yerd.toml, zodat je sites terugkomen op dezelfde .test-namen, native geserveerd. De bestanden van Lerd worden alleen gelezen, dus Lerd kan geïnstalleerd blijven terwijl je beslist.
  link:
    text: Lees de overstapgids
    href: /nl/guide/switching-to-yerd

faq:
  head:
    eyebrow: VRAGEN
    heading: YERD VS LERD, BEANTWOORD.
  items:
    - q: Wat is het belangrijkste verschil tussen Yerd en Lerd?
      a: Lerd draait nginx, PHP-FPM en je services als rootless Podman-containers, en op macOS binnen een Podman-VM. Yerd draait dezelfde onderdelen als native processen die worden bewaakt door één kleine Rust-daemon, dus er is helemaal geen container-runtime.
    - q: Zijn Yerd en Lerd allebei gratis en open source?
      a: Ja. Beide hebben een MIT-licentie en geen betaalde versie.
    - q: Is Yerd een goed alternatief voor Herd op Linux?
      a: Ja. Herd heeft geen Linux-build, en Yerd geeft je dezelfde .test-domeinen, vertrouwd HTTPS en PHP per site op Debian, Ubuntu, Arch en Fedora, met een desktop-app en een CLI.
    - q: Heeft Yerd sudo nodig?
      a: Eén keer. sudo yerd elevate vertrouwt de certificaatautoriteit van Yerd, stuurt .test naar de DNS van Yerd en laat de daemon van Yerd poort 80 en 443 binden. Daarna draaien de daemon, de CLI en de app allemaal als jij.
    - q: Kan ik Yerd en Lerd tegelijk draaien?
      a: Niet allebei op poort 80 en 443. Stop eerst Lerd, of probeer Yerd zonder verhoging en bereik de sites op poort 8080 en 8443.

others:
  eyebrow: MEER VERGELIJKINGEN
  heading: VERGELIJK YERD MET ANDERE TOOLS.

closing:
  lines:
    - LOKAAL PHP,
    - ZONDER DE CONTAINERS.
  sub: Gratis en met MIT-licentie. macOS en Linux. Geen account, geen abonnement.
  actions:
    - theme: brand
      text: Aan de slag →
      link: /nl/guide/getting-started
    - theme: alt
      text: Bekijk op GitHub
      link: https://github.com/forjedio/yerd
---
