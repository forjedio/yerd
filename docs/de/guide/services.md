# Dienste und Datenbanken {#services-databases}

Yerd installiert und überwacht lokale Engines für **Datenbanken, Cache, Suche und S3-Speicher** als native
Prozesse pro Benutzer – so wie [DBngin](https://dbngin.com), nur integriert in
denselben [`yerdd`-Daemon](./daemon), der bereits deine Sites, PHP, HTTPS und
DNS betreibt. Kein Docker, keine Container, keine VM. Ein einziges `yerd status`
zeigt den ganzen Stack.

Die neun Engines:

| Dienst | `id` | Art | Standard-Port |
|---|---|---|---|
| Redis (Valkey) | `redis` | Cache / Key-Value | 6379 |
| MySQL | `mysql` | SQL-Datenbank | 3306 |
| MariaDB | `mariadb` | SQL-Datenbank | 3306 |
| PostgreSQL | `postgres` | SQL-Datenbank | 5432 |
| MongoDB | `mongodb` | Dokumentdatenbank | 27017 |
| ClickHouse | `clickhouse` | Analytische (spaltenorientierte) Datenbank | 8123 (HTTP), 9000 (nativ) |
| Meilisearch | `meilisearch` | Suchindex | 7700 |
| Elasticsearch | `elasticsearch` | Suchmaschine | 9200 |
| S3 (versitygw) | `versitygw` | S3-kompatibler Objektspeicher | 7070 |

::: info Redis wird von Valkey bereitgestellt
Den `redis`-Platz füllt **Valkey**, der BSD-lizenzierte Fork, weil neuere
Redis-Releases nicht mehr sauber weiterverteilt werden dürfen. Valkey ist auf
Protokollebene kompatibel, deine Redis-Clients funktionieren also unverändert.
Yerd zeigt es als `Redis (Valkey)` an.
:::

::: tip Verfügbarkeit der Engines
Alle neun Engines sind vollständig umgesetzt. Ob sich eine bestimmte
Engine/Version installieren lässt, hängt davon ab, ob für deine Plattform ein
vorgefertigter Build in Yerds gehosteter Distribution veröffentlicht ist (bei
MongoDB in [MongoDBs eigenen Downloads](#mongodb), bei ClickHouse in
[ClickHouses GitHub-Releases](#clickhouse) und bei Elasticsearch in
[Elastics eigenen Downloads](#elasticsearch)) – führe
`yerd service available` aus, um zu sehen, was du gerade installieren kannst.
MySQL/MariaDB teilen sich Port 3306, daher kann immer nur eine von beiden darauf
aktiviert sein.
:::

## So funktioniert es {#how-it-works}

Die Dienste folgen demselben Modell wie [PHP-Versionen](./php-versions):

- **Native Prozesse, kein Docker.** Vorgefertigte Binärdateien werden bei Bedarf
  aus Yerds eigener gehosteter Distribution geladen und dann als dein Benutzer
  auf Loopback ausgeführt. MongoDB, ClickHouse und Elasticsearch sind die
  Ausnahmen: Yerd lädt ihre offiziellen Builds direkt von MongoDB (siehe
  [MongoDB](#mongodb)), aus ClickHouses GitHub-Releases (siehe
  [ClickHouse](#clickhouse)) und von Elastic (siehe [Elasticsearch](#elasticsearch)).
- **Überwacht.** `yerdd` führt pro aktiviertem Dienst einen Prozess aus, startet
  ihn nach einem Absturz mit Backoff neu und meldet seinen Zustand – dieselbe
  Überwachungsschicht, die die PHP-Pools nutzen
  ([`yerd-supervise`](/developer/crates/yerd-supervise)).
- **Rootless.** Alles läuft als dein Benutzer, ohne Rechteerhöhung. Siehe das
  [Berechtigungsmodell](./elevation).
- **Ausgelegt auf lokale Entwicklung.** Die Engines binden nur an Loopback, und
  die Datenbank- und Cache-Engines akzeptieren passwortlose Verbindungen von
  deinem Benutzer. S3-Speicher ist die Ausnahme: S3 verlangt signierte
  Anfragen, daher nutzt er [generierte Zugriffsschlüssel](#access-keys). Das ist
  bequem für die lokale Entwicklung und nicht dafür gedacht, in einem Netzwerk
  erreichbar zu sein.

## In der Desktop-App {#in-the-desktop-app}

Die [Desktop-App](./desktop-app) zeigt jede Engine auf ihrer Seite **Dienste**
in der Seitenleiste.

<ThemedImage light="/images/services-light.webp" dark="/images/services-dark.webp" alt="Die Dienste-Seite in der Yerd-Desktop-App" />

**Dienst hinzufügen** öffnet einen Dialog mit nur einem Schritt: Wähle eine
Kachel (installierte Engines zeigen *Hinzugefügt*), dann die Version (angeboten
wird nur der neueste Patch jeder Linie) oder bei Reverb die Laravel-Site, den Port (der nächste freie ist vorausgefüllt) und ob
der Dienst mit Yerd startet. Der Daemon startet jede Engine automatisch, die mit
Yerd starten soll, sodass alles, was du installierst, auch nach einem Neustart
läuft.

<ThemedImage light="/images/services-add-light.webp" dark="/images/services-add-dark.webp" alt="Der Dialog Dienst hinzufügen mit gewähltem MariaDB, seiner Version, dem nächsten freien Port und Mit Yerd starten" />

Die Liste gruppiert Dienste unter **Datenbanken**, **Cache & Suche**,
**Speicher** und **Pro Site**; jede Zeile zeigt Version, Zustand, Port und (bei
einer laufenden SQL-Engine) wie viele Datenbanken sie enthält oder (bei
laufendem S3-Speicher) wie viele Buckets. Ein Klick darauf öffnet den
Inspektor:

- **Protokolle** öffnet eine Live-Ansicht des Dienstprotokolls (die letzten 500
  Zeilen, alle zwei Sekunden aktualisiert, mit Kopieren). **Starten**,
  **Neu starten** und **Stoppen** erscheinen, wenn sie zutreffen.

  <ThemedImage light="/images/services-logs-light.webp" dark="/images/services-logs-dark.webp" alt="Der Dialog mit den MySQL-Protokollen, eine Live-Ansicht des Dienstprotokolls mit einer roten Fehlerzeile" />

- Das `···`-Menü enthält **Deinstallieren** für eine Engine, mit der Option
  *Auch die gespeicherten Daten löschen* (ohne sie bleiben deine Daten für eine
  Neuinstallation auf der Festplatte), oder **Diese Instanz entfernen** für ein
  Reverb pro Site.
- Die Faktenleiste zeigt die **Adresse** mit **Port ändern** (gilt ab dem
  nächsten Start; bei ClickHouse enthält der Dialog auch den nativen Port), die **Version** mit **Ändern** oder bei Reverb die **Site**
  mit **Öffnen** sowie den Schalter **Mit Yerd starten**. **Ändern** installiert
  die gewählte Version, startet die Engine damit neu und entfernt die alten
  Binärdateien. Überholte Patches fehlen in der Liste. Vorausgewählt ist die
  neueste Version, die neuer ist als deine, und für MySQL, MariaDB oder
  PostgreSQL werden keine älteren Versionen angeboten, weil eine ältere Engine
  keine Daten lesen kann, die eine neuere geschrieben hat. MySQL, MariaDB und Redis behalten ihre Daten beim Wechsel,
  ebenso PostgreSQL innerhalb einer Major-Version. Eine neue PostgreSQL-Major-Version
  startet mit einem leeren Cluster: Die Datenbanken der alten Major-Version
  bleiben auf der Festplatte (jede Major-Version hat ihr eigenes
  Datenverzeichnis) und sind wieder da, wenn du zu dieser Major-Version
  zurückwechselst. MongoDB funktioniert pro Release-Linie (`8.0`, `8.2`, ...)
  genauso: Jede Linie hat ihr eigenes Datenverzeichnis (leer, wenn du diese
  Linie zum ersten Mal nutzt), und die Daten der alten Linie sind wieder da,
  wenn du zu ihr zurückwechselst, daher kann **Ändern** MongoDB auch auf eine
  ältere Release-Linie umstellen. ClickHouse macht es genauso pro Release-Linie
  (`26.3`, `26.8`, ...). Meilisearch-Indizes werden nicht übernommen;
  baue sie mit Laravel Scout neu auf.

  <ThemedImage light="/images/services-change-version-light.webp" dark="/images/services-change-version-dark.webp" alt="Der Dialog Version von MySQL ändern, der eine neuere Version vorauswählt" />

- Wenn ein neuerer Patch der laufenden Version veröffentlicht ist, zeigt die
  Zeile neben der Version ein **Update**-Badge, die Zeile **Dienste** in der
  Seitenleiste zählt die betroffenen Engines, und der Inspektor zeigt über der
  Faktenleiste ein Banner mit der neuen Version und einer Schaltfläche
  **Aktualisieren**. Damit wechselt die Engine wie mit
  [`yerd service update`](#updating-a-service) auf diesen Patch und behält ihre
  Daten.

- **Datenbanken** (SQL-Engines): **Neu**, **Importieren**, ein Filter und
  **Testkopien ausblenden**, das Laravels Kopien für parallele Tests
  (`app_test_1`, …) unter der Datenbank zusammenfasst, aus der sie stammen. Das
  `···`-Menü jeder Zeile bietet **In Datei sichern…**, **Aus Datei
  wiederherstellen…**, **Snapshots…**, **Zum Verbinden nutzen**, **In Adminer
  öffnen** (sobald [Adminer](./tooling#adminer) installiert ist: öffnet die
  Datenbank in deinem Browser, bereits angemeldet) und
  **Datenbank löschen**; Löschen und Wiederherstellen werden direkt in der Zeile
  bestätigt. Die Wiederherstellung speichert einen Snapshot des aktuellen Stands
  der Datenbank, löscht sie dann und legt sie neu an, bevor die Datei eingespielt
  wird. **Importieren** wählt eine `.sql`- oder
  `.sql.gz`-Datei und fragt, in welche Datenbank sie geladen werden soll; eine
  fehlende wird angelegt. **Snapshots…** (mit der Zahl der Snapshots der
  Datenbank) öffnet einen Dialog, in dem du einen Snapshot erstellst (optional mit Namen), einen wiederherstellst oder
  löschst und festlegst, wie viele unbenannte Snapshots behalten werden. Importe
  und Snapshots zeigen ihren Fortschritt mit einem **Abbrechen**-Button, und die
  übrigen Datenbankaktionen warten, bis sie fertig sind.
  ClickHouse hat keine Schaltfläche **Importieren** und keinen Eintrag **In
  Adminer öffnen**, seine Sicherungen sind `.zip`-Archive, und seine Datenbank
  `default` lässt sich weder löschen noch durch eine Wiederherstellung
  überschreiben (siehe [ClickHouse](#clickhouse-databases)).

  <ThemedImage light="/images/manage-databases-light.webp" dark="/images/manage-databases-dark.webp" alt="Die MySQL-Karte Datenbanken mit geöffnetem Menü einer Datenbank: In Datei sichern, Aus Datei wiederherstellen, Snapshots…, Zum Verbinden nutzen, In Adminer öffnen und Datenbank löschen" />

  <ThemedImage light="/images/database-snapshots-light.webp" dark="/images/database-snapshots-dark.webp" alt="Der Dialog Snapshots von crm: ein Namensfeld mit Snapshot erstellen, eine Liste benannter und unbenannter Snapshots mit Datum, Größe und Knöpfen zum Wiederherstellen und Löschen, und die Zahl der unbenannten Snapshots, die behalten werden" />

- **Laravel-App verbinden**: der fertige `.env`-Block für die Engine, mit einer
  Datenbankauswahl, die bei SQL-Engines `DB_DATABASE` ausfüllt, und **Für .env
  kopieren**. MongoDB zeigt einen festen Block (siehe [MongoDB](#mongodb)) und ClickHouse
  einen generischen `CLICKHOUSE_*`-Block (siehe [ClickHouse](#clickhouse-laravel)). Eine Reverb-Instanz zeigt ihre Server- und Browser-Hälfte (Echo)
  nebeneinander.

  <ThemedImage light="/images/services-reverb-light.webp" dark="/images/services-reverb-dark.webp" alt="Eine Reverb-Instanz pro Site im Dienste-Inspektor, mit ihren .env-Blöcken für Server und Browser nebeneinander" />

- **Konfig-Überschreibungen**: deine eigenen Konfigurationsdirektiven für die
  Engine (nur Engines mit Konfigurationsdatei; siehe
  [unten](#service-configuration-overrides)). Sie gelten ab dem nächsten
  Neustart.
- **Buckets** und **Zugangsdaten** (nur S3-Speicher; siehe
  [S3-Speicher (versitygw)](#s3-storage-versitygw)).

In einem schmalen Fenster wird die Liste zu einer Tabelle (Version, Port,
Status, Details), und der Inspektor gleitet als Schublade herein, wenn du auf
eine Zeile klickst.

<ThemedImage light="/images/services-compact-light.webp" dark="/images/services-compact-dark.webp" alt="Die Dienste-Seite in einem schmalen Fenster, die Dienste als Tabelle mit Version, Port, Status und Details auflistet" />

## Über die Kommandozeile {#from-the-command-line}

### Dienste verwalten {#managing-services}

```sh
yerd service available            # versions installable for your platform
yerd service install redis 8      # download, install, and start
yerd service install postgres 17-full  # PostGIS build (see below)
yerd services                     # list everything: version, state, port

yerd service start redis        # start it now
yerd service stop redis         # stop now (auto-start unchanged; see set-autostart)
yerd service restart redis

yerd service set-port redis 6380   # change the loopback port (next start)
yerd service logs redis --lines 50 # tail the service log

yerd service set mysql max_allowed_packet 256M  # engine config directive (next start)
yerd service unset mysql max_allowed_packet     # drop it again
yerd service overrides mysql                    # what's currently set

yerd service change-version redis 8.1   # upgrade in place, keep data
yerd service uninstall redis 8          # remove binaries, keep data
yerd service uninstall redis 8 --purge  # remove binaries AND data
```

Jedes Flag steht in der [CLI-Referenz zu Diensten](../reference/cli/services).

### Einen Dienst aktualisieren {#updating-a-service}

```sh
yerd services               # the UPDATE column names a newer patch, or -
yerd service update redis   # move to the newest patch of its release line
```

`yerd service update` bringt eine installierte Engine auf den neuesten
veröffentlichten Patch ihrer eigenen Release-Linie, zum Beispiel Redis `9.1.0`
auf `9.1.5` oder PostgreSQL `17.10` auf `17.12`. Die Release-Linie wird nie
gewechselt (MySQL 8.4 bleibt auf 8.4, PostgreSQL 17 auf 17; dafür gibt es
`change-version`), und ein PostgreSQL-`full`-Build bleibt ein `full`-Build.

- Die Daten bleiben erhalten: Der neue Patch nutzt dasselbe Datenverzeichnis.
- Die Engine startet nur dann mit dem neuen Patch neu, wenn sie lief. Eine
  gestoppte Engine bleibt gestoppt.
- Startet der neue Patch nicht, startet Yerd die vorherige Version neu, entfernt
  die neue und zeigt, woran es lag.

Yerd sucht alle 12 Stunden nach neuen Patches, zusammen mit den Prüfungen für
PHP, Node und Tools, und installiert sie nie von selbst. MongoDB-Patches kommen
aus dem Download-Feed von MongoDB, ClickHouse-Patches aus ClickHouses
GitHub-Releases und Elasticsearch-Patches aus Elastics Downloads. Für Meilisearch wird nie ein Update
angeboten, weil jede Meilisearch-Version ihr eigenes Datenverzeichnis hat: Nutze
`change-version` und baue die Indizes neu auf.

### Datenbanken verwalten {#managing-databases}

Für die SQL-Engines (`mysql`, `mariadb`, `postgres`) kann Yerd Datenbanken
anlegen, löschen, auflisten, sichern, wiederherstellen, importieren und als
Snapshot sichern, ohne dass du zu einem separaten Client greifen musst. Die
Engine muss laufen. ClickHouse (`clickhouse`) unterstützt dieselben Befehle außer
`import`, mit `.zip`-Archiven statt SQL-Dumps (siehe
[ClickHouse](#clickhouse-databases)).

```sh
yerd db create mysql my_app
yerd db list mysql
yerd db backup mysql my_app ./my_app.sql.gz   # gzip dump (plain SQL without .gz)
yerd db restore mysql my_app ./my_app.sql.gz  # snapshot, drop, recreate, replay (asks first)
yerd db import mysql other ./dump.sql         # create if missing, never drops
yerd db snapshot create mysql my_app before-upgrade
yerd db snapshot list mysql my_app
yerd db drop mysql my_app
```

Datenbanknamen werden gegen eine strikte Positivliste geprüft (Buchstaben,
Ziffern und Unterstriche; muss mit einem Buchstaben oder `_` beginnen; höchstens
63 Zeichen), sodass das erzeugte SQL vor Injection sicher ist. Engine-interne
Datenbanken sind geschützt und lassen sich nicht löschen. `backup` schreibt in
eine temporäre Datei und benennt sie atomar um, sodass ein fehlgeschlagener Dump
nie einen vorhandenen überschreibt. `restore` ersetzt die Datenbank und fragt
deshalb zuerst nach (übergib in Skripten `--yes`) und speichert den aktuellen
Stand als unbenannten Snapshot, bevor etwas gelöscht wird (`--no-snapshot`
überspringt das). `import` löscht die Datenbank
nie, die `DROP`- oder `CREATE`-Anweisungen der Datei laufen aber trotzdem.
Snapshots sind gzip-Dumps unter `<data>/snapshots/<service>/<database>/` (ein
Name mit anderen Zeichen als Kleinbuchstaben, Ziffern und `_` wird hex-kodiert
als `x-<hex>` gespeichert, oder als `h-<sha256>`, wenn das zu lang wäre); die
10 neuesten unbenannten Snapshots jeder Datenbank bleiben erhalten
(konfigurierbar, und der Sicherheits-Snapshot einer Wiederherstellung zählt dazu),
benannte werden nie entfernt, und eine Wiederherstellung entfernt nie den
Snapshot, aus dem sie wiederherstellt. Details stehen in der
[CLI-Referenz zu Datenbanken](../reference/cli/db).

Um eine Datenbank in [Adminer](./tooling#adminer) anzusehen, führe
`yerd adminer open mysql my_app` aus: Dein Browser öffnet sich bereits angemeldet.

## S3-Speicher (versitygw) {#s3-storage-versitygw}

Der Dienst `versitygw` ist ein lokaler, S3-kompatibler Objektspeicher für Code,
der mit Amazon S3 spricht – Laravels Dateisystem-Disk `s3`, die AWS-SDKs oder
jeder andere S3-Client. Er betreibt das
[Versity S3 Gateway](https://github.com/versity/versitygw) mit seinem
POSIX-Backend: Jeder Bucket ist ein normaler Ordner und jedes Objekt eine
normale Datei im Datenverzeichnis des Dienstes.

```sh
yerd service available                  # find the published versitygw version
yerd service install versitygw 1.7.0    # download, generate keys, start
yerd s3 create-bucket user-uploads
yerd s3 creds --show-secret             # endpoint + keys for your .env
```

| | |
|---|---|
| Endpunkt | `http://127.0.0.1:7070` (änderbar mit `yerd service set-port versitygw <port>`) |
| Region | `us-east-1` |
| Adressierung | Path-Style (`http://127.0.0.1:7070/<bucket>/<key>`) |
| Buckets auf der Festplatte | `<data>/services/versitygw/data/<bucket>/` |
| Zugriffsschlüssel | `<state>/services/versitygw/credentials` |

`<data>` ist `~/Library/Application Support/io.yerd.Yerd` unter macOS und
`~/.local/share/yerd` unter Linux; `<state>` ist `~/Library/Application
Support/io.yerd.Yerd` unter macOS und `~/.local/state/yerd` unter Linux. Das
Gateway bindet nur an `127.0.0.1` und bietet weder Weboberfläche noch
Admin-Port.

### Zugriffsschlüssel {#access-keys}

Yerd erzeugt einen Zugriffsschlüssel (`yerd_` gefolgt von 10 Buchstaben und
Ziffern) und einen 40 Zeichen langen geheimen Schlüssel, wenn es das Gateway
zum ersten Mal startet oder wenn du sie zum ersten Mal mit `yerd s3 creds`
abfragst. Sie werden in die oben genannte Datei `credentials` geschrieben, die
nur dein Benutzer lesen kann (Modus `0600`), und dem Gateway über seine
Umgebung übergeben – sie tauchen nie in `yerd.toml`, in einer
Prozess-Kommandozeile oder in einem Protokoll auf. Dasselbe Paar wird bei jedem
Start, Neustart und Versionswechsel wiederverwendet.

`yerd s3 creds` gibt Endpunkt und Zugriffsschlüssel aus; mit `--show-secret`
kommt der geheime Schlüssel dazu. Bearbeitest du die Datei von Hand und machst
sie kaputt, verweigert Yerd den Start des Gateways und nennt die Datei, statt
die Schlüssel stillschweigend zu erneuern: Lösche sie und starte `versitygw`
neu, um ein neues Paar zu erzeugen.

### Laravel-App verbinden {#connect-a-laravel-app}

Laravels S3-Treiber braucht den Flysystem-Adapter:

```sh
composer require league/flysystem-aws-s3-v3 "^3.0"
```

Dann richte die `s3`-Disk auf Yerd aus:

```ini
FILESYSTEM_DISK=s3
AWS_ACCESS_KEY_ID=yerd_7Kq2XH9PmA
AWS_SECRET_ACCESS_KEY=your_secret_key
AWS_DEFAULT_REGION=us-east-1
AWS_BUCKET=user-uploads
AWS_ENDPOINT=http://127.0.0.1:7070
AWS_USE_PATH_STYLE_ENDPOINT=true
```

`AWS_USE_PATH_STYLE_ENDPOINT=true` ist Pflicht: Ein Host `<bucket>.127.0.0.1`
wird nicht aufgelöst. Yerd legt keine Buckets für dich an, also erstelle zuerst
den, den du in `AWS_BUCKET` nennst.

### Buckets verwalten {#managing-buckets}

Die Befehle [`yerd s3`](../reference/cli/s3) listen, erstellen und löschen
Buckets und zeigen Objektanzahl und Größe eines Buckets. Sie sprechen über die
S3-API mit dem Gateway, daher muss versitygw **laufen**; bei gestopptem Gateway
kommt `start S3 (versitygw) first`. Beim Löschen eines Buckets wird zuerst jedes
Objekt darin gelöscht, eins nach dem anderen, ein Bucket mit vielen Objekten
dauert also eine Weile.

In der Desktop-App enthält der S3-Inspektor drei Karten:

- **Buckets**: **Neuer Bucket** (der Name wird beim Tippen geprüft), ein Filter
  und eine Zeile pro Bucket mit Objektanzahl und Größe, dazu eine Summe in der
  Fußzeile. Das `···`-Menü jeder Zeile bietet **Zum Verbinden nutzen** und
  **Bucket löschen**, was direkt in der Zeile bestätigt wird. Ist das Gateway
  gestoppt, sagt die Karte das und bietet **S3 starten** an; deine Buckets
  bleiben auf der Festplatte.
- **Laravel-App verbinden**: der `.env`-Block von oben mit einer Bucket-Auswahl.
  Der geheime Schlüssel ist auf dem Bildschirm maskiert; **Für .env kopieren**
  kopiert ihn vollständig.
- **Zugangsdaten**: Endpunkt, Zugriffsschlüssel und geheimer Schlüssel, jeweils
  mit Kopier-Button. Der geheime Schlüssel bleibt maskiert, bis du ihn
  aufdeckst.

### Deinstallation {#uninstalling}

`yerd service uninstall versitygw <version>` (oder **Deinstallieren** im
Inspektor) entfernt die Binärdatei und behält deine Buckets und
Zugriffsschlüssel, sodass eine Neuinstallation beides wieder übernimmt.
`--purge` (*Auch die gespeicherten Buckets löschen* in der App) löscht
zusätzlich jeden Bucket und die Datei `credentials`; die nächste Installation
erzeugt neue Schlüssel, also aktualisiere jede `.env`, die die alten nutzte.
Nutzt eine andere installierte Version von versitygw noch dieselben Buckets,
wird das Löschen verweigert und nichts entfernt.

::: info Anforderungen an das Dateisystem
Das POSIX-Backend speichert Objekt-Metadaten in erweiterten Attributen, daher
muss das Datenverzeichnis auf einem Dateisystem liegen, das User-xattrs
unterstützt (APFS, ext4, btrfs und XFS tun das; manche tmpfs- und
Netzwerk-Mounts nicht). Andernfalls startet das Gateway nicht, und
`yerd service logs versitygw` zeigt den Grund.
:::

## Client-Befehle in deinem PATH {#client-commands-on-your-path}

Ist eine Engine installiert, legt Yerd die Kommandozeilen-Clients, die ihr Build
mitbringt, in `{data}/bin` ab, demselben Verzeichnis wie die verwalteten Befehle
`php` und `composer`:

| Dienst | Befehle |
|---|---|
| MySQL | `mysql`, `mysqldump` |
| MariaDB | `mariadb`, `mariadb-dump` |
| PostgreSQL | `psql`, `pg_dump`, `pg_dumpall`, `pg_restore`, `createdb` |
| Redis (Valkey) | `valkey-cli` |
| MongoDB | `mongosh` |
| ClickHouse | `clickhouse-client` |

Jeder Befehl startet den Client aus der Version, die Yerd betreibt: die
konfigurierte Version, wenn sie installiert ist, sonst die neueste installierte.
Ein Versionswechsel oder Upgrade eines Dienstes braucht kein erneutes Verlinken,
und das Deinstallieren der letzten Version einer Engine entfernt ihre Befehle.
Führe einmal `yerd path install` aus, um `{data}/bin` in deinen `PATH`
aufzunehmen.

Die Clients verbinden sich standardmäßig mit Yerds Instanz:

- **MySQL / MariaDB** verbinden sich über Yerds Unix-Socket (der Shim setzt
  `MYSQL_UNIX_PORT`) und funktionieren daher auf jedem Port.
- **PostgreSQL** bekommt `PGHOST=127.0.0.1`, `PGPORT` auf den Port des Dienstes
  und `PGUSER=postgres` (den Superuser, den Yerd anlegt), außer du nennst selbst
  einen Host (`-h`, einen Verbindungsstring mit `host=` oder `service=`, eine
  URI mit Host oder `PGHOST`/`PGHOSTADDR`/`PGSERVICE` in deiner Umgebung); dann
  wird nichts davon ergänzt.
- **Valkey** bekommt `-p <port>`, wenn der Dienst nicht auf dem Standard-Port
  6379 läuft.
- **mongosh** bekommt `--port <port>`, wenn der Dienst nicht auf dem
  Standard-Port 27017 läuft, außer du nennst selbst einen Server (`--host`,
  `--port` oder eine `mongodb://`-URI, eine `mongodb+srv://`-URI oder eine
  `host:port/db`-Adresse als erstes Argument, das kein Flag und kein
  `.js`/`.mongodb`-Skript ist). Der Wert nach einem Flag wie `--eval`, `--file`
  oder `--password` wird nie als Adresse gelesen, sodass
  `mongosh --eval 'db.t.find({a: 1})'` weiterhin Yerds Port erreicht. Auch
  `--nodb` schaltet den Port ab. Außerdem bekommt es Yerds Einstellungen für den
  [ausgehenden Proxy](./corporate-networks), da es entfernte Server erreichen
  kann.
- **clickhouse-client** bekommt `--host 127.0.0.1 --port <nativer Port>`
  (standardmäßig 9000), außer du nennst selbst einen Server mit `--host`, `-h`,
  `--port` oder `--connection`. Der Text nach `--query` oder `-q` wird nie als
  Flag gelesen, sodass `clickhouse-client --query 'SELECT 1'` weiterhin Yerds
  Instanz erreicht.

Deine eigenen Einstellungen gewinnen immer: ein explizites Flag `-h`, `-S` oder
`--protocol`, ein `host` oder `socket` unter `[client]` in `~/.my.cnf`, ein
Postgres-`-U`/`--username` oder ein Benutzer in einem Verbindungsstring oder
einer URI oder dein eigenes `MYSQL_UNIX_PORT`, `PGHOST`, `PGPORT` oder
`PGUSER`. Beachte: Richtest du einen MySQL/MariaDB-Client auf TCP aus (mit `-h`
oder `MYSQL_HOST`), entfällt der Socket-Standard, sodass ein abweichender Port
dann zusätzlich `-P` oder `MYSQL_TCP_PORT` braucht.

Passwörter werden nie eingefügt. MySQL und MariaDB nehmen den Benutzer wie
gewohnt, während Postgres sich als Superuser `postgres` mit Yerds Instanz
verbindet, außer du übergibst `-U` oder setzt `PGUSER`:

```sh
mysql -u root my_app
mysqldump -u root my_app > my_app.sql
psql my_app
valkey-cli ping
mongosh --eval 'db.runCommand({ ping: 1 })'
clickhouse-client --query 'SELECT version()'
```

Hast du eine Postgres-Rolle mit deinem Betriebssystem-Benutzernamen angelegt
und dich darauf verlassen, standardmäßig als diese verbunden zu werden,
exportiere `PGUSER` mit diesem Namen, damit das so bleibt.

::: warning Andere Clients werden verdeckt
Sobald `{data}/bin` in deinem `PATH` ist, haben Yerds `mysql`, `psql` und Co.
Vorrang vor Clients, die auf anderem Weg installiert wurden (zum Beispiel mit
Homebrew), überall dort, wo `{data}/bin` zuerst kommt.
:::

## Konfiguration {#configuration}

Installierte Dienste werden in deiner [Konfigurationsdatei](../reference/configuration)
in Tabellen `[services.<id>]` pro Dienst festgehalten, jeweils mit der
festgelegten `version`, dem `port` und einem Flag `enabled` (ob der Daemon ihn
beim Booten startet; siehe `yerd service set-autostart`):

```toml
[services.redis]
version = "8"
port = 6379
enabled = true
```

Normalerweise bearbeitest du das nicht von Hand – steuere es über die CLI (oder
die [Desktop-App](./desktop-app)), die Konfiguration und laufende Prozesse
synchron hält. Deine eigenen Engine-Direktiven liegen daneben in einer
Untertabelle `[services.<id>.overrides]`; siehe
[Konfigurationsüberschreibungen für Dienste](#service-configuration-overrides) unten.

### Autostart beim Booten {#auto-start-on-boot}

Der Daemon startet beim eigenen Start **jeden Dienst, dessen Autostart
(`enabled`) an ist**, automatisch (im Hintergrund, damit ein langsamer Kaltstart
einer Datenbank nie Proxy oder DNS verzögert). Der Autostart einer Engine ist
standardmäßig an, sobald Yerd Einstellungen für sie speichert (beim Hinzufügen
oder Installieren, beim ersten Start oder bei einer Port- oder
Überschreibungsänderung), außer du hast sie
mit `yerd service add --autostart off` hinzugefügt. Anwendungsserver pro Site
sind beim Hinzufügen standardmäßig aus, aber ein erster Start (oder eine andere
gespeicherte Einstellung) bei einem ohne gespeicherten Eintrag schaltet ihn an.
`stop` ändert die Einstellung nicht: Ein gestoppter Dienst kommt beim nächsten
Daemon-Start nur wieder, wenn sein Autostart an ist. Damit einer aus bleibt,
führe `yerd service set-autostart <id> off` aus.

::: tip MySQL und MariaDB teilen sich Port 3306
Nur eine kann gleichzeitig auf `3306` lauschen. Sind beide installiert, gewinnt
die, die zuerst bindet, und die andere protokolliert ein nicht fatales „port in
use“ und bleibt aus. Betreibe nur eine SQL-Engine oder gib einer einen anderen
`port`.
:::

## Konfigurationsüberschreibungen für Dienste {#service-configuration-overrides}

Yerd besitzt die Konfigurationsdatei jeder konfigurationsbasierten Engine und
**erzeugt sie bei jedem Start neu** – so bleiben Port, Datenverzeichnis, Socket,
Protokollpfad und die reine Loopback-Bindung im Einklang mit dem Rest von Yerd.
Der Preis dafür war früher, dass jede Direktive, die du von Hand in diese Datei
geschrieben hattest, beim nächsten Start des Dienstes verschwand.

Das ist vorbei. Jede Engine mit Konfigurationsdatei liest jetzt zwei zusätzliche
Dateien aus einem Verzeichnis `conf.d/` daneben, und beide werden **nach** Yerds
eigenen Einstellungen gelesen:

```text
<state>/services/mysql/
├─ mysql.conf                # generated by Yerd on every start - don't edit
└─ conf.d/
   ├─ 10-yerd.cnf            # your `yerd service set` overrides - regenerated on every start
   └─ 50-local.cnf           # yours - created once, never rewritten
```

`<state>` ist `~/Library/Application Support/io.yerd.Yerd` unter macOS und
`~/.local/state/yerd` unter Linux. Die Endung ist `.cnf` für MySQL/MariaDB,
`.xml` für ClickHouse, `.yml` für Elasticsearch und `.conf` für PostgreSQL und
Redis, weil die Include-Direktive von MySQL nur `*.cnf` liest.

Die erzeugte Konfiguration endet mit dem nativen Include der Engine:
`!includedir` für MySQL/MariaDB, `include_dir` für PostgreSQL und – da
Redis/Valkey keine Verzeichnisform kennt – zwei explizite `include`-Zeilen, die
beide Dateien der Reihe nach nennen. Jede davon liest ihre Dateien zuletzt und
in Namensreihenfolge, und daraus ergibt sich der Vorrang. ClickHouse braucht
keine Include-Zeile: Es führt jede `conf.d/*.xml` neben seiner Konfiguration
selbst zusammen, in Namensreihenfolge. Elasticsearch hat überhaupt keine
Include-Direktive, daher kopiert Yerd beide Dateien in die `elasticsearch.yml`,
die es erzeugt, nach seinen eigenen Einstellungen (siehe
[Elasticsearch](#elasticsearch-overrides)).

**Vorrang:** `50-local` schlägt `10-yerd`, das wiederum Yerds eigene Standards
schlägt. Elasticsearch ist die Ausnahme: Es verweigert den Start, wenn eine
Einstellung doppelt vorkommt, daher gehört eine Einstellung in nur eine der
beiden Dateien (siehe [Elasticsearch](#elasticsearch-overrides)).

::: info Welche Engines das unterstützen
`mysql`, `mariadb`, `postgres`, `redis`, `clickhouse` und `elasticsearch`
(ClickHouse nimmt nur Servereinstellungen der obersten Ebene; siehe
[ClickHouse](#clickhouse-overrides); für Elasticsearch siehe
[Elasticsearch](#elasticsearch-overrides)).
Meilisearch, MongoDB und S3 (versitygw) beziehen ihre Einstellungen aus Kommandozeilen-Flags und
Umgebungsvariablen statt aus einer Konfigurationsdatei und lehnen daher mit `unterstützt keine Konfigurations-Overrides` ab (dasselbe gilt für
App-Server pro Site wie Reverb). In der Desktop-App erscheint die Karte
**Konfig-Überschreibungen** für sie einfach nicht.
:::

### Einen Override setzen {#setting-an-override}

Der häufigste Fall – die Einstellungen des MySQL-Produktionsservers übernehmen,
mit dem deine App tatsächlich läuft:

```sh
yerd service set mysql max_allowed_packet 256M
yerd service set mysql max_connections 500
yerd service set mysql sql_mode STRICT_TRANS_TABLES,NO_ZERO_DATE

yerd service overrides mysql
#   max_allowed_packet = 256M
#   max_connections = 500
#   sql_mode = STRICT_TRANS_TABLES,NO_ZERO_DATE

yerd service restart mysql
```

`yerd service unset mysql sql_mode` entfernt einen wieder. Jeder Override wird
in `yerd.toml` gespeichert (übersteht also Neustart, Upgrade und
`change-version`) und bei jedem Start in `10-yerd.cnf` geschrieben. Die
Desktop-App bietet dasselbe in der Karte **Konfig-Überschreibungen** im
Inspektor eines Dienstes.

::: warning Zum Anwenden neu starten
Einen Override zu setzen startet nie etwas neu, genau wie
`yerd service set-port`. Die Engine übernimmt ihn beim nächsten Start – führe
`yerd service restart <service>` aus, wenn du so weit bist.
:::

### Welche Datei bearbeite ich? {#which-file-should-i-edit}

| Was du willst | Wo es hingehört |
|---|---|
| Eine Direktive mit Name und Wert – `max_connections`, `maxmemory`, `work_mem` | `yerd service set`, das sie in `10-yerd.<ext>` schreibt |
| Kommentare, gruppierte Abschnitte, lange Blöcke oder alles, was du nach deiner Art formatiert behalten willst | dein Editor, in `conf.d/50-local.<ext>` |
| Port, Datenverzeichnis, Socket, PID-Datei, Protokollpfad oder die Loopback-Bindung | nirgends – die verwaltet Yerd (für den Port nutze `yerd service set-port`) |

`50-local.<ext>` wird einmal angelegt, als reiner Kommentar-Stub, der die
Regeln erklärt, und **nie überschrieben** – die Datei gehört dir, was du dort
einträgst, übersteht also jeden Neustart. Sie wird zuletzt gelesen und gewinnt
daher auch gegen alles, was mit `yerd service set` gesetzt ist. Löschst du sie,
legt Yerd den Stub beim nächsten Start neu an.

Direktiven, die Yerd selbst verwaltet, werden abgelehnt, wenn du sie über
`yerd service set` oder die Desktop-App setzt, mit einem Hinweis auf den
Befehl, der für sie zuständig ist:

```sh
yerd service set mysql port 3307
# error: port is managed by Yerd: the port is managed with `yerd service set-port <service>`
```

Die Prüfung ignoriert bei jeder Engine die Groß-/Kleinschreibung und bei
MySQL/MariaDB den Unterschied zwischen `-` und `_`, sodass `Bind_Address`
genauso erkannt wird wie `bind-address` – die Engines selbst sind so nachsichtig,
und ein Override, der durchrutscht, könnte die reine Loopback-Bindung aufheben.

Bei `50-local.<ext>` liegt die Sache anders. Yerd überschreibt diese Datei nie,
und die Engine liest sie direkt, also kann nichts *ablehnen*, was du dort
einträgst: Eine reservierte Direktive darin wirkt tatsächlich. `yerd doctor` ist
das Sicherheitsnetz und meldet jede davon mit Datei, Zeile und demselben
Hinweis:

```sh
yerd doctor
# ⚠ Service override needs attention
#     …/services/mysql/conf.d/50-local.cnf line 20: bind-address - this directive
#     is managed by Yerd: Yerd pins this service to loopback
```

Führe es nach dem Bearbeiten von Hand aus. Es ist eine Warnung, keine Sperre:
Eine Direktive, die die Loopback-Bindung aufhebt, bleibt wirksam, bis du sie
entfernst und neu startest.

::: tip Manche Direktiven summieren sich, statt zu ersetzen
„Der letzte Wert gewinnt“ gilt für gewöhnliche skalare Direktiven. Einige sind
additiv: MySQLs `plugin-load-add` und Redis' `save` /
`client-output-buffer-limit` **hängen** an Yerds Wert **an**, statt ihn zu
ersetzen. Und in PostgreSQL landet alles, was `ALTER SYSTEM` schreibt, in
`postgresql.auto.conf`, das nach jedem Include gelesen wird und damit beide
Dateien übertrumpft. Die Stub-Kommentare in `50-local.<ext>` wiederholen diesen
Vorbehalt für die jeweilige Engine.
:::

### Wenn eine Direktive falsch ist {#getting-a-directive-wrong}

Yerd prüft die **Form** von Name und Wert – ein Name beginnt mit einem
Buchstaben oder `_` und nutzt nur Buchstaben, Ziffern, `.`, `_`, `-`; ein Wert
enthält keine Steuerzeichen, kein `;` oder `#` und bleibt unter 512 Bytes. Die
Bedeutung prüft es nicht: Yerd hat keine Tabelle aller Direktiven aller
Engines, sodass eine wohlgeformte Direktive, die die Engine nicht kennt, hier
akzeptiert und dort abgelehnt wird.

Die meisten Engines starten bei einer unbekannten Option gar nicht erst und
sagen das beim Einlesen der Datei. Schlägt also ein Neustart nach einem
Override fehl, enthält der Fehler das Ende des Engine-eigenen Protokolls und
den Pfad der von Hand bearbeiteten Datei:

```sh
yerd service restart mysql
# error: mysql crashed repeatedly (last exit: exit status 1)
# last lines of the service log:
# [ERROR] [MY-000067] unknown variable 'max_allowd_packet=256M'
# check ~/Library/Application Support/io.yerd.Yerd/services/mysql/conf.d/50-local.cnf and `yerd service logs mysql`
```

Die Meldung nennt immer die von Hand bearbeitete Datei, denn die kann Yerd
nicht für dich untersuchen. Stammt die fehlerhafte Zeile stattdessen aus
`yerd service set`, listet `yerd service overrides mysql`, was gesetzt ist;
entferne sie mit `yerd service unset` und starte erneut.

`yerd doctor` liest außerdem `50-local.<ext>` jeder Engine, die Overrides
unterstützt, und gibt pro Zeile eine Warnung mit Datei und Zeilennummer aus,
wenn sie eine von Yerd verwaltete Direktive nennt oder gar keine Direktive ist.
Es bearbeitet die Datei nie – sie gehört dir, und genau darum geht es.

## MongoDB {#mongodb}

Der Dienst `mongodb` betreibt **MongoDB Community Server** auf
`127.0.0.1:27017`, mit der Shell `mongosh` in deinem PATH.

```sh
yerd service available               # MongoDB's current patch of each release line
yerd service install mongodb 8.0.38  # download, verify, install and start
mongosh                              # connects to Yerd's instance
```

::: info Lizenz: SSPL, heruntergeladen von MongoDB
MongoDB Community Server wird von MongoDB, Inc. unter der
[Server Side Public License (SSPL)](https://www.mongodb.com/legal/licensing/server-side-public-license)
lizenziert. Yerd hostet und verteilt dafür nichts: Jede Installation lädt
MongoDBs offizielle, unveränderte Archive direkt von MongoDBs Servern
(`fastdl.mongodb.org` für den Server, `downloads.mongodb.com` für `mongosh`),
über Yerds Einstellungen für den [ausgehenden Proxy](./corporate-networks), und
prüft jedes vor dem Entpacken gegen den SHA-256, den MongoDB veröffentlicht.
Besteht das neueste `mongosh` diese Prüfung nicht (MongoDBs Feed hat für ein
neues Release schon einmal einen falschen Digest gelistet), probiert Yerd bis
zu zwei ältere `mongosh`-Releases, statt die Prüfung zu überspringen; ein
Server-Archiv, das sie nicht besteht, bricht die Installation ab. Ein
einzeiliger Hinweis sagt das bei der Installation von MongoDB: Die CLI gibt ihn
bei `install`, `change-version` und `add` aus, die Desktop-App zeigt ihn im
Dialog **Dienst hinzufügen**, und `yerd init` nimmt ihn in die Ausgabe beim
Anwenden auf.
:::

<ThemedImage light="/images/services-add-mongodb-light.webp" dark="/images/services-add-mongodb-dark.webp" alt="Der Dialog Dienst hinzufügen mit gewähltem MongoDB, Version 8.0.38, Port 27017, eingeschaltetem Mit Yerd starten und dem SSPL-Lizenzhinweis darunter" />

### Versionen {#versions}

Die Versionsliste stammt aus MongoDBs Download-Feed, der nur den **aktuellen
Patch jeder Release-Linie** listet (zum Beispiel `8.0.38`, `7.0.48`). Sobald
MongoDB `8.0.39` veröffentlicht, lässt sich `8.0.38` nicht mehr neu
installieren. Eine Kopie, die du schon hast, läuft weiter und erfüllt weiterhin
einen passenden Pin in `.yerd.toml`, weil installierte Versionen vor dem Feed
geprüft werden. In der CLI nehmen `install`, `change-version` und `add` eine
exakte Version aus `yerd service available`; ein Präfix wie `8` wird dort nicht
aufgelöst. In [`.yerd.toml`](./project-file) pinnst du stattdessen ein Präfix:

```toml
[services]
mongodb = "8"   # or "8.0"
```

Ist nichts Passendes installiert, wird es zur neuesten passenden Version
aufgelöst, die der Feed anbietet. Release-Linien ohne Build für deine Plattform
werden ausgelassen (zum Beispiel hat MongoDB 6.0 im Feed keinen macOS-Build).

### Welchen Build Yerd wählt {#which-build-yerd-picks}

- **macOS**: den `arm64`- oder `x86_64`-Build für deinen Mac.
- **Linux**: Yerd liest `/etc/os-release` und nutzt MongoDBs Build für deine
  Distribution und deren Release, wenn der Feed einen hat: Ubuntu, Debian, RHEL
  und seine Nachbauten (CentOS, Rocky, AlmaLinux, Oracle Linux), Amazon Linux
  und SUSE. Für Hosts der RHEL-Familie wählt es den nächstliegenden
  `rhel`-Build, der nicht neuer ist als dein Minor-Release. Ist jeder
  `rhel`-Build für deine Major-Version neuer als dein Minor-Release (zum
  Beispiel nur `rhel93` auf einem RHEL-9.1-Host), nimmt es den niedrigsten für
  diese Major-Version, der womöglich neuere Systembibliotheken erwartet, als du
  hast. Auf Ubuntu 22.04 oder neuer und Debian 12 oder neuer ohne eigenen
  Build, auf Derivaten wie Linux Mint und auf jeder anderen Distribution (Arch,
  Fedora, ...) fällt es auf den **Ubuntu-22.04-Build** zurück oder auf den
  ältesten neueren Ubuntu-Build, den die Release-Linie anbietet.
- **Kein Rückfall**: RHEL und seine Nachbauten, Amazon Linux, SUSE, Ubuntu vor
  22.04 und Debian vor 12 bekommen nie den Ubuntu-Build, da er eine neuere glibc
  und OpenSSL 3 braucht, als sie mitbringen. Eine Release-Linie, die MongoDB
  nicht für dein Release baut, wird einfach nicht angeboten.

::: warning Der Ubuntu-Rückfall braucht OpenSSL 3 und libcurl
MongoDBs Linux-Builds linken gegen OpenSSL und libcurl des Systems. Der
Ubuntu-Rückfall braucht installiertes **OpenSSL 3** (`libssl.so.3`) und
**libcurl**. Fehlen sie, gelingt die Installation, aber `mongod` startet nicht,
und `yerd service logs mongodb` zeigt den Fehler des Loaders.
:::

MongoDBs eigene Hardware-Anforderungen gelten ebenfalls: MongoDB 5.0 und neuer
brauchen auf x86_64 eine CPU mit AVX und auf aarch64 ARMv8.2-A (ein
Raspberry Pi 4 kann es nicht ausführen).

Unter Linux ist die Shell der eigenständige `mongosh`-Build, sie läuft also mit
jedem gewählten Server-Build.

### Daten und Versionswechsel {#data-and-version-changes}

Die Daten liegen in einem Verzeichnis pro Release-Linie (`data-8.0`,
`data-8.2`, `data-7.0`, ... unter `<data>/services/mongodb/`), weil ein
MongoDB-Datenverzeichnis an seine Release-Linie gebunden ist. Ein Wechsel auf
eine andere Release-Linie, neuer oder älter, nutzt das eigene Datenverzeichnis
dieser Linie, das leer ist, sofern du diese Linie nicht schon einmal betrieben
hast; die Daten der alten Linie bleiben auf der Festplatte und sind wieder da, wenn du zu dieser Linie zurückwechselst, und CLI und
Desktop-App sagen das beim Wechsel beide an. Yerd migriert keine Daten zwischen
Release-Linien und rührt `featureCompatibilityVersion` nicht an; nutze
`mongodump` und `mongorestore` (MongoDB Database Tools, separat installiert), um
Daten mitzunehmen. Ein neuerer Patch derselben Linie behält die Daten.

`yerd service uninstall mongodb <version>` behält das Datenverzeichnis;
`--purge` löscht das Datenverzeichnis dieser Release-Linie, außer eine andere
installierte Version derselben Release-Linie nutzt es noch – dann wird das
Löschen verweigert und nichts entfernt.

MongoDB hat keine SQL-Datenbanken, daher gelten die `yerd db`-Befehle und die
Karte **Datenbanken** der Desktop-App dafür nicht: MongoDB legt eine Datenbank
beim ersten Schreiben an. Es gibt keine Authentifizierung; `mongod` bindet wie
jede andere Engine nur an `127.0.0.1`.

### Laravel-App verbinden {#connect-a-laravel-app-1}

Laravel spricht mit MongoDB über das Paket
[`mongodb/laravel-mongodb`](https://www.mongodb.com/docs/drivers/php/laravel-mongodb/),
das die PHP-Erweiterung `mongodb` braucht. Yerd liefert diese Erweiterung nicht
mit: Baue oder installiere `mongodb.so` (zum Beispiel mit PECL) und lade sie mit
[`yerd php ext add`](./php-versions#custom-extensions) in eine PHP-Version:

```sh
yerd php ext add 8.4 /path/to/mongodb.so
composer require mongodb/laravel-mongodb
```

Laravels Standard-`config/database.php` hat keine `mongodb`-Verbindung, also
füge eine hinzu, die die beiden Variablen unten liest:

```php
'connections' => [
    // ...
    'mongodb' => [
        'driver' => 'mongodb',
        'dsn' => env('MONGODB_URI', 'mongodb://127.0.0.1:27017'),
        'database' => env('MONGODB_DATABASE', 'laravel'),
    ],
],
```

Dann richte Laravel auf Yerds Instanz aus (die Karte **Laravel-App verbinden**
in der Desktop-App zeigt diesen Block mit deinem Port):

```ini
DB_CONNECTION=mongodb
MONGODB_URI=mongodb://127.0.0.1:27017
MONGODB_DATABASE=your_database
```

<ThemedImage light="/images/services-mongodb-light.webp" dark="/images/services-mongodb-dark.webp" alt="MongoDB 8.0.38 auf der Dienste-Seite ausgewählt, sein Inspektor zeigt die Adresse 127.0.0.1:27017 und die Karte Laravel-App verbinden mit dem .env-Block für laravel-mongodb" />

## ClickHouse {#clickhouse}

Der Dienst `clickhouse` betreibt den **ClickHouse**-Server, eine
spaltenorientierte Datenbank für Analysen, auf `127.0.0.1`: seine HTTP-Schnittstelle
auf Port `8123` und sein natives Protokoll auf Port `9000`. Die Installation legt
`clickhouse-client` in deinen PATH.

```sh
yerd service available                     # every LTS line plus the newest stable line
yerd service install clickhouse 26.8.78.4  # download, verify, install and start
clickhouse-client --query 'SELECT version()'
```

::: info Heruntergeladen aus ClickHouses GitHub-Releases
Yerd hostet nichts für ClickHouse. Jede Installation lädt ClickHouses
offiziellen, unveränderten Build direkt aus seinen GitHub-Releases
(`api.github.com` für die Release-Liste, `github.com` und
`release-assets.githubusercontent.com` für den Download), über Yerds
Einstellungen für den [ausgehenden Proxy](./corporate-networks), und prüft ihn vor
der Installation gegen den SHA-256-Digest, den GitHub dafür veröffentlicht. Ein
Build, der die Prüfung nicht besteht, bricht die Installation ab.
:::

### Versionen {#clickhouse-versions}

Die Versionsliste bietet **jede LTS-Release-Linie plus die neueste stabile
Linie**, jeweils mit ihrem neuesten Patch (zum Beispiel `26.3` und `26.8` LTS
und `26.12` stabil). Yerd liest sie von der ersten Seite der GitHub-Releases von
ClickHouse und speichert sie 15 Minuten im Cache. GitHub erlaubt 60 nicht
authentifizierte Anfragen pro Stunde aus einem Netzwerk; sind die aufgebraucht,
zeigt Yerd weiter die zuletzt zwischengespeicherte Liste, auch wenn sie älter
als 15 Minuten ist, und meldet das Limit nur, wenn es keine zwischengespeicherte
Liste hat. Die erste Seite deckt ungefähr die Releases der letzten Wochen ab,
sodass eine Linie ohne neuen Patch in dieser Zeit bis zu ihrem nächsten Patch
aus der Liste fällt. Eine Version, die du schon hast, läuft weiter, und ihre
Daten bleiben unberührt.

In der CLI nehmen `install`, `change-version` und `add` eine exakte Version aus
`yerd service available`. In [`.yerd.toml`](./project-file) pinnst du stattdessen
eine Release-Linie:

```toml
[services]
clickhouse = "26.8"
```

Jede installierte Version belegt etwa **770 MB** unter macOS und **550 MB** unter
Linux. Unter macOS entpackt sich die heruntergeladene Binärdatei beim ersten
Start selbst, daher führt Yerd sie während der Installation einmal aus, und die
Installation braucht dabei kurzzeitig rund **1,7 GB**.

### Ports {#clickhouse-ports}

ClickHouse lauscht auf zwei Loopback-Ports, und jeder ist eine eigene
Einstellung:

- **HTTP** (`8123`): der Port des Dienstes, geändert mit
  `yerd service set-port clickhouse <port>`. Laravel-Apps und die meisten
  HTTP-Client-Bibliotheken nutzen diesen.
- **Nativ** (`9000`): der Port, den `clickhouse-client` und die `yerd db`-Befehle
  nutzen, geändert mit `yerd service set-port clickhouse <port> --native`. Er
  wird als `secondary_port` in der
  [Konfigurationsdatei](../reference/configuration#services-id) gespeichert.

Fügst du ClickHouse hinzu und `9000` ist schon belegt, wählt Yerd stattdessen den
nächsten freien Port, wie beim HTTP-Port. In der Desktop-App zeigt **Port
ändern** beide. Wie jede Portänderung gilt ein neuer Port ab dem nächsten Start.
`yerd services` zeigt beide Ports als `8123/9000`. Die Ports für ClickHouses
MySQL- und PostgreSQL-Wire-Protokoll werden nie geöffnet.

### Daten und Versionswechsel {#clickhouse-data}

Die Daten liegen in einem Verzeichnis pro Release-Linie (`data-26.3`,
`data-26.8`, ... unter `<data>/services/clickhouse/`). Ein Wechsel auf eine
andere Release-Linie, neuer oder älter, nutzt das eigene Datenverzeichnis dieser
Linie, das leer ist, sofern du diese Linie nicht schon einmal betrieben hast; die
Daten der alten Linie bleiben auf der Festplatte und sind wieder da, wenn du zu
ihr zurückwechselst. Yerd migriert keine Daten zwischen Release-Linien. Ein
neuerer Patch derselben Linie behält die Daten.

`yerd service uninstall clickhouse <version>` behält das Datenverzeichnis;
`--purge` löscht das Datenverzeichnis dieser Release-Linie.

### Arbeitsspeicher {#clickhouse-memory}

ClickHouse bemisst sich standardmäßig für einen Server, daher begrenzt Yerd es
für einen Laptop:

| Einstellung | Yerds Standard |
|---|---|
| `max_server_memory_usage` | 2 GiB (`2147483648`) |
| `mark_cache_size` | 256 MiB (`268435456`) |
| `index_mark_cache_size` | 64 MiB (`67108864`) |
| `uncompressed_cache_size` | 16 MiB (`16777216`) |

Um ihm mehr Platz zu geben, setze einen Wert in Bytes und starte neu:

```sh
yerd service set clickhouse max_server_memory_usage 4294967296
yerd service restart clickhouse
```

### Konfigurationsüberschreibungen {#clickhouse-overrides}

ClickHouse nimmt [Konfigurationsüberschreibungen](#service-configuration-overrides)
als XML: `yerd service set` schreibt in `conf.d/10-yerd.xml`, und deine eigenen
Änderungen von Hand gehören in `conf.d/50-local.xml`. ClickHouse führt beide
selbst zusammen, in dieser Reihenfolge, nach Yerds Konfiguration.

`yerd service set` nimmt **nur Servereinstellungen der obersten Ebene**, jede
als ein Element `<name>value</name>` geschrieben. Ein Name mit Punkt wird
abgelehnt: `logger.level` (und alles andere unter `logger`), weil Yerd das
Protokoll verwaltet, und jeder andere, etwa `merge_tree.parts_to_throw_insert`,
mit dem Hinweis, ihn stattdessen als verschachteltes XML in `50-local.xml`
einzutragen:

```xml
<clickhouse>
    <merge_tree>
        <parts_to_throw_insert>500</parts_to_throw_insert>
    </merge_tree>
    <profiles>
        <default>
            <max_threads>2</max_threads>
        </default>
    </profiles>
</clickhouse>
```

Abfrage- und Benutzereinstellungen (`max_memory_usage`, `max_threads`, ...)
gehören unter `<profiles><default>` in `50-local.xml`, wie oben: Auf der obersten
Ebene gesetzt, verweigert ClickHouse den Start.

Yerd verwaltet diese Namen der obersten Ebene, daher lehnt `yerd service set` sie
ab, und `yerd doctor` warnt, wenn `50-local.xml` einen davon setzt: `http_port`,
`tcp_port`, `https_port`, `tcp_port_secure`, `mysql_port`, `postgresql_port`,
`interserver_http_port`, `interserver_https_port`, `grpc_port`, `prometheus`,
`keeper_server`, `listen_host`, `interserver_listen_host`, `path`, `tmp_path`,
`user_files_path`, `format_schema_path`, `logger`, `users`, `users_config`,
`user_directories`, `include_from` und `backups`. `yerd doctor` warnt außerdem,
wenn die Verschachtelung in `50-local.xml` nicht aufgeht.

### Datenbanken und Sicherungen {#clickhouse-databases}

Bei ClickHouse musst du keinen Benutzer und kein Passwort einrichten: Yerds
Instanz hat den Benutzer `default` mit leerem Passwort, nur von `127.0.0.1` aus
erreichbar.

::: warning Alles auf diesem Rechner kann Abfragen senden
Der HTTP-Port (`8123`) ist an `127.0.0.1` gebunden und der Benutzer `default`
hat kein Passwort, also kann jeder lokale Prozess darauf Abfragen ausführen.
Auch eine Webseite, die in deinem Browser offen ist, kann ihm Anfragen schicken,
weil ClickHouse SQL im Body eines einfachen POST annimmt. Lade keine
Produktionsdaten oder Geheimnisse, deren Verlust du dir nicht leisten kannst,
und lass ClickHouse gestoppt, wenn du es nicht nutzt.
:::

Die [`yerd db`](../reference/cli/db)-Befehle und die Karte **Datenbanken** der
Desktop-App listen ClickHouse-Datenbanken auf, legen sie an und löschen sie.
`system`, `information_schema` und `INFORMATION_SCHEMA` sind ausgeblendet.
`default` wird aufgelistet, lässt sich aber weder löschen noch durch eine
Wiederherstellung überschreiben (du kannst einen Snapshot davon erstellen oder
sie sichern). Namen, die auf `__yerd_old` enden, sind für Wiederherstellungen
reserviert und werden beim Anlegen und Wiederherstellen abgelehnt; ein übrig
gebliebenes `<name>__yerd_old` aus einer unterbrochenen Wiederherstellung wird
wie jede andere Datenbank aufgelistet und lässt sich normal löschen.

Snapshots, Sicherungen in eine Datei und Wiederherstellungen aus einer Datei
nutzen ClickHouses eigenes `BACKUP` und `RESTORE`, es sind also `.zip`-Archive
statt SQL-Dumps:

```sh
yerd db snapshot create clickhouse app before-upgrade
yerd db backup clickhouse app ./app.zip
yerd db restore clickhouse app2 ./app.zip   # any Yerd archive restores under any name
```

Eine Wiederherstellung ersetzt die Datenbank, nachdem sie einen Snapshot ihres
aktuellen Stands gespeichert hat, wie bei den SQL-Engines. Yerd benennt die
vorhandene Datenbank in `<name>__yerd_old` um, stellt das Archiv unter dem
echten Namen wieder her und löscht danach die alte Kopie. Lehnt ClickHouse das
Archiv ab oder schlägt die Wiederherstellung fehl, löscht Yerd die halbfertige
Kopie und benennt die alte Datenbank zurück. Schlägt dieses Zurückbenennen fehl
(etwa weil wieder eine Datenbank namens `<name>` existiert), bleibt die alte
Datenbank als `<name>__yerd_old` erhalten, und die Fehlermeldung nennt sie. Eine
Wiederherstellung verwendet kein vorhandenes `<name>` wieder: Eine Datenbank,
die unter diesem Namen schon existiert, wenn die Wiederherstellung sie anlegt,
bleibt unberührt. Eine Datenbank, die ein anderer Client genau zwischen einer
fehlgeschlagenen Wiederherstellung und Yerds Aufräumen anlegt, kann aber
trotzdem gelöscht werden: Lege `<name>` also nicht an, während es
wiederhergestellt wird. Eine Snapshot-Wiederherstellung (in der Desktop-App oder
mit `yerd db snapshot restore`) läuft als Job, und schlägt das Löschen von
`<name>__yerd_old` fehl, warnt das Job-Protokoll. Eine Wiederherstellung aus
einer Datei (**Aus Datei wiederherstellen…** in der Desktop-App oder
`yerd db restore`) hat kein Job-Protokoll: Sie meldet trotzdem Erfolg, und der
Fehler steht nur im Daemon-Log. Prüfe nach einer Wiederherstellung aus einer
Datei also in der Datenbankliste (oder mit `yerd db list`), ob ein
`<name>__yerd_old` übrig ist. Gibt es schon ein `<name>__yerd_old` (eine
abgebrochene Wiederherstellung nennt es in ihrer Warnung), wird die nächste
Wiederherstellung von `<name>` abgelehnt, bevor ein Snapshot gespeichert wird;
sichere es mit `yerd db backup`, falls du seine Daten brauchst, und lösche es
dann mit `yerd db drop`, bevor du es erneut versuchst. Eine Datenbank, deren
Engine sich nicht umbenennen lässt (etwa `Memory`), kann nicht durch eine
Wiederherstellung überschrieben werden, und es wird nichts geändert. Eine
Wiederherstellung akzeptiert nur `.zip`-Archive aus Yerds eigener
ClickHouse-Sicherung oder einem Snapshot: Jedes andere Zip, etwa ein außerhalb
von Yerd erstelltes ClickHouse-`BACKUP`, wird abgelehnt, bevor die Datenbank
angefasst wird. Es gibt keinen `.sql`-Import (`yerd db import` lehnt ClickHouse
ab), und [Adminer](./tooling#adminer) öffnet keine ClickHouse-Datenbanken.

### Laravel-App verbinden {#clickhouse-laravel}

Laravel hat keinen eingebauten ClickHouse-Treiber, also sprichst du über ein
ClickHouse-Client-Paket deiner Wahl mit ihm. Die Karte **Laravel-App verbinden** der
Desktop-App zeigt einen generischen Block für die HTTP-Schnittstelle, mit der
Datenbank, die du auswählst:

```ini
CLICKHOUSE_HOST=127.0.0.1
CLICKHOUSE_PORT=8123
CLICKHOUSE_USERNAME=default
CLICKHOUSE_PASSWORD=
CLICKHOUSE_DATABASE=default
```

Prüfe in der Dokumentation deines Pakets, welche Variablennamen es liest.

## Elasticsearch {#elasticsearch}

Der Dienst `elasticsearch` betreibt **Elasticsearch** als Cluster mit einem
einzigen Knoten auf `127.0.0.1:9200`. Verbinde dich mit einem beliebigen
Elasticsearch-Client über `http://127.0.0.1:9200`. Yerd installiert dir keinen
Laravel-Scout-Treiber und keinen PHP-Client, und Elasticsearch hat keinen
Kommandozeilen-Client, den Yerd in deinen PATH legen könnte.

```sh
yerd service available                        # the newest 9.x and the newest 8.19.x
yerd service install elasticsearch 9.6.0      # download, verify, install and start
curl -s http://127.0.0.1:9200/                # the node answers with its version
```

::: info Lizenz: Elastic License 2.0, heruntergeladen von Elastic
Elasticsearch wird von Elasticsearch B.V. unter der
[Elastic License 2.0](https://www.elastic.co/licensing/elastic-license)
lizenziert. Yerd hostet und verteilt dafür nichts: Jede Installation lädt
Elastics offizielles, unverändertes Tarball direkt von Elastics Servern
(`artifacts-api.elastic.co` für die Versionsliste, `artifacts.elastic.co` für
den Download), über Yerds Einstellungen für den
[ausgehenden Proxy](./corporate-networks), und prüft es vor dem Entpacken gegen
den SHA-512, den Elastic daneben veröffentlicht. Ein Tarball, das die Prüfung
nicht besteht, bricht die Installation ab. Ein einzeiliger Hinweis sagt das bei
der Installation von Elasticsearch: Die CLI gibt ihn bei `install`,
`change-version`, `update` und `add` aus, die Desktop-App zeigt ihn im Dialog
**Dienst hinzufügen**, und `yerd init` nimmt ihn in die Ausgabe beim Anwenden
auf.
:::

### Versionen {#elasticsearch-versions}

Die Versionsliste bietet **das neueste veröffentlichte 9.x und das neueste
veröffentlichte 8.19.x**. Yerd liest Elastics Versionsliste und prüft vor dem
Anbieten, ob der Download jedes Kandidaten für deine Plattform tatsächlich
veröffentlicht ist, sodass eine Version, die Elastic angekündigt, aber noch
nicht hochgeladen hat, zugunsten der vorherigen übersprungen wird. Elastic
veröffentlicht Builds nur für **macOS auf Apple Silicon** und **Linux auf x86_64
und arm64**; für Intel-Macs veröffentlicht es keine Builds mehr, daher lässt
sich Elasticsearch dort nicht installieren.

In der CLI nehmen `install`, `change-version` und `add` eine exakte Version aus
`yerd service available`. In [`.yerd.toml`](./project-file) pinnst du stattdessen
eine Hauptversion oder die Linie 8.19:

```toml
[services]
elasticsearch = "9"   # or "8.19"
```

Der Download ist je nach Version und Plattform etwa **500-850 MB** groß, jede
installierte Version belegt etwa **950 MB**, und die Installation braucht
kurzzeitig rund **1,8 GB** freien Platz, solange das Tarball und die entpackte
Kopie beide existieren.

### Sicherheit {#elasticsearch-security}

::: danger Die Sicherheit ist ausgeschaltet
Yerd betreibt Elasticsearch mit ausgeschalteten Sicherheitsfunktionen: einfaches
HTTP, kein Passwort und kein TLS, nur an `127.0.0.1` gebunden. Jedes Programm
auf diesem Rechner kann jeden Index lesen und ändern. Leite Port `9200` (oder
den Transport-Port) nie in ein Netzwerk weiter und gib ihn nie frei, und lade
keine Produktionsdaten oder Geheimnisse hinein.
:::

Die Sicherheit wieder einzuschalten wird nicht unterstützt: `yerd service set`
lehnt jede `xpack.security.`-Einstellung ab, und `yerd doctor` warnt, wenn
`50-local.yml` eine davon setzt.

### Arbeitsspeicher {#elasticsearch-memory}

Elasticsearch bemisst seinen JVM-Heap standardmäßig auf die Hälfte des
Arbeitsspeichers des Rechners, daher begrenzt Yerd ihn auf **1 GiB** (`-Xms1g`
und `-Xmx1g`), was etwa **1,5 GB** belegtem Arbeitsspeicher entspricht.
Maschinelles Lernen ist ausgeschaltet, sodass keine zusätzlichen ML-Prozesse
starten, und ebenso der GeoIP-Datenbank-Downloader, sodass Elasticsearch selbst
keine ausgehenden Verbindungen aufbaut.

Um ihm mehr Heap zu geben, lege im `jvm.options.d/` des Yerd-Konfigurationsverzeichnisses
eine eigene Datei neben Yerds ab (`<state>/services/elasticsearch/config/jvm.options.d/`,
mit `<state>` wie unter [Konfigurationsüberschreibungen für Dienste](#service-configuration-overrides)),
zum Beispiel `50-local.options`:

```text
-Xms2g
-Xmx2g
```

Elasticsearch liest die Dateien dort in Namensreihenfolge, und die spätere
gewinnt, sodass `50-local.options` Yerds `10-yerd-heap.options` schlägt. Starte
neu, um die Änderung zu übernehmen: `yerd service restart elasticsearch`. Yerd
schreibt bei jedem Start nur seine eigene Datei neu und fasst deine nie an.
Heap-Einstellungen aus `ES_JAVA_OPTS` in der Umgebung werden ignoriert.

### Daten und Versionswechsel {#elasticsearch-data}

Die Daten liegen in einem Verzeichnis pro Hauptversion (`data-8` und `data-9`
unter `<data>/services/elasticsearch/`). Ein neuerer 9.x-Patch oder -Minor, etwa
von 9.5 auf 9.6, behält die Daten: `yerd service update elasticsearch` bietet
ihn an. Ein Wechsel zwischen 8.19 und 9.x nutzt das eigene Datenverzeichnis der
anderen Hauptversion, das leer ist, sofern du diese Hauptversion nicht schon
einmal betrieben hast; die Indizes der alten Hauptversion bleiben auf der
Festplatte und sind wieder da, wenn du zurückwechselst, und die Desktop-App sagt
das beim Wechsel an. Elasticsearch weigert sich, Daten zu öffnen, die eine
neuere Version geschrieben hat, daher lehnt Yerd einen Wechsel auf eine ältere
Version derselben Hauptversion (zum Beispiel von 9.6.0 auf 9.5.9) ab, bevor es
etwas stoppt oder installiert: Installiere einen neueren Patch dieser
Hauptversion oder wechsle stattdessen auf die andere Hauptversion.

Die eigenen Protokolle und temporären Dateien des Knotens liegen neben seiner
Konfiguration im State-Verzeichnis, nie in der Installation, und
`yerd service logs elasticsearch` zeigt das Protokoll des Knotens.
`yerd service uninstall elasticsearch <version>` behält das Datenverzeichnis;
`--purge` löscht das Datenverzeichnis dieser Hauptversion, und ein Löschen mit
`--purge` der zuletzt installierten Version entfernt außerdem das
Konfigurationsverzeichnis (samt seinem Keystore) und die Protokolle.

### Konfigurationsüberschreibungen {#elasticsearch-overrides}

Elasticsearch nimmt [Konfigurationsüberschreibungen](#service-configuration-overrides)
als `elasticsearch.yml`-Einstellungen. Um zum Beispiel zu verhindern, dass
Elasticsearch Indizes schreibgeschützt macht, wenn die Festplatte deines Laptops
fast voll ist:

```sh
yerd service set elasticsearch cluster.routing.allocation.disk.threshold_enabled false
yerd service restart elasticsearch
```

`yerd service set` schreibt in `conf.d/10-yerd.yml`, je eine Zeile
`name: "value"`, und deine eigenen Änderungen von Hand gehören in
`conf.d/50-local.yml`, wo auch verschachtelte YAML-Blöcke funktionieren.
Elasticsearch hat keine Include-Direktive, daher kopiert Yerd bei jedem Start
beide Dateien in die `elasticsearch.yml`, die es erzeugt, nach seinen eigenen
Einstellungen. Jede Einstellung darf über Yerds Einstellungen,
`yerd service set` und `50-local.yml` hinweg nur einmal vorkommen: Bei einem
doppelten Schlüssel verweigert Elasticsearch den Start, und das Dienstprotokoll
nennt ihn. `50-local.yml` überschreibt also keinen `yerd service set`-Wert, wie
es bei den anderen Engines der Fall ist: Um eine Einstellung nach `50-local.yml`
zu verschieben, entferne sie zuerst mit `yerd service unset elasticsearch <name>`
(oder in der Karte **Konfig-Überschreibungen** der Desktop-App).

Yerd verwaltet diese Einstellungen, daher lehnt `yerd service set` sie ab, und
`yerd doctor` warnt, wenn `50-local.yml` eine davon setzt: `cluster.name`,
`node.name`, `path.data`, `path.logs`, `network.host`, `network.bind_host`,
`network.publish_host`, `http.host`, `http.bind_host`, `http.publish_host`,
`transport.host`, `transport.bind_host`, `transport.publish_host`,
`http.port`, `transport.port`, `discovery.type`, `discovery.seed_hosts`,
`cluster.initial_master_nodes`, `xpack.ml.enabled`,
`ingest.geoip.downloader.enabled`, jede Einstellung unter `xpack.security.` und
`transport.profiles.` sowie die Listenelement-Formen dieser Namen, etwa
`http.bind_host.0`.
`yerd doctor` liest `50-local.yml` Zeile für Zeile und prüft keine
Einstellungen, die als verschachtelte YAML-Blöcke geschrieben sind.

## PostgreSQL: Basis- und PostGIS-Build (`full`) {#postgresql-base-and-postgis-full-builds}

PostgreSQL gibt es in **zwei Varianten**, und welche du installierst, wählst du
über ihr Versionslabel. `full` ist die PostGIS-Variante, an die Version als
Label `<version>-full` angehängt:

| Label | Was du bekommst | Komprimierte Größe | Lizenz |
|---|---|---|---|
| `17` | Der schlanke Basis-Build. | ≈ 6,5 MB | 100 % PostgreSQL License (permissiv) |
| `17-full` | Die Basis plus **PostGIS** und sein Geodaten-Stack. | ≈ 60-64 MB | GPL-belastet (siehe unten) |

```sh
yerd service install postgres 17        # lean base
yerd service install postgres 17-full   # PostGIS build
```

Beide erscheinen in `yerd service available` und in der Versionsauswahl der
Desktop-App als eigene installierbare Versionen. Der Build wird pro
Installation einmal heruntergeladen und zwischengespeichert.

### Was jeder Build mitbringt {#what-each-build-bundles}

Beide Builds bringen die Standard-Contrib-Erweiterungen mit – `pg_stat_statements`,
`pg_trgm`, `citext`, `unaccent`, `hstore`, `ltree`, `btree_gin`, `btree_gist`,
`fuzzystrmatch`, `tablefunc`, `intarray`, `cube`, `earthdistance`,
`postgres_fdw`, `dblink`, `pageinspect`, `amcheck`, `pgstattuple`,
`pg_buffercache` – plus **`pgvector`** (Linux und macOS).

Der Build **`full`** legt den Geodaten- und Krypto-Stack obendrauf:

- **PostGIS** mit Raster und Topologie: `postgis`, `postgis_raster`,
  `postgis_topology`, `postgis_tiger_geocoder`, `address_standardizer`.
- `pgcrypto`, `uuid-ossp`, `sslinfo` und `xml2`.

### Basis und `full` teilen sich ein Datenverzeichnis – wechsle frei zwischen ihnen {#base-and-full-share-one-datadir-switch-between-them-freely}

`17` und `17-full` sind getrennte *Installationen*, **teilen sich aber ein
Datenverzeichnis** (Postgres-Datenverzeichnisse sind an die Major-Version
gebunden, und die Variante `full` gehört zur selben Major-Version). Du kannst
also den Basis-Build installieren, Datenbanken anlegen und dann mit
`yerd service change-version postgres 17-full` wechseln (oder zurück), **ohne
deine Daten zu verlieren** – die Datenbanken bleiben beim Wechsel erhalten.

Ein Vorbehalt: PostGIS-Objekte, die unter `full` angelegt wurden, brauchen die
PostGIS-`.so`, um *genutzt* zu werden. Der Basis-Build startet weiterhin mit dem
gemeinsamen Datenverzeichnis, und deine normalen Tabellen sind in Ordnung, aber
Abfragen, die PostGIS-Typen oder -Funktionen berühren, funktionieren nur,
solange `full` läuft – aktiviere also `full`, bevor du PostGIS nutzt.

Weil sich beide Varianten das Datenverzeichnis teilen, wird
`yerd service uninstall postgres <label> --purge` verweigert, solange die andere Variante (oder eine andere Version
dieser Major-Version) noch installiert ist, sodass ihre Datenbanken nie unter ihr
weggelöscht werden. Deinstalliere zuerst die andere oder deinstalliere ohne
`--purge`, um die Daten zu behalten.

::: warning `full` ist GPL-belastet
Der Basis-Build bleibt **100 % PostgreSQL License** (permissiv). Der Build
`full` bündelt GPL/LGPL-Komponenten – **PostGIS** steht unter GPLv2 und
**GEOS** unter LGPL-2.1 (PROJ, GDAL, json-c und protobuf-c sind permissiv).
Installiere `full` nur, wenn diese Lizenzierung zu deinem Projekt passt. Der
Lizenzhinweis jeder Komponente liegt im heruntergeladenen Tarball
(`LICENSE-postgis`, `LICENSE-geos`, `LICENSE-proj`, `LICENSE-gdal` und Co.).
:::

Sichern und Wiederherstellen bleiben gleich – beide Builds bringen dieselben
Werkzeuge `pg_dump` / `pg_restore` / `psql` mit, sodass
[`yerd db backup` / `restore`](../reference/cli/db) identisch funktionieren. Ein
Dump mit PostGIS-Objekten lässt sich nur in ein `full`-Ziel wiederherstellen,
weil diese Objekte die PostGIS-`.so` brauchen.

## Windows und die Redis-Lizenz {#windows-and-redis-licensing}

[Die Unterstützung von Diensten unter Windows steht noch auf der Roadmap](/developer/cross-platform),
zusammen mit der übrigen Arbeit an der Windows-Plattform. Unter macOS und Linux
läuft heute jede Engine (sofern für deine Architektur ein Build veröffentlicht
ist).

## Siehe auch {#see-also}

- [CLI-Referenz zu Diensten](../reference/cli/services), [CLI-Referenz zu Datenbanken](../reference/cli/db) und [CLI-Referenz zu S3](../reference/cli/s3)
- [PHP-Versionen](./php-versions) – das Überwachungsmodell, das Dienste teilen
- [Konfigurationsreferenz](../reference/configuration) – die Tabellen `[services.<id>]`
- [yerd-services](/developer/crates/yerd-services) und [yerd-supervise](/developer/crates/yerd-supervise) – die Crates dahinter
