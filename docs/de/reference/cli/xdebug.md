# Xdebug {#xdebug}

`yerd xdebug` schaltet das **mitgelieferte Xdebug** für eine installierte
PHP-Version ein und aus. Yerd lädt beim ersten Einschalten einer Version eine
vorkompilierte, per SHA-256 geprüfte `xdebug.so` herunter und lädt sie nur in den
FPM-Pool (Web) dieser Version, solange der Schalter an ist. Ist er aus, wird
Xdebug gar nicht geladen. Die Shims `phpdebug` / `php<version>debug` laden es für
einen einzelnen CLI-Befehl.

Die Schritt-für-Schritt-Anleitung (IDE-Einrichtung, Trigger-Modus, Profiling,
Fehlerbehebung) findest du unter [Debuggen mit Xdebug](../../guide/xdebug).

## Übersicht {#synopsis}

```sh
yerd xdebug on [VERSION] [--mode <MODE>[,<MODE>...]] [--trigger | --always]
yerd xdebug off [VERSION]
yerd xdebug status
```

| Befehl | Beschreibung |
| --- | --- |
| `yerd xdebug on [VERSION]` | Xdebug für den Web-Pool einer Version einschalten und es bei Bedarf vorher herunterladen. |
| `yerd xdebug off [VERSION]` | Es ausschalten. Der Pool startet ohne Xdebug neu; der Download bleibt erhalten. |
| `yerd xdebug status` | Jede installierte Version als `an`, `aus` oder `nicht verfügbar` anzeigen, mit ihren Modi und ihrem Start-Trigger. |

`VERSION` ist eine `major.minor`-Angabe (z. B. `8.4`) und muss installiert sein.
Fehlt sie, gilt deine [globale Standardversion](../../guide/php-versions#the-global-default).

## Flags für `on` {#flags-for-on}

| Flag | Beschreibung |
| --- | --- |
| `--mode <MODES>` | Durch Kommas getrennte `xdebug.mode`-Liste aus `debug`, `develop`, `coverage`, `profile`, `trace`, `gcstats`. `off` wird abgelehnt (nutze `yerd xdebug off`), ebenso eine leere Liste. Xdebug sammelt GC-Statistiken nur dann automatisch, wenn jede Anfrage eine Sitzung startet, daher wird das Einschalten mit `gcstats` und `--trigger` abgelehnt (ein ausdrücklicher Aufruf von `xdebug_start_gcstats()` in deinem Code ist ein separater Weg). `yerd xdebug off` funktioniert immer, auch wenn dieses Paar gespeichert ist. |
| `--trigger` | Eine Sitzung nur starten, wenn ein Trigger vorhanden ist (`xdebug.start_with_request = trigger`), als Cookie, Query- oder POST-Parameter. `XDEBUG_TRIGGER` startet jeden Modus; `XDEBUG_SESSION` startet nur das schrittweise Debuggen (`debug`), kein Profiling oder Tracing. |
| `--always` | Bei jeder Anfrage eine Sitzung starten (`xdebug.start_with_request = yes`). Verträgt sich nicht mit `--trigger`. |

Ein weggelassenes Flag behält den aktuellen Wert der Version, daher bringt
`yerd xdebug on` nach `yerd xdebug off` die zuletzt gewählten Modi und den
zuletzt gewählten Start zurück. Eine Version, die nie konfiguriert wurde,
beginnt mit den Standards: `--mode debug` und `--always`.

```sh
yerd xdebug on                              # default PHP, step debugging on every request
yerd xdebug on 8.4 --trigger                # only when the browser sends a trigger
yerd xdebug on 8.4 --mode debug,develop     # debugging plus Xdebug's dev helpers
yerd xdebug on 8.3 --mode profile --trigger # profile the requests you trigger
yerd xdebug off 8.4
yerd xdebug status
```

## Was `on` setzt {#what-on-sets}

Solange eine Version an ist, startet ihr FPM-Pool mit
`zend_extension=<xdebug.so>` und diesen Direktiven auf der Befehlszeile:

| Direktive | Wert |
| --- | --- |
| `xdebug.mode` | die gewählten Modi, durch Kommas verbunden (Standard `debug`) |
| `xdebug.start_with_request` | `yes` (`--always`) oder `trigger` (`--trigger`) |
| `xdebug.client_host` | `127.0.0.1` |
| `xdebug.client_port` | `9003` (der Standard; deine IDE muss zu jeder Überschreibung passen) |
| `xdebug.log_level` | `0` (kein Rauschen wie „Could not connect to debugging client“, wenn keine IDE lauscht) |
| `opcache.jit` | `disable` (Xdebug und der JIT können nicht zusammen laufen) |
| `xdebug.output_dir` | `{data}/xdebug`, nur wenn `profile`, `trace` oder `gcstats` gewählt ist |

`client_host`, `client_port`, `log_level` und `output_dir` lassen sich pro
Version mit [`yerd php ini set`](./php#custom-ini-directives) überschreiben, zum
Beispiel `yerd php ini set 8.4 xdebug.client_port 9000`. `xdebug.mode`,
`xdebug.start_with_request` und `opcache.jit` gehören zum Schalter: Eine freie
Direktive mit einem dieser Namen wird nicht in den Pool geschrieben, solange
Xdebug an ist.

## Verhalten {#behaviour}

- **Nur der Pool dieser Version startet neu.** Das Ein- oder Ausschalten einer
  Version oder das Ändern ihrer Modi oder ihres Starts, während sie an ist,
  startet den laufenden Pool dieser Version neu und keinen anderen. Eine
  Anfrage, die nichts ändert, speichert nichts und startet nichts neu. (In der
  Desktop-App kannst du die Modi einer ausgeschalteten Version ändern; das
  speichert sie nur für das nächste Mal. **Anwenden** in der App sendet nur die
  Felder, die du bearbeitet hast, und ändert nie, ob Xdebug an ist.)
- **Begrenzte Wartezeit.** Download und Ladeprobe haben 90 Sekunden. Danach gibt
  der Daemon mit `xdebug_unavailable` auf („Zeitüberschreitung …“), und nichts
  wird gespeichert, neu gestartet oder ersetzt.
- **Download und Ladeprobe bei der ersten Nutzung.** Das erste `on` für eine
  Version lädt ihre `xdebug.so` aus dem Release
  [`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext) herunter,
  prüft ihre SHA-256-Summe, speichert sie unter
  `{data}/php-ext/php-<version>/xdebug.so` und macht mit dem PHP dieser Version
  eine Ladeprobe, bevor etwas gespeichert wird. Solange eine Version an ist,
  prüft Yerd die Datei bei jedem Start des Daemons erneut gegen das Release.
  Das Deinstallieren der PHP-Version löscht die Datei und ihre Einstellungen.
- **Nie doppelt geladen.** `on` verweigert, solange für diese Version ein mit
  [`yerd php ext`](./php#custom-extensions) registriertes Xdebug existiert (mit
  dem Namen `xdebug` oder irgendeine `xdebug.so`), und `yerd php ext add` lehnt
  ein Xdebug ab, solange das verwaltete an ist.
- **Die normale CLI bleibt unberührt.** `php`, `php<version>`, `composer`,
  `laravel`, `wp` und `yerd exec` laden nie Xdebug. Nutze die Debug-Shims unten.

`--json` gibt die Antwort `PhpVersions` des Daemons aus. Ihre Map `xdebug`
enthält für jede konfigurierte Version `{enabled, modes, start}`, und ihre Liste
`xdebug_versions` enthält die installierten Versionen, für die Xdebug verfügbar
ist. Alle drei Unterbefehle antworten damit.

## Verfügbarkeit {#availability}

Xdebug wird für **PHP 8.2, 8.3, 8.4 und 8.5** unter **macOS (Apple Silicon)** und
**Linux (x86_64 und aarch64)** veröffentlicht. Für
[Legacy-PHP](../../guide/php-versions#legacy-php-versions) (7.4 / 8.0 / 8.1) und
auf Intel-Macs ist es nicht verfügbar. `yerd xdebug status` zeigt diese
Versionen als `nicht verfügbar`.

## Fehler {#errors}

| Situation | Fehler |
| --- | --- |
| Die Version ist nicht installiert | `not_found`: Installiere sie zuerst mit `yerd install php <version>`. |
| Eine Legacy-Version einschalten | `legacy_restricted`: „Xdebug ist für Legacy-PHP … nicht verfügbar“. Das *Ausschalten* gelingt und ändert nichts. |
| Kein Build für diese Version oder Plattform | `xdebug_unavailable`: „Xdebug ist für PHP … auf … nicht gebaut“. |
| Der Download ist fehlgeschlagen (offline, Proxy, Datei fehlt im Release) | `xdebug_unavailable`: „Xdebug für PHP … konnte nicht heruntergeladen werden“. Nichts wird gespeichert. |
| Für diese Version ist ein manuell registriertes Xdebug geladen | `already_exists`: Entferne es mit `yerd php ext remove <version> <name>`. |
| Download oder Ladeprobe dauern länger als 90 Sekunden | `xdebug_unavailable` mit dem Hinweis auf die Zeitüberschreitung. Nichts wird gespeichert. |
| Die heruntergeladene `.so` lässt sich nicht laden | `extension_load_failed`. Nichts wird gespeichert. |
| Eine Einstellung, die der Daemon ablehnt, etwa eine leere Liste von Modi | `invalid_setting`. Nichts wird gespeichert. |
| `{data}/xdebug` lässt sich nicht anlegen, während `profile`, `trace` oder `gcstats` an ist (zum Beispiel liegt unter diesem Pfad eine Datei) | Ein Fehler, der den Ordner nennt und sagt, was zu beheben ist. Nichts wird gespeichert; wiederholst du die Anfrage nach dem Beheben, wird der Ordner angelegt. |
| `--mode off`, ein unbekannter Modus oder `--trigger` mit `--always` | Bedienungsfehler (Exit-Code `2`), bevor der Daemon kontaktiert wird. |

## Debug-Shims: `phpdebug` und `php<version>debug` {#debug-shims-phpdebug-and-php-version-debug}

Die Debug-Shims führen einen CLI-Befehl mit geladenem Xdebug aus, egal was der
Web-Schalter sagt. Sie liegen in `{data}/bin` neben den Shims `php` und
`phpcover`:

- **`phpdebug`** folgt deiner globalen Standardversion.
- **`php<version>debug`** (z. B. `php8.4debug`) gibt es für jede installierte
  Version, für die Xdebug auf dieser Plattform veröffentlicht wird (nicht für
  Legacy-Versionen und nicht auf Intel-Macs).

Yerd verwaltet einen Debug-Alias nur, wenn er ein Link auf eine
`yerd`-Wrapper-Binärdatei ist, egal ob die aktuelle oder eine ältere Kopie (zum
Beispiel nachdem die App verschoben wurde). Ist `{data}/bin/phpdebug` (oder ein
versionierter Alias) etwas anderes, einschließlich eines Links auf ein anderes
Programm oder eines ins Leere zeigenden Links auf ein anderes fehlendes Ziel,
lässt Yerd ihn stehen und protokolliert eine Warnung, statt ihn zu
überschreiben. Ein Link auf eine `yerd`-Binärdatei wird bei Bedarf auf die
aktuelle umgebogen.

```sh
phpdebug artisan migrate                         # step-debug an artisan command
php8.4debug vendor/bin/phpunit --filter MyTest   # step-debug a single test
XDEBUG_MODE=coverage phpdebug vendor/bin/phpunit --coverage-text
phpdebug -m | grep -i xdebug                     # prints Xdebug
```

Sie nutzen dieselben Standards wie der Schalter (Modus `debug`, Start bei jedem
Lauf, `127.0.0.1:9003`, leise Protokollierung, JIT deaktiviert) und wenden
darauf deine CLI-Direktiven pro Version an, sodass Überschreibungen mit
`yerd php ini set` auch hier gelten. Die eigene Umgebungsvariable `XDEBUG_MODE`
von Xdebug überschreibt den Modus für einen Lauf.

Ein Debug-Shim braucht die `xdebug.so` dieser Version auf der Festplatte. Wurde
sie noch nicht heruntergeladen, sagt dir der Shim, dass du einmal
`yerd xdebug on <version>` ausführen sollst; willst du nur in der CLI debuggen,
kannst du es direkt danach wieder `off` schalten, und der Download bleibt
erhalten. Die Shims scheitern, statt ohne Xdebug zu laufen, und verweigern,
wenn für diese Version schon ein manuell registriertes Xdebug geladen ist. Es
gibt sie nur unter macOS und Linux.

`phpcover`, den schnelleren Coverage-Shim auf Basis von pcov, beschreibt
[Code-Coverage](../../guide/code-coverage).

## Siehe auch {#see-also}

- [Debuggen mit Xdebug](../../guide/xdebug): IDE-Einrichtung, Trigger-Modus, Profiling und Fehlerbehebung.
- [PHP](./php): eigene Erweiterungen und ini-Direktiven pro Version.
- [Konfigurationsreferenz](../configuration#php): die Tabelle `[php.xdebug]`.
