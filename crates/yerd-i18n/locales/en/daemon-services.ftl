### Daemon (yerdd) services messages (keys: daemon-*).

## Services (services.rs)

daemon-services-listing-unreachable = couldn't reach the services distribution: { $error }
daemon-services-mongodb-feed-unreachable = couldn't reach MongoDB's downloads feed: { $error }
daemon-services-mongodb-feed-timeout = couldn't reach MongoDB's downloads feed: no answer within { $seconds }s
daemon-services-clickhouse-feed-rate-limited = couldn't list ClickHouse releases: GitHub refused the request because this network has used up its 60 unauthenticated requests an hour; try again later
daemon-services-clickhouse-feed-unreachable = couldn't reach ClickHouse's releases on GitHub: { $error }
daemon-services-clickhouse-feed-timeout = couldn't reach ClickHouse's releases on GitHub: no answer within { $seconds }s
daemon-services-elasticsearch-feed-unreachable = couldn't reach Elastic's Elasticsearch downloads: { $error }
daemon-services-elasticsearch-feed-timeout = couldn't reach Elastic's Elasticsearch downloads: no answer within { $seconds }s
daemon-services-downgrade-refused = { $name } can't move back from { $current } to { $target }: its data folder was written by the newer version. Install a newer { $major }.x patch or switch to another major instead.
daemon-services-not-versioned = service { $id } is not installed by version
daemon-services-no-versions = service { $id } has no versions to change
daemon-services-not-per-site = service { $id } is not a per-site service
daemon-services-requires-site = this service requires a linked site
daemon-services-unknown-site = unknown site { $site }
daemon-services-site-not-laravel-artisan = site { $site } is not a Laravel app (no artisan file)
daemon-services-site-not-laravel = site { $site } is not a Laravel app
daemon-services-instance-exists = { $id } already exists
daemon-services-instance-stale = { $name } still has settings left from an earlier install. Open Doctor and choose Run safe fixes (or run `yerd doctor fix`) to clear them, then add { $name } again.
daemon-services-port-reserved = port { $port } is already reserved
daemon-services-no-free-port = no free port available
daemon-services-relink-persist-failed = persist config after re-link
daemon-services-no-linked-site = per-site instance has no linked site
daemon-services-port-in-use = port { $port } is already in use
daemon-services-no-secondary-port = service { $id } has no native port to set
daemon-services-native-port-zero = the native port must be non-zero
daemon-services-managed-directive = { $key } is managed by Yerd: { $hint }
daemon-services-read-log-failed = read { $id } log: { $error }
daemon-services-exited-unexpectedly = the service exited unexpectedly; view its logs for details
daemon-services-version-not-installed = no { $name } version installed - run `yerd service install { $id } <version>` (see `yerd service available`)
daemon-services-update-none = { $id } is already on the newest patch of its release line
daemon-services-update-rollback-failed = The previous version { $version } could not be restarted either
daemon-services-update-config-changed = The configured version of { $id } changed during the update, so nothing was switched; run the update again
daemon-services-update-restore-failed = The configured version could not be set back to { $previous }; it still names { $version }
daemon-services-config-invalid = config validation failed: { $error }
daemon-services-config-persist-failed = persist config: { $error }
daemon-services-unknown-service = unknown service { $id }
daemon-services-unknown-type = unknown service type { $id }
daemon-services-no-overrides = { $name } does not support configuration overrides
daemon-services-log-tail = last lines of the service log:
daemon-services-check-override = check { $path } and `yerd service logs { $id }`

## Databases (db_admin.rs)

daemon-db-unknown-service = unknown service { $id }
daemon-db-not-sql = { $service } does not host SQL databases
daemon-db-start-first = start { $id } first - managing databases needs a running server
daemon-db-missing-tool = this { $service } build does not include { $tool }
daemon-db-refuse-drop-system = refusing to drop the system database { $name }
daemon-db-refuse-restore-system = refusing to restore over the system database { $name }
daemon-db-create-file-failed = create { $path }: { $error }
daemon-db-open-failed = open { $path }: { $error }
daemon-db-run-failed = run { $path }: { $error }
daemon-db-write-failed = write { $path }: { $error }
daemon-db-dump-read-failed = read the dump output of { $tool }: { $error }
daemon-db-finalise-failed = finalise { $path }: { $error }
daemon-db-feed-failed = feed { $path }: { $error }
daemon-db-await-failed = await { $tool }: { $error }
daemon-db-await-restore-failed = await restore: { $error }
daemon-db-dump-no-pipes = dump tool produced no stdio pipes
daemon-db-restore-no-pipes = restore client produced no stdio pipes
daemon-db-client-failed = the database client exited with an error
daemon-db-refuse-import-system = refusing to import into the system database { $name }
daemon-db-source-not-file = { $path } is not a file
daemon-db-source-not-gzip = { $path } ends in .gz but is not a gzip file
daemon-db-source-not-sql = { $path } does not contain SQL text (it is empty or binary)
daemon-db-busy = another operation on { $name } is already running
daemon-db-part-cleanup-failed = the snapshot was saved, but its temporary file { $path } could not be removed: { $error }
daemon-db-source-sniff-budget = { $path } was refused before anything ran: its first 1 MiB decompresses to less than 8 KiB, so its content could not be checked
daemon-db-not-found = database { $name } does not exist
daemon-db-source-unexpected-gzip = { $path } is gzip-compressed; rename it to end in .gz
daemon-db-decompress-failed = decompress { $path }: { $error }
daemon-db-progress-read = Read { $done } of { $total }
daemon-db-progress-written = Wrote { $done }
daemon-db-partial-restore = { $name } may be partially restored
daemon-db-snapshot-name-empty = snapshot name must not be empty
daemon-db-snapshot-name-too-long = snapshot name must be 64 characters or fewer
daemon-db-snapshot-name-bad-start = snapshot name must start with a letter or digit
daemon-db-snapshot-name-bad-char = snapshot name contains an invalid character { $char }; use only letters, digits, - and _
daemon-db-snapshot-db-unsafe = the database name { $name } cannot be used as a snapshot folder
daemon-db-snapshot-invalid-id = not a valid snapshot id
daemon-db-snapshot-exists = snapshot { $id } already exists
daemon-db-snapshot-not-found = no snapshot { $id }
daemon-db-snapshot-saved = Saved snapshot { $id } ({ $size })
daemon-db-snapshot-pruned = Pruned { $count } old snapshot(s)
daemon-db-snapshot-prune-failed = could not prune old snapshots: { $error }
daemon-db-safety-snapshot-saved = Saved the current state of { $name } as snapshot { $id }
daemon-db-safety-snapshot-failed = could not save a snapshot of { $name } before restoring, so nothing was changed: { $error }. With the yerd CLI, add `--no-snapshot` to restore without it
daemon-db-safety-snapshot-kept = the previous state is saved as snapshot { $id }
daemon-db-snapshot-dir-failed = create { $path }: { $error }
daemon-db-snapshot-list-failed = list { $path }: { $error }
daemon-db-snapshot-delete-failed = delete { $path }: { $error }
daemon-db-snapshot-keep-invalid = the snapshot keep-count must be 1 or higher
daemon-db-no-import = { $service } backups are native .zip archives: SQL dumps can't be imported or written for it
daemon-db-native-restore-replaces = a { $service } archive replaces the whole database; restore it with replace
daemon-db-refuse-default = refusing to drop or restore over { $name }, the { $service } default database
daemon-db-reserved-name = { $name } ends in "__yerd_old", which { $service } restores keep for the database they replace; choose another name
daemon-db-restore-old-exists = a database named { $name } already exists, left by an earlier restore; check what it holds and drop it, then restore again
daemon-db-restore-rollback-failed = the previous data could not be moved back and is in the database { $name }
daemon-db-restore-move-aside-failed = couldn't move { $name } aside before restoring; nothing was changed
daemon-db-restore-moved-despite-error = the server reported an error, but the data was moved and is in the database { $name }
daemon-db-restore-move-aside-unknown = couldn't tell whether { $db } was moved to { $name }; check both databases
daemon-db-restore-partial-drop-failed = the partially restored database { $name } could not be dropped
daemon-db-restore-old-kept = the previous data may be in the database { $name }
daemon-db-restore-old-drop-failed = the restore finished, but the previous copy { $name } could not be dropped; drop it once you have checked it
daemon-db-source-not-archive = { $path } is not a { $service } backup archive (.zip)
daemon-db-path-not-utf8 = { $path } is not a valid UTF-8 path

## S3 buckets (s3_admin.rs)

daemon-s3-unknown-service = unknown service { $id }
daemon-s3-start-first = start { $service } first - managing buckets needs the running gateway: yerd service start { $id }
daemon-s3-credentials-missing = credentials file missing; restart { $id }
daemon-s3-build-client-failed = build S3 client: { $error }
daemon-s3-request-failed = S3 gateway request failed: { $error }
daemon-s3-reply-failed = S3 gateway reply failed: { $error }
daemon-s3-no-error-body = S3 gateway answered HTTP { $status } without an S3 error body
daemon-s3-objects-undeletable = objects in bucket { $name } could not be deleted
daemon-s3-bucket-exists = a bucket called { $name } already exists
daemon-s3-no-bucket = no bucket called { $name }

## PHP install progress (php_install.rs)

daemon-php-install-resolving = Resolving PHP { $version }…
daemon-php-install-found = Found PHP { $version } — downloading…
daemon-php-install-finalising = Finalising install…

## Yerd self-update (self_update.rs)

daemon-update-install-mode-unknown = cannot determine the install mode: { $error }
daemon-update-fetch-failed = could not fetch releases (offline or rate-limited)
daemon-update-unverified = couldn't verify the update information: the update server's data didn't match its signature. Try again in a few minutes.
daemon-update-up-to-date = already up to date — nothing to stage
daemon-update-target-vanished = internal: resolved target release vanished
daemon-update-no-artifact = no installable artifact: { $error }
daemon-update-artifact-download-failed = artifact download failed: { $error }
daemon-update-signature-download-failed = signature download failed: { $error }
daemon-update-checksums-download-failed = checksums download failed: { $error }
daemon-update-checksum-failed = checksum verification failed: { $error }
daemon-update-signature-failed = signature verification failed: { $error }
daemon-update-unsafe-filename = unsafe asset filename: { $name }
daemon-update-staging-dir-failed = could not create staging dir: { $error }
daemon-update-write-artifact-failed = could not write staged artifact: { $error }
daemon-update-write-signature-failed = could not write staged signature: { $error }
daemon-update-config-invalid = config validation failed: { $error }
daemon-update-config-save-failed = config save failed: { $error }
