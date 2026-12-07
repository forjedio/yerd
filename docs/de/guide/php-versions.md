# PHP-Versionen {#php-versions}

Yerd betreibt **beliebig viele PHP-Versionen parallel** und lässt dich für jede Site wählen, welche sie nutzt. PHP ist nicht mitgeliefert, damit die Installation klein bleibt. Wenn du eine Version zum ersten Mal anforderst, lädt Yerd einen vorkompilierten, statisch gelinkten PHP-Build herunter, den Yerd selbst veröffentlicht (signiert und mit Prüfsumme), und überwacht pro Version einen PHP-FPM-Pool hinter dem [Reverse-Proxy](./sites).

## In der Desktop-App {#in-the-desktop-app}

Am schnellsten verwaltest du PHP auf der Seite **PHP** (in der Gruppe **Umgebung**) der [Desktop-App](./desktop-app#php). Sie zeigt live jede installierte Version samt den Bedienelementen, um sie zu ändern, ganz ohne Befehle, die du dir merken musst.

<ThemedImage light="/images/php-light.png" dark="/images/php-dark.png" alt="Die Seite PHP: Gemeinsame Standards sowie PHP 8.4, 8.3 und 7.4 in der Liste, ein Update-Banner für 8.3 und der Inspektor von PHP 8.4 mit Einstellungsraster, zusätzlichen Erweiterungen, ini-Direktiven und Xdebug-Schalter" />

- Die Liste beginnt mit der Zeile **Gemeinsame Standards**, danach folgen deine installierten Versionen, die neueste zuerst. Jede Version zeigt einen Chip **Standard** oder **Legacy**, ihren Patch und den Live-Zustand ihres FPM-Pools (läuft, im Leerlauf oder fehlgeschlagen), **Xdebug an**, wenn ihr Pool [Xdebug](./xdebug) lädt, und entweder einen Update-Chip (z. B. `↑ 8.4.15`) oder einen blassen Hinweis **angepasst**, wenn sie eine eigene Konfiguration hat. **Weitere Version installieren** steht am Ende. In einem schmaleren Fenster wird die Liste zur Tabelle (Spalten für Patch, FPM, Speicher (RSS), Xdebug und Update), und ein Klick auf eine Zeile öffnet ihre Details in einer Schublade.

  <ThemedImage light="/images/php-compact-light.png" dark="/images/php-compact-dark.png" alt="Die Seite PHP in einem schmaleren Fenster: eine Tabelle mit Spalten für Patch, FPM, Speicher, Xdebug und Update für jede Version" />

- **Nach Updates suchen** prüft erneut auf Patch-Updates. Stehen welche an, bietet ein Banner unter der Liste **Aktualisieren** (eine Version) oder **Alle aktualisieren** an – [Updates werden nur gemeldet](#updates-are-notify-only).
- **PHP installieren** öffnet eine Liste installierbarer Versionen: zuerst die unterstützten, dann die [Legacy-Minor-Versionen](#legacy-php-versions) (7.4 / 8.0 / 8.1), wobei installierte Versionen markiert sind. Wählst du eine Legacy-Version, erscheinen eine Warnung zum fehlenden Support und ein Kontrollkästchen **Verstanden – trotzdem installieren**, das du anhaken musst, bevor **Installieren** aktiv wird. Ein Fortschrittsdialog zeigt den Download; du kannst ihn schließen, und Yerd installiert im Hintergrund weiter (die Seitenleiste zeigt die Installation, und eine Benachrichtigung meldet, wenn sie fertig ist).

  <ThemedImage light="/images/php-install-light.png" dark="/images/php-install-dark.png" alt="Der Dialog PHP installieren: die unterstützten Versionen 8.5 bis 8.2 über den Legacy-Versionen 8.1, 8.0 und 7.4, mit ausgewählter Legacy-Version 8.1, ihrer Warnung zum fehlenden Support und dem Bestätigungs-Kontrollkästchen" />

- Wählst du eine Version, erscheint ihr Inspektor: ihr Status, **Pool neu starten** (wenn der Pool läuft oder fehlgeschlagen ist) und ein `···`-Menü mit **Als Standard** (deaktiviert für die Standardversion und für Legacy-Versionen), **Auf … aktualisieren** (falls verfügbar) und **PHP … deinstallieren**.
- Das Raster **Einstellungen** im Inspektor überschreibt die [gemeinsamen Standards](#tuning-php-settings) für diese Version (leere Felder erben sie; siehe [Konfiguration pro Version](#per-version-configuration)). Geänderte Zeilen erhalten einen blauen Punkt, und **Auf Standards zurücksetzen** leert sie alle. Das Raster enthält außerdem **FPM-Worker** (wie viele PHP-Worker diese Version gleichzeitig ausführen darf) und, wenn der Build FFI enthält, **FFI in Web-Anfragen**. **Speichern** in einer Leiste am unteren Rand des Inspektors übernimmt die geänderten Felder (was zwischenzeitlich über die CLI gesetzt wurde, bleibt erhalten) und startet nur den Pool dieser Version neu.

  <ThemedImage light="/images/php-version-settings-light.png" dark="/images/php-version-settings-dark.png" alt="Der Inspektor von PHP 8.3 mit zwei ungespeicherten Änderungen: Speicherlimit 1G und FPM-Worker 24 mit blauen Punkten markiert, die übrigen Felder zeigen die geerbten gemeinsamen Werte, dazu die fixierte Leiste Speichern" />

- Unter dem Raster registriert **Zusätzliche Erweiterungen** [eigene Erweiterungen](#custom-extensions), und **Weitere ini-Direktiven** bearbeitet frei formulierte Direktiven (z. B. `apc.shm_size = 128M`); beides wird direkt beim Hinzufügen, Bearbeiten oder Entfernen übernommen. Der Abschnitt **Xdebug** enthält den Schalter für das [mitgelieferte Xdebug](./xdebug), seine Modi und seinen Start-Trigger.
- Der Bereich **Gemeinsame Standards** bearbeitet die [globalen ini-Standards](#tuning-php-settings), die für jede Version gelten, dazu den FFI-Schalter und **Alle Pools neu starten**. Lass ein Feld leer, um PHPs eingebauten Standard zu verwenden; **Speichern** (unten fixiert) übernimmt nur die geänderten Felder und startet jeden laufenden Pool neu.

  <ThemedImage light="/images/php-shared-defaults-light.png" dark="/images/php-shared-defaults-dark.png" alt="Der Bereich Gemeinsame Standards: Einstellungen für Speicher, Uploads, Ausführung und Fehler, die für jede Version gelten, der Schalter FFI in Web-Anfragen und Alle Pools neu starten" />

- Ungespeicherte Änderungen werden in der Liste markiert und bleiben beim Wechsel zwischen Versionen erhalten; schließt du die Schublade mit ungespeicherten Änderungen, fragt Yerd vorher nach.

## Über die Kommandozeile {#from-the-command-line}

### Eine Version installieren {#installing-a-version}

```sh
yerd install php 8.5
```

Yerd erkennt deine Plattform (`linux`/`macos`, `x86_64`/`aarch64`), holt Yerds signiertes Manifest `php.json`, ermittelt den einen veröffentlichten Build für deine Plattform und Minor-Version, lädt die CLI- und FPM-Tarballs herunter, prüft jeden gegen seinen veröffentlichten SHA-256-Wert und tauscht sie dann atomar ein. Das Manifest ist die maßgebliche Quelle dafür, was installierbar ist; ein neuer PHP-Patch ist also verfügbar, sobald Yerds Build-Pipeline ihn veröffentlicht.

Installationen sind **idempotent**: Führst du sie erneut aus, wird das Verzeichnis durch einen frischen Download des aktuellen Builds ersetzt. Ist die Version für deine Plattform nicht veröffentlicht, schlägt die Installation sauber fehl und schreibt nichts. Der laufende Daemon erkennt eine neue Version automatisch, ein Neustart ist nicht nötig.

::: info Eine Version ist immer major.minor
Eine „PHP-Version“ ist ein Paar `major.minor` wie `8.5`, nie ein vollständiger Patch wie `8.3.12`. Yerd installiert und verfolgt den neuesten Patch der angeforderten Minor-Version, und Updates bringen dich auf einen neueren Patch derselben Minor-Version. Die Eingabe ist `8.5` (oder `php8.5`); major muss in `5..=9` liegen, minor in `0..=99`.
:::

::: info Downloads sind signiert und per Hash geprüft
Das Manifest `php.json` ist mit einem eigenen minisign-Schlüssel signiert, dessen öffentlicher Teil in Yerd eingebettet ist; der Daemon prüft diese Signatur, bevor er dem Manifest vertraut, und prüft dann jeden heruntergeladenen Tarball gegen den SHA-256-Wert, den das Manifest angibt. Da PHP unter deinem Benutzer läuft, gehört diese Prüfung zum kritischen Pfad der Installation, nicht nur zu Updates.
:::

### Legacy-PHP-Versionen {#legacy-php-versions}

Yerd stellt außerdem drei **nicht mehr unterstützte** Minor-Versionen bereit – **7.4**, **8.0** und **8.1** –
aus einem separaten, unabhängig signierten Manifest `php-legacy.json`. Es ist derselbe
minisign-Schlüssel und dieselbe SHA-256-Prüfung pro Tarball wie bei `php.json`, nur eine
andere Liste.

Diese Versionen haben ihr Upstream-Lebensende überschritten und können **ungepatchte
Sicherheitslücken** enthalten, daher erfordert ihre Installation eine ausdrückliche Zustimmung:

```sh
yerd install php 7.4 --legacy
```

`yerd install php 7.4` ohne `--legacy` verweigert die Installation und gibt stattdessen eine
Warnung zum fehlenden Support aus. In der Desktop-App listet der Dialog
**PHP installieren** die Legacy-Minor-Versionen unter einer eigenen Überschrift **Legacy**;
wählst du eine davon, erscheinen eine Warnung zum fehlenden Support und ein verpflichtendes
Bestätigungs-Kontrollkästchen („Verstanden – trotzdem installieren“), bevor die Schaltfläche
Installieren aktiv wird.

Eine installierte Legacy-Version unterliegt festen Einschränkungen:

- **Kann nicht der globale Standard sein.** `yerd use 7.4` wird abgelehnt; die Desktop-App
  deaktiviert **Als Standard** für Legacy-Versionen.
- **Keine Code-Coverage.** `phpcover`, `php7.4cover` / `php8.0cover` / `php8.1cover`
  und `yerd coverage` brechen alle mit einem Fehler ab, statt zu laufen – siehe [Code-Coverage](./code-coverage).
- **Insights misst nur Zeiten.** Anfragen werden weiterhin gemessen, aber es gibt keine
  Abfragen, Dumps oder Kaltstarts; die Insights-Einstellungen markieren Legacy-Zeilen
  mit **ZU ALT: NUR ZEITEN** – siehe [Insights](./laravel-dumps).
- **Keine `.so`-Builds von `pcov` oder `yerd-dump`.** Keine der beiden Erweiterungen wird für EOL-PHP
  gebaut, deshalb funktionieren Coverage und die Erweiterungsdaten von Insights auf Legacy-Versionen nicht.

Eine Legacy-Version **kann** weiterhin einer einzelnen Site zugewiesen werden
(`yerd use my-app 7.4`), nur nicht als globaler Standard. Siehe
[Versionen pro Site](#per-site-versions).

### Mitgelieferte Erweiterungen {#bundled-extensions}

Yerds Builds enthalten den **bulk**-Erweiterungssatz, damit eine echte Laravel-App
von Haus aus hat, was sie braucht – darunter **`intl`** (ICU, nötig für
Laravels `Number`-Helper), **`sodium`**, **`mysqli`**, **`gd`**, **`imagick`**,
**`redis`**, **`opcache`** und **`swoole`**. Für den Datenbankzugriff sorgen die
PDO-Treiber **`pdo_mysql`**, **`pdo_pgsql`** und **`pdo_sqlite`** (sodass
`PDO::getAvailableDrivers()` alle drei liefert) neben den nativen Erweiterungen `mysqli`,
`pgsql` und `sqlite3`. Coverage kommt separat über `pcov` – siehe
[Code-Coverage](./code-coverage).

Maßgeblich für jede Installation ist `php -m` (über den
[`php`-Shim](#the-global-default)); der vollständige Satz der aktuellen Builds steht unten.
Er ändert sich zwischen Patch-Updates selten.

<details>
<summary><b>Vollständige Liste der mitgelieferten Erweiterungen</b> (PHP 8.5; 8.4 ist identisch, nur ohne <code>lexbor</code> und <code>uri</code>)</summary>

Mit *(core)* markierte Einträge gehören zu jedem Standard-PHP-Build; die übrigen sind die
Extras, die Yerds „bulk“-Build ergänzt. Zwei Erweiterungen sind **neu in PHP 8.5** und fehlen
unter 8.4, wie vermerkt.

| Erweiterung | Was sie macht |
| --- | --- |
| `apcu` | Prozessinterner Shared-Memory-Cache (APCu), um Benutzerdaten über die Anfragen eines Pools hinweg zu speichern. |
| `bcmath` | Dezimalarithmetik mit beliebiger Genauigkeit für Geldbeträge und andere exakte Berechnungen. |
| `bz2` | Stream-Komprimierung und -Dekomprimierung mit bzip2. |
| `calendar` | Umrechnungen zwischen Kalendersystemen (Julianische Tageszählung, gregorianisch, jüdisch, französisch). |
| `Core` | *(core)* Die PHP-Engine selbst: Sprachkonstrukte und eingebaute Funktionen. |
| `ctype` | *(core)* Schnelle Zeichenklassen-Prüfungen wie `ctype_digit()` und `ctype_alpha()`. |
| `curl` | Netzwerkübertragungen über libcurl (HTTP/S, FTP und mehr); das Standard-Backend für Guzzle. |
| `date` | *(core)* Datums- und Zeitverarbeitung, einschließlich `DateTime` und Zeitzonendaten. |
| `dba` | Key/Value-Datenbankabstraktion über dbm-artige Engines (GDBM und Co.). |
| `dom` | *(core)* Baumbasierte DOM-API zum Lesen und Bearbeiten von XML- und HTML-Dokumenten. |
| `event` | libevent-Bindings für ereignisgesteuerte, nicht blockierende I/O-Schleifen. |
| `exif` | Liest in Bilddateien eingebettete EXIF-Metadaten (Kamera, Ausrichtung, GPS). |
| `ffi` | Foreign Function Interface: native C-Bibliotheken aus PHP aufrufen, wie es php-vips mit libvips tut. Siehe [FFI und php-vips](#ffi-and-php-vips). |
| `fileinfo` | *(core)* Erkennt den MIME-Typ einer Datei anhand ihres Inhalts statt ihres Namens. |
| `filter` | *(core)* Validiert und bereinigt Daten mit `filter_var()` (E-Mails, URLs, Ganzzahlen, …). |
| `ftp` | Clientseitige Unterstützung des FTP-Protokolls. |
| `gd` | Bilderzeugung und -bearbeitung: skalieren, zuschneiden, zeichnen und gängige Formate konvertieren. |
| `gmp` | Ganzzahlarithmetik mit beliebiger Genauigkeit über GNU MP, bei großen Ganzzahlen schneller als `bcmath`. |
| `hash` | *(core)* Allgemeines Hash-Framework (`hash()`, HMAC) für viele Algorithmen. |
| `iconv` | *(core)* Zeichensatzkonvertierung zwischen Textkodierungen. |
| `imagick` | ImageMagick-Bindings für fortgeschrittene Bildverarbeitung und eine große Auswahl an Formaten. |
| `imap` | Zugriff auf IMAP-, POP3- und NNTP-Postfächer. |
| `intl` | Unicode/ICU-Internationalisierung: Zahlen- und Datumsformatierung, Sortierung, Transliteration – nötig für Laravels `Number`-Helper. |
| `json` | *(core)* JSON-Kodierung und -Dekodierung. |
| `ldap` | LDAP-Verzeichnisclient (OpenLDAP), einschließlich Paged-Results-Controls für Active Directory und ähnliche Server. |
| `lexbor` | **Neu in PHP 8.5.** Die HTML5-Engine Lexbor hinter dem neuen Parser `\Dom\HTMLDocument`. |
| `libxml` | *(core)* Die gemeinsame libxml2-Grundlage, auf der die anderen XML-Erweiterungen aufbauen. |
| `mbstring` | Multibyte-sichere String-Funktionen für UTF-8 und andere Kodierungen. |
| `mysqli` | Der verbesserte, vollständige MySQL/MariaDB-Treiber. |
| `mysqlnd` | Das native Treiber-Backend, auf dem `mysqli` und der MySQL-Treiber von PDO laufen. |
| `openssl` | TLS, symmetrische/asymmetrische Verschlüsselung, Signaturen und Umgang mit X.509-Zertifikaten. |
| `opentelemetry` | Engine-Hooks, mit denen OpenTelemetry Code automatisch für Tracing und Metriken instrumentiert. |
| `pcntl` | Unix-Prozesssteuerung (fork, Signale, `waitpid`) für CLI-Worker-Prozesse. |
| `pcre` | *(core)* Perl-kompatible reguläre Ausdrücke, also die `preg_*`-Funktionen. |
| `PDO` | *(core)* Die Abstraktionsschicht für den Datenbankzugriff; die mitgelieferten Treiber decken MySQL, PostgreSQL und SQLite ab. |
| `pdo_mysql` | PDO-Treiber für MySQL/MariaDB. |
| `pdo_pgsql` | PDO-Treiber für PostgreSQL. |
| `pdo_sqlite` | PDO-Treiber für SQLite. |
| `pgsql` | Native PostgreSQL-Clientbibliothek (`pg_*`-Funktionen auf Basis von libpq). |
| `Phar` | *(core)* Unterstützung für PHP-Archive: eine ganze Anwendung in eine verteilbare Datei bündeln. |
| `posix` | POSIX-Systemaufruf-Bindings (Benutzer, Gruppen, Prozessinfos) unter Unix. |
| `protobuf` | Laufzeit für Google Protocol Buffers zur kompakten, schnellen binären (De-)Serialisierung. |
| `random` | *(core)* Die moderne Zufalls-API (`Randomizer`-Engines, `random_int()`). |
| `readline` | Interaktive Zeilenbearbeitung und Verlauf für CLI- und REPL-Programme. |
| `redis` | Client für den In-Memory-Datenspeicher Redis / Valkey (phpredis). |
| `Reflection` | *(core)* Laufzeit-Introspektion von Klassen, Funktionen und Attributen. |
| `session` | *(core)* Serverseitige Verwaltung des Sitzungszustands. |
| `shmop` | Direkter Lese-/Schreibzugriff auf Shared-Memory-Segmente. |
| `SimpleXML` | *(core)* Einfacher objektorientierter Zugriff auf XML-Dokumente. |
| `soap` | SOAP-Client und -Server für XML-Webdienste. |
| `sockets` | Low-Level-API für BSD-Sockets, um eigene Netzwerkprotokolle zu bauen. |
| `sodium` | *(core)* Moderne Kryptografie mit libsodium: authentifizierte Verschlüsselung, Signieren und Hashing. |
| `SPL` | *(core)* Standard PHP Library: Datenstruktur-Klassen, Iteratoren und Interfaces. |
| `sqlite3` | Die eigenständige, eingebettete SQLite-Datenbank-Engine. |
| `standard` | *(core)* PHPs Standard-Funktionsbibliothek (Strings, Arrays, Mathematik, Dateien, URLs, …). |
| `swoole` | Koroutinenbasierte Async-Laufzeit und leistungsstarkes Server-Framework. |
| `sysvmsg` | Interprozesskommunikation über System-V-Nachrichtenwarteschlangen. |
| `sysvsem` | System-V-Semaphoren zur Koordination von Prozessen. |
| `sysvshm` | Interprozesskommunikation über System-V-Shared-Memory. |
| `tokenizer` | *(core)* Zerlegt PHP-Quellcode in Tokens; genutzt von Lintern und Werkzeugen zur statischen Analyse. |
| `uri` | **Neu in PHP 8.5.** Ein eingebauter, spezifikationskonformer URI-Parser (RFC 3986 und WHATWG). |
| `xml` | *(core)* Ereignisbasiertes XML-Parsing (SAX/Expat). |
| `xmlreader` | *(core)* Pull-basierter Streaming-Reader für große XML-Dokumente. |
| `xmlwriter` | *(core)* Streaming-Writer zum Erzeugen von XML. |
| `xsl` | XSLT-1.0-Stylesheet-Transformationen über das DOM. |
| `Zend OPcache` | Cacht kompilierten PHP-Bytecode im Shared Memory, damit Skripte nicht bei jeder Anfrage neu geparst werden (eine Zend-Erweiterung). Der JIT funktioniert zusammen mit `swoole`. |
| `zip` | Lesen und Schreiben von ZIP-Archiven. |
| `zlib` | Stream-Komprimierung mit gzip / deflate. |

</details>

Brauchst du etwas, das nicht in diesem Satz enthalten ist? Registriere deine eigene Erweiterung mit
[`yerd php ext`](#custom-extensions).

[Legacy-Versionen](#legacy-php-versions) (7.4 / 8.0 / 8.1) enthalten einen kleineren, einheitlichen
Erweiterungssatz, der einmal für alle drei EOL-Minor-Versionen gebaut wird. Es fehlen `ffi` und einige
Erweiterungen, die PHP 8.0+ oder ein neueres `swoole` brauchen, als 7.4 ausführen kann.

<details>
<summary><b>Erweiterungsliste der Legacy-Builds</b> (7.4 / 8.0 / 8.1 – bei allen dreien identisch)</summary>

| Erweiterung | Was sie macht |
| --- | --- |
| `apcu` | Prozessinterner Shared-Memory-Cache (APCu), um Benutzerdaten über die Anfragen eines Pools hinweg zu speichern. |
| `bcmath` | Dezimalarithmetik mit beliebiger Genauigkeit für Geldbeträge und andere exakte Berechnungen. |
| `bz2` | Stream-Komprimierung und -Dekomprimierung mit bzip2. |
| `calendar` | Umrechnungen zwischen Kalendersystemen (Julianische Tageszählung, gregorianisch, jüdisch, französisch). |
| `ctype` | Schnelle Zeichenklassen-Prüfungen wie `ctype_digit()` und `ctype_alpha()`. |
| `curl` | Netzwerkübertragungen über libcurl (HTTP/S, FTP und mehr); das Standard-Backend für Guzzle. |
| `dba` | Key/Value-Datenbankabstraktion über dbm-artige Engines (GDBM und Co.). |
| `dom` | Baumbasierte DOM-API zum Lesen und Bearbeiten von XML- und HTML-Dokumenten. |
| `event` | libevent-Bindings für ereignisgesteuerte, nicht blockierende I/O-Schleifen. |
| `exif` | Liest in Bilddateien eingebettete EXIF-Metadaten (Kamera, Ausrichtung, GPS). |
| `fileinfo` | Erkennt den MIME-Typ einer Datei anhand ihres Inhalts statt ihres Namens. |
| `filter` | Validiert und bereinigt Daten mit `filter_var()` (E-Mails, URLs, Ganzzahlen, …). |
| `ftp` | Clientseitige Unterstützung des FTP-Protokolls. |
| `gd` | Bilderzeugung und -bearbeitung: skalieren, zuschneiden, zeichnen und gängige Formate konvertieren. |
| `gmp` | Ganzzahlarithmetik mit beliebiger Genauigkeit über GNU MP, bei großen Ganzzahlen schneller als `bcmath`. |
| `iconv` | Zeichensatzkonvertierung zwischen Textkodierungen. |
| `imagick` | ImageMagick-Bindings für fortgeschrittene Bildverarbeitung und eine große Auswahl an Formaten. |
| `imap` | Zugriff auf IMAP-, POP3- und NNTP-Postfächer. |
| `intl` | Unicode/ICU-Internationalisierung: Zahlen- und Datumsformatierung, Sortierung, Transliteration. |
| `ldap` | LDAP-Verzeichnisclient (OpenLDAP), einschließlich Paged-Results-Controls für Active Directory und ähnliche Server. |
| `mbregex` | Multibyte-fähige reguläre Ausdrücke (die `mb_ereg*`-Funktionen). |
| `mbstring` | Multibyte-sichere String-Funktionen für UTF-8 und andere Kodierungen. |
| `mysqli` | Der verbesserte, vollständige MySQL/MariaDB-Treiber. |
| `mysqlnd` | Das native Treiber-Backend, auf dem `mysqli` und der MySQL-Treiber von PDO laufen. |
| `opcache` | Cacht kompilierten PHP-Bytecode im Shared Memory, damit Skripte nicht bei jeder Anfrage neu geparst werden. |
| `openssl` | TLS, symmetrische/asymmetrische Verschlüsselung, Signaturen und Umgang mit X.509-Zertifikaten. |
| `pcntl` | Unix-Prozesssteuerung (fork, Signale, `waitpid`) für CLI-Worker-Prozesse. |
| `pdo` | Die Abstraktionsschicht für den Datenbankzugriff. |
| `pdo_mysql` | PDO-Treiber für MySQL/MariaDB. |
| `pdo_pgsql` | PDO-Treiber für PostgreSQL. |
| `pdo_sqlite` | PDO-Treiber für SQLite. |
| `pgsql` | Native PostgreSQL-Clientbibliothek (`pg_*`-Funktionen auf Basis von libpq). |
| `phar` | Unterstützung für PHP-Archive: eine ganze Anwendung in eine verteilbare Datei bündeln. |
| `posix` | POSIX-Systemaufruf-Bindings (Benutzer, Gruppen, Prozessinfos) unter Unix. |
| `protobuf` | Laufzeit für Google Protocol Buffers zur kompakten, schnellen binären (De-)Serialisierung. |
| `readline` | Interaktive Zeilenbearbeitung und Verlauf für CLI- und REPL-Programme. |
| `redis` | Client für den In-Memory-Datenspeicher Redis / Valkey (phpredis). |
| `session` | Serverseitige Verwaltung des Sitzungszustands. |
| `shmop` | Direkter Lese-/Schreibzugriff auf Shared-Memory-Segmente. |
| `simplexml` | Einfacher objektorientierter Zugriff auf XML-Dokumente. |
| `soap` | SOAP-Client und -Server für XML-Webdienste. |
| `sockets` | Low-Level-API für BSD-Sockets, um eigene Netzwerkprotokolle zu bauen. |
| `sodium` | Moderne Kryptografie mit libsodium: authentifizierte Verschlüsselung, Signieren und Hashing. |
| `sqlite3` | Die eigenständige, eingebettete SQLite-Datenbank-Engine. |
| `sysvmsg` | Interprozesskommunikation über System-V-Nachrichtenwarteschlangen. |
| `sysvsem` | System-V-Semaphoren zur Koordination von Prozessen. |
| `sysvshm` | Interprozesskommunikation über System-V-Shared-Memory. |
| `tokenizer` | Zerlegt PHP-Quellcode in Tokens; genutzt von Lintern und Werkzeugen zur statischen Analyse. |
| `xml` | Ereignisbasiertes XML-Parsing (SAX/Expat). |
| `xmlreader` | Pull-basierter Streaming-Reader für große XML-Dokumente. |
| `xmlwriter` | Streaming-Writer zum Erzeugen von XML. |
| `xsl` | XSLT-1.0-Stylesheet-Transformationen über das DOM. |
| `zip` | Lesen und Schreiben von ZIP-Archiven. |
| `zlib` | Stream-Komprimierung mit gzip / deflate. |

Gegenüber den stabilen Builds entfallen:

- **`opentelemetry`** – erfordert PHP 8.0+, was den 7.4-Build komplett scheitern lässt.
- **`swoole`** – der festgelegte `swoole`-Build braucht ein neueres PHP als 7.4 und würde
  sich über die drei EOL-Minor-Versionen aufspalten, daher entfällt er zugunsten eines einheitlichen
  Legacy-Satzes.
- **`swoole-hook-mysql`** – hängt von `swoole` ab.
- **`ffi`** – nur die stabilen Builds enthalten es, deshalb gilt die Einstellung
  [FFI in Web-Anfragen erlauben](#ffi-and-php-vips) nicht für Legacy-Versionen.
- **`pcov` und `yerd-dump`** – die externen `.so`-Partner aus
  [`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext) werden nicht
  für EOL-PHP gebaut, deshalb funktionieren [Coverage](./code-coverage) sowie Abfragen und Dumps in
  [Insights](./laravel-dumps) auf Legacy-Versionen nicht.

</details>

### Eigene Erweiterungen {#custom-extensions}

Wenn du eine Erweiterung brauchst, die Yerds Builds nicht enthalten (ein PECL-Modul wie `scrypt`
oder deine eigene kompilierte `.so`), registriere sie mit `yerd php ext`. Yerd lädt sie in
**beide** Laufzeiten dieser Version, Web (FPM) und CLI, sodass `extension_loaded()`
auf einer `.test`-Route `true` liefert und `php -m` sie auflistet – früher wichen die beiden voneinander ab.
Composer und der Laravel-Installer laufen mit derselben CLI-ini pro Version, sodass
auch die Plattformprüfung von Composer die Erweiterung sieht.

```sh
yerd php ext add 8.5 /opt/homebrew/lib/php/pecl/20250925/scrypt.so
yerd php ext list
yerd php ext remove 8.5 scrypt
```

In der Desktop-App macht **Erweiterung hinzufügen** im Inspektor einer Version dasselbe: Wähle die `.so`, gib ihr optional einen Namen und schalte für Zend-Erweiterungen **Als Zend-Erweiterung laden** ein.

<ThemedImage light="/images/php-add-extension-light.png" dark="/images/php-add-extension-dark.png" alt="Der Dialog zum Hinzufügen einer Erweiterung zu PHP 8.4, mit gewähltem swoole.so-Pfad, dem Namen swoole und ausgeschaltetem Zend-Erweiterungs-Schalter" />

- **Erweiterungen gehören zu einer PHP-Version.** Eine native `.so` wird gegen eine
  PHP-*Minor*-Version kompiliert, daher registrierst du sie unter der Version, für die sie gebaut wurde (oben `8.5`);
  sie wird nur für diese Version geladen.
- **Jedes Hinzufügen wird per Ladeprobe geprüft.** Vor dem Speichern lädt Yerd die `.so` tatsächlich in
  das PHP dieser Version und lehnt sie ab, wenn sie sich nicht laden lässt – ein Build für die falsche Version, eine
  fehlende Abhängigkeit oder eine ohne `--zend` registrierte Zend-Erweiterung scheitert mit einer
  klaren Meldung, statt deine Pools stillschweigend kaputtzumachen.
- **Zend-Erweiterungen** (wie opcache) nutzen `--zend`:
  `yerd php ext add 8.5 /path/ioncube_loader.so --zend`.
- **Xdebug ist eingebaut.** Registriere keine eigene `xdebug.so`: Schalte das
  mitgelieferte mit `yerd xdebug on` ein (siehe [Debuggen mit Xdebug](./xdebug)).
  Yerd weigert sich, Xdebug für dieselbe Version zweimal zu laden.
- **Benennung.** Der Name zum Entfernen ist standardmäßig der Dateiname der `.so` (oben `scrypt`);
  mit `--name` legst du einen anderen fest.
- **Fehlende Dateien** werden sauber behandelt: Verschwindet eine registrierte `.so` später
  (z. B. weil Homebrew beim Upgrade sein PECL-Verzeichnis ändert), überspringt Yerd sie mit einer Warnung,
  statt den Pool nicht zu starten, und `yerd php ext list` markiert sie mit
  `(missing!)`.
- **Inzwischen mitgeliefert?** Hast du einen eigenen Build einer Erweiterung registriert, die Yerd inzwischen
  mitliefert (etwa `ldap` oder `ffi`), entferne ihn mit `yerd php ext remove`. Wird sie
  doppelt geladen, warnt PHP `Module "ldap" is already loaded`.

Das Hinzufügen oder Entfernen einer Erweiterung startet den laufenden FPM-Pool dieser Version neu, um es
anzuwenden. In der Desktop-App liegt dieselbe Registry in der Karte **Zusätzliche Erweiterungen**
im Inspektor einer Version auf der Seite **PHP**: Wähle die Version in der Liste, dann
**Erweiterung hinzufügen** und **Wählen**, um eine `.so` auszusuchen. Eine Erweiterung, deren Datei
fehlt, wird markiert, und ihr `⋯`-Menü kann eine passende ini-Direktive vorbelegen. Registrierte
Erweiterungen werden pro Version in der Konfigurationsdatei gespeichert – siehe die
[Konfigurationsreferenz](../reference/configuration#php).

### Wie Versionen gespeichert werden {#how-versions-are-stored}

Jede Installation landet im benutzerspezifischen Datenverzeichnis:

```text
{data}/php/php-8.5/bin/php          # the CLI interpreter
{data}/php/php-8.5/sbin/php-fpm     # the FastCGI process manager
{data}/php/php-8.5/.yerd-version    # the exact patch installed, e.g. "8.5.6"
{data}/bin/php                      # the default-version CLI shim
{data}/bin/php8.5                   # a per-version CLI shim
```

Das Verzeichnis ist nach **major.minor** benannt (`php-8.5`); `.yerd-version` hält den genauen Patch fest (`8.5.6`). Die Update-Prüfung liest diese Markierung, um zu entscheiden, ob ein neuerer Patch existiert. Der Daemon findet die installierten Versionen beim Start, indem er dieses Verzeichnis durchgeht und jeweils `sbin/php-fpm` sucht.

### Der globale Standard {#the-global-default}

Yerd hat eine **globale Standardversion**, die für den `php`-Shim unter `{data}/bin/php` und als Ausweichversion für jede Site gilt, die keine eigene festgelegt hat. Setze sie mit einem Argument:

```sh
yerd install php 8.5
yerd use 8.5
```

Eine neue Konfiguration verwendet standardmäßig **PHP 8.3**, meist setzt du aber direkt nach der Installation deine eigene.

::: warning Legacy-Versionen können nicht der Standard sein
Eine [Legacy-Version](#legacy-php-versions) (7.4 / 8.0 / 8.1) kommt als
globaler Standard nicht infrage – `yerd use 7.4` wird schon clientseitig abgelehnt, und die Desktop-App
deaktiviert **Als Standard** für Legacy-Versionen. Für eine einzelne Site kann sie
weiterhin festgelegt werden.
:::

::: tip Nimm das Shim-Verzeichnis in deinen PATH auf
Lege `{data}/bin` (Yerd gibt den genauen Pfad aus) in deinen `PATH`, damit ein einfaches `php` der Version entspricht, mit der deine Sites laufen. Der einfache `php`-Shim ermittelt den aktuellen Standard zur Laufzeit, daher wirkt `yerd use` sofort, ohne dass etwas umgestellt werden muss.
:::

Neben dem Standard-Shim `php` pflegt Yerd für jede installierte Version einen Shim `php<version>` (`php8.4`, `php8.3`, ...), damit du eine bestimmte Version direkt erreichst, außerdem die Shims `phpcover` / `php<version>cover`, die PHP mit aktiviertem pcov-Coverage-Treiber ausführen. Siehe [Code-Coverage](./code-coverage). Jeder Shim startet das richtige PHP mit der ini dieser Version und allen [eigenen Erweiterungen](#custom-extensions), die du registriert hast.

### Versionen pro Site {#per-site-versions}

Jede Site kann ihre eigene Version festlegen. Übergib `yerd use` zwei Argumente, einen Site-Namen und eine Version:

```sh
yerd use my-app 8.3
```

Jetzt läuft `my-app.test` mit 8.3, während alle anderen Sites dem globalen Standard folgen.

| Site-Einstellung | Wirksame Version |
|---|---|
| Festgelegt (`yerd use <site> 8.3`) | `8.3` |
| Nicht festgelegt | der globale Standard |

Hebst du eine Festlegung auf, nutzt die Site wieder den jeweils aktuellen globalen Standard.

Was jede Site verwendet, prüfst du mit `yerd sites`; es listet jede Site mit ihrer Art, PHP-Version, ihrem HTTPS-Status und Dokument-Root. Zum Parken und Verknüpfen siehe [Sites](./sites).

::: warning Lege nur eine installierte Version fest
Legst du eine Site (oder den Standard) auf eine nicht installierte Version fest, gibt es kein FPM-Binary, das beim Eintreffen einer Anfrage starten könnte. Installiere sie zuerst (`yerd install php 8.3`) und lege sie dann fest. `yerd doctor` meldet einen Pool, der nicht starten kann.
:::

### Site-bewusste CLI: `yerd exec` und `yerd which` {#site-aware-cli-yerd-exec-and-yerd-which}

Die Version einer Site bestimmt, wie sie **ausgeliefert** wird, aber die einfachen Shims `php` und `composer` nutzen immer den **globalen Standard**. Bist du also in einer Site mit 8.3, während dein Standard 8.5 ist, laufen `php artisan` und `composer install` mit 8.5 – einer anderen Version als die Web-Anfragen der Site.

`yerd exec` schließt diese Lücke. Es führt ein Werkzeug mit der Version der Site aus, in der dein aktuelles Verzeichnis liegt:

```sh
cd ~/Sites/my-app     # served on 8.3
yerd exec php -v      # PHP 8.3.x
yerd exec php artisan migrate
yerd exec composer install
```

Alles nach dem Werkzeug wird direkt durchgereicht, ein Trenner `--` ist also nicht nötig – das heißt aber auch, dass yerds eigene Flags (`--site`, `--json`) **vor** dem Werkzeug stehen müssen:

```sh
yerd exec --site my-app php -v      # from anywhere
yerd exec composer show --json      # --json here belongs to Composer
```

`yerd which php` gibt den absoluten Pfad des Binarys aus, das `yerd exec` verwenden würde, auf genau dieselbe Weise ermittelt:

```sh
$ cd ~/Sites/my-app && yerd which php
/Users/you/Library/Application Support/io.yerd.Yerd/php/php-8.3/bin/php

$ yerd --json which php
{"path":"…/php-8.3/bin/php","version":"8.3","site":"my-app","source":"site"}
```

`source` ist `site`, wenn die Version von einer Site stammt, und sonst `default` (dann mit `site` gleich `null`), sodass Skripte beides unterscheiden können.

So fällt die Auflösung aus:

| Wo du es ausführst | Welches PHP |
|---|---|
| In einer registrierten Site | die gespeicherte Version dieser Site |
| Außerhalb jeder Site | der globale Standard |
| Mit `--site <name>` | die gespeicherte Version dieser Site, von überall |

::: warning Die Version einer verknüpften Site folgt nicht dem Standard
Jede registrierte Site wird zu einer konkreten Version aufgelöst, daher ist `source` auch dann `site`, wenn du für sie nie `yerd use <site> <version>` ausgeführt hast – es gibt keinen „nicht festgelegten“ Zustand, den man melden könnte.

Die beiden Site-Arten kommen auf unterschiedliche Weise zu dieser Version, was wichtig wird, wenn du den globalen Standard änderst:

- **Verknüpfte** Sites übernehmen den Standard beim Verknüpfen als **Momentaufnahme**. Eine spätere Änderung des Standards verschiebt sie nicht.
- **Geparkte** Sites folgen dem aktuellen Standard, sofern du keine Version ausdrücklich festgelegt hast.

```sh
yerd link my-app      # default is 8.4 → my-app stores 8.4
yerd use 8.5          # global default moves to 8.5
php -v                # 8.5 - the bare shim follows the default
yerd exec php -v      # 8.4 - my-app is still *served* on 8.4
```

`yerd exec` liegt hier richtig: Es entspricht dem, wie die Site tatsächlich läuft. Das ist aber bewusst nicht dasselbe wie „erbt den Standard“. Um auch eine verknüpfte Site umzustellen, lege die Version ausdrücklich mit `yerd use my-app 8.5` fest. `yerd sites` zeigt, wozu jede Site aktuell aufgelöst wird.
:::

Zwei bewusste Fehlerregeln:

- **Eine gespeicherte, aber nicht installierte Version ist ein Fehler**, kein stiller Rückfall: Ohne jeden Hinweis unter einem fremden Standard-PHP zu laufen, ist schlimmer als abzubrechen. Installiere sie (`yerd install php 8.3`) und versuche es erneut.
- **`--site` fällt nie zurück.** Du hast eine Site genannt, daher ist ein unbekannter Name – oder ein Daemon, der nicht läuft und sie nicht auflösen kann – ein Fehler statt eines stillen Wechsels zum Standard. Ohne `--site` bedeutet ein nicht erreichbarer Daemon nur „nicht in einer Site“, und der globale Standard wird verwendet – mit einer Warnung auf stderr, denn innerhalb einer Site würde sonst stillschweigend die falsche Version laufen.

`yerd exec composer` führt dasselbe mitgelieferte phar aus wie der `composer`-Shim, nur mit dem PHP der Site (und der CLI-ini dieser Version).

::: tip Die Shims bleiben unverändert
`php`, `php<version>` und `composer` verhalten sich genau wie bisher – `php` bedeutet überall weiterhin den globalen Standard. `yerd exec` ist eine Ergänzung und ändert nichts daran, was deine bestehenden Befehle tun.
:::

Da alles nach dem Werkzeug weitergereicht wird, landen auch `-h`/`--help` beim Werkzeug: `yerd exec composer --help` zeigt die Hilfe von Composer. Für die Hilfe des Befehls selbst nutze `yerd help exec`. Alle Flags und Exit-Codes findest du in der [Referenz zu Exec und Which](../reference/cli/exec).

### Versionen auflisten {#listing-versions}

```sh
yerd list php
```

Das zeigt jede installierte Version, markiert den Standard und kennzeichnet Versionen, für die ein neuerer Patch verfügbar ist. Die Update-Markierungen kommen standardmäßig aus dem **Cache des Daemons**, daher gibt es keinen Netzwerkaufruf, und der Befehl antwortet sofort.

| Befehl | Was du bekommst |
|---|---|
| `yerd list php` | Installierte Versionen, Standard, zwischengespeicherte Update-Markierungen (kein Netzwerk) |
| `yerd list php --check` | Dasselbe, fragt aber jetzt die Distribution ab, um die Update-Markierungen aufzufrischen |
| `yerd list php --available` | Aus der Distribution installierbare Versionen, installierte sind markiert |

`--available` hat Vorrang vor `--check`. Ergänze `--json` (ein globales Flag) für maschinenlesbare Ausgabe.

### Updates werden nur gemeldet {#updates-are-notify-only}

Yerd prüft auf neuere **Patches** deiner Minor-Versionen und informiert dich darüber, installiert aber nie von selbst. Der Daemon fragt regelmäßig die Distribution ab, vergleicht den neuesten Patch jeder installierten Minor-Version mit ihrer Markierung `.yerd-version` und protokolliert bei einem neueren Patch:

```text
a newer PHP patch is available (run `yerd update php`)
```

Das hält er im Cache fest, den `yerd list php` liest. Die Abfrage ist fehlertolerant: Ein Netzwerk- oder Plattformfehler wird still protokolliert, und dein zwischengespeicherter Zustand bleibt unberührt.

Aktualisiere, wann es dir passt:

```sh
yerd update php 8.5     # update just 8.5 to its latest patch
yerd update php         # update every installed version
```

Ein Update ist derselbe atomare Installationsablauf: Es bringt dich von `8.5.4` → `8.5.6` und springt nie zu einer anderen Minor-Version. Um die Minor-Version zu wechseln, führe ausdrücklich `yerd install php 8.6` und `yerd use 8.6` aus.

::: tip Nichts aktualisiert sich hinter deinem Rücken
Updates werden ausschließlich gemeldet. Der einzige automatische Netzwerkaufruf ist die leichtgewichtige Update-Prüfung, die nichts als eine Verzeichnisliste herunterlädt. Yerd lädt oder tauscht eine PHP-Version nur, wenn du `yerd update php` ausführst.
:::

### PHP-Einstellungen anpassen {#tuning-php-settings}

Yerd pflegt einen kleinen Satz **globaler PHP-ini-Standards**, die auf den FPM-Pool *jeder*
installierten Version angewendet werden. Setze und entferne sie mit `set` / `unset`:

```sh
yerd set php memory_limit 512M
yerd set php upload_max_filesize 64M
yerd unset php memory_limit          # reset to PHP's built-in default
```

Nur Direktiven aus einer Positivliste werden akzeptiert (z. B. `memory_limit`,
`max_execution_time`, `upload_max_filesize`, `post_max_size`, `display_errors`,
`error_reporting`), und der Wert wird clientseitig geprüft, bevor er gesendet wird, sodass ein
Tippfehler einen sauberen Fehler statt eines kaputten Pools ergibt. Die konfigurierten Werte gibt
`yerd list php` in einem Block `settings:` aus. Die vollständige Liste findest du in der [PHP-CLI-Referenz](../reference/cli/php#global-php-ini-settings),
und wie die Werte gespeichert und in die FPM-Konfiguration geschrieben werden, in der
[Konfigurationsreferenz](../reference/configuration#php).

#### FFI und php-vips {#ffi-and-php-vips}

Die stabilen Builds (8.2+) enthalten die Erweiterung `ffi`, sodass FFI-Bibliotheken wie
[php-vips](https://github.com/libvips/php-vips) funktionieren. PHPs Standard
`ffi.enable=preload` erlaubt FFI bereits in der CLI (artisan, Queue-Worker,
Tests), aber php-vips unterstützt kein Preloading, daher schlagen Web-Anfragen fehl, bis du
**FFI in Web-Anfragen erlauben** einschaltest:

```sh
yerd set php ffi.enable on               # every version whose build has FFI
yerd set php ffi.enable on --only 8.5    # just one version
yerd unset php ffi.enable                # back to PHP's preload default
```

Standardmäßig ist es aus. Ist es an, schreibt Yerd `php_admin_value[ffi.enable] = true`
in die FPM-Pools der Versionen ab 8.2, die FFI enthalten, und nie in
[Legacy](#legacy-php-versions)-Pools. Damit kann Site-Code native C-Bibliotheken
aufrufen, also lass es aus, wenn du es nicht brauchst. Derselbe Schalter liegt auf der
Seite **PHP** der Desktop-App, und Agenten können ihn global über das
MCP-Werkzeug `set_php_setting` setzen.

Native Bibliotheken sind nicht mitgeliefert. Installiere libvips selbst: `brew install vips`
unter macOS, `libvips42` (oder `libvips42t64`) unter Debian/Ubuntu, `vips` unter Fedora
oder `libvips` unter Arch. Die Desktop-App zeigt einen Hinweis, wenn FFI an ist, libvips
aber nicht gefunden wird.

### Konfiguration pro Version {#per-version-configuration}

Jede Einstellung lässt sich mit dem Flag `--only` auch für eine **einzelne** installierte Version
festlegen – der Override hat nur für diese Version Vorrang vor dem globalen Standard
und gilt sowohl für ihren FPM-Pool als auch für ihre CLI:

```sh
yerd set php memory_limit 1G --only 8.3   # only PHP 8.3 gets 1G
yerd unset php memory_limit --only 8.3    # 8.3 inherits the global value again
```

Über die Positivliste hinaus setzt `yerd php ini` **frei formulierte ini-Direktiven** pro
Version – typischerweise die Einstellungen einer eigenen Erweiterung. Eine Erweiterung zu laden und
zu konfigurieren sind zwei Befehle:

```sh
yerd php ext add 8.3 /opt/php/pecl/mongodb.so   # load the extension
yerd php ini set 8.3 mongodb.debug stderr       # configure it
```

Für Xdebug nutzt du stattdessen den eingebauten Schalter: `yerd xdebug on 8.3` lädt es herunter und
bindet es mit sinnvollen Standards ein, und `yerd php ini` brauchst du nur, um diese zu überschreiben
(siehe [Debuggen mit Xdebug](./xdebug#changing-the-port-and-other-settings)).

Namen und Werte von Direktiven werden auf ihre Form geprüft, damit sie die erzeugte Konfiguration
nie beschädigen können, aber Yerd hinterfragt ihre Bedeutung nicht – eine Direktive, die PHP
nicht kennt, ignoriert PHP einfach. Eine Änderung pro Version startet nur den Pool dieser Version
neu, und die Konfiguration pro Version übersteht das Deinstallieren und
erneute Installieren der Version.

#### Pool-Größe {#pool-size}

`yerd php pool` legt fest, wie viele PHP-Worker eine Version gleichzeitig ausführen darf – FPMs
`pm.max_children`, nur für den Web-Pool dieser Version:

```sh
yerd php pool set 8.4 max_children 32   # raise the ceiling for PHP 8.4
yerd php pool unset 8.4 max_children    # back to the default of 16
```

Der Standard ist 16, der Bereich 1 bis 1024. Yerd betreibt Pools bei Bedarf, daher
starten Worker erst, wenn Anfragen eintreffen, statt offen gehalten zu werden: Eine höhere Obergrenze
kostet nichts, solange der Pool im Leerlauf ist. Erhöhe sie, wenn sich Anfragen hinter
lang laufender Arbeit stauen – Queue-Worker, parallele Testläufe oder viele offene
Tabs, die dieselbe Site aufrufen. Beachte, dass `pm.*`-Namen Pool-Einstellungen und keine
ini-Direktiven sind; `yerd php ini` lehnt sie daher ab und verweist hierher.

In der Desktop-App liegt dasselbe im Inspektor einer Version auf der Seite PHP: Wähle
eine Version in der Liste, um ihr Raster **Einstellungen** zu sehen (leere Felder erben die
gemeinsamen Standards, und **FPM-Worker** ist die Pool-Größe), ihre **Zusätzlichen Erweiterungen**
und ihre **Weiteren ini-Direktiven**. Eine Version, für die nach der Deinstallation noch Erweiterungen
registriert sind, bleibt in der Liste, damit sich diese Registrierungen
entfernen lassen. Die Regeln und die Sperrliste der Direktiven, die Yerd an anderer Stelle verwaltet, findest du in der
[PHP-CLI-Referenz](../reference/cli/php#custom-ini-directives).

### Befehlsübersicht {#command-summary}

| Befehl | Was er macht |
|---|---|
| `yerd install php <version>` | Den neuesten Patch einer Minor-Version herunterladen und installieren. |
| `yerd use <version>` | Die globale Standardversion setzen (und den `php`-Shim). |
| `yerd use <site> <version>` | Eine Site auf eine Version festlegen. |
| `yerd exec [--site <name>] <php\|composer> [args…]` | Ein Werkzeug mit der eigenen Version der Site statt dem globalen Standard ausführen. |
| `yerd which [--site <name>] php` | Das PHP-Binary ausgeben, das `yerd exec` verwenden würde. |
| `yerd list php [--check]` | Installierte Versionen auflisten; `--check` frischt die Update-Markierungen auf. |
| `yerd list php --available` | Aus der Distribution installierbare Versionen auflisten. |
| `yerd update php [<version>]` | Eine (oder alle) Versionen auf den neuesten Patch aktualisieren. |
| `yerd uninstall php <version>` | Die Dateien einer Version entfernen (blockiert, wenn eine Site sie nutzt). |
| `yerd restart php [<version>]` | Einen (oder alle) laufenden FPM-Pools neu starten. |
| `yerd set php <setting> <value> [--only <version>]` | Einen globalen PHP-ini-Standard setzen, oder mit `--only` einen Override pro Version. |
| `yerd unset php <setting> [--only <version>]` | Eine globale Einstellung auf PHPs eingebauten Wert zurücksetzen. Mit `--only` den Override einer Version entfernen, sodass wieder der globale Wert gilt. |
| `yerd php ini set <version> <name> <value>` | Eine frei formulierte ini-Direktive (z. B. `apc.shm_size`) für eine Version setzen. |
| `yerd php ini unset <version> <name>` | Eine frei formulierte ini-Direktive entfernen. |
| `yerd php ini list` | Overrides, Direktiven und Pool-Größen pro Version anzeigen. |
| `yerd php pool set <version> max_children <n>` | Festlegen, wie viele PHP-Worker diese Version gleichzeitig ausführen darf (1-1024, Standard 16). |
| `yerd php pool unset <version> max_children` | Die Worker-Obergrenze auf den Standard zurücksetzen. |
| `yerd php pool list` | Overrides, Direktiven und Pool-Größen pro Version anzeigen. |
| `yerd php ext add <version> <path> [--zend] [--name <name>]` | Eine eigene Erweiterung (per Ladeprobe geprüft) für eine Version registrieren. |
| `yerd php ext remove <version> <name>` | Eine registrierte Erweiterung entfernen. |
| `yerd php ext list` | Registrierte eigene Erweiterungen auflisten, nach Version gruppiert. |
| `yerd xdebug on [<version>] [--mode …] [--trigger\|--always]` | Das [mitgelieferte Xdebug](./xdebug) für eine Version einschalten (ohne Angabe die Standard-PHP-Version). |
| `yerd xdebug off [<version>]` | Es wieder ausschalten. |
| `yerd xdebug status` | Den Xdebug-Zustand jeder installierten Version anzeigen. |

Ergänze bei jedem Befehl `--json` für maschinenlesbare Ausgabe.

## Siehe auch {#related}

- [Sites](./sites) – Parken, Verknüpfen und wie eine Anfrage einen FPM-Pool erreicht.
- [HTTPS und Zertifikate](./https) – vertrauenswürdiges HTTPS pro Site.
- [Diagnose](./diagnostics) – `yerd status` und `yerd doctor`, wenn ein Pool nicht starten will.
- [CLI-Referenz](../reference/cli/) – jeder Befehl und jedes Flag.
- [Konfigurationsreferenz](../reference/configuration) – wo der Standard und die Festlegungen pro Site auf der Festplatte liegen.
- [Crate yerd-php](/developer/crates/yerd-php) – der Supervisor, die Versionsauflösung und die Download-Interna.
