---
layout: CompareLayout
pageClass: compare-page
slug: envkit
title: 'Alternatief voor EnvKit: Yerd vs EnvKit'
description: Vergelijk je EnvKit en Yerd? Beide zijn gratis lokale PHP-omgevingen. Yerd is open source onder MIT, klein en native, met Linux-builds voor arm64 en een installatie zonder interface. Een eerlijke vergelijking tussen Yerd en EnvKit.

hero:
  pill: VERGELIJKING · BIJGEWERKT IN DECEMBER 2026
  lines:
    - YERD VS ENVKIT.
  accent: OPEN SOURCE, BY DESIGN.
  tagline: EnvKit en Yerd zijn allebei gratis alles-in-één lokale stacks voor PHP. De broncode van EnvKit is gesloten. Die van Yerd heeft een MIT-licentie en is gebouwd rond één kleine Rust-daemon die je van begin tot eind kunt lezen.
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
      - Je de broncode wilt, onder een licentie waarmee je hem mag forken en verspreiden.
      - Je Linux op arm64 draait, of Yerd zonder interface op een server wilt.
      - Je sites wilt delen op je eigen domein, of via ngrok of zrok.
      - Je één kleine Rust-daemon wilt die je van begin tot eind kunt lezen.
  them:
    title: Kies EnvKit als
    points:
      - Je op Windows werkt. EnvKit draait daar en Yerd nog niet.
      - Je Typesense, Memcached, Apache of FrankenPHP nodig hebt, of phpMyAdmin en pgAdmin met één klik.
      - Je een Git-paneel in de app wilt.
      - Je overstapt van Laragon, XAMPP of WampServer en een importfunctie wilt.

table:
  eyebrow: FUNCTIE VOOR FUNCTIE
  heading: ALLEBEI GRATIS. MAAR ÉÉN IS OPEN.
  sub: Beide geven elk project een vertrouwd .test-domein, een eigen PHP-versie, databases en mail opvangen. Zo verschillen ze.
  caption: Functievergelijking tussen Yerd en EnvKit
  columns:
    - name: Yerd
      primary: true
    - name: EnvKit
  groups:
    - name: Platform en licentie
      rows:
        - feature: Prijs
          cells: [Gratis, Gratis]
        - feature: Open source (MIT)
          cells: [yes, 'no: Closed source']
        - feature: macOS (Apple Silicon)
          cells: [yes, yes]
        - feature: Linux
          cells: ['yes: x86-64 en arm64', 'partial: Alleen x86-64']
        - feature: Windows
          cells: ['no: Gepland', yes]
        - feature: Installatie zonder interface voor servers en CI
          cells: [yes, 'Niet gedocumenteerd']
    - name: Sites en runtimes
      rows:
        - feature: .test-domeinen met vertrouwd HTTPS
          cells: [yes, yes]
        - feature: PHP-versie per site
          cells: [yes, yes]
        - feature: Node-versie per site
          cells: [yes, yes]
        - feature: Keuze van webserver
          cells: ['no: Ingebouwde proxy', 'yes: nginx, Apache, Caddy, FrankenPHP']
        - feature: Queue-workers, scheduler en Vite per site
          cells: ['yes: Starten op verzoek, stoppen bij inactiviteit', yes]
        - feature: Laravel Rust- en Laravel Go-apps
          cells: [yes, 'yes: Bèta']
        - feature: Opdrachtregel
          cells: [yes, yes]
        - feature: Projectbestand in versiebeheer
          cells: ['yes: .yerd.toml', 'yes: envkit.json']
        - feature: Importeert je envkit.json-instellingen
          cells: ['yes: Eén project tegelijk', 'Niet van toepassing']
    - name: Services en debuggen
      rows:
        - feature: MySQL, MariaDB, PostgreSQL, Redis
          cells: [yes, yes]
        - feature: Meilisearch en S3-opslag
          cells: [yes, yes]
        - feature: MongoDB
          cells: [yes, yes]
        - feature: Typesense, Memcached
          cells: [no, yes]
        - feature: phpMyAdmin, pgAdmin
          cells: [no, yes]
        - feature: Mail opvangen
          cells: [yes, yes]
        - feature: Dumps, queries en N+1-detectie
          cells: [yes, yes]
        - feature: Xdebug
          cells: [yes, yes]
        - feature: Git-paneel in de app
          cells: [no, yes]
        - feature: Tinker in de app
          cells: [yes, yes]
    - name: Delen en AI
      rows:
        - feature: Openbare deellinks
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Cloudflare']
        - feature: Delen op je eigen domein
          cells: [yes, 'partial: Subdomeinen van envkit.net']
        - feature: LAN-toegang vanaf je telefoon
          cells: ['yes: Apparaat instellen met één commando (bèta)', 'partial: Regels voor het hosts-bestand handmatig kopiëren']
        - feature: MCP-server voor AI-agents
          cells: [yes, yes]
  checked: Gegevens over EnvKit gecontroleerd op 4 december 2026 aan de hand van
  sources:
    - text: envkit.net
      link: https://envkit.net
    - text: de eigen vergelijking van EnvKit met Yerd
      link: https://envkit.net/vs/yerd

gains:
  eyebrow: WAT JE WINT
  heading: WAAROM OPEN SOURCE HIER TELT.
  items:
    - title: Lees wat er als jou draait
      text: Een lokale dev-tool installeert een certificaatautoriteit en past je DNS aan. Bij Yerd lees je precies hoe, in één openbare repository.
      link: /nl/guide/elevation
    - title: Een licentie waarop je kunt bouwen
      text: Dankzij MIT kun je Yerd forken, patchen voor je team of meeleveren in je eigen tooling. Closed source kan dat niet beloven.
      link: https://github.com/forjedio/yerd
    - title: Klein en native
      text: Eén Rust-daemon van minder dan 32 MB, waarbij PHP en services pas worden gedownload als je erom vraagt. Geen meegeleverde runtimes die je nooit gebruikt.
      link: /nl/guide/introduction
    - title: Meer manieren om te delen
      text: Snelle Cloudflare-links of een benoemde tunnel op je eigen domein, ngrok en zrok, plus een setup in één commando waarmee je telefoon Yerd via het LAN vertrouwt.
      link: /nl/guide/sharing
    - title: Linux op arm64, en servers
      text: Pakketten voor Debian, Ubuntu en Fedora op x86-64 en arm64, een Arch-pakket en een installatie zonder interface voor servers en CI.
      link: /nl/guide/headless
    - title: Zonder root, by design
      text: Eén keer sudo yerd elevate tijdens de installatie, daarna draaien de daemon, de CLI en de app allemaal als jij. Alleen één kleine helper raakt ooit het systeem aan.
      link: /nl/guide/elevation

fits:
  eyebrow: EERLIJK IS EERLIJK
  heading: WAAR ENVKIT DE BETERE KEUZE IS.
  sub: EnvKit stopt veel in één gratis app, en voor sommige setups past het beter.
  items:
    - title: Je werkt op Windows
      text: EnvKit draait op Windows 10 en 11. Yerd is voorlopig alleen voor macOS en Linux.
    - title: Je hebt Typesense of Apache nodig
      text: EnvKit levert Typesense en Memcached mee en laat je kiezen uit nginx, Apache, Caddy of FrankenPHP. Yerd doet geen van deze.
    - title: Je wilt ingebouwde beheer-UI's
      text: phpMyAdmin, pgAdmin en mongo-express zijn in EnvKit één klik verwijderd. Bij Yerd gebruik je je eigen databaseclient.
    - title: Je stapt over van Laragon of XAMPP
      text: EnvKit kan je sites importeren uit Laragon, XAMPP, WampServer en Herd. Yerd importeert alleen uit Herd, Valet, Lerd, Flock en EnvKit.

switching:
  eyebrow: OVERSTAPPEN VAN ENVKIT
  heading: DEZELFDE PROJECTEN, NU OP OPEN SOURCE.
  text: Stop EnvKit zodat het poort 80 en 443 vrijgeeft, installeer Yerd en parkeer de map waarin je projecten staan. Elk project komt terug op een eigen .test-domein, en Yerd biedt aan om elke envkit.json om te zetten in een .yerd.toml. Je kunt Yerd eerst zonder verhoging uitproberen op poort 8080 en 8443.
  link:
    text: Lees de overstapgids
    href: /nl/guide/switching-to-yerd

faq:
  head:
    eyebrow: VRAGEN
    heading: YERD VS ENVKIT, BEANTWOORD.
  items:
    - q: Is EnvKit open source?
      a: Nee. EnvKit is gratis te gebruiken, maar de broncode is niet openbaar. Yerd is open source onder de MIT-licentie.
    - q: Zijn Yerd en EnvKit allebei gratis?
      a: Ja. Geen van beide heeft een betaalde versie of vereist een account.
    - q: Draait Yerd op Windows?
      a: Nog niet. Yerd draait op Macs met Apple Silicon en op Debian, Ubuntu, Arch en Fedora Linux. Ondersteuning voor Windows is gepland.
    - q: Kan ik Yerd en EnvKit op dezelfde machine draaien?
      a: Niet allebei op poort 80 en 443. Stop eerst EnvKit, of draai Yerd zonder verhoging op poort 8080 en 8443 terwijl je het uitprobeert.

others:
  eyebrow: MEER VERGELIJKINGEN
  heading: VERGELIJK YERD MET ANDERE TOOLS.

closing:
  lines:
    - JE HELE PHP-STACK,
    - EN DE BRONCODE ERBIJ.
  sub: Gratis en met MIT-licentie. macOS en Linux. Geen account, geen abonnement.
  actions:
    - theme: brand
      text: Aan de slag →
      link: /nl/guide/getting-started
    - theme: alt
      text: Bekijk op GitHub
      link: https://github.com/forjedio/yerd
---
