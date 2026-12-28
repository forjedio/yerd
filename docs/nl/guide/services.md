# Services en databases {#services-databases}

Yerd installeert en beheert lokale engines voor **databases, cache, zoeken en S3-opslag** als native
processen per gebruiker, zoals [DBngin](https://dbngin.com) dat doet, maar dan ingebouwd in
dezelfde [`yerdd`-daemon](./daemon) die al je sites, PHP, HTTPS en
DNS draait. Geen Docker, geen containers, geen VM. Eén `yerd status` toont de hele
stack.

De negen engines:

| Service | `id` | Soort | Standaardpoort |
|---|---|---|---|
| Redis (Valkey) | `redis` | Cache / key-value | 6379 |
| MySQL | `mysql` | SQL-database | 3306 |
| MariaDB | `mariadb` | SQL-database | 3306 |
| PostgreSQL | `postgres` | SQL-database | 5432 |
| MongoDB | `mongodb` | Documentdatabase | 27017 |
| ClickHouse | `clickhouse` | Analytische (kolomgeoriënteerde) database | 8123 (HTTP), 9000 (native) |
| Meilisearch | `meilisearch` | Zoekindex | 7700 |
| Elasticsearch | `elasticsearch` | Zoekmachine | 9200 |
| S3 (versitygw) | `versitygw` | S3-compatibele objectopslag | 7070 |

::: info Redis wordt geleverd door Valkey
De `redis`-plek wordt ingevuld door **Valkey**, de fork met BSD-licentie, omdat recente
Redis-releases niet meer zonder problemen te herdistribueren zijn. Valkey is protocolcompatibel, dus
je Redis-clients werken ongewijzigd. Yerd toont het als `Redis (Valkey)`.
:::

::: tip Beschikbaarheid van engines
Alle negen engines zijn volledig geïmplementeerd. Of een specifieke engine/versie
te installeren is, hangt af van of er voor jouw platform een kant-en-klare build is gepubliceerd in
de gehoste distributie van Yerd (of, voor MongoDB, in
[MongoDB's eigen downloads](#mongodb), voor ClickHouse, in
[de GitHub-releases van ClickHouse](#clickhouse), en voor Elasticsearch, in
[de eigen downloads van Elastic](#elasticsearch)). Voer `yerd service available` uit om te zien wat
je nu kunt installeren. MySQL/MariaDB delen poort 3306, dus er kan er maar één
tegelijk op ingeschakeld zijn.
:::

## Hoe het werkt {#how-it-works}

Services werken volgens hetzelfde model als [PHP-versies](./php-versions):

- **Native processen, geen Docker.** Kant-en-klare binaries worden op aanvraag gedownload
  uit de eigen gehoste distributie van Yerd en draaien daarna als jouw gebruiker op loopback.
  MongoDB, ClickHouse en Elasticsearch zijn de uitzonderingen: Yerd downloadt hun officiële
  builds rechtstreeks bij MongoDB (zie [MongoDB](#mongodb)), uit de GitHub-releases van
  ClickHouse (zie [ClickHouse](#clickhouse)) en bij Elastic
  (zie [Elasticsearch](#elasticsearch)).
- **Bewaakt.** `yerdd` draait één proces per ingeschakelde service, herstart het na een
  crash met backoff en rapporteert de status. Dit is dezelfde supervisielaag die de PHP-pools
  gebruiken ([`yerd-supervise`](/developer/crates/yerd-supervise)).
- **Zonder root.** Alles draait als jouw gebruiker, zonder verhoogde rechten. Zie het
  [rechtenmodel](./elevation).
- **Ingericht op lokale ontwikkeling.** Engines binden alleen aan loopback, en de database- en
  cache-engines accepteren verbindingen zonder wachtwoord van jouw gebruiker. S3-opslag is
  de uitzondering: S3 vereist ondertekende requests en gebruikt daarom
  [gegenereerde toegangssleutels](#access-keys). Dit is handig voor lokale
  ontwikkeling en is niet bedoeld om aan een netwerk bloot te stellen.

## In de desktop-app {#in-the-desktop-app}

De [desktop-app](./desktop-app) toont elke engine op de pagina **Services**
in de zijbalk.

<ThemedImage light="/images/services-light.webp" dark="/images/services-dark.webp" alt="De pagina Services in de Yerd-desktop-app" />

**Service toevoegen** opent een dialoog
met één stap: kies een tegel (geïnstalleerde engines tonen *Toegevoegd*), dan de versie (alleen de nieuwste
patch van elke lijn wordt aangeboden) of, voor Reverb, de Laravel-site, de poort (de eerstvolgende vrije poort is al ingevuld) en of
de service met Yerd start. De daemon start elke engine die met Yerd moet starten automatisch,
dus wat je installeert blijft draaien na een herstart van je computer.

<ThemedImage light="/images/services-add-light.webp" dark="/images/services-add-dark.webp" alt="De dialoog Service toevoegen met MariaDB gekozen, de versie, de eerstvolgende vrije poort en Starten met Yerd" />

De lijst groepeert services onder **Databases**, **Cache en zoeken**, **Opslag**
en **Per site**. Elke rij toont de versie, status, poort en (voor een draaiende
SQL-engine) hoeveel databases hij bevat, of (voor draaiende S3-opslag) hoeveel
buckets. Selecteer er een om de inspector te openen:

- **Logs** opent een live tail van de servicelog (de laatste 500 regels, elke
  twee seconden ververst, met Kopiëren). **Starten**, **Herstarten** en **Stoppen** verschijnen wanneer
  ze van toepassing zijn.

  <ThemedImage light="/images/services-logs-light.webp" dark="/images/services-logs-dark.webp" alt="De logdialoog van MySQL, een live tail van de servicelog met een foutregel in rood" />

- Het `···`-menu bevat **Verwijderen** voor een engine, met de optie *Ook de
  opgeslagen data verwijderen* (zonder die optie blijft je data op schijf staan voor een herinstallatie), of
  **Deze instantie verwijderen** voor een Reverb per site.
- De feitenstrook toont het **Adres** met **Wijzigen** (wordt toegepast bij de volgende
  start; voor ClickHouse bevat de dialoog ook de native poort), de **Versie** met **Wijzigen** of, voor Reverb, de **Site** met
  **Openen**, en de schakelaar **Starten met Yerd**. **Wijzigen** installeert de gekozen
  versie, herstart de engine op die versie en verwijdert de oude binaries. Achterhaalde
  patches staan niet in de lijst. Het selecteert vooraf de nieuwste versie die nieuwer is dan
  de versie die je draait, en biedt voor MySQL, MariaDB of PostgreSQL geen oudere versies aan,
  omdat een oudere engine data die een nieuwere heeft geschreven niet kan lezen. MySQL, MariaDB en Redis behouden hun data bij
  de wijziging, net als PostgreSQL binnen één major. Een nieuwe PostgreSQL-major begint
  met een leeg cluster: de databases van de oude major blijven op schijf staan (elke major heeft
  een eigen datamap) en komen terug als je terugschakelt naar die major.
  MongoDB werkt op dezelfde manier per releaselijn (`8.0`, `8.2`, ...): elke lijn
  heeft een eigen datamap (leeg de eerste keer dat je die lijn gebruikt), en de
  data van de oude lijn komt terug als je ernaar terugschakelt, dus **Wijzigen** kan MongoDB ook naar een
  oudere releaselijn zetten. ClickHouse doet hetzelfde per releaselijn (`26.3`,
  `26.8`, ...). Meilisearch-indexen gaan niet mee; bouw ze opnieuw op met
  Laravel Scout.

  <ThemedImage light="/images/services-change-version-light.webp" dark="/images/services-change-version-dark.webp" alt="De dialoog om de MySQL-versie te wijzigen, met een nieuwere versie vooraf geselecteerd" />

- Als er een nieuwere patch van de versie die je draait is gepubliceerd, toont
  de rij een **Update**-label naast de versie, telt de rij **Services** in de
  zijbalk de engines waarvoor dat geldt, en toont de inspector boven de
  feitenstrook een banner met de nieuwe versie en een knop **Bijwerken**.
  Daarmee gaat de engine naar die patch, net als met
  [`yerd service update`](#updating-a-service), en blijft de data behouden.

- **Databases** (SQL-engines): **Nieuwe database**, **Importeren**, een filter en **Testkopieën
  verbergen**, dat de kopieën voor parallel testen van Laravel (`app_test_1`, …)
  inklapt onder de database waar ze van afkomstig zijn. Het `···`-menu van elke rij biedt **Back-up naar
  bestand…**, **Herstellen uit bestand…**, **Snapshots…**, **Gebruiken in Verbinden**,
  **Openen in Adminer** (zodra [Adminer](./tooling#adminer) is geïnstalleerd: opent
  de database in je browser, al ingelogd) en
  **Database verwijderen**; verwijderen en herstellen bevestig je in de rij zelf. Herstellen
  bewaart een snapshot van de huidige staat van de database, verwijdert hem daarna en maakt
  hem opnieuw aan voordat het bestand wordt afgespeeld.
  **Importeren** kiest een `.sql`- of `.sql.gz`-bestand en vraagt in welke database het moet,
  en maakt die aan als hij ontbreekt. **Snapshots…** (met het aantal snapshots van de database)
  opent een dialoogvenster waarin je
  een snapshot maakt (eventueel met een naam), er een terugzet of verwijdert en instelt hoeveel
  naamloze snapshots bewaard blijven. Imports en snapshots tonen hun voortgang met een knop
  **Annuleren**, en de andere databaseacties wachten tot ze klaar zijn.
  ClickHouse heeft geen knop **Importeren** en geen item **Openen in Adminer**, de back-ups
  zijn `.zip`-archieven, en de database `default` kan niet worden verwijderd of
  overschreven met een restore (zie [ClickHouse](#clickhouse-databases)).

  <ThemedImage light="/images/manage-databases-light.webp" dark="/images/manage-databases-dark.webp" alt="De kaart Databases van MySQL met het menu van een database open: Back-up naar bestand, Herstellen uit bestand, Snapshots…, Gebruiken in Verbinden, Openen in Adminer en Database verwijderen" />

  <ThemedImage light="/images/database-snapshots-light.webp" dark="/images/database-snapshots-dark.webp" alt="Het dialoogvenster Snapshots van crm: een naamveld met Snapshot maken, een lijst met benoemde en naamloze snapshots met datum, grootte en knoppen om te herstellen en te verwijderen, en het aantal naamloze snapshots dat bewaard blijft" />

- **Laravel-app verbinden**: het kant-en-klare `.env`-blok voor de engine, met een
  databasekiezer die `DB_DATABASE` invult voor SQL-engines, en **Kopiëren voor
  .env**. MongoDB toont een vast blok (zie [MongoDB](#mongodb)), en ClickHouse een
  generiek `CLICKHOUSE_*`-blok (zie [ClickHouse](#clickhouse-laravel)). Een Reverb-instantie toont de server- en browserhelft (Echo)
  naast elkaar.

  <ThemedImage light="/images/services-reverb-light.webp" dark="/images/services-reverb-dark.webp" alt="Een Reverb-instantie per site in de inspector van Services, met de .env-blokken voor server en browser naast elkaar" />

- **Config-overrides**: je eigen configuratiedirectieven voor de engine (alleen voor engines
  met een configbestand; zie [hieronder](#service-configuration-overrides)). Ze worden toegepast bij de volgende
  herstart.
- **Buckets** en **Inloggegevens** (alleen S3-opslag; zie
  [S3-opslag (versitygw)](#s3-storage-versitygw)).

In een smal venster wordt de lijst een tabel (versie, poort, status, details)
en schuift de inspector als lade in wanneer je op een rij klikt.

<ThemedImage light="/images/services-compact-light.webp" dark="/images/services-compact-dark.webp" alt="De pagina Services in een smal venster, met services als tabel met versie, poort, status en details" />

## Vanaf de opdrachtregel {#from-the-command-line}

### Services beheren {#managing-services}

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

Zie de [CLI-referentie voor services](../reference/cli/services) voor alle flags.

### Een service bijwerken {#updating-a-service}

```sh
yerd services               # the UPDATE column names a newer patch, or -
yerd service update redis   # move to the newest patch of its release line
```

`yerd service update` zet een geïnstalleerde engine over naar de nieuwste
gepubliceerde patch van zijn eigen releaselijn, bijvoorbeeld Redis `9.1.0` naar
`9.1.5` of PostgreSQL `17.10` naar `17.12`. Het wisselt nooit van releaselijn
(MySQL 8.4 blijft op 8.4, PostgreSQL 17 op 17; gebruik daarvoor
`change-version`), en een PostgreSQL-`full`-build blijft een `full`-build.

- De data blijft behouden: de nieuwe patch gebruikt dezelfde datamap.
- De engine herstart alleen op de nieuwe patch als hij draaide. Een gestopte
  engine blijft gestopt.
- Start de nieuwe patch niet, dan herstart Yerd de vorige versie, verwijdert de
  nieuwe en laat zien waarom het misging.

Yerd zoekt elke 12 uur naar nieuwe patches, samen met de controles voor PHP,
Node en tools, en installeert ze nooit uit zichzelf. MongoDB-patches komen uit
de downloadfeed van MongoDB, ClickHouse-patches uit de GitHub-releases van
ClickHouse, en Elasticsearch-patches uit de downloads van Elastic. Voor Meilisearch wordt nooit een update
aangeboden, omdat elke Meilisearch-versie een eigen datamap heeft: gebruik
`change-version` en bouw de indexen opnieuw op.

### Databases beheren {#managing-databases}

Voor de SQL-engines (`mysql`, `mariadb`, `postgres`) kan Yerd databases aanmaken, verwijderen, tonen,
back-uppen, herstellen, importeren en er snapshots van maken zonder dat je een aparte client
nodig hebt. De
engine moet draaien. ClickHouse (`clickhouse`) ondersteunt dezelfde opdrachten
behalve `import`, met `.zip`-archieven in plaats van SQL-dumps
(zie [ClickHouse](#clickhouse-databases)).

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

Databasenamen worden gecontroleerd tegen een strikte allowlist (letters, cijfers en
underscores; moet beginnen met een letter of `_`; maximaal 63 tekens), zodat de
gegenereerde SQL bestand is tegen injectie. Interne databases van de engine zijn beschermd en
kunnen niet worden verwijderd. `backup` schrijft naar een tijdelijk bestand en hernoemt het atomisch, zodat een
mislukte dump nooit een bestaande overschrijft. `restore` vervangt de database en vraagt
daarom eerst om bevestiging (geef in scripts `--yes` mee) en bewaart de huidige staat als
naamloze snapshot voordat er iets wordt verwijderd (`--no-snapshot` slaat dat over).
`import` verwijdert de database
nooit, maar de `DROP`- of `CREATE`-statements in het bestand worden wel uitgevoerd. Snapshots
zijn gzip-dumps in `<data>/snapshots/<service>/<database>/` (een naam met andere tekens dan
kleine letters, cijfers en `_` wordt hex-gecodeerd opgeslagen als `x-<hex>`, of als
`h-<sha256>` als dat te lang zou worden); de 10 nieuwste naamloze snapshots van elke database
blijven bewaard (instelbaar, en de veiligheidssnapshot van een restore telt mee),
snapshots met een naam worden nooit opgeruimd, en een restore ruimt nooit de snapshot op
waaruit hij terugzet. Zie de
[CLI-referentie voor databases](../reference/cli/db) voor details.

Om een database in [Adminer](./tooling#adminer) te bekijken, voer je
`yerd adminer open mysql my_app` uit: je browser opent al ingelogd.

## S3-opslag (versitygw) {#s3-storage-versitygw}

De service `versitygw` is een lokale, S3-compatibele objectopslag voor code die
met Amazon S3 praat: de `s3`-filesystemdisk van Laravel, de AWS SDK's of een andere
S3-client. Hij draait de [Versity S3 Gateway](https://github.com/versity/versitygw)
met de POSIX-backend: elke bucket is een gewone map en elk object een gewoon
bestand in de datamap van de service.

```sh
yerd service available                  # find the published versitygw version
yerd service install versitygw 1.7.0    # download, generate keys, start
yerd s3 create-bucket user-uploads
yerd s3 creds --show-secret             # endpoint + keys for your .env
```

| | |
|---|---|
| Endpoint | `http://127.0.0.1:7070` (wijzig het met `yerd service set-port versitygw <port>`) |
| Regio | `us-east-1` |
| Adressering | Path-style (`http://127.0.0.1:7070/<bucket>/<key>`) |
| Buckets op schijf | `<data>/services/versitygw/data/<bucket>/` |
| Toegangssleutels | `<state>/services/versitygw/credentials` |

`<data>` is `~/Library/Application Support/io.yerd.Yerd` op macOS en
`~/.local/share/yerd` op Linux; `<state>` is `~/Library/Application
Support/io.yerd.Yerd` op macOS en `~/.local/state/yerd` op Linux. De gateway
bindt alleen aan `127.0.0.1` en heeft geen web-UI of beheerpoort.

### Toegangssleutels {#access-keys}

Yerd genereert één access key (`yerd_` gevolgd door 10 letters en cijfers) en een
secret key van 40 tekens de eerste keer dat het de gateway start, of de eerste keer
dat je ze opvraagt met `yerd s3 creds`. Ze worden geschreven naar het bovenstaande `credentials`-bestand,
dat alleen jouw gebruiker kan lezen (mode `0600`), en via de omgeving aan de
gateway doorgegeven. Ze verschijnen nooit in `yerd.toml`, op de
opdrachtregel van een proces of in een log. Hetzelfde paar wordt bij elke start,
herstart en versiewijziging hergebruikt.

`yerd s3 creds` toont het endpoint en de access key; voeg `--show-secret` toe om
ook de secret te tonen. Als je het bestand met de hand bewerkt en het daarbij breekt, weigert Yerd
de gateway te starten en noemt het het bestand, in plaats van stilletjes de sleutels te vervangen:
verwijder het en herstart `versitygw` om een nieuw paar te genereren.

### Laravel-app verbinden {#connect-a-laravel-app}

De S3-driver van Laravel heeft de Flysystem-adapter nodig:

```sh
composer require league/flysystem-aws-s3-v3 "^3.0"
```

Wijs daarna de `s3`-disk naar Yerd:

```ini
FILESYSTEM_DISK=s3
AWS_ACCESS_KEY_ID=yerd_7Kq2XH9PmA
AWS_SECRET_ACCESS_KEY=your_secret_key
AWS_DEFAULT_REGION=us-east-1
AWS_BUCKET=user-uploads
AWS_ENDPOINT=http://127.0.0.1:7070
AWS_USE_PATH_STYLE_ENDPOINT=true
```

`AWS_USE_PATH_STYLE_ENDPOINT=true` is verplicht: een host `<bucket>.127.0.0.1`
wordt niet opgelost. Yerd maakt geen buckets voor je aan, dus maak eerst de bucket aan die je
in `AWS_BUCKET` noemt.

### Buckets beheren {#managing-buckets}

De [`yerd s3`](../reference/cli/s3)-opdrachten tonen, maken en verwijderen buckets
en tonen het aantal objecten en de grootte van een bucket. Ze praten met de gateway via de S3-API,
dus versitygw moet **draaien**; bij een gestopte gateway krijg je
`start S3 (versitygw) first`. Bij het verwijderen van een bucket wordt eerst elk object erin verwijderd,
één voor één, dus een bucket met veel objecten duurt even.

In de desktop-app bevat de S3-inspector drie kaarten:

- **Buckets**: **Nieuwe bucket** (de naam wordt gecontroleerd terwijl je typt), een filter en
  één rij per bucket met het aantal objecten en de grootte, plus een totaal in de
  voettekst. Het `···`-menu van elke rij biedt **Gebruiken in Verbinden** en **Bucket verwijderen**,
  wat je in de rij zelf bevestigt. Als de gateway gestopt is, meldt de kaart dat
  en biedt **S3 starten** aan; je buckets blijven op schijf staan.
- **Laravel-app verbinden**: het `.env`-blok hierboven met een bucketkiezer. De
  secret is op het scherm gemaskeerd; **Kopiëren voor .env** kopieert hem volledig.
- **Inloggegevens**: het endpoint, de access key en de secret key, elk met een
  kopieerknop. De secret blijft gemaskeerd tot je hem zichtbaar maakt.

### Verwijderen {#uninstalling}

`yerd service uninstall versitygw <version>` (of **Verwijderen** in de inspector)
verwijdert de binary en behoudt je buckets en toegangssleutels, zodat een herinstallatie
beide weer oppakt. `--purge` (*Ook de opgeslagen buckets verwijderen* in de app) verwijdert ook
elke bucket en het `credentials`-bestand; de volgende installatie genereert nieuwe
sleutels, dus werk elke `.env` bij die de oude gebruikte. Als een andere geïnstalleerde versie
van versitygw nog dezelfde buckets gebruikt, wordt de purge geweigerd en wordt er niets
verwijderd.

::: info Eisen aan het bestandssysteem
De POSIX-backend slaat objectmetadata op in extended attributes, dus de
datamap moet op een bestandssysteem staan dat user-xattrs ondersteunt (APFS, ext4, btrfs
en XFS doen dat allemaal; sommige tmpfs- en netwerkmounts niet). Als dat niet zo is, start de gateway
niet en toont `yerd service logs versitygw` waarom.
:::

## Clientopdrachten in je PATH {#client-commands-on-your-path}

Wanneer een engine geïnstalleerd is, zet Yerd de opdrachtregelclients die de build meelevert
in `{data}/bin`, dezelfde map als de beheerde `php`- en `composer`-opdrachten:

| Service | Opdrachten |
|---|---|
| MySQL | `mysql`, `mysqldump` |
| MariaDB | `mariadb`, `mariadb-dump` |
| PostgreSQL | `psql`, `pg_dump`, `pg_dumpall`, `pg_restore`, `createdb` |
| Redis (Valkey) | `valkey-cli` |
| MongoDB | `mongosh` |
| ClickHouse | `clickhouse-client` |

Elke opdracht draait de client van de versie die Yerd draait: de geconfigureerde versie
als die geïnstalleerd is, anders de nieuwste geïnstalleerde versie. Bij het wijzigen of
upgraden van de versie van een service hoef je niets opnieuw te koppelen, en het verwijderen van de
laatste versie van een engine verwijdert ook de opdrachten. Voer één keer `yerd path install` uit om
`{data}/bin` aan je `PATH` toe te voegen.

De clients verbinden standaard met de instantie van Yerd:

- **MySQL / MariaDB** verbinden via de Unix-socket van Yerd (de shim zet
  `MYSQL_UNIX_PORT`), dus ze werken op elke poort.
- **PostgreSQL** krijgt `PGHOST=127.0.0.1`, `PGPORT` ingesteld op de poort van de service,
  en `PGUSER=postgres` (de superuser die Yerd aanmaakt), tenzij je zelf een host
  opgeeft (`-h`, een connection string met `host=` of `service=`, een URI met een
  host, of `PGHOST`/`PGHOSTADDR`/`PGSERVICE` in je omgeving). In dat
  geval wordt geen van deze toegevoegd.
- **Valkey** krijgt `-p <port>` als de service niet op de standaardpoort 6379 draait.
- **mongosh** krijgt `--port <port>` als de service niet op de standaardpoort
  27017 draait, tenzij je zelf een server opgeeft (`--host`, `--port`, of een
  `mongodb://`-URI, `mongodb+srv://`-URI of `host:port/db`-adres als het
  eerste argument dat geen flag of `.js`/`.mongodb`-script is). De
  waarde na een flag zoals `--eval`, `--file` of `--password` wordt nooit gelezen
  als adres, dus `mongosh --eval 'db.t.find({a: 1})'` bereikt nog steeds de poort van Yerd.
  `--nodb` zet de poort ook uit. Daarnaast
  krijgt mongosh de instellingen voor de [uitgaande proxy](./corporate-networks) van Yerd, omdat het
  externe servers kan bereiken.
- **clickhouse-client** krijgt `--host 127.0.0.1 --port <native port>` (standaard 9000),
  tenzij je zelf een server opgeeft met `--host`, `-h`, `--port` of
  `--connection`. De tekst na `--query` of `-q` wordt nooit als flag gelezen, dus
  `clickhouse-client --query 'SELECT 1'` bereikt nog steeds de instantie van Yerd.

Je eigen instellingen winnen altijd: een expliciete flag `-h`, `-S` of `--protocol`, een
`host` of `socket` onder `[client]` in `~/.my.cnf`, een Postgres-`-U`/`--username` of
een gebruiker in een connection string of URI, of je eigen `MYSQL_UNIX_PORT`, `PGHOST`,
`PGPORT` of `PGUSER`. Let op: als je een MySQL/MariaDB-client naar TCP wijst (met
`-h` of `MYSQL_HOST`), vervalt de standaardsocket, dus een niet-standaardpoort heeft dan
ook `-P` of `MYSQL_TCP_PORT` nodig.

Wachtwoorden worden nooit toegevoegd. MySQL en MariaDB nemen de gebruiker zoals gewoonlijk, terwijl
Postgres met de instantie van Yerd verbindt als de superuser `postgres`, tenzij je
`-U` meegeeft of `PGUSER` instelt:

```sh
mysql -u root my_app
mysqldump -u root my_app > my_app.sql
psql my_app
valkey-cli ping
mongosh --eval 'db.runCommand({ ping: 1 })'
clickhouse-client --query 'SELECT version()'
```

Als je een Postgres-rol hebt aangemaakt met dezelfde naam als je OS-gebruikersnaam en erop rekende
dat je standaard als die rol verbond, exporteer dan `PGUSER` met die naam om dat zo te houden.

::: warning Andere clients overschaduwen
Zodra `{data}/bin` in je `PATH` staat, krijgen `mysql`, `psql` en de andere clients van Yerd
voorrang op clients die op een andere manier zijn geïnstalleerd (bijvoorbeeld met Homebrew),
overal waar `{data}/bin` eerst komt.
:::

## Configuratie {#configuration}

Geïnstalleerde services worden vastgelegd in je [configbestand](../reference/configuration)
in tabellen `[services.<id>]` per service, elk met de vastgezette `version`,
de `port` en een vlag `enabled` (of de daemon hem bij het opstarten start; zie
`yerd service set-autostart`):

```toml
[services.redis]
version = "8"
port = 6379
enabled = true
```

Normaal bewerk je dit niet met de hand: gebruik de CLI (of de
[desktop-app](./desktop-app)), die de config en de draaiende processen
synchroon houdt. Je eigen engine-directieven staan ernaast in een subtabel `[services.<id>.overrides]`;
zie [Configuratie-overrides voor services](#service-configuration-overrides)
hieronder.

### Automatisch starten bij het opstarten {#auto-start-on-boot}

De daemon start **elke service waarvan automatisch starten (`enabled`) aan staat** automatisch wanneer hij zelf start (op de
achtergrond, zodat een trage koude start van een database de proxy of DNS nooit vertraagt). Automatisch
starten staat voor een engine standaard aan zodra Yerd instellingen voor hem opslaat
(bij toevoegen of installeren, de eerste start, of een wijziging van poort of overrides), tenzij je hem hebt toegevoegd met
`yerd service add --autostart off`. App-servers per site staan standaard uit als je ze toevoegt, maar
een eerste start (of een andere opgeslagen instelling) bij een zonder opgeslagen item zet het aan.
`stop` laat de instelling ongewijzigd: een gestopte service komt alleen terug bij de volgende start van
de daemon als automatisch starten aan staat. Wil je er een uit houden, voer dan
`yerd service set-autostart <id> off` uit.

::: tip MySQL en MariaDB delen poort 3306
Er kan er maar één tegelijk op `3306` luisteren. Als beide geïnstalleerd zijn, wint degene die
als eerste bindt, en de andere logt een niet-fatale melding "port in use" en blijft uit. Draai
één SQL-engine, of geef er een een andere `port`.
:::

## Configuratie-overrides voor services {#service-configuration-overrides}

Yerd beheert het configbestand van elke engine met een configbestand en **genereert het bij elke
start opnieuw**. Zo blijven de poort, de datamap, de socket, het logpad
en de binding aan alleen loopback in lijn met de rest van Yerd. Het nadeel
was vroeger dat elk directief dat je met de hand aan dat bestand toevoegde, verdween zodra
de service de volgende keer startte.

Dat is niet meer zo. Elke engine met een configbestand leest nu twee extra
bestanden uit een map `conf.d/` ernaast, en beide worden **na** de eigen
instellingen van Yerd gelezen:

```text
<state>/services/mysql/
├─ mysql.conf                # generated by Yerd on every start - don't edit
└─ conf.d/
   ├─ 10-yerd.cnf            # your `yerd service set` overrides - regenerated on every start
   └─ 50-local.cnf           # yours - created once, never rewritten
```

`<state>` is `~/Library/Application Support/io.yerd.Yerd` op macOS en
`~/.local/state/yerd` op Linux. De extensie is `.cnf` voor MySQL/MariaDB,
`.xml` voor ClickHouse, `.yml` voor Elasticsearch en `.conf` voor PostgreSQL en
Redis, omdat het include-directief van MySQL alleen `*.cnf` leest.

De gegenereerde config eindigt met de eigen native include van de engine: `!includedir` voor
MySQL/MariaDB, `include_dir` voor PostgreSQL, en, omdat Redis/Valkey geen
mapvariant heeft, twee expliciete `include`-regels die beide bestanden op volgorde noemen. Elk
daarvan leest zijn bestanden als laatste en in naamvolgorde, en daar komt de
voorrang vandaan. ClickHouse heeft geen include-regel nodig: het voegt zelf elke
`conf.d/*.xml` naast zijn config samen, in naamvolgorde. Elasticsearch heeft
helemaal geen include-directief, dus Yerd kopieert beide bestanden naar de
`elasticsearch.yml` die het genereert, na zijn eigen instellingen (zie
[Elasticsearch](#elasticsearch-overrides)).

**Voorrang:** `50-local` gaat voor `10-yerd`, en dat gaat weer voor de eigen standaardwaarden van Yerd.
Elasticsearch is de uitzondering: het weigert te starten als een instelling twee keer
voorkomt, dus een instelling hoort in maar één van de twee bestanden (zie
[Elasticsearch](#elasticsearch-overrides)).

::: info Welke engines dit ondersteunen
`mysql`, `mariadb`, `postgres`, `redis`, `clickhouse` en `elasticsearch`
(ClickHouse accepteert alleen serverinstellingen op het hoogste niveau; zie
[ClickHouse](#clickhouse-overrides); voor Elasticsearch, zie
[Elasticsearch](#elasticsearch-overrides)).
Meilisearch, MongoDB en S3 (versitygw) halen hun instellingen uit opdrachtregelflags en omgevingsvariabelen
in plaats van uit een configbestand, dus die weigeren met `does not support configuration overrides` (hetzelfde geldt voor
app-servers per site zoals Reverb). In de desktop-app verschijnt de kaart **Config-overrides**
voor hen simpelweg niet.
:::

### Een override instellen {#setting-an-override}

Het gebruikelijke geval: de instellingen overnemen van de MySQL-productieserver waar je app
echt tegen draait:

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

`yerd service unset mysql sql_mode` haalt er weer een weg. Elke override wordt opgeslagen in
`yerd.toml` (zodat hij een herstart, een upgrade en een `change-version` overleeft) en
bij elke start naar `10-yerd.cnf` geschreven. De desktop-app biedt hetzelfde
in de kaart **Config-overrides** in de inspector van een service.

::: warning Herstart om toe te passen
Een override instellen herstart nooit iets, precies zoals
`yerd service set-port`. De engine pakt hem op bij de volgende start: voer
`yerd service restart <service>` uit wanneer je er klaar voor bent.
:::

### Welk bestand moet ik bewerken? {#which-file-should-i-edit}

| Wat je wilt | Waar het hoort |
|---|---|
| Een directief met een naam en een waarde: `max_connections`, `maxmemory`, `work_mem` | `yerd service set`, dat het in `10-yerd.<ext>` zet |
| Commentaar, gegroepeerde blokken, lange stukken of alles wat je in je eigen opmaak wilt houden | je editor, in `conf.d/50-local.<ext>` |
| De poort, datamap, socket, pid-bestand, het logpad of de loopback-binding | nergens: Yerd beheert deze (gebruik `yerd service set-port` voor de poort) |

`50-local.<ext>` wordt één keer aangemaakt, als stub met alleen commentaar die de regels uitlegt,
en **nooit herschreven**. Het is van jou, dus wat je erin zet overleeft elke
herstart. Het wordt als laatste gelezen, dus het wint ook van alles wat met
`yerd service set` is ingesteld. Verwijder je het, dan maakt Yerd de stub bij de volgende start opnieuw aan.

Directieven die Yerd zelf beheert, worden geweigerd als je ze instelt via
`yerd service set` of de desktop-app, met een hint die de opdracht noemt die ze wél
beheert:

```sh
yerd service set mysql port 3307
# error: port is managed by Yerd: the port is managed with `yerd service set-port <service>`
```

De controle negeert hoofdlettergebruik in elke engine, en het verschil tussen `-` en `_` voor
MySQL/MariaDB, dus `Bind_Address` wordt net zo goed onderschept als `bind-address`. De engines
zelf zijn zo soepel, en een override die erdoor glipt zou de binding aan alleen loopback
kunnen opheffen.

`50-local.<ext>` is een ander verhaal. Yerd herschrijft dat bestand nooit en de
engine leest het rechtstreeks, dus niets kan *weigeren* wat je erin zet: een gereserveerd
directief erin heeft wel degelijk effect. `yerd doctor` is het vangnet en meldt elk
daarvan met het bestand, de regel en dezelfde hint:

```sh
yerd doctor
# ⚠ Service override needs attention
#     …/services/mysql/conf.d/50-local.cnf line 20: bind-address - this directive
#     is managed by Yerd: Yerd pins this service to loopback
```

Voer het uit na handmatig bewerken. Het is een waarschuwing, geen blokkade, dus een directief dat
de loopback-binding opheft, blijft van kracht tot je het verwijdert en herstart.

::: tip Sommige directieven stapelen op in plaats van te vervangen
Voor gewone scalaire directieven wint de laatste. Een paar zijn cumulatief: `plugin-load-add` van MySQL
en `save` / `client-output-buffer-limit` van Redis worden **toegevoegd** aan de
waarde van Yerd in plaats van die te vervangen. En in PostgreSQL komt alles wat met
`ALTER SYSTEM` wordt geschreven in `postgresql.auto.conf` terecht, dat na elke include wordt gelezen
en dus voorrang heeft op beide bestanden. Het stubcommentaar in `50-local.<ext>` herhaalt
die kanttekening voor de engine die je bekijkt.
:::

### Een directief verkeerd invullen {#getting-a-directive-wrong}

Yerd controleert de **vorm** van een naam en waarde: een naam begint met een letter of
`_` en gebruikt alleen letters, cijfers, `.`, `_`, `-`; een waarde bevat geen control-tekens,
`;` of `#`, en blijft onder 512 bytes. De betekenis controleert Yerd niet:
het heeft geen tabel van elk directief van elke engine, dus een goed gevormd
directief dat de engine niet kent, wordt hier geaccepteerd en daar geweigerd.

De meeste engines weigeren helemaal te starten bij een onbekende optie, en melden dat tijdens
het parsen van het bestand. Mislukt een herstart na een override, dan bevat de fout dus het
einde van de eigen log van de engine en het pad van het handmatig te bewerken bestand:

```sh
yerd service restart mysql
# error: mysql crashed repeatedly (last exit: exit status 1)
# last lines of the service log:
# [ERROR] [MY-000067] unknown variable 'max_allowd_packet=256M'
# check ~/Library/Application Support/io.yerd.Yerd/services/mysql/conf.d/50-local.cnf and `yerd service logs mysql`
```

De melding noemt altijd het handmatig te bewerken bestand, omdat Yerd dat niet voor je
kan controleren. Kwam de foute regel juist van `yerd service set`, dan toont
`yerd service overrides mysql` wat er is ingesteld; haal het weg met
`yerd service unset` en herstart opnieuw.

`yerd doctor` leest ook `50-local.<ext>` voor elke engine die overrides ondersteunt en
geeft een waarschuwing per regel die een directief noemt dat Yerd beheert of die helemaal geen
directief is, met het bestand en het regelnummer. Het bewerkt het bestand nooit: dat
is van jou, en daar draait het juist om.

## MongoDB {#mongodb}

De service `mongodb` draait **MongoDB Community Server** op `127.0.0.1:27017`,
met de shell `mongosh` in je PATH.

```sh
yerd service available               # MongoDB's current patch of each release line
yerd service install mongodb 8.0.38  # download, verify, install and start
mongosh                              # connects to Yerd's instance
```

::: info Licentie: SSPL, gedownload bij MongoDB
MongoDB Community Server valt onder de licentie van MongoDB, Inc., de
[Server Side Public License (SSPL)](https://www.mongodb.com/legal/licensing/server-side-public-license).
Yerd host en herdistribueert er niets van: elke installatie downloadt de
officiële, ongewijzigde archieven van MongoDB rechtstreeks van de servers van MongoDB
(`fastdl.mongodb.org` voor de server, `downloads.mongodb.com` voor `mongosh`),
via de instellingen voor de [uitgaande proxy](./corporate-networks) van Yerd, en controleert elk
archief tegen de SHA-256 die MongoDB publiceert voordat het wordt uitgepakt. Als de nieuwste
`mongosh` die controle niet doorstaat (de feed van MongoDB heeft eerder een verkeerde digest voor een nieuwe
release vermeld), probeert Yerd tot twee oudere `mongosh`-releases in plaats van
de controle over te slaan; een serverarchief dat de controle niet doorstaat, stopt de installatie. Een melding van één regel
zegt dit wanneer je MongoDB installeert: de CLI toont hem bij `install`,
`change-version` en `add`, de desktop-app toont hem in de dialoog **Service toevoegen**,
en `yerd init` voegt hem toe aan de uitvoer van het toepassen.
:::

<ThemedImage light="/images/services-add-mongodb-light.webp" dark="/images/services-add-mongodb-dark.webp" alt="De dialoog Service toevoegen met MongoDB gekozen, versie 8.0.38, poort 27017, Starten met Yerd aan en de SSPL-licentiemelding eronder" />

### Versies {#versions}

De versielijst komt uit de downloadfeed van MongoDB, die alleen de
**huidige patch van elke releaselijn** vermeldt (bijvoorbeeld `8.0.38`, `7.0.48`). Zodra
MongoDB `8.0.39` uitbrengt, kan `8.0.38` niet meer nieuw worden geïnstalleerd. Een kopie die
je al hebt blijft draaien, en voldoet nog steeds aan een vastgezette versie in `.yerd.toml` die erbij
past, omdat geïnstalleerde versies vóór de feed worden gecontroleerd. In de CLI nemen
`install`, `change-version` en `add` een exacte versie uit
`yerd service available`; een prefix zoals `8` wordt daar niet opgelost. Zet in
[`.yerd.toml`](./project-file) in plaats daarvan een prefix vast:

```toml
[services]
mongodb = "8"   # or "8.0"
```

Als er niets passends geïnstalleerd is, wordt dit de nieuwste passende versie
die de feed aanbiedt. Releaselijnen zonder build voor jouw platform worden weggelaten (zo heeft
MongoDB 6.0 geen macOS-build in de feed).

### Welke build Yerd kiest {#which-build-yerd-picks}

- **macOS**: de `arm64`- of `x86_64`-build voor jouw Mac.
- **Linux**: Yerd leest `/etc/os-release` en gebruikt de build van MongoDB voor jouw
  distributie en release als de feed die heeft: Ubuntu, Debian, RHEL en de
  rebuilds daarvan (CentOS, Rocky, AlmaLinux, Oracle Linux), Amazon Linux en SUSE.
  Voor hosts uit de RHEL-familie kiest Yerd de dichtstbijzijnde `rhel`-build die niet nieuwer is dan
  je minor release. Als elke `rhel`-build voor je major nieuwer is dan je
  minor (bijvoorbeeld alleen `rhel93` op een RHEL 9.1-host), neemt het de laagste
  voor die major, die mogelijk nieuwere systeembibliotheken verwacht dan je hebt. Op Ubuntu 22.04 of later en Debian 12 of later zonder
  eigen build, op afgeleiden zoals Linux Mint, en op elke andere
  distributie (Arch, Fedora, ...) valt het terug op de **Ubuntu 22.04-build**,
  of de oudste nieuwere Ubuntu-build die de releaselijn aanbiedt.
- **Geen terugval**: RHEL en de rebuilds daarvan, Amazon Linux, SUSE, Ubuntu vóór
  22.04 en Debian vóór 12 krijgen nooit de Ubuntu-build, omdat die een nieuwere
  glibc en OpenSSL 3 nodig heeft dan zij meeleveren. Een releaselijn die MongoDB niet voor
  jouw release bouwt, wordt gewoon niet aangeboden.

::: warning De Ubuntu-terugval heeft OpenSSL 3 en libcurl nodig
De Linux-builds van MongoDB linken tegen de OpenSSL en libcurl van het systeem. De
Ubuntu-terugval heeft **OpenSSL 3** (`libssl.so.3`) en **libcurl** geïnstalleerd nodig.
Ontbreken die, dan slaagt de installatie maar start `mongod` niet, en
toont `yerd service logs mongodb` de loaderfout.
:::

De eigen hardware-eisen van MongoDB gelden ook: MongoDB 5.0 en later hebben een CPU
met AVX nodig op x86_64, en ARMv8.2-A op aarch64 (een Raspberry Pi 4 kan het niet draaien).

Op Linux is de shell de zelfstandige `mongosh`-build, dus die draait met welke
serverbuild er ook is gekozen.

### Data en versiewijzigingen {#data-and-version-changes}

Data staat in één map per releaselijn (`data-8.0`, `data-8.2`,
`data-7.0`, ... onder `<data>/services/mongodb/`), omdat een datamap van MongoDB
aan de releaselijn vastzit. Overschakelen naar een andere releaselijn, nieuwer
of ouder, gebruikt de eigen datamap van die lijn, die leeg is tenzij je die lijn
eerder hebt gedraaid; de data van de oude lijn blijft op schijf staan en komt terug als je naar die lijn terugschakelt, en zowel de CLI als de
desktop-app meldt dat wanneer je overschakelt. Yerd migreert geen data tussen
releaselijnen en raakt `featureCompatibilityVersion` niet aan; gebruik `mongodump` en
`mongorestore` (MongoDB Database Tools, apart te installeren) om data
mee te nemen. Een nieuwere patch van dezelfde lijn behoudt de data.

`yerd service uninstall mongodb <version>` behoudt de datamap;
`--purge` verwijdert de datamap van die releaselijn, tenzij een andere geïnstalleerde
versie van dezelfde releaselijn die nog gebruikt. In dat geval wordt de purge
geweigerd en wordt er niets verwijderd.

MongoDB heeft geen SQL-databases, dus de `yerd db`-opdrachten en de kaart
**Databases** van de desktop-app gelden er niet voor: MongoDB maakt een database aan de eerste keer
dat je ernaar schrijft. Er is geen authenticatie; `mongod` bindt alleen aan `127.0.0.1`,
net als elke andere engine.

### Laravel-app verbinden {#connect-a-laravel-app-1}

Laravel praat met MongoDB via het pakket
[`mongodb/laravel-mongodb`](https://www.mongodb.com/docs/drivers/php/laravel-mongodb/),
dat de PHP-extensie `mongodb` nodig heeft. Yerd levert die
extensie niet mee: bouw of installeer `mongodb.so` (bijvoorbeeld met PECL) en laad hem
in een PHP-versie met [`yerd php ext add`](./php-versions#custom-extensions):

```sh
yerd php ext add 8.4 /path/to/mongodb.so
composer require mongodb/laravel-mongodb
```

De standaard `config/database.php` van Laravel heeft geen `mongodb`-verbinding, dus voeg
er een toe die de twee variabelen hieronder leest:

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

Wijs Laravel daarna naar de instantie van Yerd (de kaart **Verbinden** in de desktop-app toont
dit blok met jouw poort):

```ini
DB_CONNECTION=mongodb
MONGODB_URI=mongodb://127.0.0.1:27017
MONGODB_DATABASE=your_database
```

<ThemedImage light="/images/services-mongodb-light.webp" dark="/images/services-mongodb-dark.webp" alt="MongoDB 8.0.38 geselecteerd op de pagina Services, de inspector met het adres 127.0.0.1:27017 en de kaart Verbinden met het .env-blok voor laravel-mongodb" />

## ClickHouse {#clickhouse}

De service `clickhouse` draait de **ClickHouse**-server, een kolomgeoriënteerde
database voor analytics, op `127.0.0.1`: de HTTP-interface op poort `8123` en
het native protocol op poort `9000`. De installatie zet `clickhouse-client` in je
PATH.

```sh
yerd service available                     # every LTS line plus the newest stable line
yerd service install clickhouse 26.8.78.4  # download, verify, install and start
clickhouse-client --query 'SELECT version()'
```

::: info Gedownload uit de GitHub-releases van ClickHouse
Yerd host niets voor ClickHouse. Elke installatie downloadt de officiële,
ongewijzigde build van ClickHouse rechtstreeks uit de GitHub-releases (`api.github.com`
voor de releaselijst, `github.com` en `release-assets.githubusercontent.com`
voor de download), via de instellingen voor de [uitgaande proxy](./corporate-networks)
van Yerd, en controleert hem tegen de SHA-256-digest die GitHub ervoor publiceert
voordat hij wordt geïnstalleerd. Een build die de controle niet doorstaat, stopt de installatie.
:::

### Versies {#clickhouse-versions}

De versielijst biedt **elke LTS-releaselijn plus de nieuwste stabiele lijn**
aan, elk op de nieuwste patch (bijvoorbeeld `26.3` en `26.8` LTS en `26.12`
stabiel). Yerd leest hem uit de eerste pagina van de GitHub-releases van
ClickHouse en cachet hem 15 minuten. GitHub staat 60 niet-geauthenticeerde
requests per uur toe vanaf één netwerk; zijn die op, dan blijft Yerd de laatst
gecachete lijst tonen, ook als die ouder is dan 15 minuten, en meldt het de
limiet alleen als het geen gecachete lijst heeft. De eerste pagina beslaat
ongeveer de releases van de laatste paar weken, dus een lijn zonder nieuwe patch
in die tijd valt uit de lijst tot de volgende patch. Een versie die je al hebt
blijft draaien, en de data ervan blijft onaangeroerd.

In de CLI nemen `install`, `change-version` en `add` een exacte versie uit
`yerd service available`. Zet in [`.yerd.toml`](./project-file) in plaats daarvan
een releaselijn vast:

```toml
[services]
clickhouse = "26.8"
```

Elke geïnstalleerde versie neemt ongeveer **770 MB** in beslag op macOS en **550 MB** op Linux.
Op macOS pakt de gedownloade binary zichzelf uit de eerste keer dat hij draait, dus Yerd
draait hem één keer tijdens de installatie, en de installatie heeft dan kort ongeveer
**1,7 GB** nodig.

### Poorten {#clickhouse-ports}

ClickHouse luistert op twee loopback-poorten, en elk is een eigen instelling:

- **HTTP** (`8123`): de poort van de service, te wijzigen met
  `yerd service set-port clickhouse <port>`. Laravel-apps en de meeste HTTP-clientbibliotheken
  gebruiken deze.
- **Native** (`9000`): de poort die `clickhouse-client` en de `yerd db`-opdrachten
  gebruiken, te wijzigen met `yerd service set-port clickhouse <port> --native`. Hij wordt
  opgeslagen als `secondary_port` in het
  [configbestand](../reference/configuration#services-id).

Als je ClickHouse toevoegt en `9000` al bezet is, kiest Yerd in plaats daarvan de eerstvolgende vrije
poort, net als voor de HTTP-poort. In de desktop-app toont **Wijzigen** bij het adres
beide. Zoals bij elke poortwijziging wordt een nieuwe poort toegepast bij de volgende start.
`yerd services` toont beide poorten als `8123/9000`. De MySQL- en
PostgreSQL-wire-protocolpoorten van ClickHouse worden nooit geopend.

### Data en versiewijzigingen {#clickhouse-data}

Data staat in één map per releaselijn (`data-26.3`, `data-26.8`, ...
onder `<data>/services/clickhouse/`). Overschakelen naar een andere releaselijn, nieuwer
of ouder, gebruikt de eigen datamap van die lijn, die leeg is tenzij je die lijn
eerder hebt gedraaid; de data van de oude lijn blijft op schijf staan en komt terug als je
naar die lijn terugschakelt. Yerd migreert geen data tussen releaselijnen. Een nieuwere
patch van dezelfde lijn behoudt de data.

`yerd service uninstall clickhouse <version>` behoudt de datamap;
`--purge` verwijdert de datamap van die releaselijn.

### Geheugen {#clickhouse-memory}

ClickHouse stemt zichzelf standaard af op een server, dus Yerd begrenst het voor een laptop:

| Instelling | Standaard van Yerd |
|---|---|
| `max_server_memory_usage` | 2 GiB (`2147483648`) |
| `mark_cache_size` | 256 MiB (`268435456`) |
| `index_mark_cache_size` | 64 MiB (`67108864`) |
| `uncompressed_cache_size` | 16 MiB (`16777216`) |

Wil je het meer ruimte geven, stel dan een waarde in bytes in en herstart:

```sh
yerd service set clickhouse max_server_memory_usage 4294967296
yerd service restart clickhouse
```

### Configuratie-overrides {#clickhouse-overrides}

ClickHouse accepteert [configuratie-overrides](#service-configuration-overrides)
als XML: `yerd service set` schrijft naar `conf.d/10-yerd.xml`, en je eigen
handmatige aanpassingen horen in `conf.d/50-local.xml`. ClickHouse voegt beide zelf samen, in die
volgorde, na de config van Yerd.

`yerd service set` accepteert **alleen serverinstellingen op het hoogste niveau**, elk geschreven als
één element `<name>value</name>`. Een naam met een punt wordt geweigerd: `logger.level` (en
alles anders onder `logger`) omdat Yerd de log beheert, en elke andere, zoals
`merge_tree.parts_to_throw_insert`, met een hint om hem in plaats daarvan als geneste XML in
`50-local.xml` te zetten:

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

Query- en gebruikersinstellingen (`max_memory_usage`, `max_threads`, ...) horen
onder `<profiles><default>` in `50-local.xml`, zoals hierboven: op het hoogste niveau ingesteld,
weigert ClickHouse ermee te starten.

Yerd beheert deze namen op het hoogste niveau, dus `yerd service set` weigert ze en
`yerd doctor` waarschuwt als `50-local.xml` er een instelt: `http_port`, `tcp_port`,
`https_port`, `tcp_port_secure`, `mysql_port`, `postgresql_port`,
`interserver_http_port`, `interserver_https_port`, `grpc_port`, `prometheus`,
`keeper_server`, `listen_host`, `interserver_listen_host`, `path`, `tmp_path`,
`user_files_path`, `format_schema_path`, `logger`, `users`, `users_config`,
`user_directories`, `include_from` en `backups`. `yerd doctor` waarschuwt ook als
de nesting in `50-local.xml` niet klopt.

### Databases en back-ups {#clickhouse-databases}

ClickHouse heeft geen gebruiker of wachtwoord om in te stellen: de instantie van Yerd heeft de gebruiker
`default` met een leeg wachtwoord, alleen bereikbaar vanaf `127.0.0.1`.

::: warning Alles op deze machine kan er query's op uitvoeren
De HTTP-poort (`8123`) is gebonden aan `127.0.0.1` en de gebruiker `default`
heeft geen wachtwoord, dus elk lokaal proces kan er query's op uitvoeren. Een
webpagina die in je browser openstaat kan er ook verzoeken naartoe sturen, omdat
ClickHouse SQL accepteert in de body van een gewone POST. Laad geen
productiedata of geheimen die je niet kwijt wilt raken, en houd ClickHouse
gestopt als je het niet gebruikt.
:::

De [`yerd db`](../reference/cli/db)-opdrachten en de kaart **Databases** van de
desktop-app tonen, maken en verwijderen ClickHouse-databases. `system`,
`information_schema` en `INFORMATION_SCHEMA` zijn verborgen. `default` wordt
getoond, maar kan niet worden verwijderd of overschreven met een restore (je
kunt er wel een snapshot of back-up van maken). Namen die eindigen op
`__yerd_old` zijn gereserveerd voor restores en worden geweigerd bij aanmaken en
restoren; een achtergebleven `<name>__yerd_old` van een onderbroken restore
wordt getoond zoals elke andere database en kan gewoon worden verwijderd.

Snapshots, back-ups naar een bestand en herstellen uit een bestand gebruiken de eigen
`BACKUP` en `RESTORE` van ClickHouse, dus het zijn `.zip`-archieven in plaats van SQL-dumps:

```sh
yerd db snapshot create clickhouse app before-upgrade
yerd db backup clickhouse app ./app.zip
yerd db restore clickhouse app2 ./app.zip   # any Yerd archive restores under any name
```

Een restore vervangt de database nadat er een snapshot van de huidige staat is
bewaard, net als bij de SQL-engines. Yerd hernoemt de bestaande database naar
`<name>__yerd_old`, zet het archief terug onder de echte naam en verwijdert
daarna de oude kopie. Weigert ClickHouse het archief of mislukt de restore, dan
verwijdert Yerd de halve kopie en krijgt de oude database haar naam terug.
Mislukt dat terughernoemen (bijvoorbeeld omdat er weer een database met de naam
`<name>` bestaat), dan blijft de oude database staan als `<name>__yerd_old` en
noemt de foutmelding hem. Een restore weigert een bestaande `<name>` te
hergebruiken, dus een database die al onder die naam bestaat wanneer de restore
hem aanmaakt, blijft ongemoeid; maar een database die een andere client net
tussen een mislukte restore en het opruimen door Yerd aanmaakt, kan nog steeds
worden verwijderd, dus maak `<name>` niet aan terwijl hij wordt teruggezet. Een
snapshot-restore (vanuit de desktop-app of met `yerd db snapshot restore`)
draait als job, en als het verwijderen van `<name>__yerd_old` mislukt,
waarschuwt het joblog. Een restore uit een bestand (**Herstellen uit bestand…**
in de desktop-app of `yerd db restore`) heeft geen joblog: die meldt toch succes
en de fout staat alleen in het daemonlog, dus controleer na een restore uit een
bestand in de databaselijst (of met `yerd db list`) of er een `<name>__yerd_old`
is achtergebleven. Bestaat er al een `<name>__yerd_old` (een geannuleerde
restore noemt hem in zijn waarschuwing), dan wordt de volgende restore van
`<name>` geweigerd voordat er een snapshot wordt bewaard; maak met
`yerd db backup` een back-up als je de data nodig hebt en verwijder hem daarna
met `yerd db drop` voordat je het opnieuw probeert. Een database waarvan de
engine niet hernoemd kan worden (zoals `Memory`) kan niet worden overschreven
met een restore, en er verandert niets. Een restore accepteert alleen
`.zip`-archieven die door Yerds eigen ClickHouse-back-up of -snapshot zijn
gemaakt: elke andere zip, zoals een ClickHouse-`BACKUP` die buiten Yerd is
gemaakt, wordt geweigerd voordat de database wordt aangeraakt. Er is geen
`.sql`-import (`yerd db import` weigert ClickHouse), en
[Adminer](./tooling#adminer) opent geen ClickHouse-databases.

### Laravel-app verbinden {#clickhouse-laravel}

Laravel heeft geen ingebouwde ClickHouse-driver, dus je praat ermee via een
ClickHouse-clientpakket naar keuze. De kaart **Verbinden** van de desktop-app
toont een generiek blok voor de HTTP-interface, met de database die je kiest:

```ini
CLICKHOUSE_HOST=127.0.0.1
CLICKHOUSE_PORT=8123
CLICKHOUSE_USERNAME=default
CLICKHOUSE_PASSWORD=
CLICKHOUSE_DATABASE=default
```

Kijk in de documentatie van je pakket welke variabelen het leest.

## Elasticsearch {#elasticsearch}

De service `elasticsearch` draait **Elasticsearch** als cluster met één node op
`127.0.0.1:9200`. Maak verbinding met een willekeurige Elasticsearch-client op
`http://127.0.0.1:9200`. Yerd installeert geen Laravel Scout-driver of PHP-client
voor je, en Elasticsearch heeft geen opdrachtregelclient om in je PATH te zetten.

```sh
yerd service available                        # the newest 9.x and the newest 8.19.x
yerd service install elasticsearch 9.6.0      # download, verify, install and start
curl -s http://127.0.0.1:9200/                # the node answers with its version
```

::: info Licentie: Elastic License 2.0, gedownload bij Elastic
Elasticsearch valt onder de licentie van Elasticsearch B.V., de
[Elastic License 2.0](https://www.elastic.co/licensing/elastic-license).
Yerd host en herdistribueert er niets van: elke installatie downloadt de
officiële, ongewijzigde tarball van Elastic rechtstreeks van de servers van Elastic
(`artifacts-api.elastic.co` voor de versielijst, `artifacts.elastic.co` voor
de download), via de instellingen voor de [uitgaande proxy](./corporate-networks) van Yerd,
en controleert hem tegen de SHA-512 die Elastic ernaast publiceert voordat hij wordt
uitgepakt. Een tarball die de controle niet doorstaat, stopt de installatie. Een melding
van één regel zegt dit wanneer je Elasticsearch installeert: de CLI toont hem bij `install`,
`change-version`, `update` en `add`, de desktop-app toont hem in de dialoog **Service
toevoegen**, en `yerd init` voegt hem toe aan de uitvoer van het toepassen.
:::

### Versies {#elasticsearch-versions}

De versielijst biedt **de nieuwste gepubliceerde 9.x en de nieuwste gepubliceerde
8.19.x** aan. Yerd leest de versielijst van Elastic en controleert of de download van
elke kandidaat echt voor jouw platform is gepubliceerd voordat hij wordt aangeboden, dus een
versie die Elastic heeft aangekondigd maar nog niet heeft geüpload, wordt overgeslagen ten
gunste van de versie daarvoor. Elastic publiceert alleen builds voor **macOS op Apple silicon**
en **Linux op x86_64 en arm64**; het is gestopt met builds voor Intel-Macs, dus
Elasticsearch kan daar niet op worden geïnstalleerd.

In de CLI nemen `install`, `change-version` en `add` een exacte versie uit
`yerd service available`. Zet in [`.yerd.toml`](./project-file) in plaats daarvan een major
of de 8.19-lijn vast:

```toml
[services]
elasticsearch = "9"   # or "8.19"
```

De download is ongeveer **500-850 MB**, afhankelijk van de versie en het platform,
elke geïnstalleerde versie neemt ongeveer **950 MB** in beslag, en de installatie heeft kort
ongeveer **1,8 GB** vrij nodig terwijl de tarball en de uitgepakte kopie allebei bestaan.

### Beveiliging {#elasticsearch-security}

::: danger Beveiliging staat uit
Yerd draait Elasticsearch met de beveiligingsfuncties uitgeschakeld: gewone HTTP, geen
wachtwoord en geen TLS, alleen gebonden aan `127.0.0.1`. Elk programma dat op deze
machine draait, kan elke index lezen en wijzigen. Forward of open poort `9200` (of de transportpoort) nooit naar een netwerk, en
laad er geen productiedata of geheimen in.
:::

Beveiliging weer aanzetten wordt niet ondersteund: `yerd service set` weigert elke
`xpack.security.`-instelling, en `yerd doctor` waarschuwt als `50-local.yml` er een instelt.

### Geheugen {#elasticsearch-memory}

Elasticsearch stelt zijn JVM-heap standaard in op de helft van het geheugen van de machine, dus
Yerd begrenst hem op **1 GiB** (`-Xms1g` en `-Xmx1g`), wat neerkomt op ongeveer
**1,5 GB** geheugengebruik. Machine learning staat uit, dus er starten geen extra ML-processen,
en de GeoIP-databasedownloader ook, dus Elasticsearch maakt zelf geen uitgaande
verbindingen.

Wil je het meer heap geven, zet dan je eigen bestand naast dat van Yerd in de map
`jvm.options.d/` van de configmap van Yerd (`<state>/services/elasticsearch/config/jvm.options.d/`,
met `<state>` zoals in [Configuratie-overrides voor services](#service-configuration-overrides)),
bijvoorbeeld `50-local.options`:

```text
-Xms2g
-Xmx2g
```

Elasticsearch leest de bestanden daar in naamvolgorde en het latere bestand wint, dus
`50-local.options` gaat voor `10-yerd-heap.options` van Yerd. Herstart om het toe te passen:
`yerd service restart elasticsearch`. Yerd herschrijft bij elke start alleen zijn eigen
bestand en raakt het jouwe nooit aan. Heap-instellingen uit `ES_JAVA_OPTS` in de
omgeving worden genegeerd.

### Data en versiewijzigingen {#elasticsearch-data}

Data staat in één map per majorversie (`data-8` en `data-9` onder
`<data>/services/elasticsearch/`). Een nieuwere 9.x-patch of -minor, zoals 9.5 naar
9.6, behoudt de data: `yerd service update elasticsearch` biedt hem aan. Overschakelen
tussen 8.19 en 9.x gebruikt de eigen datamap van de andere major, die leeg is
tenzij je die major eerder hebt gedraaid; de indices van de oude major blijven op schijf staan en
komen terug als je terugschakelt, en de desktop-app meldt dit wanneer je overschakelt.
Elasticsearch weigert data te openen die door een nieuwere versie is geschreven, dus Yerd
weigert over te stappen naar een oudere versie van dezelfde major (bijvoorbeeld 9.6.0 naar
9.5.9), nog voordat er iets wordt gestopt of geïnstalleerd: installeer een nieuwere patch van
die major, of schakel in plaats daarvan over naar de andere major.

De eigen logs en tijdelijke bestanden van de node staan naast zijn config in de state-map,
nooit in de installatie, en `yerd service logs elasticsearch`
toont de nodelog. `yerd service uninstall elasticsearch <version>` behoudt de
datamap; `--purge` verwijdert de datamap van die major, en een purge van
de laatst geïnstalleerde versie verwijdert ook de configmap (met de
keystore) en de logs.

### Configuratie-overrides {#elasticsearch-overrides}

Elasticsearch accepteert [configuratie-overrides](#service-configuration-overrides)
als `elasticsearch.yml`-instellingen. Om bijvoorbeeld te voorkomen dat Elasticsearch
indices alleen-lezen maakt als de schijf van je laptop bijna vol is:

```sh
yerd service set elasticsearch cluster.routing.allocation.disk.threshold_enabled false
yerd service restart elasticsearch
```

`yerd service set` schrijft naar `conf.d/10-yerd.yml`, één `name: "value"`-regel
per instelling, en je eigen handmatige aanpassingen horen in `conf.d/50-local.yml`, waar geneste
YAML-blokken ook werken. Elasticsearch heeft geen include-directief, dus bij elke start
kopieert Yerd beide bestanden naar de `elasticsearch.yml` die het genereert, na zijn eigen
instellingen. Elke instelling mag maar één keer voorkomen in de instellingen van Yerd,
`yerd service set` en `50-local.yml` samen: Elasticsearch weigert te starten bij een
dubbele sleutel, en de servicelog zegt welke. `50-local.yml` overschrijft dus geen
`yerd service set`-waarde zoals bij de andere engines: om een instelling naar `50-local.yml`
te verplaatsen, verwijder je die eerst met `yerd service unset elasticsearch <name>` (of in de
kaart **Config-overrides** van de desktop-app).

Yerd beheert deze instellingen, dus `yerd service set` weigert ze en
`yerd doctor` waarschuwt als `50-local.yml` er een instelt: `cluster.name`, `node.name`,
`path.data`, `path.logs`, `network.host`, `network.bind_host`,
`network.publish_host`, `http.host`, `http.bind_host`, `http.publish_host`,
`transport.host`, `transport.bind_host`, `transport.publish_host`,
`http.port`, `transport.port`, `discovery.type`, `discovery.seed_hosts`,
`cluster.initial_master_nodes`, `xpack.ml.enabled`,
`ingest.geoip.downloader.enabled`, elke instelling onder `xpack.security.` en
`transport.profiles.`, en de lijstitemvormen van deze namen, zoals
`http.bind_host.0`.
`yerd doctor` leest `50-local.yml` regel voor regel en controleert geen instellingen
die als geneste YAML-blokken zijn geschreven.

## PostgreSQL: basis- en PostGIS-builds (`full`) {#postgresql-base-and-postgis-full-builds}

PostgreSQL komt in **twee varianten**, en welke je installeert kies je met het
versielabel. `full` is de PostGIS-variant, die als label `<version>-full`
aan de versie wordt toegevoegd:

| Label | Wat je krijgt | Gecomprimeerde grootte | Licentie |
|---|---|---|---|
| `17` | De slanke basisbuild. | ≈ 6,5 MB | 100% PostgreSQL License (permissief) |
| `17-full` | De basis plus **PostGIS** en de bijbehorende geospatiale stack. | ≈ 60-64 MB | Met GPL-verplichtingen (zie hieronder) |

```sh
yerd service install postgres 17        # lean base
yerd service install postgres 17-full   # PostGIS build
```

Beide verschijnen als aparte installeerbare versies in `yerd service available` en in
de versiekiezer van de desktop-app. De build wordt per installatie één keer gedownload en
gecachet.

### Wat elke build meelevert {#what-each-build-bundles}

Beide builds leveren de standaard contrib-extensies mee (`pg_stat_statements`,
`pg_trgm`, `citext`, `unaccent`, `hstore`, `ltree`, `btree_gin`, `btree_gist`,
`fuzzystrmatch`, `tablefunc`, `intarray`, `cube`, `earthdistance`,
`postgres_fdw`, `dblink`, `pageinspect`, `amcheck`, `pgstattuple`,
`pg_buffercache`) plus **`pgvector`** (Linux en macOS).

De **`full`**-build voegt daar de geospatiale en cryptostack aan toe:

- **PostGIS** met raster en topologie: `postgis`, `postgis_raster`,
  `postgis_topology`, `postgis_tiger_geocoder`, `address_standardizer`.
- `pgcrypto`, `uuid-ossp`, `sslinfo` en `xml2`.

### Basis en `full` delen één datamap: wissel vrij tussen beide {#base-and-full-share-one-datadir-switch-between-them-freely}

`17` en `17-full` zijn aparte *installaties*, maar **delen één datamap**
(datamappen van Postgres zijn gekoppeld aan de majorversie, en de `full`-variant hoort bij
dezelfde major). Je kunt dus de basisbuild installeren, databases aanmaken en daarna overschakelen
met `yerd service change-version postgres 17-full` (of terug) **zonder je
data te verliezen**: de databases gaan mee bij het wisselen.

Eén kanttekening: PostGIS-objecten die je onder `full` hebt aangemaakt, hebben de PostGIS-`.so` nodig om
*gebruikt* te worden. De basisbuild start nog steeds met de gedeelde datamap en je gewone
tabellen zijn in orde, maar queries die PostGIS-types of -functies raken, werken alleen zolang
`full` draait. Schakel `full` dus in voordat je PostGIS gaat gebruiken.

Omdat beide varianten de datamap delen, wordt `yerd service uninstall postgres <label>
--purge` geweigerd zolang de andere variant (of een andere versie van die major)
nog geïnstalleerd is, zodat de databases ervan nooit onder die variant vandaan worden verwijderd. Verwijder eerst
de andere, of verwijder zonder `--purge` om de data te behouden.

::: warning `full` heeft GPL-verplichtingen
De basisbuild blijft **100% PostgreSQL License** (permissief). De `full`-build
bevat GPL/LGPL-componenten: **PostGIS** is GPLv2 en **GEOS** is LGPL-2.1 (PROJ,
GDAL, json-c en protobuf-c zijn permissief). Installeer `full` alleen als die
licenties bij je project passen. De licentietekst van elk component zit in de gedownloade
tarball (`LICENSE-postgis`, `LICENSE-geos`, `LICENSE-proj`, `LICENSE-gdal` en
andere).
:::

Back-up en herstel zijn ongewijzigd: beide builds leveren dezelfde tools `pg_dump` /
`pg_restore` / `psql` mee, dus [`yerd db backup` / `restore`](../reference/cli/db)
werken precies hetzelfde. Een dump die PostGIS-objecten gebruikt, kan alleen worden hersteld in een `full`-doel,
omdat die objecten de PostGIS-`.so` nodig hebben.

## Windows en de licentie van Redis {#windows-and-redis-licensing}

[Ondersteuning voor services op Windows staat nog op de roadmap](/developer/cross-platform),
samen met de rest van het werk aan het Windows-platform. Op macOS en Linux draait elke
engine nu al (mits er een gepubliceerde build voor je architectuur is).

## Zie ook {#see-also}

- [CLI-referentie voor services](../reference/cli/services), [CLI-referentie voor databases](../reference/cli/db) en [CLI-referentie voor S3](../reference/cli/s3)
- [PHP-versies](./php-versions): het supervisiemodel dat services delen
- [Configuratiereferentie](../reference/configuration): de tabellen `[services.<id>]`
- [yerd-services](/developer/crates/yerd-services) en [yerd-supervise](/developer/crates/yerd-supervise): de crates hierachter
