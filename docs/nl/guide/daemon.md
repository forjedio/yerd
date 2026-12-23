# De daemon {#the-daemon}

`yerdd` is een onbevoegd achtergrondproces per gebruiker dat alles beheert wat Yerd tijdens het draaien doet: de reverse proxy die `.test`-requests beantwoordt, de ingebouwde DNS-responder voor `*.test` en de bewaakte PHP-FPM-pools. De `yerd`-CLI en de desktop-app zijn dunne clients die er via een lokale socket mee praten; ze bouwen de logica nooit zelf na.

::: info Eén bron van waarheid
De daemon beheert de configuratie en de actieve routeringstabel. Als je `yerd link` of `yerd secure` uitvoert, stuurt de CLI een request, valideert de daemon het, slaat het op in `yerd.toml` en wisselt het zijn router in het geheugen om. De CLI en de GUI kunnen het dus nooit oneens zijn. Zie [Sites](./sites) en het [IPC-protocol](/developer/ipc-protocol).
:::

Voor de interne architectuur (taakopbouw, shutdown-kanaal, volgorde van locks) zie je [yerdd internals](/developer/binaries/yerdd).

## Wat de daemon beheert {#what-the-daemon-owns}

`yerdd serve` start en bewaakt:

| Subsysteem | Wat het doet |
|---|---|
| Reverse proxy | Een proxy op basis van `hyper` + `tokio-rustls` op de HTTP-/HTTPS-poorten, die elke `.test`-host naar zijn site en PHP-pool routeert. Zie [HTTPS en certificaten](./https). |
| DNS-responder | Een resolver die alleen op loopback luistert en `*.test` beantwoordt. Zie [DNS en .test-domeinen](./dns). |
| PHP-FPM-pools | Eén bewaakte pool per geïnstalleerde PHP-versie, gestart wanneer nodig. Zie [PHP-versies](./php-versions). |
| IPC-server | Een listener op een Unix-socket voor de CLI en de desktop-app. Zie [de desktop-app](./desktop-app). |
| Updatecontrole | Zoekt elke 12 uur naar nieuwere PHP-patchreleases (en met dezelfde timer naar nieuwere Node-patches, zolang er een Node-release is geïnstalleerd), en ongeveer elke 4 uur naar nieuwere Yerd-releases (direct gecontroleerd als de gegevens verouderd zijn wanneer de desktop-app start). Alleen meldingen: hij installeert nooit iets. |
| Lokale CA | Laadt (of genereert bij de eerste start) de lokale certificaatautoriteit waarmee certificaten per site worden uitgegeven. |

Dit draait allemaal als jij, nooit als root. De enige handelingen die rechten nodig hebben (de CA vertrouwen, de systeemresolver configureren, de poortcapability toekennen) worden eenmalig afgehandeld door een aparte, geauditeerde helper. Zie [Verhoging en rechten](./elevation).

## De daemon draaien {#running-the-daemon}

Er is één commando: `serve`, dat op de voorgrond draait.

```sh
yerdd serve
```

Twee flags:

| Flag | Effect |
|---|---|
| `-v`, `--verbose` | Meer uitvoer. `-v` is debug, `-vv` is trace. Herhaalbaar. |
| `-c`, `--config <PATH>` | Gebruikt een configuratiebestand op een eigen pad in plaats van de standaard `yerd.toml`. |

```sh
# Debug logging and a custom config
yerdd serve -v --config ~/my-yerd.toml
```

`yerdd` zonder subcommando is gelijk aan `yerdd serve` met de standaardwaarden.

::: tip Meestal start je yerdd niet met de hand
Bij een normale installatie laat je de app (of de servicemanager van je OS) hem draaiende houden (zie hieronder). De kale vorm `yerdd serve &` is handig als je vanuit de broncode draait en bij debuggen; dan bindt hij `8080`/`8443`.
:::

### De CLI start hem niet automatisch {#the-cli-does-not-auto-start-it}

De `yerd`-CLI is puur een client. Draait de daemon niet, dan falen commando's meteen in plaats van hem stilletjes te starten:

```text
daemon not running - start `yerdd`
```

Start `yerdd` (via je servicemanager of met `yerdd serve &`) voordat je de CLI gebruikt. `yerd doctor` meldt ook een gestopte daemon. Zie [Diagnose](./diagnostics).

## Automatisch starten {#autostart}

Hoe automatisch starten is ingericht, hangt af van je platform en van of je de desktop-app of de [installatie zonder interface](./headless) hebt gekozen. De secties hieronder beschrijven de desktop-app; een installatie zonder interface registreert de daemon zelf met `yerd daemon install` (zie [Installaties zonder interface](#headless-installs)).

::: tip De daemon starten vanuit de app is begrensd
Als de desktop-app de daemon start, bij het inloggen of via de knop Starten in de tray, begrenst hij de onderliggende serviceaanroep op 15 seconden. Een vastgelopen `launchctl`- of `systemctl`-aanroep kan de app dus niet eindeloos laten hangen; daarna meldt de app een time-out in plaats van eeuwig te blijven draaien.
:::

### Linux: systemd-gebruikersservice {#linux-systemd-user-service}

Yerd gebruikt een systemd-`--user`-unit met de naam `yerd`. De app schrijft die naar `~/.config/systemd/user/yerd.service` als je de daemon start of "Daemon starten bij inloggen" inschakelt; je installeert hem niet met de hand. Hij ziet er zo uit:

```ini
[Unit]
Description=Yerd local PHP development daemon

[Service]
Type=simple
ExecStart=/usr/bin/yerdd serve
Restart=on-failure

[Install]
WantedBy=default.target
```

Schakel hem in en start hem als je eigen gebruiker (nooit met `sudo`):

```sh
systemctl --user daemon-reload      # only for a freshly-dropped unit
systemctl --user enable --now yerd
```

`Restart=on-failure` haalt de daemon terug na een crash, maar niet na een nette afsluiting (bijv. een bewuste stop).

::: tip Laat hem draaien na het uitloggen
Een gebruikersservice stopt als je laatste sessie eindigt, tenzij lingering aan staat:

```sh
loginctl enable-linger "$USER"
```
:::

::: info 80/443 binden zonder rechten
Bij een installatie via een Linux-pakket (de post-install van de `.deb` of het `.install`-scriptlet van het Arch-pakket) geeft die stap `yerdd` de capability `cap_net_bind_service`, zodat de onbevoegde daemon 80/443 kan binden. Bij elke upgrade wordt die opnieuw toegepast (de pakketbeheerder vervangt de binary en wist daarmee de bestandscapabilities). Zonder de capability valt de daemon terug op `8080`/`8443` en laat `yerd doctor` je dat weten. Zie [Verhoging en rechten](./elevation).
:::

#### Een unit uit de systeemconfiguratie {#a-unit-from-the-system-configuration}

Als `/etc/systemd/user/yerd.service` bestaat (geleverd door een beheerder of door een declaratief systeem zoals NixOS), gebruikt Yerd die unit. De app schrijft dan geen eigen unit, want een unit in `~/.config/systemd/user` zou hem overschaduwen. Als je de daemon vanuit de app start of `yerd daemon install` uitvoert, verwijdert Yerd ook een unit die het daar eerder heeft geschreven, maar houdt het een unit die je zelf hebt aangepast.

Een unit die je hebt aangepast, overschaduwt de systeemunit nog steeds, dus systemd voert `/etc/systemd/user/yerd.service` niet uit. De app beheert je unit niet: de instelling **Yerd-daemon starten bij inloggen** blijft alleen-lezen, en je schakelt de unit in of uit met `systemctl --user`. Wil je de systeemunit gebruiken, verwijder of verplaats dan `~/.config/systemd/user/yerd.service`, laad systemd opnieuw en herstart de daemon:

```sh
systemctl --user daemon-reload
systemctl --user restart yerd
```

Zolang systemd de systeemunit uitvoert, bepaalt de systeemconfiguratie of de daemon bij het inloggen start (op NixOS via `wantedBy`), dus de app-instelling **Yerd-daemon starten bij inloggen** is alleen-lezen. `yerd daemon install` werkt anders: het voert `systemctl --user enable --now yerd` uit. Als de `[Install]`-sectie van de unit hem aan een login-target koppelt (bijvoorbeeld `WantedBy=default.target`, of `RequiredBy=` met zo'n target), start de daemon daardoor bij het inloggen van je gebruiker. Heeft de unit zo'n regel niet (NixOS-units hebben geen `[Install]`-sectie), dan start het commando alleen de daemon.

Als elke versie van Yerd in een nieuwe map wordt geïnstalleerd, stel dan in de unit ook `YERD_CLI` in op een pad dat niet verandert, zoals `/run/current-system/sw/bin/yerd`. De beheerde commando's `php`, `node` en `composer` linken dan naar dat pad, zodat ze blijven werken nadat een oude versie is verwijderd. Het moet een absoluut pad zijn naar een bestaand bestand met de naam `yerd`. Anders logt de daemon een waarschuwing en linkt hij ze naar de `yerd` naast `yerdd`.

### macOS {#macos}

De app **bevat de daemon** en registreert hem als **`SMAppService`**-achtergrondagent. Hij verschijnt dus als **Yerd** in Systeeminstellingen → Algemeen → Inlogonderdelen → Sta toe op de achtergrond (toegeschreven aan de app, met zijn icoon, niet aan het ondertekeningsteam). Beheer hem via **Instellingen → "Yerd-daemon starten bij inloggen"** in de app; Starten/Stoppen/Herstarten in het traymenu bedienen het draaiende proces voor de huidige sessie.

::: tip Eerste goedkeuring
De eerste keer dat de daemon zich registreert, vraagt macOS je misschien om Yerd in te schakelen in Inlogonderdelen. De app toont een banner met een knop die je er direct naartoe brengt. Een LaunchAgent draait als jouw gebruiker, in lijn met Yerds aanpak zonder root.
:::

::: info Zelfherstel na een upgrade
Een upgrade van de app, ter plekke of automatisch, vervangt de hele bundle, maar verplaatst daarmee niet de registratie bij launchd. Zonder ingrijpen zou die de `yerdd` van vóór de upgrade blijven draaien. Daarom vergelijkt de app bij elke start zijn eigen versie met de versie die de daemon het laatst heeft geregistreerd:

- Is de appversie hoger geworden, dan forceert hij een nieuwe `SMAppService`-registratie die naar de nieuwe bundle wijst (afmelden en dan opnieuw registreren), zodat launchd de bijgewerkte binary oppakt.
- Is de registratie al actueel maar is launchd de job toch kwijtgeraakt (`SMAppService` meldt hem nog als `.enabled`, maar door een crash of een handmatige `bootout` is er geen actieve job meer), dan forceert de app dezelfde herregistratie, ook al is de versie niet veranderd. Een gewone kickstart kan een job die launchd kwijt is namelijk niet opnieuw aanmaken.
- Is de draaiende app *ouder* dan de versie die de daemon heeft geregistreerd, dan weigert hij die opnieuw te configureren of af te melden. Een verouderde of gedowngradede appbuild kan een nieuwere daemon zo nooit terugzetten.

Pogingen tot zelfherstel en hun resultaat worden toegevoegd aan `{cache}/yerd-gui-repair.log`. Het diagnostiekpaneel van de desktop-app volgt dat bestand en neemt het op in "Diagnostiek kopiëren", naast de eigen logs van de daemon. Zie [Diagnose](./diagnostics).
:::

Wil je vanuit de broncode of de terminal draaien zonder de app, start de daemon dan direct:

```sh
yerdd serve &
```

### Installaties zonder interface {#headless-installs}

Een [installatie zonder interface](./headless) heeft geen app om de daemon te registreren, dus dat doet de CLI:

```sh
yerd daemon install                      # Linux, as your user
sudo ~/.yerd/bin/yerd daemon install     # macOS
```

- **Linux** schrijft dezelfde unit `~/.config/systemd/user/yerd.service` als hierboven (wijzend naar de `yerdd` van de installatie zonder interface), voert `systemctl --user enable --now yerd` uit en zet lingering aan, zodat hij bij het opstarten start zonder dat er iemand is ingelogd. Laat je distributie alleen een beheerder lingering aanzetten, dan toont het commando de regel `sudo loginctl enable-linger <user>` die je moet uitvoeren.
- **macOS** kan geen LaunchAgent gebruiken, want die draait pas als iemand op de Mac inlogt. In plaats daarvan schrijft `yerd-helper` een LaunchDaemon van root, `/Library/LaunchDaemons/dev.yerd.daemon.plist`, met `UserName` ingesteld op jou. launchd start hem dan bij het opstarten, maar `yerdd` draait nog steeds als jouw gebruiker.

Daarna bedien je hem met `yerd daemon start` en `yerd daemon stop` (op macOS heeft `start` `sudo` nodig, omdat de job in het systeemdomein van launchd staat). Zie [Daemonbeheer](../reference/cli/daemon).

## Levenscyclus: starten, stoppen, herstarten {#lifecycle-start-stop-restart}

Onder systemd (Linux):

```sh
systemctl --user start yerd        # start
systemctl --user stop yerd         # stop
systemctl --user restart yerd      # restart
systemctl --user status yerd       # is it running?
```

Als je hem met de hand draait, sluit de daemon netjes af bij `Ctrl-C` (`SIGINT`) of `SIGTERM`: hij stuurt een shutdown naar elk subsysteem, geeft elk ervan even de tijd om af te ronden, stopt de PHP-FPM-pools, geeft zijn lock vrij en sluit af.

```sh
# Foreground: press Ctrl-C
# Backgrounded with `yerdd serve &`:
kill "$(pgrep -x yerdd)"           # sends SIGTERM
```

### Herstarten via de CLI {#restarting-via-the-cli}

Om de daemon zonder je servicemanager te herstarten:

```sh
yerd restart daemon
```

Dit onderbreekt alle sites even (en ook de verbinding van het commando zelf). De daemon sluit netjes af en voert zichzelf daarna ter plekke opnieuw uit (zelfde PID, zelfde argumenten), dus het werkt hetzelfde of hij nu bewaakt wordt of niet.

::: tip Configuratie herladen of herstarten
Voor dagelijkse wijzigingen is een volledige herstart zelden nodig. Wijzigingen aan sites, PHP-versies en HTTPS gaan via IPC en werken meteen, omdat de daemon geparkeerde mappen opnieuw scant en zijn router live omwisselt. Gebruik `yerd restart daemon` als je iets wijzigt dat alleen bij het starten wordt gelezen, zoals `dns_port` (die vast moet blijven, zodat een geïnstalleerde resolverconfiguratie ernaar blijft wijzen). Zie de [Configuratiereferentie](../reference/configuration).
:::

## Bescherming tegen meerdere instanties {#single-instance-protection}

Er draait maar één `yerdd` per gebruiker. Bij het starten zet hij zijn runtimemap strikt op `0o700` en neemt hij een exclusieve advisory lock op `<runtime>/yerd.lock` (in `flock`-stijl op Linux/macOS). De lock blijft vastgehouden zolang de daemon draait en wordt bij afsluiten vrijgegeven.

Een tweede instantie faalt meteen in plaats van om de socket te racen:

```text
another yerdd is already running (lock held at …/yerd.lock)
```

Dat is exitcode 75 (`EX_TEMPFAIL`). Andere startfouten gebruiken codes in sysexits-stijl:

| Code | Betekenis | Oorzaak |
|---|---|---|
| `0` | Gelukt | Nette afsluiting |
| `70` | `EX_SOFTWARE` | Algemene fout (DNS/proxy/PHP/IPC) |
| `71` | `EX_OSERR` | Platform- of TLS-fout |
| `74` | `EX_IOERR` | I/O-fout in het bestandssysteem |
| `75` | `EX_TEMPFAIL` | Er draait al een andere `yerdd` |
| `78` | `EX_CONFIG` | Fout in de configuratie of de kernvalidatie |

::: tip "Draait al", maar er wordt niets geserveerd?
Een oud proces houdt de lock nog vast. Controleer `pgrep -x yerdd`, stop het proces en start opnieuw. De runtimemap bevat ook de IPC-socket (`yerd.sock`), die als toegangsgrens is afgeschermd voor jouw gebruiker.
:::

## Logging {#logging}

`yerdd` gebruikt `tracing` en schrijft tegelijk naar twee bestemmingen: een compacte stroom naar stderr en een blijvend, dagelijks roterend bestand op `{cache}/yerdd.<date>.log` (zie [Waar de daemon zijn bestanden bewaart](#where-the-daemon-keeps-its-files)). Het bestand wordt altijd geschreven, bij elke run, ongeacht hoe de daemon is gestart en of er iets stderr opvangt. Bij rotatie blijven hooguit 3 dagen aan bestanden bewaard; oudere worden automatisch opgeruimd. Het detailniveau volgt de `-v`-flags en geldt voor beide bestemmingen:

| Flag | Niveau |
|---|---|
| (geen) | `INFO` |
| `-v` | `DEBUG` |
| `-vv` | `TRACE` |

Op het standaardniveau is het loggen per query van de DNS-server begrensd op `WARN`. Anders zou hij elke binnenkomende lookup loggen (ook de routinematige `NXDomain`-resultaten voor niet-`.test`-namen die je OS doorstuurt) en het log overspoelen. Verhoog je het detailniveau, dan vervalt die grens en kun je het DNS-verkeer volgen.

Waar stderr terechtkomt, hangt af van hoe de daemon is gestart:

- Onder systemd (Linux) gaat stderr naar de journal:

  ```sh
  journalctl --user -u yerd -f
  ```

- Draai je hem met de hand, dan verschijnt stderr in je terminal. Stuur het om als je het wilt bewaren:

  ```sh
  yerdd serve > ~/yerd.log 2>&1 &
  ```

::: tip De logfile blijft bestaan, ook als stderr verloren gaat
Onder launchd of systemd kan een mislukte start niets bruikbaars op stderr achterlaten. `yerdd.<date>.log` wordt hoe dan ook geschreven, dus daar kijk je eerst. Een crash of een startfout (een ongeldige configuratie, een runtime die niet kan worden opgebouwd) komt daarin terecht, ook als niets de stderr van het proces opving. Kan de cachemap niet worden bepaald of aangemaakt, dan valt de daemon terug op alleen stderr in plaats van niet te starten.
:::

::: info Diagnose in plaats van ruwe logs
Voor een snel beeld van de gezondheid gebruik je liever `yerd status` (daemon, poorten, DNS, CA-vertrouwen, PHP-pools met PID/RAM, belasting) of `yerd doctor` dan dat je logs doorleest. Beide bevragen de draaiende daemon via IPC. Zie [Diagnose](./diagnostics).
:::

## Waar de daemon zijn bestanden bewaart {#where-the-daemon-keeps-its-files}

`yerdd` bepaalt bij het starten een klein aantal mappen per gebruiker (op basis van XDG op Linux, de equivalenten op macOS):

| Map | Bevat |
|---|---|
| config | `yerd.toml` (de leidende configuratie) |
| data | De lokale CA (`ca.cert.pem`, `ca.key.pem`) en uitgegeven leaf-certificaten |
| state | Langlevende state |
| cache | Downloads, andere opnieuw te genereren bestanden en de roterende `yerdd.<date>.log` |
| runtime | De IPC-socket (`yerd.sock`) en de lock voor één instantie (`yerd.lock`) |

De runtimemap is beveiligingsgevoelig: hij wordt geforceerd op `0o700` gezet en de IPC-socket is beperkt tot jouw gebruiker, omdat de rechten op map en socket de enige toegangscontrole op de socket zijn. De private key van de CA is alleen voor de eigenaar toegankelijk; het CA-certificaat is voor iedereen leesbaar, maar nooit schrijfbaar voor groep of wereld, zodat de trust-helper het accepteert.

::: warning Draai yerdd nooit als root
Yerd draait bewust zonder root. Draaien als root maakt bestanden van root aan in je config-, data- en runtimemappen en doorbreekt de grens van de rechten. Als een commando rechten nodig heeft, verhoogt Yerd alleen voor die ene stap een kleine, geauditeerde helper. Zie [Verhoging en rechten](./elevation).
:::

## Zie ook {#see-also}

- [Aan de slag](./getting-started): installeren en de eerste start
- [Diagnose](./diagnostics): `status` en `doctor`
- [Configuratiereferentie](../reference/configuration): elke sleutel in `yerd.toml`
- [CLI-referentie](../reference/cli/): alle `yerd`-commando's
- [yerdd internals](/developer/binaries/yerdd): opstartbedrading, shutdown-kanaal, volgorde van locks
- [IPC-protocol](/developer/ipc-protocol): hoe clients met de daemon praten
- Broncode: [`bin/yerdd` op GitHub](https://github.com/forjedio/yerd/tree/main/bin/yerdd)
