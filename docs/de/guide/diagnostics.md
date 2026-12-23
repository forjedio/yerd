# Diagnose {#diagnostics}

Zwei Befehle decken fast alles ab:

- **`yerd status`**: ein aktueller Schnappschuss des Daemons: Ports, DNS, CA, PHP-Pools (PID und Speicher) und Last.
- **`yerd doctor`**: führt alle Zustandsprüfungen aus, sortiert die Befunde nach Schweregrad und gibt für jeden den genauen Befehl zur Behebung aus. **`yerd doctor fix`** repariert danach automatisch die sicheren, nicht privilegierten.

Beide lesen vom Daemon, dem der gesamte Laufzeitzustand gehört. Die CLI ist ein schlanker Client, daher sind sich `status`, `doctor` und die Desktop-App immer einig darüber, was läuft.

## In der Desktop-App {#in-the-desktop-app}

Die Seite **Diagnose** (unten in der Seitenleiste angeheftet) bildet die Diagnose der CLI als Liste mit einem Detailbereich daneben ab. Die Liste gruppiert jeden Befund unter **Probleme**, **Warnungen** und **Info**; wähle einen aus, um alle Details und einen kopierbaren Befehl zur Behebung zu sehen. **Sichere Korrekturen ausführen** in der Werkzeugleiste wendet die sicheren Ein-Klick-Reparaturen an (einen ausgefallenen PHP-FPM-Pool neu starten oder die übrig gebliebenen Einstellungen eines Dienstes entfernen), und **Erneut prüfen** führt die Diagnose erneut aus. Auf einem gesunden Rechner zeigt der Bereich **Keine Probleme gefunden**; kann der Daemon keine Diagnose ausführen, zeigt er **Diagnose nicht verfügbar** mit einer Schaltfläche **Erneut prüfen**.

<ThemedImage light="/images/doctor-light.webp" dark="/images/doctor-dark.webp" alt="Die Seite Diagnose in der Yerd-Desktop-App, eine PHP-Update-Warnung mit ihrem Befehl zur Behebung ausgewählt" />

Unter den Befunden listet **Systemberechtigungen** den Zustand auf Systemebene, jeweils mit einer Ein-Klick-Aktion hinter einer Abfrage des Betriebssystems (die GUI läuft nie als root):

- **Lokale CA vertrauenswürdig**: ob HTTPS-Sites im Systemspeicher vertrauenswürdig sind.
- **`.<tld>`-Resolver installiert**: ob das Betriebssystem `*.<tld>` an Yerds DNS leitet, wobei `<tld>` die TLD ist, auf der du deine Sites bereitstellst (standardmäßig `.test`).
- **Privilegierte Ports 80/443**: ob der Daemon die Standardports binden kann.

Wähle eine nicht erteilte Berechtigung aus, und **Beheben** führt die privilegierte Aktion aus; sobald Yerd sie erteilt hat, nimmt **Zurücksetzen** sie nach einer Bestätigung in der App und der Abfrage des Betriebssystems zurück. **Alle beheben** erscheint an der Überschrift Systemberechtigungen, wenn zwei oder mehr behoben werden müssen. Das Zurücksetzen des Resolvers stellt unter macOS deinen vorherigen wieder her; das Zurücksetzen der Ports gibt es nur unter macOS.

<ThemedImage light="/images/doctor-permissions-light.webp" dark="/images/doctor-permissions-dark.webp" alt="Diagnose mit zwei Problemen und zwei Warnungen, die Berechtigung für die lokale CA ausgewählt mit ihrer Schaltfläche Beheben" />

Den Rest der GUI beschreibt [Funktionen](./desktop-app#doctor).

### Wenn der Daemon nicht startet {#when-the-daemon-won-t-start}

Kann die App den Daemon nicht starten, zeigt sie ein Diagnose-Panel mit Hinweisen, die aus den eigenen Protokollen des Daemons abgeleitet sind, plus den letzten Zeilen des Selbstreparatur-Protokolls unter macOS (`yerd-gui-repair.log`, siehe [Der Daemon](./daemon#autostart)). Einen Fall erkennt sie gezielt: einen laufenden Daemon, dessen Konfigurationsschema neuer ist, als der Daemon-Build versteht (ein Upgrade, das nicht vollständig gegriffen hat). Das Panel benennt ihn ausdrücklich und schlägt vor, das Anmeldeobjekt des Daemons in den Einstellungen aus- und wieder einzuschalten, um eine Neuregistrierung zu erzwingen, oder übrig gebliebene alte Kopien von `Yerd.app` zu entfernen.

<ThemedImage light="/images/overview-start-failed-light.webp" dark="/images/overview-start-failed-dark.webp" alt="Die Übersicht nach einem fehlgeschlagenen Daemon-Start: der Hinweis, der Auszug aus dem Startprotokoll und Diagnosedaten kopieren" />

„Diagnosedaten kopieren“ in diesem Panel bündelt das Ende des Daemon-Protokolls, das Ende des Reparaturprotokolls und die erkannten Hinweise, sodass ein Fehlerbericht alles in einem einzigen Einfügen enthält.

## Über die Befehlszeile {#from-the-command-line}

::: tip Tipp
Füge einem der beiden Befehle `--json` hinzu, um maschinenlesbare Ausgabe zu erhalten. Auch die Exit-Codes zählen: `yerd doctor` endet bei jedem harten Fehler mit `1`, sonst mit `0`.
:::

### `yerd status` {#yerd-status}

Ein schreibgeschützter Schnappschuss, als ein Block dargestellt. Keine Flags außer dem globalen `--json`.

```sh
yerd status
```

Ein gesunder Rechner sieht ungefähr so aus:

```text
daemon    running (pid 4821, up 2h 13m, rss 6.2 MB)
version   2.0.2
tld       .test
http      80
https     443
dns       127.0.0.1:1053
ca        trusted: yes  (/Users/you/Library/Application Support/io.yerd.Yerd/ca/ca.cert.pem)
resolver  installed: yes
load      0.42 0.51 0.48
sites     3 parked, 1 linked, 2 secured

php
  8.5 (default)  running  pid 4830  /run/user/501/yerd/fpm-8.5.sock  rss 18.4 MB
  8.3            running  pid 4844  /run/user/501/yerd/fpm-8.3.sock  rss 17.1 MB
```

### Was jede Zeile bedeutet {#what-each-line-means}

| Zeile | Hinweise |
|---|---|
| `daemon` | PID, Laufzeit, RSS. Reverse-Proxy und DNS-Responder laufen im Daemon, daher deckt ein RSS-Wert alle drei ab. Fehlt, wenn er sich nicht lesen lässt (nicht Linux oder vorübergehender Fehler). |
| `version` | Die Version des laufenden Daemons. Zeigt `unbekannt` bei Daemons, die älter sind als die Versionsmeldung. |
| `tld` | Die ausgelieferte TLD, z. B. `.test`. |
| `http` / `https` | Der gebundene Port. Ein Ausweichen vom privilegierten Port zeigt `80 → 8080 (Ausweich-Port)`; eine aktive Umleitung unter macOS zeigt `80 → 8080 (umgeleitet)`. In beiden Fällen ist der angeforderte Port erreichbar. Konnte weder der privilegierte Port noch sein Ausweich-Port gebunden werden, lautet die Zeile stattdessen `liefert nicht aus - 8080 konnte nicht gebunden werden (führe yerd doctor aus)`: Der Daemon läuft, liefert aber keine Sites aus. Siehe `WebPortsUnbound` von `doctor`. |
| `ports` (Konflikt) | Erscheint nur, wenn ein Prozess, der **nicht zu Yerd gehört**, 80/443 belegt. Yerd bestätigt, dass die Umleitung tatsächlich *seinen* Proxy erreicht (über eine `Server: yerd`-Markierung), sodass ein fremder Webserver als Konflikt gemeldet und nicht für eine aktive Umleitung gehalten wird. Führe `yerd doctor` aus. |
| `dns` | Die Adresse, an die der eingebettete DNS-Responder gebunden ist, oder `löst nicht auf - Port 1053 konnte nicht gebunden werden (führe yerd doctor aus)`, wenn bereits etwas anderes diesen Port belegt. Das ist ein weicher Fehler: Der Daemon läuft weiter (Proxy, PHP-Pools, IPC), nur ohne Namensauflösung für `.test`. Siehe `DnsPortUnbound` von `doctor`. |
| `ca` | `vertraut: ja / nein / unbekannt` plus der Pfad des CA-Zertifikats. `unbekannt` heißt, die Prüfung konnte es nicht feststellen, und wird nicht als nicht vertrauenswürdig gewertet. |
| `resolver` | Ob der Resolver des Betriebssystems `*.<tld>` an Yerd leitet. Drei Zustände (`ja` / `nein` / `unbekannt`). |
| `load` | Durchschnittliche Last über 1/5/15 Minuten. Fehlt, wo nicht verfügbar. |
| `sites` | Anzahl geparkter, verknüpfter und gesicherter (HTTPS) Sites. |
| `php` | Eine Zeile pro installierter Version: Zustand (`läuft` / `gestoppt` / `fehlgeschlagen`), `pid` des FPM-Masters, Listen-Socket, RSS und `update→<patch>`, wenn ein neuerer Patch existiert. Der Standard ist mit `(Standard)` markiert. |

::: info Warum Ports „Ausweich-Port“ zeigen
Das Binden von 80 und 443 braucht eine Rechteerhöhung. Ohne sie weicht der Daemon auf `8080`/`8443` ohne Root-Rechte aus. Unter macOS installiert `sudo yerd elevate ports` eine launchd-Port-Weiterleitung, sodass 80/443 trotzdem den Listener ohne Root-Rechte erreichen; `status` zeigt `(umgeleitet)`, und `doctor` wertet das als erfüllt. Siehe [Rechteerhöhung und Berechtigungen](./elevation) und [HTTPS und Zertifikate](./https).
:::

### `yerd doctor` {#yerd-doctor}

Führt alle Prüfungen aus und gibt jeden Befund mit Schweregrad-Zeichen, Erklärung und, wo zutreffend, dem Befehl zur Behebung aus.

```sh
yerd doctor
```

```text
⚠ Local CA not trusted
    HTTPS sites will show certificate warnings until the CA is trusted.
    → sudo yerd elevate trust
✗ PHP-FPM pool failed
    The PHP 8.5 FPM pool is not running.
    → fixed automatically by `yerd doctor fix`, or restart with `yerd use 8.5`
```

Wenn nichts falsch ist:

```text
✓ All checks passed
    Daemon, ports, DNS, CA, and PHP look healthy.
```

#### Schweregrade {#severities}

| Zeichen | Schweregrad | Bedeutung |
|---|---|---|
| `✓` | `Ok` | Information oder gesund. Beeinflusst den Exit-Code nie. |
| `⚠` | `Warn` | Ein nicht fatales Problem, das sich zu beheben lohnt (z. B. CA nicht vertrauenswürdig). |
| `✗` | `Fail` | Stört das erwartete Verhalten (z. B. kein PHP, ein toter Pool). Jedes `Fail` führt zu Exit-Code `1`. |

#### Was doctor prüft {#what-doctor-checks}

| Code | Schweregrad | Bedeutung | Abhilfe |
|---|---|---|---|
| `DaemonDown` | `Fail` | Die CLI konnte den Daemon nicht über IPC erreichen. | `yerdd` |
| `WebPortsUnbound` | `Fail` | Weder die privilegierten Web-Ports noch ihr Ausweichpaar ohne Root-Rechte ließen sich binden (etwas anderes belegt beide): Der Daemon läuft, liefert aber keine Sites aus. Ersetzt `PortFallback`. | Gib die Ports frei oder ändere die Ausweich-Ports unter Einstellungen ▸ Anwendungsports und starte dann den Daemon neu |
| `PortFallback` | `Warn` | Ein privilegierter Port (unter 1024) ist auf einen Port ohne Root-Rechte ausgewichen und auf dem angeforderten Port nicht erreichbar. Unter macOS deckt das auch eine Yerd-Port-Weiterleitung ab (oder eine alte pf-Umleitung eines älteren Yerd), die installiert ist, Yerd aber nicht erreicht; meist belegt dann ein anderer Webserver 80/443. | `sudo yerd elevate ports` |
| `ForeignWebListener` | `Warn` | Ein Prozess, der **nicht zu Yerd gehört**, lauscht auf 80/443 (bestätigt über die `Server`-Markierung des Proxys, sodass Yerd nie für den Besetzer gehalten wird). Plattformübergreifend. Ersetzt `PortFallback` (außer eine Yerd-Port-Weiterleitung ist installiert): Eine Rechteerhöhung kann keinen Port binden, der jemand anderem gehört. | Stoppe den anderen Webserver, dann `sudo yerd elevate ports` |
| `PortRedirectStale` | `Warn` | macOS: Die installierte Port-Weiterleitung schickt 80/443 an Ports, auf denen Yerd nicht mehr lauscht, sodass `.test`-Sites auf diesem Mac scheitern, obwohl der Daemon läuft. | Starte den Daemon neu, wenn er kürzlich die Ports gewechselt hat, dann `sudo yerd elevate ports` (und `sudo yerd elevate lan`, wenn der LAN-Modus an ist) |
| `LanRedirectStale` | `Warn` | macOS, LAN-Modus an: Die LAN-Port-Weiterleitung schickt 80/443 an Ports, auf denen Yerd nicht mehr lauscht, sodass andere Geräte auf einem toten Port landen. | `sudo yerd elevate lan` |
| `LegacyPortRedirect` | `Warn` | macOS: Die Ports 80/443 laufen noch über die pf-Umleitung, die ein älteres Yerd installiert hat. Sie funktioniert vielleicht noch, aber OrbStack, Docker oder die Internetfreigabe können sie brechen, und sie verhindert, dass iCloud Privat-Relay funktioniert. | `sudo yerd elevate ports` (danach `sudo yerd elevate lan`, wenn der LAN-Modus an ist) |
| `DnsPortUnbound` | `Warn` | Der DNS-Port (`dns_port`) wird von einem anderen Prozess belegt. Der Daemon läuft weiter, nur ohne `*.test`-Auflösung. Unabhängig von den Web-Port-Prüfungen oben, erscheint also auch zusammen mit `WebPortsUnbound`. | Gib den Port frei oder ändere ihn unter Einstellungen ▸ Anwendungsports, dann neu starten. Führe `sudo yerd elevate resolver` erneut aus, wenn sich der Port geändert hat |
| `CaNotTrusted` | `Warn` | Die lokale CA ist nicht im Zertifikatsspeicher des Systems, daher zeigt HTTPS Warnungen. | `sudo yerd elevate trust` |
| `PhpCaNotTrusted` | `Warn` | Das CA-Bündel (`cacert.pem`) des mitgelieferten PHP fehlt oder ist veraltet, daher scheitert HTTPS aus PHP an `.test` mit cURL error 60. **Automatisch behebbar.** | `yerd doctor fix` (baut das Bündel neu; starte Yerd neu, wenn es bestehen bleibt) |
| `ResolverNotInstalled` | `Warn` | Der Resolver des Betriebssystems leitet `*.<tld>` nicht an Yerds DNS. | `sudo yerd elevate resolver` |
| `ResolverPointsElsewhere` | `Warn` | Ein Resolver für `*.<tld>` ist installiert, schickt Anfragen aber an eine andere Adresse als Yerds DNS (zum Beispiel ein Überbleibsel von Valet oder Herd auf Port 53). Wird statt `ResolverNotInstalled` gemeldet. | `sudo yerd elevate resolver` |
| `StaleResolver` | `Warn` | Ein Yerd-Resolver für eine TLD, die du nicht mehr nutzt, ist noch installiert, meist übrig geblieben von einer TLD-Änderung, die ihn nicht entfernen konnte. Ein Befund pro Datei, mit ihrem Pfad. | Der Befund nennt den genauen Befehl: `sudo rm <pfad>`, dazu ein Neuladen von systemd-resolved oder NetworkManager, wo die Datei es braucht. Bei NetworkManager entfernt er auch Yerds dnsmasq-Schalter, wenn keine Yerd-TLD ihn mehr braucht |
| `TldNotResolving` | `Warn` | Der Resolver deiner TLD zeigt auf Yerd, aber ein Testname darunter wird trotzdem nicht zu diesem Rechner aufgelöst. Den Resolver neu zu installieren hilft nicht: Unter macOS ist die Ursache meist eine zwischengespeicherte Antwort oder ein VPN oder DNS-Profil, unter Linux ein System-Resolver, der systemd-resolved (`/etc/resolv.conf` sollte `127.0.0.53` nennen) oder das dnsmasq von NetworkManager umgeht, oder ein VPN oder eine eigene DNS-Einstellung. | macOS: `sudo dscacheutil -flushcache; sudo killall -HUP mDNSResponder`. Linux: `cat /etc/resolv.conf` prüfen |
| `NoPhpInstalled` | `Fail` | Keine PHP-Versionen installiert. | `yerd install php <default>` |
| `DefaultPhpNotInstalled` | `Fail` | Die Standard-PHP-Version ist nicht installiert (andere schon). | `yerd install php <default>` |
| `FpmPoolFailed` | `Fail` | Ein überwachter FPM-Master ist abgestürzt. **Automatisch behebbar.** | `yerd doctor fix` oder `yerd use <version>` |
| `PhpUpdateAvailable` | `Ok` | Ein neuerer Patch existiert (nur Benachrichtigung; Yerd aktualisiert nie stillschweigend). | `yerd update php <version>` |
| `ResolverBackupSaved` | `Ok` | Die Installation des Resolvers hat eine bereits vorhandene `/etc/resolver/<tld>` ersetzt (z. B. ein Überbleibsel von Valet/Herd); eine Sicherung mit Zeitstempel wurde angelegt. `sudo yerd unelevate resolver` stellt sie automatisch wieder her. | _(keine)_ |
| `NoSites` | `Ok` | Noch keine Sites konfiguriert. | `yerd park <dir>` oder `yerd link <name> <dir>` |
| `DomainShadowed` | `Warn` | Zwei Sites beanspruchen dieselbe Domain, daher wurde eine aus dem Routing genommen. Welche Site gewinnt, kann von der Reihenfolge beim Einlesen der Verzeichnisse abhängen und sich daher bei einem Neustart ändern (meist die Folge einer von Hand bearbeiteten Konfiguration). | Mache die Domains jeder Site mit `yerd domain remove` oder `yerd domain primary` eindeutig |
| `ServiceOverrideInvalid` | `Warn` | Eine Zeile in der von Hand bearbeiteten Datei `conf.d/50-local.<ext>` eines Dienstes nennt eine Direktive, die Yerd selbst verwaltet, oder ist gar keine Direktive. Ein Befund pro fehlerhafter Zeile, mit Datei und Zeilennummer. | Bearbeite die Datei (Yerd schreibt sie nie um), dann `yerd service restart <SVC>` |
| `StaleServiceEntry` | `Warn` | Ein Dienst hat keine installierte Version, aber Yerd behält noch seine Einstellungen, meist übrig von einer Deinstallation in einer älteren Yerd-Version, daher lehnt „Dienst hinzufügen“ ihn ab. **Automatisch behebbar**; die Daten bleiben erhalten. | `yerd doctor fix` |
| `OutboundProxyUnreachable` | `Warn` | Der ausgehende Proxy, den Yerd nutzt (manuell oder erkannt), hat keine TCP-Verbindung angenommen, daher scheitern Downloads und Update-Prüfungen. Die Meldung nennt den Proxy (Passwort geschwärzt) und seine Herkunft. | `yerd network proxy test`, dann den Proxy korrigieren oder `yerd network proxy off` ausführen |
| `OutboundProxyPacUnsupported` | `Warn` | Der Modus System hat ein PAC-Skript oder WPAD und keinen festen Proxy gefunden. Yerd kann PAC nicht auswerten und verbindet sich daher direkt. Siehe [Ausgehender Proxy](./corporate-networks). | Lege den Proxy manuell fest oder betreibe einen lokalen PAC-fähigen Proxy wie px: `yerd network proxy set http://127.0.0.1:3128` |
| `AllGood` | `Ok` | Sonst ist nichts falsch. | _(keine)_ |

::: tip Keine Fehlalarme
Mehrere Prüfungen kennen drei Zustände. CA-Vertrauen und Resolver-Installation werden nur gemeldet, wenn der Daemon sicher ist, dass sie fehlen; ein Ergebnis `unbekannt` bleibt still. Ebenso unterdrückt `NoPhpInstalled` die Meldung `DefaultPhpNotInstalled`, eine aktive Port-Umleitung unter macOS unterdrückt `PortFallback`, und ein `ForeignWebListener`-Konflikt unterdrückt ebenfalls `PortFallback` (die Warnung zum fremden Prozess ist der zutreffende, handlungsrelevante Befund: Eine Rechteerhöhung hilft nicht, solange ein anderer Prozess den Port besitzt).
:::

### `yerd doctor fix` {#yerd-doctor-fix}

Führt die sicheren, nicht privilegierten Reparaturen aus, diagnostiziert dann erneut und listet auf, was noch dich braucht.

```sh
yerd doctor fix
```

```text
applied fixes:
  ✓ restarted PHP 8.5 FPM pool

still needs attention:
  ⚠ Local CA not trusted
      → sudo yerd elevate trust
```

Wenn nichts automatisch behebbar war:

```text
no automatic fixes were applicable
```

#### Automatische Korrekturen sind nur sichere Korrekturen {#auto-fixes-are-safe-only}

`doctor fix` wendet von sich aus nur schnelle, idempotente, nicht privilegierte Reparaturen an: **einen ausgefallenen PHP-FPM-Pool neu starten**, **das CA-Bündel des mitgelieferten PHP** (`cacert.pem`) **neu bauen**, wenn es fehlt oder veraltet ist, und **die übrig gebliebenen Einstellungen eines Dienstes entfernen** (seine Daten bleiben erhalten). Alles Privilegierte oder Folgenreiche bleibt dir überlassen und erscheint unter „braucht noch Aufmerksamkeit“ mit dem genauen Befehl:

- Der CA vertrauen (`sudo yerd elevate trust`)
- Den DNS-Resolver installieren (`sudo yerd elevate resolver`)
- Die Port-Capability bzw. -Umleitung gewähren (`sudo yerd elevate ports`)
- PHP installieren oder aktualisieren (`yerd install php …`, `yerd update php …`)

::: warning Warnung
`yerd doctor fix` führt `sudo` nicht für dich aus. Privilegierte Korrekturen erfordern immer, dass du den vorgeschlagenen Befehl `sudo yerd elevate …` selbst ausführst. Siehe [Rechteerhöhung und Berechtigungen](./elevation).
:::

#### Wie fix funktioniert {#how-fix-works}

```text
1. daemon builds a StatusReport
2. plan_auto_fixes(report)  ->  failed FPM pools become RestartFpm; a stale PHP CA bundle becomes RebuildPhpCaBundle; a stale service entry becomes ClearStaleServiceEntry
3. daemon performs each restart, recording success/failure  ->  "applied fixes"
4. daemon re-builds a fresh StatusReport and re-diagnoses
5. remaining Warn/Fail findings  ->  "still needs attention"
```

Schritt 4 diagnostiziert anhand des Zustands nach der Korrektur erneut, daher taucht ein erfolgreich neu gestarteter Pool nicht wieder auf; ein fehlgeschlagener Neustart zeigt `✗` unter „angewendete Korrekturen“, und der Befund bleibt bestehen. Der Exit-Code richtet sich nach diesem Rest: `1` nur, wenn noch ein `Fail` besteht.

### Alles zusammen {#putting-it-together}

Ein typischer Ablauf zur Fehlersuche:

```sh
yerd status          # what's the daemon doing now?
yerd doctor          # what's wrong and how do I fix it?
yerd doctor fix      # repair the safe stuff
sudo yerd elevate trust   # run any privileged command doctor surfaced
yerd doctor          # confirm everything is green
```

## Siehe auch {#related}

- [Der Daemon](./daemon): was `yerdd` überwacht und wie `status` zusammengestellt wird.
- [Rechteerhöhung und Berechtigungen](./elevation): die privilegierten Korrekturen, die doctor vorschlägt.
- [PHP-Versionen](./php-versions): Installation, Standardversion und FPM-Pools.
- [HTTPS und Zertifikate](./https) und [DNS und .test-Domains](./dns): die Prüfungen für CA-Vertrauen und Resolver.
- [CLI-Referenz](../reference/cli/): jeder Befehl und jedes Flag.
- Die Diagnoselogik findest du im [Crate yerd-doctor](/developer/crates/yerd-doctor) und in seinem [Quellcode auf GitHub](https://github.com/forjedio/yerd).
