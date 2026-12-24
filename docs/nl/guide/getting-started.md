---
description: Installeer de Yerd-desktop-app en ga met de onboarding bij de eerste start van een schone machine naar je eerste site live op https://my-app.test.
---

# Aan de slag {#getting-started}

Deze gids brengt je van een schone machine naar je eerste site live op
`https://my-app.test`, met de **Yerd-desktop-app** - de aanbevolen manier om
Yerd te gebruiken, met de grafische interface voorop.

Yerd draait volledig **als jouw gebruiker**. `sudo` komt maar op precies twee
plekken voor, en nooit doorlopend: bij het installeren van het systeempakket
(standaard voor elke `.deb`/`.pkg.tar.zst`/`.rpm`) en bij één optionele,
**eenmalige** stap met verhoogde rechten waar de app je doorheen leidt.
Dagelijks gebruik komt nooit aan root.

::: info Ondersteunde platforms
Yerd levert één desktop-app voor **macOS** (Apple Silicon) en **Linux**
(Debian/Ubuntu `.deb` voor x86-64 en arm64, een Arch `.pkg.tar.zst` voor x86-64
en een Fedora `.rpm` voor x86-64 en arm64). De daemon, de `yerd`-CLI en de
helper met verhoogde rechten zitten er allemaal in - je hoeft verder niets te
installeren. PHP zelf zit er **niet** in - Yerd downloadt vooraf gebouwde
statische PHP-builds op aanvraag zodra je een versie kiest, zodat de installatie
klein en snel blijft.
:::

::: warning Intel-Macs niet ondersteund
Yerd ondersteunt alleen Macs met Apple Silicon (arm64). Er zijn geen
macOS-builds voor Intel (x86-64).
:::

::: tip Installeer je op een server?
Op een machine die je alleen via SSH bereikt, sla je de desktop-app over en
gebruik je de [installatie zonder interface](./headless): alleen de CLI, de
daemon en de helper, opgezet met één `curl | sh`-opdracht, waarbij de daemon
bij het opstarten start.
:::

## Installeren {#install}

Op macOS installeer je Yerd met [Homebrew](https://brew.sh):

```sh
brew install --cask forjedio/tap/yerd
```

Homebrew installeert de nieuwste stabiele release. Daarna werkt Yerd zichzelf
bij vanuit de app, net als bij een installatie via de `.dmg`.

Heb je Yerd al via de `.dmg` geïnstalleerd? Gebruik dan
`brew install --cask --adopt forjedio/tap/yerd`, zodat Homebrew de bestaande
app overneemt in plaats van te stoppen omdat `/Applications/Yerd.app` al
bestaat.

Zonder Homebrew, of op Linux, download je de nieuwste **stabiele release** van de
[releasepagina](https://github.com/forjedio/yerd/releases):

| Platform | Architectuur | Download |
|---|---|---|
| macOS | Apple Silicon | `Yerd_MacOS_AppleSilicon_v<ver>.dmg` |
| Debian / Ubuntu | x86-64 | `Yerd_Linux_x86_64_v<ver>.deb` |
| Debian / Ubuntu | arm64 | `Yerd_Linux_Arm64_v<ver>.deb` |
| Arch | x86-64 | `Yerd_Linux_x86_64_v<ver>.pkg.tar.zst` |
| Fedora | x86-64 | `Yerd_Linux_x86_64_v<ver>.rpm` |
| Fedora | arm64 | `Yerd_Linux_Arm64_v<ver>.rpm` |

Installeer hem daarna. Op macOS open je de `.dmg` en sleep je Yerd naar
Applications. Op Linux installeer je het pakket met je pakketbeheerder (gebruik
`Arm64` in plaats van `x86_64` op een arm64-machine):

::: code-group

```sh [Debian / Ubuntu]
sudo apt install ./Yerd_Linux_x86_64_v<ver>.deb
```

```sh [Arch]
sudo pacman -U ./Yerd_Linux_x86_64_v<ver>.pkg.tar.zst
```

```sh [Fedora]
sudo dnf install ./Yerd_Linux_x86_64_v<ver>.rpm
```

:::

::: tip Arch Linux
Verwijder eerst een eventueel overgebleven `/usr/bin/yerd` van het oude v1-project
(Go) - pacman installeert niet over een bestand dat niet van hem is - en draai
`pacman -Syu` voordat je installeert, zodat de WebKit/GTK-bibliotheken van de
meegeleverde GUI bij je systeem passen.

Upgrade je vanaf Yerd v2.0.3 of eerder, dan ziet de update in de app deze
release niet. Installeer dan één keer handmatig opnieuw met dezelfde
`sudo pacman -U ./Yerd_Linux_x86_64_v<ver>.pkg.tar.zst`-opdracht vanaf de
[releasepagina](https://github.com/forjedio/yerd/releases). Je instellingen en
sites blijven behouden, omdat het een normale pakketupgrade is, en updates in de
app werken vanaf deze versie weer.
:::

<ThemedImage light="/images/dmg-install.png" dark="/images/dmg-install.png" alt="Het .dmg-installatievenster van macOS: sleep Yerd naar de map Applications" />

Het `.dmg`-installatievenster van macOS - sleep **Yerd** naar **Applications**
om te installeren.

Op macOS is de setup daarmee **één opdracht**, of slepen en neerzetten met de
`.dmg`: installeer Yerd en start hem. Op Linux zet het pakket `yerd` automatisch in je
`PATH`. Al het andere hieronder gebeurt in de app.

::: tip Liever de terminal, of zelf bouwen vanaf de broncode?
Alles in deze gids heeft een equivalent in de `yerd`-CLI - zie de [CLI-referentie](../reference/cli/).
De CLI zit in de app: open **Instellingen → Terminal-CLI** en klik op
**Installeren** op macOS (het Linux-pakket zet hem automatisch in je `PATH`). Wil
je liever vanaf de broncode bouwen en draaien, zie dan [Building from Source](/developer/building).
:::

## Eerste start: de onboarding {#first-launch-the-onboarding-journey}

Als je Yerd voor het eerst opent op een verse machine, verwelkomt hij je met
een korte, begeleide **onboarding** in plaats van je meteen op het dashboard te
zetten. Die leidt je door de paar eenmalige stappen die van een schone
installatie een werkende `.test`-omgeving maken: de daemon starten, een
PHP-versie installeren, Yerd naar je projecten laten wijzen en het
besturingssysteem de rechten geven voor HTTPS en de poorten 80/443.

De onboarding opent in de taal van je systeem als Yerd die spreekt (Engels,
Frans, Spaans, Nederlands, Duits of vereenvoudigd Chinees), en het eerste scherm heeft een taalkiezer
als je liever een andere taal gebruikt. Je keuze wordt opgeslagen zodra de daemon
draait, en de `yerd`-CLI volgt hem ook. Je kunt hem later wijzigen onder
**Instellingen › Weergave › Taal** (zie [`yerd language`](../reference/cli/language)).

Elke stap behalve het installeren van de daemon heeft een knop **Nu overslaan**,
en je kunt op elk moment **Terug** gaan - niets wat je overslaat gaat verloren,
het staat gewoon op de eigen pagina in de app. Loop je hem van begin tot eind
door, dan ga je in een paar minuten van installatie naar het serveren van sites.

### Stap 1 - De daemon installeren {#step-1-install-the-daemon}

<ThemedImage light="/images/welcome1-light.webp" dark="/images/welcome1-dark.webp" alt="Onboarding stap 1: de Yerd-daemon installeren en starten" />

De onboarding begint met een introductie van **`yerdd`**, de kleine
achtergrondservice die al het echte werk doet - hij bewaakt PHP-FPM, serveert
je `.test`-sites via HTTP/HTTPS, beantwoordt DNS en draait databases. De app is
alleen een client ervan en **draait nooit als root**.

Klik op **Daemon installeren en starten**. De knop blijft draaien tot de daemon
echt verbinding maakt, wordt dan een groen badge **Actief** en **Doorgaan** komt
vrij. Dit is de enige verplichte stap - alles daarna kun je overslaan.

Met het installeren van de daemon hier worden ook verstandige standaarden voor
het inloggen ingesteld: **de daemon en de app starten allebei bij het
inloggen**, waarbij de **app geminimaliseerd start** in de systeembalk. Je kunt
elk van de drie later wijzigen onder **Instellingen → Opstarten**.

::: tip Goedkeuring op de achtergrond in macOS
Op macOS registreert de daemon zich als **SMAppService**-inlogonderdeel op de
achtergrond (hij staat als "Yerd" in Systeeminstellingen → Inlogonderdelen).
Vraagt macOS je eerst om goedkeuring, dan toont de stap een knop
**Inlogonderdelen openen** die je daarheen brengt. Zodra je hebt goedgekeurd,
maakt hij automatisch verbinding.
:::

### Stap 2 - Een PHP-versie installeren {#step-2-install-a-php-version}

<ThemedImage light="/images/welcome2-light.webp" dark="/images/welcome2-dark.webp" alt="Onboarding stap 2: een PHP-versie installeren" />

Kies een PHP-versie om te installeren - de **nieuwste** is al voor je
geselecteerd, en de **eerste versie die je installeert wordt automatisch je
standaard**. Yerd downloadt een vooraf gebouwde, op zichzelf staande build (dat
kan een minuut of twee duren, zonder voortgangsbalk). Je kunt later altijd
versies toevoegen of wijzigen op de [PHP-pagina](./php-versions).

Nog niet klaar? Klik op **Nu overslaan** en installeer er later een.

### Stap 3 - Een projectenmap parkeren {#step-3-park-a-projects-folder}

<ThemedImage light="/images/welcome3-light.webp" dark="/images/welcome3-dark.webp" alt="Onboarding stap 3: een projectenmap parkeren" />

Wijs Yerd een map met projecten aan en elke submap wordt automatisch
geserveerd op `<name>.test`. Klik op **Map kiezen…**, kies je `~/Sites` (of
waar je projecten ook staan) en je bent klaar. Dit is de snelste manier om in
één keer veel sites te krijgen. Je kunt later ook losse projecten koppelen. Zie
[Sites](./sites) voor het verschil tussen parkeren en koppelen.

Overslaan mag - parkeer een map wanneer je er klaar voor bent.

### Stap 4 - Vertrouwen en systeemtoegang {#step-4-trust-amp-system-access}

<ThemedImage light="/images/welcome4-light.webp" dark="/images/welcome4-dark.webp" alt="Onboarding stap 4: de lokale CA vertrouwen, de .test-resolver installeren en geprivilegieerde poorten binden" />

Voor HTTPS op `.test` en serveren op de standaardpoorten 80/443 heeft Yerd drie
rechten op systeemniveau nodig:

- **De lokale CA vertrouwen**, zodat browsers je `.test`-HTTPS-certificaten
  zonder waarschuwingen accepteren.
- **De `.test`-resolver installeren**, zodat `*.test`-namen naar Yerd
  verwijzen.
- **De geprivilegieerde poorten 80/443 binden** (anders valt Yerd terug op
  `8080`/`8443`).

Gebruik **Alles oplossen** om ze in één keer toe te kennen - het
besturingssysteem vraagt je om je wachtwoord. Deze stap is optioneel. Je kunt
hem later doen vanaf de [Diagnose-pagina](./diagnostics), en tot die tijd werkt
Yerd op hoge poorten. Wat er precies draait en waarom dat veilig is, lees je in
[Verhoging en rechten](./elevation).

::: tip Later terugdraaien
Alles wat je hier toekent, kun je terugdraaien vanuit Diagnose (of met
`sudo yerd unelevate`). Zie [Verhoging en rechten](./elevation) voor de details.
:::

### Stap 5 - Je bent klaar {#step-5-you-re-all-set}

<ThemedImage light="/images/welcome5-light.webp" dark="/images/welcome5-dark.webp" alt="Onboarding stap 5: setup voltooid" />

Dat was het. Klik op **Aan de slag**: Yerd markeert de setup als voltooid en
zet je op het dashboard **Overzicht**.

<ThemedImage light="/images/overview-light.webp" dark="/images/overview-dark.webp" alt="De Yerd-desktop-app, geopend op het Overzicht-dashboard" />

De onboarding verschijnt niet meer op deze machine - de volgende keer opent de
app meteen op het dashboard, of op het scherm **Yerd starten** als de daemon
toevallig gestopt is. Wil je hem ooit opnieuw zien, draai dan
[`yerd uninstall`](../reference/cli/uninstall) om terug te gaan naar een schone
staat en open de app opnieuw. Zie de gids [Functies](./desktop-app) voor de
volledige rondleiding langs elke pagina.

## Je eerste site serveren, beveiligen en controleren {#serve-secure-and-check-on-your-first-site}

Wat je in de onboarding hebt overgeslagen, staat op de eigen pagina in de app:

- **PHP** - installeer of wissel van versie, stel een globale standaard in of
  zet één site vast op een versie.
- **Sites** - parkeer een map, koppel een los project en zet HTTPS per site aan
  of uit.
- **Diagnose** - ken de rechten voor CA, resolver en poorten toe of trek ze in,
  en bekijk een health check met reparaties in één klik.

Open `https://my-app.test` zodra hij geparkeerd of gekoppeld en beveiligd is -
dat was het.

## Verwijderen {#uninstall}

Om Yerd volledig te verwijderen, draai je de kale `uninstall`-opdracht (zonder
subopdracht) vanuit een terminal. Die vraagt om bevestiging en ruimt daarna de
daemon, de PATH-vermelding, alle configuratie, data en downloads en de binaries
op:

```sh
sudo yerd uninstall      # recommended - also reverts the one-time elevate changes
yerd uninstall           # without root - removes everything except the elevate changes
```

Draai hem met **`sudo`**, zodat hij ook de systeemwijzigingen van `elevate` kan
terugdraaien (de CA in je trust store, de `*.test`-resolver en de
poortomleiding op macOS). Die hebben root nodig om ongedaan te maken, en dat
**kan niet meer** zodra de binaries weg zijn - zonder `sudo` waarschuwt yerd je
dus en toont hij de exacte handmatige opdrachten om ze later op te ruimen. Voeg
`--yes` toe om de vraag in scripts over te slaan. Een `.deb`-installatie
verwijder je op de gebruikelijke manier (`sudo apt purge yerd`); de macOS-app
sleep je naar de Prullenmand. Heb je met Homebrew geïnstalleerd, voer dan na
`sudo yerd uninstall` in plaats daarvan `brew uninstall --cask yerd` uit; voeg
`--zap` toe om ook de caches en voorkeuren van de app, de daemon-taak op de
achtergrond en de datamap te verwijderen. `--zap` kan de systeemwijzigingen niet
terugdraaien, dus draai eerst `sudo yerd uninstall`. Alle details staan in de
[referentie voor verwijderen](../reference/cli/uninstall).

## Hoe nu verder {#where-to-next}

- [Functies](./desktop-app) - een rondleiding langs elke pagina van de app.
- [Sites](./sites) - parkeren, koppelen en instellingen per site in detail.
- [PHP-versies](./php-versions) - pools, ini-standaarden en updates.
- [HTTPS en certificaten](./https) en [DNS en .test-domeinen](./dns).
- [Verhoging en rechten](./elevation) - wat de eenmalige setup precies toekent.
- [Installatie zonder interface](./headless) - Yerd op een server draaien zonder de app.
- [CLI-referentie](../reference/cli/) en
  [configuratiereferentie](../reference/configuration) voor alle mogelijkheden.
