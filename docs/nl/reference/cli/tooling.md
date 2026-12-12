# Tools {#tooling}

Yerd installeert ontwikkeltools, **Composer**, **Node.js** (`node`/`npm`/`npx`),
**Bun** (`bun`/`bunx`), **pnpm** (`pnpm`/`pnpx`), de **Laravel-installer** (`laravel`), **WP-CLI**
(`wp`), **cloudflared** (de Cloudflare Tunnel-connector die wordt gebruikt voor
[delen](../../guide/sharing)), de tunnelagents **ngrok** (`ngrok`) en **zrok**
(`zrok2`), en **Go** (`go`/`gofmt`), als zelfstandige binaries
op je `PATH`, plus de officiële **Laravel CLI**, die Nieuwe site gebruikt voor
Laravel Rust en Go en die buiten je `PATH` blijft, en de databasebeheerder
**Adminer**, die Yerd serveert op `adminer.test`. Elke tool heeft een
korte `id`: `composer`, `node`, `bun`, `pnpm`, `laravel`, `wp-cli`,
`cloudflared`, `ngrok`, `zrok`, `go`, `laravel-cli` of `adminer`. De
[gids Tools](../../guide/tooling) behandelt het model uitgebreid; deze pagina is de
commandoreferentie.

::: info Beheerde versies
Node-releases worden naast elkaar bewaard. Andere tools installeren hun nieuwste release.
Als je je eerste tool vanuit de CLI installeert, wordt de bin-map van Yerd automatisch
aan je `PATH` toegevoegd; je kunt ook [`yerd path install`](#path-setup) draaien.
:::

## Weergeven {#listing}

| Commando | Beschrijving |
| --- | --- |
| `yerd tools` | Toon elke tool: installatiestatus, geïnstalleerde versie en de commando's die de tool levert. |

```sh
yerd tools
```

```text
TOOL         STATUS                               COMMANDS            LOCATION
composer     2.10.1                               composer            -
node         external                             node,npm,npx        /opt/homebrew/bin/node
bun          not installed                        bun,bunx            -
pnpm         not installed                        pnpm,pnpx           -
cloudflared  2025.11.1                            cloudflared         -
ngrok        not installed                        ngrok               -
zrok         not installed                        zrok2               -
rustup       1.29.0 (cargo 1.96.0, rustc 1.96.0)  rustup,cargo,rustc  -
go           external 1.27.4                      go,gofmt            /usr/local/go/bin/go
laravel-cli  0.5.0                                -                   -
adminer      v6.3.2                               -                   -
```

`laravel-cli` en `adminer` leveren geen commando's, dus `COMMANDS` toont `-`.

`LOCATION` wordt ingevuld voor `external` tools, die al op je
`PATH` staan vanuit een andere bron dan Yerd (Homebrew, `nvm`/`fnm`, een globale
Composer, …), en voor een `go` die wel is gevonden maar te oud is. Zie de [gids Tools](../../guide/tooling#external-tools) voor
wat dat betekent en waarom er voor die tools geen installeer- of bijwerkactie is.

Een `go` op je `PATH` telt pas als `external` vanaf Go 1.27, en de
status toont de versie die hij meldt (`external 1.27.4`). Een oudere wordt getoond als
`not installed (found 1.26.1, needs 1.27+)`, met de locatie; draai
`yerd install tool go` om de kopie van Yerd te installeren, die op je `PATH` voor de andere
komt. Draai hetzelfde commando nog eens om de Go van Yerd bij te werken naar de nieuwste release.

Voeg `--json` toe voor machineleesbare uitvoer.

## Installeren en bijwerken {#installing-updating}

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd install tool <ID>` | Installeer de nieuwste versie van de tool en zet de commando's ervan op `PATH`: een **geverifieerde releasedownload** voor `node` / `bun` / `pnpm` / `composer` / `cloudflared` / `ngrok` / `zrok` / `go`, of een **Composer-build** (`create-project`) voor `laravel` / `wp-cli`. **Idempotent**: draai het opnieuw om bij te werken naar de huidige nieuwste versie. Bij `node` wordt de nieuwe release naast de oude geïnstalleerd en blijft een bestaande standaard behouden; kies hem met `yerd node use <version>` om de `node`/`npm`/`npx`-shims om te zetten. | `yerd install tool node` |
| `yerd uninstall tool <ID>` | Verwijder de bestanden van de tool en de commando's op `PATH`. `cloudflared` wordt geweigerd zolang er een tunnel draait, en je Cloudflare-login en tunnels blijven bewaard. | `yerd uninstall tool bun` |

```sh
yerd install tool composer    # PHP dependency manager (needs a PHP version)
yerd install tool node        # latest Node LTS - node, npm, npx
yerd install tool bun         # bun + bunx
yerd install tool pnpm        # pnpm + pnpx
yerd install tool laravel     # the laravel new installer (needs Composer)
yerd install tool wp-cli      # the wp command for WordPress (needs Composer)
yerd install tool cloudflared # the Cloudflare Tunnel connector for sharing
yerd install tool ngrok       # the ngrok agent
yerd install tool zrok        # the zrok agent (zrok2)
yerd install tool go          # go + gofmt (run again to update)
yerd install tool adminer     # Adminer, served on adminer.test
yerd install tool node        # run again to add the newest LTS beside the old one
yerd node use 24              # then select it; the default isn't moved for you
yerd uninstall tool bun       # remove bun and prune its shims
```

`<ID>` is een van `composer`, `node`, `bun`, `pnpm`, `laravel`, `wp-cli`, `cloudflared`, `ngrok`, `zrok`, `rustup`, `go`, `laravel-cli` of `adminer`. Een onbekende
id geeft een `not_found`-fout.

`yerd install tool laravel-cli` downloadt de nieuwste officiële release van de Laravel CLI
(geverifieerd tegen de GitHub-`digest` en `sha256.sum`) naar de datamap van Yerd,
zonder iets aan je `PATH` toe te voegen; `laravel` blijft de
Laravel-installer. Laravel Go heeft 0.5.0 of nieuwer nodig.

Staat rustup al op je machine, dan draait `yerd install tool rustup` `rustup update stable --no-self-update` om de stabiele Rust-toolchain bij te werken, en wordt `yerd uninstall tool rustup` geweigerd (gebruik `rustup self uninstall`).

::: warning Composer heeft PHP nodig
`composer` draait onder de beheerde PHP van Yerd, dus installeer eerst minstens één
[PHP-versie](./php). Node, Bun en pnpm staan op zichzelf. De Laravel-installer
en WP-CLI zijn Composer-pakketten, dus die hebben ook eerst de eigen Composer van Yerd
nodig.
:::

::: tip WP-CLI heeft geen phar-zelfupdate
De `wp-cli` van Yerd is een Composer-installatie, dus het eigen subcommando `wp cli update`
van WP-CLI is niet van toepassing en geeft een fout. Draai in plaats daarvan
`yerd install tool wp-cli` opnieuw om bij te werken.
:::

## Node-versies {#node-versions}

```sh
yerd install tool node 24       # latest available 24.x release
yerd install tool node v22.9.0  # exact release
yerd install tool node lts/iron # newest release of the Iron LTS line
yerd node list                  # installed releases and global default
yerd node use 24                # select highest installed 24.x globally
yerd node use 22 --site blog    # save a preference for blog
yerd node unset --site blog     # clear blog's saved preference
yerd node uninstall 22.9.0      # remove one installed release
yerd exec npm install           # use the project's selected Node and npm
yerd which --json node          # show version, path, site, and source
```

| Commando | Beschrijving |
| --- | --- |
| `yerd node list` | Geïnstalleerde releases, waarbij de release waarnaar de globale standaard resolveert is gemarkeerd met `(default)` (een gedeeltelijke standaard zoals `22` markeert de hoogste geïnstalleerde 22.x). |
| `yerd node use <SELECTOR> [--site <NAME>]` | Resolveer de selector tegen de geïnstalleerde releases en sla de exacte versie op als globale standaard of als voorkeur van de site. |
| `yerd node unset --site <NAME>` | Wis de opgeslagen voorkeur van een site, zodat die het projectbestand of de globale standaard volgt. Idempotent. |
| `yerd node uninstall <VERSION>` | Verwijder één exacte geïnstalleerde release en toon de releases die over zijn. Geweigerd zolang de globale standaard alleen naar die release resolveert; sitevoorkeuren die zouden blijven hangen worden gewist. |

Numerieke selectors accepteren een major, major.minor of exacte major.minor.patch, met
een optioneel voorvoegsel `v`. Gedeeltelijke selectors kiezen de hoogste overeenkomende versie.
`node` kiest de nieuwste release, `lts/*` de nieuwste LTS-release, en
`lts/<codename>` (bijvoorbeeld `lts/iron`, hoofdletterongevoelig) de nieuwste release van die LTS-lijn.
Zet `'lts/*'` in zsh tussen aanhalingstekens. Installeren resolveert tegen de upstream-releaseindex
van Node; `node use`, `exec` en `which` resolveren alleen tegen volledig geïnstalleerde
releases, en matchen `lts/<codename>` tegen de codenaam die bij de installatie is vastgelegd. Bij het
uitvoeren van een commando wordt geen runtime gedownload.

`yerd install tool node [<SELECTOR>]` toont de voortgang live, net als andere
tool-installaties (met `--json` blokkeert het en toont het het resultaat). Een installatie met een versie
behoudt een bestaande globale standaard. De eerste installatie wordt de standaard
als er nog geen is. `yerd install tool node` installeert de nieuwste LTS en bewaart
eerder geïnstalleerde releases; hij wordt alleen de standaard als er geen is, dus
een bestaande standaard blijft behouden. Releases onder major 9 zijn niet installeerbaar, ook
`yerd install tool node 8` niet. In de desktop-app kun je op de [Node-pagina](../../guide/node)
afzonderlijke releases bekijken, installeren, bijwerken en verwijderen.

`yerd exec node`, `npm` en `npx` kiezen het dichtstbijzijnde `.nvmrc` of
`.node-version` van het project, daarna een opgeslagen sitevoorkeur, daarna de globale standaard. Zie
[Node-resolutie](./exec#node-resolution). Kale `node`-, `npm`- en `npx`-commando's
op het `PATH` van Yerd blijven de globale standaard gebruiken. `yerd tools` toont de versie van die
standaard; de Node-pagina in de desktop-app geeft hem een ster.

`yerd uninstall tool node` verwijdert alle beheerde Node-releases en hun commando's,
en wist de globale standaard en elke opgeslagen sitevoorkeur. Bestaande installaties
in `{data}/tools/node` blijven bruikbaar zonder migratie. Nieuwe releases staan in
`{data}/tools/node-versions/<version>`.

## Adminer {#adminer}

`yerd install tool adminer` downloadt de nieuwste Adminer-release (gecontroleerd
tegen de GitHub-`digest`), die Yerd daarna serveert op `adminer.test`, alleen
vanaf deze machine en op je standaard PHP-versie. Zie de
[gids Tools](../../guide/tooling#adminer).

| Commando | Beschrijving |
| --- | --- |
| `yerd adminer open <SERVICE> [<DATABASE>]` | Opent Adminer in je browser, ingelogd op een draaiende SQL-service (`mysql`, `mariadb` of `postgres`) als de wachtwoordloze superuser, in `<DATABASE>` of het serveroverzicht. Toont de eenmalige inlog-URL, 30 seconden geldig; kan de browser niet worden geopend, open die URL dan zelf. |
| `yerd adminer domain` | Toont het domein waarop Adminer bereikbaar is, en de site of proxy die het gebruikt, als die er is (een site of proxy gaat altijd voor). |
| `yerd adminer domain <DOMAIN>` | Verplaatst Adminer naar een ander domein onder je TLD, bijv. `db.test`. Wildcards en een domein dat al door een site of proxy wordt gebruikt, worden geweigerd. `adminer.test` zet het standaarddomein terug. |

```sh
yerd adminer open mysql app     # sign in to MySQL and open the app database
yerd adminer open postgres      # the PostgreSQL server overview
yerd adminer domain db.test     # serve Adminer on db.test instead
yerd adminer domain             # show the current domain
```

`open` mislukt met een duidelijke melding als Adminer niet is geïnstalleerd, als
een site of proxy het domein gebruikt, als je standaard PHP-versie niet is
geïnstalleerd, als de webproxy van Yerd niet draait of `.test`-namen niet worden
omgezet, of als de service geen draaiende SQL-engine is. Met `--json` toont
`open` het antwoord `adminer_url` zonder een browser te openen, omdat de
inloglink maar één keer werkt, en toont `domain` `{"domain": …, "conflict": …}`.

## PATH instellen {#path-setup}

De toolcommando's staan in de map `{data}/bin` van Yerd. Beheer de `PATH`-regel
daarvoor in je shell met `yerd path`:

| Commando | Beschrijving |
| --- | --- |
| `yerd path install` | Voeg `{data}/bin` toe aan het opstartbestand van je shell (idempotent; voor zsh, bash en fish). |
| `yerd path uninstall` | Verwijder het `PATH`-blok van Yerd uit het opstartbestand van je shell. |
| `yerd path print` | Toon het shellfragment zonder een bestand te wijzigen (voor `eval` / handmatig gebruik). |

```sh
yerd path install     # then open a new terminal
```

## Exitcodes {#exit-codes}

Deze commando's volgen de standaard [exitcodes](./#exit-codes) van de CLI: `0` bij
succes, `1` bij een daemonfout (bijv. een onbekende tool-id, een mislukte download of een
checksum die niet klopt), en `69` als de daemon onbereikbaar is.

## Zie ook {#see-also}

- [Gids Tools](../../guide/tooling) - het volledige model en waar bestanden staan.
- [PHP-referentie](./php) - het versiemodel dat deze tools volgen.
- [Services-referentie](./services) - dezelfde aanpak van installeren op verzoek.
