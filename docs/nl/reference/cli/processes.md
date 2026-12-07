# Processen {#processes}

`yerd processes` beheert de **processen op verzoek** van een site: commando's
zoals `npm run dev` of `php artisan horizon` die Yerd start bij het eerste
verzoek aan de site, waarbij het verzoek wacht tot ze klaar zijn, en die Yerd
stopt als de site een tijd niet is gebruikt. De
[gids over siteprocessen](../../guide/site-processes) legt uit hoe ze werken;
deze pagina geeft elk commando en elke flag.

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd processes list [SITE]` | De processen van elke site met hun status tonen, of die van één site. | `yerd processes list acme-shop` |
| `yerd processes add <SITE> <NAME> <COMMAND>` | Een proces aan een site toevoegen. | `yerd processes add acme-shop vite "npm run dev" --ready file:public/hot` |
| `yerd processes edit <SITE> <NAME>` | Een proces wijzigen. Alleen de opgegeven flags veranderen. | `yerd processes edit acme-shop vite --ready tcp:5173` |
| `yerd processes remove <SITE> <NAME>` | Een proces verwijderen, nadat het eerst is gestopt. | `yerd processes remove acme-shop vite` |
| `yerd processes start <SITE> [NAME]` | De processen van een site starten en wachten tot ze klaar zijn (maximaal twee minuten). | `yerd processes start acme-shop` |
| `yerd processes stop <SITE> [NAME]` | De processen van een site stoppen. | `yerd processes stop acme-shop` |
| `yerd processes restart <SITE> <NAME>` | Eén draaiend proces los herstarten. | `yerd processes restart acme-shop horizon` |
| `yerd processes logs <SITE> <NAME>` | Het einde van het log van een proces tonen. | `yerd processes logs acme-shop vite -n 50` |
| `yerd processes settings <SITE>` | De inactiviteitstimeout en wekinstelling van een site tonen of wijzigen. | `yerd processes settings acme-shop --idle-timeout 60` |
| `yerd processes defaults` | De globale standaardwaarden tonen of wijzigen. | `yerd processes defaults --idle-minutes 30` |

Elk commando accepteert `--json` voor machineleesbare uitvoer.

```sh
$ yerd processes list
acme-shop: ready, idle timeout 15 min (default), tunnel/LAN wake on (default)
  NAME     KIND    MODE        STATE    PID    COMMAND
  vite     daemon  on_request  running  48213  npm run dev
    ready: file:public/hot
  horizon  daemon  on_request  running  48231  php artisan horizon
```

## add en edit {#add-and-edit}

`add` neemt de site, een procesnaam en het commando. De naam bestaat uit kleine
letters, cijfers, `-` en `_` (beginnend met een letter of cijfer), is maximaal 32
tekens lang en is uniek binnen de site. Zet het commando tussen aanhalingstekens:
het draait via je loginshell onder jouw gebruiker, met de PHP-, Node- en
Composer-shims van Yerd vooraan in `PATH`.

`edit` neemt de site en de huidige naam, en wijzigt alleen de flags die je meegeeft.

| Flag | `add` | `edit` | Betekenis |
| --- | --- | --- | --- |
| `--kind <run\|daemon>` | ja | ja | `daemon` (standaard) blijft draaien zolang de site warm is; `run` moet met 0 eindigen voordat de site serveert. |
| `--mode <on-request\|always\|manual>` | ja | ja | `on-request` (standaard) start bij het eerste verzoek en stopt bij inactiviteit; `always` start samen met Yerd; `manual` start alleen met `yerd processes start`. |
| `--cwd <DIR>` | ja | ja | Werkmap, relatief aan de hoofdmap van de site. |
| `--no-cwd` | | ja | Weer vanuit de hoofdmap van de site draaien. |
| `--ready <CHECK>` | ja | ja | Hoe een daemon laat zien dat hij klaar is: `tcp:<port>`, `file:<path>`, `delay:<secs>` of `default` (draait nog na de globale `alive_secs`). |
| `--stop-signal <SIGNAL>` | ja | ja | Het signaal voor netjes stoppen: `term` (standaard), `int` of `quit`. Hoofdletters maken niet uit, het prefix `SIG` is optioneel. |
| `--stop-grace <SECS\|default>` | ja | ja | Seconden tussen het stopsignaal en een geforceerde kill, of `default` voor de globale `stop_grace_secs`. |
| `--name <NEW_NAME>` | | ja | Het proces hernoemen. |
| `--command <COMMAND>` | | ja | De opdrachtregel vervangen. |

```sh
yerd processes add acme-shop migrate "php artisan migrate --force" --kind run
yerd processes add acme-shop horizon "php artisan horizon" --stop-grace 70
yerd processes add acme-shop vite "npm run dev" --cwd frontend --ready tcp:5173 --stop-signal int
yerd processes edit acme-shop vite --no-cwd --ready file:public/hot
```

Horizon en `queue:work` maken hun huidige job af als ze `SIGTERM` krijgen, en
dat kan zo lang duren als de `timeout` van de queue (standaard 60 seconden). Geef
ze een `--stop-grace` die langer is, zodat een stop nooit een job halverwege
afbreekt.

Een proces toevoegen, wijzigen of verwijderen wordt direct toegepast. Als de
on-request-processen van de site draaiden, stopt de hele set en start hij weer
bij het volgende verzoek. Een gewijzigd `always`-proces herstart, en een
gewijzigd `manual`-proces stopt tot je het weer start.

## start, stop en restart {#start-stop-and-restart}

- `start <SITE>` warmt de site op zoals het eerste verzoek zou doen, en start ook
  de `always`- en `manual`-processen. `start <SITE> <NAME>` start één proces; geef
  je een `on_request`-proces op, dan start de hele on-request-set van de site,
  omdat die samen opwarmen. Beide wachten tot de processen klaar zijn, maximaal
  twee minuten, en mislukken met de fout van het proces als er een mislukt.
- `stop <SITE>` stopt elk proces van de site. Geef je een `on_request`-proces op,
  dan stopt de hele on-request-set; geef je een `always`- of `manual`-proces op,
  dan stopt alleen dat proces.
- `restart <SITE> <NAME>` herstart één draaiend proces en laat de rest van de
  site draaien, bijvoorbeeld Horizon na een codewijziging. Een gestopt proces
  wordt in plaats daarvan gestart. Een `run`-proces kan niet worden herstart,
  omdat het één keer per opwarmbeurt draait. Het commando wacht tot het nieuwe
  proces klaar is.

## logs {#logs}

```sh
yerd processes logs acme-shop vite        # last 100 lines
yerd processes logs acme-shop vite -n 500
```

`-n, --lines <LINES>` bepaalt hoeveel regels vanaf het einde worden getoond
(standaard 100). Logs staan in de statusmap van Yerd onder
`site-processes/<site>/<name>.log`, en worden bij de globale `log_max_mb`
geroteerd naar `<name>.log.1`.

## settings {#settings}

Zonder flags toont `settings` de processen van de site en de twee instellingen.
Elke flag neemt een waarde of `default`, wat de override van de site wist zodat
de globale standaard geldt.

| Flag | Betekenis |
| --- | --- |
| `--idle-timeout <MINUTES\|default>` | Minuten zonder verzoeken voordat `on_request`-processen stoppen. Alias `--idle-minutes`. |
| `--wake-on-shared <on\|off\|default>` | Of verzoeken via een deling of LAN gestopte processen mogen starten. Alias `--wake-on-share`. |

```sh
yerd processes settings acme-shop --idle-timeout 60 --wake-on-shared off
yerd processes settings acme-shop --idle-timeout default
```

## defaults {#defaults}

Zonder flags toont `defaults` de globale standaardwaarden en of elk daarvan de
ingebouwde waarde is. Elke flag neemt een getal (of `true`/`false`) of `default`
om de ingebouwde waarde terug te zetten.

```sh
$ yerd processes defaults
Site process defaults:
  idle_minutes           15  (built-in)
  hold_secs              30  (built-in)
  failure_cooldown_secs  10  (built-in)
  run_timeout_secs       600  (built-in)
  alive_secs             3  (built-in)
  stop_grace_secs        10  (built-in)
  wake_on_shared         true  (built-in)
  log_max_mb             10  (built-in)
```

| Flag | Ingebouwd | Betekenis |
| --- | --- | --- |
| `--idle-minutes <N\|default>` | 15 | Minuten inactiviteit voordat `on_request`-processen stoppen. |
| `--hold-secs <N\|default>` | 30 | Seconden dat een verzoek dat niet van een browser komt, wordt vastgehouden terwijl processen starten. |
| `--failure-cooldown-secs <N\|default>` | 10 | Seconden dat een mislukte start zijn fout toont voordat verzoeken het opnieuw proberen. |
| `--run-timeout-secs <N\|default>` | 600 | Seconden die één `run`-proces mag duren. |
| `--alive-secs <N\|default>` | 3 | Seconden dat een daemon zonder readiness-check moet blijven leven om als klaar te gelden. |
| `--stop-grace-secs <N\|default>` | 10 | Seconden tussen het stopsignaal en een geforceerde kill. |
| `--log-max-mb <N\|default>` | 10 | Aantal MiB dat een proceslog mag bereiken voordat het wordt geroteerd. |
| `--wake-on-shared <true\|false\|default>` | true | Of verzoeken via een deling of LAN processen mogen starten. |
| `--reset [<FIELD>]` | | Ingebouwde waarden terugzetten: zonder waarde alle velden, of één veld (`--reset idle-minutes`). Herhaalbaar. |

De eigen inactiviteitstimeout en wekinstelling van een site (zie
[settings](#settings)) gaan voor op de bijbehorende standaard. Wijzigingen gelden
vanaf de volgende start of stop.

## Zie ook {#see-also}

- [Gids over siteprocessen](../../guide/site-processes)
- [Projectbestand `[[processes]]`](../project-file#processes) om processen
  met een project mee te committen
- [Configuratiebestand `[site_processes]`](../configuration#site-processes) voor
  hoe ze worden opgeslagen
