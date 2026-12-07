# Coverage {#coverage}

`yerd coverage` draait je **standaard** PHP-versie met de meegeleverde
[pcov](../../guide/code-coverage)-driver voor regelcoverage ingeschakeld, en geeft
alles na het subcommando `coverage` letterlijk door aan PHP. Het is de vindbare
voordeur naar de `phpcover`-shim: hetzelfde coveragemechanisme, maar bereikbaar
vanuit `yerd --help` zonder dat de shim-map op je `PATH` staat.

Net als `elevate`/`path` hoort er **geen** IPC-request bij: het `exec`t PHP
direct in je terminal (en neemt je stdin/stdout/stderr, argumenten en
exitcode over) in plaats van de daemon iets te laten doen. (Een poging om het
via IPC te laten lopen is een expliciete gebruiksfout.)

```sh
yerd coverage [ARGS...]
```

| Commando | Beschrijving |
| --- | --- |
| `yerd coverage [ARGS...]` | Draai de standaard PHP-versie met pcov ingeschakeld en geef `ARGS` door aan PHP. |

```sh
yerd coverage artisan test --coverage         # Laravel / Pest / PHPUnit
yerd coverage vendor/bin/phpunit --coverage-text
yerd coverage -r 'var_dump(extension_loaded("pcov"));'   # prints bool(true)
```

De exitcode van het proces is die van PHP zelf, dus in CI werkt `yerd coverage` precies
zoals de interpreter die het omhult.

::: tip Heb je liever de coveragedriver van Xdebug?
pcov doet alleen regelcoverage. Voor pad- en branchcoverage draai je je suite onder de
Xdebug-debugshim met `XDEBUG_MODE=coverage phpdebug vendor/bin/phpunit
--path-coverage`. Dat is trager dan pcov; zie
[Debuggen met Xdebug](../../guide/xdebug#code-coverage-with-xdebug) en
[`yerd xdebug`](./xdebug).
:::

## Een versie vastzetten {#pinning-a-version}

`yerd coverage` volgt altijd je [globale standaard](../../guide/php-versions#the-global-default)-versie.
Wil je coverage aan een specifieke versie vastzetten, gebruik dan direct de cover-shim
van die versie:

```sh
php8.4cover vendor/bin/pest --coverage
php8.5cover artisan test --coverage
```

## Doorgeefgedrag {#passthrough-behaviour}

Alles na het subcommando `coverage` gaat rechtstreeks naar PHP, dus opties
horen bij je script of testrunner, niet bij `yerd`:

- Een `yerd coverage --help` (of `-h`) **vooraan** toont de eigen help van `yerd` voor het
  commando, omdat `--help` een ingebouwde optie van `yerd` is. Wil je `--help` doorgeven aan je
  script, zet het dan na de scriptnaam: `yerd coverage artisan --help`.
- Elke andere optie, ook `--version` en de globale `--json`, wordt
  doorgegeven aan PHP. `yerd coverage` levert daarom de uitvoer van PHP op, nooit een JSON-antwoord van de
  daemon, en `--json` heeft geen effect. Dit is het enige commando waarvoor de
  opmerking "`--json` bij elk commando" in het [overzicht](./) niet geldt.

## Omgeving {#environment}

De drie coverage-voordeuren, `yerd coverage`, `phpcover` en
`php<version>cover`, zetten `YERD_COVER=1` in de omgeving van het PHP-proces
dat ze `exec`en, en elk proces dat daaruit start erft het.

| Variabele | Waarde | Effect |
| --- | --- | --- |
| `YERD_COVER` | `1` | De gewone `php`- / `php<version>`-shims laden pcov voor de versie die **zij** resolveren, in plaats van de schone ini per versie. |
| `YERD_COVER` | niet ingesteld, leeg, `0`, of iets anders | Geen effect: de gewone shims gedragen zich normaal. |

Alleen de letterlijke waarde `1` schakelt coverage in; de controle is bewust strikt,
zodat een verdwaalde waarde niet stilletjes elke PHP-run instrumenteert. Stel hem zelf in voor
testrunners die hun eigen PHP-processen starten in plaats van onder een
cover-shim te draaien:

```sh
YERD_COVER=1 vendor/bin/phpunit-watcher watch
```

Als pcov niet beschikbaar is voor de versie die een gewone shim resolveert (een legacy-versie,
of een build die nog niet is opgehaald), toont de shim een melding van één regel op stderr en
**draait het commando normaal, zonder coverage**. Het faalt niet. Alleen de
`php`- / `php<version>`-shims kijken naar de variabele: de `wp`-, `composer`- en
`laravel`-shims en `yerd exec` stellen hoe dan ook hun eigen `PHPRC` in. Zie
[Codedekking · Codedekking inschakelen met `YERD_COVER`](../../guide/code-coverage#enabling-coverage-with-yerd-cover).

## Foutsituaties {#failure-modes}

Deze gelden voor de coverage-voordeuren, `yerd coverage` en de `phpcover`- /
`php<version>cover`-shims, die liever falen dan zonder coverage te draaien. Ze
gelden **niet** voor het `YERD_COVER`-pad hierboven, waar een gewone shim in plaats daarvan
terugvalt op een normale run.

- Als er voor de gevonden standaardversie nog geen gepubliceerde pcov-build is voor jouw OS en
  architectuur, meldt `yerd coverage` dat pcov niet voor die versie is geïnstalleerd,
  in plaats van zonder coverage te draaien. Het ophalen op de achtergrond gebeurt
  naar beste kunnen en blokkeert nooit een PHP-installatie.
- **Geen legacy-ondersteuning.** pcov wordt niet gebouwd voor [legacy-PHP-versies](../../guide/php-versions#legacy-php-versions)
  (7.4 / 8.0 / 8.1, PHP < 8.2). `yerd coverage`, `phpcover` en de versiegebonden
  shims `php7.4cover` / `php8.0cover` / `php8.1cover` geven allemaal een fout bij een legacy-versie
  in plaats van te draaien.
- **Alleen Unix.** Coverage is beschikbaar op macOS en Linux; op andere platforms
  wordt het niet gegenereerd.

## Zie ook {#see-also}

- [Gids Codedekking](../../guide/code-coverage) - hoe pcov wordt meegeleverd en hoe de cover-shims werken.
- [PHP](./php) - versies installeren en de globale standaard instellen die `yerd coverage` volgt.
- [Xdebug](./xdebug) - de `phpdebug`-shim, voor coverage op basis van Xdebug.
