# Sites {#sites}

Een **site** is een doel dat Yerd serveert op het `.test`-TLD. Elke site heeft een naam, een document root, een **geserveerde webroot** (per framework automatisch gedetecteerd), een PHP-versie en een HTTPS-vlag. De daemon houdt een register bij en koppelt de `Host:`-header van elk verzoek aan precies één site.

Je registreert sites op twee manieren:

- **Parkeren** wijst Yerd naar een *bovenliggende* map, waarna elke submap een site wordt (`<folder>.test`). Handig voor een `~/Sites`-werkmap waar je vaak iets aan toevoegt.
- **Koppelen** registreert *één* map onder een naam die je zelf kiest. Handig voor een project buiten je geparkeerde werkmap, of als de sitenaam niet gelijk moet zijn aan de mapnaam.

Beide routeren op dezelfde manier; alleen de registratie verschilt.

Een [Laravel Rust](./laravel-rust)- of [Laravel Go](./laravel-go)-project is ook een site, maar heeft geen PHP-versie of
webroot: Yerd stuurt de verzoeken door naar de eigen server van de app en draait die server
voor je.

## In de desktop-app {#in-the-desktop-app}

De pagina **Sites** in de zijbalk is de thuisbasis voor het beheren van je sites. Hij toont elke `.test`-site in gegroepeerde secties naast een inspector voor de geselecteerde site, met **Map parkeren**, **Nieuwe groep** en **Nieuwe site** in de werkbalk. Het meeste dagelijkse sitewerk doe je hier, zonder de terminal.

<ThemedImage light="/images/sites-light.webp" dark="/images/sites-dark.webp" alt="De pagina Sites in de Yerd-desktop-app" />

- **Map parkeren** opent een mapkiezer en parkeert de gekozen map; **Nieuwe groep** maakt een lege [groep](#site-groups) aan; **Nieuwe site** opent het dialoogvenster [Nieuwe site](#create-a-new-site).
- Een **oranje balk** onder de werkbalk meldt alles wat sites lastiger bereikbaar maakt: webpoorten 80/443 bezet of niet doorgestuurd (zodat URL's een poort bevatten), of de lokale CA van Yerd niet vertrouwd (browsers waarschuwen bij HTTPS). De actie **Diagnose uitvoeren** / **Nu vertrouwen** opent Diagnose (zie [Diagnose](./diagnostics)).
- **Filterchips** bovenaan beperken de lijst: **Alle**, **HTTPS**, **Gekoppeld**, één chip per gedetecteerd framework (Laravel, WordPress, ...) en **Niet op** de standaard-PHP, elk met een aantal. Het filterveld ernaast (⌘F / Ctrl+F) doorzoekt namen, paden en elk domein waarop een site antwoordt. Als niets overeenkomt, kun je een site met die naam **Aanmaken** of **Filter wissen**.
- De lijst is **opgedeeld in secties**: eerst je [groepen](#site-groups), dan één sectie per geparkeerde map (met de sites zonder groep) en daarna de **Gekoppeld**-sites. Secties zijn in te klappen, en een lange sectie toont de eerste tien sites met een regel **+ N meer**. De kop van een mapsectie heeft **Map tonen** en **Parkeren opheffen…** (zichtbaar bij hover).
- Elke rij toont het domein en pad van de site, een aantal `+N alias` als hij op extra domeinen antwoordt, een slotje als hij via HTTPS wordt geserveerd, en de PHP-versie (oranje als die afwijkt van de standaard).
- Met de focus op de lijst verplaatsen **↑/↓** de selectie, opent **Return** de site in je browser, opent **⌘E** / **Ctrl+E** hem in je editor en **⌘T** / **Ctrl+T** in een terminal; **⌘C** / **Ctrl+C** kopieert de URL. In de smalle tabel opent **Space** of **→** de inspector van de geselecteerde site. Deze toetsen werken alleen op een site die je in de lijst ziet.

In een breed venster (de standaardgrootte) staat de inspector naast de lijst. Hij blijft de gekozen site tonen, ook als een filter of een wijziging (bijvoorbeeld HTTPS uitzetten terwijl de chip **HTTPS** actief is) hem uit de lijst verbergt. In een smaller venster wordt de lijst een tabel met de kolommen **PHP**, **Node**, **Framework** en **TLS**, en schuift de inspector bij een klik op een rij van rechts in beeld (Escape of de achtergrond sluit hem). Zie [Kleinere vensters](./desktop-app#smaller-windows).

### De site-inspector {#the-site-inspector}

- **Site openen**, een **ster** (voegt de site toe aan de favorieten in het Overzicht), **Editor**, **Terminal** en **Finder** (**Bestanden** op Linux), plus een **⋯**-menu.
- De **URL** van de site met een kopieerknop; een niet-standaard poort wordt gemarkeerd.
- **Omgeving**: de **PHP-versie**, de **Node-versie** van de site (zie [Node](./node#per-site-versions)), **HTTPS**, **WordPress automatisch inloggen** voor WordPress-sites, het gedetecteerde **framework** en of de site **geparkeerd** of **gekoppeld** is. Met het toetsenbord verplaatsen de pijltoetsen je tussen de PHP- of Node-versies en schakelt **Space** over naar de versie met de focus.
- **Domeinen**: elk domein waarop de site antwoordt, gemarkeerd als primair of wildcard. Elke rij heeft **Primair maken** (ster), **Bewerken** en **Verwijderen**; **Domein toevoegen** en Bewerken openen een klein dialoogvenster, en **Standaard herstellen** naast de kop zet de site terug naar alleen het apex-domein.
- **Response-headers**: de eigen response-headers van de site, elk met **Bewerken** en **Verwijderen**; **Header toevoegen** opent een dialoogvenster.
- Onderaan **Parkeren opheffen…** (een geparkeerde site) of **Site verwijderen…** (een gekoppelde site). Parkeren opheffen stopt met het serveren van de hele geparkeerde map, dus elke site erin en niet alleen deze; de bevestiging zegt om hoeveel sites het gaat. Beide vragen om bevestiging; je bestanden worden nooit verwijderd.

<ThemedImage light="/images/site-inspector-domains-light.webp" dark="/images/site-inspector-domains-dark.webp" alt="De site-inspector, gescrold naar de kaart Domeinen (een primair domein, een alias, een subdomein en een wildcard) en de kaart Response-headers" />

<ThemedImage light="/images/site-unpark-confirm-light.webp" dark="/images/site-unpark-confirm-dark.webp" alt="De bevestiging Parkeren van ~/Sites opheffen?, die meldt dat 8 sites in de map niet meer worden geserveerd" />

Het **⋯**-menu bevat **URL kopiëren**, **Openbaar delen…**, **Openen op het LAN…** (serveert de site op een eigen [LAN-poort](../reference/cli/lan#opening-a-site-on-its-own-port) met een QR-code), **Webroot wijzigen…** (niet voor WordPress), **Naar groep verplaatsen**, **Routeringsregels…** (inclusief de front-controller-schakelaar), **Editor** (een editor per site), **WP Admin** voor WordPress-sites of **Insights** (opent de pagina Insights voor die site) voor andere sites, en **Parkeren opheffen** of **Site verwijderen…**.

<ThemedImage light="/images/site-actions-menu-light.webp" dark="/images/site-actions-menu-dark.webp" alt="Het geopende ⋯-menu van de site-inspector, met het submenu Naar groep verplaatsen dat Geen groep, Klantwerk en Nieuwe groep… toont" />

Voor de volledige rondleiding door de app, zie [Functies](./desktop-app#sites).

### Sitegroepen {#site-groups}

Sites kun je ordenen in benoemde groepen - een cosmetische laag die alleen in de GUI bestaat, om een lange sitelijst overzichtelijk te houden (klantwerk, eigen projecten, welke indeling voor jou ook werkt). Groepen hebben geen invloed op routering, PHP of HTTPS; de CLI kent ze niet.

- **Maak een groep en verplaats er een site naartoe** via het **⋯**-menu van de site → **Naar groep verplaatsen** → **Nieuwe groep…**, en dan **Aanmaken en verplaatsen**. **Nieuwe groep** in de werkbalk maakt een lege groep aan.
- **Verplaats een site** tussen groepen, of haal hem eruit met **Geen groep**, via hetzelfde menu **Naar groep verplaatsen**.
- **Wijzig de volgorde van groepen** met de pijlen omhoog/omlaag naast de naam van een groep (zichtbaar bij hover).
- **Hernoem of verwijder een groep** via het potloodpictogram ernaast, dat één dialoogvenster **Groep bewerken** opent: wijzig de naam en klik op **Opslaan**, of klik op **Groep verwijderen** voor een tweede bevestigingsstap met de naam van de groep. Een groep verwijderen verwijdert de sites niet - die gaan terug naar de sectie van hun map (of naar **Gekoppeld**).
- Groepen staan bovenaan en zijn in te klappen zoals elke sectie; de ingeklapte stand wordt onthouden.
- Een site zonder groep, of waarvan de groep is verwijderd, staat in de sectie van zijn geparkeerde map, of in **Gekoppeld**.

Groepsnamen zijn uniek zonder onderscheid tussen hoofd- en kleine letters (net als sitenamen) en mogen niet `Unallocated` zijn, want die naam blijft gereserveerd.

<ThemedImage light="/images/site-new-group-light.webp" dark="/images/site-new-group-dark.webp" alt="De popover Nieuwe groep vanuit Naar groep verplaatsen, met de nieuwe groep Zijprojecten en een knop Aanmaken en verplaatsen" />

### Een bestaande map koppelen {#link-an-existing-folder}

**Nieuwe site** → **Bestaande map** (of **Site koppelen** in het opdrachtpalet) opent **Bestaande map koppelen**: kies de projectmap, geef de site een naam (vooraf ingevuld op basis van de map) en kies de PHP-versie en HTTPS. **Site koppelen** registreert hem als [gekoppelde](#linking-a-directory) site.

Als de map een gecommitte [`.yerd.toml`](./project-file) heeft, biedt het dialoogvenster aan om die toe te passen: de sitenaam, PHP, HTTPS en de rest komen dan uit het bestand.

<ThemedImage light="/images/site-link-folder-light.webp" dark="/images/site-link-folder-dark.webp" alt="Het dialoogvenster Bestaande map koppelen met ~/Code/storefront gekozen, de sitenaam storefront, PHP 8.4 en de HTTPS-schakelaar" />

## Een nieuwe site aanmaken {#create-a-new-site}

Naast het registreren van mappen die je al hebt, kan de app ook **een gloednieuw project voor je opzetten**. **Nieuwe site** opent één dialoogvenster met twee stappen, **Project** en dan **Opties**, dat de installer van het framework draait onder de PHP-versie die je kiest en het resultaat automatisch registreert als `.test`-site.

**Project** vraagt om:

- **Beginnen met** - **Laravel** (PHP, Rust of Go), **WordPress** of **Slim**, of **Andere starter** (CodeIgniter, CakePHP) uit een doorzoekbare lijst. **Bestaande map** koppelt in plaats daarvan een map die je al hebt. Wisselen van starter bewaart al het andere dat je hebt ingevuld.
- **Projectnaam** - de site wordt geserveerd op `<name>.test`; de regel eronder toont de URL en de map die wordt aangemaakt. Een naam die een bestaande site al gebruikt (gekoppeld of geparkeerd, in welke hoofdletters ook) wordt geweigerd.
- **Taal** - wordt na de projectnaam gevraagd als **Laravel** is gekozen: **PHP** (de standaard), **Rust** voor een [Laravel Rust](#laravel-rust)-app of **Go** voor een [Laravel Go](#laravel-go)-app. Klik je nog een keer op de Laravel-tegel, dan blijft je keuze staan; kom je er vanaf een andere starter naar terug, dan wordt PHP gekozen.
- **Locatie** - kies de bovenliggende map. Is dat een [geparkeerde](#parking-a-directory) root, dan wordt de nieuwe site automatisch geserveerd; **Andere map kiezen…** kiest een willekeurige andere map, en de site wordt daar onder de projectnaam [gekoppeld](#linking-a-directory).
- **PHP-versie** - de versie waarop de site (en de installer) draait. Alleen versies die de starter ondersteunt, worden aangeboden. Laravel Rust en Laravel Go hebben geen PHP-kiezer, omdat de app zijn eigen server draait.
- **HTTPS** - serveer de site vanaf dag één via TLS (je kunt dit later ook nog omzetten).

<ThemedImage light="/images/create-laravel-1-light.webp" dark="/images/create-laravel-1-dark.webp" alt="De stap Project van het dialoogvenster Nieuwe site met de Laravel-tegel geselecteerd en PHP gekozen onder Taal, de projectnaam bookings, de locatie ~/Sites, PHP 8.4 en HTTPS aan" />

**Volgende** controleert de toolchain van de starter. Als er iets ontbreekt, toont een stap **Ontbrekende tools** elke tool en installeert **Ontbrekende tools installeren** ze (eenmalig, zonder je shellprofiel aan te passen; rustup, nodig voor Laravel Rust, is de uitzondering en voegt er `~/.cargo/bin` aan toe). Voor Laravel Go toont de stap Go, met **Go installeren**, of **Go bijwerken** als de Go van Yerd ouder is dan 1.27, en **Laravel CLI bijwerken** als de geïnstalleerde Laravel CLI ouder is dan 0.5.0; daarna ga je verder naar **Opties**. Tools die je al [extern hebt geïnstalleerd](./tooling#external-tools), zoals een globale Composer, tellen mee.

**Site aanmaken** schakelt het dialoogvenster over naar een voortgangsweergave: elke fase wordt afgevinkt, met de laatste uitvoer van de installer onder de fase die bezig is, en **Log verbergen** / **Log tonen** schakelt het volledige log in of uit. Je kunt het dialoogvenster sluiten, of de pagina Sites verlaten, terwijl het loopt - het aanmaken gaat op de achtergrond door, is zichtbaar in de activiteitsindicator in de zijbalk, en een melding laat weten wanneer het klaar of mislukt is - en als je **Nieuwe site** opnieuw opent, zie je de voortgang. Er wordt steeds maar één site tegelijk aangemaakt. Op dezelfde manier loopt een installatie gewoon door als je het dialoogvenster sluit terwijl **Ontbrekende tools installeren** bezig is, en zie je die terug als je het opnieuw opent. Als het klaar is, toont het dialoogvenster de URL en een samenvatting, met **In editor**, **Finder** en **Site openen**. Mislukt het, dan brengt **Terug** je naar Opties met je keuzes bewaard.

<ThemedImage light="/images/create-laravel-3-light.webp" dark="/images/create-laravel-3-dark.webp" alt="Het dialoogvenster Nieuwe site dat storefront.test aanmaakt: Voorcontrole klaar, Project opzetten bezig en het log van de installer eronder" />

### Laravel {#laravel}

::: tip Vereisten
Voor een Laravel-site heb je een PHP-versie tussen 8.3 en 8.5 nodig, **Composer** en de **Laravel-installer**, die de eigen Composer van Yerd bouwt. De frontend-build haalt Node, Bun of pnpm binnen als die ontbreekt. pnpm heeft ook Node nodig, dus als je pnpm kiest, wordt wat van die twee ontbreekt geïnstalleerd (een Node die al op je `PATH` staat, telt mee).
:::

**Opties** voor Laravel:

- **Starterkit** - **Geen** (een kaal skelet zonder auth-scaffolding), de officiële kits **React**, **Vue** of **Svelte** (Inertia + TypeScript), **Livewire** (Blade + PHP), of **Communitykit** om op te zetten vanuit een willekeurige `--using <package>`.
- **Authenticatie** (met een kit) - **Ingebouwd**, **WorkOS** of **Geen** (alleen officiële kits: installeert de lege variant van de kit zonder auth-scaffolding, waardoor Teamondersteuning en classcomponenten verborgen zijn), plus **Teamondersteuning**, en **Losse Livewire-classcomponenten** voor Livewire.
- **Testen** - **Pest** of **PHPUnit**.
- **Database** - SQLite, MySQL, MariaDB, PostgreSQL of SQL Server.
- **Frontend-dependencies** - hoe de frontend wordt geïnstalleerd en gebouwd, voor elke kit (elke kit heeft een Vite-build): **npm** (de standaard), **Bun**, **pnpm**, of **Later** om dit over te slaan.
- **Node-versie** - zichtbaar als er twee of meer [Node-releases](./node) van Yerd zijn geïnstalleerd en de frontend niet wordt overgeslagen: **Standaard** of een specifieke release, gebruikt voor de build en opgeslagen als [Node-versie](./node#per-site-versions) van de nieuwe site.
- **Git initialiseren** en **Laravel Boost** (installeert [Boost](https://laravel.com/docs) voor AI-ondersteund programmeren).

Een balk **Wat Yerd gaat doen** toont de `laravel new`-opdracht die je keuzes opleveren en wat Yerd eromheen installeert. De voortgangsfasen zijn **Voorcontrole → Project opzetten → Registreren bij Yerd → Klaar**.

<ThemedImage light="/images/create-laravel-2-light.webp" dark="/images/create-laravel-2-dark.webp" alt="De stap Opties voor een nieuwe Laravel-site met de Vue-starterkit, ingebouwde auth, Pest, SQLite, npm, de Node-versiekiezer en de balk Wat Yerd gaat doen" />

<ThemedImage light="/images/create-laravel-4-light.webp" dark="/images/create-laravel-4-dark.webp" alt="Het voltooide dialoogvenster voor een nieuwe Laravel-site: storefront.test is klaar, met In editor, Finder en Site openen" />

### WordPress {#wordpress}

::: tip Vereisten
Voor een WordPress-site heb je een PHP-versie en **WP-CLI** nodig. WP-CLI moet de eigen build van Yerd zijn - Yerd draait die rechtstreeks en niet via een `wp` op je `PATH`, dus een [extern geïnstalleerde](./tooling#external-tools) `wp` telt niet mee en je eigen exemplaar blijft ongemoeid. De **Composer** van Yerd bouwt WP-CLI, dus die staat er ook bij zolang WP-CLI nog geïnstalleerd moet worden - zie [Tools](./tooling).
:::

Kies **WordPress** onder **Beginnen met** in de stap Project; alleen PHP-versies die WordPress ondersteunt, worden aangeboden.

<ThemedImage light="/images/create-wordpress-1-light.webp" dark="/images/create-wordpress-1-dark.webp" alt="De stap Project van het dialoogvenster Nieuwe site met WordPress gekozen en de projectnaam journal" />

**Opties** voor WordPress:

- **Sitetitel** - de eigen sitenaam van WordPress, ingesteld bij de installatie.
- **Gebruikersnaam / e-mail / wachtwoord van de beheerder** - het eerste beheerdersaccount. **Genereren** vult een willekeurig wachtwoord in; de daemon valideert alle drie opnieuw aan de serverkant, wat het dialoogvenster ook heeft gestuurd.
- **Core-versie** - een specifieke WordPress-release die compatibel is met de gekozen PHP, of **Nieuwste**; en de **Locale** (bijv. `en_US`, `en_GB`).
- **Database-engine** - **MySQL** of **MariaDB** (de enige twee die WordPress core zelf ondersteunt), waarbij een engine die al draait vooraf is geselecteerd.
- **Databasenaam** en **tabelprefix** - de naam wordt afgeleid van de projectnaam totdat je hem aanpast.

Yerd richt de database in als onderdeel van het aanmaken van de site, en installeert/start eerst de gekozen engine als die nog niet draait - zie [Services en databases](./services). Daarna draait het `core download`/`config create`/`core install` van WP-CLI en stelt het nette permalinks in. De fasen zijn **Voorcontrole → Database aanmaken → WordPress downloaden → Configureren → Installeren → Registreren bij Yerd → Klaar**, en het eindscherm voegt **WP Admin** toe om in te loggen als de beheerder die je net hebt aangemaakt (zie hieronder).

<ThemedImage light="/images/create-wordpress-2-light.webp" dark="/images/create-wordpress-2-dark.webp" alt="De stap Opties voor een nieuwe WordPress-site: sitetitel, gebruikersnaam, e-mail en wachtwoord van de beheerder, core-versie, locale en de MySQL-database-instellingen" />

<ThemedImage light="/images/create-wordpress-3-light.webp" dark="/images/create-wordpress-3-dark.webp" alt="Het dialoogvenster Nieuwe site dat journal.test aanmaakt, met de database aangemaakt, WordPress gedownload en Configureren bezig" />

<ThemedImage light="/images/create-wordpress-4-light.webp" dark="/images/create-wordpress-4-dark.webp" alt="Het voltooide dialoogvenster voor een nieuwe WordPress-site: journal.test is klaar, met In editor, Finder, WP Admin en Site openen" />

### Laravel Rust {#laravel-rust}

::: tip Vereisten
Voor een Laravel Rust-site heb je **rustup** nodig met **Rust 1.99 of nieuwer**. Yerd installeert Node als die ontbreekt en downloadt de Laravel CLI bij het eerste gebruik.
:::

Kies **Laravel** onder **Beginnen met**, typ de **Projectnaam** en kies dan **Rust** onder **Taal**. De stap Project laat de PHP-kiezer weg, omdat de app zijn eigen server draait, en de naam moet met een letter beginnen en mag alleen letters, cijfers en `-` bevatten.

<ThemedImage light="/images/create-laravel-rust-1-light.webp" dark="/images/create-laravel-rust-1-dark.webp" alt="De stap Project van het dialoogvenster Nieuwe site met de Laravel-tegel geselecteerd en Rust gekozen onder Taal, de projectnaam orders, de locatie ~/Sites en HTTPS aan, zonder PHP-versiekiezer" />

**Opties** voor Laravel Rust bestaat uit de **Database**: **SQLite** (de standaard), **PostgreSQL** of **MySQL**, waarbij de laatste twee de service van Yerd gebruiken en een database die naar de site is vernoemd. De fasen zijn **Voorcontrole → Database aanmaken** (alleen PostgreSQL en MySQL) **→ Project opzetten → Configureren → Migreren → Registreren bij Yerd → Klaar**. De volledige uitleg, met wat elke stap doet, staat in [Een nieuwe Laravel Rust-site aanmaken](./laravel-rust#create-a-new-laravel-rust-site).

### Laravel Go {#laravel-go}

::: tip Vereisten
Voor een Laravel Go-site heb je **Go 1.27 of nieuwer** nodig en, zodra die is geïnstalleerd, een **Laravel CLI** van versie 0.5.0 of nieuwer. Yerd installeert Node als die ontbreekt en downloadt de nieuwste Laravel CLI bij het eerste gebruik.
:::

Kies **Laravel** onder **Beginnen met**, typ de **Projectnaam** en kies dan **Go** onder **Taal**. Net als bij Laravel Rust is er geen PHP-kiezer, en de naam moet met een letter beginnen en mag alleen letters, cijfers en `-` bevatten. **Opties** bestaat uit de **Database**: **SQLite** (de standaard), **PostgreSQL** of **MySQL**. De volledige uitleg staat in [Een nieuwe Laravel Go-site aanmaken](./laravel-go#create-a-new-laravel-go-site).

<ThemedImage light="/images/create-laravel-go-1-light.webp" dark="/images/create-laravel-go-1-dark.webp" alt="De stap Project van het dialoogvenster Nieuwe site met de Laravel-tegel geselecteerd en Go gekozen onder Taal, de projectnaam orders, de locatie ~/Sites en HTTPS aan, zonder PHP-versiekiezer" />

### CodeIgniter, CakePHP en Slim {#codeigniter-cakephp-and-slim}

Deze worden opgezet vanuit de officiële Composer-template van het framework met `composer create-project`; er zijn geen opties naast Project.

| Framework | Template | PHP |
|---|---|---|
| CodeIgniter 4 | `codeigniter4/appstarter` | 8.1+ |
| CakePHP | `cakephp/app` | 8.1+ |
| Slim 4 | `slim/skeleton` | 7.4+ |

::: tip Vereisten
Hiervoor heb je een PHP-versie nodig die het framework ondersteunt, en **Composer**. Een [extern geïnstalleerde](./tooling#external-tools) Composer werkt ook.
:::

De webroot wordt automatisch gedetecteerd: `public/` voor CodeIgniter en Slim, `webroot/` voor CakePHP. Een nieuwe CodeIgniter-site krijgt ook een `.env`, gemaakt vanuit de `env`-template, met `CI_ENVIRONMENT = development` en `app.baseURL` ingesteld op de URL van de site, zodat je fouten ziet terwijl je werkt. Yerd houdt een actieve `app.baseURL` bij als je later HTTPS omzet of het primaire domein van de site wijzigt. Een uitgecommentarieerde regel blijft ongemoeid. Er wordt geen database aangemaakt. Configureer die zoals gewoonlijk in het project - zie [Services en databases](./services).

## WordPress-beheerderslogin met één klik {#wordpress-one-click-admin-login}

Een WordPress-site die je via **Nieuwe site** aanmaakt, heeft **beheerderslogin met één klik** standaard aan: **WP Admin** openen logt je in als beheerder van de site in plaats van het eigen inlogscherm van WordPress te tonen. Bestaande of geparkeerde WordPress-sites kun je op dezelfde manier laten meedoen.

- De inspector van een WordPress-site heeft **WP Admin** in zijn **⋯**-menu, dat de `/wp-admin/` van de site al ingelogd opent als login met één klik aan staat.
- Zet het aan of uit, en kies **als wie** je inlogt, via de kaart **Omgeving** in de inspector: de schakelaar **WordPress automatisch inloggen** en een kiezer **Inloggen als** (standaard de eerst aangemaakte beheerder). Als de lijst met beheerders niet kan worden gelezen (bijvoorbeeld omdat de database van de site gestopt is), meldt de kaart dat met een link **Opnieuw** en blijft je instelling zoals die was.

<ThemedImage light="/images/site-wordpress-light.webp" dark="/images/site-wordpress-dark.webp" alt="De inspector voor blog.test, een WordPress-site, met de schakelaar WordPress automatisch inloggen aan en Inloggen als ingesteld op Alex Morgan" />

::: info Hoe het werkt
**WP Admin** openen maakt een kortlevend inlogtoken voor eenmalig gebruik aan en plakt het achter de `/wp-admin/`-URL. De proxy herkent en verbruikt het token bij het eerste verzoek en logt je in voordat hij doorverwijst - het is nooit een tweede keer geldig, en het doet niets buiten dat ene verzoek. Als de resolver uit staat ([Toegang via localhost](./localhost-access)) of het aanmaken om welke reden dan ook mislukt, valt **WP Admin** terug op het gewone inlogscherm van WordPress.
:::

## Vanaf de opdrachtregel {#from-the-command-line}

Alles wat de pagina Sites doet, komt overeen met een `yerd`-opdracht. Het zijn dezelfde bewerkingen op dezelfde daemon, dus alles wat je hier doet, verschijnt meteen in de app.

### Een map parkeren {#parking-a-directory}

`yerd park <dir>` registreert een map als **geparkeerde root**. Elke directe submap wordt een site die naar de map is vernoemd:

```sh
yerd park ~/Sites
#   ~/Sites/blog      ->  http://blog.test
#   ~/Sites/shop      ->  http://shop.test
#   ~/Sites/my-app    ->  http://my-app.test
#   ~/Sites/laravel.com          ->  http://laravel.test
#   ~/Sites/example.mysite.com   ->  http://example-mysite.test
```

Voeg een map toe en de site is live; verwijder hem en de site verdwijnt. De submap is de document root.

Een map die naar een domein is vernoemd, verliest zijn publieke suffix: `.com`, `.co.uk`, `.app`, `.github.io` en elke andere suffix op de [Public Suffix List](https://publicsuffix.org/) (inclusief hostingsuffixen zoals `.us.com` of `.netlify.app`). Overgebleven punten, en andere tekens die een sitenaam niet kan bevatten, worden `-`. Een map zonder bekende suffix houdt zijn gewone naam (`foo.local` wordt `foo-local.test`), net als een map die alleen uit een suffix bestaat (`com`).

Als de kortere naam al bezet is, door een andere map, een [gekoppelde](#linking-a-directory) site, een [proxy](./proxies) of een domein dat je aan een andere site hebt toegevoegd, houdt de map in plaats daarvan zijn volledige naam. Als twee of meer mappen tot dezelfde naam zouden worden ingekort, krijgt geen van hen die naam: met zowel `laravel.com` als `laravel.org` geparkeerd worden het `laravel-com.test` en `laravel-org.test`, en de korte naam komt terug zodra er nog maar één over is. Zodra een map onder zijn kortere naam wordt geserveerd, onthoudt Yerd dat hij die naam heeft, dus een later toegevoegde map neemt de naam nooit over: een nieuwe `laravel.app` naast een bestaande `laravel.com` (geserveerd als `laravel.test`) wordt `laravel-app.test`, en een nieuwe gewone map `laravel` wordt verborgen (het daemonlog meldt welke map de naam heeft). Verwijder of hernoem de map die de naam heeft om hem vrij te geven.

::: info Upgraden vanaf een eerdere versie
Geparkeerde sites in mappen met een domeinnaam krijgen een andere naam zodra de nieuwe versie voor het eerst start (`laravel-com.test` wordt `laravel.test`). Yerd verhuist hun favorietenster, groep, deelhostnaam en -wachtwoord, services per site en domeininstellingen naar de nieuwe naam, en laat het adres van een WordPress-site en een CodeIgniter-`app.baseURL` naar de nieuwe URL wijzen zodra de services draaien. Werk bladwijzers bij en elke andere URL die je app opslaat, zoals `APP_URL` van Laravel. Een [proxy](./proxies) die door zo'n map werd verborgen (een `laravel-com`-proxy naast een map `laravel.com`), wordt geserveerd zodra de map zijn kortere naam aanneemt.
:::

::: tip Tip
Je kunt meerdere roots parkeren. Ze leveren allemaal submappen aan één platte naamruimte van `.test`-namen.
:::

Om te stoppen met het serveren van een geparkeerde root, hef je het parkeren op. Dit verwijdert alleen de geparkeerde root, geen gekoppelde sites:

```sh
yerd unpark ~/Sites
```

Parkeren opheffen vergelijkt het opgeslagen pad exact. Toon eerst de geparkeerde roots als je niet zeker weet wat er is geregistreerd:

```sh
yerd list parked
```

::: info Info
`yerd list parked` toont elke geparkeerde root, ook lege. Een lege root levert geen sites op, dus hij verschijnt niet in `yerd sites`, maar hij is wel geparkeerd.
:::

### Een map koppelen {#linking-a-directory}

`yerd link <name> <dir>` registreert één map als benoemde site. De naam wordt `<name>.test`; de map is de document root:

```sh
yerd link my-app ~/code/my-app
#   ->  http://my-app.test
```

Naam en map zijn allebei optioneel, als korte notatie voor de huidige map:

```sh
cd ~/code/my-app

yerd link              # links the cwd, named "my-app" after its folder
yerd link my-app       # same, with an explicit name
yerd link ../other-app # links a relative path, named "other-app" after its folder
```

Een van de map afgeleide naam volgt dezelfde regel als bij parkeren, dus `~/code/laravel.com` wordt gekoppeld als
`laravel`. Eén positioneel argument wordt als map behandeld (en de naam afgeleid van die
map) als het een padscheidingsteken bevat of `.`/`..` is; anders wordt het als
kale naam behandeld en wordt de huidige map gekoppeld. Webrootdetectie (`public/` voor
Laravel, enz. - zie [Webroot](#web-root-the-served-directory)) draait automatisch de
eerste keer dat een site wordt gekoppeld, dus de `SERVED`-map van een Laravel-app klopt
meestal al zonder extra `yerd root`-stap.

Om hem te verwijderen, ontkoppel je hem op naam:

```sh
yerd unlink my-app
```

Voor een project met een gecommitte [`.yerd.toml`](./project-file) gebruik je
in plaats daarvan [`yerd init`](../reference/cli/init): dat koppelt de map en past de
PHP-versie, HTTPS, domeinen en services toe die het bestand vastlegt.

### Regels voor sitenamen {#site-name-rules}

Een sitenaam is één DNS-label, dat wordt gevalideerd en naar kleine letters omgezet voordat het de daemon bereikt (een ongeldige naam mislukt als gebruiksfout, zonder verbinding):

- Alleen ASCII-letters, cijfers en koppeltekens (`[a-z0-9-]`).
- Geen punten; een naam is één label, geen domein.
- Geen koppelteken aan het begin of eind.
- 1-63 tekens.
- Hoofdletterongevoelig: `My-App` wordt opgeslagen en geserveerd als `my-app`.

Geldig: `my-app`, `api2`, `wp-site`. Ongeldig: `my.app`, `my_app`, `-app`, `app-`.

::: warning Waarschuwing
Namen zijn uniek. Omdat ze eerst naar kleine letters worden omgezet, botsen `Foo` en `foo`, dus de tweede registratie is een duplicaat.
:::

### Je sites tonen {#listing-your-sites}

`yerd sites` toont elke site (geparkeerd en gekoppeld) met het type, de PHP-versie, de secure-vlag, de geserveerde submap en de document root:

```sh
yerd sites
```

```
NAME     KIND     PHP   SECURE   SERVED   DOCROOT
blog     parked   8.5   false    public   /Users/you/Sites/blog
my-app   linked   8.3   true     /        /Users/you/code/my-app
shop     parked   8.5   false    public   /Users/you/Sites/shop
```

De kolom `SERVED` is de webroot ten opzichte van de document root; `/` betekent dat de projectroot zelf wordt geserveerd.

Sites worden op naam gesorteerd getoond; een leeg register toont `no sites`. Voeg `--json` toe voor machineleesbare uitvoer:

```sh
yerd sites --json
```

### Opdrachtoverzicht {#command-reference}

| Opdracht | Wat het doet |
|---|---|
| `yerd park <dir>` | Een map parkeren; elke submap wordt geserveerd op `<name>.test`. |
| `yerd unpark <dir>` | Het parkeren van een map opheffen. Gekoppelde sites blijven ongemoeid. |
| `yerd link [name] [dir]` | Een map als benoemde site serveren; beide argumenten zijn optioneel, als korte notatie voor de huidige map. |
| `yerd unlink <name>` | Een site op naam verwijderen. |
| `yerd sites` | Elke site tonen (naam, type, PHP, secure, geserveerd pad, document root). |
| `yerd list parked` | Geparkeerde roots tonen, ook lege. |
| `yerd secure <name>` / `yerd unsecure <name>` | HTTPS aan- / uitzetten voor een site. |
| `yerd root <name> <path>` | De geserveerde map (webroot) van een site instellen. |
| `yerd root <name> --auto` | Een site terugzetten naar automatische webrootdetectie. |
| `yerd domain <list\|add\|remove\|primary\|reset>` | De domeinen van een site beheren (primair, aliassen, subdomeinen, wildcards). Zie [Domeinen](../reference/cli/domains). |

Voor PHP per site, zie [PHP-versies](./php-versions). Voor alle opdrachten, zie de [CLI-referentie](../reference/cli/sites).

## Hoe routering werkt {#how-routing-works}

Yerd normaliseert de `Host:`-header en koppelt die aan een site volgens de onderstaande regels.

### Het `.test`-TLD {#the-test-tld}

Standaard serveert Yerd op `.test`, een gereserveerd TLD dat veilig is voor lokale ontwikkeling. Een host wordt alleen herkend als hij eindigt op het ingestelde TLD:

```
blog.test        ->  site "blog"
blog.example     ->  no match (wrong TLD)
blog.notthetest  ->  no match (suffix collision doesn't count)
```

Het kale TLD (`test`, of `test.`) heeft geen sitelabel en wordt nooit herkend.

::: info Info
Het TLD is instelbaar (bijvoorbeeld `dev.local`); de standaard is `.test`, en `yerd status` toont het actieve TLD. Zie [DNS en .test-domeinen](./dns) voor hoe `*.test`-verzoeken de daemon bereiken.
:::

### Host opschonen {#host-cleanup}

Het vergelijken is hoofdletterongevoelig en verdraagt cosmetische details die clients meesturen. Vóór het vergelijken doet Yerd het volgende:

- Zet de host om naar kleine letters (`FOO.TEST` komt overeen met `foo`).
- Verwijdert een poort (`foo.test:8443` wordt `foo.test`; een afsluitende `:` is prima).
- Verwijdert één afsluitende FQDN-punt (`foo.test.` wordt `foo.test`).

Hosts die geen `.test`-naam kunnen zijn, komen nooit overeen: IPv6-literals (`[::1]`), niet-ASCII (`föö.test`), een lege host, een punt aan het begin of een ongeldige poort (`foo.test:abc`).

### Domeinen, subdomeinen en wildcards {#domains-subdomains-and-wildcards}

Standaard antwoordt een site op **precies één** host: zijn apex `<name>.test`. Een site kan meer dan één domein hebben, en kan op subdomeinen en wildcards antwoorden, maar elk daarvan is **expliciet** - je registreert het met [`yerd domain`](../reference/cli/domains). Nadat is bevestigd dat de host op `.test` eindigt, zoekt Yerd hem op met één exacte opzoeking en daarna één wildcard-opzoeking van één label:

```text
foo.test          ->  foo            (exact apex)
corp.test         ->  foo            (only if `corp` was added to foo)
api.foo.test      ->  no match       (404 by default; subdomains are not implicit)
api.foo.test      ->  foo            (once `*.foo.test` is added to foo)
x.api.foo.test    ->  no match       (a wildcard matches one label; needs `*.api.foo.test`)
```

**Dit is veranderd in v2.** Eerdere builds lieten elk subdomein impliciet doorvallen naar de bovenliggende site. Die catch-all is verdwenen: `api.foo.test` geeft een 404 totdat je het registreert. Zet het oude gedrag voor een site terug met `yerd domain add foo '*.foo.test'`. Het voordeel is dat `foo.test` en `*.foo.test` nu **twee verschillende sites** kunnen zijn.

**Exact wint van wildcard.** De exacte opzoeking gaat eerst, dus een geregistreerde `api.foo.test` (exact) wint van een `*.foo.test`-wildcard op een andere site. Een wildcard is nooit het primaire (canonieke) domein van een site - alleen exacte domeinen kunnen primair zijn.

Beheer de domeinen van een site vanuit de CLI:

```sh
yerd domain list blog                  # show blog's domains, primary marked
yerd domain add blog corp.test         # add an alias
yerd domain add blog '*.blog.test'     # add a wildcard (quote it for the shell)
yerd domain primary blog corp.test     # make corp.test the canonical address
yerd domain remove blog blog.test      # drop a domain (a site keeps >=1 exact)
yerd domain reset blog                 # back to the default apex only
```

Bij een WordPress-site herschrijft het wijzigen van het primaire domein ook `siteurl`/`home`. In de desktop-app vind je hetzelfde op de kaart **Domeinen** van de site-inspector, waar **Domein toevoegen** en **Bewerken** op elke rij dit dialoogvenster openen:

<ThemedImage light="/images/site-domain-dialog-light.webp" dark="/images/site-domain-dialog-dark.webp" alt="Het dialoogvenster Domein toevoegen met api.acme-shop.test ingevuld" />

Zie de [domeinreferentie](../reference/cli/domains) voor alle opdrachten en regels.

### Document roots en de geserveerde webroot {#document-roots-and-the-served-web-root}

De **document root** is de projectmap waaraan een site is gekoppeld: de submap bij een geparkeerde site, of het pad dat je aan `yerd link` hebt meegegeven. Hij staat in `yerd sites`.

De map die daadwerkelijk aan de browser wordt geserveerd, is de **webroot** van de document root - bij de meeste moderne frameworks een submap en niet de projectroot zelf. Yerd detecteert die automatisch (zie [Webroot](#web-root-the-served-directory) hieronder), dus een Laravel-app die op `~/Sites/blog` is geparkeerd, wordt zonder configuratie geserveerd vanuit `~/Sites/blog/public`.

### De secure-vlag (HTTPS) {#the-secure-https-flag}

Sites beginnen onbeveiligd (alleen HTTP). Een site beveiligen serveert hem via HTTPS met een certificaat van de lokale CA van Yerd:

```sh
yerd secure my-app      # serve over HTTPS
yerd unsecure my-app    # back to HTTP only
```

::: tip Tip
`yerd secure` maakt van een geparkeerde site een bijgehouden (gekoppelde) vermelding, zodat de vlag ergens kan worden opgeslagen, en zet hem dan om. Zie [HTTPS en certificaten](./https) voor hoe de CA en de certificaten per site werken.
:::

## Webroot (de geserveerde map) {#web-root-the-served-directory}

De meeste PHP-frameworks serveren niet vanuit de projectroot - ze zetten een front controller in een submap en houden applicatiecode buiten de document root. Yerd detecteert automatisch de juiste map en serveert die, zodat je niet met de hand een webserver hoeft te configureren:

| Framework | Geserveerd vanuit |
|---|---|
| Laravel, Symfony (4+), CodeIgniter 4 | `public/` |
| CakePHP | `webroot/` |
| Drupal (Composer), Yii2 | `web/` |
| Magento 2 | `pub/` |
| WordPress, gewone PHP | de projectroot |

De detectie draait in de daemon als een site wordt geregistreerd en telkens als het project verandert - hij leest `composer.json`, zoekt naar kenmerkende bestanden van frameworks (`artisan`, `wp-config.php`, `bin/console`, …) en zoekt een front controller (`index.php`) in de gebruikelijke submappen. Een site waarin nog niets te detecteren valt (een lege map), serveert voorlopig de projectroot, en Yerd houdt hem in de gaten, zodat **een project klonen in een geparkeerde map ervoor zorgt dat het binnen een seconde of zo vanuit de juiste map wordt geserveerd - zonder herstart, zonder vernieuwen**.

Het geserveerde pad staat in `yerd sites` (de kolom `SERVED`, waarbij `/` de projectroot zelf betekent).

::: info Statische bestanden worden direct geserveerd
Een verzoek dat uitkomt bij een echt bestand onder de geserveerde root (een stylesheet, afbeelding, `favicon.ico`, gecompileerde JS, …) wordt door de proxy rechtstreeks van schijf teruggestuurd, met een geraden `Content-Type` - het komt nooit bij PHP. Een verzoek voor een map (inclusief de root van de site) valt terug op `index.html` of `index.htm` uit die map als daar geen `index.php` staat, dus een gewone statische site (helemaal zonder PHP) werkt zonder extra configuratie. Al het andere gaat naar de front controller van het framework (`index.php`). PHP-bronbestanden worden nooit als statische bytes geserveerd. Een symlink mag overal binnen de projectmap van de site naartoe wijzen - dus de link `public/storage -> ../storage/app/public` van Laravel werkt zonder extra instellingen - maar een symlink die helemaal buiten de projectmap uitkomt, wordt geweigerd met een expliciete `403 Forbidden` die het gevraagde pad noemt, in plaats van stilletjes aan PHP te worden doorgegeven. Op PHP-sites krijgt een verzoekpad met een segment dat met een punt begint (`.git`, `.env`, `.htpasswd`, …, maar niet `.well-known`) een `403 Forbidden` in plaats van een statisch bestand, een mapindex of de front controller, en een statisch bestand waarvan de symlink uitkomt bij een verborgen bestand of map wordt ook geweigerd. Zo'n symlink mag wel uitkomen bij een store-map van een pakketbeheerder direct in `node_modules` (zoals `.pnpm`). Tekst na een `.php`-segment (`PATH_INFO`) wordt ongewijzigd doorgegeven.
:::

::: info Verzoeken voor mappen krijgen een redirect met afsluitende slash
Op een site in **directe** modus - front controller uit, waarbij benoemde `.php`-bestanden via de URL uitvoerbaar zijn - beantwoordt een `GET /sub` die een echte map noemt met een `301` naar `/sub/`, precies zoals `DirectorySlash` van Apache en `try_files $uri $uri/` van nginx doen. De vorm met slash wordt daarna gewoon opgezocht: `sub/index.php` als die bestaat, anders `sub/index.html`. Hierdoor werkt een oudere PHP-app met meerdere mappen - zonder dit viel `/sub` door naar de *root*-`index.php`, en een app waarvan het rootscript doorverwijst naar de submap bleef in een lus hangen tot de browser het opgaf.

Sites met een front controller worden bewust niet geraakt: daar is `/sub` een route van het framework, geen map. De redirect geldt bovendien alleen voor `GET` en `HEAD`, dus een `POST` wordt nooit doorverwezen.
:::

### Het geserveerde pad overschrijven {#overriding-the-served-path}

Als de detectie verkeerd gokt, of je een ongebruikelijke indeling hebt, stel je de geserveerde map expliciet in:

```sh
yerd root my-app public      # serve my-app.test from <docroot>/public
yerd root my-app web/app     # a nested directory is fine
yerd root my-app --auto      # forget the override; go back to auto-detection
```

`yerd root <site>` zonder pad zet ook terug naar automatische detectie. Het pad is relatief ten opzichte van de map van de site (een absoluut pad daarbinnen werkt ook); Yerd controleert dat het naar een map **binnen** het project verwijst en weigert alles wat erbuiten uitkomt. Een handmatige overschrijving wint altijd en wordt nooit overschreven door een nieuwe detectie.

::: tip In de desktop-app
De [weergave Sites](./desktop-app#sites) toont het geserveerde pad in de site-inspector, en het **⋯**-menu → **Webroot wijzigen…** stelt het direct in - laat het veld leeg om terug te gaan naar automatische detectie.
:::

<ThemedImage light="/images/site-web-root-light.webp" dark="/images/site-web-root-dark.webp" alt="Het dialoogvenster Webroot wijzigen met public als webroot" />

## Routeringsregels {#routing-rules}

Detectie en de webroot dekken de gangbare indelingen, maar twee vormen hebben een regel nodig.

Een **oud portaal met een geneste app** - een oudere PHP-site waarin een Yii- of CodeIgniter-API in een submap is gegroeid - heeft *twee* front controllers, en alleen die in de root wordt automatisch gevonden. Een regel stuurt de rest naar de geneste:

```sh
yerd route add portal /api api/index.php
# portal.test/api/user/login  → api/index.php (POST included)
# portal.test/anything-else   → the root index.php
```

Een **JavaScript-SPA** heeft deep links via de History API nodig die de app-shell serveren:

```sh
yerd route add dashboard / index.html
# dashboard.test/settings/profile → index.html
```

Een regel geldt alleen als het verzoek bij geen enkel echt bestand uitkwam, dus assets en echte mappen winnen altijd. Een site waarvan de webroot een `index.html` en geen `index.php` bevat, krijgt het SPA-gedrag automatisch, zonder regel.

In de desktop-app toont het **⋯**-menu van de site → **Routeringsregels…** de regels, voegt ze toe en verwijdert ze, en bevat het de schakelaar **Via front controller routeren**:

<ThemedImage light="/images/site-routing-rules-light.webp" dark="/images/site-routing-rules-dark.webp" alt="Het dialoogvenster Routeringsregels voor portal.test, met de front-controller-schakelaar aan en regels die /api naar api/index.php en /reports naar reports/index.html sturen" />

Zie [Routeringsregels](../reference/cli/routes) voor de volledige werking, en let op dat dit iets anders is dan een [padregel van een reverse proxy](./proxies), die doorstuurt naar een aparte draaiende service in plaats van naar een bestand in de site.

## Response-headers {#response-headers}

Een site kan bij elk antwoord extra HTTP-headers meesturen. Het gangbare geval is CORS tussen twee lokale sites, een frontend op `app.test` die een backend op `api.test` aanroept:

```sh
yerd header set api Access-Control-Allow-Origin https://app.test
# every api.test response now carries Access-Control-Allow-Origin: https://app.test
```

Een ingestelde header vervangt een header met dezelfde naam die de app stuurt, en geldt evengoed voor PHP-antwoorden, statische bestanden, de eigen foutpagina's van Yerd en redirects. Stel headers in via de kaart **Response-headers** in de site-inspector van de desktop-app (elke rij heeft **Bewerken** en **Verwijderen**; **Header toevoegen** opent een dialoogvenster), of zie [Response-headers](../reference/cli/headers) voor de volledige werking.

<ThemedImage light="/images/site-header-dialog-light.webp" dark="/images/site-header-dialog-dark.webp" alt="Het dialoogvenster Response-header toevoegen met de naam Access-Control-Allow-Credentials en de waarde true" />

## Streamende antwoorden (SSE / Livewire `wire:stream`) {#streaming-responses-sse-livewire-wire-stream}

Gestreamde antwoorden gaan direct door zodra PHP ze flusht - server-sent events, `response()->stream()`, `wire:stream` van Livewire en token-voor-token AI-uitvoer bereiken de browser allemaal stapsgewijs. Er is geen instelling om aan te zetten en geen header om te sturen: `X-Accel-Buffering: no` is overbodig (Yerd verbruikt hem in plaats van hem door te sturen), en een antwoord zonder `Content-Length` wordt chunked verstuurd.

Elke open stream bezet één PHP-FPM-worker zolang hij open blijft, dus een pagina met meerdere event streams, of een paar tabbladen die daarop open blijven staan, kan het plafond van 16 workers per versie bereiken, waardoor latere verzoeken in de wachtrij komen. Verhoog het met [`yerd php pool`](./php-versions#pool-size) als je regelmatig met streaming werkt.

Als een stream toch in één keer binnenkomt, zit de buffering aan de kant van de applicatie. Controleer `output_buffering` en eventuele `ob_*`-handlers die je framework installeert, en `zlib.output_compression`, dat buffert om te comprimeren:

```php
while (ob_get_level() > 0) {
    ob_end_flush();
}
flush();
```

## Zie ook {#related}

- [Projectbestand](./project-file) - commit een `.yerd.toml` zodat `yerd init` een project na een clone instelt.
- [PHP-versies](./php-versions) - stel de globale standaard in en zet een site vast op een versie.
- [Routeringsregels](../reference/cli/routes) - geneste front controllers en SPA-deep links.
- [Response-headers](../reference/cli/headers) - eigen headers bij elk antwoord, zoals CORS.
- [HTTPS en certificaten](./https) - de lokale CA en de `secure`-vlag.
- [DNS en .test-domeinen](./dns) - hoe `*.test`-verzoeken de daemon bereiken.
- [Configuratiereferentie](../reference/configuration) - waar sites en het TLD worden opgeslagen.
