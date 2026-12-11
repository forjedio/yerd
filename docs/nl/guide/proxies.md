# Reverse proxy's {#reverse-proxies}

Yerd kan een `.test`-adres voor een service zetten die het niet zelf draait - een
Reverb-server, een Node- of Vite-devserver, een Docker-container, alles wat al op
een poort luistert. De service krijgt de DNS van Yerd, het vertrouwde HTTPS en een
nette `.test`-hostnaam, zonder extra configuratie aan de kant van de service.

Er zijn twee vormen, en voor Laravel-werk wil je meestal de tweede:

- Een **hostproxy** geeft een service een eigen hostnaam:
  `reverb.test` → een service op `localhost:8080`.
- Een **padregel** stuurt één pad *op een bestaande site* naar een service:
  `myapp.test/app` → een service, terwijl elk ander pad op `myapp.test` nog
  steeds door PHP wordt geserveerd. Zo blijft alles **same-origin**, en dat is
  precies wat Laravel Reverb nodig heeft (`wss://myapp.test/app`), zodat cookies
  en CORS werken zonder tweede domein.

Anders dan [Herd](https://herd.laravel.com), dat een nginx-vhost schrijft, zit de
proxy van Yerd in zijn eigen verzoekpad ingebouwd - er valt niets te configureren
en er is geen webserver om te herladen.

## Hostproxy's {#whole-host-proxies}

Wijs een nieuwe `.test`-host naar een draaiende service:

```sh
yerd proxy add reverb http://localhost:8080
```

Nu bereikt `http://reverb.test/` de service. Serveer hem via HTTPS op dezelfde
manier als een site - een proxy wordt op zijn eigen naam beveiligd:

```sh
yerd secure reverb
# https://reverb.test/  (trusted cert, HTTP redirects to HTTPS)
```

Laat hem ergens anders naartoe wijzen met `yerd proxy edit reverb http://localhost:8081`.
De extra domeinen, wildcards en HTTPS-instelling blijven zoals ze zijn. Verwijder
hem met `yerd proxy remove reverb`.

### Namen en extra domeinen {#names-and-extra-domains}

De naam van een proxy mag **punten** bevatten, zodat zijn eigen adres een subdomein kan zijn:

```sh
yerd proxy add api.account http://127.0.0.1:9011
# http://api.account.test/
```

Naast dat adres kan een hostproxy extra domeinen, subdomeinen en
wildcards hebben, precies zoals een site - via dezelfde [`yerd domain`](../reference/cli/domains)-opdrachten,
met de proxynaam op de plek van een sitenaam:

```sh
yerd proxy add account-dev http://127.0.0.1:48087
yerd domain add account-dev custom-domain.test
yerd domain add account-dev '*.account-dev.test'
yerd domain primary account-dev custom-domain.test
```

`yerd proxy list` toont de domeinen van een aangepaste proxy eronder en markeert
het primaire domein; `yerd domain list` blijft alleen voor sites. In de desktop-app
vind je dezelfde bediening op de kaart **Domeinen** in de inspector van een proxy
op de pagina Proxy's.

<ThemedImage light="/images/proxies-light.webp" dark="/images/proxies-dark.webp" alt="De pagina Proxy's: proxy's voor hele domeinen en paden op sites, met in de inspector de route van een proxy (Doorsturen naar met de knop Bewerken), de HTTPS-schakelaar en de domeinen" />

Een domein kan maar door één site of proxy worden geclaimd. Claimen er twee
hetzelfde domein, dan wordt elke **site** vóór een proxy bekeken, en wint een
expliciet toegevoegd domein van een claim op een standaard apex-domein - een proxy
die één domein verliest, houdt zijn andere domeinen, en
[`yerd doctor`](../reference/cli/diagnostics) meldt elk betwist domein met de winnaar.

## Padregels (het Reverb-geval) {#path-rules-the-reverb-case}

Koppel een pad aan een bestaande site. Stel dat `myapp` een Laravel-app is en
Reverb draait op `:8080`:

```sh
yerd proxy add myapp /app http://127.0.0.1:8080
```

- `https://myapp.test/` en al het andere → **PHP** (Laravel), ongewijzigd.
- `https://myapp.test/app` (en `/app/...`) → **Reverb**, inclusief websockets.

De regel erft de TLS van de site, dus zodra `myapp` beveiligd is, is het pad
`/app` dat ook - je JS-client maakt op dezelfde origin verbinding met
`wss://myapp.test/app`. Het volledige pad gaat ongewijzigd door naar de upstream
(`/app/...` komt bij Reverb aan als `/app/...`), en dat is wat Reverb verwacht.

Laat een regel naar een andere upstream wijzen met
`yerd proxy edit myapp /app http://127.0.0.1:8081`; de site en het pad blijven
zoals ze zijn. Regels die een service beheert (zoals de `/app`-regel die de
Reverb-service van een site toevoegt), volgen de poort van de service en kun je
niet direct bewerken: wijzig die in plaats daarvan met
`yerd service set-port reverb:myapp <port>`. Verwijder een regel met
`yerd proxy remove myapp /app`.

In de desktop-app voegt **Nieuwe proxy** op de pagina Proxy's beide vormen toe:
kies **Een heel domein** of **Een pad op een site**, dan de naam of de site en
het pad, en de upstream.

<ThemedImage light="/images/proxies-new-light.webp" dark="/images/proxies-new-dark.webp" alt="Het dialoogvenster Nieuwe proxy in de modus Een pad op een site, dat invoicing.test/app doorstuurt naar 127.0.0.1:8081" />

Om de upstream van een bestaande proxy of een bestaand pad te wijzigen, selecteer
je die en gebruik je de knop **Bewerken** op de rij "Doorsturen naar" in de
inspector. Het dialoogvenster accepteert hetzelfde `http://`-adres als Nieuwe
proxy, en **Opslaan** blijft uitgeschakeld totdat het adres echt verandert. Een
pad dat een service beheert, toont "Beheerd door" in plaats van de knop.

<ThemedImage light="/images/proxies-edit-light.webp" dark="/images/proxies-edit-dark.webp" alt="Het dialoogvenster Upstream bewerken voor account.test, dat het adres bij Doorsturen naar wijzigt van 127.0.0.1:48087 naar 127.0.0.1:48088" />

## Upstreams en headers {#upstreams-and-headers}

De upstream is `http://host:port` of `https://host:port`. In de desktop-app
betekent een ontbrekend schema `http://`, en een losse poort (`3000`) betekent die
poort op `127.0.0.1`. Bij een `https://`-upstream controleert Yerd het certificaat
voor een echte publieke host, maar **slaat het de controle over voor een lokale
host** (`localhost`, een loopback- of privé-IP, of een `.test`-naam) - daar zijn
zelfondertekende dev-backends de norm.

Yerd behoudt de oorspronkelijke `Host`-header (veel upstreams kiezen hun vhost op
basis daarvan) en voegt `X-Forwarded-For`, `X-Forwarded-Proto`, `X-Forwarded-Host`
en `X-Real-IP` toe. Websocket-upgrades worden doorgetunneld. Als de upstream
niet bereikbaar is, geeft een verzoek **`502 Bad Gateway`** terug in plaats van
te blijven hangen.

::: warning Je kunt niet naar Yerd zelf proxyen
Een doel dat terugwijst naar Yerd - een `.test`-host, of `localhost` op de poort
waarop de eigen proxy van Yerd luistert - wordt geweigerd, omdat het eindeloos
zou rondlopen. Laat het doel in plaats daarvan naar de echte poort van de service
wijzen. Zonder root bindt Yerd `8080`/`8443`, dus een devserver op een van
die poorten moet verhuizen.
:::

## Response-headers {#response-headers}

Een hostproxy kan eigen response-headers toevoegen, net zoals een
[site dat kan](./sites#response-headers). Het gangbare geval is CORS voor een
frontend-devserver of Node-app die een andere lokale site aanroept. De naam van een
site gaat voor die van een proxy: als er ook een site `frontend` heet, wijzigt de
onderstaande opdracht de headers van die site, en is de proxy onder deze naam niet
bereikbaar totdat de site is verwijderd of hernoemd.

```sh
yerd header set frontend Access-Control-Allow-Origin https://app.test
```

De header gaat mee met elk antwoord van de proxy, op al zijn domeinen: de
antwoorden van de upstream, de `502` van Yerd als de upstream niet bereikbaar is,
de HTTPS-redirect en WebSocket-handshakes. Een header met dezelfde naam van de
upstream wordt vervangen. In de desktop-app heeft de inspector van een proxy voor
een heel domein een kaart **Response-headers** met **Header toevoegen**,
**Bewerken** en **Verwijderen**. Padregels krijgen geen headers. Zie
[Response-headers](../reference/cli/headers) voor de validatieregels.

<ThemedImage light="/images/proxies-header-dialog-light.webp" dark="/images/proxies-header-dialog-dark.webp" alt="Het dialoogvenster Response-header toevoegen voor de proxy frontend.test, met de naam Access-Control-Allow-Origin en de waarde https://app.test" />

## Tonen wat er is ingesteld {#listing-what-s-configured}

```sh
yerd proxy list
```

toont elke hostproxy en elke padregel per site. `yerd --json proxy
list` geeft dezelfde gegevens als JSON, voor scripts of de desktop-app.

Voor alle opdrachten, flags en validatieregels, zie de
[CLI-referentie voor proxy's](../reference/cli/proxies).
