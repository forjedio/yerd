# Toegang via localhost {#localhost-access}

Bij Yerd typ je gewoon `app.test`, maar daarvoor moet de resolver van je besturingssysteem naar de DNS van Yerd verwijzen (`sudo yerd elevate resolver`). Op een dichtgetimmerde machine waar je dat **niet** kunt, worden `*.test`-namen helemaal niet opgelost. Normaal zou je dan vastzitten.

Deze pagina is de uitweg. Yerd serveert **elke** site via gewoon `http://localhost` en laat je kiezen welke, zodat je zonder adminrechten kunt doorwerken.

## In het kort {#the-short-version}

- Wordt `*.test` niet opgelost? Open **`http://localhost:8080/~app.test`**: Yerd koppelt die origin vast aan `app.test` en je bent binnen.
- Geen URL paraat? Open **`http://localhost:8080/`** en kies een site uit de lijst.
- Aan de verkeerde site vastgezet? Open **`http://localhost:8080/~`** om de koppeling te wissen en de sitekiezer weer te zien.
- Schrijf je er scripts tegen? Stuur **`X-Yerd-Site: app.test`** mee en sla het gedoe met cookies over.
- Het werkt **alleen via HTTP** en met **één site per browser tegelijk** (zie [de kanttekeningen](#the-caveats)).

::: tip Dit is de noodoplossing, niet de standaard
Kun je de resolver installeren, doe dat dan: met `.test` werkt het prettiger. Deze pagina is voor als dat echt niet kan. (`8080` is de *rootless HTTP-poort*; dat is de standaard, maar hij is [instelbaar](../reference/configuration), dus vervang hem overal door je echte poort.)
:::

## Waarom je dit nodig zou hebben {#why-you-d-need-it}

Om `app.test` te bereiken zijn twee wijzigingen op OS-niveau nodig, die allebei eenmalig `sudo` vragen: `.test` naar de DNS van Yerd routeren en (optioneel) poort 80/443 binden. Zie [Verhoging en rechten](./elevation). Kun je `sudo yerd elevate resolver` niet uitvoeren, bijvoorbeeld op een beheerde laptop, een CI-machine of in een container, dan geldt:

- De browser kan `app.test` niet oplossen, dus de adresbalk loopt dood.
- Maar de proxy van de daemon luistert **wel** op `127.0.0.1:8080` (de [rootless poort](./elevation#the-rootless-fallback)).
- Een request naar `http://localhost:8080` komt binnen met `Host: localhost`, en dat past bij geen enkele site. Yerd heeft dus een andere manier nodig om te weten *welke* site je bedoelt.

Die andere manier bestaat uit de drie mechanismen hieronder.

## Drie manieren om een site te bereiken {#three-ways-to-reach-a-site}

### 1. De `/~`-wissel-URL (aanbevolen) {#_1-the-switch-url-recommended}

Open:

```
http://localhost:8080/~app.test
```

Yerd herkent het voorvoegsel `/~<domain>`, **zet** de origin `localhost:8080` **vast** op `app.test` (met een cookie) en stuurt je door naar `/`. Vanaf dan wordt elk request naar `http://localhost:8080/...` door `app.test` afgehandeld, ook de absolute links en assets van de app zelf (`/css/app.css`, `redirect('/dashboard')`), omdat de origin van de browser echt `localhost:8080` *is*.

Om naar een andere site te **wisselen**, open je gewoon de `/~`-URL daarvan (`http://localhost:8080/~blog.test`); de koppeling verhuist mee. Een pad achter het domein blijft behouden bij de redirect, dus `…/~app.test/orders/42` brengt je naar `/orders/42` van `app.test`.

```mermaid
sequenceDiagram
    participant B as Browser
    participant P as yerdd-proxy (127.0.0.1:8080)
    B->>P: GET /~app.test/orders/42
    P-->>B: 303 → /orders/42  (Set-Cookie: yerd-site=app)
    B->>P: GET /orders/42  (Cookie: yerd-site=app)
    P-->>B: 200  (geserveerd door app.test)
```

Een **los label** werkt ook: `http://localhost:8080/~app` zet `app` vast, net als `/~app.test`.

**Terug naar de sitekiezer:** open `http://localhost:8080/~` (zonder domein) om de koppeling te wissen. Je wordt dan doorgestuurd naar `/`, waar de sitekiezer weer verschijnt.

### 2. De sitekiezer {#_2-the-site-picker}

Weet je de naam niet meer? Open de kale origin (of een willekeurig pad) in een browser:

```
http://localhost:8080/
```

Zolang er nog geen site is vastgezet, toont Yerd een kleine **kiespagina** met je sites. Klik er een aan en Yerd zet die vast en stuurt je door naar het pad dat je oorspronkelijk opvroeg. De sitekiezer is een gewone browserpagina en verschijnt alleen bij navigaties (HTML-requests), dus hij zit assets en API-calls nooit in de weg.

### 3. De `X-Yerd-Site`-header (voor API-clients) {#_3-the-x-yerd-site-header-for-api-clients}

Scripts en API-clients zouden geen redirects hoeven te volgen en geen cookies hoeven mee te sturen. Stuur in plaats daarvan een header mee:

```sh
curl -H 'X-Yerd-Site: app.test' http://localhost:8080/api/orders
```

Dat request, en alleen dat request, wordt door `app.test` afgehandeld. Geen redirect, geen cookie, geen state. Een los label (`X-Yerd-Site: app`) en de alias zonder streepje `X-Yerdsite` werken allebei.

## In de desktop-app en de CLI {#in-the-desktop-app-cli}

Je typt deze URL's zelden met de hand. Als de resolver niet is geïnstalleerd, toont Yerd automatisch de juiste links:

- De knoppen **Openen** in de **desktop-app** (Sites, Overzicht en de wizard voor een nieuwe site) wijzen naar `http://localhost:8080/~<name>.test` in plaats van `https://<name>.test`, en hun tooltips vermelden dat dit alleen via HTTP werkt.
- **`yerd status`** toont een hint: `reach sites at http://localhost:8080/~<name>.test`.

De knoppen werken dus gewoon; de mechanismen hierboven zijn voor als je het met de hand of vanuit een script aanstuurt.

## De kanttekeningen {#the-caveats}

::: warning Alleen HTTP
Er is geen TLS-certificaat voor `localhost` (de certificaten van Yerd gelden per `.test`-site), dus deze route werkt alleen via gewoon `http://`. De proxy stuurt een beveiligde site hier niet door naar HTTPS.

Apps die **hun eigen schema of host vastzetten** kunnen toch nog vreemd doen:

- `URL::forceScheme('https')` of middleware die HTTPS afdwingt, stuurt je naar een `https://localhost` waar niets luistert.
- Een vaste `APP_URL=http://app.test` (gebruikt voor het genereren van URL's, e-mails enzovoort) of absolute URL's die in een database staan (WordPress) wijzen weg van `localhost`.

De oplossing is om die tijdelijk naar de localhost-origin te laten wijzen (bijv. `APP_URL=http://localhost:8080`), of de resolver te installeren.
:::

::: warning Eén site per browser tegelijk
De koppeling is een cookie op de origin `localhost`, dus een browser serveert **één** vastgezette site tegelijk. Wisselen kost één klik (een andere `/~`-link of de sitekiezer); `http://localhost:8080/~` wist de koppeling meteen en brengt je terug naar de sitekiezer. Wil je meerdere sites tegelijk, dan heb je meerdere browsers of profielen nodig, of installeer je de resolver. API-clients die `X-Yerd-Site` gebruiken hebben hier geen last van; elk request staat op zichzelf.
:::

::: info Wordt er niets geserveerd?
Meldt `yerd doctor` dat de daemon zijn webpoorten helemaal niet kon binden (een ander proces bezet ze), dan is er geen origin om te bereiken en helpen deze links niet. Maak de poort eerst vrij of wijzig de [ingestelde poort](../reference/configuration) van Yerd. Zie [Diagnose](./diagnostics).
:::

## Zie ook {#see-also}

- [DNS en .test-domeinen](./dns): hoe het oplossen van `.test` werkt als je *wel* rechten kunt verhogen
- [Verhoging en rechten](./elevation): de eenmalige `sudo`-setup en de terugval op de rootless poort
- [HTTPS en certificaten](./https): waarom er geen `localhost`-certificaat is
- [Diagnose](./diagnostics): `yerd doctor` en de status van de poorten
