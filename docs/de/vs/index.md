---
layout: CompareLayout
pageClass: compare-page
title: 'Alternativen zu Laravel Herd im Vergleich: Yerd, Lerd, Flock und EnvKit'
description: Die besten Alternativen zu Laravel Herd für macOS und Linux im direkten Vergleich. Yerd, Lerd, Flock und EnvKit nach Preis, Lizenz, Plattformen, Diensten und Funktionen, und wann welches Tool die richtige Wahl ist.

hero:
  pill: VERGLEICH · STAND DEZEMBER 2026
  lines:
    - ALTERNATIVEN ZU LARAVEL HERD,
  accent: SEITE AN SEITE.
  tagline: Herd hat die Messlatte für lokales PHP gesetzt. Heute gibt es mehrere Wege zu .test-Sites, vertrauenswürdigem HTTPS und PHP pro Site. So schlagen sich Yerd, Herd, Lerd, Flock und EnvKit im Vergleich, und so findest du das passende Tool.
  actions:
    - theme: brand
      text: Mit Yerd loslegen →
      link: /de/guide/getting-started
    - theme: alt
      text: Zur Tabelle
      link: '#features'

table:
  eyebrow: ALLE FÜNF, EINE TABELLE
  heading: DIE KURZFASSUNG.
  sub: Jedes Tool hier stellt .test-Sites über vertrauenswürdiges HTTPS mit einer PHP-Version pro Projekt bereit, und alle haben einen MCP-Server für KI-Agenten. Das sind die Zeilen, in denen sie sich unterscheiden.
  caption: Funktionsvergleich von Yerd, Laravel Herd, Lerd, Flock und EnvKit
  columns:
    - name: Yerd
      primary: true
    - name: Herd
    - name: Lerd
    - name: Flock
    - name: EnvKit
  groups:
    - name: Plattform und Lizenz
      rows:
        - feature: Preis
          cells: [Kostenlos, 'Kostenlos, Pro 99 $/Jahr', Kostenlos, Kostenlos, Kostenlos]
        - feature: Open Source (MIT)
          cells: [yes, no, yes, 'partial: AGPL-3.0', no]
        - feature: macOS
          cells: [yes, yes, 'partial: Podman-VM', yes, yes]
        - feature: Linux
          cells: [yes, no, yes, yes, yes]
        - feature: Windows
          cells: ['no: Geplant', yes, 'partial: WSL2', yes, yes]
        - feature: Läuft ohne Container
          cells: [yes, yes, no, yes, yes]
    - name: Kostenlos enthalten
      rows:
        - feature: MySQL, PostgreSQL, Redis
          cells: [yes, 'partial: Pro', yes, yes, yes]
        - feature: E-Mail-Erfassung
          cells: [yes, 'partial: Pro', yes, yes, yes]
        - feature: Erfassung von Dumps und Abfragen
          cells: [yes, 'partial: Pro', yes, yes, yes]
    - name: Arbeitsablauf
      rows:
        - feature: Queue- und Vite-Prozesse pro Site
          cells: [yes, yes, yes, no, yes]
        - feature: Öffentliche Freigabelinks
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Expose', 'yes: Sechs Anbieter', 'yes: Cloudflare', yes]
  checked: Geprüft am 4. Dezember 2026 anhand von
  sources:
    - text: herd.laravel.com
      link: https://herd.laravel.com
    - text: lerd.sh
      link: https://lerd.sh
    - text: flockphp.com
      link: https://flockphp.com
    - text: envkit.net
      link: https://envkit.net

fits:
  eyebrow: DIE SCHNELLE ANTWORT
  heading: WELCHES TOOL PASST ZU DIR?
  sub: Es gibt nicht das eine beste Tool für alle. Das ist unsere ehrliche Einschätzung, auch dort, wo Yerd nicht die Antwort ist.
  items:
    - title: Kostenlos, Open Source, macOS und Linux – Yerd
      text: Native Prozesse aus einem Daemon unter 32 MB, eine Desktop-App und eine vollständige CLI, mit Datenbanken, E-Mails und Insights inklusive. MIT-lizenziert und im Alltag ohne Root.
    - title: Windows – Herd, Flock oder EnvKit
      text: Yerd läuft noch nicht unter Windows. Herd ist dort am ausgereiftesten, Flock ist Open Source und nativ, und EnvKit ist kostenlos, aber Closed Source.
    - title: Deployments mit Forge oder Laravel Cloud – Herd
      text: Herd deployt, synchronisiert .env-Dateien und öffnet SSH-Sitzungen direkt aus der App. Keines der anderen Tools ist an Laravels Hosting angebunden.
    - title: Ungewöhnliche Dienste oder volle Isolation – Lerd
      text: Lerds Container-Store umfasst OpenSearch, Solr, Kafka und LocalStack, um den Preis von Podman und unter macOS einer VM.

faq:
  head:
    eyebrow: FRAGEN
    heading: HERD-ALTERNATIVEN, BEANTWORTET.
  items:
    - q: Was ist die beste Alternative zu Laravel Herd für Linux?
      a: Herd gibt es nicht für Linux. Yerd, Lerd und Flock laufen alle unter Linux. Yerd und Flock laufen nativ ohne Container, Lerd nutzt rootless Podman. Yerd ist MIT-lizenziert, liefert Pakete für Debian, Ubuntu, Arch und Fedora auf x86-64 und arm64 und bringt eine Desktop-App und eine vollständige CLI mit.
    - q: Gibt es eine kostenlose Alternative zu Herd Pro?
      a: Ja. Yerd, Lerd, Flock und EnvKit sind alle kostenlos. Yerd enthält MySQL, MariaDB, PostgreSQL, MongoDB, Redis, Meilisearch, S3-Speicher, E-Mail-Erfassung und Insights, ganz ohne kostenpflichtige Stufe.
    - q: Welche Herd-Alternativen sind Open Source?
      a: Yerd und Lerd stehen unter der MIT-Lizenz, Flock unter AGPL-3.0. Laravel Herd und EnvKit sind Closed Source.
    - q: Welche Alternativen kommen ohne Docker aus?
      a: Yerd, Flock, EnvKit und Herd führen PHP und Dienste als native Prozesse aus. Lerd nutzt rootless Podman-Container statt Docker.

others:
  eyebrow: IM DETAIL
  heading: LIES EINEN AUSFÜHRLICHEN VERGLEICH.

closing:
  lines:
    - LOKALES PHP,
    - OHNE DEN BALLAST.
  sub: Kostenlos und MIT-lizenziert. macOS und Linux. Kein Konto, kein Abo.
  actions:
    - theme: brand
      text: Loslegen →
      link: /de/guide/getting-started
    - theme: alt
      text: Auf GitHub ansehen
      link: https://github.com/forjedio/yerd
---
