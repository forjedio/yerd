### yerd CLI daemon, init and processes commands (keys: cli-commands-*).

## yerd daemon

cli-commands-daemon-unsupported-os = `yerd daemon` solo es compatible con macOS y Linux
cli-commands-daemon-install-unsupported-os = `yerd daemon install` solo es compatible con macOS y Linux
cli-commands-daemon-start-unsupported-os = `yerd daemon start` solo es compatible con macOS y Linux
cli-commands-daemon-package-install = este yerd pertenece a la aplicación de escritorio, que gestiona el demonio por su cuenta; `yerd daemon install` es para instalaciones sin interfaz
cli-commands-daemon-linux-install-as-root = ejecuta `yerd daemon install` con tu propio usuario, no con sudo: registra un servicio de usuario de systemd
cli-commands-daemon-systemd-unsafe-path = { $path } contiene espacios o alguno de % $ " ' \, que ExecStart= de systemd reescribiría; reinstala en una ruta simple (define YERD_INSTALL_DIR para el script de instalación) y vuelve a intentarlo
cli-commands-daemon-linux-desktop-installed = la aplicación de escritorio está instalada ({ $path }) y gestiona el demonio; desinstala primero una de las dos instalaciones
cli-commands-daemon-unit-other-install = { $unit } ya ejecuta { $exec }, de otra instalación de Yerd (¿la aplicación de escritorio?); desinstala primero esa instalación
cli-commands-daemon-unit-foreign = { $unit } existe pero no lo escribió Yerd; elimínalo y vuelve a intentarlo
cli-commands-daemon-no-user-manager = no hay ningún gestor systemd --user accesible para este usuario, así que no se puede registrar el demonio; inicia una sesión completa (o activa linger) y vuelve a intentarlo. El demonio en ejecución no se ha tocado
cli-commands-daemon-unit-not-writable = { $error }; el demonio en ejecución no se ha tocado
cli-commands-daemon-install-needs-root =
    registrar el demonio para que arranque al iniciar el sistema requiere root. Ejecuta:
    {"  "}sudo { $yerd } daemon install
cli-commands-daemon-install-needs-sudo-uid = ejecuta `yerd daemon install` mediante sudo desde la cuenta con la que debe ejecutarse el demonio
cli-commands-daemon-macos-desktop-installed = la aplicación de escritorio está instalada (Yerd.app en /Applications o ~/Applications) y gestiona el demonio; desinstala primero una de las dos instalaciones
cli-commands-daemon-macos-desktop-agent = el demonio de la aplicación de escritorio está registrado en launchd para este usuario; desinstala primero la aplicación de escritorio
cli-commands-daemon-job-other-account = la tarea del demonio está registrada para otra cuenta ({ $user }, que ejecuta { $yerdd }); desinstala primero esa instalación
cli-commands-daemon-hand-started-running = hay en ejecución un demonio que iniciaste a mano; ejecuta primero `yerd daemon stop` (con tu usuario, sin sudo)
cli-commands-daemon-job-other-install = la tarea del demonio registrada ejecuta { $yerdd } como { $user }, no esta instalación; iníciala con el yerd de esa instalación o vuelve a registrarla con `sudo <this yerd> daemon install`
cli-commands-daemon-job-unreadable = el plist de la tarea del demonio registrada no se puede leer como uno escrito por Yerd; vuelve a registrarla con `sudo <this yerd> daemon install`
cli-commands-daemon-job-not-registered = no hay ninguna tarea de demonio sin interfaz registrada; ejecuta primero `sudo { $yerd } daemon install`
cli-commands-daemon-start-needs-sudo-uid = ejecuta `yerd daemon start` mediante sudo desde la cuenta con la que se ejecuta el demonio
cli-commands-daemon-run-as-user = ejecuta `yerd daemon { $verb }` con tu usuario, sin sudo: el demonio se ejecuta con tu usuario
cli-commands-daemon-start-needs-root =
    el demonio es una tarea de sistema de launchd, así que iniciarlo requiere root. Ejecuta:
    {"  "}sudo { $yerd } daemon start
cli-commands-daemon-linger-hint =
    linger está desactivado, así que el demonio solo se ejecuta mientras tienes la sesión iniciada. Para que arranque al iniciar el sistema sin nadie conectado, ejecuta:
    {"  "}sudo loginctl enable-linger { $user }
cli-commands-daemon-stopped = demonio detenido
cli-commands-daemon-still-running = el demonio sigue en ejecución tras la petición de detención
cli-commands-daemon-no-unit-dir = no se puede determinar el directorio de unidades de usuario de systemd ($HOME no está definido)
cli-commands-daemon-cannot-read = no se puede leer { $path }: { $error }
cli-commands-daemon-yerdd-missing = falta { $path }; reinstala con el script de instalación
cli-commands-daemon-old-did-not-exit = el demonio anterior no terminó; detenlo y vuelve a intentarlo
cli-commands-daemon-register-failed = el registro del demonio falló: { $error }
cli-commands-daemon-register-failed-not-restarted = el registro del demonio falló: { $error }; no se pudo volver a iniciar el demonio: { $restart }
cli-commands-daemon-system-unit-other-yerdd = { $unit } ejecuta { $exec }, no el { $yerdd } de esta instalación, así que `yerd update` aquí no actualizará el demonio en ejecución
cli-commands-daemon-registered-systemd = se registró el servicio de usuario de systemd `yerd` ({ $unit }), que ejecuta { $yerdd }
cli-commands-daemon-running = el demonio está en ejecución
cli-commands-daemon-linger-on = linger está activado, así que arranca al iniciar el sistema sin iniciar sesión
cli-commands-daemon-start-failed = el inicio del demonio falló: { $error }
cli-commands-daemon-started = demonio iniciado
cli-commands-daemon-registered-launchd = se registró la tarea de sistema de launchd { $label } ({ $plist }); el demonio se ejecuta como { $user } y arranca al iniciar el sistema
cli-commands-daemon-already-running = el demonio ya está en ejecución
cli-commands-daemon-no-parent-dir = { $path } no tiene directorio padre
cli-commands-daemon-cannot-create = no se puede crear { $path }: { $error }
cli-commands-daemon-cannot-write = no se puede escribir { $path }: { $error }
cli-commands-daemon-cannot-write-to = no se puede escribir en { $path }: { $error }
cli-commands-daemon-helper-failed = yerd-helper no pudo registrar la tarea del demonio (código de salida { $code })
cli-commands-daemon-helper-signalled = yerd-helper fue terminado por una señal

## yerd init

cli-commands-init-answer-yes-or-no = responde s o n
cli-commands-init-no-cwd = no se puede determinar el directorio actual: { $error }
cli-commands-init-aborted = cancelado ({ $error })
cli-commands-init-applying = Aplicando { $file }
cli-commands-init-no-file = no hay ningún { $file } aquí - ejecuta `yerd init` en una terminal para crear uno
cli-commands-init-nothing-written = No se escribió nada.
cli-commands-init-exported = Ajustes de { $site } exportados a { $file }
cli-commands-init-export-no-site = ningún sitio sirve esta carpeta, así que no hay nada que exportar - ejecuta antes `yerd link` o `yerd init` aquí
cli-commands-init-unexpected-reading = respuesta inesperada al leer { $file }
cli-commands-init-processes-intro =
    { $count ->
        [one] { $file } define { $count } comando que Yerd ejecutará para este sitio con tu usuario:
       *[other] { $file } define { $count } comandos que Yerd ejecutará para este sitio con tu usuario:
    }
cli-commands-init-site-root = la raíz del sitio
cli-commands-init-process-line = { $name } ({ $kind }, { $mode }, en { $cwd })
cli-commands-init-allow-processes = ¿Permitir que estos comandos se ejecuten para este sitio?
cli-commands-init-node-pin-note = { $file } fija Node { $selector }; tiene prioridad sobre una versión de Node definida aquí.
cli-commands-init-ask-site-name = Nombre del sitio
cli-commands-init-invalid-site-name = { $name } no es un nombre de sitio válido
cli-commands-init-ask-php = Versión de PHP
cli-commands-init-ask-https = ¿Servir por HTTPS?
cli-commands-init-ask-node = Versión de Node (vacío = no gestionada, `{ $clear }` la borra)
cli-commands-init-ask-services = Servicios (lista separada por comas de motor[@versión], p. ej. mysql@8.4, redis)
cli-commands-init-ask-domains = Dominios adicionales sin el TLD (lista separada por comas, p. ej. admin.acme, *.acme)
cli-commands-init-ask-extensions = Extensiones de PHP necesarias (lista separada por comas, p. ej. redis, imagick)
cli-commands-init-confirm-write = ¿Escribir { $file } y aplicarlo?
cli-commands-init-domain-has-tld = { $domain } ya termina en .{ $tld }; escríbelo sin el TLD
cli-commands-init-service-listed-twice = { $engine } aparece dos veces
cli-commands-init-unexpected-starting =
    { $what ->
        [apply] respuesta inesperada al iniciar la aplicación del archivo
       *[other] respuesta inesperada al iniciar la creación
    }
cli-commands-init-unexpected-polling =
    { $what ->
        [apply] respuesta inesperada al consultar la aplicación del archivo
       *[other] respuesta inesperada al consultar la creación
    }
cli-commands-init-job-cancelled =
    { $what ->
        [apply] aplicación del archivo cancelada
       *[other] creación cancelada
    }
cli-commands-init-cancelling =
    { $what ->
        [apply] cancelando la aplicación del archivo (pulsa Ctrl-C otra vez para dejar de esperar)
       *[other] cancelando la creación (pulsa Ctrl-C otra vez para dejar de esperar)
    }
cli-commands-init-cancel-failed =
    { $what ->
        [apply] no se pudo cancelar la aplicación del archivo: { $problem }
       *[other] no se pudo cancelar la creación: { $problem }
    }
cli-commands-init-unexpected-response = respuesta inesperada

## yerd processes

cli-commands-processes-must-be-positive = debe ser mayor que cero
cli-commands-processes-not-a-count = { $value } no es un número entero ni `default`
cli-commands-processes-not-a-switch = { $value } no es on, off ni default
cli-commands-processes-not-a-readiness = { $value } no es tcp:<port>, file:<path>, delay:<secs> ni default
cli-commands-processes-tcp-port-zero = el puerto tcp debe ser mayor que cero
cli-commands-processes-not-a-tcp-port = { $value } no es un puerto TCP
cli-commands-processes-file-needs-path = file: necesita una ruta
cli-commands-processes-delay-zero = el retardo debe ser mayor que cero
cli-commands-processes-not-seconds = { $value } no es un número de segundos
cli-commands-processes-not-a-signal = { $value } no es term, int ni quit
cli-commands-processes-not-a-field = { $value } no es uno de: { $fields }
cli-commands-processes-nothing-to-change = nada que cambiar: pasa al menos una opción (consulta yerd processes edit --help)
cli-commands-processes-invalid-name = nombre de proceso { $name } no válido: { $error }
cli-commands-processes-invalid-process = proceso no válido: { $error }
cli-commands-processes-no-such-process = el sitio { $site } no tiene ningún proceso llamado { $name }
cli-commands-processes-none-for-site = no hay procesos configurados para { $site }
cli-commands-processes-none = no hay procesos configurados
cli-commands-processes-origin-site = sitio
cli-commands-processes-origin-default = predeterminado
cli-commands-processes-on = activado
cli-commands-processes-off = desactivado
cli-commands-processes-site-header = { $site }: { $phase }, tiempo de inactividad { $minutes } min ({ $idle_origin }), activación por túnel/LAN { $wake } ({ $wake_origin })
cli-commands-processes-error = error: { $error }
cli-commands-processes-none-defined = no hay procesos definidos
cli-commands-processes-col-name = NOMBRE
cli-commands-processes-col-kind = TIPO
cli-commands-processes-col-mode = MODO
cli-commands-processes-col-state = ESTADO
cli-commands-processes-col-pid = PID
cli-commands-processes-col-command = COMANDO
cli-commands-processes-detail-ready = listo: { $ready }
cli-commands-processes-detail-cwd = directorio: { $cwd }
cli-commands-processes-detail-stop = detención: { $signal } y kill tras { $secs } s
cli-commands-processes-detail-restarts = reinicios: { $count }
cli-commands-processes-detail-exit-code = código de salida: { $code }
cli-commands-processes-phase-cold = en frío
cli-commands-processes-phase-warming-up = preparándose
cli-commands-processes-phase-ready = listo
cli-commands-processes-phase-failed = con error
cli-commands-processes-phase-stopping = deteniéndose
cli-commands-processes-state-stopped = detenido
cli-commands-processes-state-starting = iniciándose
cli-commands-processes-state-running = en ejecución
cli-commands-processes-state-exited = finalizado
cli-commands-processes-state-failed = con error
cli-commands-processes-state-stopping = deteniéndose
cli-commands-processes-defaults-title = Valores predeterminados de los procesos de sitio:
cli-commands-processes-built-in = (integrado)
cli-commands-processes-built-in-was = (integrado: { $value })
cli-commands-processes-no-log-output = no hay salida de registro
cli-commands-processes-starting = iniciando los procesos de { $site }; esperando a que estén listos...
cli-commands-processes-restarting = reiniciando { $name } para { $site }; esperando a que esté listo...

cli-commands-adminer-open-failed = no se pudo abrir tu navegador ({ $error }); abre tú mismo la URL de arriba en menos de 30 segundos
cli-commands-adminer-domain-in-use = lo usa { $owner }, así que Adminer no se sirve ahí; cámbialo con `yerd adminer domain <dominio>`
cli-commands-adminer-domain-set = Adminer responde ahora en { $domain }
cli-commands-adminer-domain-saved = Dominio guardado: Adminer responderá en { $domain } cuando esté instalado

## Importar ajustes de otras herramientas
cli-commands-link-import-hint = { $path } tiene ajustes de { $tools }. Ejecuta `yerd init` en esa carpeta para importarlos.
cli-commands-park-import-hint = { $count } proyectos de aquí tienen ajustes de { $tools }.
cli-commands-park-import-bulk = `yerd migrate { $tool }` importa todos los sitios que { $name } conoce en esta máquina. Para importar un solo proyecto, ejecuta `yerd init` en su carpeta.
cli-commands-park-import-each = Ejecuta `yerd init` en la carpeta de cada proyecto para importarlo.
cli-commands-init-no-file-detected = no hay ningún { $file } aquí, pero esta carpeta tiene ajustes de { $tools } - ejecuta `yerd init` en una terminal para importarlos, o `yerd migrate <herramienta>` para importar todos los sitios que conoce una herramienta
cli-commands-init-import-found = Esta carpeta tiene ajustes de { $tools }.
cli-commands-init-import-pick = ¿Desde qué herramienta importar?
cli-commands-init-import-pick-invalid = Escribe un número del 1 al { $count }.
cli-commands-init-import-preview = Se escribirían en { $file } así:
cli-commands-init-import-confirm = ¿Importar estos ajustes? (no inicia el asistente)
cli-commands-migrate-unexpected = respuesta inesperada a la solicitud del plan de importación
cli-commands-migrate-not-found = No se encontró ninguna instalación de { $tool } en esta máquina.
cli-commands-migrate-unreadable = Se encontró una instalación de { $tool } en esta máquina, pero no se pudo leer:
cli-commands-migrate-parked-heading = Carpetas estacionadas:
cli-commands-migrate-already-parked = ya estacionada
cli-commands-migrate-sites-heading = Sitios:
cli-commands-migrate-proxies-heading = Proxies:
cli-commands-migrate-notes-heading = No importado:
cli-commands-migrate-not-imported = no importado:
cli-commands-migrate-action-link = se enlazará
cli-commands-migrate-action-already = ya es un sitio de Yerd
cli-commands-migrate-action-parked = servido desde su carpeta estacionada
cli-commands-migrate-writes = escribe { $file }
cli-commands-migrate-has-file = ya tiene { $file }, se deja sin cambios
cli-commands-migrate-applies-file = tiene un { $file }, se aplicará
cli-commands-migrate-skipped = omitido: { $reason }
cli-commands-migrate-https = HTTPS
cli-commands-migrate-nothing = No hay nada que importar.
cli-commands-migrate-confirm = ¿Importar { $sites } sitio(s), { $parked } carpeta(s) estacionada(s) y { $proxies } proxy(s)?
cli-commands-migrate-processes-intro = { $count } sitio(s) declaran procesos. Yerd ejecuta estos comandos por ti:
cli-commands-migrate-allow-processes = ¿Permitir que se ejecuten estos comandos?
cli-commands-migrate-declined = No se importó nada.
cli-commands-migrate-dry-run = Simulación: no se cambió nada. Ejecuta `yerd migrate { $tool }` en una terminal para confirmar, o añade `--yes` para importar sin preguntar.
cli-commands-worktree-needs-value = { $flag } needs a value
cli-commands-worktree-no-site = the current directory is not inside a site; name one with `--site`
cli-commands-worktree-isolate-share = `share` does not isolate the database; use `yerd worktree db share`
cli-commands-worktree-ready = { $path } is ready.
cli-commands-worktree-none = No worktrees.
cli-commands-worktree-col-parent = PARENT
cli-commands-worktree-col-branch = BRANCH
cli-commands-worktree-col-database = DATABASE
cli-commands-worktree-col-path = PATH
cli-commands-worktree-kept = Kept database { $database } (branch { $branch }); add the branch again with `--db reuse` to use it.
cli-commands-worktree-removed = Removed the worktree. Its branch was kept.
cli-commands-worktree-database-kept = Kept the database { $database }.
cli-commands-worktree-database-dropped = Dropped the database { $database }.
cli-commands-worktree-ask-database = Use the kept database (reuse), start it over and lose its data (reset), or use the main site's (share)?
cli-commands-worktree-ask-remove = Remove { $path }? Any SQLite database file in the folder is deleted too.
cli-commands-worktree-ask-drop = Also drop the database { $database }?
cli-commands-worktree-ask-discard = Discard the uncommitted changes and remove it anyway?
