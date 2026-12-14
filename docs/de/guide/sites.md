# Sites {#sites}

Eine **Site** ist ein Ziel, das Yerd unter der TLD `.test` bereitstellt. Jede hat einen Namen, ein Document Root, einen **ausgelieferten Web-Root** (pro Framework automatisch erkannt), eine PHP-Version und ein HTTPS-Flag. Der Daemon führt ein Verzeichnis aller Sites und löst den `Host:`-Header jeder Anfrage auf genau eine Site auf.

Sites registrierst du auf zwei Arten:

- **Parken** richtet Yerd auf ein *übergeordnetes* Verzeichnis, und jeder Unterordner wird zu einer Site (`<folder>.test`). Gut für einen `~/Sites`-Arbeitsbereich, zu dem du oft etwas hinzufügst.
- **Verknüpfen** registriert *ein* Verzeichnis unter einem Namen deiner Wahl. Gut für ein Projekt außerhalb deines geparkten Arbeitsbereichs oder wenn der Site-Name nicht dem Ordnernamen entsprechen soll.

Beide werden gleich geroutet; nur die Registrierung unterscheidet sich.

Ein [Laravel Rust](./laravel-rust)- oder [Laravel Go](./laravel-go)-Projekt ist ebenfalls eine Site, hat aber weder PHP-Version noch
Web-Root: Yerd leitet seine Anfragen an den eigenen Server der App weiter und betreibt diesen Server
für dich.

## In der Desktop-App {#in-the-desktop-app}

Die Seite **Sites** in der Seitenleiste ist die Zentrale für die Verwaltung deiner Sites. Sie listet jede `.test`-Site in gruppierten Abschnitten neben einem Inspektor für die ausgewählte Site, mit **Ordner parken**, **Neue Gruppe** und **Neue Site** in der Werkzeugleiste. Die meiste alltägliche Arbeit an Sites erledigst du hier, ohne das Terminal anzufassen.

<ThemedImage light="/images/sites-light.webp" dark="/images/sites-dark.webp" alt="Die Sites-Seite in der Yerd-Desktop-App" />

- **Ordner parken** öffnet eine Ordnerauswahl und parkt den gewählten Ordner; **Neue Gruppe** legt eine leere [Gruppe](#site-groups) an; **Neue Site** öffnet den Dialog [Neue Site](#create-a-new-site).
- Ein **orangefarbener Streifen** unter der Werkzeugleiste weist auf alles hin, was Sites schwerer erreichbar macht: belegte oder nicht weitergeleitete Web-Ports 80/443 (sodass URLs einen Port tragen) oder eine nicht vertrauenswürdige lokale CA von Yerd (Browser warnen bei HTTPS). Seine Aktion **Diagnose ausführen** / **Jetzt vertrauen** öffnet die Diagnose (siehe [Diagnose](./diagnostics)).
- **Filter-Chips** oben grenzen die Liste ein: **Alle**, **HTTPS**, **Verknüpft**, ein Chip pro erkanntem Framework (Laravel, WordPress, ...) und **Nicht auf** dem Standard-PHP, jeweils mit Anzahl. Das Filterfeld daneben (⌘F / Ctrl+F) durchsucht Namen, Pfade und jede Domain, auf die eine Site antwortet. Passt nichts, kannst du eine Site mit diesem Namen **Erstellen** oder **Filter löschen**.
- Die Liste ist in **Abschnitte** gegliedert: zuerst deine [Gruppen](#site-groups), dann ein Abschnitt pro geparktem Ordner (mit dessen Sites ohne Gruppe), dann die **Verknüpft**-Sites. Abschnitte lassen sich einklappen, und ein langer Abschnitt zeigt seine ersten zehn Sites mit einer Zeile **+ N weitere**. Die Kopfzeile eines Ordnerabschnitts hat **Ordner anzeigen** und **Parken aufheben…** (beim Überfahren sichtbar).
- Jede Zeile zeigt Domain und Pfad der Site, einen Zähler `+N alias`, wenn sie auf weitere Domains antwortet, ein Schloss, wenn sie per HTTPS ausgeliefert wird, und ihre PHP-Version (orange, wenn sie vom Standard abweicht).
- Hat die Liste den Fokus, bewegen **↑/↓** die Auswahl, **Return** öffnet die Site im Browser, **⌘E** / **Ctrl+E** öffnet sie in deinem Editor und **⌘T** / **Ctrl+T** in einem Terminal; **⌘C** / **Ctrl+C** kopiert ihre URL. In der schmalen Tabelle öffnet **Leertaste** oder **→** den Inspektor der ausgewählten Site. Diese Tasten wirken nur auf eine Site, die in der Liste sichtbar ist.

In einem breiten Fenster (der Standardgröße) steht der Inspektor neben der Liste. Er zeigt die gewählte Site weiter an, auch wenn ein Filter oder eine Änderung (etwa das Ausschalten von HTTPS unter dem Chip **HTTPS**) sie aus der Liste ausblendet. In einem schmaleren Fenster wird die Liste zu einer Tabelle mit den Spalten **PHP**, **Node**, **Framework** und **TLS**, und ein Klick auf eine Zeile lässt den Inspektor von rechts hereingleiten (Escape oder der Hintergrund schließen ihn). Siehe [Kleinere Fenster](./desktop-app#smaller-windows).

### Der Site-Inspektor {#the-site-inspector}

- **Site öffnen**, ein **Stern** (fügt die Site zu den Favoriten der Übersicht hinzu), **Editor**, **Terminal** und **Finder** (**Dateien** unter Linux), dazu ein **⋯**-Menü.
- Die **URL** der Site mit Kopier-Button; ein Port abseits des Standards wird hervorgehoben.
- **Umgebung**: die **PHP-Version**, die **Node-Version** der Site (siehe [Node](./node#per-site-versions)), **HTTPS**, **WordPress-Auto-Login** für WordPress-Sites, das erkannte **Framework** und ob die Site **geparkt** oder **verknüpft** ist. Per Tastatur wechseln die Pfeiltasten zwischen den PHP- bzw. Node-Versionen, und **Leertaste** schaltet auf die fokussierte um.
- **Domains**: jede Domain, auf die die Site antwortet, markiert als primär oder Wildcard. Jede Zeile hat **Zur primären machen** (Stern), **Bearbeiten** und **Entfernen**; **Domain hinzufügen** und Bearbeiten öffnen einen kleinen Dialog, und **Zurücksetzen** neben der Überschrift setzt die Site auf ihre reine Apex-Domain zurück.
- **Antwort-Header**: die eigenen Antwort-Header der Site, jeweils mit **Bearbeiten** und **Entfernen**; **Header hinzufügen** öffnet einen Dialog.
- **Parken aufheben…** (eine geparkte Site) oder **Site entfernen…** (eine verknüpfte Site) ganz unten. Parken aufheben beendet die Bereitstellung des ganzen geparkten Ordners mit allen Sites darin, nicht nur dieser einen; die Bestätigung nennt, wie viele Sites das sind. Beide fragen nach; deine Dateien werden nie gelöscht.

<ThemedImage light="/images/site-inspector-domains-light.webp" dark="/images/site-inspector-domains-dark.webp" alt="Der Site-Inspektor, gescrollt zu seiner Domains-Karte (eine primäre Domain, ein Alias, eine Subdomain und eine Wildcard) und seiner Antwort-Header-Karte" />

<ThemedImage light="/images/site-unpark-confirm-light.webp" dark="/images/site-unpark-confirm-dark.webp" alt="Die Bestätigung Parken von ~/Sites aufheben?, die meldet, dass 8 Sites im Ordner nicht mehr ausgeliefert werden" />

Das **⋯**-Menü enthält **URL kopieren**, **Öffentlich teilen…**, **Im LAN öffnen…** (stellt die Site auf einem eigenen [LAN-Port](../reference/cli/lan#opening-a-site-on-its-own-port) mit QR-Code bereit), **Web-Root ändern…** (nicht bei WordPress), **In Gruppe verschieben**, **Routing-Regeln…** (einschließlich des Front-Controller-Schalters), **Editor** (ein Editor nur für diese Site), **WP Admin** bei WordPress-Sites bzw. **Insights** (öffnet die Insights-Seite für diese Site) bei allen anderen sowie **Parken aufheben** oder **Site entfernen…**.

<ThemedImage light="/images/site-actions-menu-light.webp" dark="/images/site-actions-menu-dark.webp" alt="Das ⋯-Menü des Site-Inspektors geöffnet, mit dem Untermenü In Gruppe verschieben, das Keine Gruppe, Client work und Neue Gruppe… zeigt" />

Den vollständigen Rundgang durch die App findest du unter [Funktionen](./desktop-app#sites).

### Site-Gruppen {#site-groups}

Sites lassen sich in benannte Gruppen ordnen – eine rein kosmetische Ebene nur in der GUI, um eine lange Site-Liste besser zu überblicken (Kundenprojekte, private Projekte, welche Einteilung für dich auch sinnvoll ist). Gruppen haben keinen Einfluss auf Routing, PHP oder HTTPS; die CLI kennt sie nicht.

- **Eine Gruppe anlegen und eine Site hineinverschieben** über das **⋯**-Menü der Site → **In Gruppe verschieben** → **Neue Gruppe…**, dann **Erstellen & verschieben**. **Neue Gruppe** in der Werkzeugleiste legt eine leere an.
- **Eine Site** zwischen Gruppen **verschieben** oder mit **Keine Gruppe** wieder herausnehmen, über dasselbe Menü **In Gruppe verschieben**.
- **Gruppen umsortieren** mit den Pfeilen nach oben/unten neben dem Gruppennamen (beim Überfahren sichtbar).
- **Eine Gruppe umbenennen oder löschen** über das Stiftsymbol daneben, das den Dialog **Gruppe bearbeiten** öffnet: Ändere den Namen und klicke auf **Speichern**, oder klicke auf **Gruppe löschen** für einen zweiten Bestätigungsschritt, der die Gruppe nennt. Das Löschen einer Gruppe entfernt ihre Sites nicht – sie kehren in den Abschnitt ihres Ordners (oder **Verknüpft**) zurück.
- Gruppen stehen ganz oben und lassen sich wie jeder Abschnitt einklappen; der eingeklappte Zustand wird gespeichert.
- Eine Site ohne Gruppe oder deren Gruppe gelöscht wurde, steht im Abschnitt ihres geparkten Ordners oder unter **Verknüpft**.

Gruppennamen sind ohne Rücksicht auf Groß- und Kleinschreibung eindeutig (wie Site-Namen) und dürfen nicht `Unallocated` lauten, das reserviert bleibt.

<ThemedImage light="/images/site-new-group-light.webp" dark="/images/site-new-group-dark.webp" alt="Das Popover Neue Gruppe aus In Gruppe verschieben, das eine neue Gruppe Side projects benennt, mit einem Button Erstellen & verschieben" />

### Einen bestehenden Ordner verknüpfen {#link-an-existing-folder}

**Neue Site** → **Ordner nutzen** (oder **Site verknüpfen** in der Befehlspalette) öffnet **Bestehenden Ordner verknüpfen**: Wähle den Projektordner, benenne die Site (vorausgefüllt aus dem Ordnernamen) und wähle ihre PHP-Version und HTTPS. **Site verknüpfen** registriert sie als [verknüpfte](#linking-a-directory) Site.

Enthält der Ordner eine committete [`.yerd.toml`](./project-file), bietet der Dialog stattdessen an, sie anzuwenden: Site-Name, PHP, HTTPS und der Rest kommen dann aus der Datei.

<ThemedImage light="/images/site-link-folder-light.webp" dark="/images/site-link-folder-dark.webp" alt="Der Dialog Bestehenden Ordner verknüpfen mit gewähltem ~/Code/storefront, dem Site-Namen storefront, PHP 8.4 und dem HTTPS-Schalter" />

## Eine neue Site erstellen {#create-a-new-site}

Neben dem Registrieren vorhandener Ordner kann die App auch **ein ganz neues Projekt für dich anlegen**. **Neue Site** öffnet einen Dialog in zwei Schritten, **Projekt** und dann **Optionen**, der den Installer des Frameworks mit der gewählten PHP-Version ausführt und das Ergebnis automatisch als `.test`-Site registriert.

**Projekt** fragt nach:

- **Ausgehend von** – **Laravel** (PHP, Rust oder Go), **WordPress** oder **Slim** oder **Andere Vorlage** (CodeIgniter, CakePHP) aus einer durchsuchbaren Liste. **Ordner nutzen** verknüpft stattdessen einen Ordner, den du schon hast. Ein Wechsel der Vorlage behält alles andere, was du eingegeben hast.
- **Projektname** – die Site wird unter `<name>.test` ausgeliefert; die Zeile darunter zeigt die URL und den Ordner, der angelegt wird. Ein Name, den schon eine bestehende Site nutzt (verknüpft oder geparkt, in beliebiger Schreibweise), wird abgelehnt.
- **Sprache** – wird nach dem Projektnamen abgefragt, wenn **Laravel** gewählt ist: **PHP** (der Standard), **Rust** für eine [Laravel-Rust](#laravel-rust)-App oder **Go** für eine [Laravel-Go](#laravel-go)-App. Ein erneuter Klick auf die Laravel-Kachel behält deine Wahl; kommst du von einer anderen Vorlage zurück, ist PHP gewählt.
- **Speicherort** – wähle den übergeordneten Ordner. Ist er ein [geparkter](#parking-a-directory) Stammordner, wird die neue Site automatisch ausgeliefert; **Anderen Ordner auswählen…** wählt einen beliebigen anderen Ordner, und die Site wird dort unter dem Projektnamen [verknüpft](#linking-a-directory).
- **PHP-Version** – die Version, mit der die Site (und der Installer) läuft. Angeboten werden nur Versionen, die die Vorlage unterstützt. Laravel Rust und Laravel Go haben keine PHP-Auswahl, da die App ihren eigenen Server betreibt.
- **HTTPS** – vom ersten Tag an per TLS ausliefern (das lässt sich auch später umschalten).

<ThemedImage light="/images/create-laravel-1-light.webp" dark="/images/create-laravel-1-dark.webp" alt="Der Projekt-Schritt des Dialogs Neue Site mit ausgewählter Laravel-Kachel und PHP unter Sprache, dem Projektnamen bookings, dem Speicherort ~/Sites, PHP 8.4 und aktiviertem HTTPS" />

**Weiter** prüft die Toolchain der Vorlage. Fehlt etwas, listet ein Schritt **Fehlende Werkzeuge** jedes Werkzeug auf, und **Fehlende Werkzeuge installieren** installiert sie (einmalig, ohne dein Shell-Profil anzufassen; rustup, das Laravel Rust braucht, ist die Ausnahme und ergänzt dort `~/.cargo/bin`). Für Laravel Go listet er Go auf und bietet **Go installieren** an oder **Go aktualisieren**, wenn das Go von Yerd älter als 1.27 ist, sowie **Laravel CLI aktualisieren**, wenn die installierte Laravel CLI älter als 0.5.0 ist, und geht dann weiter zu **Optionen**. Werkzeuge, die du [extern installiert](./tooling#external-tools) hast, etwa ein globales Composer, zählen mit.

**Site erstellen** schaltet den Dialog auf eine Fortschrittsansicht: Jede Phase wird abgehakt, unter der laufenden steht die letzte Ausgabe des Installers, und **Protokoll ausblenden** / **Protokoll anzeigen** blendet das vollständige Protokoll ein und aus. Du kannst den Dialog schließen oder die Sites-Seite verlassen, während er läuft – die Erstellung läuft im Hintergrund weiter, erscheint in der Aktivitätsanzeige der Seitenleiste, und eine Benachrichtigung meldet, wenn sie fertig oder fehlgeschlagen ist -, und erneutes Öffnen von **Neue Site** zeigt ihren Fortschritt. Es wird immer nur eine Site gleichzeitig erstellt. Ebenso läuft die Installation weiter, wenn du den Dialog schließt, während **Fehlende Werkzeuge installieren** läuft, und erneutes Öffnen zeigt sie. Ist alles fertig, zeigt der Dialog die URL und eine Zusammenfassung, mit **Editor öffnen**, **Finder** und **Site öffnen**. Schlägt es fehl, führt **Zurück** zu den Optionen, und deine Auswahl bleibt erhalten.

<ThemedImage light="/images/create-laravel-3-light.webp" dark="/images/create-laravel-3-dark.webp" alt="Der Dialog Neue Site beim Erstellen von storefront.test: Vorabprüfung erledigt, Projekt wird erstellt läuft, darunter das Protokoll des Installers" />

### Laravel {#laravel}

::: tip Voraussetzungen
Für eine Laravel-Site brauchst du eine PHP-Version zwischen 8.3 und 8.5, **Composer** und den **Laravel-Installer**, den das Composer von Yerd baut. Der Frontend-Build holt Node, Bun oder pnpm nach, wenn es fehlt. pnpm braucht außerdem Node, daher installiert die Wahl von pnpm, was von beiden fehlt (ein Node, das schon in deinem `PATH` liegt, zählt).
:::

**Optionen** für Laravel:

- **Starter-Kit** – **Keins** (ein schlichtes Grundgerüst ohne Auth-Scaffolding), die offiziellen Kits **React**, **Vue** oder **Svelte** (Inertia + TypeScript), **Livewire** (Blade + PHP) oder **Community-Kit**, um aus einem beliebigen `--using <package>` zu erstellen.
- **Authentifizierung** (mit einem Kit) – **Integriert**, **WorkOS** oder **Keine** (nur offizielle Kits: installiert die leere Variante des Kits ohne Auth-Scaffolding, daher sind Team-Unterstützung und Klassenkomponenten ausgeblendet), dazu **Team-Unterstützung** und für Livewire **Eigenständige Livewire-Klassenkomponenten**.
- **Tests** – **Pest** oder **PHPUnit**.
- **Datenbank** – SQLite, MySQL, MariaDB, PostgreSQL oder SQL Server.
- **Frontend-Abhängigkeiten** – wie das Frontend installiert und gebaut wird, für jedes Kit (jedes bringt einen Vite-Build mit): **npm** (der Standard), **Bun**, **pnpm** oder **Später**, um es zu überspringen.
- **Node-Version** – wird angezeigt, wenn zwei oder mehr [Node-Releases](./node) von Yerd installiert sind und das Frontend nicht übersprungen wird: **Standard** oder ein bestimmtes Release, genutzt für den Build und als [Node-Version](./node#per-site-versions) der neuen Site gespeichert.
- **Git initialisieren** und **Laravel Boost** (installiert [Boost](https://laravel.com/docs) für KI-gestütztes Programmieren).

Ein Streifen **Was Yerd tun wird** zeigt den `laravel new`-Befehl, der sich aus deiner Auswahl ergibt, und was Yerd drumherum installiert. Die Fortschrittsphasen sind **Vorabprüfung → Projekt wird erstellt → Registrierung bei Yerd → Bereit**.

<ThemedImage light="/images/create-laravel-2-light.webp" dark="/images/create-laravel-2-dark.webp" alt="Der Optionen-Schritt für eine neue Laravel-Site mit dem Vue-Starter-Kit, integrierter Authentifizierung, Pest, SQLite, npm, der Node-Versionsauswahl und dem Streifen Was Yerd tun wird" />

<ThemedImage light="/images/create-laravel-4-light.webp" dark="/images/create-laravel-4-dark.webp" alt="Der fertige Dialog für die neue Laravel-Site: storefront.test ist bereit, mit Editor öffnen, Finder und Site öffnen" />

### WordPress {#wordpress}

::: tip Voraussetzungen
Für eine WordPress-Site brauchst du eine PHP-Version und **WP-CLI**. WP-CLI muss der eigene Build von Yerd sein – Yerd führt ihn direkt aus statt über ein `wp` in deinem `PATH`, daher zählt ein [extern installiertes](./tooling#external-tools) `wp` nicht, und deine eigene Kopie bleibt unangetastet. Das **Composer** von Yerd baut WP-CLI, daher wird es ebenfalls aufgeführt, solange WP-CLI noch installiert werden muss – siehe [Werkzeuge](./tooling).
:::

Wähle im Projekt-Schritt **WordPress** unter **Ausgehend von**; angeboten werden nur PHP-Versionen, die WordPress unterstützt.

<ThemedImage light="/images/create-wordpress-1-light.webp" dark="/images/create-wordpress-1-dark.webp" alt="Der Projekt-Schritt des Dialogs Neue Site mit ausgewähltem WordPress und dem Projektnamen journal" />

**Optionen** für WordPress:

- **Titel der Site** – der eigene Site-Name von WordPress, festgelegt bei der Installation.
- **Admin-Benutzername / -E-Mail / -Passwort** – das erste Administratorkonto. **Generieren** füllt ein zufälliges Passwort ein; der Daemon prüft alle drei serverseitig erneut, egal was der Dialog geschickt hat.
- **Core-Version** – ein bestimmtes WordPress-Release, das zur gewählten PHP-Version passt, oder **Neueste**; dazu das **Gebietsschema** (z. B. `en_US`, `en_GB`).
- **Datenbank-Engine** – **MySQL** oder **MariaDB** (die einzigen beiden, die der WordPress-Core selbst unterstützt), wobei eine bereits laufende vorausgewählt ist.
- **Datenbankname** und **Tabellenpräfix** – der Name wird aus dem Projektnamen abgeleitet, bis du ihn bearbeitest.

Yerd richtet die Datenbank beim Erstellen der Site ein und installiert bzw. startet dafür zuerst die gewählte Engine, falls sie noch nicht läuft – siehe [Dienste und Datenbanken](./services). Danach führt es `core download`/`config create`/`core install` von WP-CLI aus und setzt sprechende Permalinks. Die Phasen sind **Vorabprüfung → Datenbank wird eingerichtet → WordPress wird heruntergeladen → Konfiguration → Installation → Registrierung bei Yerd → Bereit**, und der Abschluss-Bildschirm bietet zusätzlich **WP Admin**, um dich als der eben angelegte Administrator anzumelden (siehe unten).

<ThemedImage light="/images/create-wordpress-2-light.webp" dark="/images/create-wordpress-2-dark.webp" alt="Der Optionen-Schritt für eine neue WordPress-Site: Titel der Site, Admin-Benutzername, E-Mail und Passwort, Core-Version, Gebietsschema und die MySQL-Datenbankeinstellungen" />

<ThemedImage light="/images/create-wordpress-3-light.webp" dark="/images/create-wordpress-3-dark.webp" alt="Der Dialog Neue Site beim Erstellen von journal.test, mit eingerichteter Datenbank, heruntergeladenem WordPress und laufender Konfiguration" />

<ThemedImage light="/images/create-wordpress-4-light.webp" dark="/images/create-wordpress-4-dark.webp" alt="Der fertige Dialog für die neue WordPress-Site: journal.test ist bereit, mit Editor öffnen, Finder, WP Admin und Site öffnen" />

### Laravel Rust {#laravel-rust}

::: tip Voraussetzungen
Für eine Laravel-Rust-Site brauchst du **rustup** mit **Rust 1.99 oder neuer**. Yerd installiert Node, wenn es fehlt, und lädt die Laravel CLI bei der ersten Nutzung herunter.
:::

Wähle **Laravel** unter **Ausgehend von**, gib den **Projektnamen** ein und wähle dann **Rust** unter **Sprache**. Der Projekt-Schritt verzichtet auf die PHP-Auswahl, da die App ihren eigenen Server betreibt, und der Name muss mit einem Buchstaben beginnen und darf nur Buchstaben, Ziffern und `-` enthalten.

<ThemedImage light="/images/create-laravel-rust-1-light.webp" dark="/images/create-laravel-rust-1-dark.webp" alt="Der Projekt-Schritt des Dialogs Neue Site mit ausgewählter Laravel-Kachel und Rust unter Sprache, dem Projektnamen orders, dem Speicherort ~/Sites, aktiviertem HTTPS und ohne PHP-Versionsauswahl" />

Die **Optionen** für Laravel Rust bestehen aus der **Datenbank**: **SQLite** (der Standard), **PostgreSQL** oder **MySQL**, wobei die letzten beiden den Dienst von Yerd und eine nach der Site benannte Datenbank nutzen. Die Phasen sind **Vorabprüfung → Datenbank wird eingerichtet** (nur PostgreSQL und MySQL) **→ Projekt wird erstellt → Konfiguration → Migrationen → Registrierung bei Yerd → Bereit**. Die vollständige Anleitung mit allen Schritten findest du unter [Eine neue Laravel-Rust-Site erstellen](./laravel-rust#create-a-new-laravel-rust-site).

### Laravel Go {#laravel-go}

::: tip Voraussetzungen
Für eine Laravel-Go-Site brauchst du **Go 1.27 oder neuer** und, sobald eine installiert ist, eine **Laravel CLI** ab Version 0.5.0. Yerd installiert Node, wenn es fehlt, und lädt bei der ersten Nutzung die neueste Laravel CLI herunter.
:::

Wähle **Laravel** unter **Ausgehend von**, gib den **Projektnamen** ein und wähle dann **Go** unter **Sprache**. Wie bei Laravel Rust gibt es keine PHP-Auswahl, und der Name muss mit einem Buchstaben beginnen und darf nur Buchstaben, Ziffern und `-` enthalten. Die **Optionen** bestehen aus der **Datenbank**: **SQLite** (der Standard), **PostgreSQL** oder **MySQL**. Die vollständige Anleitung findest du unter [Eine neue Laravel-Go-Site erstellen](./laravel-go#create-a-new-laravel-go-site).

<ThemedImage light="/images/create-laravel-go-1-light.webp" dark="/images/create-laravel-go-1-dark.webp" alt="Der Projekt-Schritt des Dialogs Neue Site mit ausgewählter Laravel-Kachel und Go unter Sprache, dem Projektnamen orders, dem Speicherort ~/Sites, aktiviertem HTTPS und ohne PHP-Versionsauswahl" />

### CodeIgniter, CakePHP und Slim {#codeigniter-cakephp-and-slim}

Diese werden mit `composer create-project` aus der offiziellen Composer-Vorlage des Frameworks erstellt; über den Projekt-Schritt hinaus gibt es keine Optionen.

| Framework | Vorlage | PHP |
|---|---|---|
| CodeIgniter 4 | `codeigniter4/appstarter` | 8.1+ |
| CakePHP | `cakephp/app` | 8.1+ |
| Slim 4 | `slim/skeleton` | 7.4+ |

::: tip Voraussetzungen
Diese brauchen eine PHP-Version, die das Framework unterstützt, und **Composer**. Ein [extern installiertes](./tooling#external-tools) Composer funktioniert auch.
:::

Der Web-Root wird automatisch erkannt: `public/` für CodeIgniter und Slim, `webroot/` für CakePHP. Eine neue CodeIgniter-Site bekommt außerdem eine aus ihrer `env`-Vorlage erzeugte `.env` mit `CI_ENVIRONMENT = development` und `app.baseURL` auf die URL der Site gesetzt, damit Fehler während der Arbeit sichtbar sind. Yerd hält ein aktives `app.baseURL` aktuell, wenn du später HTTPS umschaltest oder die primäre Domain der Site änderst. Ein auskommentiertes bleibt unangetastet. Es wird keine Datenbank angelegt. Richte eine wie gewohnt im Projekt ein – siehe [Dienste und Datenbanken](./services).

## WordPress-Admin-Login mit einem Klick {#wordpress-one-click-admin-login}

Bei einer über **Neue Site** erstellten WordPress-Site ist der **Admin-Login mit einem Klick** standardmäßig aktiviert: **WP Admin** meldet dich als Administrator der Site an, statt den Anmeldebildschirm von WordPress zu zeigen. Bestehende oder geparkte WordPress-Sites können das auf dieselbe Weise aktivieren.

- Der Inspektor einer WordPress-Site hat **WP Admin** in seinem **⋯**-Menü, das `/wp-admin/` der Site bereits angemeldet öffnet, wenn der Login mit einem Klick aktiv ist.
- Schalte ihn ein oder aus und wähle, **als wen** du dich anmeldest, auf der Karte **Umgebung** des Inspektors: mit dem Schalter **WordPress-Auto-Login** und der Auswahl **Anmelden als** (standardmäßig der zuerst angelegte Administrator). Lässt sich die Admin-Liste nicht lesen (etwa weil die Datenbank der Site gestoppt ist), sagt die Karte das mit einem Link **Erneut versuchen** und lässt deine Einstellung unverändert.

<ThemedImage light="/images/site-wordpress-light.webp" dark="/images/site-wordpress-dark.webp" alt="Der Inspektor für blog.test, eine WordPress-Site, mit eingeschaltetem WordPress-Auto-Login und Anmelden als auf Alex Morgan gesetzt" />

::: info So funktioniert es
Das Öffnen von **WP Admin** erzeugt ein kurzlebiges Einmal-Login-Token und hängt es an die `/wp-admin/`-URL an. Der Proxy erkennt das Token bei der ersten Anfrage, verbraucht es und meldet dich an, bevor er weiterleitet – ein zweites Mal ist es nie gültig, und außerhalb dieser einen Anfrage bewirkt es nichts. Ist der Resolver aus ([Localhost-Zugriff](./localhost-access)) oder schlägt das Erzeugen aus irgendeinem Grund fehl, fällt **WP Admin** stattdessen auf den normalen Anmeldebildschirm von WordPress zurück.
:::

## Über die Kommandozeile {#from-the-command-line}

Alles, was die Sites-Seite kann, entspricht einem `yerd`-Befehl. Es sind dieselben Operationen gegen denselben Daemon, daher erscheint alles, was du hier tust, sofort in der App.

### Ein Verzeichnis parken {#parking-a-directory}

`yerd park <dir>` registriert ein Verzeichnis als **geparkten Stammordner**. Jedes direkte Unterverzeichnis wird zu einer Site, benannt nach dem Ordner:

```sh
yerd park ~/Sites
#   ~/Sites/blog      ->  http://blog.test
#   ~/Sites/shop      ->  http://shop.test
#   ~/Sites/my-app    ->  http://my-app.test
#   ~/Sites/laravel.com          ->  http://laravel.test
#   ~/Sites/example.mysite.com   ->  http://example-mysite.test
```

Lege einen Ordner an, und seine Site ist erreichbar; lösche ihn, und die Site verschwindet. Der Unterordner ist das Document Root.

Ein Ordner, der nach einer Domain benannt ist, verliert sein öffentliches Suffix: `.com`, `.co.uk`, `.app`, `.github.io` und jedes andere Suffix auf der [Public Suffix List](https://publicsuffix.org/) (einschließlich Hosting-Suffixen wie `.us.com` oder `.netlify.app`). Übrige Punkte und andere Zeichen, die ein Site-Name nicht enthalten kann, werden zu `-`. Ein Ordner ohne bekanntes Suffix behält seinen üblichen Namen (`foo.local` wird zu `foo-local.test`), ebenso ein Ordner, der nur aus einem Suffix besteht (`com`).

Ist der kürzere Name schon vergeben, durch einen anderen Ordner, eine [verknüpfte](#linking-a-directory) Site, einen [Proxy](./proxies) oder eine Domain, die du einer anderen Site hinzugefügt hast, behält der Ordner stattdessen seinen vollen Namen. Würden zwei oder mehr Ordner auf denselben Namen gekürzt, bekommt ihn keiner: Mit `laravel.com` und `laravel.org` geparkt heißen sie `laravel-com.test` und `laravel-org.test`, und der kurze Name kehrt zurück, sobald nur noch einer übrig ist. Wird ein Ordner einmal unter seinem kürzeren Namen ausgeliefert, merkt sich Yerd, dass er ihn hält, sodass ein später hinzugefügter Ordner ihm den Namen nie wegnimmt: Ein neues `laravel.app` neben einem bestehenden `laravel.com` (ausgeliefert als `laravel.test`) wird zu `laravel-app.test`, und ein neuer schlichter Ordner `laravel` wird ausgeblendet (das Daemon-Protokoll nennt den Ordner, der den Namen hält). Entferne oder benenne den Ordner um, der den Namen hält, um ihn freizugeben.

::: info Upgrade von einer früheren Version
Geparkte Sites in nach Domains benannten Ordnern ändern beim ersten Start der neuen Version ihren Namen (`laravel-com.test` wird zu `laravel.test`). Yerd überträgt ihren Favoritenstern, ihre Gruppe, Freigabe-Hostname und -Passwort, Dienste pro Site und Domain-Einstellungen auf den neuen Namen und richtet die Adresse einer WordPress-Site und ein CodeIgniter-`app.baseURL` auf die neue URL aus, sobald ihre Dienste laufen. Aktualisiere Lesezeichen und jede andere URL, die deine App speichert, etwa `APP_URL` von Laravel. Ein [Proxy](./proxies), den ein solcher Ordner bisher verdeckt hat (ein Proxy `laravel-com` neben einem Ordner `laravel.com`), wird ausgeliefert, sobald der Ordner seinen kürzeren Namen übernimmt.
:::

::: tip Tipp
Du kannst mehrere Stammordner parken. Sie alle tragen ihre Unterordner zu einem einzigen flachen Namensraum von `.test`-Namen bei.
:::

Um einen geparkten Stammordner nicht mehr auszuliefern, hebe das Parken auf. Das entfernt nur den geparkten Stammordner, keine verknüpften Sites:

```sh
yerd unpark ~/Sites
```

Das Aufheben des Parkens vergleicht den gespeicherten Pfad exakt. Liste zuerst die geparkten Stammordner auf, wenn du nicht sicher bist, was registriert wurde:

```sh
yerd list parked
```

::: info Info
`yerd list parked` zeigt jeden geparkten Stammordner, auch leere. Ein leerer Stammordner erzeugt keine Sites, erscheint also nicht in `yerd sites`, ist aber trotzdem geparkt.
:::

### Ein Verzeichnis verknüpfen {#linking-a-directory}

`yerd link <name> <dir>` registriert ein einzelnes Verzeichnis als benannte Site. Der Name wird zu `<name>.test`; das Verzeichnis ist ihr Document Root:

```sh
yerd link my-app ~/code/my-app
#   ->  http://my-app.test
```

Name und Verzeichnis sind beide optional und stehen dann für das aktuelle Verzeichnis:

```sh
cd ~/code/my-app

yerd link              # links the cwd, named "my-app" after its folder
yerd link my-app       # same, with an explicit name
yerd link ../other-app # links a relative path, named "other-app" after its folder
```

Ein aus dem Ordner abgeleiteter Name folgt derselben Regel wie beim Parken, daher wird `~/code/laravel.com` als
`laravel` verknüpft. Ein einzelnes Positionsargument wird als Verzeichnis behandelt (und der Name aus seinem
Ordner abgeleitet), wenn es ein Pfadtrennzeichen enthält oder `.`/`..` ist; andernfalls gilt es als
reiner Name, und das aktuelle Verzeichnis wird verknüpft. Die Web-Root-Erkennung (`public/` für
Laravel usw. – siehe [Web-Root](#web-root-the-served-directory)) läuft automatisch, wenn eine Site
zum ersten Mal verknüpft wird, daher stimmt das `SERVED`-Verzeichnis einer Laravel-App meist schon
ohne zusätzlichen `yerd root`-Schritt.

Zum Entfernen hebst du die Verknüpfung über den Namen auf:

```sh
yerd unlink my-app
```

Für ein Projekt mit einer committeten [`.yerd.toml`](./project-file) führst du stattdessen
[`yerd init`](../reference/cli/init) aus: Es verknüpft den Ordner und wendet die
PHP-Version, HTTPS, Domains und Dienste an, die die Datei festlegt.

### Regeln für Site-Namen {#site-name-rules}

Ein Site-Name ist ein einzelnes DNS-Label und wird geprüft und in Kleinbuchstaben umgewandelt, bevor er den Daemon erreicht (ein ungültiger Name scheitert als Bedienungsfehler, ohne dass eine Verbindung aufgebaut wird):

- Nur ASCII-Buchstaben, Ziffern und Bindestrich (`[a-z0-9-]`).
- Keine Punkte; ein Name ist ein Label, keine Domain.
- Kein Bindestrich am Anfang oder Ende.
- 1-63 Zeichen.
- Groß- und Kleinschreibung egal: `My-App` wird als `my-app` gespeichert und ausgeliefert.

Gültig: `my-app`, `api2`, `wp-site`. Ungültig: `my.app`, `my_app`, `-app`, `app-`.

::: warning Warnung
Namen sind eindeutig. Da sie zuerst in Kleinbuchstaben umgewandelt werden, kollidieren `Foo` und `foo`, die zweite Registrierung ist also ein Duplikat.
:::

### Deine Sites auflisten {#listing-your-sites}

`yerd sites` listet jede Site (geparkt und verknüpft) mit Art, PHP-Version, Secure-Flag, ausgeliefertem Unterverzeichnis und Document Root:

```sh
yerd sites
```

```
NAME     KIND     PHP   SECURE   SERVED   DOCROOT
blog     parked   8.5   false    public   /Users/you/Sites/blog
my-app   linked   8.3   true     /        /Users/you/code/my-app
shop     parked   8.5   false    public   /Users/you/Sites/shop
```

Die Spalte `SERVED` ist der Web-Root relativ zum Document Root; `/` bedeutet, dass das Projektverzeichnis selbst ausgeliefert wird.

Sites werden nach Namen sortiert ausgegeben; ein leeres Verzeichnis gibt `no sites` aus. Füge `--json` für maschinenlesbare Ausgabe hinzu:

```sh
yerd sites --json
```

### Befehlsübersicht {#command-reference}

| Befehl | Was er tut |
|---|---|
| `yerd park <dir>` | Parkt ein Verzeichnis; jeder Unterordner wird unter `<name>.test` ausgeliefert. |
| `yerd unpark <dir>` | Hebt das Parken eines Verzeichnisses auf. Verknüpfte Sites bleiben unberührt. |
| `yerd link [name] [dir]` | Liefert ein Verzeichnis als benannte Site aus; beide Argumente sind optional und stehen dann für das aktuelle Verzeichnis. |
| `yerd unlink <name>` | Entfernt eine Site über ihren Namen. |
| `yerd sites` | Listet jede Site (Name, Art, PHP, Secure, ausgelieferter Pfad, Document Root). |
| `yerd list parked` | Listet geparkte Stammordner, auch leere. |
| `yerd secure <name>` / `yerd unsecure <name>` | Schaltet HTTPS für eine Site ein / aus. |
| `yerd root <name> <path>` | Legt das ausgelieferte Verzeichnis (Web-Root) einer Site fest. |
| `yerd root <name> --auto` | Setzt eine Site auf automatische Web-Root-Erkennung zurück. |
| `yerd domain <list\|add\|remove\|primary\|reset>` | Verwaltet die Domains einer Site (primär, Aliase, Subdomains, Wildcards). Siehe [Domains](../reference/cli/domains). |

Zu PHP pro Site siehe [PHP-Versionen](./php-versions). Alle Befehle findest du in der [CLI-Referenz](../reference/cli/sites).

## Wie das Routing funktioniert {#how-routing-works}

Yerd normalisiert den `Host:`-Header und löst ihn nach den folgenden Regeln auf eine Site auf.

### Die TLD `.test` {#the-test-tld}

Standardmäßig liefert Yerd unter `.test` aus, einer reservierten TLD, die für die lokale Entwicklung sicher ist. Ein Host wird nur aufgelöst, wenn er auf die konfigurierte TLD endet:

```
blog.test        ->  site "blog"
blog.example     ->  no match (wrong TLD)
blog.notthetest  ->  no match (suffix collision doesn't count)
```

Die nackte TLD (`test` oder `test.`) hat kein Site-Label und wird nie aufgelöst.

::: info Info
Die TLD ist konfigurierbar (zum Beispiel `dev.local`); Standard ist `.test`, und `yerd status` zeigt die aktive. Wie `*.test`-Anfragen den Daemon erreichen, steht unter [DNS und .test-Domains](./dns).
:::

### Bereinigung des Hosts {#host-cleanup}

Der Abgleich ignoriert Groß- und Kleinschreibung und toleriert kosmetische Zusätze, die Clients mitschicken. Vor dem Abgleich:

- wandelt Yerd den Host in Kleinbuchstaben um (`FOO.TEST` passt auf `foo`),
- entfernt es einen Port (`foo.test:8443` wird zu `foo.test`; ein abschließendes `:` ist in Ordnung),
- entfernt es einen abschließenden FQDN-Punkt (`foo.test.` wird zu `foo.test`).

Hosts, die kein `.test`-Name sein können, passen nie: IPv6-Literale (`[::1]`), Nicht-ASCII (`föö.test`), ein leerer Host, ein führender Punkt oder ein fehlerhafter Port (`foo.test:abc`).

### Domains, Subdomains und Wildcards {#domains-subdomains-and-wildcards}

Standardmäßig antwortet eine Site für **genau einen** Host: ihre Apex-Domain `<name>.test`. Eine Site kann mehr als eine Domain haben und auf Subdomains und Wildcards antworten, aber jede davon ist **explizit** – du registrierst sie mit [`yerd domain`](../reference/cli/domains). Nachdem bestätigt ist, dass der Host auf `.test` endet, löst Yerd ihn mit einem exakten Nachschlagen auf, dann mit einem Wildcard-Nachschlagen für ein einzelnes Label:

```text
foo.test          ->  foo            (exact apex)
corp.test         ->  foo            (only if `corp` was added to foo)
api.foo.test      ->  no match       (404 by default; subdomains are not implicit)
api.foo.test      ->  foo            (once `*.foo.test` is added to foo)
x.api.foo.test    ->  no match       (a wildcard matches one label; needs `*.api.foo.test`)
```

**Das hat sich in v2 geändert.** Frühere Builds ließen jede Subdomain implizit auf ihre übergeordnete Site durchfallen. Dieses Auffangen gibt es nicht mehr: `api.foo.test` ist ein 404, bis du es registrierst. Mit `yerd domain add foo '*.foo.test'` holst du das alte Verhalten für eine Site zurück. Der Vorteil: `foo.test` und `*.foo.test` können jetzt **zwei verschiedene Sites** sein.

**Exakt schlägt Wildcard.** Das exakte Nachschlagen läuft zuerst, daher gewinnt ein registriertes `api.foo.test` (exakt) gegen eine Wildcard `*.foo.test` auf einer anderen Site. Eine Wildcard ist nie die primäre (kanonische) Domain einer Site – nur exakte Domains können primär sein.

Verwalte die Domains einer Site über die CLI:

```sh
yerd domain list blog                  # show blog's domains, primary marked
yerd domain add blog corp.test         # add an alias
yerd domain add blog '*.blog.test'     # add a wildcard (quote it for the shell)
yerd domain primary blog corp.test     # make corp.test the canonical address
yerd domain remove blog blog.test      # drop a domain (a site keeps >=1 exact)
yerd domain reset blog                 # back to the default apex only
```

Bei einer WordPress-Site schreibt eine Änderung der primären Domain auch ihr `siteurl`/`home` um. In der Desktop-App liegt dasselbe auf der Karte **Domains** im Site-Inspektor, wo **Domain hinzufügen** und **Bearbeiten** in jeder Zeile diesen Dialog öffnen:

<ThemedImage light="/images/site-domain-dialog-light.webp" dark="/images/site-domain-dialog-dark.webp" alt="Der Dialog Domain hinzufügen mit eingegebenem api.acme-shop.test" />

Alle Befehle und Regeln stehen in der [Domains-Referenz](../reference/cli/domains).

### Document Roots und der ausgelieferte Web-Root {#document-roots-and-the-served-web-root}

Das **Document Root** ist das Projektverzeichnis, auf das eine Site zeigt: der Unterordner bei einer geparkten Site oder der Pfad, den du `yerd link` übergeben hast. Es wird in `yerd sites` angezeigt.

Das Verzeichnis, das tatsächlich an den Browser ausgeliefert wird, ist der **Web-Root** des Document Root – bei den meisten modernen Frameworks ein Unterverzeichnis statt des Projektverzeichnisses selbst. Yerd erkennt ihn automatisch (siehe [Web-Root](#web-root-the-served-directory) unten), sodass eine unter `~/Sites/blog` geparkte Laravel-App ohne jede Konfiguration aus `~/Sites/blog/public` ausgeliefert wird.

### Das Secure-Flag (HTTPS) {#the-secure-https-flag}

Sites starten ungesichert (nur HTTP). Eine abgesicherte Site wird per HTTPS mit einem Zertifikat der lokalen CA von Yerd ausgeliefert:

```sh
yerd secure my-app      # serve over HTTPS
yerd unsecure my-app    # back to HTTP only
```

::: tip Tipp
`yerd secure` macht aus einer geparkten Site einen gespeicherten (verknüpften) Eintrag, damit das Flag einen Ort hat, und setzt es dann. Wie die CA und die Zertifikate pro Site funktionieren, steht unter [HTTPS und Zertifikate](./https).
:::

## Web-Root (das ausgelieferte Verzeichnis) {#web-root-the-served-directory}

Die meisten PHP-Frameworks liefern nicht aus dem Projektverzeichnis aus – sie legen einen Front-Controller in ein Unterverzeichnis und halten den Anwendungscode aus dem Document Root heraus. Yerd erkennt das richtige Verzeichnis automatisch und liefert es aus, sodass du keinen Webserver von Hand konfigurieren musst:

| Framework | Ausgeliefert aus |
|---|---|
| Laravel, Symfony (4+), CodeIgniter 4 | `public/` |
| CakePHP | `webroot/` |
| Drupal (Composer), Yii2 | `web/` |
| Magento 2 | `pub/` |
| WordPress, reines PHP | dem Projektverzeichnis |

Die Erkennung läuft im Daemon, wenn eine Site registriert wird und wann immer sich ihr Projekt ändert – sie liest `composer.json`, sucht nach typischen Framework-Dateien (`artisan`, `wp-config.php`, `bin/console`, …) und prüft die üblichen Unterverzeichnisse auf einen Front-Controller (`index.php`). Eine Site, bei der es noch nichts zu erkennen gibt (ein leerer Ordner), liefert vorerst das Projektverzeichnis aus, und Yerd beobachtet sie, sodass **ein Projekt, das du in einen geparkten Ordner klonst, innerhalb etwa einer Sekunde aus dem richtigen Verzeichnis ausgeliefert wird – kein Neustart, kein Aktualisieren**.

Der ausgelieferte Pfad erscheint in `yerd sites` (Spalte `SERVED`, `/` steht für das Projektverzeichnis selbst).

::: info Statische Dateien werden direkt ausgeliefert
Eine Anfrage, die auf eine echte Datei unter dem ausgelieferten Root zeigt (ein Stylesheet, ein Bild, `favicon.ico`, kompiliertes JS, …), gibt der Proxy direkt von der Festplatte zurück, mit einem geratenen `Content-Type` – sie berührt PHP nie. Eine Verzeichnisanfrage (einschließlich des Site-Roots) fällt auf `index.html` oder `index.htm` in diesem Verzeichnis zurück, wenn dort keine `index.php` liegt, sodass eine rein statische Site (ganz ohne PHP) ohne zusätzliche Konfiguration funktioniert. Alles andere geht an den Front-Controller des Frameworks (`index.php`). PHP-Quelldateien werden nie als statische Bytes ausgeliefert. Ein Symlink darf überallhin innerhalb des Projektverzeichnisses der Site zeigen – daher funktioniert der Link `public/storage -> ../storage/app/public` von Laravel ohne Zusatzaufwand -, aber ein Symlink, der ganz aus dem Projektverzeichnis herausführt, wird mit einem expliziten `403 Forbidden` mit dem angefragten Pfad abgelehnt, statt stillschweigend an PHP weitergereicht zu werden. Auf PHP-Sites bekommt ein Anfragepfad mit einem Segment, das mit einem Punkt beginnt (`.git`, `.env`, `.htpasswd`, …, aber nicht `.well-known`), ein `403 Forbidden` statt einer statischen Datei, eines Verzeichnisindex oder des Front-Controllers, und eine statische Datei, deren Symlink auf eine versteckte Datei oder ein verstecktes Verzeichnis zeigt, wird ebenfalls abgelehnt. Ein solcher Symlink darf aber auf ein Store-Verzeichnis eines Paketmanagers direkt in `node_modules` (etwa `.pnpm`) zeigen. Text nach einem `.php`-Segment (`PATH_INFO`) wird unverändert weitergereicht.
:::

::: info Verzeichnisanfragen bekommen eine Weiterleitung mit Schrägstrich
Auf einer Site im **direkten** Modus – Front-Controller aus, benannte `.php`-Dateien per URL ausführbar – beantwortet ein `GET /sub`, das ein echtes Verzeichnis nennt, die Anfrage mit `301` auf `/sub/`, genau wie `DirectorySlash` von Apache und `try_files $uri $uri/` von nginx. Die Form mit Schrägstrich wird dann normal aufgelöst: `sub/index.php`, falls vorhanden, sonst `sub/index.html`. Das bringt alte PHP-Apps mit mehreren Verzeichnissen zum Laufen – ohne das fiel `/sub` auf die `index.php` im *Root* durch, und eine App, deren Root-Skript ins Unterverzeichnis weiterleitet, drehte sich im Kreis, bis der Browser aufgab.

Front-Controller-Sites sind bewusst nicht betroffen: Dort ist `/sub` eine Framework-Route, kein Verzeichnis. Die Weiterleitung ist außerdem auf `GET` und `HEAD` beschränkt, ein `POST` wird also nie weitergeleitet.
:::

### Den ausgelieferten Pfad überschreiben {#overriding-the-served-path}

Wenn die Erkennung falsch liegt oder du eine unübliche Struktur hast, lege das ausgelieferte Verzeichnis explizit fest:

```sh
yerd root my-app public      # serve my-app.test from <docroot>/public
yerd root my-app web/app     # a nested directory is fine
yerd root my-app --auto      # forget the override; go back to auto-detection
```

`yerd root <site>` ohne Pfad setzt ebenfalls auf automatische Erkennung zurück. Der Pfad ist relativ zum Verzeichnis der Site (ein absoluter Pfad darin funktioniert auch); Yerd prüft, dass er auf ein Verzeichnis **innerhalb** des Projekts zeigt, und lehnt alles ab, was daraus herausführt. Eine manuelle Festlegung gewinnt immer und wird von einer erneuten Erkennung nie überschrieben.

::: tip In der Desktop-App
Die [Sites-Ansicht](./desktop-app#sites) zeigt den ausgelieferten Pfad im Site-Inspektor, und ihr **⋯**-Menü → **Web-Root ändern…** legt ihn direkt fest – lass das Feld leer, um zur automatischen Erkennung zurückzukehren.
:::

<ThemedImage light="/images/site-web-root-light.webp" dark="/images/site-web-root-dark.webp" alt="Der Dialog Web-Root ändern mit public als Web-Root" />

## Routing-Regeln {#routing-rules}

Erkennung und Web-Root decken die üblichen Strukturen ab, aber zwei Formen brauchen eine Regel.

Ein **altes Portal mit verschachtelter App** – eine ältere PHP-Site, in deren Unterverzeichnis eine Yii- oder CodeIgniter-API gewachsen ist – hat *zwei* Front-Controller, und nur der im Root wird automatisch gefunden. Eine Regel leitet den Rest an den verschachtelten:

```sh
yerd route add portal /api api/index.php
# portal.test/api/user/login  → api/index.php (POST included)
# portal.test/anything-else   → the root index.php
```

Eine **JavaScript-SPA** braucht Deep Links für die History-API, die die App-Shell ausliefern:

```sh
yerd route add dashboard / index.html
# dashboard.test/settings/profile → index.html
```

Eine Regel greift nur, wenn die Anfrage auf keine echte Datei passt, daher gewinnen Assets und echte Verzeichnisse weiterhin. Eine Site, deren Web-Root eine `index.html` und keine `index.php` enthält, bekommt das SPA-Verhalten automatisch, ganz ohne Regel.

In der Desktop-App listet das **⋯**-Menü der Site → **Routing-Regeln…** die Regeln auf, fügt sie hinzu und entfernt sie, und enthält den Schalter **Über Front-Controller leiten**:

<ThemedImage light="/images/site-routing-rules-light.webp" dark="/images/site-routing-rules-dark.webp" alt="Der Dialog Routing-Regeln für portal.test mit eingeschaltetem Front-Controller-Schalter und Regeln, die /api an api/index.php und /reports an reports/index.html leiten" />

Die vollständige Semantik steht unter [Routing-Regeln](../reference/cli/routes). Beachte, dass das etwas anderes ist als eine [Pfadregel eines Reverse-Proxys](./proxies), die an einen separat laufenden Dienst weiterleitet statt an eine Datei innerhalb der Site.

## Antwort-Header {#response-headers}

Eine Site kann bei jeder Antwort zusätzliche HTTP-Header senden. Der häufigste Fall ist CORS zwischen zwei lokalen Sites, ein Frontend auf `app.test`, das ein Backend auf `api.test` aufruft:

```sh
yerd header set api Access-Control-Allow-Origin https://app.test
# every api.test response now carries Access-Control-Allow-Origin: https://app.test
```

Ein konfigurierter Header ersetzt jeden gleichnamigen Header, den die App sendet, und gilt gleichermaßen für PHP-Antworten, statische Dateien, die eigenen Fehlerseiten von Yerd und Weiterleitungen. Setze Header über die Karte **Antwort-Header** im Site-Inspektor der Desktop-App (jede Zeile hat **Bearbeiten** und **Entfernen**; **Header hinzufügen** öffnet einen Dialog), oder lies die vollständige Semantik unter [Antwort-Header](../reference/cli/headers) nach.

<ThemedImage light="/images/site-header-dialog-light.webp" dark="/images/site-header-dialog-dark.webp" alt="Der Dialog Antwort-Header hinzufügen mit dem Namen Access-Control-Allow-Credentials und dem Wert true" />

## Streaming-Antworten (SSE / Livewire `wire:stream`) {#streaming-responses-sse-livewire-wire-stream}

Gestreamte Antworten werden direkt durchgereicht, sobald PHP sie ausgibt – Server-Sent Events, `response()->stream()`, `wire:stream` von Livewire und KI-Ausgabe Token für Token erreichen den Browser alle schrittweise. Es gibt keine Einstellung zum Einschalten und keinen Header zum Senden: `X-Accel-Buffering: no` ist unnötig (Yerd verarbeitet ihn selbst, statt ihn weiterzugeben), und eine Antwort ohne `Content-Length` wird chunked gesendet.

Jeder offene Stream belegt einen PHP-FPM-Worker, solange er offen bleibt. Eine Seite mit mehreren Event-Streams oder ein paar offen gelassene Tabs darauf können daher die Obergrenze von 16 Workern pro Version erreichen, sodass spätere Anfragen warten müssen. Erhöhe sie mit [`yerd php pool`](./php-versions#pool-size), wenn du regelmäßig mit Streaming arbeitest.

Kommt ein Stream trotzdem auf einen Schlag an, puffert die Anwendung. Prüfe `output_buffering` und alle `ob_*`-Handler, die dein Framework installiert, sowie `zlib.output_compression`, das zum Komprimieren puffert:

```php
while (ob_get_level() > 0) {
    ob_end_flush();
}
flush();
```

## Siehe auch {#related}

- [Projektdatei](./project-file) – committe eine `.yerd.toml`, damit `yerd init` ein Projekt nach einem Clone einrichtet.
- [PHP-Versionen](./php-versions) – den globalen Standard festlegen und eine Site an eine Version binden.
- [Routing-Regeln](../reference/cli/routes) – verschachtelte Front-Controller und SPA-Deep-Links.
- [Antwort-Header](../reference/cli/headers) – eigene Header bei jeder Antwort, etwa für CORS.
- [HTTPS und Zertifikate](./https) – die lokale CA und das `secure`-Flag.
- [DNS und .test-Domains](./dns) – wie `*.test`-Anfragen den Daemon erreichen.
- [Konfigurationsdatei](../reference/configuration) – wo Sites und die TLD gespeichert werden.
