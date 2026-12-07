# Routeringsregels {#routing-rules}

Een **routeringsregel** zegt: URI's onder een padprefix die bij geen echt bestand
horen, worden afgehandeld door een doel *binnen de site*. Het is de tegenhanger
voor lokale bestanden van een [padregel voor een proxy](./proxies), die doorstuurt
naar een aparte, draaiende service.

Twee vormen, één mechanisme:

- Een **geneste front controller**: `/api` → `api/index.php`, voor een oud
  PHP-portaal waar een API bij is gekomen (een Yii-, CodeIgniter- of Slim-app in
  een submap). Verzoeken zoals `POST /api/user/login` komen met hun
  oorspronkelijke URI bij de geneste app aan, zodat de eigen router ze kan
  afhandelen.
- Een **JavaScript-SPA**: `/` → `index.html`, zodat deep links via de history-API
  zoals `/dashboard/settings` de app-shell serveren in plaats van een 404.

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd route add <SITE> <PREFIX> <TARGET>` | Een regel toevoegen: URI's onder `<PREFIX>` zonder echt bestand worden afgehandeld door `<TARGET>`. | `yerd route add portal /api api/index.php` |
| `yerd route remove <SITE> <PREFIX>` | Een regel verwijderen op basis van het padprefix. | `yerd route remove portal /api` |
| `yerd route list [SITE]` | Routeringsregels tonen, eventueel voor één site. | `yerd route list portal` |

```sh
# A legacy portal with a Yii API mounted at /api
yerd route add portal /api api/index.php
curl -X POST http://portal.test/api/user/login   # → api/index.php

# A Vite/Vue/React build: deep links serve the app shell
yerd route add dashboard / index.html
curl http://dashboard.test/settings/profile      # → index.html

yerd route list
yerd route remove portal /api
```

## Hoe een regel wordt toegepast {#how-a-rule-is-applied}

Precies zoals nginx' `try_files $uri $uri/ <target>`:

1. Een **echt bestand** wint. `portal.test/api/openapi.json` serveert dat bestand
   als het op schijf bestaat, met of zonder regel.
2. Een **echte map** krijgt nog steeds zijn redirect naar de variant met slash
   en zijn eigen `index.php` of `index.html`.
3. Pas daarna wordt de regel toegepast en handelt het doel het verzoek af.

Het `<TARGET>` is een pad relatief aan de webroot van de site, nooit een absoluut
pad en nooit met `..` erin. Het wordt bij elk verzoek tegen het echte
bestandssysteem gecontroleerd, dus een symlink die buiten de document root van
de site uitkomt, wordt geweigerd in plaats van geserveerd of uitgevoerd.

Prefixen matchen op padgrenzen en het langste prefix wint: `/api` matcht `/api`
en `/api/user`, maar niet `/apix`, en een site met zowel `/` als `/api` stuurt
`/api/user` naar de regel voor `/api`. Een prefix `/` vangt alles op.

Een `.php`-doel draait via PHP-FPM als front controller en accepteert **elke**
HTTP-methode; daardoor werkt `POST /api/user/login`. Elk ander doel wordt als
statisch bestand geserveerd en reageert alleen op `GET` en `HEAD`; al het andere
krijgt `405 Method Not Allowed`.

::: warning Een ontbrekend bestand onder een regel voor `/` geeft 200, geen 404
Met een catch-all-regel `/` → `index.html` serveert een verzoek voor een
werkelijk ontbrekende `/assets/app.js` gewoon `index.html` met een `200`, dus de
browser meldt een JavaScript-syntaxfout in plaats van een nette 404. Dat is zo
bedoeld, en `try_files` en de preview-server van Vite doen hetzelfde: de regel
kan "een route die de SPA afhandelt" niet onderscheiden van "een asset die
gebouwd had moeten zijn" zonder te gokken op basis van de bestandsextensie. Kan
een script niet worden geparsed, controleer dan of de asset is gebouwd.
:::

## Automatische SPA-routering {#automatic-spa-routing}

Een site met een `index.html` en **geen** `index.php` in de webroot krijgt
automatisch routering via de history-API, zonder dat je een regel instelt.
Koppel een gebouwde Vue-, React- of Svelte-app en de deep links werken meteen.

Voeg je een `index.php` toe, dan gaat dit uit, zodat een PHP-app nooit wordt
overschaduwd door een verdwaalde `index.html`.

## Vergeleken met de andere routeringscommando's {#compared-with-the-other-routing-commands}

| | Wat het doet |
| --- | --- |
| `yerd route` | URI's onder een prefix zonder match → **een bestand binnen de site**. |
| [`yerd proxy`](./proxies) | Een hele host of een padprefix → **een aparte, draaiende service** via HTTP. |
| `yerd front-controller <site> on\|off` | Of verzoeken een benoemd `.php`-bestand direct mogen uitvoeren, of via de ene `index.php` van de site moeten lopen. |

Routeringsregels werken in beide front-controllermodi. Heeft een site op
hetzelfde prefix zowel een padregel voor een proxy als een routeringsregel, dan
wint de proxyregel: die onderschept het verzoek nog voordat PHP-resolutie begint.

## Waar regels worden opgeslagen {#where-rules-are-stored}

In de tabel `[route_rules]` van `yerd.toml` (schema v21+), met als sleutel de
sitenaam voor gekoppelde sites en de document root voor geparkeerde sites, dezelfde
verdeling als bij [`[proxy_rules]`](./proxies) en `[domains]`. Regels blijven
bestaan als een site wordt gekoppeld of ontkoppeld, en verdwijnen als het
parkeren van de geparkeerde root wordt opgeheven. Wijzigingen gelden direct; een
herstart is niet nodig.
