# Coverage {#coverage}

`yerd coverage` führt deine **Standard**-PHP-Version mit dem mitgelieferten
Zeilen-Coverage-Treiber [pcov](../../guide/code-coverage) aus und reicht alles
nach dem Unterbefehl `coverage` unverändert an PHP weiter. Er ist der leicht
auffindbare Zugang zum `phpcover`-Shim: derselbe Coverage-Mechanismus, aber
über `yerd --help` erreichbar, ohne dass das Shim-Verzeichnis in deinem `PATH`
liegen muss.

Wie `elevate`/`path` entspricht er **keiner** IPC-Anfrage: Er führt PHP per
`exec` direkt in deinem Terminal aus (und übernimmt dein stdin/stdout/stderr,
deine Argumente und den Exit-Code), statt den Daemon um etwas zu bitten. (Der
Versuch, ihn über IPC zu leiten, ist ein ausdrücklicher Bedienfehler.)

```sh
yerd coverage [ARGS...]
```

| Befehl | Beschreibung |
| --- | --- |
| `yerd coverage [ARGS...]` | Die Standard-PHP-Version mit aktiviertem pcov ausführen und `ARGS` an PHP übergeben. |

```sh
yerd coverage artisan test --coverage         # Laravel / Pest / PHPUnit
yerd coverage vendor/bin/phpunit --coverage-text
yerd coverage -r 'var_dump(extension_loaded("pcov"));'   # prints bool(true)
```

Der Exit-Code des Prozesses ist der von PHP selbst, sodass sich `yerd coverage`
in CI genau wie der Interpreter verhält, den er umhüllt.

::: tip Brauchst du stattdessen den Coverage-Treiber von Xdebug?
pcov liefert nur Zeilen-Coverage. Für Pfad-/Branch-Coverage führst du deine
Testsuite unter dem Xdebug-Debug-Shim aus, mit `XDEBUG_MODE=coverage phpdebug vendor/bin/phpunit
--path-coverage`. Das ist langsamer als pcov; siehe
[Debuggen mit Xdebug](../../guide/xdebug#code-coverage-with-xdebug) und
[`yerd xdebug`](./xdebug).
:::

## Eine Version festlegen {#pinning-a-version}

`yerd coverage` folgt immer deiner [globalen Standardversion](../../guide/php-versions#the-global-default).
Um Coverage auf eine bestimmte Version festzulegen, nutze stattdessen direkt den
Cover-Shim dieser Version:

```sh
php8.4cover vendor/bin/pest --coverage
php8.5cover artisan test --coverage
```

## Durchreichen von Argumenten {#passthrough-behaviour}

Alles nach dem Unterbefehl `coverage` geht direkt an PHP, Optionen gehören also
zu deinem Skript oder Test-Runner, nicht zu `yerd`:

- Ein **vorangestelltes** `yerd coverage --help` (oder `-h`) gibt `yerd`s eigene
  Hilfe zu dem Befehl aus, weil `--help` eine eingebaute Option von `yerd` ist.
  Um `--help` an dein Skript weiterzureichen, setze es hinter den Skriptnamen:
  `yerd coverage artisan --help`.
- Jede andere Option, einschließlich `--version` und des globalen `--json`, wird
  an PHP durchgereicht. `yerd coverage` liefert daher die Ausgabe von PHP, nie
  eine JSON-Antwort des Daemons, und `--json` hat keine Wirkung. Das ist der
  einzige Befehl, für den der Hinweis „`--json` bei jedem Befehl“ in der
  [Übersicht](./) nicht gilt.

## Umgebung {#environment}

Die drei Coverage-Zugänge, `yerd coverage`, `phpcover` und
`php<version>cover`, setzen `YERD_COVER=1` in der Umgebung des PHP-Prozesses,
den sie per `exec` starten, und jeder davon gestartete Prozess erbt es.

| Variable | Wert | Wirkung |
| --- | --- | --- |
| `YERD_COVER` | `1` | Die einfachen Shims `php` / `php<version>` laden pcov für die Version, die **sie** auflösen, statt der sauberen ini pro Version. |
| `YERD_COVER` | nicht gesetzt, leer, `0`, alles andere | Keine Wirkung: Die einfachen Shims verhalten sich normal. |

Nur der wörtliche Wert `1` schaltet Coverage ein; die Auswertung ist bewusst
eng, damit ein versehentlicher Wert nicht stillschweigend jeden PHP-Lauf
instrumentiert. Setze die Variable selbst für Test-Runner, die eigene
PHP-Prozesse starten, statt unter einem Cover-Shim zu laufen:

```sh
YERD_COVER=1 vendor/bin/phpunit-watcher watch
```

Ist pcov für die Version, die ein einfacher Shim auflöst, nicht verfügbar (eine
Legacy-Version oder ein noch nicht geladener Build), gibt der Shim einen
einzeiligen Hinweis auf stderr aus und **führt den Befehl normal aus, ohne
Coverage**. Er schlägt nicht fehl. Nur die Shims `php` / `php<version>` beachten
die Variable: Die Shims `wp`, `composer` und `laravel` sowie `yerd exec` setzen
in jedem Fall ihr eigenes `PHPRC`. Siehe
[Code-Coverage · Coverage mit `YERD_COVER` aktivieren](../../guide/code-coverage#enabling-coverage-with-yerd-cover).

## Fehlerfälle {#failure-modes}

Diese gelten für die Coverage-Zugänge, `yerd coverage` und die Shims
`phpcover` / `php<version>cover`, die lieber fehlschlagen, als ohne Coverage zu
laufen. Sie beschreiben **nicht** den Weg über `YERD_COVER` oben, bei dem ein
einfacher Shim stattdessen auf einen normalen Lauf zurückfällt.

- Hat die aufgelöste Standardversion noch keinen veröffentlichten pcov-Build
  für dein Betriebssystem und deine Architektur, meldet `yerd coverage`, dass
  pcov für diese Version nicht installiert ist, statt ohne Coverage zu laufen.
  Das Laden im Hintergrund erfolgt nach bestem Bemühen und blockiert nie eine
  PHP-Installation.
- **Keine Legacy-Unterstützung.** pcov wird nicht für [Legacy-PHP-Versionen](../../guide/php-versions#legacy-php-versions)
  (7.4 / 8.0 / 8.1, PHP < 8.2) gebaut. `yerd coverage`, `phpcover` und die
  versionierten Shims `php7.4cover` / `php8.0cover` / `php8.1cover` brechen bei
  einer Legacy-Version alle mit einem Fehler ab, statt zu laufen.
- **Nur Unix.** Coverage gibt es unter macOS und Linux; auf anderen Plattformen
  wird es nicht erzeugt.

## Siehe auch {#see-also}

- [Anleitung zu Code-Coverage](../../guide/code-coverage) – wie pcov mitgeliefert wird und wie die Cover-Shims funktionieren.
- [PHP](./php) – Versionen installieren und die globale Standardversion festlegen, der `yerd coverage` folgt.
- [Xdebug](./xdebug) – der `phpdebug`-Shim für Coverage mit Xdebug.
