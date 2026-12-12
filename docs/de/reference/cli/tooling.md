# Werkzeuge {#tooling}

Yerd installiert Entwicklerwerkzeuge, nämlich **Composer**, **Node.js**
(`node`/`npm`/`npx`), **Bun** (`bun`/`bunx`), **pnpm** (`pnpm`/`pnpx`), den
**Laravel-Installer** (`laravel`), **WP-CLI** (`wp`), **cloudflared** (den
Cloudflare-Tunnel-Connector für das [Teilen](../../guide/sharing)), die
Tunnel-Agenten **ngrok** (`ngrok`) und **zrok** (`zrok2`) sowie **Go**
(`go`/`gofmt`), als eigenständige Binärdateien in deinem `PATH`. Dazu kommt die
offizielle **Laravel CLI**, die Neue Site für Laravel Rust und Go nutzt und die
nicht in deinem `PATH` landet, und die Datenbankverwaltung **Adminer**, die Yerd
unter `adminer.test` ausliefert. Jedes Werkzeug wird durch eine kurze `id`
bezeichnet: `composer`, `node`, `bun`, `pnpm`, `laravel`, `wp-cli`,
`cloudflared`, `ngrok`, `zrok`, `go`, `laravel-cli` oder `adminer`. Die Anleitung
[Werkzeuge](../../guide/tooling) erklärt das Modell ausführlich; diese Seite ist
die Befehlsreferenz.

::: info Verwaltete Versionen
Node-Releases werden nebeneinander aufbewahrt. Andere Werkzeuge installieren ihr
neuestes Release. Installierst du dein erstes Werkzeug über die CLI, wird das
bin-Verzeichnis von Yerd automatisch zu deinem `PATH` hinzugefügt; du kannst
auch [`yerd path install`](#path-setup) ausführen.
:::

## Auflisten {#listing}

| Befehl | Beschreibung |
| --- | --- |
| `yerd tools` | Alle Werkzeuge auflisten: Installationsstatus, installierte Version und die Befehle, die es bereitstellt. |

```sh
yerd tools
```

```text
TOOL         STATUS                               COMMANDS            LOCATION
composer     2.10.1                               composer            -
node         external                             node,npm,npx        /opt/homebrew/bin/node
bun          not installed                        bun,bunx            -
pnpm         not installed                        pnpm,pnpx           -
cloudflared  2025.11.1                            cloudflared         -
ngrok        not installed                        ngrok               -
zrok         not installed                        zrok2               -
rustup       1.29.0 (cargo 1.96.0, rustc 1.96.0)  rustup,cargo,rustc  -
go           external 1.27.4                      go,gofmt            /usr/local/go/bin/go
laravel-cli  0.5.0                                -                   -
adminer      v6.3.2                               -                   -
```

`laravel-cli` und `adminer` stellen keine Befehle bereit, daher zeigt `COMMANDS` `-`.

`LOCATION` ist bei Werkzeugen mit Status `external` gefüllt, also solchen, die
schon aus einer anderen Quelle als Yerd in deinem `PATH` liegen (Homebrew,
`nvm`/`fnm`, ein globaler Composer, …), und bei einem `go`, das gefunden wurde,
aber zu alt ist. Was das bedeutet und warum es für sie keine Aktion zum
Installieren oder Aktualisieren gibt, steht in der Anleitung
[Werkzeuge](../../guide/tooling#external-tools).

Ein `go` in deinem `PATH` gilt erst ab Go 1.27 als `external`, und sein Status
zeigt die Version, die es meldet (`external 1.27.4`). Ein älteres erscheint als
`not installed (found 1.26.1, needs 1.27+)`, mit seinem Speicherort.
Führe `yerd install tool go` aus, um die Kopie von Yerd zu installieren, die in
deinem `PATH` davor liegt. Führe denselben Befehl erneut aus, um das Go von Yerd
auf das neueste Release zu aktualisieren.

Mit `--json` bekommst du maschinenlesbare Ausgabe.

## Installieren und aktualisieren {#installing-updating}

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd install tool <ID>` | Die neueste Version des Werkzeugs installieren und dann seine Befehle im `PATH` bereitstellen: ein **geprüfter Release-Download** für `node` / `bun` / `pnpm` / `composer` / `cloudflared` / `ngrok` / `zrok` / `go` oder ein **Composer-Build** (`create-project`) für `laravel` / `wp-cli`. **Idempotent**: Führe es erneut aus, um auf die aktuell neueste Version zu aktualisieren. Bei `node` wird das neue Release neben dem alten installiert, und ein bestehender Standard bleibt erhalten; wähle es also mit `yerd node use <version>` aus, um die Shims `node`/`npm`/`npx` umzustellen. | `yerd install tool node` |
| `yerd uninstall tool <ID>` | Die Dateien des Werkzeugs und seine Befehle im `PATH` entfernen. `cloudflared` wird verweigert, solange ein Tunnel läuft, und behält deine Cloudflare-Anmeldung und deine Tunnel. | `yerd uninstall tool bun` |

```sh
yerd install tool composer    # PHP dependency manager (needs a PHP version)
yerd install tool node        # latest Node LTS - node, npm, npx
yerd install tool bun         # bun + bunx
yerd install tool pnpm        # pnpm + pnpx
yerd install tool laravel     # the laravel new installer (needs Composer)
yerd install tool wp-cli      # the wp command for WordPress (needs Composer)
yerd install tool cloudflared # the Cloudflare Tunnel connector for sharing
yerd install tool ngrok       # the ngrok agent
yerd install tool zrok        # the zrok agent (zrok2)
yerd install tool go          # go + gofmt (run again to update)
yerd install tool adminer     # Adminer, served on adminer.test
yerd install tool node        # run again to add the newest LTS beside the old one
yerd node use 24              # then select it; the default isn't moved for you
yerd uninstall tool bun       # remove bun and prune its shims
```

`<ID>` ist eines von `composer`, `node`, `bun`, `pnpm`, `laravel`, `wp-cli`,
`cloudflared`, `ngrok`, `zrok`, `rustup`, `go`, `laravel-cli` oder `adminer`. Eine
unbekannte ID liefert einen Fehler `not_found`.

`yerd install tool laravel-cli` lädt das neueste offizielle Release der Laravel
CLI (geprüft gegen ihren GitHub-`digest` und `sha256.sum`) in den Datenordner
von Yerd, ohne etwas zu deinem `PATH` hinzuzufügen; `laravel` bleibt der
Laravel-Installer. Laravel Go braucht 0.5.0 oder neuer.

Für ein rustup, das schon auf deinem Rechner ist, führt `yerd install tool rustup` `rustup update stable --no-self-update` aus, um die stabile Rust-Toolchain zu aktualisieren, und `yerd uninstall tool rustup` wird verweigert (nutze `rustup self uninstall`).

::: warning Composer braucht PHP
`composer` läuft unter dem verwalteten PHP von Yerd, installiere also zuerst
mindestens eine [PHP-Version](./php). Node, Bun und pnpm sind eigenständig. Der
Laravel-Installer und WP-CLI sind Composer-Pakete und brauchen daher ebenfalls
zuerst den eigenen Composer von Yerd.
:::

::: tip WP-CLI hat kein Phar-Selbstupdate
Das `wp-cli` von Yerd ist eine Composer-Installation, daher passt der eigene
Unterbefehl `wp cli update` von WP-CLI nicht und schlägt fehl. Führe zum
Aktualisieren stattdessen erneut `yerd install tool wp-cli` aus.
:::

## Node-Versionen {#node-versions}

```sh
yerd install tool node 24       # latest available 24.x release
yerd install tool node v22.9.0  # exact release
yerd install tool node lts/iron # newest release of the Iron LTS line
yerd node list                  # installed releases and global default
yerd node use 24                # select highest installed 24.x globally
yerd node use 22 --site blog    # save a preference for blog
yerd node unset --site blog     # clear blog's saved preference
yerd node uninstall 22.9.0      # remove one installed release
yerd exec npm install           # use the project's selected Node and npm
yerd which --json node          # show version, path, site, and source
```

| Befehl | Beschreibung |
| --- | --- |
| `yerd node list` | Installierte Releases; das Release, auf das der globale Standard aufgelöst wird, ist mit `(Standard)` markiert (ein unvollständiger Standard wie `22` markiert das höchste installierte 22.x). |
| `yerd node use <SELECTOR> [--site <NAME>]` | Die Auswahl gegen die installierten Releases auflösen und die exakte Version als globalen Standard oder als Vorgabe der Site speichern. |
| `yerd node unset --site <NAME>` | Die gespeicherte Vorgabe einer Site löschen, sodass sie ihrer Projektdatei oder dem globalen Standard folgt. Idempotent. |
| `yerd node uninstall <VERSION>` | Ein exakt angegebenes installiertes Release entfernen und die verbleibenden Releases ausgeben. Wird verweigert, solange der globale Standard nur auf dieses Release aufgelöst wird; Vorgaben von Sites, die ins Leere zeigen würden, werden gelöscht. |

Numerische Auswahlen akzeptieren eine Hauptversion, major.minor oder ein exaktes
major.minor.patch, mit optionalem Präfix `v`. Unvollständige Auswahlen wählen
die höchste passende Version. `node` wählt das neueste Release, `lts/*` das
neueste LTS-Release und `lts/<codename>` (zum Beispiel `lts/iron`, Groß-/
Kleinschreibung egal) das neueste Release dieser LTS-Linie. Setze `'lts/*'` in
zsh in Anführungszeichen. Die Installation löst gegen den Release-Index von Node
auf; `node use`, `exec` und `which` lösen nur gegen vollständig installierte
Releases auf und vergleichen `lts/<codename>` mit dem bei der Installation
gespeicherten Codenamen. Beim Ausführen eines Befehls wird keine Laufzeit
heruntergeladen.

`yerd install tool node [<SELECTOR>]` streamt seinen Fortschritt wie andere
Werkzeuginstallationen (mit `--json` blockiert es und gibt das Ergebnis aus).
Eine Installation mit Versionsangabe behält einen bestehenden globalen Standard
bei. Die erste Installation wird zum Standard, wenn es keinen gibt.
`yerd install tool node` installiert das neueste LTS und behält zuvor
installierte Releases; es wird nur zum Standard, wenn es keinen gibt, ein
bestehender Standard bleibt also erhalten. Releases unter Hauptversion 9 lassen
sich nicht installieren, auch nicht mit `yerd install tool node 8`. In der
Desktop-App lassen sich auf der [Node-Seite](../../guide/node) einzelne Releases
durchsuchen, installieren, aktualisieren und deinstallieren.

`yerd exec node`, `npm` und `npx` wählen die nächstgelegene `.nvmrc` oder
`.node-version` des Projekts, dann eine gespeicherte Vorgabe der Site, dann den
globalen Standard. Siehe [Node-Auflösung](./exec#node-resolution). Die einfachen
Befehle `node`, `npm` und `npx` im `PATH` von Yerd nutzen weiterhin den
globalen Standard. `yerd tools` zeigt die Version dieses Standards; die
Node-Seite der Desktop-App markiert ihn mit einem Stern.

`yerd uninstall tool node` entfernt alle verwalteten Node-Releases und ihre
Befehle und löscht den globalen Standard und jede gespeicherte Vorgabe einer
Site. Bestehende Installationen in `{data}/tools/node` bleiben ohne Migration
nutzbar. Neue Releases liegen in `{data}/tools/node-versions/<version>`.

## Adminer {#adminer}

`yerd install tool adminer` lädt die neueste Adminer-Version (geprüft gegen ihren
GitHub-`digest`), die Yerd dann unter `adminer.test` ausliefert, nur für diesen
Rechner und mit deiner Standard-PHP-Version. Siehe die Anleitung
[Werkzeuge](../../guide/tooling#adminer).

| Befehl | Beschreibung |
| --- | --- |
| `yerd adminer open <SERVICE> [<DATABASE>]` | Öffnet Adminer in deinem Browser, angemeldet bei einem laufenden SQL-Dienst (`mysql`, `mariadb` oder `postgres`) als dessen passwortloser Superuser, in `<DATABASE>` oder der Serverübersicht. Gibt die einmalige Anmelde-URL aus, die 30 Sekunden gültig ist; lässt sich der Browser nicht öffnen, öffne diese URL selbst. |
| `yerd adminer domain` | Gibt die Domain aus, unter der Adminer erreichbar ist, und die Site oder den Proxy, die sie nutzen, falls vorhanden (eine Site oder ein Proxy hat immer Vorrang). |
| `yerd adminer domain <DOMAIN>` | Verlegt Adminer auf eine andere Domain unter deiner TLD, z. B. `db.test`. Wildcards und Domains, die bereits eine Site oder ein Proxy nutzt, werden abgelehnt. `adminer.test` stellt die Standard-Domain wieder her. |

```sh
yerd adminer open mysql app     # sign in to MySQL and open the app database
yerd adminer open postgres      # the PostgreSQL server overview
yerd adminer domain db.test     # serve Adminer on db.test instead
yerd adminer domain             # show the current domain
```

`open` schlägt mit einer klaren Meldung fehl, wenn Adminer nicht installiert ist,
eine Site oder ein Proxy seine Domain nutzt, deine Standard-PHP-Version nicht
installiert ist, Yerds Web-Proxy nicht läuft oder `.test`-Namen nicht aufgelöst
werden, oder wenn der Dienst kein laufender SQL-Dienst ist. Mit `--json` gibt
`open` die Antwort `adminer_url` aus, ohne einen Browser zu öffnen, da der
Anmeldelink nur einmal funktioniert, und `domain` gibt
`{"domain": …, "conflict": …}` aus.

## PATH einrichten {#path-setup}

Die Werkzeugbefehle liegen im Verzeichnis `{data}/bin` von Yerd. Den
`PATH`-Eintrag deiner Shell dafür verwaltest du mit `yerd path`:

| Befehl | Beschreibung |
| --- | --- |
| `yerd path install` | `{data}/bin` zur Startdatei deiner Shell hinzufügen (idempotent; deckt zsh, bash und fish ab). |
| `yerd path uninstall` | Den `PATH`-Block von Yerd aus der Startdatei deiner Shell entfernen. |
| `yerd path print` | Das Shell-Snippet ausgeben, ohne eine Datei zu ändern (für `eval` oder manuelle Nutzung). |

```sh
yerd path install     # then open a new terminal
```

## Exit-Codes {#exit-codes}

Diese Befehle folgen den üblichen [Exit-Codes](./#exit-codes) der CLI: `0` bei
Erfolg, `1` bei einem Daemon-Fehler (z. B. eine unbekannte Werkzeug-ID, ein
fehlgeschlagener Download oder eine abweichende Prüfsumme) und `69`, wenn der
Daemon nicht erreichbar ist.

## Siehe auch {#see-also}

- [Anleitung zu Werkzeugen](../../guide/tooling): das vollständige Modell und wo die Dateien liegen.
- [PHP-Referenz](./php): das Versionsmodell, dem diese Werkzeuge folgen.
- [Dienste-Referenz](./services): derselbe Ansatz der Installation bei Bedarf.
