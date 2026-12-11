# Siteprocessen {#site-processes}

De meeste projecten hebben meer dan PHP nodig om in de browser te werken: een
Vite-devserver voor de frontend, een Horizon- of queue-worker voor jobs, misschien
een scheduler. Met siteprocessen draait Yerd die opdrachten voor je. Elk proces
hoort bij een site, start als je die site opent en stopt weer zodra je hem een
tijdje met rust hebt gelaten, zodat een project waar je niet aan werkt geen
geheugen of CPU kost.

Een [Laravel Rust](./laravel-rust)-site krijgt automatisch zijn serverproces,
`laravel-rust`, en een [Laravel Go](./laravel-go)-site krijgt `laravel-go`; die
hoef je hier niet toe te voegen.

```sh
yerd processes add acme-shop vite "npm run dev" --ready file:public/hot
yerd processes add acme-shop horizon "php artisan horizon"
```

Open `https://acme-shop.test` en Yerd start ze allebei, wacht tot ze klaar zijn
en serveert dan de pagina. Vijftien minuten na het laatste verzoek stopt het ze.

## Hoe het werkt {#how-it-works}

Elk proces heeft een **modus** die bepaalt wanneer het draait:

| Modus | Start | Stopt |
| --- | --- | --- |
| **Op verzoek** (de standaard) | Bij het eerste verzoek aan de site. | Nadat de site de inactiviteitstime-out lang niet is gebruikt (standaard 15 minuten). |
| **Altijd** | Als Yerd start. | Alleen als jij het stopt of Yerd stopt. Wordt nooit gestopt wegens inactiviteit. |
| **Handmatig** | Alleen als jij het start (`yerd processes start`, of de afspeelknop). | Als jij het stopt, of als Yerd stopt. |

En een **type** dat bepaalt waarop Yerd wacht:

- Een **daemon** (de standaard) is een langlopende opdracht zoals `npm run dev` of
  `php artisan horizon`. Die geldt als klaar zodra de gereedheidscontrole slaagt, en
  Yerd herstart hem als hij crasht. Een daemon die blijft crashen, wordt als
  mislukt gemarkeerd.
- Een **eenmalig** proces is een stap zoals `php artisan migrate --force`. Het moet
  eindigen met exitcode 0 voordat de site wordt geserveerd. Eenmalige processen
  gaan eerst, één voor één in de volgorde waarin je ze hebt toegevoegd, en de
  daemons starten daarna samen.

### Het eerste verzoek {#the-first-request}

Als een site op verzoek koud is, start het eerste laden van een pagina in de
browser de processen en toont het een laadpagina totdat ze klaar zijn. De pagina
pollt stil op de achtergrond en gaat vanzelf door naar je pagina, dus je hoeft
nergens op te klikken.

**Show output** op de pagina klapt een live weergave uit van wat de processen op
verzoek van de site sinds hun start hebben uitgevoerd (de laatste 200 regels van
elk, gelabeld met de procesnaam als er meerdere zijn). De weergave volgt de
nieuwste regel zodra die binnenkomt, tenzij je omhoog scrolt om iets te lezen. Het
paneel verschijnt alleen op deze machine: LAN-apparaten en bezoekers van een
deling zien nooit procesuitvoer.

<ThemedImage light="/images/site-process-loading-light.png" dark="/images/site-process-loading-dark.png" alt="De laadpagina voor acme-shop.test: het Yerd-logo in een draaiende ring, 'Starting acme-shop.test', een statuslabel 'Starting processes 0:04' en een sectie 'Why am I seeing this?' die uitlegt dat de processen van de site bij het eerste verzoek starten en stoppen bij inactiviteit" />

Verzoeken die geen pagina laden (`fetch()`-aanroepen, API-clients, formulierposts,
verzoeken voor assets), krijgen nooit de laadpagina. Yerd houdt ze vast totdat de
processen klaar zijn, maximaal de vasthoudtijd (standaard 30 seconden). Zijn ze
daarna nog aan het starten, dan krijgt het verzoek een `503` met een
`Retry-After`-header en de tekst `Site processes are starting, retry shortly.`

### Als een proces mislukt {#when-a-process-fails}

Als een eenmalig proces eindigt met een exitcode anders dan nul, of een daemon
stopt of nooit klaar wordt, toont de site in plaats daarvan een foutpagina. Die
noemt het proces, toont het einde van het log en biedt een knop **Try again** aan
zodra de afkoeltijd na een fout (standaard 10 seconden) voorbij is.

<ThemedImage light="/images/site-process-failed-light.png" dark="/images/site-process-failed-dark.png" alt="De foutpagina: 'acme-shop.test couldn't start', 'The vite process failed: vite exited (exit 1)', de laatste 11 regels van het vite-log, eindigend op 'Cannot find module @vitejs/plugin-vue', een knop 'Try again in 7s', de opdracht om het volledige log te tonen en uitleg over waarom de pagina wordt getoond" />

Het log zegt meestal wat er misging: een ontbrekende `npm install`, een poort die
al in gebruik is, een typfout in de opdracht. Los het op en probeer het opnieuw.

Bezoekers via een [deling](./sharing) of vanaf een ander apparaat op je
[netwerk](./localhost-access) zien in plaats daarvan een eenvoudige pagina "is
unavailable", zonder procesnaam, opdracht of log, zodat er niets over je machine
naar buiten gaat.

## Processen beheren in de desktop-app {#managing-processes-in-the-desktop-app}

Open **Sites**, selecteer de site en scrol in de inspector naar **Processen**.

<ThemedImage light="/images/site-processes-light.webp" dark="/images/site-processes-dark.webp" alt="De kaart Processen voor acme-shop.test met de site Actief: migrate (Eenmalig, Op verzoek, Gestopt met 0), vite (Daemon, Op verzoek, Actief, klaar bij bestand public/hot), horizon (Daemon, Op verzoek, Actief) en schedule (Daemon, Handmatig, Gestopt), elk met knoppen voor log, bewerken en verwijderen, plus Instellingen, Alles starten en Alles stoppen in de kop" />

- **Alles starten** en **Alles stoppen** in de kop starten of stoppen de hele site.
  Processen op verzoek starten en stoppen altijd samen, omdat de site ze allemaal
  nodig heeft om te serveren.
- **Herstarten** (de ronde pijl) herstart één draaiende daemon los van de rest,
  terwijl de andere blijven draaien. Handig voor Horizon of een queue-worker, die
  je code één keer laden en latere wijzigingen pas na een herstart zien.
- **Starten** en **Stoppen** op een rij verschijnen alleen bij processen met de
  modus Altijd of Handmatig, die los van de site draaien.
- **Logs**, **Bewerken** en **Verwijderen** staan op elke rij.

### Een proces toevoegen {#adding-a-process}

**Proces toevoegen** opent een dialoogvenster. **Beginnen met** vult een gangbare
opdracht in, die je daarna kunt aanpassen: Vite, Horizon, Queue-worker, Scheduler,
Reverb of Migraties. Een preset die de site al gebruikt, is grijs.

<ThemedImage light="/images/site-process-add-light.webp" dark="/images/site-process-add-dark.webp" alt="Het dialoogvenster Proces toevoegen met de preset Queue-worker gekozen: naam 'queue', type Daemon, opdracht 'php artisan queue:work', werkmap op de root van de site gelaten, Start ingesteld op Op verzoek, Klaar als 'Na een paar seconden nog actief', stopsignaal SIGTERM en een stopmarge van 70 seconden" />

| Veld | Betekenis |
| --- | --- |
| **Naam** | Kleine letters, cijfers, `-` en `_`, maximaal 32 tekens, uniek binnen de site. |
| **Daemon / Eenmalig** | Het type, zoals hierboven beschreven. |
| **Opdracht** | De opdrachtregel, uitgevoerd via je loginshell (zie [De omgeving](#the-environment)). |
| **Werkmap** | Relatief ten opzichte van de rootmap van de site. Laat leeg om de root te gebruiken. |
| **Start** | De modus: Op verzoek, Altijd of Handmatig. |
| **Klaar als** | Hoe een daemon aantoont dat hij klaar is (zie [Gereedheidscontroles](#readiness-checks)). |
| **Stopsignaal** | Wat Yerd stuurt om hem te stoppen: `SIGTERM`, `SIGINT` of `SIGQUIT`. |
| **Stopmarge** | Aantal seconden dat na het stopsignaal wordt gewacht voordat het proces wordt gekild. Leeg gebruikt de globale standaard. |

::: tip Queue-workers en Horizon
Horizon en `queue:work` vatten `SIGTERM` op als "maak de huidige job af en stop dan".
Horizon wacht daar maximaal de langste `timeout` van zijn supervisors op, standaard
60 seconden, dus de presets Horizon en Queue-worker stellen een stopmarge van 70
seconden in, in plaats van een job halverwege te killen. Een inactieve worker stopt
nog steeds meteen. Verhoog je de `timeout` van een queue, verhoog dan de stopmarge
mee.
:::

### Logs {#logs}

**Logs** op een rij toont de laatste 200 regels uitvoer van dat proces.
**Vernieuwen** laadt ze opnieuw.

<ThemedImage light="/images/site-process-logs-light.webp" dark="/images/site-process-logs-dark.webp" alt="Het dialoogvenster met de vite-logs, met de opstartbanner van Vite, de lokale URL, de APP_URL-regel van de Laravel-plugin en drie hot-module-reload-updates" />

Logs staan in de statusmap van Yerd onder `site-processes/<site>/<name>.log`. Als
een log de grootte voor logrotatie bereikt (standaard 10 MB), wordt het verplaatst
naar `<name>.log.1`, dat het vorige vervangt, en begint er een nieuw log.

### Site-instellingen {#site-settings}

**Instellingen** in de kop van de kaart bevat de twee waarden die een site kan overschrijven:

<ThemedImage light="/images/site-process-settings-light.webp" dark="/images/site-process-settings-dark.webp" alt="Het dialoogvenster Procesinstellingen: 'Stoppen na inactiviteit van (minuten)' met 15 (standaard), en 'Wekken via delingen en LAN' ingesteld op Standaard (aan)" />

- **Stoppen na inactiviteit van** is de inactiviteitstime-out van de site in
  minuten. Laat het leeg om de globale standaard te volgen.
- **Wekken via delingen en LAN** bepaalt of een verzoek via een deling of vanaf
  een ander apparaat gestopte processen mag starten. Staat het uit, dan worden
  die verzoeken geserveerd zonder iets te starten, dus start de processen zelf
  voordat je de site deelt.

### Globale standaarden {#global-defaults}

**Instellingen → Siteprocessen** stelt de standaarden in die elke site
gebruikt, tenzij die ze overschrijft. Elk veld toont de ingebouwde waarde totdat
je die wijzigt.

<ThemedImage light="/images/site-process-defaults-light.webp" dark="/images/site-process-defaults-dark.webp" alt="De kaart Siteprocessen in de Instellingen met elk veld op de standaardwaarde: inactiviteitstime-out 15 minuten, request vasthouden 30 s, afkoeltijd na fout 10 s, uitvoer-time-out 600 s, levenscontrole 3 s, stopmarge 10 s, logrotatie 10 MB, en Wekken via delingen en LAN aan" />

| Instelling | Standaard | Betekenis |
| --- | --- | --- |
| Inactiviteitstime-out | 15 min | Hoelang een site zonder verzoek kan voordat de processen op verzoek stoppen. |
| Request vasthouden | 30 s | Hoelang een verzoek dat geen pagina laadt, wacht tot processen zijn gestart voordat het een `503` krijgt. |
| Afkoeltijd na fout | 10 s | Hoelang een fout wordt getoond voordat het volgende verzoek het opnieuw probeert. |
| Uitvoer-time-out | 600 s | Hoelang één eenmalig proces mag duren voordat het als mislukt geldt. |
| Levenscontrole | 3 s | Hoelang een daemon zonder andere gereedheidscontrole moet blijven draaien om als klaar te gelden. |
| Stopmarge | 10 s | Aantal seconden tussen het stopsignaal en een geforceerde kill. |
| Logrotatie | 10 MB | De grootte waarbij een proceslog wordt geroteerd. |
| Wekken via delingen en LAN | Aan | Of verzoeken via delingen en LAN processen mogen starten. |

Wijzigingen gelden vanaf de volgende start of stop; draaiende processen worden niet herstart.

## Gereedheidscontroles {#readiness-checks}

Yerd serveert de site pas als elke daemon klaar is. Kies de controle die past bij
wat de opdracht doet:

| Controle | CLI | Klaar als |
| --- | --- | --- |
| Standaard | `--ready default` | Het proces draait na de levenscontrole (3 seconden) nog steeds. Prima voor workers zoals Horizon. |
| Poort | `--ready tcp:5173` | Iets accepteert verbindingen op die lokale poort. |
| Bestand | `--ready file:public/hot` | Het bestand bestaat, relatief ten opzichte van de werkmap. De Laravel Vite-plugin schrijft `public/hot` zodra de devserver draait, waardoor dit de beste controle voor Vite is. |
| Vertraging | `--ready delay:5` | Er zijn zoveel seconden verstreken en het proces draait nog steeds. |

## De omgeving {#the-environment}

Elke opdracht draait als jij, via je loginshell, dus hij ziet dezelfde `PATH` en
variabelen als een terminal. De eigen shims van Yerd voor `php`, `composer`, `node`,
`npm` en de andere [tools](./tooling) staan vooraan in `PATH`, dus `php artisan`
gebruikt de PHP-versie van de site en `npm` de [Node-versie](./node) van de site.
Instellingen voor de [uitgaande proxy](./corporate-networks) worden ook doorgegeven.

Elk proces draait in een eigen procesgroep. Stoppen stuurt het stopsignaal naar
de hele groep, wacht de stopmarge af en killt dan wat er nog over is, zodat
childprocessen zoals esbuild niet blijven hangen.

## Processen delen met je team {#sharing-processes-with-your-team}

De [`.yerd.toml`](./project-file) van een project kan zijn processen vastleggen,
zodat `yerd init` ze voor iedereen instelt:

```toml
idle_timeout = 30

[[processes]]
name = "migrate"
command = "php artisan migrate --force"
kind = "run"

[[processes]]
name = "vite"
command = "npm run dev"
ready = { file = "public/hot" }

[[processes]]
name = "horizon"
command = "php artisan horizon"
```

Omdat dit opdrachten zijn die Yerd op jouw machine gaat draaien, toont `yerd init`
ze allemaal volledig en vraagt het om bevestiging voordat het ze importeert. De
desktop-app vraagt het op dezelfde manier. Yerd onthoudt precies wat je hebt
goedgekeurd; als de processen in het bestand later veranderen, vraagt het opnieuw.
Weiger je, of draai je `yerd init` zonder terminal, dan wordt de rest van het
bestand toegepast en worden de processen met een waarschuwing overgeslagen. Zie
de [referentie voor het projectbestand](../reference/project-file#processes) voor
elke sleutel.

## Vanaf de opdrachtregel {#from-the-command-line}

Alles hierboven is beschikbaar via [`yerd processes`](../reference/cli/processes):

```sh
yerd processes list                       # every site's processes and state
yerd processes start acme-shop            # warm the site up now
yerd processes restart acme-shop horizon  # pick up code changes
yerd processes logs acme-shop vite -n 50  # last 50 lines
yerd processes settings acme-shop --idle-timeout 60
yerd processes defaults --idle-minutes 30
```
