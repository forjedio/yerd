# HTTPS en certificaten {#https-certificates}

Yerd geeft elke `.test`-site een echt, vertrouwd HTTPS-certificaat zonder handmatig
werk - geen OpenSSL, geen `mkcert`, geen `.pem`-bestanden heen en weer kopiëren. Je vertrouwt
tijdens de setup **één keer** een enkele lokale certificaatautoriteit, en vanaf dan krijgt elke
site die je beveiligt een vers, door de browser geaccepteerd certificaat zodra het nodig is.

Deze pagina legt uit hoe dat werkt, hoe je HTTPS per site aan- en uitzet, en
welk klein beetje vertrouwen je geeft tijdens de eenmalige stap om rechten te verhogen.

## In het kort {#the-short-version}

```sh
# One-time: trust Yerd's local CA in your OS trust store (run via sudo).
sudo yerd elevate trust

# Per site: turn HTTPS on, then off.
yerd secure my-app      # -> https://my-app.test  (green padlock)
yerd unsecure my-app    # -> back to http://my-app.test only
```

Na `elevate trust` laadt `https://my-app.test` in je browser met een geldig certificaat -
geen waarschuwingen, geen uitzonderingen om doorheen te klikken.

## Hoe automatische HTTPS werkt {#how-automatic-https-works}

De TLS van Yerd zit in de crate `yerd-tls`, volledig gebouwd op pure Rust-libraries:

- **[rcgen](https://github.com/rustls/rcgen)** genereert en ondertekent certificaten.
- **[rustls](https://github.com/rustls/rustls)** termineert TLS in de reverse
  proxy.

Er zit **nergens OpenSSL** in de stack, en er wordt niet naar `mkcert` geshelld.
Een certificaat uitgeven is een library-aanroep, geen extern proces.

Er zijn twee lagen certificaten:

```mermaid
flowchart TD
    CA["Yerd Local CA<br/>(zelfondertekende root, één keer vertrouwd)"] -->|ondertekent| Leaf["leafcertificaat per site<br/>(bijv. my-app.test)"]
    Leaf -->|geserveerd door| Proxy["rustls-reverse-proxy"]
    Proxy --> Browser["je browser (groen hangslot)"]
```

### 1. De lokale certificaatautoriteit {#_1-the-local-certificate-authority}

Als de daemon (`yerdd`) voor het eerst start, genereert hij één lokale
CA - een zelfondertekend rootcertificaat met de naam **"Yerd Local CA"** - en slaat hij het
certificaat en de private key op in de data-map van de daemon. De key is afgeschermd
voor alleen jouw gebruikersaccount (`0600`), en het openbare certificaat is voor iedereen
leesbaar, maar niet *schrijfbaar* voor groep of anderen, zodat de vertrouwenshelper een
gemanipuleerd bestand kan weigeren.

Een paar bewuste eigenschappen van deze CA:

- Het is een **ECDSA P-256**-key (expliciet vastgelegd, niet overgelaten aan een standaard
  van een library).
- Hij is gemarkeerd als CA met een **path-length-beperking van 0**, dus hij kan alleen
  leafcertificaten ondertekenen - nooit tussenliggende CA's.
- De geldigheid is ongeveer **10 jaar** vanaf het genereren.

De CA biedt een vaste **SHA-256-fingerprint** over de DER van zijn certificaat. Die
fingerprint is de beveiligingsgrens die overal wordt gebruikt waar vertrouwen wordt geïnstalleerd of
gecontroleerd - de bestandsnaam op schijf en eventuele weergavewaarden zijn alleen leesbare
labels.

::: info Eén CA, veel sites
Je genereert nooit een CA per site. Er is precies één CA per machine, en elk
sitecertificaat wordt door die CA ondertekend. Daarom hoef je maar één keer te vertrouwen.
:::

### 2. Leafcertificaten per site {#_2-per-site-leaf-certificates}

Yerd geeft **niet** vooraf certificaten uit voor sites die je nog niet hebt bezocht. In plaats daarvan
geeft de proxy een leafcertificaat uit **op het laatste moment, bij het eerste HTTPS-verzoek** voor een
host. Het verloop in de certificaatopslag van de daemon is:

1. Er komt een TLS-handshake binnen met een SNI-hostnaam (zeg `my-app.test`).
2. De opslag kijkt in zijn cache in het geheugen. Bij een treffer hergebruikt hij de gecachete key.
3. Bij een **misser** vraagt hij de CA om een vers leafcertificaat voor die hostnaam,
   slaat het leafcertificaat en de key op als PEM-bestanden naast de CA, parseert
   ze tot een rustls-signing key, cachet die en rondt de handshake af.

SNI-hostnamen worden eerst genormaliseerd (afsluitende punt verwijderd, kleine letters), dus
`my-app.test`, `MY-APP.TEST` en `my-app.test.` komen allemaal uit bij hetzelfde gecachete
certificaat.

Elk leafcertificaat is een modern certificaat met alleen SAN's:

- **Geen Common Name** - de identiteit staat volledig in Subject Alternative Names, zoals
  huidige browsers verwachten.
- **Extended Key Usage: `serverAuth`**, plus de key usages `digitalSignature` en
  `keyEncipherment`.
- Een **Authority Key Identifier** die het terugkoppelt aan de CA.
- Een korte geldigheid (iets meer dan een jaar) met een licht teruggedateerde start om
  klokverschillen op te vangen.
- Een eigen **vers gegenereerde private key** - leaf-keys worden nooit gedeeld met
  de CA of met elkaar.

### Wildcard-SAN's {#wildcard-sans}

De uitgiftelaag accepteert **wildcard-DNS-namen** zoals `*.my-app.test` als
Subject Alternative Names, naast de kale hostnaam. SAN-items worden gevalideerd
als `IA5String`-DNS-namen (ASCII); niet-ASCII-namen worden geweigerd met een duidelijke
fout die naar het foute item wijst. Zo kan één certificaat
een site en zijn subhosts dekken waar dat nodig is. Een wildcard-leafcertificaat wordt uitgegeven
als je voor een site een wildcarddomein registreert met
`yerd domain add <site> '*.<site>.test'`.

::: tip Waarom een leafcertificaat per host in plaats van één groot certificaat
Uitgeven op aanvraag houdt certificaten beperkt tot precies de hostnamen die je
echt gebruikt, en betekent dat je bij een nieuwe site nooit opnieuw iets hoeft te vertrouwen -
het nieuwe leafcertificaat is al ondertekend door de CA die je op dag één hebt vertrouwd.
:::

## De CA vertrouwen (één keer) {#trusting-the-ca-once}

Een zelfondertekende CA wordt niet vertrouwd door je OS of browsers totdat je hem aan een
trust store toevoegt. Die ene handeling is de eenmalige stap:

```sh
sudo yerd elevate trust
```

Dit is het **enige** deel van HTTPS dat root nodig heeft, en het hoort bij de bredere
eenmalige setup. Zie [Verhoging en rechten](./elevation) voor het volledige beeld
van wat met verhoogde rechten draait en waarom.

Onder de motorkap doet `yerd elevate trust` het geprivilegieerde werk niet zelf.
Het vraagt de daemon om het pad van het CA-certificaat, controleert dat dat bestand van
jouw gebruiker is en niet voor iedereen schrijfbaar is, en roept dan de kleine, controleerbare
binary **`yerd-helper`** aan om de CA in de trust store van het systeem te installeren. De
helper neemt getypeerde argumenten, roept nooit een shell aan, raakt nooit het
netwerk aan, doet precies één ding en stopt.

Hoe de CA in de systeemopslag belandt, hangt af van het platform:

| Platform | Wat `yerd-helper` doet |
|---|---|
| macOS | `security add-trusted-cert -d -r trustRoot -k /Library/Keychains/System.keychain` (dezelfde aanpak als `mkcert`) |
| Debian / Ubuntu / Alpine | schrijft naar `/usr/local/share/ca-certificates` en voert daarna `update-ca-certificates` uit |
| RHEL / Fedora / CentOS | schrijft naar `/etc/pki/ca-trust/source/anchors` en voert daarna `update-ca-trust extract` uit |
| Arch | schrijft naar `/etc/ca-certificates/trust-source/anchors` en voert daarna `trust extract-compat` uit |

De installatie is **idempotent**. Op macOS geeft `security` een onschuldige exitcode
die niet nul is als het certificaat er al is; Yerd herkent dat geval (door
te bevestigen dat de fingerprint echt in de System-keychain staat) en behandelt het als
geslaagd. Een echte fout - een geannuleerde authenticatieprompt, een vergrendelde keychain - komt
nog steeds als fout naar boven.

### Firefox en andere NSS-apps {#firefox-and-other-nss-apps}

Firefox (en sommige andere tools) **gebruiken de trust store van het OS niet**. Ze houden
per profiel een eigen NSS-certificaatdatabase bij. Yerd regelt dit apart: het
kan de CA in elke gevonden NSS-database installeren - Firefox-profielen plus
`~/.pki/nssdb` - met `certutil`.

Deze stap is **best-effort**:

- Als `certutil` niet op je `PATH` staat, logt Yerd dat en gaat het verder in plaats van
  de hele bewerking te laten mislukken. (Installeer de NSS-tools van je distro - vaak
  `libnss3-tools` - om Firefox-vertrouwen in te schakelen.)
- Resultaten per profiel worden afzonderlijk bijgehouden, dus één ontbrekende database blokkeert
  de andere niet.

::: warning Waarschuwt Firefox nog steeds? Installeer certutil
Als Chrome/Safari groen zijn maar Firefox een certificaatwaarschuwing toont, is de NSS-
installatie vrijwel zeker overgeslagen omdat `certutil` niet beschikbaar was. Installeer
het en voer de vertrouwensstap opnieuw uit.
:::

## PHP en de lokale CA {#php-and-the-local-ca}

Je browser en `curl` in je shell vertrouwen `.test`-HTTPS zodra je
`sudo yerd elevate trust` uitvoert, omdat ze de trust store van het OS lezen. De **meegeleverde
PHP werkt anders**: die controleert TLS tegen een eigen OpenSSL-certificaatbundel,
niet tegen de keychain van het systeem. Zonder hulp mislukt een HTTPS-aanroep vanuit PHP naar een beveiligde `.test`-
site, ook al is de browser tevreden:

```php
Http::get('https://site-b.test/api/example');
// cURL error 60: SSL certificate problem: unable to get local issuer certificate
```

Yerd lost dit automatisch op. Bij het starten van de daemon schrijft het een beheerde bundel,
`cacert.pem`, naar zijn data-map - de openbare rootcertificaten van je host
**plus** de Yerd-CA - en laat de meegeleverde PHP daarnaar wijzen via `openssl.cafile` en
`curl.cainfo`, voor zowel FPM (geserveerde apps) als de CLI (`artisan`, `tinker`,
`composer`). Laravels `Http`/Guzzle, `file_get_contents('https://…')` en curl
controleren daarna allemaal `.test`-certificaten zoals de browser dat doet.

::: info Openbare HTTPS wordt nooit opgeofferd
De beheerde bundel bevat altijd de openbare roots van je host, dus PHP blijft
HTTPS op het echte internet controleren (Composer, externe API's). Als Yerd geen
roots van de host kan vinden, laat het de standaard trust store van PHP bewust ongemoeid in plaats van
het risico te lopen openbare HTTPS te breken - en `yerd doctor` meldt het.
:::

Als een HTTPS-aanroep vanuit PHP naar een `.test`-site na een upgrade van Yerd nog steeds mislukt met `cURL error 60`,
is de daemon waarschijnlijk nog niet herstart (de bundel wordt
bij het opstarten geschreven). Voer `yerd doctor` uit - dat detecteert een ontbrekende of verouderde bundel en kan
hem opnieuw bouwen:

```sh
yerd doctor        # reports "PHP doesn't trust the local CA" if wrong
yerd doctor fix    # rebuilds cacert.pem
```

Zorg voor directe `php`-aanroepen in je shell dat de omgeving van Yerd is ingesteld
met `yerd path install` (dat exporteert `PHPRC`, zodat de CLI de `php.ini` van Yerd leest).

## HTTPS per site aan- en uitzetten {#turning-https-on-and-off-per-site}

HTTPS is een schakelaar per site. Beide opdrachten nemen een site**naam** (geen URL):

```sh
yerd secure my-app      # serve my-app over HTTPS
yerd unsecure my-app    # stop serving my-app over HTTPS
```

| Opdracht | Effect |
|---|---|
| `yerd secure <site>` | Markeert de site als HTTPS-site. (Een geparkeerde site wordt daarbij een expliciet gekoppeld item, zodat de vlag ergens kan staan.) |
| `yerd unsecure <site>` | Wist de HTTPS-vlag; de site wordt alleen nog via gewone HTTP geserveerd. |

Beide zijn gewone opdrachten **zonder verhoogde rechten** - het zijn dunne CLI-aanroepen die de
daemon op zijn siteconfiguratie toepast. Je hebt geen `sudo` nodig om een site te beveiligen of
de beveiliging op te heffen; de enige geprivilegieerde stap is de CA vertrouwen, en dat heb je
al één keer gedaan.

Je ziet in één oogopslag welke sites zijn beveiligd:

```sh
yerd sites
```

De sitelijst toont per site het soort, de PHP-versie, de doc-root en of HTTPS
aan staat. Voor een volledig overzicht van de daemon - inclusief of de CA wordt vertrouwd in de
systeemopslag - gebruik je:

```sh
yerd status
```

Als `yerd status` meldt dat de CA niet wordt vertrouwd, is dat je teken om
`sudo yerd elevate trust` uit te voeren. De diagnostiek van Yerd wijst je daar ook op:

```sh
yerd doctor
```

::: tip Voeg overal --json toe
Elke opdracht accepteert `--json` voor machineleesbare uitvoer, handig als je
het opzetten van sites scriptet of Yerd in CI inbouwt.
:::

## Vertrouwen intrekken {#removing-trust}

Als je de CA ooit weer uit je trust stores wilt halen, draai je de
rechtenverhoging terug:

```sh
sudo yerd unelevate trust
```

Ook dit is idempotent: als de fingerprint van de CA niet in de systeemopslag staat,
is er gewoon niets te verwijderen en slaagt de opdracht zonder melding.

## Zie ook {#see-also}

- [Verhoging en rechten](./elevation) - het volledige model van de eenmalige setup en de
  rechtengrens van `yerd-helper`.
- [Sites](./sites) - de sites die je beveiligt parkeren, koppelen en beheren.
- [DNS en .test-domeinen](./dns) - hoe `*.test` überhaupt bij de proxy
  terechtkomt.
- [CLI-referentie](../reference/cli/) - elke opdracht en vlag.
- Broncode: [`yerd-tls`](https://github.com/forjedio/yerd/tree/main/crates/yerd-tls)
  en [`yerd-helper`](https://github.com/forjedio/yerd/tree/main/bin/yerd-helper)
  op GitHub.
