# Xdebug {#xdebug}

`yerd xdebug` zet de **meegeleverde Xdebug** aan en uit voor één geïnstalleerde PHP-versie.
Yerd downloadt een kant-en-klare, met SHA-256 geverifieerde `xdebug.so` de eerste keer dat
je een versie aanzet, en laadt die alleen in de FPM-pool (web) van die versie zolang
de schakelaar aan staat. Staat hij uit, dan wordt Xdebug helemaal niet geladen. De `phpdebug`- /
`php<version>debug`-shims laden het voor één CLI-commando.

Voor de uitleg stap voor stap (IDE instellen, triggermodus, profiling, problemen oplossen) zie je de
gids [Debuggen met Xdebug](../../guide/xdebug).

## Synopsis {#synopsis}

```sh
yerd xdebug on [VERSION] [--mode <MODE>[,<MODE>...]] [--trigger | --always]
yerd xdebug off [VERSION]
yerd xdebug status
```

| Commando | Beschrijving |
| --- | --- |
| `yerd xdebug on [VERSION]` | Zet Xdebug aan voor de web-pool van een versie, en download het eerst als dat nodig is. |
| `yerd xdebug off [VERSION]` | Zet het uit. De pool herstart zonder Xdebug; de download blijft bewaard. |
| `yerd xdebug status` | Toon elke geïnstalleerde versie als `on`, `off` of `not available`, met de modi en de starttrigger. |

`VERSION` is een `major.minor` (bijv. `8.4`) en moet geïnstalleerd zijn. Laat je hem weg, dan
wordt je [globale standaard](../../guide/php-versions#the-global-default)-versie
gebruikt.

## Opties voor `on` {#flags-for-on}

| Optie | Beschrijving |
| --- | --- |
| `--mode <MODES>` | Kommagescheiden `xdebug.mode`-lijst uit `debug`, `develop`, `coverage`, `profile`, `trace`, `gcstats`. `off` wordt geweigerd (gebruik `yerd xdebug off`), en een lege lijst ook. Xdebug verzamelt GC-statistieken alleen automatisch als elk request een sessie start, dus Xdebug aanzetten met `gcstats` en `--trigger` wordt geweigerd (een expliciete aanroep van `xdebug_start_gcstats()` in je code is een aparte route). `yerd xdebug off` werkt altijd, ook als dat paar is opgeslagen. |
| `--trigger` | Start alleen een sessie als er een trigger is (`xdebug.start_with_request = trigger`), als cookie, queryparameter of POST-parameter. `XDEBUG_TRIGGER` start elke modus; `XDEBUG_SESSION` start alleen stapsgewijs debuggen (`debug`), geen profiling of tracing. |
| `--always` | Start bij elk request een sessie (`xdebug.start_with_request = yes`). Botst met `--trigger`. |

Een optie die je weglaat behoudt de huidige waarde van de versie, dus `yerd xdebug on`
na `yerd xdebug off` brengt de modi en start terug die je de vorige keer koos. Een
versie die nog nooit is ingesteld begint met de standaarden: `--mode debug`
en `--always`.

```sh
yerd xdebug on                              # default PHP, step debugging on every request
yerd xdebug on 8.4 --trigger                # only when the browser sends a trigger
yerd xdebug on 8.4 --mode debug,develop     # debugging plus Xdebug's dev helpers
yerd xdebug on 8.3 --mode profile --trigger # profile the requests you trigger
yerd xdebug off 8.4
yerd xdebug status
```

## Wat `on` instelt {#what-on-sets}

Zolang een versie aan staat, start de FPM-pool met `zend_extension=<xdebug.so>`
en deze directives op de opdrachtregel:

| Directive | Waarde |
| --- | --- |
| `xdebug.mode` | de gekozen modi, gescheiden door komma's (standaard `debug`) |
| `xdebug.start_with_request` | `yes` (`--always`) of `trigger` (`--trigger`) |
| `xdebug.client_host` | `127.0.0.1` |
| `xdebug.client_port` | `9003` (de standaard; je IDE moet overeenkomen met een eventuele override) |
| `xdebug.log_level` | `0` (geen ruis van "Could not connect to debugging client" als er geen IDE luistert) |
| `opcache.jit` | `disable` (Xdebug en de JIT kunnen niet samen draaien) |
| `xdebug.output_dir` | `{data}/xdebug`, alleen als `profile`, `trace` of `gcstats` is gekozen |

`client_host`, `client_port`, `log_level` en `output_dir` kun je per
versie overschrijven met [`yerd php ini set`](./php#custom-ini-directives), bijvoorbeeld
`yerd php ini set 8.4 xdebug.client_port 9000`. `xdebug.mode`,
`xdebug.start_with_request` en `opcache.jit` horen bij de schakelaar: een vrije
directive met een van die namen wordt niet in de pool gezet zolang Xdebug
aan staat.

## Gedrag {#behaviour}

- **Alleen de pool van die versie herstart.** Een versie aan- of uitzetten, of
  de modi of start wijzigen terwijl hij aan staat, herstart de draaiende pool van die versie en geen
  andere. Een request dat niets verandert, slaat niets op en herstart niets.
  (In de desktop-app kun je de modi wijzigen van een versie die uit staat; die worden dan
  alleen opgeslagen voor de volgende keer. **Toepassen** in de app stuurt alleen de velden die je
  hebt bewerkt en verandert nooit of Xdebug aan staat.)
- **Begrensde wachttijd.** Het downloaden en de laadtest hebben 90 seconden. Daarna
  geeft de daemon het op met `xdebug_unavailable` ("time-out …") en wordt er niets
  opgeslagen, herstart of vervangen.
- **Downloaden en laadtest bij eerste gebruik.** De eerste `on` voor een versie
  downloadt de `xdebug.so` van de
  [`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext)-release,
  verifieert de SHA-256, slaat hem op in `{data}/php-ext/php-<version>/xdebug.so`,
  en doet een laadtest tegen de PHP van die versie voordat er iets wordt opgeslagen. Zolang een
  versie aan staat, controleert Yerd het bestand bij elke start van de daemon opnieuw tegen de release.
  Als je de PHP-versie verwijdert, worden het bestand en de instellingen gewist.
- **Nooit twee keer geladen.** `on` weigert zolang je voor die versie een Xdebug hebt geregistreerd met
  [`yerd php ext`](./php#custom-extensions) (met de naam `xdebug`, of
  een willekeurige `xdebug.so`), en `yerd php ext add` weigert een Xdebug zolang de beheerde
  aan staat.
- **De gewone CLI blijft onaangeroerd.** `php`, `php<version>`, `composer`, `laravel`,
  `wp` en `yerd exec` laden Xdebug nooit. Gebruik de debugshims hieronder.

`--json` toont het `PhpVersions`-antwoord van de daemon, waarvan de `xdebug`-map per
ingestelde versie `{enabled, modes, start}` bevat en de `xdebug_versions`-lijst
de geïnstalleerde versies waarvoor Xdebug beschikbaar is. Alle drie de subcommando's
antwoorden hiermee.

## Beschikbaarheid {#availability}

Xdebug wordt gepubliceerd voor **PHP 8.2, 8.3, 8.4 en 8.5** op **macOS (Apple
Silicon)** en **Linux (x86_64 en aarch64)**. Het is niet beschikbaar voor
[legacy-PHP](../../guide/php-versions#legacy-php-versions) (7.4 / 8.0 / 8.1) of
op Intel-Macs. `yerd xdebug status` toont die versies als `not available`.

## Fouten {#errors}

| Situatie | Fout |
| --- | --- |
| De versie is niet geïnstalleerd | `not_found` - installeer hem eerst met `yerd install php <version>`. |
| Een legacy-versie aanzetten | `legacy_restricted` - "Xdebug is niet beschikbaar voor legacy-PHP …". Er een *uitzetten* lukt en verandert niets. |
| Geen build voor deze versie of dit platform | `xdebug_unavailable` - "Xdebug is niet gebouwd voor PHP … op …". |
| Het downloaden is mislukt (offline, proxy, bestand ontbreekt in de release) | `xdebug_unavailable` - "kan Xdebug voor PHP … niet downloaden". Er wordt niets opgeslagen. |
| Er is voor die versie een handmatig geregistreerde Xdebug geladen | `already_exists` - verwijder die met `yerd php ext remove <version> <name>`. |
| Het downloaden of de laadtest duurt langer dan 90 seconden | `xdebug_unavailable`, met de melding dat er een time-out was. Er wordt niets opgeslagen. |
| De gedownloade `.so` laadt niet | `extension_load_failed`. Er wordt niets opgeslagen. |
| Een instelling die de daemon weigert, zoals een lege moduslijst | `invalid_setting`. Er wordt niets opgeslagen. |
| `{data}/xdebug` kan niet worden aangemaakt terwijl `profile`, `trace` of `gcstats` aan staat (er staat bijvoorbeeld een bestand op dat pad) | Een fout die de map noemt en zegt wat je moet oplossen. Er wordt niets opgeslagen; als je het request herhaalt nadat je het pad hebt opgelost, wordt de map aangemaakt. |
| `--mode off`, een onbekende modus, of `--trigger` met `--always` | Gebruiksfout (exitcode `2`), voordat er contact is met de daemon. |

## Debugshims: `phpdebug` en `php<version>debug` {#debug-shims-phpdebug-and-php-version-debug}

De debugshims draaien één CLI-commando met Xdebug geladen, wat de webschakelaar
ook zegt. Ze staan in `{data}/bin` naast de `php`- en `phpcover`-shims:

- **`phpdebug`** volgt je globale standaardversie.
- **`php<version>debug`** (bijv. `php8.4debug`) bestaat voor elke geïnstalleerde
  versie waarvoor Xdebug op dit platform wordt gepubliceerd (niet voor legacy-versies
  of op Intel-Macs).

Yerd beheert alleen een debugalias die een link is naar een `yerd`-wrapper-binary,
of dat nu de huidige is of een oudere kopie (bijvoorbeeld nadat de
app is verplaatst). Is `{data}/bin/phpdebug` (of een versiegebonden alias) iets anders,
zoals een link naar een ander programma of een verweesde link naar een ander ontbrekend
doel, dan laat Yerd hem staan en logt het een waarschuwing in plaats van hem te overschrijven.
Een link naar een `yerd`-binary wordt zo nodig omgezet naar de huidige.

```sh
phpdebug artisan migrate                         # step-debug an artisan command
php8.4debug vendor/bin/phpunit --filter MyTest   # step-debug a single test
XDEBUG_MODE=coverage phpdebug vendor/bin/phpunit --coverage-text
phpdebug -m | grep -i xdebug                     # prints Xdebug
```

Ze gebruiken dezelfde standaarden als de schakelaar (modus `debug`, start bij elke run,
`127.0.0.1:9003`, stille logging, JIT uitgeschakeld) en passen daarna je CLI-directives
per versie toe, dus overrides van `yerd php ini set` gelden hier ook. De eigen
omgevingsvariabele `XDEBUG_MODE` van Xdebug overschrijft de modus voor één run.

Een debugshim heeft de `xdebug.so` van die versie op schijf nodig. Is die nog niet
gedownload, dan vertelt de shim je om één keer `yerd xdebug on <version>` te draaien; je
kunt hem direct daarna weer `off` zetten als je alleen in de CLI wilt debuggen, en
de download blijft bewaard. De shims falen liever dan zonder Xdebug te draaien, en weigeren
als er voor die versie al een handmatig geregistreerde Xdebug geladen is. Ze bestaan alleen op
macOS en Linux.

Zie [Codedekking](../../guide/code-coverage) voor `phpcover`, de snellere
coverage-shim op basis van pcov.

## Zie ook {#see-also}

- [Debuggen met Xdebug](../../guide/xdebug) - IDE instellen, triggermodus, profiling en problemen oplossen.
- [PHP](./php) - eigen extensies en ini-directives per versie.
- [Configuratiereferentie](../configuration#php) - de tabel `[php.xdebug]`.
