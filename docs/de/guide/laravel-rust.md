# Laravel Rust {#laravel-rust}

Laravel-Rust-Apps sind kein PHP: Jede betreibt ihren eigenen HTTP-Server. Yerd
gibt ihnen trotzdem eine `.test`-Domain, HTTPS, zusätzliche Domains,
Antwort-Header, Freigaben und LAN-Zugriff. Es leitet die Anfragen der Site an
die App auf einem lokalen Port weiter statt an PHP-FPM und kann die App für dich
starten, wenn du die Site öffnest.

## Eine neue Laravel-Rust-Site erstellen {#create-a-new-laravel-rust-site}

Yerd kann mit der offiziellen Laravel-CLI (`laravel new <name> --rust`) eine
neue Laravel-Rust-App für dich erstellen, ihre Datenbank einrichten, sie
registrieren und sofort ausliefern. Danach musst du nichts mehr ausführen: Der
erste Aufruf baut und startet die App (siehe [Die App ausführen](#running-the-app)).

### Was du brauchst {#what-you-need}

- **Rust 1.99 oder neuer, über rustup.** Yerd prüft das, bevor es irgendetwas
  erstellt, und bricht mit einer Meldung ab, wenn Rust fehlt, zu alt ist oder
  rustup keine nutzbare Toolchain hat. Installiere oder aktualisiere es über die
  rustup-Zeile unter [Werkzeuge](./tooling) oder führe
  `yerd install tool rustup` aus, das `rustup update stable` ausführt, wenn
  rustup bereits vorhanden ist. Ist deine Standard-Toolchain festgepinnt oder
  eine Nightly, führe zuerst `rustup default stable` aus. Yerd verwendet rustups eigenes `rustc` in
  `~/.cargo/bin`, auch wenn ein Rust von Homebrew oder der Distribution früher
  in deinem `PATH` steht.
- **Eine C-Toolchain**, um die App zu bauen: unter macOS die Xcode Command Line
  Tools (`xcode-select --install`), unter Linux ein C-Linker (`cc`, zum
  Beispiel aus `build-essential`) sowie `curl` und `tar`.
- **Node.** Yerd installiert es, wenn es fehlt.
- **Die Laravel-CLI.** Yerd lädt sie beim ersten Gebrauch in seinen eigenen
  Datenordner herunter. Sie wird nicht zu deinem `PATH` hinzugefügt, und ein
  über Composer installiertes `laravel` bleibt unangetastet.

### In der Desktop-App {#in-the-desktop-app}

1. Klicke auf der Seite **Sites** auf **Neue Site** und wähle die Kachel
   **Laravel**. Gib den **Projektnamen** ein: Er muss mit einem Buchstaben
   beginnen und darf nur Buchstaben, Ziffern und `-` enthalten. Wähle dann
   **Rust** unter **Sprache**. Eine PHP-Auswahl gibt es nicht, da die App ihren
   eigenen Server betreibt. Wähle den **Speicherort** und ob die Site über
   **HTTPS** ausgeliefert werden soll, dann **Weiter: Optionen**.

   <ThemedImage light="/images/create-laravel-rust-1-light.webp" dark="/images/create-laravel-rust-1-dark.webp" alt="Der Schritt Projekt im Dialog Neue Site mit ausgewählter Kachel Laravel und Rust unter Sprache, dem Projektnamen orders, dem Speicherort ~/Sites und HTTPS an, ohne PHP-Versionsauswahl" />

   Fehlt rustup, bietet ein Schritt **Fehlende Werkzeuge** an, es zuerst zu
   installieren. Ist rustup vorhanden, Rust aber älter als 1.99, nennt die Zeile
   deine Version und bietet **Rust aktualisieren** an, das
   `rustup update stable` ausführt (**Fehlende Werkzeuge installieren** macht
   dasselbe). Das CLI-Gegenstück ist `yerd install tool rustup`. Ist deine
   Standard-Toolchain festgepinnt oder eine Nightly, ändert das Aktualisieren
   von stable nichts daran: Die Zeile sagt dir dann, dass du
   `rustup default stable` ausführen sollst.

2. **Optionen** fragt nur nach der **Datenbank**. Der Streifen **Was Yerd tun
   wird** zeigt die Befehle, die der Job ausführt. Klicke auf **Site
   erstellen**.

   <ThemedImage light="/images/create-laravel-rust-2-light.webp" dark="/images/create-laravel-rust-2-dark.webp" alt="Der Schritt Optionen für eine neue Laravel-Rust-Site: die Datenbankauswahl mit SQLite (daneben PostgreSQL und MySQL) und der Streifen Was Yerd tun wird mit laravel new orders --rust und laravel migrate" />

3. Die Fortschrittsansicht hakt jede Phase ab und zeigt unter der laufenden die
   neueste Ausgabe. **Projekt wird erstellt** lädt die Starter-App herunter,
   führt `npm install` aus und kompiliert sie, daher kann das erste Erstellen
   mehrere Minuten dauern. Du kannst den Dialog schließen: Das Erstellen läuft
   im Hintergrund weiter.

   <ThemedImage light="/images/create-laravel-rust-3-light.webp" dark="/images/create-laravel-rust-3-dark.webp" alt="Der Dialog Neue Site beim Erstellen von orders.test nach 1 Minute 35 Sekunden: Vorabprüfung erledigt, Projekt wird erstellt läuft mit der cargo-build-Ausgabe im Protokoll darunter, Konfiguration, Migrationen, Registrierung bei Yerd und Bereit stehen noch aus" />

4. Wenn alles fertig ist, zeigt der Dialog die Adresse der Site mit **Im Editor
   öffnen**, **Finder** und **Site öffnen**.

   <ThemedImage light="/images/create-laravel-rust-4-light.webp" dark="/images/create-laravel-rust-4-dark.webp" alt="Der fertige Dialog für die neue Laravel-Rust-Site: orders.test ist bereit unter https://orders.test, Laravel Rust mit SQLite, Dauer 4 min 12 s, mit Editor öffnen, Finder und Site öffnen" />

### Über die CLI {#from-the-cli}

```sh
yerd laravel-rust new orders
yerd laravel-rust new storefront --path ~/Sites --database postgres --secure
```

Die App wird im aktuellen Verzeichnis erstellt, sofern `--path` keinen anderen
Ordner angibt; `--database` wählt die Datenbank, und `--secure` liefert sie über
HTTPS aus. Der Befehl folgt der Ausgabe des Jobs, bis er fertig ist. Siehe
[`yerd laravel-rust new`](../reference/cli/laravel-rust#create-a-site).

### Die Datenbank {#the-database}

Die **Datenbank** ist standardmäßig **SQLite**: eine Datei im Projekt, nichts,
was laufen muss. **PostgreSQL** und **MySQL** nutzen Yerds eigenen Dienst,
installieren und starten ihn bei Bedarf und legen eine Datenbank mit dem Namen
der Site an (Bindestriche werden zu Unterstrichen). Yerd stellt das
Cargo-Feature `laravel-rust` der App sowie die Zeilen `DB_CONNECTION` und
`DATABASE_URL` in `.env` passend um und führt dann `laravel migrate` aus, damit
die erste Seite funktioniert.

### Was passiert {#what-happens}

| Phase | Was Yerd tut |
| --- | --- |
| Vorabprüfung | Prüft Namen und Ordner, prüft Rust, installiert bei Bedarf Node und holt die Laravel-CLI. Noch wird nichts erstellt. |
| Datenbank wird eingerichtet | Nur PostgreSQL und MySQL: startet den Dienst und legt die Datenbank an. |
| Projekt wird erstellt | Führt `laravel new <name> --rust` aus: lädt den Starter herunter, führt `npm install` aus, kompiliert ihn und erzeugt `APP_KEY`. |
| Konfiguration | Stellt das Cargo-Feature und `.env` auf die gewählte Datenbank um. |
| Migrationen | Führt `laravel migrate` aus. |
| Registrierung bei Yerd | Liefert den Ordner als Site aus. Er wird als Laravel Rust erkannt, bekommt seinen Port und den Prozess `laravel-rust`, und `APP_URL` wird auf seine Adresse gesetzt. |

Bauen und Migrieren haben bis zu eine Stunde Zeit, für langsame erste
Kompiliervorgänge. Schlägt ein Schritt bis einschließlich der Migrationen fehl
oder wird abgebrochen, entfernt Yerd den neuen Ordner und löscht eine
Datenbank, die es angelegt hat. Sind die Migrationen abgeschlossen, kommt ein
Abbruch zu spät: Yerd registriert die Site trotzdem, setzt `APP_URL` und behält
Ordner und Datenbank. Yerd verweigert das Erstellen in einem Ordner, der
bereits Dateien enthält. Ein vorhandener leerer Ordner wird ersetzt: Er wird
entfernt, bevor die Laravel-CLI ihn neu anlegt, und nicht wiederhergestellt,
wenn das Erstellen fehlschlägt. Die Laravel-CLI legt unter Umständen einen
kleinen Cache für die Update-Prüfung in `~/.laravel/` ab.

In der CLI bricht Strg-C das Erstellen auf dieselbe Weise ab: Bevor die
Migrationen abgeschlossen sind, stoppt Yerd den Build, entfernt den neuen Ordner
und löscht eine Datenbank, die es angelegt hat; danach wird das Erstellen
normal abgeschlossen. Drücke erneut Strg-C, um nicht länger zu warten.

## Erkennung {#detection}

Ein geparkter oder verknüpfter Ordner ist eine Laravel-Rust-Site, wenn seine
`Cargo.toml` `laravel-rust` unter `[dependencies]` aufführt. Yerd kennzeichnet
die Site in der Desktop-App als **Laravel Rust** und in der PHP-Spalte von
`yerd sites` als `laravel-rust` und liefert sie nie mit PHP aus. Ein neuer
Ordner in einem geparkten Verzeichnis wird erkannt, sobald er erscheint; eine
verknüpfte Site oder eine geparkte Site, die Yerd bereits kennt, wird bei der
nächsten Site-Änderung, beim nächsten Neuscan oder Daemon-Neustart neu erkannt.

Eine umbenannte Abhängigkeit (`framework = { package = "laravel-rust", ... }`)
zählt ebenfalls. Eine Abhängigkeit, die nur über `[workspace.dependencies]`
deklariert ist, wird nicht erkannt.

Wähle in der Desktop-App die Site auf der Seite **Sites** aus. Der Inspektor
zeigt das Framework als **Laravel Rust** und blendet die reinen
PHP-Einstellungen aus. Seine Karte **Laravel Rust** zeigt die Adresse, an die
Yerd weiterleitet, den Schalter **Mit Yerd ausführen** und eine Warnung, wenn
die App Yerds Proxy noch nicht vertraut (siehe
[Yerds Proxy-Headern vertrauen](#trusting-yerd-s-proxy-headers)).

<ThemedImage light="/images/laravel-rust-site-light.webp" dark="/images/laravel-rust-site-dark.webp" alt="Die Seite Sites mit ausgewählter storefront.test: Die Liste kennzeichnet sie als Laravel Rust ohne PHP-Version, und der Inspektor zeigt Framework „Laravel Rust, läuft auf eigenem Server“, darunter eine Karte Laravel Rust mit der Adresse 127.0.0.1:8100, dem eingeschalteten Schalter Mit Yerd ausführen und einer Warnung „Proxy nicht vertraut“ mit der trust_proxies-Zeile zum Kopieren" />

## Der Port {#the-port}

Jede Laravel-Rust-Site bekommt einen eigenen Loopback-Port aus dem Bereich
`8100`-`8999`. Yerd wählt einen freien Port, den keine andere Yerd-Einstellung
nutzt (Dienste, E-Mails, Web-, DNS- oder LAN-Setup-Ports oder ein lokales
Proxy-Ziel), speichert ihn in seiner Konfiguration und behält ihn: Die Site
bekommt nach einem Neustart denselben Port. Jede Anfrage an die Domains der
Site, über HTTP oder HTTPS, wird an `127.0.0.1:<port>` weitergeleitet (oder an
`[::1]:<port>`, wenn die App nur auf IPv6 lauscht), mit unverändertem
`Host`-Header, ergänzt um `X-Forwarded-For`, `X-Forwarded-Host` und
`X-Forwarded-Proto`, und WebSocket-Upgrades werden durchgereicht.

Den Port siehst du mit:

```sh
yerd laravel-rust status my-app
```

## Die App ausführen {#running-the-app}

### Yerd führt sie für dich aus {#yerd-runs-it-for-you}

Du musst nichts einrichten. Wenn Yerd eine Laravel-Rust-Site zum ersten Mal
erkennt, fügt es einen [Site-Prozess](./site-processes) namens `laravel-rust`
hinzu, der

```sh
[ -d node_modules ] || npm install && SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev
```

bei der ersten Anfrage im Site-Ordner ausführt. Ein frischer Klon bekommt so
einmal sein `npm install`, und ein bereits installierter startet sofort. Yerd
zeigt die Ladeseite, während die App gebaut wird und startet, hält sie am
Laufen, solange du die Site nutzt, und stoppt sie nach 30 Minuten Leerlauf
(oder nach dem globalen Leerlauf-Timeout, wenn das länger ist), da ein kalter
Neustart einen langsamen `cargo build` bedeuten kann. Ein Leerlauf-Timeout pro
Site, gesetzt in der Karte **Prozesse** der Site, hat Vorrang vor beidem.

Wenn du die App lieber selbst ausführen willst, schalte das ab:

```sh
yerd laravel-rust off my-app
```

oder schalte **Mit Yerd ausführen** in der Karte **Laravel Rust** der Site in
der Desktop-App aus. Yerd merkt sich die Wahl: Der Prozess wird bei einem
Neuscan oder Neustart nicht wieder hinzugefügt. Wird die Site entfernt (die
Verknüpfung aufgehoben oder ihr Ordner nicht mehr geparkt), vergisst Yerd die
Wahl, sodass der Server beim erneuten Hinzufügen der Site wieder an ist.
`yerd laravel-rust on my-app` schaltet ihn wieder ein.

### Selbst ausführen {#run-it-yourself}

Solange Yerd die App nicht ausführt, zeigen `yerd laravel-rust status` und die
Desktop-App den Befehl, den du im Site-Ordner ausführen musst, mit bereits
eingetragenem Port der Site:

```sh
SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev
```

## Der erste Build und Rebuilds {#the-first-build-and-rebuilds}

Ein kalter `cargo build` kann mehrere Minuten dauern, deshalb hat der
verwaltete Prozess `laravel-rust` bis zu 20 Minuten Zeit, um auf seinem Port zu
lauschen, statt der üblichen Minute. Öffne **Show output** auf der Ladeseite, um
dem Build live zuzusehen. Während die App kompiliert oder nach dem Speichern
einer Datei neu startet, lauscht nichts auf dem Port. Yerd zeigt einem Browser
in dieser Lücke die sich selbst aktualisierende Ladeseite und allem anderen ein
`503` mit `Retry-After` statt eines Fehlers und geht zu deiner Seite weiter,
sobald die App wieder da ist.

<ThemedImage light="/images/laravel-rust-loading-light.png" dark="/images/laravel-rust-loading-dark.png" alt="Die Ladeseite für storefront.test: „Starting processes 1:05“, mit aufgeklapptem Show output und der Ausgabe des aktuellen Laufs: der cargo build des Servers beim Kompilieren von Crates, beschriftet mit [server], und die Bereit-Zeilen des Vite-Dev-Servers, beschriftet mit [vite]" />

Das Ausgabe-Panel folgt der neuesten Zeile, sobald sie ankommt, es sei denn, du
scrollst nach oben, um etwas nachzulesen. Es erscheint nur bei Anfragen von
diesem Rechner: Ein Handy in deinem LAN oder ein Besucher eines geteilten Links
sieht die Ladeseite ohne das Panel.

Die Ladeseite erscheint auch, wenn du die App selbst ausführst und sie nicht
läuft. Verschwindet sie nie, prüfe die Build-Ausgabe:

```sh
yerd processes logs my-app laravel-rust
```

oder **Protokolle** in der Zeile `laravel-rust` der Karte **Prozesse** der Site.

## cargo und node {#cargo-and-node}

Der Prozess läuft wie jeder Site-Prozess über deine Login-Shell. Yerds
verwaltetes `node` und `npm` stehen im `PATH` vorne, danach `~/.cargo/bin` (wo
rustup `cargo` installiert), falls vorhanden, und dann dein Login-`PATH`. Die
App wird also mit rustups Toolchain gebaut, derselben, die Yerd beim Erstellen
einer App prüft, auch wenn ein Rust von Homebrew oder der Distribution früher in
deinem Login-`PATH` steht. Andere Site-Prozesse behalten `~/.cargo/bin` am Ende.
Du kannst rustup auf der Seite [Werkzeuge](./tooling) der Desktop-App
installieren.

## Yerds Proxy-Headern vertrauen {#trusting-yerd-s-proxy-headers}

Die App glaubt den `X-Forwarded-*`-Headern nur, wenn sie angewiesen ist, dem
Proxy zu vertrauen. Ohne das baut sie auf einer HTTPS-Site `http://`-Links.
Enthält `src/app.rs` keinen `trust_proxies`-Aufruf, zeigen
`yerd laravel-rust status` und die Desktop-App eine Warnung mit der Zeile, die
du deinem Middleware-Setup hinzufügen musst:

```rust
middleware.trust_proxies(["127.0.0.1", "::1"]);
```

Yerd bearbeitet nie deinen Quellcode.

## APP_URL {#app-url}

Hat die `.env` der Site eine aktive Zeile `APP_URL=`, hält Yerd sie mit der
Adresse der Site im Einklang: Wenn Yerd die Site zum ersten Mal erkennt, du
HTTPS ein- oder ausschaltest, die primäre Domain änderst oder **Mit Yerd
ausführen** einschaltest, wird sie auf `https://my-app.test` (bzw. das aktuelle
Schema und die aktuelle Domain) umgeschrieben. Ein auskommentiertes oder
fehlendes `APP_URL` bleibt unangetastet.

## Gut zu wissen {#good-to-know}

- Benennst du den Prozess `laravel-rust` mit `yerd processes edit` um, wird er
  zu einem gewöhnlichen Prozess: Er verliert die 20-minütige Startfrist, und der
  Schalter zeigt aus. `yerd laravel-rust on` verweigert dann, solange dieser
  Prozess auf dem Port der Site wartet; entferne ihn oder benenne ihn zurück in
  `laravel-rust`.
- Einen Prozess, den du selbst `laravel-rust` genannt hast, ersetzt `on` und
  entfernt `off`. Nur genau der Befehl, den Yerd schreibt, bekommt die
  20-minütige Startfrist.
- Routenregeln (`yerd route add`) werden auf einer Laravel-Rust-Site abgelehnt:
  Ihr eigener Server übernimmt das gesamte Routing.
- Der Prozess `laravel-rust` wird nie in einen Export der
  [Projektdatei](./project-file) geschrieben, weil sein Befehl den Port dieses
  Rechners enthält.
- PHP-Einstellungen, Xdebug und Insights gelten nicht für Laravel-Rust-Sites.

## Siehe auch {#see-also}

- [`yerd laravel-rust`](../reference/cli/laravel-rust) – die Befehlsreferenz.
- [Eine neue Site erstellen](./sites#create-a-new-site) – der Dialog Neue Site.
- [Site-Prozesse](./site-processes) – wie Prozesse bei Bedarf starten, warten und stoppen.
- [Konfigurationsreferenz](../reference/configuration#laravel-rust) – die Tabelle `[laravel_rust]`.
