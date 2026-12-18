# PHP {#php}

Yerd lädt vorkompilierte statische PHP-Builds herunter und betreibt für jede installierte Version einen FPM-Pool. Die Anleitung [PHP-Versionen](../../guide/php-versions) behandelt das ausführlich.

## Die Version wählen {#choosing-the-version}

Der Befehl `use` verhält sich je nach Anzahl der Argumente unterschiedlich:

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd use <VERSION>` | Den **globalen** Standard setzen: den `php`-Shim im Terminal und die Ausweichversion der Sites. | `yerd use 8.5` |
| `yerd use <SITE> <VERSION>` | Die PHP-Version einer einzelnen benannten Site setzen. | `yerd use blog 8.3` |
| `yerd use <SITE> --default` | Die Festlegung einer Site aufheben, damit sie dem globalen Standard folgt. | `yerd use blog --default` |

```sh
yerd use 8.5          # global default for the `php` shim and new sites
yerd use blog 8.3     # pin one site to 8.3
```

Nach einem erfolgreichen globalen `yerd use <version>` (nur bei menschenlesbarer Ausgabe) gibt `yerd` einen Hinweis aus, in welchem Verzeichnis der verwaltete `php`-Shim liegt, und warnt, wenn ein anderes `php` früher in deinem `PATH` gefunden wird und ihn verdecken würde.

::: warning `yerd use` lehnt eine Legacy-Version als Standard ab
`yerd use <VERSION>` wird für eine nicht mehr unterstützte [Legacy-Version](../../guide/php-versions#legacy-php-versions)
(7.4 / 8.0 / 8.1) abgelehnt: Legacy-Versionen können nicht der globale Standard sein. `yerd use <SITE> <VERSION>`
akzeptiert eine solche Version weiterhin und legt sie nur für diese Site fest.
:::

## Installierte Versionen verwalten {#managing-installed-versions}

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd install php <VERSION> [--legacy]` | Eine PHP-Version installieren (lädt einen vorkompilierten statischen Build herunter). | `yerd install php 8.5` |
| `yerd uninstall php <VERSION>` | Eine PHP-Version deinstallieren (entfernt ihre Dateien; wird verweigert, wenn sie in Gebrauch ist). | `yerd uninstall php 8.3` |
| `yerd update php [VERSION]` | Eine PHP-Version auf das neueste Release aktualisieren. Lass die Version weg, um jede installierte Version zu aktualisieren. | `yerd update php` |
| `yerd restart php [VERSION]` | Einen PHP-FPM-Pool neu starten. Lass die Version weg, um alle laufenden Pools neu zu starten. | `yerd restart php 8.5` |
| `yerd list php [--check] [--available]` | Installierte PHP-Versionen und den globalen Standard auflisten. | `yerd list php` |

```sh
yerd install php 8.5      # download + run an 8.5 FPM pool
yerd update php           # update all installed versions to latest
yerd update php 8.5       # update just 8.5
yerd restart php          # restart every running pool
yerd uninstall php 8.3    # remove 8.3 (refused if a site still uses it)
```

### Das Flag `--legacy` {#the-legacy-flag}

`7.4`, `8.0` und `8.1` sind nicht mehr unterstützte [Legacy-Versionen](../../guide/php-versions#legacy-php-versions),
die aus einem eigenen Manifest kommen. Um eine davon zu installieren, ist das ausdrückliche Flag `--legacy` nötig:

```sh
yerd install php 7.4 --legacy
```

Ohne `--legacy` gibt `yerd install php 7.4` eine Warnung zum fehlenden Support
aus und verweigert die Installation. Für eine unterstützte Version bewirkt
`--legacy` nichts (es wird akzeptiert, ist aber unnötig).

### Flags von `yerd list php` {#yerd-list-php-flags}

| Flag | Beschreibung |
| --- | --- |
| `--check` | Jetzt bei der Distribution nachfragen, um den Status „Update verfügbar“ zu aktualisieren. Ohne das Flag kommt der Status aus dem Cache des Daemons (ohne Netzwerk). |
| `--available` | Stattdessen die aus der Distribution installierbaren Versionen auflisten und bereits installierte markieren. **Hat Vorrang vor `--check`.** |

```sh
yerd list php                 # installed versions, from cache (no network)
yerd list php --check         # installed versions, freshly checking for updates
yerd list php --available     # everything installable, tagging what you have
```

Installierte Versionen werden eine pro Zeile ausgegeben. Der aktuelle Standard ist mit `(Standard)` markiert, und jede Version mit einem neueren Release zeigt `Update verfügbar: <installed> -> <latest>`. Danach folgt für jede installierte Version ein Abschnitt `PHP <version>:` mit ihren Überschreibungen pro Version, eigenen ini-Direktiven und ihrer [FPM-Pool-Größe](#fpm-pool-size). Die Pool-Zeile wird immer ausgegeben und zeigt `(Standard)` für eine Version, die du nicht geändert hast. Ist nichts installiert, schlägt `yerd list php` `yerd install php <default>` vor.

`yerd list php --available` gibt am Ende außerdem einen Abschnitt **Legacy (ohne
Support – keine Coverage, keine Dumps, nicht als Standard möglich)** aus, der die
installierbaren [Legacy-Versionen](../../guide/php-versions#legacy-php-versions)
auflistet und bereits installierte markiert. Gibt es keine, entfällt der
Abschnitt.

## Globale PHP-ini-Einstellungen {#global-php-ini-settings}

`set` und `unset` verwalten globale PHP-ini-Standards, die für **jede** installierte Version gelten. `set` schreibt einen Wert; `unset` setzt eine Einstellung auf den eingebauten Standard von PHP zurück (auf dem Draht als leerer Wert übertragen).

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd set php <SETTING> <VALUE> [--only <VERSION>]` | Einen PHP-ini-Standard setzen. Mit `--only` ist nur diese installierte Version betroffen (eine Überschreibung pro Version). | `yerd set php memory_limit 512M` |
| `yerd unset php <SETTING> [--only <VERSION>]` | Eine Einstellung auf den eingebauten Wert von PHP zurücksetzen. Mit `--only` wird nur die Überschreibung dieser Version entfernt (danach gilt wieder der globale Standard). | `yerd unset php memory_limit` |

```sh
yerd set php memory_limit 512M
yerd set php display_errors On
yerd unset php memory_limit
yerd set php memory_limit 1G --only 8.3    # only PHP 8.3 gets 1G
yerd unset php memory_limit --only 8.3     # 8.3 inherits the global value again
```

**Vorrang:** Der wirksame Wert einer Version ist ihre `--only`-Überschreibung,
sofern gesetzt, sonst der globale Wert, sonst der eingebaute Standard von PHP.
Eine Änderung pro Version startet **nur** den Pool dieser Version neu; eine
globale Änderung startet jeden laufenden Pool neu. Werte pro Version bleiben
erhalten, wenn du die Version deinstallierst und neu installierst.

Der Name der Einstellung (und bei `set` der Wert) wird schon im Client geprüft, bevor eine Verbindung aufgebaut wird. Ein Tippfehler oder ein Wert in falscher Form ist daher ein sauberer Bedienungsfehler statt eines Umwegs über den Daemon. Unterstützt werden diese Einstellungen:

| Einstellung | Form |
| --- | --- |
| `memory_limit` | Bytegröße (z. B. `512M`) oder `-1` für unbegrenzt |
| `max_execution_time` | Ganzzahl |
| `max_input_time` | Ganzzahl |
| `max_file_uploads` | Ganzzahl |
| `upload_max_filesize` | Bytegröße (z. B. `64M`) |
| `post_max_size` | Bytegröße (z. B. `64M`) |
| `display_errors` | Boolescher Schalter (z. B. `On` / `Off`) |
| `error_reporting` | ein `error_reporting`-Ausdruck |
| `ffi.enable` | an/aus (z. B. `on` / `off`); standardmäßig aus. Nur Web (FPM): `on` schreibt `php_admin_value[ffi.enable] = true`, damit FFI in Web-Anfragen funktioniert (nötig für php-vips); `off` oder nicht gesetzt behält den PHP-Standard `preload` bei. Die CLI erlaubt FFI bereits. libvips wird separat installiert |

::: tip Tipp
`yerd list php` gibt die konfigurierten Einstellungen in einem Block `Einstellungen:` zurück, und die Überschreibungen, Direktiven und Pool-Größe jeder Version folgen in einem Abschnitt `PHP <version>:`. So kannst du prüfen, was gerade gilt. Wie diese gespeichert und in die FPM-Konfiguration geschrieben werden, steht in der [Konfigurationsreferenz](../configuration).
:::

## Eigene Erweiterungen {#custom-extensions}

`yerd php ext` registriert zusätzliche PHP-Erweiterungen (`.so`), die die Builds
von Yerd nicht mitliefern. Eine registrierte Erweiterung wird für ihre Version
**sowohl** in die FPM-Laufzeit (Web) als auch in die CLI geladen. Native
Erweiterungen sind per ABI an eine PHP-Minor-Version gebunden, daher wird jede
unter einer Version registriert.

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd php ext add <VERSION> <PATH> [--zend] [--name <NAME>]` | Eine Erweiterung für eine Version registrieren. | `yerd php ext add 8.5 /opt/php/pecl/scrypt.so` |
| `yerd php ext remove <VERSION> <NAME>` | Eine registrierte Erweiterung anhand ihres Namens entfernen. | `yerd php ext remove 8.5 scrypt` |
| `yerd php ext list` | Registrierte Erweiterungen auflisten, nach Version gruppiert. | `yerd php ext list` |

```sh
yerd php ext add 8.5 /opt/homebrew/lib/php/pecl/20250925/scrypt.so
yerd php ext add 8.5 /opt/php/ioncube_loader.so --zend --name ioncube
yerd php ext list
yerd php ext remove 8.5 scrypt
```

- `VERSION` ist eine `major.minor`-Angabe (z. B. `8.5`) und muss installiert sein.
- `PATH` muss ein absoluter Pfad sein, der auf `.so` endet, ohne Steuerzeichen,
  NUL, `"` oder `$` (Leerzeichen sind erlaubt). Er wird schon im Client geprüft,
  bevor eine Verbindung aufgebaut wird; ein ungültiger Pfad ist daher ein
  sauberer Bedienungsfehler statt eines Umwegs über den Daemon.
- `--zend` lädt sie als `zend_extension` (wie opcache) statt als normale
  `extension`.
- `--name` setzt den Namen zum Entfernen und Anzeigen; standardmäßig ist es der
  Basisname der `.so`.

Bei `add` macht der Daemon mit der PHP-Version eine **Ladeprobe** der `.so` und
lehnt sie ab, wenn sie sich nicht laden lässt (Build für eine andere Version,
fehlende Abhängigkeit oder eine Zend-Erweiterung, die ohne `--zend` registriert
wurde). Eine fehlerhafte Erweiterung führt so zu einer klaren Fehlermeldung
statt zu einem kaputten Pool. `add`/`remove` starten den laufenden FPM-Pool
dieser Version neu.

::: tip Xdebug ist eingebaut
Xdebug musst du nicht selbst registrieren: Yerd liefert es für PHP 8.2-8.5 mit
und schaltet es pro Version mit [`yerd xdebug on`](./xdebug) ein. Solange das
verwaltete Xdebug einer Version an ist, lehnt `add` eine `xdebug.so` für diese
Version ab, und `yerd xdebug on` verweigert den Dienst, solange ein manuell
registriertes Xdebug geladen ist. So wird es nie doppelt geladen. Siehe
[Debuggen mit Xdebug](../../guide/xdebug).
:::
`yerd php ext list` markiert jede Erweiterung, deren `.so` auf der Festplatte
fehlt, mit `(fehlt!)`. Wie die Registry gespeichert wird, steht in der
[Konfigurationsreferenz](../configuration#php).

## Eigene ini-Direktiven {#custom-ini-directives}

`yerd php ini` setzt freie ini-Direktiven für **eine** installierte Version: die
Direktiven, die die typisierte Positivliste von Yerd nicht abdeckt, meist
Einstellungen von Erweiterungen wie `apc.shm_size` oder
`opcache.jit_buffer_size`. Sie gelten für den FPM-Pool (Web) dieser Version und
ihre CLI.

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd php ini set <VERSION> <NAME> <VALUE>` | Eine Direktive für eine installierte Version setzen. | `yerd php ini set 8.3 apc.shm_size 128M` |
| `yerd php ini unset <VERSION> <NAME>` | Eine Direktive entfernen. | `yerd php ini unset 8.3 apc.shm_size` |
| `yerd php ini list` | Überschreibungen pro Version, Direktiven und Pool-Größen auflisten (dieselbe Ausgabe wie `yerd list php`). | `yerd php ini list` |

```sh
yerd php ext add 8.3 /opt/php/pecl/mongodb.so          # 1. load the extension
yerd php ini set 8.3 mongodb.debug stderr               # 2. configure it
yerd php ini list
yerd php ini unset 8.3 mongodb.debug
```

Namen und Werte werden **auf ihre Form geprüft** (keine Steuerzeichen und keine
ini-Metazeichen `[ ] = ; #`), aber nicht inhaltlich: Eine wohlgeformte
Direktive, die PHP nicht kennt, ignoriert PHP einfach. Direktiven, die Yerd über
typisierte Wege verwaltet, werden mit einem Hinweis auf den richtigen Befehl
abgelehnt: die acht [Einstellungen der Positivliste](#global-php-ini-settings)
(nutze `yerd set php`, optional mit `--only`), `extension`/`zend_extension`
(nutze `yerd php ext`) und `openssl.cafile`/`curl.cainfo` (Yerd verwaltet das
CA-Bundle).

In der FPM-Pool-Konfiguration wird eine Direktive als `php_value[name] = value`
geschrieben (FPM wandelt boolesche Direktiven um); in der CLI-ini der Version
als einfache Zeile `name = value`. Das Setzen oder Entfernen einer Direktive
startet nur den Pool dieser Version neu, und Direktiven bleiben erhalten, wenn
du die Version deinstallierst und neu installierst.

Solange das [verwaltete Xdebug](./xdebug) einer Version an ist, werden die hier
gesetzten Direktiven `xdebug.mode`, `xdebug.start_with_request` und
`opcache.jit` nicht in den Pool dieser Version geschrieben (Yerd setzt sie auf
der FPM-Befehlszeile). Jede andere `xdebug.*`-Direktive, etwa
`xdebug.client_port`, gilt weiterhin und überschreibt den Wert von Yerd.

Die eigenen Pool-Einstellungen von FPM (alles, was mit `pm.` beginnt) sind
**keine** ini-Direktiven und werden hier mit einem Hinweis auf
[`yerd php pool`](#fpm-pool-size) abgelehnt.

## FPM-Pool-Größe {#fpm-pool-size}

`yerd php pool` legt fest, wie viele PHP-Worker eine installierte Version
gleichzeitig betreiben darf. Das ist `pm.max_children` von FPM und gilt nur für
den Web-Pool (FPM) dieser Version, nie für ihre CLI.

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd php pool set <VERSION> max_children <N>` | Die Worker-Obergrenze für eine installierte Version setzen. | `yerd php pool set 8.4 max_children 32` |
| `yerd php pool unset <VERSION> max_children` | Die Obergrenze auf den Standard von 16 zurücksetzen. | `yerd php pool unset 8.4 max_children` |
| `yerd php pool list` | Überschreibungen pro Version, Direktiven und Pool-Größen auflisten (dieselbe Ausgabe wie `yerd list php`). | `yerd php pool list` |

```sh
yerd php pool set 8.4 max_children 32
yerd php pool list
#   pm.max_children = 32  (overrides default 16)
yerd php pool unset 8.4 max_children
```

Der Standard ist **16**, der erlaubte Bereich **1 bis 1024**. Yerd betreibt
jeden Pool im FPM-Modus `ondemand`, daher werden Worker erst gestartet, wenn
Anfragen eintreffen, statt vorab angelegt zu werden: Eine höhere Obergrenze
kostet nichts, solange der Pool im Leerlauf ist. Ein untätiger Worker bleibt
zehn Minuten bestehen, bevor er sich beendet, sodass Seiten, die du während der
Arbeit neu lädst, einen warmen Worker wiederverwenden.
Erhöhe sie, wenn sich Anfragen hinter lang laufender Arbeit stauen: Queue-Worker,
parallele Testläufe oder viele offene Browser-Tabs auf dieselbe Site.

Das Setzen oder Zurücksetzen der Obergrenze startet nur den Pool dieser Version
neu, und der Wert bleibt erhalten, wenn du die Version deinstallierst und neu
installierst. In der Desktop-App findest du dieselbe Einstellung in der Karte
**Konfiguration pro Version** unter **FPM-Pool-Größe**.

## FPM-Protokoll {#fpm-log}

`yerd php logs` gibt das Ende des FPM-Protokolls einer Version aus. Darin steht,
was PHP selbst schreibt, nicht was deine App protokolliert: fatale Fehler und
Syntaxfehler, „Allowed memory size exhausted“, Zeitüberschreitungen durch
`max_execution_time`, Warnungen, abgestürzte Worker und die eigenen Meldungen
des FPM-Pools. Hier lohnt sich der Blick, wenn eine Seite einen leeren 500er
liefert und weder im Protokoll deiner App noch in
[Insights](../../guide/laravel-dumps) etwas auftaucht.

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd php logs <VERSION> [-n N]` | Die letzten `N` Zeilen ausgeben (Standard 100). | `yerd php logs 8.4 -n 50` |

Das Protokoll umfasst nur den laufenden Daemon-Prozess: Jeder neue Start des
Daemons beginnt eine neue Datei, Zeilen aus einem früheren Lauf erscheinen also
nicht. `yerd restart daemon` startet an Ort und Stelle neu und schreibt weiter in
dieselbe Datei. Die Zeilen stammen aus den letzten 64 KiB der Datei, ein großes
`-n` kann also weniger Zeilen ausgeben als angefordert. Für eine Version, deren
Pool noch nicht gestartet ist, wird `keine Protokollausgabe` ausgegeben. In der
Desktop-App öffnest du das **···**-Menü einer PHP-Site und wählst
**PHP-Protokoll**, um das Protokoll der PHP-Version dieser Site live zu verfolgen
(Laravel-Rust- und Laravel-Go-Sites haben keins).
