# Services {#services}

Yerd installeert en bewaakt lokale engines voor databases, cache, zoeken en S3-opslag
als native processen per gebruiker, zonder Docker. Elke service heeft een korte `id`:
`redis`, `mysql`, `mariadb`, `postgres`, `mongodb`, `clickhouse`, `meilisearch`, `elasticsearch`, `versitygw`, of per site
`reverb:<site>` (zie [Instanties](#instances)). De [gids Services en
databases](../../guide/services) behandelt het model uitgebreid; deze pagina is de
commandoreferentie. Voor het aanmaken en beheren van de databases *in* een SQL-engine, zie
[Databases](./db); voor de buckets in S3-opslag, zie [S3-opslag](./s3).

::: info Redis is Valkey
De `redis`-plek wordt ingevuld door **Valkey** (de BSD-gelicentieerde fork die op protocolniveau compatibel is).
Hij wordt getoond als `Redis (Valkey)` en je clients merken er niets van.
:::

## Weergeven {#listing}

| Commando | Beschrijving |
| --- | --- |
| `yerd services` | Toon elke bekende service: geïnstalleerde versie, status (running / stopped / failed), poort (ClickHouse toont zijn HTTP- en native poort als `8123/9000`) en of de service databases host. De kolom `UPDATE` noemt een nieuwere patch van de geïnstalleerde releaselijn als die is gepubliceerd, anders `-`. |
| `yerd service available` | Toon de versies die je voor jouw platform kunt installeren uit de gehoste distributie van Yerd (die van MongoDB komen uit de eigen downloadfeed van MongoDB, die van ClickHouse uit de GitHub-releases, die van Elasticsearch uit de downloads van Elastic), met een markering bij versies die al geïnstalleerd zijn. |

```sh
yerd services             # what's installed and running
yerd service available    # what you could install
```

## Installeren en versies {#installing-versioning}

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd service install <SVC> <VERSION>` | Download en installeer een servicebuild, en start en activeer hem daarna. | `yerd service install redis 8` |
| `yerd service change-version <SVC> <VERSION>` | Zet een geïnstalleerde service over op een andere versie. De datamap blijft behouden, behalve tussen PostgreSQL- en Elasticsearch-majors en releaselijnen van MongoDB en ClickHouse: elke PostgreSQL- of Elasticsearch-major en elke releaselijn van MongoDB of ClickHouse (`8.0`, `26.8`) heeft een eigen map, dus een nieuwe begint leeg en de oude blijft op schijf staan om terug te kunnen schakelen (de CLI toont een melding als een MongoDB-wissel over releaselijnen heen gaat). Engines kunnen geen data openen die door een nieuwere versie is geschreven, dus downgrade MySQL, MariaDB of PostgreSQL niet; Yerd weigert een Elasticsearch-wissel naar een oudere versie van dezelfde major. | `yerd service change-version postgres 16.2` |
| `yerd service update <SVC>` | Zet een geïnstalleerde service over naar de nieuwste patch van zijn releaselijn, met behoud van de data. Hij herstart alleen als hij draaide, en start de nieuwe patch niet, dan wordt de vorige versie hersteld. Het wisselt nooit van releaselijn, en Meilisearch wordt nooit zo bijgewerkt. Updates worden elke 12 uur gecontroleerd en nooit automatisch geïnstalleerd. Zie [Een service bijwerken](../../guide/services#updating-a-service). | `yerd service update redis` |
| `yerd service uninstall <SVC> <VERSION> [--purge]` | Verwijder een geïnstalleerde versie. Voeg `--purge` toe om ook de opgeslagen data van de engine te wissen (destructief); de purge wordt geweigerd, zonder dat er iets verandert, zolang een andere geïnstalleerde versie dezelfde datamap gebruikt. | `yerd service uninstall mysql 8.4 --purge` |

```sh
yerd service install redis 8           # install + start + enable
yerd service change-version redis 8.1  # upgrade in place, keep data
yerd service update redis              # newest patch of the same line, keep data
yerd service uninstall redis 8         # remove binaries, keep data
yerd service uninstall redis 8 --purge # remove binaries AND data
```

::: warning `--purge` wist data
Zonder `--purge` blijft de datamap bij het verwijderen bewaard, zodat een latere herinstallatie
verdergaat waar je was gebleven. Met `--purge` wordt de opgeslagen data van de engine gewist,
en dat kun je niet ongedaan maken. Bij `versitygw` wist `--purge` ook de gegenereerde toegangssleutels,
zodat een herinstallatie nieuwe krijgt. Een purge wordt geweigerd, zonder dat er iets verandert,
zolang een andere geïnstalleerde versie van de service dezelfde datamap
gebruikt; verwijder eerst die versie, of verwijder zonder `--purge`.
Verwijder je de laatste geïnstalleerde versie van een engine, dan verdwijnen ook
de instellingen (poort, autostart, configuratie-overrides), en met `--purge` ook
de logs en configuratiebestanden.
:::

::: info MongoDB komt van MongoDB, onder de SSPL
`mongodb` installeert MongoDB Community Server rechtstreeks van de servers van MongoDB;
Yerd host er zelf niets voor. `install`, `change-version`, `update` en `add --type mongodb`
tonen vóór de download een licentiemelding van één regel over de SSPL op stderr (stderr, zodat
`--json`-uitvoer schoon blijft). Alleen de huidige patch van elke releaselijn
bestaat, en `install`, `change-version` en `add` verwachten een exacte versie uit
`yerd service available` (een voorvoegsel zoals `8` wordt in de CLI niet geresolveerd). Wil je
in een project een releaselijn vastzetten, gebruik dan een `[services]`-tabel in `.yerd.toml` met
`mongodb = "8"`, die resolveert naar de nieuwste overeenkomende versie. De installatie zet ook
`mongosh` op je PATH. Zie
[MongoDB](../../guide/services#mongodb) voor de buildkeuze op Linux en de
systeembibliotheken die nodig zijn.
:::

::: info ClickHouse komt uit de GitHub-releases van ClickHouse
`clickhouse` installeert de officiële, ongewijzigde build van ClickHouse rechtstreeks uit de
GitHub-releases en controleert hem tegen de SHA-256-digest die GitHub publiceert;
Yerd host er zelf niets voor. `yerd service available` biedt elke LTS-lijn plus
de nieuwste stabiele lijn aan, elk op de nieuwste patch, uit een lijst die 15
minuten wordt gecachet (GitHub staat 60 niet-geauthenticeerde requests per uur toe). `install`,
`change-version` en `add` verwachten een exacte versie uit `yerd service available`;
zet in een project een lijn vast met `clickhouse = "26.8"` in `.yerd.toml`. Hij luistert
op HTTP-poort `8123` en native poort `9000` (wijzig de native poort met
`set-port --native`), en de installatie zet `clickhouse-client` op je PATH. Zie
[ClickHouse](../../guide/services#clickhouse) voor de standaardwaarden voor geheugen, overrides en
backups.
:::

::: info Elasticsearch komt van Elastic, onder de Elastic License 2.0
`elasticsearch` installeert de officiële, ongewijzigde tarball van Elastic rechtstreeks van
de servers van Elastic en controleert hem tegen de SHA-512 die Elastic ernaast publiceert;
Yerd host er zelf niets voor. `install`, `change-version`, `update` en
`add --type elasticsearch` tonen vóór de download een licentiemelding van één regel over
de Elastic License 2.0 op stderr. `yerd service available` biedt de nieuwste
gepubliceerde 9.x en 8.19.x aan, alleen voor macOS op Apple silicon en Linux op x86_64 en
arm64 (Elastic publiceert geen Intel-Mac-builds meer voor huidige releases). `install`, `change-version`
en `add` verwachten een exacte versie; zet in een project `elasticsearch = "9"` of
`"8.19"` vast in `.yerd.toml`. Hij luistert op poort `9200` met beveiliging uit (gewone
HTTP, geen wachtwoord), dus stel die poort nooit bloot. Zie
[Elasticsearch](../../guide/services#elasticsearch) voor de heap, de datamappen en
overrides.
:::

::: info PostgreSQL heeft een `full`-variant (PostGIS)
`postgres` publiceert per major twee builds: de slanke basis (`17`) en een PostGIS-build
(`17-full`). Installeer een van beide via het label, bijv.
`yerd service install postgres 17-full`. Het zijn twee aparte installaties die
**één datamap delen** (vastgezet op de numerieke major), dus `change-version`
tussen de twee behoudt je databases; zie
[PostgreSQL: basis- en PostGIS-builds](../../guide/services#postgresql-base-and-postgis-full-builds)
voor de lijsten met extensies, het gedrag van de gedeelde datamap en de GPL-situatie van
`full`.
:::

## Levenscyclus {#lifecycle}

| Commando | Beschrijving |
| --- | --- |
| `yerd service start <SVC>` | Start de service nu. |
| `yerd service stop <SVC>` | Stop de service nu. Automatisch starten blijft ongewijzigd, dus een engine die met Yerd moet starten, komt terug bij de volgende start van de daemon; `yerd service set-autostart <SVC> off` houdt hem uit. |
| `yerd service restart <SVC>` | Herstart de draaiende service. |

```sh
yerd service start postgres
yerd service stop postgres
yerd service restart postgres
```

## Configuratie {#configuration}

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd service set-port <SVC> <PORT> [--native]` | Stel de loopbackpoort in waarop de service luistert. Geldt bij de volgende start/herstart. `--native` stelt de native-protocolpoort van ClickHouse in in plaats van de HTTP-poort; elke andere service weigert het. | `yerd service set-port clickhouse 9100 --native` |
| `yerd service set <SVC> <KEY> <VALUE>` | Stel een vrije configuratiedirective in voor de engine. Geldt bij de volgende start/herstart. | `yerd service set mysql max_allowed_packet 256M` |
| `yerd service unset <SVC> <KEY>` | Verwijder een directive die Yerd overschrijft, zodat de eigen standaard van de engine weer geldt. | `yerd service unset mysql max_allowed_packet` |
| `yerd service overrides <SVC>` | Toon de directives die nu voor een service zijn ingesteld (`no overrides` als er geen zijn). | `yerd service overrides mysql` |
| `yerd service logs <SVC> [--lines <N>]` | Toon het einde van het log van de service. `--lines` is standaard 100. | `yerd service logs mysql --lines 200` |

`set-port`, `set` / `unset` en `set-autostart` werken pas als de engine geïnstalleerd is: bij een engine zonder geïnstalleerde versie worden ze geweigerd met het `yerd service install`-commando dat je moet uitvoeren.

```sh
yerd service set-port redis 6380
yerd service set-port clickhouse 9100 --native  # ClickHouse's native port
yerd service logs mysql              # last 100 lines
yerd service logs mysql --lines 50
```

Standaardpoorten: Redis `6379`, MySQL / MariaDB `3306` (ze delen de poort, dus er kan er
maar één tegelijk op actief zijn), PostgreSQL `5432`, MongoDB `27017`, ClickHouse
`8123` (HTTP) en `9000` (native), Meilisearch `7700`, Elasticsearch `9200`. Als je ClickHouse toevoegt
en `9000` bezet is, kiest Yerd de eerstvolgende vrije poort voor de native poort.

### Configuratie-overrides {#configuration-overrides}

`set` / `unset` / `overrides` beheren vrije directives voor het *eigen*
configuratiebestand van de engine, zoals `yerd php ini` dat doet voor een PHP-versie. Yerd zet ze
in een sidecarbestand dat de engine na de eigen instellingen van Yerd leest, dus een override wint:

```sh
yerd service set mysql max_allowed_packet 256M
yerd service set mysql sql_mode STRICT_TRANS_TABLES,NO_ZERO_DATE
yerd service overrides mysql
#   max_allowed_packet = 256M
#   sql_mode = STRICT_TRANS_TABLES,NO_ZERO_DATE
yerd service unset mysql sql_mode
yerd service restart mysql           # overrides apply on the next start
```

Alleen ondersteund door de engines met een configuratiebestand: `mysql`, `mariadb`, `postgres`,
`redis`, `clickhouse` en `elasticsearch`. ClickHouse accepteert alleen serverinstellingen op het hoogste niveau, dus een
naam met een punt zoals `merge_tree.parts_to_throw_insert` wordt geweigerd met een verwijzing
naar `conf.d/50-local.xml` (zie
[ClickHouse](../../guide/services#clickhouse-overrides)). Elasticsearch accepteert
`elasticsearch.yml`-instellingen, die Yerd kopieert naar de configuratie die het genereert
(zie [Elasticsearch](../../guide/services#elasticsearch-overrides)). Meilisearch, MongoDB en Reverb worden aangestuurd via argv/env, dus die antwoorden met
`does not support configuration overrides`.

Namen en waarden worden aan de clientkant op **vorm gevalideerd** voordat er verbinding wordt gemaakt (en nogmaals
door de daemon), maar niet op betekenis: of de engine een directive accepteert, is
de zaak van de engine, en een foute komt naar boven bij de volgende start van de service.
Directives die Yerd via getypeerde paden beheert, worden geweigerd met een verwijzing naar het
juiste commando: de poort (gebruik `yerd service set-port`), de datamap, de
socket, het pid-bestand, logging (lees die met `yerd service logs`), de
`init-file` voor de bootstrap van MySQL/MariaDB, de loopbackbinding en de eigen
`include`-directives van de engines. De controle is in elk dialect hoofdletterongevoelig, en behandelt `-`/`_` bij
MySQL/MariaDB als gelijk, dus `Bind_Address` wordt net zo goed geweigerd als `bind-address`.

::: warning Herstarten om toe te passen
Net als bij `set-port` herstart het instellen van een override nooit iets. Draai
`yerd service restart <SVC>` als je wilt dat het effect heeft. Weigert de
engine dan te starten, dan bevat de fout het einde van zijn eigen log plus het
pad naar het bestand voor handmatige wijzigingen; zie de
[gids Services en databases](../../guide/services#getting-a-directive-wrong).
:::

Handmatige wijzigingen die Yerd nooit mag aanraken, horen in plaats daarvan in het bestand `conf.d/50-local.<ext>`
van de service, dat één keer wordt aangemaakt en nooit wordt herschreven. `yerd doctor` scant het
en waarschuwt voor gereserveerde of misvormde regels. Zie
[Configuratie-overrides voor services](../../guide/services#service-configuration-overrides)
voor het model met twee bestanden, en de [Configuratiereferentie](../configuration#services-id)
voor hoe overrides worden opgeslagen.

## Instanties {#instances}

De commando's hierboven spreken een service aan via zijn **wire-id**. Voor een engine die altijd maar
één instantie heeft, is de id gewoon het type (`mysql`, `redis`). Types per site,
vandaag Laravel Reverb, kunnen één instantie per site hebben, en hun id bevat de
site: `reverb:blog`.

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd service add --type <TYPE> [--site <SITE>] [--port <PORT>] [--version <VERSION>] [--autostart on\|off]` | Voeg een nieuwe instantie van een servicetype toe. | `yerd service add --type reverb --site blog` |
| `yerd service remove <SVC> [--purge]` | Verwijder een instantie per site. Voeg `--purge` toe om ook de opgeslagen status te wissen. | `yerd service remove reverb:blog` |
| `yerd service set-autostart <SVC> on\|off` | Stel in of de instantie met Yerd meestart. | `yerd service set-autostart redis off` |
| `yerd service set-site <SVC> <SITE>` | Koppel een instantie per site opnieuw aan een andere site. | `yerd service set-site reverb:blog shop` |

```sh
yerd service add --type reverb --site blog     # reverb:blog, on the next free port
yerd service add --type postgres --version 17  # an engine instance, explicit version
yerd service set-autostart reverb:blog on
yerd service set-site reverb:blog shop         # becomes reverb:shop
yerd service remove reverb:blog --purge
```

- `--type` is een type-id (`redis`, `mysql`, `mariadb`, `postgres`, `mongodb`,
  `clickhouse`, `meilisearch`, `elasticsearch`, `versitygw`, `reverb`), geen wire-id.
- `--site` is **verplicht** voor een type per site, en moet een **gekoppelde Laravel**-site
  noemen (een site met een `artisan`-bestand). De instantie draait met de PHP en
  document root van die site, en daarom geldt `--version` er niet voor.
- `--version` is verplicht voor een type met versies: `add` installeert die versie als
  onderdeel van de aanroep.
- `--port` is standaard de volgende vrije loopbackpoort vanaf de standaardpoort van het type.
  Een expliciete poort die al door een andere instantie is gereserveerd, wordt geweigerd.
- `--autostart` heeft per type een standaard: engines starten met Yerd, app-servers per site
  niet.
- `remove` is voor instanties per site. Een *geïnstalleerde versie* van een engine verwijder je met
  [`yerd service uninstall`](#installing-versioning).

## Zie ook {#see-also}

- [Gids Services en databases](../../guide/services) - het bewakingsmodel en de uitgangspunten
- [Databases](./db) - databases in een SQL-engine aanmaken, verwijderen en back-uppen
- [S3-opslag](./s3) - de buckets in `versitygw` beheren
- [Configuratiereferentie](../configuration) - de configuratietabellen `[services.<id>]`
- [yerd-services](/developer/crates/yerd-services) - de crate achter deze commando's
