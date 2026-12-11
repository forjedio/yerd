### yerd CLI path, node, exec and multi-call shims (keys: cli-shims-*).

cli-shims-dirs-unresolved = no se pueden determinar los directorios de yerd: { $error }
cli-shims-path-bin-dir-fallback = el directorio bin de yerd
cli-shims-path-unsupported-platform = `yerd path` aún no es compatible con esta plataforma. Añade { $hint } al PATH manualmente
cli-shims-path-shell-undetected = no se pudo detectar tu shell a partir de $SHELL. Añade esto al archivo de inicio de tu shell:
cli-shims-path-home-unset = $HOME no está definido
cli-shims-path-added-after-tool = se añadió { $dir } a tu PATH. Abre una nueva terminal para usar las herramientas instaladas.
cli-shims-path-file-changed = el archivo cambió en el disco desde que se leyó
cli-shims-path-already-configured = PATH ya configurado, no hay nada que hacer.
cli-shims-path-no-block = no se encontró ningún bloque PATH de yerd, no hay nada que eliminar.
cli-shims-path-added-to = Añadido a { $file }
cli-shims-path-removed-from = Eliminado de { $file }
cli-shims-path-dirs-joiner = {" "}y{" "}
cli-shims-path-now-on-path = { $count ->
    [one] { $dirs } ya está en el PATH de las nuevas shells. Abre una nueva terminal o ejecuta:
   *[other] { $dirs } ya están en el PATH de las nuevas shells. Abre una nueva terminal o ejecuta:
}
cli-shims-path-open-new-terminal = Abre una nueva terminal para que el cambio surta efecto.
cli-shims-node-daemon-unreachable = no se puede contactar con el demonio de yerd para determinar el proyecto Node. ¿Está en ejecución?
cli-shims-node-no-site = no hay ningún sitio llamado '{ $name }'. Ejecuta `yerd sites`
cli-shims-node-missing-tool = falta el { $tool } gestionado en { $path }. Reinstala Node { $version }
cli-shims-node-exec-failed = no se pudo ejecutar el { $tool } gestionado: { $error }
cli-shims-node-list-default = { $version } (predeterminada)
cli-shims-composer-missing = Composer no está instalado. Instálalo desde la página Herramientas (o ejecuta `yerd install tool composer`)
cli-shims-no-supported-default-php = No hay ninguna versión de PHP predeterminada compatible. Las versiones antiguas (7.4 / 8.0 / 8.1) no pueden ser la predeterminada: instala una versión compatible (por ejemplo, `yerd install php 8.4`) o invoca explícitamente una versión antigua, por ejemplo, `php7.4`.
cli-shims-no-php-installed = no hay PHP instalado. Ejecuta `yerd install php <version>`
cli-shims-exec-no-site = no hay ningún sitio llamado '{ $name }'. Ejecuta `yerd sites` para ver los sitios registrados
cli-shims-exec-daemon-unreachable = no se puede contactar con el demonio de yerd para buscar ese sitio. ¿Está en ejecución?
cli-shims-exec-pinned-php-missing = este sitio está fijado a PHP { $version }, que no está instalado. Ejecuta `yerd install php { $version }`
cli-shims-exec-resolution-failed = la tarea de resolución de PHP falló: { $error }
cli-shims-php-binary-missing = no se encontró el binario de PHP en { $path } ({ $error }). Reinstala con `yerd install php`
cli-shims-exec-failed = no se pudo ejecutar { $path }: { $error }
cli-shims-debug-missing-cli-ini = Falta el php.ini de CLI de Yerd. Si Yerd está en ejecución, reinícialo (`yerd restart daemon`, o cierra y vuelve a abrir la aplicación); si no, inicia Yerd (abre la aplicación o inicia su servicio en segundo plano). Espera a que termine de iniciarse y vuelve a intentarlo
cli-shims-debug-php-binary-missing = no se encontró el binario de PHP en { $path } ({ $error }). Reinstala con `yerd install php { $version }`
cli-shims-debug-not-downloaded = Xdebug aún no está descargado para PHP { $version }. Ejecuta `yerd xdebug on { $version }` una vez. Eso también activa la depuración web y reinicia el pool de esa versión; después ejecuta `yerd xdebug off { $version }` si solo quieres la CLI (la descarga se conserva)
cli-shims-debug-not-built = Xdebug no está compilado para PHP { $version } en esta plataforma
cli-shims-debug-read-cli-ini-failed = no se puede leer el php.ini de CLI de Yerd { $path }: { $error }
cli-shims-debug-already-loaded-named = Xdebug ya está cargado para PHP { $version } por una extensión registrada a mano. Elimínala con `yerd php ext remove { $version } { $name }` o usa `php` a secas
cli-shims-debug-already-loaded = Xdebug ya está cargado para PHP { $version } por una extensión registrada a mano. Elimínala con `yerd php ext remove { $version } <name>` (consulta `yerd php ext list`) o usa `php` a secas
cli-shims-debug-unsafe-ini-path = no se puede cargar Xdebug: { $path } no es seguro como valor ini (debe ser UTF-8 válido y sin caracteres de control). Mueve el directorio de datos de Yerd a una ruta sin ellos
cli-shims-write-failed = no se puede escribir { $path }: { $error }
cli-shims-debug-legacy = Xdebug no está compilado para la versión antigua PHP { $version } (< 8.2). Usa una versión de PHP compatible.
cli-shims-debug-php-not-installed = PHP { $version } no está instalado. Ejecuta `yerd install php { $version }`
cli-shims-php-binary-missing-version = no se encontró el binario de PHP en { $path } ({ $error }). Reinstala con `yerd install php { $version }`
cli-shims-cover-pcov-legacy = pcov no está compilado para la versión antigua PHP { $version } (< 8.2), que ya no tiene soporte, así que la cobertura nunca está disponible ahí
cli-shims-cover-pcov-missing = pcov no está instalado para PHP { $version }. Reinstala PHP o espera a que termine la descarga en segundo plano
cli-shims-cover-read-cli-ini-failed = no se puede leer el php.ini de CLI de Yerd: { $error }
cli-shims-cover-unsafe-ini-path = no se puede activar pcov: { $path } no es seguro como valor ini (sin caracteres de control, `;` ni `#`, y debe ser UTF-8 válido). Mueve el directorio de datos de Yerd a una ruta sin ellos
cli-shims-cover-legacy = la cobertura de código no está disponible para PHP { $version }: pcov no está compilado para las versiones antiguas sin soporte (< 8.2). Usa una versión de PHP compatible.
cli-shims-php-not-installed = PHP { $version } no está instalado. Ejecuta `yerd install php { $version }`
cli-shims-cli-cover-ignored = YERD_COVER=1 ignorado ({ $reason }); se ejecuta sin cobertura de código
cli-shims-laravel-missing = el instalador de Laravel no está instalado. Instálalo desde la página Herramientas (o ejecuta `yerd install tool laravel`)
cli-shims-wp-cli-missing = WP-CLI no está instalado. Instálalo desde la página Herramientas (o ejecuta `yerd install tool wp-cli`)
cli-shims-wp-prepend-unavailable = no se pudo escribir el asistente de arranque de WP-CLI ({ $error }); los subcomandos que vuelven a lanzar WP-CLI pueden fallar. Actualiza WP-CLI a la 3.0 o posterior para evitarlo
cli-shims-tool-not-installed = { $tool } no está instalado
cli-shims-tool-no-node-default = no hay ninguna versión de Node predeterminada definida
cli-shims-tool-config-too-new = yerd.toml lo escribió una versión más reciente de Yerd (esquema de configuración v{ $found }, este yerd lee la v{ $current }); actualiza Yerd para que su CLI coincida con el demonio
cli-shims-tool-config-unreadable = no se pudo leer yerd.toml: { $error }
cli-shims-tool-unavailable = { $name } no está disponible ({ $error }). Reinstálalo desde la página Herramientas
cli-shims-tool-exec-failed = no se pudo ejecutar { $path } ({ $error }). Reinstala { $name } desde la página Herramientas
cli-shims-service-not-installed = { $service } no está instalado. Ejecuta `yerd service install { $id } <version>` (consulta `yerd service available`)
cli-shims-service-client-missing = `{ $name }` no está incluido en la compilación instalada de { $service } { $version }
