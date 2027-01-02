# Worktrees {#worktrees}

`yerd worktree` maakt git-worktrees van een Laravel-site aan, zet ze op en
verwijdert ze. Elke worktree wordt geserveerd op `<branch>.<site>.test`. De
[gids over git-worktrees](../../guide/worktrees) legt uit hoe ze zich gedragen;
deze pagina geeft elk commando en elke flag.

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd worktree add <BRANCH> [BASE]` | Een worktree aanmaken en opzetten. | `yerd worktree add feature/a` |
| `yerd worktree list` | De worktrees tonen die Yerd serveert, en de databases die van verwijderde worktrees zijn bewaard. | `yerd worktree list` |
| `yerd worktree remove [PATH]` | Een worktree verwijderen die Yerd heeft aangemaakt, met zijn site. | `yerd worktree remove --drop-database` |
| `yerd worktree wait [PATH]` | Wachten tot een worktree is opgezet. | `yerd worktree wait --timeout 600` |
| `yerd worktree setup [PATH]` | Een worktree opzetten, of verdergaan met opzetten dat niet is afgemaakt. | `yerd worktree setup --build skip` |
| `yerd worktree db isolate [PATH]` | Een worktree een eigen database geven. | `yerd worktree db isolate --db clone-main` |
| `yerd worktree db share [PATH]` | De database van de hoofdsite weer gebruiken. | `yerd worktree db share` |
| `yerd worktree location [LOCATION]` | Tonen of instellen waar nieuwe worktrees terechtkomen. | `yerd worktree location sibling` |

`PATH` is de map van de worktree; standaard is dat de worktree rond de huidige
map. Elk commando accepteert `--json`.

## add {#add}

```sh
yerd worktree add feature/a                  # check out the branch, or create it
yerd worktree add feature/a develop          # create it from develop
yerd worktree add --site shop feature/a      # from outside the project
yerd worktree add -b feature/a ../shop-a     # arguments for git worktree add
```

Met alleen een branch, en eventueel een basis om hem van aan te maken, bepaalt de
[locatie](#location) de map. Alle andere argumenten worden doorgegeven aan
`git worktree add`, en het pad mag dan nog steeds worden weggelaten.

De eigen opties van Yerd mogen overal vóór `--` staan:

| Flag | Betekenis |
| --- | --- |
| `--site <NAME>` | De Laravel-site. Standaard de site rond de huidige map, of de hoofdsite als dat een worktree is. |
| `--db <MODE>` | De [database](#database-modes). |
| `--build <BUILD>` | De [frontend-build](#builds). Standaard `auto`. |
| `--no-migrate` | Geen migraties draaien. |
| `--json` | Het resultaat als JSON tonen. |

`add` toont het log van het opzetten terwijl het loopt. Ctrl-C annuleert het
opzetten. Een worktree die al was uitgecheckt, blijft staan, en `setup` gaat
ermee verder.

Is er een database bewaard van een eerdere worktree van de branch en zou de
modus die vervangen, dan vraagt `add` of je hem wilt hergebruiken, resetten, of
die van de hoofdsite wilt delen. Zonder terminal mislukt het en noemt het in
plaats daarvan de modi.

### Databasemodi {#database-modes}

| `--db` | Resultaat |
| --- | --- |
| weggelaten | De database van de hoofdsite. Bij SQLite een kopie van het bestand. |
| `share` | De database van de hoofdsite. |
| `auto` | Gedeeld, een kopie of leeg, door de migraties te vergelijken. Bij SQLite een kopie. |
| `empty` | Een nieuwe database, gemigreerd. |
| `clone-main` | Een kopie van de database van de hoofdsite, gemigreerd. |
| `clone-<branch>` | Een kopie van de database van die worktree, gemigreerd. |
| `reuse` | De database die voor deze branch is bewaard. |
| `reset` | De database van de worktree droppen en opnieuw aanmaken, daarna migreren. |
| `reseed` | Een verse database, gemigreerd en geseed. Vervangt een bestaande. |

Kopieën van een SQLite-bestand worden niet gemigreerd. Zie
[Databases](../../guide/worktrees#databases) in de gids.

### Builds {#builds}

| `--build` | Resultaat |
| --- | --- |
| `auto` | Niets als de worktree een Vite-proces heeft dat vanzelf start, en anders het script `build` als dat er is. |
| `skip` | Geen build. |
| `script:<name>` | `build`, `prod`, `build:prod`, `build-prod` of `production` uit `package.json` draaien. |
| `worker:<name>` | In plaats daarvan dat proces van de worktree starten. |

## list {#list}

Toont elke worktree met zijn hoofdsite, branch, status, database en map.

| Status | Betekenis |
| --- | --- |
| `adding` | Git maakt hem aan. |
| `pending` | Geserveerd, en wordt opgezet of wacht daarop. |
| `provisioned` | De dependencies zijn geïnstalleerd; de migraties en de build moeten nog komen. |
| `ready` | Opgezet. |
| `failed` | Het opzetten is mislukt of geannuleerd. Voer `setup` uit. |
| `needs_setup` | Hij was er al toen Yerd het project voor het eerst scande. Voer `setup` uit. |
| `missing` | De map is weg. Hij wordt niet geserveerd, en zijn instellingen blijven bewaard. |

## remove {#remove}

| Flag | Betekenis |
| --- | --- |
| `--force` | Niet-gecommitte wijzigingen weggooien. |
| `--drop-database` | Ook de eigen database van de worktree droppen, als Yerd die heeft aangemaakt. |

In een terminal vraagt `remove` om bevestiging, en vraagt het naar de database
en naar niet-gecommitte wijzigingen als die er zijn. Elke flag beantwoordt alleen
zijn eigen vraag.

Zonder terminal, of met `--json`, wordt er niets gevraagd: een worktree met
niet-gecommitte wijzigingen wordt geweigerd tenzij `--force` is opgegeven, en de
database blijft bewaard tenzij `--drop-database` is opgegeven.

De branch blijft altijd bewaard. Een SQLite-databasebestand in de map wordt
**mee verwijderd**.

Een worktree die Yerd niet heeft aangemaakt, wordt geweigerd, welke flags je ook
opgeeft. De fout toont het commando `git worktree remove` dat je in plaats
daarvan uitvoert.

## wait {#wait}

Wacht op opzetten dat loopt of op het punt staat te beginnen, bijvoorbeeld
direct na een gewone `git worktree add` in een script.

| Flag | Betekenis |
| --- | --- |
| `--timeout <SECONDS>` | Hoe lang er hoogstens wordt gewacht, van 1 tot 1800. Standaard 300. |

| Exitcode | Betekenis |
| --- | --- |
| `0` | De worktree is klaar. |
| `3` | De map is geen worktree die Yerd beheert. |
| `4` | Het opzetten is mislukt of niet uitgevoerd, of de map ontbreekt. |
| `5` | De tijd is om. Het opzetten gaat door. |

Andere fouten gebruiken de [gebruikelijke exitcodes](./#exit-codes).

```sh
git worktree add ../shop-a feature/a
yerd worktree wait ../shop-a && open https://feature-a.shop.test
```

## setup {#setup}

| Flag | Betekenis |
| --- | --- |
| `--db <MODE>` | Een [databasemodus](#database-modes). |
| `--build <BUILD>` | Een [build](#builds). |
| `--migrate` | Migraties draaien, ook als ze eerder waren uitgezet. |
| `--no-migrate` | Geen migraties draaien. |

Een optie die je weglaat, houdt wat er eerder was gevraagd. Een database die al
was gekopieerd of geseed, wordt niet opnieuw voorbereid tenzij je `--db` opgeeft.

## db {#db}

`db isolate` accepteert `--db <MODE>`, elke modus behalve `share` (standaard
`empty`), en `--no-migrate`. `db share` bewaart de eigen database van de
worktree, dus `db isolate --db reuse` haalt hem terug.

Op een worktree die nog niet klaar is, slaan beide de keuze op en voeren ze het
opzetten volledig uit.

## location {#location}

`inside` (de standaard) zet nieuwe worktrees in het project, op
`<project>/<project>-<branch>`. `sibling` zet ze ernaast, op
`<project>-<branch>`. Zonder argument toont het commando de huidige locatie.
Bestaande worktrees verhuizen niet.

## Zie ook {#see-also}

- [Git-worktrees](../../guide/worktrees)
- [Processen](./processes) - de workers van een worktree starten.
- [Projectbestand](../project-file#worktrees) - bestanden en `.env`-waarden voor nieuwe worktrees.
