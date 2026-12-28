### Daemon (yerdd) services messages (keys: daemon-*).

## Services (services.rs)

daemon-services-listing-unreachable = no se pudo acceder a la distribución de servicios: { $error }
daemon-services-mongodb-feed-unreachable = no se pudo acceder a la fuente de descargas de MongoDB: { $error }
daemon-services-mongodb-feed-timeout = no se pudo acceder a la fuente de descargas de MongoDB: sin respuesta en { $seconds } s
daemon-services-clickhouse-feed-rate-limited = no se pudieron listar las versiones de ClickHouse: GitHub rechazó la solicitud porque esta red agotó sus 60 solicitudes sin autenticar por hora; inténtalo más tarde
daemon-services-clickhouse-feed-unreachable = no se pudo acceder a las versiones de ClickHouse en GitHub: { $error }
daemon-services-clickhouse-feed-timeout = no se pudo acceder a las versiones de ClickHouse en GitHub: sin respuesta en { $seconds } s
daemon-services-elasticsearch-feed-unreachable = no se pudo acceder a las descargas de Elasticsearch de Elastic: { $error }
daemon-services-elasticsearch-feed-timeout = no se pudo acceder a las descargas de Elasticsearch de Elastic: sin respuesta en { $seconds } s
daemon-services-downgrade-refused = { $name } no puede volver de la { $current } a la { $target }: la versión más reciente ya escribió su carpeta de datos. Instala un parche { $major }.x más reciente o cambia a otra versión mayor.
daemon-services-not-versioned = el servicio { $id } no se instala por versión
daemon-services-no-versions = el servicio { $id } no tiene versiones que cambiar
daemon-services-not-per-site = el servicio { $id } no es un servicio por sitio
daemon-services-requires-site = este servicio necesita un sitio enlazado
daemon-services-unknown-site = sitio desconocido { $site }
daemon-services-site-not-laravel-artisan = el sitio { $site } no es una aplicación Laravel (no hay archivo artisan)
daemon-services-site-not-laravel = el sitio { $site } no es una aplicación Laravel
daemon-services-instance-exists = { $id } ya existe
daemon-services-instance-stale = { $name } aún tiene ajustes de una instalación anterior. Abre Diagnóstico y elige Aplicar correcciones seguras (o ejecuta `yerd doctor fix`) para eliminarlos y luego vuelve a añadir { $name }.
daemon-services-port-reserved = el puerto { $port } ya está reservado
daemon-services-no-free-port = no hay ningún puerto libre disponible
daemon-services-relink-persist-failed = no se pudo guardar la configuración tras volver a enlazar
daemon-services-no-linked-site = la instancia por sitio no tiene un sitio enlazado
daemon-services-port-in-use = el puerto { $port } ya está en uso
daemon-services-no-secondary-port = el servicio { $id } no tiene un puerto nativo que configurar
daemon-services-native-port-zero = el puerto nativo no puede ser 0
daemon-services-managed-directive = { $key } lo gestiona Yerd: { $hint }
daemon-services-read-log-failed = leer el registro de { $id }: { $error }
daemon-services-exited-unexpectedly = el servicio se cerró de forma inesperada; consulta sus registros para más detalles
daemon-services-version-not-installed = no hay ninguna versión de { $name } instalada - ejecuta `yerd service install { $id } <version>` (consulta `yerd service available`)
daemon-services-update-none = { $id } ya está en el parche más reciente de su línea de versiones
daemon-services-update-rollback-failed = Tampoco se pudo reiniciar la versión anterior { $version }
daemon-services-update-config-changed = La versión configurada de { $id } cambió durante la actualización, así que no se cambió nada; vuelve a ejecutar la actualización
daemon-services-update-restore-failed = No se pudo volver a poner la versión configurada en { $previous }; sigue indicando { $version }
daemon-services-config-invalid = la validación de la configuración falló: { $error }
daemon-services-config-persist-failed = guardar la configuración: { $error }
daemon-services-unknown-service = servicio desconocido { $id }
daemon-services-unknown-type = tipo de servicio desconocido { $id }
daemon-services-no-overrides = { $name } no admite sobrescrituras de configuración
daemon-services-log-tail = últimas líneas del registro del servicio:
daemon-services-check-override = revisa { $path } y `yerd service logs { $id }`

## Databases (db_admin.rs)

daemon-db-unknown-service = servicio desconocido { $id }
daemon-db-not-sql = { $service } no aloja bases de datos SQL
daemon-db-start-first = inicia primero { $id } - gestionar bases de datos requiere un servidor en ejecución
daemon-db-missing-tool = esta compilación de { $service } no incluye { $tool }
daemon-db-refuse-drop-system = no se puede eliminar la base de datos del sistema { $name }
daemon-db-refuse-restore-system = no se puede restaurar sobre la base de datos del sistema { $name }
daemon-db-create-file-failed = crear { $path }: { $error }
daemon-db-open-failed = abrir { $path }: { $error }
daemon-db-run-failed = ejecutar { $path }: { $error }
daemon-db-write-failed = escribir { $path }: { $error }
daemon-db-dump-read-failed = leer la salida de { $tool }: { $error }
daemon-db-finalise-failed = finalizar { $path }: { $error }
daemon-db-feed-failed = enviar { $path }: { $error }
daemon-db-await-failed = esperar a { $tool }: { $error }
daemon-db-await-restore-failed = esperar la restauración: { $error }
daemon-db-dump-no-pipes = la herramienta de volcado no proporcionó flujos de entrada/salida
daemon-db-restore-no-pipes = el cliente de restauración no proporcionó flujos de entrada/salida
daemon-db-client-failed = el cliente de base de datos terminó con un error
daemon-db-refuse-import-system = no se puede importar en la base de datos del sistema { $name }
daemon-db-source-not-file = { $path } no es un archivo
daemon-db-source-not-gzip = { $path } termina en .gz pero no es un archivo gzip
daemon-db-source-not-sql = { $path } no contiene texto SQL (está vacío o es binario)
daemon-db-busy = ya hay otra operación en curso sobre { $name }
daemon-db-part-cleanup-failed = la instantánea se guardó, pero no se pudo eliminar su archivo temporal { $path }: { $error }
daemon-db-source-sniff-budget = { $path } se rechazó antes de ejecutar nada: su primer MiB se descomprime en menos de 8 KiB, así que no se pudo comprobar su contenido
daemon-db-not-found = la base de datos { $name } no existe
daemon-db-source-unexpected-gzip = { $path } está comprimido con gzip; cámbiale el nombre para que termine en .gz
daemon-db-decompress-failed = descomprimir { $path }: { $error }
daemon-db-progress-read = Leídos { $done } de { $total }
daemon-db-progress-written = Escritos { $done }
daemon-db-partial-restore = { $name } puede haberse restaurado solo en parte
daemon-db-snapshot-name-empty = el nombre de la instantánea no puede estar vacío
daemon-db-snapshot-name-too-long = el nombre de la instantánea debe tener 64 caracteres o menos
daemon-db-snapshot-name-bad-start = el nombre de la instantánea debe empezar por una letra o un dígito
daemon-db-snapshot-name-bad-char = el nombre de la instantánea contiene un carácter no válido { $char }; usa solo letras, dígitos, - y _
daemon-db-snapshot-db-unsafe = el nombre de base de datos { $name } no se puede usar como carpeta de instantáneas
daemon-db-snapshot-invalid-id = no es un identificador de instantánea válido
daemon-db-snapshot-exists = la instantánea { $id } ya existe
daemon-db-snapshot-not-found = no existe la instantánea { $id }
daemon-db-snapshot-saved = Instantánea { $id } guardada ({ $size })
daemon-db-snapshot-pruned = Eliminadas { $count } instantánea(s) antigua(s)
daemon-db-snapshot-prune-failed = no se pudieron eliminar las instantáneas antiguas: { $error }
daemon-db-safety-snapshot-saved = Estado actual de { $name } guardado como instantánea { $id }
daemon-db-safety-snapshot-failed = no se pudo guardar una instantánea de { $name } antes de restaurar, así que no se ha cambiado nada: { $error }. Con la CLI de yerd, añade `--no-snapshot` para restaurar sin ella
daemon-db-safety-snapshot-kept = el estado anterior está guardado como instantánea { $id }
daemon-db-snapshot-dir-failed = crear { $path }: { $error }
daemon-db-snapshot-list-failed = listar { $path }: { $error }
daemon-db-snapshot-delete-failed = eliminar { $path }: { $error }
daemon-db-snapshot-keep-invalid = el número de instantáneas que conservar debe ser 1 o más
daemon-db-no-import = las copias de { $service } son archivos .zip nativos: no se pueden importar ni escribir volcados SQL para este servicio
daemon-db-native-restore-replaces = un archivo de { $service } reemplaza toda la base de datos; restáuralo con reemplazo
daemon-db-refuse-default = no se puede eliminar ni sobrescribir { $name }, la base de datos predeterminada de { $service }
daemon-db-reserved-name = { $name } termina en "__yerd_old", que las restauraciones de { $service } reservan para la base de datos que reemplazan; elige otro nombre
daemon-db-restore-old-exists = ya existe una base de datos llamada { $name }, que dejó una restauración anterior; revisa su contenido y elimínala, y vuelve a restaurar
daemon-db-restore-rollback-failed = los datos anteriores no se pudieron devolver y están en la base de datos { $name }
daemon-db-restore-move-aside-failed = no se pudo apartar { $name } antes de restaurar; no se cambió nada
daemon-db-restore-moved-despite-error = el servidor informó de un error, pero los datos se movieron y están en la base de datos { $name }
daemon-db-restore-move-aside-unknown = no se pudo determinar si { $db } se movió a { $name }; revisa ambas bases de datos
daemon-db-restore-partial-drop-failed = no se pudo eliminar la base de datos restaurada parcialmente { $name }
daemon-db-restore-old-kept = los datos anteriores pueden estar en la base de datos { $name }
daemon-db-restore-old-drop-failed = la restauración terminó, pero no se pudo eliminar la copia anterior { $name }; elimínala cuando la hayas revisado
daemon-db-source-not-archive = { $path } no es un archivo de copia de { $service } (.zip)
daemon-db-path-not-utf8 = { $path } no es una ruta UTF-8 válida

## S3 buckets (s3_admin.rs)

daemon-s3-unknown-service = servicio desconocido { $id }
daemon-s3-start-first = inicia primero { $service } - gestionar buckets requiere que la pasarela esté en ejecución: yerd service start { $id }
daemon-s3-credentials-missing = falta el archivo de credenciales; reinicia { $id }
daemon-s3-build-client-failed = crear el cliente S3: { $error }
daemon-s3-request-failed = la petición a la pasarela S3 falló: { $error }
daemon-s3-reply-failed = la respuesta de la pasarela S3 falló: { $error }
daemon-s3-no-error-body = la pasarela S3 respondió HTTP { $status } sin un cuerpo de error S3
daemon-s3-objects-undeletable = no se pudieron eliminar los objetos del bucket { $name }
daemon-s3-bucket-exists = ya existe un bucket llamado { $name }
daemon-s3-no-bucket = no existe ningún bucket llamado { $name }

## PHP install progress (php_install.rs)

daemon-php-install-resolving = Buscando PHP { $version }…
daemon-php-install-found = PHP { $version } encontrado — descargando…
daemon-php-install-finalising = Finalizando la instalación…

## Yerd self-update (self_update.rs)

daemon-update-install-mode-unknown = no se puede determinar el modo de instalación: { $error }
daemon-update-fetch-failed = no se pudieron obtener las versiones (sin conexión o límite de peticiones alcanzado)
daemon-update-unverified = no se pudo verificar la información de actualización: los datos del servidor de actualizaciones no coincidían con su firma. Vuelve a intentarlo en unos minutos.
daemon-update-up-to-date = ya está actualizado — no hay nada que preparar
daemon-update-target-vanished = error interno: la versión de destino resuelta desapareció
daemon-update-no-artifact = no hay ningún artefacto instalable: { $error }
daemon-update-artifact-download-failed = la descarga del artefacto falló: { $error }
daemon-update-signature-download-failed = la descarga de la firma falló: { $error }
daemon-update-checksums-download-failed = la descarga de las sumas de comprobación falló: { $error }
daemon-update-checksum-failed = la verificación de la suma de comprobación falló: { $error }
daemon-update-signature-failed = la verificación de la firma falló: { $error }
daemon-update-unsafe-filename = nombre de archivo de artefacto inseguro: { $name }
daemon-update-staging-dir-failed = no se pudo crear la carpeta de preparación: { $error }
daemon-update-write-artifact-failed = no se pudo escribir el artefacto preparado: { $error }
daemon-update-write-signature-failed = no se pudo escribir la firma preparada: { $error }
daemon-update-config-invalid = la validación de la configuración falló: { $error }
daemon-update-config-save-failed = no se pudo guardar la configuración: { $error }
