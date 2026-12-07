---
description: Installiere Yerd ohne die Desktop-App – nur CLI und Daemon – auf einem Linux- oder macOS-Server und lass den Daemon beim Booten starten, auch wenn niemand angemeldet ist.
---

# Ohne Oberfläche (Server) {#headless-install-servers}

Die [Desktop-App](./getting-started) ist der empfohlene Weg, Yerd auf deinem
eigenen Rechner zu betreiben. Auf einem **Server** – einer Linux-VM, einer Kiste
im Rack, einem Mac mini, den du nur per SSH erreichst – willst du weder eine
Oberfläche noch ihre WebKit/GTK-Abhängigkeiten noch eine Anmeldesitzung. Die
**Headless-Installation** liefert dir nur die Teile, die die Arbeit machen:

| Binärdatei | Aufgabe |
|---|---|
| `yerdd` | Der [Daemon](./daemon): Proxy, DNS, PHP-FPM-Pools, Dienste. |
| `yerd` | Die [CLI](../reference/cli/) – alles, was die App kann, im Terminal. |
| `yerd-helper` | Der geprüfte Einmal-Helfer für die wenigen [privilegierten Schritte](./elevation). |
| `yerd-forward` | Nur macOS: der Port-Forwarder hinter `sudo yerd elevate ports`. |

Alles läuft genauso wie bei einer Desktop-Installation: **rootlos**. Der Daemon läuft
unter deinem Benutzer, `sudo` taucht nur bei einmaligen Einrichtungsschritten
auf.

::: info Unterstützte Plattformen
Linux **x86-64** und **arm64** mit **glibc 2.34 oder neuer** und `systemd`
(z. B. Ubuntu 22.04, Debian 12, RHEL/Rocky 9, Fedora, Arch oder neuer) sowie
macOS auf **Apple Silicon**. musl-Distributionen wie Alpine, ältere glibc
(Debian 11, Ubuntu 20.04), Intel-Macs und Windows werden nicht unterstützt. Das
Installationsskript prüft die glibc-Version, bevor es etwas herunterlädt.
:::

## Installation {#install}

Führe das Installationsskript als **dein normaler Benutzer** aus (nicht als
root):

```sh
curl -fsSL https://yerd.app/install.sh | sh
```

Es:

1. Erkennt dein Betriebssystem und deine Architektur.
2. Lädt das passende Headless-Tarball des neuesten **stabilen** Release herunter.
3. Prüft den Download gegen die `SHA256SUMS` des Release.
4. Installiert die Binärdateien nach `~/.yerd/bin`.
5. Startet den Daemon dieser Installation auf der neuen Version neu, falls du
   das Skript für ein Upgrade erneut ausgeführt hast und er läuft: unter Linux
   über seine systemd-Unit `yerd`, unter macOS direkt an Ort und Stelle. Einen
   unter Linux von Hand gestarteten Daemon lässt es weiterlaufen; den startest
   du selbst neu.
6. Führt `yerd path install` aus, damit `yerd` (und die `php`/`composer`-Shims)
   in deinem `PATH` liegen. Öffne eine neue Shell oder lade dein Shell-Profil
   per `source` neu, damit das greift.

Es verweigert die Ausführung als root, unter Linux ohne glibc 2.34+ und wenn die
Desktop-App bereits installiert ist
(siehe [Neben der Desktop-App](#coexisting-with-the-desktop-app)).

### Optionen {#options}

Setze diese Umgebungsvariablen auf der `sh`-Seite der Pipe:

| Variable | Wirkung |
|---|---|
| `YERD_VERSION=<tag>` | Installiert ein bestimmtes Release (z. B. `v2.2.0` oder einen Release Candidate wie `v2.2.0-rc.1`; das führende `v` ist optional) statt des neuesten stabilen. Die Downloads kommen von `files.yerd.app`. |
| `YERD_INSTALL_DIR=<dir>` | Installiert an einen anderen Ort als `~/.yerd/bin`. Wähle ein Verzeichnis, das dir gehört, damit die Selbstaktualisierung nie root braucht. Der Pfad darf keine Leerzeichen, `%`, `$`, Anführungszeichen oder Backslashes enthalten (systemd würde sie in der Befehlszeile des Dienstes umschreiben), sonst verweigert das Skript ihn. |
| `YERD_NO_MODIFY_PATH=1` | Lässt dein Shell-Profil in Ruhe; das Installationsverzeichnis trägst du selbst in den `PATH` ein. |

```sh
curl -fsSL https://yerd.app/install.sh | YERD_VERSION=v2.2.0 sh
```

::: tip Noch kein stabiler Headless-Build?
Ohne `YERD_VERSION` schaut das Skript nur auf das neueste **stabile** Release und
weicht nie auf einen Release Candidate aus. Hat dieses Release kein
Headless-Tarball für deine Plattform, bricht es ab und sagt dir, dass du
`YERD_VERSION` setzen sollst.
:::

### Installation von Hand {#installing-by-hand}

Jedes Release auf der [Release-Seite](https://github.com/forjedio/yerd/releases)
enthält ein Tarball pro Plattform:

| Plattform | Tarball |
|---|---|
| Linux (x86-64) | `Yerd_Linux_x86_64_v<ver>.headless.tar.gz` |
| Linux (arm64) | `Yerd_Linux_Arm64_v<ver>.headless.tar.gz` |
| macOS (Apple Silicon) | `Yerd_MacOS_AppleSilicon_v<ver>.headless.tar.gz` |

Jedes entpackt sich in ein Verzeichnis `yerd/` mit den Binärdateien und einer
kleinen Datei `yerd-install-receipt`. Prüfe es gegen `SHA256SUMS` (und, falls du
[minisign](https://jedisct1.github.io/minisign/) hast, gegen seine `.minisig`)
und kopiere dann den Inhalt des **ganzen** Verzeichnisses samt Receipt in ein
Verzeichnis, das dir gehört:

```sh
tar -xzf Yerd_Linux_x86_64_v<ver>.headless.tar.gz
mkdir -p ~/.yerd/bin
cp yerd/* ~/.yerd/bin/
~/.yerd/bin/yerd path install
```

::: warning Das Receipt behalten
An `yerd-install-receipt` erkennt Yerd, dass es eine Headless-Installation ist.
Die Selbstaktualisierung lädt damit das Headless-Tarball statt des Pakets der
Desktop-App, und `yerd daemon install` verweigert ohne die Datei den Dienst.
Lass sie neben den Binärdateien liegen. Ohne sie geht Yerd von einer
Desktop-Installation aus, und `yerd update` verweigert das Update, statt das
Desktop-Paket über deine Headless-Binärdateien zu installieren. Installiere mit
dem Skript neu, um sie wiederherzustellen.
:::

## Den Daemon als Dienst betreiben {#run-the-daemon-as-a-service}

Die CLI startet den Daemon nicht von selbst. Registriere ihn einmal als Dienst,
dann startet er sofort **und bei jedem Booten**, egal ob sich jemand anmeldet
oder nicht.

### Linux {#linux}

```sh
yerd daemon install
```

Als dein Benutzer (nie mit `sudo`):

- schreibt das die systemd-Benutzer-Unit `~/.config/systemd/user/yerd.service`,
- führt `systemctl --user enable --now yerd` aus,
- aktiviert **Lingering** für dein Konto (`loginctl enable-linger`), damit deine
  Benutzerdienste beim Booten starten und nach dem Abmelden weiterlaufen.

Läuft bereits ein von Hand gestarteter `yerdd`, wird er vorher gestoppt.

Manche Distributionen erlauben nur Administratoren, Lingering zu aktivieren. Dann
sagt der Befehl das; führe die Zeile aus, die er ausgibt:

```sh
sudo loginctl enable-linger "$USER"
```

Verwalte ihn wie jeden Benutzerdienst:

```sh
systemctl --user status yerd
journalctl --user -u yerd -f
```

### macOS {#macos}

```sh
sudo ~/.yerd/bin/yerd daemon install
```

Ein LaunchAgent der Anmeldesitzung (den die Desktop-App nutzt) läuft erst, wenn
sich jemand am Mac anmeldet. Eine Headless-Installation registriert deshalb
stattdessen einen **LaunchDaemon**: eine root gehörende
`/Library/LaunchDaemons/dev.yerd.daemon.plist`, geschrieben vom geprüften
`yerd-helper`, mit `UserName` auf **dich** gesetzt. launchd startet ihn beim
Booten, aber `yerdd` läuft trotzdem unter deinem Benutzer, nie als root. Das
`sudo` dient nur zum Schreiben dieser plist, nach demselben Modell wie
`sudo yerd elevate ports`.

Läuft noch ein von Hand gestarteter `yerdd`, verweigert der Befehl. Führe zuerst
`yerd daemon stop` aus (als du selbst, ohne `sudo`).

::: tip Warum der absolute Pfad?
`sudo` setzt `PATH` auf einen festen `secure_path` zurück, der `~/.yerd/bin`
nicht enthält, daher findet `sudo yerd …` die Binärdatei nicht. Nutze für jeden
`sudo`-Befehl auf dieser Seite den vollen Pfad.
:::

::: warning FileVault verhindert unbeaufsichtigtes Booten
Mit aktivem FileVault (Standard auf neuen Macs) wartet ein Mac mit Apple Silicon
nach einem Neustart darauf, dass die Festplatte entsperrt wird, und der Daemon
kann erst danach starten. Unter macOS 26 oder neuer mit aktivierter
Entfernter Anmeldung kannst du sie aus der Ferne entsperren, indem du dich per
SSH anmeldest. Unter älterem macOS läuft gar nichts, nicht einmal SSH, bis
jemand den Mac vor Ort entsperrt. So oder so muss jemand entsperren – für einen
wirklich unbeaufsichtigten Server schaltest du FileVault also aus. Willst du es
behalten, starte mit `sudo fdesetup authrestart` neu; das entsperrt die
Festplatte einmalig für den nächsten Start.
:::

::: warning Sites nicht in geschützte Ordner legen
Die Datenschutzkontrollen von macOS (TCC) schützen `~/Documents`, `~/Desktop`
und `~/Downloads`. Ein Hintergrund-Daemon kann die Abfrage „Zugriff erlauben“
nicht anzeigen, daher scheitern Sites in diesen Ordnern mit
Berechtigungsfehlern. Leg deine Projekte woanders ab (z. B. `~/Sites`) oder
gewähre `yerdd` **Festplattenvollzugriff** unter Systemeinstellungen →
Datenschutz & Sicherheit.
:::

### Starten und stoppen {#start-and-stop}

```sh
yerd daemon stop                     # stop it (it stays down until started)
yerd daemon start                    # Linux
sudo ~/.yerd/bin/yerd daemon start   # macOS: starting a LaunchDaemon needs root
yerd restart daemon                  # restart in place, no sudo on either OS
```

`yerd daemon stop` läuft immer unter dir, ohne `sudo`. Der Dienst startet beim
nächsten Booten trotzdem. Unter macOS startet `sudo … daemon start` nur einen
Job, der für diese Installation und dein Konto registriert ist; den Job einer
anderen Installation lässt er in Ruhe.

## PHP und Sites einrichten {#set-up-php-and-sites}

Ab hier ist alles die normale CLI. Ein minimaler erster Durchlauf:

```sh
yerd install php 8.5
yerd use 8.5
yerd park ~/Sites
yerd status
```

Den Rest findest du in der [CLI-Referenz](../reference/cli/).

## Rechteerhöhung über SSH {#elevation-over-ssh}

`sudo yerd elevate` funktioniert über SSH, mit dem absoluten Pfad:

```sh
sudo ~/.yerd/bin/yerd elevate            # trust, resolver, ports
sudo ~/.yerd/bin/yerd elevate ports      # just 80/443
```

Was jeder Schritt tut, steht unter
[Rechteerhöhung und Berechtigungen](./elevation). Einiges ist speziell für
Server:

- **Ports unter Linux.** `elevate ports` gibt `~/.yerd/bin/yerdd` die Capability
  `cap_net_bind_service`. Datei-Capabilities werden gelöscht, sobald die
  Binärdatei ersetzt wird, daher fällt der Daemon **nach jeder
  Selbstaktualisierung** auf `8080`/`8443` zurück, bis du erneut
  `sudo ~/.yerd/bin/yerd elevate ports` und danach `yerd restart daemon`
  ausführst (die Capability greift beim nächsten Start von `yerdd`). Hatte der
  Daemon die Capability vor dem Update, erinnert dich der Updater daran.
- **Home-Verzeichnisse mit `nosuid`.** Ist `/home` mit `nosuid` eingehängt,
  ignoriert der Kernel dort Datei-Capabilities, und der Daemon bleibt auf
  `8080`/`8443`. Lebe entweder mit den hohen Ports oder installiere mit
  `YERD_INSTALL_DIR` in ein Verzeichnis auf einem Dateisystem ohne `nosuid`.
- **CA-Vertrauen unter macOS braucht eine lokale Sitzung.** Seit macOS 11 öffnet
  das Vertrauen eines Zertifikats einen Bestätigungsdialog, und eine SSH-Sitzung
  hat keinen Bildschirm, auf dem er erscheinen könnte. `elevate trust` lässt sich
  dort also nicht abschließen. Das betrifft nur HTTPS-Anfragen, die *auf dem
  Server selbst* gestellt werden. Vertraue der CA entweder einmal aus einer
  lokalen oder einer Bildschirmfreigabe-Sitzung, oder lass es weg.

### Sites von anderen Rechnern aus erreichen {#reaching-sites-from-other-machines}

Einen Headless-Server rufst du meist von einem anderen Rechner aus auf. Nutze die
[LAN-Freigabe](../reference/cli/lan), um `.test`-Sites in deinem Netzwerk
bereitzustellen, und `yerd remote-setup`, damit jedes Client-Gerät der CA von
Yerd vertraut und `.test` auflöst. So bekommen Clients HTTPS ohne
Browserwarnungen, egal wem der Server selbst vertraut.

## Aktualisieren {#updating}

```sh
yerd update          # check
yerd update --yes    # download, verify, install, restart
```

Eine Headless-Installation aktualisiert sich **an Ort und Stelle**. Der Daemon
lädt das Headless-Tarball für deine Plattform herunter und prüft dessen SHA-256
und minisign-Signatur. Die CLI prüft die Signatur erneut, tauscht jede
Binärdatei in deinem Installationsverzeichnis atomar aus (mit Backup und
Rollback, falls ein Schritt scheitert) und startet den Daemon neu. Bringt ein
neueres Release eine zusätzliche Datei im Tarball mit, wird sie neben den
anderen installiert. Dein Installationsverzeichnis gehört dir, daher ist kein
`sudo` nötig. Kanäle (`--edge`/`--stable`) funktionieren wie unter
[Selbstaktualisierung](../reference/cli/update) beschrieben.

Unter Linux führst du danach, falls du die Ports 80/443 nutzt,
`sudo ~/.yerd/bin/yerd elevate ports` und anschließend `yerd restart daemon`
aus ([warum](#elevation-over-ssh)).

## Neben der Desktop-App {#coexisting-with-the-desktop-app}

Betreibe auf einem Rechner **entweder** eine Headless-Installation **oder** die
Desktop-App, nicht beides. Beide teilen sich denselben Daemon, denselben Socket
und dieselbe Konfiguration, daher verweigert Yerd eine Mischung, statt zu raten:

- `install.sh` verweigert, wenn `Yerd.app` in `/Applications` oder
  `~/Applications` liegt (macOS) oder `/usr/bin/yerdd` existiert (Linux).
- `yerd daemon install` verweigert, wenn die Desktop-App oder ihre
  Daemon-Registrierung vorhanden ist.
- `yerd update` verweigert, wenn die aufgerufene CLI und der Daemon zu
  verschiedenen Installationen gehören, und sagt dir, welches `yerd` du nutzen
  sollst.

Zum Wechseln [deinstallierst](#uninstall) du die eine, bevor du die andere
installierst.

## Deinstallation {#uninstall}

```sh
sudo ~/.yerd/bin/yerd uninstall
```

Wie bei einer Desktop-Deinstallation stoppt das den Daemon und entfernt deine
Konfiguration, deine Daten und die Binärdateien in `~/.yerd/bin`, samt Receipt.
Unter Linux entfernt es außerdem die systemd-Benutzer-Unit `yerd`. Mit `sudo`
macht es zusätzlich alle `elevate`-Änderungen rückgängig und entfernt unter macOS
den LaunchDaemon `dev.yerd.daemon`.

Unter Linux kannst du `yerd uninstall` ohne `sudo` ausführen. Es entfernt alles,
was es kann, und gibt die Befehle aus, mit denen du die `elevate`-Änderungen
selbst rückgängig machst. Unter macOS **erfordert** die Deinstallation `sudo`,
sobald `yerd daemon install` den LaunchDaemon registriert hat. Ohne `sudo`
verweigert der Befehl, bevor er etwas ändert, weil launchd den Daemon sonst immer
wieder neu starten würde, während seine Dateien gelöscht werden.

Unter Linux bleibt Lingering aktiviert, weil andere Benutzerdienste darauf
angewiesen sein können. Schalte es selbst ab, wenn nichts anderes es braucht:

```sh
sudo loginctl disable-linger "$USER"
```

Die vollständige Liste findest du in der
[Referenz zur Deinstallation](../reference/cli/uninstall).
