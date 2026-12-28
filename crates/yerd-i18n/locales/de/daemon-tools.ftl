### Daemon (yerdd) tools messages (keys: daemon-*).

daemon-tools-error-download = Download fehlgeschlagen: { $detail }
daemon-tools-error-integrity = Integritätsprüfung fehlgeschlagen: { $detail }
daemon-tools-error-unpack = Entpacken fehlgeschlagen: { $detail }
daemon-tools-error-unsupported-host = { $tool } ist für diese Plattform nicht verfügbar
daemon-tools-error-needs-php = { $tool } (erfordert ein installiertes PHP) ist für diese Plattform nicht verfügbar
daemon-tools-error-needs-composer = { $tool } (installiere zuerst Composer) ist für diese Plattform nicht verfügbar
daemon-tools-error-unknown = unbekanntes Werkzeug { $id }

daemon-tools-installing = { $tool } wird installiert…
daemon-tools-installed = { $tool } installiert
daemon-tools-install-error = Fehler: { $error }
daemon-tools-fetching-release = Release-Infos für { $tool } werden abgerufen…
daemon-tools-downloading = { $asset } wird heruntergeladen…
daemon-tools-installed-version = { $tool } { $version } installiert
daemon-tools-extracting = Wird entpackt…

daemon-tools-node-resolving = Node { $selector } wird ermittelt
daemon-tools-node-downloading = { $asset } wird heruntergeladen
daemon-tools-node-verifying = SHA-256 wird geprüft
daemon-tools-node-unpacking = Wird entpackt

daemon-tools-rustup-no-home = dein Home-Verzeichnis kann nicht ermittelt werden
daemon-tools-rustup-updating = Stabile Rust-Toolchain wird mit { $rustup } aktualisiert…
daemon-tools-rustup-init-missing = rustup-init ist fertig, aber { $path } fehlt
daemon-tools-rustup-downloading-init = rustup-init wird heruntergeladen…
daemon-tools-rustup-verifying = Wird geprüft…
daemon-tools-rustup-running-init = rustup-init wird ausgeführt (stable, Standardprofil)…

daemon-tools-go-missing = Go ist nicht installiert. Laravel Go braucht Go { $min } oder neuer: Führe `yerd install tool go` aus oder klicke in Yerds Werkzeugen auf der Go-Karte auf „Installieren“.
daemon-tools-go-path-unknown = Yerd konnte den PATH deiner Login-Shell nicht lesen und kann daher nicht sagen, welches Go die Site nutzen wird. Laravel Go braucht { $min } oder neuer; `yerd install tool go` installiert eines, das immer Vorrang hat.
daemon-tools-go-version-unknown = Yerd konnte die Version des Go unter { $path } nicht lesen. Laravel Go braucht { $min } oder neuer; falls die Site nicht startet, führe `yerd install tool go` aus.
daemon-tools-go-managed-too-old = Yerds Go { $version } ist älter als { $min }, das Laravel Go braucht. Führe `yerd install tool go` aus, um es zu aktualisieren (oder nutze „Aktualisieren“ in der Go-Zeile in Yerds Werkzeugen, sobald dort ein Update angezeigt wird).
daemon-tools-go-external-too-old = Go { $version } unter { $path } installiert, benötigt wird { $min } oder neuer. Führe `yerd install tool go` aus oder klicke in Yerds Werkzeugen auf der Go-Karte auf „Go installieren“; Yerds Go steht im PATH davor.
daemon-tools-go-create-fix = klicke unter „Neue Site“ oder in den Werkzeugen auf „Go installieren“, oder führe `yerd install tool go` aus.
daemon-tools-go-create-missing = Go ist nicht installiert. Laravel Go braucht Go { $min } oder neuer: Klicke unter „Neue Site“ oder auf der Go-Karte in den Werkzeugen auf „Go installieren“, oder führe `yerd install tool go` aus.
daemon-tools-go-create-path-unknown = Yerd konnte den PATH deiner Login-Shell nicht lesen, um Go zu finden. Laravel Go braucht { $min } oder neuer: { $fix }
daemon-tools-go-create-version-unknown = Yerd konnte die Version des Go unter { $path } nicht lesen. Laravel Go braucht { $min } oder neuer: { $fix }
daemon-tools-go-create-managed-too-old = Go { $version } installiert, benötigt wird { $min } oder neuer: Klicke unter „Neue Site“ auf „Go aktualisieren“, nutze „Aktualisieren“ in der Go-Zeile in Yerds Werkzeugen, oder führe `yerd install tool go` aus.
daemon-tools-go-create-external-too-old = Go { $version } unter { $path } installiert, benötigt wird { $min } oder neuer: Klicke unter „Neue Site“ oder in den Werkzeugen auf „Go installieren“ (Yerds Go steht im PATH davor), oder führe `yerd install tool go` aus.

daemon-tools-laravel-cli-version-mismatch = die heruntergeladene Laravel CLI meldet Version { $reported }, erwartet wurde { $version }
daemon-tools-laravel-cli-install-failed = Laravel CLI konnte nicht installiert werden: { $error }
daemon-tools-laravel-cli-go-fix = klicke unter „Neue Site“ auf „Laravel CLI aktualisieren“, oder führe `yerd install tool laravel-cli` aus (oder nutze „Aktualisieren“ in der Laravel-CLI-Zeile in Yerds Werkzeugen, sobald dort ein Update angezeigt wird).
daemon-tools-laravel-cli-too-old = Laravel CLI { $version } installiert, für Laravel Go wird { $min } oder neuer benötigt: { $fix }
daemon-tools-laravel-cli-version-unknown = Yerd konnte die Version der Laravel CLI nicht lesen. Laravel Go braucht { $min } oder neuer: { $fix }

daemon-adminer-not-installed = Adminer ist nicht installiert. Führe `yerd install tool adminer` aus oder klicke in Yerds Werkzeugen auf der Adminer-Karte auf „Installieren“.
daemon-adminer-unsupported = Adminer kann diese Datenbank-Engine nicht öffnen. Nutze stattdessen ihren eigenen Client, zum Beispiel `clickhouse-client`.
daemon-adminer-not-routed = Adminer ist installiert, aber Yerd konnte die Dateien, die es zum Ausliefern braucht, nicht schreiben (siehe Daemon-Log). Installiere es mit `yerd install tool adminer` neu.
daemon-adminer-files-failed = Adminer wurde heruntergeladen, aber Yerd konnte die Dateien, die es zum Ausliefern braucht, nicht schreiben (siehe Daemon-Log), deshalb wird es noch nicht ausgeliefert. Führe `yerd install tool adminer` aus, um es erneut zu versuchen.
daemon-adminer-domain-in-use = { $domain } wird von { $owner } verwendet, deshalb wird Adminer dort nicht ausgeliefert. Gib Adminer mit `yerd adminer domain <domain>` oder in der Adminer-Zeile in Yerds Werkzeugen eine andere Domain.
daemon-adminer-php-missing = Adminer läuft mit deiner Standard-PHP-Version ({ $php }), die nicht installiert ist. Installiere sie mit `yerd install php { $php }`.
daemon-adminer-invalid-database = ungültiger Datenbankname { $name }: { $detail }
daemon-adminer-unreachable = Yerds Web-Proxy läuft nicht oder .{ $tld }-Namen werden nicht aufgelöst, deshalb kann Adminer nicht geöffnet werden. Führe `yerd doctor` aus, um den Grund zu sehen.
daemon-web-tool-invalid-domain = { $domain } kann nicht als Domain für ein Web-Tool verwendet werden: { $detail }
daemon-web-tool-wildcard-domain = die Domain eines Web-Tools kann keine Wildcard sein
daemon-web-tool-domain-claimed = { $domain } wird bereits von { $owner } verwendet. Wähle eine Domain, die keine Site und kein Proxy nutzt.
