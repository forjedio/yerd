### Daemon (yerdd) services messages (keys: daemon-*).

## Services (services.rs)

daemon-services-listing-unreachable = kan de servicedistributie niet bereiken: { $error }
daemon-services-mongodb-feed-unreachable = kan de downloadfeed van MongoDB niet bereiken: { $error }
daemon-services-mongodb-feed-timeout = kan de downloadfeed van MongoDB niet bereiken: geen antwoord binnen { $seconds } s
daemon-services-not-versioned = service { $id } wordt niet per versie geïnstalleerd
daemon-services-no-versions = service { $id } heeft geen versies om te wijzigen
daemon-services-not-per-site = service { $id } is geen service per site
daemon-services-requires-site = deze service heeft een gekoppelde site nodig
daemon-services-unknown-site = onbekende site { $site }
daemon-services-site-not-laravel-artisan = site { $site } is geen Laravel-app (geen artisan-bestand)
daemon-services-site-not-laravel = site { $site } is geen Laravel-app
daemon-services-instance-exists = { $id } bestaat al
daemon-services-port-reserved = poort { $port } is al gereserveerd
daemon-services-no-free-port = geen vrije poort beschikbaar
daemon-services-relink-persist-failed = opslaan van de configuratie na opnieuw koppelen is mislukt
daemon-services-no-linked-site = instantie per site heeft geen gekoppelde site
daemon-services-port-in-use = poort { $port } is al in gebruik
daemon-services-managed-directive = { $key } wordt beheerd door Yerd: { $hint }
daemon-services-read-log-failed = log van { $id } lezen: { $error }
daemon-services-exited-unexpectedly = de service is onverwacht gestopt; bekijk de logs voor details
daemon-services-version-not-installed = geen versie van { $name } geïnstalleerd - voer eerst `yerd service install { $id }` uit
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
daemon-db-finalise-failed = { $path } afronden: { $error }
daemon-db-feed-failed = { $path } invoeren: { $error }
daemon-db-await-failed = wachten op { $tool }: { $error }
daemon-db-await-restore-failed = wachten op herstel: { $error }
daemon-db-dump-no-pipes = dumptool leverde geen stdio-pipes op
daemon-db-restore-no-pipes = herstelclient leverde geen stdio-pipes op
daemon-db-client-failed = de databaseclient is gestopt met een fout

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
