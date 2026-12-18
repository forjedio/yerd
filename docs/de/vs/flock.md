---
layout: CompareLayout
pageClass: compare-page
slug: flock
title: 'Flock-PHP-Alternative: Yerd vs Flock'
description: Du vergleichst Flock und Yerd für die lokale Laravel- und PHP-Entwicklung? Beide laufen nativ ohne Docker. Yerd bietet zusätzlich die MIT-Lizenz, PHP 7.4 bis 8.5 auf jedem Betriebssystem, LAN-Freigabe und Worker pro Site. Ein ehrlicher Vergleich.

hero:
  pill: VERGLEICH · STAND DEZEMBER 2026
  lines:
    - YERD VS FLOCK.
  accent: ZWEI NATIVE TOOLS IM VERGLEICH.
  tagline: Flock und Yerd sind sich im Großen einig – native Prozesse, kein Docker, keine kostenpflichtige Stufe, Open Source. Unterschiede gibt es bei der Lizenz, beim Umfang der CLI und beim Laravel-Alltag.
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
      - du eine freizügige MIT-Lizenz statt AGPL-3.0 willst.
      - du ältere Apps mit PHP 7.4 oder 8.0 auf einem Mac oder unter Linux pflegst.
      - du Queue-Worker, Horizon und Vite pro Site starten und im Leerlauf stoppen lassen willst.
      - du auf deinem Smartphone über das LAN testest oder neben Cloudflare auch über ngrok oder zrok teilst.
  them:
    title: Wähle Flock, wenn
    points:
      - du unter Windows arbeitest. Flock läuft dort nativ, Yerd noch nicht.
      - du Typesense, pgvector oder TimescaleDB brauchst.
      - du mit Git-Worktrees arbeitest und jeden Branch automatisch bereitgestellt haben willst.
      - du FrankenPHP oder Octane willst, oder eine vollständig native Oberfläche auf jedem Betriebssystem.

table:
  eyebrow: FUNKTION FÜR FUNKTION
  heading: ENGE VERWANDTE, UNTERSCHIEDLICHE STÄRKEN.
  sub: Beide stellen .test-Sites über vertrauenswürdiges HTTPS aus nativen Prozessen bereit, ohne Container und ohne Konto. Hier trennen sich ihre Wege.
  caption: Funktionsvergleich zwischen Yerd und Flock
  columns:
    - name: Yerd
      primary: true
    - name: Flock
  groups:
    - name: Plattform und Lizenz
      rows:
        - feature: Preis
          cells: [Kostenlos, Kostenlos]
        - feature: Open Source (MIT)
          cells: [yes, 'partial: AGPL-3.0']
        - feature: macOS (Apple Silicon)
          cells: [yes, 'yes: macOS 15 oder neuer']
        - feature: Linux
          cells: ['yes: Debian, Ubuntu, Arch, Fedora', 'yes: Ubuntu 24.04+, Fedora, Arch']
        - feature: Windows
          cells: ['no: Geplant', yes]
    - name: Sites und Runtimes
      rows:
        - feature: Native Prozesse, kein Docker und keine VM
          cells: [yes, yes]
        - feature: .test-Domains mit vertrauenswürdigem HTTPS
          cells: [yes, yes]
        - feature: PHP-Version pro Site
          cells: ['yes: 7.4 bis 8.5', 'partial: 8.1 bis 8.5 unter macOS und Linux']
        - feature: Node-Version pro Site
          cells: [yes, yes]
        - feature: Importiert deine Flock-Sites und -Einstellungen
          cells: ['yes: Ein Projekt oder alle auf einmal', 'Entfällt']
        - feature: Queue-, Horizon- und Vite-Prozesse pro Site
          cells: ['yes: Start bei Anfrage, Stopp im Leerlauf', no]
        - feature: Reverse-Proxys mit Pfadregeln
          cells: [yes, 'partial: Ganzer Host']
        - feature: Laravel-Rust- und Laravel-Go-Apps
          cells: [yes, 'partial: Nur Laravel Rust']
        - feature: FrankenPHP und Octane-Worker-Modus
          cells: [no, yes]
        - feature: Sites aus Git-Worktrees
          cells: [no, yes]
    - name: Dienste und Debugging
      rows:
        - feature: MySQL, MariaDB, PostgreSQL, Redis (Valkey)
          cells: [yes, yes]
        - feature: Meilisearch und S3-Speicher
          cells: [yes, yes]
        - feature: PostGIS
          cells: [yes, yes]
        - feature: MongoDB
          cells: [yes, yes]
        - feature: Typesense, pgvector, TimescaleDB
          cells: [no, yes]
        - feature: E-Mail-Erfassung
          cells: [yes, yes]
        - feature: Dumps und Abfragen, ohne zusätzliches Paket
          cells: [yes, yes]
        - feature: Automatische Markierung von N+1- und langsamen Abfragen
          cells: ['yes: Insights', no]
        - feature: Xdebug
          cells: [yes, yes]
        - feature: Code-Coverage
          cells: ['yes: pcov', 'yes: pcov']
    - name: Freigabe und KI
      rows:
        - feature: Öffentliche Freigabelinks
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Cloudflare']
        - feature: Cloudflare-Tunnel auf deiner eigenen Domain
          cells: [yes, no]
        - feature: LAN-Zugriff vom Smartphone
          cells: ['yes: Beta', no]
        - feature: MCP-Server für KI-Agenten
          cells: [yes, yes]
  checked: Flock-Angaben geprüft am 4. Dezember 2026 anhand von
  sources:
    - text: flockphp.com
      link: https://flockphp.com
    - text: dem Flock-Repository und der Doku
      link: https://github.com/flock-php/flock

gains:
  eyebrow: DEIN GEWINN
  heading: WARUM YERD STATT FLOCK.
  items:
    - title: Eine freizügige Lizenz
      text: Yerd steht unter MIT. Nutze es, forke es oder baue in deiner Firma darauf auf, ohne die Pflichten der AGPL bei Netzwerknutzung.
      link: https://github.com/forjedio/yerd
    - title: Legacy-PHP, überall
      text: PHP 7.4, 8.0 und 8.1 lassen sich unter macOS und Linux nach ausdrücklicher Zustimmung installieren, neben jedem unterstützten Release.
      link: /de/guide/php-versions#legacy-php-versions
    - title: Worker, die schlafen
      text: Füge einer Site Vite, Horizon oder einen Queue-Worker hinzu. Yerd startet sie bei der ersten Anfrage und stoppt sie nach 15 Minuten Leerlauf.
      link: /de/guide/site-processes
    - title: Mehr Wege zum Teilen
      text: Cloudflare-Quick-Links und benannte Tunnel auf deiner eigenen Domain, ngrok, zrok und LAN-Zugriff mit Smartphone-Einrichtung per Befehl.
      link: /de/guide/sharing
    - title: Insights, nicht nur Dumps
      text: Anfragezeiten pro Route, mit markierten N+1-, doppelten und langsamen Abfragen, neben dem Live-Feed für Dumps und Abfragen.
      link: /de/guide/laravel-dumps
    - title: Auch für Server und CI
      text: Ein reiner CLI-Tarball und ein Installationsskript betreiben Yerd headless auf einem Server, mit denselben Befehlen wie auf dem Desktop.
      link: /de/guide/headless

fits:
  eyebrow: FAIRERWEISE
  heading: WO FLOCK DIE BESSERE WAHL IST.
  sub: Flock ist ein gut gebautes Tool mit klarem Fokus, und in einigen Bereichen ist es voraus.
  items:
    - title: Du arbeitest unter Windows
      text: Flock läuft nativ unter Windows 10 und 11 mit einer WinUI-App. Yerd gibt es vorerst nur für macOS und Linux.
    - title: Du brauchst einen größeren Dienstkatalog
      text: Flock liefert Typesense, pgvector und TimescaleDB mit. Yerd nicht.
    - title: Du arbeitest mit Git-Worktrees
      text: Flock stellt jeden Worktree unter seiner Branch-Subdomain bereit und richtet Abhängigkeiten, .env und die Datenbank für dich ein.
    - title: Du willst abgesicherte öffentliche Freigaben
      text: Flocks Freigaben schalten Debug ab, sperren Werkzeuge wie Telescope und Horizon und können einen Einmalcode per E-Mail verlangen. Außerdem ist seine CA per Name Constraints auf deine lokale TLD beschränkt.

switching:
  eyebrow: UMSTIEG VON FLOCK
  heading: DIESELBEN ORDNER, DIESELBEN .TEST-NAMEN.
  text: Stoppe Flock, damit es die Ports 80 und 443 freigibt, installiere Yerd und führe yerd migrate flock aus, um dieselben Ordner zu parken, dieselben Sites zu verknüpfen und deine Proxys neu anzulegen, mit PHP, Node und HTTPS jeder Site. Die Dateien von Flock werden nur gelesen. Zum Ausprobieren lässt du die Rechteerhöhung weg und nutzt die Ports 8080 und 8443.
  link:
    text: Zur Umstiegsanleitung
    href: /de/guide/switching-to-yerd

faq:
  head:
    eyebrow: FRAGEN
    heading: YERD VS FLOCK, BEANTWORTET.
  items:
    - q: Sind Yerd und Flock beide kostenlos?
      a: Ja. Keines von beiden hat eine kostenpflichtige Stufe oder braucht ein Konto. Yerd steht unter MIT, Flock unter AGPL-3.0.
    - q: Nutzen Yerd und Flock Docker?
      a: Keines von beiden. Beide führen PHP, den Webserver und die Datenbanken als native Prozesse auf deinem Rechner aus.
    - q: Welches unterstützt ältere PHP-Versionen?
      a: Yerd installiert PHP 7.4, 8.0 und 8.1 unter macOS und Linux über einen Legacy-Kanal, den du ausdrücklich aktivierst, dazu 8.2 bis 8.5. Flock unterstützt 8.1 bis 8.5 unter macOS und Linux und unter Windows zusätzlich 7.4 und 8.0.
    - q: Kann Yerd Laravel-Queue-Worker und Vite für mich starten?
      a: Ja. Site-Prozesse starten Vite, Horizon, Queue-Worker oder einen beliebigen Befehl, wenn du die Site öffnest, warten, bis sie bereit sind, und stoppen sie, wenn die Site im Leerlauf ist.
    - q: Kann ich Yerd und Flock zusammen betreiben?
      a: Nicht beide auf den Ports 80 und 443. Stoppe eines, bevor du die Rechte des anderen erhöhst, oder betreibe Yerd ohne Rechteerhöhung auf den Ports 8080 und 8443.

others:
  eyebrow: WEITERE VERGLEICHE
  heading: VERGLEICHE YERD MIT ANDEREN TOOLS.

closing:
  lines:
    - NATIVE PHP-ENTWICKLUNG,
    - MIT-LIZENZIERT UND KOMPLETT.
  sub: Kostenlos und MIT-lizenziert. macOS und Linux. Kein Konto, kein Abo.
  actions:
    - theme: brand
      text: Loslegen →
      link: /de/guide/getting-started
    - theme: alt
      text: Auf GitHub ansehen
      link: https://github.com/forjedio/yerd
---
