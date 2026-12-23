# Automatisch bijwerken {#self-update}

Het kale `yerd update`-commando (zonder subcommando) controleert of er een
nieuwere versie van Yerd zelf is en installeert die desgewenst. `yerd update php`
is een ander commando, dat een geïnstalleerde PHP-versie bijwerkt; zie [PHP](./php).

| Commando | Beschrijving |
| --- | --- |
| `yerd update` | Controleren op een nieuwere Yerd in je ingestelde kanaal en die melden. Installeert niets. |
| `yerd update --yes` | Controleren, daarna de update downloaden, verifiëren en installeren, en de daemon herstarten. |
| `yerd update --edge` / `--stable` | Voor deze keer controleren (of, met `--yes`, toepassen) tegen het edge- of stable-kanaal. |
| `yerd update --edge --yes` / `--stable --yes` | Het opgegeven kanaal ook opslaan als je standaard. |
| `yerd update --yes --force` | Een downgrade toestaan (bijv. van een nieuwere pre-release terug naar stable). |

```sh
yerd update                    # check only, using your saved channel
yerd update --edge              # check against edge, without changing your saved channel
yerd update --yes               # check and install on your saved channel
yerd update --edge --yes        # switch to (and install from) the edge channel
```

## Kanalen {#channels}

Yerd heeft twee releasekanalen, opgeslagen als `update_channel` in
[`yerd.toml`](../configuration) (standaard `"stable"`):

- **`stable`**: de hoogste uitgebrachte versie die geen pre-release is.
- **`edge`**: de hoogste uitgebrachte versie, inclusief pre-releases / release
  candidates.

`--edge`/`--stable` overschrijven het opgeslagen kanaal **alleen voor deze
aanroep**. Voeg `--yes` toe en de overschrijving wordt ook je nieuwe opgeslagen
standaard. Een run die alleen controleert (zonder `--yes`) raakt je opgeslagen
voorkeur nooit aan, maar print wel een herinnering dat hij een ander kanaal toont
dan het kanaal dat de volgende keer gebruikt wordt.

Het stable-kanaal installeert nooit een **downgrade**: draai je een pre-release
die al nieuwer is dan de laatste stable, dan meldt `yerd update --yes` (zonder
`--edge`) dat je voorloopt op stable en blijft alles zoals het is. `--force`
(dat `--yes` vereist) is de uitweg voor dat geval, al is een automatische
downgrade nog niet geïmplementeerd: het commando meldt dat nu alleen.

## Wat `--yes` doet {#what-yes-does}

1. Slaat de kanaaloverschrijving op, als `--edge`/`--stable` is opgegeven.
2. Vraagt de daemon het kanaal te controleren (`yerd_ipc::Request::CheckUpdate`).
   Is er niets beschikbaar, dan meldt het dat en sluit af met `0`; er wordt niets
   gedownload.
   Komen de gegevens van de updateserver niet overeen met de handtekening
   (bijvoorbeeld een CDN-node die een release nog niet heeft), dan meldt het dat
   de update-informatie niet gecontroleerd kon worden en sluit af met `1` zonder
   iets te downloaden. Probeer het over een paar minuten opnieuw.
3. Anders vraagt het de daemon het artefact van de doelrelease te downloaden en te
   verifiëren (`Request::StageUpdate`): de daemon haalt het platformspecifieke
   asset op (macOS `.app.tar.gz`, Linux `.deb`/`.pkg.tar.zst`/`.rpm`, of de
   `.headless.tar.gz` voor een [installatie zonder interface](../../guide/headless)),
   controleert de SHA-256 ervan tegen het `SHA256SUMS`-manifest van de release, en
   verifieert een losse minisign-handtekening (het asset `<artifact>.minisig`,
   met een oudere `<artifact>.sig` als terugval) tegen een ingebouwde publieke
   sleutel.
4. Verifieert de handtekening lokaal nog een keer (zodat er geen gat zit tussen
   de verificatie door de daemon en de installatie), installeert dan het
   artefact en herstart de daemon, zodat die op de nieuwe versie terugkomt.

`--yes` werkt niet samen met `--json`: het toepassen geeft interactieve
voortgangsuitvoer, geen enkel gestructureerd antwoord.

::: warning Waar Yerd moet staan
Op macOS werkt de desktop-app zichzelf alleen bij als hij geïnstalleerd is in
`/Applications/Yerd.app` en jij naar die locatie kunt schrijven. Installaties op
een andere plek (bijv. een dev-build) worden met een duidelijke fout geweigerd in
plaats van stilletjes te mislukken. Een
[installatie zonder interface](#headless-installs) heeft geen app-bundle en werkt
de binaries bij op de plek waar je ze hebt geïnstalleerd.
:::

## Installaties zonder interface {#headless-installs}

Een [installatie zonder interface](../../guide/headless) is te herkennen aan het
bestand `yerd-install-receipt` naast de binaries. De daemon leest het en zet de
tarball zonder interface voor je platform klaar
(`Yerd_<OS>_<Arch>_v<ver>.headless.tar.gz`) in plaats van het pakket van de
desktop-app, met dezelfde SHA-256- en minisign-controles. De CLI doet daarna het
volgende:

1. Neemt de updatelock van de installatiemap (een tweede update die tegelijk
   draait, stopt zonder iets te veranderen), kopieert de tarball naar een
   stagingmap binnen je installatiemap, controleert de handtekening van de kopie
   opnieuw en pakt die kopie uit. Daarna controleert het of het resultaat de
   vereiste bestanden bevat (`yerd`, `yerdd`, `yerd-helper`, `yerd-forward` op
   macOS, en een receipt met `headless`). Extra bestanden die een nieuwere
   release toevoegt, worden ook geaccepteerd en geïnstalleerd, zolang elk ervan
   een gewoon bestand is dat direct in `yerd/` staat, met een naam die begint met
   `yerd-` gevolgd door minstens één teken, alleen ASCII-letters, cijfers, `.`,
   `_` en `-` bevat, en geen `.yerd-old-` bevat (gereserveerd voor back-ups).
   Al het andere (symlinks, mappen, verborgen of geneste namen, andere tekens)
   zorgt dat het hele archief wordt geweigerd.
2. Vervangt elk bestand met een atomaire rename en bewaart een back-up tot elk
   bestand op zijn plek staat; mislukt een stap, dan worden de al vervangen
   bestanden teruggezet en nieuw toegevoegde verwijderd. Mislukt het terugzetten
   zelf, dan zegt de foutmelding dat en noemt die de back-upbestanden die op
   schijf zijn achtergebleven.
3. Herstart de daemon: op Linux via de `yerd`-systemd-gebruikersservice (of een
   stop/start als terugval), op macOS met een herstart ter plekke, hetzelfde als
   `yerd restart daemon`, omdat de systeem-LaunchDaemon niet zonder root kan
   worden herstart. Draait de daemon niet, dan start de nieuwe versie de
   volgende keer mee. Mislukt de herstart, dan sluit het commando af met `1` en
   meldt het dat de nieuwe bestanden geïnstalleerd zijn (er wordt niets
   teruggedraaid); voer `yerd restart daemon` uit om ze te laden.

Er is geen `sudo` nodig: de installatiemap is van jou. Op Linux verliest `yerdd`
bij het vervangen zijn poort-capability. Gebruik je poorten 80/443, voer dan
daarna `sudo ~/.yerd/bin/yerd elevate ports` en vervolgens
`~/.yerd/bin/yerd restart daemon` uit: de capability geldt pas als `yerdd`
opnieuw start. Heb je met `YERD_INSTALL_DIR` ergens anders geïnstalleerd,
gebruik dan in beide commando's de `yerd` uit die map. De updater print beide
commando's met het pad van je installatie als `yerdd` de capability had, of als
`getcap` het niet kan bepalen.

De CLI weigert ook, voordat er iets verandert, als de daemon bij een andere
installatie zonder interface hoort dan de `yerd` die je uitvoerde: de draaiende
daemon meldt een andere map bij de klaargezette update, of de geregistreerde
daemonservice (de `ExecStart=` van de systemd-unit, of het programma van de
macOS-LaunchDaemon) draait een `yerdd` uit een andere map. De bestanden van deze
installatie bijwerken zou die daemon op zijn oude versie laten staan.

Op Linux is een unit in `~/.config/systemd/user` de geregistreerde service,
omdat die een unit uit de systeemconfiguratie overschaduwt. Zonder zo'n unit
gebruikt de controle `/etc/systemd/user/yerd.service` via het commando dat
systemd heeft geladen (`systemctl --user show yerd`), zodat een drop-in die
`ExecStart=` vervangt meetelt. Een geregistreerd pad dat een symbolische link
is naar de `yerdd` van deze installatie wordt geaccepteerd. De systeemunit
wordt niet gecontroleerd als geen systemd-gebruikersmanager antwoordt, of als
het commando geen eenvoudig pad naar `yerdd` is (een wrapper zoals `env`),
omdat er dan niets te vergelijken valt.

De CLI weigert een update toe te passen die bij het andere soort installatie
hoort: een `yerd` van de desktop-app die met een daemon zonder interface praat,
krijgt de opdracht `yerd update --yes` van de installatie zonder interface te
gebruiken, en een `yerd` zonder interface die met de daemon van de desktop-app
praat, krijgt de opdracht de updater van de app te gebruiken. Op Linux weigeren
de pakketroutes (`dpkg`/`pacman`/`rpm`) ook te draaien, tenzij `yerd` zelf staat
waar een pakket hem neerzet: `/usr/bin/yerd`, of de terugval
`/usr/lib/<dir>/yerd` van het Debian-pakket. Een tarball-installatie haalt nooit
het desktoppakket binnen. Een receipt die Yerd niet kan lezen of niet herkent,
is een fout en geen terugval: installeer opnieuw met het
[installatiescript](../../guide/headless#install).

## Platformondersteuning {#platform-support}

| Platform | Installatiemechanisme |
| --- | --- |
| macOS (Apple Silicon) | Pakt de `.app.tar.gz` uit, wisselt die in `/Applications` en herstart de daemon via `launchctl kickstart -k`. |
| Linux (`.deb`-build) | Installeert opnieuw via `dpkg -i`, zo nodig verhoogd met `pkexec`; herstart de daemon via `systemctl --user restart` (of een stop/start als terugval zonder systemd-gebruikersinstantie). |
| Linux (Arch-build `.pkg.tar.zst`) | Installeert opnieuw via `pacman -U`, met dezelfde verhoging en herstart als de `.deb`-build. |
| Linux (Fedora-build `.rpm`) | Installeert opnieuw via `rpm -U --oldpackage`, met dezelfde verhoging en herstart als de `.deb`-build. |
| Installatie zonder interface (Linux x86-64/arm64, macOS Apple Silicon) | Wisselt de binaries uit de `.headless.tar.gz` ter plekke, zonder verhoging; herstart de daemon zoals [hierboven](#headless-installs) beschreven. |
| Intel-macOS, andere platforms | Er wordt geen self-update-artefact gepubliceerd; `yerd update` meldt dat er niets beschikbaar is. |

## Zie ook {#see-also}

- [PHP](./php): het ongerelateerde commando `yerd update php [VERSION]`.
- [Configuratiebestand](../configuration): de opgeslagen sleutel `update_channel`.
- [yerd-update](/developer/crates/yerd-update): de logica voor het bepalen van het kanaal en het selecteren en verifiëren van artefacten.
- [yerd-service-ctl](/developer/crates/yerd-service-ctl): de herstartstap van de daemon in de applier.
- [Daemonbeheer](./daemon): het aparte commando `yerd restart daemon`.
