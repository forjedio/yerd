# Delen via LAN <Badge type="warning" text="Bèta" /> {#lan-sharing}

::: info Bètafunctie
Delen via LAN is nieuw en nog niet helemaal uitgekristalliseerd. Loop je tegen een
probleem aan, [meld het dan op GitHub](https://github.com/forjedio/yerd/issues/new) en
vermeld je OS, de uitvoer van `yerd lan status` en wat je verwachtte.
:::

Standaard serveert Yerd je `.test`-sites alleen aan de machine waarop ze draaien:
elke listener bindt aan `127.0.0.1`. Met `yerd lan` stel je ze ook beschikbaar
voor **andere apparaten in je lokale netwerk** (een telefoon, een tablet, een
andere laptop) op dezelfde poorten 80/443, en `yerd remote-setup` richt een
apparaat zo in dat het de CA van Yerd vertrouwt en `.test` kan resolven.

::: warning Hiermee stel je je dev-sites bloot aan het netwerk
Delen via LAN bindt de webproxy en de DNS-responder aan `0.0.0.0`, dus alles wat
je machine kan bereiken, kan ook je sites bereiken (binnen de grenzen van het
peerfilter en de firewall van je host). Het is opt-in en staat standaard uit.
Zet het uit met `yerd lan disable` als je klaar bent. Schakel het niet in op een
onbetrouwbaar netwerk.
:::

## Commando's {#commands}

| Commando | Beschrijving |
| --- | --- |
| `yerd lan enable` | `.test`-sites beschikbaar maken op het LAN en daarna de daemon herstarten om opnieuw te binden. |
| `yerd lan disable` | Terug naar alleen loopback en daarna de daemon herstarten. |
| `yerd lan status` | De ingestelde en de werkelijke status tonen, plus het LAN-IP, de geopende sites met elk een QR-code en de volgende stap. |
| `yerd lan open <site>` | Eén site op een eigen poort serveren op `http://<lan-ip>:<port>` en een QR-code tonen. |
| `yerd lan close <site>` | Stoppen met het serveren van de site op een eigen poort en de poort vergeten. |
| `yerd remote-setup` | Een eenmalig commando aanmaken om een ander apparaat in te richten. |

In de desktop-app doet de pagina **LAN** hetzelfde: die zet de LAN-modus aan en
uit, toont het LAN-adres, maakt remote-setup-codes aan en toont de geopende sites
met hun QR-codes. Het `···`-menu van een site heeft **Openen op het LAN…**.

## Een site op een eigen poort openen {#opening-a-site-on-its-own-port}

Een telefoon kan `.test`-namen niet resolven en de CA van Yerd niet vertrouwen
zonder [inrichting](#provisioning-a-device-—-yerd-remote-setup), en dat is vaak
meer dan je wilt voor even snel kijken. `yerd lan open` serveert in plaats
daarvan één site op een eigen poort op je LAN-IP, zodat elk apparaat in het
netwerk hem via het adres kan openen:

```sh
$ yerd lan open shop
shop is open on the LAN at http://192.168.1.42:7400

Scan this on a phone on the same network:
  █▀▀▀▀▀█ ▄▀ ▄ █▀▀▀▀▀█
  …
```

- **Elke site houdt zijn poort.** Yerd kiest de eerste vrije poort in
  `7400`-`7599` en slaat die op in [`[lan_ports]`](../configuration#lan-ports),
  zodat een bladwijzer of een gescande code na een herstart blijft werken.
  `yerd lan open` op een site die al open is, toont dezelfde URL opnieuw.
- **Alleen sites die je opent, zijn bereikbaar** op deze poorten, en alleen
  zolang de LAN-modus aan staat. Open je een site terwijl de LAN-modus uit staat,
  dan wordt de poort opgeslagen; hij wordt geserveerd na `yerd lan enable`. Het
  peerfilter voor privébereiken geldt net als op 80/443.
- **Gewoon HTTP, geen elevatie.** De daemon bindt de poort zelf, op macOS en op
  Linux, dus er is geen forwarder of `sudo`-stap, en PHP ziet het echte adres van
  het apparaat in `REMOTE_ADDR`. Het verzoek houdt de `Host` die het apparaat
  stuurde (`192.168.1.42:7400`); app-servers krijgen `X-Forwarded-Host` en
  `X-Forwarded-Proto: http`, en WordPress krijgt de LAN-URL als publieke URL.
- **Let op `.test`-URL's in de app.** Wijst `APP_URL` of `ASSET_URL` in de `.env`
  van de site naar een `.test`-host, dan laden links en assets die daarmee worden
  opgebouwd niet op het apparaat. Yerd toont een waarschuwing; zet ze tijdens het
  testen op de LAN-URL, of bouw URL's op vanuit het verzoek.
- **De dev-server van Vite blijft lokaal.** Live reload en `@vite`-dev-assets
  wijzen naar de Vite-server op je machine, die het apparaat niet kan bereiken.
  Stop eerst de dev-server (`npm run dev`): zolang die draait, laat zijn
  `hot`-bestand `@vite` naar hem wijzen. Voer daarna `npm run build` uit om
  gebouwde assets te serveren. Yerd meldt dit als het een `vite.config.*`-bestand
  vindt.
- **Bereikbaar via IP-adres.** De poort beantwoordt een `Host` die een IP-adres
  is (of de eigen `.test`-naam van de site) en weigert elke andere naam met
  `421 Misdirected Request`, zodat een webpagina de site niet via DNS-rebinding
  kan uitlezen. Een site sluiten verbreekt ook de open verbindingen van
  apparaten ermee.

`--json` toont de poort van de site, de URL, of hij luistert en de
waarschuwingen.

## Hoe het werkt {#how-it-works}

- **De webproxy, de DNS-responder en de poorten van sites die je opent met
  `yerd lan open` binden aan `0.0.0.0`** zolang de LAN-modus aan staat. Een peerfilter laat elke verbinding vallen waarvan het bronadres
  niet privé is (RFC 1918 / link-local / loopback). Dat beperkt de schade, maar
  is **geen** authenticatie, dus een firewall op de host blijft aan te raden.
- **DNS antwoordt split-horizon.** Je eigen machine blijft `.test` naar
  `127.0.0.1` resolven; andere apparaten op het LAN krijgen het LAN-IP van je
  machine. IPv6 (`AAAA`) wordt in de LAN-modus niet geserveerd.
- **Databases, mail opvangen, dumps en de IPC-socket blijven alleen op loopback.**
  Alleen web, DNS, het bootstrap-endpoint en de poorten van sites die je opent
  met `yerd lan open` gaan verder dan loopback.
- In- of uitschakelen **herstart de daemon** (het bindadres van een listen-socket
  ligt vast zodra die geopend is), zodat de wijziging echt geldt en niet alleen
  wordt opgeslagen.

## Geprivilegieerde setup voor poorten 80/443 {#privileged-setup-for-ports-80-443}

Apparaten op het LAN verwachten de standaardpoorten. Om die te binden is één
geprivilegieerde stap per machine nodig, via hetzelfde mechanisme als bij
gewoon gebruik van Yerd:

- **macOS:** voer `sudo yerd elevate ports` uit (als je dat nog niet gedaan hebt)
  **en** `sudo yerd elevate lan`. De eerste installeert de loopback-poortforwarder
  voor toegang op de host zelf; de tweede installeert een LAN-poortforwarder die
  inkomend LAN-verkeer op 80/443 doorgeeft aan Yerd op je LAN-IP. Verwijder die
  later met `sudo yerd unelevate lan`.

  De LAN-forwarder luistert op `0.0.0.0:80`/`443` (een wildcard, zodat hij bij het
  opstarten laadt voordat het netwerk er is en blijft werken als je LAN-IP
  verandert). Hij laat verbindingen vallen die op loopback gericht zijn en
  verbindingen van adressen buiten de privé-/LAN-bereiken (`10/8`, `172.16/12`,
  `192.168/16`, `169.254/16`). Hij stuurt door naar Yerd op je LAN-IP, dus na
  `yerd lan disable` worden LAN-verbindingen geweigerd. Gebruikte je LAN-toegang
  met een oudere, op `pf` gebaseerde Yerd, voer dan na het upgraden opnieuw
  `sudo yerd elevate ports` en daarna `sudo yerd elevate lan` uit (elk van beide
  verwijdert allebei de oude pf-omleidingen).
- **Linux:** voer eenmalig `sudo yerd elevate ports` uit (dat geeft
  `cap_net_bind_service`, wat ook de bind op `0.0.0.0` dekt). Er is geen aparte
  LAN-stap.

`yerd lan status` vertelt je of dit allemaal geregeld is.

::: info `REMOTE_ADDR` op macOS
De macOS-forwarder is een TCP-relay, dus voor verzoeken van een ander apparaat
toont PHP's `REMOTE_ADDR` het LAN-adres van je eigen Mac in plaats van dat van
het clientapparaat. Verzoeken vanaf de host zelf merken hier niets van.
:::

## Firewall {#firewall}

Yerd stelt je firewall niet in. Sta deze poorten alleen toe vanuit je LAN-subnet:

| Poort | Protocol | Doel |
| --- | --- | --- |
| 80, 443 | TCP | webproxy |
| 1053 | UDP + TCP | `.test`-DNS-responder (of je ingestelde `dns_port`) |
| 7073 | TCP | bootstrap voor remote-setup (of je ingestelde `lan_setup_port`) |
| 7400-7599 | TCP | sites geopend met `yerd lan open` |

Voorbeeld (`ufw`, vervang het subnet):

```sh
sudo ufw allow from 192.168.1.0/24 to any port 80,443,7073 proto tcp
sudo ufw allow from 192.168.1.0/24 to any port 7400:7599 proto tcp
sudo ufw allow from 192.168.1.0/24 to any port 1053
```

Op macOS vraagt de applicatiefirewall één keer of `yerdd` inkomende verbindingen
mag accepteren; sta dat toe.

::: info IPv6
Yerd bindt alleen IPv4-listeners (`0.0.0.0`), dus er valt vandaag niets via IPv6
te bereiken. Houd er alleen rekening mee dat IPv4-firewallregels in het algemeen
geen IPv6 dekken.
:::

## Een apparaat inrichten — `yerd remote-setup` {#provisioning-a-device-—-yerd-remote-setup}

Een ander apparaat heeft twee dingen nodig om je `.test`-sites te gebruiken: het
moet **de CA van Yerd vertrouwen** (voor HTTPS) en **`.test` naar je machine
resolven**. `yerd remote-setup` print een commando dat allebei regelt. Het werkt
alleen zolang de LAN-modus aan staat.

```sh
$ yerd remote-setup
Run this on the OTHER device (needs sudo, curl, and openssl):

  curl -fsS --retry 3 -o yerd-setup.sh 'http://192.168.1.42:7073/remote-setup?code=…' && [ "$(openssl dgst -sha256 -r yerd-setup.sh | cut -d' ' -f1)" = "<sha256>" ] && sudo bash yerd-setup.sh
```

Het is één regel: download het zelfstandige installatiescript, controleer of de
SHA-256 klopt en voer het uit. Het script bevat de CA van Yerd al, dus er hoeft
verder niets opgehaald te worden.

::: danger De hash is het vertrouwensanker: controleer hem
Het installatiescript wordt via gewone HTTP geserveerd, dus de integriteit hangt
volledig af van de **SHA-256 die op je scherm staat**. Het geplakte commando
controleert de download tegen die hash en bij een afwijking stopt de `&&`-keten
voordat `sudo` draait. De hash reist via jouw ogen, niet via het netwerk, en
precies dat maakt dit veilig. Haal hem er niet uit. De code is eenmalig te
gebruiken en verloopt na 15 minuten.
:::

Ondersteunde apparaten: **macOS** en **Linux met dnsmasq of NetworkManager**. Een
Linux-machine met **alleen systemd-resolved** wordt niet ondersteund (die kan geen
enkel domein naar een eigen poort doorsturen): installeer dnsmasq of gebruik
NetworkManager. Op Linux wordt de CA geïnstalleerd in de map met trust anchors
die de distro biedt (Debian/Ubuntu, RHEL/Fedora of Arch) **en** in de
NSS-databases van de desktopgebruiker, zodat ook Firefox, Chromium en Brave hem
vertrouwen (naar beste kunnen, als `certutil` uit `nss` / `libnss3-tools`
aanwezig is).

**Windows-apparaten worden niet ondersteund.** Windows kan niet zelf één domein
doorsturen naar een nameserver op een niet-standaardpoort: de NRPT-regels
(`Add-DnsClientNrptRule`) nemen een serveradres maar geen poort, en het
`hosts`-bestand kent geen wildcards. Om een Windows-machine naar Yerd te laten
wijzen heb je een lokale DNS-proxy nodig (zoals Acrylic) die je met de hand
instelt, dus daar is geen bootstrapscript voor.

### Het ongedaan maken op een apparaat {#undoing-it-on-a-device}

Yerd kan een apparaat dat het niet beheert niet terugzetten. Voer op elk
ingericht apparaat de uninstall-modus van het installatiescript uit om de CA
(systeemstore en NSS-databases van de browser) en de resolver-vermelding te
verwijderen:

```sh
sudo bash yerd-setup.sh uninstall
```

## Hosts zonder interface / altijd aan {#headless-always-on-hosts}

Deel je vanaf een machine waarop je niet ingelogd blijft, schakel dan een
blijvende gebruikerssessie in zodat `yerdd` blijft draaien (Linux):

```sh
sudo loginctl enable-linger "$(whoami)"
```

Zie de [daemongids](./daemon) voor details.

## Uitzetten {#turning-it-off}

```sh
yerd lan disable
```

Dit herstart de daemon terug op loopback. Op macOS is de LAN-poortforwarder
aparte geprivilegieerde state: `yerd lan status` meldt hem als restant tot je
`sudo yerd unelevate lan` uitvoert. Een volledige `yerd uninstall` verwijdert hem
ook.
