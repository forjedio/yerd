# Site-Prozesse {#site-processes}

Die meisten Projekte brauchen mehr als PHP, um im Browser zu funktionieren:
einen Vite-Dev-Server fürs Frontend, einen Horizon- oder Queue-Worker für Jobs,
vielleicht einen Scheduler. Mit Site-Prozessen führt Yerd diese Befehle für dich
aus. Jeder gehört zu einer Site, startet, wenn du die Site öffnest, und stoppt
wieder, wenn du sie eine Weile nicht benutzt hast. Ein Projekt, an dem du gerade
nicht arbeitest, kostet so weder Speicher noch CPU.

Eine [Laravel-Rust](./laravel-rust)-Site bekommt ihren Serverprozess
`laravel-rust` automatisch, eine [Laravel-Go](./laravel-go)-Site entsprechend
`laravel-go`; du musst sie hier nicht hinzufügen.

```sh
yerd processes add acme-shop vite "npm run dev" --ready file:public/hot
yerd processes add acme-shop horizon "php artisan horizon"
```

Öffne `https://acme-shop.test`, und Yerd startet beide, wartet, bis sie bereit
sind, und liefert dann die Seite aus. Fünfzehn Minuten nach der letzten Anfrage
stoppt es sie.

## So funktioniert es {#how-it-works}

Jeder Prozess hat einen **Modus**, der festlegt, wann er läuft:

| Modus | Startet | Stoppt |
| --- | --- | --- |
| **Bei Anfrage** (Standard) | Mit der ersten Anfrage an die Site. | Wenn die Site für die Dauer des Leerlauf-Timeouts (standardmäßig 15 Minuten) untätig war. |
| **Immer** | Wenn Yerd startet. | Nur, wenn du ihn stoppst oder Yerd stoppt. Nie wegen Leerlauf. |
| **Manuell** | Nur, wenn du ihn startest (`yerd processes start` oder die Play-Schaltfläche). | Wenn du ihn stoppst oder Yerd stoppt. |

Und eine **Art**, die festlegt, worauf Yerd wartet:

- Ein **Daemon** (Standard) ist ein lang laufender Befehl wie `npm run dev` oder
  `php artisan horizon`. Er gilt als bereit, sobald seine Bereitschaftsprüfung
  besteht, und Yerd startet ihn neu, wenn er abstürzt. Einer, der immer wieder
  abstürzt, wird als fehlgeschlagen markiert.
- Ein **einmaliger** Prozess ist ein Schritt wie `php artisan migrate --force`.
  Er muss mit Exit-Code 0 enden, bevor die Site ausgeliefert wird. Einmalige
  Prozesse laufen zuerst, einer nach dem anderen in der Reihenfolge, in der du
  sie hinzugefügt hast; danach starten die Daemons gemeinsam.

### Die erste Anfrage {#the-first-request}

Ist eine Site mit Modus „Bei Anfrage“ kalt, startet der erste Seitenaufruf im
Browser ihre Prozesse und zeigt eine Ladeseite, bis sie bereit sind. Die Seite
fragt still im Hintergrund nach und geht von selbst zu deiner Seite weiter, du
musst also nichts anklicken.

**Show output** auf der Seite klappt eine Live-Ansicht dessen auf, was die
Prozesse der Site seit ihrem Start ausgegeben haben (die letzten 200 Zeilen
jedes Prozesses, bei mehreren mit dem Prozessnamen beschriftet). Sie folgt der
neuesten Zeile, sobald sie ankommt, es sei denn, du scrollst nach oben, um etwas
nachzulesen. Das Panel erscheint nur auf diesem Rechner: Geräte im LAN und
Besucher einer Freigabe sehen nie eine Prozessausgabe.

<ThemedImage light="/images/site-process-loading-light.png" dark="/images/site-process-loading-dark.png" alt="Die Ladeseite für acme-shop.test: das Yerd-Logo in einem rotierenden Ring, „Starting acme-shop.test“, eine Statusanzeige „Starting processes 0:04“ und ein Abschnitt „Why am I seeing this?“, der erklärt, dass die Prozesse der Site mit der ersten Anfrage starten und im Leerlauf stoppen" />

Anfragen, die keine Seitenaufrufe sind (`fetch()`-Aufrufe, API-Clients,
Formular-Posts, Asset-Anfragen), bekommen nie die Ladeseite. Yerd hält sie zurück,
bis die Prozesse bereit sind, höchstens für die Wartezeit (standardmäßig
30 Sekunden). Starten sie danach immer noch, erhält die Anfrage ein `503` mit
einem `Retry-After`-Header und dem Text
`Site processes are starting, retry shortly.`

### Wenn ein Prozess fehlschlägt {#when-a-process-fails}

Endet ein einmaliger Prozess mit einem Exit-Code ungleich null, oder beendet
sich ein Daemon bzw. wird nie bereit, zeigt die Site stattdessen eine
Fehlerseite. Sie nennt den Prozess, zeigt das Ende seines Protokolls und bietet
eine Schaltfläche **Try again** an, sobald die Pause nach einem Fehler
(standardmäßig 10 Sekunden) vorbei ist.

<ThemedImage light="/images/site-process-failed-light.png" dark="/images/site-process-failed-dark.png" alt="Die Fehlerseite: „acme-shop.test couldn't start“, „The vite process failed: vite exited (exit 1)“, die letzten 11 Zeilen des vite-Protokolls, endend mit „Cannot find module @vitejs/plugin-vue“, eine Schaltfläche „Try again in 7s“, der Befehl zum Ausgeben des vollständigen Protokolls und eine Erklärung, warum die Seite angezeigt wird" />

Das Protokoll sagt meist, was schiefgelaufen ist: ein fehlendes `npm install`,
ein bereits belegter Port, ein Tippfehler im Befehl. Behebe das Problem und
versuche es dann erneut.

Besucher über eine [Freigabe](./sharing) oder von einem anderen Gerät in deinem
[Netzwerk](./localhost-access) sehen stattdessen eine schlichte Seite „is
unavailable“, ohne Prozessnamen, Befehl oder Protokoll, damit nichts über deinen
Rechner nach außen dringt.

## Prozesse in der Desktop-App verwalten {#managing-processes-in-the-desktop-app}

Öffne **Sites**, wähle die Site aus und scrolle im Inspektor zu **Prozesse**.

<ThemedImage light="/images/site-processes-light.png" dark="/images/site-processes-dark.png" alt="Die Karte Prozesse für acme-shop.test mit der Site im Zustand Läuft: migrate (Einmalig, Bei Anfrage, Beendet 0), vite (Daemon, Bei Anfrage, Läuft, bereit bei Datei public/hot), horizon (Daemon, Bei Anfrage, Läuft) und schedule (Daemon, Manuell, Gestoppt), jeweils mit Schaltflächen für Protokoll, Bearbeiten und Entfernen, dazu Einstellungen, Alle starten und Alle stoppen in der Kopfzeile" />

- **Alle starten** und **Alle stoppen** in der Kopfzeile starten bzw. stoppen die
  ganze Site. Prozesse mit Modus „Bei Anfrage“ starten und stoppen immer
  gemeinsam, weil die Site sie alle zum Ausliefern braucht.
- **Neu starten** (der kreisförmige Pfeil) startet einen einzelnen laufenden
  Daemon neu und lässt die übrigen weiterlaufen. Das ist nützlich für Horizon
  oder einen Queue-Worker, die deinen Code einmal laden und spätere Änderungen
  erst nach einem Neustart sehen.
- **Starten** und **Stoppen** in einer Zeile gibt es nur für Prozesse mit Modus
  „Immer“ oder „Manuell“, die unabhängig laufen.
- **Protokolle**, **Bearbeiten** und **Entfernen** gibt es in jeder Zeile.

### Einen Prozess hinzufügen {#adding-a-process}

**Prozess hinzufügen** öffnet einen Dialog. **Ausgehend von** trägt einen
gängigen Befehl ein, den du anschließend anpassen kannst: Vite, Horizon,
Queue-Worker, Scheduler, Reverb oder Migrationen. Eine Vorlage, die die Site
bereits nutzt, ist ausgegraut.

<ThemedImage light="/images/site-process-add-light.png" dark="/images/site-process-add-dark.png" alt="Der Dialog Prozess hinzufügen mit ausgewählter Vorlage Queue-Worker: Name „queue“, Art Daemon, Befehl „php artisan queue:work“, Arbeitsverzeichnis auf der Site-Wurzel belassen, Startet auf Bei Anfrage, Bereit, wenn „Läuft nach einigen Sekunden noch“, Stoppsignal SIGTERM und eine Stopp-Frist von 70 Sekunden" />

| Feld | Bedeutung |
| --- | --- |
| **Name** | Kleinbuchstaben, Ziffern, `-` und `_`, bis zu 32 Zeichen, innerhalb der Site eindeutig. |
| **Daemon / Einmalig** | Die Art, wie oben beschrieben. |
| **Befehl** | Die Befehlszeile, ausgeführt über deine Login-Shell (siehe [Die Umgebung](#the-environment)). |
| **Arbeitsverzeichnis** | Relativ zum Stammordner der Site. Leer lassen, um die Wurzel zu verwenden. |
| **Startet** | Der Modus: Bei Anfrage, Immer oder Manuell. |
| **Bereit, wenn** | Wie ein Daemon nachweist, dass er bereit ist (siehe [Bereitschaftsprüfungen](#readiness-checks)). |
| **Stoppsignal** | Was Yerd zum Stoppen sendet: `SIGTERM`, `SIGINT` oder `SIGQUIT`. |
| **Stopp-Frist** | Sekunden, die nach dem Stoppsignal gewartet wird, bevor der Prozess beendet wird. Leer bedeutet globaler Standard. |

::: tip Queue-Worker und Horizon
Horizon und `queue:work` verstehen `SIGTERM` als „aktuellen Job abschließen,
dann beenden“. Horizon wartet dafür bis zum längsten `timeout` seiner
Supervisoren, standardmäßig 60 Sekunden. Deshalb setzen die Vorlagen Horizon
und Queue-Worker eine Stopp-Frist von 70 Sekunden, statt einen Job mittendrin
abzubrechen. Ein untätiger Worker beendet sich trotzdem sofort. Erhöhst du den
`timeout` einer Queue, erhöhe die Stopp-Frist entsprechend.
:::

### Protokolle {#logs}

**Protokolle** in einer Zeile zeigt die letzten 200 Zeilen der Ausgabe dieses
Prozesses. **Aktualisieren** lädt sie neu.

<ThemedImage light="/images/site-process-logs-light.png" dark="/images/site-process-logs-dark.png" alt="Der Protokolldialog von vite mit dem Startbanner von Vite, der lokalen URL, der APP_URL-Zeile des Laravel-Plugins und drei Hot-Module-Reload-Aktualisierungen" />

Protokolle liegen in Yerds Zustandsverzeichnis unter
`site-processes/<site>/<name>.log`. Erreicht eines die Größe für die
Protokollrotation (standardmäßig 10 MB), wird es nach `<name>.log.1`
verschoben, ersetzt dort das vorherige, und ein neues Protokoll beginnt.

### Site-Einstellungen {#site-settings}

**Einstellungen** in der Kopfzeile der Karte enthält die beiden Werte, die eine
Site überschreiben kann:

<ThemedImage light="/images/site-process-settings-light.png" dark="/images/site-process-settings-dark.png" alt="Der Dialog Prozesseinstellungen: „Bei Leerlauf stoppen nach (Minuten)“ mit 15 (Standard) und „Über Freigaben und LAN wecken“ auf Standard (an)" />

- **Bei Leerlauf stoppen nach** ist das Leerlauf-Timeout der Site in Minuten.
  Leer lassen, um dem globalen Standard zu folgen.
- **Über Freigaben und LAN wecken** legt fest, ob eine Anfrage über eine
  Freigabe oder von einem anderen Gerät gestoppte Prozesse starten darf. Ist es
  aus, werden solche Anfragen ausgeliefert, ohne etwas zu starten. Starte die
  Prozesse dann selbst, bevor du die Site teilst.

### Globale Standards {#global-defaults}

**Einstellungen → Allgemein → Site-Prozesse** legt die Standards fest, die jede
Site verwendet, sofern sie sie nicht überschreibt. Jedes Feld zeigt seinen
eingebauten Wert, bis du ihn änderst.

<ThemedImage light="/images/site-process-defaults-light.png" dark="/images/site-process-defaults-dark.png" alt="Die Karte Site-Prozesse in den allgemeinen Einstellungen mit allen Feldern auf Standard: Leerlauf-Timeout 15 Minuten, Anfrage-Wartezeit 30 s, Pause nach Fehler 10 s, Ausführungs-Timeout 600 s, Lebenszeichen 3 s, Stopp-Frist 10 s, Protokollrotation 10 MB und Über Freigaben und LAN wecken an" />

| Einstellung | Standard | Bedeutung |
| --- | --- | --- |
| Leerlauf-Timeout | 15 min | Wie lange eine Site ohne Anfrage bleiben kann, bevor ihre Prozesse mit Modus „Bei Anfrage“ stoppen. |
| Anfrage-Wartezeit | 30 s | Wie lange eine Anfrage, die kein Seitenaufruf ist, auf den Start der Prozesse wartet, bevor sie ein `503` erhält. |
| Pause nach Fehler | 10 s | Wie lange ein Fehler angezeigt wird, bevor die nächste Anfrage es erneut versucht. |
| Ausführungs-Timeout | 600 s | Wie lange ein einmaliger Prozess dauern darf, bevor er als fehlgeschlagen gilt. |
| Lebenszeichen | 3 s | Wie lange ein Daemon ohne andere Bereitschaftsprüfung weiterlaufen muss, um als bereit zu gelten. |
| Stopp-Frist | 10 s | Sekunden zwischen dem Stoppsignal und dem erzwungenen Beenden. |
| Protokollrotation | 10 MB | Die Größe, ab der ein Prozessprotokoll rotiert wird. |
| Über Freigaben und LAN wecken | An | Ob Anfragen über Freigaben und aus dem LAN Prozesse starten dürfen. |

Änderungen gelten ab dem nächsten Start oder Stopp; laufende Prozesse werden
nicht neu gestartet.

## Bereitschaftsprüfungen {#readiness-checks}

Yerd liefert die Site erst aus, wenn jeder Daemon bereit ist. Wähle die Prüfung,
die zu dem passt, was der Befehl tut:

| Prüfung | CLI | Bereit, wenn |
| --- | --- | --- |
| Standard | `--ready default` | Der Prozess nach dem Lebenszeichen (3 Sekunden) noch läuft. Passt für Worker wie Horizon. |
| Port | `--ready tcp:5173` | Etwas auf diesem lokalen Port Verbindungen annimmt. |
| Datei | `--ready file:public/hot` | Die Datei existiert, relativ zum Arbeitsverzeichnis. Das Laravel-Vite-Plugin schreibt `public/hot`, sobald der Dev-Server läuft, daher ist das die beste Prüfung für Vite. |
| Verzögerung | `--ready delay:5` | So viele Sekunden vergangen sind und der Prozess noch läuft. |

## Die Umgebung {#the-environment}

Jeder Befehl läuft unter deinem Benutzer über deine Login-Shell und sieht daher
denselben `PATH` und dieselben Variablen wie ein Terminal. Yerds eigene Shims
für `php`, `composer`, `node`, `npm` und die übrigen [Werkzeuge](./tooling)
stehen im `PATH` vorne, sodass `php artisan` die PHP-Version der Site und `npm`
die [Node-Version](./node) der Site verwendet. Einstellungen für einen
[ausgehenden Proxy](./corporate-networks) werden ebenfalls weitergereicht.

Jeder Prozess läuft in seiner eigenen Prozessgruppe. Beim Stoppen geht das
Stoppsignal an die ganze Gruppe; Yerd wartet die Stopp-Frist ab und beendet dann
alles, was noch übrig ist, damit Kindprozesse wie esbuild nicht hängen bleiben.

## Prozesse mit dem Team teilen {#sharing-processes-with-your-team}

Die [`.yerd.toml`](./project-file) eines Projekts kann seine Prozesse angeben,
damit `yerd init` sie für alle einrichtet:

```toml
idle_timeout = 30

[[processes]]
name = "migrate"
command = "php artisan migrate --force"
kind = "run"

[[processes]]
name = "vite"
command = "npm run dev"
ready = { file = "public/hot" }

[[processes]]
name = "horizon"
command = "php artisan horizon"
```

Da Yerd diese Befehle auf deinem Rechner ausführt, gibt `yerd init` jeden davon
vollständig aus und fragt nach, bevor es sie übernimmt. Die Desktop-App fragt
genauso. Yerd merkt sich genau, was du freigegeben hast; ändern sich die
Prozesse in der Datei später, fragt es erneut. Lehnst du ab oder führst du
`yerd init` ohne Terminal aus, wird der Rest der Datei angewendet, und die
Prozesse werden mit einer Warnung übersprungen. Alle Schlüssel findest du in
der [Referenz zur Projektdatei](../reference/project-file#processes).

## Über die Kommandozeile {#from-the-command-line}

Alles oben Beschriebene ist auch über [`yerd processes`](../reference/cli/processes)
verfügbar:

```sh
yerd processes list                       # every site's processes and state
yerd processes start acme-shop            # warm the site up now
yerd processes restart acme-shop horizon  # pick up code changes
yerd processes logs acme-shop vite -n 50  # last 50 lines
yerd processes settings acme-shop --idle-timeout 60
yerd processes defaults --idle-minutes 30
```
