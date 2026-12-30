### Daemon (yerdd) sites messages (keys: daemon-*).

## Site, proxy, rule, domain and group mutations (mutate.rs).

daemon-mutate-no-site = no hay ningún sitio llamado { $name }
daemon-mutate-no-site-is-proxy = no hay ningún sitio llamado { $name } ({ $name } es un proxy - este comando solo se aplica a sitios)
daemon-mutate-unsupported-request = petición no admitida
daemon-mutate-park-needs-path = estacionar requiere una ruta
daemon-mutate-parked = { $path } estacionado
daemon-mutate-already-parked = { $path } ya está estacionado
daemon-mutate-link-needs-path = enlazar requiere una ruta
daemon-mutate-invalid-site-name = nombre de sitio no válido: { $error }
daemon-mutate-already-linked = sitio ya enlazado: { $name }
daemon-mutate-linked = { $name } enlazado
daemon-mutate-unparked = { $path } ya no está estacionado
daemon-mutate-not-parked = { $path } no estaba estacionado
daemon-mutate-unlink-parked = { $name } es un sitio estacionado, no enlazado — deja de estacionar su directorio en su lugar
daemon-mutate-unlinked = { $name } desenlazado
daemon-mutate-lan-opened = { $name } abierto en la red local en el puerto { $port }
daemon-mutate-lan-closed = { $name } cerrado en la red local
daemon-mutate-lan-no-free-port = no queda ningún puerto libre en la red local (7400-7599); cierra antes un sitio en la red local
daemon-mutate-uses-php = { $name } ahora usa PHP { $version }
daemon-mutate-proxy-loop = el destino del proxy no debe ser un host .{ $tld } (bucle de enrutamiento)
daemon-mutate-invalid-proxy-target = destino de proxy no válido: { $error }
daemon-mutate-name-taken = ya existe un sitio o proxy llamado { $name }
daemon-mutate-domain-routed = { $domain } ya enruta a { $owner }
daemon-mutate-proxy-added = proxy { $name } añadido -> { $url }
daemon-mutate-no-proxy = no hay ningún proxy llamado { $name }
daemon-mutate-proxy-removed = proxy { $name } eliminado
daemon-mutate-proxy-updated = proxy { $name } actualizado -> { $url }
daemon-mutate-invalid-rule-prefix = prefijo de regla no válido: { $error }
daemon-mutate-proxy-rule-exists = el sitio { $name } ya tiene una regla de proxy para { $prefix }
daemon-mutate-proxy-rule-added = regla de proxy { $name }{ $prefix } añadida -> { $url }
daemon-mutate-no-proxy-rule = el sitio { $name } no tiene ninguna regla de proxy para { $prefix }
daemon-mutate-rule-managed = { $name }{ $prefix } lo gestiona el servicio { $service }; cambia el puerto del servicio en su lugar (yerd service set-port { $id } <port>)
daemon-mutate-proxy-rule-updated = regla de proxy { $name }{ $prefix } actualizada -> { $url }
daemon-mutate-proxy-rule-removed = regla de proxy { $name }{ $prefix } eliminada
daemon-mutate-invalid-route-rule = regla de enrutamiento no válida: { $error }
daemon-mutate-route-rule-exists = el sitio { $name } ya tiene una regla de enrutamiento para { $prefix }
daemon-mutate-route-added = ruta { $name }{ $prefix } añadida -> { $target }
daemon-mutate-no-route-rule = el sitio { $name } no tiene ninguna regla de enrutamiento para { $prefix }
daemon-mutate-route-removed = ruta { $name }{ $prefix } eliminada
daemon-mutate-invalid-process = proceso no válido: { $error }
daemon-mutate-invalid-processes = procesos no válidos: { $error }
daemon-mutate-process-exists = el sitio { $name } ya tiene un proceso llamado { $process }
daemon-mutate-process-added = proceso { $process } añadido a { $name }
daemon-mutate-no-process = el sitio { $name } no tiene ningún proceso llamado { $process }
daemon-mutate-process-updated = proceso { $process } actualizado en { $name }
daemon-mutate-process-removed = proceso { $process } eliminado de { $name }
daemon-mutate-not-framework-site = { $name } no es un sitio { $framework }
daemon-mutate-port-taken-by-process = el proceso { $process } ya espera en el puerto { $port }; elimínalo o vuelve a llamarlo { $server }
daemon-mutate-app-server-on = Yerd ahora sirve { $name } en el puerto { $port }
daemon-mutate-app-server-off = Yerd ya no sirve { $name }
daemon-mutate-invalid-process-settings = ajustes de proceso no válidos: { $error }
daemon-mutate-process-settings-updated = ajustes de procesos actualizados para { $name }
daemon-mutate-invalid-process-defaults = valores predeterminados de procesos de sitio no válidos: { $error }
daemon-mutate-process-defaults-updated = valores predeterminados de procesos de sitio actualizados
daemon-mutate-no-site-or-proxy = no hay ningún sitio ni proxy llamado { $name }
daemon-mutate-invalid-header = encabezado de respuesta no válido: { $error }
daemon-mutate-header-replaced = encabezado { $header } reemplazado en { $name }
daemon-mutate-header-set = encabezado { $header } establecido en { $name }
daemon-mutate-no-header = { $name } no tiene el encabezado { $header }
daemon-mutate-header-removed = encabezado { $header } eliminado de { $name }
daemon-mutate-invalid-domain = dominio no válido: { $error }
daemon-mutate-domain-added = { $domain } añadido a { $name }
daemon-mutate-not-a-domain = { $domain } no es un dominio de { $name }
daemon-mutate-keep-one-domain = { $name } debe conservar al menos un dominio exacto
daemon-mutate-domain-removed = { $domain } eliminado de { $name }
daemon-mutate-primary-wildcard = un dominio principal debe ser exacto, no un comodín
daemon-mutate-primary-set = el dominio principal de { $name } es { $domain }
daemon-mutate-domains-reset = dominios de { $name } restablecidos a los predeterminados
daemon-mutate-group-name-empty = el nombre del grupo no puede estar vacío
daemon-mutate-group-reserved = "{ $name }" es un nombre de grupo reservado
daemon-mutate-group-exists = el grupo ya existe: { $name }
daemon-mutate-group-created = grupo { $name } creado
daemon-mutate-group-deleted = grupo { $name } eliminado
daemon-mutate-not-a-group = { $name } no era un grupo
daemon-mutate-group-order-invalid = el orden de los grupos debe ser una permutación de los grupos existentes
daemon-mutate-groups-reordered = grupos reordenados
daemon-mutate-no-group = no hay ningún grupo llamado { $name }
daemon-mutate-site-grouped = { $site } añadido a { $group }
daemon-mutate-site-ungrouped = { $site } sacado de su grupo
daemon-mutate-site-name-empty = el nombre del sitio no puede estar vacío
daemon-mutate-site-starred = { $site } marcado como favorito
daemon-mutate-site-unstarred = { $site } desmarcado como favorito
daemon-mutate-external-app-invalid = elección de aplicación no válida: { $error }
daemon-mutate-external-app-terminal-global = la preferencia de terminal es global y no se puede definir por sitio
daemon-mutate-external-app-set = preferencia de { $kind } actualizada para { $slot }
daemon-mutate-group-renamed = grupo { $from } renombrado a { $to }

## Project file (.yerd.toml) export and apply jobs (project_file.rs).

daemon-project-no-site-at = no hay ningún sitio en { $path }
daemon-project-belongs-to-site = { $path } pertenece al sitio { $site }; exporta ese sitio en su lugar
daemon-project-no-site-named = no hay ningún sitio llamado '{ $name }'
daemon-project-site-moved = el sitio { $site } ya no sirve { $path }; vuelve a exportarlo
daemon-project-file-exists = { $path } ya existe; vuelve a ejecutar `yerd init` para aplicarlo
daemon-project-no-file = no hay ningún { $file } en { $path }
daemon-project-no-name = no se puede deducir un nombre de sitio a partir de { $path }; define `name` en { $file }
daemon-project-name-busy = ya se está creando o aplicando un sitio llamado "{ $name }"
daemon-project-items-failed = { $count ->
    [one] { $count } elemento no se pudo aplicar
   *[other] { $count } elementos no se pudieron aplicar
}
daemon-project-cancelled = cancelado
daemon-project-done = terminado: { $applied } aplicado(s), { $unchanged } sin cambios, { $warnings } advertencia(s), { $failed } con error
daemon-project-verb-applied = aplicado
daemon-project-verb-installed = instalado
daemon-project-verb-started = iniciado
daemon-project-verb-unchanged = sin cambios
daemon-project-skipped = { $label }: { $message }; omitido
daemon-project-linked = { $name } enlazado
daemon-project-linked-as = esta carpeta está enlazada como { $site }, así que `name = "{ $declared }"` no se aplica
daemon-project-site = sitio { $name }
daemon-project-link-as-failed = enlazar como { $name }: { $message }
daemon-project-not-routed = { $path } se enlazó pero no está enrutado
daemon-project-kept-from-parked = { $what } (conservado del sitio estacionado)
daemon-project-web-root = raíz web { $path }
daemon-project-domain = dominio { $domain }
daemon-project-header = encabezado { $name }
daemon-project-proxy-rule = regla de proxy { $prefix } -> { $target }
daemon-project-idle-timeout = tiempo de inactividad { $minutes } min
daemon-project-process = proceso { $name }
daemon-project-process-order = orden de los procesos
daemon-project-processes-unconfirmed = { $count ->
    [one] se omitió { $count } proceso de { $file }: no confirmado (ejecuta yerd init en una terminal o aplícalo desde la app de Yerd para revisar los comandos)
   *[other] se omitieron { $count } procesos de { $file }: no confirmados (ejecuta yerd init en una terminal o aplícalo desde la app de Yerd para revisar los comandos)
}
daemon-project-process-trust-failed = confianza de los procesos: { $message }
daemon-project-legacy-php = { $label } es una versión antigua y no está instalada; ejecuta `yerd install php { $version } --legacy` y luego `yerd init` de nuevo
daemon-project-install = instalar { $what }
daemon-project-install-failed = instalar { $what }: { $message }
daemon-project-unexpected-reply = { $what }: respuesta inesperada { $reply }
daemon-project-unexpected = respuesta inesperada { $reply }
daemon-project-node-pinned = { $file } fija Node { $pinned }, que prevalece sobre node = "{ $selector }"
daemon-project-start = iniciar { $engine }
daemon-project-start-failed = iniciar { $engine }: { $message }
daemon-project-service-mismatch = { $engine } { $current } está instalado pero { $file } pide { $prefix }; cámbialo con `yerd service change-version { $engine } <version>`
daemon-project-service-unavailable = no hay ninguna versión de { $engine } que coincida con { $prefix } disponible para esta plataforma
daemon-project-ext-php-missing = no se pueden comprobar las extensiones: PHP { $php } no está instalado
daemon-project-ext-no-modules = no se pueden comprobar las extensiones: PHP { $php } no listó sus módulos
daemon-project-ext = extensión { $name }
daemon-project-ext-pcov = extensión { $name } (solo CLI: ejecuta las pruebas con `phpcover`)
daemon-project-ext-xdebug-off = la extensión xdebug está desactivada para PHP { $php }; actívala con `yerd xdebug on { $php }`
daemon-project-ext-missing = la extensión { $name } no está disponible en PHP { $php }; añádela con `yerd php ext add { $php } <path-to.so>`
daemon-project-https-on = HTTPS activado
daemon-project-https-off = HTTPS desactivado

## Site processes (site_processes/).

daemon-processes-stopped-early = { $name } se detuvo antes de estar listo
daemon-processes-none = el sitio { $site } no tiene procesos
daemon-processes-shutting-down = Yerd se está apagando
daemon-processes-site-stopped-early = los procesos de { $site } se detuvieron antes de estar listos
daemon-processes-gone = los procesos de { $site } ya no existen
daemon-processes-a-process = un proceso
daemon-processes-still-starting = sigue iniciándose tras { $seconds } s ({ $running } se está ejecutando); consulta yerd processes list
daemon-processes-still-stopping = sitio { $site }: sigue deteniéndose tras { $seconds } s: { $names }
daemon-processes-runs-once = { $name } se ejecuta una sola vez, así que no hay nada que reiniciar
daemon-processes-manual-refused = { $process } es un proceso manual, así que los agentes de IA no pueden iniciarlo ni reiniciarlo. Inícialo tú desde Yerd o con `yerd processes start`
daemon-processes-all-manual-refused = Todos los procesos de { $site } son manuales, así que los agentes de IA no pueden iniciar ninguno. Inícialos tú desde Yerd o con `yerd processes start`
daemon-processes-busy = los procesos de { $site } se están iniciando o deteniendo; reinicia { $name } cuando estén en ejecución
daemon-processes-name-still-starting = { $name } sigue iniciándose tras { $seconds } s; consulta yerd processes list
daemon-processes-config-invalid = la validación de la configuración falló: { $error }
daemon-processes-config-save-failed = no se pudo guardar la configuración: { $error }
daemon-processes-pidfile-unreadable = { $name } no pudo iniciarse: su archivo PID de una ejecución anterior no se puede leer ({ $message }); restablece el acceso de lectura e inicia { $name } de nuevo, y bórralo solo cuando estés seguro de que los procesos de esa ejecución ya no existen
daemon-processes-old-group-stuck = { $name } no pudo iniciarse: procesos de una ejecución anterior (grupo de procesos { $pgid }) siguen en ejecución tras { $seconds } s; detenlos e inicia { $name } de nuevo
daemon-processes-read-failed = no se pudo leer { $path }: { $error }
daemon-processes-no-launch-env = todavía no hay ningún entorno de lanzamiento disponible
daemon-processes-build-failed = no se pudo construir el comando: { $error }
daemon-processes-log-failed = no se pudo abrir el archivo de registro: { $error }
daemon-processes-spawn-failed = no se pudo iniciar: { $error }
daemon-processes-strays-survived = { $name } dejó procesos que sobrevivieron a SIGKILL
daemon-processes-failed = { $name } falló ({ $reason })
daemon-processes-run-timeout = { $name } no terminó en { $seconds } s
daemon-processes-not-ready = no estaba listo en { $seconds } s
daemon-processes-kept-failing = { $name } sigue fallando
daemon-processes-restart-strays = { $name } no se pudo reiniciar: sus procesos anteriores sobrevivieron a SIGKILL
daemon-processes-exited = { $name } terminó ({ $reason })
daemon-processes-failed-to-start = los procesos del sitio no se pudieron iniciar

## Insights, dumps and Xdebug (insights.rs, dump_server.rs, xdebug.rs).

daemon-insights-site-empty = el nombre del sitio está vacío
daemon-insights-save-failed = no se pudo guardar la configuración: { $error }
daemon-insights-thresholds-invalid = los umbrales deben ser al menos 1, y el mínimo de duplicados al menos 2
daemon-insights-no-request = no hay ninguna petición registrada { $id }
daemon-insights-read-failed = falló la lectura de Insights: { $error }
daemon-insights-read-task-failed = falló la tarea de lectura de Insights: { $error }
daemon-insights-invalid-key = clave de problema no válida `{ $key }`
daemon-insights-clear-failed = falló el borrado de Insights: { $error }
daemon-insights-clear-task-failed = falló la tarea de borrado de Insights: { $error }
daemon-dumps-unknown-feature = función de dump desconocida: { $feature }
daemon-dumps-port-zero = el puerto del servidor de dumps no puede ser cero
daemon-dumps-port-bind-failed = no se puede escuchar en el puerto { $port } del servidor de dumps: { $error }
daemon-xdebug-legacy = Xdebug no está disponible para la versión antigua PHP { $version }
daemon-xdebug-not-built = Xdebug no está compilado para PHP { $version } en { $os }/{ $arch }
daemon-xdebug-stage-timeout = se agotó el tiempo al descargar o probar Xdebug para PHP { $version } tras { $seconds } s; no ha cambiado nada
daemon-xdebug-download-failed = no se pudo descargar Xdebug para PHP { $version }: { $error }
daemon-xdebug-load-failed = Xdebug no se pudo cargar en PHP { $version }: { $error }
daemon-xdebug-shutting-down = el demonio se está apagando; no ha cambiado nada
daemon-xdebug-php-missing = PHP { $version } no está instalado - ejecuta `yerd install php { $version }`
daemon-xdebug-install-failed = no se pudo instalar Xdebug para PHP { $version }: { $error }
daemon-xdebug-library-missing = falta la biblioteca de Xdebug para PHP { $version }; no ha cambiado nada, vuelve a intentarlo para descargarla de nuevo
daemon-xdebug-restart-failed = Ajustes de Xdebug guardados, pero PHP { $version } no se pudo reiniciar: { $error }. Al recargar un sitio que use PHP { $version } se inicia con los nuevos ajustes, o ejecuta `yerd restart php { $version }` para volver a intentarlo
daemon-xdebug-output-dir-failed = no se pudo crear el directorio de salida de Xdebug { $path }: { $error }. Ahí se escriben los archivos de perfilado, traza y gcstats; asegúrate de que se pueda crear como directorio (por ejemplo, elimina un archivo en esa ruta) y vuelve a intentarlo. No ha cambiado nada
daemon-xdebug-hand-registered = hay un Xdebug registrado a mano (`{ $name }`) cargado para PHP { $version }; elimínalo primero con `yerd php ext remove { $version } { $name }`

## WordPress and Laravel app sites (wordpress_*.rs, laravel_app.rs).

daemon-wp-no-site = no hay ningún sitio llamado "{ $site }"
daemon-wp-not-wordpress = "{ $site }" no es un sitio WordPress
daemon-wp-cli-missing = WP-CLI no está instalado
daemon-wp-php-missing = PHP { $version } no está instalado
daemon-tinker-no-site = no hay ningún sitio llamado "{ $site }"
daemon-tinker-empty = no hay código que ejecutar
daemon-tinker-too-large = el código ocupa más de { $max } KB
daemon-tinker-not-laravel = "{ $site }" no es un sitio Laravel (no hay archivo artisan en la raíz del proyecto)
daemon-tinker-not-installed = Tinker no está instalado en "{ $site }"; ejecuta `composer require laravel/tinker` en el proyecto
daemon-wp-list-users-failed = no se pudieron listar los administradores de WordPress: { $error }
daemon-wp-auto-login-off = el inicio de sesión automático de WordPress no está activado para "{ $site }"
daemon-wp-login-unavailable = el inicio de sesión de WordPress con un clic no está disponible en este arranque
daemon-app-route-rules-unsupported = { $name } es un sitio { $framework }; su propio servidor gestiona el enrutamiento, así que las reglas de enrutamiento no se aplican

## Importar ajustes de otras herramientas
daemon-migrate-reason-not-in-project-file = .yerd.toml no tiene un ajuste para esto
daemon-migrate-reason-whole-host-proxy = un proxy de host completo; la importación masiva lo vuelve a crear como proxy de Yerd
daemon-migrate-reason-database-not-created = Yerd declara el servicio pero no crea la base de datos
daemon-migrate-reason-service-unsupported = Yerd no ejecuta este servicio
daemon-migrate-reason-runtime-unsupported = Yerd no ofrece este entorno de ejecución
daemon-migrate-reason-process-field-ignored = los procesos de Yerd no tienen equivalente para este campo
daemon-migrate-reason-unsafe-value = el valor no pasó una comprobación de seguridad
daemon-migrate-reason-invalid-value = el valor no es válido en Yerd
daemon-migrate-reason-claimed = ya lo usa «{ $by }»
daemon-migrate-reason-pin-file-wins = el archivo de versión de Node del proyecto indica otra versión, y Yerd sigue ese archivo
daemon-migrate-reason-conflicting = entra en conflicto con otro ajuste
daemon-migrate-reason-parked-alias = un enlace a la carpeta estacionada «{ $folder }», que Yerd sirve solo con su propio nombre, así que este nombre no se recrea
daemon-migrate-reason-unreadable = no se pudo leer: { $message }
daemon-migrate-read-too-large = el archivo es demasiado grande
daemon-migrate-read-refused = el archivo está fuera de su carpeta o no es un archivo normal
daemon-migrate-conflict-name-taken = el nombre ya lo usa «{ $by }»
daemon-migrate-conflict-folder-missing = la carpeta ya no existe
daemon-migrate-conflict-invalid-name = el nombre no es un nombre válido de Yerd
daemon-migrate-conflict-invalid-upstream = el destino no es una dirección http(s)://host[:puerto]
daemon-migrate-conflict-linked-elsewhere = un enlace con este nombre apunta a otra carpeta
daemon-migrate-no-registry = { $tool } no tiene una lista de sitios que importar; importa sus ajustes proyecto a proyecto
daemon-migrate-source-missing = No se encontró ninguna instalación de { $tool } en esta máquina, o no se pudo leer
daemon-migrate-parked = { $path } estacionada
daemon-migrate-linked = enlazado
daemon-migrate-skipped-conflict = omitido: { $reason }
daemon-migrate-skipped-park-failed = omitido: no se pudo registrar su carpeta estacionada
daemon-migrate-has-project-file = ya tiene un { $file }, se deja sin cambios
daemon-migrate-proxy-added = proxy añadido hacia { $url }
daemon-migrate-done = listo: { $sites } sitio(s) y { $proxies } proxy(s) importados, { $warnings } aviso(s), { $failed } fallido(s)
