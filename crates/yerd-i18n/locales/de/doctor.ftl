### yerd doctor diagnoses (keys: doctor-*).

doctor-bin-not-on-path-title = Yerds bin-Verzeichnis ist nicht in deinem PATH
doctor-bin-not-on-path-detail = Ein Entwicklerwerkzeug ist installiert, aber seine Befehle werden in deiner Shell erst gefunden, wenn Yerds bin-Verzeichnis im PATH ist.
doctor-all-good-title = Alle Prüfungen bestanden
doctor-all-good-detail = Daemon, Ports, DNS, CA und PHP sehen gut aus.

doctor-proxy-unreachable-title = Ausgehender Proxy nicht erreichbar
doctor-proxy-unreachable-default = der konfigurierte Proxy
doctor-proxy-unreachable-detail = Yerds Downloads und Update-Prüfungen laufen über { $proxy }, der keine Verbindung angenommen hat.
doctor-proxy-pac-title = Automatische Proxy-Konfiguration nicht nutzbar
doctor-proxy-pac-detail = Dein System wählt den Proxy per PAC-Skript oder WPAD aus. Yerd kann das nicht auswerten und verbindet sich daher direkt. Lege den Proxy manuell fest oder starte einen lokalen PAC-fähigen Proxy wie px und richte Yerd darauf aus.

doctor-ca-not-trusted-title = Lokale CA nicht als vertrauenswürdig eingestuft
doctor-ca-not-trusted-detail = HTTPS-Sites zeigen Zertifikatswarnungen, bis der CA vertraut wird.
doctor-browser-untrusted-title = Browser vertrauen der lokalen CA nicht
doctor-browser-untrusted-detail-macos = Firefox hat einen eigenen Zertifikatsspeicher, getrennt vom System-Schlüsselbund, und zeigt daher HTTPS-Warnungen auf .{ $tld }-Sites, bis die CA dort hinzugefügt ist.
doctor-browser-untrusted-detail-other = Brave, Chrome und Firefox haben einen eigenen Zertifikatsspeicher, getrennt vom Systemspeicher, und zeigen daher HTTPS-Warnungen auf .{ $tld }-Sites, bis die CA dort hinzugefügt ist.
doctor-certutil-missing-title = Browser-Vertrauen nicht möglich (certutil fehlt)
doctor-certutil-missing-detail-macos = Browser vertrauen der lokalen CA erst, wenn certutil installiert ist: `brew install nss` (Homebrew) oder `sudo port install nss` (MacPorts). Installiere es und führe dann „Vertrauen“ erneut aus.
doctor-certutil-missing-detail-other = Browser vertrauen der lokalen CA erst, wenn certutil installiert ist: libnss3-tools (Debian/Ubuntu/Zorin), nss-tools (Fedora), nss (Arch) oder `brew install nss` (macOS). Installiere es und führe dann „Vertrauen“ erneut aus.
doctor-php-ca-title = PHP vertraut der lokalen CA nicht
doctor-php-ca-detail = HTTPS-Aufrufe aus PHP an .{ $tld }-Sites schlagen mit cURL-Fehler 60 fehl, bis das CA-Bundle neu erstellt ist. Wenn es weiter fehlschlägt, starte Yerd neu.
doctor-resolver-missing-title = Resolver nicht installiert
doctor-resolver-missing-detail = *.{ $tld } wird nicht an Yerds DNS-Responder ({ $addr }) weitergeleitet.
doctor-resolver-elsewhere-title = Resolver zeigt woandershin
doctor-resolver-elsewhere-detail = *.{ $tld } wird an { $actual } weitergeleitet, nicht an Yerds DNS-Responder ({ $addr }).
doctor-stale-resolver-title = Veralteter Resolver für .{ $tld }
doctor-stale-resolver-detail = Unter { $path } ist noch ein Yerd-Resolver für *.{ $tld } installiert, Yerd bedient aber jetzt .{ $current }.
doctor-tld-not-resolving-title = TLD wird nicht zu Yerd aufgelöst
doctor-tld-not-resolving-detail-macos = { $host } wird nicht zu diesem Rechner aufgelöst, obwohl der Resolver für *.{ $tld } auf Yerd zeigt. macOS liefert vielleicht noch eine zwischengespeicherte Antwort, oder ein VPN oder DNS-Profil übersteuert den Resolver.
doctor-tld-not-resolving-detail-other = { $host } wird nicht zu diesem Rechner aufgelöst, obwohl der Resolver für *.{ $tld } auf Yerd zeigt. Der System-Resolver umgeht ihn vielleicht: /etc/resolv.conf sollte den Stub von systemd-resolved (127.0.0.53) oder das dnsmasq von NetworkManager nennen, und ein VPN oder eine eigene DNS-Einstellung kann ihn übersteuern.

doctor-no-php-title = Keine PHP-Versionen installiert
doctor-no-php-detail = Keine Site kann ausgeliefert werden, bevor eine PHP-Version installiert ist.
doctor-default-php-missing-title = Standard-PHP nicht installiert
doctor-default-php-missing-detail = Die konfigurierte Standard-PHP-Version { $version } ist nicht installiert.
doctor-fpm-failed-title = PHP-FPM-Pool ausgefallen
doctor-fpm-failed-detail = Der FPM-Pool für PHP { $version } läuft nicht.
doctor-fpm-failed-remedy = wird von `yerd doctor fix` automatisch behoben, oder starte neu mit `yerd use { $version }`
doctor-service-failed-title = Dienst ausgefallen
doctor-service-failed-detail = Der Dienst { $service } läuft nicht.
doctor-service-failed-remedy = starte neu mit `yerd service restart { $id }`
doctor-stale-service-title = Übrig gebliebene Diensteinstellungen
doctor-stale-service-detail = { $service } ist nicht installiert, aber Yerd hat noch seine Einstellungen von einer früheren Installation, daher kann er nicht erneut über „Dienst hinzufügen“ hinzugefügt werden. „Sichere Korrekturen ausführen“ entfernt sie; seine Daten bleiben erhalten.

doctor-override-title = Dienst-Override braucht Aufmerksamkeit
doctor-override-detail-key = { $path } Zeile { $line }: { $key } - { $problem }
doctor-override-detail = { $path } Zeile { $line }: { $problem }
doctor-override-remedy = bearbeite { $path } (Yerd überschreibt die Datei nie), dann `yerd service restart { $id }`

doctor-php-update-title = PHP-Update verfügbar
doctor-php-update-detail = PHP { $version } kann auf { $latest } aktualisiert werden.
doctor-symlink-off-title = Symlink-Schutz ist aus
doctor-symlink-off-detail = Der Proxy liefert für jede Site auch Dateien aus, die über Symlinks außerhalb des eigenen Site-Ordners erreicht werden. Zusammen mit einem öffentlichen Tunnel kann das Dateien außerhalb des Site-Roots offenlegen. Aktiviere den Schutz wieder unter Einstellungen > Sicherheit in der Desktop-App.
doctor-no-sites-title = Keine Sites konfiguriert
doctor-no-sites-detail = Bisher wird nichts ausgeliefert.
doctor-no-sites-remedy = yerd park <dir>  (oder  yerd link <name> <dir>)
doctor-resolver-backup-title = Resolver-Datei ersetzt
doctor-resolver-backup-detail = Die Installation des .{ $tld }-Resolvers hat eine vorhandene /etc/resolver-Datei ersetzt; deine vorherige wurde unter { $path } gesichert. Beim Aufheben der Rechteerhöhung für den Resolver wird sie automatisch wiederhergestellt, oder du löschst die Sicherung.

doctor-dns-busy-title = Yerds DNS-Port ist belegt
doctor-dns-busy-detail = Yerd konnte seinen DNS-Port ({ $port }) nicht binden, weil ein anderer Prozess ihn belegt. Daher werden *.{ $tld }-Namen nicht über Yerd aufgelöst, bis er frei ist oder geändert wird.
doctor-dns-busy-remedy = Gib den Port frei oder ändere Yerds DNS-Port unter Einstellungen ▸ Anwendungsports und starte dann neu. Wenn du den Port geändert hast, führe „Vertrauen“ erneut aus, damit der Resolver des Systems auf den neuen zeigt.
doctor-foreign-listener-title = Ein anderer Prozess nutzt Port 80/443
doctor-foreign-listener-detail = Ein anderes Programm als Yerd lauscht auf einem privilegierten Web-Port (80/443). Yerd kann deine .{ $tld }-Sites dort erst ausliefern, wenn es beendet ist.
doctor-foreign-listener-remedy = Beende den anderen Webserver (z. B. Apache, nginx, Valet), dann `sudo yerd elevate ports`
doctor-web-unbound-title = Es werden keine Sites ausgeliefert
doctor-web-unbound-detail = Yerd konnte seine Web-Ports (HTTP { $http }, HTTPS { $https }) nicht binden, vermutlich weil ein anderer Prozess sie belegt. Daher werden keine .{ $tld }-Sites ausgeliefert.
doctor-web-unbound-remedy = Gib diese Ports frei oder ändere Yerds Ausweich-Ports unter Einstellungen ▸ Anwendungsports und starte dann den Daemon neu.
doctor-fallback-title = Privilegierte Ports nicht gebunden
doctor-fallback-detail = HTTP { $http_requested }→{ $http_bound }, HTTPS { $https_requested }→{ $https_bound }: 80/443 brauchen eine Rechteerhöhung, ausgeliefert wird auf den Ports ohne Root.
doctor-fallback-detail-redirect = { " " }Eine Yerd-Portweiterleitung ist installiert (der launchd-Port-Forwarder oder eine alte pf-Weiterleitung einer früheren Yerd-Version), aber Port 80 erreicht Yerd nicht.
doctor-fallback-detail-foreign = { " " }Etwas auf diesem Mac antwortet auf Port 80/443, ist aber nicht Yerd: entweder Yerds LAN-Forwarder (der Verbindungen vom Mac selbst ablehnt) oder ein anderer Webserver.
doctor-other-server-remedy = sudo yerd elevate ports; wenn ein anderer Webserver (Apache, nginx, Valet) 80/443 belegt, beende ihn und führe sudo yerd elevate ports erneut aus
doctor-fallback-remedy-lan = sudo yerd elevate ports  (danach für LAN-Geräte: sudo yerd elevate lan)
doctor-redirect-stale-title = Portweiterleitung ist veraltet
doctor-redirect-stale-detail = Der Port-Forwarder leitet 80→{ $http_target } und 443→{ $https_target } weiter, aber Yerd lauscht auf { $http } und { $https }. Daher schlagen HTTP und HTTPS auf diesem Mac fehl, obwohl der Daemon läuft.
doctor-redirect-stale-remedy = starte den Daemon neu, falls er kürzlich die Ports gewechselt hat, dann sudo yerd elevate ports; ist der LAN-Modus an, zusätzlich sudo yerd elevate lan
doctor-lan-stale-title = LAN-Weiterleitung ist veraltet
doctor-lan-stale-detail = Der LAN-Port-Forwarder leitet 80→{ $http_target } und 443→{ $https_target } weiter, aber Yerd lauscht auf { $http } und { $https }. Andere Geräte in deinem Netzwerk landen daher auf einem toten Port.
doctor-lan-stale-remedy = sudo yerd elevate lan (und sudo yerd elevate ports, falls auch 80/443 des Hosts veraltet sind); hält der Daemon noch einen privilegierten Port, starte ihn zuerst neu
doctor-legacy-redirect-title = Alte pf-Portweiterleitung noch installiert
doctor-legacy-redirect-detail = Die Ports 80/443 laufen noch über die pf-Weiterleitung, die eine ältere Yerd-Version installiert hat. OrbStack, Docker oder die Internetfreigabe können sie stören, und sie verhindert, dass iCloud Privat-Relay funktioniert. Führe elevate erneut aus, um zum launchd-Port-Forwarder zu wechseln.
doctor-shadowed-title = Domain von einer anderen Site beansprucht
doctor-shadowed-detail = Die Domain von { $site } wird auch von { $other } beansprucht und wurde daher aus dem Routing entfernt. Welche Site gewinnt, kann von der Reihenfolge des Verzeichnis-Scans abhängen und sich daher beim Neustart von Yerd ändern.
doctor-shadowed-remedy = mach die Domains jeder Site eindeutig mit `yerd domain remove` oder `yerd domain primary`
