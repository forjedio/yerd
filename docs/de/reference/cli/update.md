# Selbstaktualisierung {#self-update}

Der reine Befehl `yerd update` (ohne Unterbefehl) sucht nach einer neueren
Version von Yerd selbst und installiert sie auf Wunsch. `yerd update php` ist
ein anderer Befehl, der eine installierte PHP-Version aktualisiert; siehe
[PHP](./php).

| Befehl | Beschreibung |
| --- | --- |
| `yerd update` | Auf deinem konfigurierten Kanal nach einem neueren Yerd suchen und es melden. Installiert nichts. |
| `yerd update --yes` | Suchen, dann das Update herunterladen, prüfen und installieren und den Daemon neu starten. |
| `yerd update --edge` / `--stable` | Für diesen Aufruf gegen den Kanal edge oder stable suchen (oder mit `--yes` anwenden). |
| `yerd update --edge --yes` / `--stable --yes` | Den angegebenen Kanal zusätzlich als gespeicherten Standard übernehmen. |
| `yerd update --yes --force` | Ein Downgrade erlauben (z. B. von einer neueren Vorabversion zurück auf stable). |

```sh
yerd update                    # check only, using your saved channel
yerd update --edge              # check against edge, without changing your saved channel
yerd update --yes               # check and install on your saved channel
yerd update --edge --yes        # switch to (and install from) the edge channel
```

## Kanäle {#channels}

Yerd liefert zwei Release-Kanäle aus, gespeichert als `update_channel` in
[`yerd.toml`](../configuration) (standardmäßig `"stable"`):

- **`stable`**: die höchste veröffentlichte Version, die keine Vorabversion ist.
- **`edge`**: die höchste veröffentlichte Version einschließlich Vorabversionen
  und Release-Kandidaten.

`--edge`/`--stable` überschreiben den gespeicherten Kanal **nur für diesen
Aufruf**. Mit `--yes` wird die Überschreibung auch zum neuen gespeicherten
Standard. Ein reiner Prüflauf (ohne `--yes`) ändert deine gespeicherte Vorgabe
nie, gibt aber einen Hinweis aus, dass er einen anderen Kanal zeigt als den,
der beim nächsten Mal verwendet wird.

Der Kanal stable installiert nie ein **Downgrade**: Nutzt du eine Vorabversion,
die schon neuer ist als die neueste stabile, meldet `yerd update --yes` (ohne
`--edge`), dass du stable voraus bist, und lässt alles, wie es ist. `--force`
(erfordert `--yes`) ist der Ausweg für diesen Fall, ein automatisches Downgrade
ist aber noch nicht umgesetzt; derzeit meldet der Befehl nur genau das.

## Was `--yes` tut {#what-yes-does}

1. Speichert die Kanalüberschreibung, falls `--edge`/`--stable` angegeben war.
2. Bittet den Daemon, den Kanal zu prüfen (`yerd_ipc::Request::CheckUpdate`).
   Ist nichts verfügbar, meldet er das und endet mit `0`; es wird nichts
   heruntergeladen.
   Passen die Daten des Update-Servers nicht zu ihrer Signatur (etwa weil ein
   CDN-Knoten ein Release noch nicht hat), meldet er, dass die
   Update-Informationen nicht überprüft werden konnten, und endet mit `1`, ohne
   etwas herunterzuladen. Versuche es in ein paar Minuten erneut.
3. Andernfalls bittet er den Daemon, das Artefakt des Ziel-Releases
   herunterzuladen und zu prüfen (`Request::StageUpdate`): Der Daemon holt das
   plattformspezifische Asset (macOS `.app.tar.gz`, Linux
   `.deb`/`.pkg.tar.zst`/`.rpm` oder `.headless.tar.gz` für eine [Headless-Installation](../../guide/headless)), prüft seine SHA-256-Summe gegen das
   Manifest `SHA256SUMS` des Releases und verifiziert eine abgetrennte
   minisign-Signatur (das Asset `<artifact>.minisig`, ersatzweise eine alte
   `<artifact>.sig`) gegen einen eingebetteten öffentlichen Schlüssel.
4. Prüft die Signatur lokal ein zweites Mal (das schließt das Zeitfenster
   zwischen der Prüfung durch den Daemon und der Installation), installiert
   dann das Artefakt und startet den Daemon neu, damit er mit der neuen Version
   wieder hochkommt.

`--yes` ist nicht mit `--json` kombinierbar: Das Anwenden gibt interaktiv den
Fortschritt aus, keine einzelne strukturierte Antwort.

::: warning Wo Yerd liegen muss
Unter macOS aktualisiert sich die Desktop-App nur selbst, wenn sie unter
`/Applications/Yerd.app` installiert ist und du an diesem Ort Schreibrechte
hast. Installationen an anderen Orten (z. B. ein Entwicklungs-Build) werden mit
einer klaren Fehlermeldung abgelehnt, statt unbemerkt zu scheitern. Eine
[Headless-Installation](#headless-installs) hat kein App-Bundle und
aktualisiert ihre Binärdateien an Ort und Stelle, wo auch immer du sie
installiert hast.
:::

## Headless-Installationen {#headless-installs}

Eine [Headless-Installation](../../guide/headless) wird an der Datei
`yerd-install-receipt` neben ihren Binärdateien erkannt. Der Daemon liest sie
und lädt statt des Pakets der Desktop-App den Headless-Tarball für deine
Plattform (`Yerd_<OS>_<Arch>_v<ver>.headless.tar.gz`), mit denselben Prüfungen
von SHA-256 und minisign. Die CLI geht dann so vor:

1. Sie übernimmt die Update-Sperre des Installationsverzeichnisses (ein zweites,
   gleichzeitig laufendes Update stoppt, ohne etwas zu ändern), kopiert den
   Tarball in ein Staging-Verzeichnis in deinem Installationsverzeichnis, prüft
   die Signatur der Kopie erneut und entpackt diese Kopie. Danach prüft sie, ob
   das Ergebnis die nötigen Dateien enthält (`yerd`, `yerdd`, `yerd-helper`,
   unter macOS `yerd-forward`, und ein Receipt mit `headless`). Zusätzliche
   Dateien, die ein neueres Release mitbringt, werden ebenfalls akzeptiert und
   installiert, solange jede eine einfache reguläre Datei direkt in `yerd/` ist,
   deren Name aus `yerd-` gefolgt von mindestens einem weiteren Zeichen besteht,
   nur ASCII-Buchstaben, Ziffern, `.`, `_` und `-` verwendet und kein
   `.yerd-old-` enthält (für Sicherungen reserviert). Alles andere (Symlinks,
   Verzeichnisse, versteckte oder verschachtelte Namen, andere Zeichen) lässt
   das ganze Archiv scheitern.
2. Sie ersetzt jede Datei per atomarem Umbenennen und behält eine Sicherung, bis
   alle Dateien an ihrem Platz sind; schlägt ein Schritt fehl, werden die schon
   ersetzten Dateien wiederhergestellt und neu hinzugekommene entfernt. Schlägt
   die Wiederherstellung selbst fehl, sagt der Fehler das und nennt die
   Sicherungsdateien, die auf der Festplatte geblieben sind.
3. Sie startet den Daemon neu: unter Linux über den systemd-Benutzerdienst
   `yerd` (oder ersatzweise per Stop und Start), unter macOS mit einem Neustart
   an Ort und Stelle, genau wie `yerd restart daemon`, da sich der
   System-LaunchDaemon ohne root nicht neu starten lässt. Läuft der Daemon
   nicht, startet beim nächsten Mal die neue Version. Schlägt der Neustart
   fehl, endet der Befehl mit `1` und meldet, dass die neuen Dateien installiert
   sind (nichts wird zurückgerollt); führe `yerd restart daemon` aus, um sie zu
   laden.

`sudo` ist nicht nötig: Das Installationsverzeichnis gehört dir. Unter Linux
verliert `yerdd` beim Ersetzen seine Port-Capability. Nutzt du die Ports
80/443, führe danach `sudo ~/.yerd/bin/yerd elevate ports` und dann
`~/.yerd/bin/yerd restart daemon` aus: Die Capability gilt erst beim nächsten
Start von `yerdd`. Hast du mit `YERD_INSTALL_DIR` an einem anderen Ort
installiert, nutze in beiden Befehlen das `yerd` aus diesem Verzeichnis. Der
Updater gibt beide Befehle mit dem Pfad deiner Installation aus, wenn `yerdd`
die Capability hatte oder `getcap` es nicht feststellen kann.

Die CLI verweigert außerdem, bevor sie etwas ändert, wenn der Daemon zu einer
anderen Headless-Installation gehört als das `yerd`, das du ausgeführt
hast: Entweder meldet der laufende Daemon mit dem bereitgestellten Update ein
anderes Verzeichnis, oder der registrierte Daemon-Dienst (das `ExecStart=` der
systemd-Unit oder das Programm des macOS-LaunchDaemons) startet ein `yerdd` aus
einem anderen Verzeichnis. Würden die Dateien dieser Installation aktualisiert,
bliebe jener Daemon auf seiner alten Version.

Unter Linux ist eine Unit in `~/.config/systemd/user` der registrierte Dienst,
da sie eine von der Systemkonfiguration bereitgestellte Unit überdeckt. Gibt es
keine, prüft der Befehl `/etc/systemd/user/yerd.service` über den Befehl, den
systemd geladen hat (`systemctl --user show yerd`), sodass ein Drop-in, das
`ExecStart=` ersetzt, berücksichtigt wird. Ein registrierter Pfad, der ein
symbolischer Link auf das `yerdd` dieser Installation ist, wird akzeptiert. Die
System-Unit wird nicht geprüft, wenn kein systemd-Benutzermanager antwortet
oder ihr Befehl kein einfacher Pfad zu `yerdd` ist (ein Wrapper wie `env`), da
es dann nichts zu vergleichen gibt.

Die CLI verweigert ein Update, das zur jeweils anderen Installationsart gehört:
Ein `yerd` der Desktop-App, das mit einem Headless-Daemon spricht, wird
angewiesen, `yerd update --yes` der Headless-Installation auszuführen,
und ein Headless-`yerd`, das mit dem Daemon der Desktop-App spricht, wird
angewiesen, den Updater der App zu nutzen. Unter Linux laufen auch die
Paketwege (`dpkg`/`pacman`/`rpm`) nur, wenn `yerd` selbst dort liegt, wo ein
Paket es ablegt: `/usr/bin/yerd` oder ersatzweise das `/usr/lib/<dir>/yerd`
des Debian-Pakets. Eine Tarball-Installation zieht nie das Desktop-Paket nach.
Ein Receipt, das Yerd nicht lesen kann oder nicht erkennt, ist ein Fehler, kein
Grund für einen Ausweichweg: Installiere mit dem
[Installationsskript](../../guide/headless#install) neu.

## Plattformunterstützung {#platform-support}

| Plattform | Installationsweg |
| --- | --- |
| macOS (Apple Silicon) | Entpackt das `.app.tar.gz`, tauscht es in `/Applications` aus und startet den Daemon per `launchctl kickstart -k` neu. |
| Linux (`.deb`-Build) | Installiert per `dpkg -i` neu, bei Bedarf mit Rechteerhöhung über `pkexec`; startet den Daemon per `systemctl --user restart` neu (oder ersatzweise per Stop und Start, wenn es keine systemd-Benutzerinstanz gibt). |
| Linux (Arch-Build `.pkg.tar.zst`) | Installiert per `pacman -U` neu, mit derselben Rechteerhöhung und demselben Neustart wie der `.deb`-Build. |
| Linux (Fedora-Build `.rpm`) | Installiert per `rpm -U --oldpackage` neu, mit derselben Rechteerhöhung und demselben Neustart wie der `.deb`-Build. |
| Headless-Installation (Linux x86-64/arm64, macOS Apple Silicon) | Tauscht die Binärdateien aus dem `.headless.tar.gz` an Ort und Stelle aus, ohne Rechteerhöhung; startet den Daemon wie [oben](#headless-installs) beschrieben neu. |
| Intel-macOS, andere Plattformen | Es wird kein Artefakt zur Selbstaktualisierung veröffentlicht; `yerd update` meldet, dass nichts verfügbar ist. |

## Siehe auch {#see-also}

- [PHP](./php): der davon unabhängige Befehl `yerd update php [VERSION]`.
- [Konfigurationsreferenz](../configuration): der gespeicherte Schlüssel `update_channel`.
- [yerd-update](/developer/crates/yerd-update): die Logik für Kanalauflösung, Artefaktauswahl und Prüfung.
- [yerd-service-ctl](/developer/crates/yerd-service-ctl): der Schritt des Updaters, der den Daemon neu startet.
- [Daemon-Steuerung](./daemon): der separate Befehl `yerd restart daemon`.
