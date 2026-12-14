# Sites delen {#sharing-sites}

Yerd kan **een lokale site op het openbare internet publiceren** via een beveiligde HTTPS-URL,
zodat je werk in uitvoering kunt delen, een webhook kunt testen of een demo kunt geven vanaf je eigen machine
zonder iets te deployen. Dat gaat via een tunnelprovider:
[Cloudflare Tunnel](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/)
(`cloudflared`), [ngrok](https://ngrok.com) of [zrok](https://zrok.io). Elke
verbinding is **alleen uitgaand** - geen inkomende poorten, geen routerconfiguratie, geen `sudo` -
en past dus bij Yerds aanpak zonder root.

Delen is opt-in en per site. Een site is nooit bereikbaar vanaf internet totdat
je hem expliciet deelt. Een site kan via **meerdere providers tegelijk** worden
gedeeld: elke deling krijgt een eigen openbare URL, en als je er één stopt, blijven
de andere draaien.

Cloudflare heeft twee varianten, en je kunt beide gebruiken:

- **Snel delen** - met één klik krijg je een willekeurige `https://<name>.trycloudflare.com`-URL.
  Geen Cloudflare-account, geen config, niets in te stellen. Ideaal voor een
  snelle demo of een eenmalige webhooktest.
- **Benoemde tunnels** - een vaste hostnaam op **je eigen** door Cloudflare beheerde domein
  (bijv. `app.example.com`), met een tunnel op je account erachter. Ideaal als je
  een URL wilt die niet verandert.

::: warning Iedereen met de URL kan je site bereiken
Delen serveert je lokale site zoals hij is. Zolang een tunnel actief is, kan iedereen die
de URL heeft hem laden, tenzij je [een wachtwoord voor de deling instelt](#password-protection). Stop
de tunnel als je klaar bent. URL's van snelle tunnels zijn niet te raden, maar wel openbaar; de
hostnamen van benoemde tunnels kies je zelf.
:::

## Voordat je deelt {#before-you-share}

Elke provider draait een eigen agent-binary, en een deling heeft alleen de binary nodig van de
provider waar hij via loopt:

| Provider | Binary | Account nodig |
| --- | --- | --- |
| Cloudflare | `cloudflared` (2023.3.0 of nieuwer) | Geen voor een snelle link; een Cloudflare-account voor [je eigen domein](#named-tunnels) |
| ngrok | `ngrok` (3.16.0 of nieuwer voor een statisch domein) | Een ngrok-authtoken |
| zrok | `zrok2` (zrok v2) | Een zrok-accounttoken, één keer gebruikt om deze machine in te schakelen |

Alle drie zijn beheerde [tools](./tooling): Yerd **downloadt ze wanneer nodig**
(officiële builds, gecontroleerd met een checksum) naar `{data}/tools/` - geen ervan is meegeleverd,
en er wordt niets aan je systeem veranderd. Een kopie die al op je `PATH` staat, wordt gedetecteerd en
in plaats daarvan gebruikt; zodra je de eigen kopie van Yerd installeert, gaat die voor.

```sh
yerd install tool cloudflared
yerd install tool ngrok
yerd install tool zrok
```

Geïnstalleerde tools zijn ook opdrachten in `{data}/bin`, dus ze staan op je `PATH`
na `yerd path install`. Updates verschijnen in **Tools** net als bij elke andere tool
(voer `yerd install tool <name>` opnieuw uit om via de CLI bij te werken). Een tool verwijderen
wordt geweigerd zolang er een deling via die tool draait.

In de desktop-app installeer, update en verwijder je ze via **Tools**. Het
sheet [Providers](#tunnel-providers) op de pagina **Delen** laat zien welke binary elke
provider gebruikt (**Kopie van Yerd** of **Gevonden op PATH**), met **Tools openen**
als hij ontbreekt en **Bijwerken** als er een update beschikbaar is.

## Tunnelproviders {#tunnel-providers}

Yerd deelt via drie tunnelproviders: Cloudflare,
[ngrok](https://ngrok.com) en [zrok](https://zrok.io). Elke provider heeft een eigen
account en eigen URL's. Op de pagina **Delen** opent **Providers** het sheet
**Tunnelproviders**: links staan de providers met een status,
rechts de instellingen van de geselecteerde provider, en **Standaard voor nieuwe
delingen** staat onder de lijst.

| Status | Betekenis |
| --- | --- |
| **Klaar** | De provider kan delen. |
| **Instellen nodig** | De binary is er, maar de accountstap is nog niet gedaan (ngrok: geen authtoken opgeslagen; zrok: deze machine is niet ingeschakeld). |
| **Niet geïnstalleerd** | Er is geen binary gevonden. Installeer hem via **Tools** (of `yerd install tool ngrok` / `yerd install tool zrok`). |

Elk paneel begint met de binary die in gebruik is (zie [Voordat je deelt](#before-you-share))
en een **Opnieuw controleren** voor nadat je er een hebt geïnstalleerd.

Via de CLI toont `yerd tunnel providers` hetzelfde overzicht.

### Cloudflare {#cloudflare}

Het Cloudflare-paneel toont de `cloudflared`-binary, koppelt je Cloudflare-account
en maakt, herstart of verwijdert de tunnel voor je domein (zie
[Benoemde tunnels](#named-tunnels)). Snelle links hebben
geen account nodig, dus Cloudflare is klaar zodra `cloudflared` is geïnstalleerd.

Als je `cloudflared` verwijdert, blijven je Cloudflare-login en tunnels behouden.

<ThemedImage light="/images/share-setup-light.webp" dark="/images/share-setup-dark.webp" alt="Het Cloudflare-paneel van het Providers-sheet: de cloudflared van Yerd geïnstalleerd, het Cloudflare-account gekoppeld en de domeintunnel live met twee sites" />

### ngrok {#ngrok}

1. Installeer ngrok via **Tools**.
2. Kopieer je authtoken van [dashboard.ngrok.com](https://dashboard.ngrok.com)
   en plak het in het veld **Authtoken**, en klik dan op **Opslaan**.
3. Vul eventueel je **Statisch domein** in (gratis abonnementen bevatten er één), zoals
   `name.ngrok-free.app`. Een geplakte `https://` en een afsluitende `/` worden verwijderd.
   Laat het leeg om het adres te gebruiken dat ngrok aan je account toewijst (bij gratis
   abonnementen een vast dev-domein dat niet verandert tussen delingen).

Het authtoken wordt opgeslagen in het [configbestand](../reference/configuration#tunnel) van Yerd
(dat alleen jouw gebruiker kan lezen) en aan ngrok doorgegeven als `NGROK_AUTHTOKEN`. Het
wordt nooit naar je shellprofiel of naar de eigen config van ngrok geschreven, en Yerd toont het
alleen gemaskeerd (`2fXk••••••••Qa`). **Vervangen** wisselt het, **Token verwijderen**
verwijdert het. ngrok controleert het token pas als een deling start, dus een verkeerd getypt token
staat tot dan nog op **Klaar**.

<ThemedImage light="/images/share-providers-ngrok-light.webp" dark="/images/share-providers-ngrok-dark.webp" alt="Het ngrok-paneel van het Providers-sheet: ngrok 3.39.13 van Yerd, een opgeslagen authtoken gemaskeerd weergegeven en het statische domein acme-demo.ngrok-free.app" />

```sh
pbpaste | yerd tunnel ngrok token          # read the token from stdin
yerd tunnel ngrok domain name.ngrok-free.app
yerd tunnel ngrok token --clear
```

### zrok {#zrok}

zrok wordt één keer per machine ingeschakeld met een zrok-accounttoken:

1. Installeer zrok via **Tools**.
2. Kopieer je accounttoken van [zrok.io](https://zrok.io), plak het in
   **Deze machine inschakelen** en klik op **Inschakelen**.

Yerd voert `zrok2 enable` uit in **een eigen zrok-omgeving** onder de data-map
(`{data}/tunnel/zrok`), dus je eigen `~/.zrok2` wordt nooit aangeraakt, en
een zrok die je zelf hebt ingeschakeld, heeft geen invloed op Yerd. zrok bewaart het accounttoken
in die omgeving; Yerd slaat geen tweede kopie op. Terwijl `zrok2 enable`
draait (een paar seconden), staat het token op de opdrachtregel, dus andere gebruikers
op dezelfde machine kunnen het kort in de proceslijst zien.

**Uitschakelen** voert `zrok2 disable` uit en ontkoppelt deze machine van je zrok-account,
zodat je hem opnieuw kunt inschakelen met een willekeurig accounttoken. Als zrok het uitschakelen weigert
(bijvoorbeeld omdat het accounttoken is ingetrokken), blijft de lokale omgeving
behouden en wordt de fout getoond.

<ThemedImage light="/images/share-providers-zrok-light.webp" dark="/images/share-providers-zrok-dark.webp" alt="Het zrok-paneel van het Providers-sheet: zrok2 2.0.11 van Yerd met deze machine ingeschakeld en een knop Uitschakelen" />

```sh
pbpaste | yerd tunnel zrok enable
yerd tunnel zrok disable
```

### Standaardprovider {#default-provider}

**Standaard voor nieuwe delingen** (of `yerd tunnel default <cloudflare|ngrok|zrok>`)
kiest de provider die een nieuwe deling gebruikt, tenzij je een andere kiest. In het begin is dat
Cloudflare.

## Snel delen {#quick-share}

De snelste manier om een site online te zetten:

```sh
yerd tunnel share app        # -> https://calm-river-1234.trycloudflare.com
yerd tunnel status           # see live shares, their provider and URLs
yerd tunnel status --qr      # ... with a QR code under each URL, for a phone
yerd tunnel stop app         # take it back offline
```

`share` gebruikt de [standaardprovider](#default-provider) (Cloudflare, tenzij je
dat hebt gewijzigd); `--provider cloudflare|ngrok|zrok` kiest een andere. Een provider
die niet klaar is, geeft een fout die zegt wat je moet instellen; Yerd valt nooit terug op
een andere provider. `stop` zonder `--provider` stopt elke deling van de
site (de koppeling met je eigen domein blijft staan); met `--provider` stopt hij alleen
die ene.

`share` wacht tot de provider meldt dat de deling online is en toont dan
de URL. Als hij niet online kan komen (bijvoorbeeld zonder netwerk), wordt de deling gestopt
en mislukt de opdracht met de reden, zodat een deling die als mislukt is gemeld nooit later alsnog
live gaat.

Snelle tunnels zijn **tijdelijk**:

- De URL verandert elke keer dat je er een start, en ze worden afgebroken als je ze stopt
  of als de daemon stopt. Ze worden nooit hervat als de daemon herstart.
- Zodra een snelle tunnel online is en zijn `cloudflared` crasht, wordt hij
  automatisch herstart, maar Cloudflare geeft bij elke herstart een **nieuwe URL**. Kijk in
  `yerd tunnel status` (of op de pagina Delen) voor de huidige.
- Ze hebben de limieten van Cloudflares snelle tunnels (ongeveer 200 gelijktijdige verzoeken,
  en geen server-sent events), dus ze zijn bedoeld voor development, niet voor productie-
  verkeer.

::: tip "Server IP address could not be found"?
Dat ligt aan de DNS-resolver van je machine, niet aan Yerd - sommige resolvers van providers lossen
verse `*.trycloudflare.com`-namen niet op. Stel de DNS van je systeem in op `1.1.1.1` of
`8.8.8.8` en de URL wordt meteen opgelost.
:::

## Delen via ngrok {#share-through-ngrok}

```sh
yerd tunnel share app --provider ngrok                 # your static domain, if saved
yerd tunnel share blog --provider ngrok --random-url   # your account's ngrok address
yerd tunnel stop app --provider ngrok
```

- Installeer ngrok via **Tools** (of `yerd install tool ngrok`). Een kopie op je
  `PATH` werkt ook, maar dan moet het **ngrok 3.16.0 of nieuwer** zijn om een statisch
  domein te gebruiken (oudere agents kennen de vlag `--url` niet).
- Sla je authtoken op in het sheet **Providers** (of met `yerd tunnel ngrok token`).
- Met een opgeslagen [statisch domein](#ngrok) gebruiken delingen dat, tenzij je de
  **Account-URL** kiest (`--random-url`). Er kan maar één deling tegelijk het statische domein
  gebruiken; de desktop-app schakelt het uit zolang de deling van een andere site het gebruikt,
  en via de CLI meldt ngrok dat zelf met een fout. `--random-url` helpt alleen als
  het adres van je account verschilt van het opgeslagen statische domein. Als het opgeslagen
  domein **wel** het dev-domein van je account is (het gebruikelijke geval bij het gratis abonnement),
  komt `--random-url` op hetzelfde domein uit en mislukt het op dezelfde manier; deel de
  tweede site dan via een andere provider of een ander ngrok-domein.
- Zonder statisch domein, of met `--random-url`, gebruikt de deling het adres dat
  ngrok aan je account toewijst. Bij gratis abonnementen is dat een vast dev-domein, dus
  het verandert niet tussen delingen; `--random-url` betekent alleen "gebruik het opgeslagen
  statische domein van Yerd niet", niet "geef me een nieuw adres".
- Gratis abonnementen beperken hoeveel agents tegelijk kunnen draaien, dus een tweede ngrok-deling kan
  mislukken met een eigen fout van ngrok (bijvoorbeeld `ERR_NGROK_108`). Yerd toont die
  fout ongewijzigd.
- Het gratis abonnement van ngrok toont browsers eenmalig een waarschuwingspagina vóór je site;
  webhooks en API-clients hebben daar geen last van.
- De lokale webinspector van ngrok (poort 4040) staat uit voor de delingen van Yerd, zodat
  meerdere agents er nooit om concurreren.

## Delen via zrok {#share-through-zrok}

```sh
yerd tunnel share app --provider zrok
yerd tunnel stop app --provider zrok
```

- Installeer zrok via **Tools** en [schakel deze machine in](#zrok). Tot
  die tijd wordt een zrok-deling geweigerd met een verwijzing naar `yerd tunnel zrok enable`.
- Elke zrok-deling is een openbare deling met een **nieuwe URL bij elke start**.
- Een deling stoppen verwijdert hem uit je zrok-account. Een deling die hard
  moest worden beëindigd (hij negeerde het stopsignaal vijf seconden lang), kan in de
  zrok-console blijven staan tot zrok hem laat verlopen.
- zrok uitschakelen wordt geweigerd zolang er een zrok-deling draait, en ngrok
  of zrok verwijderen wordt geweigerd zolang er een deling via die tool draait.

Delingen via ngrok en zrok worden afgebroken als de daemon stopt en worden niet
hervat als hij opnieuw start. Een gewijzigde [uitgaande proxy](./corporate-networks)
geldt voor delingen die na de wijziging zijn gestart; herstart een deling om hem over te nemen.

## Benoemde tunnels van Cloudflare (je eigen domein) {#named-tunnels}

Benoemde tunnels publiceren een site op een **vaste hostnaam op een domein dat je al in
Cloudflare beheert**. Ze vereisen eenmalig inloggen op je Cloudflare-account in de browser.

::: tip Alleen Cloudflare
Benoemde tunnels bestaan alleen voor Cloudflare. Het dichtst in de buurt bij ngrok komt een
[statisch domein](#ngrok): elke ngrok-deling gebruikt hetzelfde adres, maar dat staat op
het domein van ngrok (zoals `name.ngrok-free.app`), niet op het jouwe, en er kan maar één site
het tegelijk gebruiken. zrok-delingen krijgen bij elke start een nieuwe URL.
:::

Yerd gebruikt één gebundelde tunnel die elke site serveert die je openbaar maakt (één
proces, één config), dus je maakt de tunnel één keer aan en zet daarna alleen nog aan welke
sites live zijn.

### 1. Je Cloudflare-account koppelen {#_1-connect-your-cloudflare-account}

```sh
yerd tunnel login
```

Dit opent je browser om Yerd toegang te geven tot een van je Cloudflare-zones. Het
accountcertificaat wordt in de data-map van de daemon opgeslagen en verlaat
je machine nooit. Na het inloggen haalt Yerd het **geautoriseerde domein** op en toont het
(bijv. `example.com`), zodat je weet welke hostnamen je kunt gebruiken.

### 2. Een tunnel aanmaken {#_2-create-a-tunnel}

```sh
yerd tunnel create my-tunnel
```

Yerd ondersteunt één benoemde tunnel tegelijk; verwijder hem voordat je een nieuwe aanmaakt.

### 3. Een site openbaar maken {#_3-expose-a-site}

Maak het DNS-record aan voor een openbare hostnaam op je geautoriseerde domein en koppel
er dan een site aan:

```sh
yerd tunnel route my-tunnel app.example.com   # create the proxied DNS record
yerd tunnel set-host app app.example.com      # record the mapping, go live
yerd tunnel list                              # show the tunnel, exposed sites, and domain
```

Meer is er niet nodig dan een hostnaam instellen: de daemon start de benoemde tunnel als die
nog niet draait. Een site toevoegen of verwijderen herstart de tunnel nooit, dus
sites die al openbaar zijn, blijven online terwijl je de andere wijzigt.

Om een site niet langer openbaar te maken:

```sh
yerd tunnel set-host app --clear           # remove the mapping
```

Als je de **laatste** hostnaam wist, stopt de benoemde tunnel.

### Online blijven {#staying-online}

De daemon bewaakt de benoemde tunnel zolang minstens één site een
hostnaam heeft:

- **Automatisch herstarten.** Als `cloudflared` stopt of de verbinding met
  Cloudflare verliest, wordt hij herstart met een backoff van maximaal 30 seconden, en hij blijft
  het proberen zo lang als nodig is (ook bij uren downtime). Er is geen
  toestand waarin hij opgeeft.
- **Hervatten bij starten.** Als de daemon start, brengt hij de benoemde tunnel weer
  online als een site een hostnaam heeft (en je bent ingelogd en er is een tunnel aangemaakt).
  Een achtergebleven `cloudflared` van een gecrashte daemon wordt eerst gestopt,
  zodat een oude connector geen verouderde config kan blijven serveren.
- **Stoppen.** `yerd tunnel unpublish` stopt de tunnel tot de volgende wijziging van een hostnaam
  of de volgende start van de daemon. Om de benoemde tunnel
  ook na herstarts offline te houden, wis je de hostnamen (`set-host <site> --clear`).
  `yerd tunnel publish` start hem opnieuw (een live tunnel wordt nooit herstart).

### Tunneltoestanden {#tunnel-states}

`yerd tunnel status` en de pagina Delen melden de echte gezondheid aan de edge, niet alleen
of er een proces bestaat:

| Toestand | Betekenis |
| --- | --- |
| `connecting` | `cloudflared` start en heeft de edge van Cloudflare nog niet bereikt. |
| `online` | Verbonden met de edge en verzoeken aan het serveren. |
| `reconnecting` | Hij was online, maar de verbinding met de edge is weggevallen; `cloudflared` herstelt zich. |
| `failed` | Het proces is gestopt of heeft nooit verbinding gemaakt. Weergegeven als `failed, retrying`, omdat het na de backoff wordt herstart. Een snelle deling die helemaal niet opkomt, wordt verwijderd en als fout gemeld. |

Als er iets misging, wordt de meest recente fout van `cloudflared` getoond
onder de tunnel (als een `error:`-regel in de CLI).

## In de desktop-app {#in-the-desktop-app}

De [desktop-app](./desktop-app) heeft een pagina **Delen** in de zijbalk (ook
bereikbaar via het opdrachtpalet). Als er een site wordt gedeeld, toont het item in de zijbalk
een aantal.

- **Providers**-kaarten bovenaan tonen de status van elke provider (Cloudflare
  **Gekoppeld**, ngrok **Token gezet**, zrok **Ingeschakeld**, of **Niet geïnstalleerd** /
  **Niet ingesteld**); **Beheren** opent het Providers-sheet.
- Daaronder toont **Delingen** elke deling met het pictogram van de provider, de site,
  de provider en het soort (Cloudflare **Snelle link** of **Je eigen domein**, ngrok
  **Gereserveerd domein** of **Account-URL**, zrok **Openbare deling**), een statusstip
  en het openbare adres. Het filter **Alle / Cloudflare / ngrok / zrok** beperkt
  de lijst. In een smaller venster wordt de lijst een tabel (site, provider,
  openbare URL en status) en openen de details van een deling in een lade.

  <ThemedImage light="/images/share-light.webp" dark="/images/share-dark.webp" alt="De pagina Delen met de providerkaarten van Cloudflare, ngrok en zrok, het filter Alle / Cloudflare / ngrok / zrok, en een met wachtwoord beveiligde snelle Cloudflare-link geselecteerd waarvan de site ook via ngrok wordt gedeeld" />

- Als je een deling selecteert, zie je de details: de providerbadge, de **Openbare URL**
  met **Kopiëren**, **Openen** en een QR-knop die een code toont om met een telefoon te scannen
  (verborgen zolang de deling mislukt is), een strook met **Provider** / **Lokale site** / **Status**
  met de toestand van de deling (Verbinden, Actief, Opnieuw verbinden, Mislukt, nieuwe poging),
  de laatste fout en de binary in gebruik, de andere delingen van de site onder **wordt ook
  gedeeld** (elk met **Openen**) plus **Ook delen via** voor de providers waar hij
  nog niet via wordt gedeeld, eventuele [preflight-waarschuwingen](#preflight-warnings) in
  amber, en opmerkingen over de limieten van een snelle Cloudflare-link of de
  waarschuwingspagina van ngrok. Een deling per site heeft **Delen stoppen**; een domeindeling heeft
  **Van domein verwijderen**, plus **Tunnel starten** als er sites openbaar zijn maar er helemaal geen
  tunnel draait (bijvoorbeeld na `yerd tunnel unpublish`) of
  **Tunnel herstarten** als hij is mislukt. Een mislukte tunnel probeert het al zelf opnieuw;
  herstarten pikt een net geïnstalleerde `cloudflared` op. Andere openbare sites worden
  nooit onderbroken.
- De sleutelknop stelt het [wachtwoord voor de
  deling](#password-protection) in of verwijdert het. Beveiligde delingen tonen een sleutelpictogram in de lijst.
- **Site delen** opent één dialoog: kies een site, een **Provider** (de standaard is
  vooraf geselecteerd; een provider die niet klaar is, biedt **Instellen**, wat het
  Providers-sheet op die provider opent) en daarna de URL. Voor ngrok met een opgeslagen statisch domein
  kies je **Statisch domein** of **Account-URL**. Als de site al via een andere provider
  wordt gedeeld, meldt een opmerking dat de nieuwe deling een tweede openbare URL toevoegt.
  Voor Cloudflare kies je **Snelle link** of **Je eigen domein**. Voor je eigen domein is de
  **Openbare hostnaam**
  vooraf ingevuld met `{site}.{your-domain}` en moet hij op dat domein blijven; zolang
  Yerd je geautoriseerde domein niet kent, blijft het veld leeg en blijft **Delen**
  uitgeschakeld. Delen maakt het DNS-record aan en de daemon brengt de tunnel online.
  Als je de laatste site verwijdert, gaat hij weer offline.

  <ThemedImage light="/images/share-new-light.webp" dark="/images/share-new-dark.webp" alt="De dialoog Site delen die portal via ngrok deelt, met de providerkaarten van Cloudflare, ngrok en zrok en de optie Statisch domein geselecteerd" />

- **Providers** opent het sheet [Tunnelproviders](#tunnel-providers). Het
  Cloudflare-paneel bevat de rest: welke `cloudflared` in gebruik is (met een link naar
  Tools om hem te installeren of bij te werken), je Cloudflare-account koppelen, en
  de tunnel voor je domein aanmaken, starten of verwijderen. De panelen voor ngrok en zrok
  stellen die providers in, en **Standaard voor nieuwe delingen** kiest de
  standaard. Als je de koppeldialoog sluit voordat je in de browser toestemming geeft,
  wordt het inloggen geannuleerd.
- Het `⋯`-menu van elke site op de [pagina Sites](./sites) heeft ook een snelkoppeling **Openbaar
  delen…** die meteen naar het delen van die site springt, zonder eerst
  naar de pagina Delen te gaan:

  <ThemedImage light="/images/share-site-light.webp" dark="/images/share-site-dark.webp" alt="Het ···-menu van de site-inspector op de pagina Sites, met Openbaar delen… gemarkeerd" />

## Hoe verzoeken je site bereiken {#how-requests-reach-your-site}

Elke tunnel, welke provider ook, maakt verbinding met een aparte, alleen-loopback
listener in de daemon in plaats van met de poorten die `.test`-verkeer serveren,
dus als je poortomleidingen
of [rechtenverhoging](./elevation) wijzigt tijdens het delen, breekt de tunnel niet.
Die listener zoekt de **openbare** hostnaam op, vindt de site waar die bij hoort,
en serveert hem via dezelfde pipeline als lokale verzoeken (proxyregels, statische
bestanden, routeregels, PHP). Cloudflare, ngrok en zrok geven de openbare
hostnaam allemaal ongewijzigd door, dus dezelfde site en hetzelfde [wachtwoord voor de
deling](#password-protection) gelden bij elke provider. Een openbare hostnaam die
niet aan een site is gekoppeld, krijgt een `404`.

Voor je applicatie ziet een getunneld verzoek er zo uit:

- `HTTP_HOST` en `SERVER_NAME` zijn de **openbare** hostnaam (bijvoorbeeld
  `app.example.com` of `calm-river-1234.trycloudflare.com`), nooit de `.test`-naam,
  dus URL's die je app genereert, wijzen naar het openbare adres.
- `HTTPS=on` en `SERVER_PORT=443`, omdat bezoekers HTTPS gebruiken aan de
  edge van de provider. Er is geen omleiding van HTTP naar HTTPS, en frameworks hoeven
  `TrustProxies` niet te configureren om host en schema goed te krijgen.
- `REMOTE_ADDR` is `127.0.0.1` voor elke bezoeker.

::: danger Tools die alleen voor localhost zijn, worden openbaar
Omdat elke getunnelde bezoeker van `127.0.0.1` lijkt te komen, is alles wat je
app alleen voor lokale verzoeken inschakelt - Laravel Debugbar, Telescope, Clockwork,
de profiler van Symfony, een adminpagina met IP-beperking - zichtbaar voor iedereen met de
deel-URL. Schakel die tools uit (of stel een [wachtwoord voor de
deling](#password-protection) in) zolang een site wordt gedeeld.
:::

### Laravel {#laravel}

Een Laravel-site werkt bij delen grotendeels zoals hij is: Yerd geeft hem de openbare host,
`HTTPS=on` en poort 443, dus `url()`, `route()`, redirects en `asset()` wijzen naar
het openbare adres zonder `TrustProxies`-configuratie, en Livewire, Inertia en
gewone formulieren blijven werken. Een paar dingen vragen eerst aandacht.

::: warning Bouw je Vite-assets
De dev-server van Vite (`npm run dev`) draait op je machine op `localhost:5173`, en die
kunnen bezoekers via een deling niet bereiken, dus pagina's laden zonder hun CSS en JS.
Stop de dev-server en voer `npm run build` uit voordat je deelt, en bouw opnieuw
na het wijzigen van frontendcode. Yerd waarschuwt bij het starten van een deling als de dev-server
draait (de webroot heeft een `hot`-bestand), of als een Laravel-site een Vite-config
heeft maar geen productiebuild (`public/build/manifest.json` ontbreekt). Een
site waarvan de pagina's `@vite` niet gebruiken (bijvoorbeeld de welkomstpagina van een verse app), kan
die tweede waarschuwing negeren.
:::

::: warning Zet SESSION_DOMAIN niet vast op .test
Als `.env` `SESSION_DOMAIN` op `.app.test` zet, weigeren browsers de sessie-
cookie op de openbare hostnaam, dus inloggen en formulieren met CSRF-beveiliging mislukken. Haal
de instelling weg, of zet hem op `null`, zolang je deelt. Yerd waarschuwt hiervoor als een deling
start.
:::

::: info Alles wat APP_URL leest, wijst nog naar .test
Alles wat een URL bouwt uit `APP_URL` in plaats van uit het huidige verzoek, blijft
het `.test`-adres gebruiken: links in mail en notificaties uit de queue, geplande
jobs en `artisan`-opdrachten, `Storage::url()` op de `public`-disk, een
`ASSET_URL` die je hebt ingesteld, en signed URL's die in een queue zijn gegenereerd. Zet `APP_URL`
(en `ASSET_URL`, als je die gebruikt) op de URL van de deling terwijl je die test, en zet hem daarna
terug.
:::

::: info Websockets en SPA-authenticatie hebben een eigen config nodig
Laravel Reverb en andere websocketservers gaan niet mee via de deling: Echo
maakt verbinding met de host die in je JS-bundle is ingebouwd (zoals `VITE_REVERB_HOST`), dus
realtime-functies werken alleen lokaal. Cookie-gebaseerde SPA-authenticatie van Sanctum
heeft de hostnaam van de deling nodig in `SANCTUM_STATEFUL_DOMAINS`.
:::

::: info Tools die alleen lokaal zijn, worden openbaar
Debugbar, Telescope, de lokale gate van Horizon, Clockwork en pagina's met IP-beperking
behandelen elke getunnelde bezoeker als `127.0.0.1` (zie de waarschuwing hierboven). Schakel ze
uit of stel een [wachtwoord voor de deling](#password-protection) in zolang de site wordt gedeeld.
Zolang een deling met een wachtwoord is beveiligd, krijgt de eigen Basic- of bearer-token-authenticatie van je app
de `Authorization`-header niet.
:::

### WordPress {#wordpress}

WordPress bouwt links uit de opgeslagen opties `home` en `siteurl`, dus een site
die is geïnstalleerd als `https://app.test`, zou openbare bezoekers normaal terugsturen naar
`.test`. Voor getunnelde verzoeken naar een WordPress-site injecteert Yerd een klein
`auto_prepend_file`-script dat de host in `home` en `siteurl` vervangt door de
openbare (met behoud van het pad van elke URL), alleen voor dat verzoek. Lokale `.test`-verzoeken veranderen niet, en
er wordt niets in de bestanden van de site gewijzigd.

Beperkingen van de override:

- **Er wordt niets naar de database geschreven.** Als je **Instellingen > Algemeen** opslaat via de
  tunnel, blijft de opgeslagen lokale URL behouden, dus de site werkt daarna nog op `.test`.
  Absolute URL's die al in de berichtinhoud zijn opgeslagen (afbeeldingen, links), worden
  niet herschreven en wijzen nog naar `.test`.
- **Wisselwerking met `auto_prepend_file`.** De override wordt aan PHP-FPM doorgegeven als een
  `PHP_VALUE` per verzoek, die FPM bewaart op de worker die het verzoek afhandelde. Totdat
  die worker wordt gerecycled, kan hij een `auto_prepend_file` die je in je
  eigen `php.ini` hebt ingesteld, overschaduwen voor latere verzoeken op dezelfde worker (het script zelf doet
  niets bij verzoeken die niet via een tunnel komen). Een `auto_prepend_file` in een `.user.ini` op siteniveau
  (bijvoorbeeld van een beveiligingsplugin) gaat in plaats daarvan voor, en dan
  geldt de override voor de openbare URL niet. De [inloggen met één klik in
  WordPress](./sites#wordpress-one-click-admin-login) gebruikt hetzelfde mechanisme en
  heeft dezelfde eigenschap.

## Wachtwoordbeveiliging {#password-protection}

Elke gedeelde site kan een wachtwoord vereisen. Bezoekers krijgen een prompt van hun browser
(HTTP basic auth); **elke gebruikersnaam** werkt met het juiste wachtwoord.

```sh
yerd tunnel password app 's3cret'   # protect app on every tunnel
yerd tunnel password app --clear    # remove it
```

- Het wachtwoord geldt voor de site bij elke deling (snel, benoemd, ngrok en
  zrok) en werkt vanaf het volgende verzoek, zonder iets te herstarten.
- Lokale toegang via `.test` krijgt nooit een prompt.
- Yerd controleert het wachtwoord zelf en verwijdert de `Authorization`-header voordat
  het verzoek PHP bereikt. Zolang een deling is beveiligd, krijgt je app nooit
  een `Authorization`-header van getunnelde verzoeken, dus de eigen Basic- of bearer-
  token-authenticatie (van een API, bijvoorbeeld) werkt niet via die deling.
- Het wordt als platte tekst opgeslagen in het [configbestand](../reference/configuration#tunnel) met `0600`
  en wordt nooit teruggestuurd naar de CLI of de desktop-app. Zie het als een lichte
  drempel voor een dev-deling, niet als authenticatie voor productie. Pogingen worden niet
  beperkt in aantal.
- Antwoorden die achter het wachtwoord worden geserveerd, blijven buiten de gedeelde cache van Cloudflare:
  Yerd markeert ze met `Cache-Control: private` (zonder `public` en
  `s-maxage`) en verwijdert headers in de stijl van `CDN-Cache-Control`, omdat de edge-
  cache niet op het wachtwoord sleutelt. Browsers cachen nog steeds zoals je app of
  [response-headers](../reference/cli/headers) aangeven. Pagina's die de edge in de cache heeft gezet
  terwijl de deling open was, kunnen nog worden geserveerd tot ze verlopen, dus stel het
  wachtwoord in voordat je iets deelt dat je app als openbaar cachebaar markeert.

## Preflight-waarschuwingen {#preflight-warnings}

Als een deling start (`share`, `set-host`, `publish`, of de daemon die de
benoemde tunnel hervat), controleert Yerd de site op opstellingen die niet werken voor openbare bezoekers
en toont een waarschuwing: als `warning:`-regels in de deel- en statusuitvoer van de CLI,
en in de desktop-app als melding wanneer de deling start en in amber
in de details van de deling. Waarschuwingen blokkeren de deling nooit.

- **Dev-server van Vite draait.** De webroot heeft een `hot`-bestand, dus de browsers van bezoekers
  proberen assets te laden van `localhost` op hun eigen machine. Stop
  `npm run dev` en voer `npm run build` uit voordat je deelt.
- **Geen productiebuild van Vite.** Een Laravel-site (hij heeft een `artisan`-bestand) met een
  `vite.config.*` maar geen `public/build/manifest.json`. Pagina's die assets laden
  met `@vite`, zouden hun CSS en JS missen, dus voer `npm run build` uit voordat je
  deelt.
- **`SESSION_DOMAIN` vastgezet op de lokale TLD.** Als `.env` `SESSION_DOMAIN`
  op `.app.test` zet (of iets onder je TLD), worden sessiecookies geweigerd op
  de openbare hostnaam en mislukt inloggen. Haal de instelling weg, of zet hem op `null`, zolang je
  deelt.

Waarschuwingen worden één keer berekend, als de deling start. Nadat je de oorzaak hebt opgelost,
verdwijnen ze de volgende keer dat de deling start (stop en deel opnieuw, of stel de hostnaam
opnieuw in).

## Een benoemde tunnel verwijderen {#removing-a-named-tunnel}

```sh
yerd tunnel delete my-tunnel
```

Dit stopt de tunnel, verwijdert hem uit je Cloudflare-account, verwijdert de lokale
credentials en wist de koppelingen van openbare sites, zodat je met een schone lei begint. De
**DNS-records** die je met `set-host`/`route` hebt aangemaakt, worden *niet* verwijderd - verwijder
die in het Cloudflare-dashboard als je ze niet meer wilt.

## Hoe het veilig blijft {#how-it-stays-safe}

- Elke tunnelagent draait **zonder verhoogde rechten**, als de gebruiker van de daemon. Delen roept nooit
  de geprivilegieerde helper aan en opent nooit een openbare luisterpoort - de tunnel
  belt naar buiten, en de origin-listener waarmee hij verbinding maakt, is alleen aan `127.0.0.1`
  gebonden.
- Het accountcertificaat en de credentials per tunnel staan in een `0700`-map
  van de daemon; de desktop-app leest ze nooit.
- Er wordt niets gedeeld totdat je erom vraagt, en snelle tunnels en delingen via ngrok en zrok worden
  afgebroken als de daemon afsluit.
- Het ngrok-authtoken wordt alleen als `NGROK_AUTHTOKEN` aan ngrok doorgegeven, nooit op de
  opdrachtregel, en Yerd draait ngrok met een eigen configbestand, dus je
  `ngrok.yml` wordt nooit gelezen. Als ngrok het token in een fout herhaalt, vervangt Yerd
  het door `***` in de gemelde fout en in het log van de deling als de
  deling mislukt, crasht of stopt. Een deling die na het herhalen blijft draaien
  (bijvoorbeeld nadat het token is ingetrokken), houdt het in zijn log, dat alleen jouw gebruiker
  kan lezen, totdat de deling stopt.

## Opdrachtenoverzicht {#command-reference}

Zie de [CLI-referentie van `yerd tunnel`](../reference/cli/tunnel) voor elke opdracht
en vlag. De opgeslagen koppelingen staan in de sectie `[tunnel]` van het [config-
bestand](../reference/configuration#tunnel).
