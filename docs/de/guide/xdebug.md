# Debuggen mit Xdebug {#debugging-with-xdebug}

Yerd liefert [**Xdebug**](https://xdebug.org) 3.5 für PHP 8.2-8.5 mit, sodass du
deine `.test`-Sites schrittweise debuggen, langsame Anfragen profilieren oder einen CLI-Befehl
debuggen kannst, ohne selbst eine Erweiterung zu bauen oder zu registrieren. Es ist ein **Schalter
pro Version**: Schalte es für die PHP-Version ein, die du debuggst, und jede andere
Version läuft weiter mit voller Geschwindigkeit.

::: info Kein Overhead, solange es aus ist
Ist Xdebug für eine Version aus, lädt Yerd es überhaupt nicht: Der PHP-FPM-Pool dieser Version
startet genau so, als gäbe es keine Xdebug-Unterstützung. Die einfachen Shims `php`,
`composer` und `laravel` laden es ebenfalls nie. Xdebug wird nur dort geladen, wo du
es angefordert hast.
:::

## Einschalten {#turning-it-on}

### In der Desktop-App {#in-the-desktop-app}

Öffne die Seite **PHP**, wähle eine Version in der Liste und lege den Schalter im
Abschnitt **Xdebug** ihres Inspektors um. Der Schalter wirkt sofort: Beim ersten
Mal lädt Yerd Xdebug für diese Version herunter, prüft, ob es sich laden lässt, und startet den
Pool dieser Version damit neu. Die Liste zeigt dann **Xdebug an** für die Version.

<ThemedImage light="/images/xdebug-settings-light.webp" dark="/images/xdebug-settings-dark.webp" alt="Die Seite PHP mit ausgewähltem PHP 8.4, zum Xdebug-Abschnitt gescrollt: der Schalter an, die Modi Schrittweises Debugging und Entwicklungshilfen ausgewählt, die Startoption Nur mit Trigger mit einer Schaltfläche Anwenden und der Hinweis zum IDE-Port; die Liste zeigt Xdebug an für 8.4" />

Im selben Abschnitt wählst du die [Modi](#modes) und legst fest, ob Xdebug
**bei jeder Anfrage** oder nur **mit Trigger** startet. Diese Änderungen werden vorgemerkt: Ändere
sie und drücke dann **Anwenden**. Anwenden speichert nur, was du geändert hast, und lässt den
Schalter, wie er ist, sodass du die Modi einer Version einrichten kannst, während Xdebug aus ist. Hast
du noch nicht angewendete Änderungen, wenn du den Schalter **einschaltest**, werden sie mitgespeichert,
ohne **Anwenden**. Beim **Ausschalten** bleiben sie vorgemerkt.

Wenn du eine Version zum ersten Mal einschaltest, können Download und Ladeprüfung einen
Moment dauern. Sind sie nach 90 Sekunden nicht fertig, gibt Yerd auf, meldet die
Zeitüberschreitung und ändert nichts; prüfe deine Verbindung und versuche es erneut.

### Über die Kommandozeile {#from-the-command-line}

```sh
yerd xdebug on          # your default PHP version
yerd xdebug on 8.4      # a specific version
yerd xdebug status      # which versions have it on
yerd xdebug off 8.4     # back to full speed
```

Nur der Pool dieser Version wird neu gestartet. Sites mit anderen Versionen bleiben unberührt. Alle
Flags findest du in der [Referenz zu `yerd xdebug`](../reference/cli/xdebug).

KI-Agenten, die über [`yerd mcp`](./ai-agents) verbunden sind, können dasselbe mit dem
Werkzeug `set_xdebug` tun. Sein Argument `enabled` ist optional: Lass es weg, um
nur die Modi oder den Start zu ändern und Xdebug so an oder aus zu lassen, wie es ist.

## Was Yerd einrichtet {#what-yerd-sets-up}

Ab Werk bekommst du beim Einschalten von Xdebug:

| Einstellung | Wert | Warum |
| --- | --- | --- |
| Modus | `debug` | Schrittweises Debugging. |
| Start | bei jeder Anfrage (`xdebug.start_with_request = yes`) | Deine IDE bekommt eine Verbindung, sobald du eine Seite lädst. |
| IDE-Adresse | `127.0.0.1:9003` | Der Standard-Port von Xdebug 3 auf deinem eigenen Rechner. |
| Protokollierung | still (`xdebug.log_level = 0`) | Keine Meldung „Could not connect to debugging client“ bei jeder Anfrage, wenn deine IDE nicht lauscht. |
| JIT | deaktiviert (`opcache.jit = disable`) | Xdebug und der OPcache-JIT können nicht zusammen laufen. OPcache selbst bleibt an. |

Du musst also nur noch deiner IDE sagen, dass sie auf Port 9003 lauschen soll (oder auf
deinem eigenen `xdebug.client_port`, falls du ihn [überschreibst](#changing-the-port-and-other-settings)).

::: tip Schalte es aus, wenn du fertig bist
Selbst wenn niemand lauscht, verlangsamt Xdebug jede Anfrage, in die es geladen ist. Schalte
es aus, wenn du mit dem Debuggen fertig bist, oder wechsle in den [Trigger-Modus](#trigger-mode),
damit es nur startet, wenn du es anforderst.
:::

## Deine IDE einrichten {#setting-up-your-ide}

Deine Sites werden direkt aus deinen Projektordnern ausgeliefert, daher sind die Dateipfade für
Xdebug und deinen Editor gleich, und **es sind keine Pfadzuordnungen nötig**.

### VS Code {#vs-code}

Installiere die Erweiterung [PHP Debug](https://marketplace.visualstudio.com/items?itemName=xdebug.php-debug)
und lege dann eine `.vscode/launch.json` in deinem Projekt an:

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

Starte **Listen for Xdebug** in der Ansicht „Ausführen und Debuggen“, setze einen Haltepunkt und
lade die Seite in deinem Browser.

### PhpStorm {#phpstorm}

1. Achte unter **Settings → PHP → Debug** darauf, dass der Xdebug-**Debug port**
   `9003` enthält (Standard ist `9000,9003`).
2. Klicke in der Werkzeugleiste auf **Start Listening for PHP Debug Connections**.
3. Setze einen Haltepunkt und lade die Seite. Beim ersten Mal fragt PhpStorm, ob du
   die eingehende Verbindung von deiner Site annehmen willst; nimm sie an, und PhpStorm legt einen
   Server-Eintrag für diesen `.test`-Host an.

::: info Projekt über einen Symlink geöffnet?
Hast du das Projekt in deinem Editor über einen anderen Pfad geöffnet als den, den
Yerd ausliefert (zum Beispiel über einen Symlink), meldet Xdebug den echten Pfad, und
Haltepunkte passen nicht. Öffne den echten Ordner oder füge eine Pfadzuordnung hinzu.
:::

## Trigger-Modus {#trigger-mode}

Bei jeder Anfrage zu starten ist der einfachste Einstieg, bedeutet aber, dass jeder Seitenaufruf
(einschließlich von PHP ausgelieferter Assets und `fetch`-Aufrufen im Hintergrund) versucht, eine
Sitzung zu starten. Der **Trigger-Modus** startet nur dann eine, wenn die Anfrage es verlangt:

```sh
yerd xdebug on 8.4 --trigger
```

oder wähle die Trigger-Option im Xdebug-Abschnitt der Desktop-App und drücke
**Anwenden**.

Der Trigger ist ein Cookie, ein Query- oder ein POST-Parameter, und welcher funktioniert, hängt
vom Modus ab:

- **`XDEBUG_TRIGGER`** startet jeden Modus: Debugging, Profiling und Tracing. Hänge
  `?XDEBUG_TRIGGER=1` an eine URL an oder setze ihn als Cookie.
- **`XDEBUG_SESSION`** startet nur das **schrittweise Debugging**. Ein Profil oder einen
  Trace erzeugt er nicht.

Am einfachsten setzt du einen Trigger mit einer Xdebug-Helper-Erweiterung für deinen Browser
(suche im Erweiterungs-Store deines Browsers nach „Xdebug helper“): Klicke auf ihr Symbol,
wähle **Debug** (oder **Profile** / **Trace**) und lade neu. Zurück zum Modus
„bei jeder Anfrage“ kommst du mit `yerd xdebug on 8.4 --always`.

## Modi {#modes}

Xdebug kann mehr als schrittweises Debugging. Wähle eine beliebige Kombination mit `--mode` (oder den
Kontrollkästchen in der Desktop-App):

| Modus | Was er macht |
| --- | --- |
| `debug` | Schrittweises Debugging mit deiner IDE (der Standard). |
| `develop` | Entwicklungshilfen: ausführlichere Ausgabe von `var_dump()` und Stacktraces bei Fehlern. |
| `coverage` | Code-Coverage, einschließlich Branch- und Pfad-Coverage. |
| `profile` | Schreibt pro Anfrage ein cachegrind-Profil. |
| `trace` | Schreibt pro Anfrage einen Funktions-Trace. |
| `gcstats` | Statistiken zur Garbage Collection, automatisch ab dem Start jeder Anfrage erfasst. Diese automatische Erfassung gibt es nur, wenn jede Anfrage eine Sitzung startet, nie über einen Trigger, daher schaltet Yerd Xdebug nicht mit `gcstats` und Trigger-Modus zusammen ein. (Ein Aufruf von `xdebug_start_gcstats()` in deinem eigenen Code startet die Erfassung stattdessen ausdrücklich, unabhängig von der Start-Einstellung.) Xdebug auszuschalten ist immer erlaubt, auch wenn diese Kombination gespeichert ist. |

```sh
yerd xdebug on 8.4 --mode debug,develop
```

Mindestens ein Modus ist nötig. Um Xdebug auszuschalten, nutze `yerd xdebug off` (`off` ist
kein Modus). Deine Auswahl wird gespeichert, sodass `yerd xdebug off` gefolgt von
`yerd xdebug on` dieselben Modi und denselben Start wiederherstellt.

::: warning Profiling und Tracing sind aufwendig
`profile` und `trace` schreiben eine Datei für **jede** Anfrage, bei der sie laufen, und verlangsamen
diese Anfragen deutlich. Kombiniere sie mit `--trigger`, damit du nur die
Anfragen profilierst, die du auswählst.
:::

### Ausgabe von Profilen und Traces {#profile-and-trace-output}

Ist `profile`, `trace` oder `gcstats` ausgewählt, lässt Yerd `xdebug.output_dir`
auf einen Ordner `xdebug` in seinem Datenverzeichnis zeigen und legt ihn für dich an:

| Betriebssystem | Ausgabeordner |
| --- | --- |
| macOS | `~/Library/Application Support/io.yerd.Yerd/xdebug` |
| Linux | `~/.local/share/yerd/xdebug` (oder `$XDG_DATA_HOME/yerd/xdebug`) |

Profile heißen `cachegrind.out.<pid>` und lassen sich in KCachegrind,
QCachegrind oder dem Profiler-Viewer von PhpStorm öffnen. Der Ordner wird nicht für dich aufgeräumt,
lösche alte Dateien also, wenn du fertig bist. Um woanders hin zu schreiben, überschreibe das
Verzeichnis (siehe nächsten Abschnitt).

Kann Yerd diesen Ordner nicht anlegen, während Xdebug mit einem dieser Modi an ist (zum
Beispiel weil unter diesem Pfad schon eine Datei liegt), schlägt die Anfrage mit einem
Fehler fehl, der den Ordner nennt und sagt, was zu beheben ist, und nichts wird gespeichert. Korrigiere den
Pfad und sende dieselbe Anfrage erneut: Yerd legt den Ordner dann an, auch wenn
sich die Einstellungen selbst nicht geändert haben.

## Port und andere Einstellungen ändern {#changing-the-port-and-other-settings}

Die Standards passen zu einer lokalen IDE, aber du kannst sie pro Version mit
[`yerd php ini`](../reference/cli/php#custom-ini-directives) überschreiben. Um zum Beispiel
eine ältere IDE-Einrichtung beizubehalten, die auf dem Port von Xdebug 2 lauscht:

```sh
yerd php ini set 8.4 xdebug.client_port 9000
```

Deine eigenen Direktiven `xdebug.client_host`, `xdebug.client_port`, `xdebug.log_level`,
`xdebug.output_dir`, `xdebug.idekey` und andere `xdebug.*` haben Vorrang vor
Yerds Werten. Drei Einstellungen gehören zum Schalter und lassen sich nur
über ihn ändern: `xdebug.mode` und `xdebug.start_with_request` (nutze `--mode` und
`--trigger` / `--always`) sowie `opcache.jit`, das deaktiviert bleibt, solange Xdebug
an ist. Eine Direktive, die du unter einem dieser Namen setzt, wird für den Pool dieser Version
ignoriert, bis du Xdebug ausschaltest.

Solange Xdebug an ist, ignoriert der Pool einer Version außerdem `XDEBUG_MODE`, `XDEBUG_CONFIG`
und die Trigger-Variablen (etwa `XDEBUG_SESSION`) in der Umgebung des
Daemons, damit eine Shell-Variable die Einstellungen des Schalters nicht unbemerkt ändern kann. Nutze
`yerd php ini` für alles, was du sonst in `XDEBUG_CONFIG` geschrieben hättest.

## CLI-Befehle mit `phpdebug` debuggen {#debugging-cli-commands-with-phpdebug}

Der Web-Schalter betrifft nur deine Sites. Um einen artisan-Befehl, einen von Hand ausgeführten
Queue-Job oder einen einzelnen Test zu debuggen, führe ihn über einen **Debug-Shim** aus:

```sh
phpdebug artisan migrate:fresh --seed
php8.4debug vendor/bin/phpunit --filter InvoiceTest
```

- **`phpdebug`** führt deine [Standard](./php-versions#the-global-default)-PHP-Version
  mit geladenem Xdebug aus.
- **`php<version>debug`** (zum Beispiel `php8.4debug`) legt eine Version fest. Es gibt einen
  für jede installierte Version, für die Xdebug auf deiner Plattform veröffentlicht ist, daher
  bekommen Legacy-Versionen und Intel-Macs keinen.

Yerd verwaltet einen Debug-Alias nur, wenn er ein Link auf ein `yerd`-Wrapper-Binary
ist, einschließlich einer älteren Kopie, die beim Verschieben der App zurückgeblieben ist. Liegt
unter `{data}/bin/phpdebug` (oder unter einem versionierten Debug-Alias) bereits etwas anderes,
etwa ein Link auf ein anderes Programm oder ein verwaister Link auf ein anderes fehlendes Ziel,
lässt Yerd es unangetastet und protokolliert eine Warnung, statt es zu ersetzen. Benenne diese Datei um oder entferne sie und starte Yerd neu, um den Debug-Shim zu bekommen.

Sie liegen in `{data}/bin` neben den Shims `php` und `phpcover`; sobald dieser
Ordner in deinem `PATH` ist, funktionieren sie überall. Sie nutzen dieselben Standards wie der
Web-Schalter und übernehmen deine `yerd php ini`-Direktiven pro Version, egal ob
der Web-Schalter der Version an ist oder nicht. Deine `xdebug.*`-Direktiven überschreiben die
Standards des Shims, aber der OPcache-JIT bleibt unter einem Debug-Shim immer deaktiviert.

Ein Debug-Shim braucht den Xdebug-Download dieser Version. Fehlt er noch, sagt dir der
Shim, dass du einmal `yerd xdebug on <version>` ausführen sollst. Das schaltet auch das
Debugging für deine Sites ein; willst du nur die CLI, führe direkt danach
`yerd xdebug off <version>` aus. Der Download bleibt erhalten.

::: info Updates folgen dem Web-Schalter
Solange der Web-Schalter einer Version an ist, prüft Yerd bei jedem Daemon-Start ihre `xdebug.so`
gegen das neueste Release und aktualisiert sie bei Bedarf. Eine Version,
die du nur über `phpdebug` nutzt, behält die bereits heruntergeladene Kopie; schalte ihren
Schalter einmal ein, um sie aufzufrischen.
:::

Nur der eigene Prozess des Shims (und PHP-Prozesse, die er über den absoluten Pfad startet,
etwa die Kindprozesse von PHPUnit) lädt Xdebug. Ein Kindprozess, der `php` über deinen
`PATH` ausführt, bekommt den einfachen `php`-Shim, ohne Xdebug.

### Code-Coverage mit Xdebug {#code-coverage-with-xdebug}

Yerd liefert außerdem pcov mit, den schnelleren Weg zu Zeilen-Coverage: siehe
[Code-Coverage](./code-coverage) und `phpcover`. Nutze die Coverage von Xdebug, wenn du
**Branch- oder Pfad-Coverage** brauchst, die pcov nicht bietet. Xdebugs eigene
Variable `XDEBUG_MODE` schaltet den Debug-Shim für einen Lauf vom Debugging auf Coverage
um:

```sh
XDEBUG_MODE=coverage phpdebug vendor/bin/phpunit --coverage-text
XDEBUG_MODE=coverage phpdebug vendor/bin/phpunit --path-coverage --coverage-html coverage
```

| | `phpcover` (pcov) | `XDEBUG_MODE=coverage phpdebug` |
| --- | --- | --- |
| Zeilen-Coverage | ja | ja |
| Branch-/Pfad-Coverage | nein | ja |
| Geschwindigkeit | schnell | spürbar langsamer |
| Download | automatisch mit jeder PHP-Installation | beim ersten `yerd xdebug on <version>` |

## Verfügbarkeit {#where-it-s-available}

Xdebug wird für **PHP 8.2, 8.3, 8.4 und 8.5** gebaut, und zwar für:

- **macOS** auf Apple Silicon
- **Linux** auf x86_64 und aarch64

Für [Legacy-PHP](./php-versions#legacy-php-versions) (7.4,
8.0, 8.1) und auf Intel-Macs ist es nicht verfügbar. Diese Versionen erscheinen in
`yerd xdebug status` und in der Desktop-App als **nicht verfügbar**, und `yerd xdebug on` erklärt, warum. Die
`.so` wird aus den Releases von [`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext)
heruntergeladen, per SHA-256 geprüft und unter
`{data}/php-ext/php-<version>/xdebug.so` abgelegt. Das Deinstallieren einer PHP-Version entfernt ihre
Kopie und ihre Xdebug-Einstellungen.

## Fehlerbehebung {#troubleshooting}

**Der Haltepunkt wird nie erreicht.**

- Prüfe, ob deine IDE wirklich auf dem Port von Xdebug lauscht: standardmäßig **9003**
  oder der `xdebug.client_port`, den du für diese Version gesetzt hast.
  `lsof -nP -iTCP:9003 -sTCP:LISTEN` (mit deinem Port statt 9003) sollte
  deinen Editor zeigen. Belegt ein anderes Programm den Port, beende es oder
  [verlege Xdebug auf einen anderen Port](#changing-the-port-and-other-settings).
- Prüfe, ob Xdebug für die Version an ist, die die Site nutzt: `yerd xdebug status` und
  `yerd sites` für die PHP-Version der Site.
- Achte im [Trigger-Modus](#trigger-mode) darauf, dass die Helper-Erweiterung auf
  **Debug** steht, und lade die Seite neu.
- Xdebug verbindet sich von PHP aus über `127.0.0.1` mit deiner IDE, daher steht eine Firewall selten
  im Weg. Läuft deine IDE woanders (eine VM, ein Container, ein entfernter
  Rechner), setze `xdebug.client_host` mit `yerd php ini set` auf deren Adresse und
  erlaube eingehende Verbindungen auf diesem Port (9003, sofern du
  `xdebug.client_port` nicht geändert hast) in der Firewall dieses Rechners.
- Um zu sehen, was Xdebug tut, leite sein Protokoll in eine Datei, in die du schreiben kannst, und
  erhöhe kurz die Protokollstufe; lies diese Datei dann nach dem Laden der Seite:
  `yerd php ini set 8.4 xdebug.log /tmp/xdebug.log` und
  `yerd php ini set 8.4 xdebug.log_level 7`. Nur die Stufe zu setzen schreibt
  nichts, weil Xdebug standardmäßig keine Protokolldatei hat. Nimm danach beides mit `unset` zurück.

**Composer oder ein Werkzeug verliert Xdebug unter `phpdebug`.** Composer, PHPStan,
Psalm und andere Werkzeuge nutzen [`composer/xdebug-handler`](https://github.com/composer/xdebug-handler),
der den Prozess ohne Xdebug neu startet, damit er schnell bleibt. Um eines davon zu debuggen,
setze die Opt-out-Variable des Werkzeugs, z. B.
`COMPOSER_ALLOW_XDEBUG=1 phpdebug path/to/composer.phar install` für Composer
(andere Werkzeuge dokumentieren ihre eigene Variable `<TOOL>_ALLOW_XDEBUG` oder ein Flag). Der einfache
`composer`-Shim lädt Xdebug nie, normale Composer-Läufe sind also nicht betroffen.

**„für PHP … ist ein manuell registriertes Xdebug … geladen“.** Du hast eine eigene `xdebug.so`
mit `yerd php ext add` registriert, bevor Xdebug eingebaut war. Zwei geladene Kopien machen
PHP kaputt, daher verweigert Yerd das. Entferne deine und nutze die mitgelieferte:

```sh
yerd php ext list                  # find the name, e.g. xdebug
yerd php ext remove 8.4 xdebug
yerd xdebug on 8.4
```

Falls du auch `xdebug.mode` mit `yerd php ini` gesetzt hattest, kannst du das ebenfalls entfernen
(`yerd php ini unset 8.4 xdebug.mode`): Das setzt jetzt der Schalter.

**„Xdebug ist für PHP … auf … nicht gebaut“.** Diese Version oder deine Plattform ist nicht
[abgedeckt](#where-it-s-available). Nutze eine unterstützte Version für die Site, die du
debuggst.

**„Xdebug für PHP … konnte nicht heruntergeladen werden“.** Beim ersten `on` muss die
Erweiterung heruntergeladen werden. Prüfe deine Verbindung oder deinen [ausgehenden Proxy](./corporate-networks),
falls du hinter einem sitzt, und versuche es erneut. Schlägt der Download fehl, wird nichts gespeichert.

**Das Einschalten von Xdebug läuft in eine Zeitüberschreitung.** Download und Ladeprüfung haben 90 Sekunden,
um fertig zu werden. Schaffen sie das nicht, bricht Yerd mit einem Fehler `xdebug_unavailable` ab, der die
Zeitüberschreitung meldet, und nichts ändert sich: Xdebug bleibt, wie es war. Meist ist eine langsame oder hängende
Verbindung die Ursache; versuche es erneut.

**Die Seite ist langsam, obwohl keine IDE offen ist.** Das ist Xdebug, das bei
jeder Anfrage eine Sitzung startet. Schalte es aus oder wechsle in den [Trigger-Modus](#trigger-mode).

## Siehe auch {#related}

- [Referenz zu `yerd xdebug`](../reference/cli/xdebug) – jeder Befehl, jedes Flag und jeder Fehler.
- [PHP-Versionen](./php-versions) – Einstellungen pro Version, eigene Erweiterungen und ini-Direktiven.
- [Code-Coverage](./code-coverage) – pcov und die `phpcover`-Shims.
- [Konfigurationsreferenz](../reference/configuration#php) – wie `[php.xdebug]` gespeichert wird.
