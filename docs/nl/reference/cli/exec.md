# Exec en Which {#exec-and-which}

`yerd exec` draait PHP-tools onder de PHP-versie die een **site** gebruikt, in plaats van
onder de [globale standaard](../../guide/php-versions#the-global-default), en Node-tools
(`node`, `npm`, `npx`) onder de Node-release die voor het project is gekozen (zie
[Node-resolutie](#node-resolution)). `yerd which` vertelt welk binary dat
zou zijn, zonder iets te draaien.

De versie van een site bepaalt hoe die wordt **geserveerd**, maar de kale `php`- en `composer`-shims
wijzen altijd naar de globale standaard. Zit je in een site op 8.3 terwijl je
standaard 8.5 is, dan draaien `php artisan` en `composer install` dus op een andere
PHP dan de webrequests van de site zelf. Deze twee commando's dichten dat gat; de
shims zelf blijven ongewijzigd.

Net als `coverage`, `path` en `elevate` hoort bij geen van beide commando's een IPC-request:
`exec` vervangt zichzelf direct door PHP (en neemt je stdin/stdout/stderr,
argumenten en exitcode over), en `which` toont alleen een pad. (Een poging om
een van beide via IPC te laten lopen is een expliciete gebruiksfout.) De enige round-trip naar de daemon is het
opzoeken van de site op de achtergrond.

```sh
yerd exec [--site <NAME>] <php|composer|node|npm|npx> [ARGS...]
yerd which [--json] [--site <NAME>] <php|node|npm|npx>
```

| Commando | Beschrijving |
| --- | --- |
| `yerd exec php [ARGS...]` | Draai de PHP-CLI van de site en geef `ARGS` door aan PHP. |
| `yerd exec composer [ARGS...]` | Draai de meegeleverde Composer-phar onder de PHP van de site. |
| `yerd exec --site <NAME> …` | Gebruik de versie van de genoemde site in plaats van die van de huidige map. |
| `yerd which php` | Toon het absolute pad van het PHP-binary dat `yerd exec` zou gebruiken. |
| `yerd which --json php` | Toon `{path, version, site, source}` voor dat binary. |

| Optie | Beschrijving |
| --- | --- |
| `--site <NAME>` | Resolveer tegen deze site in plaats van tegen de huidige map. Valt nooit terug: een onbekende naam is een fout. |
| `--json` | Alleen voor `which`. Geef het gevonden pad plus de versie en herkomst als JSON. |

```sh
cd ~/Sites/my-app                # served on 8.3
yerd exec php -v                 # PHP 8.3.x
yerd exec php artisan migrate
yerd exec composer install       # the bundled phar, under 8.3
yerd exec --site blog php -v     # blog's version, from anywhere

yerd which php                   # /…/php/php-8.3/bin/php
yerd --json which php            # {"path":"…","version":"8.3","site":"my-app","source":"site"}
```

`which` gebruikt precies dezelfde resolutie als `exec`, dus het kan nooit een pad tonen
dat `exec` niet echt zou draaien.

## Resolutie {#resolution}

| Waar je het draait | Welke PHP |
| --- | --- |
| In een geregistreerde site | de opgeslagen versie van die site |
| Buiten elke site | de globale standaard |
| Met `--site <NAME>` | de opgeslagen versie van die site, vanaf elke plek |

Geneste sites resolveren naar de **meest specifieke** match, en er wordt gematcht op de
projectroot van de site, niet op de geserveerde root. Een Laravel-site die vanuit
`public/` wordt geserveerd, resolveert dus nog steeds vanaf de projectroot, waar `artisan` en
`composer.json` staan.

Elke geregistreerde site resolveert naar een concrete versie, dus `source` is `site`, ook
voor een site die je nooit expliciet hebt vastgezet: een "niet-vastgezette" toestand bestaat niet. Een
**gekoppelde** site legt de globale standaard vast op het moment van koppelen en verandert **niet**
mee als je de standaard daarna wijzigt; een **geparkeerde** site volgt de huidige
standaard, tenzij die is vastgezet. Zie
[Site-bewuste CLI](../../guide/php-versions#site-aware-cli-yerd-exec-and-yerd-which)
voor het waarom, en hoe je de versie van een site bewust wijzigt.

In de `--json`-modus is `source` `site` als de versie van een site kwam, en anders
`default`, met `site` dan `null`.

## Node-resolutie {#node-resolution}

Voor `node`, `npm` en `npx` gebruiken beide commando's deze volgorde:

1. Het dichtstbijzijnde `.nvmrc` of `.node-version` in de huidige map of een van de
   bovenliggende mappen, tot aan de root van het geregistreerde project. Binnen één map
   wint `.nvmrc`; verder wint de dichtstbijzijnde map.
2. De opgeslagen voorkeur van `yerd node use <version> --site <name>`.
3. De globale standaard van `yerd node use <version>`.

Buiten geregistreerde sites geldt het dichtstbijzijnde projectbestand in een bovenliggende map. Met
`--site` begint het zoeken bij de projectroot van die site, dus het projectbestand in de root
geldt vanuit elke map waarin je het aanroept. Geneste geregistreerde sites gebruiken de
meest specifieke root. Een projectbestand in een submap gaat binnen het project voor op een bestand in de root,
dus een dichterbij gelegen `.node-version` wint van een verder weg gelegen `.nvmrc`.

`.nvmrc` en `.node-version` accepteren één numerieke major, minor of exacte release met een optioneel
voorvoegsel `v`, plus `node` (nieuwste geïnstalleerde release), `lts/*` (nieuwste geïnstalleerde
release die als LTS is geregistreerd) en `lts/<codename>` zoals `lts/iron` (nieuwste geïnstalleerde
release van die LTS-lijn, codenaam hoofdletterongevoelig). Witruimte aan het begin en eind
wordt genegeerd. `default`, commentaar en andere nvm-syntax worden niet ondersteund en falen
met een duidelijke fout. Een oude installatie met één versie (`{data}/tools/node`) telt als LTS, omdat
die installer altijd alleen de nieuwste LTS ophaalde, dus `lts/*` kan die ook kiezen; er is
geen codenaam geregistreerd, dus `lts/<codename>` kan dat niet. De aliassen werken ook met
`yerd install tool node <alias>` en `yerd node use <alias>`.

Een leeg, onleesbaar, niet-ondersteund of niet-matchend projectbestand is een fout (exitcode `2`);
er wordt nooit teruggevallen op een sitevoorkeur of de standaard. Ontbrekende geïnstalleerde
versies falen ook, met een installatiehint. Een ontbrekende `yerd.toml` telt als een
lege configuratie; andere I/O-fouten bij de configuratie geven exitcode `74`.
Node-projectresolutie heeft de live sitelijst van de daemon nodig: een onbereikbare
daemon geeft exitcode `69`, ook buiten sites. Het bestaande gedrag van PHP met een waarschuwing en
terugval op de standaard blijft ongewijzigd.

npm en npx draaien hun meegeleverde entrypoint via de gekozen Node-interpreter.
De bin-map van de gekozen release wordt vooraan in `PATH` gezet, zodat gestarte `node`-,
`npm`- en `npx`-processen dezelfde release gebruiken. `which` toont het node-binary
of het npm/npx-entrypoint en, met `--json`, een exacte versie en een `source` van
`nvmrc`, `node-version`, `site` of `default`.

De site-inspector in de desktop-app stelt dezelfde opgeslagen voorkeur in en waarschuwt
als een projectbestand die overschrijft.

## Doorgeefgedrag {#passthrough-behaviour}

Alles na de tool gaat rechtstreeks naar die tool, dus een scheidingsteken `--` is niet
nodig. De eigen opties van yerd moeten daarom **ervoor** staan:

```sh
yerd exec --site blog php -v     # --site is yerd's
yerd exec composer show --json   # --json is Composer's
yerd exec php -r 'echo PHP_VERSION;'
```

- **`-h` / `--help` gaan naar de tool**, dus `yerd exec composer --help` toont
  de help van Composer, niet die van yerd. Gebruik `yerd help exec` voor de help van dit commando zelf.
  Dit is anders dan bij [`coverage`](./coverage), waar een `--help` vooraan van yerd is.
- De globale `--json` wordt **niet** door `yerd exec` geïnterpreteerd: die komt bij de
  tool terecht, omdat `yerd exec composer show --json` de JSON van Composer moet opleveren.
  Samen met `coverage` is dit een uitzondering op de opmerking "`--json` bij elk commando"
  in het [overzicht](./). `yerd which --json` wordt niet beïnvloed: `which` draait
  niets, dus daar is `--json` van yerd.
- `yerd exec` eindigt met de exitcode van de tool zelf, dus in CI werkt het precies
  zoals de interpreter die het omhult.

`yerd exec composer` draait dezelfde meegeleverde phar als de `composer`-shim, alleen
onder de PHP van de site, en laat `PHPRC` daarnaast wijzen naar de
gegenereerde CLI-ini van die versie.

## Foutsituaties {#failure-modes}

Beide commando's falen liever dan stilletjes de verkeerde PHP te draaien:

- **Een opgeslagen maar niet geïnstalleerde versie is een fout** (exitcode `2`), geen stille
  terugval op de standaard: precies die stille mismatch moeten deze commando's
  voorkomen. Installeer de versie (`yerd install php 8.3`) en probeer het opnieuw.
- **`--site` valt nooit terug.** Een onbekende naam is een gebruiksfout (exitcode `2`);
  als de daemon niet draait om hem te resolveren, is de exitcode `69`. Een site noemen is een
  opdracht, geen hint.
- **Zonder `--site` betekent een onbereikbare daemon gewoon "niet in een site"** voor
  PHP (`php`, `composer`): de globale standaard wordt gebruikt, met een waarschuwing op stderr,
  omdat dat in een site anders stilletjes naar de verkeerde versie zou resolveren.
  Node-commando's (`yerd exec node|npm|npx`, `yerd which node|npm|npx`) hebben de
  sitelijst van de daemon nodig en geven in plaats daarvan exitcode `69`, ook buiten een site.
- **Alleen Unix.** Beide commando's zijn beschikbaar op macOS en Linux.

Zie [Exitcodes](./#exit-codes) voor de volledige tabel.

## Zie ook {#see-also}

- [Gids PHP-versies](../../guide/php-versions#site-aware-cli-yerd-exec-and-yerd-which) - de verhalende versie van deze pagina.
- [PHP](./php) - versies installeren, de globale standaard en een site vastzetten.
- [Tools](./tooling) - de `composer`-shim en de rest van de shim-map.
- [Coverage](./coverage) - het andere doorgeefcommando.
