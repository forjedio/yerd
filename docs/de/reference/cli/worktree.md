# Worktrees {#worktrees}

`yerd worktree` legt Git-Worktrees einer Laravel-Site an, richtet sie ein und
entfernt sie. Jeder wird unter `<branch>.<site>.test` ausgeliefert. Die Anleitung
[Git-Worktrees](../../guide/worktrees) erklärt ihr Verhalten; diese Seite listet
jeden Befehl und jedes Flag auf.

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd worktree add <BRANCH> [BASE]` | Einen Worktree anlegen und einrichten. | `yerd worktree add feature/a` |
| `yerd worktree list` | Die Worktrees auflisten, die Yerd ausliefert, und die Datenbanken, die von entfernten behalten wurden. | `yerd worktree list` |
| `yerd worktree remove [PATH]` | Einen Worktree, den Yerd angelegt hat, samt seiner Site entfernen. | `yerd worktree remove --drop-database` |
| `yerd worktree wait [PATH]` | Warten, bis ein Worktree eingerichtet ist. | `yerd worktree wait --timeout 600` |
| `yerd worktree setup [PATH]` | Einen Worktree einrichten oder eine unfertige Einrichtung fortsetzen. | `yerd worktree setup --build skip` |
| `yerd worktree db isolate [PATH]` | Einem Worktree eine eigene Datenbank geben. | `yerd worktree db isolate --db clone-main` |
| `yerd worktree db share [PATH]` | Wieder die Datenbank der Hauptsite verwenden. | `yerd worktree db share` |
| `yerd worktree location [LOCATION]` | Anzeigen oder festlegen, wo neue Worktrees landen. | `yerd worktree location sibling` |

`PATH` ist der Ordner des Worktrees; ohne Angabe gilt der, in dem das aktuelle
Verzeichnis liegt. Jeder Befehl akzeptiert `--json`.

## add {#add}

```sh
yerd worktree add feature/a                  # check out the branch, or create it
yerd worktree add feature/a develop          # create it from develop
yerd worktree add --site shop feature/a      # from outside the project
yerd worktree add -b feature/a ../shop-a     # arguments for git worktree add
```

Mit nur einem Branch, und optional einer Basis, aus der er angelegt wird, bestimmt
der [Ort](#location) den Ordner. Alle anderen Argumente werden an `git worktree
add` weitergegeben, und der Pfad darf trotzdem fehlen.

Yerds eigene Optionen können überall vor `--` stehen:

| Flag | Bedeutung |
| --- | --- |
| `--site <NAME>` | Die Laravel-Site. Ohne Angabe die, in der das aktuelle Verzeichnis liegt, oder die Hauptsite, wenn das ein Worktree ist. |
| `--db <MODE>` | Die [Datenbank](#database-modes). |
| `--build <BUILD>` | Der [Frontend-Build](#builds). Standard `auto`. |
| `--no-migrate` | Keine Migrationen ausführen. |
| `--json` | Das Ergebnis als JSON ausgeben. |

`add` gibt das Einrichtungsprotokoll aus, während es läuft. Ctrl-C bricht die
Einrichtung ab. Ein Worktree, der schon ausgecheckt war, bleibt bestehen, und
`setup` macht mit ihm weiter.

Wurde von einem früheren Worktree des Branches eine Datenbank behalten und würde
der Modus sie ersetzen, fragt `add`, ob du sie wiederverwenden, zurücksetzen oder
die der Hauptsite teilen möchtest. Ohne Terminal schlägt es fehl und nennt
stattdessen die Modi.

### Datenbankmodi {#database-modes}

| `--db` | Ergebnis |
| --- | --- |
| weggelassen | Die Datenbank der Hauptsite. Bei SQLite eine Kopie ihrer Datei. |
| `share` | Die Datenbank der Hauptsite. |
| `auto` | Geteilt, eine Kopie oder leer, je nach Vergleich der Migrationen. Bei SQLite eine Kopie. |
| `empty` | Eine neue Datenbank, migriert. |
| `clone-main` | Eine Kopie der Datenbank der Hauptsite, migriert. |
| `clone-<branch>` | Eine Kopie der Datenbank dieses Worktrees, migriert. |
| `reuse` | Die Datenbank, die für diesen Branch behalten wurde. |
| `reset` | Die Datenbank des Worktrees löschen und neu anlegen, danach migrieren. |
| `reseed` | Eine frische Datenbank, migriert und mit Seed-Daten gefüllt. Ersetzt eine vorhandene. |

Kopien einer SQLite-Datei werden nicht migriert. Siehe
[Datenbanken](../../guide/worktrees#databases) in der Anleitung.

### Builds {#builds}

| `--build` | Ergebnis |
| --- | --- |
| `auto` | Nichts, wenn der Worktree einen Vite-Prozess hat, der von selbst startet, sonst das Skript `build`, wenn es eines gibt. |
| `skip` | Kein Build. |
| `script:<name>` | `build`, `prod`, `build:prod`, `build-prod` oder `production` aus `package.json` ausführen. |
| `worker:<name>` | Stattdessen diesen Prozess des Worktrees starten. |

## list {#list}

Zeigt jeden Worktree mit Hauptsite, Branch, Zustand, Datenbank und Ordner.

| Zustand | Bedeutung |
| --- | --- |
| `adding` | Git legt ihn gerade an. |
| `pending` | Wird ausgeliefert und gerade eingerichtet oder wartet darauf. |
| `provisioned` | Die Abhängigkeiten sind installiert; Migrationen und Build stehen noch aus. |
| `ready` | Eingerichtet. |
| `failed` | Die Einrichtung ist fehlgeschlagen oder wurde abgebrochen. Führe `setup` aus. |
| `needs_setup` | Er war schon da, als Yerd das Projekt zum ersten Mal gescannt hat. Führe `setup` aus. |
| `missing` | Sein Ordner ist weg. Er wird nicht ausgeliefert, und seine Einstellungen bleiben erhalten. |

## remove {#remove}

| Flag | Bedeutung |
| --- | --- |
| `--force` | Nicht committete Änderungen verwerfen. |
| `--drop-database` | Auch die eigene Datenbank des Worktrees löschen, wenn Yerd sie angelegt hat. |

In einem Terminal bittet `remove` um Bestätigung und fragt nach der Datenbank und
nach nicht committeten Änderungen, wenn es welche gibt. Jedes Flag beantwortet nur
seine eigene Frage.

Ohne Terminal oder mit `--json` wird nichts gefragt: Ein Worktree mit nicht
committeten Änderungen wird abgelehnt, sofern `--force` nicht angegeben ist, und
die Datenbank bleibt erhalten, sofern `--drop-database` nicht angegeben ist.

Der Branch bleibt immer erhalten. Jede SQLite-Datenbankdatei im Ordner wird **mit
ihm gelöscht**.

Ein Worktree, den Yerd nicht angelegt hat, wird abgelehnt, egal mit welchen Flags.
Der Fehler zeigt den Befehl `git worktree remove`, den du stattdessen ausführst.

## wait {#wait}

Wartet auf eine Einrichtung, die läuft oder gleich beginnt, zum Beispiel direkt
nach einem einfachen `git worktree add` in einem Skript.

| Flag | Bedeutung |
| --- | --- |
| `--timeout <SECONDS>` | Die längste Wartezeit, von 1 bis 1800. Standard 300. |

| Exit-Code | Bedeutung |
| --- | --- |
| `0` | Der Worktree ist bereit. |
| `3` | Der Ordner ist kein Worktree, den Yerd verwaltet. |
| `4` | Die Einrichtung ist fehlgeschlagen oder wurde nicht ausgeführt, oder der Ordner fehlt. |
| `5` | Die Zeit ist abgelaufen. Die Einrichtung läuft weiter. |

Andere Fehler verwenden die [üblichen Exit-Codes](./#exit-codes).

```sh
git worktree add ../shop-a feature/a
yerd worktree wait ../shop-a && open https://feature-a.shop.test
```

## setup {#setup}

| Flag | Bedeutung |
| --- | --- |
| `--db <MODE>` | Ein [Datenbankmodus](#database-modes). |
| `--build <BUILD>` | Ein [Build](#builds). |
| `--migrate` | Migrationen ausführen, auch wenn sie vorher abgeschaltet waren. |
| `--no-migrate` | Keine Migrationen ausführen. |

Eine Option, die du weglässt, behält, was vorher verlangt wurde. Eine Datenbank,
die schon kopiert oder mit Seed-Daten gefüllt wurde, wird nicht erneut
vorbereitet, es sei denn, du gibst `--db` an.

## db {#db}

`db isolate` akzeptiert `--db <MODE>`, jeden Modus außer `share` (Standard
`empty`), und `--no-migrate`. `db share` behält die eigene Datenbank des
Worktrees, `db isolate --db reuse` holt sie also zurück.

Bei einem Worktree, der noch nicht bereit ist, speichern beide die Auswahl und
führen die ganze Einrichtung aus.

## location {#location}

`inside` (der Standard) legt neue Worktrees ins Projekt, unter
`<project>/<project>-<branch>`. `sibling` legt sie daneben, unter
`<project>-<branch>`. Ohne Argument gibt der Befehl den aktuellen Ort aus.
Vorhandene Worktrees werden nicht verschoben.

## Siehe auch {#see-also}

- [Git-Worktrees](../../guide/worktrees)
- [Prozesse](./processes): die Worker eines Worktrees starten.
- [Projektdatei](../project-file#worktrees): Dateien und `.env`-Werte für neue Worktrees.
