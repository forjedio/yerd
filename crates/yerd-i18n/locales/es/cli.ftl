### yerd CLI output (keys: cli-*).

cli-language-current = Idioma: { $name } ({ $code })
cli-language-set = Idioma cambiado a { $name } ({ $code }).

cli-prompt-hint-default-yes = S/n
cli-prompt-hint-default-no = s/N

## Client errors (error.rs)

cli-error-daemon-not-running = el demonio no está en ejecución: inicia `yerdd` ({ $cause })
cli-error-ipc = ipc: { $cause }
cli-error-platform = plataforma: { $cause }
cli-error-fingerprint = huella de la CA no válida: se esperan 64 caracteres hexadecimales en minúsculas

## Top-level dispatch (lib.rs, main.rs)

cli-main-runtime-failed = no se puede crear el runtime de tokio: { $cause }
cli-lib-unix-only = { $command } solo está disponible en macOS y Linux
cli-lib-service-saved = guardado - reinicia para aplicar: yerd service restart { $service }
cli-lib-update-channel-preview = mostrando el canal { $channel }; tu preferencia guardada no cambia - añade --yes para cambiarla
cli-lib-unexpected-response = respuesta inesperada: { $response }
cli-lib-unexpected-status-response = respuesta inesperada a Status: { $response }
cli-lib-unexpected-daemon-response = respuesta inesperada del demonio
cli-lib-restart-timeout = se agotó el tiempo esperando a que el demonio vuelva a arrancar
cli-lib-lan-enable-restart-unconfirmed = la activación de LAN se guardó, pero no se pudo confirmar el reinicio del demonio: { $cause }
cli-lib-lan-disable-restart-unconfirmed = la desactivación de LAN se guardó, pero no se pudo confirmar el reinicio del demonio: { $cause }
cli-lib-lan-restart-manually = reinícialo manualmente para que el cambio surta efecto.
cli-lib-lan-enabled = Exposición LAN activada y demonio reiniciado.
cli-lib-lan-next-macos = Siguiente: instala la redirección LAN (una sola vez, requiere root):
cli-lib-lan-next-macos-ports = (esto también requiere `sudo yerd elevate ports` — ejecútalo primero si aún no lo has hecho).
cli-lib-lan-next-linux =
    Asegúrate de haber ejecutado `sudo yerd elevate ports` para que Yerd escuche en 80/443, y abre
    80/443/1053 a tu LAN en el cortafuegos del equipo (consulta `yerd lan status`).
cli-lib-lan-provision = Después configura un dispositivo con:  yerd remote-setup
cli-lib-lan-check = Comprueba la exposición en cualquier momento con:  yerd lan status
cli-lib-lan-disabled = Exposición LAN desactivada y demonio reiniciado (los puntos de escucha vuelven a loopback).
cli-lib-lan-forwarder-remove = El redireccionador de puertos LAN de macOS es un estado privilegiado aparte — elimínalo con:
cli-lib-lan-forwarder-residual = Hasta que lo hagas, `yerd lan status` lo marcará como residual.
cli-lib-lan-status-off = Exposición LAN: DESACTIVADA (los sitios se sirven solo en loopback).
cli-lib-lan-status-enable-hint = Actívala con:  yerd lan enable
cli-lib-lan-status-residual-note = Nota: si antes ejecutaste `sudo yerd elevate lan`, elimina el redireccionador LAN residual con `sudo yerd unelevate lan`.
cli-lib-lan-status-on = Exposición LAN: ACTIVADA (configurada).
cli-lib-lan-status-address = {"  "}Dirección LAN:    { $ip }
cli-lib-lan-status-address-unknown = {"  "}Dirección LAN:    <falló la detección — las respuestas recurren a loopback>
cli-lib-lan-status-bootstrap-listening = {"  "}Arranque:         escuchando (ejecuta `yerd remote-setup` para configurar un dispositivo)
cli-lib-lan-status-bootstrap-unbound = {"  "}Arranque:         NO escuchando (¿puerto ocupado? revisa `lan_setup_port`)
cli-lib-lan-status-macos-redirect = {"  "}Redirección macOS: ejecuta `sudo yerd elevate lan` (y `elevate ports`) si 80/443 aún no son accesibles desde la LAN.
cli-lib-lan-status-linux-firewall = {"  "}Linux:            asegúrate de que `sudo yerd elevate ports` esté aplicado y de que el cortafuegos del equipo permita desde tu LAN los puertos TCP 80/443, el puerto 1053 (UDP y TCP), el puerto de configuración remota (`lan_setup_port`, TCP 7073 por defecto) y los puertos de los sitios abiertos (TCP 7400-7599).

## Sitios abiertos en la red local (lan_cmd.rs)

cli-lan-open-url = { $site } está abierto en la red local en { $url }
cli-lan-open-scan = Escanéalo con un teléfono conectado a la misma red:
cli-lan-open-inactive = { $site } tiene el puerto LAN { $port }, pero todavía no se sirve: el modo LAN está desactivado o no se encontró la dirección local de este equipo. Ejecuta `yerd lan status` para ver cuál de los dos.
cli-lan-open-unbound = { $site } tiene el puerto LAN { $port }, pero no se pudo abrir el puerto. Libéralo y vuelve a ejecutar `yerd lan open { $site }`.
cli-lan-closed = { $site } ya no se sirve en la red local.
cli-lan-status-sites = {"  "}Sitios abiertos:
cli-lan-status-sites-none = {"  "}Sitios abiertos:  ninguno (abre uno con `yerd lan open <site>`)
cli-lan-status-site-idle = {"    "}{ $site }  puerto { $port } (no se sirve ahora)
cli-lan-warning-env-url = Aviso: { $key } en .env apunta a un host .{ $tld }, así que los enlaces o recursos generados a partir de él no cargarán en el dispositivo.
cli-lan-warning-vite = Nota: el sitio usa Vite, cuyo servidor de desarrollo se queda en este equipo, así que la recarga en caliente no llegará al dispositivo. Detén el servidor de desarrollo (`npm run dev`) y ejecuta `npm run build` para servir los recursos compilados.
cli-lib-update-json-unsupported = --json no es compatible con `update --yes` (aplicar); úsalo con la comprobación `yerd update`
cli-lib-update-channel-set = canal de actualización establecido en { $channel }
cli-lib-unexpected-setting-channel = respuesta inesperada al establecer el canal de actualización
cli-lib-unexpected-checking-updates = respuesta inesperada al buscar actualizaciones
cli-lib-unexpected-staging-update = respuesta inesperada al preparar la actualización
cli-lib-unexpected-starting-install = respuesta inesperada al iniciar la instalación
cli-lib-unexpected-polling-install = respuesta inesperada al seguir la instalación
cli-lib-unexpected-starting-login = respuesta inesperada al iniciar el inicio de sesión
cli-lib-unexpected-polling-login = respuesta inesperada al seguir el inicio de sesión
cli-lib-update-stable-unknown = desconocida
cli-lib-update-prerelease-force = estás en la versión preliminar { $current } (por delante de la estable { $stable }); la vuelta automática a una versión anterior aún no es compatible - reinstala la versión estable manualmente
cli-lib-update-prerelease = en la versión preliminar { $current }, por delante de la estable { $stable } - sin cambios (usa --force para forzar la vuelta a una versión anterior cuando sea compatible)
cli-lib-update-up-to-date = ya está actualizado ({ $current })
cli-lib-update-unverified = no se pudo verificar la información de actualización: los datos del servidor de actualizaciones no coincidían con su firma. Vuelve a intentarlo en unos minutos.
cli-lib-update-the-update = la actualización
cli-lib-update-downloading = descargando y verificando { $target }…
cli-lib-update-applier-failed = falló la tarea de aplicación: { $cause }
cli-lib-install-cancelled = instalación cancelada
cli-tinker-no-site-here = el directorio actual no está dentro de ningún sitio de Yerd; indica el sitio, p. ej. `yerd tinker my-app -e 'User::count()'`
cli-tinker-read-stdin-failed = no se pudo leer el código desde stdin: { $error }
cli-tinker-cancelling = cancelando la ejecución (pulsa Ctrl-C otra vez para dejar de esperar)
cli-tinker-cancelled = ejecución cancelada
cli-tinker-unexpected = respuesta inesperada del daemon
cli-open-unknown-site = no hay ningún sitio llamado '{ $site }'. Ejecuta `yerd sites` para ver los sitios registrados
cli-open-no-site-here = el directorio actual no está dentro de ningún sitio de Yerd; indica el sitio, p. ej. `yerd edit my-app`
cli-open-opened = { $site } abierto en { $app }
cli-open-opened-system-editor = { $site } abierto con la aplicación predeterminada del sistema
cli-open-opened-system-terminal = { $site } abierto en la terminal predeterminada
cli-open-system-default = la aplicación predeterminada del sistema
cli-open-fell-back = { $missing } no está instalado, así que se usó { $app } en su lugar; elige otra aplicación en Ajustes
cli-open-unexpected = respuesta inesperada del daemon
cli-lib-login-cancelled = inicio de sesión cancelado
cli-lib-backup-unreadable = no se puede leer el archivo de copia de seguridad { $path }: { $cause }
cli-lib-backup-not-file = no se puede leer el archivo de copia de seguridad { $path }: no es un archivo
cli-lib-db-restore-needs-yes = no se reemplazará la base de datos sin confirmación; vuelve a ejecutar con --yes para continuar sin interacción
cli-lib-db-restore-confirm = ¿Reemplazar la base de datos { $name }? Si existe, primero se guarda su estado actual como instantánea y luego se elimina y se vuelve a crear antes de la restauración. Escribe 'sí' para confirmar:
cli-lib-db-restore-confirm-no-snapshot = ¿Reemplazar la base de datos { $name }? Se elimina y se vuelve a crear antes de la restauración, y no se guarda ninguna instantánea de su estado actual. Escribe 'sí' para confirmar:
cli-lib-db-drop-needs-yes = no se eliminará la base de datos sin confirmación; vuelve a ejecutar con --yes para continuar sin interacción
cli-lib-db-drop-confirm = ¿Eliminar la base de datos { $name }? No se puede deshacer. Escribe 'sí' para confirmar:
cli-lib-db-snapshot-delete-needs-yes = no se eliminará la instantánea sin confirmación; vuelve a ejecutar con --yes para continuar sin interacción
cli-lib-db-snapshot-delete-confirm = ¿Eliminar la instantánea { $id } de la base de datos { $name }? No se puede deshacer. Escribe 'sí' para confirmar:
cli-lib-s3-drop-bucket-needs-yes = no se eliminará el bucket sin confirmación; vuelve a ejecutar con --yes para continuar sin interacción
cli-lib-s3-drop-bucket-confirm = ¿Eliminar el bucket { $name } y todos sus objetos? No se puede deshacer. Escribe 'sí' para confirmar:
cli-lib-db-snapshot-keep-saved = guardado - se conservarán { $count } instantánea(s) sin nombre por base de datos a partir de la próxima instantánea
cli-lib-path-unresolvable = no se puede resolver { $path }: { $cause }
cli-lib-cwd-unresolvable = no se puede resolver el directorio actual: { $cause }
cli-lib-creating-app = Creando { $name } en { $path }
cli-lib-link-no-name = no se puede deducir un nombre de sitio a partir de '{ $path }'; ejecuta `yerd link <name> { $path }` para definir uno explícitamente
cli-lib-doctor-daemon-down-title = El demonio no está en ejecución
cli-lib-doctor-daemon-down-detail = No se pudo contactar con el demonio de yerd a través de su socket IPC.
cli-lib-doctor-daemon-down-remedy = inicia el demonio: yerdd
cli-lib-php-path-hint = → asegúrate de que { $path } esté en tu PATH para el comando `php`
cli-lib-php-path-provides = {"  "}(también proporciona `php<ver>` y `phpcover`/`php<ver>cover` para la cobertura con pcov)
cli-lib-php-path-shadowed = {"  "}nota: `php` apunta actualmente a { $existing } - pon { $path } antes en el PATH para reemplazarlo

## Site scoping and secrets (site_scope.rs, secret.rs)

cli-scope-daemon-unavailable = no se pudo contactar con el demonio de yerd para comprobar una versión de PHP fijada por el sitio — se usa la versión global predeterminada
cli-secret-stdin-unreadable = no se pudo leer el token desde la entrada estándar: { $cause }
cli-secret-missing = no se indicó ningún token - pásalo como argumento o por la entrada estándar
