# Tools {#tooling}

Yerd kan de **ontwikkeltools** installeren waar een doorsnee PHP-, Laravel- of
WordPress-project naar grijpt: [Composer](https://getcomposer.org), [Bun](https://bun.sh), [pnpm](https://pnpm.io), de **Laravel-installer**,
**WP-CLI**, **cloudflared** (de Cloudflare Tunnel-connector die wordt gebruikt
voor [delen](./sharing)), de tunnelagents **ngrok** en **zrok**, **Go**, en de
databasebeheerder **Adminer**. Dat gaat op dezelfde manier als bij [PHP-versies](./php-versions):
zelfstandige binaries die op verzoek worden opgehaald (de Laravel-installer en
WP-CLI worden gebouwd via Composer) en op je `PATH` worden gezet. Geen
pakketbeheerder van het systeem, geen globale installatie, niets om met de hand
te verwijderen. Heb je er al een elders geïnstalleerd? Yerd
[detecteert die](#external-tools) en gebruikt hem voor de meeste tools in plaats
van een eigen kopie.

Node.js heeft een eigen pagina met versies naast elkaar, een globale standaard
en voorkeuren per site: zie [Node.js](./node).

| Tool | `id` | Levert | Bron |
|---|---|---|---|
| Composer | `composer` | `composer` | getcomposer.org (phar) |
| Bun | `bun` | `bun`, `bunx` | github.com/oven-sh/bun |
| pnpm | `pnpm` | `pnpm`, `pnpx` | github.com/pnpm/pnpm |
| Laravel-installer | `laravel` | `laravel` | Composer (`laravel/installer`) |
| WP-CLI | `wp-cli` | `wp` | Composer (`wp-cli/wp-cli-bundle`) |
| cloudflared | `cloudflared` | `cloudflared` | github.com/cloudflare/cloudflared |
| ngrok | `ngrok` | `ngrok` | ngrok.com (officieel downloadarchief) |
| zrok | `zrok` | `zrok2` | github.com/openziti/zrok |
| rustup | `rustup` | `rustup`, `cargo`, `rustc` | static.rust-lang.org (officiële `rustup-init`, installeert in `~/.cargo`) |
| Go | `go` | `go`, `gofmt` | go.dev (officiële release-tarball) |
| Laravel CLI | `laravel-cli` | geen (niet op je `PATH`) | github.com/laravel/cli-releases |
| Adminer | `adminer` | geen: een webpagina op `adminer.test` (zie [Adminer](#adminer)) | github.com/vrana/adminer |

rustup levert de `cargo` waarmee [Laravel Rust](./laravel-rust)-sites worden gebouwd.
Go is wat [Laravel Go](./laravel-go)-sites nodig hebben, versie 1.27 of nieuwer. De Go van Yerd staat als eerste op het `PATH` van het `laravel-go`-proces, vóór elke andere Go die je hebt.

::: tip Waarom deze meeleveren?
Een nieuwe machine met Yerd zou niet ook nog Homebrew, `nvm` of een globale
Composer nodig moeten hebben om een Laravel-app met een Vite-frontend te draaien.
Yerd bewaart deze tools in zijn eigen datamap, afgeschermd van al het andere op
je systeem, en verwijdert ze netjes bij het verwijderen van Yerd.
:::

## In de desktop-app {#in-the-desktop-app}

Open de pagina **Tools** vanuit de zijbalk. Boven de tools staat een werkbalk, en de tools zelf zijn in secties gegroepeerd:

<ThemedImage light="/images/tooling-light.webp" dark="/images/tooling-dark.webp" alt="De pagina Tools op het tabblad Geïnstalleerd: Composer (met een update naar 2.9.1), de Laravel-installer en WP-CLI onder PHP, cloudflared, ngrok en zrok onder Deeltunnels, en Adminer (op adminer.test) onder Algemene tools, met een 1 bij het item Tools in de zijbalk" />

- De tabbladen **Geïnstalleerd**, **Updates**, **Beschikbaar** en **Alle**
  tonen elk hoeveel tools ze bevatten, het aantal bij **Updates** in oranje.
  De pagina opent altijd op **Geïnstalleerd**. **Tools filteren** beperkt de
  tegels op naam.
- De tools staan in vijf secties, in deze volgorde: **PHP** (Composer, de
  Laravel-installer, de Laravel CLI, WP-CLI), **JavaScript** (pnpm, Bun),
  **Talen** (Rust, Go), **Deeltunnels** (cloudflared, ngrok, zrok) en
  **Algemene tools** (Adminer). Een sectie die op het huidige tabblad niets te
  tonen heeft, wordt verborgen.
- Een geïnstalleerde tegel toont de versie van de tool en de commando's die de
  tool levert. Weet Yerd dat er een nieuwere versie is, dan krijgt de tegel een
  oranje rand, staat de nieuwe versie in oranje naast de huidige en installeert
  de knop **Bijwerken** hem. Anders staat **Bijwerken** uitgeschakeld in het
  menu **…** van de tegel, met de reden eronder (bijvoorbeeld *Up-to-date*). In
  het menu **…** staat ook **Verwijderen**, dat de tool na een bevestiging
  verwijdert; `cloudflared` kan niet worden verwijderd zolang er een tunnel
  draait. `yerd install tool <id>` haalt altijd de nieuwste release op.
- **Rust** is rustup, dat in `~/.cargo` staat. De tegel toont de versie van je
  standaard-`rustc`. Vindt de updatecontrole een nieuwere stabiele Rust dan je
  standaard-`rustc`, dan wordt de tegel oranje en voert de knop **Bijwerken**
  `rustup update stable --no-self-update` uit; anders wacht **Bijwerken**
  uitgeschakeld in het menu **…**, net als bij elke andere tool. Het menu heeft
  geen **Verwijderen**: Yerd werkt rustup zelf nooit bij en verwijdert het
  nooit.
- De tegel van **Adminer** toont het domein als link die het in je browser
  opent, met **Wijzigen** om het te verplaatsen (zie [Adminer](#adminer)).
- **Tools installeren** schakelt naar het tabblad **Beschikbaar**, waar elke
  tool die je nog niet hebt geïnstalleerd een knop **Installeren** heeft die de
  nieuwste release ophaalt.
- Een tool die je zelf hebt geïnstalleerd, toont de vermelding **Extern**, waar
  hij op je `PATH` is gevonden (met een knop om hem te tonen), en **Kopie van
  Yerd installeren**: zie [Externe tools](#external-tools) hieronder.
- De Laravel-installer en WP-CLI worden gebouwd met Composer, dus zolang de eigen
  Composer van Yerd niet is geïnstalleerd, staat op hun tegel *Vereist Composer —
  installeer het eerst* (wat Composer installeert) en blijft **Installeren**
  uitgeschakeld.
- Tijdens de installatie toont de tegel de voortgang en **Log tonen**; mislukt
  de installatie, dan toont de tegel de fout met **Log tonen** en **Opnieuw
  proberen**. Het log sluiten stopt de installatie niet.

  <ThemedImage light="/images/tooling-install-log-light.webp" dark="/images/tooling-install-log-dark.webp" alt="De logdialoog Composer bijwerken, die de stappen voor downloaden, checksum en installeren live toont, met Gaat door als je dit sluit" />

- Yerd controleert je geïnstalleerde tools elke 12 uur op nieuwe versies.
  **Controleren op updates** controleert meteen, en **Alles bijwerken** (zichtbaar
  zodra er een update is) werkt die tools een voor een bij. Is er niets bij te
  werken, dan meldt het tabblad **Updates** dat, toont het wanneer er voor het
  laatst is gecontroleerd en biedt het dezelfde knop.
- Het item **Tools** in de zijbalk toont hoeveel geïnstalleerde tools een update
  hebben, en niets als ze allemaal up-to-date zijn.

- Elke tool behalve de Laravel CLI wordt naast PHP op je `PATH` gezet en volledig
  door Yerd beheerd, dus hij botst niet met een systeeminstallatie. De Laravel
  CLI heeft geen `PATH`-shim: `laravel` in je terminal is de Laravel-installer,
  niet deze CLI (zie [Laravel CLI](#laravel-cli)).

## Vanaf de opdrachtregel {#from-the-command-line}

```sh
yerd tools                      # list the tools and their install status
yerd install tool bun
yerd install tool composer
yerd install tool laravel       # build the Laravel installer (needs Composer)
yerd install tool wp-cli        # build WP-CLI (needs Composer)
yerd install tool go            # go + gofmt
yerd install tool laravel-cli   # the official Laravel CLI, for New site
yerd install tool adminer       # the Adminer database manager, on adminer.test
yerd uninstall tool bun         # remove a tool and its PATH commands
```

`yerd install tool <id>` is idempotent: voer het opnieuw uit om bij te werken
naar de huidige nieuwste versie. Zie de [CLI-referentie voor tools](../reference/cli/tooling)
voor de exacte commando's.

::: tip WP-CLI bijwerken
Omdat de `wp-cli` van Yerd een Composer-installatie is en geen phar, werkt de
eigen `wp cli update` van WP-CLI (het subcommando om de phar zelf bij te werken)
niet en geeft een fout. Gebruik in plaats daarvan `yerd install tool wp-cli` (of
**Bijwerken** op de pagina Tools), net zoals je `composer self-update` niet
draait op de door Yerd beheerde Composer.
:::

::: tip Rust bijwerken
Klik op **Bijwerken** in de rij van rustup, of voer `yerd install tool rustup`
uit, om de stabiele Rust-toolchain bij te werken. Is je standaardtoolchain
vastgezet of een nightly, wissel dan eerst met `rustup default stable`;
**Bijwerken** verschijnt zodra je standaardtoolchain stable volgt en er een
nieuwere stabiele versie is.
:::

::: tip ngrok bijwerken
Werk ngrok bij met **Bijwerken** op de pagina Tools of met
`yerd install tool ngrok`, niet met `ngrok update`: de zelfupdate van ngrok
herschrijft de door Yerd beheerde binary buiten Yerd om, waardoor Tools de oude
versie blijft tonen.
:::

::: tip Go
Yerd installeert één Go, de nieuwste stabiele release, en zet geen `GOPATH`,
`GOMODCACHE`, `GOTOOLCHAIN` of `GOPROXY`. Modules en gedownloade toolchains komen
zoals gebruikelijk in `~/go`, en een project waarvan `go.mod` om een nieuwere Go
vraagt, laat `go` die toolchain zelf ophalen. Werk de Go van Yerd bij met
**Bijwerken** op de pagina Tools of met `yerd install tool go`, niet door de
bestanden te vervangen. De `go` en `gofmt` van Yerd negeren een `GOROOT` uit je
shell, zodat een oude `export GOROOT=...` van een andere Go-installatie ze niet
naar de verkeerde standaardbibliotheek kan laten wijzen.
:::

## Laravel CLI {#laravel-cli}

De **Laravel CLI** (`laravel-cli`) is de officiële opdrachtregeltool van Laravel
die [Nieuwe site](./sites#create-a-new-site) gebruikt om
[Laravel Rust](./laravel-rust)- en [Laravel Go](./laravel-go)-apps aan te maken.
Yerd downloadt hem bij het eerste gebruik, of als je hem hier installeert, en
controleert hem tegen de `digest` van de GitHub-release en de `sha256.sum` van de
release voordat hij wordt geïnstalleerd. Hij wordt niet op je `PATH` gezet, dus
`laravel` blijft de [Laravel-installer](#from-the-command-line) (of je eigen via
Composer geïnstalleerde `laravel`); de rij in Tools toont geen commando's en
meldt *niet op je PATH*.
Laravel Go heeft 0.5.0 of nieuwer nodig: **Bijwerken** in de rij,
**Laravel CLI bijwerken** in Nieuwe site, of `yerd install tool laravel-cli`
haalt de nieuwste release op. Verwijder je hem, dan verdwijnt hij uit de datamap
van Yerd; de volgende keer dat je een site aanmaakt, wordt hij opnieuw
gedownload.

## Adminer {#adminer}

[Adminer](https://www.adminer.org) is een webgebaseerde databasebeheerder.
Installeer het met **Installeren** op de kaart in Tools of met
`yerd install tool adminer`: Yerd downloadt de release van één bestand van
GitHub en controleert die tegen de `sha256`-digest van de release. Daarna
serveert Yerd het zelf op **`adminer.test`**, op je
[standaard PHP-versie](./php-versions) (die geïnstalleerd moet zijn), zonder site,
map of `PATH`-commando om te beheren.

- **Een database openen.** In [Services](./services#in-the-desktop-app) heeft
  het rijmenu van een database **Openen in Adminer**, of voer
  `yerd adminer open mysql app` uit (of `postgres`, `mariadb`; laat de database
  weg voor het serveroverzicht). Yerd opent je browser al ingelogd, als de
  wachtwoordloze superuser van de service. De link is eenmalig en 30 seconden
  geldig.
- **Alleen vanaf deze machine.** `adminer.test` beantwoordt alleen
  loopback-verzoeken: een apparaat via [LAN-toegang](../reference/cli/lan) of een
  [gedeelde](./sharing) URL krijgt een `403`. Ga je rechtstreeks naar
  `adminer.test`, dan zie je het gewone inlogformulier van Adminer, dat lege
  wachtwoorden zoals altijd weigert; gebruik dus **Openen in Adminer** voor de
  wachtwoordloze Yerd-services.
- **Je sites en proxy's gaan voor.** Gebruikt een site of proxy `adminer.test`
  (of een wildcard die het dekt), dan opent die, en de rij van Adminer in Tools
  waarschuwt je. Verplaats Adminer met **Wijzigen** op de rij of met
  `yerd adminer domain db.test`; `yerd adminer domain` toont het huidige domein.
  Stel je opnieuw `adminer.test` in, dan geldt weer het standaarddomein.
- **Updates.** Yerd zoekt naar nieuwe Adminer-releases zoals bij elke andere
  tool; werk bij met **Bijwerken** of `yerd install tool adminer`. Verwijderen
  haalt Adminer weg en stopt met het serveren van het domein.

## Externe tools {#external-tools}

Je hoeft de meeste van deze tools niet door Yerd te laten beheren. Heb je
`composer`, `node`, `bun`, `pnpm`, de `laravel`-installer, `ngrok`, `zrok2` of
`go` al op je `PATH` staan
(via Homebrew, `nvm`/`fnm`, een globale `composer require`, enz.), dan
**detecteert** Yerd die en beschouwt hem als al beschikbaar:

- Op de pagina **Tools** toont de tool een label **Extern** en de locatie van
  waaruit je terminal hem draait: jij beheert hem, niet Yerd. Je kunt nog steeds
  op **Kopie van Yerd installeren** drukken. Die komt op je `PATH` vóór de jouwe
  en is nodig als je wilt dat Yerd de Laravel-installer of WP-CLI bouwt.
- De [wizard voor Laravel-sites](./sites#create-a-new-laravel-site) en het
  opzetten van sites accepteren een externe Composer / Node / Bun / pnpm /
  Laravel als vervulde vereiste, dus je wordt niet gevraagd een tweede kopie te
  installeren. Een extern geïnstalleerde Composer en Laravel-installer draaien
  nog steeds onder de **PHP-versie van Yerd die je kiest**, zodat de versies
  consistent blijven.

Een paar dingen om te weten:

- **WP-CLI is de uitzondering: een externe `wp` telt niet.** Yerd draait WP-CLI
  door zijn eigen build direct uit te voeren in plaats van `wp` op je `PATH` aan
  te roepen, dus het heeft altijd een eigen kopie nodig en meldt een kopie die je
  zelf hebt geïnstalleerd nooit als *Extern*. Je eigen `wp` blijft gewoon werken;
  de [wizard voor WordPress-sites](./sites#create-a-new-wordpress-site) biedt
  simpelweg aan om de WP-CLI van Yerd als vereiste te installeren.
- **Beheerde tools winnen.** Staat een tool zowel via Yerd geïnstalleerd als op
  je `PATH`, dan krijgt de door Yerd beheerde voorrang (de shim in `{data}/bin`
  staat eerder op `PATH`). Dat geldt ook voor `composer`, dus als je de kopie van
  Yerd installeert, verandert welke `composer` je andere projecten krijgen.
- **Voor het bouwen van de *beheerde* Laravel-installer of WP-CLI is de eigen
  Composer van Yerd nodig.** Een externe Composer volstaat voor het *opzetten*
  van sites, maar kan de beheerde tools `laravel`/`wp-cli` van Yerd niet bouwen,
  dus hun knop **Installeren** blijft uitgeschakeld totdat je de Composer van
  Yerd installeert. Voor de Laravel-installer kun je dat helemaal overslaan en je
  externe kopie blijven gebruiken; WP-CLI heeft zo'n alternatief niet, zie de
  uitzondering hierboven.
- **Een externe Go telt alleen vanaf 1.27.** Yerd voert je `go version` uit om
  de versie te lezen. Een oudere Go wordt niet als *Extern* getoond: de kaart
  meldt "Go 1.26.1 geïnstalleerd in …, vereist 1.27 of nieuwer" en biedt
  **Go installeren** aan, of je voert `yerd install tool go` uit. De Go van Yerd
  komt op je `PATH` vóór de jouwe, dus de `go` van je terminal wordt de nieuwe;
  die van jou blijft staan, zodat je hem zelf kunt bijwerken of verwijderen. Dit
  geldt ook als je `go env -w GOTOOLCHAIN` een nieuwere toolchain zou kiezen:
  Yerd beoordeelt de `go`-binary zelf. `yerd tools` toont hem als
  `not installed (found 1.26.1, needs 1.27+)`.
- **zrok wordt gedetecteerd als `zrok2`.** De officiële binary van zrok v2 is
  `zrok2`, en dat is de naam waar Yerd naar zoekt. De Homebrew-formule `zrok`
  installeert hem als `zrok`, en die wordt niet als Extern gedetecteerd;
  installeer de kopie van Yerd om `zrok2` te krijgen.

::: tip Hoe detectie werkt
Omdat de daemon met een minimale omgeving draait, leest Yerd het `PATH` van je
loginshell om tools te vinden die je terminal ziet (Homebrew, `fnm`, een globale
Composer-bin, …). Het kijkt alleen **buiten** zijn eigen `{data}/bin`, zodat een
shim van Yerd nooit wordt aangezien voor een externe installatie.
:::

## Hoe het werkt {#how-it-works}

Het model volgt dat van [PHP-versies](./php-versions) en [services](./services):

- **Zelfstandige binaries.** Elke tool is een verplaatsbare build: Bun, cloudflared, ngrok en zrok zijn losse binaries, pnpm is een native
  binary met de meegeleverde `dist/`, Go is de officiële toolchainboom, Composer is een phar die draait
  onder de beheerde PHP van Yerd. Er wordt niets gecompileerd en niets raakt systeempaden.
- **Geverifieerde downloads.** Elk artefact wordt gecontroleerd tegen de
  `SHASUMS256.txt` van de uitgever (Bun), de `digest` van de GitHub-release
  (pnpm, cloudflared, zrok), de SHA256 in het officiële downloadarchief van ngrok
  (ngrok), de sha256 in de downloadfeed van go.dev (Go), of
  `composer.phar.sha256sum` (Composer) voordat het
  wordt geïnstalleerd. Ontbreekt een checksum, dan wordt de installatie geweigerd.
- **Geïnstalleerd in de datamap van Yerd.** Tools staan in `{data}/tools/<id>/`
  (bijv. `~/Library/Application Support/io.yerd.Yerd/tools` op macOS), naast je
  PHP-installaties, zodat een PHP-update ze nooit verstoort.
- **Beschikbaar op `PATH`.** Hun commando's worden gesymlinkt in `{data}/bin`,
  dezelfde map met de `php`/`php<ver>`-shims. Zet die map één keer op je `PATH`
  (zie hieronder) en `composer`, `node`, `npm`, `bun`, … werken gewoon.
- **Proxybewust.** Elk commando draait via Yerd, dat de
  [uitgaande proxy](./corporate-networks) invult als je shell zelf geen proxy
  noemt; dat geldt ook voor `ngrok`, `zrok2` en `go`. `cloudflared` is de uitzondering: Yerd downloadt het via de
  proxy, maar het commando linkt rechtstreeks naar de binary en tunnels draaien
  zonder proxyinstellingen.
- **Zonder root.** Alles draait als jouw gebruiker, zonder verhoogde rechten.

## Zet de bin-map van Yerd op je PATH {#put-yerd-s-bin-directory-on-your-path}

De toolcommando's staan in de map `{data}/bin` van Yerd. Installeer je je eerste
tool vanuit de CLI, dan **voegt dat hem automatisch aan je shell toe**, dus
meestal hoef je niets te doen. Heb je via de desktop-app geïnstalleerd, of wil
je de regel zelf beheren, voer dit dan één keer uit:

```sh
yerd path install     # adds {data}/bin to your shell startup file
```

Open daarna een nieuwe terminal (of `source` je shellbestand). Dan:

```sh
which composer        # → …/io.yerd.Yerd/bin/composer
node --version
npm --version
bun --version
```

`yerd path install` schrijft een klein, afgebakend blok naar het opstartbestand
van je shell (`.zshrc`, `config.fish`, of voor Bash `.bashrc` plus het
loginbestand dat Bash echt leest: `.bash_profile`, anders `.bash_login`, anders
`.profile`, waarbij `.bash_profile` alleen wordt aangemaakt als geen van die
bestaat). `yerd path uninstall` verwijdert het; `yerd path print` toont het
fragment zonder een bestand aan te raken.

::: info Naast Herd, Homebrew of nvm
De `bin`-map van Yerd wordt **vooraan** aan `PATH` toegevoegd, dus de
`node`/`composer` van Yerd gaan voor andere kopieën op je machine. Wil je liever
dat je bestaande tools winnen, zet hun mappen dan eerder in je shellbestand.
Niets wat Yerd installeert, overschaduwt ooit een tool die je het niet hebt
gevraagd te beheren.
:::

## Composer heeft PHP nodig {#composer-needs-php}

Composer is een phar, dus het draait onder de beheerde PHP van Yerd: `composer`
gebruikt je [standaard-PHP-versie](./php-versions). Installeer eerst minstens één
PHP-versie (`yerd install php 8.4`); anders meldt `composer` dat er geen PHP
beschikbaar is. Node, Bun en pnpm staan op zichzelf en hebben die afhankelijkheid
niet.

De `composer`-shim gebruikt altijd de **globale standaard**, ook binnen een site
die op een andere versie is vastgezet. Wil je Composer in plaats daarvan onder de
vastgezette versie van een site draaien, gebruik dan `yerd exec composer …`: dat
draait dezelfde phar onder de PHP van die site. Zie
[CLI met sitebewustzijn](./php-versions#site-aware-cli-yerd-exec-and-yerd-which). De
shim zelf blijft ongewijzigd.

::: tip ext-intl en verwanten
De PHP-builds van Yerd leveren de **bulk**-set extensies mee, waaronder
`intl`, `sodium`, `mysqli` en meer, dus Composer-pakketten die ze vereisen
installeren zonder extra stappen. Zie [PHP-versies](./php-versions) voor de lijst
met meegeleverde extensies.
:::

## Waar alles staat {#where-things-live}

| Pad | Inhoud |
|---|---|
| `{data}/tools/composer/composer.phar` | De Composer-phar. |
| `{data}/tools/bun/bun-<os>-<arch>/bun` | De Bun-binary. |
| `{data}/tools/pnpm/pnpm-<os>-<arch>/pnpm` | De pnpm-binary (met `pnpx` ernaast). |
| `{data}/tools/laravel/bin/laravel` | De Laravel-installer (gebouwd via Composer). |
| `{data}/tools/wp-cli/vendor/wp-cli/wp-cli/php/boot-fs.php` | WP-CLI (gebouwd via Composer). |
| `{data}/tools/cloudflared/cloudflared` | De cloudflared-binary. |
| `{data}/tools/ngrok/ngrok` | De ngrok-binary. |
| `{data}/tools/zrok/zrok2` | De zrok-binary. |
| `{data}/tools/go/go/bin/{go,gofmt}` | De Go-toolchain. |
| `{data}/tools/laravel-cli/laravel` | De Laravel CLI (geen `PATH`-shim). |
| `{data}/tools/adminer/adminer.php` | De Adminer-release. |
| `{data}/web-tools/adminer/` | Het kleine startscript en de plugin waarmee Yerd Adminer serveert, bij elke start opnieuw geschreven. |
| `{data}/bin/{composer,bun,bunx,pnpm,pnpx,laravel,wp,cloudflared,ngrok,zrok2,go,gofmt}` | De `PATH`-shims (die van Node staan op de pagina [Node.js](./node#where-things-live)). `cloudflared` linkt rechtstreeks naar de beheerde binary. |
| `{data}/bin/{mysql,mysqldump,mariadb,mariadb-dump,psql,pg_dump,pg_dumpall,pg_restore,createdb,valkey-cli}` | Clientcommando's van services, aanwezig zolang de engine is geïnstalleerd. Zie [Services en databases](./services#client-commands-on-your-path). |

`{data}` is de datamap van Yerd per gebruiker (`yerd status` en
`yerd path print` tonen allebei het exacte pad voor jouw platform).

## Zie ook {#see-also}

- [CLI-referentie voor tools](../reference/cli/tooling) - elk commando en elke flag.
- [Node.js](./node) - Node-versies, standaarden en voorkeuren per site.
- [PHP-versies](./php-versions) - het versiemodel dat deze tools volgen.
- [Services en databases](./services) - dezelfde aanpak met installeren op
  verzoek voor databases en caches.
