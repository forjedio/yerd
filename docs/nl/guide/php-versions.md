# PHP-versies {#php-versions}

Yerd draait **zoveel PHP-versies naast elkaar als je wilt** en laat je per site kiezen welke die gebruikt. PHP wordt niet meegeleverd, dus de installatie blijft klein. De eerste keer dat je om een versie vraagt, downloadt Yerd een kant-en-klare, statisch gelinkte PHP-build die Yerd zelf publiceert (ondertekend en met checksum) en bewaakt het per versie één PHP-FPM-pool achter de [reverse proxy](./sites).

## In de desktop-app {#in-the-desktop-app}

De snelste manier om PHP te beheren is de pagina **PHP** in de [desktop-app](./desktop-app#php). Die toont live elke geïnstalleerde versie en de knoppen om ze te wijzigen, zonder opdrachten die je moet onthouden.

<ThemedImage light="/images/php-light.webp" dark="/images/php-dark.webp" alt="De pagina PHP: Gedeelde standaarden en PHP 8.4, 8.3 en 7.4 in de lijst, een updatebanner voor 8.3, en de inspector van PHP 8.4 met het raster met instellingen, extra extensies, ini-directives en de Xdebug-schakelaar" />

- De lijst begint met een rij **Gedeelde standaarden**, daarna je geïnstalleerde versies, de nieuwste eerst. Elke versie toont een chip **Standaard** of **Legacy**, de patch en de live status van de FPM-pool (actief, inactief of mislukt), **Xdebug aan** als de pool [Xdebug](./xdebug) laadt, en een updatechip (bijv. `↑ 8.4.15`) of een vaag label **aangepast** als de versie een eigen configuratie heeft. **Andere versie installeren** staat onderaan. In een smaller venster wordt de lijst een tabel (kolommen voor patch, FPM, geheugen (RSS), Xdebug en update) en opent een rij kiezen de details in een lade.

  <ThemedImage light="/images/php-compact-light.webp" dark="/images/php-compact-dark.webp" alt="De pagina PHP in een smaller venster: een tabel met kolommen voor patch, FPM, geheugen, Xdebug en update per versie" />

- **Controleren op updates** controleert opnieuw op patch-updates. Staan er updates klaar, dan biedt een banner onder de lijst **Bijwerken** (één versie) of **Alles bijwerken** aan - [updates zijn alleen een melding](#updates-are-notify-only).
- **PHP installeren** opent één lijst met installeerbare versies: eerst de ondersteunde, dan de [legacy-minors](#legacy-php-versions) (7.4 / 8.0 / 8.1), met geïnstalleerde versies gemarkeerd. Kies je een legacy-versie, dan verschijnt een waarschuwing dat die niet meer wordt ondersteund en een selectievakje **Ik begrijp het — toch installeren** dat je moet aanvinken voordat **Installeren** beschikbaar wordt. Een voortgangsvenster toont de download; je kunt het sluiten en Yerd blijft op de achtergrond installeren (de zijbalk toont de installatie en een melding laat weten wanneer die klaar is).

  <ThemedImage light="/images/php-install-light.webp" dark="/images/php-install-dark.webp" alt="Het dialoogvenster PHP installeren: ondersteunde versies 8.5 tot en met 8.2 boven de legacy-versies 8.1, 8.0 en 7.4, met legacy 8.1 gekozen en de waarschuwing dat die niet meer wordt ondersteund plus het bevestigingsvakje" />

- Kies je een versie, dan zie je de inspector ervan: de status, **Pool herstarten** (als de pool actief of mislukt is), en een `···`-menu met **Standaard maken** (uitgeschakeld voor de standaardversie en voor legacy-versies), **Bijwerken naar …** (indien beschikbaar) en **PHP … verwijderen**.
- Het raster **Instellingen** van de inspector overschrijft de [gedeelde standaarden](#tuning-php-settings) voor die versie (lege velden erven ze; zie [Configuratie per versie](#per-version-configuration)). Gewijzigde rijen krijgen een blauwe stip, en **Gedeelde waarde herstellen** maakt ze allemaal leeg. Het raster bevat ook **FPM-workers** (hoeveel PHP-workers die versie tegelijk mag draaien) en, als de build FFI bevat, **FFI in webrequests**. **Wijzigingen opslaan**, in een balk onderaan de inspector, past de velden toe die je hebt gewijzigd (wat intussen via de CLI is ingesteld blijft behouden) en herstart alleen de pool van die versie.

  <ThemedImage light="/images/php-version-settings-light.webp" dark="/images/php-version-settings-dark.webp" alt="De inspector van PHP 8.3 met twee niet-opgeslagen wijzigingen: Geheugenlimiet 1G en FPM-workers 24 gemarkeerd met blauwe stippen, de andere velden met de geërfde gedeelde waarden, en de vaste balk Wijzigingen opslaan" />

- Onder het raster registreert **Extra extensies** [eigen extensies](#custom-extensions) en bewerkt **Overige ini-directives** vrije directives (bijv. `apc.shm_size = 128M`); beide worden toegepast zodra je iets toevoegt, bewerkt of verwijdert. De sectie **Xdebug** bevat de schakelaar voor de [meegeleverde Xdebug](./xdebug), de modi en de start-trigger.
- Het paneel **Gedeelde standaarden** bewerkt de [globale ini-standaarden](#tuning-php-settings) die voor elke versie gelden, plus de FFI-schakelaar en **Alle pools herstarten**. Laat een veld leeg om de ingebouwde standaard van PHP te gebruiken; **Wijzigingen opslaan** (vast onderaan) past alleen de gewijzigde velden toe en herstart elke actieve pool.

  <ThemedImage light="/images/php-shared-defaults-light.webp" dark="/images/php-shared-defaults-dark.webp" alt="Het paneel Gedeelde standaarden: instellingen voor geheugen, uploads, uitvoering en fouten die voor elke versie gelden, de schakelaar FFI in webrequests en Alle pools herstarten" />

- Niet-opgeslagen wijzigingen worden in de lijst gemarkeerd en blijven bewaard als je tussen versies wisselt; sluit je de lade met niet-opgeslagen wijzigingen, dan wordt dat eerst gevraagd.

## Vanaf de opdrachtregel {#from-the-command-line}

### Een versie installeren {#installing-a-version}

```sh
yerd install php 8.5
```

Yerd herkent je platform (`linux`/`macos`, `x86_64`/`aarch64`), haalt het ondertekende `php.json`-manifest van Yerd op, zoekt de enige gepubliceerde build voor je platform en minor, downloadt de CLI- en FPM-tarballs, controleert elk ervan tegen de gepubliceerde SHA-256 en zet ze daarna atomisch op hun plek. Het manifest is de bron van waarheid voor wat installeerbaar is, dus een nieuwe PHP-patch is beschikbaar zodra de build-pipeline van Yerd hem publiceert.

Installaties zijn **idempotent**: draai je de opdracht opnieuw, dan wordt de map vervangen door een verse download van de huidige build. Is de versie niet gepubliceerd voor je platform, dan mislukt de installatie netjes en wordt er niets geschreven. De draaiende daemon pikt een nieuwe versie automatisch op, zonder herstart.

::: info Een versie is altijd een major.minor
Een "PHP-versie" is een `major.minor`-paar zoals `8.5`, nooit een volledige patch zoals `8.3.12`. Yerd installeert en volgt de nieuwste patch van de minor waar je om vraagt, en updates brengen je naar een nieuwere patch van diezelfde minor. Invoer is `8.5` (of `php8.5`); de major moet `5..=9` zijn, de minor `0..=99`.
:::

::: info Downloads zijn ondertekend en hash-gecontroleerd
Het `php.json`-manifest is ondertekend met een eigen minisign-sleutel waarvan de publieke helft in Yerd is ingebouwd; de daemon controleert die handtekening voordat hij het manifest vertrouwt, en controleert daarna elke gedownloade tarball tegen de SHA-256 die in het manifest staat. Omdat PHP als jou draait, zit deze controle in het kritieke pad van de installatie, niet alleen in updates.
:::

### Legacy PHP-versies {#legacy-php-versions}

Yerd biedt ook drie **niet meer ondersteunde** minors aan - **7.4**, **8.0** en **8.1** -
via een apart, onafhankelijk ondertekend `php-legacy.json`-manifest. Het is dezelfde
minisign-sleutel en dezelfde SHA-256-controle per tarball als bij `php.json`, alleen een
andere lijst.

Deze versies zijn voorbij hun upstream end-of-life en kunnen **ongepatchte
beveiligingslekken** bevatten, dus voor installatie moet je expliciet kiezen:

```sh
yerd install php 7.4 --legacy
```

`yerd install php 7.4` zonder `--legacy` weigert en toont een
waarschuwing dat de versie niet meer wordt ondersteund in plaats van te installeren. In de desktop-app toont het
dialoogvenster **PHP installeren** de legacy-minors onder een eigen kop **Legacy**;
kies je er een, dan verschijnt een waarschuwing dat die niet meer wordt ondersteund en een verplicht
bevestigingsvakje ("Ik begrijp het — toch installeren") voordat de knop Installeren
beschikbaar wordt.

Een geïnstalleerde legacy-versie heeft harde beperkingen:

- **Kan niet de globale standaard zijn.** `yerd use 7.4` wordt geweigerd; de desktop-app
  schakelt **Standaard maken** uit voor legacy-versies.
- **Geen codedekking.** `phpcover`, `php7.4cover` / `php8.0cover` / `php8.1cover`
  en `yerd coverage` geven allemaal een fout in plaats van te draaien - zie [Codedekking](./code-coverage).
- **Insights meet alleen timing.** Requests worden nog steeds getimed, maar er zijn geen
  query's, dumps of koude starts; de Insights-instellingen markeren legacy-rijen met **TE OUD: ALLEEN
  TIMING** - zie [Insights](./laravel-dumps).
- **Geen `.so`-builds van `pcov` of `yerd-dump`.** Geen van beide extensies wordt gebouwd voor EOL-PHP,
  daarom werken coverage en de extensiedata van Insights niet op legacy-versies.

Een legacy-versie **kan** nog wel aan een afzonderlijke site worden toegewezen
(`yerd use my-app 7.4`), alleen niet als globale standaard. Zie
[Versies per site](#per-site-versions).

### Meegeleverde extensies {#bundled-extensions}

De builds van Yerd bevatten de **bulk**-set extensies, zodat een echte Laravel-app
direct alles heeft wat hij nodig heeft - met onder meer **`intl`** (ICU, vereist door
de `Number`-helper van Laravel), **`sodium`**, **`mysqli`**, **`gd`**, **`imagick`**,
**`redis`**, **`opcache`** en **`swoole`**. Databasetoegang wordt gedekt door de
PDO-drivers **`pdo_mysql`**, **`pdo_pgsql`** en **`pdo_sqlite`** (dus
`PDO::getAvailableDrivers()` geeft alle drie terug), naast de native extensies `mysqli`,
`pgsql` en `sqlite3`. Coverage komt apart via `pcov` - zie
[Codedekking](./code-coverage).

De gezaghebbende lijst voor elke installatie is `php -m` (via de
[`php`-shim](#the-global-default)); de volledige set voor de huidige builds staat hieronder.
Die verandert zelden tussen patch-updates.

<details>
<summary><b>Volledige lijst meegeleverde extensies</b> (PHP 8.5; 8.4 is gelijk, zonder <code>lexbor</code> en <code>uri</code>)</summary>

Items gemarkeerd met *(core)* horen bij elke standaard PHP-build; de rest zijn de
extra's die de "bulk"-build van Yerd toevoegt. Twee extensies zijn **nieuw in PHP 8.5** en ontbreken
op 8.4, zoals aangegeven.

| Extensie | Wat het doet |
| --- | --- |
| `apcu` | Shared-memory-cache binnen het proces (APCu) om gebruikersdata te bewaren tussen de requests van een pool. |
| `bcmath` | Decimaal rekenen met willekeurige precisie, voor geldbedragen en andere exacte berekeningen. |
| `bz2` | Compressie en decompressie van bzip2-streams. |
| `calendar` | Omzetting tussen kalendersystemen (Juliaanse dagtelling, Gregoriaans, Joods, Frans). |
| `Core` | *(core)* De PHP-engine zelf: taalconstructies en ingebouwde functies. |
| `ctype` | *(core)* Snelle controles op tekenklassen, zoals `ctype_digit()` en `ctype_alpha()`. |
| `curl` | Netwerkoverdrachten via libcurl (HTTP/S, FTP en meer); de standaard-backend van Guzzle. |
| `date` | *(core)* Werken met datum en tijd, inclusief `DateTime` en tijdzonedata. |
| `dba` | Key/value-databaseabstractie boven dbm-achtige engines (GDBM en verwanten). |
| `dom` | *(core)* Boomgebaseerde DOM-API om XML- en HTML-documenten te lezen en te bewerken. |
| `event` | libevent-bindings voor event-gedreven, non-blocking I/O-loops. |
| `exif` | Leest EXIF-metadata (camera, oriëntatie, GPS) uit afbeeldingsbestanden. |
| `ffi` | Foreign Function Interface: roep native C-bibliotheken aan vanuit PHP, zoals php-vips doet met libvips. Zie [FFI en php-vips](#ffi-and-php-vips). |
| `fileinfo` | *(core)* Herkent het MIME-type van een bestand aan de inhoud in plaats van aan de naam. |
| `filter` | *(core)* Valideert en schoont data op met `filter_var()` (e-mailadressen, URL's, ints, …). |
| `ftp` | FTP-protocolondersteuning aan clientzijde. |
| `gd` | Afbeeldingen maken en bewerken: schalen, bijsnijden, tekenen en gangbare formaten omzetten. |
| `gmp` | Rekenen met gehele getallen van willekeurige precisie via GNU MP, sneller dan `bcmath` voor grote getallen. |
| `hash` | *(core)* Algemeen hashing-framework (`hash()`, HMAC) voor veel algoritmes. |
| `iconv` | *(core)* Omzetting van tekensets tussen tekstcoderingen. |
| `imagick` | ImageMagick-bindings voor geavanceerde beeldbewerking en een groot aantal formaten. |
| `imap` | Toegang tot IMAP-, POP3- en NNTP-mailboxen. |
| `intl` | Unicode/ICU-internationalisatie: opmaak van getallen en datums, collatie, transliteratie - vereist door de `Number`-helper van Laravel. |
| `json` | *(core)* JSON coderen en decoderen. |
| `ldap` | LDAP-directoryclient (OpenLDAP), inclusief paged-results-controls voor Active Directory en vergelijkbare servers. |
| `lexbor` | **Nieuw in PHP 8.5.** De Lexbor HTML5-engine achter de nieuwe `\Dom\HTMLDocument`-parser. |
| `libxml` | *(core)* De gedeelde libxml2-basis waarop de andere XML-extensies bouwen. |
| `mbstring` | Multibyte-veilige stringfuncties voor UTF-8 en andere coderingen. |
| `mysqli` | De verbeterde, complete MySQL/MariaDB-driver. |
| `mysqlnd` | De native driver-backend waarop `mysqli` en de MySQL-driver van PDO draaien. |
| `openssl` | TLS, symmetrische/asymmetrische versleuteling, handtekeningen en verwerking van X.509-certificaten. |
| `opentelemetry` | Engine-hooks waarmee OpenTelemetry code automatisch kan instrumenteren voor tracing en metrics. |
| `pcntl` | Unix-procesbeheer (fork, signalen, `waitpid`) voor CLI-workerprocessen. |
| `pcre` | *(core)* Perl-compatibele reguliere expressies, oftewel de `preg_*`-functies. |
| `PDO` | *(core)* De abstractielaag voor databasetoegang; de meegeleverde drivers dekken MySQL, PostgreSQL en SQLite. |
| `pdo_mysql` | PDO-driver voor MySQL/MariaDB. |
| `pdo_pgsql` | PDO-driver voor PostgreSQL. |
| `pdo_sqlite` | PDO-driver voor SQLite. |
| `pgsql` | Native PostgreSQL-clientbibliotheek (`pg_*`-functies op basis van libpq). |
| `Phar` | *(core)* Ondersteuning voor PHP Archive: bundel een hele applicatie in één distribueerbaar bestand. |
| `posix` | Bindings voor POSIX-systeemaanroepen (gebruikers, groepen, procesinfo) op Unix. |
| `protobuf` | Runtime voor Google Protocol Buffers voor compacte, snelle binaire (de)serialisatie. |
| `random` | *(core)* De moderne API voor willekeur (`Randomizer`-engines, `random_int()`). |
| `readline` | Interactief regels bewerken en geschiedenis voor CLI- en REPL-programma's. |
| `redis` | Client voor de in-memory datastore Redis / Valkey (phpredis). |
| `Reflection` | *(core)* Introspectie tijdens runtime van klassen, functies en attributen. |
| `session` | *(core)* Beheer van sessiestatus aan serverzijde. |
| `shmop` | Directe lees- en schrijftoegang tot shared-memory-segmenten. |
| `SimpleXML` | *(core)* Eenvoudige objectgeoriënteerde toegang tot XML-documenten. |
| `soap` | SOAP-client en -server voor XML-webservices. |
| `sockets` | Low-level BSD-sockets-API om eigen netwerkprotocollen te bouwen. |
| `sodium` | *(core)* Moderne libsodium-cryptografie: geauthenticeerde versleuteling, ondertekening en hashing. |
| `SPL` | *(core)* Standard PHP Library: datastructuurklassen, iterators en interfaces. |
| `sqlite3` | De zelfstandige, ingebedde SQLite-database-engine. |
| `standard` | *(core)* De standaard functiebibliotheek van PHP (strings, arrays, wiskunde, bestanden, URL's, …). |
| `swoole` | Async runtime op basis van coroutines en een high-performance serverframework. |
| `sysvmsg` | Interprocescommunicatie via System V-message-queues. |
| `sysvsem` | System V-semaforen om processen te coördineren. |
| `sysvshm` | Interprocescommunicatie via System V-shared-memory. |
| `tokenizer` | *(core)* Tokeniseert PHP-broncode; gebruikt door linters en tools voor statische analyse. |
| `uri` | **Nieuw in PHP 8.5.** Een ingebouwde URI-parser die de specificaties volgt (RFC 3986 en WHATWG). |
| `xml` | *(core)* Event-gebaseerde (SAX/Expat) XML-parsing. |
| `xmlreader` | *(core)* Pull-gebaseerde streaming reader voor grote XML-documenten. |
| `xmlwriter` | *(core)* Streaming writer om XML te genereren. |
| `xsl` | XSLT 1.0-stylesheettransformaties over de DOM. |
| `Zend OPcache` | Cachet gecompileerde PHP-bytecode in shared memory, zodat scripts niet bij elke request opnieuw worden geparsed (een Zend-extensie). De JIT werkt samen met `swoole`. |
| `zip` | ZIP-archieven lezen en schrijven. |
| `zlib` | gzip / deflate-streamcompressie. |

</details>

Heb je iets nodig dat niet in deze set zit? Registreer je eigen extensie met
[`yerd php ext`](#custom-extensions).

[Legacy-versies](#legacy-php-versions) (7.4 / 8.0 / 8.1) bevatten een kleinere, uniforme
set extensies die één keer is gebouwd voor alle drie de EOL-minors, zonder `ffi` en een paar
extensies die PHP 8.0+ nodig hebben of een nieuwere `swoole` dan 7.4 kan draaien.

<details>
<summary><b>Extensielijst van de legacy-builds</b> (7.4 / 8.0 / 8.1 - gelijk voor alle drie)</summary>

| Extensie | Wat het doet |
| --- | --- |
| `apcu` | Shared-memory-cache binnen het proces (APCu) om gebruikersdata te bewaren tussen de requests van een pool. |
| `bcmath` | Decimaal rekenen met willekeurige precisie, voor geldbedragen en andere exacte berekeningen. |
| `bz2` | Compressie en decompressie van bzip2-streams. |
| `calendar` | Omzetting tussen kalendersystemen (Juliaanse dagtelling, Gregoriaans, Joods, Frans). |
| `ctype` | Snelle controles op tekenklassen, zoals `ctype_digit()` en `ctype_alpha()`. |
| `curl` | Netwerkoverdrachten via libcurl (HTTP/S, FTP en meer); de standaard-backend van Guzzle. |
| `dba` | Key/value-databaseabstractie boven dbm-achtige engines (GDBM en verwanten). |
| `dom` | Boomgebaseerde DOM-API om XML- en HTML-documenten te lezen en te bewerken. |
| `event` | libevent-bindings voor event-gedreven, non-blocking I/O-loops. |
| `exif` | Leest EXIF-metadata (camera, oriëntatie, GPS) uit afbeeldingsbestanden. |
| `fileinfo` | Herkent het MIME-type van een bestand aan de inhoud in plaats van aan de naam. |
| `filter` | Valideert en schoont data op met `filter_var()` (e-mailadressen, URL's, ints, …). |
| `ftp` | FTP-protocolondersteuning aan clientzijde. |
| `gd` | Afbeeldingen maken en bewerken: schalen, bijsnijden, tekenen en gangbare formaten omzetten. |
| `gmp` | Rekenen met gehele getallen van willekeurige precisie via GNU MP, sneller dan `bcmath` voor grote getallen. |
| `iconv` | Omzetting van tekensets tussen tekstcoderingen. |
| `imagick` | ImageMagick-bindings voor geavanceerde beeldbewerking en een groot aantal formaten. |
| `imap` | Toegang tot IMAP-, POP3- en NNTP-mailboxen. |
| `intl` | Unicode/ICU-internationalisatie: opmaak van getallen en datums, collatie, transliteratie. |
| `ldap` | LDAP-directoryclient (OpenLDAP), inclusief paged-results-controls voor Active Directory en vergelijkbare servers. |
| `mbregex` | Multibyte-bewuste reguliere expressies (de `mb_ereg*`-functies). |
| `mbstring` | Multibyte-veilige stringfuncties voor UTF-8 en andere coderingen. |
| `mysqli` | De verbeterde, complete MySQL/MariaDB-driver. |
| `mysqlnd` | De native driver-backend waarop `mysqli` en de MySQL-driver van PDO draaien. |
| `opcache` | Cachet gecompileerde PHP-bytecode in shared memory, zodat scripts niet bij elke request opnieuw worden geparsed. |
| `openssl` | TLS, symmetrische/asymmetrische versleuteling, handtekeningen en verwerking van X.509-certificaten. |
| `pcntl` | Unix-procesbeheer (fork, signalen, `waitpid`) voor CLI-workerprocessen. |
| `pdo` | De abstractielaag voor databasetoegang. |
| `pdo_mysql` | PDO-driver voor MySQL/MariaDB. |
| `pdo_pgsql` | PDO-driver voor PostgreSQL. |
| `pdo_sqlite` | PDO-driver voor SQLite. |
| `pgsql` | Native PostgreSQL-clientbibliotheek (`pg_*`-functies op basis van libpq). |
| `phar` | Ondersteuning voor PHP Archive: bundel een hele applicatie in één distribueerbaar bestand. |
| `posix` | Bindings voor POSIX-systeemaanroepen (gebruikers, groepen, procesinfo) op Unix. |
| `protobuf` | Runtime voor Google Protocol Buffers voor compacte, snelle binaire (de)serialisatie. |
| `readline` | Interactief regels bewerken en geschiedenis voor CLI- en REPL-programma's. |
| `redis` | Client voor de in-memory datastore Redis / Valkey (phpredis). |
| `session` | Beheer van sessiestatus aan serverzijde. |
| `shmop` | Directe lees- en schrijftoegang tot shared-memory-segmenten. |
| `simplexml` | Eenvoudige objectgeoriënteerde toegang tot XML-documenten. |
| `soap` | SOAP-client en -server voor XML-webservices. |
| `sockets` | Low-level BSD-sockets-API om eigen netwerkprotocollen te bouwen. |
| `sodium` | Moderne libsodium-cryptografie: geauthenticeerde versleuteling, ondertekening en hashing. |
| `sqlite3` | De zelfstandige, ingebedde SQLite-database-engine. |
| `sysvmsg` | Interprocescommunicatie via System V-message-queues. |
| `sysvsem` | System V-semaforen om processen te coördineren. |
| `sysvshm` | Interprocescommunicatie via System V-shared-memory. |
| `tokenizer` | Tokeniseert PHP-broncode; gebruikt door linters en tools voor statische analyse. |
| `xml` | Event-gebaseerde (SAX/Expat) XML-parsing. |
| `xmlreader` | Pull-gebaseerde streaming reader voor grote XML-documenten. |
| `xmlwriter` | Streaming writer om XML te genereren. |
| `xsl` | XSLT 1.0-stylesheettransformaties over de DOM. |
| `zip` | ZIP-archieven lezen en schrijven. |
| `zlib` | gzip / deflate-streamcompressie. |

Weggelaten ten opzichte van de stabiele builds:

- **`opentelemetry`** - vereist PHP 8.0+, waardoor de 7.4-build meteen breekt.
- **`swoole`** - de vastgepinde `swoole`-build heeft een nieuwere PHP nodig dan 7.4 en zou
  uiteenlopen over de drie EOL-minors, dus is hij weggelaten om één uniforme
  legacy-set te houden.
- **`swoole-hook-mysql`** - hangt af van `swoole`.
- **`ffi`** - alleen de stabiele builds bevatten deze, daarom geldt de instelling
  [FFI toestaan in webrequests](#ffi-and-php-vips) niet voor legacy-versies.
- **`pcov` en `yerd-dump`** - de externe `.so`-partners uit
  [`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext) worden niet
  gebouwd voor EOL-PHP, daarom werken [coverage](./code-coverage) en de
  query's en dumps van [Insights](./laravel-dumps) niet op legacy-versies.

</details>

### Eigen extensies {#custom-extensions}

Heb je een extensie nodig die de builds van Yerd niet bevatten (een PECL-module zoals `scrypt`,
of je eigen gecompileerde `.so`), registreer die dan met `yerd php ext`. Yerd laadt hem in
**zowel** de web-runtime (FPM) als de CLI voor die versie, zodat `extension_loaded()`
`true` teruggeeft op een `.test`-route en `php -m` hem toont - vroeger liepen die twee uiteen.
Composer en de Laravel-installer draaien met dezelfde CLI-ini per versie, dus
de platformcontrole van Composer ziet de extensie ook.

```sh
yerd php ext add 8.5 /opt/homebrew/lib/php/pecl/20250925/scrypt.so
yerd php ext list
yerd php ext remove 8.5 scrypt
```

In de desktop-app doet **Extensie toevoegen** in de inspector van een versie hetzelfde: kies de `.so`, geef hem eventueel een naam, en zet **Laden als Zend-extensie** aan voor Zend-extensies.

<ThemedImage light="/images/php-add-extension-light.webp" dark="/images/php-add-extension-dark.webp" alt="Het dialoogvenster Extensie toevoegen aan PHP 8.4, met een gekozen swoole.so-pad, de naam swoole en de Zend-extensie-schakelaar uit" />

- **Extensies horen bij een PHP-versie.** Een native `.so` is gecompileerd tegen één
  PHP-*minor*, dus je registreert hem onder de versie waarvoor hij is gebouwd (`8.5` hierboven);
  hij wordt alleen voor die versie geladen.
- **Elke toevoeging wordt proefgeladen.** Voordat Yerd opslaat, laadt het de `.so` echt in
  de PHP van die versie en weigert hem als dat niet lukt - een build voor de verkeerde versie, een
  ontbrekende dependency of een Zend-extensie die zonder `--zend` is geregistreerd, mislukt met een
  duidelijke melding in plaats van je pools stilletjes te breken.
- **Zend-extensies** (zoals opcache) gebruiken `--zend`:
  `yerd php ext add 8.5 /path/ioncube_loader.so --zend`.
- **Xdebug is ingebouwd.** Registreer geen eigen `xdebug.so`: zet de
  meegeleverde aan met `yerd xdebug on` (zie [Debuggen met Xdebug](./xdebug)).
  Yerd weigert Xdebug twee keer te laden voor dezelfde versie.
- **Naamgeving.** De naam om te verwijderen is standaard de bestandsnaam van de `.so` (`scrypt` hierboven);
  overschrijf die met `--name`.
- **Ontbrekende bestanden** worden netjes afgehandeld: verdwijnt een geregistreerde `.so` later
  (bijv. omdat Homebrew bij een upgrade zijn PECL-map ophoogt), dan slaat Yerd hem over met een waarschuwing
  in plaats van de pool niet te starten, en `yerd php ext list` markeert hem met
  `(missing!)`.
- **Nu meegeleverd?** Heb je een eigen build geregistreerd van een extensie die Yerd nu
  meelevert (zoals `ldap` of `ffi`), verwijder die dan met `yerd php ext remove`. Als hij
  twee keer wordt geladen, waarschuwt PHP `Module "ldap" is already loaded`.

Een extensie toevoegen of verwijderen herstart de actieve FPM-pool van die versie om de wijziging
toe te passen. In de desktop-app staat hetzelfde register in de kaart **Extra extensies**
van de inspector van een versie op de pagina **PHP**: kies de versie in de lijst, en daarna
**Extensie toevoegen** en **Kiezen** om naar een `.so` te bladeren. Een extensie waarvan het bestand
ontbreekt, wordt gemarkeerd, en het `⋯`-menu ervan kan een bijpassende ini-directive klaarzetten. Geregistreerde
extensies worden per versie in het configbestand opgeslagen - zie de
[Configuratiereferentie](../reference/configuration#php).

### Hoe versies worden opgeslagen {#how-versions-are-stored}

Elke installatie komt in de datamap per gebruiker terecht:

```text
{data}/php/php-8.5/bin/php          # the CLI interpreter
{data}/php/php-8.5/sbin/php-fpm     # the FastCGI process manager
{data}/php/php-8.5/.yerd-version    # the exact patch installed, e.g. "8.5.6"
{data}/bin/php                      # the default-version CLI shim
{data}/bin/php8.5                   # a per-version CLI shim
```

De map is genoemd naar de **major.minor** (`php-8.5`); `.yerd-version` legt de exacte patch vast (`8.5.6`). Updatecontroles lezen die markering om te bepalen of er een nieuwere patch is. De daemon vindt geïnstalleerde versies bij het opstarten door deze map te doorlopen en elke `sbin/php-fpm` te zoeken.

### De globale standaard {#the-global-default}

Yerd heeft één **globale standaardversie**, gebruikt voor de `php`-shim in `{data}/bin/php` en als terugval voor elke site die geen eigen versie heeft vastgepind. Stel hem in met één argument:

```sh
yerd install php 8.5
yerd use 8.5
```

Een nieuwe config gebruikt standaard **PHP 8.3**, maar meestal stel je direct na het installeren je eigen in.

::: warning Legacy-versies kunnen niet de standaard zijn
Een [legacy-versie](#legacy-php-versions) (7.4 / 8.0 / 8.1) komt niet in aanmerking als
globale standaard - `yerd use 7.4` wordt al aan clientzijde geweigerd, en de desktop-app
schakelt **Standaard maken** uit voor legacy-versies. Je kunt hem nog wel aan een
afzonderlijke site vastpinnen.
:::

::: tip Zet de shim-map in je PATH
Zet `{data}/bin` (Yerd toont het exacte pad) in je `PATH`, zodat een kale `php` overeenkomt met de versie waarop je sites draaien. De kale `php`-shim bepaalt de huidige standaard tijdens het draaien, dus `yerd use` werkt meteen zonder dat je iets hoeft om te zetten.
:::

Naast de standaard-`php`-shim onderhoudt Yerd een `php<version>`-shim voor elke geïnstalleerde versie (`php8.4`, `php8.3`, ...), zodat je een specifieke versie direct kunt aanroepen, plus `phpcover`- / `php<version>cover`-shims die PHP draaien met de pcov-dekkingsdriver aan. Zie [Codedekking](./code-coverage). Elke shim draait de juiste PHP met de ini van die versie en alle [eigen extensies](#custom-extensions) die je hebt geregistreerd.

### Versies per site {#per-site-versions}

Elke site kan een eigen versie vastpinnen. Geef `yerd use` twee argumenten, een sitenaam en een versie:

```sh
yerd use my-app 8.3
```

Nu draait `my-app.test` op 8.3, terwijl elke andere site de globale standaard volgt.

| Site-instelling | Effectieve versie |
|---|---|
| Vastgepind (`yerd use <site> 8.3`) | `8.3` |
| Niet vastgepind | de globale standaard |

Haal je een pin weg, dan valt de site terug op wat op dat moment de globale standaard is.

Bekijk met `yerd sites` welke versie elke site gebruikt; die opdracht toont elke site met zijn type, PHP-versie, HTTPS-status en document root. Zie [Sites](./sites) voor parkeren en koppelen.

::: warning Pin een versie die je hebt geïnstalleerd
Pin je een site (of de standaard) vast op een niet-geïnstalleerde versie, dan is er geen FPM-binary om te starten als er een request binnenkomt. Installeer de versie eerst (`yerd install php 8.3`) en pin daarna. `yerd doctor` meldt een pool die niet kan starten.
:::

### Site-bewuste CLI: `yerd exec` en `yerd which` {#site-aware-cli-yerd-exec-and-yerd-which}

De versie van een site bepaalt hoe die wordt **geserveerd**, maar de kale `php`- en `composer`-shims gebruiken altijd de **globale standaard**. Werk je dus in een site op 8.3 terwijl je standaard 8.5 is, dan draaien `php artisan` en `composer install` op 8.5 - een andere versie dan de webrequests van de site zelf.

`yerd exec` dicht dat gat. Het draait een tool onder de versie van de site waarin je huidige map ligt:

```sh
cd ~/Sites/my-app     # served on 8.3
yerd exec php -v      # PHP 8.3.x
yerd exec php artisan migrate
yerd exec composer install
```

Alles na de tool wordt direct doorgegeven, dus een `--`-scheidingsteken is niet nodig - wat ook betekent dat de eigen flags van yerd (`--site`, `--json`) **vóór** de tool moeten staan:

```sh
yerd exec --site my-app php -v      # from anywhere
yerd exec composer show --json      # --json here belongs to Composer
```

`yerd which php` toont het absolute pad van de binary die `yerd exec` zou gebruiken, op precies dezelfde manier bepaald:

```sh
$ cd ~/Sites/my-app && yerd which php
/Users/you/Library/Application Support/io.yerd.Yerd/php/php-8.3/bin/php

$ yerd --json which php
{"path":"…/php-8.3/bin/php","version":"8.3","site":"my-app","source":"site"}
```

`source` is `site` als de versie van een site kwam en anders `default` (met `site` dan `null`), zodat scripts de twee kunnen onderscheiden.

Zo pakt de bepaling uit:

| Waar je het draait | Welke PHP |
|---|---|
| Binnen een geregistreerde site | de opgeslagen versie van die site |
| Buiten elke site | de globale standaard |
| Met `--site <name>` | de opgeslagen versie van die site, vanaf elke plek |

::: warning De versie van een gekoppelde site volgt de standaard niet
Elke geregistreerde site wordt naar een concrete versie herleid, dus `source` is `site`, zelfs voor een site waarvoor je nooit `yerd use <site> <version>` hebt gedraaid - er is geen "niet vastgepinde" status om te melden.

De twee soorten sites krijgen die versie op een andere manier, en dat is van belang als je de globale standaard wijzigt:

- **Gekoppelde** sites nemen een **momentopname** van de standaard bij het koppelen. Wijzig je de standaard later, dan verhuizen ze niet mee.
- **Geparkeerde** sites volgen de huidige standaard, tenzij je er expliciet een hebt vastgepind.

```sh
yerd link my-app      # default is 8.4 → my-app stores 8.4
yerd use 8.5          # global default moves to 8.5
php -v                # 8.5 - the bare shim follows the default
yerd exec php -v      # 8.4 - my-app is still *served* on 8.4
```

`yerd exec` doet hier het juiste: het sluit aan bij hoe de site echt draait. Maar het is bewust niet hetzelfde als "erft de standaard". Wil je een gekoppelde site ook laten verhuizen, pin hem dan expliciet vast met `yerd use my-app 8.5`. `yerd sites` toont naar welke versie elke site op dit moment wordt herleid.
:::

Twee bewuste regels voor fouten:

- **Een opgeslagen maar niet-geïnstalleerde versie is een fout**, geen stille terugval: draaien onder een niet-gerelateerde standaard-PHP zonder enige aanwijzing waarom, is erger dan stoppen. Installeer de versie (`yerd install php 8.3`) en probeer het opnieuw.
- **`--site` valt nooit terug.** Je hebt een site genoemd, dus een onbekende naam - of een daemon die niet draait om hem te herleiden - is een fout in plaats van een stille overstap naar de standaard. Zonder `--site` betekent een onbereikbare daemon gewoon "niet binnen een site", en wordt de globale standaard gebruikt - met een waarschuwing op stderr, omdat dat binnen een site anders stilletjes de verkeerde versie zou draaien.

`yerd exec composer` draait dezelfde meegeleverde phar als de `composer`-shim, alleen onder de PHP van de site (en de CLI-ini van die versie).

::: tip De shims zijn ongewijzigd
`php`, `php<version>` en `composer` gedragen zich precies als voorheen - `php` betekent overal nog steeds de globale standaard. `yerd exec` is een toevoeging, geen wijziging in wat je bestaande opdrachten doen.
:::

Omdat alles na de tool wordt doorgestuurd, komen `-h`/`--help` ook bij de tool terecht: `yerd exec composer --help` toont de help van Composer. Gebruik `yerd help exec` voor de help van de opdracht zelf. Zie de [referentie voor Exec en Which](../reference/cli/exec) voor alle flags en exitcodes.

### Versies tonen {#listing-versions}

```sh
yerd list php
```

Dit toont elke geïnstalleerde versie, markeert de standaard en geeft aan welke een nieuwere patch beschikbaar hebben. Updatemarkeringen komen standaard uit de **cache van de daemon**, dus er gaat geen netwerkverzoek uit en de opdracht is direct klaar.

| Opdracht | Wat je krijgt |
|---|---|
| `yerd list php` | Geïnstalleerde versies, standaard, gecachete updatemarkeringen (geen netwerk) |
| `yerd list php --check` | Hetzelfde, maar vraagt de distributie nu op om de updatemarkeringen te verversen |
| `yerd list php --available` | Versies die vanuit de distributie installeerbaar zijn, met geïnstalleerde versies gemarkeerd |

`--available` gaat voor `--check`. Voeg `--json` (een globale flag) toe voor machineleesbare uitvoer.

### Updates zijn alleen een melding {#updates-are-notify-only}

Yerd controleert op nieuwere **patches** van de minors die je hebt en laat je dat weten, maar installeert nooit uit zichzelf. De daemon vraagt de distributie periodiek op, vergelijkt de nieuwste patch van elke geïnstalleerde minor met de `.yerd-version`-markering, en logt bij een nieuwere patch:

```text
a newer PHP patch is available (run `yerd update php`)
```

Dit legt hij vast in de cache die `yerd list php` leest. De controle kan tegen fouten: een netwerk- of platformfout wordt stil gelogd en je gecachete status blijft ongemoeid.

Werk bij wanneer jij dat wilt:

```sh
yerd update php 8.5     # update just 8.5 to its latest patch
yerd update php         # update every installed version
```

Een update is dezelfde atomische installatie: hij gaat van `8.5.4` → `8.5.6` en springt nooit naar een andere minor. Wil je naar een andere minor, draai dan expliciet `yerd install php 8.6` en `yerd use 8.6`.

::: tip Niets wordt achter je rug om bijgewerkt
Updates zijn strikt alleen een melding. Het enige automatische netwerkverzoek is de lichte updatecontrole, die niets anders downloadt dan een overzicht. Yerd downloadt of vervangt een PHP-versie alleen als je `yerd update php` draait.
:::

### PHP-instellingen afstemmen {#tuning-php-settings}

Yerd houdt een kleine set **globale PHP-ini-standaarden** bij die op de FPM-pool van *elke*
geïnstalleerde versie worden toegepast. Stel ze in en wis ze met `set` / `unset`:

```sh
yerd set php memory_limit 512M
yerd set php upload_max_filesize 64M
yerd unset php memory_limit          # reset to PHP's built-in default
```

Alleen directives van een allowlist worden geaccepteerd (bijv. `memory_limit`,
`max_execution_time`, `upload_max_filesize`, `post_max_size`, `display_errors`,
`error_reporting`), en de waarde wordt aan clientzijde gevalideerd voordat die wordt verstuurd, zodat een
typfout een nette foutmelding geeft in plaats van een kapotte pool. De ingestelde waarden worden
teruggegeven door `yerd list php` in een `settings:`-blok. Zie de [PHP CLI-referentie](../reference/cli/php#global-php-ini-settings) voor de volledige lijst en de
[Configuratiereferentie](../reference/configuration#php) voor hoe ze worden opgeslagen
en in de FPM-config terechtkomen.

#### FFI en php-vips {#ffi-and-php-vips}

De stabiele builds (8.2+) bevatten de extensie `ffi`, dus FFI-bibliotheken zoals
[php-vips](https://github.com/libvips/php-vips) werken. De standaard van PHP,
`ffi.enable=preload`, staat FFI al toe vanaf de CLI (artisan, queue-workers,
tests), maar php-vips ondersteunt geen preloading, dus webrequests mislukken totdat je
**FFI toestaan in webrequests** aanzet:

```sh
yerd set php ffi.enable on               # every version whose build has FFI
yerd set php ffi.enable on --only 8.5    # just one version
yerd unset php ffi.enable                # back to PHP's preload default
```

Het staat standaard uit. Staat het aan, dan schrijft Yerd `php_admin_value[ffi.enable] = true`
in de FPM-pools van 8.2+-versies die FFI bevatten, en nooit in
[legacy](#legacy-php-versions)-pools. Als je het aanzet, kan sitecode native C-bibliotheken
aanroepen, dus laat het uit tenzij je het nodig hebt. Dezelfde schakelaar staat op de
pagina **PHP** van de desktop-app, en agents kunnen hem globaal instellen via de
MCP-tool `set_php_setting`.

Native bibliotheken worden niet meegeleverd. Installeer libvips zelf: `brew install vips`
op macOS, `libvips42` (of `libvips42t64`) op Debian/Ubuntu, `vips` op Fedora,
of `libvips` op Arch. De desktop-app toont een hint als FFI aan staat maar libvips
niet wordt gevonden.

### Configuratie per versie {#per-version-configuration}

Elke instelling kan ook voor één **enkele** geïnstalleerde versie worden vastgezet met de
flag `--only` - de override gaat alleen voor die versie boven de globale standaard,
en geldt voor zowel de FPM-pool als de CLI:

```sh
yerd set php memory_limit 1G --only 8.3   # only PHP 8.3 gets 1G
yerd unset php memory_limit --only 8.3    # 8.3 inherits the global value again
```

Buiten de allowlist stelt `yerd php ini` **vrije ini-directives** per
versie in - meestal de instellingen van een eigen extensie. Er een laden en
configureren kost twee opdrachten:

```sh
yerd php ext add 8.3 /opt/php/pecl/mongodb.so   # load the extension
yerd php ini set 8.3 mongodb.debug stderr       # configure it
```

Gebruik voor Xdebug in plaats daarvan de ingebouwde schakelaar: `yerd xdebug on 8.3` downloadt en
laadt hem met verstandige standaarden, en `yerd php ini` heb je alleen nodig om die
te overschrijven (zie [Debuggen met Xdebug](./xdebug#changing-the-port-and-other-settings)).

Namen en waarden van directives worden op vorm gecontroleerd, zodat ze de
gegenereerde config nooit kunnen beschadigen, maar Yerd twijfelt niet aan hun betekenis - een directive die PHP
niet kent, wordt door PHP gewoon genegeerd. Een wijziging per versie herstart alleen
de pool van die versie, en configuratie per versie blijft bewaard als je de versie verwijdert en
opnieuw installeert.

#### Poolgrootte {#pool-size}

`yerd php pool` bepaalt hoeveel PHP-workers een versie tegelijk mag draaien - de
`pm.max_children` van FPM, alleen toegepast op de webpool van die versie:

```sh
yerd php pool set 8.4 max_children 32   # raise the ceiling for PHP 8.4
yerd php pool unset 8.4 max_children    # back to the default of 16
```

De standaard is 16 en het bereik is 1 tot 1024. Yerd draait pools op aanvraag, dus
workers starten zodra requests binnenkomen in plaats van open te blijven: een hoger plafond
kost niets zolang de pool inactief is. Verhoog het als requests in de wachtrij komen
achter langlopend werk - queue-workers, parallelle testruns, of veel open
tabbladen op dezelfde site. Let op: `pm.*`-namen zijn poolinstellingen en geen
ini-directives, dus `yerd php ini` weigert ze en verwijst hiernaartoe.

In de desktop-app staat hetzelfde in de inspector van een versie op de pagina PHP: kies
een versie in de lijst voor het raster **Instellingen** (lege velden erven de
gedeelde standaarden, en **FPM-workers** is de poolgrootte), de **Extra extensies**
en de **Overige ini-directives**. Een versie waarvoor na het verwijderen nog extensies
geregistreerd zijn, blijft in de lijst staan, zodat je die registraties kunt
verwijderen. Zie de
[PHP CLI-referentie](../reference/cli/php#custom-ini-directives) voor de regels
en de denylist van directives die Yerd elders beheert.

### Overzicht van opdrachten {#command-summary}

| Opdracht | Wat het doet |
|---|---|
| `yerd install php <version>` | De nieuwste patch van een minor downloaden en installeren. |
| `yerd use <version>` | De globale standaardversie instellen (en de `php`-shim). |
| `yerd use <site> <version>` | Eén site op een versie vastpinnen. |
| `yerd exec [--site <name>] <php\|composer> [args…]` | Een tool draaien onder de eigen versie van de site in plaats van de globale standaard. |
| `yerd which [--site <name>] php` | De PHP-binary tonen die `yerd exec` zou gebruiken. |
| `yerd list php [--check]` | Geïnstalleerde versies tonen; `--check` ververst de updatemarkeringen. |
| `yerd list php --available` | Versies tonen die vanuit de distributie installeerbaar zijn. |
| `yerd update php [<version>]` | Eén (of elke) versie bijwerken naar de nieuwste patch. |
| `yerd uninstall php <version>` | De bestanden van een versie verwijderen (geblokkeerd als een site hem gebruikt). |
| `yerd restart php [<version>]` | Eén (of elke) actieve FPM-pool herstarten. |
| `yerd set php <setting> <value> [--only <version>]` | Een globale PHP-ini-standaard instellen, of met `--only` een override per versie. |
| `yerd unset php <setting> [--only <version>]` | Een globale instelling terugzetten naar de ingebouwde waarde van PHP. Met `--only` de override van één versie verwijderen, zodat de globale waarde weer geldt. |
| `yerd php ini set <version> <name> <value>` | Een vrije ini-directive (bijv. `apc.shm_size`) instellen voor één versie. |
| `yerd php ini unset <version> <name>` | Een vrije ini-directive verwijderen. |
| `yerd php ini list` | Overrides, directives en poolgroottes per versie tonen. |
| `yerd php pool set <version> max_children <n>` | Instellen hoeveel PHP-workers die versie tegelijk mag draaien (1-1024, standaard 16). |
| `yerd php pool unset <version> max_children` | Het workerplafond terugzetten naar de standaard. |
| `yerd php pool list` | Overrides, directives en poolgroottes per versie tonen. |
| `yerd php ext add <version> <path> [--zend] [--name <name>]` | Een eigen extensie (proefgeladen) registreren voor een versie. |
| `yerd php ext remove <version> <name>` | Een geregistreerde extensie verwijderen. |
| `yerd php ext list` | Geregistreerde eigen extensies tonen, gegroepeerd per versie. |
| `yerd xdebug on [<version>] [--mode …] [--trigger\|--always]` | De [meegeleverde Xdebug](./xdebug) aanzetten voor een versie (standaard-PHP als je hem weglaat). |
| `yerd xdebug off [<version>]` | Hem weer uitzetten. |
| `yerd xdebug status` | De Xdebug-status van elke geïnstalleerde versie tonen. |

Voeg `--json` toe aan een opdracht voor machineleesbare uitvoer.

## Zie ook {#related}

- [Sites](./sites) - parkeren, koppelen, en hoe een request bij een FPM-pool komt.
- [HTTPS en certificaten](./https) - vertrouwde HTTPS per site.
- [Diagnose](./diagnostics) - `yerd status` en `yerd doctor` voor als een pool niet start.
- [CLI-referentie](../reference/cli/) - elke opdracht en flag.
- [Configuratiereferentie](../reference/configuration) - waar de standaard en de pins per site op schijf staan.
- [yerd-php crate](/developer/crates/yerd-php) - de supervisor, het bepalen van versies en de interne werking van downloads.
