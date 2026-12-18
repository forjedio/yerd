---
layout: CompareLayout
pageClass: compare-page
slug: lerd
title: 'Lerd-Alternative ohne Container: Yerd vs Lerd'
description: Suchst du eine Alternative zu Lerd? Yerd bietet dir .test-Sites, vertrauenswürdiges HTTPS und PHP pro Site unter Linux und macOS als native Prozesse, ohne Podman, ohne VM und ohne systemweite Port-Änderungen. Ein ehrlicher Vergleich von Yerd und Lerd.

hero:
  pill: VERGLEICH · STAND DEZEMBER 2026
  lines:
    - YERD VS LERD.
  accent: NATIV STATT CONTAINER.
  tagline: Lerd und Yerd bringen beide .test-Sites und vertrauenswürdiges HTTPS auf Linux, und beide stehen unter der MIT-Lizenz. Lerd führt deinen Stack in rootless Podman-Containern aus. Yerd führt ihn als ganz normale native Prozesse aus einem kleinen Daemon aus, mit einer Desktop-App obendrauf.
  actions:
    - theme: brand
      text: Loslegen →
      link: /de/guide/getting-started
    - theme: alt
      text: Funktionen vergleichen
      link: '#features'

verdict:
  yerd:
    title: Wähle Yerd, wenn
    points:
      - du kein Podman, keine Container-Images und auf dem Mac keine Linux-VM willst, die Gigabytes an RAM belegt.
      - du unter macOS vollen Dateizugriff ohne Bremse willst, ohne die Runtime wechseln zu müssen.
      - dir lieber ist, dass nur ein einziges Programm niedrige Ports nutzen darf, statt jeder Benutzer auf dem Rechner.
      - du eine native Desktop-App und dazu eine vollständige CLI willst.
  them:
    title: Wähle Lerd, wenn
    points:
      - du Dienste brauchst, die Yerd nicht mitliefert, etwa OpenSearch, Solr, Kafka oder LocalStack.
      - du mit Git-Worktrees arbeitest und jeden Branch als eigene Site bereitstellen willst.
      - du FrankenPHP oder den Octane-Worker-Modus pro Site willst.
      - du ein Browser-Dashboard magst, das du auch von einem anderen Rechner aus erreichst.

table:
  eyebrow: FUNKTION FÜR FUNKTION
  heading: GLEICHES ZIEL, ANDERES FUNDAMENT.
  sub: Beide sind kostenlos und Open Source und stellen .test-Sites über vertrauenswürdiges HTTPS mit einer PHP-Version pro Projekt bereit. Der eigentliche Unterschied ist, was darunter läuft.
  caption: Funktionsvergleich zwischen Yerd und Lerd
  columns:
    - name: Yerd
      primary: true
    - name: Lerd
  groups:
    - name: Plattform und Lizenz
      rows:
        - feature: Preis
          cells: [Kostenlos, Kostenlos]
        - feature: Open Source (MIT)
          cells: [yes, yes]
        - feature: Linux
          cells: [yes, yes]
        - feature: macOS
          cells: ['yes: Native Prozesse', 'partial: Podman-VM, optional native Runtime']
        - feature: Windows
          cells: ['no: Geplant', 'partial: Über WSL2']
    - name: Wie es läuft
      rows:
        - feature: Wie der Stack läuft
          cells: ['Native Prozesse', 'Rootless Podman-Container']
        - feature: Keine Container-Runtime nötig
          cells: [yes, no]
        - feature: Zugriff auf niedrige Ports auf ein Programm beschränkt
          hint: Lerd senkt die Grenze für unprivilegierte Ports für das ganze System
          cells: ['yes: setcap oder launchd-Sockets', no]
        - feature: Native Desktop-App
          cells: [yes, 'partial: Web-Dashboard, Electron-Wrapper']
        - feature: Vollständige Kommandozeile
          cells: [yes, yes]
    - name: Sites und Runtimes
      rows:
        - feature: .test-Domains mit vertrauenswürdigem HTTPS
          cells: [yes, yes]
        - feature: PHP-Version pro Site
          cells: ['yes: 7.4 bis 8.5', 'yes: 7.4 bis 8.6']
        - feature: Node-Version pro Site
          cells: [yes, yes]
        - feature: Eingecheckte Projektdatei
          cells: ['yes: .yerd.toml', 'yes: .lerd.yaml']
        - feature: Importiert deine Lerd-Sites und -Einstellungen
          cells: ['yes: Ein Projekt oder alle auf einmal', 'Entfällt']
        - feature: Queue-, Horizon- und Vite-Prozesse pro Site
          cells: ['yes: Start bei Anfrage, Stopp im Leerlauf', yes]
        - feature: Laravel-Rust- und Laravel-Go-Apps
          cells: [yes, 'yes: Generischer Dev-Server']
        - feature: FrankenPHP und Octane-Worker-Modus
          cells: [no, yes]
        - feature: Sites aus Git-Worktrees
          cells: [no, yes]
    - name: Dienste und Debugging
      rows:
        - feature: MySQL, MariaDB, PostgreSQL, Redis
          cells: [yes, yes]
        - feature: Meilisearch und S3-Speicher
          cells: [yes, yes]
        - feature: OpenSearch, Solr, Kafka, LocalStack
          cells: [no, yes]
        - feature: E-Mail-Erfassung
          cells: [yes, yes]
        - feature: Erfassung von Dumps und Abfragen
          cells: ['yes: Insights, mit N+1-Erkennung', yes]
        - feature: Xdebug
          cells: [yes, yes]
    - name: Freigabe und KI
      rows:
        - feature: Öffentliche Freigabelinks
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Sechs Anbieter']
        - feature: LAN-Zugriff vom Smartphone
          cells: ['yes: Beta', yes]
        - feature: MCP-Server für KI-Agenten
          cells: ['yes: Keine destruktiven Werkzeuge', yes]
  checked: Lerd-Angaben geprüft am 4. Dezember 2026 anhand von
  sources:
    - text: lerd.sh
      link: https://lerd.sh
    - text: dem Lerd-Repository und der Doku
      link: https://github.com/lerd-env/lerd

gains:
  eyebrow: DEIN GEWINN
  heading: WARUM NATIV STATT CONTAINER.
  items:
    - title: Nichts zwischen dir und PHP
      text: Kein Podman, keine Images zum Ziehen oder Neubauen, keine VM. PHP-FPM, Datenbanken und der Proxy sind ganz normale Prozesse, die du in deiner Prozessliste siehst.
      link: /de/guide/daemon
    - title: Schnell auf dem Mac, von Haus aus
      text: Deine Projektdateien werden direkt von der Festplatte gelesen. Es gibt keinen VM-Dateimount, der Anfragen ausbremst, und keine zweite Runtime, die du einschalten musst.
      link: /de/guide/php-versions
    - title: Eng begrenzte Rechte
      text: Die Ports 80 und 443 gehen an Yerds eigenen Daemon, unter Linux über setcap und unter macOS über launchd-Sockets. Der Rest des Systems behält seine Port-Regeln.
      link: /de/guide/elevation
    - title: Eine echte Desktop-App
      text: Eine native Tray-App mit den Seiten Sites, PHP, Dienste, E-Mails und Insights, die denselben Daemon steuert wie die CLI.
      link: /de/guide/desktop-app
    - title: Insights eingebaut
      text: Anfragezeiten pro Route, dazu Erkennung von N+1-, doppelten und langsamen Abfragen, ohne dass du ein Paket in deiner App installieren musst.
      link: /de/guide/laravel-dumps
    - title: Vorsichtige Agenten
      text: Yerds MCP-Server kann anlegen und konfigurieren, hat aber keine destruktiven Werkzeuge und kann deine Daten nicht vom Rechner schicken.
      link: /de/guide/ai-agents

fits:
  eyebrow: FAIRERWEISE
  heading: WO LERD DIE BESSERE WAHL IST.
  sub: Lerd ist ein schnell wachsendes, funktionsreiches Projekt, und Container verschaffen ihm echte Flexibilität.
  items:
    - title: Du brauchst ungewöhnliche Dienste
      text: Lerds Service-Store umfasst OpenSearch, Solr, Kafka, LocalStack, Selenium und mehr und wird ohne neues Lerd-Release aktualisiert. Yerd liefert sieben Engines mit.
    - title: Du lebst in Git-Worktrees
      text: Lerd stellt jeden Worktree unter seiner eigenen Branch-Domain mit eigener Datenbank bereit. Yerd unterstützt keine Worktrees.
    - title: Du willst FrankenPHP oder Octane
      text: Lerd kann eine Site mit FrankenPHP betreiben, auch im Worker-Modus. Yerd stellt PHP nur über PHP-FPM bereit.
    - title: Du arbeitest unter Windows
      text: Lerd läuft schon heute über WSL2 unter Windows. Yerd läuft noch nicht unter Windows.

switching:
  eyebrow: UMSTIEG VON LERD
  heading: CONTAINER STOPPEN, ORDNER PARKEN.
  text: Führe lerd stop aus, damit die Container die Ports 80 und 443 freigeben, installiere Yerd und führe yerd migrate lerd aus. Es parkt dieselben Ordner, verknüpft dieselben Sites und macht aus jeder .lerd.yaml eine .yerd.toml, sodass deine Sites unter denselben .test-Namen wieder da sind, nativ bereitgestellt. Die Dateien von Lerd werden nur gelesen, also kann Lerd installiert bleiben, während du dich entscheidest.
  link:
    text: Zur Umstiegsanleitung
    href: /de/guide/switching-to-yerd

faq:
  head:
    eyebrow: FRAGEN
    heading: YERD VS LERD, BEANTWORTET.
  items:
    - q: Was ist der Hauptunterschied zwischen Yerd und Lerd?
      a: Lerd führt nginx, PHP-FPM und deine Dienste als rootless Podman-Container aus, unter macOS innerhalb einer Podman-VM. Yerd führt dieselben Bausteine als native Prozesse aus, überwacht von einem kleinen Rust-Daemon, ganz ohne Container-Runtime.
    - q: Sind Yerd und Lerd beide kostenlos und Open Source?
      a: Ja. Beide stehen unter der MIT-Lizenz und haben keine kostenpflichtige Stufe.
    - q: Ist Yerd eine gute Herd-Alternative für Linux?
      a: Ja. Herd gibt es nicht für Linux, und Yerd bietet dir dieselben .test-Domains, vertrauenswürdiges HTTPS und PHP pro Site unter Debian, Ubuntu, Arch und Fedora, mit Desktop-App und CLI.
    - q: Braucht Yerd sudo?
      a: Einmal. sudo yerd elevate richtet das Vertrauen in Yerds Zertifizierungsstelle ein, leitet .test an Yerds DNS weiter und erlaubt Yerds Daemon, die Ports 80 und 443 zu belegen. Danach laufen Daemon, CLI und App alle unter deinem Benutzer.
    - q: Kann ich Yerd und Lerd gleichzeitig betreiben?
      a: Nicht beide auf den Ports 80 und 443. Stoppe zuerst Lerd, oder probier Yerd ohne Rechteerhöhung aus und erreiche seine Sites über die Ports 8080 und 8443.

others:
  eyebrow: WEITERE VERGLEICHE
  heading: VERGLEICHE YERD MIT ANDEREN TOOLS.

closing:
  lines:
    - LOKALES PHP,
    - OHNE CONTAINER.
  sub: Kostenlos und MIT-lizenziert. macOS und Linux. Kein Konto, kein Abo.
  actions:
    - theme: brand
      text: Loslegen →
      link: /de/guide/getting-started
    - theme: alt
      text: Auf GitHub ansehen
      link: https://github.com/forjedio/yerd
---
