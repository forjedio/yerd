# Datenbanken {#databases}

Die Befehle `yerd db` verwalten die Datenbanken *innerhalb* eines laufenden
SQL-Dienstes. Sie gelten für die SQL-Engines `mysql`, `mariadb` und
`postgres` sowie für `clickhouse`, das jeden Befehl außer `import` unterstützt
(siehe [ClickHouse](#clickhouse)). (Redis ist ein Cache und hat keine SQL-Datenbanken.) Wie du die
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
| `yerd db drop <SVC> <NAME> [--yes]` | Eine Datenbank löschen (unwiderruflich). |
| `yerd db backup <SVC> <NAME> <FILE>` | Eine Datenbank in eine `.sql`-Datei sichern, gzip-komprimiert, wenn `<FILE>` auf `.gz` endet. |
| `yerd db restore <SVC> <NAME> <FILE> [--yes] [--no-snapshot]` | Eine Datenbank durch eine `.sql`- oder `.sql.gz`-Datei ersetzen: einen Snapshot ihres aktuellen Stands speichern, löschen, neu anlegen, dann die Datei einspielen. |
| `yerd db import <SVC> <NAME> <FILE>` | Eine `.sql`- oder `.sql.gz`-Datei in eine Datenbank importieren und die Datenbank anlegen, falls sie fehlt. |
| `yerd db snapshot create <SVC> <NAME> [SNAPSHOT_NAME]` | Einen gzip-Snapshot einer Datenbank erstellen, optional mit Namen. |
| `yerd db snapshot list <SVC> <NAME>` | Die Snapshots einer Datenbank auflisten, die neuesten zuerst. |
| `yerd db snapshot restore <SVC> <NAME> <ID> [--yes] [--no-snapshot]` | Eine Datenbank durch einen ihrer Snapshots ersetzen und vorher einen Snapshot ihres aktuellen Stands speichern. |
| `yerd db snapshot delete <SVC> <NAME> <ID> [--yes]` | Einen Snapshot löschen. |
| `yerd db snapshot keep <COUNT>` | Festlegen, wie viele unbenannte Snapshots pro Datenbank behalten werden. |

```sh
yerd db create mysql my_app
yerd db list mysql
yerd db backup mysql my_app ./my_app.sql.gz
yerd db restore mysql my_app ./my_app.sql.gz
yerd db snapshot create mysql my_app before-upgrade
yerd db drop mysql my_app
```

`drop` und `snapshot delete` lassen sich nicht rückgängig machen, deshalb fragen sie wie `restore` zuerst nach einer Bestätigung: Im Terminal fragen sie auf stderr nach und machen nur weiter, wenn du mit `yes` antwortest; ohne Terminal (Skripte, CI) verweigern sie, es sei denn, du übergibst `--yes` (`-y`).

## Datenbanknamen {#database-names}

`create` folgt Yerds portabler Namensregel. Der Daemon prüft den Namen, bevor
er SQL erzeugt. Ein neu angelegter Name muss:

- nicht leer und höchstens **63 Zeichen** lang sein (das niedrigste Limit unter
  den Engines);
- mit einem ASCII-Buchstaben oder Unterstrich (`_`) beginnen;
- nur Buchstaben, Ziffern und Unterstriche enthalten.

Bei `drop`, `backup`, `restore`, `import` und `snapshot` bezeichnet der Name
eine meist bereits existierende Datenbank. Diese Operationen akzeptieren für die
Engine gültige Namen genau so, wie sie aufgelistet werden, einschließlich
Leerzeichen, Satzzeichen, Unicode, Anführungszeichen, Backticks, Punkten und
führenden Bindestrichen. Nur leere Namen und Namen mit NUL werden abgelehnt.
SQL-Bezeichner werden pro Engine in Anführungszeichen gesetzt und maskiert, und
Namen für Sicherung/Wiederherstellung werden direkt als ein Prozessargument
ohne Shell übergeben. Wenn `restore`, `import` oder `snapshot restore` eine
noch nicht existierende Datenbank anlegen muss, muss der neue Name die obigen
Regeln für neue Namen erfüllen.

::: warning Systemdatenbanken sind geschützt
Engine-interne Datenbanken (`mysql`, `information_schema`, `performance_schema`,
`sys`, `postgres`, `template0`, `template1` sowie ClickHouses `system` und
`information_schema` / `INFORMATION_SCHEMA`) werden aus `db list` ausgefiltert
und können weder gelöscht, per Wiederherstellung überschrieben noch als
Importziel genutzt werden. ClickHouses Datenbank `default` wird aufgelistet,
lässt sich aber ebenso weder löschen noch per Wiederherstellung überschreiben.
ClickHouse-Namen, die auf `__yerd_old` enden, sind für Wiederherstellungen
reserviert und werden bei `create` und `restore` abgelehnt.
:::

## Sichern und Wiederherstellen {#backup-restore}

`backup` führt das Dump-Werkzeug der Engine aus (`mysqldump`, `mariadb-dump`
oder `pg_dump`) und schreibt SQL. Die Ausgabe wird in eine temporäre Datei
neben dem Ziel gestreamt und atomar an ihren Platz umbenannt, sodass ein
fehlgeschlagener Dump nie eine vorhandene Datei abschneidet. Ein relativer
`<FILE>` wird gegen das aktuelle Verzeichnis aufgelöst.

Endet `<FILE>` auf `.gz`, wird der Dump beim Schreiben gzip-komprimiert; jeder
andere Name ergibt einfaches SQL.

`restore` **ersetzt** die Datenbank: Es löscht sie, legt sie leer neu an und
spielt dann die Datei über den interaktiven Client der Engine (`mysql`,
`mariadb` oder `psql`) ein. Das Ergebnis ist genau der Inhalt der Datei. Eine
fehlende Datenbank wird einfach angelegt. Eine Quelle, die auf `.gz` endet, wird
beim Einlesen entpackt. Die Datei wird gegen ihre Endung geprüft, und ihr Anfang
muss SQL-Text sein, bevor irgendetwas gelöscht wird; eine falsch benannte, leere
oder binäre Datei wird also abgelehnt, ohne die Datenbank anzufassen. Diese
Prüfung ist eine Heuristik über den Anfang der Datei: Sie fängt diese Fehler ab,
garantiert aber kein gültiges SQL. Ungültiges SQL weiter hinten in der Datei lässt
das Einspielen trotzdem scheitern, nachdem die Datenbank gelöscht wurde, und der
Fehler enthält dann eine Warnung, dass die Datenbank möglicherweise nur teilweise
wiederhergestellt ist.

Weil die Wiederherstellung destruktiv ist, fragt sie nach einer Bestätigung:

- Im Terminal fragt sie nach (auf stderr, damit die `--json`-Ausgabe sauber
  bleibt) und macht nur weiter, wenn du mit `yes` antwortest.
- Ohne Terminal (Skripte, CI) verweigert sie, es sei denn, du übergibst
  `--yes` (`-y`).

```sh
# round-trip a database
yerd db backup postgres shop ./shop-$(date +%F).sql.gz
yerd db restore postgres shop ./shop-2026-12-09.sql.gz --yes
```

Bevor `restore` eine vorhandene Datenbank löscht, speichert es ihren aktuellen
Stand als unbenannten [Snapshot](#snapshots), sodass du eine Wiederherstellung
aus der falschen Datei mit `yerd db snapshot restore` rückgängig machen kannst.
Er ist der neueste unbenannte Snapshot in `yerd db snapshot list`, und eine
Wiederherstellung, die danach scheitert, nennt ihn in der Fehlermeldung. Lässt
sich der Snapshot
nicht erstellen, bricht die Wiederherstellung ab, bevor etwas gelöscht wird, und
meldet, dass nichts geändert wurde. Bei einer fehlenden Datenbank gibt es nichts
zu sichern, also wird kein Snapshot erstellt. Mit `--no-snapshot` überspringst
du ihn, etwa bei einer großen Datenbank, die du schon gesichert hast.

Beim Löschen und Neuanlegen gelten die Standardwerte des Servers für die neue
Datenbank. Einstellungen auf Datenbankebene, die davon abweichen (ein
MySQL-Standardzeichensatz oder eine Kollation, ein Postgres-Eigentümer oder eine
Kodierung), werden also nicht übernommen. Einstellungen auf Tabellenebene im
Dump schon.

## Importieren {#import}

`import` lädt eine `.sql`- oder `.sql.gz`-Datei in eine Datenbank. Yerd löscht
die Datenbank selbst nie: Eine fehlende Datenbank wird zuerst angelegt, und in
eine vorhandene wird so importiert, wie sie ist. Die Anweisungen der Datei
laufen aber trotzdem, also ersetzt jedes `DROP` oder `CREATE` darin (etwa das
`DROP TABLE IF EXISTS` von mysqldump) die betroffenen Tabellen.

```sh
yerd db import mysql shop ./shop-from-production.sql.gz
```

Der Import läuft als Job: Er zeigt den Fortschritt (gelesene Bytes von der
Dateigröße) und lässt sich mit Strg+C abbrechen (ein zweites Strg+C beendet,
ohne auf den Abbruch zu warten). Ein abgebrochener oder fehlgeschlagener Import
kann die Datenbank teilweise importiert hinterlassen.

## Snapshots {#snapshots}

Ein Snapshot ist ein gzip-komprimierter Dump, den Yerd für dich speichert und
verwaltet. So kannst du den Zustand einer Datenbank vor einer riskanten
Migration sichern und später dorthin zurückkehren.

```sh
yerd db snapshot create mysql shop                  # unnamed
yerd db snapshot create mysql shop before-upgrade   # named
yerd db snapshot list mysql shop
yerd db snapshot restore mysql shop 20261209T143005123Z-before-upgrade
yerd db snapshot delete mysql shop 20261209T143005123Z
yerd db snapshot keep 20
```

- **IDs.** Die ID eines Snapshots ist seine Erstellungszeit in UTC mit
  Millisekunden, `YYYYMMDDTHHMMSSmmmZ`, gefolgt von `-<name>`, wenn er einen
  Namen hat. `snapshot list` zeigt die ID, den Namen, die Erstellungszeit (UTC)
  und die komprimierte Größe. Zwei Snapshots derselben Datenbank in derselben
  Millisekunde werden abgelehnt.
- **Namen.** Optional; 1 bis 64 Zeichen aus Buchstaben, Ziffern, `-` und `_`,
  beginnend mit einem Buchstaben oder einer Ziffer.
- **Speicherort.** Snapshots liegen im Yerd-Datenverzeichnis unter
  `<data>/snapshots/<service>/<database>/<id>.sql.gz` (`<data>` ist
  `~/Library/Application Support/io.yerd.Yerd` unter macOS und
  `~/.local/share/yerd` unter Linux). Ein Datenbankname, der nur aus
  Kleinbuchstaben, Ziffern und `_` besteht, wird unverändert als Ordnername
  verwendet; jeder andere Name wird als `x-` plus Hex seiner UTF-8-Bytes
  gespeichert (`App` wird zu `x-417070`) oder, wenn das länger als 255 Bytes
  wäre, als `h-` plus Hex-SHA-256 des Namens. So teilen sich Namen, die sich
  nur in der Groß-/Kleinschreibung unterscheiden, auf einem Dateisystem ohne
  Unterscheidung der Groß-/Kleinschreibung nie einen Ordner. Die Ordner gehören
  nur deinem Benutzer. Wenn du den letzten Snapshot einer Datenbank löschst,
  wird auch ihr Ordner entfernt, sobald er leer ist. Ein leerer Datenbankordner,
  der übrig bleibt, wird beim nächsten Start des Daemons entfernt. Jede Datei
  ist ein gewöhnlicher gzip-SQL-Dump, du kannst sie also auch von Hand
  wiederherstellen (`gunzip -c <file> | mysql <db>`).
- **Aufbewahrung.** Nach jedem erfolgreichen `snapshot create` und nach dem
  Sicherheits-Snapshot einer Wiederherstellung werden die ältesten *unbenannten*
  Snapshots dieser Datenbank über der Behalten-Anzahl gelöscht.
  Sicherheits-Snapshots sind unbenannt und zählen daher zur Behalten-Anzahl.
  Benannte Snapshots werden nie entfernt, ebenso wenig der Snapshot, der gerade
  wiederhergestellt wird, auch wenn er der älteste ist. Die Behalten-Anzahl ist eine
  globale Einstellung, standardmäßig `10`, die du mit
  `yerd db snapshot keep <COUNT>` (1 oder mehr) oder in der Desktop-App setzt;
  sie wird als `db_snapshot_keep` in der [Konfiguration](../configuration)
  gespeichert. Ein neuer Wert gilt ab dem nächsten Snapshot.
- **Wiederherstellen** funktioniert wie `yerd db restore`: Der aktuelle Stand
  wird als unbenannter Snapshot gespeichert (mit `--no-snapshot` überspringst du
  das), dann wird die Datenbank gelöscht, neu angelegt und eingespielt, und es
  gelten dieselben Regeln für Bestätigung und `--yes`. Systemdatenbanken lassen sich nicht überschreiben.
  Einen Snapshot einer Systemdatenbank kannst du aber erstellen.
- **Jobs.** `snapshot create` und `snapshot restore` laufen als Jobs mit
  Fortschritt und lassen sich mit Strg+C abbrechen. Ein abgebrochenes Erstellen
  hinterlässt keine Datei. Eine Wiederherstellung, die abgebrochen wird,
  während sie den Sicherheits-Snapshot speichert, hinterlässt keine Datei und
  lässt die Datenbank unverändert; eine später abgebrochene oder fehlgeschlagene
  Wiederherstellung kann die Datenbank teilweise wiederhergestellt hinterlassen,
  der Snapshot selbst bleibt aber unverändert, sodass du die Wiederherstellung
  erneut ausführen kannst.

In der Desktop-App öffnest du auf der Karte Datenbanken das `···`-Menü einer
Datenbank und wählst **Snapshots…**, um Snapshots zu erstellen,
wiederherzustellen und zu löschen und die Behalten-Anzahl zu ändern.

## ClickHouse {#clickhouse}

ClickHouse hat kein Dump-Werkzeug, daher nutzen seine Snapshots, Sicherungen
und Wiederherstellungen ClickHouses eigenes `BACKUP` und `RESTORE`, und jedes
Archiv ist eine `.zip`-Datei statt SQL:

```sh
yerd db create clickhouse app
yerd db list clickhouse                     # app and default
yerd db snapshot create clickhouse app before-upgrade
yerd db backup clickhouse app ./app.zip
yerd db restore clickhouse app2 ./app.zip   # restores under a new name
```

- **Archive.** Snapshots werden als
  `<data>/snapshots/clickhouse/<database>/<id>.zip` gespeichert. `backup`
  schreibt eine `.zip`-Datei, und `restore` liest eine. Jedes Archiv, das Yerd
  geschrieben hat, lässt sich unter jedem Datenbanknamen wiederherstellen, sodass
  du eine Sicherung als Kopie unter neuem Namen wiederherstellen kannst. Archive,
  die außerhalb von Yerd erstellt wurden (zum Beispiel mit deiner eigenen
  `BACKUP`-Anweisung), werden nicht unterstützt.
- **Wiederherstellen** speichert einen Snapshot des aktuellen Stands der
  Datenbank, mit denselben Regeln für Bestätigung, `--yes` und `--no-snapshot`
  wie bei den SQL-Engines, benennt die Datenbank dann in `<name>__yerd_old` um,
  stellt das Archiv unter dem echten Namen wieder her und löscht die alte Kopie.
  Lehnt ClickHouse das Archiv ab oder schlägt die Wiederherstellung fehl, löscht
  Yerd die halbfertige Kopie und benennt die alte Datenbank zurück. Schlägt
  dieses Zurückbenennen fehl (etwa weil wieder eine Datenbank namens `<name>`
  existiert), bleibt die alte Datenbank als `<name>__yerd_old` erhalten, und die
  Fehlermeldung nennt sie. Eine Wiederherstellung verwendet kein vorhandenes
  `<name>` wieder: Eine Datenbank, die unter diesem Namen schon existiert, wenn
  die Wiederherstellung sie anlegt, bleibt unberührt. Eine Datenbank, die ein
  anderer Client genau zwischen einer fehlgeschlagenen Wiederherstellung und
  Yerds Aufräumen anlegt, kann aber trotzdem gelöscht werden: Lege `<name>` also
  nicht an, während es wiederhergestellt wird. Eine Snapshot-Wiederherstellung
  (in der Desktop-App oder mit `yerd db snapshot restore`) läuft als Job, und
  schlägt das Löschen von `<name>__yerd_old` fehl, warnt das Job-Protokoll. Eine
  Wiederherstellung aus einer Datei (**Aus Datei wiederherstellen…** in der
  Desktop-App oder `yerd db restore`) hat kein Job-Protokoll: Sie meldet
  trotzdem Erfolg, und der Fehler steht nur im Daemon-Log. Prüfe nach einer
  Wiederherstellung aus einer Datei also in der Datenbankliste (oder mit
  `yerd db list`), ob ein `<name>__yerd_old` übrig ist. Ein vorhandenes
  `<name>__yerd_old` (eine abgebrochene Wiederherstellung nennt es in ihrer
  Warnung) lässt die nächste Wiederherstellung von `<name>` scheitern, bevor ein
  Snapshot gespeichert wird; sichere es mit `backup`, falls du seine Daten
  brauchst, und lösche es dann mit `drop`, bevor du es erneut versuchst. Eine
  Datenbank, deren Engine sich nicht umbenennen lässt (etwa `Memory`), kann
  nicht überschrieben werden; es wird nichts geändert.
- **`default`** wird aufgelistet, und du kannst einen Snapshot davon erstellen
  oder sie sichern, aber sie lässt sich weder löschen noch per Wiederherstellung
  überschreiben. `system`, `information_schema` und `INFORMATION_SCHEMA` sind
  ausgeblendet. Namen, die auf `__yerd_old` enden, werden bei `create` und
  `restore` abgelehnt; ein übrig gebliebenes wird aufgelistet und lässt sich
  löschen.
- **Kein Import.** `import` wird abgelehnt: Für ClickHouse gibt es keine
  `.sql`-Dumps.

Siehe [ClickHouse](../../guide/services#clickhouse-databases) in der Anleitung zu
Diensten.

## Siehe auch {#see-also}

- [Dienste](./services) – die Engines installieren und überwachen
- [Anleitung zu Diensten und Datenbanken](../../guide/services) – das vollständige Modell
- [yerd-services](/developer/crates/yerd-services) – `database.rs`, die reine SQL-Verwaltungsgrenze
