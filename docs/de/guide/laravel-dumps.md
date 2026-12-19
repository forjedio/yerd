# Insights {#insights}

**Insights** zeigt, wie die Anfragen einer Site abschneiden und wo ihre
Datenbankarbeit schiefläuft. Füge eine Site hinzu, und Yerd misst jede
PHP-Anfrage, die es ausliefert, gruppiert sie nach Route und markiert
Abfrageprobleme wie N+1, doppelte Abfragen, langsame Abfragen und übergroße
Lesezugriffe. Neben den Zahlen bekommst du den **Live-Feed**: Ausgaben von
`dump()` / `dd()`, Abfragen, Jobs, Views, Logs, Cache-Ereignisse und ausgehende
HTTP-Aufrufe, live gestreamt, während deine App läuft.

All das findest du auf der Seite **Insights** in der
Seitennavigation der [Desktop-App](./desktop-app). **Deine Anwendung braucht
keine Änderungen**: kein `composer require`, kein Service Provider, kein
`auto_prepend_file`.

::: info Aufgezeichnet wird pro Site
Insights zeichnet nichts auf, bis du die Aufzeichnung für eine Site startest,
und das Starten einer Site lässt alle anderen Sites unberührt. Sites ohne
Aufzeichnung kosten so gut wie nichts: Für sie werden keine Zeiten gespeichert,
und die PHP-Erweiterung tut bei ihren Anfragen nichts.
:::

::: tip Am besten mit Laravel
Zeiten, Routen und Statuscodes funktionieren für jede PHP-Site, die Yerd über
PHP-FPM ausliefert. Abfragen und Dumps sind Framework-unabhängig (Abfragen
werden auf `PDO`-Ebene beobachtet). Routen-Templates wie `/orders/{order}` sowie
die Kategorien Jobs, Views, Logs und Cache kommen von Laravel; andere Apps
werden nach ihrem normalisierten URL-Pfad gruppiert, oder nach Skript bei Sites,
die `.php`-Dateien direkt ausführen.
:::

## Aufzeichnung starten {#start-recording}

1. Öffne **Insights**. Solange keine Site aufgezeichnet wird, steht auf der
   Seite **Es werden keine Sites aufgezeichnet**; klicke auf **Site
   hinzufügen** (oder den Tab **+ Site hinzufügen** in der Leiste unter dem
   Seitenkopf).
2. Wähle eine Site aus der durchsuchbaren Liste (Favoriten zuerst). Yerd startet
   sofort die Aufzeichnung und gibt ihr einen Tab.
3. Lade eine beliebige Seite der Site. Statische Dateien (CSS, JS, Bilder) werden
   übersprungen und getrennt gezählt; die erste PHP-Anfrage erscheint innerhalb
   weniger Sekunden.

<ThemedImage light="/images/insights-empty-light.webp" dark="/images/insights-empty-dark.webp" alt="Die Seite Insights ohne aufgezeichnete Sites: Die Site-Leiste zeigt nur + Site hinzufügen, und die Seite erklärt Insights mit einem Button Site hinzufügen" />

### Site-Tabs {#site-tabs}

Jede Site, die du aufzeichnest oder pausiert hast, bekommt einen Tab in der
Leiste unter dem Seitenkopf, Favoriten zuerst. Klicke auf einen Tab, um die Site
zu wechseln; bei vielen Tabs lässt sich die Leiste scrollen. Ein grüner Punkt
bedeutet, dass die Site aufgezeichnet wird, ein grauer, dass sie pausiert ist.

- **+** öffnet die Site-Auswahl, um eine weitere Site hinzuzufügen. Sites, die
  schon einen Tab haben, sind ausgegraut.
- **×** an einem Tab beendet die Aufzeichnung dieser Site und schließt den Tab.
  Ihre Daten bleiben auf der Festplatte, bis sie veralten (siehe
  [Speicherung](#storage)).

Öffnest du eine Site ohne Tab (zum Beispiel über das Menü **⋯ ▸ Insights** einer
Site), siehst du, was in den letzten 24 Stunden für sie aufgezeichnet wurde,
oder, wenn es nichts gibt, einen Button **Aufzeichnung starten**. Sind ihre
Daten älter als der gewählte Zeitraum, bietet die Seite außerdem **Letzte 24
Stunden anzeigen** an. Eine pausierte Site ohne bisherige Aufzeichnung bietet
**Aufzeichnung fortsetzen** an.

### Bedienelemente der Seite {#page-controls}

Rechts im Seitenkopf findest du:

- **5m / 1h / 24h** wählt den Zeitraum, den alle Tabs zeigen.
- **Pausieren** beendet die Aufzeichnung der geöffneten Site, behält aber ihren
  Tab und alles Aufgezeichnete, sodass du weiterlesen kannst, ohne dass neue
  Anfragen hinzukommen. Drücke es erneut, um fortzusetzen. Bist du mit einer Site
  fertig, nimm stattdessen **×** am Tab.
- Der **Papierkorb**-Button löscht alles, was für die Site aufgezeichnet wurde
  (Anfragen, Diagrammpunkte und ausgeblendete Probleme). Die Aufzeichnung bleibt
  an, pausiert oder aus, wie sie war.
- Der **Schieberegler**-Button öffnet die
  [Insights-Einstellungen](#thresholds-and-capture-settings).

Welche Sites aufgezeichnet werden, steht in der Konfiguration von Yerd und
überdauert daher Neustarts. Welche Sites pausiert sind, merkt sich die
Desktop-App auf diesem Rechner.

Die Seite hat vier Tabs: **Übersicht**, **Anfragen**, **Probleme** und
**Live-Feed**.

## Übersicht {#overview}

Die Übersicht fasst den gewählten Zeitraum zusammen:

- **KPI-Kacheln:** **P50 · warm** und **P95 · warm** (Median und
  95. Perzentil der Antwortzeit warmer Anfragen), **Anfragen** (mit Rate pro
  Minute und der Anzahl übersprungener statischer Dateien), **Fehlgeschlagen**
  (der Anteil der Anfragen, die einen 5xx lieferten oder PHP nie erreichten, mit
  der Anzahl der 5xx und 4xx) und **Abfragen / Anfrage** (der Durchschnitt, dazu
  die meisten Abfragen, die eine einzelne Anfrage ausführte, und auf welcher
  Route). Bei 5m und 1h vergleicht die P50-Kachel mit dem vorherigen Fenster
  gleicher Länge, und die P95-Kachel weist auf einen Ausreißer hin, wenn ein
  Punkt im Zeitraum deutlich langsamer war als der Rest.
- **Statuszeile:** wie viele [kalte Anfragen](#cold-starts) beiseitegelegt
  wurden und ob etwas verworfen wurde („Jede Anfrage aufgezeichnet, 0 Messwerte
  verworfen“ oder wie viele Anfragen und Frames der Erweiterung verloren gingen).
- **Latenz im Zeitverlauf:** die p50-Linie, das p95-Band und Fehlerpunkte über
  den Zeitraum. Minuten ohne warme Anfragen werden durch eine gestrichelte Linie
  und ein gedämpftes Band überbrückt, und ein bernsteinfarbener Punkt markiert
  den p95-Ausreißer (fahre mit der Maus darüber für Zeit und Wert).
- **Wohin die Zeit geht:** eine durchschnittliche warme Anfrage, aufgeteilt in
  **PHP / Anwendung**, **Datenbank**, **Ausgehendes HTTP** und **Warten auf
  einen Worker**.
- **Erkannte Probleme:** die wichtigsten Probleme im Zeitraum (siehe
  [Probleme](#issues)).
- **Routen / Anfragen / Abfragen:** Routen mit ihrer Methode, Problemarten,
  Anzahl der Anfragen, Latenz (p50, darunter p95), Abfragen pro Anfrage und
  Anteil an der Gesamtzeit; die 10 langsamsten Anfragen im Zeitraum; und die
  teuersten Abfrageformen mit Anzahl der Ausführungen, Gesamt- und
  Durchschnittszeit. Klicke auf einen Spaltenkopf, um danach zu sortieren, und
  erneut, um die Reihenfolge umzukehren. Routen sind anfangs nach Route von A
  bis Z sortiert; sortiere nach **Zeitanteil**, um die schwersten nach oben zu
  holen. Routen und Abfragen sind die Top 50 nach Gesamtzeit, und die
  Beschriftung sagt es, wenn eine Site mehr hat.

<ThemedImage light="/images/insights-overview-light.webp" dark="/images/insights-overview-dark.webp" alt="Die Insights-Übersicht für acme.test über die letzte Stunde, mit Site-Tabs für acme, crm, acme-api, ein pausiertes invoicing und portal: KPI-Kacheln für P50, P95, Anfragen, Fehlgeschlagen und Abfragen pro Anfrage, die Statuszeile zu kalten Anfragen, das Latenzdiagramm mit einigen überbrückten leeren Minuten und einem bernsteinfarbenen p95-Ausreißerpunkt, Wohin die Zeit geht und die Liste der erkannten Probleme" />

Die Zeit ist die des Proxys: das, worauf der Browser tatsächlich gewartet hat.
Arbeit, die deine App nach dem Senden der Antwort erledigt (zum Beispiel
Laravels Terminate-Middleware), wird nicht mitgezählt.

## Anfragen {#requests}

Der Tab **Anfragen** listet aufgezeichnete Anfragen mit Methode, Pfad, Status,
Zeit sowie Anzahl der Abfragen und Dumps. Filtere nach Pfad, Status oder Route,
und wechsle zwischen **Langsamste zuerst** und **Neueste**.

Wähle eine Anfrage, um zu sehen, wohin ihre Zeit ging:

- **Kopf und Aufschlüsselung:** Route, Status und Zeit sowie ein Balken, der die
  Anfrage in Anwendungs-, Datenbank-, HTTP- und Warteschlangenzeit aufteilt.
- **Probleme:** jedes Problem, das die Anfrage ausgelöst hat, mit Icon-Buttons,
  um **den Code in deinem Editor zu öffnen**, **einen KI-Prompt zu kopieren**,
  der einen Coding-Agenten bittet, es zu untersuchen und zu beheben, und es
  **auszublenden**. Zwei oder mehr Probleme teilen sich einen Warnkasten, der
  zugeklappt mit einer Anzahl startet („3 Probleme erkannt“); klicke darauf, um
  ihn aufzuklappen. Ein ausgeblendetes Problem schrumpft zu einer einzeiligen
  Notiz mit **Wiederherstellen**.
- **Ereignis-Zeitleiste:** die Abfragen, Dumps, Cache-, Log-, HTTP-, Job- und
  View-Ereignisse der Anfrage, jedes mit einem kurzen Typ-Tag (Maus darüber für
  den Namen), einem Kopier-Button und einer Spur, die zeigt, wo in der Anfrage es
  begann und endete. Chips filtern die Zeitleiste nach Typ, und die wiederholten
  Abfragen eines N+1 sind in einer Zeile gruppiert, die du aufklappen kannst, um
  jedes Binding zu sehen.
- **Laravel-Phasen:** Bei Laravel-Apps ist die Zeitleiste in **Boot**,
  **Middleware**, **Controller** und **Terminate** gruppiert, in dieser
  Reihenfolge, jeweils mit Start, Dauer und Anzahl der Ereignisse. Klicke auf
  eine Phase, um sie zu- oder aufzuklappen. Phasen benötigen die [aktualisierte
  PHP-Erweiterung](#the-php-extension); andere Apps bekommen eine flache
  Zeitleiste.

In einem schmalen Fenster wird die Liste zur Tabelle, und die Anfrage öffnet
sich in einer Seitenleiste.

<ThemedImage light="/images/insights-requests-light.webp" dark="/images/insights-requests-dark.webp" alt="Der Tab Anfragen mit ausgewähltem GET /orders/1042: der Balken mit der Zeitaufschlüsselung, ein zugeklappter Kasten mit 3 Probleme erkannt und die Ereignis-Zeitleiste, gruppiert in die Phasen Boot, Middleware und Controller, mit den 48 wiederholten Abfragen in einer Zeile" />

## Probleme {#issues}

Insights prüft die Abfragen jeder Anfrage anhand von fünf Regeln:

| Problem | Markiert, wenn |
|---|---|
| **N+1** | Dieselbe Abfrageform läuft von derselben Codezeile aus mindestens 5-mal in einer Anfrage, mit unterschiedlichen Werten (gebunden oder inline). |
| **Duplikat** | Genau dasselbe SQL mit denselben Bindings läuft mindestens zweimal in einer Anfrage. |
| **Langsame Abfrage** | Eine einzelne Abfrage dauert länger als 100 ms. |
| **Großer Lesezugriff** | Ein Lesezugriff ohne `LIMIT` liefert mindestens 1.000 Zeilen. |
| **Zu viele Abfragen** | Eine Anfrage führt mehr als 50 Abfragen aus. |

Die Zahlen sind die Standardwerte; ändere sie in
[den Einstellungen](#thresholds-and-capture-settings). Der Tab **Probleme**
listet jedes Problem im Zeitraum mit seiner Häufigkeit, der Zahl betroffener
Anfragen und der Zeit, die es gekostet hat, und Chips grenzen die Liste auf eine
Art ein. Jedes Problem kann einen KI-Prompt für einen Coding-Agenten kopieren,
und **KI-Prompt kopieren** über der Liste kopiert einen Prompt für alle
angezeigten Probleme. **Blende** ein Problem **aus**, das du nicht beheben
willst; es wandert unter den Chip **Ausgeblendet** und zählt nicht mehr zum
Badge neben **Insights** in der Seitenleiste, das die offenen Probleme über alle
aufgezeichneten Sites zeigt.

<ThemedImage light="/images/insights-issues-light.webp" dark="/images/insights-issues-dark.webp" alt="Der Tab Probleme mit fünf offenen Problemen für acme.test: zwei N+1, eine doppelte Abfrage, eine langsame Abfrage und ein großer Lesezugriff, jeweils mit Route und Zeitkosten, dazu Typ-Chips und ein Chip Ausgeblendet" />

## Live-Feed {#live-feed}

Der Tab **Live-Feed** ist der rohe Ereignisstrom der gewählten Site, gruppiert
nach Anfrage: Dumps, Abfragen, Jobs, Views, Anfragezusammenfassungen,
Log-Einträge, Cache-Ereignisse und ausgehende HTTP-Aufrufe. Die Details einer
Anfrage haben Kategorie-Chips mit Zählern pro Anfrage, einen Ereignisfilter und
an jedem Ereignis ein Aufrufer-Badge: Fahre mit der Maus darüber für den Pfad
relativ zum Projekt, klicke darauf, um die Datei in deinem Editor zu öffnen.

Standardmäßig behält der Feed die **25 neuesten Anfragen**. Schalte **Verlauf
behalten** ein, um stattdessen jede Anfrage zu behalten, bis zu einem Puffer von
2.000 Ereignissen. Der Papierkorb-Button über der Liste leert sie.

**Abdocken** öffnet den Feed in einem eigenen Fenster **Live-Feed**, damit du
ihn neben Editor und Browser behalten kannst. Es folgt der in Insights gewählten
Site, zeigt sie in seiner Titelleiste und hat einen Button **Fenster im
Vordergrund halten**. Der Tray-Eintrag **Dumps** und `⇧⌘D` (`Ctrl+Shift+D`)
öffnen dasselbe Fenster.

<ThemedImage light="/images/insights-live-feed-light.webp" dark="/images/insights-live-feed-dark.webp" alt="Das abgedockte Fenster Live-Feed für acme mit dem Dump-Server live auf Port 2304: links aktuelle Anfragen und ausgewählt GET /orders/1042 mit seinem Cache-Treffer, Abfragen, einem Dump des Order-Modells, einem Job in der Queue und einer Blade-View" />

Der Live-Feed zeigt nur Sites, die aufgezeichnet werden, da nur deren Anfragen
von der Erweiterung gemeldet werden.

| Kategorie | Was sie erfasst |
|---|---|
| **Dumps** | Aufrufe von `dump()`, `dd()`, `ddd()` (gerendertes HTML plus Klartext-Fallback) |
| **Abfragen** | Eloquent- / PDO-Datenbankabfragen mit SQL, Bindings und Zeit |
| **Jobs** | Abgeschickte Queue-Jobs und ihr Ergebnis (processing / processed / failed) |
| **Views** | Gerenderte Blade-Views und die Schlüssel ihrer gebundenen Daten |
| **Anfragen** | Eine Zusammenfassung jeder eingehenden HTTP-Anfrage (Methode, URI, Status, Dauer) |
| **Logs** | Log-Einträge mit Level und Kontext |
| **Cache** | Cache-Treffer, -Fehltreffer, -Schreibvorgänge und -Löschungen |
| **HTTP** | Ausgehende Aufrufe des HTTP-Clients (curl / Guzzle / PSR-18) |

Das Kontext-Array eines Log-Eintrags wird als eingerücktes JSON unter seiner
Meldung ausgegeben, und Einträge ohne Kontext zeigen nur Level und Meldung. Jeder
Kontextwert wird angezeigt, auch Werte, die keine Strings sind: Zahlen,
Booleans und `null` erscheinen als Text (`"1"`, `"true"`, `"null"`), Arrays und
Objekte in ihrer Dump-Darstellung.

## Kaltstarts {#cold-starts}

PHP-FPM startet Worker bei Bedarf und beendet sie im Leerlauf, daher zahlt die
erste Anfrage nach einer ruhigen Phase für einen frischen Worker. Insights
erkennt diese **Kaltstarts** (die erste Anfrage, die ein neuer Worker
bedient), hält sie aus den Latenzwerten heraus, damit sie p50 und p95 nicht
verzerren, und zählt sie in der Statuszeile. In der Anfrageliste erscheinen sie
trotzdem, markiert mit **Kaltstart, nicht in der Statistik**.

Die Erkennung von Kaltstarts benötigt die [aktualisierte
PHP-Erweiterung](#the-php-extension).

## Schwellenwerte und Erfassungseinstellungen {#thresholds-and-capture-settings}

Der **Schieberegler**-Button in der Werkzeugleiste öffnet die
**Insights-Einstellungen**:

- **Schwellenwerte für Probleme:** **N+1-Abfragen** (mindestens 5-mal),
  **Doppelte Abfragen** (mindestens 2-mal; eine einzelne Abfrage ist nie ein
  Duplikat), **Langsame Abfrage** (langsamer als 100 ms), **Großer
  Lesezugriff** (mindestens 1.000 Zeilen) und **Zu viele Abfragen** (mehr als
  50). Jeder Wert muss mindestens 1 sein. Änderungen gelten für Anfragen, die ab
  dann aufgezeichnet werden.
- **Erfassung über die PHP-Erweiterung:** der globale Schalter für die Daten der
  Erweiterung auf allen aufgezeichneten Sites. Aus behält nur die Zeiten:
  Anfragen werden weiterhin gemessen und gruppiert, aber es werden keine
  Abfragen, Dumps oder anderen Ereignisse gesammelt, und der Live-Feed bleibt
  leer.
- **Dump-Server:** die Loopback-Adresse, an die die Erweiterung meldet
  (standardmäßig `127.0.0.1:2304`), und ob er läuft. **Port ändern** öffnet
  **Einstellungen ▸ Anwendungsports**.
- **Erfasste Signale:** ein Schalter pro Live-Feed-Kategorie. **Ausgehendes
  HTTP** ist standardmäßig aus, weil es etwas Overhead verursacht; die anderen
  sind an. Änderungen greifen bei der nächsten Anfrage, ohne PHP-Neustart.
- **PHP-Erweiterung:** jede installierte PHP-Version mit **INSTALLIERT**,
  **NICHT INSTALLIERT** oder **ZU ALT: NUR ZEITEN** für Legacy-Versionen.

<ThemedImage light="/images/insights-settings-light.webp" dark="/images/insights-settings-dark.webp" alt="Der Dialog Insights-Einstellungen: die fünf Schwellenwerte für Probleme, der Schalter Erfassung über die PHP-Erweiterung, der Dump-Server auf 127.0.0.1:2304 mit Port ändern, die Schalter für erfasste Signale mit ausgeschaltetem Ausgehendes HTTP und der Erweiterungsstatus für PHP 7.4, 8.3, 8.4 und 8.5" />

## Die PHP-Erweiterung {#the-php-extension}

Die Zeiten kommen vom Proxy von Yerd und funktionieren mit jeder PHP-Version.
Alles andere (Abfragen, Dumps, Kaltstarts, Laravel-Routennamen) kommt von einer
nativen PHP-Erweiterung, `yerd-dump`, die deine App auf Engine-Ebene beobachtet.

Yerd lädt sie automatisch herunter, solange die Erfassung an ist (Standard): Beim
Start holt es den passenden Build für **jede installierte PHP-Version** aus den
Releases von [`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext),
prüft ihn per SHA-256 und legt ihn neben deinen PHP-Installationen unter
`{data}/php-ext/php-<version>/yerd-dump.so` ab. Ersetzt ein neuerer Build den
vorhandenen, startet Yerd nur den laufenden PHP-FPM-Pool dieser Version neu,
damit er geladen wird. Dieselbe Prüfung läuft jedes Mal, wenn du die
Aufzeichnung einer Site startest, sodass ein neuerer Build ohne Neustart von
Yerd übernommen wird.

::: info Ohne aktualisierte Erweiterung nur Zeiten
Insights braucht ein Release der Erweiterung, das das aktuelle Protokoll von
Yerd spricht. Ein älterer Build wird geladen, bleibt aber inaktiv, sodass er nie
alle Sites auf einmal erfasst. Bis das Update installiert ist, zeigen
aufgezeichnete Sites nur Zeiten, mit dem Hinweis **„Nur Zeiten: Installiere oder
aktualisiere die Yerd-PHP-Erweiterung, um Abfragen, Dumps und Kaltstarts zu
sehen.“**
:::

::: info Benötigt einen passenden veröffentlichten Build
Die Erweiterung ist ABI-spezifisch: Es gibt einen Build pro PHP-Minor-Version,
pro Betriebssystem und pro Architektur. Ist für deine genaue PHP-Version und
Plattform noch kein Build veröffentlicht, überspringt Yerd diese Version
stillschweigend, und ihre Sites bekommen nur Zeiten, bis ein passender Build
erscheint. Der Einstellungsdialog zeigt für jede installierte PHP-Version, ob
die Erweiterung vorhanden ist.

Der Download erfolgt nach **bestem Bemühen**: Ein Netzwerk- oder Prüffehler wird
protokolliert, und deine Sites laufen normal weiter, nur ohne Daten der
Erweiterung.
:::

::: warning Legacy-PHP liefert nur Zeiten
Für [Legacy-PHP-Versionen](./php-versions#legacy-php-versions) (7.4 / 8.0 / 8.1)
gibt es keinen `yerd-dump`-Build. Sites darauf bekommen weiterhin Anfragezeiten,
Routen nach Pfad und Statuscodes, aber keine Abfragen, Dumps oder
Kaltstarterkennung. Der Einstellungsdialog markiert sie mit **ZU ALT: NUR
ZEITEN**.
:::

## Speicherung {#storage}

Insights behält pro Site ein rollierendes Fenster von **24 Stunden**:

- Die letzten Minuten liegen im Speicher; ältere Daten werden stapelweise auf die
  Festplatte geschrieben (alle 5 Minuten, bei einer stark genutzten Site früher),
  sodass die Aufzeichnung nie auf die Festplatte wartet.
- Die Daten liegen im Zustandsverzeichnis von Yerd in einem Ordner `insights/`,
  ein Ordner pro Site, und **überdauern Daemon-Neustarts und Reboots**.
- Daten, die älter als 24 Stunden sind, werden automatisch gelöscht, und alle
  Sites zusammen sind auf **2 GiB** begrenzt. Drückt eine sehr stark genutzte
  Site über diese Grenze, fallen zuerst die ältesten Stunden über alle Sites weg.
- Beim Beenden der Aufzeichnung einer Site wird geschrieben, was sie hat; die
  Daten bleiben einsehbar, bis sie veralten. Mit dem Papierkorb-Button löschst du
  sie sofort.

Ein Absturz des Daemons kann den letzten ungeschriebenen Stapel kosten (bis zu
etwa 5 Minuten).

## So funktioniert es {#how-it-works}

**Der Proxy ist die Uhr, die Erweiterung der Erzähler.** Bei einer
aufgezeichneten Site misst der eingebaute Proxy von Yerd jede Anfrage, die er an
PHP-FPM übergibt, vom Eintreffen bis zum letzten Byte der Antwort, und gibt der
Anfrage eine eindeutige Trace-ID. Er reicht diese ID mit der Anfrage an PHP
weiter, und die Erweiterung `yerd-dump` versieht alles, was sie während der
Anfrage beobachtet, damit und schickt am Ende eine kurze Zusammenfassung
(einschließlich des Workers, der sie bedient hat, und der passenden
Laravel-Route). Der [Daemon](./daemon) von Yerd verknüpft beides über die ID,
ermittelt die Route, die Zeitaufschlüsselung und etwaige Probleme und fügt die
Anfrage den Zusammenfassungen pro Minute für die Diagramme hinzu.

Bei Sites ohne Aufzeichnung sendet der Proxy keine Trace-ID, und die Erweiterung
tut bei der Anfrage nichts: kein Dateizugriff, kein Socket, keine Ereignisse.

Anfragen an die eigenen Routen von Laravel Boost (alles unter `/_boost/`) werden
nie aufgezeichnet, damit seine Browser-Log-Meldungen deine Anfragen nicht
zumüllen.

Die Erweiterung sendet ihre Ereignisse über einen kleinen TCP-Server, den der
Daemon **nur auf Loopback** betreibt (`127.0.0.1`, Standardport **2304**). Alles
bleibt auf deinem Rechner: Nichts wird anderswohin gesendet, und ist der Port
schon belegt, protokolliert der Daemon das und versucht es erneut, statt
fehlzuschlagen. Die Aufzeichnung darf deine Sites nie lahmlegen oder spürbar
verlangsamen.

::: info Keine CLI-Befehle
Insights wird über die Desktop-App gesteuert; es gibt keine
`yerd`-CLI-Unterbefehle dafür. Die Einstellungen stehen in deiner
[Konfigurationsdatei](../reference/configuration): die aufgezeichneten Sites und
Schwellenwerte unter `[insights]`, der Erfassungsschalter, der Port und die
erfassten Signale unter `[dumps]`. Die App hält beides synchron.
:::

## Siehe auch {#see-also}

- [PHP-Versionen](./php-versions) – die FPM-Pools, in die die Erweiterung geladen wird.
- [Die Desktop-App](./desktop-app) – wo die Seite Insights und das Fenster Live-Feed leben.
- [Konfigurationsreferenz](../reference/configuration) – die Tabellen `[insights]` und `[dumps]` auf der Festplatte.
