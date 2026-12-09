# Tunnel {#tunnel}

De `yerd tunnel`-commando's publiceren een lokale site op het openbare internet
via een tunnelprovider:
[Cloudflare Tunnel](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/)
(`cloudflared`), ngrok of zrok. De verbinding is alleen uitgaand: geen inkomende
poorten, geen `sudo`. De [gids Sites delen](../../guide/sharing) behandelt het
model, de twee niveaus van Cloudflare (snelle tunnels en benoemde tunnels) en de
andere providers; deze pagina is de commandoreferentie.

::: info Elke provider heeft zijn eigen binary nodig
Een deling heeft de agent van zijn provider nodig: `cloudflared` (2023.3.0 of
nieuwer), `ngrok` of `zrok2`. Yerd gebruikt er een die al op je `PATH` staat, of
`yerd install tool cloudflared|ngrok|zrok` (zie [Tools](./tooling)) haalt de
officiële build op (met gecontroleerde checksum) in de datamap van de daemon:
er wordt er geen meegeleverd. Eenmaal geïnstalleerd gaat de kopie van Yerd voor
op een kopie in `PATH`. Een snelle deling via Cloudflare heeft geen account nodig;
benoemde tunnels vereisen eenmalig `yerd tunnel login`, ngrok heeft een authtoken
nodig (`yerd tunnel ngrok token`) en voor zrok moet deze machine ingeschakeld zijn
(`yerd tunnel zrok enable`).
:::

## Commando's {#commands}

| Commando | Beschrijving |
| --- | --- |
| `yerd tunnel share <SITE> [--provider P] [--random-url]` | Een site delen via de standaardprovider, of via `P` (`cloudflare`, `ngrok`, `zrok`). |
| `yerd tunnel stop <SITE> [--provider P]` | Stoppen met het delen van een site (alle delingen ervan, of alleen die via `P`). |
| `yerd tunnel status [--qr]` | Actieve delingen met hun provider tonen, plus de installatiestatus van `cloudflared`. `--qr` voegt per deel-URL een QR-code toe. |
| `yerd tunnel login` | Inloggen bij een Cloudflare-account (opent een browser) voor benoemde tunnels. |
| `yerd tunnel create <NAME>` | Een benoemde tunnel aanmaken op het ingelogde account. |
| `yerd tunnel delete <NAME>` | Een benoemde tunnel verwijderen en lokaal vergeten. |
| `yerd tunnel list` | De benoemde tunnel, de blootgestelde sites en het geautoriseerde domein tonen. |
| `yerd tunnel route <TUNNEL> <HOSTNAME>` | Het geproxyde DNS-record voor een hostnaam aanmaken. |
| `yerd tunnel set-host <SITE> [HOSTNAME] [--clear]` | De openbare hostnaam van een site instellen of wissen (start zo nodig de benoemde tunnel). |
| `yerd tunnel password <SITE> [PASSWORD] [--clear]` | Het delingswachtwoord van een site instellen of wissen. |
| `yerd tunnel publish` | De benoemde tunnel starten als die niet draait. Herstart nooit een actieve tunnel. |
| `yerd tunnel unpublish` | De benoemde tunnel stoppen tot de volgende wijziging van een hostnaam of de volgende start van de daemon. |
| `yerd tunnel providers` | De tunnelproviders tonen, met hun gereedheid en instellingen. |
| `yerd tunnel ngrok token [TOKEN] [--clear]` | Het ngrok-authtoken opslaan of wissen (wordt van stdin gelezen als je het weglaat). |
| `yerd tunnel ngrok domain <DOMAIN> \| --clear` | Het statische ngrok-domein opslaan of wissen. |
| `yerd tunnel zrok enable [TOKEN]` | Deze machine inschakelen voor zrok (token wordt van stdin gelezen als je het weglaat). |
| `yerd tunnel zrok disable` | De zrok-omgeving van Yerd uitschakelen. |
| `yerd tunnel default <cloudflare\|ngrok\|zrok>` | De provider instellen die nieuwe delingen standaard gebruiken. |

```sh
yerd install tool cloudflared
yerd tunnel share app
yerd tunnel status
yerd tunnel stop app
```

## Snelle tunnels {#quick-tunnels}

### `yerd tunnel share <SITE> [--provider P] [--random-url]` {#yerd-tunnel-share-site-provider-p-random-url}

Publiceert `<SITE>` (een sitenaam zoals `app`, of de host `app.test`) via de
[standaardprovider](#yerd-tunnel-default-cloudflare-ngrok-zrok), of via de
provider die `--provider` noemt, en print de URL samen met eventuele
[waarschuwingen uit de voorcontrole](../../guide/sharing#preflight-warnings). Een
site kan tegelijk één deling per provider hebben.

| Optie | Beschrijving |
| --- | --- |
| `--provider <cloudflare\|ngrok\|zrok>` | Via deze provider delen in plaats van via de standaardprovider. |
| `--random-url` | Alleen ngrok: het opgeslagen statische domein niet gebruiken; de deling krijgt in plaats daarvan het adres dat ngrok aan je account toewijst. Is het opgeslagen statische domein het dev-domein van je account, dan kom je op hetzelfde domein uit, dus dit kan niet naast een deling die dat domein al gebruikt; gebruik voor een tweede deling een andere provider of een ander ngrok-domein. |

Via Cloudflare krijgt de site een willekeurige `https://<name>.trycloudflare.com`-URL.
Het commando wacht tot de edge van Cloudflare meldt dat de tunnel online is; komt
die niet online, dan wordt de deling gestopt en mislukt het commando met
`kan tunnel niet starten voor <site>: <reason>`. Vereist `cloudflared`
(`yerd install tool cloudflared`, tenzij er een compatibele op `PATH` staat).

Via ngrok gebruikt de deling het opgeslagen statische domein, tenzij je
`--random-url` opgeeft, en wacht tot ngrok zijn openbare URL logt. Daarvoor moet
ngrok geïnstalleerd zijn en een authtoken opgeslagen (`yerd tunnel ngrok token`);
een fout luidt `kan ngrok share niet starten voor <site>: <reason>`. Via zrok
moet de machine eerst ingeschakeld zijn (`yerd tunnel zrok enable`). Een provider
die niet gereed is, geeft een fout die zegt wat je moet instellen; er wordt niet
teruggevallen op een andere provider.

Elke deling wordt afgebroken bij `stop` of bij het afsluiten van de daemon. Een
tijdelijke URL (een snelle Cloudflare-link of zrok) verandert bij de volgende
deling, en een gecrashte deling wordt automatisch herstart, maar met een
**nieuwe** URL. Een ngrok-deling op het opgeslagen statische domein houdt dat
domein bij volgende delingen en herstarts. Een ngrok-deling zonder opgeslagen
statisch domein, of met `--random-url`, gebruikt het adres dat ngrok aan je
account toewijst: op het gratis abonnement is dat een vast dev-domein dat tussen
delingen niet verandert, en op betaalde abonnementen hangt het af van de
instellingen van het account. Delingen worden na een herstart van de daemon
nooit hervat. Een site delen die al gedeeld wordt (ook een die opnieuw probeert)
houdt de bestaande tunnel aan.

### `yerd tunnel stop <SITE> [--provider P]` {#yerd-tunnel-stop-site-provider-p}

Zonder `--provider` worden alle delingen van de site afgebroken (snelle
Cloudflare-link, ngrok, zrok); de koppeling van de site aan een eigen domein op
de benoemde tunnel blijft staan (gebruik daarvoor `set-host --clear`). Met
`--provider` stopt alleen de deling via die provider en blijven de andere
draaien. Doet niets als de site niet gedeeld wordt.

### `yerd tunnel status` {#yerd-tunnel-status}

Toont de actieve delingen (site, provider, status, URL/hostnaam) en de
geïnstalleerde versie van `cloudflared` (of dat die niet geïnstalleerd is). Een
ngrok-deling op het opgeslagen statische domein toont `ngrok (static domain)`; de
rij van de benoemde tunnel toont `Cloudflare`. De `--json`-uitvoer vermeldt ook of
je ingelogd bent en waar `cloudflared` vandaan komt: `managed` (de eigen download
van Yerd) of `system` (gevonden op je `PATH`).

`STATE` is een van:

| Status | Betekenis |
| --- | --- |
| `connecting` | Wordt gestart; nog niet verbonden met de edge van de provider. |
| `online` | Verbonden en aan het serveren. (`running` in de `--json`-uitvoer.) |
| `reconnecting` | Was online; de verbinding met de edge viel weg en herstelt zich. |
| `failed` | Het proces is gestopt of heeft nooit verbinding gemaakt. Wordt geprint als `failed, retrying`, omdat het na een wachttijd van hooguit 30 seconden opnieuw wordt gestart. Een snelle deling die helemaal niet op gang komt, wordt in plaats daarvan verwijderd en als fout gemeld. |

Een deling met wachtwoord is gemarkeerd met `(password)`. Onder elke rij toont
een regel `error: …` de meest recente fout van de agent van de provider, en
regels `warning: …` tonen de waarschuwingen uit de voorcontrole van de deling (op
de benoemde tunnel voorafgegaan door de site waar ze bij horen).

`--qr` toont na de tabel de publieke URL van elke deling met een QR-code om met
een telefoon te scannen. Een deling die nog op zijn URL wacht, krijgt er geen.
De deeldetails in de desktop-app hebben dezelfde code achter de QR-knop.

```text
cloudflared: 2026.6.1

SITE	PROVIDER	STATE	URL
app	Cloudflare	online	https://calm-river-1234.trycloudflare.com	(password)
  warning: Vite dev server is running (the web root has a `hot` file), ...
app	ngrok (static domain)	online	https://name.ngrok-free.app	(password)
blog	zrok	connecting	-
```

## Benoemde tunnels {#named-tunnels}

Benoemde tunnels serveren een vaste hostnaam op een domein dat je in Cloudflare
beheert. Ze gebruiken één gebundelde tunnel voor alle blootgestelde sites.

### `yerd tunnel login` {#yerd-tunnel-login}

Opent een browser om Yerd te autoriseren voor een Cloudflare-zone. Het
accountcertificaat wordt opgeslagen in de datamap van de daemon. Eén keer per
machine uitvoeren.

### `yerd tunnel create <NAME>` {#yerd-tunnel-create-name}

Maakt een benoemde tunnel aan op het ingelogde account en legt die lokaal vast.
Yerd ondersteunt één benoemde tunnel tegelijk; verwijder de bestaande met
`delete` voordat je een tunnel met een andere naam aanmaakt.

### `yerd tunnel set-host <SITE> [HOSTNAME] [--clear]` {#yerd-tunnel-set-host-site-hostname-clear}

Koppelt `<SITE>` aan een openbare `HOSTNAME` op je geautoriseerde domein en legt
die koppeling vast, zodat de gebundelde tunnel hem serveert. Maak het DNS-record
voor de hostnaam aan met [`route`](#yerd-tunnel-route-tunnel-hostname) (de
desktop-app doet beide in één stap). `HOSTNAME` is **verplicht, tenzij** je
`--clear` opgeeft. `--clear` verwijdert de koppeling van de site (en de twee
sluiten elkaar uit, zodat een vergeten hostnaam hem niet ongemerkt kan wissen).

Een hostnaam instellen start de benoemde tunnel op de achtergrond als die niet
draait (als je ingelogd bent en een tunnel hebt); een actieve tunnel wordt nooit
herstart, dus andere blootgestelde sites blijven bereikbaar. Wis je de
**laatste** hostnaam, dan stopt de benoemde tunnel en blijft hij ook na
herstarts van de daemon uit tot er weer een hostnaam is ingesteld.

```sh
yerd tunnel set-host app app.example.com
yerd tunnel set-host app --clear
```

### `yerd tunnel publish` / `yerd tunnel unpublish` {#yerd-tunnel-publish-yerd-tunnel-unpublish}

`publish` start de gebundelde benoemde tunnel als die niet draait, serveert elke
site met een ingestelde hostnaam en wacht tot de tunnel online is. Het is
idempotent: een actieve (of opnieuw proberende) tunnel blijft ongemoeid. Kan de
tunnel geen verbinding maken, dan slaagt `publish` toch en toont de status
`failed, retrying` met de fout, omdat de daemon het blijft proberen. Het mislukt
alleen meteen als er iets ontbreekt: `cloudflared` is niet geïnstalleerd, je bent
niet ingelogd, er is geen tunnel aangemaakt, geen enkele site heeft een
hostnaam, of de origin-listener van de tunnel draait niet.

`unpublish` stopt de benoemde tunnel en haalt alle benoemde sites offline,
**tot de volgende wijziging van een hostnaam of de volgende start van de
daemon**. Zolang een site een hostnaam heeft, start een nieuwe hostnaam instellen
of de daemon herstarten de tunnel weer; wis de hostnamen om hem offline te
houden.

### `yerd tunnel password <SITE> [PASSWORD] [--clear]` {#yerd-tunnel-password-site-password-clear}

Beschermt `<SITE>` met een delingswachtwoord. Bezoekers via de tunnel (snel of
benoemd) krijgen er via HTTP basic auth om gevraagd; elke gebruikersnaam werkt.
Lokale toegang via `.test` merkt hier niets van. `PASSWORD` is **verplicht,
tenzij** je `--clear` opgeeft, en `--clear` verwijdert het wachtwoord (de twee
sluiten elkaar uit). Wachtwoorden zijn 1 tot 128 bytes zonder controletekens,
gelden vanaf het volgende verzoek en worden opgeslagen in het configbestand met
`0600`. Beschermde sites zijn gemarkeerd met `(password)` in `status` en `list`.

```sh
yerd tunnel password app 's3cret'
yerd tunnel password app --clear
```

::: tip Houd het uit je shellgeschiedenis
Het wachtwoord is een positioneel argument, dus het komt in je shellgeschiedenis
terecht. Zet een spatie voor het commando (met `HISTCONTROL=ignorespace` in bash,
of `setopt HIST_IGNORE_SPACE` in zsh), of stel het in via de desktop-app.
:::

### `yerd tunnel route <TUNNEL> <HOSTNAME>` {#yerd-tunnel-route-tunnel-hostname}

Maakt de geproxyde CNAME aan die `HOSTNAME` naar `TUNNEL` routeert in je
Cloudflare-zone. Voer het één keer per hostnaam uit, vóór (of na) `set-host`.

### `yerd tunnel list` {#yerd-tunnel-list}

Toont de vastgelegde benoemde tunnel, de hostnaamkoppelingen per site die
blootgesteld zijn (beschermde sites zijn gemarkeerd met `(password)`), en het
**geautoriseerde domein** zoals dat uit je account is bepaald.

### `yerd tunnel delete <NAME>` {#yerd-tunnel-delete-name}

Verwijdert de benoemde tunnel uit je Cloudflare-account en vergeet hem lokaal:
stopt het proces, verwijdert de inloggegevens en wist de koppelingen van
blootgestelde sites. Alleen de ene ingestelde tunnel kan verwijderd worden. De
DNS-records die `set-host`/`route` hebben aangemaakt, blijven in je account staan;
verwijder ze in het Cloudflare-dashboard als je ze niet meer wilt.

## Providers {#providers}

Deze commando's stellen de [tunnelproviders](../../guide/sharing#tunnel-providers)
in. Tokens worden nooit teruggeprint: antwoorden tonen het ngrok-authtoken
gemaskeerd.

### `yerd tunnel providers` {#yerd-tunnel-providers}

Toont de status van elke provider (`ready`, `needs setup`, `not installed`), de
gebruikte binary (`(Yerd)` voor de kopie van Yerd, `(PATH <path>)` voor een die op
je `PATH` gevonden is, plus een eventuele update die in Tools klaarstaat) en de
instellingen, en daarna de standaardprovider voor nieuwe delingen. `--json`
print het antwoord van de daemon ongewijzigd.

```text
PROVIDER    STATUS       BINARY                                  SETTINGS
Cloudflare  ready        cloudflared 2026.6.1 (Yerd)             account connected
ngrok       ready        ngrok 3.18.4 (PATH /opt/homebrew/bin/ngrok)  token 2fXk••••••••Qa, domain demo.ngrok-free.app
zrok        needs setup  zrok2 2.0.11 (Yerd)                     not enabled

default for new shares: Cloudflare
```

### `yerd tunnel ngrok token [TOKEN] [--clear]` {#yerd-tunnel-ngrok-token-token-clear}

Slaat het ngrok-authtoken op in de config van Yerd, vanwaar het als
`NGROK_AUTHTOKEN` aan ngrok wordt doorgegeven. Laat het token weg om het van stdin
te lezen, zodat het buiten je shellgeschiedenis blijft (in een terminal vraagt
Yerd erom zonder te tonen wat je typt):

```sh
pbpaste | yerd tunnel ngrok token
yerd tunnel ngrok token 2fXk...
yerd tunnel ngrok token --clear
```

Het token moet uit 1-256 zichtbare ASCII-tekens bestaan, zonder spaties.

### `yerd tunnel ngrok domain <DOMAIN> | --clear` {#yerd-tunnel-ngrok-domain-domain-clear}

Slaat het optionele statische domein op als kale hostnaam: een geplakte
`https://` en een afsluitende `/` worden weggehaald, en een lege waarde wist het.
`--clear` verwijdert het.

```sh
yerd tunnel ngrok domain name.ngrok-free.app
yerd tunnel ngrok domain --clear
```

### `yerd tunnel zrok enable [TOKEN]` {#yerd-tunnel-zrok-enable-token}

Voert `zrok2 enable` uit met het token van je zrok-account in de eigen
zrok-omgeving van Yerd (`{data}/tunnel/zrok`), zodat `~/.zrok2` onaangeroerd
blijft. Laat het token weg om het van stdin te lezen. Mislukt als deze machine
al ingeschakeld is (schakel haar eerst uit) of als zrok niet geïnstalleerd is.

```sh
pbpaste | yerd tunnel zrok enable
```

### `yerd tunnel zrok disable` {#yerd-tunnel-zrok-disable}

Voert `zrok2 disable` uit en koppelt deze machine los van het zrok-account.
Weigert zrok (bijvoorbeeld bij een ingetrokken token), dan blijft de lokale
omgeving bewaard en wordt de reden geprint. Wordt geweigerd zolang er een
zrok-deling draait; stop die eerst (`yerd tunnel stop <SITE> --provider zrok`).

### `yerd tunnel default <cloudflare|ngrok|zrok>` {#yerd-tunnel-default-cloudflare-ngrok-zrok}

Stelt de provider in die nieuwe delingen gebruiken, tenzij er een andere wordt
gekozen.

::: tip Desktop-app
De pagina **Delen** van de desktop-app (onder **Integraties**) regelt dit allemaal
met een doorzoekbare sitekiezer, een schakelaar per site om hem bloot te stellen,
live tunnelgezondheid en delingswachtwoorden per site. Zie de
[gids Sites delen](../../guide/sharing).
:::
