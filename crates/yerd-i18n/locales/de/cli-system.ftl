### yerd CLI update, uninstall and elevate output (keys: cli-system-*).

## Shared step outcomes

cli-system-step-ok = ok
cli-system-step-failed = fehlgeschlagen
cli-system-step-skipped = übersprungen (nicht konfiguriert)
cli-system-step-failed-exit = fehlgeschlagen (Exit-Code { $code })
cli-system-step-failed-signal = fehlgeschlagen (durch Signal beendet)
cli-system-helper-exited = yerd-helper wurde mit Code { $code } beendet
cli-system-helper-killed = yerd-helper wurde durch ein Signal beendet
cli-system-helper-exit-short = yerd-helper Exit-Code { $code }
cli-system-helper-killed-short = yerd-helper wurde beendet

## yerd update --yes

cli-system-update-verification-failed = Überprüfung des Updates fehlgeschlagen: { $error }
cli-system-update-unknown-kind = unbekannter Artefakttyp vom Daemon bereitgestellt
cli-system-update-applied-restarting = Update angewendet; Yerd wird neu gestartet
cli-system-update-failed = Update fehlgeschlagen: { $error }
cli-system-update-kind-headless-daemon = dieses yerd gehört zu einer anderen Installation als der Daemon (einer Headless-Installation); führe stattdessen `yerd update --yes` aus der Headless-Installation aus
cli-system-update-kind-desktop-daemon = dieses yerd ist eine Headless-Installation, aber der Daemon gehört zur Desktop-App; nutze stattdessen die Update-Funktion der Desktop-App
cli-system-update-daemon-restart-reported = Neustart des Daemons meldete: { $error } (er startet eventuell automatisch)
cli-system-update-applied-daemon-restarted = Update angewendet; der Daemon wurde mit der neuen Version neu gestartet
cli-system-update-applied-daemon-stopped = Update angewendet; der Daemon läuft nicht und verwendet die neue Version beim nächsten Start
cli-system-update-installed-restart-failed = das Update ist installiert, aber der Neustart des Daemons ist fehlgeschlagen: { $error }. Führe `yerd restart daemon` aus, um die neue Version zu laden
cli-system-update-daemon-dir-mismatch = der laufende Daemon stammt aus { $daemon_dir }, einer anderen Installation als dieses yerd ({ $own_dir }); führe stattdessen `yerd update --yes` aus dieser Installation aus. Es wurde nichts geändert
cli-system-update-service-dir-mismatch = der Daemon-Dienst führt { $yerdd } aus, aus einer anderen Installation als dieses yerd ({ $dir }); führe stattdessen `yerd update --yes` aus dieser Installation aus. Es wurde nichts geändert
cli-system-update-port-capability-reset = das Update hat die Port-Capability von yerdd zurückgesetzt; um wieder auf 80/443 zu lauschen, führe `sudo { $dir }/yerd elevate ports` und danach `{ $dir }/yerd restart daemon` aus
cli-system-update-no-boot-id = der Daemon hat keine Boot-ID gemeldet, daher lässt sich der Neustart nicht bestätigen
cli-system-update-not-in-applications = Yerd muss in /Applications liegen, um sich selbst zu aktualisieren (es liegt in { $path }); verschiebe es zuerst dorthin
cli-system-update-dir-not-writable = { $path } ist für dich nicht beschreibbar; ein Selbst-Update mit Rechteerhöhung wird noch nicht unterstützt, installiere neu aus der .dmg
cli-system-update-not-package-install = { $path } ist keine Paketinstallation (erwartet unter /usr/bin); von hier aus wird kein Systempaket installiert. Wenn es eine Headless-Installation ist, installiere sie mit dem Installationsskript neu
cli-system-update-in-progress = ein anderes Update von { $path } läuft bereits; es wurde nichts geändert
cli-system-update-pkexec-failed = privilegierte Installation (pkexec) fehlgeschlagen oder abgebrochen

## yerd uninstall

cli-system-uninstall-unix-only = `yerd uninstall` (vollständig) wird nur unter Unix (macOS/Linux) unterstützt
cli-system-uninstall-aborted = abgebrochen, es wurde nichts geändert.
cli-system-uninstall-daemon-job-failed = der Headless-Daemon-Job konnte nicht entfernt werden: { $error }. Sonst wurde nichts entfernt; behebe das und führe `yerd uninstall` erneut aus
cli-system-uninstall-residue-system-changes = Systemänderungen durch `yerd elevate` (CA-Vertrauen, DNS-Resolver, Ports), siehe die oben ausgegebenen manuellen Schritte
cli-system-uninstall-removed-path-entry = PATH-Eintrag aus { $path } entfernt
cli-system-uninstall-removed = { $path } entfernt
cli-system-uninstall-removed-symlink = symbolischen Link { $path } entfernt
cli-system-uninstall-no-passwd-entry = der aufrufende Benutzer (uid { $uid }) lässt sich nicht ermitteln, kein passwd-Eintrag
cli-system-uninstall-no-home = dein Home-Verzeichnis lässt sich nicht ermitteln ($HOME ist nicht gesetzt)
cli-system-uninstall-no-helper = yerd-helper wurde nicht gefunden, um die Systemänderungen rückgängig zu machen: { $error }
cli-system-uninstall-step-remove-ca = CA aus dem System-Zertifikatsspeicher entfernen
cli-system-uninstall-step-remove-resolver = DNS-Resolver-Eintrag für *.{ $tld } entfernen
cli-system-uninstall-resolver-scan-failed = Die Resolver-Dateien von Yerd konnten nicht aufgelistet werden, daher wurde nur der Resolver der eingestellten TLD entfernt: { $error }
cli-system-uninstall-step-remove-forwarder = Port-Weiterleitung entfernen
cli-system-uninstall-step-remove-lan-forwarder = LAN-Port-Weiterleitung entfernen
cli-system-uninstall-step-remove-daemon-job = Headless-Daemon-Job entfernen
cli-system-uninstall-residue-ca-unknown = eine yerd-CA ist eventuell noch im System-Zertifikatsspeicher (ihr Zertifikat lag nicht auf der Festplatte, um sie zu identifizieren); entferne sie manuell: { $hint }
cli-system-uninstall-system-job-refusal = der Daemon ist als launchd-Systemjob registriert; führe `sudo { $yerd } uninstall` aus
cli-system-uninstall-linger-note = Hinweis: Linger bleibt für { $user } aktiviert; deaktiviere es mit `sudo loginctl disable-linger { $user }`, wenn nichts anderes es braucht
cli-system-uninstall-residue-user-service = Stoppen und Deaktivieren des yerd-Benutzerdienstes ({ $error })
cli-system-uninstall-residue-deb = systemweit installierte Binärdateien (eine .deb-Installation), entferne sie mit: sudo apt purge yerd
cli-system-uninstall-residue-system-binaries = Binärdateien in einem Systempfad, entferne sie mit deinem Paketmanager
cli-system-uninstall-needs-confirmation = Deinstallation ohne Bestätigung verweigert; führe den Befehl mit --yes erneut aus, um ohne Rückfrage fortzufahren.
cli-system-uninstall-confirm-prompt = yerd deinstallieren? Gib 'ja' ein, um zu bestätigen:
cli-system-uninstall-header = Dies deinstalliert yerd für den Benutzer '{ $user }'. Entfernt werden:
cli-system-uninstall-item-config = Konfiguration: { $path }
cli-system-uninstall-item-data = Daten:         { $path }  (Zertifikate, installierte PHP-Versionen, Werkzeuge, Downloads)
cli-system-uninstall-item-cache = Cache:         { $path }
cli-system-uninstall-item-path-entry = der yerd-PATH-Eintrag aus den Startdateien deiner Shell
cli-system-uninstall-item-service = der yerd-Daemon-Dienst und die Binärdateien yerd / yerdd / yerd-helper / yerd-forward
cli-system-uninstall-item-system = Systemänderungen durch `yerd elevate` (CA-Vertrauen, DNS-Resolver, Ports)
cli-system-uninstall-ca-hint-macos = öffne die Schlüsselbundverwaltung → System und lösche das Zertifikat 'Yerd Local CA'
cli-system-uninstall-ca-hint-linux = entferne die CA von yerd aus deinen Vertrauensankern und führe dann `sudo update-ca-certificates --fresh` (oder `update-ca-trust`) aus
cli-system-uninstall-warning-not-root = WARNUNG: läuft nicht als root (sudo).
cli-system-uninstall-warning-body =
    Die Systemänderungen durch `yerd elevate` brauchen root, um rückgängig gemacht zu werden,
    und lassen sich NICHT mehr rückgängig machen, wenn yerd deinstalliert ist (die Binärdatei fehlt dann).
    Sie bleiben bestehen. Brich entweder ab und führe `sudo yerd uninstall` aus,
    oder entferne sie danach manuell:
cli-system-uninstall-manual-ca = CA-Vertrauen: { $hint }
cli-system-uninstall-ca-fingerprint = SHA-256-Fingerabdruck der yerd-CA: { $fingerprint }
cli-system-uninstall-manual-ports-linux = Ports:        die setcap-Berechtigung entfällt automatisch, wenn yerdd gelöscht wird
cli-system-uninstall-done = yerd wurde deinstalliert.
cli-system-uninstall-done-with-leftovers = yerd wurde deinstalliert, einige Reste musst du manuell entfernen:
cli-system-uninstall-open-new-terminal = Öffne ein neues Terminal, damit die PATH-Änderung wirksam wird.

## yerd elevate

cli-system-elevate-unix-only = elevate wird nur unter Unix (macOS/Linux) unterstützt
cli-system-elevate-needs-root = elevate muss als root laufen, versuche: sudo yerd elevate
cli-system-elevate-failed = fehlgeschlagen: { $error }
cli-system-elevate-browser-trust = Browser-Vertrauen (Brave / Chrome / Firefox)
cli-system-elevate-certutil-missing = certutil nicht gefunden - die Browser wurden nicht aktualisiert.
cli-system-elevate-certutil-install = installiere es und führe dann `sudo yerd elevate trust` erneut aus:
cli-system-elevate-browser-removed = aus { $succeeded }/{ $attempted } Browser-Zertifikatsspeicher(n) entfernt.
cli-system-elevate-browser-none = noch kein Browser-Zertifikatsspeicher gefunden - starte deinen Browser einmal und führe dann `sudo yerd elevate trust` erneut aus.
cli-system-elevate-browser-trusted = in { $succeeded }/{ $attempted } Browser-Zertifikatsspeicher(n) als vertrauenswürdig eingetragen.
cli-system-elevate-browser-unexpected = unerwartete Antwort beim Aktualisieren des Browser-Vertrauens: { $response }
cli-system-elevate-browser-unreachable = der Daemon war nicht erreichbar, um das Browser-Vertrauen zu aktualisieren (läuft er?).
cli-system-elevate-caps-not-dropped = Capabilities können nicht automatisch entfernt werden.
cli-system-elevate-caps-manual = führe bei Bedarf manuell aus: sudo setcap -r { $yerdd }
cli-system-elevate-restart-for-ports = starte den yerd-Daemon (als dein Benutzer) neu, damit 80/443 wirksam werden.
cli-system-elevate-setcap-reset-note = Hinweis: Paket-Updates setzen setcap zurück, führe dann `elevate ports` erneut aus.
cli-system-elevate-forwarder-live = die Port-Weiterleitung ist jetzt aktiv; kein Neustart des Daemons nötig.
cli-system-elevate-redirects-drop-port = die HTTP→HTTPS-Weiterleitungen sicherer Sites lassen den Port :{ $port } in wenigen Sekunden weg.
cli-system-elevate-forwarder-not-reaching = installiert, aber die Ports 80/443 erreichen Yerd noch nicht; wenn ein anderer Webserver (Apache, nginx, Valet) 80/443 belegt, stoppe ihn und führe `sudo yerd elevate ports` erneut aus; siehe `yerd doctor`
cli-system-elevate-lan-forwarder-live = die LAN-Port-Weiterleitung ist jetzt aktiv; andere Geräte erreichen 80/443 unter { $ip }.
cli-system-elevate-your-lan-ip = deiner LAN-IP
cli-system-elevate-provided = bereits durch die Systemkonfiguration bereitgestellt
cli-system-elevate-skipped-unsupported = übersprungen (auf diesem Host nicht unterstützt)
cli-system-elevate-linux-resolver-needs = Die Resolver-Einrichtung unter Linux erfordert systemd-resolved oder NetworkManager mit installiertem dnsmasq und nmcli.
cli-system-elevate-helper-exited = yerd-helper wurde mit Status { $code } beendet
cli-system-elevate-helper-signal = yerd-helper wurde durch ein Signal beendet
cli-system-elevate-dns-health-unknown = der DNS-Zustand von Yerd ließ sich vor der Resolver-Rechteerhöhung nicht prüfen: { $error }
cli-system-elevate-dns-unbound = Yerd stellt kein DNS bereit, weil Port { $port } nicht gebunden werden konnte; gib diesen Port frei oder ändere dns_port und starte Yerd dann neu, bevor du den Resolver einrichtest
cli-system-elevate-ports-no-revert = Ports lassen sich nicht zurücksetzen
cli-system-elevate-no-web-ports-fallback = Yerd stellt noch keine Web-Ports bereit (sie konnten nicht gebunden werden); lege funktionierende Ausweich-Ports fest und starte neu, bevor du die Rechte erhöhst
cli-system-elevate-lan-no-revert = lan muss unter Linux nicht zurückgesetzt werden (setcap bleibt; führe `yerd lan disable` aus)
cli-system-elevate-no-web-ports = Yerd stellt noch keine Web-Ports bereit; lege funktionierende Ports fest und starte neu, bevor du die Rechte erhöhst
cli-system-elevate-lan-ip-unknown = LAN-IP unbekannt; führe zuerst `yerd lan enable` aus (und prüfe `yerd lan status`)
cli-system-elevate-ports-remedy = starte ihn neu (`yerd restart daemon`), damit er seine Ports ohne root bindet, und führe dann `sudo yerd elevate ports` erneut aus; ist der LAN-Modus aktiv, führe auch `sudo yerd elevate lan` erneut aus
cli-system-elevate-lan-remedy = starte ihn neu (`yerd restart daemon`), damit er seine Ports ohne root bindet, und führe dann `sudo yerd elevate lan` erneut aus (und `sudo yerd elevate ports`, falls die Host-Weiterleitung seit dem Neustart nicht aktualisiert wurde)
cli-system-elevate-needs-user-account = führe elevate über sudo (oder die App) aus deinem Benutzerkonto aus
cli-system-elevate-declined-trust = yerd-helper hat abgelehnt: er hat sich geweigert, ein Zertifikat zu entfernen, das er nicht als das von yerd bestätigen konnte (oder die Eingabe war ungültig)
cli-system-elevate-declined = yerd-helper hat abgelehnt: die Anfrage war ungültig (siehe seine Meldung oben)
cli-system-elevate-legacy-ports-removed = die alte pf-Port-Weiterleitung wurde entfernt; führe `sudo yerd elevate ports` aus, um 80/443 auf diesem Mac wiederherzustellen
cli-system-elevate-legacy-lan-removed = die alte pf-LAN-Weiterleitung wurde entfernt; führe `sudo yerd elevate lan` aus, um den LAN-Zugriff auf 80/443 wiederherzustellen
cli-system-elevate-privileged-port-held = der Daemon belegt direkt einen privilegierten Port (http { $http }, https { $https }); { $remedy }
cli-system-elevate-describe-trust = lokaler CA im Systemspeicher vertrauen
cli-system-elevate-describe-untrust = lokale CA aus dem Systemspeicher entfernen
cli-system-elevate-describe-resolver = *.{ $tld } → { $addr } leiten
cli-system-elevate-describe-resolver-restore = deinen vorherigen *.{ $tld }-Resolver wiederherstellen (oder die Route von yerd entfernen, falls keiner gesichert wurde)
cli-system-elevate-describe-resolver-remove = Route für *.{ $tld } entfernen
cli-system-elevate-describe-setcap = yerdd cap_net_bind_service gewähren
cli-system-elevate-describe-noop = (keine Aktion)
cli-system-elevate-describe-forwarder = launchd-Port-Weiterleitung 80→{ $http }, 443→{ $https } installieren
cli-system-elevate-describe-forwarder-remove = Port-Weiterleitung entfernen
cli-system-elevate-describe-lan-setcap = yerdd cap_net_bind_service gewähren (wie bei ports)
cli-system-elevate-describe-lan-forwarder = launchd-LAN-Port-Weiterleitung 80→{ $http }, 443→{ $https } installieren
cli-system-elevate-describe-lan-forwarder-remove = LAN-Port-Weiterleitung entfernen
cli-system-elevate-start-daemon-first = starte zuerst den yerd-Daemon und versuche es dann erneut
cli-system-elevate-no-current-exe = aktuelle ausführbare Datei lässt sich nicht ermitteln: { $error }
cli-system-elevate-exe-no-parent = aktuelle ausführbare Datei hat kein übergeordnetes Verzeichnis
cli-system-elevate-stat-failed = { $path } lässt sich nicht abfragen (stat): { $error }
cli-system-elevate-run-failed = { $path } lässt sich nicht ausführen: { $error }
cli-system-elevate-not-owned = { $path } gehört nicht uid { $uid }; ihm wird nicht vertraut
cli-system-elevate-world-writable = { $path } ist für Gruppe/alle beschreibbar; ihm wird nicht vertraut

cli-system-tld-needs-root = Das Ändern der TLD bearbeitet die DNS-Einstellungen des Systems und muss als root laufen, versuche: sudo yerd tld set <name>
cli-system-tld-reset-needs-root = Das Ändern der TLD bearbeitet die DNS-Einstellungen des Systems und muss als root laufen, versuche: sudo yerd tld reset
cli-system-tld-invalid = „{ $tld }“ ist keine gültige TLD: Verwende ein einzelnes Label aus Buchstaben, Ziffern und Bindestrichen
cli-system-tld-public = .{ $tld } ist eine öffentliche Top-Level-Domain; wähle einen privaten Namen wie yerd
cli-system-tld-reserved = .{ $tld } ist ein Name für Sonderzwecke, den Browser und Resolver nicht wie eine normale TLD behandeln; wähle einen anderen Namen
cli-system-tld-numeric = .{ $tld } sieht wie eine Zahl aus, daher würden Browser Site-Namen darunter als IP-Adressen lesen; wähle einen Namen mit Buchstaben
cli-system-tld-punycode = .{ $tld } ist ein IDNA-Name (xn--), den Yerd nicht unterstützt; wähle einen einfachen Namen wie yerd
cli-system-tld-checking = Prüfe, ob Yerd auf .{ $tld } wechseln kann
cli-system-tld-install = Leite *.{ $tld } an Yerds DNS-Responder ({ $addr }) weiter
cli-system-tld-uninstall = Entferne den Resolver für *.{ $tld }
cli-system-tld-commit = Stelle Yerd auf .{ $tld } um und starte es neu
cli-system-tld-done = Yerd bedient Sites jetzt unter *.{ $tld }. Führe `yerd doctor` aus, um die Namensauflösung zu prüfen.
cli-system-tld-restart-unconfirmed = Yerd ist auf .{ $tld } umgestellt, der Neustart wurde aber nicht bestätigt ({ $cause }); führe `yerd doctor` aus
cli-system-tld-outcome-unknown = Der Daemon hat nach der Umstellung nicht mehr geantwortet, daher ist unklar, ob sich die TLD geändert hat; führe `yerd doctor` aus
cli-system-tld-rolling-back = Kehre zu .{ $tld } zurück
cli-system-tld-rolled-back = Nichts wurde geändert: Yerd bedient weiterhin .{ $tld }
cli-system-tld-rollback-incomplete = Das Zurücksetzen wurde nicht vollständig abgeschlossen; führe `yerd doctor` und dann `sudo yerd elevate resolver` aus
cli-system-tld-busy = Eine andere TLD-Änderung läuft bereits; warte, bis sie fertig ist, und versuche es dann erneut
cli-system-tld-lock-failed = Die Sperre für die TLD-Änderung { $path } konnte nicht gesetzt werden: { $error }
cli-system-tld-lock-unsafe = Die Sperre für die TLD-Änderung { $path } wird nicht verwendet: sie ist keine reguläre Datei, die root gehört
cli-system-tld-interrupted = Unterbrochen: Die TLD-Änderung wird abgeschlossen oder zurückgesetzt, bitte warte
cli-system-tld-stage-timeout = der Daemon hat nicht innerhalb von { $seconds } Sekunden geantwortet
cli-system-tld-already-switched = Der Daemon bedient bereits .{ $tld }, daher wird nichts zurückgesetzt
