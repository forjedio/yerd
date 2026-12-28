### Daemon (yerdd) services messages (keys: daemon-*).

## Services (services.rs)

daemon-services-listing-unreachable = Dienst-Distribution nicht erreichbar: { $error }
daemon-services-mongodb-feed-unreachable = Download-Feed von MongoDB nicht erreichbar: { $error }
daemon-services-mongodb-feed-timeout = Download-Feed von MongoDB nicht erreichbar: keine Antwort innerhalb von { $seconds }s
daemon-services-clickhouse-feed-rate-limited = ClickHouse-Versionen konnten nicht aufgelistet werden: GitHub hat die Anfrage abgelehnt, weil dieses Netzwerk seine 60 nicht authentifizierten Anfragen pro Stunde aufgebraucht hat; versuche es später erneut
daemon-services-clickhouse-feed-unreachable = ClickHouse-Versionen auf GitHub nicht erreichbar: { $error }
daemon-services-clickhouse-feed-timeout = ClickHouse-Versionen auf GitHub nicht erreichbar: keine Antwort innerhalb von { $seconds }s
daemon-services-elasticsearch-feed-unreachable = Elasticsearch-Downloads von Elastic nicht erreichbar: { $error }
daemon-services-elasticsearch-feed-timeout = Elasticsearch-Downloads von Elastic nicht erreichbar: keine Antwort innerhalb von { $seconds }s
daemon-services-downgrade-refused = { $name } kann nicht von { $current } auf { $target } zurückgehen: Sein Datenordner wurde von der neueren Version geschrieben. Installiere einen neueren { $major }.x-Patch oder wechsle stattdessen zu einer anderen Hauptversion.
daemon-services-not-versioned = Dienst { $id } wird nicht versionsweise installiert
daemon-services-no-versions = Dienst { $id } hat keine Versionen zum Wechseln
daemon-services-not-per-site = Dienst { $id } ist kein Dienst pro Site
daemon-services-requires-site = dieser Dienst erfordert eine verknüpfte Site
daemon-services-unknown-site = unbekannte Site { $site }
daemon-services-site-not-laravel-artisan = Site { $site } ist keine Laravel-App (keine artisan-Datei)
daemon-services-site-not-laravel = Site { $site } ist keine Laravel-App
daemon-services-instance-exists = { $id } existiert bereits
daemon-services-instance-stale = { $name } hat noch Einstellungen von einer früheren Installation. Öffne „Diagnose“ und wähle „Sichere Korrekturen ausführen“ (oder führe `yerd doctor fix` aus), um sie zu entfernen, und füge { $name } dann erneut hinzu.
daemon-services-port-reserved = Port { $port } ist bereits reserviert
daemon-services-no-free-port = kein freier Port verfügbar
daemon-services-relink-persist-failed = Konfiguration nach erneutem Verknüpfen speichern
daemon-services-no-linked-site = Instanz pro Site hat keine verknüpfte Site
daemon-services-port-in-use = Port { $port } wird bereits verwendet
daemon-services-no-secondary-port = Dienst { $id } hat keinen nativen Port, der sich setzen lässt
daemon-services-native-port-zero = Der native Port darf nicht 0 sein
daemon-services-managed-directive = { $key } wird von Yerd verwaltet: { $hint }
daemon-services-read-log-failed = Protokoll von { $id } lesen: { $error }
daemon-services-exited-unexpectedly = der Dienst wurde unerwartet beendet; Details findest du in seinen Protokollen
daemon-services-version-not-installed = keine { $name }-Version installiert - führe `yerd service install { $id } <version>` aus (siehe `yerd service available`)
daemon-services-update-none = { $id } ist bereits auf dem neuesten Patch seiner Release-Linie
daemon-services-update-rollback-failed = Die vorherige Version { $version } konnte ebenfalls nicht neu gestartet werden
daemon-services-update-config-changed = Die konfigurierte Version von { $id } hat sich während des Updates geändert, daher wurde nichts umgestellt; führe das Update erneut aus
daemon-services-update-restore-failed = Die konfigurierte Version konnte nicht auf { $previous } zurückgesetzt werden; sie lautet weiterhin { $version }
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
daemon-db-dump-read-failed = Ausgabe von { $tool } lesen: { $error }
daemon-db-finalise-failed = { $path } abschließen: { $error }
daemon-db-feed-failed = { $path } einspeisen: { $error }
daemon-db-await-failed = auf { $tool } warten: { $error }
daemon-db-await-restore-failed = auf Wiederherstellung warten: { $error }
daemon-db-dump-no-pipes = Dump-Werkzeug hat keine stdio-Pipes bereitgestellt
daemon-db-restore-no-pipes = Wiederherstellungs-Client hat keine stdio-Pipes bereitgestellt
daemon-db-client-failed = der Datenbank-Client wurde mit einem Fehler beendet
daemon-db-refuse-import-system = Import in die Systemdatenbank { $name } wird verweigert
daemon-db-source-not-file = { $path } ist keine Datei
daemon-db-source-not-gzip = { $path } endet auf .gz, ist aber keine gzip-Datei
daemon-db-source-not-sql = { $path } enthält keinen SQL-Text (leer oder binär)
daemon-db-busy = für { $name } läuft bereits ein anderer Vorgang
daemon-db-part-cleanup-failed = Der Snapshot wurde gespeichert, aber seine temporäre Datei { $path } konnte nicht entfernt werden: { $error }
daemon-db-source-sniff-budget = { $path } wurde abgelehnt, bevor etwas lief: Das erste MiB entpackt sich zu weniger als 8 KiB, daher konnte der Inhalt nicht geprüft werden
daemon-db-not-found = Die Datenbank { $name } existiert nicht
daemon-db-source-unexpected-gzip = { $path } ist gzip-komprimiert; benenne die Datei so um, dass sie auf .gz endet
daemon-db-decompress-failed = { $path } entpacken: { $error }
daemon-db-progress-read = { $done } von { $total } gelesen
daemon-db-progress-written = { $done } geschrieben
daemon-db-partial-restore = { $name } ist möglicherweise nur teilweise wiederhergestellt
daemon-db-snapshot-name-empty = Der Snapshot-Name darf nicht leer sein
daemon-db-snapshot-name-too-long = Der Snapshot-Name darf höchstens 64 Zeichen lang sein
daemon-db-snapshot-name-bad-start = Der Snapshot-Name muss mit einem Buchstaben oder einer Ziffer beginnen
daemon-db-snapshot-name-bad-char = Der Snapshot-Name enthält ein ungültiges Zeichen { $char }; verwende nur Buchstaben, Ziffern, - und _
daemon-db-snapshot-db-unsafe = Der Datenbankname { $name } kann nicht als Snapshot-Ordner verwendet werden
daemon-db-snapshot-invalid-id = keine gültige Snapshot-ID
daemon-db-snapshot-exists = Snapshot { $id } existiert bereits
daemon-db-snapshot-not-found = kein Snapshot { $id }
daemon-db-snapshot-saved = Snapshot { $id } gespeichert ({ $size })
daemon-db-snapshot-pruned = { $count } alte(r) Snapshot(s) entfernt
daemon-db-snapshot-prune-failed = alte Snapshots konnten nicht entfernt werden: { $error }
daemon-db-safety-snapshot-saved = Aktueller Stand von { $name } als Snapshot { $id } gespeichert
daemon-db-safety-snapshot-failed = vor dem Wiederherstellen konnte kein Snapshot von { $name } gespeichert werden, daher wurde nichts geändert: { $error }. Mit der yerd-CLI stellst du mit `--no-snapshot` ohne ihn wieder her
daemon-db-safety-snapshot-kept = der vorherige Stand ist als Snapshot { $id } gespeichert
daemon-db-snapshot-dir-failed = { $path } anlegen: { $error }
daemon-db-snapshot-list-failed = { $path } auflisten: { $error }
daemon-db-snapshot-delete-failed = { $path } löschen: { $error }
daemon-db-snapshot-keep-invalid = Die Anzahl aufzubewahrender Snapshots muss mindestens 1 sein
daemon-db-no-import = Sicherungen von { $service } sind native .zip-Archive: SQL-Dumps lassen sich dafür weder importieren noch schreiben
daemon-db-native-restore-replaces = ein { $service }-Archiv ersetzt die ganze Datenbank; stelle es mit Ersetzen wieder her
daemon-db-refuse-default = { $name }, die Standarddatenbank von { $service }, wird weder gelöscht noch überschrieben
daemon-db-reserved-name = { $name } endet auf "__yerd_old", das { $service } bei Wiederherstellungen für die ersetzte Datenbank nutzt; wähle einen anderen Namen
daemon-db-restore-old-exists = Eine Datenbank namens { $name } existiert bereits, übrig von einer früheren Wiederherstellung; prüfe ihren Inhalt und lösche sie, dann stelle erneut wieder her
daemon-db-restore-rollback-failed = Die vorherigen Daten konnten nicht zurückverschoben werden und liegen in der Datenbank { $name }
daemon-db-restore-move-aside-failed = { $name } konnte vor der Wiederherstellung nicht beiseitegelegt werden; nichts wurde geändert
daemon-db-restore-moved-despite-error = der Server meldete einen Fehler, aber die Daten wurden verschoben und liegen in der Datenbank { $name }
daemon-db-restore-move-aside-unknown = konnte nicht feststellen, ob { $db } nach { $name } verschoben wurde; prüfe beide Datenbanken
daemon-db-restore-partial-drop-failed = die teilweise wiederhergestellte Datenbank { $name } konnte nicht gelöscht werden
daemon-db-restore-old-kept = die vorherigen Daten liegen eventuell noch in der Datenbank { $name }
daemon-db-restore-old-drop-failed = Die Wiederherstellung ist fertig, aber die vorherige Kopie { $name } konnte nicht gelöscht werden; lösche sie, sobald du sie geprüft hast
daemon-db-source-not-archive = { $path } ist kein { $service }-Sicherungsarchiv (.zip)
daemon-db-path-not-utf8 = { $path } ist kein gültiger UTF-8-Pfad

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
daemon-update-unverified = Update-Informationen konnten nicht überprüft werden: Die Daten des Update-Servers passten nicht zu ihrer Signatur. Versuche es in ein paar Minuten erneut.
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
