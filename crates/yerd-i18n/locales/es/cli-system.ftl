### yerd CLI update, uninstall and elevate output (keys: cli-system-*).

## Shared step outcomes

cli-system-step-ok = ok
cli-system-step-failed = error
cli-system-step-skipped = omitido (no configurado)
cli-system-step-failed-exit = error (código de salida { $code })
cli-system-step-failed-signal = error (terminado por una señal)
cli-system-helper-exited = yerd-helper terminó con el código { $code }
cli-system-helper-killed = yerd-helper fue terminado por una señal
cli-system-helper-exit-short = código de salida de yerd-helper: { $code }
cli-system-helper-killed-short = yerd-helper fue terminado

## yerd update --yes

cli-system-update-verification-failed = falló la verificación de la actualización: { $error }
cli-system-update-unknown-kind = tipo de artefacto preparado desconocido recibido del demonio
cli-system-update-applied-restarting = actualización aplicada; Yerd se está reiniciando
cli-system-update-failed = falló la actualización: { $error }
cli-system-update-kind-headless-daemon = este yerd pertenece a una instalación distinta a la del demonio (una instalación sin interfaz); ejecuta en su lugar `yerd update --yes` de la instalación sin interfaz
cli-system-update-kind-desktop-daemon = este yerd es una instalación sin interfaz, pero el demonio pertenece a la aplicación de escritorio; usa en su lugar el actualizador de la aplicación de escritorio
cli-system-update-daemon-restart-reported = el reinicio del demonio informó: { $error } (puede que se inicie automáticamente)
cli-system-update-applied-daemon-restarted = actualización aplicada; el demonio se reinició con la nueva versión
cli-system-update-applied-daemon-stopped = actualización aplicada; el demonio no está en ejecución y usará la nueva versión la próxima vez que se inicie
cli-system-update-installed-restart-failed = la actualización está instalada, pero falló el reinicio del demonio: { $error }. Ejecuta `yerd restart daemon` para cargar la nueva versión
cli-system-update-daemon-dir-mismatch = el demonio en ejecución proviene de { $daemon_dir }, una instalación distinta a la de este yerd ({ $own_dir }); ejecuta en su lugar `yerd update --yes` de esa instalación. No se cambió nada
cli-system-update-service-dir-mismatch = el servicio del demonio ejecuta { $yerdd }, de una instalación distinta a la de este yerd ({ $dir }); ejecuta en su lugar `yerd update --yes` de esa instalación. No se cambió nada
cli-system-update-port-capability-reset = la actualización restableció la capacidad de puertos de yerdd; para volver a usar 80/443, ejecuta `sudo { $dir }/yerd elevate ports` y luego `{ $dir }/yerd restart daemon`
cli-system-update-no-boot-id = el demonio no informó un ID de arranque, así que no se puede confirmar el reinicio
cli-system-update-not-in-applications = Yerd debe estar en /Applications para actualizarse solo (está en { $path }); muévelo allí primero
cli-system-update-dir-not-writable = { $path } no tiene permisos de escritura para ti; la actualización con privilegios aún no está disponible, reinstala desde el .dmg
cli-system-update-not-package-install = { $path } no es una instalación por paquete (se esperaba en /usr/bin); no se instalará un paquete del sistema desde aquí. Si es una instalación sin interfaz, reinstálala con el script de instalación
cli-system-update-in-progress = ya hay otra actualización de { $path } en curso; no se cambió nada
cli-system-update-pkexec-failed = la instalación con privilegios (pkexec) falló o se canceló

## yerd uninstall

cli-system-uninstall-unix-only = `yerd uninstall` (completo) solo es compatible con Unix (macOS/Linux)
cli-system-uninstall-aborted = cancelado — no se cambió nada.
cli-system-uninstall-daemon-job-failed = no se pudo eliminar la tarea del demonio sin interfaz: { $error }. No se eliminó nada más; corrígelo y vuelve a ejecutar `yerd uninstall`
cli-system-uninstall-residue-system-changes = cambios del sistema de `yerd elevate` (confianza de la CA, resolvedor DNS, puertos) — consulta los pasos manuales mostrados arriba
cli-system-uninstall-removed-path-entry = entrada de PATH eliminada de { $path }
cli-system-uninstall-removed = eliminado: { $path }
cli-system-uninstall-removed-symlink = enlace simbólico eliminado: { $path }
cli-system-uninstall-no-passwd-entry = no se puede determinar el usuario que invoca (uid { $uid }) — no hay entrada en passwd
cli-system-uninstall-no-home = no se puede determinar tu directorio personal ($HOME no está definido)
cli-system-uninstall-no-helper = no se encontró yerd-helper para revertir los cambios del sistema: { $error }
cli-system-uninstall-step-remove-ca = quitar la CA del almacén de confianza del sistema
cli-system-uninstall-step-remove-resolver = eliminar la entrada del resolvedor DNS de *.{ $tld }
cli-system-uninstall-resolver-scan-failed = no se pudieron listar los archivos de resolvedor de Yerd, así que solo se eliminó el resolvedor del TLD configurado: { $error }
cli-system-uninstall-step-remove-forwarder = eliminar el redireccionador de puertos
cli-system-uninstall-step-remove-lan-forwarder = eliminar el redireccionador de puertos LAN
cli-system-uninstall-step-remove-daemon-job = eliminar la tarea del demonio sin interfaz
cli-system-uninstall-residue-ca-unknown = puede quedar una CA de yerd en el almacén de confianza del sistema (su certificado no estaba en el disco para identificarla) — elimínala manualmente: { $hint }
cli-system-uninstall-system-job-refusal = el demonio está registrado como tarea launchd del sistema; ejecuta `sudo { $yerd } uninstall`
cli-system-uninstall-linger-note = nota: linger quedó activado para { $user }; desactívalo con `sudo loginctl disable-linger { $user }` si nada más lo necesita
cli-system-uninstall-residue-user-service = detener y desactivar el servicio de usuario de yerd ({ $error })
cli-system-uninstall-residue-deb = binarios instalados en el sistema (una instalación .deb) — elimínalos con: sudo apt purge yerd
cli-system-uninstall-residue-system-binaries = binarios en una ruta del sistema — elimínalos con tu gestor de paquetes
cli-system-uninstall-needs-confirmation = no se desinstalará sin confirmación — vuelve a ejecutar con --yes para continuar sin interacción.
cli-system-uninstall-confirm-prompt = ¿Desinstalar yerd? Escribe 'sí' para confirmar:
cli-system-uninstall-header = Esto desinstalará yerd para el usuario '{ $user }'. Se eliminará:
cli-system-uninstall-item-config = configuración: { $path }
cli-system-uninstall-item-data = datos:         { $path }  (certificados, versiones de PHP instaladas, herramientas, descargas)
cli-system-uninstall-item-cache = caché:         { $path }
cli-system-uninstall-item-path-entry = la entrada de PATH de yerd en los archivos de inicio de tu shell
cli-system-uninstall-item-service = el servicio del demonio de yerd y los binarios yerd / yerdd / yerd-helper / yerd-forward
cli-system-uninstall-item-system = los cambios del sistema de `yerd elevate` (confianza de la CA, resolvedor DNS, puertos)
cli-system-uninstall-ca-hint-macos = abre Acceso a Llaveros → Sistema y elimina el certificado 'Yerd Local CA'
cli-system-uninstall-ca-hint-linux = quita la CA de yerd de tus anclas de confianza y luego ejecuta `sudo update-ca-certificates --fresh` (o `update-ca-trust`)
cli-system-uninstall-warning-not-root = AVISO: no se está ejecutando como root (sudo).
cli-system-uninstall-warning-body =
    Los cambios del sistema de `yerd elevate` necesitan root para revertirse, y
    NO se podrán revertir una vez desinstalado yerd (el binario ya no existirá).
    Se dejarán como están. Cancela y vuelve a ejecutar como `sudo yerd uninstall`,
    o elimínalos manualmente después:
cli-system-uninstall-manual-ca = confianza de la CA: { $hint }
cli-system-uninstall-ca-fingerprint = huella SHA-256 de la CA de yerd: { $fingerprint }
cli-system-uninstall-manual-ports-linux = puertos: el permiso de setcap desaparece automáticamente al eliminar yerdd
cli-system-uninstall-done = yerd se ha desinstalado.
cli-system-uninstall-done-with-leftovers = yerd se ha desinstalado, con algunos restos que debes resolver manualmente:
cli-system-uninstall-open-new-terminal = Abre una terminal nueva para que el cambio de PATH surta efecto.

## yerd elevate

cli-system-elevate-unix-only = elevate solo es compatible con Unix (macOS/Linux)
cli-system-elevate-needs-root = elevate debe ejecutarse como root — prueba: sudo yerd elevate
cli-system-elevate-failed = error: { $error }
cli-system-elevate-browser-trust = Confianza de navegadores (Brave / Chrome / Firefox)
cli-system-elevate-certutil-missing = no se encontró certutil - los navegadores no se actualizaron.
cli-system-elevate-certutil-install = instálalo y vuelve a ejecutar `sudo yerd elevate trust`:
cli-system-elevate-browser-removed = eliminado de { $succeeded }/{ $attempted } { $attempted ->
        [one] almacén
       *[other] almacenes
    } de navegador.
cli-system-elevate-browser-none = aún no se encontró ningún almacén de certificados de navegador - abre tu navegador una vez y vuelve a ejecutar `sudo yerd elevate trust`.
cli-system-elevate-browser-trusted = de confianza en { $succeeded }/{ $attempted } { $attempted ->
        [one] almacén
       *[other] almacenes
    } de navegador.
cli-system-elevate-browser-unexpected = respuesta inesperada al actualizar la confianza de navegadores: { $response }
cli-system-elevate-browser-unreachable = no se pudo contactar con el demonio para actualizar la confianza de navegadores (¿está en ejecución?).
cli-system-elevate-caps-not-dropped = las capacidades no se pueden quitar automáticamente.
cli-system-elevate-caps-manual = ejecútalo manualmente si quieres: sudo setcap -r { $yerdd }
cli-system-elevate-restart-for-ports = reinicia el demonio de yerd (con tu usuario) para que 80/443 surtan efecto.
cli-system-elevate-setcap-reset-note = nota: las actualizaciones de paquetes restablecen setcap — vuelve a ejecutar `elevate ports` entonces.
cli-system-elevate-forwarder-live = el redireccionador de puertos ya está activo; no hace falta reiniciar el demonio.
cli-system-elevate-redirects-drop-port = las redirecciones HTTP→HTTPS de los sitios protegidos dejarán de incluir el puerto :{ $port } en unos segundos.
cli-system-elevate-forwarder-not-reaching = instalado, pero los puertos 80/443 aún no llegan a Yerd; si otro servidor web (Apache, nginx, Valet) ocupa 80/443, detenlo y vuelve a ejecutar `sudo yerd elevate ports`; consulta `yerd doctor`
cli-system-elevate-lan-forwarder-live = el redireccionador de puertos LAN ya está activo; otros dispositivos pueden acceder a 80/443 en { $ip }.
cli-system-elevate-your-lan-ip = tu IP de LAN
cli-system-elevate-provided = ya lo proporciona la configuración del sistema
cli-system-elevate-skipped-unsupported = omitido (no compatible con este equipo)
cli-system-elevate-linux-resolver-needs = La configuración del resolvedor en Linux requiere systemd-resolved, o NetworkManager con dnsmasq y nmcli instalados.
cli-system-elevate-helper-exited = yerd-helper terminó con el estado { $code }
cli-system-elevate-helper-signal = yerd-helper fue terminado por una señal
cli-system-elevate-dns-health-unknown = no se pudo verificar el estado del DNS de Yerd antes de elevar el resolvedor: { $error }
cli-system-elevate-dns-unbound = Yerd no está sirviendo DNS porque no pudo usar el puerto { $port } — libera ese puerto o cambia dns_port, y reinicia Yerd antes de elevar el resolvedor
cli-system-elevate-ports-no-revert = los puertos no se pueden revertir
cli-system-elevate-no-web-ports-fallback = Yerd aún no está sirviendo ningún puerto web (no pudo abrirlos) — configura puertos alternativos que funcionen y reinicia antes de elevar
cli-system-elevate-lan-no-revert = lan no necesita revertirse en Linux (setcap se mantiene; ejecuta `yerd lan disable`)
cli-system-elevate-no-web-ports = Yerd aún no está sirviendo ningún puerto web — configura puertos que funcionen y reinicia antes de elevar
cli-system-elevate-lan-ip-unknown = IP de LAN desconocida — ejecuta primero `yerd lan enable` (y revisa `yerd lan status`)
cli-system-elevate-ports-remedy = reinícialo (`yerd restart daemon`) para que use sus puertos sin privilegios y luego vuelve a ejecutar `sudo yerd elevate ports`; si el modo LAN está activo, vuelve a ejecutar también `sudo yerd elevate lan`
cli-system-elevate-lan-remedy = reinícialo (`yerd restart daemon`) para que use sus puertos sin privilegios y luego vuelve a ejecutar `sudo yerd elevate lan` (y `sudo yerd elevate ports` si la redirección del equipo no se ha actualizado desde el reinicio)
cli-system-elevate-needs-user-account = ejecuta elevate mediante sudo (o la aplicación) desde tu cuenta de usuario
cli-system-elevate-declined-trust = yerd-helper se negó: rechazó eliminar un certificado que no pudo confirmar que fuera de yerd (o la entrada no superó la validación)
cli-system-elevate-declined = yerd-helper se negó: la petición no superó la validación (consulta su mensaje arriba)
cli-system-elevate-legacy-ports-removed = se eliminó la antigua redirección de puertos pf; ejecuta `sudo yerd elevate ports` para restaurar 80/443 en este Mac
cli-system-elevate-legacy-lan-removed = se eliminó la antigua redirección LAN de pf; ejecuta `sudo yerd elevate lan` para restaurar el acceso LAN en 80/443
cli-system-elevate-privileged-port-held = el demonio está ocupando directamente un puerto privilegiado (http { $http }, https { $https }); { $remedy }
cli-system-elevate-describe-trust = confiando en la CA local en el almacén del sistema
cli-system-elevate-describe-untrust = quitando la CA local del almacén del sistema
cli-system-elevate-describe-resolver = enrutando *.{ $tld } → { $addr }
cli-system-elevate-describe-resolver-restore = restaurando tu resolvedor anterior de *.{ $tld } (o eliminando la ruta de yerd si no había copia de seguridad)
cli-system-elevate-describe-resolver-remove = eliminando la ruta *.{ $tld }
cli-system-elevate-describe-setcap = otorgando cap_net_bind_service a yerdd
cli-system-elevate-describe-noop = (sin acción)
cli-system-elevate-describe-forwarder = instalando el redireccionador de puertos de launchd 80→{ $http }, 443→{ $https }
cli-system-elevate-describe-forwarder-remove = eliminando el redireccionador de puertos
cli-system-elevate-describe-lan-setcap = otorgando cap_net_bind_service a yerdd (igual que ports)
cli-system-elevate-describe-lan-forwarder = instalando el redireccionador de puertos LAN de launchd 80→{ $http }, 443→{ $https }
cli-system-elevate-describe-lan-forwarder-remove = eliminando el redireccionador de puertos LAN
cli-system-elevate-start-daemon-first = inicia primero el demonio de yerd y vuelve a intentarlo
cli-system-elevate-no-current-exe = no se puede determinar el ejecutable actual: { $error }
cli-system-elevate-exe-no-parent = el ejecutable actual no tiene directorio padre
cli-system-elevate-stat-failed = no se pueden leer los metadatos de { $path }: { $error }
cli-system-elevate-run-failed = no se puede ejecutar { $path }: { $error }
cli-system-elevate-not-owned = { $path } no pertenece al uid { $uid }; se rechaza confiar en él
cli-system-elevate-world-writable = { $path } tiene permisos de escritura para el grupo o para todos; se rechaza confiar en él

cli-system-tld-needs-root = cambiar el TLD modifica la configuración DNS del sistema y debe ejecutarse como root, prueba: sudo yerd tld set <nombre>
cli-system-tld-reset-needs-root = cambiar el TLD modifica la configuración DNS del sistema y debe ejecutarse como root, prueba: sudo yerd tld reset
cli-system-tld-invalid = «{ $tld }» no es un TLD válido: usa una sola etiqueta de letras, dígitos y guiones
cli-system-tld-public = .{ $tld } es un dominio de nivel superior público; elige un nombre privado como yerd
cli-system-tld-reserved = .{ $tld } es un nombre de uso especial que los navegadores y los resolvedores no tratan como un TLD normal; elige otro nombre
cli-system-tld-numeric = .{ $tld } parece un número, así que los navegadores leerían los nombres de los sitios como direcciones IP; elige un nombre con letras
cli-system-tld-punycode = .{ $tld } es un nombre IDNA (xn--), que Yerd no admite; elige un nombre sencillo como yerd
cli-system-tld-checking = comprobando que Yerd puede cambiar a .{ $tld }
cli-system-tld-install = dirigiendo *.{ $tld } al servidor DNS de Yerd ({ $addr })
cli-system-tld-uninstall = eliminando el resolvedor de *.{ $tld }
cli-system-tld-commit = cambiando Yerd a .{ $tld } y reiniciándolo
cli-system-tld-done = Yerd ahora sirve los sitios en *.{ $tld }. Ejecuta `yerd doctor` para comprobar la resolución de nombres.
cli-system-tld-restart-unconfirmed = Yerd cambió a .{ $tld }, pero su reinicio no se confirmó ({ $cause }); ejecuta `yerd doctor`
cli-system-tld-outcome-unknown = el daemon dejó de responder tras el cambio, así que no se sabe si el TLD cambió; ejecuta `yerd doctor`
cli-system-tld-rolling-back = volviendo a .{ $tld }
cli-system-tld-rolled-back = no ha cambiado nada: Yerd sigue sirviendo .{ $tld }
cli-system-tld-rollback-incomplete = la reversión no se completó del todo; ejecuta `yerd doctor` y después `sudo yerd elevate resolver`
cli-system-tld-busy = ya hay otro cambio de TLD en curso; espera a que termine y vuelve a intentarlo
cli-system-tld-lock-failed = no se pudo obtener el bloqueo de cambio de TLD { $path }: { $error }
cli-system-tld-lock-unsafe = se rechaza usar el bloqueo de cambio de TLD { $path }: no es un archivo normal propiedad de root
cli-system-tld-interrupted = interrumpido: terminando o revirtiendo el cambio de TLD, espera un momento
cli-system-tld-stage-timeout = el daemon no respondió en { $seconds } segundos
cli-system-tld-already-switched = el daemon ya sirve .{ $tld }, así que no se revierte nada
