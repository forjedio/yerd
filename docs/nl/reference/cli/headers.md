# Response-headers {#response-headers}

Een **response-header** is een naam en waarde die Yerd toevoegt aan elke
response die een site of [hostproxy](./proxies) serveert. De gebruikelijke reden
is CORS: een frontend op `app.test` die een API op `api.test` aanroept, heeft
nodig dat de API antwoordt met `Access-Control-Allow-Origin`.

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd header set <SITE> <NAME> <VALUE>` | Een header instellen op elke response van de site of hostproxy. Een naam die al bestaat, wordt vervangen. | `yerd header set api Access-Control-Allow-Origin https://app.test` |
| `yerd header remove <SITE> <NAME>` | Een header op naam verwijderen (hoofdletterongevoelig). | `yerd header remove api Access-Control-Allow-Origin` |
| `yerd header list [SITE]` | Eigen response-headers tonen, eventueel voor één site of proxy. | `yerd header list api` |

`<SITE>` is een sitenaam of de naam van een hostproxy (namen met punten zoals
`api.account` werken ook). Wordt er een site gekoppeld of geparkeerd met dezelfde
naam als een proxy, dan neemt de site de naam over: commando's bereiken dan de
site, en de opgeslagen headers van de proxy blijven verborgen totdat de site
verdwijnt.

```sh
# A frontend on app.test calling a backend on api.test
yerd header set api Access-Control-Allow-Origin https://app.test
yerd header set api Access-Control-Allow-Credentials true
curl -sI http://api.test/ | grep -i access-control

yerd header list api
yerd header remove api access-control-allow-credentials
```

Waarden met spaties moet je in de shell tussen aanhalingstekens zetten:
`yerd header set api Access-Control-Allow-Headers "Content-Type, Authorization"`.

## Hoe headers worden toegepast {#how-headers-are-applied}

Een ingestelde header **vervangt** een header met dezelfde naam die al in de
response staat, dus hij verschijnt precies één keer met jouw waarde. Hij wordt
toegepast op elke response die Yerd voor de site maakt, op elk domein waarop de
site reageert en via een openbare deeltunnel:

- PHP-responses, met welke status dan ook (inclusief de eigen `404`'s van de app
  en zijn antwoorden op `OPTIONS`-verzoeken);
- statische bestanden en mapindexpagina's;
- de eigen foutpagina's van Yerd voor de site, zoals de `500` die verschijnt als
  PHP niet bereikbaar is;
- de redirects van Yerd, inclusief de redirect van HTTP naar HTTPS voor een
  beveiligde site;
- WebSocket-handshakes.

De `401`-wachtwoordprompt van een [met een wachtwoord beveiligde deling](../../guide/sharing#password-protection)
krijgt alleen je `Access-Control-*`-headers, zodat een cross-origin-aanroeper
de `401` kan lezen; alle andere headers blijven achter het wachtwoord. Een
CORS-preflight (`OPTIONS`) wordt zonder credentials verstuurd, dus op een
beveiligde deling krijgt die nog steeds de `401` en blokkeert de browser het
verzoek.

Responses die een [padregel voor een proxy](./proxies) doorstuurt naar een
aparte service, blijven ongemoeid. Op een met een wachtwoord beveiligde deling
worden bij elke response, ook die van padregels, de cacheheaders aangepast
zodat het CDN van de deling ze nooit opslaat. Yerd beantwoordt een
CORS-preflight-verzoek (`OPTIONS`) ook nooit zelf; je app beantwoordt het, en de
ingestelde headers worden aan dat antwoord toegevoegd.

::: warning Stel CORS op één plek in
Omdat een ingestelde header de eigen waarde van de app vervangt, wordt de waarde
vervangen van een app die dezelfde header al zet (bijvoorbeeld de
`HandleCors`-middleware van Laravel die `Access-Control-Allow-Origin` zet). Kies
óf Yerd óf de app als plek waar je CORS instelt, niet allebei.
:::

## Hostproxy's {#whole-host-proxies}

Een [hostproxy](./proxies) krijgt headers op dezelfde manier, bijvoorbeeld een
Vite- of Node-devserver op `frontend.test` die door een andere lokale site wordt
aangeroepen:

```sh
yerd proxy add frontend http://localhost:5173
yerd header set frontend Access-Control-Allow-Origin https://app.test
curl -sI http://frontend.test/ | grep -i access-control
```

De header wordt toegevoegd aan elke response van de proxy, op elk domein, elke
alias en elke wildcard waarop hij reageert: de eigen responses van de upstream
met welke status dan ook, de `502` die Yerd teruggeeft als de upstream niet
bereikbaar is, de redirect van HTTP naar HTTPS voor een beveiligde proxy, en
WebSocket-handshakes. Een header met dezelfde naam van de upstream wordt
vervangen. De validatieregels hieronder zijn dezelfde als voor een site. Als je
de proxy verwijdert, verdwijnen ook zijn headers.

## Validatie {#validation}

De naam moet een geldige HTTP-headernaam zijn, en de waarde mag niet leeg zijn
en geen besturingstekens bevatten (een tab mag wel); spaties eromheen worden
weggehaald. Headers die Yerd zelf beheert, worden geweigerd: `Connection`,
`Keep-Alive`, `Transfer-Encoding`, `Upgrade`, `TE`, `Trailer`, `Content-Length`,
`Host` en elke naam die begint met `Proxy-`. Hetzelfde geldt voor headers
waarvan vervanging de response zou breken: `Set-Cookie` (dan zou elke cookie die
de app zet wegvallen), `Content-Encoding` en `Content-Range` (die beschrijven de
bytes van de body), en `Location` (dat zou redirects kapen).

## Waar headers worden opgeslagen {#where-headers-are-stored}

In de tabel `[response_headers]` van `yerd.toml` (schema v25+), met als sleutel
de sitenaam voor gekoppelde sites en de document root voor geparkeerde sites,
dezelfde verdeling als bij [`yerd route`](./routes). Headers van hostproxy's
(schema v33+) staan onder `[response_headers.proxy]`, met de proxynaam als
sleutel. Headers blijven bestaan als een site wordt gekoppeld of ontkoppeld, en
verdwijnen als het parkeren van de geparkeerde root wordt opgeheven. Wijzigingen
gelden direct; een herstart is niet nodig.
