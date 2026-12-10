# Laravel Go {#laravel-go}

Laravel Go-apps (Laravel voor Go) zijn geen PHP: elke app draait zijn eigen
HTTP-server. Net als bij [Laravel Rust](./laravel-rust)-apps geeft Yerd ze toch een
`.test`-domein, HTTPS, extra domeinen, response-headers, delen en LAN-toegang.
Het stuurt de verzoeken van de site door naar de app op een lokale poort in plaats van naar
PHP-FPM, en start de app voor je wanneer je de site opent.

## Een nieuwe Laravel Go-site aanmaken {#create-a-new-laravel-go-site}

Yerd kan een nieuwe Laravel Go-app voor je aanmaken met de officiële Laravel CLI
(`laravel new <name> --go`), de database ervan inrichten, de app registreren en
meteen serveren. Daarna hoef je niets meer te draaien: het eerste bezoek bouwt en
start de app (zie [De app draaien](#running-the-app)).

### Wat je nodig hebt {#what-you-need}

- **Go 1.27 of nieuwer.** Yerd controleert de Go die het aanmaken gebruikt (eerst de
  eigen Go van Yerd, daarna de eerste `go` in de `PATH` van je login-shell, zie
  [Go 1.27](#go-1-27)) voordat het iets aanmaakt, en stopt met een melding
  als Go ontbreekt, te oud is of de versie niet te lezen is. Klik op
  **Go installeren** (of **Go bijwerken** voor een oudere Go van Yerd) in Nieuwe site, gebruik de
  Go-rij in [Tools](./tooling), of draai `yerd install tool go`.
- **Node.** Yerd installeert het als het ontbreekt.
- **De Laravel CLI, 0.5.0 of nieuwer.** Yerd downloadt de nieuwste release bij het
  eerste gebruik. Is er een oudere geïnstalleerd, dan toont Nieuwe site
  **Laravel CLI bijwerken**; `yerd install tool laravel-cli` doet hetzelfde. Hij wordt
  niet aan je `PATH` toegevoegd, en een via Composer geïnstalleerde `laravel` blijft ongemoeid
  (zie [Tools](./tooling#laravel-cli)).

### In de desktop-app {#in-the-desktop-app}

1. Klik op de pagina **Sites** op **Nieuwe site** en kies de tegel **Laravel**.
   Typ de **Projectnaam**: die moet met een letter beginnen en mag alleen letters,
   cijfers en `-` bevatten. Kies daarna **Go** onder **Taal**. Er is geen
   PHP-kiezer, omdat de app zijn eigen server draait. Kies de **Locatie** en of je via
   **HTTPS** wilt serveren, en klik dan op **Volgende: Opties**.

   <ThemedImage light="/images/create-laravel-go-1-light.webp" dark="/images/create-laravel-go-1-dark.webp" alt="De stap Project van het dialoogvenster Nieuwe site met de tegel Laravel geselecteerd en Go gekozen onder Taal, de projectnaam orders, de locatie ~/Sites en HTTPS aan, en geen PHP-versiekiezer" />

   Als Go ontbreekt of te oud is, of de geïnstalleerde Laravel CLI ouder is dan
   0.5.0, toont een stap **Ontbrekende tools** wat aandacht nodig heeft, met een knop
   **Go installeren**, **Go bijwerken** of **Laravel CLI bijwerken**
   (**Ontbrekende tools installeren** voert ze allemaal uit).

2. **Opties** vraagt alleen naar de **Database**. De strook **Wat Yerd gaat doen**
   toont de opdrachten die de taak uitvoert. Klik op **Site aanmaken**.

   <ThemedImage light="/images/create-laravel-go-2-light.webp" dark="/images/create-laravel-go-2-dark.webp" alt="De stap Opties van Nieuwe Laravel Go-site: de keuze Database met SQLite geselecteerd (PostgreSQL en MySQL ernaast), en de strook Wat Yerd gaat doen met laravel new orders --go, go mod tidy en laravel migrate" />

3. De voortgangsweergave vinkt elke fase af, met de nieuwste uitvoer onder de
   fase die loopt. **Project opzetten** downloadt de starter-app, draait `npm install`
   en compileert hem. Je kunt het dialoogvenster sluiten: het aanmaken gaat op de
   achtergrond door.

   <ThemedImage light="/images/create-laravel-go-3-light.webp" dark="/images/create-laravel-go-3-dark.webp" alt="Het dialoogvenster Nieuwe site maakt orders.test aan na 25 seconden: Voorcontrole klaar, Project opzetten bezig met de download-uitvoer van npm en de Go-modules in het log eronder, daarna nog Configureren, Migreren, Registreren bij Yerd en Klaar" />

4. Als het klaar is, toont het dialoogvenster het adres van de site met **In editor**,
   **Finder** en **Site openen**.

   <ThemedImage light="/images/create-laravel-go-4-light.webp" dark="/images/create-laravel-go-4-dark.webp" alt="Het voltooide dialoogvenster Nieuwe Laravel Go-site: orders.test is klaar op https://orders.test, Laravel Go met SQLite, duurde 48s, met In editor, Finder en Site openen" />

### Vanaf de CLI {#from-the-cli}

```sh
yerd laravel-go new shop
yerd laravel-go new storefront --path ~/Sites --database postgres --secure
```

De app wordt in de huidige map aangemaakt, tenzij `--path` een andere
map noemt; `--database` kiest de database en `--secure` serveert hem via HTTPS. De
opdracht volgt de uitvoer van de taak tot die klaar is. Zie
[`yerd laravel-go new`](../reference/cli/laravel-go#create-a-site).

### De database {#the-database}

De **database** is standaard **SQLite**: een bestand in de map `storage/` van het
project, er hoeft niets te draaien. **PostgreSQL** en **MySQL** gebruiken de eigen service van Yerd,
die zo nodig wordt geïnstalleerd en gestart, en maken een database aan met de naam van de
site (koppeltekens worden underscores). Yerd zet `DATABASE_URL` in `.env` op de gekozen database;
de app kiest zijn databasedriver op basis van die URL, dus er is geen
`DB_CONNECTION`. De starter-app is ingericht voor PostgreSQL, dus voor SQLite en
MySQL wisselt Yerd ook de driver in `bootstrap/app.go` (de import en de
`Drivers`-entry, zoals de installatiegids van het framework beschrijft) en draait het
`go mod tidy`. Daarna draait het `laravel migrate` zodat de eerste pagina werkt.

### Wat er gebeurt {#what-happens}

| Fase | Wat Yerd doet |
| --- | --- |
| Voorcontrole | Controleert de naam en map, controleert Go, installeert zo nodig Node, en haalt de Laravel CLI op of controleert hem. Er wordt nog niets aangemaakt. |
| Database aanmaken | Alleen PostgreSQL en MySQL: start de service en maakt de database aan. |
| Project opzetten | Draait `laravel new <name> --go`: downloadt de starter, draait `npm install`, compileert hem en genereert `APP_KEY`. |
| Configureren | Zet `DATABASE_URL`, en wisselt voor SQLite en MySQL de driver in `bootstrap/app.go` en draait `go mod tidy`. |
| Migreren | Draait `laravel migrate`. |
| Registreren bij Yerd | Serveert de map als site. Die wordt herkend als Laravel Go, krijgt een poort en het proces `laravel-go`, en `APP_URL` wordt op het adres gezet. |

`go mod tidy` draait met dezelfde Go die Voorcontrole heeft gecontroleerd, via de
instellingen voor de [uitgaande proxy](./corporate-networks) van Yerd; Yerd zet geen `GOTOOLCHAIN` of `GOFLAGS`.
Als een stap tot en met migreren mislukt of wordt geannuleerd, verwijdert Yerd de
nieuwe map en dropt het een database die het heeft aangemaakt. Is migreren eenmaal klaar, dan is
annuleren te laat: Yerd registreert de site dan toch en zet `APP_URL`. Yerd
weigert aan te maken in een map waar al bestanden in staan. Met de CLI
annuleert Ctrl-C het aanmaken op dezelfde manier.

## Detectie {#detection}

Een geparkeerde of gekoppelde map is een Laravel Go-site als de `go.mod` in de root
`go.laravel.com` vereist, of een major-versie daarvan zoals `go.laravel.com/v2`, in een
`require` op één regel of een `require ( ... )`-blok. Een andere module onder dat
pad (zoals `go.laravel.com/inertia`), een `replace`-regel of een `go.work`-workspace
telt niet. Yerd labelt de site als
**Laravel Go** in de desktop-app en als `laravel-go` in de PHP-kolom van
`yerd sites`, en serveert hem nooit met PHP. Een nieuwe map in een geparkeerde directory
wordt opgepikt zodra die verschijnt, en een wijziging in `go.mod` wordt bij de volgende
rescan opgemerkt.

Selecteer in de desktop-app de site op de pagina **Sites**. De inspector toont
het framework als **Laravel Go** en verbergt de instellingen die alleen voor PHP gelden. De kaart
**Laravel Go** toont het adres waar Yerd naartoe doorstuurt, de schakelaar **Draaien met Yerd**,
een waarschuwing als Go aandacht nodig heeft (zie [Go 1.27](#go-1-27)), en een
waarschuwing als de app de proxy van Yerd nog niet vertrouwt (zie
[De proxy-headers van Yerd vertrouwen](#trusting-yerd-s-proxy-headers)).

## De poort {#the-port}

Elke Laravel Go-site krijgt een eigen loopback-poort uit hetzelfde bereik en volgens dezelfde regels
als Laravel Rust-sites, `8100`-`8999`: een poort die vrij is en die geen andere Yerd-instelling
of site gebruikt. Yerd slaat hem op in zijn config en houdt hem vast over herstarts heen.
Elk verzoek aan de domeinen van de site, via HTTP of HTTPS, wordt doorgestuurd naar
`127.0.0.1:<port>` met de `Host`-header intact, `X-Forwarded-For`,
`X-Forwarded-Host` en `X-Forwarded-Proto` toegevoegd, en WebSocket-upgrades
doorgegeven.

```sh
yerd laravel-go status shop
```

## De app draaien {#running-the-app}

### Yerd draait hem voor je {#yerd-runs-it-for-you}

Als Yerd een Laravel Go-site voor het eerst herkent, voegt het een
[siteproces](./site-processes) met de naam `laravel-go` toe dat

```sh
[ -d node_modules ] || npm install && SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev
```

in de sitemap draait bij het eerste verzoek. De `npm install` draait eenmalig, als
`node_modules` ontbreekt. De `npm run dev` van de app start air, dat de Go-server bouwt en
draait en hem opnieuw bouwt als je een `.go`-bestand, `go.mod`,
`go.sum` of `.env` opslaat, naast Vite.

Yerd toont de laadpagina terwijl de app bouwt en start. Een eerste `go build`
downloadt de modules van de app, dus het proces `laravel-go` krijgt tot 20 minuten
om op zijn poort te gaan luisteren. Open **Show output** op de laadpagina om het
te volgen. Yerd houdt de app draaiende zolang je de site gebruikt en stopt hem na
30 minuten inactiviteit (of na de globale idle-timeout als die langer is). Een idle-timeout
per site op de kaart **Processen** van de site gaat boven beide.

Wil je de app liever zelf draaien, zet dit dan uit:

```sh
yerd laravel-go off shop
```

of zet **Draaien met Yerd** uit op de kaart **Laravel Go** van de site. Yerd
onthoudt de keuze over rescans en herstarts heen. `yerd laravel-go on shop`
zet hem weer aan.

### Zelf draaien {#run-it-yourself}

Zolang Yerd de app niet draait, tonen `yerd laravel-go status` en de desktop-app
de opdracht om in de sitemap uit te voeren, met de poort van de site al ingevuld:

```sh
SERVER_HOST=127.0.0.1 SERVER_PORT=8101 npm run dev
```

### De queue-worker van het skelet {#the-skeleton-s-queue-worker}

De `npm run dev` van het skelet voor nieuwe apps start ook een queue-worker, onder
`concurrently --kill-others`. De `.env` van het skelet wijst naar PostgreSQL, dus
zonder bereikbare database kan de worker stoppen en de server met zich
meenemen. Laat `.env` wijzen naar een database die draait (bijvoorbeeld een van de
[services](./services) van Yerd), of verwijder `dev:queue` uit het `dev`-script in
`package.json`.

### Logs {#logs}

```sh
yerd processes logs shop laravel-go
```

of **Logs** op de rij `laravel-go` van de kaart **Processen** van de site.

## Go 1.27 {#go-1-27}

Laravel Go heeft Go 1.27 of nieuwer nodig. Het proces `laravel-go` draait de eerste `go`
in zijn `PATH`:

1. De eigen Go van Yerd, als je die hebt geïnstalleerd via [Tools](./tooling) of met
   `yerd install tool go`. Die komt als eerste.
2. Anders de eerste `go` in de `PATH` van je login-shell.

Vlak voordat het proces start, draait Yerd `go version` van diezelfde `go` in
de sitemap met `GOTOOLCHAIN=local`, zodat een versiebeheerder (asdf, mise,
goenv) de Go kiest die je project vastpint, net zoals hij dat voor de server doet, en er geen
toolchain wordt gedownload. Yerd stopt de start als Go ontbreekt of te oud is. De laadpagina
toont dan waarom, met de oplossing, en dat doen ook de kaart **Processen**, de kaart
**Laravel Go** en `yerd laravel-go status`:

| Wat Yerd vond | Melding |
| --- | --- |
| Helemaal geen Go | "Go is niet geïnstalleerd. Laravel Go heeft Go 1.27 of nieuwer nodig: voer `yerd install tool go` uit, of klik op Installeren op de Go-kaart in Tools van Yerd." |
| Je eigen Go is ouder | "Go 1.26.1 geïnstalleerd in /usr/local/go/bin/go, 1.27 of nieuwer is nodig. Voer `yerd install tool go` uit, of klik op Go installeren op de Go-kaart in Tools van Yerd; de Go van Yerd komt dan eerder in de PATH." |
| De Go van Yerd is ouder | "De Go 1.26.1 van Yerd is ouder dan 1.27, de versie die Laravel Go nodig heeft. Voer `yerd install tool go` uit om hem bij te werken (of gebruik Bijwerken op de Go-rij in Tools van Yerd zodra daar een update verschijnt)." |

Als je de Go van Yerd installeert, blijft die van jou ongemoeid: die van Yerd gaat er alleen
voor bij de processen die Yerd draait. Na een fout probeert het volgende verzoek het opnieuw zodra de
afkoelperiode na de fout voorbij is.

Soms kan Yerd het niet bepalen. Als het de `PATH` van je login-shell niet kan lezen, of een
`go` zijn versie niet meldt, zeggen de kaart en `yerd laravel-go status` dat,
maar start het proces toch. Mislukt het dan, dan zegt de uitvoer op de laadpagina
waarom, en `yerd install tool go` geeft je een Go die altijd voorrang krijgt.

De kaart **Laravel Go** controleert Go als je de site selecteert. Selecteer na het installeren van Go
de site opnieuw om de kaart te verversen.

### GOTOOLCHAIN {#gotoolchain}

Yerd laat `GOTOOLCHAIN` ongemoeid: het proces erft die van jou, dus een Go 1.27 of
nieuwer kan nog steeds een nieuwere toolchain downloaden waar de `go.mod` van een project om vraagt.
De versiecontrole kijkt echter alleen naar de Go die geïnstalleerd is
(`GOTOOLCHAIN=local`), en een oudere Go wordt gestopt, ook als die zelf naar een
nieuwere toolchain had kunnen overschakelen. Of dat kan, hangt af van hoe hij
verpakt is (sommige Linux-pakketten zetten `GOTOOLCHAIN=local`), van netwerktoegang en
van de checksum-database, en is niet veilig te controleren zonder `go` in
je project te draaien. Installeer de Go van Yerd om zeker te zijn.

## De proxy-headers van Yerd vertrouwen {#trusting-yerd-s-proxy-headers}

Een Laravel Go-app negeert `X-Forwarded-*`-headers van proxy's die hij niet kent,
en er is geen omgevingsvariabele om dat te veranderen. Zonder die headers bouwt hij
`http://`-links op een HTTPS-site. De host klopt al, omdat Yerd
de oorspronkelijke `Host`-header behoudt.

Als `bootstrap/app.go` geen regel `m.Proxies` heeft, tonen `yerd laravel-go status` en
de desktop-app een waarschuwing met de regel die je binnen de `Middleware`-func
moet toevoegen:

```go
Middleware: func(m *laravel.Middleware, cfg *config.Config) {
	m.Proxies = []string{"127.0.0.1", "::1"}
	// ...
},
```

Yerd bewerkt nooit je broncode.

## APP_URL {#app-url}

Als de `.env` van de site een actieve regel `APP_URL=` heeft, houdt Yerd die gelijk met
het adres van de site: als Yerd de site voor het eerst herkent, je HTTPS aan- of uitzet,
het primaire domein wijzigt of **Draaien met Yerd** aanzet, wordt hij herschreven naar
`https://shop.test` (of het huidige schema en domein). Een uitgecommentarieerde of
ontbrekende `APP_URL` blijft ongemoeid.

## Goed om te weten {#good-to-know}

- Als je het proces `laravel-go` hernoemt, wordt het een gewoon proces: het verliest
  de starttijd van 20 minuten en de Go-controle, en `yerd laravel-go on`
  weigert zolang het op de poort van de site wacht.
- Route-regels (`yerd route add`) worden geweigerd op een Laravel Go-site: de eigen
  server doet alle routing.
- Het proces `laravel-go` wordt nooit naar een export van een
  [projectbestand](./project-file) geschreven.
- PHP-instellingen, Xdebug en Insights gelden niet voor Laravel Go-sites.

## Zie ook {#see-also}

- [`yerd laravel-go`](../reference/cli/laravel-go) - de opdrachtreferentie.
- [Laravel Rust](./laravel-rust) - hetzelfde serveermodel voor Laravel Rust-apps.
- [Siteprocessen](./site-processes) - hoe processen op verzoek starten, wachten en stoppen.
- [Tools](./tooling) - de Go van Yerd installeren.
- [Configuratiereferentie](../reference/configuration#laravel-go) - de tabel `[laravel_go]`.
