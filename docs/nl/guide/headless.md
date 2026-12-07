---
description: Installeer Yerd zonder de desktop-app - alleen de CLI en de daemon - op een Linux- of macOS-server, en laat de daemon bij het opstarten draaien zonder dat er iemand is ingelogd.
---

# Zonder interface (servers) {#headless-install-servers}

De [desktop-app](./getting-started) is de aanbevolen manier om Yerd op je eigen
machine te draaien. Op een **server** - een Linux-VM, een machine in een rack,
een Mac mini die je alleen via SSH bereikt - wil je geen GUI, geen
WebKit/GTK-afhankelijkheden en geen inlogsessie. De **installatie zonder
interface** geeft je alleen de onderdelen die het werk doen:

| Binary | Rol |
|---|---|
| `yerdd` | De [daemon](./daemon): proxy, DNS, PHP-FPM-pools, services. |
| `yerd` | De [CLI](../reference/cli/) - alles wat de app kan, vanuit een terminal. |
| `yerd-helper` | De geauditeerde eenmalige helper voor de paar [stappen met verhoogde rechten](./elevation). |
| `yerd-forward` | Alleen macOS: de poortforwarder achter `sudo yerd elevate ports`. |

Hij draait op dezelfde manier als een desktopinstallatie: **zonder root**. De
daemon draait als jouw gebruiker; `sudo` komt alleen voor bij eenmalige
setupstappen.

::: info Ondersteunde platforms
Linux **x86-64** en **arm64** met **glibc 2.34 of nieuwer** en `systemd`
(bijv. Ubuntu 22.04, Debian 12, RHEL/Rocky 9, Fedora, Arch of nieuwer), en
macOS op **Apple Silicon**. musl-distributies zoals Alpine, oudere glibc
(Debian 11, Ubuntu 20.04), Intel-Macs en Windows worden niet ondersteund. Het
installatiescript controleert de glibc-versie voordat het iets downloadt.
:::

## Installeren {#install}

Draai het installatiescript als **je normale gebruiker** (niet als root):

```sh
curl -fsSL https://yerd.app/install.sh | sh
```

Het script:

1. Detecteert je besturingssysteem en architectuur.
2. Downloadt de bijbehorende tarball zonder interface voor de nieuwste
   **stabiele** release.
3. Controleert de download tegen de `SHA256SUMS` van de release.
4. Installeert de binaries in `~/.yerd/bin`.
5. Herstart de daemon op de nieuwe versie als je het script opnieuw draaide om
   te upgraden en de daemon van deze installatie draait: via de systemd-unit
   `yerd` op Linux, ter plekke op macOS. Een daemon die je op Linux met de hand
   hebt gestart, blijft draaien; die herstart je zelf.
6. Draait `yerd path install`, zodat `yerd` (en de `php`/`composer`-shims) in je
   `PATH` staan. Open een nieuwe shell, of `source` je shellprofiel, om dat op
   te pikken.

Het weigert te draaien als root, weigert op Linux zonder glibc 2.34+ en weigert
als de desktop-app al geïnstalleerd is
(zie [Naast de desktop-app](#coexisting-with-the-desktop-app)).

### Opties {#options}

Zet deze omgevingsvariabelen aan de `sh`-kant van de pipe:

| Variabele | Effect |
|---|---|
| `YERD_VERSION=<tag>` | Installeer een specifieke release (bijv. `v2.2.0`, of een release candidate zoals `v2.2.0-rc.1`; de `v` vooraan is optioneel) in plaats van de nieuwste stabiele. Downloads komen van `files.yerd.app`. |
| `YERD_INSTALL_DIR=<dir>` | Installeer ergens anders dan in `~/.yerd/bin`. Kies een map die van jou is, zodat self-update nooit root nodig heeft. Het pad mag geen spaties, `%`, `$`, aanhalingstekens of backslashes bevatten (systemd zou die in de opdrachtregel van de service herschrijven), dus het script weigert zo'n pad. |
| `YERD_NO_MODIFY_PATH=1` | Laat je shellprofiel ongemoeid; voeg de installatiemap zelf aan `PATH` toe. |

```sh
curl -fsSL https://yerd.app/install.sh | YERD_VERSION=v2.2.0 sh
```

::: tip Nog geen stabiele build zonder interface?
Zonder `YERD_VERSION` kijkt het script alleen naar de nieuwste **stabiele**
release en valt het nooit terug op een release candidate. Heeft die release
geen tarball zonder interface voor jouw platform, dan stopt het en vraagt het je
`YERD_VERSION` in te stellen.
:::

### Handmatig installeren {#installing-by-hand}

Elke release op de [releasepagina](https://github.com/forjedio/yerd/releases)
heeft één tarball per platform:

| Platform | Tarball |
|---|---|
| Linux (x86-64) | `Yerd_Linux_x86_64_v<ver>.headless.tar.gz` |
| Linux (arm64) | `Yerd_Linux_Arm64_v<ver>.headless.tar.gz` |
| macOS (Apple Silicon) | `Yerd_MacOS_AppleSilicon_v<ver>.headless.tar.gz` |

Elke tarball pakt uit naar een map `yerd/` met de binaries en een klein bestand
`yerd-install-receipt`. Controleer hem tegen `SHA256SUMS` (en, als je
[minisign](https://jedisct1.github.io/minisign/) hebt, tegen de `.minisig`) en
kopieer dan de inhoud van de **hele** map, inclusief de receipt, naar een map die
van jou is:

```sh
tar -xzf Yerd_Linux_x86_64_v<ver>.headless.tar.gz
mkdir -p ~/.yerd/bin
cp yerd/* ~/.yerd/bin/
~/.yerd/bin/yerd path install
```

::: warning Bewaar de receipt
Aan `yerd-install-receipt` herkent Yerd een installatie zonder interface.
Self-update gebruikt hem om de tarball zonder interface op te halen in plaats
van het pakket van de desktop-app, en `yerd daemon install` weigert zonder te
draaien. Laat hem naast de binaries staan. Zonder receipt gaat Yerd uit van een
desktopinstallatie, en weigert `yerd update` bij te werken in plaats van het
desktoppakket over je binaries zonder interface heen te installeren.
Installeer opnieuw met het script om hem terug te zetten.
:::

## De daemon als service draaien {#run-the-daemon-as-a-service}

De CLI start de daemon niet uit zichzelf. Registreer hem één keer als service
en hij start nu **en bij elke boot**, of er nu iemand inlogt of niet.

### Linux {#linux}

```sh
yerd daemon install
```

Als jouw gebruiker (nooit met `sudo`) doet dit het volgende:

- het schrijft de systemd-user-unit `~/.config/systemd/user/yerd.service`,
- het draait `systemctl --user enable --now yerd`,
- het zet **lingering** aan voor je account (`loginctl enable-linger`), zodat je
  user services bij het opstarten starten en blijven draaien nadat je uitlogt.

Draait er al een `yerdd` die je met de hand hebt gestart, dan wordt die eerst
gestopt.

Sommige distributies laten alleen een beheerder lingering aanzetten. In dat
geval meldt de opdracht dat; draai de regel die hij toont:

```sh
sudo loginctl enable-linger "$USER"
```

Beheer hem zoals elke user service:

```sh
systemctl --user status yerd
journalctl --user -u yerd -f
```

### macOS {#macos}

```sh
sudo ~/.yerd/bin/yerd daemon install
```

Een LaunchAgent voor de inlogsessie (wat de desktop-app gebruikt) draait pas als
iemand op de Mac inlogt. Daarom registreert een installatie zonder interface in
plaats daarvan een **LaunchDaemon**: een `/Library/LaunchDaemons/dev.yerd.daemon.plist`
van root, geschreven door de geauditeerde `yerd-helper`, met `UserName` ingesteld
op **jou**. launchd start hem bij het opstarten, maar `yerdd` draait nog steeds
als jouw gebruiker, nooit als root. De `sudo` is alleen nodig om die plist te
schrijven, hetzelfde model als `sudo yerd elevate ports`.

Draait er nog een `yerdd` die je met de hand hebt gestart, dan weigert de
opdracht. Draai eerst `yerd daemon stop` (als jezelf, zonder `sudo`).

::: tip Waarom het absolute pad?
`sudo` zet `PATH` terug naar een vaste `secure_path` waar `~/.yerd/bin` niet in
staat, dus `sudo yerd …` vindt de binary niet. Gebruik het volledige pad voor
elke `sudo`-opdracht op deze pagina.
:::

::: warning FileVault blokkeert onbeheerd opstarten
Met FileVault aan (de standaard op nieuwe Macs) wacht een Mac met Apple Silicon
na een herstart tot de schijf ontgrendeld is, en tot die tijd kan de daemon niet
starten. Op macOS 26 of nieuwer met Inloggen op afstand aan kun je hem op afstand
ontgrendelen door via SSH in te loggen. Op oudere macOS-versies draait er niets,
zelfs SSH niet, tot iemand hem op de Mac zelf ontgrendelt. Hoe dan ook moet
iemand hem ontgrendelen, dus zet FileVault uit voor een echt onbeheerde server.
Wil je het aan laten, herstart dan met `sudo fdesetup authrestart`, dat de schijf
één keer ontgrendelt voor de volgende boot.
:::

::: warning Houd sites buiten beschermde mappen
De privacybeveiliging van macOS (TCC) bewaakt `~/Documents`, `~/Desktop` en
`~/Downloads`. Een daemon op de achtergrond kan de vraag om toegang niet tonen,
dus sites in die mappen falen met fouten over rechten. Zet projecten ergens
anders neer (bijv. `~/Sites`), of geef `yerdd` **Volledige schijftoegang** in
Systeeminstellingen → Privacy en beveiliging.
:::

### Starten en stoppen {#start-and-stop}

```sh
yerd daemon stop                     # stop it (it stays down until started)
yerd daemon start                    # Linux
sudo ~/.yerd/bin/yerd daemon start   # macOS: starting a LaunchDaemon needs root
yerd restart daemon                  # restart in place, no sudo on either OS
```

`yerd daemon stop` draait altijd als jou, zonder `sudo`. De service start bij de
volgende boot gewoon weer. Op macOS start `sudo … daemon start` alleen een job
die voor deze installatie en jouw account is geregistreerd; de job van een
andere installatie blijft ongemoeid.

## PHP en sites opzetten {#set-up-php-and-sites}

Vanaf hier is alles de normale CLI. Een minimale eerste run:

```sh
yerd install php 8.5
yerd use 8.5
yerd park ~/Sites
yerd status
```

Zie de [CLI-referentie](../reference/cli/) voor de rest.

## Verhoging via SSH {#elevation-over-ssh}

`sudo yerd elevate` werkt via SSH, met het absolute pad:

```sh
sudo ~/.yerd/bin/yerd elevate            # trust, resolver, ports
sudo ~/.yerd/bin/yerd elevate ports      # just 80/443
```

Wat elke stap doet, staat in [Verhoging en rechten](./elevation). Een paar
dingen zijn specifiek voor servers:

- **Poorten op Linux.** `elevate ports` geeft `~/.yerd/bin/yerdd` de capability
  `cap_net_bind_service`. File capabilities verdwijnen telkens als de binary
  wordt vervangen, dus **na elke self-update** valt de daemon terug op
  `8080`/`8443` tot je opnieuw `sudo ~/.yerd/bin/yerd elevate ports` draait en
  daarna `yerd restart daemon` (de capability geldt vanaf de volgende start van
  `yerdd`). Had de daemon de capability vóór de update, dan herinnert de updater
  je eraan.
- **Homemappen met `nosuid`.** Is `/home` gemount met `nosuid`, dan negeert de
  kernel daar file capabilities en blijft de daemon op `8080`/`8443`. Leef met de
  hoge poorten, of installeer met `YERD_INSTALL_DIR` naar een map op een
  bestandssysteem zonder `nosuid`.
- **CA-vertrouwen op macOS vereist een lokale sessie.** Sinds macOS 11 verschijnt
  er een bevestigingsvenster als je een certificaat vertrouwt, en een SSH-sessie
  heeft geen scherm om dat op te tonen. Daarom kan `elevate trust` daar niet
  voltooien. Dit raakt alleen HTTPS-verzoeken die *op de server zelf* worden
  gedaan. Vertrouw de CA één keer vanuit een lokale sessie of een sessie via
  Scherm delen, of sla het over.

### Sites bereiken vanaf andere machines {#reaching-sites-from-other-machines}

Een server zonder interface wordt meestal vanaf een andere machine bekeken.
Gebruik [delen via LAN](../reference/cli/lan) om `.test`-sites in je netwerk
beschikbaar te maken, en `yerd remote-setup` om elk clientapparaat de CA van
Yerd te laten vertrouwen en `.test` te laten resolven. Zo krijgen clients HTTPS
zonder browserwaarschuwingen, wat de server zelf ook vertrouwt.

## Bijwerken {#updating}

```sh
yerd update          # check
yerd update --yes    # download, verify, install, restart
```

Een installatie zonder interface wordt **ter plekke** bijgewerkt. De daemon
downloadt de tarball zonder interface voor je platform en controleert de
SHA-256 en de minisign-handtekening. De CLI controleert de handtekening nog een
keer, vervangt elke binary atomair in je installatiemap (met een back-up, en
draait alles terug als een stap mislukt) en herstart de daemon. Voegt een
nieuwere release een bestand aan de tarball toe, dan wordt dat naast de rest
geïnstalleerd. Je installatiemap is van jou, dus `sudo` is niet nodig. Kanalen
(`--edge`/`--stable`) werken zoals beschreven in [Automatisch bijwerken](../reference/cli/update).

Gebruik je de poorten 80/443 op Linux, draai dan daarna
`sudo ~/.yerd/bin/yerd elevate ports` en vervolgens `yerd restart daemon`
([waarom](#elevation-over-ssh)).

## Naast de desktop-app {#coexisting-with-the-desktop-app}

Draai op één machine **óf** een installatie zonder interface **óf** de
desktop-app, niet allebei. Ze delen dezelfde daemon, socket en configuratie, dus
Yerd weigert ze te mengen in plaats van te gokken:

- `install.sh` weigert als `Yerd.app` in `/Applications` of `~/Applications`
  staat (macOS), of als `/usr/bin/yerdd` bestaat (Linux).
- `yerd daemon install` weigert als de desktop-app of de daemonregistratie
  daarvan aanwezig is.
- `yerd update` weigert als de CLI die je draaide en de daemon bij verschillende
  installaties horen, en vertelt je welke `yerd` je moet gebruiken.

Wil je overstappen, [verwijder](#uninstall) dan de ene voordat je de andere
installeert.

## Verwijderen {#uninstall}

```sh
sudo ~/.yerd/bin/yerd uninstall
```

Net als bij het verwijderen van de desktop-app stopt dit de daemon en verwijdert
het je configuratie, data en de binaries in `~/.yerd/bin`, inclusief de
receipt. Op Linux verwijdert het ook de systemd-user-unit `yerd`. Draai je het
met `sudo`, dan worden ook eventuele `elevate`-wijzigingen teruggedraaid en
wordt op macOS de LaunchDaemon `dev.yerd.daemon` verwijderd.

Op Linux kun je `yerd uninstall` zonder `sudo` draaien. Het verwijdert alles wat
het kan en toont de opdrachten om de `elevate`-wijzigingen zelf terug te
draaien. Op macOS is `sudo` **verplicht** zodra `yerd daemon install` de
LaunchDaemon heeft geregistreerd. Zonder `sudo` weigert de opdracht voordat er
iets verandert, omdat launchd de daemon anders steeds zou herstarten terwijl
zijn bestanden worden verwijderd.

Op Linux blijft lingering aan staan, omdat andere user services ervan
afhankelijk kunnen zijn. Zet het zelf uit als niets anders het nodig heeft:

```sh
sudo loginctl disable-linger "$USER"
```

Zie de [referentie voor verwijderen](../reference/cli/uninstall) voor de
volledige lijst.
