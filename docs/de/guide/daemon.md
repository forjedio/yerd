# Der Daemon {#the-daemon}

`yerdd` ist ein nicht privilegierter Hintergrundprozess pro Benutzer, dem alles gehört, was Yerd zur Laufzeit tut: der Reverse-Proxy, der `.test`-Anfragen beantwortet, der eingebettete DNS-Responder für `*.test` und die überwachten PHP-FPM-Pools. Die CLI `yerd` und die Desktop-App sind schlanke Clients, die über einen lokalen Socket mit ihm sprechen; sie bilden seine Logik nie nach.

::: info Eine einzige Quelle der Wahrheit
Der Daemon besitzt die Konfiguration und die aktive Routing-Tabelle. Führst du `yerd link` oder `yerd secure` aus, sendet die CLI eine Anfrage, der Daemon validiert sie, speichert sie in `yerd.toml` und tauscht seinen Router im Speicher aus. CLI und GUI können sich daher nicht widersprechen. Siehe [Sites](./sites) und das [IPC-Protokoll](/developer/ipc-protocol).
:::

Die interne Architektur (Verdrahtung der Tasks, Shutdown-Kanal, Reihenfolge der Locks) beschreibt [Interna von yerdd](/developer/binaries/yerdd).

## Was dem Daemon gehört {#what-the-daemon-owns}

`yerdd serve` startet und überwacht:

| Teilsystem | Was es tut |
|---|---|
| Reverse-Proxy | Ein Proxy aus `hyper` + `tokio-rustls` auf den HTTP/HTTPS-Ports, der jeden `.test`-Host zu seiner Site und seinem PHP-Pool leitet. Siehe [HTTPS und Zertifikate](./https). |
| DNS-Responder | Ein Resolver nur auf Loopback, der `*.test` beantwortet. Siehe [DNS und .test-Domains](./dns). |
| PHP-FPM-Pools | Ein überwachter Pool pro installierter PHP-Version, bei Bedarf gestartet. Siehe [PHP-Versionen](./php-versions). |
| IPC-Server | Ein Unix-Socket-Listener für CLI und Desktop-App. Siehe [die Desktop-App](./desktop-app). |
| Update-Prüfung | Sucht alle 12 Stunden nach neueren PHP-Patch-Releases (und im selben Takt nach neueren Node-Patches, solange ein Node-Release installiert ist) und etwa alle 4 Stunden nach neueren Yerd-Releases (sofort, wenn der Stand beim Start der Desktop-App veraltet ist). Nur Benachrichtigungen: Sie installiert nie etwas. |
| Lokale CA | Lädt (oder erzeugt beim ersten Start) die lokale Zertifizierungsstelle, mit der Zertifikate pro Site ausgestellt werden. |

All das läuft als du, nie als root. Die einzigen Operationen, die Rechte brauchen (der CA vertrauen, den System-Resolver konfigurieren, die Port-Capability gewähren), erledigt einmalig ein separater, geprüfter Helper. Siehe [Rechteerhöhung und Berechtigungen](./elevation).

## Den Daemon ausführen {#running-the-daemon}

Es gibt einen Befehl: `serve`, der im Vordergrund läuft.

```sh
yerdd serve
```

Zwei Flags:

| Flag | Wirkung |
|---|---|
| `-v`, `--verbose` | Erhöht die Ausführlichkeit. `-v` ist Debug, `-vv` ist Trace. Wiederholbar. |
| `-c`, `--config <PATH>` | Nutzt eine Konfigurationsdatei unter einem eigenen Pfad statt der Standard-`yerd.toml`. |

```sh
# Debug logging and a custom config
yerdd serve -v --config ~/my-yerd.toml
```

`yerdd` ohne Unterbefehl entspricht `yerdd serve` mit Standardwerten.

::: tip Meist startest du yerdd nicht von Hand
Bei einer typischen Installation lässt du die App (oder den Dienstmanager deines Betriebssystems) ihn am Laufen halten (siehe unten). Die blanke Form `yerdd serve &` ist praktisch für einen Lauf aus dem Quellcode und zum Debuggen; dabei bindet er `8080`/`8443`.
:::

### Die CLI startet ihn nicht automatisch {#the-cli-does-not-auto-start-it}

Die CLI `yerd` ist ein reiner Client. Läuft der Daemon nicht, scheitern Befehle sofort, statt ihn stillschweigend zu starten:

```text
daemon not running - start `yerdd`
```

Starte `yerdd` (über deinen Dienstmanager oder `yerdd serve &`), bevor du die CLI nutzt. Auch `yerd doctor` meldet einen gestoppten Daemon. Siehe [Diagnose](./diagnostics).

## Autostart {#autostart}

Wie der Autostart eingerichtet wird, hängt von deiner Plattform ab und davon, ob du die Desktop-App oder die [Headless-Installation](./headless) installiert hast. Die folgenden Abschnitte beschreiben die Desktop-App; eine Headless-Installation registriert den Daemon selbst mit `yerd daemon install` (siehe [Headless-Installationen](#headless-installs)).

::: tip Der Start des Daemons aus der App ist zeitlich begrenzt
Startet die Desktop-App den Daemon (bei der Anmeldung oder über die Start-Schaltfläche im Tray), begrenzt sie den zugrunde liegenden Dienstaufruf auf 15 Sekunden. Ein hängender `launchctl`- oder `systemctl`-Aufruf kann die App nicht unbegrenzt blockieren; danach meldet die App eine Zeitüberschreitung, statt sich ewig zu drehen.
:::

### Linux: systemd-Benutzerdienst {#linux-systemd-user-service}

Yerd nutzt eine systemd-`--user`-Unit namens `yerd`. Die App schreibt sie nach `~/.config/systemd/user/yerd.service`, wenn du den Daemon startest oder „Yerd-Daemon bei der Anmeldung starten“ aktivierst; du installierst sie nicht von Hand. Sie sieht so aus:

```ini
[Unit]
Description=Yerd local PHP development daemon

[Service]
Type=simple
ExecStart=/usr/bin/yerdd serve
Restart=on-failure

[Install]
WantedBy=default.target
```

Aktiviere und starte sie als dein Benutzer (nie mit `sudo`):

```sh
systemctl --user daemon-reload      # only for a freshly-dropped unit
systemctl --user enable --now yerd
```

`Restart=on-failure` holt den Daemon nach einem Absturz zurück, aber nicht nach einem sauberen Beenden (z. B. einem bewussten Stopp).

::: tip Weiterlaufen nach dem Abmelden
Ein Benutzerdienst stoppt, wenn deine letzte Sitzung endet, außer Lingering ist aktiviert:

```sh
loginctl enable-linger "$USER"
```
:::

::: info 80/443 ohne Rechte binden
Bei einer Installation über ein Linux-Paket (das Post-Install-Skript des `.deb` oder das `.install`-Scriptlet des Arch-Pakets) gewährt dieser Schritt `yerdd` die Capability `cap_net_bind_service`, sodass der nicht privilegierte Daemon 80/443 binden kann, und setzt sie bei jedem Upgrade erneut (der Paketmanager ersetzt das Programm und löscht damit die Datei-Capabilities). Ohne die Capability weicht der Daemon auf `8080`/`8443` aus, und `yerd doctor` sagt dir Bescheid. Siehe [Rechteerhöhung und Berechtigungen](./elevation).
:::

#### Eine Unit aus der Systemkonfiguration {#a-unit-from-the-system-configuration}

Wenn `/etc/systemd/user/yerd.service` existiert (von einem Administrator oder einem deklarativen System wie NixOS bereitgestellt), nutzt Yerd diese Unit. Die App schreibt keine eigene, weil eine Unit in `~/.config/systemd/user` sie überdecken würde. Wenn du den Daemon aus der App startest oder `yerd daemon install` ausführst, entfernt Yerd außerdem eine Unit, die es früher dort geschrieben hat, behält aber eine, die du geändert hast.

Eine Unit, die du geändert hast, überdeckt die System-Unit weiterhin, sodass systemd `/etc/systemd/user/yerd.service` nicht ausführt. Die App verwaltet deine Unit nicht: Ihre Einstellung **Yerd-Daemon bei der Anmeldung starten** bleibt schreibgeschützt, und du aktivierst oder deaktivierst die Unit mit `systemctl --user`. Um die System-Unit zu nutzen, entferne oder verschiebe `~/.config/systemd/user/yerd.service`, lade dann systemd neu und starte den Daemon neu:

```sh
systemctl --user daemon-reload
systemctl --user restart yerd
```

Solange systemd die System-Unit ausführt, entscheidet die Systemkonfiguration, ob der Daemon bei der Anmeldung startet (unter NixOS über `wantedBy`), daher ist die App-Einstellung **Yerd-Daemon bei der Anmeldung starten** schreibgeschützt. `yerd daemon install` verhält sich anders: Es führt `systemctl --user enable --now yerd` aus. Verknüpft der `[Install]`-Abschnitt der Unit sie mit einem Anmelde-Target (zum Beispiel `WantedBy=default.target` oder `RequiredBy=` mit einem solchen Target), startet der Daemon dadurch bei der Anmeldung deines Benutzers. Hat die Unit keine solche Zeile (NixOS-Units haben keinen `[Install]`-Abschnitt), startet der Befehl den Daemon nur.

Wird jede Yerd-Version in ein neues Verzeichnis installiert, setze in der Unit außerdem `YERD_CLI` auf einen Pfad, der sich nicht ändert, etwa `/run/current-system/sw/bin/yerd`. Die verwalteten Befehle `php`, `node` und `composer` verweisen dann auf diesen Pfad und funktionieren deshalb weiter, nachdem eine alte Version entfernt wurde. Es muss ein absoluter Pfad zu einer vorhandenen Datei namens `yerd` sein. Andernfalls protokolliert der Daemon eine Warnung und lässt sie auf das `yerd` neben `yerdd` verweisen.

### macOS {#macos}

Die App **bringt den Daemon mit** und registriert ihn als Hintergrund-Agent über **`SMAppService`**, sodass er unter Systemeinstellungen → Allgemein → Anmeldeobjekte → Im Hintergrund erlauben als **Yerd** erscheint (der App zugeordnet, mit ihrem Symbol, nicht dem signierenden Team). Verwalte ihn in der App unter **Einstellungen → „Yerd-Daemon bei der Anmeldung starten“**; die Einträge Starten/Stoppen/Neu starten im Tray-Menü steuern den laufenden Prozess für die aktuelle Sitzung.

::: tip Erstmalige Freigabe
Wenn sich der Daemon zum ersten Mal registriert, fordert macOS dich womöglich auf, Yerd in den Anmeldeobjekten zu aktivieren. Die App zeigt ein Banner mit einer Schaltfläche, die dich direkt dorthin bringt. Ein LaunchAgent läuft als dein Benutzer, passend zu Yerds Modell ohne Root-Rechte.
:::

::: info Selbstreparatur nach einem Upgrade
Ein direktes oder automatisches Upgrade der App ersetzt das gesamte Bundle, verschiebt aber nicht von selbst die Registrierung bei launchd; sich selbst überlassen, würde weiterhin das `yerdd` von vor dem Upgrade laufen. Deshalb vergleicht die App bei jedem Start ihre eigene Version mit der Version, die den Daemon zuletzt registriert hat:

- Ist die App-Version neuer, erzwingt sie eine frische `SMAppService`-Registrierung, die auf das neue Bundle zeigt (abmelden, dann neu registrieren), sodass launchd das aktualisierte Programm übernimmt.
- Ist die Registrierung bereits aktuell, hat launchd den Job aber trotzdem verloren (`SMAppService` meldet ihn weiterhin als `.enabled`, aber ein Absturz oder ein manuelles `bootout` hat keinen laufenden Job hinterlassen), erzwingt die App dieselbe Neuregistrierung, obwohl sich die Version nicht geändert hat, da ein einfacher Kickstart einen Job, den launchd verloren hat, nicht neu anlegen kann.
- Ist die laufende App *älter* als die Version, die den Daemon registriert hat, verweigert sie, ihn umzukonfigurieren oder abzumelden, sodass ein veralteter oder heruntergestufter App-Build einen neueren Daemon nie zurückwerfen kann.

Versuche der Selbstreparatur und ihre Ergebnisse werden an `{cache}/yerd-gui-repair.log` angehängt; das Diagnose-Panel der Desktop-App zeigt das Ende dieser Datei an und nimmt sie zusammen mit den eigenen Protokollen des Daemons in „Diagnosedaten kopieren“ auf. Siehe [Diagnose](./diagnostics).
:::

Für einen Lauf aus dem Quellcode oder im Terminal ohne die App startest du den Daemon direkt:

```sh
yerdd serve &
```

### Headless-Installationen {#headless-installs}

Bei einer [Headless-Installation](./headless) gibt es keine App, die den Daemon registriert, daher übernimmt das die CLI:

```sh
yerd daemon install                      # Linux, as your user
sudo ~/.yerd/bin/yerd daemon install     # macOS
```

- **Linux** schreibt dieselbe oben gezeigte Unit `~/.config/systemd/user/yerd.service` (mit Verweis auf das `yerdd` der Headless-Installation), führt `systemctl --user enable --now yerd` aus und aktiviert Lingering, sodass der Daemon beim Systemstart startet, auch wenn niemand angemeldet ist. Lässt deine Distribution nur Administratoren Lingering aktivieren, gibt der Befehl die auszuführende Zeile `sudo loginctl enable-linger <user>` aus.
- **macOS** kann keinen LaunchAgent nutzen, da dieser erst läuft, wenn sich jemand am Mac anmeldet. Stattdessen schreibt `yerd-helper` einen LaunchDaemon im Besitz von root, `/Library/LaunchDaemons/dev.yerd.daemon.plist`, mit `UserName` auf dich gesetzt, sodass launchd ihn beim Systemstart startet, `yerdd` aber trotzdem als dein Benutzer läuft.

`yerd daemon start` und `yerd daemon stop` steuern ihn danach (unter macOS braucht `start` `sudo`, weil der Job in der Systemdomäne von launchd liegt). Siehe [Daemon-Steuerung](../reference/cli/daemon).

## Lebenszyklus: starten, stoppen, neu starten {#lifecycle-start-stop-restart}

Unter systemd (Linux):

```sh
systemctl --user start yerd        # start
systemctl --user stop yerd         # stop
systemctl --user restart yerd      # restart
systemctl --user status yerd       # is it running?
```

Von Hand gestartet, fährt der Daemon bei `Ctrl-C` (`SIGINT`) oder `SIGTERM` sauber herunter: Er sendet allen Teilsystemen ein Shutdown-Signal, gibt jedem eine kurze Frist zum Beenden, stoppt die PHP-FPM-Pools, gibt seinen Lock frei und beendet sich.

```sh
# Foreground: press Ctrl-C
# Backgrounded with `yerdd serve &`:
kill "$(pgrep -x yerdd)"           # sends SIGTERM
```

### Neustart über die CLI {#restarting-via-the-cli}

So startest du den Daemon ohne deinen Dienstmanager neu:

```sh
yerd restart daemon
```

Das unterbricht kurz alle Sites (und die Verbindung des Befehls selbst). Der Daemon fährt sauber herunter und führt sich dann an Ort und Stelle neu aus (gleiche PID, gleiche Argumente), sodass es gleich funktioniert, ob er überwacht wird oder nicht.

::: tip Konfiguration neu laden oder neu starten
Alltägliche Änderungen brauchen selten einen vollständigen Neustart. Änderungen an Sites, PHP-Versionen und HTTPS laufen über IPC und wirken sofort, da der Daemon geparkte Verzeichnisse neu einliest und seinen Router im laufenden Betrieb austauscht. Nutze `yerd restart daemon`, wenn du etwas änderst, das nur beim Start gelesen wird, etwa `dns_port` (der fest bleiben muss, damit eine installierte Resolver-Konfiguration weiterhin darauf zeigt). Siehe die [Konfigurationsreferenz](../reference/configuration).
:::

## Schutz vor mehreren Instanzen {#single-instance-protection}

Pro Benutzer läuft nur ein `yerdd`. Beim Start härtet er sein Laufzeitverzeichnis auf `0o700` und nimmt einen exklusiven Advisory-Lock auf `<runtime>/yerd.lock` (im Stil von `flock` unter Linux/macOS). Der Lock wird während der gesamten Laufzeit des Daemons gehalten und beim Beenden freigegeben.

Eine zweite Instanz scheitert sofort, statt um den Socket zu konkurrieren:

```text
another yerdd is already running (lock held at …/yerd.lock)
```

Das ist Exit-Code 75 (`EX_TEMPFAIL`). Andere Fehler beim Start nutzen Codes im Stil von sysexits:

| Code | Bedeutung | Ursache |
|---|---|---|
| `0` | Erfolg | Sauberes Herunterfahren |
| `70` | `EX_SOFTWARE` | Allgemeiner Fehler (DNS/Proxy/PHP/IPC) |
| `71` | `EX_OSERR` | Plattform- oder TLS-Fehler |
| `74` | `EX_IOERR` | E/A-Fehler im Dateisystem |
| `75` | `EX_TEMPFAIL` | Ein anderes `yerdd` läuft bereits |
| `78` | `EX_CONFIG` | Fehler in der Konfiguration oder der Kernvalidierung |

::: tip „Läuft bereits“, aber nichts wird ausgeliefert?
Ein alter Prozess hält noch den Lock. Prüfe `pgrep -x yerdd`, stoppe ihn und starte dann neu. Das Laufzeitverzeichnis enthält auch den IPC-Socket (`yerd.sock`), der als Zugriffsgrenze auf deinen Benutzer beschränkt ist.
:::

## Protokollierung {#logging}

`yerdd` nutzt `tracing` und schreibt gleichzeitig in zwei Ziele: einen kompakten Strom nach stderr und eine dauerhafte, täglich rotierende Datei unter `{cache}/yerdd.<date>.log` (siehe [Wo der Daemon seine Dateien ablegt](#where-the-daemon-keeps-its-files)). Das Dateiziel ist bedingungslos: Es wird bei jedem Lauf geschrieben, egal wie der Daemon gestartet wurde und ob irgendetwas stderr auffängt. Die Rotation behält höchstens 3 Tage an Dateien; ältere werden automatisch gelöscht. Die Ausführlichkeit folgt den `-v`-Flags und gilt für beide Ziele:

| Flag | Stufe |
|---|---|
| (keins) | `INFO` |
| `-v` | `DEBUG` |
| `-vv` | `TRACE` |

Auf der Standardstufe ist die Protokollierung pro Anfrage des DNS-Servers auf `WARN` begrenzt. Andernfalls würde er jede eingehende Abfrage protokollieren (einschließlich routinemäßiger `NXDomain`-Ergebnisse für Nicht-`.test`-Namen, die dein Betriebssystem weiterleitet) und das Protokoll fluten. Eine höhere Ausführlichkeit hebt diese Grenze auf, sodass du den DNS-Verkehr beobachten kannst.

Wohin stderr geht, hängt davon ab, wie der Daemon gestartet wurde:

- Unter systemd (Linux) geht stderr ins Journal:

  ```sh
  journalctl --user -u yerd -f
  ```

- Von Hand gestartet, landet stderr in deinem Terminal. Leite es um, um es zu behalten:

  ```sh
  yerdd serve > ~/yerd.log 2>&1 &
  ```

::: tip Das Dateiprotokoll bleibt, auch wenn stderr verloren geht
Unter launchd oder systemd hinterlässt ein fehlgeschlagener Start womöglich nichts Brauchbares auf stderr. `yerdd.<date>.log` wird trotzdem geschrieben und ist daher die erste Anlaufstelle: Ein Absturz oder ein Startfehler (eine fehlerhafte Konfiguration, eine Laufzeitumgebung, die sich nicht aufbauen lässt) landet dort, auch wenn nichts das stderr des Prozesses aufgefangen hat. Lässt sich das Cache-Verzeichnis nicht ermitteln oder anlegen, schreibt der Daemon nur noch nach stderr, statt nicht zu starten.
:::

::: info Diagnose statt roher Protokolle
Für einen schnellen Überblick über den Zustand nutze lieber `yerd status` (Daemon, Ports, DNS, CA-Vertrauen, PHP-Pools mit PID/RAM, Last) oder `yerd doctor`, statt Protokolle zu lesen. Beide fragen den laufenden Daemon über IPC ab. Siehe [Diagnose](./diagnostics).
:::

## Wo der Daemon seine Dateien ablegt {#where-the-daemon-keeps-its-files}

`yerdd` ermittelt beim Start eine kleine Gruppe von Verzeichnissen pro Benutzer (unter Linux nach XDG, unter macOS die Entsprechungen):

| Verzeichnis | Enthält |
|---|---|
| config | `yerd.toml` (die maßgebliche Konfiguration) |
| data | Die lokale CA (`ca.cert.pem`, `ca.key.pem`) und ausgestellte Leaf-Zertifikate |
| state | Langlebigen Zustand |
| cache | Downloads, andere wiederherstellbare Dateien und das rotierende `yerdd.<date>.log` |
| runtime | Den IPC-Socket (`yerd.sock`) und den Lock gegen mehrere Instanzen (`yerd.lock`) |

Das Laufzeitverzeichnis ist sicherheitsrelevant: Es wird auf `0o700` gezwungen, und der IPC-Socket ist auf deinen Benutzer beschränkt, da die Rechte von Verzeichnis und Socket die einzige Zugriffskontrolle auf den Socket sind. Der private Schlüssel der CA ist auf seinen Besitzer beschränkt; das CA-Zertifikat ist für alle lesbar, aber nie für Gruppe/alle beschreibbar, damit der Vertrauens-Helper es akzeptiert.

::: warning Führe yerdd nie als root aus
Yerd kommt grundsätzlich ohne Root-Rechte aus. Ein Lauf als root legt Dateien im Besitz von root in deinen Verzeichnissen für Konfiguration, Daten und Laufzeit an und durchbricht die Berechtigungsgrenze. Braucht ein Befehl Rechte, erhöht Yerd für genau diesen Schritt die Rechte eines winzigen, geprüften Helpers. Siehe [Rechteerhöhung und Berechtigungen](./elevation).
:::

## Siehe auch {#see-also}

- [Erste Schritte](./getting-started): Installation und erster Start
- [Diagnose](./diagnostics): `status` und `doctor`
- [Konfigurationsreferenz](../reference/configuration): jeder Schlüssel in `yerd.toml`
- [CLI-Referenz](../reference/cli/): alle Befehle von `yerd`
- [Interna von yerdd](/developer/binaries/yerdd): Verdrahtung beim Start, Shutdown-Kanal, Reihenfolge der Locks
- [IPC-Protokoll](/developer/ipc-protocol): wie Clients mit dem Daemon sprechen
- Quellcode: [`bin/yerdd` auf GitHub](https://github.com/forjedio/yerd/tree/main/bin/yerdd)
