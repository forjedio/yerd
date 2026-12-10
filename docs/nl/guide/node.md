# Node.js {#node-js}

Yerd installeert [Node.js](https://nodejs.org) (met `npm` en `npx`) als
zelfstandige releases naast elkaar in zijn eigen datamap, zodat verschillende
projecten verschillende versies kunnen gebruiken zonder `nvm`, Homebrew of een
systeeminstallatie. Eén release is de **globale standaard**; een project kan om
een andere vragen met een `.nvmrc`- of `.node-version`-bestand, of met een
opgeslagen voorkeur per site.

## In de desktop-app {#in-the-desktop-app}

Open de pagina **Node** vanuit de zijbalk:

<ThemedImage light="/images/node-versions-light.webp" dark="/images/node-versions-dark.webp" alt="De pagina Node: Node 24.11.1 (de standaard, LTS Krypton, gebruikt door 7 sites) en Node 22.21.0 (LTS Jod, 2 sites), de kaart Hoe een site zijn Node kiest, en Sites die de standaard niet gebruiken met api.test en crm.test op Node 22 en legacy-app.test waarvoor Node 18 ontbreekt" />

- **Vernieuwen** en **Installeren** staan in de werkbalk van de pagina. Een
  banner meldt dat kale `node`, `npm` en `npx` altijd de globale standaard
  gebruiken.
- **Geïnstalleerde versies** toont elke release met labels: een ster bij de
  globale standaard, de LTS-codenaam, en **Huidig** of **EOL** zodra de
  release-index deze sessie is geladen (via **Installeren** of **Vernieuwen**).
  **Gebruikt door** telt de sites die naar die release leiden, en **Bijwerken**
  toont een openstaande nieuwere patch van die major. Het `⋯`-menu van elke rij
  biedt **Bijwerken naar …**, **Standaard maken** en **Verwijderen…**. De daemon
  zoekt elke 12 uur naar nieuwere patches, samen met de PHP-updatecheck (alleen
  zolang er een Node-release is geïnstalleerd; alleen een melding, er wordt
  niets gedownload behalve de release-index). Openstaande updates verschijnen als
  aantal bij het item **Node** in de zijbalk, als rode stip op het tray-icoon en
  als tray-item **Node bijwerken** dat deze pagina opent. **Vernieuwen** controleert
  meteen.
- **Hoe een site zijn Node kiest** toont de volgorde waarin de versie wordt
  bepaald (`.nvmrc`, `.node-version`, de opgeslagen voorkeur, dan de globale
  standaard), en **Sites die de standaard niet gebruiken** toont elke site
  waarvan de Node afwijkt van de standaard, met de herkomst. Sites waarvan het
  bestand of de voorkeur een release noemt die niet is geïnstalleerd, staan
  erbij met een rood label.
- **Installeren** opent een dialoog met een keuzelijst van de releaselijnen die
  je nog niet hebt, nieuwste eerst, elk met de nieuwste patch, de LTS-codenaam en
  een **EOL**-badge voor majors die end-of-life zijn; de nieuwste ondersteunde LTS
  is vooraf geselecteerd. End-of-life-majors zijn verborgen tenzij je
  **End-of-life-versies tonen** aanzet. Met een schakelaar in de dialoog kun je
  in plaats daarvan een exacte versie typen. Majors onder 9
  worden niet aangeboden. Kan het releaseschema niet worden opgehaald, dan laadt
  de lijst toch, zonder EOL-badges.

<ThemedImage light="/images/node-install-light.webp" dark="/images/node-install-dark.webp" alt="De dialoog Node-versie installeren, met de schakelaars voor exacte versie en end-of-life en Node 26 (LTS Lithium) vooraf geselecteerd" />

- Installaties draaien op de achtergrond met een live log; **Verbergen** sluit
  het terwijl de installatie doorgaat, en de activiteitenindicator blijft hem
  volgen. Andere versieacties zijn uitgeschakeld totdat de
  installatie klaar is. De eerste installatie wordt de globale standaard.
- **Bijwerken** installeert de nieuwste patch van die major en vervangt de oude:
  de globale standaard en opgeslagen sitevoorkeuren die de oude versie noemden,
  gaan over naar de nieuwe patch, daarna wordt de oude patch verwijderd. Een
  project-`.nvmrc` of -`.node-version` die de oude exacte versie vastzet, toont
  de gebruikelijke installatiehint. De eerste keer dat Yerd na een upgrade
  start, houdt het van elke major alleen de nieuwste geïnstalleerde patch over
  en verwijdert het elke oudere patch die ernaast staat (niet alleen die van
  eerdere updates); opgeslagen voorkeuren die een verwijderde patch noemden,
  gaan over naar de bewaarde.
- **Verwijderen** verwijdert één release. Zolang er andere releases zijn
  geïnstalleerd, kan een release niet worden verwijderd als de globale standaard
  dan nergens meer naar zou leiden (bijvoorbeeld een exacte standaard die hem
  noemt): stel eerst een andere standaard in. De laatste release verwijderen mag
  wel en wist de standaard. Opgeslagen sitevoorkeuren die alleen naar de
  verwijderde release leiden, worden gewist; de bevestiging toont ze eerst, en
  die sites vallen terug op hun projectbestand of de globale standaard.

## Versies per site {#per-site-versions}

De inspector van elke site op de pagina Sites heeft een rij **Node-versie** in
de kaart Omgeving: kies een opgeslagen voorkeur, of **Standaard** om die te
wissen (dan beslissen het projectbestand en daarna de globale standaard). De
regel eronder vertelt welke release builds gebruiken en waarom, en er verschijnt
een waarschuwing als een projectbestand voorrang krijgt op de opgeslagen
voorkeur.
Een gecommit [`.yerd.toml`](./project-file#node-precedence) kan deze voorkeur
ook zetten, via de sleutel `node`.
`node` en `npm` op je PATH gebruiken nog steeds de globale standaard; voer
`yerd exec node …` of `yerd exec npm …` uit in de projectmap om de versie van de
site te gebruiken. Er wordt niets automatisch geïnstalleerd: noemt het
projectbestand of de opgeslagen voorkeur een versie die niet is geïnstalleerd,
dan toont de rij de fout met een knop **Node X installeren** die hem ter plekke
installeert (met live voortgang), en een link naar de pagina Node.

<ThemedImage light="/images/node-site-selectversion-light.webp" dark="/images/node-site-selectversion-dark.webp" alt="De inspector van api.test: Node-versie 24 opgeslagen als voorkeur, met een waarschuwing dat de .nvmrc van het project (22) voorrang krijgt" />

Maak je een Laravel-site aan via **Nieuwe site**, dan heeft de stap Opties een
keuzelijst **Node-versie** zodra er twee of meer releases zijn geïnstalleerd:
de build gebruikt die release en hij wordt opgeslagen als voorkeur van de
nieuwe site.

<ThemedImage light="/images/node-newsite-version-light.webp" dark="/images/node-newsite-version-dark.webp" alt="De stap Opties van een nieuwe Laravel-site met Node 22.21.0 gekozen als Node-versie" />

## Vanaf de opdrachtregel {#from-the-command-line}

Node-releases kun je naast elkaar installeren en vanuit de CLI selecteren:

```sh
yerd install tool node 24
yerd install tool node lts/iron
yerd node use 24
yerd node use 22 --site blog
yerd node unset --site blog
yerd node uninstall 22.9.0
yerd exec npm install
```

`yerd exec node`, `npm` en `npx` volgen de `.nvmrc` of `.node-version` van een
project (inclusief `lts/*` en `lts/<codename>` zoals `lts/iron`), dan de
opgeslagen voorkeur, dan de globale standaard. Kale `node`, `npm` en `npx` op je
`PATH` gebruiken altijd de globale standaard; voer `yerd exec npm …` uit in een
project om de versie ervan te gebruiken. CLI-installaties tonen hun voortgang
live en houden een bestaande standaard. `yerd uninstall tool node` verwijdert
elke release en wist de standaard en alle sitevoorkeuren. Zie
[Node-versiecommando's](../reference/cli/tooling#node-versions) en
[regels voor het bepalen van de versie](../reference/cli/exec#node-resolution).

## Waar alles staat {#where-things-live}

| Pad | Inhoud |
|---|---|
| `{data}/tools/node-versions/<version>/` | Eén uitgepakte Node-release (naast elkaar). |
| `{data}/tools/node/node-<ver>-<os>-<arch>/` | Een oude Node-installatie met één versie, nog steeds bruikbaar. |
| `{data}/bin/{node,npm,npx}` | De `PATH`-shims, die naar de globale standaard wijzen. |

Downloads worden gecontroleerd tegen de `SHASUMS256.txt` van de release voordat
ze worden uitgepakt. `{data}` is de datamap van Yerd per gebruiker
(`yerd status` toont hem); zet `{data}/bin` op je `PATH` zoals beschreven in
[Tools](./tooling#put-yerd-s-bin-directory-on-your-path).

## Zie ook {#see-also}

- [Node-versiecommando's](../reference/cli/tooling#node-versions) - de CLI-kant.
- [Node-versie bepalen](../reference/cli/exec#node-resolution) - hoe `yerd exec` een versie kiest.
- [Configuratie: Node-voorkeuren](../reference/configuration#node-preferences).
- [Tools](./tooling) - Composer, Bun, pnpm, de Laravel-installer en WP-CLI.
