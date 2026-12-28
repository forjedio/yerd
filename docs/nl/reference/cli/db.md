# Databases {#databases}

De `yerd db`-commando's beheren de databases *in* een draaiende SQL-service. Ze
gelden voor de SQL-engines (`mysql`, `mariadb` en `postgres`) en voor
`clickhouse`, dat elk commando behalve `import` ondersteunt (zie
[ClickHouse](#clickhouse)). (Redis is een
cache en heeft geen SQL-databases.) Om de engines zelf te installeren, starten of
stoppen, zie [Services](./services).

::: tip De engine moet draaien
Elk `yerd db`-commando maakt verbinding met een live server, dus de doelservice moet
eerst geïnstalleerd en gestart zijn (`yerd service start <svc>`). Databasebewerkingen hebben
geen verhoogde rechten nodig: ze maken verbinding via de lokale socket / loopback als
superuser zonder wachtwoord voor lokale ontwikkeling.
:::

## Commando's {#commands}

| Commando | Beschrijving |
| --- | --- |
| `yerd db list <SVC>` | Toon de databases in de service (systeemdatabases worden weggefilterd). |
| `yerd db create <SVC> <NAME>` | Maak een nieuwe database aan. |
| `yerd db drop <SVC> <NAME> [--yes]` | Verwijder een database (onomkeerbaar). |
| `yerd db backup <SVC> <NAME> <FILE>` | Dump een database naar een `.sql`-bestand, met gzip gecomprimeerd als `<FILE>` op `.gz` eindigt. |
| `yerd db restore <SVC> <NAME> <FILE> [--yes] [--no-snapshot]` | Vervang een database door een `.sql`- of `.sql.gz`-bestand: bewaar een snapshot van de huidige staat, verwijder hem, maak hem opnieuw aan en speel het bestand af. |
| `yerd db import <SVC> <NAME> <FILE>` | Importeer een `.sql`- of `.sql.gz`-bestand in een database en maak de database aan als die ontbreekt. |
| `yerd db snapshot create <SVC> <NAME> [SNAPSHOT_NAME]` | Maak een gzip-snapshot van een database, eventueel met een naam. |
| `yerd db snapshot list <SVC> <NAME>` | Toon de snapshots van een database, de nieuwste eerst. |
| `yerd db snapshot restore <SVC> <NAME> <ID> [--yes] [--no-snapshot]` | Vervang een database door een van zijn snapshots en bewaar eerst een snapshot van de huidige staat. |
| `yerd db snapshot delete <SVC> <NAME> <ID> [--yes]` | Verwijder één snapshot. |
| `yerd db snapshot keep <COUNT>` | Stel in hoeveel naamloze snapshots per database bewaard blijven. |

```sh
yerd db create mysql my_app
yerd db list mysql
yerd db backup mysql my_app ./my_app.sql.gz
yerd db restore mysql my_app ./my_app.sql.gz
yerd db snapshot create mysql my_app before-upgrade
yerd db drop mysql my_app
```

`drop` en `snapshot delete` kun je niet ongedaan maken, dus net als `restore` vragen ze eerst om bevestiging: in een terminal vragen ze het op stderr en gaan ze alleen verder als je `yes` antwoordt; zonder terminal (scripts, CI) weigeren ze, tenzij je `--yes` (`-y`) meegeeft.

## Databasenamen {#database-names}

`create` gebruikt het overdraagbare naambeleid van Yerd. De daemon valideert de naam voordat
er SQL wordt opgebouwd. Een nieuw aangemaakte naam moet:

- niet leeg zijn en hoogstens **63 tekens** lang (de laagste limiet van alle engines);
- beginnen met een ASCII-letter of een underscore (`_`);
- alleen letters, cijfers en underscores bevatten.

Bij `drop`, `backup`, `restore`, `import` en `snapshot` wijst de naam een database aan die
meestal al bestaat. Die bewerkingen accepteren namen die voor de engine geldig zijn precies zoals ze worden getoond, inclusief
witruimte, leestekens, Unicode, aanhalingstekens, backticks, punten en koppeltekens vooraan.
Alleen lege namen en namen met NUL worden geweigerd. SQL-identifiers worden per engine
gequote en ge-escapet, en namen voor backup/restore worden direct als één procesargument
doorgegeven, zonder shell. Als `restore`, `import` of `snapshot restore` een database moet
aanmaken die nog niet bestaat, moet de nieuwe naam aan de regels voor nieuwe namen hierboven voldoen.

::: warning Systeemdatabases zijn beschermd
Interne databases van de engine (`mysql`, `information_schema`,
`performance_schema`, `sys`, `postgres`, `template0`, `template1`, en `system`
en `information_schema` / `INFORMATION_SCHEMA` van ClickHouse) worden uit
`db list` gefilterd en kunnen niet worden verwijderd, overschreven met een
restore of als importdoel worden gebruikt. De database `default` van ClickHouse
wordt wel getoond, maar kan evenmin worden verwijderd of overschreven met een
restore. ClickHouse-namen die eindigen op `__yerd_old` zijn gereserveerd voor
restores en worden geweigerd door `create` en `restore`.
:::

## Backup en restore {#backup-restore}

`backup` draait de dumptool van de engine (`mysqldump`, `mariadb-dump` of `pg_dump`)
en schrijft SQL. De uitvoer wordt gestreamd naar een tijdelijk bestand naast de
bestemming en daarna atomair hernoemd, dus een mislukte dump kort een
bestaand bestand nooit in. Een relatief `<FILE>` wordt opgezocht vanaf de huidige map.

Eindigt `<FILE>` op `.gz`, dan wordt de dump tijdens het schrijven met gzip
gecomprimeerd; elke andere naam levert platte SQL op.

`restore` **vervangt** de database: hij verwijdert hem, maakt hem leeg opnieuw aan en
speelt daarna het bestand af via de interactieve client van de engine (`mysql`,
`mariadb` of `psql`). Het resultaat is precies wat het bestand bevat. Een ontbrekende
database wordt gewoon aangemaakt. Een bron die op `.gz` eindigt, wordt onderweg
uitgepakt. Voordat er iets wordt verwijderd, wordt het bestand gecontroleerd tegen zijn
extensie en moet het begin SQL-tekst zijn, dus een verkeerd benoemd, leeg of binair
bestand wordt geweigerd zonder de database aan te raken. Deze controle is een
heuristiek op het begin van het bestand: hij vangt die fouten af, maar garandeert
geen geldige SQL. Ongeldige SQL verderop in het bestand laat het afspelen alsnog
mislukken nadat de database is verwijderd, en de fout bevat dan een waarschuwing
dat de database mogelijk maar gedeeltelijk is hersteld.

Omdat een restore destructief is, vraagt hij om bevestiging:

- In een terminal vraagt hij het (op stderr, zodat de `--json`-uitvoer schoon blijft)
  en gaat hij alleen verder als je `yes` antwoordt.
- Zonder terminal (scripts, CI) weigert hij, tenzij je `--yes` (`-y`) meegeeft.

```sh
# round-trip a database
yerd db backup postgres shop ./shop-$(date +%F).sql.gz
yerd db restore postgres shop ./shop-2026-12-09.sql.gz --yes
```

Voordat `restore` een bestaande database verwijdert, bewaart hij de huidige staat als
naamloze [snapshot](#snapshots), zodat je een restore uit het verkeerde bestand
ongedaan kunt maken met `yerd db snapshot restore`: het is de nieuwste naamloze snapshot
in `yerd db snapshot list`, en een restore die daarna mislukt noemt hem in de foutmelding.
Lukt de snapshot niet, dan stopt de restore voordat er iets is verwijderd
en meldt hij dat er niets is veranderd. Een ontbrekende database heeft niets om te
bewaren, dus dan wordt er geen snapshot gemaakt. Geef `--no-snapshot` mee om hem over
te slaan, bijvoorbeeld voor een grote database waarvan je al een backup hebt.

Bij verwijderen en opnieuw aanmaken gebruikt de server zijn standaardwaarden voor de
nieuwe database, dus instellingen op databaseniveau die daarvan afwijken (een
standaardtekenset of collatie van MySQL, een eigenaar of codering van Postgres) gaan
niet mee. Instellingen op tabelniveau in de dump wel.

## Importeren {#import}

`import` laadt een `.sql`- of `.sql.gz`-bestand in een database. Yerd verwijdert de
database zelf nooit: een ontbrekende database wordt eerst aangemaakt, en in een
bestaande wordt geïmporteerd zoals hij is. De statements in het bestand zelf worden wel
uitgevoerd, dus elke `DROP` of `CREATE` erin (zoals de `DROP TABLE IF EXISTS` van
mysqldump) vervangt die tabellen.

```sh
yerd db import mysql shop ./shop-from-production.sql.gz
```

Een import draait als job: hij toont de voortgang (gelezen bytes van de bestandsgrootte)
en je kunt hem met Ctrl-C annuleren (een tweede Ctrl-C stopt zonder op het annuleren te
wachten). Een geannuleerde of mislukte import kan de database half geïmporteerd
achterlaten.

## Snapshots {#snapshots}

Een snapshot is een met gzip gecomprimeerde dump die Yerd voor je bewaart en bijhoudt,
zodat je de toestand van een database kunt vastleggen vóór een riskante migratie en er
later naar kunt teruggaan.

```sh
yerd db snapshot create mysql shop                  # unnamed
yerd db snapshot create mysql shop before-upgrade   # named
yerd db snapshot list mysql shop
yerd db snapshot restore mysql shop 20261209T143005123Z-before-upgrade
yerd db snapshot delete mysql shop 20261209T143005123Z
yerd db snapshot keep 20
```

- **Id's.** Het id van een snapshot is het aanmaaktijdstip in UTC met milliseconden,
  `YYYYMMDDTHHMMSSmmmZ`, gevolgd door `-<name>` als hij een naam heeft. `snapshot list`
  toont het id, de naam, het aanmaaktijdstip (UTC) en de gecomprimeerde grootte. Twee
  snapshots van dezelfde database in dezelfde milliseconde worden geweigerd.
- **Namen.** Optioneel; 1 tot 64 tekens uit letters, cijfers, `-` en `_`, beginnend met
  een letter of cijfer.
- **Opslag.** Snapshots staan in de datamap van Yerd, op
  `<data>/snapshots/<service>/<database>/<id>.sql.gz` (`<data>` is
  `~/Library/Application Support/io.yerd.Yerd` op macOS en `~/.local/share/yerd` op
  Linux). Een databasenaam die alleen uit kleine letters, cijfers en `_` bestaat, wordt
  ongewijzigd als mapnaam gebruikt; elke andere naam wordt opgeslagen als `x-` gevolgd
  door de hex van zijn UTF-8-bytes (`App` wordt `x-417070`), of, als dat langer dan
  255 bytes zou worden, als `h-` gevolgd door de hex-SHA-256 van de naam. Zo delen namen
  die alleen in hoofdletters verschillen nooit een map op een schijf die geen onderscheid
  maakt tussen hoofd- en kleine letters. De mappen zijn alleen voor jouw gebruiker. Als je
  de laatste snapshot van een database verwijdert, wordt ook de map ervan verwijderd zodra
  die leeg is. Een lege databasemap die overblijft, wordt verwijderd wanneer de daemon de
  volgende keer start. Elk bestand is een gewone gzip-SQL-dump, dus je kunt hem ook met
  de hand terugzetten (`gunzip -c <file> | mysql <db>`).
- **Bewaren.** Na elke geslaagde `snapshot create`, en na de veiligheidssnapshot die
  een restore maakt, worden de oudste *naamloze* snapshots van die database boven het
  bewaaraantal verwijderd. Veiligheidssnapshots hebben geen naam, dus ze tellen mee
  voor het bewaaraantal. Snapshots met een naam worden nooit opgeruimd, en de snapshot
  die wordt teruggezet ook niet, zelfs als hij de oudste is. Het bewaaraantal is één globale instelling, standaard `10`,
  die je instelt met `yerd db snapshot keep <COUNT>` (1 of meer) of in de desktop-app;
  hij wordt opgeslagen als `db_snapshot_keep` in de [configuratie](../configuration).
  Een nieuwe waarde geldt vanaf de volgende snapshot.
- **Restore** werkt zoals `yerd db restore`: de huidige staat wordt bewaard als
  naamloze snapshot (sla dat over met `--no-snapshot`), daarna wordt de database
  verwijderd, opnieuw aangemaakt en afgespeeld, met dezelfde regels voor bevestiging
  en `--yes`.
  Systeemdatabases kun je niet overschrijven. Een snapshot van een systeemdatabase
  maken kan wel.
- **Jobs.** `snapshot create` en `snapshot restore` draaien als jobs met voortgang en
  zijn met Ctrl-C te annuleren. Een geannuleerde create laat geen bestand achter. Een
  restore die wordt geannuleerd terwijl hij de veiligheidssnapshot bewaart, laat geen
  bestand achter en laat de database onaangeroerd; een restore die later wordt
  geannuleerd of mislukt, kan de database half hersteld achterlaten, maar de
  snapshot zelf blijft onaangeroerd, zodat je de restore opnieuw kunt uitvoeren.

Open in de desktop-app het `···`-menu van een database op de kaart Databases en kies
**Snapshots…** om snapshots te maken, terug te zetten en te verwijderen en het
bewaaraantal te wijzigen.

## ClickHouse {#clickhouse}

ClickHouse heeft geen dumptool, dus snapshots, backups en restores gebruiken de
eigen `BACKUP` en `RESTORE` van ClickHouse, en elk archief is een `.zip`-bestand
in plaats van SQL:

```sh
yerd db create clickhouse app
yerd db list clickhouse                     # app and default
yerd db snapshot create clickhouse app before-upgrade
yerd db backup clickhouse app ./app.zip
yerd db restore clickhouse app2 ./app.zip   # restores under a new name
```

- **Archieven.** Snapshots worden opgeslagen als
  `<data>/snapshots/clickhouse/<database>/<id>.zip`. `backup` schrijft een
  `.zip`-bestand en `restore` leest er een. Elk archief dat Yerd heeft geschreven, kan in
  elke databasenaam worden hersteld, dus je kunt een backup als kopie onder een nieuwe naam terugzetten.
  Archieven die buiten Yerd zijn gemaakt (bijvoorbeeld met je eigen `BACKUP`-statement),
  worden niet ondersteund.
- **Restore** bewaart een snapshot van de huidige staat van de database, met
  dezelfde regels voor bevestiging, `--yes` en `--no-snapshot` als de
  SQL-engines, hernoemt de database dan naar `<name>__yerd_old`, zet het archief
  terug onder de echte naam en verwijdert de oude kopie. Weigert ClickHouse het
  archief of mislukt de restore, dan verwijdert Yerd de halve kopie en krijgt de
  oude database haar naam terug. Mislukt dat terughernoemen (bijvoorbeeld omdat
  er weer een database met de naam `<name>` bestaat), dan blijft de oude
  database staan als `<name>__yerd_old` en noemt de foutmelding hem. Een restore
  weigert een bestaande `<name>` te hergebruiken, dus een database die al onder
  die naam bestaat wanneer de restore hem aanmaakt, blijft ongemoeid; maar een
  database die een andere client net tussen een mislukte restore en het opruimen
  door Yerd aanmaakt, kan nog steeds worden verwijderd, dus maak `<name>` niet
  aan terwijl hij wordt teruggezet. Een snapshot-restore (vanuit de desktop-app
  of met `yerd db snapshot restore`) draait als job, en als het verwijderen van
  `<name>__yerd_old` mislukt, waarschuwt het joblog. Een restore uit een bestand
  (**Herstellen uit bestand…** in de desktop-app of `yerd db restore`) heeft
  geen joblog: die meldt toch succes en de fout staat alleen in het daemonlog,
  dus controleer na een restore uit een bestand in de databaselijst (of met
  `yerd db list`) of er een `<name>__yerd_old` is achtergebleven. Een bestaande
  `<name>__yerd_old` (een geannuleerde restore noemt hem in zijn waarschuwing)
  laat de volgende restore van `<name>` mislukken voordat er een snapshot wordt
  bewaard; gebruik `backup` als je de data nodig hebt en daarna `drop` voordat
  je het opnieuw probeert. Een database waarvan de engine niet hernoemd kan
  worden (zoals `Memory`) kan niet worden overschreven; er verandert niets.
- **`default`** wordt getoond, en je kunt er een snapshot of backup van maken,
  maar hij kan niet worden verwijderd of overschreven met een restore. `system`,
  `information_schema` en `INFORMATION_SCHEMA` zijn verborgen. Namen die
  eindigen op `__yerd_old` worden geweigerd door `create` en `restore`; een
  achtergebleven exemplaar wordt getoond en kan worden verwijderd.
- **Geen import.** `import` wordt geweigerd: er zijn geen `.sql`-dumps voor ClickHouse.

Zie [ClickHouse](../../guide/services#clickhouse-databases) in de gids voor
services.

## Zie ook {#see-also}

- [Services](./services) - de engines installeren en bewaken
- [Gids Services en databases](../../guide/services) - het volledige model
- [yerd-services](/developer/crates/yerd-services) - `database.rs`, de pure SQL-beheergrens
