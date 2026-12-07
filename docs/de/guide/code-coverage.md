# Code-Coverage {#code-coverage}

Yerd liefert [**pcov**](https://github.com/krakjoe/pcov), einen schnellen Treiber für
Zeilen-Coverage, mit jeder PHP-Version aus, die es installiert – so kannst du deine Testsuite mit
Coverage ausführen (PHPUnit, Pest, `artisan test --coverage`), ohne selbst eine Erweiterung
zu installieren oder zu konfigurieren.

Der einfachste Einstieg ist der Unterbefehl **`yerd coverage`**: Er führt deine
**Standard**-PHP-Version mit aktiviertem pcov aus und reicht alles nach dem
Unterbefehl `coverage` unverändert an PHP weiter – derselbe Coverage-Mechanismus wie beim
`phpcover`-Shim, aber über `yerd --help` auffindbar, ohne dass das Shim-Verzeichnis
in deinem `PATH` liegen muss.

Intern wird Coverage über eigene **Cover-Shims** bereitgestellt: `phpcover`
für deine Standard-PHP-Version und `php<version>cover` (zum Beispiel `php8.4cover`)
für eine bestimmte Version. Sie liegen im selben Verzeichnis `{data}/bin` wie der normale
`php`-Shim. `yerd coverage` nutzt denselben Coverage-Mechanismus wie `phpcover`
(Standard-PHP + pcov); verwende einen `php<version>cover`-Shim, wenn du Coverage auf eine
bestimmte Version festlegen willst.

::: info Kein Overhead, solange du es nicht willst
Die einfachen Shims `php` und `php<version>` laden pcov nicht von selbst, daher laufen normale
CLI-Skripte und deine `.test`-Sites ohne Coverage-Instrumentierung. pcov wird
geladen, wenn du einen `…cover`-Shim aufrufst oder wenn die Umgebung
[`YERD_COVER=1`](#enabling-coverage-with-yerd-cover) enthält – das exportieren diese Shims,
damit verschachtelte PHP-Läufe die Coverage behalten, und du kannst es auch selbst setzen. So oder so
ist Coverage Opt-in: Nichts lädt pcov, solange es nicht ausdrücklich angefordert wurde.
:::

## Tests mit Coverage ausführen {#running-tests-with-coverage}

Verwende `yerd coverage` (oder einen Cover-Shim) überall dort, wo du sonst `php` nutzen würdest:

```sh
# Default PHP version, via the subcommand - args pass straight through to PHP
yerd coverage artisan test --coverage
yerd coverage vendor/bin/phpunit --coverage-text

# The same coverage mechanism, via the shim
phpcover artisan test --coverage

# Pin coverage to a specific PHP version with a versioned shim
php8.4cover vendor/bin/pest --coverage
```

::: tip `yerd coverage` reicht alles durch
Alles nach dem Unterbefehl `coverage` geht unverändert an PHP, daher gehören Flags
wie `--coverage` zu deinem Test-Runner, nicht zu `yerd`. Zwei kleine Sonderfälle: Ein
vorangestelltes `yerd coverage --help` zeigt die Hilfe von `yerd` zu diesem Befehl (setze
`--help` hinter dein Skript, um es weiterzureichen, z. B. `yerd coverage artisan --help`),
und das globale Flag `--json` wirkt hier nicht – es wird wie jedes andere Flag
an PHP übergeben, statt eine JSON-Antwort zu erzeugen.
:::

Jeder Cover-Shim lässt `PHPRC` auf eine pcov-fähige Kopie von Yerds CLI-ini zeigen und
übergibt dann an dein Skript. Da `PHPRC` eine Umgebungsvariable und kein
CLI-Flag ist, erbt sie jeder PHP-Prozess, den dein Skript **über den absoluten
Interpreter-Pfad** startet – im Stil von `PHP_BINARY`, wie ihn Symfonys `Process`,
paratest und der PHPUnit/Pest-Kindlauf von `artisan test` nutzen. Diese sehen den Coverage-Treiber
also ebenfalls, nicht nur der oberste `artisan`-Prozess.

Ein Kindprozess, der `php` stattdessen über deinen `PATH` findet – ein Shebang `#!/usr/bin/env php`,
phpunit-watcher, ein `Process` mit einem einfachen `php` – landet wieder in Yerds eigenem
`php`-Shim, der sein eigenes `PHPRC` setzt und den Coverage-Treiber unterwegs sonst
verlieren würde. Für diese Fälle exportieren die Cover-Shims zusätzlich
`YERD_COVER=1`, wie als Nächstes beschrieben.

::: tip Nimm das Shim-Verzeichnis in deinen PATH auf
Die Cover-Shims liegen im selben Verzeichnis `{data}/bin` wie `php` (Yerd gibt den
genauen Pfad aus). Sobald es in deinem `PATH` ist, sind `phpcover` und `php<version>cover`
überall verfügbar, direkt neben den Versions-Shims aus
[PHP-Versionen](./php-versions).
:::

## Coverage mit `YERD_COVER` aktivieren {#enabling-coverage-with-yerd-cover}

`yerd coverage` und die Shims `phpcover` / `php<version>cover` setzen
`YERD_COVER=1` in der Umgebung des PHP-Prozesses, den sie per exec starten, und jeder
Prozess, den dieser startet, erbt es. Die einfachen Shims `php` und `php<version>`
lesen es: Enthält die Umgebung genau `1`, lädt der Shim pcov für die
PHP-Version, die **er** ermittelt, statt der sauberen ini pro Version, die er
sonst verwenden würde. Coverage übersteht also einen Umweg über den `PATH`, und ein Kindprozess, der mit einer
anderen PHP-Version läuft, bekommt den pcov-Build dieser Version.

Du kannst es auch selbst setzen; das ist die Lösung für Test-Runner, die
ihre eigenen PHP-Prozesse starten, statt unter einem Cover-Shim gestartet zu werden:

```sh
# Pest / PHPUnit watch mode - the watcher spawns the php runs itself
YERD_COVER=1 vendor/bin/phpunit-watcher watch

# Or turn it on for a whole shell session
export YERD_COVER=1
```

::: warning Genau `1`, nichts anderes
Nur der wörtliche Wert `1` aktiviert Coverage. Nicht gesetzt, leer, `0`, `true` oder jeder
andere Wert bedeutet aus, damit ein verirrtes `YERD_COVER` nicht still und leise
alles instrumentiert, was du ausführst.
:::

Zwei Grenzen, die du kennen solltest:

- **Es gilt für die Shims `php` und `php<version>`.** Die Shims `wp`, `composer`
  und `laravel` sowie `yerd exec` lassen `PHPRC` in jedem Fall auf die saubere ini pro Version
  zeigen, daher übernehmen sie `YERD_COVER` nicht. Ein `composer`-Lauf innerhalb
  eines Cover-Shims läuft deshalb ohne Coverage, wobei jedes `php`, das er über
  deinen `PATH` startet, das geerbte `YERD_COVER` weiterhin beachtet.
- **Es lässt deinen Befehl nie scheitern.** Ist pcov für die Version, die der
  Shim ermittelt, nicht verfügbar – eine [Legacy-Version](./php-versions#legacy-php-versions) oder ein
  Build, der noch nicht heruntergeladen wurde -, gibt der Shim einen einzeiligen Hinweis auf
  stderr aus und führt deinen Befehl ganz normal aus, ohne Coverage.

## Automatisch, pro Version {#automatic-per-version}

Du musst nichts installieren oder aktivieren. Immer wenn du eine PHP-Version installierst, holt Yerd
im Hintergrund den passenden pcov-Build dafür und legt ihren Cover-Shim (neu) an.
Die Erweiterung wird aus den Releases von
[`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext) heruntergeladen,
per SHA-256 geprüft und neben deinen PHP-Installationen unter
`{data}/php-ext/php-<version>/pcov.so` abgelegt – neben der Installation, damit ein PHP-**Patch**-Update
sie nie löscht.

- **`phpcover`** folgt immer deiner [globalen Standardversion](./php-versions#the-global-default),
  die zur Laufzeit ermittelt wird – änderst du den Standard mit `yerd use`, zieht
  `phpcover` mit.
- **`php<version>cover`** wird für jede installierte Version angelegt und entfernt, wenn
  du diese Version deinstallierst.

::: info Braucht einen passenden veröffentlichten Build
Wie die [Erweiterung `yerd-dump`](./laravel-dumps#the-php-extension) ist pcov ABI-spezifisch: ein Build pro
PHP-Minor-Version, pro Betriebssystem, pro Architektur. Ist für deine genaue PHP-Version und
Plattform noch kein Build veröffentlicht, meldet der Cover-Shim, dass pcov für diese Version nicht
installiert ist, statt ohne Coverage zu laufen. Der Download erfolgt nach bestem Bemühen
und blockiert nie eine PHP-Installation.
:::

::: warning Keine Coverage unter Legacy-PHP
pcov wird nicht für [Legacy-Versionen](./php-versions#legacy-php-versions) (7.4 /
8.0 / 8.1, PHP < 8.2) gebaut. `phpcover`, `php7.4cover` / `php8.0cover` / `php8.1cover`
und `yerd coverage` brechen auf einer Legacy-Version alle mit einem **Fehler** ab, statt zu laufen.
:::

::: warning Nur Unix
Cover-Shims werden nur unter macOS und Linux angelegt. Auf anderen
Plattformen werden sie nicht erzeugt.
:::

## So funktioniert es {#how-it-works}

Das Binary `yerd` ist ein **Multi-Call**-Binary: Bevor es CLI-Argumente auswertet,
prüft es, unter welchem Namen es aufgerufen wurde. Die Einträge `phpcover` und `php<version>cover`
in `{data}/bin` sind Symlinks zurück auf `yerd` selbst; sieht `yerd` einen dieser
Namen, ermittelt es das richtige PHP-CLI-Binary samt der `pcov.so` dieser Version,
schreibt eine Kopie von Yerds CLI-ini mit angehängten pcov-Direktiven `extension`/
`pcov.enabled` und startet PHP per `exec` mit `PHPRC`, das auf diese Kopie zeigt.
Unter jedem anderen Namen aufgerufen, fällt es auf die normale CLI zurück, sodass
die sauberen Shims `php`/`php<version>` unberührt bleiben.

`yerd coverage` erreicht **denselben** Codepfad aus der anderen Richtung: Statt
am Aufrufnamen festzumachen, übergibt der Unterbefehl seine weitergereichten
Argumente an genau dieselbe Cover-Shim-Logik für die Standardversion. Die beiden
Zugänge, Unterbefehl und Shim, teilen sich also eine Implementierung.

## Siehe auch {#see-also}

- [PHP-Versionen](./php-versions) – Versionen installieren und die Shims `php`/`php<version>`.
- [Insights](./laravel-dumps) – nutzt die andere Erweiterung aus `yerd-php-ext`.
- [Debuggen mit Xdebug](./xdebug#code-coverage-with-xdebug) – Branch- und Pfad-Coverage mit `XDEBUG_MODE=coverage phpdebug`.
