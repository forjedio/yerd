### Daemon (yerdd) services messages (keys: daemon-*).

## Services (services.rs)

daemon-services-listing-unreachable = kan de servicedistributie niet bereiken: { $error }
daemon-services-mongodb-feed-unreachable = kan de downloadfeed van MongoDB niet bereiken: { $error }
daemon-services-mongodb-feed-timeout = kan de downloadfeed van MongoDB niet bereiken: geen antwoord binnen { $seconds } s
daemon-services-clickhouse-feed-rate-limited = kan de ClickHouse-versies niet ophalen: GitHub weigerde het verzoek omdat dit netwerk zijn 60 niet-geauthenticeerde verzoeken per uur heeft opgebruikt; probeer het later opnieuw
daemon-services-clickhouse-feed-unreachable = kan de ClickHouse-versies op GitHub niet bereiken: { $error }
daemon-services-clickhouse-feed-timeout = kan de ClickHouse-versies op GitHub niet bereiken: geen antwoord binnen { $seconds } s
daemon-services-elasticsearch-feed-unreachable = kan de Elasticsearch-downloads van Elastic niet bereiken: { $error }
daemon-services-elasticsearch-feed-timeout = kan de Elasticsearch-downloads van Elastic niet bereiken: geen antwoord binnen { $seconds } s
daemon-services-downgrade-refused = { $name } kan niet terug van { $current } naar { $target }: de nieuwere versie heeft de datamap al beschreven. Installeer een nieuwere { $major }.x-patch of stap over op een andere hoofdversie.
daemon-services-not-versioned = service { $id } wordt niet per versie geïnstalleerd
daemon-services-no-versions = service { $id } heeft geen versies om te wijzigen
daemon-services-not-per-site = service { $id } is geen service per site
daemon-services-requires-site = deze service heeft een gekoppelde site nodig
daemon-services-unknown-site = onbekende site { $site }
daemon-services-site-not-laravel-artisan = site { $site } is geen Laravel-app (geen artisan-bestand)
daemon-services-site-not-laravel = site { $site } is geen Laravel-app
daemon-services-instance-exists = { $id } bestaat al
daemon-services-instance-stale = { $name } heeft nog instellingen van een eerdere installatie. Open Diagnose en kies Veilige oplossingen uitvoeren (of voer `yerd doctor fix` uit) om ze op te ruimen en voeg { $name } daarna opnieuw toe.
daemon-services-port-reserved = poort { $port } is al gereserveerd
daemon-services-no-free-port = geen vrije poort beschikbaar
daemon-services-relink-persist-failed = opslaan van de configuratie na opnieuw koppelen is mislukt
daemon-services-no-linked-site = instantie per site heeft geen gekoppelde site
daemon-services-port-in-use = poort { $port } is al in gebruik
daemon-services-no-secondary-port = service { $id } heeft geen native poort om in te stellen
daemon-services-native-port-zero = de native poort mag niet 0 zijn
daemon-services-managed-directive = { $key } wordt beheerd door Yerd: { $hint }
daemon-services-read-log-failed = log van { $id } lezen: { $error }
daemon-services-exited-unexpectedly = de service is onverwacht gestopt; bekijk de logs voor details
daemon-services-version-not-installed = geen versie van { $name } geïnstalleerd - voer `yerd service install { $id } <version>` uit (zie `yerd service available`)
daemon-services-update-none = { $id } staat al op de nieuwste patch van zijn releaselijn
daemon-services-update-rollback-failed = De vorige versie { $version } kon ook niet opnieuw worden gestart
daemon-services-update-config-changed = De geconfigureerde versie van { $id } is tijdens de update gewijzigd, dus er is niets omgezet; voer de update opnieuw uit
daemon-services-update-restore-failed = De geconfigureerde versie kon niet worden teruggezet naar { $previous }; er staat nog steeds { $version }
daemon-services-config-invalid = validatie van de configuratie is mislukt: { $error }
daemon-services-config-persist-failed = configuratie opslaan: { $error }
daemon-services-unknown-service = onbekende service { $id }
daemon-services-unknown-type = onbekend servicetype { $id }
daemon-services-no-overrides = { $name } ondersteunt geen configuratie-overrides
daemon-services-log-tail = laatste regels van de servicelog:
daemon-services-check-override = controleer { $path } en `yerd service logs { $id }`

## Databases (db_admin.rs)

daemon-db-unknown-service = onbekende service { $id }
daemon-db-not-sql = { $service } host geen SQL-databases
daemon-db-start-first = start eerst { $id } - voor databasebeheer moet de server draaien
daemon-db-missing-tool = deze build van { $service } bevat geen { $tool }
daemon-db-refuse-drop-system = systeemdatabase { $name } wordt niet verwijderd
daemon-db-refuse-restore-system = systeemdatabase { $name } wordt niet overschreven met een herstel
daemon-db-create-file-failed = { $path } aanmaken: { $error }
daemon-db-open-failed = { $path } openen: { $error }
daemon-db-run-failed = { $path } uitvoeren: { $error }
daemon-db-write-failed = { $path } schrijven: { $error }
daemon-db-dump-read-failed = uitvoer van { $tool } lezen: { $error }
daemon-db-finalise-failed = { $path } afronden: { $error }
daemon-db-feed-failed = { $path } invoeren: { $error }
daemon-db-await-failed = wachten op { $tool }: { $error }
daemon-db-await-restore-failed = wachten op herstel: { $error }
daemon-db-dump-no-pipes = dumptool leverde geen stdio-pipes op
daemon-db-restore-no-pipes = herstelclient leverde geen stdio-pipes op
daemon-db-client-failed = de databaseclient is gestopt met een fout
daemon-db-refuse-import-system = importeren in systeemdatabase { $name } wordt geweigerd
daemon-db-source-not-file = { $path } is geen bestand
daemon-db-source-not-gzip = { $path } eindigt op .gz maar is geen gzip-bestand
daemon-db-source-not-sql = { $path } bevat geen SQL-tekst (leeg of binair)
daemon-db-busy = er loopt al een andere bewerking op { $name }
daemon-db-part-cleanup-failed = de snapshot is opgeslagen, maar het tijdelijke bestand { $path } kon niet worden verwijderd: { $error }
daemon-db-source-sniff-budget = { $path } is geweigerd voordat er iets draaide: de eerste MiB pakt uit tot minder dan 8 KiB, dus de inhoud kon niet worden gecontroleerd
daemon-db-not-found = database { $name } bestaat niet
daemon-db-source-unexpected-gzip = { $path } is met gzip gecomprimeerd; hernoem het zodat het op .gz eindigt
daemon-db-decompress-failed = { $path } uitpakken: { $error }
daemon-db-progress-read = { $done } van { $total } gelezen
daemon-db-progress-written = { $done } geschreven
daemon-db-partial-restore = { $name } is mogelijk maar gedeeltelijk hersteld
daemon-db-snapshot-name-empty = de snapshotnaam mag niet leeg zijn
daemon-db-snapshot-name-too-long = de snapshotnaam mag hoogstens 64 tekens lang zijn
daemon-db-snapshot-name-bad-start = de snapshotnaam moet met een letter of cijfer beginnen
daemon-db-snapshot-name-bad-char = de snapshotnaam bevat een ongeldig teken { $char }; gebruik alleen letters, cijfers, - en _
daemon-db-snapshot-db-unsafe = de databasenaam { $name } kan niet als snapshotmap worden gebruikt
daemon-db-snapshot-invalid-id = geen geldige snapshot-id
daemon-db-snapshot-exists = snapshot { $id } bestaat al
daemon-db-snapshot-not-found = geen snapshot { $id }
daemon-db-snapshot-saved = Snapshot { $id } opgeslagen ({ $size })
daemon-db-snapshot-pruned = { $count } oude snapshot(s) verwijderd
daemon-db-snapshot-prune-failed = oude snapshots konden niet worden verwijderd: { $error }
daemon-db-safety-snapshot-saved = Huidige staat van { $name } opgeslagen als snapshot { $id }
daemon-db-safety-snapshot-failed = kon geen snapshot van { $name } opslaan vóór het herstellen, dus er is niets gewijzigd: { $error }. Met de yerd-CLI voeg je `--no-snapshot` toe om zonder deze snapshot te herstellen
daemon-db-safety-snapshot-kept = de vorige staat is opgeslagen als snapshot { $id }
daemon-db-snapshot-dir-failed = { $path } aanmaken: { $error }
daemon-db-snapshot-list-failed = { $path } lezen: { $error }
daemon-db-snapshot-delete-failed = { $path } verwijderen: { $error }
daemon-db-snapshot-keep-invalid = het aantal te bewaren snapshots moet minstens 1 zijn
daemon-db-no-import = back-ups van { $service } zijn native .zip-archieven: SQL-dumps kunnen er niet voor worden geïmporteerd of geschreven
daemon-db-native-restore-replaces = een { $service }-archief vervangt de hele database; zet het terug met vervangen
daemon-db-refuse-default = { $name }, de standaarddatabase van { $service }, wordt niet verwijderd of overschreven
daemon-db-reserved-name = { $name } eindigt op "__yerd_old", dat { $service }-herstelacties gebruiken voor de database die ze vervangen; kies een andere naam
daemon-db-restore-old-exists = er bestaat al een database met de naam { $name }, achtergelaten door een eerdere herstelactie; controleer de inhoud en verwijder hem, en herstel daarna opnieuw
daemon-db-restore-rollback-failed = de vorige gegevens konden niet worden teruggezet en staan in de database { $name }
daemon-db-restore-move-aside-failed = kon { $name } niet opzij zetten voor het herstellen; er is niets gewijzigd
daemon-db-restore-moved-despite-error = de server meldde een fout, maar de gegevens zijn verplaatst en staan in de database { $name }
daemon-db-restore-move-aside-unknown = kon niet vaststellen of { $db } naar { $name } is verplaatst; controleer beide databases
daemon-db-restore-partial-drop-failed = de gedeeltelijk herstelde database { $name } kon niet worden verwijderd
daemon-db-restore-old-kept = de vorige gegevens staan mogelijk nog in de database { $name }
daemon-db-restore-old-drop-failed = het herstellen is klaar, maar de vorige kopie { $name } kon niet worden verwijderd; verwijder hem zodra je hem hebt gecontroleerd
daemon-db-source-not-archive = { $path } is geen { $service }-back-uparchief (.zip)
daemon-db-path-not-utf8 = { $path } is geen geldig UTF-8-pad

## S3 buckets (s3_admin.rs)

daemon-s3-unknown-service = onbekende service { $id }
daemon-s3-start-first = start eerst { $service } - voor bucketbeheer moet de gateway draaien: yerd service start { $id }
daemon-s3-credentials-missing = credentials-bestand ontbreekt; herstart { $id }
daemon-s3-build-client-failed = S3-client bouwen: { $error }
daemon-s3-request-failed = verzoek aan de S3-gateway is mislukt: { $error }
daemon-s3-reply-failed = antwoord van de S3-gateway is mislukt: { $error }
daemon-s3-no-error-body = S3-gateway antwoordde met HTTP { $status } zonder S3-foutbody
daemon-s3-objects-undeletable = objecten in bucket { $name } konden niet worden verwijderd
daemon-s3-bucket-exists = er bestaat al een bucket met de naam { $name }
daemon-s3-no-bucket = geen bucket met de naam { $name }

## PHP install progress (php_install.rs)

daemon-php-install-resolving = PHP { $version } opzoeken…
daemon-php-install-found = PHP { $version } gevonden — downloaden…
daemon-php-install-finalising = Installatie afronden…

## Yerd self-update (self_update.rs)

daemon-update-install-mode-unknown = kan de installatiemodus niet bepalen: { $error }
daemon-update-fetch-failed = kan releases niet ophalen (offline of rate-limited)
daemon-update-unverified = kon de update-informatie niet controleren: de gegevens van de updateserver kwamen niet overeen met de handtekening. Probeer het over een paar minuten opnieuw.
daemon-update-up-to-date = al up-to-date — niets klaar te zetten
daemon-update-target-vanished = intern: de gevonden doelrelease is verdwenen
daemon-update-no-artifact = geen installeerbaar artefact: { $error }
daemon-update-artifact-download-failed = downloaden van artefact is mislukt: { $error }
daemon-update-signature-download-failed = downloaden van handtekening is mislukt: { $error }
daemon-update-checksums-download-failed = downloaden van checksums is mislukt: { $error }
daemon-update-checksum-failed = verificatie van checksum is mislukt: { $error }
daemon-update-signature-failed = verificatie van handtekening is mislukt: { $error }
daemon-update-unsafe-filename = onveilige bestandsnaam voor asset: { $name }
daemon-update-staging-dir-failed = kan staging-map niet aanmaken: { $error }
daemon-update-write-artifact-failed = kan klaargezet artefact niet schrijven: { $error }
daemon-update-write-signature-failed = kan klaargezette handtekening niet schrijven: { $error }
daemon-update-config-invalid = validatie van de configuratie is mislukt: { $error }
daemon-update-config-save-failed = opslaan van de configuratie is mislukt: { $error }
