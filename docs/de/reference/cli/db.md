# Datenbanken {#databases}

Die Befehle `yerd db` verwalten die Datenbanken *innerhalb* eines laufenden
SQL-Dienstes. Sie gelten nur für die SQL-Engines `mysql`, `mariadb` und
`postgres`. (Redis ist ein Cache und hat keine SQL-Datenbanken.) Wie du die
Engines selbst installierst, startest oder stoppst, steht unter
[Dienste](./services).

::: tip Die Engine muss laufen
Jeder `yerd db`-Befehl verbindet sich mit einem laufenden Server, der Zieldienst
muss also zuerst installiert und gestartet sein (`yerd service start <svc>`).
Datenbankoperationen brauchen keine Rechteerhöhung: Sie verbinden sich über den
lokalen Socket bzw. Loopback als passwortloser Superuser für die lokale
Entwicklung.
:::

## Befehle {#commands}

| Befehl | Beschreibung |
| --- | --- |
| `yerd db list <SVC>` | Die Datenbanken des Dienstes auflisten (Systemdatenbanken werden ausgefiltert). |
| `yerd db create <SVC> <NAME>` | Eine neue Datenbank anlegen. |
| `yerd db drop <SVC> <NAME>` | Eine Datenbank löschen (unwiderruflich). |
| `yerd db backup <SVC> <NAME> <FILE>` | Eine Datenbank in eine einfache SQL-Datei sichern. |
| `yerd db restore <SVC> <NAME> <FILE>` | Eine Datenbank aus einer einfachen SQL-Datei wiederherstellen. |

```sh
yerd db create mysql my_app
yerd db list mysql
yerd db backup mysql my_app ./my_app.sql
yerd db restore mysql my_app ./my_app.sql
yerd db drop mysql my_app
```

## Datenbanknamen {#database-names}

`create` folgt Yerds portabler Namensregel. Der Daemon prüft den Namen, bevor
er SQL erzeugt. Ein neu angelegter Name muss:

- nicht leer und höchstens **63 Zeichen** lang sein (das niedrigste Limit unter
  den Engines);
- mit einem ASCII-Buchstaben oder Unterstrich (`_`) beginnen;
- nur Buchstaben, Ziffern und Unterstriche enthalten.

Bei `drop`, `backup` und `restore` bezeichnet der Name eine bereits
existierende Datenbank. Diese Operationen akzeptieren für die Engine gültige
Namen genau so, wie sie aufgelistet werden, einschließlich Leerzeichen,
Satzzeichen, Unicode, Anführungszeichen, Backticks, Punkten und führenden
Bindestrichen. Nur leere Namen und Namen mit NUL werden abgelehnt.
SQL-Bezeichner werden pro Engine in Anführungszeichen gesetzt und maskiert, und
Namen für Sicherung/Wiederherstellung werden direkt als ein Prozessargument
ohne Shell übergeben.

::: warning Systemdatenbanken sind geschützt
Engine-interne Datenbanken (`mysql`, `information_schema`, `performance_schema`,
`sys`, `postgres`, `template0`, `template1`) werden aus `db list` ausgefiltert
und können weder gelöscht noch per Wiederherstellung überschrieben werden.
:::

## Sichern und Wiederherstellen {#backup-restore}

`backup` führt das Dump-Werkzeug der Engine aus (`mysqldump`, `mariadb-dump`
oder `pg_dump`) und schreibt einfaches SQL. Die Ausgabe wird in eine temporäre
Datei neben dem Ziel gestreamt und atomar an ihren Platz umbenannt, sodass ein
fehlgeschlagener Dump nie eine vorhandene Datei abschneidet. Ein relativer
`<FILE>` wird gegen das aktuelle Verzeichnis aufgelöst.

`restore` spielt eine einfache SQL-Datei über den interaktiven Client der
Engine (`mysql`, `mariadb` oder `psql`) zurück in eine bestehende Datenbank.
Die Zieldatenbank muss also bereits existieren (lege sie bei Bedarf vorher mit
`yerd db create` an).

```sh
# round-trip a database
yerd db create postgres shop
yerd db restore postgres shop ./shop.sql
yerd db backup postgres shop ./shop-$(date +%F).sql
```

## Siehe auch {#see-also}

- [Dienste](./services) – die Engines installieren und überwachen
- [Anleitung zu Diensten und Datenbanken](../../guide/services) – das vollständige Modell
- [yerd-services](/developer/crates/yerd-services) – `database.rs`, die reine SQL-Verwaltungsgrenze
