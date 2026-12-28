# Werkzeuge {#tooling}

Yerd kann die **Entwicklerwerkzeuge** installieren, zu denen ein typisches
PHP-, Laravel- oder WordPress-Projekt greift – [Composer](https://getcomposer.org), [Bun](https://bun.sh), [pnpm](https://pnpm.io), den **Laravel-Installer**,
**WP-CLI**, **cloudflared** (den Cloudflare-Tunnel-Connector fürs
[Teilen](./sharing)), die Tunnel-Agenten **ngrok** und **zrok**, **Go** sowie die
Datenbankverwaltung **Adminer** – genauso, wie es [PHP-Versionen](./php-versions) installiert:
eigenständige Binärdateien, bei Bedarf geladen (Laravel-Installer und WP-CLI
werden über Composer gebaut) und in deinen `PATH` gelegt. Kein
System-Paketmanager, keine globale Installation, nichts, was du von Hand
deinstallieren musst. Hast du schon eins anderswo installiert? Yerd
[erkennt es](#external-tools) und nutzt es bei den meisten Werkzeugen
stattdessen.

Node.js hat eine eigene Seite mit Versionen nebeneinander, einem globalen
Standard und Präferenzen pro Site: siehe [Node.js](./node).

| Werkzeug | `id` | Stellt bereit | Quelle |
|---|---|---|---|
| Composer | `composer` | `composer` | getcomposer.org (phar) |
| Bun | `bun` | `bun`, `bunx` | github.com/oven-sh/bun |
| pnpm | `pnpm` | `pnpm`, `pnpx` | github.com/pnpm/pnpm |
| Laravel-Installer | `laravel` | `laravel` | Composer (`laravel/installer`) |
| WP-CLI | `wp-cli` | `wp` | Composer (`wp-cli/wp-cli-bundle`) |
| cloudflared | `cloudflared` | `cloudflared` | github.com/cloudflare/cloudflared |
| ngrok | `ngrok` | `ngrok` | ngrok.com (offizielles Download-Archiv) |
| zrok | `zrok` | `zrok2` | github.com/openziti/zrok |
| rustup | `rustup` | `rustup`, `cargo`, `rustc` | static.rust-lang.org (offizielles `rustup-init`, installiert nach `~/.cargo`) |
| Go | `go` | `go`, `gofmt` | go.dev (offizielles Release-Tarball) |
| Laravel CLI | `laravel-cli` | keine (nicht in deinem `PATH`) | github.com/laravel/cli-releases |
| Adminer | `adminer` | keine: eine Webseite unter `adminer.test` (siehe [Adminer](#adminer)) | github.com/vrana/adminer |

rustup liefert das `cargo`, mit dem [Laravel Rust](./laravel-rust)-Sites gebaut werden.
Go brauchen [Laravel Go](./laravel-go)-Sites, ab Version 1.27. Yerds Go steht im `PATH` des `laravel-go`-Prozesses an erster Stelle, vor jedem anderen Go, das du hast.

::: tip Warum diese Werkzeuge mitliefern?
Ein frischer Rechner mit Yerd sollte nicht zusätzlich Homebrew, `nvm` oder einen
globalen Composer brauchen, nur um eine Laravel-App mit Vite-Frontend laufen zu
lassen. Yerd hält diese Werkzeuge in seinem eigenen Datenverzeichnis, getrennt
von allem anderen auf deinem System, und entfernt sie bei der Deinstallation
sauber.
:::

## In der Desktop-App {#in-the-desktop-app}

Öffne die Seite **Werkzeuge** in der Seitenleiste. Über den Werkzeugen liegt eine Werkzeugleiste, die Werkzeuge selbst sind in Abschnitte gruppiert:

<ThemedImage light="/images/tooling-light.webp" dark="/images/tooling-dark.webp" alt="Die Werkzeuge-Seite im Tab Installiert: Composer (mit einem Update auf 2.9.1), der Laravel-Installer und WP-CLI unter PHP, cloudflared, ngrok und zrok unter Freigabe-Tunnel und Adminer (unter adminer.test) unter Allgemeine Werkzeuge, dazu eine 1 am Eintrag Werkzeuge in der Seitenleiste" />

- Die Tabs **Installiert**, **Updates**, **Verfügbar** und **Alle** zeigen
  jeweils, wie viele Werkzeuge sie enthalten, die Zahl bei **Updates** in
  Bernstein. Die Seite öffnet immer mit **Installiert**. **Werkzeuge filtern**
  grenzt die Kacheln nach Namen ein.
- Die Werkzeuge stehen in fünf Abschnitten, in dieser Reihenfolge: **PHP**
  (Composer, der Laravel-Installer, die Laravel CLI, WP-CLI), **JavaScript**
  (pnpm, Bun), **Sprachen** (Rust, Go), **Freigabe-Tunnel** (cloudflared,
  ngrok, zrok) und **Allgemeine Werkzeuge** (Adminer). Ein Abschnitt, der im
  aktuellen Tab nichts zu zeigen hat, wird ausgeblendet.
- Eine installierte Kachel zeigt die Version des Werkzeugs und die Befehle, die
  es bereitstellt. Weiß Yerd von einer neueren Version, bekommt die Kachel einen
  bernsteinfarbenen Rand, die neue Version erscheint in Bernstein neben der
  aktuellen, und ihr Button **Aktualisieren** installiert sie. Sonst liegt
  **Aktualisieren** deaktiviert im Menü **…** der Kachel, mit dem Grund
  darunter (zum Beispiel *Aktuell*). Im Menü **…** steht auch
  **Deinstallieren**, das das Werkzeug nach einer Bestätigung entfernt;
  `cloudflared` lässt sich nicht deinstallieren, solange ein Tunnel läuft.
  `yerd install tool <id>` holt immer das neueste Release.
- **Rust** ist rustup, das in `~/.cargo` liegt. Seine Kachel zeigt die Version
  deines Standard-`rustc`. Findet die Update-Prüfung ein neueres stabiles Rust
  als dein Standard-`rustc`, wird die Kachel bernsteinfarben und ihr Button
  **Aktualisieren** führt `rustup update stable --no-self-update` aus;
  ansonsten wartet **Aktualisieren** deaktiviert im Menü **…**, wie bei jedem
  anderen Werkzeug. Das Menü hat kein **Deinstallieren**: Yerd aktualisiert
  rustup selbst nie und deinstalliert es nie.
- Die Kachel von **Adminer** zeigt seine Domain als Link, der sie in deinem
  Browser öffnet, mit **Ändern** zum Verlegen (siehe [Adminer](#adminer)).
- **Werkzeuge installieren** wechselt zum Tab **Verfügbar**, wo jedes
  Werkzeug, das du noch nicht installiert hast, einen Button **Installieren**
  hat, der das neueste Release holt.
- Ein Werkzeug, das du selbst installiert hast, zeigt den Hinweis **Extern**, wo
  es in deinem `PATH` gefunden wurde (mit einem Button zum Anzeigen), und
  **Yerds Kopie installieren** – siehe [Externe Werkzeuge](#external-tools)
  unten.
- Laravel-Installer und WP-CLI werden mit Composer gebaut, daher steht auf
  ihrer Kachel, solange Yerds eigener Composer nicht installiert ist, *Braucht
  Composer – installiere es zuerst* (was Composer installiert), und
  **Installieren** bleibt deaktiviert.
- Während ein Werkzeug installiert wird, zeigt seine Kachel den Fortschritt und
  **Protokoll anzeigen**; schlägt die Installation fehl, zeigt die Kachel den
  Fehler mit **Protokoll anzeigen** und **Erneut versuchen**. Das Protokoll zu
  schließen stoppt die Installation nicht.

  <ThemedImage light="/images/tooling-install-log-light.webp" dark="/images/tooling-install-log-dark.webp" alt="Der Protokolldialog Composer wird aktualisiert, der die Schritte Download, Prüfsumme und Installation streamt, mit dem Hinweis Läuft weiter, wenn du das schließt" />

- Yerd prüft deine installierten Werkzeuge alle 12 Stunden auf neue Versionen.
  **Nach Updates suchen** prüft sofort, und **Alle aktualisieren** (sichtbar,
  sobald es ein Update gibt) aktualisiert diese Werkzeuge nacheinander. Gibt es
  nichts zu aktualisieren, sagt der Tab **Updates** das, zeigt, wann zuletzt
  geprüft wurde, und bietet denselben Button an.
- Der Eintrag **Werkzeuge** in der Seitenleiste zeigt, wie viele installierte
  Werkzeuge ein Update haben, und nichts, wenn alle aktuell sind.

- Jedes Werkzeug außer der Laravel CLI landet neben PHP in deinem `PATH` und
  wird vollständig von Yerd verwaltet, kommt sich also nicht mit einer
  Systeminstallation in die Quere. Die Laravel CLI hat keinen `PATH`-Shim:
  `laravel` in deinem Terminal ist der Laravel-Installer, nicht diese CLI
  (siehe [Laravel CLI](#laravel-cli)).

## Über die Kommandozeile {#from-the-command-line}

```sh
yerd tools                      # list the tools and their install status
yerd install tool bun
yerd install tool composer
yerd install tool laravel       # build the Laravel installer (needs Composer)
yerd install tool wp-cli        # build WP-CLI (needs Composer)
yerd install tool go            # go + gofmt
yerd install tool laravel-cli   # the official Laravel CLI, for New site
yerd install tool adminer       # the Adminer database manager, on adminer.test
yerd uninstall tool bun         # remove a tool and its PATH commands
```

`yerd install tool <id>` ist idempotent – führe es erneut aus, um auf das
aktuell neueste Release zu aktualisieren. Die genaue Befehlsoberfläche steht in
der [CLI-Referenz zu Werkzeugen](../reference/cli/tooling).

::: tip WP-CLI aktualisieren
Weil Yerds `wp-cli` eine Composer-Installation und kein phar ist, greift
WP-CLIs eigenes `wp cli update` (sein phar-Selbstupdate) nicht und bricht mit
einem Fehler ab – nutze stattdessen `yerd install tool wp-cli` (oder
**Aktualisieren** auf der Werkzeuge-Seite), so wie du auch `composer self-update`
nicht auf Yerds verwaltetem Composer ausführen würdest.
:::

::: tip Rust aktualisieren
Klicke in der rustup-Zeile auf **Aktualisieren** oder führe
`yerd install tool rustup` aus, um die stabile Rust-Toolchain auf den neuesten
Stand zu bringen. Ist deine Standard-Toolchain festgepinnt oder eine Nightly,
stelle sie zuerst mit `rustup default stable` um; **Aktualisieren** erscheint,
sobald deine Standard-Toolchain stable folgt und es ein neueres stabiles Release
gibt.
:::

::: tip ngrok aktualisieren
Aktualisiere ngrok mit **Aktualisieren** auf der Werkzeuge-Seite oder
`yerd install tool ngrok`, nicht mit `ngrok update`: ngroks Selbstupdate
überschreibt Yerds verwaltete Binärdatei hinter seinem Rücken, sodass Werkzeuge
weiter die alte Version anzeigen würde.
:::

::: tip Go
Yerd installiert ein Go, das neueste stabile Release, und setzt weder `GOPATH`
noch `GOMODCACHE`, `GOTOOLCHAIN` oder `GOPROXY`. Module und heruntergeladene
Toolchains landen wie gewohnt in `~/go`, und verlangt die `go.mod` eines
Projekts ein neueres Go, holt `go` diese Toolchain selbst. Aktualisiere Yerds Go
mit **Aktualisieren** auf der Werkzeuge-Seite oder `yerd install tool go`, nicht
durch Ersetzen seiner Dateien. Yerds `go` und `gofmt` ignorieren ein in deiner
Shell gesetztes `GOROOT`, sodass ein altes `export GOROOT=...` von einer anderen
Go-Installation sie nicht auf die falsche Standardbibliothek lenken kann.
:::

## Laravel CLI {#laravel-cli}

Die **Laravel CLI** (`laravel-cli`) ist das offizielle Laravel-Kommandozeilenwerkzeug,
das [Neue Site](./sites#create-a-new-site) ausführt, um
[Laravel Rust](./laravel-rust)- und [Laravel Go](./laravel-go)-Apps anzulegen.
Yerd lädt sie bei der ersten Nutzung herunter oder wenn du sie hier
installierst, und prüft sie vor der Installation gegen den `digest` des
GitHub-Releases und die `sha256.sum` des Releases. Sie kommt nicht in deinen
`PATH`, sodass `laravel` der [Laravel-Installer](#from-the-command-line) bleibt
(oder dein eigenes, per Composer installiertes `laravel`); ihre Zeile unter
Werkzeuge zeigt keine Befehle und *nicht in deinem PATH*.
Laravel Go braucht 0.5.0 oder neuer: **Aktualisieren** in ihrer Zeile,
**Laravel CLI aktualisieren** in Neue Site oder `yerd install tool laravel-cli`
holt das neueste Release. Beim Deinstallieren wird sie aus Yerds Datenordner
entfernt; das nächste Anlegen lädt sie erneut herunter.

## Adminer {#adminer}

[Adminer](https://www.adminer.org) ist eine webbasierte Datenbankverwaltung.
Installiere es mit **Installieren** auf seiner Karte in den Werkzeugen oder mit
`yerd install tool adminer`: Yerd lädt die Version aus einer einzigen Datei von
GitHub und prüft sie gegen den `sha256`-Digest des Releases. Danach liefert Yerd
es selbst unter **`adminer.test`** aus, mit deiner
[Standard-PHP-Version](./php-versions) (die installiert sein muss), ohne Site,
Ordner oder `PATH`-Befehl, um die du dich kümmern musst.

- **Eine Datenbank öffnen.** Unter [Dienste](./services#in-the-desktop-app) hat
  das Zeilenmenü einer Datenbank **In Adminer öffnen**, oder führe
  `yerd adminer open mysql app` aus (oder `postgres`, `mariadb`; lass die
  Datenbank für die Serverübersicht weg). Yerd öffnet deinen Browser bereits
  angemeldet, als passwortloser Superuser des Dienstes. Der Link ist einmalig
  und 30 Sekunden gültig.
- **Nur von diesem Rechner.** `adminer.test` beantwortet nur Loopback-Anfragen:
  Ein Gerät über den [LAN-Zugriff](../reference/cli/lan) oder eine
  [geteilte](./sharing) URL bekommt ein `403`. Rufst du `adminer.test` direkt
  auf, siehst du das normale Anmeldeformular von Adminer, das leere Passwörter
  wie gewohnt ablehnt; nutze für die passwortlosen Yerd-Dienste also **In
  Adminer öffnen**.
- **Deine Sites und Proxys haben Vorrang.** Nutzt eine Site oder ein Proxy
  `adminer.test` (oder eine Wildcard, die es abdeckt), öffnet sich diese, und
  die Zeile von Adminer in den Werkzeugen warnt dich. Verlege Adminer mit
  **Ändern** in seiner Zeile oder mit `yerd adminer domain db.test`;
  `yerd adminer domain` zeigt die aktuelle Domain. Setzt du wieder
  `adminer.test`, gilt erneut die Standard-Domain.
- **Updates.** Yerd prüft wie bei jedem anderen Werkzeug auf neue
  Adminer-Versionen; aktualisiere mit **Aktualisieren** oder
  `yerd install tool adminer`. Die Deinstallation entfernt Adminer und beendet
  die Auslieferung seiner Domain.

## Externe Werkzeuge {#external-tools}

Die meisten dieser Werkzeuge musst du nicht von Yerd verwalten lassen. Hast du
`composer`, `node`, `bun`, `pnpm`, den `laravel`-Installer, `ngrok`, `zrok2`
oder `go` bereits in deinem `PATH` –
über Homebrew, `nvm`/`fnm`, ein globales `composer require` usw. -, **erkennt**
Yerd es und behandelt es als bereits verfügbar:

- Auf der Seite **Werkzeuge** zeigt das Werkzeug einen Chip **Extern** und den
  Ort, von dem dein Terminal es startet – du verwaltest es, nicht Yerd. Du
  kannst trotzdem **Yerds Kopie installieren** drücken; sie liegt in deinem
  `PATH` vor deiner, und du brauchst sie, wenn Yerd den Laravel-Installer oder
  WP-CLI bauen soll.
- Der [Laravel-Site-Assistent](./sites#create-a-new-laravel-site) und das
  Scaffolding von Sites akzeptieren externes Composer / Node / Bun / pnpm /
  Laravel als erfüllte Voraussetzung, sodass du nicht aufgefordert wirst, eine
  zweite Kopie zu installieren. Extern installiertes Composer und der
  Laravel-Installer laufen trotzdem unter der **Yerd-PHP-Version, die du
  wählst**, damit die Versionen konsistent bleiben.

Ein paar Dinge solltest du wissen:

- **WP-CLI ist die Ausnahme: Ein externes `wp` zählt nicht.** Yerd startet
  WP-CLI, indem es seinen eigenen Build direkt ausführt, statt `wp` aus deinem
  `PATH` aufzurufen. Es braucht also immer seine eigene Kopie und meldet eine
  selbst installierte nie als *Extern*. Dein `wp` funktioniert genau wie vorher;
  der [WordPress-Site-Assistent](./sites#create-a-new-wordpress-site) bietet
  einfach an, Yerds WP-CLI als Voraussetzung zu installieren.
- **Verwaltete Werkzeuge gewinnen.** Ist ein Werkzeug sowohl von Yerd
  installiert als auch in deinem `PATH`, hat das von Yerd verwaltete Vorrang
  (sein Shim in `{data}/bin` steht im `PATH` weiter vorn). Das gilt auch für
  `composer`: Installierst du Yerds Kopie, ändert sich, welches `composer` deine
  anderen Projekte bekommen.
- **Den *verwalteten* Laravel-Installer oder WP-CLI zu bauen braucht Yerds
  eigenen Composer.** Ein externer Composer reicht fürs *Scaffolding*, kann aber
  Yerds verwaltete Werkzeuge `laravel`/`wp-cli` nicht bauen – daher bleibt ihr
  **Installieren** deaktiviert, bis du Yerds Composer installierst. Beim
  Laravel-Installer kannst du darauf ganz verzichten und deine externe Kopie
  weiter nutzen; WP-CLI hat laut der Ausnahme oben keine solche Alternative.
- **Ein externes Go zählt erst ab 1.27.** Yerd führt dein `go version` aus, um
  die Version zu lesen. Ein älteres Go wird nicht als *Extern* angezeigt: Seine
  Karte sagt „Go 1.26.1 ist unter … installiert, braucht 1.27 oder neuer“ und
  bietet **Go installieren** an, oder du führst `yerd install tool go` aus.
  Yerds Go liegt in deinem `PATH` vor deinem, sodass das `go` deines Terminals
  das neue wird; deines bleibt liegen, damit du es selbst aktualisieren oder
  entfernen kannst. Das gilt auch, wenn dein `go env -w GOTOOLCHAIN` eine neuere
  Toolchain auswählen würde: Yerd bewertet die `go`-Binärdatei selbst.
  `yerd tools` zeigt sie als `not installed (found 1.26.1, needs 1.27+)`.
- **zrok wird als `zrok2` erkannt.** Die offizielle Binärdatei von zrok v2
  heißt `zrok2`, und nach diesem Namen sucht Yerd. Homebrews `zrok`-Formel
  installiert sie als `zrok`, was nicht als Extern erkannt wird; installiere
  Yerds Kopie, um `zrok2` zu bekommen.

::: tip So funktioniert die Erkennung
Weil der Daemon mit einer minimalen Umgebung läuft, liest Yerd den `PATH` deiner
Login-Shell, um Werkzeuge zu finden, die dein Terminal sieht (Homebrew, `fnm`,
ein globales Composer-bin, …). Es sucht nur **außerhalb** seines eigenen
`{data}/bin`, sodass ein Yerd-Shim nie für eine externe Installation gehalten
wird.
:::

## So funktioniert es {#how-it-works}

Das Modell entspricht dem von [PHP-Versionen](./php-versions) und
[Diensten](./services):

- **Eigenständige Binärdateien.** Jedes Werkzeug ist ein verschiebbarer Build – Bun, cloudflared, ngrok und zrok sind einzelne Binärdateien, pnpm ist eine native
  Binärdatei mit ihrem mitgelieferten `dist/`, Go ist der offizielle Toolchain-Baum, Composer ist ein phar, das
  Yerds verwaltetes PHP ausführt. Nichts wird kompiliert, nichts berührt
  Systempfade.
- **Geprüfte Downloads.** Jedes Artefakt wird vor der Installation geprüft,
  gegen die `SHASUMS256.txt` des Herausgebers (Bun), den `digest` des
  GitHub-Releases (pnpm, cloudflared, zrok), den SHA256 aus ngroks offiziellem
  Download-Archiv (ngrok), den sha256 im Download-Feed von go.dev (Go) oder
  `composer.phar.sha256sum` (Composer). Fehlt eine Prüfsumme, wird die
  Installation verweigert.
- **Installiert unter Yerds Datenverzeichnis.** Werkzeuge liegen in
  `{data}/tools/<id>/` (z. B. `~/Library/Application Support/io.yerd.Yerd/tools`
  unter macOS), neben deinen PHP-Installationen – ein PHP-Update stört sie also
  nie.
- **Im `PATH` verfügbar.** Ihre Befehle werden nach `{data}/bin` verlinkt, in
  dasselbe Verzeichnis, das die Shims `php`/`php<ver>` enthält. Nimm dieses
  Verzeichnis einmal in deinen `PATH` auf (siehe unten), und `composer`, `node`,
  `npm`, `bun`, … funktionieren einfach.
- **Proxy-fähig.** Jeder Befehl läuft über Yerd, das den
  [ausgehenden Proxy](./corporate-networks) einträgt, wenn deine Shell keinen
  eigenen Proxy nennt; das gilt auch für `ngrok`, `zrok2` und `go`. `cloudflared` ist die Ausnahme: Yerd lädt es über den
  Proxy herunter, aber sein Befehl verlinkt direkt auf die Binärdatei, und
  Tunnel laufen ohne Proxy-Einstellungen.
- **Rootless.** Alles läuft als dein Benutzer, ohne Rechteerhöhung.

## Yerds bin-Verzeichnis in den PATH aufnehmen {#put-yerd-s-bin-directory-on-your-path}

Die Werkzeugbefehle liegen in Yerds Verzeichnis `{data}/bin`. Installierst du
dein erstes Werkzeug über die CLI, wird es **automatisch in deine Shell
eingetragen** – meist ist also nichts zu tun. Hast du über die Desktop-App
installiert oder willst den Eintrag selbst verwalten, führe einmal aus:

```sh
yerd path install     # adds {data}/bin to your shell startup file
```

Öffne danach ein neues Terminal (oder lade deine Shell-Datei mit `source`).
Dann:

```sh
which composer        # → …/io.yerd.Yerd/bin/composer
node --version
npm --version
bun --version
```

`yerd path install` schreibt einen kleinen, abgegrenzten Block in die
Startdatei deiner Shell (`.zshrc`, `config.fish` oder bei Bash `.bashrc` plus
die Login-Datei, die Bash tatsächlich liest: `.bash_profile`, sonst
`.bash_login`, sonst `.profile`; `.bash_profile` wird nur angelegt, wenn keine
davon existiert). `yerd path uninstall` entfernt ihn; `yerd path print` zeigt
den Codeschnipsel, ohne eine Datei anzufassen.

::: info Nebeneinander mit Herd, Homebrew oder nvm
Yerds `bin`-Verzeichnis wird dem `PATH` **vorangestellt**, sodass sein
`node`/`composer` Vorrang vor anderen Kopien auf deinem Rechner hat. Sollen
lieber deine vorhandenen Werkzeuge gewinnen, setze ihre Verzeichnisse in deiner
Shell-Datei weiter nach vorn. Nichts, was Yerd installiert, verdeckt je ein
Werkzeug, das du nicht von ihm verwalten lässt.
:::

## Composer braucht PHP {#composer-needs-php}

Composer ist ein phar und läuft daher unter Yerds verwaltetem PHP – `composer`
nutzt deine [Standard-PHP-Version](./php-versions). Installiere zuerst
mindestens eine PHP-Version (`yerd install php 8.4`); sonst meldet `composer`,
dass kein PHP verfügbar ist. Node, Bun und pnpm sind eigenständig und haben
keine solche Abhängigkeit.

Der `composer`-Shim nutzt immer den **globalen Standard**, auch in einer Site,
die auf eine andere Version festgelegt ist. Um Composer stattdessen unter der
festgelegten Version einer Site auszuführen, nutze `yerd exec composer …` – es
führt dasselbe phar unter dem PHP dieser Site aus. Siehe
[Site-bewusste CLI](./php-versions#site-aware-cli-yerd-exec-and-yerd-which). Der
Shim selbst bleibt unverändert.

::: tip ext-intl und Co.
Yerds PHP-Builds bringen den **bulk**-Erweiterungssatz mit, darunter
`intl`, `sodium`, `mysqli` und mehr – Composer-Pakete, die sie verlangen,
installieren sich also ohne zusätzliche Schritte. Die Liste der mitgelieferten
Erweiterungen steht unter [PHP-Versionen](./php-versions).
:::

## Wo was liegt {#where-things-live}

| Pfad | Inhalt |
|---|---|
| `{data}/tools/composer/composer.phar` | Das Composer-phar. |
| `{data}/tools/bun/bun-<os>-<arch>/bun` | Die Bun-Binärdatei. |
| `{data}/tools/pnpm/pnpm-<os>-<arch>/pnpm` | Die pnpm-Binärdatei (`pnpx` daneben). |
| `{data}/tools/laravel/bin/laravel` | Der Laravel-Installer (über Composer gebaut). |
| `{data}/tools/wp-cli/vendor/wp-cli/wp-cli/php/boot-fs.php` | WP-CLI (über Composer gebaut). |
| `{data}/tools/cloudflared/cloudflared` | Die cloudflared-Binärdatei. |
| `{data}/tools/ngrok/ngrok` | Die ngrok-Binärdatei. |
| `{data}/tools/zrok/zrok2` | Die zrok-Binärdatei. |
| `{data}/tools/go/go/bin/{go,gofmt}` | Die Go-Toolchain. |
| `{data}/tools/laravel-cli/laravel` | Die Laravel CLI (kein `PATH`-Shim). |
| `{data}/tools/adminer/adminer.php` | Die Adminer-Version. |
| `{data}/web-tools/adminer/` | Das kleine Einstiegsskript und das Plugin, über die Yerd Adminer ausliefert, bei jedem Start neu geschrieben. |
| `{data}/bin/{composer,bun,bunx,pnpm,pnpx,laravel,wp,cloudflared,ngrok,zrok2,go,gofmt}` | Die `PATH`-Shims (die von Node stehen auf der Seite [Node.js](./node#where-things-live)). `cloudflared` verlinkt direkt auf die verwaltete Binärdatei. |
| `{data}/bin/{mysql,mysqldump,mariadb,mariadb-dump,psql,pg_dump,pg_dumpall,pg_restore,createdb,valkey-cli}` | Client-Befehle der Dienste, vorhanden, solange die Engine installiert ist. Siehe [Dienste und Datenbanken](./services#client-commands-on-your-path). |

`{data}` ist Yerds Datenverzeichnis pro Benutzer (`yerd status` und
`yerd path print` zeigen beide den genauen Pfad für deine Plattform).

## Siehe auch {#see-also}

- [CLI-Referenz zu Werkzeugen](../reference/cli/tooling) – jeder Befehl und jedes Flag.
- [Node.js](./node) – Node-Versionen, Standards und Präferenzen pro Site.
- [PHP-Versionen](./php-versions) – das Versionsmodell, dem diese Werkzeuge folgen.
- [Dienste und Datenbanken](./services) – derselbe Ansatz „Installation bei
  Bedarf“ für Datenbanken und Caches.
