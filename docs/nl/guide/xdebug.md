# Debuggen met Xdebug {#debugging-with-xdebug}

Yerd levert [**Xdebug**](https://xdebug.org) 3.5 mee voor PHP 8.2-8.5, zodat je
je `.test`-sites stap voor stap kunt debuggen, trage requests kunt profileren of
een CLI-commando kunt debuggen zonder zelf een extensie te bouwen of te
registreren. Het is een **schakelaar per versie**: zet hem aan voor de PHP-versie
die je debugt, en elke andere versie blijft op volle snelheid draaien.

::: info Geen overhead zolang het uit staat
Staat Xdebug voor een versie uit, dan laadt Yerd het helemaal niet: de
PHP-FPM-pool van die versie start precies zoals zonder Xdebug-ondersteuning.
Gewone `php`, `composer` en `laravel` laden het ook nooit. Xdebug wordt alleen
geladen waar jij erom hebt gevraagd.
:::

## Inschakelen {#turning-it-on}

### In de desktop-app {#in-the-desktop-app}

Open de pagina **PHP**, kies een versie in de lijst en zet de schakelaar om in de
sectie **Xdebug** van de inspector. De schakelaar werkt meteen: de eerste keer
downloadt Yerd Xdebug voor die versie, controleert of het laadt en herstart de
pool van die versie ermee. De lijst toont daarna **Xdebug aan** bij de versie.

<ThemedImage light="/images/xdebug-settings-light.webp" dark="/images/xdebug-settings-dark.webp" alt="De pagina PHP met PHP 8.4 geselecteerd en gescrold naar de sectie Xdebug: de schakelaar aan, de modi Stapsgewijs debuggen en Ontwikkelhulpen geselecteerd, de startoptie Alleen met een trigger met een knop Toepassen, en de hint over de IDE-poort; de lijst toont Xdebug aan bij 8.4" />

In dezelfde sectie kies je de [modi](#modes) en of Xdebug start **bij elk
request** of alleen **met een trigger**. Die wijzigingen worden klaargezet: pas
ze aan en druk op **Toepassen**. Toepassen slaat alleen op wat je hebt gewijzigd
en laat de schakelaar zoals hij is, dus je kunt de modi van een versie instellen
terwijl Xdebug uit staat. Heb je nog niet-toegepaste wijzigingen als je de
schakelaar **aan** zet, dan worden die meteen mee opgeslagen, zonder
**Toepassen**. Zet je hem **uit**, dan blijven ze klaargezet.

De eerste keer dat je een versie aanzet, kunnen de download en de laadcontrole
even duren. Is dat na 90 seconden niet klaar, dan geeft Yerd het op, meldt dat
er een time-out is opgetreden en wijzigt niets; controleer je verbinding en
probeer het opnieuw.

### Vanaf de opdrachtregel {#from-the-command-line}

```sh
yerd xdebug on          # your default PHP version
yerd xdebug on 8.4      # a specific version
yerd xdebug status      # which versions have it on
yerd xdebug off 8.4     # back to full speed
```

Alleen de pool van die versie herstart. Sites op andere versies blijven
ongemoeid. Zie de [`yerd xdebug`-referentie](../reference/cli/xdebug) voor elke
flag.

AI-agents die via [`yerd mcp`](./ai-agents) verbonden zijn, kunnen hetzelfde met
de tool `set_xdebug`. Het argument `enabled` is optioneel: laat het weg om alleen
de modi of de start te wijzigen en Xdebug aan of uit te laten zoals het is.

## Wat Yerd instelt {#what-yerd-sets-up}

Standaard krijg je met Xdebug aan:

| Instelling | Waarde | Waarom |
| --- | --- | --- |
| Modus | `debug` | Stapsgewijs debuggen. |
| Start | elk request (`xdebug.start_with_request = yes`) | Je IDE krijgt een verbinding zodra je een pagina laadt. |
| IDE-adres | `127.0.0.1:9003` | De standaardpoort van Xdebug 3 op je eigen machine. |
| Logging | stil (`xdebug.log_level = 0`) | Geen melding "Could not connect to debugging client" bij elk request als je IDE niet luistert. |
| JIT | uitgeschakeld (`opcache.jit = disable`) | Xdebug en de OPcache-JIT kunnen niet samen draaien. OPcache zelf blijft aan. |

Je hoeft je IDE dus alleen nog te laten luisteren op poort 9003 (of op je eigen
`xdebug.client_port`, als je die [overschrijft](#changing-the-port-and-other-settings)).

::: tip Zet het uit als je klaar bent
Ook als niemand luistert, vertraagt Xdebug elk request waarin het is geladen.
Zet het uit als je klaar bent met debuggen, of schakel over naar
[triggermodus](#trigger-mode) zodat het alleen start als jij erom vraagt.
:::

## Je IDE instellen {#setting-up-your-ide}

Je sites worden rechtstreeks vanuit je projectmappen geserveerd, dus de
bestandspaden zijn voor Xdebug en je editor hetzelfde en zijn **geen
padkoppelingen nodig**.

### VS Code {#vs-code}

Installeer de extensie [PHP Debug](https://marketplace.visualstudio.com/items?itemName=xdebug.php-debug)
en voeg een `.vscode/launch.json` toe aan je project:

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "name": "Listen for Xdebug",
      "type": "php",
      "request": "launch",
      "port": 9003
    }
  ]
}
```

Start **Listen for Xdebug** vanuit het paneel Run and Debug, zet een breakpoint
en laad de pagina in je browser.

### PhpStorm {#phpstorm}

1. Controleer in **Settings → PHP → Debug** dat de Xdebug-**Debug port** `9003`
   bevat (de standaard is `9000,9003`).
2. Klik in de werkbalk op **Start Listening for PHP Debug Connections**.
3. Zet een breakpoint en laad de pagina. De eerste keer vraagt PhpStorm je de
   inkomende verbinding van je site te accepteren; accepteer die en PhpStorm
   maakt een serveritem aan voor die `.test`-host.

::: info Project geopend via een symlink?
Heb je het project in je editor geopend via een ander pad dan het pad dat Yerd
serveert (bijvoorbeeld via een symlink), dan meldt Xdebug het echte pad en komen
de breakpoints niet overeen. Open de echte map, of voeg een padkoppeling toe.
:::

## Triggermodus {#trigger-mode}

Starten bij elk request is de makkelijkste manier om te beginnen, maar dan
probeert elke paginalading (inclusief assets die PHP serveert en
`fetch`-aanroepen op de achtergrond) een sessie te starten. **Triggermodus**
start er alleen een als het request erom vraagt:

```sh
yerd xdebug on 8.4 --trigger
```

of kies de triggeroptie in de Xdebug-sectie van de desktop-app en druk op
**Toepassen**.

De trigger is een cookie, een queryparameter of een POST-parameter, en welke
werkt hangt af van de modus:

- **`XDEBUG_TRIGGER`** start elke modus: debuggen, profileren en tracen. Voeg
  `?XDEBUG_TRIGGER=1` toe aan een URL, of zet het als cookie.
- **`XDEBUG_SESSION`** start alleen **stapsgewijs debuggen**. Het levert geen
  profiel of trace op.

De makkelijkste manier om een trigger te zetten is een Xdebug-helperextensie voor
je browser (zoek in de extensiewinkel van je browser naar "Xdebug helper"): klik
op het icoon, kies **Debug** (of **Profile** / **Trace**) en herlaad. Ga terug
naar starten bij elk request met `yerd xdebug on 8.4 --always`.

## Modi {#modes}

Xdebug doet meer dan stapsgewijs debuggen. Kies elke combinatie met `--mode` (of
met de selectievakjes in de desktop-app):

| Modus | Wat het doet |
| --- | --- |
| `debug` | Stapsgewijs debuggen met je IDE (de standaard). |
| `develop` | Ontwikkelhulpen: rijkere `var_dump()`-uitvoer en stacktraces bij fouten. |
| `coverage` | Codedekking, inclusief branch- en path-coverage. |
| `profile` | Schrijft per request een cachegrind-profiel. |
| `trace` | Schrijft per request een functietrace. |
| `gcstats` | Statistieken over garbage collection, automatisch verzameld vanaf het begin van elk request. Dat automatische verzamelen gebeurt alleen als elk request een sessie start, nooit via een trigger, dus Yerd zet Xdebug niet aan met `gcstats` en triggermodus samen. (Roep je `xdebug_start_gcstats()` aan vanuit je eigen code, dan start het verzamelen expliciet, ongeacht de startinstelling.) Xdebug uitzetten mag altijd, ook als die combinatie is opgeslagen. |

```sh
yerd xdebug on 8.4 --mode debug,develop
```

Er is minstens één modus nodig. Gebruik `yerd xdebug off` om Xdebug uit te
zetten (`off` is geen modus). Je keuze wordt onthouden, dus `yerd xdebug off`
gevolgd door `yerd xdebug on` brengt dezelfde modi en start terug.

::: warning Profileren en tracen zijn zwaar
`profile` en `trace` schrijven een bestand voor **elk** request waarop ze
draaien, en vertragen die requests flink. Combineer ze met `--trigger` zodat je
alleen de requests profileert die je zelf kiest.
:::

### Uitvoer van profielen en traces {#profile-and-trace-output}

Is `profile`, `trace` of `gcstats` geselecteerd, dan laat Yerd
`xdebug.output_dir` wijzen naar een map `xdebug` in zijn datamap en maakt die
voor je aan:

| OS | Uitvoermap |
| --- | --- |
| macOS | `~/Library/Application Support/io.yerd.Yerd/xdebug` |
| Linux | `~/.local/share/yerd/xdebug` (of `$XDG_DATA_HOME/yerd/xdebug`) |

Profielen heten `cachegrind.out.<pid>` en openen in KCachegrind, QCachegrind of
de profielviewer van PhpStorm. De map wordt niet voor je opgeruimd, dus
verwijder oude bestanden als je klaar bent. Wil je ergens anders naartoe
schrijven, overschrijf dan de map (zie de volgende sectie).

Kan Yerd die map niet aanmaken terwijl Xdebug met een van die modi aan staat
(bijvoorbeeld omdat er al een bestand op dat pad staat), dan mislukt het request
met een fout die de map noemt en zegt wat je moet oplossen, en wordt er niets
opgeslagen. Herstel het pad en stuur hetzelfde request opnieuw: Yerd maakt de
map dan aan, ook al zijn de instellingen zelf niet gewijzigd.

## De poort en andere instellingen wijzigen {#changing-the-port-and-other-settings}

De standaardwaarden passen bij een lokale IDE, maar je kunt ze per versie
overschrijven met [`yerd php ini`](../reference/cli/php#custom-ini-directives).
Bijvoorbeeld om een oudere IDE-setup te houden die op de poort van Xdebug 2
luistert:

```sh
yerd php ini set 8.4 xdebug.client_port 9000
```

Je eigen `xdebug.client_host`, `xdebug.client_port`, `xdebug.log_level`,
`xdebug.output_dir`, `xdebug.idekey` en andere `xdebug.*`-directives gaan voor
de waarden van Yerd. Drie instellingen horen bij de schakelaar en kun je alleen
daarmee wijzigen: `xdebug.mode` en `xdebug.start_with_request` (gebruik `--mode`
en `--trigger` / `--always`), en `opcache.jit`, dat uitgeschakeld blijft zolang
Xdebug aan staat. Een directive die je met een van die namen zet, wordt voor de
pool van die versie genegeerd totdat je Xdebug uitzet.

Zolang Xdebug aan staat, negeert de pool van een versie ook `XDEBUG_MODE`,
`XDEBUG_CONFIG` en de triggervariabelen (zoals `XDEBUG_SESSION`) in de omgeving
van de daemon, zodat een shellvariabele de instellingen van de schakelaar niet
ongemerkt kan wijzigen. Gebruik `yerd php ini` voor alles wat je anders in
`XDEBUG_CONFIG` zou zetten.

## CLI-commando's debuggen met `phpdebug` {#debugging-cli-commands-with-phpdebug}

De webschakelaar geldt alleen voor je sites. Om een artisan-commando, een
handmatig gestarte queuejob of één test te debuggen, draai je die via een
**debug-shim**:

```sh
phpdebug artisan migrate:fresh --seed
php8.4debug vendor/bin/phpunit --filter InvoiceTest
```

- **`phpdebug`** draait je [standaard](./php-versions#the-global-default)-PHP-versie
  met Xdebug geladen.
- **`php<version>debug`** (bijvoorbeeld `php8.4debug`) zet een versie vast. Er is
  er één voor elke geïnstalleerde versie waarvoor Xdebug op jouw platform is
  gepubliceerd, dus legacy-versies en Intel-Macs krijgen er geen.

Yerd beheert alleen een debug-alias die een link is naar een `yerd`-wrapperbinary,
inclusief een oudere kopie die is achtergebleven toen de app verhuisde. Staat er
al iets anders op `{data}/bin/phpdebug` (of op een debug-alias met versie),
zoals een link naar een ander programma of een verweesde link naar een ander
ontbrekend doel, dan laat Yerd het staan en logt een waarschuwing in plaats van
het te vervangen. Hernoem of verwijder dat bestand en herstart Yerd om de debug-shim te krijgen.

Ze staan in `{data}/bin` naast de shims `php` en `phpcover`, dus zodra die map op
je `PATH` staat, werken ze overal. Ze gebruiken dezelfde standaardwaarden als de
webschakelaar en nemen je `yerd php ini`-directives per versie over, of de
webschakelaar van die versie nu aan staat of niet. Je `xdebug.*`-directives
overschrijven de standaardwaarden van de shim, maar onder een debug-shim blijft
de OPcache-JIT altijd uitgeschakeld.

Een debug-shim heeft de Xdebug-download van die versie nodig. Is die er nog niet,
dan vraagt de shim je om eenmalig `yerd xdebug on <version>` uit te voeren. Dat
schakelt ook debuggen voor je sites in; wil je alleen de CLI, voer dan direct
daarna `yerd xdebug off <version>` uit. De download blijft bewaard.

::: info Updates volgen de webschakelaar
Zolang de webschakelaar van een versie aan staat, vergelijkt Yerd bij elke start
van de daemon de `xdebug.so` met de nieuwste release en werkt hem zo nodig bij.
Een versie die je alleen via `phpdebug` gebruikt, houdt de kopie die al is
gedownload; zet de schakelaar één keer aan om die te verversen.
:::

Alleen het eigen proces van de shim (en PHP-processen die het via een absoluut
pad start, zoals de kindprocessen van PHPUnit) laden Xdebug. Een kindproces dat
`php` via je `PATH` draait, krijgt de gewone `php`-shim, zonder Xdebug.

### Codedekking met Xdebug {#code-coverage-with-xdebug}

Yerd levert ook pcov mee, de snellere manier om regeldekking te krijgen: zie
[Codedekking](./code-coverage) en `phpcover`. Gebruik de dekking van Xdebug als je
**branch- of path-coverage** nodig hebt, wat pcov niet doet. De eigen variabele
`XDEBUG_MODE` van Xdebug zet de debug-shim voor één run om van debuggen naar
codedekking:

```sh
XDEBUG_MODE=coverage phpdebug vendor/bin/phpunit --coverage-text
XDEBUG_MODE=coverage phpdebug vendor/bin/phpunit --path-coverage --coverage-html coverage
```

| | `phpcover` (pcov) | `XDEBUG_MODE=coverage phpdebug` |
| --- | --- | --- |
| Regeldekking | ja | ja |
| Branch-/path-coverage | nee | ja |
| Snelheid | snel | merkbaar trager |
| Download | automatisch bij elke PHP-installatie | bij de eerste `yerd xdebug on <version>` |

## Waar het beschikbaar is {#where-it-s-available}

Xdebug is gebouwd voor **PHP 8.2, 8.3, 8.4 en 8.5** op:

- **macOS** op Apple Silicon
- **Linux** op x86_64 en aarch64

Het is niet beschikbaar voor [legacy-PHP](./php-versions#legacy-php-versions)
(7.4, 8.0, 8.1) of op Intel-Macs. Die versies staan als **niet beschikbaar** in
`yerd xdebug status` en de desktop-app, en `yerd xdebug on` legt uit waarom. De
`.so` wordt gedownload van de releases van
[`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext), met SHA-256
geverifieerd en opgeslagen in `{data}/php-ext/php-<version>/xdebug.so`. Als je
een PHP-versie verwijdert, worden de kopie en de Xdebug-instellingen ervan ook
verwijderd.

## Problemen oplossen {#troubleshooting}

**Het breakpoint wordt nooit geraakt.**

- Controleer of je IDE echt luistert op de poort van Xdebug: standaard **9003**,
  of de `xdebug.client_port` die je voor die versie hebt ingesteld.
  `lsof -nP -iTCP:9003 -sTCP:LISTEN` (met jouw poort in plaats van 9003) hoort je
  editor te tonen. Houdt een ander programma de poort bezet, stop dat dan of
  [verplaats Xdebug naar een andere poort](#changing-the-port-and-other-settings).
- Controleer of Xdebug aan staat voor de versie die de site gebruikt:
  `yerd xdebug status`, en `yerd sites` voor de PHP-versie van de site.
- Zorg in [triggermodus](#trigger-mode) dat de helperextensie op **Debug** staat
  en herlaad de pagina.
- Xdebug maakt vanuit PHP verbinding met je IDE via `127.0.0.1`, dus een
  firewall zit zelden in de weg. Draait je IDE ergens anders (een VM, een
  container, een externe machine), zet `xdebug.client_host` dan met
  `yerd php ini set` op dat adres en sta inkomende verbindingen op die poort
  (9003, tenzij je `xdebug.client_port` hebt gewijzigd) toe in de firewall van
  die machine.
- Wil je zien wat Xdebug doet, laat zijn log dan naar een schrijfbaar bestand
  wijzen en verhoog het logniveau even, en lees dat bestand na het laden van de
  pagina: `yerd php ini set 8.4 xdebug.log /tmp/xdebug.log` en
  `yerd php ini set 8.4 xdebug.log_level 7`. Alleen het niveau zetten schrijft
  niets, want Xdebug heeft standaard geen logbestand. Voer daarna voor beide
  `unset` uit.

**Composer of een tool laat Xdebug vallen onder `phpdebug`.** Composer, PHPStan,
Psalm en andere tools gebruiken [`composer/xdebug-handler`](https://github.com/composer/xdebug-handler),
dat het proces zonder Xdebug herstart om het snel te houden. Wil je er een
debuggen, zet dan de opt-outvariabele van die tool, bijv.
`COMPOSER_ALLOW_XDEBUG=1 phpdebug path/to/composer.phar install` voor Composer
(andere tools documenteren hun eigen `<TOOL>_ALLOW_XDEBUG`-variabele of -flag). De
gewone `composer`-shim laadt Xdebug nooit, dus normale Composer-runs merken er
niets van.

**"er is een handmatig geregistreerde Xdebug … geladen".** Je hebt je eigen
`xdebug.so` geregistreerd met `yerd php ext add` voordat Xdebug was ingebouwd.
Twee kopieën laden maakt PHP stuk, dus Yerd weigert. Verwijder die van jou en
gebruik de meegeleverde:

```sh
yerd php ext list                  # find the name, e.g. xdebug
yerd php ext remove 8.4 xdebug
yerd xdebug on 8.4
```

Had je ook `xdebug.mode` gezet met `yerd php ini`, dan kun je dat ook verwijderen
(`yerd php ini unset 8.4 xdebug.mode`): de schakelaar zet het nu.

**"Xdebug is niet gebouwd voor PHP … op …".** Die versie of jouw platform valt
niet onder de [ondersteunde combinaties](#where-it-s-available). Gebruik een
ondersteunde versie voor de site die je debugt.

**"kan Xdebug voor PHP … niet downloaden".** De eerste `on` moet de extensie
downloaden. Controleer je verbinding, of je [uitgaande proxy](./corporate-networks)
als je daarachter zit, en probeer het opnieuw. Mislukt de download, dan wordt er
niets opgeslagen.

**Xdebug aanzetten geeft een time-out.** De download en de laadcontrole hebben 90
seconden. Lukt dat niet, dan stopt Yerd met een `xdebug_unavailable`-fout die
een time-out meldt, en verandert er niets: Xdebug blijft zoals het was. Een
trage of vastgelopen verbinding is meestal de oorzaak; probeer het opnieuw.

**De pagina is traag, ook zonder open IDE.** Dat is Xdebug dat bij elk request
een sessie start. Zet het uit, of schakel over naar [triggermodus](#trigger-mode).

## Gerelateerd {#related}

- [`yerd xdebug`-referentie](../reference/cli/xdebug) - elk commando, elke flag en elke fout.
- [PHP-versies](./php-versions) - instellingen per versie, eigen extensies en ini-directives.
- [Codedekking](./code-coverage) - pcov en de `phpcover`-shims.
- [Configuratiereferentie](../reference/configuration#php) - hoe `[php.xdebug]` wordt opgeslagen.
