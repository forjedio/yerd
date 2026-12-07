### Daemon (yerdd) services messages (keys: daemon-*).

## Services (services.rs)

daemon-services-listing-unreachable = Dienst-Distribution nicht erreichbar: { $error }
daemon-services-mongodb-feed-unreachable = Download-Feed von MongoDB nicht erreichbar: { $error }
daemon-services-mongodb-feed-timeout = Download-Feed von MongoDB nicht erreichbar: keine Antwort innerhalb von { $seconds }s
daemon-services-not-versioned = Dienst { $id } wird nicht versionsweise installiert
daemon-services-no-versions = Dienst { $id } hat keine Versionen zum Wechseln
daemon-services-not-per-site = Dienst { $id } ist kein Dienst pro Site
daemon-services-requires-site = dieser Dienst erfordert eine verknüpfte Site
daemon-services-unknown-site = unbekannte Site { $site }
daemon-services-site-not-laravel-artisan = Site { $site } ist keine Laravel-App (keine artisan-Datei)
daemon-services-site-not-laravel = Site { $site } ist keine Laravel-App
daemon-services-instance-exists = { $id } existiert bereits
daemon-services-port-reserved = Port { $port } ist bereits reserviert
daemon-services-no-free-port = kein freier Port verfügbar
daemon-services-relink-persist-failed = Konfiguration nach erneutem Verknüpfen speichern
daemon-services-no-linked-site = Instanz pro Site hat keine verknüpfte Site
daemon-services-port-in-use = Port { $port } wird bereits verwendet
daemon-services-managed-directive = { $key } wird von Yerd verwaltet: { $hint }
daemon-services-read-log-failed = Protokoll von { $id } lesen: { $error }
daemon-services-exited-unexpectedly = der Dienst wurde unerwartet beendet; Details findest du in seinen Protokollen
daemon-services-version-not-installed = keine { $name }-Version installiert - führe zuerst `yerd service install { $id }` aus
daemon-services-config-invalid = Konfiguration ist ungültig: { $error }
daemon-services-config-persist-failed = Konfiguration speichern: { $error }
daemon-services-unknown-service = unbekannter Dienst { $id }
daemon-services-unknown-type = unbekannter Diensttyp { $id }
daemon-services-no-overrides = { $name } unterstützt keine Konfigurationsüberschreibungen
daemon-services-log-tail = letzte Zeilen des Dienstprotokolls:
daemon-services-check-override = prüfe { $path } und `yerd service logs { $id }`

## Databases (db_admin.rs)

daemon-db-unknown-service = unbekannter Dienst { $id }
daemon-db-not-sql = { $service } stellt keine SQL-Datenbanken bereit
daemon-db-start-first = starte zuerst { $id } - zum Verwalten von Datenbanken muss der Server laufen
daemon-db-missing-tool = dieser { $service }-Build enthält { $tool } nicht
daemon-db-refuse-drop-system = Systemdatenbank { $name } wird nicht gelöscht
daemon-db-refuse-restore-system = Systemdatenbank { $name } wird nicht durch eine Wiederherstellung überschrieben
daemon-db-create-file-failed = { $path } erstellen: { $error }
daemon-db-open-failed = { $path } öffnen: { $error }
daemon-db-run-failed = { $path } ausführen: { $error }
daemon-db-write-failed = { $path } schreiben: { $error }
daemon-db-finalise-failed = { $path } abschließen: { $error }
daemon-db-feed-failed = { $path } einspeisen: { $error }
daemon-db-await-failed = auf { $tool } warten: { $error }
daemon-db-await-restore-failed = auf Wiederherstellung warten: { $error }
daemon-db-dump-no-pipes = Dump-Werkzeug hat keine stdio-Pipes bereitgestellt
daemon-db-restore-no-pipes = Wiederherstellungs-Client hat keine stdio-Pipes bereitgestellt
daemon-db-client-failed = der Datenbank-Client wurde mit einem Fehler beendet

## S3 buckets (s3_admin.rs)

daemon-s3-unknown-service = unbekannter Dienst { $id }
daemon-s3-start-first = starte zuerst { $service } - zum Verwalten von Buckets muss das Gateway laufen: yerd service start { $id }
daemon-s3-credentials-missing = Datei mit Zugangsdaten fehlt; starte { $id } neu
daemon-s3-build-client-failed = S3-Client erstellen: { $error }
daemon-s3-request-failed = Anfrage an das S3-Gateway fehlgeschlagen: { $error }
daemon-s3-reply-failed = Antwort des S3-Gateways fehlgeschlagen: { $error }
daemon-s3-no-error-body = S3-Gateway hat mit HTTP { $status } ohne S3-Fehlerinhalt geantwortet
daemon-s3-objects-undeletable = Objekte im Bucket { $name } konnten nicht gelöscht werden
daemon-s3-bucket-exists = ein Bucket namens { $name } existiert bereits
daemon-s3-no-bucket = kein Bucket namens { $name }

## PHP install progress (php_install.rs)

daemon-php-install-resolving = PHP { $version } wird ermittelt…
daemon-php-install-found = PHP { $version } gefunden — wird heruntergeladen…
daemon-php-install-finalising = Installation wird abgeschlossen…

## Yerd self-update (self_update.rs)

daemon-update-install-mode-unknown = Installationsart kann nicht ermittelt werden: { $error }
daemon-update-fetch-failed = Releases konnten nicht abgerufen werden (offline oder Rate-Limit erreicht)
daemon-update-up-to-date = bereits auf dem neuesten Stand — nichts bereitzustellen
daemon-update-target-vanished = intern: ermitteltes Ziel-Release ist verschwunden
daemon-update-no-artifact = kein installierbares Artefakt: { $error }
daemon-update-artifact-download-failed = Download des Artefakts fehlgeschlagen: { $error }
daemon-update-signature-download-failed = Download der Signatur fehlgeschlagen: { $error }
daemon-update-checksums-download-failed = Download der Prüfsummen fehlgeschlagen: { $error }
daemon-update-checksum-failed = Prüfsummenprüfung fehlgeschlagen: { $error }
daemon-update-signature-failed = Signaturprüfung fehlgeschlagen: { $error }
daemon-update-unsafe-filename = unsicherer Dateiname des Assets: { $name }
daemon-update-staging-dir-failed = Staging-Verzeichnis konnte nicht erstellt werden: { $error }
daemon-update-write-artifact-failed = bereitgestelltes Artefakt konnte nicht geschrieben werden: { $error }
daemon-update-write-signature-failed = bereitgestellte Signatur konnte nicht geschrieben werden: { $error }
daemon-update-config-invalid = Konfiguration ist ungültig: { $error }
daemon-update-config-save-failed = Konfiguration konnte nicht gespeichert werden: { $error }
