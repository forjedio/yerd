# Verhoging {#elevation}

`elevate` en `unelevate` voeren eenmalige setup van rechten op OS-niveau uit en moeten met `sudo` worden gedraaid. Anders dan alle andere commando's komen ze **niet** overeen met één IPC-verzoek: de CLI haalt alleen-lezen gegevens op bij je draaiende daemon en start daarna voor elke geprivilegieerde handeling de geauditeerde `yerd-helper`. (Ze via IPC proberen te routeren is expliciet een gebruiksfout.)

| Commando | Beschrijving |
| --- | --- |
| `sudo yerd elevate [TARGET]` | yerd rechten op OS-niveau geven. Geen doel = alles toekennen. |
| `sudo yerd unelevate [TARGET]` | Terugdraaien wat `elevate` heeft ingesteld. Geen doel = alles terugdraaien. |

## Doelen {#targets}

| Doel | Beschrijving |
| --- | --- |
| `trust` | De lokale CA vertrouwen in de systeemstore van het OS. |
| `resolver` | Query's voor `*.<tld>` naar de DNS-responder van yerd routeren. |
| `ports` | De daemon toestaan de geprivilegieerde poorten 80/443 te binden. |
| `lan` | 80/443 bereikbaar maken vanaf **andere apparaten** op het LAN (zie [Delen via LAN](./lan)). |

```sh
sudo yerd elevate            # grant all three, in order: trust -> resolver -> ports
sudo yerd elevate trust      # just trust the local CA
sudo yerd elevate resolver   # just route *.test to the yerd DNS responder
sudo yerd elevate ports      # just allow binding 80/443
sudo yerd elevate lan        # allow LAN devices to reach 80/443 (after `yerd lan enable`)
sudo yerd unelevate          # revert everything
sudo yerd unelevate trust    # just untrust the CA
sudo yerd unelevate lan      # remove the LAN port forwarder (macOS)
```

Zonder doel passen `elevate`/`unelevate` **alleen** de drie kerndoelen toe, in de volgorde `trust -> resolver -> ports`. `lan` staat los en is opt-in: het hoort **niet** bij "alles" zonder doel, en je voert het pas uit na `yerd lan enable`, dus `unelevate` zonder doel verwijdert de LAN-omleiding niet. Een volledige [`yerd uninstall`](./uninstall) breekt de LAN-poortforwarder wel af, zodat er na een complete verwijdering niets achterblijft.

::: warning Verschillen per platform
- **Linux:** `ports` is een eenmalige toekenning van `setcap cap_net_bind_service` aan `yerdd`. Herstart daarna de daemon om 80/443 te laten werken. Er is geen nette omgekeerde handeling, dus `unelevate ports` print alleen het handmatige `setcap -r`-commando in plaats van het uit te voeren. Pakketupgrades zetten `setcap` terug, dus voer daarna `elevate ports` opnieuw uit. `lan` hergebruikt dezelfde `setcap`-toekenning (een wildcard-bind heeft dezelfde capability nodig), dus op Linux is `elevate lan` gelijk aan `elevate ports`. Staat de sysctl `net.ipv4.ip_unprivileged_port_start` al op `80` of lager, dan voert `ports` geen `setcap` uit en meldt het `al geleverd door de systeemconfiguratie`; `trust` en `resolver` doen hetzelfde voor een CA in de root-certificaatopslag van het systeem en een `systemd.dns-delegate(5)`-bestand. Zie [Declaratieve systemen (NixOS)](../../guide/elevation#declarative-systems-nixos).
- **macOS:** `ports` installeert twee LaunchDaemons van root (`dev.yerd.forward.http` / `dev.yerd.forward.https`), zodat launchd luistert op `127.0.0.1:80`/`443` en de relay `yerd-forward` als jouw gebruiker start, die 80 doorgeeft aan de rootless HTTP-poort van de daemon en 443 aan de HTTPS-poort. Het werkt meteen (geen herstart van de daemon), overleeft herstarts van de machine, en `unelevate ports` verwijdert het. Voer het uit via `sudo` vanaf je eigen account, niet vanuit een root-login. Daarna controleert het of poort 80 Yerd bereikt en zo niet, dan vraagt het je om andere webservers (Apache, nginx, Valet) te stoppen en het opnieuw te proberen. `lan` installeert een **apart** paar (`dev.yerd.lan.forward.http` / `dev.yerd.lan.forward.https`) op `0.0.0.0:80`/`443`, zodat andere apparaten 80/443 bereiken; het vereist `ports` als basis voor toegang op de host zelf, en `unelevate lan` verwijdert alleen het LAN-paar.
- **Upgraden op macOS:** oudere versies gebruikten een `pf`-omleiding. Elke `elevate`/`unelevate` van `ports` of `lan` op macOS verwijdert ook die oude pf-state (voor zowel de loopback- als de LAN-omleiding; `elevate` doet dat pas zodra de nieuwe forwarders draaien, dus een mislukte `elevate` laat die staan), dus voer na het upgraden eenmalig `sudo yerd elevate ports` uit, plus `sudo yerd elevate lan` als je LAN-toegang gebruikte. Verwijdert een run een oude omleiding die hij niet vervangt (bijvoorbeeld `elevate lan` dat de oude loopback-omleiding verwijdert), dan vertelt de CLI welk commando hem herstelt. Zie [Verhoging en rechten](../../guide/elevation#ports) voor de details en de commando's om het handmatig te verwijderen.

Op een host waar een doel niet ondersteund wordt (bijvoorbeeld `resolver` zonder systemd-resolved of NetworkManager), wordt die stap **overgeslagen** in plaats van als mislukt gemeld, en wordt er uitleg geprint. Ondersteuning voor NetworkManager vereist `dnsmasq` en `nmcli`.
:::

`sudo yerd uninstall` draait deze drie allemaal terug (het voert dezelfde `unelevate` uit) als onderdeel van het volledig verwijderen van yerd; zie [Verwijderen](./uninstall). Bij het verwijderen van een CA uit de trust store controleert `yerd-helper` eerst of het gevonden certificaat echt dat van Yerd is (Subject CN `Yerd Local CA`) en weigert anders, zodat een verkeerde vingerafdruk geen ongerelateerde vertrouwde root kan verwijderen.

## De TLD wijzigen {#changing-the-tld}

`yerd tld` wijzigt de TLD waarop Yerd sites serveert. Net als `elevate` moet het met `sudo` worden uitgevoerd: het installeert de resolver voor de nieuwe TLD en verwijdert de oude via `yerd-helper`, en laat daarna de daemon de nieuwe TLD opslaan en ermee herstarten.

| Commando | Beschrijving |
| --- | --- |
| `sudo yerd tld set <NAME>` | Sites serveren op `*.<NAME>` in plaats van de huidige TLD. |
| `sudo yerd tld reset` | Terug naar de standaard-TLD `.test`. |

```sh
sudo yerd tld set yerd    # serve sites on *.yerd
sudo yerd tld reset       # back to *.test
```

`<NAME>` moet één label zijn, en geen publieke TLD (elke ICANN-TLD zoals `com` of `dev`), `local`, `localhost`, `onion`, `invalid`, een getal zoals `123` of `0x1f` (browsers zouden de namen als IP-adressen lezen) of een `xn--`-label (Punycode). Mislukt een stap, dan draait Yerd de eerdere terug zodat de oude TLD blijft. Kan dat terugdraaien, of de herstart aan het eind, niet worden bevestigd, dan eindigt het commando met code `74`: voer `yerd doctor` uit om te zien wat er hersteld moet worden. Er loopt maar één wijziging tegelijk, en Ctrl-C of een gesloten terminal onderbreekt die niet halverwege. Project-URL's en andere apparaten worden niet bijgewerkt; zie [De TLD wijzigen](../../guide/dns#changing-the-tld).

| Exitcode | Betekenis |
| --- | --- |
| `0` | De TLD is gewijzigd en de daemon is ermee herstart, ook als een stap mislukte nadat een andere run de daemon al naar die TLD had overgezet. |
| `1` | De wijziging is geweigerd (ook terwijl er een andere TLD-wijziging loopt), of is mislukt en er is niets veranderd of ze is teruggedraaid. |
| `2` | De naam is geen geldige TLD. |
| `69` | De daemon was niet bereikbaar, of de DNS-status kon niet worden gelezen. Er is niets gewijzigd. |
| `74` | Het `yerd-helper`-binary is niet gevonden of de vergrendeling voor de TLD-wijziging kon niet worden verkregen (er is niets gewijzigd), of de uitkomst moet worden gecontroleerd: de wijziging is opgeslagen maar de herstart kon niet worden bevestigd, de uitkomst is onbekend, of het terugdraaien is niet volledig gelukt. Voer `yerd doctor` uit. |
| `77` | Niet als root uitgevoerd. |

De [gids Verhoging en rechten](../../guide/elevation) legt het beveiligingsmodel en de grens van `yerd-helper` in detail uit.
