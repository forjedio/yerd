---
layout: CompareLayout
pageClass: compare-page
slug: envkit
title: 'EnvKit-Alternative: Yerd vs EnvKit'
description: Du vergleichst EnvKit und Yerd? Beide sind kostenlose lokale PHP-Umgebungen. Yerd ist Open Source unter MIT, klein und nativ, mit Linux-Builds für arm64 und einer Headless-Installation. Ein ehrlicher Vergleich von Yerd und EnvKit.

hero:
  pill: VERGLEICH · STAND DEZEMBER 2026
  lines:
    - YERD VS ENVKIT.
  accent: OPEN SOURCE AUS PRINZIP.
  tagline: EnvKit und Yerd sind beide kostenlose All-in-one-Stacks für lokales PHP. Der Quellcode von EnvKit ist geschlossen. Der von Yerd steht unter MIT und besteht aus einem kleinen Rust-Daemon, den du von vorne bis hinten lesen kannst.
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
      - du den Quellcode willst, unter einer Lizenz, die dir Forken und Weitergeben erlaubt.
      - du Linux auf arm64 nutzt oder Yerd headless auf einem Server betreiben willst.
      - du Sites auf deiner eigenen Domain oder über ngrok oder zrok teilen willst.
      - du einen kleinen Rust-Daemon willst, den du von vorne bis hinten lesen kannst.
  them:
    title: Wähle EnvKit, wenn
    points:
      - du unter Windows arbeitest. EnvKit läuft dort, Yerd noch nicht.
      - du Typesense, Memcached, Apache oder FrankenPHP brauchst, oder phpMyAdmin und pgAdmin mit einem Klick.
      - du ein Git-Panel in der App willst.
      - du von Laragon, XAMPP oder WampServer umsteigst und einen Importer willst.

table:
  eyebrow: FUNKTION FÜR FUNKTION
  heading: BEIDE KOSTENLOS. NUR EINES IST OFFEN.
  sub: Beide geben jedem Projekt eine vertrauenswürdige .test-Domain, eine eigene PHP-Version, Datenbanken und E-Mail-Erfassung. Hier unterscheiden sie sich.
  caption: Funktionsvergleich zwischen Yerd und EnvKit
  columns:
    - name: Yerd
      primary: true
    - name: EnvKit
  groups:
    - name: Plattform und Lizenz
      rows:
        - feature: Preis
          cells: [Kostenlos, Kostenlos]
        - feature: Open Source (MIT)
          cells: [yes, 'no: Closed Source']
        - feature: macOS (Apple Silicon)
          cells: [yes, yes]
        - feature: Linux
          cells: ['yes: x86-64 und arm64', 'partial: Nur x86-64']
        - feature: Windows
          cells: ['no: Geplant', yes]
        - feature: Headless-Installation für Server und CI
          cells: [yes, 'Nicht dokumentiert']
    - name: Sites und Runtimes
      rows:
        - feature: .test-Domains mit vertrauenswürdigem HTTPS
          cells: [yes, yes]
        - feature: PHP-Version pro Site
          cells: [yes, yes]
        - feature: Node-Version pro Site
          cells: [yes, yes]
        - feature: Wahl des Webservers
          cells: ['no: Eingebauter Proxy', 'yes: nginx, Apache, Caddy, FrankenPHP']
        - feature: Queue-Worker, Scheduler und Vite pro Site
          cells: ['yes: Start bei Anfrage, Stopp im Leerlauf', yes]
        - feature: Laravel-Rust- und Laravel-Go-Apps
          cells: [yes, 'yes: Beta']
        - feature: Kommandozeile
          cells: [yes, yes]
        - feature: Eingecheckte Projektdatei
          cells: ['yes: .yerd.toml', 'yes: envkit.json']
        - feature: Importiert deine envkit.json-Einstellungen
          cells: ['yes: Ein Projekt nach dem anderen', 'Entfällt']
    - name: Dienste und Debugging
      rows:
        - feature: MySQL, MariaDB, PostgreSQL, Redis
          cells: [yes, yes]
        - feature: Meilisearch und S3-Speicher
          cells: [yes, yes]
        - feature: MongoDB
          cells: [yes, yes]
        - feature: Typesense, Memcached
          cells: [no, yes]
        - feature: phpMyAdmin, pgAdmin
          cells: [no, yes]
        - feature: E-Mail-Erfassung
          cells: [yes, yes]
        - feature: Dumps, Abfragen und N+1-Erkennung
          cells: [yes, yes]
        - feature: Xdebug
          cells: [yes, yes]
        - feature: Git-Panel in der App
          cells: [no, yes]
        - feature: Tinker in der App
          cells: [yes, yes]
    - name: Freigabe und KI
      rows:
        - feature: Öffentliche Freigabelinks
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Cloudflare']
        - feature: Freigabe auf deiner eigenen Domain
          cells: [yes, 'partial: Subdomains von envkit.net']
        - feature: LAN-Zugriff vom Smartphone
          cells: ['yes: Geräte-Einrichtung mit einem Befehl (Beta)', 'partial: Hosts-Einträge von Hand kopieren']
        - feature: MCP-Server für KI-Agenten
          cells: [yes, yes]
  checked: EnvKit-Angaben geprüft am 4. Dezember 2026 anhand von
  sources:
    - text: envkit.net
      link: https://envkit.net
    - text: EnvKits eigenem Vergleich mit Yerd
      link: https://envkit.net/vs/yerd

gains:
  eyebrow: DEIN GEWINN
  heading: WARUM OPEN SOURCE HIER ZÄHLT.
  items:
    - title: Lies, was unter deinem Benutzer läuft
      text: Ein lokales Dev-Tool installiert eine Zertifizierungsstelle und ändert deine DNS-Einstellungen. Bei Yerd kannst du in einem öffentlichen Repository genau nachlesen, wie.
      link: /de/guide/elevation
    - title: Eine Lizenz, auf der du aufbauen kannst
      text: MIT heißt, du kannst Yerd forken, für dein Team anpassen oder in deine eigenen Werkzeuge einbauen. Closed Source kann dir das nicht versprechen.
      link: https://github.com/forjedio/yerd
    - title: Klein und nativ
      text: Ein Rust-Daemon unter 32 MB, PHP und Dienste werden erst heruntergeladen, wenn du sie anforderst. Keine mitgelieferten Runtimes, die du nie nutzt.
      link: /de/guide/introduction
    - title: Mehr Wege zum Teilen
      text: Cloudflare-Quick-Links oder ein benannter Tunnel auf deiner eigenen Domain, ngrok und zrok, dazu eine Einrichtung mit einem Befehl, damit dein Smartphone Yerd im LAN vertraut.
      link: /de/guide/sharing
    - title: Linux auf arm64, und Server
      text: Pakete für Debian, Ubuntu und Fedora auf x86-64 und arm64, ein Arch-Paket und eine Headless-Installation für Server und CI.
      link: /de/guide/headless
    - title: Ohne Root, von Grund auf
      text: Einmal sudo yerd elevate bei der Einrichtung, danach laufen Daemon, CLI und App alle unter deinem Benutzer. Nur ein winziger Helfer greift je ins System ein.
      link: /de/guide/elevation

fits:
  eyebrow: FAIRERWEISE
  heading: WO ENVKIT DIE BESSERE WAHL IST.
  sub: EnvKit packt viel in eine kostenlose App, und für manche Setups passt es besser.
  items:
    - title: Du arbeitest unter Windows
      text: EnvKit läuft unter Windows 10 und 11. Yerd gibt es vorerst nur für macOS und Linux.
    - title: Du brauchst Typesense oder Apache
      text: EnvKit bringt Typesense und Memcached mit und lässt dich zwischen nginx, Apache, Caddy und FrankenPHP wählen. Yerd bietet nichts davon.
    - title: Du willst eingebaute Admin-Oberflächen
      text: phpMyAdmin, pgAdmin und mongo-express sind in EnvKit nur einen Klick entfernt. Bei Yerd nutzt du deinen eigenen Datenbank-Client.
    - title: Du kommst von Laragon oder XAMPP
      text: EnvKit kann deine Sites aus Laragon, XAMPP, WampServer und Herd importieren. Yerd importiert nur aus Herd, Valet, Lerd, Flock und EnvKit.

switching:
  eyebrow: UMSTIEG VON ENVKIT
  heading: DIESELBEN PROJEKTE, JETZT OPEN SOURCE.
  text: Stoppe EnvKit, damit es die Ports 80 und 443 freigibt, installiere Yerd und parke den Ordner, in dem deine Projekte liegen. Jedes Projekt ist unter seiner eigenen .test-Domain wieder da, und Yerd bietet an, jede envkit.json in eine .yerd.toml umzuwandeln. Du kannst Yerd auch zuerst ohne Rechteerhöhung auf den Ports 8080 und 8443 ausprobieren.
  link:
    text: Zur Umstiegsanleitung
    href: /de/guide/switching-to-yerd

faq:
  head:
    eyebrow: FRAGEN
    heading: YERD VS ENVKIT, BEANTWORTET.
  items:
    - q: Ist EnvKit Open Source?
      a: Nein. EnvKit ist kostenlos nutzbar, aber sein Quellcode ist nicht öffentlich. Yerd ist Open Source unter der MIT-Lizenz.
    - q: Sind Yerd und EnvKit beide kostenlos?
      a: Ja. Keines von beiden hat eine kostenpflichtige Stufe oder braucht ein Konto.
    - q: Läuft Yerd unter Windows?
      a: Noch nicht. Yerd läuft auf Macs mit Apple Silicon und unter Debian, Ubuntu, Arch und Fedora Linux. Windows-Unterstützung ist geplant.
    - q: Kann ich Yerd und EnvKit auf demselben Rechner betreiben?
      a: Nicht beide auf den Ports 80 und 443. Stoppe zuerst EnvKit, oder betreibe Yerd zum Ausprobieren ohne Rechteerhöhung auf den Ports 8080 und 8443.

others:
  eyebrow: WEITERE VERGLEICHE
  heading: VERGLEICHE YERD MIT ANDEREN TOOLS.

closing:
  lines:
    - DEIN GANZER PHP-STACK,
    - UND DER QUELLCODE DAZU.
  sub: Kostenlos und MIT-lizenziert. macOS und Linux. Kein Konto, kein Abo.
  actions:
    - theme: brand
      text: Loslegen →
      link: /de/guide/getting-started
    - theme: alt
      text: Auf GitHub ansehen
      link: https://github.com/forjedio/yerd
---
