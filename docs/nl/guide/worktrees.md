# Git-worktrees {#git-worktrees}

Een [git-worktree](https://git-scm.com/docs/git-worktree) is een tweede checkout
van dezelfde repository, in een eigen map en op een eigen branch. Yerd serveert
elke worktree van een **Laravel**-site als een eigen site, zodat je meerdere
branches tegelijk in de browser open kunt hebben, en zet op wat een verse
checkout mist: de `.env`, de dependencies, de database en de frontend-build.

```sh
cd ~/code/shop
yerd worktree add feature/a
# → https://feature-a.shop.test
```

Het werkt ook met worktrees die op een andere manier zijn gemaakt. Voer
`git worktree add` met de hand uit, of laat een editor of een AI-agent dat doen,
en Yerd merkt de nieuwe map op, serveert hem en zet hem op.

::: info Wat er niet onder valt
Yerd komt niet aan je git-werk. Het heeft geen diff, stage, commit, push of
wisselen van branch: een worktree is een gewone checkout, dus gebruik de tools
die je al gebruikt.
:::

## Vereisten {#requirements}

- De site is een Laravel-app, en de hoofdmap ervan is de **hoofdcheckout** van de
  repository. Een Laravel-app in een submap van zijn repository, en een bare
  repository met worktrees ernaast, worden niet gedetecteerd.
- `git` is geïnstalleerd.

## Adressen {#addresses}

Een worktree wordt geserveerd op `<branch>.<site>.test`. De branch wordt één
label in kleine letters, waarbij alles wat geen letter of cijfer is een `-`
wordt:

| Branch | Adres |
| --- | --- |
| `feature/a` | `feature-a.shop.test` |
| `JIRA-123_Fix` | `jira-123-fix.shop.test` |

Is de naam al bezet, dan komt er een nummer achter (`feature-a-2`). Een
branchnaam die te lang is voor één label, wordt ingekort en krijgt een korte
hash. Het adres ligt vast zodra Yerd de worktree voor het eerst serveert: het
verandert niet als je binnen de worktree van branch wisselt of de branch
hernoemt.

De worktree begint met de PHP-versie, de Node.js-versie, de HTTPS-instelling en
de webmap van de hoofdsite. Daarna is het een site als elke andere, en kun je ze
wijzigen.

Een worktreemap die **al een eigen site was** (je hebt hem gekoppeld, of hij
staat in een geparkeerde map en je hebt zijn instellingen gewijzigd), houdt zijn
naam, zijn instellingen en zijn processen. Hij krijgt alleen het extra adres
erbij.

## Een worktree toevoegen {#add-a-worktree}

::: code-group

```text [App]
Sites → the site's menu → Add worktree…
```

```sh [Terminal]
yerd worktree add feature/a                # check out the branch, or create it
yerd worktree add feature/a develop        # create it from develop
yerd worktree add feature/a --db clone-main
```

:::

<ThemedImage light="/images/worktrees-add-light.webp" dark="/images/worktrees-add-dark.webp" alt="Het dialoogvenster Worktree toevoegen aan acme-shop met branch feature/reports, basis develop, de database ingesteld op een kopie van die van de hoofdsite en de build op Automatisch" />

Yerd checkt de branch uit, of maakt hem aan als hij niet bestaat, en daarna:

1. serveert het de map op zijn adres,
2. kopieert het de `.env` van de hoofdsite en past aan wat moet verschillen,
3. bereidt het de [database](#databases) voor,
4. installeert het de Composer- en JavaScript-dependencies (die van JavaScript
   alleen als het project een lockfile heeft),
5. draait het de migraties, als de worktree een eigen database heeft,
6. bouwt het de frontend.

<ThemedImage light="/images/worktrees-add-progress-light.webp" dark="/images/worktrees-add-progress-dark.webp" alt="De voortgangsweergave feature/reports opzetten: worktree aanmaken, registreren, bestanden kopiëren, configureren en database voorbereiden zijn klaar, afhankelijkheden installeren is bezig, migreren en builden moeten nog, met het log eronder" />

In de app staan worktrees onder hun hoofdsite, met hun branch en status.

<ThemedImage light="/images/worktrees-sites-light.webp" dark="/images/worktrees-sites-dark.webp" alt="De pagina Sites met drie worktrees ingesprongen onder acme-shop.test, elk met branch en status: Opzetten nodig, Klaar en Opzetten mislukt" />

De build is **Automatisch**, tenzij je iets anders kiest: niets als de worktree
een Vite-proces heeft dat vanzelf start, en anders het script `build` als dat er
is. Je kunt de build ook overslaan, een van de scripts `build`, `prod`,
`build:prod`, `build-prod` of `production` kiezen, of in plaats daarvan een van
de processen van de worktree starten.

::: warning Het opzetten draait de scripts van de branch
Bij het installeren van dependencies draaien de Composer- en npm-scripts van de
branch die is uitgecheckt, net zoals wanneer je daar zelf `composer install`
uitvoert. Dat gebeurt ook bij een worktree die Yerd zelf opmerkt, dus check
alleen branches uit die je vertrouwt.
:::

### Waar worktrees terechtkomen {#where-worktrees-go}

Standaard komt een nieuwe worktree **in** het project, op `shop/shop-feature-a`.
Yerd voegt de map toe aan `.git/info/exclude`, zodat hij nooit in `git status`
verschijnt. Wil je ze in plaats daarvan **naast** het project, op
`shop-feature-a` naast `shop`, wijzig dan **Instellingen → Git-worktrees**, of
voer uit:

```sh
yerd worktree location sibling
```

<ThemedImage light="/images/worktrees-location-light.webp" dark="/images/worktrees-location-dark.webp" alt="De groep Git-worktrees in Instellingen, met Locatie van nieuwe worktrees ingesteld op In het project" />

Worktrees die je al hebt, blijven waar ze zijn.

### Het `.env`-bestand {#the-env-file}

Heeft de worktree geen `.env`, dan kopieert Yerd die van de hoofdsite. Daarna
zet het `APP_URL` op het adres van de worktree, en geeft het `REDIS_PREFIX` en
`HORIZON_PREFIX` eigen waarden, zodat de twee sites in Redis geen cache-items of
queues delen.

Een `.env` die er al is, houdt zijn inhoud. Alleen `APP_URL`, als daar nog het
adres van de hoofdsite in staat, de twee prefixen en, als je een database kiest,
`DB_DATABASE` worden gewijzigd.

Een `.env` die **door git wordt bijgehouden**, wordt nooit bewerkt. De worktree
gebruikt dan de database die in dat bestand staat, en kan geen eigen database
krijgen.

## Databases {#databases}

Op MySQL, MariaDB en PostgreSQL **deelt** een worktree de database van de
hoofdsite, tenzij je om iets anders vraagt. Een migratie die je in de worktree
draait, wijzigt dan ook de database van de hoofdsite, dus geef een branch met
nieuwe migraties een eigen database.

| Keuze | CLI | Wat je krijgt |
| --- | --- | --- |
| Gedeeld | `share` | De database van de hoofdsite. |
| Automatisch | `auto` | Yerd vergelijkt de migraties van beide checkouts en kiest gedeeld, een kopie of een lege database. |
| Leeg | `empty` | Een nieuwe database, gemigreerd. |
| Geseed | `reseed` | Een nieuwe database, gemigreerd en geseed. Vervangt de bestaande database van de worktree. |
| Kopie van die van de hoofdsite | `clone-main` | Een kopie met alle gegevens, daarna gemigreerd. |
| Kopie van die van een andere worktree | `clone-<branch>` | Hetzelfde, vanuit die worktree. |
| Bewaard | `reuse` | De database die is bewaard van een eerdere worktree van deze branch. |
| Opnieuw beginnen | `reset` | De database van de worktree, of de bewaarde, gedropt en opnieuw aangemaakt, daarna gemigreerd. De gegevens gaan verloren. |

Later van gedachten veranderen kan met:

```sh
yerd worktree db isolate --db clone-main   # its own database
yerd worktree db share                     # back to the main site's
```

<ThemedImage light="/images/worktrees-inspector-light.webp" dark="/images/worktrees-inspector-dark.webp" alt="De inspector van feature-checkout.acme-shop.test met de branch feature/checkout, Worktree van acme-shop, de eigen database acme_shop_feature_checkout en de status Klaar" />

Als je weer deelt, blijft de eigen database van de worktree bewaard. Alleen
`reset` en `reseed` vervangen een database die de worktree of zijn branch al
heeft. Bij elke andere keuze die dat zou doen, stopt Yerd en laat het je kiezen
tussen gebruiken, resetten en delen.

<ThemedImage light="/images/worktrees-add-kept-light.webp" dark="/images/worktrees-add-kept-dark.webp" alt="Het dialoogvenster om een worktree toe te voegen voor branch feature/search, met de melding dat de database acme_shop_feature_search is bewaard van een eerdere worktree, en De bewaarde database gebruiken geselecteerd" />

Dit werkt voor databases op Yerds eigen [services](./services). Vlak voor het
migreren leest Yerd de `.env` van de worktree opnieuw en stopt het als die niet
naar de eigen database van de worktree wijst.

### SQLite {#sqlite}

De database is een bestand in de checkout, dus er valt standaard niets te delen:

- Zonder keuze, en met `auto`, `clone-main`, `clone-<branch>` of `reuse`, krijgt
  de worktree een **kopie** van het bestand, tenzij hij er al een heeft. Op een
  kopie worden **geen** migraties gedraaid. Voer zelf `php artisan migrate` uit
  als de branch dat nodig heeft.
- `share` laat de worktree naar het bestand van de hoofdsite wijzen.
- `empty`, `reseed` en `reset` beginnen met een nieuw bestand en draaien de
  migraties.

Een databasebestand dat **buiten** de projectmap staat, blijft gedeeld, en
`empty`, `reseed` en `reset` worden geweigerd.

Schreef de hoofdsite terwijl het bestand werd gekopieerd, dan kan de kopie
beschadigd zijn. Verwijder hem en kopieer opnieuw:

```sh
rm database/database.sqlite
yerd worktree setup --db clone-main
```

## Vite, queues en andere processen {#vite-queues-and-other-processes}

Een worktree krijgt kopieën van de [processen](./site-processes) van de
hoofdsite, op basis van de definities die je daar al hebt goedgekeurd. Processen
die alleen in de `.yerd.toml` van de branch staan, worden nooit gestart.

- **Vite** krijgt een eigen poort, van 5200 tot 5999, zodat de hoofdsite en een
  willekeurig aantal worktrees het tegelijk kunnen draaien.
- **Queue-workers, Horizon, de scheduler** en al het andere worden gekopieerd als
  `manual`, dus er start niets totdat jij het start. Dat geldt ook voor
  `composer run dev` en voor Vite dat in een andere tool is verpakt, omdat Yerd
  die geen poort kan geven. Het log van het opzetten meldt het als dat gebeurt.
- **Reverb** wordt niet gekopieerd. De worktree gebruikt de Reverb die voor de
  hoofdsite draait.

Start er een als je hem nodig hebt, of laat hem met de site meestarten:

```sh
yerd processes start shop-feature-a horizon
yerd processes edit shop-feature-a horizon --mode on-request
```

::: warning Queues op een gedeelde database
Met de queue-driver `database` en een gedeelde database pakt een worker in de
worktree ook de jobs van de hoofdsite op. Geef de worktree een eigen database
voordat je er een start.
:::

## Delen {#sharing}

Een worktree is een site, dus [tunnels](./sharing) en
[delen via LAN](../reference/cli/lan) werken zoals bij elke andere site.

## Projectinstellingen {#project-settings}

Twee sleutels in de [`.yerd.toml`](../reference/project-file#worktrees) van het
project zeggen wat een nieuwe worktree nog meer nodig heeft: bestanden die git
negeert en die gekopieerd moeten worden, en waarden voor zijn `.env`.

```toml
[worktrees]
include = ["auth.json", "storage/keys"]

[worktrees.env]
SESSION_DOMAIN = ".{{domain}}"
```

Waarden kunnen <code v-pre>{{domain}}</code>, <code v-pre>{{scheme}}</code>,
<code v-pre>{{branch}}</code>, <code v-pre>{{parent}}</code> en
<code v-pre>{{site}}</code> gebruiken. Yerd leest deze sleutels alleen uit de
hoofdcheckout, dus een branch kan ze niet wijzigen. Zolang de worktree een eigen
database heeft, wordt een `DB_DATABASE` hier genegeerd.

De rest van de eigen `.yerd.toml` van de worktree geldt er zoals gewoonlijk,
behalve `name`, `domains` en `processes`. Proxyregels worden toegepast zoals ze
er staan, dus ze wijzen naar hetzelfde doel als die van de hoofdsite.

## Als het opzetten niet afkomt {#when-setup-doesn-t-finish}

Opzetten dat mislukt of wordt geannuleerd, laat de worktree staan en
geserveerd, gemarkeerd als mislukt. Los de oorzaak op en ga dan verder met
**Opzetten** in de app, of:

```sh
yerd worktree setup
```

Het onthoudt waar je om hebt gevraagd en kopieert of seedt een database die al
klaar is niet opnieuw. Gebruik hetzelfde commando voor een worktree met de
markering **Opzetten nodig**.

::: warning Worktrees die er al waren
Worktrees die bestaan als Yerd **een project voor het eerst scant**, worden
geserveerd, maar niet opgezet: Yerd komt niet aan hun bestanden, dependencies
of database. Ze zijn gemarkeerd als nog op te zetten totdat je er `setup` op
uitvoert. Dat geldt nadat je bijwerkt naar de eerste Yerd-versie met worktrees,
en als je een project koppelt of parkeert dat er al een paar heeft.
:::

<ThemedImage light="/images/worktrees-needs-setup-light.webp" dark="/images/worktrees-needs-setup-dark.webp" alt="De inspector van een worktree die Yerd niet heeft gemaakt, gemarkeerd als Opzetten nodig met een knop Opzetten, en een melding met het commando git worktree remove dat je in plaats daarvan uitvoert" />

Veelvoorkomende oorzaken:

- **De config is gecachet.** Laravel negeert `.env` zolang
  `bootstrap/cache/config.php` bestaat, dus Yerd weigert de database te
  wijzigen. Voer `php artisan config:clear` uit in de worktree.
- **De databasegebruiker heeft geen toegang.** Gebruikt `.env` een andere
  databasegebruiker dan de standaardgebruiker van de service, dan mag die
  gebruiker de nieuwe database misschien niet openen, en mislukken de migraties
  met de melding van de engine. Geef hem toegang en voer `setup` opnieuw uit.

Blijft er na een mislukte of geannuleerde `add` helemaal geen worktree over, dan
kan er toch een nieuwe branch zijn aangemaakt. Voer je `add` opnieuw uit, dan
wordt die uitgecheckt.

## Een worktree verwijderen {#remove-a-worktree}

Kies in de app **Worktree verwijderen…**. In een terminal:

```sh
yerd worktree remove
```

Dit verwijdert de map en haalt de site met zijn instellingen weg. De **branch
blijft bewaard**, net als een database die Yerd heeft aangemaakt; die wordt
opnieuw aangeboden als je de volgende keer een worktree van die branch toevoegt.
Twee keuzes, allebei uit tenzij je ze aanzet:

- **Niet-gecommitte wijzigingen verwerpen.** Zonder deze keuze wordt een
  worktree met wijzigingen niet verwijderd.
- **Ook de database verwijderen.** Wordt alleen aangeboden voor een database die
  Yerd heeft aangemaakt.

<ThemedImage light="/images/worktrees-remove-light.webp" dark="/images/worktrees-remove-dark.webp" alt="Het dialoogvenster feature-checkout.acme-shop.test verwijderen?, met schakelaars voor Niet-gecommitte wijzigingen verwerpen en Ook de database acme_shop_feature_checkout verwijderen, beide uit" />

::: danger SQLite-bestanden verdwijnen met de map
Een SQLite-database in de worktree is een bestand in de map ervan, dus als je de
worktree verwijdert, is het bestand weg. Het kan niet bewaard blijven.
:::

Yerd verwijdert alleen worktrees die het **zelf heeft aangemaakt**. Voor een
worktree die je met git hebt gemaakt, voer je in het project het commando uit dat
Yerd je toont:

```sh
git worktree remove /path/to/shop-feature-a
```

Yerd merkt het op en haalt de site weg.

Ontbreekt de map van een worktree alleen maar, omdat je hem met de hand hebt
verwijderd of omdat een schijf niet is aangesloten, dan stopt Yerd met serveren
maar bewaart het de instellingen. Hij wordt weer geserveerd als de map terug is.
`yerd worktree list` toont hem als ontbrekend.

## Beperkingen {#limits}

- **Een database die je zelf opnieuw aanmaakt, wordt niet opgemerkt.** Als je de
  database van een worktree in een externe client dropt en er een andere met
  dezelfde naam aanmaakt, kan Yerd die nog voor de zijne aanzien. `reset`, of
  ervoor kiezen de database te droppen, zou dan de jouwe verwijderen. De app en
  de CLI noemen de database als ze ernaar vragen, dus controleer of het de
  database is die je bedoelt.
- **`git worktree move` wordt niet gevolgd.** De verplaatste map wordt behandeld
  als een nieuwe worktree die Yerd niet heeft aangemaakt.
- **Nieuwe worktrees van een project dat je net hebt gekoppeld**, kunnen tot een
  minuut op zich laten wachten.

## Zie ook {#see-also}

- [`yerd worktree`](../reference/cli/worktree) - elk commando en elke flag.
- [AI-agents](./ai-agents) - de worktree-tools voor agents.
- [Siteprocessen](./site-processes)
- [Projectbestand](../reference/project-file#worktrees)
