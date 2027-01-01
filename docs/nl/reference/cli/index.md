# CLI-referentie {#cli-reference}

Het commando `yerd` is een dunne client die via een lokale IPC-socket met de daemon `yerdd` praat. Bijna elk subcommando komt overeen met precies één daemonverzoek: `yerd` valideert je argumenten lokaal, stuurt het verzoek en toont het antwoord van de daemon als leesbaar blok of als machineleesbare JSON.

Deze referentie beschrijft elk commando, subcommando, positioneel argument en elke flag precies zoals de CLI ze definieert. Staat een flag hier niet, dan bestaat hij niet.

::: tip Tip
`yerd --help` en `yerd <command> --help` tonen altijd het gezaghebbende gebruik dat bij jouw geïnstalleerde versie hoort. Deze referentie volgt dezelfde opzet en legt uit wat elk commando achter de schermen doet.
:::

## Synopsis {#synopsis}

```sh
yerd [--json] <COMMAND> [ARGS...]
```

### Globale flags {#global-flags}

| Flag | Beschrijving |
| --- | --- |
| `--json` | Machineleesbare JSON uitvoeren in plaats van leesbare tekst. Beschikbaar bij elk commando behalve [`coverage`](./coverage) en [`exec`](./exec), die alles wat erna komt (ook `--json`) doorgeven aan de tool die ze uitvoeren. |
| `--help`, `-h` | Help voor het commando tonen. |
| `--version`, `-V` | De versie van `yerd` tonen. |

`--json` is een globale flag, dus je kunt hem voor of na het subcommando zetten: `yerd --json status` en `yerd status --json` zijn gelijkwaardig. In JSON-modus wordt het volledige antwoord van de daemon als opgemaakte JSON getoond; de exitcode van het proces geeft nog steeds succes of mislukking aan (zie [Exitcodes](#exit-codes)).

De uitzonderingen zijn de twee doorgeefcommando's. Alles na [`coverage`](./coverage), inclusief `--json`, gaat naar PHP, en alles na de tool van [`exec`](./exec) gaat naar die tool, dus `yerd exec composer show --json` levert de JSON van Composer op in plaats van een daemonantwoord. `yerd which --json` is *geen* uitzondering: `which` voert niets uit, dus daar hoort `--json` bij `yerd`.

::: info Info
`yerd` is de opdrachtregelinterface. De daemon (`yerdd`) doet het echte werk: de proxy, de DNS-responder, de PHP-FPM-pools en de certificaatautoriteit draaien. Zie [De daemon](../../guide/daemon) voor hoe die draait, en het [IPC Protocol](/developer/ipc-protocol) voor het wire-formaat van verzoeken en antwoorden.
:::

## Commando's {#commands}

| Groep | Commando's |
| --- | --- |
| [Sites](./sites) | `sites`, `park`, `unpark`, `link`, `unlink`, `root`, `edit`, `term` |
| [Init](./init) | `init` (de `.yerd.toml` van een project toepassen, aanmaken of exporteren) |
| [Domeinen](./domains) | `domain list`, `domain add`, `domain remove`, `domain primary`, `domain reset` |
| [Proxy's](./proxies) | `proxy add`, `proxy edit`, `proxy remove`, `proxy list` |
| [Routeringsregels](./routes) | `route add`, `route remove`, `route list` |
| [Response-headers](./headers) | `header set`, `header remove`, `header list` |
| [Processen](./processes) | `processes list`, `add`, `edit`, `remove`, `start`, `stop`, `restart`, `logs`, `settings`, `defaults` |
| [Worktrees](./worktree) | `worktree add`, `worktree list`, `worktree remove`, `worktree wait`, `worktree setup`, `worktree db isolate`, `worktree db share`, `worktree location` |
| [Laravel Rust](./laravel-rust) | `laravel-rust new`, `laravel-rust on`, `laravel-rust off`, `laravel-rust status` |
| [Laravel Go](./laravel-go) | `laravel-go new`, `laravel-go on`, `laravel-go off`, `laravel-go status` |
| [HTTPS](./https) | `secure`, `unsecure` |
| [PHP](./php) | `use`, `install php`, `uninstall php`, `update php`, `restart php`, `list php`, `list parked`, `set php`, `unset php`, `php ext add`/`remove`/`list`, `php ini set`/`unset`/`list`, `php pool set`/`unset`/`list`, [`coverage`](./coverage) |
| [Xdebug](./xdebug) | `xdebug on`, `xdebug off`, `xdebug status`, plus de shims `phpdebug` / `php<version>debug` |
| [Exec en Which](./exec) | `exec php`, `exec composer`, `which php` |
| [Tinker](./tinker) | `tinker -e` |
| [Tools](./tooling) | `tools`, `install tool`, `uninstall tool`, `adminer open`, `adminer domain`, `path install`, `path uninstall`, `path print` |
| [Services](./services) | `services`, `service available`, `service install`, `service change-version`, `service uninstall`, `service start`, `service stop`, `service restart`, `service set-port`, `service set`, `service unset`, `service overrides`, `service logs`, `service add`, `service remove`, `service set-autostart`, `service set-site` |
| [Databases](./db) | `db list`, `db create`, `db drop`, `db backup`, `db restore` |
| [S3-opslag](./s3) | `s3 buckets`, `s3 create-bucket`, `s3 drop-bucket`, `s3 bucket-stats`, `s3 creds` |
| [Mail](./mail) | `mail list`, `mail show`, `mail clear` |
| [Delen via LAN](./lan) | `lan enable`, `lan disable`, `lan status`, `lan open`, `lan close`, `remote-setup` |
| [Netwerk](./network) | `network proxy status`, `network proxy set`, `network proxy system`, `network proxy off`, `network proxy test` |
| [Taal](./language) | `language` (de interfacetaal tonen of instellen) |
| [Tunnel](./tunnel) | `tunnel share`, `tunnel stop`, `tunnel status`, `tunnel login`, `tunnel create`, `tunnel delete`, `tunnel list`, `tunnel route`, `tunnel set-host`, `tunnel password`, `tunnel publish`, `tunnel unpublish` |
| [Diagnose](./diagnostics) | `ping`, `status`, `doctor`, `doctor fix` |
| [Verhoging](./elevation) | `elevate`, `unelevate`, `tld set`, `tld reset` |
| [Daemonbeheer](./daemon) | `restart daemon`, `daemon install`, `daemon start`, `daemon stop` |
| [Automatisch bijwerken](./update) | `update` (een update van Yerd zelf controleren of toepassen) |
| [Verwijderen](./uninstall) | `uninstall` (Yerd volledig verwijderen), `uninstall php`, `uninstall tool` |

## Exitcodes {#exit-codes}

`yerd` geeft een betekenisvolle exitcode terug, zodat het netjes samenwerkt met scripts en CI:

| Code | Betekenis |
| --- | --- |
| `0` | Gelukt. |
| `1` | De daemon gaf een foutantwoord terug, of een `doctor`-run had een bevinding met ernst `Fail`. |
| `2` | Gebruiksfout aan de clientkant (ongeldige sitenaam, ongeldig domein, ongeldige PHP-versie, onbekende of ongeldige PHP-instelling). |
| `69` | De daemon was onbereikbaar (bij andere commando's dan `doctor`). |
| `74` | Een andere transport- of I/O-fout. |

`yerd worktree wait` voegt er drie toe: `3` als de map geen worktree is die Yerd beheert, `4` als het inrichten is mislukt of niet is uitgevoerd, en `5` als de tijd om is; zie [`worktree wait`](./worktree#wait).

Voor `elevate`/`unelevate` kunnen er extra codes voorkomen: `77` als het niet als root draait, `69` als de gegevens van de daemon niet opgehaald kunnen worden, `74` als de helper- of daemonbinaries ernaast niet gevonden worden, en `1` als een stap met verhoogde rechten mislukt. `yerd tld` gebruikt dezelfde codes, plus `2` voor een ongeldige TLD en `74` als de uitkomst van de wijziging moet worden gecontroleerd; zie [De TLD wijzigen](./elevation#changing-the-tld).

```sh
# Use the exit code in a script
if yerd doctor; then
  echo "yerd is healthy"
else
  echo "yerd reported problems (exit $?)"
fi
```

## JSON-uitvoer {#json-output}

Geef `--json` mee om het ruwe daemonantwoord als opgemaakte JSON te krijgen, ideaal voor scripts, voor de [desktop-app](../../guide/desktop-app) en voor andere tooling:

```sh
yerd --json status
yerd --json list php --available
yerd --json sites
```

De exitcode in JSON-modus is precies dezelfde als bij leesbare uitvoer, inclusief het gedrag van doctor bij `Fail`, zodat je op de code kunt vertakken en de body los daarvan kunt parsen.

## Zie ook {#see-also}

- [Sites](../../guide/sites): parkeren of koppelen
- [PHP-versies](../../guide/php-versions): PHP installeren, wisselen en afstellen
- [Services en databases](../../guide/services): native MySQL · MariaDB · Postgres · Redis
- [HTTPS en certificaten](../../guide/https): sites beveiligen
- [Sites delen](../../guide/sharing): een site publiceren op een openbare URL via Cloudflare Tunnel
- [Verhoging en rechten](../../guide/elevation): wat `sudo yerd elevate` doet
- [Configuratiebestand](../configuration): sleutels en locaties van het configuratiebestand
- [IPC Protocol](/developer/ipc-protocol): de verzoeken en antwoorden waar elk commando op aansluit
- Broncode: [`forjedio/yerd`](https://github.com/forjedio/yerd)
