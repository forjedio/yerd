### yerd CLI path, node, exec and multi-call shims (keys: cli-shims-*).

cli-shims-dirs-unresolved = die yerd-Verzeichnisse lassen sich nicht ermitteln: { $error }
cli-shims-path-bin-dir-fallback = das bin-Verzeichnis von yerd
cli-shims-path-unsupported-platform = `yerd path` wird auf dieser Plattform noch nicht unterstützt; füge { $hint } manuell zum PATH hinzu
cli-shims-path-shell-undetected = deine Shell ließ sich nicht aus $SHELL erkennen. Füge dies zur Startdatei deiner Shell hinzu:
cli-shims-path-home-unset = $HOME ist nicht gesetzt
cli-shims-path-added-after-tool = { $dir } wurde zu deinem PATH hinzugefügt. Öffne ein neues Terminal, um installierte Werkzeuge zu verwenden.
cli-shims-path-file-changed = die Datei wurde seit dem Lesen auf der Festplatte geändert
cli-shims-path-already-configured = PATH ist bereits konfiguriert, nichts zu tun.
cli-shims-path-no-block = kein yerd-PATH-Block gefunden, nichts zu entfernen.
cli-shims-path-added-to = Zu { $file } hinzugefügt
cli-shims-path-removed-from = Aus { $file } entfernt
cli-shims-path-dirs-joiner = {" "}und{" "}
cli-shims-path-now-on-path = { $count ->
    [one] { $dirs } ist jetzt für neue Shells im PATH. Öffne ein neues Terminal oder führe aus:
   *[other] { $dirs } sind jetzt für neue Shells im PATH. Öffne ein neues Terminal oder führe aus:
}
cli-shims-path-open-new-terminal = Öffne ein neues Terminal, damit die Änderung wirksam wird.
cli-shims-node-daemon-unreachable = der yerd-Daemon ist nicht erreichbar, um das Node-Projekt aufzulösen; läuft er?
cli-shims-node-no-site = keine Site namens '{ $name }', führe `yerd sites` aus
cli-shims-node-missing-tool = verwaltetes { $tool } fehlt unter { $path }; installiere Node { $version } neu
cli-shims-node-exec-failed = verwaltetes { $tool } konnte nicht ausgeführt werden: { $error }
cli-shims-node-list-default = { $version } (Standard)
cli-shims-composer-missing = Composer ist nicht installiert; installiere es auf der Seite „Werkzeuge“ (oder führe `yerd install tool composer` aus)
cli-shims-no-supported-default-php = Keine unterstützte Standard-PHP-Version. Legacy-Versionen (7.4 / 8.0 / 8.1) können nicht Standard sein - installiere eine unterstützte Version (z. B. `yerd install php 8.4`) oder rufe eine Legacy-Version explizit auf, z. B. `php7.4`.
cli-shims-no-php-installed = kein PHP installiert - führe `yerd install php <version>` aus
cli-shims-exec-no-site = keine Site namens '{ $name }'; führe `yerd sites` aus, um die registrierten Sites zu sehen
cli-shims-exec-daemon-unreachable = der yerd-Daemon ist nicht erreichbar, um diese Site nachzuschlagen; läuft er?
cli-shims-exec-pinned-php-missing = diese Site ist auf PHP { $version } festgelegt, das nicht installiert ist; führe `yerd install php { $version }` aus
cli-shims-exec-resolution-failed = Ermitteln der PHP-Version fehlgeschlagen: { $error }
cli-shims-php-binary-missing = PHP-Binärdatei nicht gefunden unter { $path } ({ $error }); installiere neu mit `yerd install php`
cli-shims-exec-failed = { $path } konnte nicht ausgeführt werden: { $error }
cli-shims-debug-missing-cli-ini = Die CLI-php.ini von Yerd fehlt. Wenn Yerd läuft, starte es neu (`yerd restart daemon` oder App beenden und wieder öffnen); wenn nicht, starte Yerd (öffne die App oder starte den Hintergrunddienst). Warte, bis es fertig gestartet ist, und versuche es dann erneut
cli-shims-debug-php-binary-missing = PHP-Binärdatei nicht gefunden unter { $path } ({ $error }) - installiere neu mit `yerd install php { $version }`
cli-shims-debug-not-downloaded = Xdebug ist für PHP { $version } noch nicht heruntergeladen - führe einmal `yerd xdebug on { $version }` aus. Das aktiviert auch das Web-Debugging und startet den Pool dieser Version neu; führe danach `yerd xdebug off { $version }` aus, wenn du es nur in der CLI willst (der Download bleibt erhalten)
cli-shims-debug-not-built = Xdebug ist für PHP { $version } auf dieser Plattform nicht gebaut
cli-shims-debug-read-cli-ini-failed = die CLI-php.ini { $path } von Yerd kann nicht gelesen werden: { $error }
cli-shims-debug-already-loaded-named = Xdebug ist für PHP { $version } bereits über eine manuell registrierte Erweiterung geladen - entferne sie mit `yerd php ext remove { $version } { $name }` oder nutze das normale `php`
cli-shims-debug-already-loaded = Xdebug ist für PHP { $version } bereits über eine manuell registrierte Erweiterung geladen - entferne sie mit `yerd php ext remove { $version } <name>` (siehe `yerd php ext list`) oder nutze das normale `php`
cli-shims-debug-unsafe-ini-path = Xdebug kann nicht geladen werden: { $path } ist als ini-Wert nicht sicher (er muss gültiges UTF-8 ohne Steuerzeichen sein) - verschiebe das Datenverzeichnis von Yerd in einen Pfad ohne diese Zeichen
cli-shims-write-failed = { $path } kann nicht geschrieben werden: { $error }
cli-shims-debug-legacy = Xdebug ist für die Legacy-Version PHP { $version } (< 8.2) nicht gebaut. Verwende eine unterstützte PHP-Version.
cli-shims-debug-php-not-installed = PHP { $version } ist nicht installiert - führe `yerd install php { $version }` aus
cli-shims-php-binary-missing-version = PHP-Binärdatei nicht gefunden unter { $path } ({ $error }); installiere neu mit `yerd install php { $version }`
cli-shims-cover-pcov-legacy = pcov ist für die nicht mehr unterstützte Legacy-Version PHP { $version } (< 8.2) nicht gebaut, daher ist Code-Coverage dort nie verfügbar
cli-shims-cover-pcov-missing = pcov ist für PHP { $version } nicht installiert; installiere PHP neu oder warte auf den Download im Hintergrund
cli-shims-cover-read-cli-ini-failed = die CLI-php.ini von Yerd kann nicht gelesen werden: { $error }
cli-shims-cover-unsafe-ini-path = pcov kann nicht aktiviert werden: { $path } ist als ini-Wert nicht sicher (keine Steuerzeichen, kein `;` oder `#`, und er muss gültiges UTF-8 sein) - verschiebe das Datenverzeichnis von Yerd in einen Pfad ohne diese Zeichen
cli-shims-cover-legacy = Code-Coverage ist für PHP { $version } nicht verfügbar: pcov ist für nicht mehr unterstützte Legacy-Versionen (< 8.2) nicht gebaut. Verwende eine unterstützte PHP-Version.
cli-shims-php-not-installed = PHP { $version } ist nicht installiert; führe `yerd install php { $version }` aus
cli-shims-cli-cover-ignored = YERD_COVER=1 ignoriert ({ $reason }); Ausführung ohne Coverage
cli-shims-laravel-missing = der Laravel-Installer ist nicht installiert; installiere ihn auf der Seite „Werkzeuge“ (oder führe `yerd install tool laravel` aus)
cli-shims-wp-cli-missing = WP-CLI ist nicht installiert; installiere es auf der Seite „Werkzeuge“ (oder führe `yerd install tool wp-cli` aus)
cli-shims-wp-prepend-unavailable = der Start-Helfer für WP-CLI konnte nicht geschrieben werden ({ $error }); Unterbefehle, die WP-CLI erneut starten, können fehlschlagen. Aktualisiere WP-CLI auf 3.0 oder neuer, um das zu vermeiden
cli-shims-tool-not-installed = { $tool } ist nicht installiert
cli-shims-tool-no-node-default = es ist keine Standard-Node-Version festgelegt
cli-shims-tool-config-too-new = yerd.toml wurde von einem neueren Yerd geschrieben (Konfigurationsschema v{ $found }, dieses yerd liest v{ $current }); aktualisiere Yerd, damit seine CLI zum Daemon passt
cli-shims-tool-config-unreadable = yerd.toml konnte nicht gelesen werden: { $error }
cli-shims-tool-unavailable = { $name } ist nicht verfügbar ({ $error }); installiere es auf der Seite „Werkzeuge“ neu
cli-shims-tool-exec-failed = { $path } konnte nicht ausgeführt werden ({ $error }); installiere { $name } auf der Seite „Werkzeuge“ neu
cli-shims-service-not-installed = { $service } ist nicht installiert - führe `yerd service install { $id } <version>` aus (siehe `yerd service available`)
cli-shims-service-client-missing = `{ $name }` ist im installierten { $service }-{ $version }-Build nicht enthalten
