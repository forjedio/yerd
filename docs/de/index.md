---
layout: HomeLayout
pageClass: home-page

# A descriptive <title> for the homepage (the default would just be "Yerd").
title: Yerd – Lokale PHP-Entwicklungsumgebung für macOS & Linux
titleTemplate: false
description: Stelle jedes Projekt in einem Ordner unter seiner eigenen .test-Domain über HTTPS bereit, nutze pro Site eine andere PHP-Version und verwalte Datenbanken, E-Mails und Werkzeuge mit einem einzigen Rust-Daemon unter 32 MB. Kostenlos, MIT-lizenziert, ohne Root und ohne Docker.

hero:
  pill: OPEN SOURCE · OHNE ROOT · MIT
  # Shown in place of the pill while set; remove to bring the pill back.
  announce:
    badge: NEU
    text: YERD 2.1.1 · DAS IST NEU
    link: /de/releases/v2-1-1
  lines:
    - LOKALES PHP,
    - OHNE DEN
  accent: BALLAST.
  tagline: Jedes Projekt in einem geparkten Ordner läuft sofort unter seiner eigenen .test-Domain – mit HTTPS, PHP pro Site, Datenbanken und E-Mails. Ein winziger Rust-Daemon, und nirgends Docker.
  actions:
    - theme: brand
      text: Loslegen →
      link: /de/guide/getting-started
    - theme: alt
      text: Auf GitHub ansehen
      link: https://github.com/forjedio/yerd
  platforms: macOS (Apple Silicon) · Debian · Ubuntu · Arch · Fedora
  shot:
    light: /images/sites-light.webp
    dark: /images/sites-dark.webp
    alt: Die Seite „Sites“ in der Yerd-Desktop-App, mit den Details einer Site neben der Liste

stats:
  - value: < 32 MB
    label: EIN RUST-DAEMON
  - value: '0'
    label: CONTAINER ODER VMS
  - value: 1 CMD
    label: VOM ORDNER ZUR LIVE-SITE
  - value: MIT
    label: KOSTENLOS UND OPEN SOURCE

footprint:
  eyebrow: SPEICHERBEDARF
  heading: DER BLAUE STREIFEN IST YERD.
  sub: Der Balken unten steht für 1,6 GB – etwa so viel kostet dich eine Container-Runtime, bevor überhaupt eine Site läuft. Yerds Daemon sind die paar Pixel, die links leuchten.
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
  eyebrow: WAS YERD KANN
  heading: FÜR JEDE FUNKTION GIBT ES EINEN BEFEHL.
  sub: Die Desktop-App und die CLI steuern denselben Daemon. Alles, was du anklicken kannst, kannst du auch skripten.
  items:
    - icon: grid
      title: Sites ohne Konfiguration
      details: Leg ein Projekt in einen geparkten Ordner, und es ist sofort unter seiner eigenen .test-Domain erreichbar.
      command: yerd park ~/Code
      link: /de/guide/sites
    - icon: lock
      title: Automatisches HTTPS
      details: Eine lokale Zertifizierungsstelle stellt bei Bedarf ein Zertifikat pro Site aus. Kein mkcert, keine Browserwarnungen.
      command: yerd secure my-app
      link: /de/guide/https
    - icon: stack
      title: PHP pro Site
      details: Installiere so viele PHP-Versionen, wie du brauchst, leg einen globalen Standard fest und pinne die Sites, die davon abweichen.
      command: yerd use 8.4
      link: /de/guide/php-versions
    - icon: database
      title: Datenbanken & Caches
      details: MySQL, MariaDB, PostgreSQL, MongoDB, Redis und Meilisearch, als native Prozesse überwacht und mit dem Daemon gestartet.
      command: yerd db create app
      link: /de/guide/services
    - icon: mail
      title: E-Mails, lokal abgefangen
      details: Jede Nachricht, die deine Apps senden, wird auf dem Rechner abgefangen und ist in der App lesbar. Nichts geht nach draußen.
      command: yerd mail list
      link: /de/guide/mail
    - icon: shield
      title: Selbstdiagnose
      details: Der Status zeigt, was läuft. Die Diagnose sagt dir genau, was kaputt ist, und behebt die ungefährlichen Probleme.
      command: yerd doctor fix
      link: /de/guide/diagnostics

steps:
  eyebrow: VON NULL AUF
  heading: DREI BEFEHLE ZUR LAUFENDEN SITE.
  items:
    - command: yerd install php 8.5
      details: PHP ist nicht mitgeliefert. Yerd lädt bei Bedarf einen vorkompilierten statischen Build herunter und überwacht seinen FPM-Pool für dich.
    - command: yerd park ~/Code
      details: Jedes Projekt im Ordner läuft unter seiner eigenen .test-Domain, sofort und ohne Konfigurationsdatei.
    - command: yerd secure my-app
      details: Ein Zertifikat, bei Bedarf ausgestellt von deiner eigenen lokalen CA. Grünes Schloss, keine Browserwarnungen, kein mkcert.

app:
  eyebrow: DIE APP
  heading: EIN FENSTER FÜR DIE GANZE TOOLCHAIN.
  sub: Sites, PHP-Versionen, Dienste, E-Mails und Laravel-Telemetrie – die Desktop-App ist ein schlankes Fenster auf denselben Daemon, den auch die CLI steuert.
  primary:
    light: /images/overview-light.webp
    dark: /images/overview-dark.webp
    alt: Das Übersicht-Dashboard der Yerd-Desktop-App
  secondary:
    - light: /images/mail-light.webp
      dark: /images/mail-dark.webp
      alt: Die Seite „E-Mails“ in der Yerd-Desktop-App, mit einer geöffneten abgefangenen E-Mail
    - light: /images/services-light.webp
      dark: /images/services-dark.webp
      alt: Die Seite „Dienste“ in der Yerd-Desktop-App
  captions:
    - ÜBERSICHT · alle Projekte und Dienste auf einen Blick
    - E-MAILS · DIENSTE · direkt vor Ort verwaltet
  chipsLabel: AUSSERDEM BEI BEDARF INSTALLIERBAR
  chips:
    - MySQL
    - MariaDB
    - PostgreSQL
    - MongoDB
    - Redis
    - Meilisearch
    - SMTP-Mail
    - Composer
    - Node
    - Bun
    - pnpm
    - Laravel-Dumps
    - LAN-Freigabe

compare:
  eyebrow: VERGLEICH
  heading: SO SCHLÄGT SICH YERD.
  sub: Ehrliche Vergleiche Seite an Seite mit den anderen lokalen PHP-Tools, auch dort, wo sie die bessere Wahl sind.
  more: Alle Alternativen in einer Tabelle ansehen

closing:
  lines:
    - KEIN RECHENZENTRUM MEHR,
    - NUR UM EINE WEBSITE ZU BAUEN.
  sub: Kostenlos und MIT-lizenziert. macOS und Linux. Kein Konto, kein Abo.
  actions:
    - theme: brand
      text: Loslegen →
      link: /de/guide/getting-started
    - theme: alt
      text: Auf GitHub ansehen
      link: https://github.com/forjedio/yerd
---
