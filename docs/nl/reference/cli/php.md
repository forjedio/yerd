# PHP {#php}

Yerd downloadt kant-en-klare statische PHP-builds en draait per geïnstalleerde versie een FPM-pool. De [gids PHP-versies](../../guide/php-versions) behandelt dit uitgebreid.

## De versie kiezen {#choosing-the-version}

Wat het commando `use` doet, hangt af van het aantal argumenten:

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd use <VERSION>` | Stel de **globale** standaard in: de `php`-shim in de terminal en de terugval per site. | `yerd use 8.5` |
| `yerd use <SITE> <VERSION>` | Stel de PHP-versie in voor één site met een naam. | `yerd use blog 8.3` |
| `yerd use <SITE> --default` | De pin van een site weghalen, zodat die de globale standaard volgt. | `yerd use blog --default` |

```sh
yerd use 8.5          # global default for the `php` shim and new sites
yerd use blog 8.3     # pin one site to 8.3
```

Na een geslaagde globale `yerd use <version>` (alleen bij leesbare uitvoer) toont `yerd` een hint met de map waarin de beheerde `php`-shim staat, en waarschuwt het als er eerder op je `PATH` een andere `php` staat die de shim zou overschaduwen.

::: warning `yerd use` weigert een legacy-versie als standaard
`yerd use <VERSION>` wordt geweigerd voor een niet meer ondersteunde [legacy-versie](../../guide/php-versions#legacy-php-versions)
(7.4 / 8.0 / 8.1) - legacy-versies kunnen niet de globale standaard zijn. `yerd use <SITE> <VERSION>`
accepteert er wel een, en koppelt die dan alleen aan die site.
:::

## Geïnstalleerde versies beheren {#managing-installed-versions}

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd install php <VERSION> [--legacy]` | Installeer een PHP-versie (downloadt een kant-en-klare statische build). | `yerd install php 8.5` |
| `yerd uninstall php <VERSION>` | Verwijder een PHP-versie (wist de bestanden; geblokkeerd als de versie in gebruik is). | `yerd uninstall php 8.3` |
| `yerd update php [VERSION]` | Werk een PHP-versie bij naar de nieuwste release. Laat de versie weg om elke geïnstalleerde versie bij te werken. | `yerd update php` |
| `yerd restart php [VERSION]` | Herstart een PHP-FPM-pool. Laat de versie weg om elke draaiende pool te herstarten. | `yerd restart php 8.5` |
| `yerd list php [--check] [--available]` | Toon de geïnstalleerde PHP-versies en de globale standaard. | `yerd list php` |

```sh
yerd install php 8.5      # download + run an 8.5 FPM pool
yerd update php           # update all installed versions to latest
yerd update php 8.5       # update just 8.5
yerd restart php          # restart every running pool
yerd uninstall php 8.3    # remove 8.3 (refused if a site still uses it)
```

### De optie `--legacy` {#the-legacy-flag}

`7.4`, `8.0` en `8.1` zijn niet meer ondersteunde [legacy-versies](../../guide/php-versions#legacy-php-versions)
die uit een apart manifest komen. Om er een te installeren heb je expliciet de optie `--legacy` nodig:

```sh
yerd install php 7.4 --legacy
```

Zonder `--legacy` toont `yerd install php 7.4` een waarschuwing dat de versie niet meer wordt ondersteund en
weigert het de installatie. Voor een ondersteunde versie doet `--legacy` niets (het wordt geaccepteerd, maar is
niet nodig).

### Opties van `yerd list php` {#yerd-list-php-flags}

| Optie | Beschrijving |
| --- | --- |
| `--check` | Vraag de distributie nu op om de status "update beschikbaar" te verversen. Zonder deze optie komt de status uit de cache van de daemon (geen netwerk). |
| `--available` | Toon in plaats daarvan de versies die je uit de distributie kunt installeren, met een markering bij de versies die al geïnstalleerd zijn. **Gaat voor `--check`.** |

```sh
yerd list php                 # installed versions, from cache (no network)
yerd list php --check         # installed versions, freshly checking for updates
yerd list php --available     # everything installable, tagging what you have
```

Geïnstalleerde versies worden één per regel getoond; de huidige standaard is gemarkeerd met `(default)`, en bij elke versie waarvoor een nieuwere release bestaat staat `update available: <installed> -> <latest>`. Elke geïnstalleerde versie krijgt daarna een sectie `PHP <version>:` met de overrides voor die versie, de eigen ini-directives en de [FPM-poolgrootte](#fpm-pool-size). De poolregel wordt altijd getoond, met `(default)` voor een versie die je niet hebt aangepast. Als er niets geïnstalleerd is, stelt `yerd list php` `yerd install php <default>` voor.

`yerd list php --available` toont aan het eind ook een sectie **Legacy (zonder ondersteuning - geen
coverage, geen dumps, kan geen standaard zijn)** met de installeerbare
[legacy-versies](../../guide/php-versions#legacy-php-versions), waarbij versies die al
geïnstalleerd zijn gemarkeerd worden. Als er geen zijn, blijft de sectie weg.

## Globale PHP-ini-instellingen {#global-php-ini-settings}

`set` en `unset` beheren globale PHP-ini-standaarden die op **elke** geïnstalleerde versie worden toegepast. `set` schrijft een waarde; `unset` zet een instelling terug naar de ingebouwde standaard van PHP (op de wire is dat een lege waarde).

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd set php <SETTING> <VALUE> [--only <VERSION>]` | Stel een PHP-ini-standaard in. Met `--only` geldt het alleen voor die geïnstalleerde versie (een override per versie). | `yerd set php memory_limit 512M` |
| `yerd unset php <SETTING> [--only <VERSION>]` | Zet een instelling terug naar de ingebouwde waarde van PHP. Met `--only` wordt alleen de override van die versie verwijderd (dan geldt de globale standaard weer). | `yerd unset php memory_limit` |

```sh
yerd set php memory_limit 512M
yerd set php display_errors On
yerd unset php memory_limit
yerd set php memory_limit 1G --only 8.3    # only PHP 8.3 gets 1G
yerd unset php memory_limit --only 8.3     # 8.3 inherits the global value again
```

**Voorrang:** de effectieve waarde van een versie is de `--only`-override als die is ingesteld, anders
de globale waarde, anders de ingebouwde standaard van PHP. Een waarde per versie wijzigen
herstart **alleen** de pool van die versie; een globale wijziging herstart elke draaiende
pool. Waarden per versie blijven bewaard als je de versie verwijdert en opnieuw installeert.

De naam van de instelling (en bij `set` ook de waarde) wordt aan de clientkant gevalideerd voordat er verbinding wordt gemaakt, dus een typfout of een waarde in de verkeerde vorm geeft meteen een nette gebruiksfout in plaats van een round-trip. Dit zijn de ondersteunde instellingen:

| Instelling | Vorm |
| --- | --- |
| `memory_limit` | bytegrootte (bijv. `512M`), of `-1` voor onbeperkt |
| `max_execution_time` | geheel getal |
| `max_input_time` | geheel getal |
| `max_file_uploads` | geheel getal |
| `upload_max_filesize` | bytegrootte (bijv. `64M`) |
| `post_max_size` | bytegrootte (bijv. `64M`) |
| `display_errors` | booleaanse vlag (bijv. `On` / `Off`) |
| `error_reporting` | een `error_reporting`-expressie |
| `ffi.enable` | aan/uit (bijv. `on` / `off`); standaard uit. Alleen web (FPM): `on` schrijft `php_admin_value[ffi.enable] = true` zodat FFI werkt in webrequests (nodig voor php-vips); `off` of niet ingesteld houdt de standaard `preload` van PHP aan. De CLI staat FFI al toe. libvips installeer je apart |

::: tip Tip
De ingestelde waarden zie je terug in `yerd list php` onder een blok `settings:`, en de overrides, directives en poolgrootte van elke versie volgen in een sectie `PHP <version>:`, zodat je kunt controleren wat er nu is toegepast. Zie de [Configuratiereferentie](../configuration) voor hoe deze worden opgeslagen en in de FPM-configuratie worden gezet.
:::

## Eigen extensies {#custom-extensions}

`yerd php ext` registreert extra PHP-extensies (`.so`) die niet in de builds van Yerd
zitten. Een geregistreerde extensie wordt geladen in **zowel** de FPM-runtime (web) als de CLI
van die versie. Native extensies zijn ABI-gebonden aan een PHP-minorversie, dus elke extensie wordt
onder één versie geregistreerd.

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd php ext add <VERSION> <PATH> [--zend] [--name <NAME>]` | Registreer een extensie voor een versie. | `yerd php ext add 8.5 /opt/php/pecl/scrypt.so` |
| `yerd php ext remove <VERSION> <NAME>` | Verwijder een geregistreerde extensie op naam. | `yerd php ext remove 8.5 scrypt` |
| `yerd php ext list` | Toon de geregistreerde extensies, gegroepeerd per versie. | `yerd php ext list` |

```sh
yerd php ext add 8.5 /opt/homebrew/lib/php/pecl/20250925/scrypt.so
yerd php ext add 8.5 /opt/php/ioncube_loader.so --zend --name ioncube
yerd php ext list
yerd php ext remove 8.5 scrypt
```

- `VERSION` is een `major.minor` (bijv. `8.5`) en moet geïnstalleerd zijn.
- `PATH` moet een absoluut pad zijn dat eindigt op `.so`, zonder stuurtekens,
  NUL, `"` of `$` (spaties zijn toegestaan). Het wordt aan de clientkant gevalideerd voordat
  er verbinding wordt gemaakt, dus een fout pad geeft een nette gebruiksfout in plaats van een round-trip.
- `--zend` laadt de extensie als `zend_extension` (zoals opcache) in plaats van als
  gewone `extension`.
- `--name` stelt de naam in waarmee je de extensie verwijdert en die wordt getoond; standaard is dat de basisnaam van de `.so`.

Bij `add` doet de daemon een **laadtest** met de `.so` tegen de PHP van die versie en
weigert hij de extensie als die niet laadt (build voor een andere versie, ontbrekende afhankelijkheid, of een Zend-extensie
die zonder `--zend` is geregistreerd). Zo levert een foute extensie een duidelijke fout op in plaats van
een kapotte pool. `add`/`remove` herstarten de draaiende FPM-pool van die versie.

::: tip Xdebug is ingebouwd
Je hoeft Xdebug niet zelf te registreren: Yerd levert het mee voor PHP 8.2-8.5 en
zet het per versie aan met [`yerd xdebug on`](./xdebug). Zolang de beheerde Xdebug van een versie aan staat,
weigert `add` een `xdebug.so` voor die versie, en weigert
`yerd xdebug on` zolang er een handmatig geregistreerde Xdebug geladen is. Zo wordt het
nooit twee keer geladen. Zie [Debuggen met Xdebug](../../guide/xdebug).
:::
`yerd php ext list` markeert elke extensie waarvan de `.so` op schijf ontbreekt met
`(missing!)`. Zie de [Configuratiereferentie](../configuration#php) voor hoe het
register wordt opgeslagen.

## Eigen ini-directives {#custom-ini-directives}

`yerd php ini` stelt vrije ini-directives in voor **één** geïnstalleerde versie: de
directives die de getypeerde allowlist van Yerd niet dekt, meestal extensie-instellingen
zoals `apc.shm_size` of `opcache.jit_buffer_size`. Ze gelden voor de FPM-pool (web)
en de CLI van die versie.

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd php ini set <VERSION> <NAME> <VALUE>` | Stel een directive in voor één geïnstalleerde versie. | `yerd php ini set 8.3 apc.shm_size 128M` |
| `yerd php ini unset <VERSION> <NAME>` | Verwijder een directive. | `yerd php ini unset 8.3 apc.shm_size` |
| `yerd php ini list` | Toon de overrides, directives en poolgroottes per versie (zelfde uitvoer als `yerd list php`). | `yerd php ini list` |

```sh
yerd php ext add 8.3 /opt/php/pecl/mongodb.so          # 1. load the extension
yerd php ini set 8.3 mongodb.debug stderr               # 2. configure it
yerd php ini list
yerd php ini unset 8.3 mongodb.debug
```

Namen en waarden worden op **vorm gevalideerd** (geen stuurtekens of de ini-metatekens
`[ ] = ; #`), maar niet op betekenis: een goedgevormde directive die PHP
niet kent, wordt door PHP gewoon genegeerd. Directives die Yerd via
getypeerde paden beheert, worden geweigerd met een verwijzing naar het juiste commando: de acht
[instellingen op de allowlist](#global-php-ini-settings) (gebruik `yerd set php`,
eventueel met `--only`), `extension`/`zend_extension` (gebruik `yerd php ext`),
en `openssl.cafile`/`curl.cainfo` (Yerd beheert de CA-bundel).

In de configuratie van de FPM-pool wordt een directive `php_value[name] = value`
(FPM zet directives met een booleaanse waarde zelf om); in de CLI-ini van de versie wordt het
een gewone regel `name = value`. Een directive instellen of verwijderen herstart alleen de pool van die
versie, en directives blijven bewaard als je de versie verwijdert en opnieuw
installeert.

Zolang de [beheerde Xdebug](./xdebug) van een versie aan staat, worden de directives
`xdebug.mode`, `xdebug.start_with_request` en `opcache.jit` die je hier instelt niet
in de pool van die versie gezet (Yerd stelt ze in op de FPM-opdrachtregel).
Elke andere `xdebug.*`-directive, zoals `xdebug.client_port`, geldt nog steeds en
overschrijft de waarde van Yerd.

De eigen poolblokinstellingen van FPM (alles wat met `pm.` begint) zijn **geen** ini-
directives en worden hier geweigerd met een verwijzing naar
[`yerd php pool`](#fpm-pool-size).

## FPM-poolgrootte {#fpm-pool-size}

`yerd php pool` bepaalt hoeveel PHP-workers één geïnstalleerde versie tegelijk mag
draaien. Dit is `pm.max_children` van FPM, en het geldt alleen voor de web-pool (FPM)
van die versie, nooit voor de CLI.

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd php pool set <VERSION> max_children <N>` | Stel het workerplafond in voor één geïnstalleerde versie. | `yerd php pool set 8.4 max_children 32` |
| `yerd php pool unset <VERSION> max_children` | Zet het plafond terug naar de standaard van 16. | `yerd php pool unset 8.4 max_children` |
| `yerd php pool list` | Toon de overrides, directives en poolgroottes per versie (zelfde uitvoer als `yerd list php`). | `yerd php pool list` |

```sh
yerd php pool set 8.4 max_children 32
yerd php pool list
#   pm.max_children = 32  (overrides default 16)
yerd php pool unset 8.4 max_children
```

De standaard is **16** en het toegestane bereik is **1 tot 1024**. Yerd draait elke
pool in de `ondemand`-modus van FPM, dus workers worden gestart als er requests binnenkomen in plaats
van vooraf: een hoger plafond kost niets zolang de pool inactief is.
Een inactieve worker blijft tien minuten bestaan voordat hij stopt, zodat pagina's die je tijdens
een werksessie herlaadt een warme worker hergebruiken.
Verhoog het plafond als requests in de wachtrij komen achter langlopend werk: queue-workers,
parallelle testruns of veel open browsertabbladen op dezelfde site.

Het plafond instellen of terugzetten herstart alleen de pool van die versie, en de
waarde blijft bewaard als je de versie verwijdert en opnieuw installeert. In de desktop-app
vind je dezelfde instelling in de inspector van de pagina **PHP**, onder **FPM-workers**.

## FPM-logboek {#fpm-log}

`yerd php logs` toont het einde van het FPM-logboek van een versie. Daarin staat
wat PHP zelf schrijft, niet wat je app logt: fatale fouten en parse-fouten,
"Allowed memory size exhausted", time-outs door `max_execution_time`,
waarschuwingen, gecrashte workers en de eigen meldingen van de FPM-pool. Hier
kijk je als een pagina een lege 500 geeft en er niets in het logboek van je app
of in [Insights](../../guide/laravel-dumps) verschijnt.

| Opdracht | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd php logs <VERSION> [-n N]` | De laatste `N` regels tonen (standaard 100). | `yerd php logs 8.4 -n 50` |

Het logboek dekt alleen het draaiende daemonproces: elke nieuwe start van de
daemon begint een nieuw bestand, dus regels uit een eerdere run verschijnen
niet. `yerd restart daemon` herstart ter plekke en blijft naar hetzelfde bestand
schrijven. De regels komen uit de laatste 64 KiB van het bestand, dus een grote
`-n` kan minder regels tonen dan gevraagd. Voor een versie waarvan de pool nog
niet gestart is, verschijnt `geen loguitvoer`. Open in de desktop-app het
**···**-menu van een PHP-site en kies **PHP-logboek** om het logboek van de
PHP-versie van die site live te volgen (Laravel Rust- en Laravel Go-sites hebben
er geen).
