# Databases {#databases}

De `yerd db`-commando's beheren de databases *in* een draaiende SQL-service. Ze
gelden alleen voor de SQL-engines: `mysql`, `mariadb` en `postgres`. (Redis is een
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
| `yerd db drop <SVC> <NAME>` | Verwijder een database (onomkeerbaar). |
| `yerd db backup <SVC> <NAME> <FILE>` | Dump een database naar een bestand met platte SQL. |
| `yerd db restore <SVC> <NAME> <FILE>` | Zet een database terug vanuit een bestand met platte SQL. |

```sh
yerd db create mysql my_app
yerd db list mysql
yerd db backup mysql my_app ./my_app.sql
yerd db restore mysql my_app ./my_app.sql
yerd db drop mysql my_app
```

## Databasenamen {#database-names}

`create` gebruikt het overdraagbare naambeleid van Yerd. De daemon valideert de naam voordat
er SQL wordt opgebouwd. Een nieuw aangemaakte naam moet:

- niet leeg zijn en hoogstens **63 tekens** lang (de laagste limiet van alle engines);
- beginnen met een ASCII-letter of een underscore (`_`);
- alleen letters, cijfers en underscores bevatten.

Bij `drop`, `backup` en `restore` wijst de naam een database aan die al
bestaat. Die bewerkingen accepteren namen die voor de engine geldig zijn precies zoals ze worden getoond, inclusief
witruimte, leestekens, Unicode, aanhalingstekens, backticks, punten en koppeltekens vooraan.
Alleen lege namen en namen met NUL worden geweigerd. SQL-identifiers worden per engine
gequote en ge-escapet, en namen voor backup/restore worden direct als één procesargument
doorgegeven, zonder shell.

::: warning Systeemdatabases zijn beschermd
Interne databases van de engine (`mysql`, `information_schema`, `performance_schema`,
`sys`, `postgres`, `template0`, `template1`) worden uit `db list` gefilterd en
kunnen niet worden verwijderd of overschreven met een restore.
:::

## Backup en restore {#backup-restore}

`backup` draait de dumptool van de engine (`mysqldump`, `mariadb-dump` of `pg_dump`)
en schrijft platte SQL. De uitvoer wordt gestreamd naar een tijdelijk bestand naast de
bestemming en daarna atomair hernoemd, dus een mislukte dump kort een
bestaand bestand nooit in. Een relatief `<FILE>` wordt opgezocht vanaf de huidige map.

`restore` speelt een bestand met platte SQL terug in een bestaande database via de
interactieve client van de engine (`mysql`, `mariadb` of `psql`). De doeldatabase
moet dus al bestaan (maak hem zo nodig eerst aan met `yerd db create`).

```sh
# round-trip a database
yerd db create postgres shop
yerd db restore postgres shop ./shop.sql
yerd db backup postgres shop ./shop-$(date +%F).sql
```

## Zie ook {#see-also}

- [Services](./services) - de engines installeren en bewaken
- [Gids Services en databases](../../guide/services) - het volledige model
- [yerd-services](/developer/crates/yerd-services) - `database.rs`, de pure SQL-beheergrens
