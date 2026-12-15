# Deinstallation {#uninstall}

`uninstall` gibt es in zwei Formen: eine einzelne **Komponente** entfernen oder **yerd selbst** entfernen.

| Befehl | Beschreibung |
| --- | --- |
| `yerd uninstall php <VERSION>` | Eine PHP-Version deinstallieren (entfernt ihre Dateien; wird verweigert, wenn eine Site sie nutzt). Siehe [PHP](./php). |
| `yerd uninstall tool <ID>` | Ein Entwicklerwerkzeug deinstallieren (`composer`, `node`, `bun`, `pnpm`, `laravel`, `wp-cli`, `cloudflared`, `ngrok`, `zrok`). `cloudflared` wird verweigert, solange ein Tunnel läuft, und behält deine Cloudflare-Anmeldung und deine Tunnel. Siehe [Werkzeuge](./tooling). |
| `yerd uninstall` | **Vollständige Deinstallation**: yerd komplett von diesem Rechner entfernen. |
| `yerd uninstall --yes`, `-y` | Vollständige Deinstallation ohne Bestätigungsabfrage (für Skripte oder die Desktop-App). |

Die Komponentenformen (`php` / `tool`) laufen über den Daemon und sind auf ihren eigenen Seiten beschrieben. Der Rest dieser Seite behandelt das **reine `yerd uninstall`**, also die vollständige Selbstdeinstallation.

## Vollständige Deinstallation {#full-uninstall}

`yerd uninstall` ohne Unterbefehl entfernt alles, was yerd auf dem Rechner abgelegt hat. Der Befehl läuft **lokal** (nicht über den Daemon; er stoppt den Daemon als Teil des Abbaus) und **fragt nach einer Bestätigung**, bevor er etwas anfasst.

```sh
sudo yerd uninstall          # recommended: also reverts the elevate system changes
yerd uninstall               # without root: removes everything except the elevate changes
yerd uninstall --yes         # skip the prompt (non-interactive)
```

Er entfernt der Reihe nach:

1. **Systemänderungen aus [`elevate`](./elevation)**: die CA im Vertrauensspeicher des Systems, jeden DNS-Resolver-Eintrag von Yerd (den der konfigurierten TLD und alle, die für eine frühere TLD übrig sind) und (macOS) die launchd-Portweiterleitungen, dazu eine alte `pf`-Umleitung, die eine ältere Yerd-Version hinterlassen hat. **Nur mit root**; siehe [Mit `sudo` ausführen](#run-it-with-sudo).
2. **Den Daemon**: stoppt und deaktiviert den Dienst pro Benutzer (systemd `--user` / launchd) und beendet das laufende `yerdd` (das seinerseits seine PHP-FPM-Pools und alle verwalteten Dienste stoppt).
3. **Den PATH-Eintrag**: entfernt den yerd-Block aus den Startdateien deiner Shell (denselben Block, den [`yerd path`](./tooling) verwaltet).
4. **Konfiguration, Daten und Cache**: die Konfiguration `yerd.toml`, installierte PHP-Versionen, Entwicklerwerkzeuge, Downloads, die lokale CA und das Laufzeitverzeichnis des Sockets.
5. **Die Binärdateien**: `yerd`, `yerdd`, `yerd-helper` und (macOS) `yerd-forward`. Eine Paketinstallation bleibt stattdessen deinem Paketmanager überlassen (`sudo apt purge yerd` unter Debian/Ubuntu, `sudo pacman -R yerd` unter Arch, `sudo dnf remove yerd` unter Fedora); yerd löscht nie Dateien, die ein Paketmanager verwaltet.

Was sich nicht automatisch entfernen lässt, wird am Ende als Rest aufgelistet, den du von Hand erledigen musst.

## Headless-Installationen {#headless-installs}

Führe es bei einer [Headless-Installation](../../guide/headless) mit dem absoluten Pfad aus, da `sudo` `~/.yerd/bin` nicht in seinem `PATH` findet:

```sh
sudo ~/.yerd/bin/yerd uninstall
```

Zusätzlich zu den Schritten oben:

- **macOS:** Unter `sudo` entfernt der Helper zuerst den LaunchDaemon für den Systemstart, den `yerd daemon install` registriert hat (`system/dev.yerd.daemon`, `/Library/LaunchDaemons/dev.yerd.daemon.plist`). Schlägt das fehl, bricht die Deinstallation dort ab (Exit `1`), ohne etwas anderes zu entfernen, sodass der Helper für einen neuen Versuch noch da ist. Ohne root kann er den Job nicht entfernen, und launchd würde einen beendeten Daemon neu starten, daher verweigert `yerd uninstall` gleich zu Beginn (Exit `77`, nichts geändert) und sagt dir, dass du `sudo <path>/yerd uninstall` ausführen sollst.
- **Linux:** Die systemd-Benutzer-Unit `yerd` wird wie die der Desktop-App gestoppt, deaktiviert und entfernt, und zwar von dort, wo systemd sie geladen hat (vor dem Deaktivieren abgefragt, damit ein eigenes `$XDG_CONFIG_HOME` auch unter `sudo` gefunden wird), aus `$XDG_CONFIG_HOME/systemd/user` (falls gesetzt) und aus `~/.config/systemd/user`. Eine Unit-Datei, die sich nicht entfernen lässt, erscheint in der Zusammenfassung. Lingering bleibt aktiviert, weil andere Benutzerdienste darauf angewiesen sein können; der Befehl erinnert dich daran, und `sudo loginctl disable-linger <user>` schaltet es ab.
- Die `yerd-install-receipt` wird mit den Binärdateien entfernt, ebenso jede andere `yerd-*`-Datei, die ein späteres Update dort abgelegt hat, und das Installationsverzeichnis (`~/.yerd/bin`), sobald es leer ist. Dateien ohne das Präfix `yerd-` bleiben unberührt, sodass ein gemeinsam genutztes `YERD_INSTALL_DIR` deine eigenen Dateien behält.

## Mit `sudo` ausführen {#run-it-with-sudo}

Die Änderungen aus `elevate` (Vertrauensspeicher, Resolver, Ports) lassen sich nur mit root rückgängig machen, und sie **lassen sich nach der Deinstallation von yerd nicht mehr rückgängig machen**, weil die Binärdatei `yerd-helper` dann weg ist. Daher:

- **`sudo yerd uninstall`** macht diese Systemänderungen rückgängig und entfernt dann alles andere (aufgelöst für deinen echten Benutzer, auch unter `sudo`).
- **`yerd uninstall`** (ohne root) gibt eine deutliche Warnung aus, listet die genauen Befehle auf, mit denen du die Systemänderungen später von Hand rückgängig machst, und entfernt dann alles andere.

::: tip Erst die Rechteerhöhung rückgängig machen, oder einfach sudo nutzen
Hast du ohne root begonnen, ist der einfachste Weg, `sudo yerd uninstall` auszuführen, damit die Änderungen an Vertrauen, Resolver und Ports automatisch aufgeräumt werden. Andernfalls folge den ausgegebenen Schritten (sie enthalten deine TLD und den Fingerabdruck der CA, damit die übrig gebliebene CA erkennbar bleibt). Siehe [Rechteerhöhung und Berechtigungen](../../guide/elevation).
:::

## Bestätigung und nicht interaktive Nutzung {#confirmation-non-interactive-use}

Bevor etwas entfernt wird, wirst du um eine Bestätigung gebeten. Gib `--yes` (`-y`) an, um die Abfrage in Skripten zu überspringen. Ohne TTY und ohne `--yes` verweigert der Befehl, statt still etwas zu zerstören.

## Plattformunterstützung {#platform-support}

Die vollständige Deinstallation wird unter **macOS** und **Linux** unterstützt. Die Desktop-App selbst (das `.app` / `.deb` / `.pkg.tar.zst` / `.rpm`) entfernst du auf dem für deine Plattform üblichen Weg: unter macOS in den Papierkorb ziehen, unter Linux `sudo apt purge yerd` (Debian/Ubuntu) / `sudo pacman -R yerd` (Arch) / `sudo dnf remove yerd` (Fedora).

## Siehe auch {#see-also}

- [Rechteerhöhung](./elevation): die Änderungen von `elevate` / `unelevate`, die die vollständige Deinstallation unter `sudo` rückgängig macht.
- [PHP](./php) und [Werkzeuge](./tooling): die Komponentenformen `uninstall php` / `uninstall tool`.
- [Erste Schritte → Deinstallation](../../guide/getting-started#uninstall).
