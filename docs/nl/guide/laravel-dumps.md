# Insights {#insights}

**Insights** laat zien hoe de requests van een site presteren en waar het databasewerk
misgaat. Voeg een site toe, en Yerd timet elke PHP-request die de site serveert,
groepeert ze per route en signaleert queryproblemen zoals N+1's, dubbele query's,
trage query's en te grote reads. Naast de cijfers krijg je de **Live feed**:
uitvoer van `dump()` / `dd()`, query's, jobs, views, logs, cache-events en uitgaande
HTTP-calls, live gestreamd terwijl je app draait.

Alles staat op de pagina **Insights** in de
zijnavigatie van de [desktop-app](./desktop-app). **Je applicatie hoeft niet
aangepast te worden**: geen `composer require`, geen service provider, geen `auto_prepend_file`.

::: info Opname is per site
Insights neemt niets op totdat je de opname van een site start, en het starten van één site
laat alle andere sites ongemoeid. Sites die niet worden opgenomen, kosten zo goed als
niets: er wordt geen timing voor bijgehouden en de PHP-extensie doet niets voor hun
requests.
:::

::: tip Werkt het best met Laravel
Timing, routes en statuscodes werken voor elke PHP-site die Yerd via
PHP-FPM serveert. Query's en dumps zijn framework-onafhankelijk (query's worden op
`PDO`-niveau waargenomen). Routetemplates zoals `/orders/{order}`, en de categorieën jobs, views, logs
en cache, komen van Laravel; andere apps worden gegroepeerd op hun
genormaliseerde URL-pad, of op script voor sites die `.php`-bestanden direct uitvoeren.
:::

## Opname starten {#start-recording}

1. Open **Insights**. Zolang er geen site wordt opgenomen, staat op de pagina **Er worden geen sites
   opgenomen**; klik op **Site toevoegen** (of op het tabblad **+ Site toevoegen** in
   de balk onder de paginakop).
2. Kies een site uit de doorzoekbare lijst (favorieten eerst). Yerd start meteen met de opname
   en geeft de site een tabblad.
3. Laad een willekeurige pagina van de site. Statische bestanden (CSS, JS, afbeeldingen) worden overgeslagen en
   apart geteld; de eerste PHP-request verschijnt binnen een paar seconden.

<ThemedImage light="/images/insights-empty-light.webp" dark="/images/insights-empty-dark.webp" alt="De pagina Insights zonder sites die worden opgenomen: de sitebalk toont alleen + Site toevoegen, en de pagina legt Insights uit met een knop Site toevoegen" />

### Sitetabbladen {#site-tabs}

Elke site die je opneemt of hebt gepauzeerd, krijgt een tabblad in de balk onder de
paginakop, favorieten eerst. Klik op een tabblad om van site te wisselen; de balk scrolt als
er veel zijn. Een groene stip betekent dat de site wordt opgenomen, een grijze dat de opname
gepauzeerd is.

- **+** opent de sitekiezer om nog een site toe te voegen. Sites die al een tabblad hebben,
  zijn grijs.
- **×** op een tabblad stopt de opname van die site en sluit het tabblad. De data blijft
  op schijf staan tot hij verloopt (zie [Opslag](#storage)).

Als je een site opent die geen tabblad heeft (bijvoorbeeld via het menu **⋯ ▸ Insights**
van een site), zie je wat er de afgelopen 24 uur voor is opgenomen, of, als er
niets is, een knop **Opname starten**. Is de data ouder dan het geselecteerde
bereik, dan biedt de pagina ook **Laatste 24 uur tonen** aan. Een gepauzeerde site waarvoor nog niets is opgenomen,
biedt **Opname hervatten** aan.

### Paginabediening {#page-controls}

Rechts in de paginakop vind je:

- **5m / 1h / 24h** kiest het tijdsbereik dat elk tabblad toont.
- **Opname pauzeren** stopt de opname van de geopende site, maar behoudt het tabblad en alles wat
  is opgenomen, zodat je het kunt blijven bekijken zonder dat er nieuwe requests binnenkomen. Druk er
  nog eens op om te hervatten. Gebruik in plaats daarvan **×** op het tabblad als je klaar bent met een site.
- De **prullenbak**knop wist alles wat voor de site is opgenomen (requests,
  grafiekpunten en genegeerde problemen). De opname blijft aan, gepauzeerd of uit, zoals hij was.
- De knop met **schuifregelaars** opent [Insights-instellingen](#thresholds-and-capture-settings).

Welke sites worden opgenomen, wordt opgeslagen in de config van Yerd en overleeft dus herstarts.
Welke sites gepauzeerd zijn, onthoudt de desktop-app op deze machine.

De pagina heeft vier tabbladen: **Overzicht**, **Requests**, **Problemen** en **Live feed**.

## Overzicht {#overview}

Het Overzicht vat het geselecteerde bereik samen:

- **KPI-tegels:** **P50 · warm** en **P95 · warm** (mediaan en 95e percentiel van de
  responstijd van warme requests), **Requests** (met een rate per minuut en het
  aantal overgeslagen statische bestanden), **Mislukt** (het aandeel requests dat een
  5xx teruggaf of PHP nooit bereikte, met de aantallen 5xx en 4xx), en **Query's / request** (het gemiddelde, plus de meeste
  query's die één request uitvoerde en op welke route). Bij 5m en 1h vergelijkt de P50-tegel
  met het vorige venster van dezelfde lengte, en wijst de P95-tegel
  op een piek als één punt in het bereik veel trager was dan de rest.
- **Statusregel:** hoeveel [koude requests](#cold-starts) apart zijn gehouden, en
  of er iets is verworpen ("Elke request opgenomen, 0 samples verworpen", of
  hoeveel requests en extensieframes verloren zijn gegaan).
- **Latency in de tijd:** de p50-lijn, de p95-band en foutstippen over het
  bereik. Minuten zonder warme requests worden overbrugd met een stippellijn en een gedempte
  band, en een amberkleurige stip markeert de p95-piek (beweeg erover voor tijd en waarde).
- **Waar de tijd naartoe gaat:** een gemiddelde warme request opgesplitst in **PHP /
  applicatie**, **Database**, **Uitgaand HTTP** en **Wachten op een worker**.
- **Gevonden problemen:** de belangrijkste problemen in het bereik (zie [Problemen](#issues)).
- **Routes / Requests / Query's:** routes met hun methode, probleemtypen,
  aantal requests, latency (p50, met p95 eronder), query's per request en aandeel
  in de totale tijd; de 10 traagste requests in het bereik; en de duurste
  queryvormen met hun aantal runs, totale en gemiddelde tijd. Klik op een
  kolomkop om erop te sorteren, en nog een keer om de volgorde om te draaien. Routes zijn eerst gesorteerd op
  route, A tot Z; sorteer op **Tijdsaandeel** om de zwaarste bovenaan te zetten. Routes en
  query's zijn de top 50 op totale tijd, en het bijschrift meldt het als een site er
  meer heeft.

<ThemedImage light="/images/insights-overview-light.webp" dark="/images/insights-overview-dark.webp" alt="Het Overzicht van Insights voor acme.test over het afgelopen uur, met sitetabbladen voor acme, crm, acme-api, een gepauzeerde invoicing en portal: KPI-tegels voor P50, P95, requests, mislukt en query's per request, de statusregel voor koude requests, de latencygrafiek met een paar overbrugde lege minuten en een amberkleurige stip voor de p95-piek, waar de tijd naartoe gaat, en de lijst met gevonden problemen" />

De tijd is die van de proxy: hoe lang de browser echt heeft gewacht. Werk dat je app doet
nadat de response is verstuurd (bijvoorbeeld de terminate-middleware van Laravel), telt
niet mee.

## Requests {#requests}

Het tabblad **Requests** toont opgenomen requests met hun methode, pad, status,
tijd en aantal query's en dumps. Filter op pad, status of route, en wissel tussen
**Traagste eerst** en **Recent**.

Kies een request om te zien waar de tijd naartoe ging:

- **Kop en verdeling:** de route, status en tijd, en een balk die de
  request opsplitst in applicatie-, database-, HTTP- en wachttijd op de queue.
- **Problemen:** elk probleem dat de request veroorzaakte, met icoonknoppen om **de
  code te openen in je editor**, **een AI-prompt te kopiëren** die een codeeragent vraagt het probleem
  te onderzoeken en op te lossen, en het **te negeren**. Twee of meer problemen delen één
  waarschuwingsvak dat ingeklapt begint met een aantal ("3 problemen gevonden"); klik erop
  om het uit te klappen. Een genegeerd probleem krimpt tot een notitie van één regel met **Herstellen**.
- **Eventtijdlijn:** de query's, dumps, cache-, log-, HTTP-, job- en
  view-events van de request, elk met een kort typelabel (beweeg erover voor de naam), een kopieerknop
  en een spoor dat laat zien waar in de request het begon en eindigde. Chips filteren
  de tijdlijn op type, en de herhaalde query's van een N+1 worden gegroepeerd in één
  rij die je kunt uitklappen om elke binding te zien.
- **Laravel-fasen:** voor Laravel-apps is de tijdlijn gegroepeerd in **Boot**,
  **Middleware**, **Controller** en **Terminate**, op volgorde, elk met
  starttijd, duur en aantal events. Klik op een fase om hem in of uit te klappen.
  Fasen vereisen de [bijgewerkte PHP-extensie](#the-php-extension); andere apps krijgen een
  platte tijdlijn.

In een smal venster wordt de lijst een tabel en opent de request in een lade.

<ThemedImage light="/images/insights-requests-light.webp" dark="/images/insights-requests-dark.webp" alt="Het tabblad Requests met GET /orders/1042 geselecteerd: de balk met de tijdsverdeling, een ingeklapt vak met 3 problemen gevonden, en de eventtijdlijn gegroepeerd in de fasen Boot, Middleware en Controller met de 48 herhaalde query's in één rij" />

## Problemen {#issues}

Insights controleert de query's van elke request aan de hand van vijf regels:

| Probleem | Gesignaleerd als |
|---|---|
| **N+1** | Dezelfde queryvorm draait vanaf dezelfde coderegel minstens 5 keer in één request, met verschillende waarden (gebonden of inline). |
| **Duplicaat** | Exact dezelfde SQL met dezelfde bindings draait minstens twee keer in één request. |
| **Trage query** | Eén query duurt langer dan 100 ms. |
| **Grote read** | Een read zonder `LIMIT` geeft minstens 1.000 rijen terug. |
| **Te veel query's** | Een request voert meer dan 50 query's uit. |

Dit zijn de standaardwaarden; wijzig ze in
[de instellingen](#thresholds-and-capture-settings). Het tabblad **Problemen** toont elk
probleem in het bereik met hoe vaak het voorkwam, hoeveel requests het raakte en
hoeveel tijd het kostte, en chips beperken de lijst tot één type. Bij elk probleem kun je een
AI-prompt voor een codeeragent kopiëren, en **AI-prompt kopiëren** boven de lijst kopieert één
prompt voor alle getoonde problemen. Negeer met **Probleem negeren** een probleem dat je
niet van plan bent op te lossen; het verhuist naar de chip **Genegeerd** en telt niet meer mee
voor de badge naast **Insights** in de zijbalk, die de open
problemen van al je opgenomen sites toont.

<ThemedImage light="/images/insights-issues-light.webp" dark="/images/insights-issues-dark.webp" alt="Het tabblad Problemen met vijf open problemen voor acme.test: twee N+1's, een dubbele query, een trage query en een grote read, elk met de route en de tijdkosten, plus typechips en een chip Genegeerd" />

## Live feed {#live-feed}

Het tabblad **Live feed** is de ruwe eventstroom voor de geselecteerde site, gegroepeerd per
request: dumps, query's, jobs, views, requestsamenvattingen, logregels, cache-events
en uitgaande HTTP-calls. De details van een request hebben categoriechips met aantallen per request,
een eventfilter en een aanroeperbadge op elk event: beweeg erover voor het
pad relatief aan het project, klik erop om het bestand in je editor te openen.

Standaard bewaart de feed de **25 meest recente requests**. Zet **Geschiedenis
bewaren** aan om in plaats daarvan elke request te bewaren, tot een buffer van 2.000 events. De
prullenbakknop boven de lijst wist hem.

**Losmaken** opent de feed in een eigen venster **Live feed**, zodat je hem
naast je editor en browser kunt houden. Het volgt de site die in Insights is geselecteerd, toont
die in de titelbalk en heeft een knop **Venster bovenop houden**. Het item **Dumps** in de tray
en `⇧⌘D` (`Ctrl+Shift+D`) openen hetzelfde venster.

<ThemedImage light="/images/insights-live-feed-light.webp" dark="/images/insights-live-feed-dark.webp" alt="Het losse venster Live feed voor acme met de dumpserver actief op poort 2304: recente requests links en GET /orders/1042 geselecteerd, met de cache-hit, query's, een dump van een Order-model, een job in de queue en een Blade-view" />

De Live feed toont alleen sites die worden opgenomen, omdat dat de enige
requests zijn die de extensie rapporteert.

| Categorie | Wat het vastlegt |
|---|---|
| **Dumps** | Aanroepen van `dump()`, `dd()`, `ddd()` (weergegeven HTML plus een terugval in platte tekst) |
| **Query's** | Databasequery's van Eloquent / PDO, met SQL, bindings en timing |
| **Jobs** | Gedispatchte queuejobs en hun resultaat (processing / processed / failed) |
| **Views** | Weergegeven Blade-views en de sleutels van hun gebonden data |
| **Requests** | Een samenvatting van elke binnenkomende HTTP-request (methode, URI, status, duur) |
| **Logs** | Logregels, met niveau en context |
| **Cache** | Cache-hits, -misses, -writes en -forgets |
| **HTTP** | Uitgaande calls van HTTP-clients (curl / Guzzle / PSR-18) |

De context-array van een logregel wordt als ingesprongen JSON onder het bericht getoond, en
regels zonder context tonen alleen het niveau en het bericht. Elke contextwaarde wordt
getoond, ook waarden die geen strings zijn: getallen, booleans en `null` verschijnen als
tekst (`"1"`, `"true"`, `"null"`), en arrays en objecten in hun dump-achtige
weergave.

## Koude starts {#cold-starts}

PHP-FPM start workers op aanvraag en stopt ze als ze idle zijn, dus de eerste request
na een rustige periode betaalt voor een nieuwe worker. Insights herkent deze **koude
starts** (de eerste request die een nieuwe worker serveert), houdt ze buiten de
latencycijfers zodat ze p50 en p95 niet vertekenen, en telt ze in de statusregel.
Ze verschijnen wel in de requestlijst, gemarkeerd met **koude start, niet geteld**.

Het herkennen van koude starts vereist de [bijgewerkte PHP-extensie](#the-php-extension).

## Drempels en opname-instellingen {#thresholds-and-capture-settings}

De knop met **schuifregelaars** in de werkbalk opent **Insights-instellingen**:

- **Probleemdrempels:** **N+1-query's** (minstens 5 keer), **Dubbele query's**
  (minstens 2 keer; één query is nooit een duplicaat), **Trage query** (trager
  dan 100 ms), **Grote read** (minstens 1.000 rijen) en **Te veel query's**
  (meer dan 50). Elke waarde moet minstens 1 zijn. Wijzigingen gelden voor requests
  die vanaf dat moment worden opgenomen.
- **Opnemen via de PHP-extensie:** de globale schakelaar voor extensiedata op
  elke site die wordt opgenomen. Uit houdt alleen timing over: requests worden nog steeds getimed en
  gegroepeerd, maar er worden geen query's, dumps of andere events verzameld en de Live feed
  blijft leeg.
- **Dumpserver:** het loopbackadres waar de extensie naar rapporteert
  (standaard `127.0.0.1:2304`) en of hij draait. **Poort wijzigen** opent
  **Instellingen ▸ Applicatiepoorten**.
- **Opgenomen signalen:** één schakelaar per categorie van de Live feed. **Uitgaand HTTP** staat
  standaard uit, omdat het wat overhead toevoegt; de rest staat aan. Wijzigingen
  gaan in bij de volgende request, zonder herstart van PHP.
- **PHP-extensie:** elke geïnstalleerde PHP-versie met **GEÏNSTALLEERD**, **NIET
  GEÏNSTALLEERD** of **TE OUD: ALLEEN TIMING** voor legacy-versies.

<ThemedImage light="/images/insights-settings-light.webp" dark="/images/insights-settings-dark.webp" alt="De dialoog Insights-instellingen: de vijf probleemdrempels, de schakelaar Opnemen via de PHP-extensie, de dumpserver op 127.0.0.1:2304 met Poort wijzigen, de schakelaars voor opgenomen signalen met Uitgaand HTTP uit, en de extensiestatus voor PHP 7.4, 8.3, 8.4 en 8.5" />

## De PHP-extensie {#the-php-extension}

Timing komt van de proxy van Yerd en werkt met elke PHP-versie. Al het andere
(query's, dumps, koude starts, Laravel-routenamen) komt van een native PHP-extensie,
`yerd-dump`, die je app op engineniveau observeert.

Yerd downloadt hem automatisch zolang opnemen aan staat (de standaard): bij het opstarten haalt het de passende build op voor
**elke geïnstalleerde PHP-versie** uit de
releases van [`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext),
controleert hem met SHA-256 en slaat hem op naast je PHP-installaties in
`{data}/php-ext/php-<version>/yerd-dump.so`. Als een nieuwere build de build
op schijf vervangt, herstart Yerd alleen de draaiende PHP-FPM-pool van die versie zodat hij wordt geladen. Dezelfde
controle draait telkens als je de opname van een site start, zodat een nieuwere build
wordt opgepakt zonder Yerd te herstarten.

::: info Alleen timing zonder de bijgewerkte extensie
Insights heeft een release van de extensie nodig die het huidige protocol van Yerd spreekt. Een
oudere build wordt geladen maar blijft inactief, zodat hij nooit alle sites tegelijk vastlegt.
Tot de update er is, tonen sites die worden opgenomen alleen timing, met de hint
**"Alleen timing: installeer of werk de Yerd PHP-extensie bij om query's, dumps en koude starts te zien."**
:::

::: info Vereist een passende gepubliceerde build
De extensie is ABI-specifiek: er is één build per PHP-minor, per besturingssysteem, per
architectuur. Als er nog geen build voor jouw exacte PHP-versie en platform is
gepubliceerd, slaat Yerd die versie stilletjes over, en krijgen de sites erop alleen timing
tot er een passende build uitkomt. De instellingendialoog toont per geïnstalleerde PHP-versie
of de extensie aanwezig is.

De download is **best-effort**: een netwerk- of verificatiefout wordt gelogd en
je sites blijven normaal draaien, alleen zonder extensiedata.
:::

::: warning Legacy PHP: alleen timing
[Legacy PHP-versies](./php-versions#legacy-php-versions) (7.4 / 8.0 / 8.1) hebben
geen `yerd-dump`-build. Sites daarop krijgen nog steeds requesttiming, routes op pad en
statuscodes, maar geen query's, dumps of herkenning van koude starts. De instellingendialoog
markeert ze met **TE OUD: ALLEEN TIMING**.
:::

## Opslag {#storage}

Insights bewaart per site een doorlopend venster van **24 uur**:

- De laatste paar minuten staan in het geheugen; oudere data wordt in batches naar schijf geschreven
  (elke 5 minuten, of eerder bij een drukke site), zodat de opname nooit op de
  schijf wacht.
- Data staat in de statusmap van Yerd in een map `insights/`, één map
  per site, en **overleeft herstarts van de daemon en van je computer**.
- Data ouder dan 24 uur wordt automatisch verwijderd, en alle sites samen zijn
  beperkt tot **2 GiB**. Als een heel drukke site over die grens gaat, verdwijnen eerst de oudste uren
  van alle sites.
- Als je de opname van een site stopt, wordt weggeschreven wat er is; de data blijft zichtbaar
  tot hij verloopt. Gebruik de prullenbakknop om hem meteen te verwijderen.

Bij een crash van de daemon kan de laatste nog niet weggeschreven batch verloren gaan (tot ongeveer 5 minuten).

## Hoe het werkt {#how-it-works}

**De proxy is de klok, de extensie is de verteller.** Voor een site die wordt opgenomen, timet
de ingebouwde proxy van Yerd elke request die hij aan PHP-FPM doorgeeft, van aankomst tot
de laatste byte van de response, en geeft hij de request een unieke trace-id. Die id gaat
met de request mee naar PHP, en de extensie `yerd-dump` labelt alles wat ze
tijdens de request waarneemt met die id, en stuurt aan het eind een korte samenvatting
(inclusief welke worker de request serveerde en welke Laravel-route matchte). De
[daemon](./daemon) van Yerd koppelt die twee via de id, bepaalt de route, de tijdsverdeling
en eventuele problemen, en voegt de request toe aan samenvattingen per minuut voor de grafieken.

Voor sites die niet worden opgenomen, stuurt de proxy geen trace-id en doet de extensie
niets voor de request: geen bestand lezen, geen socket, geen events.

Requests naar de eigen routes van Laravel Boost (alles onder `/_boost/`) worden nooit
opgenomen, zodat het doorsturen van browserlogs je requests niet vervuilt.

De extensie stuurt haar events via een kleine TCP-server die de daemon draait op
**alleen loopback** (`127.0.0.1`, standaardpoort **2304**). Alles blijft op je
machine: er wordt nergens anders iets heen gestuurd, en als de poort al in gebruik is, logt de
daemon dat en probeert hij het opnieuw in plaats van te falen. De opname mag je sites nooit
platleggen of merkbaar vertragen.

::: info Geen CLI-opdrachten
Insights bedien je vanuit de desktop-app; er zijn geen `yerd`-subopdrachten in de CLI
voor. De instellingen worden opgeslagen in je [configbestand](../reference/configuration):
de sites die worden opgenomen en de drempels onder `[insights]`, en de opnameschakelaar,
poort en opgenomen signalen onder `[dumps]`. De app houdt beide synchroon.
:::

## Zie ook {#see-also}

- [PHP-versies](./php-versions): de FPM-pools waarin de extensie wordt geladen.
- [De desktop-app](./desktop-app): waar de pagina Insights en het venster Live feed zitten.
- [Configuratiereferentie](../reference/configuration): de tabellen `[insights]` en `[dumps]` op schijf.
