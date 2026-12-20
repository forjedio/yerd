# DNS und .test-Domains {#dns-test-domains}

Öffnest du `http://blog.test`, muss irgendetwas diesen Namen in eine Adresse übersetzen, auf der dein Rechner lauscht. Yerd erledigt das mit einem kleinen eingebetteten DNS-Resolver, der für eine TLD antwortet (standardmäßig `.test`), plus einer einmaligen Änderung, die dein Betriebssystem auf ihn verweist.

## Kurz gesagt {#the-short-version}

- Der Daemon `yerdd` betreibt einen eingebetteten DNS-Server. Er beantwortet `*.test` mit `127.0.0.1` (`A`) und `::1` (`AAAA`).
- Du sagst deinem Betriebssystem einmal, dass es `.test`-Anfragen dorthin schicken soll: `sudo yerd elevate resolver`.
- Danach läuft alles automatisch. Parke oder verknüpfe ein Projekt, und `<name>.test` löst auf Loopback auf, wo Yerds Reverse-Proxy wartet.

```mermaid
flowchart TD
    B1["Browser"] -->|"blog.test?"| OS["Resolver des Betriebssystems<br/>(.test an Yerd geleitet)"]
    OS --> DNS["eingebetteter DNS von yerdd"]
    DNS -->|antwortet| IP["A 127.0.0.1 / AAAA ::1"]
    B2["Browser"] -->|HTTP/HTTPS| Proxy["Reverse-Proxy von yerdd auf 127.0.0.1"]
```

::: tip Warum `.test`?
`.test` ist reserviert (RFC 6761) und kann im öffentlichen Internet nie existieren, daher kann das Umleiten auf deinen Rechner keine echte Site verdecken. Die TLD ist konfigurierbar; siehe [Konfigurationsreferenz](../reference/configuration).
:::

## Der eingebettete Resolver {#the-embedded-resolver}

Der Resolver steckt im Crate `yerd-dns` und baut auf `hickory-dns` auf. Er ist für genau eine Zone (deine TLD) autoritativ und für nichts sonst: Er leitet nie weiter, speichert nichts zwischen und greift nie aufs Netzwerk zu.

| Anfrage | Antwort auf der Leitung |
|---|---|
| `app.test`, `A` | `NOERROR`, `A 127.0.0.1` |
| `app.test`, `AAAA` | `NOERROR`, `AAAA ::1` |
| `app.test`, jeder andere qtype (MX, TXT, …) | `NOERROR`, leere Antwort |
| `test` (blanker TLD-Apex) | `NOERROR`, leere Antwort |
| fehlerhaftes Label in der Zone (`.test`, `app..test`) | autoritatives `NXDOMAIN` |
| außerhalb der Zone (`app.com`, `testify`) | `REFUSED`, `AA`-Bit gelöscht |

Gut zu wissen:

- Jede Subdomain-Tiefe wird aufgelöst. `a.b.c.app.test` zeigt genau wie `app.test` auf Loopback, und der Abgleich ignoriert Groß- und Kleinschreibung. Dass ein Name auf Loopback auflöst, heißt aber nicht, dass eine Site darauf antwortet: Das Routing ist Aufgabe des Reverse-Proxys, und seit v2 antwortet eine Site nur auf die für sie registrierten Domains. Ein Name, der im DNS auflöst, kann am Proxy also weiterhin 404 liefern, bis du ihn mit `yerd domain add` zuordnest.
- Einträge haben eine TTL von 60 Sekunden (`ANSWER_TTL_SECS`), damit Resolver nicht an veralteten Antworten festhalten, wenn sich deine Einrichtung ändert.
- Anfragen außerhalb der Zone liefern `REFUSED` mit gelöschtem `AA`-Bit. Leitet dein Betriebssystem jemals eine Nicht-`.test`-Anfrage fälschlich hierher, sagt ihm das gelöschte Bit, woanders zu fragen, statt einer falschen Antwort zu vertrauen.
- In der Authority-Sektion von `NXDOMAIN`/`NODATA`-Antworten wird kein `SOA` ausgegeben.

::: info Bewusst schreibgeschützt
Der DNS-Server kennt keine Logik zu deinen Sites. Er sagt für die ganze Zone „das ist Loopback“; das Routing zum richtigen Projekt und zur richtigen PHP-Version passiert später im Reverse-Proxy. Siehe [Sites](./sites) und [Der Daemon](./daemon).
:::

### Wie der Daemon ihn bindet {#how-the-daemon-binds-it}

Der Daemon bindet den Resolver auf `127.0.0.1` an [`dns_port`](../reference/configuration) aus `yerd.toml`. Standard ist **1053** (`DEFAULT_DNS_PORT`): nicht das von mDNS umkämpfte `5353` und nicht das privilegierte `53`, damit der nicht privilegierte Daemon ihn binden kann.

UDP und TCP binden beide an dieselbe Adresse. Setzt du `dns_port = 0`, wählt der Kernel einen ephemeren Port und versucht es erneut, bis UDP und TCP übereinstimmen. Ein fester Port ist trotzdem besser, denn die Resolver-Konfiguration, die dein Betriebssystem speichert, enthält fest `127.0.0.1:<port>`, und ein stabiler Port hält diese Datei über Neustarts hinweg gültig.

::: warning Halte den Port stabil
Ändert sich `dns_port` (oder hast du `0` verwendet), zeigt die von `yerd elevate resolver` geschriebene Konfiguration womöglich auf einen Port, auf dem niemand lauscht. `yerd doctor` erkennt das, indem es die Konfiguration mit der aktuellen DNS-Adresse des Daemons vergleicht. Starte Yerd neu, damit es den konfigurierten Port bindet, und führe dann `sudo yerd elevate resolver` erneut aus.
:::

::: warning Ein fehlgeschlagener Bind ist nicht fatal
Belegt bereits ein anderer Prozess `dns_port`, bricht der Daemon **nicht** ab: Er startet eingeschränkt, ohne `*.test`-Auflösung, während Reverse-Proxy, PHP-Pools und IPC-Server ganz normal weiterarbeiten. `yerd status` zeigt statt der gebundenen Adresse `dns       löst nicht auf - Port <port> konnte nicht gebunden werden (führe yerd doctor aus)`, und `yerd doctor` meldet eine `DnsPortUnbound`-Warnung. Gib den Port frei oder ändere `dns_port` unter Einstellungen ▸ Anwendungsports und starte dann den Daemon neu. Siehe [Diagnose](./diagnostics).
:::

## Das Betriebssystem auf Yerd verweisen {#pointing-the-os-at-yerd}

Den Resolver des Betriebssystems zu konfigurieren erfordert Root-Rechte, daher erledigt das prüfbare Programm `yerd-helper` das einmalig:

```sh
sudo yerd elevate resolver
```

Das ist ein Teil der einmaligen Einrichtung. Der vollständige Befehl erledigt auch das CA-Vertrauen und die Port-Berechtigung:

```sh
sudo yerd elevate            # trust + resolver + ports, in one go
```

Im Alltag brauchst du danach nie wieder Root-Rechte. Zum Rückgängigmachen:

```sh
sudo yerd unelevate resolver
```

Unter macOS ist das Rückgängigmachen eine **Wiederherstellung**: Wurde beim Übernehmen durch Yerd ein vorheriger Resolver gesichert (siehe unten), setzt `unelevate resolver` ihn zurück und löscht die gespeicherten Sicherungen; ohne Sicherung entfernt es Yerds Datei. Unter Linux entfernt es die Snippets der TLD aus beiden Backends (das Drop-in für systemd-resolved und die dnsmasq-Regel von NetworkManager) und auch den gemeinsamen NetworkManager-Schalter `yerd-dnsmasq.conf`, außer eine andere Yerd-TLD hat noch eine Regel in `dnsmasq.d`.

Installieren und Deinstallieren sind idempotent: Eine bereits korrekte Konfiguration erneut zu installieren ändert nichts (und schreibt keine Sicherung), und etwas nicht Vorhandenes zu deinstallieren endet still mit Erfolg.

Das Berechtigungsmodell beschreibt [Rechteerhöhung und Berechtigungen](./elevation), jedes Flag findest du in der [CLI-Referenz](../reference/cli/).

### Mechanismus je Plattform {#per-platform-mechanism}

| Plattform | Mechanismus | Geschriebene Datei | Neu laden |
|---|---|---|---|
| **macOS** | `resolver(5)`-Datei pro TLD | `/etc/resolver/<tld>` | Nicht nötig (wird bei der nächsten Anfrage gelesen) |
| **Linux** (systemd-resolved) | Drop-in-Konfiguration | `/etc/systemd/resolved.conf.d/yerd-<tld>.conf` | `systemctl reload-or-restart systemd-resolved` |
| **Linux** (NetworkManager) | dnsmasq-Plugin und Route pro Domain | `/etc/NetworkManager/conf.d/yerd-dnsmasq.conf`, `/etc/NetworkManager/dnsmasq.d/yerd-<tld>.conf` | `nmcli general reload conf,dns-full` |
| **Linux** (anderer Resolver) | abgelehnt | – | – |
| **Windows** | NRPT-Regel | – | *geplant* |

#### macOS {#macos}

Yerd schreibt eine nach der TLD benannte Datei (z. B. `/etc/resolver/test`) mit einem Markierungskommentar und zwei Direktiven:

```text
# Managed by Yerd.
nameserver 127.0.0.1
port 1053
```

Yerd betrachtet eine Datei hier als seine eigene, wenn sie diese Markierung trägt oder, bei Dateien aus der Zeit vor der Markierung, wenn sie auf Yerds DNS-Adresse zeigt.

macOS liest sie bei der nächsten Anfrage, es muss also nichts neu geladen werden.

Existiert dort bereits eine Datei (ein Überbleibsel von Valet oder Herd), die nicht auf Yerd zeigt, sichert der Helper sie vor dem Überschreiben. Eine Datei eines älteren Yerd (eine mit der Markierung) wird einfach überschrieben und daher später nie wiederhergestellt. Sicherungen landen in `/Library/Application Support/io.yerd.Yerd/resolver-backups/` als `<tld>-<unix-seconds>.conf`, und `yerd doctor` meldet die neueste. Eine bereits korrekte Datei bleibt unangetastet.

`sudo yerd unelevate resolver` kehrt das um: Es stellt die neueste Sicherung über `/etc/resolver/<tld>` wieder her und löscht dann die gespeicherten Sicherungen. Die Wiederherstellung ist abgesichert: Der Helper schreibt nur eine Sicherung zurück, die root gehört, kein Symlink ist und sich als gültige Resolver-Datei parsen lässt. Eine manipulierte oder unbrauchbare Sicherung wird also übersprungen und die Datei einfach entfernt.

::: tip Die `port`-Zeile ist tragend
Ein blankes `nameserver 127.0.0.1` (was Valet/Herd hinterlassen) nutzt standardmäßig Port `53`, auf dem nichts von Yerd lauscht. Die `is_installed`-Prüfung verlangt, dass Nameserver und Port zum laufenden Daemon passen, daher gilt eine veraltete Datei als „nicht installiert“ und wird bei der nächsten Rechteerhöhung neu geschrieben.
:::

#### Linux: Drop-in für systemd-resolved {#linux-systemd-resolved-drop-in}

Auf Systemen mit systemd-resolved schreibt Yerd `/etc/systemd/resolved.conf.d/yerd-<tld>.conf`:

```ini
[Resolve]
DNS=127.0.0.1:1053
Domains=~test
```

Das Präfix `~` ist systemds Markierung für reines Routing: Dieser Server wird nur für Namen unter `test` genutzt, ohne Yerd zum globalen Resolver zu machen. Danach führt der Helper aus:

```sh
systemctl reload-or-restart systemd-resolved
```

Die Erkennung ist zurückhaltend. Yerd betrachtet systemd-resolved nur dann als zuständig, wenn `/run/systemd/resolve` existiert oder `/etc/resolv.conf` in den ersten Zeilen die Markierung `systemd-resolved` enthält.

Eine Route gilt nur dann als installiert, wenn das aktive Backend die TLD an Yerds DNS-Adresse und -Port schickt. Solange Yerds NetworkManager-Schalter aktiv ist, entscheidet dessen dnsmasq-Regel; sonst entscheidet das Drop-in für systemd-resolved, sodass eine übrig gebliebene Datei des inaktiven Backends nie zählt. Ohne Drop-in akzeptiert Yerd auch eine Datei `/etc/systemd/dns-delegate.d/yerd-<tld>.dns-delegate`, die die Systemkonfiguration bereitstellt (siehe [Deklarative Systeme](./elevation#declarative-systems-nixos)). Yerd schreibt oder entfernt diese Datei nie.

#### Linux: NetworkManager mit dnsmasq {#linux-networkmanager-with-dnsmasq}

Fehlt resolved und wird NetworkManager erkannt, schreibt Yerd eine Überschreibung `[main] dns=dnsmasq` und eine eng gefasste Regel wie `server=/test/127.0.0.1#1053`. Die Programme `dnsmasq` und `nmcli` müssen bereits installiert sein; Yerd installiert keine Systempakete. Nach dem reinen DNS-Neuladen fragt Yerd bis zu fünf Sekunden lang ab, bis der lokale Resolver von NetworkManager eine `.test`-Testanfrage beantwortet, während normales DNS und VPN-Upstream-DNS weiterhin über NetworkManager laufen.

Scheitert das Neuladen, stellt der Helper beide vorherigen Snippets wieder her und versucht, die vorherige Konfiguration neu zu laden. Das Zurücknehmen der Rechteerhöhung entfernt die Regel der TLD in `dnsmasq.d`. Der gemeinsame Schalter `[main] dns=dnsmasq` bleibt, solange eine andere Yerd-TLD dort noch eine Regel hat, und verschwindet mit der letzten, wodurch der vorherige DNS-Modus von NetworkManager wiederhergestellt wird. Andere Resolver-Manager bleiben nicht unterstützt; Yerd bearbeitet `/etc/resolv.conf` nie direkt, weil die Datei häufig neu erzeugt wird.

#### Windows: NRPT (geplant) {#windows-nrpt-planned}

Windows steht auf der [Roadmap](./services). Der Plan leitet `.test` über die Name Resolution Policy Table (NRPT), den nativen Mechanismus von Windows pro Suffix, zusammen mit IPC über Named Pipes und dem Zertifikatsspeicher des Systems. Das ist heute nicht umgesetzt; auf nicht unterstützten Plattformen liefern die Resolver-Operationen einen `Unsupported`-Fehler.

## Die TLD ändern {#changing-the-tld}

Yerd stellt standardmäßig `.test` bereit. Du kannst zu einer anderen TLD mit nur einem Label wechseln, etwa `.yerd`, und zwar unter **Einstellungen ▸ Domain-Endung** in der Desktop-App oder im Terminal:

```sh
sudo yerd tld set yerd    # serve sites on *.yerd
sudo yerd tld reset       # back to *.test
```

Eine Änderung braucht Root-Rechte, weil sie den Resolver des Betriebssystems austauscht. Yerd installiert den Resolver für die neue TLD, entfernt den für die alte, speichert dann die neue TLD und startet den Daemon damit neu. Schlägt ein Schritt fehl oder brichst du die Passwortabfrage ab, nimmt Yerd die vorherigen Schritte zurück und bleibt bei der alten TLD. Lässt sich das Zurücknehmen oder der Neustart nicht bestätigen, endet `yerd tld set` mit Code `74`; führe `yerd doctor` aus, um zu sehen, was zu beheben ist. Es läuft immer nur eine Änderung gleichzeitig: Ein zweites `yerd tld set`, das in der Zwischenzeit aus der App oder einem Terminal gestartet wird, wird abgelehnt. Strg-C oder das Schließen des Terminals bricht eine Änderung nicht mittendrin ab; Yerd schließt sie zuerst ab oder nimmt sie zurück. Um von `.test` wegzuwechseln, muss dessen Resolver bereits eingerichtet sein (`sudo yerd elevate resolver`); das Zurücksetzen auf `.test` funktioniert immer.

Yerd lehnt ab:

- öffentliche TLDs, also jede ICANN-TLD wie `com`, `dev` oder `app`, weil das Umleiten auf deinen Rechner echte Sites verdecken würde;
- `local`, `localhost`, `onion` und `invalid`, die Netzwerke, Tor und Browser gesondert behandeln;
- Namen, die wie eine Zahl aussehen, etwa `123` oder `0x1f`, weil Browser einen Host, der auf eine solche endet, als IP-Adresse lesen;
- `xn--`-Labels (Punycode), die Browser ablehnen, außer sie lassen sich als gültige internationalisierte Namen dekodieren;
- Namen mit mehr als einem Label (`dev.test`) oder mit Zeichen, die in einem DNS-Label ungültig sind.

::: warning Das Ändern der TLD kann unerwartete Probleme verursachen
Yerd zieht seine eigenen Namen um: Sites, Proxys und Tunnel antworten unter der neuen TLD, und HTTPS-Zertifikate werden bei Bedarf für die neuen Namen ausgestellt. Außerhalb von Yerd wird nichts angepasst. Projekt-URLs wie `APP_URL` in `.env` oder die `siteurl` von WordPress, Lesezeichen im Browser und andere Geräte, die du für den Zugriff auf Yerd eingerichtet hast, behalten die alte TLD, bis du sie änderst.
:::

Nach einer Änderung prüft `yerd doctor`, ob ein Name unter der neuen TLD zu Yerd auflöst, und meldet jeden Yerd-Resolver, der für eine alte TLD übrig geblieben ist, egal auf welche Adresse er zeigt, zusammen mit dem Befehl, der ihn entfernt. `sudo yerd uninstall` entfernt diese ebenfalls.

## Prüfen, ob es funktioniert {#verifying-it-works}

`yerd status` zeigt die DNS-Adresse, die der Daemon gebunden hat, und ob das Betriebssystem darauf zeigt:

```sh
yerd status
# …
# dns       127.0.0.1:1053
```

Wenn die Auflösung nicht mehr funktioniert, meldet `yerd doctor` das und nennt die Lösung (meist `sudo yerd elevate resolver`):

```sh
yerd doctor
yerd doctor fix     # auto-repairs the safe ones
```

Du kannst den Resolver auch direkt abfragen. Er ist für die ganze Zone autoritativ, daher liefert jeder `.test`-Name Loopback:

```sh
# Ask Yerd's resolver on its port:
dig @127.0.0.1 -p 1053 anything.test A
#   anything.test.   60   IN   A   127.0.0.1

dig @127.0.0.1 -p 1053 anything.test AAAA
#   anything.test.   60   IN   AAAA   ::1
```

Um zu bestätigen, dass das Betriebssystem `.test` weiterleitet (nicht nur Yerds Port): Unter macOS liefert `dscacheutil -q host -a name app.test` die Adresse `127.0.0.1`; unter Linux mit systemd-resolved zeigt `resolvectl query app.test` die Antwort von `127.0.0.1:1053`.

## Siehe auch {#related}

- [HTTPS und Zertifikate](./https): der lokalen CA vertrauen, damit `.test`-Sites grün werden
- [Sites](./sites): Projekte unter `.test`-Namen parken und verknüpfen
- [Localhost-Zugriff](./localhost-access): Sites erreichen, wenn `.test` nicht geroutet werden kann
- [Rechteerhöhung und Berechtigungen](./elevation): das einmalige `sudo` und was es berührt
- [Der Daemon](./daemon): wie `yerdd` den Resolver bindet und überwacht
- [Konfigurationsreferenz](../reference/configuration): `dns_port` und die TLD
- Technische Details für Entwickler: [yerd-dns](/developer/crates/yerd-dns) und [yerd-platform](/developer/crates/yerd-platform)

Quellcode: [github.com/forjedio/yerd](https://github.com/forjedio/yerd).
