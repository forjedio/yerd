# Was ist Yerd? {#what-is-yerd}

Yerd ist eine schnelle, rootlose Open-Source-Umgebung für die lokale PHP-Entwicklung. Es stellt deine Projekte unter `.test`-Domains per HTTP und HTTPS bereit, betreibt pro Site eine eigene PHP-Version und verwaltet alles über einen kleinen Hintergrund-Daemon. Kein Docker, kein `sudo` im Alltag, kein Abo.

Wenn du [Laravel Herd](https://herd.laravel.com) kennst, weißt du, was daran reizt: Du öffnest `https://my-app.test` und es funktioniert einfach – die richtige PHP-Version, ein vertrauenswürdiges Zertifikat, kein Aufwand. Yerd macht dasselbe, auf macOS und Linux, und ist vollständig Open Source.

<ThemedImage light="/images/overview-light.webp" dark="/images/overview-dark.webp" alt="Das Übersicht-Dashboard der Yerd-Desktop-App" />

## Warum Yerd? {#why-yerd}

Wer PHP lokal auf die klassische Art einrichtet, muss einen Webserver, ein DNS-Tool, einen Zertifikats-Workflow und irgendeine Möglichkeit zum Jonglieren mit PHP-Versionen zusammenstückeln. Docker versteckt diese Verkabelung, tauscht sie aber gegen Image-Downloads und eine VM, die du gar nicht wolltest. Yerd liefert dasselbe Ergebnis mit schlichten, nativen Prozessen:

- **Sites ohne Konfiguration.** Leg ein Projekt in einen geparkten Ordner, und es ist sofort unter `<name>.test` erreichbar – keine Konfigurationsdateien, keine virtuellen Hosts. [Sites →](./sites)
- **HTTPS, das einfach funktioniert.** Yerd stellt bei Bedarf für jede Site ein vertrauenswürdiges Zertifikat aus: grünes Schloss, keine Browserwarnungen, kein Gefummel mit `mkcert`. [HTTPS →](./https)
- **Jede PHP-Version, pro Site.** Installiere so viele Versionen, wie du brauchst, und weise jedem Projekt die passende zu. [PHP-Versionen →](./php-versions)
- **Rootlos von Grund auf.** Nach einer einzigen, einmaligen Einrichtung läuft nichts mehr als Administrator – Daemon, CLI und App laufen alle unter deinem Benutzer. [Rechteerhöhung →](./elevation)
- **Klein und nativ.** Ein kleiner Daemon (unter 32 MB), keine Container, keine VM, kein Electron. PHP-Builds werden erst heruntergeladen, wenn du sie anforderst.
- **Alles dabei.** Datenbanken, Caches und Suche (MySQL, MariaDB, PostgreSQL, MongoDB, Redis über Valkey, Meilisearch), E-Mail-Erfassung, Live-Streaming von Laravel-Dumps und öffentliches [Teilen](./sharing) per Klick über Cloudflare Tunnel sind eingebaut – keine nachträglichen Anbauten.
- **Auch Laravel-Rust-Apps.** Ein [Laravel Rust](./laravel-rust)-Projekt bekommt dieselbe `.test`-Domain und dasselbe HTTPS. Yerd baut und startet den eigenen Server der App, sobald du die Site öffnest, ganz ohne Einrichtung. [Laravel Rust →](./laravel-rust) [Laravel Go](./laravel-go)-Apps werden genauso bereitgestellt.
- **Selbstdiagnose.** Eingebaute Zustandsprüfungen zeigen, was nicht stimmt, und beheben die unbedenklichen Probleme für dich. [Diagnose →](./diagnostics)

## Ein Werkzeug, zwei Arten der Steuerung {#one-tool-two-ways-to-drive-it}

Unter der Haube ist Yerd ein einziger Hintergrund-Daemon, dem alles gehört – deine Sites, PHP, HTTPS und DNS. Steuern kannst du ihn, wie du willst:

- über die **[Desktop-App](./desktop-app)** – eine native Tray-App (oben abgebildet), oder
- über die **[`yerd`-Kommandozeile](../reference/cli/)** – vollwertig und komplett skriptfähig.

Beide sind nur Clients desselben Daemons, daher taucht eine Änderung in der einen sofort in der anderen auf – sie können sich nie darüber uneinig sein, was gerade läuft.

## So funktioniert es {#how-it-works}

Wenn du `https://my-app.test` öffnest:

1. Das eingebaute DNS von Yerd beantwortet `*.test` mit deinem eigenen Rechner (`127.0.0.1`).
2. Sein Reverse-Proxy ordnet die Adresse einer Site zu und reicht die Anfrage an die richtige PHP-Version weiter.
3. Für gesicherte Sites liefert er HTTPS mit einem Zertifikat der eigenen lokalen Zertifizierungsstelle von Yerd aus – einmal vertraut, überall gültig.

Das ist der ganze Weg, und alles davon steckt in dem einen Daemon. Neugierig auf die Interna? Sieh dir die Übersicht zur [Architektur](/developer/architecture) an.

## Ein kurzer Vorgeschmack {#a-quick-taste}

```sh
yerd install php 8.5          # grab a PHP version
yerd park ~/Sites             # serve every project in a folder
yerd secure my-app            # turn on trusted HTTPS
# open https://my-app.test - done
```

Die Anleitung [Erste Schritte](./getting-started) führt dich von einem frischen Rechner aus durch alles.

## Für wen Yerd gedacht ist {#who-yerd-is-for}

- **PHP- und Laravel-Entwickler**, die `.test`-Sites im Herd-Stil und vertrauenswürdiges HTTPS auf macOS oder Linux wollen.
- **Alle, die mit mehreren PHP-Versionen jonglieren** und pro Projekt eine bestimmte brauchen.
- **Leute, die für die lokale Entwicklung lieber kein Docker betreiben** und schlanke, native Prozesse bevorzugen.
- **Open-Source-affine Entwickler**, die ein Werkzeug wollen, das sie lesen, prüfen und mitgestalten können.

## Nächste Schritte {#next-steps}

- [Erste Schritte](./getting-started) – installiere Yerd und stelle deine erste Site bereit.
- [Funktionen](./desktop-app) – ein Rundgang durch alles, was Yerd kann, Bildschirm für Bildschirm.
- [Vergleich](/de/vs/) – wie sich Yerd gegen [Laravel Herd](/de/vs/laravel-herd), [Lerd](/de/vs/lerd), [Flock](/de/vs/flock) und [EnvKit](/de/vs/envkit) schlägt.
