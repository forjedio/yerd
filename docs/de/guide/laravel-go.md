# Laravel Go {#laravel-go}

Laravel-Go-Apps (Laravel für Go) sind kein PHP: Jede betreibt ihren eigenen
HTTP-Server. Wie [Laravel-Rust](./laravel-rust)-Apps bekommen sie von Yerd
trotzdem eine `.test`-Domain, HTTPS, zusätzliche Domains, Antwort-Header,
Freigaben und LAN-Zugriff. Yerd leitet die Anfragen der Site an die App auf
einem lokalen Port weiter statt an PHP-FPM und startet die App für dich, wenn du
die Site öffnest.

## Eine neue Laravel-Go-Site erstellen {#create-a-new-laravel-go-site}

Yerd kann mit der offiziellen Laravel-CLI (`laravel new <name> --go`) eine neue
Laravel-Go-App für dich erstellen, ihre Datenbank einrichten, sie registrieren
und sofort ausliefern. Danach musst du nichts mehr ausführen: Der erste Aufruf
baut und startet die App (siehe [Die App ausführen](#running-the-app)).

### Was du brauchst {#what-you-need}

- **Go 1.27 oder neuer.** Yerd prüft das Go, das beim Erstellen verwendet wird
  (zuerst Yerds eigenes Go, dann das erste `go` im `PATH` deiner Login-Shell,
  siehe [Go 1.27](#go-1-27)), bevor es irgendetwas erstellt, und bricht mit
  einer Meldung ab, wenn Go fehlt, zu alt ist oder seine Version nicht lesbar
  ist. Klicke in Neue Site auf **Go installieren** (oder **Go aktualisieren**
  bei einem älteren Go von Yerd), nutze die Go-Zeile unter
  [Werkzeuge](./tooling) oder führe `yerd install tool go` aus.
- **Node.** Yerd installiert es, wenn es fehlt.
- **Die Laravel-CLI, 0.5.0 oder neuer.** Yerd lädt beim ersten Gebrauch das
  neueste Release herunter. Ist eine ältere installiert, zeigt Neue Site
  **Laravel CLI aktualisieren**; `yerd install tool laravel-cli` macht dasselbe.
  Sie wird nicht zu deinem `PATH` hinzugefügt, und ein über Composer
  installiertes `laravel` bleibt unangetastet (siehe
  [Werkzeuge](./tooling#laravel-cli)).

### In der Desktop-App {#in-the-desktop-app}

1. Klicke auf der Seite **Sites** auf **Neue Site** und wähle die Kachel
   **Laravel**. Gib den **Projektnamen** ein: Er muss mit einem Buchstaben
   beginnen und darf nur Buchstaben, Ziffern und `-` enthalten. Wähle dann
   **Go** unter **Sprache**. Eine PHP-Auswahl gibt es nicht, da die App ihren
   eigenen Server betreibt. Wähle den **Speicherort** und ob die Site über
   **HTTPS** ausgeliefert werden soll, dann **Weiter: Optionen**.

   <ThemedImage light="/images/create-laravel-go-1-light.webp" dark="/images/create-laravel-go-1-dark.webp" alt="Der Schritt Projekt im Dialog Neue Site mit ausgewählter Kachel Laravel und Go unter Sprache, dem Projektnamen orders, dem Speicherort ~/Sites und HTTPS an, ohne PHP-Versionsauswahl" />

   Fehlt Go oder ist es zu alt, oder ist die installierte Laravel-CLI älter als
   0.5.0, listet ein Schritt **Fehlende Werkzeuge** auf, was Aufmerksamkeit
   braucht, mit einer Schaltfläche **Go installieren**, **Go aktualisieren**
   oder **Laravel CLI aktualisieren** (**Fehlende Werkzeuge installieren**
   führt alle aus).

2. **Optionen** fragt nur nach der **Datenbank**. Der Streifen **Was Yerd tun
   wird** zeigt die Befehle, die der Job ausführt. Klicke auf **Site
   erstellen**.

   <ThemedImage light="/images/create-laravel-go-2-light.webp" dark="/images/create-laravel-go-2-dark.webp" alt="Der Schritt Optionen für eine neue Laravel-Go-Site: die Datenbankauswahl mit SQLite (daneben PostgreSQL und MySQL) und der Streifen Was Yerd tun wird mit laravel new orders --go, go mod tidy und laravel migrate" />

3. Die Fortschrittsansicht hakt jede Phase ab und zeigt unter der laufenden die
   neueste Ausgabe. **Projekt wird erstellt** lädt die Starter-App herunter,
   führt `npm install` aus und kompiliert sie. Du kannst den Dialog schließen:
   Das Erstellen läuft im Hintergrund weiter.

   <ThemedImage light="/images/create-laravel-go-3-light.webp" dark="/images/create-laravel-go-3-dark.webp" alt="Der Dialog Neue Site beim Erstellen von orders.test nach 25 Sekunden: Vorabprüfung erledigt, Projekt wird erstellt läuft mit der Download-Ausgabe von npm und Go-Modulen im Protokoll darunter, Konfiguration, Migrationen, Registrierung bei Yerd und Bereit stehen noch aus" />

4. Wenn alles fertig ist, zeigt der Dialog die Adresse der Site mit **Im Editor
   öffnen**, **Finder** und **Site öffnen**.

   <ThemedImage light="/images/create-laravel-go-4-light.webp" dark="/images/create-laravel-go-4-dark.webp" alt="Der fertige Dialog für die neue Laravel-Go-Site: orders.test ist bereit unter https://orders.test, Laravel Go mit SQLite, Dauer 48 s, mit Editor öffnen, Finder und Site öffnen" />

### Über die CLI {#from-the-cli}

```sh
yerd laravel-go new shop
yerd laravel-go new storefront --path ~/Sites --database postgres --secure
```

Die App wird im aktuellen Verzeichnis erstellt, sofern `--path` keinen anderen
Ordner angibt; `--database` wählt die Datenbank, und `--secure` liefert sie über
HTTPS aus. Der Befehl folgt der Ausgabe des Jobs, bis er fertig ist. Siehe
[`yerd laravel-go new`](../reference/cli/laravel-go#create-a-site).

### Die Datenbank {#the-database}

Die **Datenbank** ist standardmäßig **SQLite**: eine Datei im Ordner `storage/`
des Projekts, nichts, was laufen muss. **PostgreSQL** und **MySQL** nutzen
Yerds eigenen Dienst, installieren und starten ihn bei Bedarf und legen eine
Datenbank mit dem Namen der Site an (Bindestriche werden zu Unterstrichen). Yerd
setzt `DATABASE_URL` in `.env` passend; die App wählt ihren Datenbanktreiber
anhand dieser URL, ein `DB_CONNECTION` gibt es also nicht. Die Starter-App ist
für PostgreSQL eingerichtet, daher stellt Yerd für SQLite und MySQL zusätzlich
den Treiber in `bootstrap/app.go` um (den Import und den `Drivers`-Eintrag, wie
in der Installationsanleitung des Frameworks beschrieben) und führt
`go mod tidy` aus. Danach führt es `laravel migrate` aus, damit die erste Seite
funktioniert.

### Was passiert {#what-happens}

| Phase | Was Yerd tut |
| --- | --- |
| Vorabprüfung | Prüft Namen und Ordner, prüft Go, installiert bei Bedarf Node und holt bzw. prüft die Laravel-CLI. Noch wird nichts erstellt. |
| Datenbank wird eingerichtet | Nur PostgreSQL und MySQL: startet den Dienst und legt die Datenbank an. |
| Projekt wird erstellt | Führt `laravel new <name> --go` aus: lädt den Starter herunter, führt `npm install` aus, kompiliert ihn und erzeugt `APP_KEY`. |
| Konfiguration | Setzt `DATABASE_URL`, stellt für SQLite und MySQL den Treiber in `bootstrap/app.go` um und führt `go mod tidy` aus. |
| Migrationen | Führt `laravel migrate` aus. |
| Registrierung bei Yerd | Liefert den Ordner als Site aus. Er wird als Laravel Go erkannt, bekommt seinen Port und den Prozess `laravel-go`, und `APP_URL` wird auf seine Adresse gesetzt. |

`go mod tidy` läuft mit demselben Go, das die Vorabprüfung geprüft hat, und mit
Yerds Einstellungen für den [ausgehenden Proxy](./corporate-networks); Yerd
setzt weder `GOTOOLCHAIN` noch `GOFLAGS`. Schlägt ein Schritt bis einschließlich
der Migrationen fehl oder wird abgebrochen, entfernt Yerd den neuen Ordner und
löscht eine Datenbank, die es angelegt hat. Sind die Migrationen abgeschlossen,
kommt ein Abbruch zu spät: Yerd registriert die Site trotzdem und setzt
`APP_URL`. Yerd verweigert das Erstellen in einem Ordner, der bereits Dateien
enthält. In der CLI bricht Strg-C das Erstellen auf dieselbe Weise ab.

## Erkennung {#detection}

Ein geparkter oder verknüpfter Ordner ist eine Laravel-Go-Site, wenn seine
`go.mod` im Stammverzeichnis `go.laravel.com` oder eine Hauptversion davon wie
`go.laravel.com/v2` voraussetzt, in einem einzeiligen `require` oder einem
`require ( ... )`-Block. Ein anderes Modul unter diesem Pfad (etwa
`go.laravel.com/inertia`), eine `replace`-Zeile oder ein `go.work`-Workspace
zählt nicht. Yerd kennzeichnet die Site in der Desktop-App als **Laravel Go**
und in der PHP-Spalte von `yerd sites` als `laravel-go` und liefert sie nie mit
PHP aus. Ein neuer Ordner in einem geparkten Verzeichnis wird erkannt, sobald er
erscheint, und eine Änderung an `go.mod` beim nächsten Neuscan bemerkt.

Wähle in der Desktop-App die Site auf der Seite **Sites** aus. Der Inspektor
zeigt das Framework als **Laravel Go** und blendet die reinen PHP-Einstellungen
aus. Seine Karte **Laravel Go** zeigt die Adresse, an die Yerd weiterleitet, den
Schalter **Mit Yerd ausführen**, eine Warnung, wenn Go Aufmerksamkeit braucht
(siehe [Go 1.27](#go-1-27)), und eine Warnung, wenn die App Yerds Proxy noch
nicht vertraut (siehe
[Yerds Proxy-Headern vertrauen](#trusting-yerd-s-proxy-headers)).

## Der Port {#the-port}

Jede Laravel-Go-Site bekommt einen eigenen Loopback-Port aus demselben Bereich
und nach denselben Regeln wie Laravel-Rust-Sites, `8100`-`8999`: einen freien
Port, den keine andere Yerd-Einstellung oder Site nutzt. Yerd speichert ihn in
seiner Konfiguration und behält ihn über Neustarts hinweg. Jede Anfrage an die
Domains der Site, über HTTP oder HTTPS, wird an `127.0.0.1:<port>`
weitergeleitet, mit unverändertem `Host`-Header, ergänzt um `X-Forwarded-For`,
`X-Forwarded-Host` und `X-Forwarded-Proto`, und WebSocket-Upgrades werden
durchgereicht.

```sh
yerd laravel-go status shop
```

## Die App ausführen {#running-the-app}

### Yerd führt sie für dich aus {#yerd-runs-it-for-you}

Wenn Yerd eine Laravel-Go-Site zum ersten Mal erkennt, fügt es einen
[Site-Prozess](./site-processes) namens `laravel-go` hinzu, der

```sh
[ -d node_modules ] || npm install && SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev
```

bei der ersten Anfrage im Site-Ordner ausführt. Das `npm install` läuft einmal,
wenn `node_modules` fehlt. Das `npm run dev` der App startet neben Vite auch
air, das den Go-Server baut, ausführt und neu baut, wenn du eine `.go`-Datei,
`go.mod`, `go.sum` oder `.env` speicherst.

Yerd zeigt die Ladeseite, während die App gebaut wird und startet. Ein erster
`go build` lädt die Module der App herunter, deshalb hat der Prozess
`laravel-go` bis zu 20 Minuten Zeit, um auf seinem Port zu lauschen. Öffne
**Show output** auf der Ladeseite, um zuzusehen. Yerd hält die App am Laufen,
solange du die Site nutzt, und stoppt sie nach 30 Minuten Leerlauf (oder nach
dem globalen Leerlauf-Timeout, wenn das länger ist). Ein Leerlauf-Timeout pro
Site in der Karte **Prozesse** der Site hat Vorrang vor beidem.

Wenn du die App lieber selbst ausführen willst, schalte das ab:

```sh
yerd laravel-go off shop
```

oder schalte **Mit Yerd ausführen** in der Karte **Laravel Go** der Site aus.
Yerd merkt sich die Wahl über Neuscans und Neustarts hinweg.
`yerd laravel-go on shop` schaltet es wieder ein.

### Selbst ausführen {#run-it-yourself}

Solange Yerd die App nicht ausführt, zeigen `yerd laravel-go status` und die
Desktop-App den Befehl, den du im Site-Ordner ausführen musst, mit bereits
eingetragenem Port der Site:

```sh
SERVER_HOST=127.0.0.1 SERVER_PORT=8101 npm run dev
```

### Der Queue-Worker des Grundgerüsts {#the-skeleton-s-queue-worker}

Das `npm run dev` des Grundgerüsts für neue Apps startet unter
`concurrently --kill-others` auch einen Queue-Worker. Die `.env` des
Grundgerüsts zeigt auf PostgreSQL, daher kann sich der Worker ohne erreichbare
Datenbank beenden und den Server mit sich reißen. Richte `.env` auf eine
laufende Datenbank (zum Beispiel einen von Yerds [Diensten](./services)) oder
entferne `dev:queue` aus dem `dev`-Skript in `package.json`.

### Protokolle {#logs}

```sh
yerd processes logs shop laravel-go
```

oder **Protokolle** in der Zeile `laravel-go` der Karte **Prozesse** der Site.

## Go 1.27 {#go-1-27}

Laravel Go braucht Go 1.27 oder neuer. Der Prozess `laravel-go` führt das erste
`go` in seinem `PATH` aus:

1. Yerds eigenes Go, wenn du es unter [Werkzeuge](./tooling) oder mit
   `yerd install tool go` installiert hast. Es steht an erster Stelle.
2. Andernfalls das erste `go` im `PATH` deiner Login-Shell.

Kurz bevor Yerd den Prozess startet, führt es mit genau diesem `go` im
Site-Ordner `go version` mit `GOTOOLCHAIN=local` aus. So wählt ein
Versionsmanager (asdf, mise, goenv) das Go, das dein Projekt festlegt, genau wie
später für den Server, und es wird keine Toolchain heruntergeladen. Yerd
bricht den Start ab, wenn Go fehlt oder zu alt ist. Die Ladeseite zeigt dann den
Grund samt Lösung, ebenso die Karte **Prozesse**, die Karte **Laravel Go** und
`yerd laravel-go status`:

| Was Yerd gefunden hat | Meldung |
| --- | --- |
| Gar kein Go | „Go ist nicht installiert. Laravel Go braucht Go 1.27 oder neuer: Führe `yerd install tool go` aus oder klicke in Yerds Werkzeugen auf der Go-Karte auf „Installieren“.“ |
| Dein Go ist älter | „Go 1.26.1 unter /usr/local/go/bin/go installiert, benötigt wird 1.27 oder neuer. Führe `yerd install tool go` aus oder klicke in Yerds Werkzeugen auf der Go-Karte auf „Go installieren“; Yerds Go steht im PATH davor.“ |
| Yerds Go ist älter | „Yerds Go 1.26.1 ist älter als 1.27, das Laravel Go braucht. Führe `yerd install tool go` aus, um es zu aktualisieren (oder nutze „Aktualisieren“ in der Go-Zeile in Yerds Werkzeugen, sobald dort ein Update angezeigt wird).“ |

Die Installation von Yerds Go lässt dein eigenes unangetastet: Es steht nur für
die Prozesse, die Yerd ausführt, davor. Nach einem Fehler versucht es die
nächste Anfrage erneut, sobald die Pause nach einem Fehler vorbei ist.

Manchmal kann Yerd es nicht feststellen. Kann es den `PATH` deiner Login-Shell
nicht lesen oder meldet ein `go` seine Version nicht, sagen die Karte und
`yerd laravel-go status` das, der Prozess startet aber trotzdem. Schlägt er dann
fehl, nennt seine Ausgabe auf der Ladeseite den Grund, und
`yerd install tool go` gibt dir ein Go, das immer an erster Stelle steht.

Die Karte **Laravel Go** prüft Go, wenn du die Site auswählst. Wähle die Site
nach der Installation von Go erneut aus, um sie zu aktualisieren.

### GOTOOLCHAIN {#gotoolchain}

Yerd lässt `GOTOOLCHAIN` unangetastet: Der Prozess erbt deine Einstellung,
sodass ein Go ab 1.27 weiterhin eine neuere Toolchain herunterladen kann, die
die `go.mod` eines Projekts verlangt. Die Versionsprüfung betrachtet jedoch nur
das installierte Go (`GOTOOLCHAIN=local`), und ein älteres Go wird gestoppt,
selbst wenn es von sich aus auf eine neuere Toolchain hätte wechseln können. Ob
es das kann, hängt davon ab, wie es paketiert wurde (manche Linux-Pakete setzen
`GOTOOLCHAIN=local`), vom Netzwerkzugang und von der Prüfsummendatenbank, und
lässt sich nicht sicher prüfen, ohne `go` in deinem Projekt auszuführen.
Installiere Yerds Go, um sicherzugehen.

## Yerds Proxy-Headern vertrauen {#trusting-yerd-s-proxy-headers}

Eine Laravel-Go-App ignoriert `X-Forwarded-*`-Header von Proxys, die sie nicht
auflistet, und es gibt keine Umgebungsvariable, um das zu ändern. Ohne diese
Header baut sie auf einer HTTPS-Site `http://`-Links. Der Host stimmt bereits,
weil Yerd den ursprünglichen `Host`-Header beibehält.

Enthält `bootstrap/app.go` keine `m.Proxies`-Zeile, zeigen
`yerd laravel-go status` und die Desktop-App eine Warnung mit der Zeile, die du
innerhalb der `Middleware`-Funktion hinzufügen musst:

```go
Middleware: func(m *laravel.Middleware, cfg *config.Config) {
	m.Proxies = []string{"127.0.0.1", "::1"}
	// ...
},
```

Yerd bearbeitet nie deinen Quellcode.

## APP_URL {#app-url}

Hat die `.env` der Site eine aktive Zeile `APP_URL=`, hält Yerd sie mit der
Adresse der Site im Einklang: Wenn Yerd die Site zum ersten Mal erkennt, du
HTTPS ein- oder ausschaltest, die primäre Domain änderst oder **Mit Yerd
ausführen** einschaltest, wird sie auf `https://shop.test` (bzw. das aktuelle
Schema und die aktuelle Domain) umgeschrieben. Ein auskommentiertes oder
fehlendes `APP_URL` bleibt unangetastet.

## Gut zu wissen {#good-to-know}

- Benennst du den Prozess `laravel-go` um, wird er zu einem gewöhnlichen
  Prozess: Er verliert die 20-minütige Startfrist und die Go-Prüfung, und
  `yerd laravel-go on` verweigert, solange er auf dem Port der Site wartet.
- Routenregeln (`yerd route add`) werden auf einer Laravel-Go-Site abgelehnt:
  Ihr eigener Server übernimmt das gesamte Routing.
- Der Prozess `laravel-go` wird nie in einen Export der
  [Projektdatei](./project-file) geschrieben.
- PHP-Einstellungen, Xdebug und Insights gelten nicht für Laravel-Go-Sites.

## Siehe auch {#see-also}

- [`yerd laravel-go`](../reference/cli/laravel-go) – die Befehlsreferenz.
- [Laravel Rust](./laravel-rust) – dasselbe Auslieferungsmodell für Laravel-Rust-Apps.
- [Site-Prozesse](./site-processes) – wie Prozesse bei Bedarf starten, warten und stoppen.
- [Werkzeuge](./tooling) – Yerds Go installieren.
- [Konfigurationsreferenz](../reference/configuration#laravel-go) – die Tabelle `[laravel_go]`.
