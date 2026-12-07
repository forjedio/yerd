# Proxy's {#proxies}

Een **reverse proxy** zet een Yerd-adres op `.test` voor een service die al
draait, zodat die dezelfde DNS, HTTPS en browserervaring krijgt als een PHP-site,
zonder dat Yerd de service zelf draait. Er zijn twee vormen:

- Een **hostproxy** koppelt een nieuwe host aan een service: `reverb.test` → een
  Reverb-, Node-, Vite- of Docker-service op een bepaalde poort.
- Een **padregel** koppelt een pad *op een bestaande site* aan een service:
  `myapp.test/app` → een service, terwijl elk ander pad op `myapp.test` gewoon
  door PHP wordt geserveerd. Dit is de same-origin-opzet die Laravel Reverb
  verwacht (`wss://myapp.test/app`), zodat cookies en CORS gewoon werken.

De twee vormen van `yerd proxy add` onderscheid je aan het aantal argumenten:
twee argumenten maken een hostproxy, drie koppelen een padregel aan een site.
`yerd proxy edit` volgt dezelfde conventie om de upstream van een bestaande
proxy te wijzigen.

::: tip Zoek je eigenlijk een pad dat naar een *bestand* verwijst?
Een padregel voor een proxy stuurt door naar een aparte, draaiende service. Wil
je URI's onder een prefix die nergens op matchen naar een bestand **binnen de
site** sturen, zoals een geneste `api/index.php` of `index.html` voor een
JavaScript-SPA, gebruik dan [`yerd route`](./routes). Heeft een site beide op
hetzelfde prefix, dan wint de proxyregel.
:::

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd proxy add <NAME> <URL>` | Een hostproxy maken (`<NAME>.test` → `<URL>`). | `yerd proxy add reverb http://localhost:8080` |
| `yerd proxy add <SITE> <PREFIX> <URL>` | Een padregel toevoegen: verzoeken onder `<PREFIX>` op `<SITE>.test` gaan via de proxy naar `<URL>`. | `yerd proxy add myapp /app http://127.0.0.1:8080` |
| `yerd proxy edit <NAME> <URL>` | De upstream van een hostproxy wijzigen; domeinen, wildcards en HTTPS blijven behouden. | `yerd proxy edit reverb http://localhost:8081` |
| `yerd proxy edit <SITE> <PREFIX> <URL>` | De upstream van een padregel wijzigen. | `yerd proxy edit myapp /app http://127.0.0.1:8081` |
| `yerd proxy remove <NAME>` | Een hostproxy verwijderen. | `yerd proxy remove reverb` |
| `yerd proxy remove <SITE> <PREFIX>` | Een padregel van een site verwijderen. | `yerd proxy remove myapp /app` |
| `yerd proxy list` | Alle hostproxy's en padregels per site tonen. | `yerd proxy list` |

```sh
# Whole-host: front a Reverb server on its own .test domain
yerd proxy add reverb http://localhost:8080
curl http://reverb.test/          # → the Reverb service

# Serve it over HTTPS - a proxy secures exactly like a site
yerd secure reverb
curl https://reverb.test/

# Path rule (the Reverb same-origin case): /app on an existing Laravel site
yerd proxy add myapp /app http://127.0.0.1:8080
# https://myapp.test/        → PHP (Laravel)
# https://myapp.test/app     → Reverb (websockets included)

# Point the path rule at a different port, keeping everything else
yerd proxy edit myapp /app http://127.0.0.1:8081

# List, then remove
yerd proxy list
yerd proxy remove myapp /app
yerd proxy remove reverb
```

Een padregel neemt de TLS van zijn site over: `myapp` beveiligen (`yerd secure
myapp`) beveiligt ook de regel `/app`. Een hostproxy beveilig je op zijn eigen
naam (`yerd secure reverb` / `yerd unsecure reverb`), precies zoals een site.

## Namen en domeinen {#names-and-domains}

De naam van een hostproxy mag **punten** bevatten, zodat het eigen adres van de
proxy een subdomein kan zijn. Naast dat adres krijgt een proxy extra domeinen,
subdomeinen en wildcards precies zoals een site, via dezelfde
[`yerd domain`](./domains)-commando's: geef de proxynaam op waar een sitenaam
zou staan.

```sh
# A dotted name gives the proxy a subdomain address of its own
yerd proxy add api.account http://127.0.0.1:9011
curl http://api.account.test/

# Extra domains and wildcards, exactly as for a site
yerd proxy add account-dev http://127.0.0.1:48087
yerd domain add account-dev custom-domain.test
yerd domain add account-dev '*.account-dev.test'
yerd domain primary account-dev custom-domain.test
```

`yerd proxy list` toont de domeinen van een aangepaste proxy op een ingesprongen
regel eronder, en markeert het primaire domein als je dat hebt veranderd ten
opzichte van de standaard `<name>.<tld>`. `yerd domain list` toont nog steeds
alleen sites.

## Upstreams {#upstreams}

De upstream-`<URL>` is `http://host:port` of `https://host:port`. De poort is
verplicht, behalve voor de standaardpoort (`80`/`443`). Bij een
`https://`-upstream controleert Yerd het certificaat voor een echte publieke
host, maar **slaat het die controle over voor een lokale host** (`localhost`,
een loopback- of privé-IP, of een `.test`-naam), want daar zijn self-signed
dev-backends gebruikelijk.

Het verzoekpad gaat **ongewijzigd** naar de upstream (een nginx-`proxy_pass`
zonder afsluitend pad), dus ook het prefix van een padregel komt bij de upstream
aan: `myapp.test/app/foo` → `<URL>/app/foo`. Yerd behoudt de oorspronkelijke
`Host`-header en voegt de gebruikelijke headers `X-Forwarded-For`,
`X-Forwarded-Proto`, `X-Forwarded-Host` en `X-Real-IP` toe. Websocketverkeer
(`Connection: Upgrade`) wordt doorgetunneld, dus Reverb en Vite HMR werken.

Is de upstream niet bereikbaar, dan geeft een geproxied verzoek
**`502 Bad Gateway`** terug in plaats van te blijven hangen.

## Hoe een verzoek wordt gerouteerd {#how-a-request-routes}

Voor een binnenkomende host zoekt Yerd de bijbehorende site of hostproxy, en dan:

- stuurt een **hostproxy** elk verzoek door naar zijn upstream (geen PHP);
- stuurt een **site** met een passende **padregel** dat verzoek door naar de
  upstream van de regel; elk ander pad wordt zoals gewoonlijk door PHP
  geserveerd. Het matchen gebeurt op het langste prefix met padgrenzen, dus
  `/app` matcht `/app` en `/app/x`, maar **niet** `/apple`.

Botst de naam van een hostproxy met het apex-domein van een echte site, dan wint
de site en valt de proxy weg. Elk **ander** betwist domein wordt per domein
beslist: een expliciet toegevoegd domein wint van een claim op een standaard
apex-domein, en bij gelijke claims wint de eerste claimant. Alle sites komen
vóór alle proxy's, en proxy's onderling in de volgorde van de configuratie. Een
proxy die één domein verliest, houdt zijn andere domeinen. [`yerd doctor`](./diagnostics)
meldt elk betwist domein met de winnaar en de claimanten die het verloren.

::: details Validatie aan de clientkant en beveiligingen
`proxy add` valideert de upstream-URL en, bij een padregel, of het prefix met
`/` begint, voordat het verbinding maakt; een misvormde waarde faalt met een
gebruiksfout (exitcode `2`). De daemon weigert een doel dat **terug naar Yerd
zou lussen**: een `.test`-host, of een loopback-host op een van de eigen
proxypoorten van Yerd. Een proxynaam die botst met een bestaande site of proxy
wordt geweigerd met de melding dat die al bestaat.

`proxy edit` valideert precies zoals `add`. Een onbekende proxy of padregel
wordt als niet gevonden gemeld, en bij een geweigerde wijziging blijft de
bestaande upstream staan. Regels die een service beheert (zoals `/app` van
Reverb) volgen de poort van de service en kun je niet rechtstreeks wijzigen;
gebruik in plaats daarvan `yerd service set-port <service> <port>`. `proxy list`
markeert ze met `(beheerd door <service>)`.
:::

## Zie ook {#see-also}

- [HTTPS en certificaten](../../guide/https) - hoe `secure` een vertrouwd certificaat aanmaakt.
- [Reverse proxy's](../../guide/proxies) - de uitleg in de gids.
- [Domeinen](./domains) - geef een proxy of site meer `.test`-namen.
- [Response-headers](./headers) - voeg headers zoals `Access-Control-Allow-Origin` toe aan een hostproxy.
