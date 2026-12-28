# Dienste {#services}

Yerd installiert und überwacht lokale Datenbank-, Cache-, Such- und
S3-Speicher-Engines als native Prozesse pro Benutzer, ohne Docker. Jeder Dienst
wird durch eine kurze `id` bezeichnet: `redis`, `mysql`, `mariadb`, `postgres`,
`mongodb`, `clickhouse`, `meilisearch`, `elasticsearch`, `versitygw` oder, pro Site, `reverb:<site>` (siehe
[Instanzen](#instances)). Die Anleitung [Dienste und
Datenbanken](../../guide/services) erklärt das Modell ausführlich; diese Seite
ist die Befehlsreferenz. Wie du die Datenbanken *innerhalb* einer SQL-Engine
anlegst und verwaltest, steht unter [Datenbanken](./db); für die Buckets im
S3-Speicher siehe [S3-Speicher](./s3).

::: info Redis ist Valkey
Der Platz `redis` wird von **Valkey** bedient (dem BSD-lizenzierten,
protokollkompatiblen Fork). Er wird als `Redis (Valkey)` angezeigt, und deine
Clients merken keinen Unterschied.
:::

## Auflisten {#listing}

| Befehl | Beschreibung |
| --- | --- |
| `yerd services` | Alle bekannten Dienste auflisten: installierte Version, Laufzustand (läuft / gestoppt / fehlgeschlagen), Port (ClickHouse zeigt seinen HTTP- und nativen Port als `8123/9000`) und ob sie Datenbanken bereitstellen. Die Spalte `UPDATE` nennt einen neueren Patch der installierten Release-Linie, sobald einer veröffentlicht ist, sonst `-`. |
| `yerd service available` | Die Versionen auflisten, die aus der von Yerd gehosteten Distribution für deine Plattform installierbar sind (die von MongoDB kommen aus dem eigenen Download-Feed von MongoDB, die von ClickHouse aus seinen GitHub-Releases, die von Elasticsearch aus Elastics Downloads), und bereits installierte markieren. |

```sh
yerd services             # what's installed and running
yerd service available    # what you could install
```

## Installieren und Versionen {#installing-versioning}

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd service install <SVC> <VERSION>` | Einen Build eines Dienstes herunterladen und installieren, dann starten und aktivieren. | `yerd service install redis 8` |
| `yerd service change-version <SVC> <VERSION>` | Einen installierten Dienst auf eine andere Version umstellen. Das Datenverzeichnis bleibt erhalten, außer bei einem Wechsel der PostgreSQL- oder Elasticsearch-Hauptversion oder der MongoDB- und ClickHouse-Release-Linie: Jede PostgreSQL- oder Elasticsearch-Hauptversion und jede MongoDB- oder ClickHouse-Release-Linie (`8.0`, `26.8`) hat ein eigenes, daher startet eine neue leer, und die alte bleibt für einen Rückwechsel auf der Festplatte (die CLI gibt einen Hinweis aus, wenn ein MongoDB-Wechsel die Release-Linie wechselt). Engines können keine Daten öffnen, die eine neuere Version geschrieben hat, also führe für MySQL, MariaDB und PostgreSQL kein Downgrade durch; Yerd lehnt bei Elasticsearch einen Wechsel auf eine ältere Version derselben Hauptversion ab. | `yerd service change-version postgres 16.2` |
| `yerd service update <SVC>` | Einen installierten Dienst auf den neuesten Patch seiner Release-Linie bringen und seine Daten behalten. Er startet nur neu, wenn er lief, und startet der neue Patch nicht, wird die vorherige Version wiederhergestellt. Die Release-Linie wird nie gewechselt, und Meilisearch wird so nie aktualisiert. Updates werden alle 12 Stunden geprüft und nie automatisch installiert. Siehe [Einen Dienst aktualisieren](../../guide/services#updating-a-service). | `yerd service update redis` |
| `yerd service uninstall <SVC> <VERSION> [--purge]` | Eine installierte Version entfernen. Mit `--purge` werden auch die gespeicherten Daten der Engine gelöscht (zerstörerisch); das Löschen wird ohne jede Änderung verweigert, solange eine andere installierte Version dasselbe Datenverzeichnis nutzt. | `yerd service uninstall mysql 8.4 --purge` |

```sh
yerd service install redis 8           # install + start + enable
yerd service change-version redis 8.1  # upgrade in place, keep data
yerd service update redis              # newest patch of the same line, keep data
yerd service uninstall redis 8         # remove binaries, keep data
yerd service uninstall redis 8 --purge # remove binaries AND data
```

::: warning `--purge` löscht Daten
Ohne `--purge` behält die Deinstallation das Datenverzeichnis, sodass eine
spätere Neuinstallation dort weitermacht, wo du aufgehört hast. Mit `--purge`
werden die gespeicherten Daten der Engine gelöscht, ohne Rückgängig. Bei
`versitygw` löscht `--purge` auch die erzeugten Zugriffsschlüssel, sodass eine
Neuinstallation neue bekommt. Das Löschen wird ohne jede Änderung verweigert,
solange eine andere installierte Version des Dienstes dasselbe Datenverzeichnis
nutzt; deinstalliere zuerst diese Version oder deinstalliere ohne `--purge`.
Deinstallierst du die letzte installierte Version einer Engine, werden auch ihre
Einstellungen (Port, Autostart, Konfigurationsüberschreibungen) entfernt, mit
`--purge` zusätzlich ihre Logs und Konfigurationsdateien.
:::

::: info MongoDB kommt von MongoDB, unter der SSPL
`mongodb` installiert MongoDB Community Server direkt von den Servern von
MongoDB; Yerd hostet dafür nichts. `install`, `change-version`,
`update` und `add --type mongodb` geben vor dem Download einen einzeiligen Lizenzhinweis zur
SSPL auf stderr aus (stderr, damit die `--json`-Ausgabe sauber bleibt). Es gibt
nur den aktuellen Patch jeder Release-Linie, und `install`, `change-version` und
`add` nehmen eine exakte Version aus `yerd service available` (ein Präfix wie
`8` wird in der CLI nicht aufgelöst). Um eine Release-Linie in einem Projekt
festzulegen, nutze in `.yerd.toml` eine Tabelle `[services]` mit
`mongodb = "8"`, die auf die neueste passende Version aufgelöst wird. Die
Installation legt außerdem `mongosh` in deinen PATH. Unter
[MongoDB](../../guide/services#mongodb) steht, wie der Build unter Linux
ausgewählt wird und welche Systembibliotheken er braucht.
:::

::: info ClickHouse kommt aus ClickHouses GitHub-Releases
`clickhouse` installiert ClickHouses offiziellen, unveränderten Build direkt aus
seinen GitHub-Releases und prüft ihn gegen den SHA-256-Digest, den GitHub
veröffentlicht; Yerd hostet dafür nichts. `yerd service available` bietet jede
LTS-Linie plus die neueste stabile Linie an, jeweils mit ihrem neuesten Patch,
aus einer Liste, die 15 Minuten im Cache bleibt (GitHub erlaubt 60 nicht
authentifizierte Anfragen pro Stunde). `install`, `change-version` und `add`
nehmen eine exakte Version aus `yerd service available`; in einem Projekt
pinnst du eine Linie mit `clickhouse = "26.8"` in `.yerd.toml`. Es lauscht auf
dem HTTP-Port `8123` und dem nativen Port `9000` (den nativen änderst du mit
`set-port --native`), und die Installation legt `clickhouse-client` in deinen
PATH. Unter [ClickHouse](../../guide/services#clickhouse) stehen die
Speicher-Standards, Überschreibungen und Sicherungen.
:::

::: info Elasticsearch kommt von Elastic, unter der Elastic License 2.0
`elasticsearch` installiert Elastics offizielles, unverändertes Tarball direkt
von Elastics Servern und prüft es gegen den SHA-512, den Elastic daneben
veröffentlicht; Yerd hostet dafür nichts. `install`, `change-version`, `update`
und `add --type elasticsearch` geben vor dem Download einen einzeiligen Hinweis
zur Elastic License 2.0 auf stderr aus. `yerd service available` bietet das
neueste veröffentlichte 9.x und 8.19.x an, nur für macOS auf Apple Silicon und
Linux auf x86_64 und arm64 (Elastic veröffentlicht für aktuelle Versionen keine Builds mehr für Intel-Macs).
`install`, `change-version` und `add` nehmen eine exakte Version; in einem
Projekt pinnst du `elasticsearch = "9"` oder `"8.19"` in `.yerd.toml`. Es
lauscht auf Port `9200` mit ausgeschalteter Sicherheit (einfaches HTTP, kein
Passwort), also gib diesen Port nie frei. Unter
[Elasticsearch](../../guide/services#elasticsearch) stehen der Heap, die
Datenverzeichnisse und die Überschreibungen.
:::

::: info PostgreSQL hat eine Variante `full` (PostGIS)
`postgres` veröffentlicht zwei Builds pro Hauptversion: die schlanke Basis
(`17`) und einen PostGIS-Build (`17-full`). Installiere einen davon über sein
Label, z. B. `yerd service install postgres 17-full`. Die beiden sind getrennte
Installationen, die sich **ein Datenverzeichnis teilen** (an die numerische
Hauptversion gebunden), daher bleiben deine Datenbanken bei einem
`change-version` zwischen ihnen erhalten. Unter
[PostgreSQL: Basis- und PostGIS-Builds](../../guide/services#postgresql-base-and-postgis-full-builds)
stehen die Listen der Erweiterungen, das Verhalten des geteilten
Datenverzeichnisses und die GPL-Lage von `full`.
:::

## Lebenszyklus {#lifecycle}

| Befehl | Beschreibung |
| --- | --- |
| `yerd service start <SVC>` | Den Dienst jetzt starten. |
| `yerd service stop <SVC>` | Den Dienst jetzt stoppen. Der Autostart bleibt unverändert, daher kommt eine Engine, die mit Yerd starten soll, beim nächsten Start des Daemons wieder; mit `yerd service set-autostart <SVC> off` bleibt sie aus. |
| `yerd service restart <SVC>` | Den laufenden Dienst neu starten. |

```sh
yerd service start postgres
yerd service stop postgres
yerd service restart postgres
```

## Konfiguration {#configuration}

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd service set-port <SVC> <PORT> [--native]` | Den Loopback-Port festlegen, auf dem der Dienst lauscht. Gilt ab dem nächsten Start oder Neustart. `--native` setzt statt des HTTP-Ports den Port für ClickHouses natives Protokoll; jeder andere Dienst lehnt es ab. | `yerd service set-port clickhouse 9100 --native` |
| `yerd service set <SVC> <KEY> <VALUE>` | Eine freie Konfigurationsdirektive für die Engine setzen. Gilt ab dem nächsten Start oder Neustart. | `yerd service set mysql max_allowed_packet 256M` |
| `yerd service unset <SVC> <KEY>` | Eine Direktive entfernen, die Yerd überschreibt, sodass wieder der eigene Standard der Engine gilt. | `yerd service unset mysql max_allowed_packet` |
| `yerd service overrides <SVC>` | Die aktuell für einen Dienst gesetzten Direktiven auflisten (`keine Overrides`, wenn es keine gibt). | `yerd service overrides mysql` |
| `yerd service logs <SVC> [--lines <N>]` | Das Ende des Protokolls des Dienstes ausgeben. `--lines` ist standardmäßig 100. | `yerd service logs mysql --lines 200` |

`set-port`, `set` / `unset` und `set-autostart` setzen eine installierte Engine voraus: Bei einer Engine ohne installierte Version werden sie mit dem auszuführenden `yerd service install`-Befehl abgelehnt.

```sh
yerd service set-port redis 6380
yerd service set-port clickhouse 9100 --native  # ClickHouse's native port
yerd service logs mysql              # last 100 lines
yerd service logs mysql --lines 50
```

Standardports: Redis `6379`, MySQL / MariaDB `3306` (sie teilen sich den Port,
daher kann jeweils nur einer darauf aktiviert sein), PostgreSQL `5432`, MongoDB
`27017`, ClickHouse `8123` (HTTP) und `9000` (nativ), Meilisearch `7700`, Elasticsearch `9200`. Fügst
du ClickHouse hinzu und `9000` ist belegt, wählt Yerd für den nativen Port den
nächsten freien Port.

### Konfigurationsüberschreibungen {#configuration-overrides}

`set` / `unset` / `overrides` verwalten freie Direktiven für die *eigene*
Konfigurationsdatei der Engine, so wie `yerd php ini` es für eine PHP-Version
tut. Yerd schreibt sie in eine Zusatzdatei, die die Engine nach den
Einstellungen von Yerd liest, daher gewinnt eine Überschreibung:

```sh
yerd service set mysql max_allowed_packet 256M
yerd service set mysql sql_mode STRICT_TRANS_TABLES,NO_ZERO_DATE
yerd service overrides mysql
#   max_allowed_packet = 256M
#   sql_mode = STRICT_TRANS_TABLES,NO_ZERO_DATE
yerd service unset mysql sql_mode
yerd service restart mysql           # overrides apply on the next start
```

Nur die Engines mit Konfigurationsdatei unterstützen das: `mysql`, `mariadb`,
`postgres`, `redis`, `clickhouse` und `elasticsearch`. ClickHouse nimmt nur Servereinstellungen
der obersten Ebene, daher wird ein Name mit Punkt wie
`merge_tree.parts_to_throw_insert` mit einem Verweis auf `conf.d/50-local.xml`
abgelehnt (siehe [ClickHouse](../../guide/services#clickhouse-overrides)). Elasticsearch nimmt
`elasticsearch.yml`-Einstellungen, die Yerd in die Konfiguration kopiert, die es
erzeugt (siehe [Elasticsearch](../../guide/services#elasticsearch-overrides)). Meilisearch, MongoDB und Reverb werden über argv und
Umgebungsvariablen gesteuert und antworten daher mit
`unterstützt keine Konfigurations-Overrides`.

Namen und Werte werden vor dem Verbindungsaufbau im Client (und erneut vom
Daemon) **auf ihre Form geprüft**, aber nicht inhaltlich: Ob die Engine eine
Direktive akzeptiert, ist Sache der Engine, und eine fehlerhafte zeigt sich
beim nächsten Start des Dienstes. Direktiven, die Yerd über typisierte Wege
verwaltet, werden mit einem Hinweis auf den richtigen Befehl abgelehnt: der Port
(nutze `yerd service set-port`), das Datenverzeichnis, der Socket, die
PID-Datei, die Protokollierung (lies sie mit `yerd service logs`), die
Bootstrap-`init-file` von MySQL/MariaDB, die Loopback-Bindung und die eigenen
`include`-Direktiven der Engines. Die Prüfung ignoriert in jedem Dialekt die
Groß-/Kleinschreibung und bei MySQL/MariaDB den Unterschied zwischen `-` und
`_`, daher wird `Bind_Address` genauso abgelehnt wie `bind-address`.

::: warning Zum Anwenden neu starten
Wie `set-port` startet auch das Setzen einer Überschreibung nie etwas neu. Führe
`yerd service restart <SVC>` aus, wenn sie wirksam werden soll. Startet die
Engine dann nicht, enthält der Fehler das Ende ihres eigenen Protokolls und den
Pfad zur Datei für manuelle Änderungen; siehe die Anleitung
[Dienste und Datenbanken](../../guide/services#getting-a-directive-wrong).
:::

Manuelle Änderungen, die Yerd nie anfassen darf, gehören stattdessen in die
Datei `conf.d/50-local.<ext>` des Dienstes, die einmal angelegt und nie
überschrieben wird. `yerd doctor` prüft sie und warnt vor reservierten oder
fehlerhaften Zeilen. Das Modell mit zwei Dateien erklärt
[Konfigurationsüberschreibungen für Dienste](../../guide/services#service-configuration-overrides),
und wie Überschreibungen gespeichert werden, steht in der
[Konfigurationsreferenz](../configuration#services-id).

## Instanzen {#instances}

Die Befehle oben sprechen einen Dienst über seine **Wire-ID** an. Bei einer
Engine, die immer nur eine Instanz hat, ist die ID einfach der Typ (`mysql`,
`redis`). Typen pro Site, derzeit Laravel Reverb, können eine Instanz pro Site
haben, und ihre IDs enthalten die Site: `reverb:blog`.

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd service add --type <TYPE> [--site <SITE>] [--port <PORT>] [--version <VERSION>] [--autostart on\|off]` | Eine neue Instanz eines Diensttyps hinzufügen. | `yerd service add --type reverb --site blog` |
| `yerd service remove <SVC> [--purge]` | Eine Instanz pro Site entfernen. Mit `--purge` wird auch ihr gespeicherter Zustand gelöscht. | `yerd service remove reverb:blog` |
| `yerd service set-autostart <SVC> on\|off` | Festlegen, ob die Instanz mit Yerd startet. | `yerd service set-autostart redis off` |
| `yerd service set-site <SVC> <SITE>` | Eine Instanz pro Site mit einer anderen Site verknüpfen. | `yerd service set-site reverb:blog shop` |

```sh
yerd service add --type reverb --site blog     # reverb:blog, on the next free port
yerd service add --type postgres --version 17  # an engine instance, explicit version
yerd service set-autostart reverb:blog on
yerd service set-site reverb:blog shop         # becomes reverb:shop
yerd service remove reverb:blog --purge
```

- `--type` ist eine Typ-ID (`redis`, `mysql`, `mariadb`, `postgres`, `mongodb`,
  `clickhouse`, `meilisearch`, `elasticsearch`, `versitygw`, `reverb`), keine Wire-ID.
- `--site` ist bei einem Typ pro Site **erforderlich** und muss eine
  **verknüpfte Laravel-Site** nennen (eine mit einer Datei `artisan`). Die
  Instanz läuft mit dem PHP und dem Document-Root dieser Site, deshalb gilt
  `--version` für sie nicht.
- `--version` ist bei einem versionierten Typ erforderlich: `add` installiert
  diese Version im selben Aufruf.
- `--port` ist standardmäßig der nächste freie Loopback-Port ab dem Standard des
  Typs. Ein ausdrücklich angegebener Port, den schon eine andere Instanz
  reserviert hat, wird abgelehnt.
- `--autostart` hängt standardmäßig vom Typ ab: Engines starten mit Yerd,
  App-Server pro Site nicht.
- `remove` ist für Instanzen pro Site gedacht. Eine *installierte Version* einer
  Engine entfernst du mit
  [`yerd service uninstall`](#installing-versioning).

## Siehe auch {#see-also}

- [Anleitung zu Diensten und Datenbanken](../../guide/services): das Überwachungsmodell und die Grundhaltung
- [Datenbanken](./db): Datenbanken in einer SQL-Engine anlegen, löschen und sichern
- [S3-Speicher](./s3): die Buckets in `versitygw` verwalten
- [Konfigurationsreferenz](../configuration): die Konfigurationstabellen `[services.<id>]`
- [yerd-services](/developer/crates/yerd-services): das Crate hinter diesen Befehlen
