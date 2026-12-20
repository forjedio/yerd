# DNS en .test-domeinen {#dns-test-domains}

Open `http://blog.test` en er moet iets die naam omzetten naar een adres waarop je machine luistert. Yerd regelt dat met een kleine ingebouwde DNS-resolver die antwoordt voor één TLD (standaard `.test`), plus een eenmalige wijziging die je OS ernaar laat wijzen.

## In het kort {#the-short-version}

- De daemon `yerdd` draait een ingebouwde DNS-server. Die beantwoordt `*.test` met `127.0.0.1` (`A`) en `::1` (`AAAA`).
- Je laat je OS `.test`-lookups daarheen sturen, één keer: `sudo yerd elevate resolver`.
- Daarna gaat het automatisch. Parkeer of koppel een project en `<name>.test` wordt opgelost naar loopback, waar de reverse proxy van Yerd klaarstaat.

```mermaid
flowchart TD
    B1["browser"] -->|"blog.test?"| OS["resolver van het OS<br/>(.test naar Yerd gerouteerd)"]
    OS --> DNS["ingebouwde DNS van yerdd"]
    DNS -->|antwoordt| IP["A 127.0.0.1 / AAAA ::1"]
    B2["browser"] -->|HTTP/HTTPS| Proxy["reverse proxy van yerdd op 127.0.0.1"]
```

::: tip Waarom `.test`?
`.test` is gereserveerd (RFC 6761) en kan nooit op het openbare internet bestaan, dus als je het naar je machine routeert, kan het nooit een echte site verbergen. De TLD is instelbaar; zie [Configuratiebestand](../reference/configuration).
:::

## De ingebouwde resolver {#the-embedded-resolver}

De resolver zit in de crate `yerd-dns`, gebouwd op `hickory-dns`. Hij is gezaghebbend voor precies één zone (je TLD) en verder niets: hij stuurt nooit door, cachet niet en komt niet aan het netwerk.

| Query | Antwoord op de lijn |
|---|---|
| `app.test`, `A` | `NOERROR`, `A 127.0.0.1` |
| `app.test`, `AAAA` | `NOERROR`, `AAAA ::1` |
| `app.test`, elk ander qtype (MX, TXT, …) | `NOERROR`, leeg antwoord |
| `test` (kale TLD-apex) | `NOERROR`, leeg antwoord |
| ongeldig label binnen de zone (`.test`, `app..test`) | gezaghebbend `NXDOMAIN` |
| buiten de zone (`app.com`, `testify`) | `REFUSED`, `AA`-bit gewist |

Goed om te weten:

- Subdomeinen van elke diepte worden opgelost. `a.b.c.app.test` wijst net als `app.test` naar loopback, en het matchen is hoofdletterongevoelig. Een naam naar loopback oplossen is niet hetzelfde als een site die erop antwoordt: routeren is de taak van de reverse proxy, en sinds v2 antwoordt een site alleen op de domeinen die voor hem zijn geregistreerd, dus een naam die in DNS wordt opgelost, kan bij de proxy nog een 404 geven totdat je hem koppelt met `yerd domain add`.
- Records hebben een TTL van 60 seconden (`ANSWER_TTL_SECS`), zodat resolvers niet blijven hangen aan verouderde antwoorden als je setup verandert.
- Query's buiten de zone krijgen `REFUSED` met de `AA`-bit gewist. Als je OS ooit een query die niet voor `.test` is hierheen stuurt, zegt die gewiste bit dat hij het elders moet vragen in plaats van een nepantwoord te vertrouwen.
- Er wordt geen `SOA` meegestuurd in de authority-sectie van `NXDOMAIN`/`NODATA`-antwoorden.

::: info Bewust alleen-lezen
De DNS-server bevat geen logica over je sites. Hij zegt "dat is loopback" voor de hele zone; het routeren naar het juiste project en de juiste PHP-versie gebeurt later in de reverse proxy. Zie [Sites](./sites) en [De daemon](./daemon).
:::

### Hoe de daemon hem bindt {#how-the-daemon-binds-it}

De daemon bindt de resolver op `127.0.0.1` op [`dns_port`](../reference/configuration) uit `yerd.toml`. De standaard is **1053** (`DEFAULT_DNS_PORT`): niet de door mDNS betwiste `5353`, en niet de geprivilegieerde `53`, zodat de daemon hem zonder verhoogde rechten kan binden.

UDP en TCP binden allebei op hetzelfde adres. Zet `dns_port = 0` en de kernel kiest een tijdelijke poort, en probeert opnieuw tot UDP en TCP overeenkomen. Een vaste poort is wel beter, omdat de resolverconfig die je OS opslaat `127.0.0.1:<port>` hard vastlegt, en een stabiele poort houdt dat bestand geldig na herstarts.

::: warning Houd de poort stabiel
Als `dns_port` verandert (of als je `0` gebruikte), kan de config die `yerd elevate resolver` schreef naar een poort wijzen waarop niets luistert. `yerd doctor` vangt dit af door de config te vergelijken met het huidige DNS-adres van de daemon. Herstart Yerd zodat hij de ingestelde poort bindt, en voer daarna `sudo yerd elevate resolver` opnieuw uit.
:::

::: warning Een mislukte bind is niet fataal
Als een ander proces `dns_port` al bezet, stopt de daemon **niet** - hij start in verminderde toestand, zonder `*.test`-resolutie, terwijl de reverse proxy, de PHP-pools en de IPC-server gewoon blijven werken. `yerd status` toont `dns       not resolving - couldn't bind port <port> (run yerd doctor)` in plaats van het gebonden adres, en `yerd doctor` geeft een `DnsPortUnbound`-waarschuwing. Maak de poort vrij, of wijzig `dns_port` in Instellingen ▸ Applicatiepoorten, en herstart dan de daemon. Zie [Diagnose](./diagnostics).
:::

## Het OS naar Yerd laten wijzen {#pointing-the-os-at-yerd}

De resolver van het OS instellen vereist root, dus de controleerbare binary `yerd-helper` doet het, één keer:

```sh
sudo yerd elevate resolver
```

Dit is één onderdeel van de eenmalige setup. De volledige opdracht regelt ook het vertrouwen van de CA en de poortcapability:

```sh
sudo yerd elevate            # trust + resolver + ports, in one go
```

Bij dagelijks gebruik komt root er nooit meer aan te pas. Om het ongedaan te maken:

```sh
sudo yerd unelevate resolver
```

Op macOS is ongedaan maken een **herstel**: als er een eerdere resolver is geback-upt toen Yerd het overnam (zie hieronder), zet `unelevate resolver` die terug en wist het de opgeslagen back-ups; zonder back-up verwijdert het het bestand van Yerd. Op Linux verwijdert het de fragmenten van de TLD uit beide backends (de drop-in voor systemd-resolved en de dnsmasq-regel van NetworkManager), en ook de gedeelde NetworkManager-schakelaar `yerd-dnsmasq.conf`, tenzij een andere Yerd-TLD nog een regel in `dnsmasq.d` heeft.

Installeren en verwijderen zijn idempotent: een al correcte config opnieuw installeren verandert niets (en schrijft geen back-up), en iets verwijderen dat er niet is, slaagt zonder melding.

Zie [Verhoging en rechten](./elevation) voor het rechtenmodel en de [CLI-referentie](../reference/cli/) voor elke vlag.

### Mechanisme per platform {#per-platform-mechanism}

| Platform | Mechanisme | Geschreven bestand | Herladen |
|---|---|---|---|
| **macOS** | `resolver(5)`-bestand per TLD | `/etc/resolver/<tld>` | Geen (gelezen bij de volgende query) |
| **Linux** (systemd-resolved) | drop-in-config | `/etc/systemd/resolved.conf.d/yerd-<tld>.conf` | `systemctl reload-or-restart systemd-resolved` |
| **Linux** (NetworkManager) | dnsmasq-plugin en route per domein | `/etc/NetworkManager/conf.d/yerd-dnsmasq.conf`, `/etc/NetworkManager/dnsmasq.d/yerd-<tld>.conf` | `nmcli general reload conf,dns-full` |
| **Linux** (andere resolver) | geweigerd | - | - |
| **Windows** | NRPT-regel | - | *gepland* |

#### macOS {#macos}

Yerd schrijft een bestand met de naam van de TLD (bijv. `/etc/resolver/test`) met een markeringscommentaar en twee directives:

```text
# Managed by Yerd.
nameserver 127.0.0.1
port 1053
```

Yerd beschouwt een bestand hier als het zijne als het die markering bevat, of, bij bestanden die van vóór de markering stammen, als het naar het DNS-adres van Yerd wijst.

macOS leest het bij de volgende query, dus er hoeft niets te worden herladen.

Als daar al een bestand staat (een restant van Valet of Herd) dat niet naar Yerd wijst, maakt de helper er een back-up van voordat hij het overschrijft. Een bestand van een oudere Yerd (een met de markering) wordt gewoon overschreven, en wordt dus later nooit teruggezet. Back-ups komen in `/Library/Application Support/io.yerd.Yerd/resolver-backups/` als `<tld>-<unix-seconds>.conf`, en `yerd doctor` meldt de meest recente. Een bestand dat al klopt, blijft ongemoeid.

`sudo yerd unelevate resolver` draait dit terug: het zet de meest recente back-up terug over `/etc/resolver/<tld>` en verwijdert daarna de opgeslagen back-ups. Het herstel is beveiligd - de helper schrijft alleen een back-up terug die eigendom is van root, geen symlink is en als geldig resolverbestand te parsen is - dus een gemanipuleerde of onbruikbare back-up wordt overgeslagen en het bestand wordt gewoon verwijderd.

::: tip De `port`-regel is essentieel
Een kale `nameserver 127.0.0.1` (wat Valet/Herd achterlaten) gebruikt standaard poort `53`, waarop niets van Yerd luistert. De `is_installed`-controle vereist dat zowel nameserver als poort overeenkomen met de draaiende daemon, dus een verouderd bestand geldt als "niet geïnstalleerd" en wordt bij de volgende verhoging herschreven.
:::

#### Linux - drop-in voor systemd-resolved {#linux-systemd-resolved-drop-in}

Op systemen met systemd-resolved schrijft Yerd `/etc/systemd/resolved.conf.d/yerd-<tld>.conf`:

```ini
[Resolve]
DNS=127.0.0.1:1053
Domains=~test
```

Het voorvoegsel `~` is de markering van systemd voor alleen routeren: gebruik deze server alleen voor namen onder `test`, zonder Yerd de globale resolver te maken. De helper voert daarna uit:

```sh
systemctl reload-or-restart systemd-resolved
```

De detectie is voorzichtig. Yerd gaat er alleen van uit dat systemd-resolved de baas is als `/run/systemd/resolve` bestaat, of als `/etc/resolv.conf` in de eerste paar regels de markering `systemd-resolved` bevat.

Een route telt alleen als geïnstalleerd als de actieve backend de TLD naar het DNS-adres en de poort van Yerd stuurt. Zolang de NetworkManager-schakelaar van Yerd aan staat, beslist de dnsmasq-regel; anders beslist de drop-in voor systemd-resolved, dus een achtergebleven bestand van de inactieve backend telt nooit mee. Zonder drop-in accepteert Yerd ook een bestand `/etc/systemd/dns-delegate.d/yerd-<tld>.dns-delegate` dat de systeemconfiguratie levert (zie [Declaratieve systemen](./elevation#declarative-systems-nixos)). Yerd schrijft of verwijdert dat bestand nooit.

#### Linux - NetworkManager met dnsmasq {#linux-networkmanager-with-dnsmasq}

Als resolved ontbreekt en NetworkManager wordt gedetecteerd, schrijft Yerd een override `[main] dns=dnsmasq` en een smalle regel zoals `server=/test/127.0.0.1#1053`. De programma's `dnsmasq` en `nmcli` moeten al zijn geïnstalleerd; Yerd installeert geen systeempakketten. Na het herladen van alleen DNS wacht Yerd maximaal vijf seconden tot de lokale resolver van NetworkManager een `.test`-controle beantwoordt, terwijl gewone en VPN-upstream-DNS via NetworkManager blijven lopen.

Als herladen mislukt, zet de helper beide vorige fragmenten terug en probeert hij de vorige configuratie te herladen. Verhoging terugdraaien verwijdert de regel van de TLD in `dnsmasq.d`. De gedeelde schakelaar `[main] dns=dnsmasq` blijft staan zolang een andere Yerd-TLD daar nog een regel heeft, en verdwijnt met de laatste, waardoor de vorige DNS-modus van NetworkManager terugkomt. Andere resolverbeheerders blijven niet ondersteund; Yerd bewerkt `/etc/resolv.conf` nooit rechtstreeks, omdat dat bestand vaak opnieuw wordt gegenereerd.

#### Windows - NRPT (gepland) {#windows-nrpt-planned}

Windows staat op de [roadmap](./services). Het plan routeert `.test` via de Name Resolution Policy Table (NRPT), het eigen mechanisme van Windows per achtervoegsel, naast IPC via named pipes en de certificaatopslag van het systeem. Dit is nog niet geïmplementeerd; op niet-ondersteunde platforms geven de resolverbewerkingen een `Unsupported`-fout.

## De TLD wijzigen {#changing-the-tld}

Yerd serveert standaard `.test`. Je kunt overstappen op een andere TLD van één label, zoals `.yerd`, via **Instellingen ▸ Domeinextensie** in de desktop-app, of vanuit een terminal:

```sh
sudo yerd tld set yerd    # serve sites on *.yerd
sudo yerd tld reset       # back to *.test
```

Een wijziging heeft root nodig, omdat de resolver van het OS wordt vervangen. Yerd installeert de resolver voor de nieuwe TLD, verwijdert die voor de oude, slaat daarna de nieuwe TLD op en herstart de daemon ermee. Mislukt een stap, of annuleer je de wachtwoordvraag, dan draait Yerd de eerdere stappen terug en blijft op de oude TLD. Kan het terugdraaien of de herstart niet worden bevestigd, dan eindigt `yerd tld set` met code `74`; voer `yerd doctor` uit om te zien wat er hersteld moet worden. Er loopt maar één wijziging tegelijk: een tweede `yerd tld set` die in de tussentijd wordt gestart, vanuit de app of een terminal, wordt geweigerd. Ctrl-C indrukken of de terminal sluiten stopt een wijziging niet halverwege; Yerd maakt hem eerst af of draait hem terug. Om van `.test` af te stappen moet de resolver daarvan al geïnstalleerd zijn (`sudo yerd elevate resolver`); teruggaan naar `.test` werkt altijd.

Yerd weigert:

- publieke TLD's, dus elke ICANN-TLD zoals `com`, `dev` of `app`, omdat het naar je machine routeren ervan echte sites zou overschaduwen;
- `local`, `localhost`, `onion` en `invalid`, die netwerken, Tor en browsers apart behandelen;
- namen die op een getal lijken, zoals `123` of `0x1f`, omdat browsers een host die op zo'n getal eindigt als IP-adres lezen;
- `xn--`-labels (Punycode), die browsers weigeren tenzij ze decoderen tot geldige geïnternationaliseerde namen;
- namen met meer dan één label (`dev.test`) of met tekens die niet geldig zijn in een DNS-label.

::: warning Het wijzigen van de TLD kan onverwachte problemen veroorzaken
Yerd zet zijn eigen namen over: sites, proxy's en tunnels reageren op de nieuwe TLD, en HTTPS-certificaten worden op aanvraag voor de nieuwe namen uitgegeven. Niets buiten Yerd wordt bijgewerkt. Project-URL's zoals `APP_URL` in `.env` of de `siteurl` van WordPress, bladwijzers in je browser en andere apparaten die je hebt ingesteld om Yerd te bereiken, houden de oude TLD tot je ze aanpast.
:::

Na een wijziging controleert `yerd doctor` of een naam onder de nieuwe TLD naar Yerd resolvet, en meldt het elke Yerd-resolver die voor een oude TLD is achtergebleven, ongeacht naar welk adres hij wijst, met het commando dat hem verwijdert. `sudo yerd uninstall` verwijdert die ook.

## Controleren of het werkt {#verifying-it-works}

`yerd status` toont het DNS-adres dat de daemon heeft gebonden en of het OS ernaar wijst:

```sh
yerd status
# …
# dns       127.0.0.1:1053
```

Als de resolutie kapotgaat, meldt `yerd doctor` dat en noemt het de oplossing (meestal `sudo yerd elevate resolver`):

```sh
yerd doctor
yerd doctor fix     # auto-repairs the safe ones
```

Je kunt de resolver ook direct bevragen. Hij is gezaghebbend voor de hele zone, dus elke `.test`-naam geeft loopback terug:

```sh
# Ask Yerd's resolver on its port:
dig @127.0.0.1 -p 1053 anything.test A
#   anything.test.   60   IN   A   127.0.0.1

dig @127.0.0.1 -p 1053 anything.test AAAA
#   anything.test.   60   IN   AAAA   ::1
```

Om te bevestigen dat het OS `.test` routeert (niet alleen de poort van Yerd): op macOS geeft `dscacheutil -q host -a name app.test` `127.0.0.1` terug; op Linux met systemd-resolved toont `resolvectl query app.test` het antwoord van `127.0.0.1:1053`.

## Zie ook {#related}

- [HTTPS en certificaten](./https) - de lokale CA vertrouwen zodat `.test`-sites groen worden
- [Sites](./sites) - projecten parkeren en koppelen aan `.test`-namen
- [Toegang via localhost](./localhost-access) - sites bereiken als `.test` niet kan worden gerouteerd
- [Verhoging en rechten](./elevation) - de eenmalige `sudo` en wat die aanraakt
- [De daemon](./daemon) - hoe `yerdd` de resolver bindt en bewaakt
- [Configuratiebestand](../reference/configuration) - `dns_port` en de TLD
- Verdieping voor ontwikkelaars: [yerd-dns](/developer/crates/yerd-dns) en [yerd-platform](/developer/crates/yerd-platform)

Broncode: [github.com/forjedio/yerd](https://github.com/forjedio/yerd).
