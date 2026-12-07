# Codedekking {#code-coverage}

Yerd levert [**pcov**](https://github.com/krakjoe/pcov), een snelle driver voor
regeldekking, mee met elke PHP-versie die het installeert. Zo kun je je testsuite
met codedekking draaien (PHPUnit, Pest, `artisan test --coverage`) zonder zelf
een extensie te installeren of te configureren.

De makkelijkste ingang is het subcommando **`yerd coverage`**: het draait je
**standaard**-PHP-versie met pcov ingeschakeld en geeft alles na het subcommando
`coverage` direct door aan PHP. Het is hetzelfde dekkingsmechanisme als de
`phpcover`-shim, maar je vindt het via `yerd --help` zonder dat de shim-map op je
`PATH` hoeft te staan.

Onder de motorkap loopt codedekking via aparte **cover-shims**: `phpcover` voor
je standaard-PHP-versie en `php<version>cover` (bijvoorbeeld `php8.4cover`) voor
een specifieke versie. Ze staan in dezelfde map `{data}/bin` als de gewone
`php`-shim. `yerd coverage` gebruikt hetzelfde mechanisme als `phpcover`
(standaard-PHP + pcov); gebruik een `php<version>cover`-shim als je de dekking
op een specifieke versie wilt vastzetten.

::: info Geen overhead tenzij je erom vraagt
De gewone `php`- en `php<version>`-shims laden pcov niet uit zichzelf, dus
normale CLI-scripts en je `.test`-sites draaien zonder dekkingsinstrumentatie.
pcov wordt geladen als je een `…cover`-shim aanroept, of als de omgeving
[`YERD_COVER=1`](#enabling-coverage-with-yerd-cover) bevat. Die shims exporteren
die variabele zodat geneste PHP-runs hun dekking houden, en je kunt hem ook zelf
zetten. Hoe dan ook is dekking opt-in: niets laadt pcov tenzij iets erom vroeg.
:::

## Tests draaien met codedekking {#running-tests-with-coverage}

Gebruik `yerd coverage` (of een cover-shim) overal waar je normaal `php` zou
gebruiken:

```sh
# Default PHP version, via the subcommand - args pass straight through to PHP
yerd coverage artisan test --coverage
yerd coverage vendor/bin/phpunit --coverage-text

# The same coverage mechanism, via the shim
phpcover artisan test --coverage

# Pin coverage to a specific PHP version with a versioned shim
php8.4cover vendor/bin/pest --coverage
```

::: tip `yerd coverage` geeft alles door
Alles na het subcommando `coverage` gaat ongewijzigd naar PHP, dus flags als
`--coverage` horen bij je testrunner, niet bij `yerd`. Twee kleine uitzonderingen:
een `yerd coverage --help` vooraan toont de eigen help van `yerd` voor het
commando (zet `--help` na je script om het door te geven, bijv.
`yerd coverage artisan --help`), en de globale flag `--json` heeft hier geen
effect: net als elke andere flag gaat hij naar PHP in plaats van een
JSON-antwoord op te leveren.
:::

Elke cover-shim laat `PHPRC` wijzen naar een kopie van Yerds CLI-ini met pcov
ingeschakeld en geeft daarna de controle aan je script. Omdat `PHPRC` een
omgevingsvariabele is en geen CLI-flag, erft elk PHP-proces dat je script
**via het absolute pad van de interpreter** start hem ook. Dat is de
`PHP_BINARY`-stijl die Symfony's `Process`, paratest en de onderliggende
PHPUnit/Pest-run van `artisan test` gebruiken, dus die zien de dekkingsdriver
ook, niet alleen het `artisan`-proces bovenaan.

Een kindproces dat `php` juist via je `PATH` opzoekt (een
`#!/usr/bin/env php`-shebang, phpunit-watcher, een `Process` dat een kale `php`
krijgt) komt opnieuw binnen via Yerds eigen `php`-shim. Die zet zijn eigen
`PHPRC` en zou de dekkingsdriver onderweg anders kwijtraken. Daarvoor exporteren
de cover-shims ook `YERD_COVER=1`, wat hieronder wordt beschreven.

::: tip Zet de shim-map op je PATH
De cover-shims staan in dezelfde map `{data}/bin` als `php` (Yerd toont het
exacte pad). Staat die eenmaal op je `PATH`, dan zijn `phpcover` en
`php<version>cover` overal beschikbaar, naast de versie-shims uit
[PHP-versies](./php-versions).
:::

## Codedekking inschakelen met `YERD_COVER` {#enabling-coverage-with-yerd-cover}

`yerd coverage` en de shims `phpcover` / `php<version>cover` zetten
`YERD_COVER=1` in de omgeving van het PHP-proces dat ze uitvoeren, en elk proces
dat daaruit voortkomt erft die variabele. De gewone `php`- en `php<version>`-shims
lezen hem: bevat de omgeving precies `1`, dan laadt de shim pcov voor de
PHP-versie die **hij zelf** bepaalt, in plaats van de schone ini per versie die
hij normaal gebruikt. Dekking overleeft zo een omweg via `PATH`, en een kindproces
op een andere PHP-versie krijgt de pcov-build van die versie.

Je kunt hem ook zelf zetten. Dat is de oplossing voor testrunners die hun eigen
PHP-processen starten in plaats van onder een cover-shim te worden gestart:

```sh
# Pest / PHPUnit watch mode - the watcher spawns the php runs itself
YERD_COVER=1 vendor/bin/phpunit-watcher watch

# Or turn it on for a whole shell session
export YERD_COVER=1
```

::: warning Precies `1`, niets anders
Alleen de letterlijke waarde `1` schakelt dekking in. Niet gezet, leeg, `0`,
`true` of elke andere waarde betekent uit, zodat een vergeten `YERD_COVER` niet
ongemerkt alles wat je draait kan instrumenteren.
:::

Twee beperkingen om te kennen:

- **Het geldt voor de shims `php` en `php<version>`.** De shims `wp`, `composer`
  en `laravel` en `yerd exec` laten `PHPRC` altijd naar de schone ini per versie
  wijzen, dus die pakken `YERD_COVER` niet op. Een `composer`-run binnen een
  cover-shim draait daarom zonder dekking, al respecteert elke `php` die hij via
  je `PATH` start nog steeds de geërfde `YERD_COVER`.
- **Het laat je commando nooit mislukken.** Is pcov niet beschikbaar voor de
  versie die de shim bepaalt (een [legacy-versie](./php-versions#legacy-php-versions),
  of een build die nog niet is opgehaald), dan toont de shim een melding van één
  regel op stderr en draait je commando gewoon, zonder dekking.

## Automatisch, per versie {#automatic-per-version}

Je hoeft niets te installeren of in te schakelen. Telkens als je een PHP-versie
installeert, haalt Yerd op de achtergrond de bijbehorende pcov-build op en maakt
de cover-shim (opnieuw) aan. De extensie wordt gedownload van de releases van
[`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext), met SHA-256
geverifieerd en naast je PHP-installaties opgeslagen in
`{data}/php-ext/php-<version>/pcov.so`. Omdat hij naast de installatie staat,
verwijdert een **patch**-update van PHP hem nooit.

- **`phpcover`** volgt altijd je [globale standaard](./php-versions#the-global-default)-versie,
  bepaald tijdens het uitvoeren: wijzig de standaard met `yerd use` en
  `phpcover` volgt.
- **`php<version>cover`** wordt voor elke geïnstalleerde versie aangemaakt en
  verwijderd als je die versie verwijdert.

::: info Vereist een bijpassende gepubliceerde build
Net als de [`yerd-dump`-extensie](./laravel-dumps#the-php-extension) is pcov
ABI-specifiek: één build per PHP-minorversie, per OS, per architectuur. Is er nog
geen build gepubliceerd voor jouw exacte PHP-versie en platform, dan meldt de
cover-shim dat pcov voor die versie niet is geïnstalleerd, in plaats van zonder
dekking te draaien. Het ophalen gebeurt op basis van best effort en blokkeert
nooit een PHP-installatie.
:::

::: warning Geen codedekking op legacy-PHP
pcov wordt niet gebouwd voor [legacy-versies](./php-versions#legacy-php-versions)
(7.4 / 8.0 / 8.1, PHP < 8.2). `phpcover`, `php7.4cover` / `php8.0cover` /
`php8.1cover` en `yerd coverage` geven op een legacy-versie allemaal een
**foutmelding** in plaats van te draaien.
:::

::: warning Alleen Unix
Cover-shims worden alleen op macOS en Linux aangemaakt. Op andere platforms
worden ze niet gegenereerd.
:::

## Hoe het werkt {#how-it-works}

De `yerd`-binary is een **multi-call**-binary: voordat hij CLI-argumenten
verwerkt, kijkt hij onder welke naam hij is aangeroepen. De items `phpcover` en
`php<version>cover` in `{data}/bin` zijn symlinks naar `yerd` zelf. Ziet `yerd`
een van die namen, dan bepaalt hij de juiste PHP-CLI-binary plus de `pcov.so` van
die versie, schrijft een kopie van Yerds CLI-ini met de pcov-directives
`extension`/`pcov.enabled` toegevoegd, en start PHP via `exec` met `PHPRC`
wijzend naar die kopie. Onder elke andere naam valt hij terug op de normale CLI,
dus de schone `php`/`php<version>`-shims blijven ongemoeid.

`yerd coverage` bereikt **hetzelfde** codepad van de andere kant: in plaats van
te kijken naar de aangeroepen naam geeft het subcommando zijn doorgegeven
argumenten aan dezelfde cover-shim-logica voor de standaardversie. De twee
ingangen, subcommando en shim, delen dus één implementatie.

## Zie ook {#see-also}

- [PHP-versies](./php-versions) - versies installeren en de `php`/`php<version>`-shims.
- [Insights](./laravel-dumps) - gebruikt de andere extensie uit `yerd-php-ext`.
- [Debuggen met Xdebug](./xdebug#code-coverage-with-xdebug) - branch- en path-coverage met `XDEBUG_MODE=coverage phpdebug`.
