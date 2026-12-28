# Laravel Rust {#laravel-rust}

Laravel Rust-apps zijn geen PHP: elke app draait zijn eigen
HTTP-server. Yerd geeft ze toch een `.test`-domein, HTTPS, extra
domeinen, response-headers, delen en LAN-toegang. Het stuurt de verzoeken van de
site door naar de app op een lokale poort in plaats van naar PHP-FPM, en kan de app
voor je starten wanneer je de site opent.

## Een nieuwe Laravel Rust-site aanmaken {#create-a-new-laravel-rust-site}

Yerd kan een nieuwe Laravel Rust-app voor je aanmaken met de officiële Laravel CLI
(`laravel new <name> --rust`), de database ervan inrichten, de app registreren en
meteen serveren. Daarna hoef je niets meer te draaien: het eerste bezoek bouwt en
start de app (zie [De app draaien](#running-the-app)).

### Wat je nodig hebt {#what-you-need}

- **Rust 1.99 of nieuwer, via rustup.** Yerd controleert dit voordat het iets
  aanmaakt en stopt met een melding als Rust ontbreekt, te oud is of rustup geen
  bruikbare toolchain heeft. Installeer of werk het bij via de rustup-rij in
  [Tools](./tooling), of draai `yerd install tool rustup`, dat
  `rustup update stable` uitvoert als rustup er al is. Is je standaardtoolchain
  vastgezet of een nightly, voer dan eerst `rustup default stable` uit. Yerd gebruikt de eigen `rustc` van rustup in `~/.cargo/bin`, ook
  als een Rust van Homebrew of je distributie eerder in je `PATH` staat.
- **Een C-toolchain** om de app te bouwen: op macOS de Xcode Command Line Tools
  (`xcode-select --install`), op Linux een C-linker (`cc`, bijvoorbeeld uit
  `build-essential`) plus `curl` en `tar`.
- **Node.** Yerd installeert het als het ontbreekt.
- **De Laravel CLI.** Yerd downloadt die bij het eerste gebruik naar zijn eigen datamap.
  Hij wordt niet aan je `PATH` toegevoegd, en een via Composer geïnstalleerde `laravel`
  blijft ongemoeid.

### In de desktop-app {#in-the-desktop-app}

1. Klik op de pagina **Sites** op **Nieuwe site** en kies de tegel **Laravel**.
   Typ de **Projectnaam**: die moet met een letter beginnen en mag alleen letters,
   cijfers en `-` bevatten. Kies daarna **Rust** onder **Taal**. Er is geen
   PHP-kiezer, omdat de app zijn eigen server draait. Kies de **Locatie** en of je via **HTTPS** wilt serveren, en klik dan op
   **Volgende: Opties**.

   <ThemedImage light="/images/create-laravel-rust-1-light.webp" dark="/images/create-laravel-rust-1-dark.webp" alt="De stap Project van het dialoogvenster Nieuwe site met de tegel Laravel geselecteerd en Rust gekozen onder Taal, de projectnaam orders, de locatie ~/Sites en HTTPS aan, en geen PHP-versiekiezer" />

   Als rustup ontbreekt, biedt een stap **Ontbrekende tools** aan om het eerst te installeren.
   Is rustup er wel maar is Rust ouder dan 1.99, dan zegt de rij welke versie
   je hebt en biedt **Rust bijwerken** aan, dat `rustup update stable` uitvoert
   (**Ontbrekende tools installeren** doet hetzelfde). Het CLI-equivalent is
   `yerd install tool rustup`. Is je standaard-toolchain vastgepind of een nightly,
   dan verandert het bijwerken van stable daar niets aan: de rij zegt je dan
   `rustup default stable` uit te voeren.

2. **Opties** vraagt alleen naar de **Database**. De strook **Wat Yerd gaat doen**
   toont de opdrachten die de taak uitvoert. Klik op **Site aanmaken**.

   <ThemedImage light="/images/create-laravel-rust-2-light.webp" dark="/images/create-laravel-rust-2-dark.webp" alt="De stap Opties van Nieuwe Laravel Rust-site: de keuze Database met SQLite geselecteerd (PostgreSQL en MySQL ernaast), en de strook Wat Yerd gaat doen met laravel new orders --rust en laravel migrate" />

3. De voortgangsweergave vinkt elke fase af, met de nieuwste uitvoer onder de
   fase die loopt. **Project opzetten** downloadt de starter-app, draait `npm install`
   en compileert hem, dus het eerste aanmaken kan enkele minuten duren. Je kunt het
   dialoogvenster sluiten: het aanmaken gaat op de achtergrond door.

   <ThemedImage light="/images/create-laravel-rust-3-light.webp" dark="/images/create-laravel-rust-3-dark.webp" alt="Het dialoogvenster Nieuwe site maakt orders.test aan na 1 minuut 35 seconden: Voorcontrole klaar, Project opzetten bezig met de cargo build-uitvoer in het log eronder, daarna nog Configureren, Migreren, Registreren bij Yerd en Klaar" />

4. Als het klaar is, toont het dialoogvenster het adres van de site met **In editor**,
   **Finder** en **Site openen**.

   <ThemedImage light="/images/create-laravel-rust-4-light.webp" dark="/images/create-laravel-rust-4-dark.webp" alt="Het voltooide dialoogvenster Nieuwe Laravel Rust-site: orders.test is klaar op https://orders.test, Laravel Rust met SQLite, duurde 4m 12s, met In editor, Finder en Site openen" />

### Vanaf de CLI {#from-the-cli}

```sh
yerd laravel-rust new orders
yerd laravel-rust new storefront --path ~/Sites --database postgres --secure
```

De app wordt in de huidige map aangemaakt, tenzij `--path` een andere
map noemt; `--database` kiest de database en `--secure` serveert hem via HTTPS. De
opdracht volgt de uitvoer van de taak tot die klaar is. Zie
[`yerd laravel-rust new`](../reference/cli/laravel-rust#create-a-site).

### De database {#the-database}

De **database** is standaard **SQLite**: een bestand in het project, er hoeft niets
te draaien. **PostgreSQL** en **MySQL** gebruiken de eigen service van Yerd, die zo
nodig wordt geïnstalleerd en gestart, en maken een database aan met de naam van de site (koppeltekens
worden underscores). Yerd zet de Cargo-feature `laravel-rust` van de app en
de regels `DB_CONNECTION` en `DATABASE_URL` in `.env` op de gekozen database, en draait daarna
`laravel migrate` zodat de eerste pagina werkt.

### Wat er gebeurt {#what-happens}

| Fase | Wat Yerd doet |
| --- | --- |
| Voorcontrole | Controleert de naam en map, controleert Rust, installeert zo nodig Node en haalt de Laravel CLI op. Er wordt nog niets aangemaakt. |
| Database aanmaken | Alleen PostgreSQL en MySQL: start de service en maakt de database aan. |
| Project opzetten | Draait `laravel new <name> --rust`: downloadt de starter, draait `npm install`, compileert hem en genereert `APP_KEY`. |
| Configureren | Zet de Cargo-feature en `.env` op de gekozen database. |
| Migreren | Draait `laravel migrate`. |
| Registreren bij Yerd | Serveert de map als site. Die wordt herkend als Laravel Rust, krijgt een poort en het proces `laravel-rust`, en `APP_URL` wordt op het adres gezet. |

Bouwen en migreren krijgen elk tot een uur, voor trage eerste compilaties. Als een stap
tot en met migreren mislukt of wordt geannuleerd, verwijdert Yerd de nieuwe map
en dropt het een database die het heeft aangemaakt. Is migreren eenmaal klaar, dan is annuleren te
laat: Yerd registreert de site dan toch, zet `APP_URL`, en houdt de map en
database. Yerd weigert aan te maken in een map waar al
bestanden in staan. Een bestaande lege map wordt vervangen: die wordt verwijderd voordat de
Laravel CLI hem opnieuw aanmaakt, en komt niet terug als het aanmaken mislukt. De Laravel
CLI kan een kleine cache voor updatecontroles bewaren in `~/.laravel/`.

Met de CLI annuleert Ctrl-C het aanmaken op dezelfde manier: voordat migreren
klaar is, stopt Yerd de build, verwijdert de nieuwe map en dropt een database die het
heeft aangemaakt; daarna wordt het aanmaken gewoon afgerond. Druk nogmaals op Ctrl-C om te stoppen
met wachten.

## Detectie {#detection}

Een geparkeerde of gekoppelde map is een Laravel Rust-site als de `Cargo.toml` ervan
`laravel-rust` onder `[dependencies]` noemt. Yerd labelt de site als **Laravel Rust** in
de desktop-app en als `laravel-rust` in de PHP-kolom van `yerd sites`, en serveert hem
nooit met PHP. Een nieuwe map in een geparkeerde directory wordt opgepikt zodra die
verschijnt; een gekoppelde site, of een geparkeerde site die Yerd al kent, wordt opnieuw herkend bij de
volgende sitewijziging, rescan of daemon-herstart.

Een hernoemde dependency (`framework = { package = "laravel-rust", ... }`) telt
ook. Een dependency die alleen via `[workspace.dependencies]` is gedeclareerd, wordt niet
herkend.

Selecteer in de desktop-app de site op de pagina **Sites**. De inspector toont het
framework als **Laravel Rust** en verbergt de instellingen die alleen voor PHP gelden. De kaart **Laravel Rust**
toont het adres waar Yerd naartoe doorstuurt, de schakelaar **Draaien met Yerd**, en een
waarschuwing als de app de proxy van Yerd nog niet vertrouwt (zie
[De proxy-headers van Yerd vertrouwen](#trusting-yerd-s-proxy-headers)).

<ThemedImage light="/images/laravel-rust-site-light.webp" dark="/images/laravel-rust-site-dark.webp" alt="De pagina Sites met storefront.test geselecteerd: de lijst labelt de site als Laravel Rust zonder PHP-versie, en de inspector toont Framework 'Laravel Rust, geserveerd door zijn eigen server', daarna een kaart Laravel Rust met het adres 127.0.0.1:8100, de schakelaar Draaien met Yerd aan, en een waarschuwing 'Proxy niet vertrouwd' met de trust_proxies-regel om te kopiëren" />

## De poort {#the-port}

Elke Laravel Rust-site krijgt een eigen loopback-poort uit het bereik `8100`-`8999`.
Yerd kiest een poort die vrij is en die geen andere Yerd-instelling (services, mail,
web-, DNS- of LAN-setuppoorten, of een lokaal proxydoel) gebruikt, slaat die op in zijn config en houdt hem vast: de
site krijgt na een herstart dezelfde poort. Elk verzoek aan de domeinen van de site,
via HTTP of HTTPS, wordt doorgestuurd naar `127.0.0.1:<port>` (of `[::1]:<port>` als
de app alleen op IPv6 luistert) met de `Host`-header
intact, `X-Forwarded-For`, `X-Forwarded-Host` en `X-Forwarded-Proto` toegevoegd, en
WebSocket-upgrades doorgegeven.

Bekijk de poort met:

```sh
yerd laravel-rust status my-app
```

## De app draaien {#running-the-app}

### Yerd draait hem voor je {#yerd-runs-it-for-you}

Je hoeft niets in te stellen. Als Yerd een Laravel Rust-site voor het eerst herkent, voegt het een
[siteproces](./site-processes) met de naam `laravel-rust` toe dat

```sh
[ -d node_modules ] || npm install && SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev
```

in de sitemap draait bij het eerste verzoek, zodat een verse clone eenmalig zijn `npm install`
krijgt en een geïnstalleerde meteen start. Yerd toont de laadpagina terwijl
de app bouwt en start, houdt hem draaiende zolang je de site gebruikt, en stopt hem
na 30 minuten inactiviteit (of na de globale idle-timeout als die langer is), omdat een
koude herstart een trage `cargo build` kan betekenen. Een idle-timeout per site, ingesteld op de
kaart **Processen** van de site, gaat boven beide.

Wil je de app liever zelf draaien, zet dit dan uit:

```sh
yerd laravel-rust off my-app
```

of zet **Draaien met Yerd** uit op de kaart **Laravel Rust** van de site in de desktop-app.
Yerd onthoudt de keuze: het proces wordt bij een rescan of
herstart niet opnieuw toegevoegd. Als je de site verwijdert (ontkoppelen, of de map ervan niet meer parkeren), vergeet Yerd de keuze, dus
als je de site opnieuw toevoegt, staat de server weer aan. `yerd laravel-rust on my-app`
zet hem weer aan.

### Zelf draaien {#run-it-yourself}

Zolang Yerd de app niet draait, tonen `yerd laravel-rust status` en de desktop-app
de opdracht om in de sitemap uit te voeren, met de poort van de site al ingevuld:

```sh
SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev
```

## De eerste build en rebuilds {#the-first-build-and-rebuilds}

Een koude `cargo build` kan enkele minuten duren, dus het beheerde proces `laravel-rust`
krijgt tot 20 minuten om op zijn poort te gaan luisteren, in plaats van de
gebruikelijke minuut. Open **Show output** op de laadpagina om de build live te
volgen. Terwijl de app compileert, of herstart nadat je een bestand hebt opgeslagen,
luistert er niets op de poort. Yerd toont in dat gat de zichzelf verversende laadpagina aan een
browser, en een `503` met `Retry-After` aan al het andere, in plaats van
een fout, en gaat door naar je pagina zodra de app terug is.

<ThemedImage light="/images/laravel-rust-loading-light.png" dark="/images/laravel-rust-loading-dark.png" alt="De laadpagina voor storefront.test: 'Starting processes 1:05', met Show output uitgeklapt tot een paneel met de uitvoer van de huidige run: de cargo build van de server die crates compileert, gelabeld [server], en de ready-regels van de Vite-devserver, gelabeld [vite]" />

Het uitvoerpaneel volgt de nieuwste regel zodra die binnenkomt, tenzij je omhoog scrolt om
iets te lezen. Het verschijnt alleen bij verzoeken van deze machine: een telefoon op je LAN
of een bezoeker van een gedeelde link ziet de laadpagina zonder paneel.

De laadpagina verschijnt ook als je de app zelf draait en hij niet
draait. Gaat hij nooit weg, bekijk dan de build-uitvoer:

```sh
yerd processes logs my-app laravel-rust
```

of **Logs** op de rij `laravel-rust` van de kaart **Processen** van de site.

## cargo en node {#cargo-and-node}

Het proces draait via je login-shell, zoals elk siteproces. De beheerde
`node` en `npm` van Yerd staan vooraan in `PATH`, daarna `~/.cargo/bin` (waar rustup
`cargo` installeert) als die bestaat, en daarna je login-`PATH`. Zo bouwt de app met
de toolchain van rustup, dezelfde die Yerd controleert bij het aanmaken van een app, ook als een
Rust van Homebrew of je distributie eerder in je login-`PATH` staat. Andere siteprocessen
houden `~/.cargo/bin` achteraan. Je kunt rustup installeren via de pagina
[Tools](./tooling) van de desktop-app.

## De proxy-headers van Yerd vertrouwen {#trusting-yerd-s-proxy-headers}

De app gelooft de `X-Forwarded-*`-headers alleen als hij de proxy
moet vertrouwen. Zonder dat bouwt hij `http://`-links op een HTTPS-site. Als
`src/app.rs` geen `trust_proxies`-aanroep heeft, tonen `yerd laravel-rust status` en de
desktop-app een waarschuwing met de regel die je aan je middleware-setup moet toevoegen:

```rust
middleware.trust_proxies(["127.0.0.1", "::1"]);
```

Yerd bewerkt nooit je broncode.

## APP_URL {#app-url}

Als de `.env` van de site een actieve regel `APP_URL=` heeft, houdt Yerd die gelijk met
het adres van de site: als Yerd de site voor het eerst herkent, je HTTPS aan- of uitzet,
het primaire domein wijzigt of **Draaien met Yerd** aanzet, wordt hij herschreven naar
`https://my-app.test` (of het huidige schema en domein). Een uitgecommentarieerde of ontbrekende `APP_URL` blijft ongemoeid.

## Goed om te weten {#good-to-know}

- Als je het proces `laravel-rust` hernoemt met `yerd processes edit`, wordt het een
  gewoon proces: het verliest de starttijd van 20 minuten en de schakelaar staat
  uit. `yerd laravel-rust on` weigert dan zolang dat proces op de poort van de
  site wacht; verwijder het of geef het weer de naam `laravel-rust`.
- Een proces dat je zelf `laravel-rust` hebt genoemd, wordt vervangen door `on` en verwijderd door
  `off`. Alleen de exacte opdracht die Yerd schrijft, krijgt de starttijd van 20 minuten.
- Route-regels (`yerd route add`) worden geweigerd op een Laravel Rust-site: de eigen server
  doet alle routing.
- Het proces `laravel-rust` wordt nooit naar een export van een [projectbestand](./project-file)
  geschreven, omdat de opdracht de poort van deze machine bevat.
- PHP-instellingen, Xdebug en Insights gelden niet voor Laravel Rust-sites.

## Zie ook {#see-also}

- [`yerd laravel-rust`](../reference/cli/laravel-rust) - de opdrachtreferentie.
- [Een nieuwe site aanmaken](./sites#create-a-new-site) - het dialoogvenster Nieuwe site.
- [Siteprocessen](./site-processes) - hoe processen op verzoek starten, wachten en stoppen.
- [Configuratiereferentie](../reference/configuration#laravel-rust) - de tabel `[laravel_rust]`.
