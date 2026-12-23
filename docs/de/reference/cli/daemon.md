# Daemon-Steuerung {#daemon-control}

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd restart daemon` | Den Daemon selbst neu starten. | `yerd restart daemon` |
| `yerd daemon install` | Den Daemon für den Start beim Booten registrieren und jetzt starten (nur [Headless-Installationen](../../guide/headless)). | `yerd daemon install` |
| `yerd daemon start` | Den registrierten Daemon starten. | `yerd daemon start` |
| `yerd daemon stop` | Den laufenden Daemon stoppen. | `yerd daemon stop` |

## `restart daemon` {#restart-daemon}

```sh
yerd restart daemon
```

::: warning Warnung
`yerd restart daemon` unterbricht kurz alle Sites und auch diesen Befehl selbst, da er ein Client des Daemons ist, den er neu startet.
:::

`yerd update --yes` (siehe [Selbstaktualisierung](./update)) startet den Daemon ebenfalls neu, als letzten Schritt der Installation einer neuen Yerd-Version. Dieser Neustart läuft über dieselben Mechanismen des Betriebssystem-Dienstes wie `restart daemon`, nicht über einen komplett neu gestarteten `yerdd`-Prozess.

## `daemon install|start|stop` {#daemon-install-start-stop}

Mit der Desktop-App registriert und steuert die App den Daemon (siehe [Der Daemon](../../guide/daemon) dazu, wie `yerdd` gestartet und überwacht wird, und die [Seite zur yerdd-Binärdatei](/developer/binaries/yerdd) für Interna). Eine [Headless-Installation](../../guide/headless) hat keine App, daher übernehmen diese drei lokalen Befehle diese Aufgabe. Sie sprechen nicht mit dem Daemon und funktionieren deshalb auch, während er gestoppt ist.

```sh
# Linux: as your user, never with sudo
yerd daemon install
yerd daemon stop
yerd daemon start

# macOS: install and start need root (the job is a system LaunchDaemon)
sudo ~/.yerd/bin/yerd daemon install
yerd daemon stop
sudo ~/.yerd/bin/yerd daemon start
```

| Verb | Linux | macOS |
| --- | --- | --- |
| `install` | Schreibt die systemd-Benutzer-Unit `yerd.service` (unter `$XDG_CONFIG_HOME/systemd/user` oder `~/.config/systemd/user`), führt `systemctl --user enable --now yerd` aus und aktiviert Lingering, damit sie beim Booten startet, auch wenn niemand angemeldet ist. Stoppt vorher einen von Hand gestarteten `yerdd` und startet ihn wieder, wenn das Registrieren der Unit fehlschlägt. Verweigert unter `sudo`. Stellt die Systemkonfiguration `/etc/systemd/user/yerd.service` bereit, schreibt der Befehl keine Benutzer-Unit: Er entfernt eine, die Yerd früher geschrieben hat, und aktiviert und startet die System-Unit. Eine Unit, die du geändert hast, bleibt erhalten, und weil sie die System-Unit überdeckt, wird sie aktiviert und gestartet (siehe [Eine Unit aus der Systemkonfiguration](../../guide/daemon#a-unit-from-the-system-configuration)). | Mit `sudo` ausführen. Lässt `yerd-helper` `/Library/LaunchDaemons/dev.yerd.daemon.plist` schreiben (Eigentümer root, `UserName` = du) und laden, sodass er jetzt und beim Booten als dein Benutzer startet. Verweigert, solange ein von Hand gestarteter `yerdd` läuft. |
| `start` | Startet den Benutzerdienst `yerd`. | Mit `sudo` ausführen: lädt den LaunchDaemon neu, der ihn startet. Verweigert, wenn der registrierte Job einen anderen `yerdd` oder ein anderes Konto ausführt, statt ihn zu übernehmen. Ohne `sudo` und vor `install` verweigert er und verweist dich auf `sudo <path>/yerd daemon install`. |
| `stop` | Stoppt den Daemon. Er bleibt aus, bis er gestartet wird oder bis zum nächsten Booten. | Ebenso. Ohne `sudo` ausführen. |

Nutze mit `sudo` den absoluten Pfad: Sein `secure_path` enthält `~/.yerd/bin` nicht.

`yerd daemon install` läuft nur aus einer Headless-Installation (einer mit einer `yerd-install-receipt` neben den Binärdateien). Er verweigert, ohne etwas zu ändern, wenn:

- das `yerd`, das du ausgeführt hast, zur Desktop-App gehört, die den Daemon selbst verwaltet;
- die Desktop-App (in `/Applications` oder `~/Applications`) oder ihre Daemon-Registrierung (ein geladener launchd-Agent oder seine plist) vorhanden ist;
- unter macOS der LaunchDaemon bereits für ein anderes Konto registriert ist;
- unter Linux `yerd.service` bereits in deinem Unit-Verzeichnis existiert und einen anderen `yerdd` ausführt oder nicht von Yerd geschrieben wurde (eine von Yerd geschriebene Unit wird stattdessen entfernt, wenn die Systemkonfiguration die Unit bereitstellt);
- unter Linux der Installationspfad Leerzeichen, `%`, `$`, Anführungszeichen oder Backslashes enthält (systemds `ExecStart=` würde ihn umschreiben); installiere dann neu mit `YERD_INSTALL_DIR` auf einen einfachen Pfad gesetzt;
- unter Linux kein systemd-Benutzermanager erreichbar oder das Unit-Verzeichnis nicht beschreibbar ist. Das wird geprüft, bevor ein laufender Daemon gestoppt wird, sodass er weiterläuft.

Es gibt kein `daemon uninstall`: [`yerd uninstall`](./uninstall) entfernt die Registrierung zusammen mit allem anderen.

| Exit-Code | Bedeutung |
| --- | --- |
| `0` | Erledigt. |
| `1` | Der Dienstmanager ist fehlgeschlagen. Ein Fehler von `yerd-helper` (macOS) endet mit dem eigenen Code des Helpers. |
| `64` | `stop` (oder `start` unter Linux) wurde unter `sudo` ausgeführt. |
| `75` | Der Daemon hat sich nicht rechtzeitig beendet (`stop` oder der von Hand gestartete Daemon, den `install` unter Linux stoppt). |
| `77` | Braucht root (macOS `install`/`start` ohne `sudo`) oder darf nicht root sein (Linux `install` unter `sudo`). |
| `78` | Keine Headless-Installation, eine Installation oder Registrierung der Desktop-App steht im Weg, der macOS-Job gehört zu einer anderen Installation oder einem anderen Konto, es ist noch kein Job registriert (macOS `start`), oder die Linux-Registrierung kann nicht erfolgen (ein nicht unterstütztes Zeichen im Pfad, kein systemd-Benutzermanager, Unit-Verzeichnis nicht beschreibbar). |
