---
layout: CompareLayout
pageClass: compare-page
slug: laravel-herd
title: 'Laravel-Herd-Alternative für macOS & Linux: Yerd vs Herd'
description: Suchst du eine Alternative zu Laravel Herd? Yerd ist kostenlos, MIT-lizenziert und läuft unter Linux und macOS, mit Datenbanken, E-Mail-Erfassung und Insights ohne Aufpreis. Ein ehrlicher Vergleich von Yerd und Herd.

hero:
  pill: VERGLEICH · STAND DEZEMBER 2026
  lines:
    - YERD VS LARAVEL HERD.
  accent: DIE OPEN-SOURCE-ALTERNATIVE.
  tagline: Herd hat .test-Domains und PHP per Klick mühelos gemacht. Yerd bietet dir dasselbe Erlebnis unter Linux und macOS, kostenlos und MIT-lizenziert, mit den Datenbanken, E-Mails und Insights, die Herd hinter Pro verschließt.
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
      - du unter Linux entwickelst oder zwischen einem Mac und einem Linux-Rechner wechselst.
      - du MySQL, PostgreSQL, Redis, E-Mail-Erfassung und N+1-Erkennung ohne ein Abo für 99 $ willst.
      - du ein Tool willst, das du lesen, prüfen, forken und mitentwickeln kannst.
      - dir lieber ist, dass im Alltag nichts mit Administratorrechten läuft.
  them:
    title: Wähle Laravel Herd, wenn
    points:
      - du unter Windows arbeitest. Yerd läuft dort noch nicht.
      - du mit Forge oder Laravel Cloud deployst und das in derselben App haben willst.
      - du Typesense oder einen eingebauten SPX-Profiler brauchst.
      - du das Tool willst, das das Laravel-Team baut und empfiehlt.

table:
  eyebrow: FUNKTION FÜR FUNKTION
  heading: WO SIE SICH UNTERSCHEIDEN, UND WO NICHT.
  sub: Beide stellen .test-Sites über vertrauenswürdiges HTTPS mit einer eigenen PHP-Version pro Projekt bereit. Die Unterschiede liegen bei Plattformen, Preis und dem, was du kostenlos bekommst.
  caption: Funktionsvergleich zwischen Yerd und Laravel Herd
  columns:
    - name: Yerd
      primary: true
    - name: Laravel Herd
  groups:
    - name: Plattform und Lizenz
      rows:
        - feature: Preis
          cells: ['Kostenlos, alles inklusive', 'Kostenlose Stufe, Pro ab 99 $/Jahr']
        - feature: Open Source (MIT)
          cells: [yes, 'no: Proprietär']
        - feature: macOS (Apple Silicon)
          cells: [yes, yes]
        - feature: Linux
          hint: Pakete für Debian, Ubuntu, Arch und Fedora
          cells: [yes, 'no: Noch nicht verfügbar']
        - feature: Windows
          cells: ['no: Geplant', yes]
        - feature: Headless-Installation für Server und CI
          cells: [yes, no]
    - name: Sites und Runtimes
      rows:
        - feature: .test-Domains mit vertrauenswürdigem HTTPS
          cells: [yes, yes]
        - feature: PHP-Version pro Site
          cells: ['yes: 7.4 bis 8.5', 'yes: 7.4 bis 8.5']
        - feature: Node-Version pro Site
          cells: [yes, yes]
        - feature: Im Alltag ohne Root
          hint: Kein Administrator-Dienst, der im Hintergrund läuft
          cells: [yes, 'no: Admin-Hilfsdienst']
        - feature: Reverse-Proxys
          cells: ['yes: Ganzer Host und Pfadregeln', 'yes: Ganzer Host']
        - feature: Eingecheckte Projektdatei
          cells: ['yes: .yerd.toml', 'yes: herd.yml']
        - feature: Importiert deine Herd-Sites und -Einstellungen
          cells: ['yes: Ein Projekt oder alle auf einmal', 'Entfällt']
        - feature: Laravel-Rust- und Laravel-Go-Apps
          cells: [yes, 'partial: Nur macOS']
        - feature: Queue-, Horizon- und Vite-Prozesse pro Site
          cells: ['yes: Start bei Anfrage, Stopp im Leerlauf', 'yes: artisan dev']
    - name: Dienste
      rows:
        - feature: MySQL, MariaDB, PostgreSQL, Redis
          cells: ['yes: Kostenlos', 'partial: Pro']
        - feature: Meilisearch
          cells: ['yes: Kostenlos', 'partial: Pro']
        - feature: S3-kompatibler Speicher
          cells: ['yes: Kostenlos', 'partial: Pro']
        - feature: Laravel Reverb
          cells: ['yes: Kostenlos', 'partial: Pro']
        - feature: MongoDB
          cells: ['yes: Kostenlos', 'partial: Pro']
        - feature: Typesense
          cells: [no, 'partial: Pro']
    - name: Debugging
      rows:
        - feature: E-Mail-Erfassung
          cells: ['yes: Kostenlos', 'partial: Pro']
        - feature: Dumps, Abfragen und N+1-Erkennung
          cells: ['yes: Insights, kostenlos', 'partial: Insights, Pro']
        - feature: Xdebug
          cells: ['yes: Schalter pro Version', 'yes: Automatische Erkennung mit Pro']
        - feature: Code-Coverage
          cells: ['yes: pcov', yes]
        - feature: Profiler
          cells: [no, 'yes: SPX']
        - feature: Tinker in der App
          cells: ['yes: Kostenlos', 'partial: Pro']
    - name: Freigabe, KI und Deployments
      rows:
        - feature: Öffentliche Freigabelinks
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Expose']
        - feature: MCP-Server für KI-Agenten
          cells: [yes, yes]
        - feature: Eingebauter Agenten-Arbeitsbereich
          cells: [no, 'yes: Herd Studio']
        - feature: Deployments mit Forge und Laravel Cloud
          cells: [no, yes]
  checked: Herd-Angaben geprüft am 4. Dezember 2026 anhand von
  sources:
    - text: herd.laravel.com
      link: https://herd.laravel.com
    - text: der Herd-Doku
      link: https://herd.laravel.com/docs
    - text: der Ankündigung von Herd 2
      link: https://laravel-news.com/laravel-herd-2

gains:
  eyebrow: DEIN GEWINN
  heading: WARUM HERD-NUTZER ZU YERD WECHSELN.
  items:
    - title: Endlich Linux
      text: Herd gibt es nicht für Linux. Yerd liefert .deb-, .rpm- und Arch-Pakete für x86-64 und arm64, mit derselben App und CLI wie auf dem Mac.
      link: /de/guide/getting-started
    - title: Keine Pro-Stufe
      text: Datenbanken, MongoDB, Redis, Meilisearch, S3-Speicher, Reverb, E-Mails und Insights sind alle kostenlos. Nichts ist gesperrt, nichts läuft ab.
      link: /de/guide/services
    - title: Ohne Root, von Grund auf
      text: Einmal sudo yerd elevate bei der Einrichtung, danach laufen Daemon, CLI und App alle unter deinem Benutzer. Nur ein winziger Helfer greift je ins System ein.
      link: /de/guide/elevation
    - title: Offen und überprüfbar
      text: MIT-lizenziertes Rust, mit dem ganzen Stack in einem öffentlichen Repository. Lies es, forke es oder schick einen Pull Request.
      link: https://github.com/forjedio/yerd
    - title: Drei Tunnel-Anbieter
      text: Teile über Cloudflare, ngrok oder zrok, auch über einen benannten Cloudflare-Tunnel auf deiner eigenen Domain, und öffne Sites auf deinem Smartphone über das LAN.
      link: /de/guide/sharing
    - title: Klein und nativ
      text: Ein Rust-Daemon unter 32 MB, kein Electron, keine Container. PHP-Builds werden erst heruntergeladen, wenn du sie anforderst.
      link: /de/guide/introduction

fits:
  eyebrow: FAIRERWEISE
  heading: WO HERD DIE BESSERE WAHL IST.
  sub: Herd ist ein ausgereiftes Tool vom Laravel-Team, und für manche ist es das richtige.
  items:
    - title: Du arbeitest unter Windows
      text: Herd läuft nativ unter Windows 10 und 11. Yerd gibt es vorerst nur für macOS und Linux.
    - title: Du deployst mit Forge oder Laravel Cloud
      text: Herd kann aus demselben Fenster mit Forge deployen, SSH-Sitzungen öffnen und .env-Dateien synchronisieren und zu Laravel Cloud pushen. Yerd hat keine Deployment-Integration.
    - title: Du brauchst Typesense oder einen Profiler
      text: Herd Pro bringt Typesense mit, und jede Stufe enthält einen SPX-Profiler. Yerd bietet beides noch nicht.
    - title: Du willst einen KI-Arbeitsbereich und Worktree-Sites
      text: Herd Studio gibt Agenten einen Chat, eine Diff-Ansicht und ein Terminal, und Workspaces geben jedem Git-Worktree eine eigene Site und eine Kopie der Datenbank.

switching:
  eyebrow: UMSTIEG VON HERD
  heading: AN EINEM NACHMITTAG UMSTEIGEN, ODER EINFACH AUSPROBIEREN.
  text: Deine Projekte bleiben, wo sie sind. Stoppe Herd, damit es die Ports 80 und 443 freigibt, installiere Yerd und führe yerd migrate herd aus, um dieselben Ordner zu parken, dieselben Sites zu verknüpfen und die PHP-Version, HTTPS und herd.yml-Einstellungen jeder Site zu übernehmen. Die Dateien von Herd werden nur gelesen. Du kannst Yerd auch neben Herd auf den Ports 8080 und 8443 betreiben, ohne etwas zu ändern.
  link:
    text: Zur Umstiegsanleitung
    href: /de/guide/switching-to-yerd

faq:
  head:
    eyebrow: FRAGEN
    heading: YERD VS HERD, BEANTWORTET.
  items:
    - q: Ist Yerd eine kostenlose Alternative zu Laravel Herd Pro?
      a: Ja. Yerd hat keine kostenpflichtige Stufe. MySQL, MariaDB, PostgreSQL, MongoDB, Redis (Valkey), Meilisearch, S3-Speicher, Reverb, E-Mail-Erfassung und Insights, das N+1- und langsame Abfragen markiert, sind alle kostenlos enthalten.
    - q: Läuft Laravel Herd unter Linux?
      a: Stand Dezember 2026 nicht. Laut Herds Website wird an Linux-Unterstützung gearbeitet, sie ist aber noch nicht fertig. Yerd läuft schon heute unter Debian, Ubuntu, Arch und Fedora sowie auf Macs mit Apple Silicon.
    - q: Kann ich Yerd und Herd auf demselben Mac betreiben?
      a: Nicht beide gleichzeitig auf den Ports 80 und 443. Stoppe Herd, bevor du Yerds Rechte erhöhst, oder lass Herd laufen und erreiche Yerds Sites zum Ausprobieren über die Ports 8080 und 8443.
    - q: Müssen meine Herd-Projekte für Yerd angepasst werden?
      a: Nein. Yerd stellt Ordner bereit, also parke dasselbe Verzeichnis, und deine Sites behalten ihre .test-Namen. Yerd installiert eigene PHP-Builds, also installiere die Versionen, die deine Projekte nutzen.
    - q: Wird Yerd vom Laravel-Team entwickelt?
      a: Nein. Yerd ist ein unabhängiges Open-Source-Projekt von Forjed. Es steht in keiner Verbindung zu Laravel oder Beyond Code.

others:
  eyebrow: WEITERE VERGLEICHE
  heading: VERGLEICHE YERD MIT ANDEREN TOOLS.

closing:
  lines:
    - DAS HERD-ERLEBNIS,
    - KOSTENLOS AUF MAC UND LINUX.
  sub: Kostenlos und MIT-lizenziert. macOS und Linux. Kein Konto, kein Abo.
  actions:
    - theme: brand
      text: Loslegen →
      link: /de/guide/getting-started
    - theme: alt
      text: Auf GitHub ansehen
      link: https://github.com/forjedio/yerd
---
