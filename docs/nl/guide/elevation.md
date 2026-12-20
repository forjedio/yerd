# Verhoging en rechten {#elevation-privileges}

Yerd draait bewust zonder root. De daemon (`yerdd`), de CLI (`yerd`) en de desktop-app draaien allemaal als je gewone gebruiker. Maar één stap heeft beheerdersrechten nodig: een eenmalige setup die Yerd aansluit op drie OS-subsystemen waar je account zelf niet aan kan komen. Alles daarna (sites parkeren, van PHP wisselen, een site beveiligen, een pool herstarten) draait zonder verhoogde rechten.

## Waarom verhoogde rechten nodig zijn {#why-elevation-is-needed}

Drie dingen kunnen niet als gewone gebruiker, op geen enkel OS:

1. **De lokale CA vertrouwen.** Yerd geeft certificaten per site uit vanuit een lokale CA. Wil de browser een hangslot tonen, dan moet die CA in de trust store van het systeem, die van root is.
2. **De resolver van het systeem instellen.** Om `*.test` naar de DNS-responder van Yerd te routeren, moet de resolverconfig van het OS onder `/etc` worden aangepast (`/etc/resolver/<tld>` op macOS, of fragmenten van Yerd voor systemd-resolved/NetworkManager op Linux).
3. **Poort 80 en 443 binden.** Dit zijn geprivilegieerde poorten; een proces zonder verhoogde rechten kan ze niet zonder hulp binden.

Herd en Valet vereisen om dezelfde redenen dezelfde beheerdersstappen.

::: tip Je hoeft je rechten niet te verhogen
Sla de setup over en Yerd werkt nog steeds: het valt terug op [rootless poorten `8080`/`8443`](#the-rootless-fallback) en serveert via `http://...:8080` (of je vertrouwt de CA zelf). Verhoogde rechten geven je de ervaring van "typ gewoon de URL", niet de basisfunctionaliteit.
:::

## De ene opdracht {#the-one-command}

Voer dit één keer uit voor de volledige ervaring. Het is de enige Yerd-opdracht waarvoor je root nodig hebt (een [installatie zonder interface](./headless) op macOS voert ook één keer `yerd daemon install` uit met `sudo`):

```sh
sudo yerd elevate
```

Zonder subopdracht voert `elevate` alle drie de stappen op volgorde uit (trust, resolver, ports). Elke stap draait los, dus als er één mislukt of wordt overgeslagen, gaan de andere gewoon door.

Je kunt ook één onderdeel tegelijk uitvoeren:

```sh
sudo yerd elevate trust       # add the local CA to the system trust store
sudo yerd elevate resolver    # route *.test to yerd's DNS responder
sudo yerd elevate ports       # allow the daemon to serve on 80/443
```

::: tip Installaties zonder interface: gebruik het absolute pad
`sudo` zet `PATH` terug naar een vast `secure_path`, waar de `~/.yerd/bin` van een [installatie zonder interface](./headless) niet in staat, dus `sudo yerd ...` meldt `command not found`. Geef in plaats daarvan het volledige pad op, voor elke `sudo`-opdracht op deze pagina:

```sh
sudo ~/.yerd/bin/yerd elevate
```
:::

Verhoging voor de resolver controleert eerst de DNS-gezondheid van de daemon. Als Yerd
de ingestelde DNS-poort niet kon binden, stopt de opdracht voordat er resolverbestanden van het OS worden gewijzigd
en noemt hij de poort die je moet vrijmaken (of wijzigen); herstart Yerd nadat je dat hebt opgelost en probeer het opnieuw.

| Doel | Wat het instelt |
|---|---|
| `trust` | Voegt de lokale CA van Yerd toe aan de trust store van het systeem. |
| `resolver` | Routeert query's voor `*.<tld>` (bijv. `*.test`) naar de DNS-responder van Yerd. |
| `ports` | Laat de daemon serveren op de geprivilegieerde poorten 80/443. |

::: tip Of gebruik de GUI
De pagina **Diagnose** van de desktop-app doet precies hetzelfde - een knop **Oplossen** per rij
(CA-vertrouwen, `.test`-resolver, geprivilegieerde poorten) voert dezelfde `yerd elevate`-helper
uit via een prompt van het OS, en zodra een rij is ingesteld, draait een knop **Terugdraaien**
het weer terug.
:::

<ThemedImage light="/images/doctor-permissions-light.webp" dark="/images/doctor-permissions-dark.webp" alt="De systeemmachtigingen op de pagina Diagnose: de lokale CA en de .test-resolver nog niet toegestaan, met Oplossen en Alles oplossen" />

Draai alles terug met `unelevate`, met dezelfde doelen:

```sh
sudo yerd unelevate           # revert everything elevate configured
sudo yerd unelevate trust     # remove the CA from the system trust store
sudo yerd unelevate resolver  # restore the prior resolver (macOS) / remove the route
```

::: tip Unelevate zet je vorige resolver terug
Als `elevate resolver` op macOS een bestaand `/etc/resolver/<tld>` verving (een restant van Valet/Herd), heeft het een back-up gemaakt. `unelevate resolver` **zet die back-up terug** - zodat DNS weer is zoals vóór Yerd - en wist daarna de opgeslagen back-ups; zonder back-up verwijdert het alleen het bestand van Yerd. Op Linux verwijdert het de fragmenten van de TLD voor systemd-resolved en NetworkManager, en houdt het de gedeelde NetworkManager-schakelaar zolang een andere Yerd-TLD die nog gebruikt. `unelevate ports` is alleen op macOS omkeerbaar (zie [Poorten](#ports)).
:::

::: tip Yerd volledig verwijderen
`sudo yerd uninstall` voert dezelfde `unelevate` uit (alle drie de doelen) als onderdeel van een volledige verwijdering, en verwijdert daarna de daemon, config, data en binaries. Voer het **met `sudo`** uit, zodat de wijzigingen voor trust/resolver/poorten worden teruggedraaid - dat kan niet meer zodra de binary `yerd-helper` weg is. Zie de [referentie voor verwijderen](../reference/cli/uninstall).
:::

::: info De helper verwijdert alleen zijn eigen CA
`unelevate trust` (en de volledige verwijdering) vragen `yerd-helper` om een CA **op fingerprint** uit de trust store van het systeem te verwijderen. Voor het verwijderen bevestigt de helper dat het gevonden certificaat echt van Yerd is (de Subject CN is `Yerd Local CA`) - zodat een verdwaalde of verkeerde fingerprint de geprivilegieerde helper nooit een niet-gerelateerde vertrouwde root kan laten verwijderen. Als hij het eigenaarschap niet kan bevestigen, weigert hij en blijft het certificaat staan.
:::

::: warning Start eerst de daemon
`elevate` leest gegevens van je draaiende daemon via de socket per gebruiker (CA-pad en fingerprint, TLD, DNS-adres, rootless poorten). Als die niet draait, zie je `start the yerd daemon first, then re-run`. Start `yerdd` als je eigen gebruiker en voer `sudo yerd elevate` opnieuw uit.
:::

## Wat elk doel doet, per OS {#what-each-target-does-per-os}

De werking verschilt per platform; het doel is hetzelfde.

### Vertrouwen {#trust}

Het CA-certificaat wordt aan de systeemopslag toegevoegd, en daarna wordt de opslag ververst:

- **macOS:** toegevoegd aan `/Library/Keychains/System.keychain` als vertrouwde root (`security add-trusted-cert ... -r trustRoot`).
- **Linux:** gekopieerd naar de anchor-map van de distro, waarna de opslag opnieuw wordt opgebouwd:
  - `/usr/local/share/ca-certificates` en daarna `update-ca-certificates` (Debian/Ubuntu)
  - `/etc/pki/ca-trust/source/anchors` en daarna `update-ca-trust extract` (RHEL/Fedora)
  - `/etc/ca-certificates/trust-source/anchors` en daarna `trust extract-compat` (Arch)

`elevate trust` werkt daarna ook je **browsers** bij. Op Linux (en voor Firefox
op macOS) houden browsers uit de Chromium-familie - Brave, Chrome, Chromium, Edge - en
Firefox een **eigen** certificaatopslag per gebruiker bij (NSS) en negeren ze de
systeemopslag hierboven, dus de stap voor de systeemopslag alleen is voor hen niet genoeg. Yerd
voegt de CA toe aan `~/.pki/nssdb` (gedeeld door de Chromium-familie) en aan elk Firefox-
profiel, inclusief Snap- en Flatpak-kopieën. Dit draait zonder verhoogde rechten als je eigen gebruiker,
dus de browseropslag blijft van jou.

::: warning Browsers hebben `certutil` nodig
Voor het bijwerken van de browseropslag is `certutil` nodig, en dat is op veel distro's **niet standaard
geïnstalleerd**. Als Yerd meldt dat het ontbreekt (en `yerd doctor` waarschuwt met
`CaNotTrustedByBrowsers`), installeer het dan en voer `sudo yerd elevate trust` opnieuw uit:

- Debian/Ubuntu/Zorin: `sudo apt install libnss3-tools`
- Fedora: `sudo dnf install nss-tools`
- Arch: `sudo pacman -S nss`
- macOS (alleen nodig voor Firefox; Safari/Chrome/Brave gebruiken de keychain): `brew install nss`

Een net geïnstalleerde browser die nog nooit is gestart, heeft nog geen opslag; start
hem één keer en voer daarna `sudo yerd elevate trust` opnieuw uit.
:::

Zie [HTTPS en certificaten](./https) voor hoe de CA en de leafcertificaten worden gegenereerd.

### Resolver {#resolver}

- **macOS:** schrijft `/etc/resolver/<tld>` dat naar het DNS-adres van Yerd wijst, opgepikt bij de volgende query (geen herstart). Een bestaand bestand wordt eerst geback-upt, en `unelevate resolver` zet die back-up terug.
- **Linux:** heeft de voorkeur voor een drop-in voor `systemd-resolved`. Als `/etc/resolv.conf` NetworkManager duidelijk als generator aanwijst, kan Yerd in plaats daarvan de dnsmasq-plugin van NetworkManager inschakelen en een doorstuurregel per TLD toevoegen; daarvoor zijn `dnsmasq` en `nmcli` nodig. Andere resolveropstellingen worden overgeslagen, en Yerd bewerkt `/etc/resolv.conf` nooit rechtstreeks.

Zie [DNS en .test-domeinen](./dns) voor het resolutiemodel.

### Poorten {#ports}

Hier lopen de platforms het verst uiteen.

- **Linux:** kent `cap_net_bind_service=+ep` toe aan de binary `yerdd` (`setcap`). De daemon kan dan zonder verhoogde rechten direct 80/443 binden. Herstart de daemon (als je eigen gebruiker) om het te laten werken.

  ::: warning setcap wordt gereset door upgrades
  De capability staat op het binary-bestand, dus als dat bestand wordt vervangen (een pakketupgrade), verdwijnt hij. De Linux-pakketten passen hem bij elke upgrade opnieuw toe (de post-install van de `.deb` en het `.install`-scriptlet van het Arch-pakket); bij andere installatiemethoden moet je na het upgraden opnieuw `sudo yerd elevate ports` uitvoeren. Dat geldt ook voor een [installatie zonder interface](./headless): `yerd update --yes` zet zonder root een nieuwe `yerdd` neer, dus de daemon valt terug op `8080`/`8443` totdat je `sudo ~/.yerd/bin/yerd elevate ports` opnieuw uitvoert (de updater toont de opdracht). Als `/home` met `nosuid` is gemount, negeert de kernel de capability helemaal; zie de pagina Zonder interface. Er is geen nette manier om het terug te draaien, dus `sudo yerd unelevate ports` toont alleen de handmatige opdracht (`sudo setcap -r <path-to-yerdd>`).
  :::

- **macOS:** geen `setcap`. De helper installeert twee LaunchDaemons van root in `/Library/LaunchDaemons`, `dev.yerd.forward.http` en `dev.yerd.forward.https`, waarvan de sockets **launchd** laten luisteren op `127.0.0.1:80` en `127.0.0.1:443`. Bij de eerste verbinding start launchd `yerd-forward` (een kleine forwarder die in `Yerd.app/Contents/MacOS/` naast `yerd-helper` wordt meegeleverd) **als je eigen gebruiker, nooit als root**, en geeft het de luisterende socket door. De forwarder stuurt elke verbinding door naar de rootless poorten die de daemon al heeft gebonden (standaard `8080`/`8443`). De daemon houdt zijn hoge poorten; de forwarder neemt de geprivilegieerde voor zijn rekening. launchd laadt de jobs bij het opstarten, dus de setup overleeft een herstart van de computer. Het werkt meteen (geen herstart) en is volledig terug te draaien met `sudo yerd unelevate ports`. De daemon controleert ook om de paar seconden of de omleiding er is, dus de omleiding van `http://` → `https://` van een beveiligde site laat de poort in de stijl van `:8443` kort nadat je je rechten verhoogt uit de URL weg (en zet hem terug als je `unelevate` uitvoert) - ook daarvoor is geen herstart nodig.

  Na het installeren controleert `elevate ports` of poort 80 Yerd echt bereikt. Zo niet, dan toont het `installed, but port 80 isn't reaching Yerd yet`: waarschijnlijk houdt een andere webserver (Apache, nginx, Valet) 80/443 bezet. Stop die, voer `sudo yerd elevate ports` opnieuw uit en kijk in `yerd doctor`.

  ::: warning Wat de macOS-forwarder tegenhoudt
  - Voer `sudo yerd elevate ports` uit met `sudo` vanuit je eigen account, niet vanuit een root-login: de forwarder draait als de gebruiker die `sudo` aanriep.
  - De forwarder-jobs staan als "Yerd" in Systeeminstellingen ▸ Algemeen ▸ Inlogonderdelen ▸ Sta toe op achtergrond. Zet je dat uit, dan worden de jobs mogelijk niet geladen. (Forwarders die Yerd 2.1.1 of ouder heeft geïnstalleerd, kunnen onder de naam van een ontwikkelaar staan tot je `sudo yerd elevate ports` opnieuw uitvoert, en `sudo yerd elevate lan` als je LAN-toegang gebruikt.)
  - Als je `Yerd.app` verplaatst of verwijdert, wijzen de jobs naar een ontbrekende forwarder: verzoeken naar 80/443 blijven hangen in plaats van te mislukken, en `yerd doctor` meldt dat de omleiding is geïnstalleerd maar Yerd niet bereikt. Voer `sudo yerd elevate ports` opnieuw uit vanaf de nieuwe locatie van de app.
  :::

  ::: info Upgraden vanaf een Yerd met pf
  Oudere versies van Yerd gebruikten een `pf`-omleiding (anchors `dev.yerd` en `dev.yerd.lan`, plus de opstartjobs `dev.yerd.pf.plist` / `dev.yerd.lan.pf.plist`). Die kon kapotgaan als OrbStack, Docker of Internetdeling pf herlaadde, en pf inschakelen brak iCloud Private Relay. Yerd gebruikt geen pf meer. Voer na het upgraden één keer opnieuw `sudo yerd elevate ports` uit (en `sudo yerd elevate lan` als je [LAN-toegang](../reference/cli/lan) gebruikte). Tot je dat doet, toont `yerd doctor` (en de diagnostiek van de app) een `LegacyPortRedirect`-waarschuwing.

  Elke `elevate` / `unelevate` op macOS (ports of lan) en `sudo yerd uninstall` verwijdert ook in één keer alle oude pf-toestand (`elevate` doet dat pas zodra de nieuwe forwarders draaien, dus een mislukte `elevate` laat die staan tot een latere run slaagt): de oude opstartjobs, de regels van Yerd in `/etc/pf.conf`, de geladen anchors (dit herstelt Private Relay zonder herstart) en de anchor-bestanden. Yerd zet pf nooit uit met `pfctl -d`; het geeft alleen de enable-referenties vrij die via `pfctl` zijn genomen, en alleen als de resterende pf-toestand alleen uit de standaardinstellingen van Apple bestaat (zodat niets anders, zoals een kill switch van een VPN of Internetdeling, op pf leunt). Anders toont het `pf may stay enabled until the next reboot`. `sudo pfctl -s info` kan pf daarna nog steeds als ingeschakeld tonen, omdat macOS het voor eigen gebruik inschakelt (een referentie die `pfd` vasthoudt); dat is normaal en heeft geen invloed op Yerd.

  Omdat die opruiming beide oude omleidingen verwijdert, toont het uitvoeren van maar één van de twee opdrachten een herinnering om de andere ook uit te voeren: `elevate ports` herinnert je eraan `sudo yerd elevate lan` uit te voeren, en `elevate lan` herinnert je eraan `sudo yerd elevate ports` uit te voeren. De knop **Oplossen** in de desktop-app toont zo'n melding niet, dus als je LAN-toegang gebruikte, voer dan `sudo yerd elevate lan` uit in een terminal nadat je de poorten in de app hebt opgelost.
  :::

  Om de forwarder met de hand te verwijderen (bijvoorbeeld voordat je teruggaat naar een Yerd met pf):

  ```sh
  sudo launchctl bootout system/dev.yerd.forward.http
  sudo launchctl bootout system/dev.yerd.forward.https
  sudo launchctl bootout system/dev.yerd.lan.forward.http
  sudo launchctl bootout system/dev.yerd.lan.forward.https
  sudo rm -f /Library/LaunchDaemons/dev.yerd.forward.http.plist /Library/LaunchDaemons/dev.yerd.forward.https.plist \
    /Library/LaunchDaemons/dev.yerd.lan.forward.http.plist /Library/LaunchDaemons/dev.yerd.lan.forward.https.plist
  sudo launchctl bootout system/dev.yerd.ports.http
  sudo launchctl bootout system/dev.yerd.ports.https
  sudo launchctl bootout system/dev.yerd.lan.ports.http
  sudo launchctl bootout system/dev.yerd.lan.ports.https
  sudo rm -f /Library/LaunchDaemons/dev.yerd.ports.http.plist /Library/LaunchDaemons/dev.yerd.ports.https.plist \
    /Library/LaunchDaemons/dev.yerd.lan.ports.http.plist /Library/LaunchDaemons/dev.yerd.lan.ports.https.plist
  ```

## Declaratieve systemen (NixOS) {#declarative-systems-nixos}

Sommige Linux-systemen genereren `/etc` uit een configuratie en bewaren programma's in een alleen-lezen store, dus `yerd-helper` kan nergens naartoe schrijven. Laat op zo'n systeem de configuratie dezelfde drie dingen leveren:

| Doel | Wat het systeem levert |
|---|---|
| `trust` | Het CA-certificaat van Yerd (`ca.cert.pem` in de [datamap](./daemon#where-the-daemon-keeps-its-files)) in de root-certificaatopslag van het systeem. Telt alleen mee als geen van de [anchor-mappen](#trust) bestaat. |
| `resolver` | Een [`systemd.dns-delegate`](https://www.freedesktop.org/software/systemd/man/latest/systemd.dns-delegate.html)-bestand, `/etc/systemd/dns-delegate.d/yerd-<tld>.dns-delegate`, dat `~<tld>` naar het DNS-adres van Yerd stuurt. |
| `ports` | De sysctl `net.ipv4.ip_unprivileged_port_start`, ingesteld op `80` of lager. |

Yerd detecteert elk ervan. `yerd status` en `yerd doctor` melden het dan als ingesteld, en `sudo yerd elevate` toont er `al geleverd door de systeemconfiguratie` voor in plaats van de helper uit te voeren. `elevate trust` werkt je browsers nog steeds bij.

Op NixOS zijn de instellingen:

```nix
{
  security.pki.certificateFiles = [ ./yerd-ca.cert.pem ];
  services.resolved = {
    enable = true;
    dnsDelegates.yerd-test.Delegate = {
      DNS = "127.0.0.1:1053";
      Domains = [ "~test" ];
    };
  };
  boot.kernel.sysctl."net.ipv4.ip_unprivileged_port_start" = 80;
}
```

`unelevate` kan instellingen uit de systeemconfiguratie niet ongedaan maken. Verwijder ze daar. Zie [De daemon](./daemon#a-unit-from-the-system-configuration) voor de bijbehorende systemd-unit.

## De rootless terugval {#the-rootless-fallback}

Als je `elevate ports` nooit uitvoert (of het niet kan worden toegepast), valt de daemon terug op hoge poorten. Als het binden van het gewenste paar mislukt met een herstelbare fout (`PermissionDenied`, `AddrInUse` of `AddrNotAvailable`), laat hij eventuele gedeeltelijke listeners los en probeert hij het opnieuw op de terugval:

| Service | Geprivilegieerd | Rootless terugval |
|---|---|---|
| HTTP | 80 | 8080 |
| HTTPS | 443 | 8443 |

Zonder verhoogde rechten bereik je sites dus op `http://my-app.test:8080` - **als** de resolver is geïnstalleerd.

::: tip Kun je de resolver helemaal niet installeren?
Als je geen beheerdersrechten hebt om `.test` te routeren, worden die namen nergens opgelost. Yerd serveert elke site nog steeds via gewoon `localhost` - open `http://localhost:8080/~my-app.test`, of gewoon `http://localhost:8080/` en kies uit de lijst. Zie [Toegang via localhost](./localhost-access) voor het volledige verhaal (de `/~`-schakelaar, de kiezer, de API-header `X-Yerd-Site` en de kanttekeningen).
:::

Voer [`yerd doctor`](./diagnostics) uit om te zien welke poorten actief zijn en wat je moet doen.

::: warning Als zelfs de terugval niet kan binden
Zeldzaam, maar mogelijk als iets anders de rootless poorten ook al bezet: de daemon start dan zonder enige weblistener. `yerd status` meldt "not serving" voor beide poorten, en `yerd doctor` geeft een harde `WebPortsUnbound`-fout. In deze toestand **weigert** `sudo yerd elevate ports` op macOS - de poortforwarder heeft een actieve gebonden poort nodig om naar te wijzen, en die is er niet. Maak een poort vrij, of wijzig het terugvalpaar in Instellingen ▸ Applicatiepoorten, en herstart dan de daemon voordat je je rechten verhoogt. Zie [Diagnose](./diagnostics).
:::

::: info Poortstatus op macOS
De daemon op macOS bindt altijd zijn hoge poorten (de launchd-poortforwarder doet het doorsturen van 80/443), dus Yerd test de bereikbaarheid in plaats van te vertrouwen op het bestaan van een configbestand. De test **bevestigt ook dat hij de eigen proxy van Yerd bereikt** - hij spreekt HTTP met `127.0.0.1:80` en controleert op de markering `Server: yerd` van de proxy - dus een omleiding die je hebt afgebroken (of een vreemde webserver die de poort bezet) wordt correct gemeld als *niet* omgeleid. Als iets dat niet Yerd is 80/443 bezet, geeft `doctor` een [`ForeignWebListener`](./diagnostics)-waarschuwing; als een forwarder van Yerd is geïnstalleerd maar poort 80 Yerd nog steeds niet bereikt, meldt hij in plaats daarvan `PortFallback`.
:::

## Het beveiligingsmodel {#the-security-model}

Verhoging is klein en strak afgebakend. Yerd is opgesplitst in drie binaries met verschillende rechten (plus, op macOS, een kleine poortforwarder):

```mermaid
flowchart LR
    CLI["yerd (CLI, je eigen gebruiker)"] -->|IPC-socket| D["yerdd (daemon, je eigen gebruiker)"]
    Elev["sudo yerd elevate"] -->|"start, één keer per doel"| H["yerd-helper (root, eenmalig)"]
```

- **`yerdd`** beheert alle runtimetoestand, de proxy, DNS en de PHP-FPM-pools. Draait nooit als root.
- **`yerd`** is een dunne client. Onder `sudo yerd elevate` draait hij alleen als root om te orkestreren; de geprivilegieerde bewerking voert hij nooit zelf uit.
- **`yerd-helper`** is een strikte eenmalige binary. Elke aanroep voert precies één gevalideerde bewerking uit en stopt met een exitcode in de stijl van `sysexits.h`.
- **`yerd-forward`** (alleen macOS) is de kleine TCP-relay die launchd start voor de [poortforwarder](#ports). Hij draait als je eigen gebruiker, weigert als root te draaien en kopieert alleen bytes tussen 80/443 en de rootless poorten van de daemon.

De desktop-app is ook gewoon een client van de daemon en draait nooit als root; de acties "Oplossen" roepen `sudo yerd elevate ...` aan zoals jij dat zou doen, en de bijbehorende knoppen **Terugdraaien** roepen `sudo yerd unelevate ...` aan (na een bevestiging in de app en de prompt van het OS). Zie [Functies](./desktop-app).

### Wat `yerd-helper` veilig maakt {#what-makes-yerd-helper-safe}

De helper vertrouwt geen enkele aanroeper, zelfs de daemon niet:

- **Controle op de effectieve UID.** Weigert te draaien tenzij de effectieve UID 0 is (Linux leest `/proc/self/status`; macOS roept `/usr/bin/id` aan via het absolute pad). Als `/proc` ontbreekt, meldt hij "not root" in plaats van rechten aan te nemen.
- **Vastgelegd, getypeerd argv-contract.** De CLI geeft hem één getypeerde bewerking (`install-ca`, `uninstall-ca`, `install-resolver`, `uninstall-resolver`, `setcap`, `install-port-redirect`, `uninstall-port-redirect`, `install-lan-port-redirect`, `uninstall-lan-port-redirect`, en bij een installatie zonder interface op macOS `install-daemon-job`, `uninstall-daemon-job`), en verder niets.
- **Opnieuw valideren.** Elk argument wordt opnieuw geparseerd vóór een neveneffect: paden moeten absoluut zijn en bestaan, de TLD gaat door het `Tld`-type van `yerd-core`, `setcap` wordt geweigerd op elke binary waarvan de basename niet `yerdd` is, en de bewerkingen voor de poortforwarder en de daemon-job nemen de uid van de aanroepende gebruiker (nooit `0`), zodat `yerd-forward` en `yerdd` nooit als root draaien.
- **CA-installatie vastgepind op fingerprint.** De helper leest de PEM, vereist precies één `CERTIFICATE`-blok en controleert dat de SHA-256 overeenkomt met de fingerprint die via argv is meegegeven. Dat voorkomt dat er een andere PEM wordt ingeschoven.
- **Geharde subprocessen.** Elke tool die hij draait (`security`, `launchctl`, `update-ca-certificates`, `systemctl`, ...) wordt gestart met `env_clear()` en een vastgezet `PATH` (`/usr/sbin:/usr/bin:/sbin:/bin`), met `/` als werkmap. Hij komt nooit aan het netwerk.
- **Atomische writes.** Bestanden worden naar een tijdelijk bestand ernaast geschreven, met `fsync` naar schijf geschreven en met `rename(2)` op hun plek gezet, met de mode al ingesteld bij het aanmaken, dus er is geen race tussen aanmaken en chmod.

Aan de orkestratiekant voegt `sudo yerd elevate` twee beveiligingen toe:

- Het leidt de paden van `yerd-helper` en `yerdd` af van de eigen vertrouwde bestanden naast `current_exe`, nooit van iets wat de daemon zegt, zodat een vervalste daemon de `setcap` van root niet op een willekeurige binary kan richten.
- Voordat het het CA-pad van de daemon vertrouwt, controleert het dat het pad van de aanroepende gebruiker is (via `SUDO_UID`) en niet schrijfbaar is voor groep of anderen.

::: tip De broncode lezen
Zie [`bin/yerd/src/elevate.rs`](https://github.com/forjedio/yerd/blob/main/bin/yerd/src/elevate.rs) en de helper onder [`bin/yerd-helper/src`](https://github.com/forjedio/yerd/tree/main/bin/yerd-helper/src). Voor de uitleg voor ontwikkelaars, zie [yerd-helper (geprivilegieerd)](/developer/binaries/yerd-helper) en het [cross-platformmodel](/developer/cross-platform).
:::

## De uitvoer lezen {#reading-the-output}

`elevate` beschrijft elke stap. Een volledige run ziet er zo uit:

```
==> trust: trusting the local CA in the system store
    ok
==> resolver: routing *.test → 127.0.0.1:1053
    ok
==> ports: granting cap_net_bind_service to yerdd
    ok
    restart the yerd daemon (as your user) for 80/443 to take effect.
```

Uitkomsten:

- **`ok`** - geslaagd (bewerkingen zijn idempotent, dus opnieuw uitvoeren is veilig).
- **`al geleverd door de systeemconfiguratie`** - er viel niets te installeren (zie [Declaratieve systemen](#declarative-systems-nixos)).
- **`skipped (unsupported on this host)`** - het doel is hier niet van toepassing (bijv. `resolver` op Linux zonder een duidelijk gedetecteerde ondersteunde beheerder). De run gaat door.
- **`failed: ...`** - een echte fout; de exitstatus van dat doel wordt gemeld en de opdracht stopt met een exitcode die niet nul is, maar de andere doelen draaien nog steeds.

## Zie ook {#see-also}

- [HTTPS en certificaten](./https) - de lokale CA en certificaten per site
- [DNS en .test-domeinen](./dns) - hoe resolutie van `*.test` werkt
- [Diagnose](./diagnostics) - `yerd doctor` en wat het controleert
- [CLI-referentie](../reference/cli/) - de volledige grammatica van `elevate` / `unelevate`
- [yerd-helper (geprivilegieerd)](/developer/binaries/yerd-helper) - de interne werking van de helper
