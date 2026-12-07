# Upgrade-Anleitung {#upgrade-guide}

Du kommst vom ursprünglichen, in Go geschriebenen Yerd (`LumoSolutions/yerd`, „v1“)? Diese Seite zeigt, was sich geändert hat und wie du deine lokalen Sites auf v2 umziehst.

::: warning Das ist ein Ersatz, kein Upgrade an Ort und Stelle.
Yerd v2 (`forjedio/yerd`) ist eine komplette Neuentwicklung in Rust. Andere Binärdateien, ein anderes Layout auf der Festplatte, ein inkompatibles Konfigurationsformat und ein überarbeiteter Befehlssatz. Es gibt keine automatische Migration. Du deinstallierst v1 und richtest v2 neu ein.
:::

## Was sich geändert hat {#what-changed}

| Bereich | v1 (Go) | v2 (Rust) |
|---|---|---|
| Berechtigungen | brauchte für die meisten Aktionen `sudo` | rootlos; einmalige Rechteerhöhung, danach läuft alles unter deinem Benutzer |
| PHP | aus dem Quellcode gebaut | vorgefertigte, signierte statische Builds, bei Bedarf heruntergeladen |
| Plattformen | – | heute macOS + Linux (Windows auf der [Roadmap](./services)) |
| Konfiguration und Layout | Format von v1 | neue, inkompatible TOML-Konfiguration und neues Layout |
| Befehle | Namen von v1 | überarbeitet; geh nicht davon aus, dass Namen gleich bleiben |

Deshalb ist v2 klein und schnell installiert (kein Compiler für PHP nötig), fragt nicht jedes Mal nach deinem Passwort, wenn du eine Site anfasst, und verhält sich auf allen Betriebssystemen gleich.

::: info Rootlos von Grund auf
`sudo` taucht nur an zwei Stellen auf: bei der Installation des Systempakets (normal für jedes `.deb`/`.pkg.tar.zst`) und beim einmaligen `sudo yerd elevate`. Danach wird root im Alltag nie gebraucht. Siehe [Rechteerhöhung und Berechtigungen](./elevation).
:::

## Was nicht übernommen wird {#what-does-not-carry-over}

- **Die Konfiguration von v1 wird nicht gelesen.** v2 nutzt seine eigene TOML-Konfiguration; siehe die [Konfigurationsreferenz](../reference/configuration).
- **PHP-Versionen werden nicht wiederverwendet.** Installiere die benötigten Versionen neu (schnell, ohne Kompilieren).
- **Sites werden nicht migriert.** Parke und verknüpfe sie mit den v2-Befehlen unten neu.
- **Befehlsnamen können sich unterscheiden.** Nutze die [CLI-Referenz](../reference/cli/) oder `yerd --help`.
- **Die lokale CA wird neu erzeugt.** Du vertraust der neuen CA einmalig bei der Einrichtung.

## Migration Schritt für Schritt {#migration-step-by-step}

### 1. Die v1-Installation stoppen und entfernen {#_1-stop-and-remove-the-v1-install}

Fahre alles herunter, was v1 betreibt, damit es sich nicht mit v2 um die Ports 80/443, den DNS-Resolver oder deine `.test`-Domains streitet. Stoppe seinen Daemon bzw. Dienst und deinstalliere dann die Go-Binärdatei und ihre Dateien.

Falls v1 den DNS-Resolver deines Systems geändert oder eine CA in deinen Zertifikatsspeicher installiert hat, mach das ebenfalls rückgängig (die eigene Deinstallation von v1 ist dafür das richtige Werkzeug). Ein veralteter Resolver oder eine noch vertraute CA ist die häufigste Ursache für „funktioniert nur halb“-Symptome nach dem Umstieg.

::: tip Tipp
Starte nach dem Entfernen von v1 neu oder leere den DNS-Cache, damit das Betriebssystem den Resolver von v1 vergisst, bevor v2 seinen eigenen installiert.
:::

### 2. Yerd v2 installieren {#_2-install-yerd-v2}

Folge **[Erste Schritte](./getting-started)**, um die App zu installieren und das Onboarding beim ersten Start zu durchlaufen – es installiert und startet den Daemon für dich. Dort kannst du auch gleich eine PHP-Version installieren und einen Projektordner parken, oder du wartest damit und erledigst das explizit in den migrationsspezifischen Schritten unten.

### 3. Die einmalige privilegierte Einrichtung ausführen {#_3-run-the-one-time-privileged-setup}

Der einzige Befehl, der im normalen Betrieb root nutzt. Er vertraut der lokalen CA, leitet `*.test` an den DNS-Responder von Yerd und erlaubt dem Daemon, die Ports 80/443 zu binden:

```sh
sudo yerd elevate
```

Du kannst die Teile auch einzeln erteilen:

```sh
sudo yerd elevate trust       # trust the local CA in the system store
sudo yerd elevate resolver    # route *.test queries to Yerd's DNS responder
sudo yerd elevate ports       # allow the daemon to bind ports 80/443
```

Rückgängig machst du jeden davon mit `sudo yerd unelevate` (optional mit `trust`, `resolver` oder `ports`). Siehe [Rechteerhöhung und Berechtigungen](./elevation).

::: tip Ports ohne Rechteerhöhung
Lässt du `sudo yerd elevate ports` weg, weicht der Daemon auf `8080`/`8443` aus. `yerd doctor` zeigt, was gerade gilt.
:::

### 4. Die benötigten PHP-Versionen neu installieren {#_4-reinstall-the-php-versions-you-need}

Dabei werden vorgefertigte statische Builds heruntergeladen, das geht also schnell:

```sh
yerd install php 8.5
yerd install php 8.3
```

Setze einen globalen Standard (er bestimmt den `php`-Shim im Terminal und den Fallback pro Site):

```sh
yerd use 8.5
```

Sieh nach, was installiert ist und welche Updates verfügbar sind:

```sh
yerd list php                 # installed versions + the global default
yerd list php --available     # versions installable from the distribution
yerd list php --check         # refresh "update available" status (polls now)
```

Installationen, Updates und die feste Zuweisung pro Site beschreibt [PHP-Versionen](./php-versions).

### 5. Sites neu parken und verknüpfen {#_5-re-park-and-re-link-your-sites}

Ein Verzeichnis, dessen Unterordner jeweils zu einer `.test`-Site werden sollen, **parkst** du:

```sh
yerd park ~/Sites
#   ~/Sites/blog  ->  http://blog.test
```

Ein einzelnes Projekt, das unter einem selbst gewählten Namen bereitgestellt werden soll, **verknüpfst** du:

```sh
yerd link my-app ~/code/my-app
#   ->  http://my-app.test
```

Prüfen:

```sh
yerd sites                    # every parked or linked site
yerd list parked              # the registered parked directory roots
```

Später entfernt `yerd unlink <name>` eine verknüpfte Site und `yerd unpark <path>` hebt das Parken eines Verzeichnisses auf. Siehe [Sites](./sites).

### 6. HTTPS pro Site wieder einschalten {#_6-turn-https-back-on-per-site}

HTTPS ist standardmäßig nicht aktiv. Schalte es für die Sites ein, die es brauchen:

```sh
yerd secure my-app
#   ->  https://my-app.test  (trusted, via the local CA)
```

Mit `yerd unsecure <name>` schaltest du es wieder ab. Da der CA in Schritt 3 vertraut wurde, bekommen gesicherte Sites ein grünes Schloss ohne Browserwarnungen. Siehe [HTTPS und Zertifikate](./https).

### 7. PHP-Versionen pro Site festlegen (optional) {#_7-pin-per-site-php-versions-optional}

Die Form von `yerd use` mit zwei Argumenten zielt auf eine einzelne Site:

```sh
yerd use my-app 8.3
```

### 8. Prüfen, ob alles läuft {#_8-confirm-everything-is-healthy}

```sh
yerd status                   # daemon, proxy, DNS, ports, CA, PHP health
yerd doctor                   # diagnose common problems
yerd doctor fix               # attempt safe, unprivileged repairs
```

`yerd doctor` ist direkt nach der Migration am nützlichsten: Es meldet einen übrig gebliebenen v1-Resolver, einen Portkonflikt oder eine nicht vertraute CA und sagt dir, was zu tun ist. Mit `--json` bekommst du maschinenlesbare Ausgabe. Siehe [Diagnose](./diagnostics).

## Befehlsübersicht {#command-map}

Die Befehle, die du beim Umzug am häufigsten brauchst. Den Rest findest du unter `yerd --help` und in der [CLI-Referenz](../reference/cli/).

| Aufgabe | v2-Befehl |
|---|---|
| Ein Verzeichnis mit Projekten parken | `yerd park <dir>` |
| Ein Projekt als benannte Site verknüpfen | `yerd link <name> <dir>` |
| Eine verknüpfte Site entfernen | `yerd unlink <name>` |
| Parken eines Verzeichnisses aufheben | `yerd unpark <dir>` |
| Sites auflisten | `yerd sites` |
| Geparkte Wurzelverzeichnisse auflisten | `yerd list parked` |
| Eine PHP-Version installieren | `yerd install php <version>` |
| Den globalen PHP-Standard setzen | `yerd use <version>` |
| Die PHP-Version einer Site festlegen | `yerd use <site> <version>` |
| PHP auflisten / aktualisieren | `yerd list php` · `yerd update php [<version>]` |
| HTTPS an / aus | `yerd secure <site>` · `yerd unsecure <site>` |
| Die Domains einer Site verwalten | `yerd domain list\|add\|remove\|primary\|reset <site>` |
| Einmalige privilegierte Einrichtung | `sudo yerd elevate [trust\|resolver\|ports]` |
| Einrichtung rückgängig machen | `sudo yerd unelevate [...]` |
| Zustand und Reparatur | `yerd status` · `yerd doctor` · `yerd doctor fix` |

In v2 kann eine Site über `yerd domain` auf mehrere Domains, Subdomains und Wildcards antworten (siehe die [Domains-Referenz](../reference/cli/domains)). Anders als bei manchen Setups sind Subdomains explizit: Eine Site antwortet nur auf ihre exakte Apex-Domain, bis du weitere hinzufügst.

::: details Herkunft
Yerd v2 ist eine komplette Neuentwicklung unseres eigenen v1-Pakets ([`LumoSolutions/yerd`](https://github.com/LumoSolutions/yerd)). v1 dient nur noch als Referenz: keine Kompatibilität bei Befehlen oder Konfigurationsformat. Das vollständige Projekt findest du unter [github.com/forjedio/yerd](https://github.com/forjedio/yerd).
:::

## Wie geht es weiter? {#where-to-go-next}

- Neu bei den Konzepten? Sieh dir die [Einführung](./introduction) und die [Funktionen](./desktop-app) an.
- Einrichtung von Grund auf: [Erste Schritte](./getting-started).
- Die vollständige Befehlsliste: [CLI-Referenz](../reference/cli/).
- Das neue Konfigurationsformat und Layout: [Konfigurationsreferenz](../reference/configuration).
