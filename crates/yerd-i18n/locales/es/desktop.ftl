### Desktop app tray, native menus and window titles (keys: desktop-*).

desktop-tray-open = Abrir Yerd
desktop-tray-update-yerd = Actualizar Yerd
desktop-tray-update-php = Actualizar PHP
desktop-tray-update-node = Actualizar Node
desktop-tray-daemon-running = ● Demonio en ejecución
desktop-tray-daemon-stopped = ○ Demonio detenido
desktop-tray-check-updates = Buscar actualizaciones
desktop-tray-start-daemon = Iniciar demonio
desktop-tray-restart-daemon = Reiniciar demonio
desktop-tray-stop-daemon = Detener demonio
desktop-tray-default-php = PHP predeterminado:
desktop-tray-new-laravel-site = Nuevo sitio Laravel…
desktop-tray-link-site = Enlazar sitio
desktop-tray-park-directory = Estacionar directorio
desktop-tray-jump-to-site = Ir a un sitio…
desktop-tray-mail = Correo
desktop-tray-mail-unread = Correo ({ $count })
desktop-tray-mail-unread-many = Correo (99+)
desktop-tray-dumps = Dumps
desktop-tray-sites = Sitios
desktop-tray-services = Servicios
desktop-tray-about = Acerca de
desktop-tray-quit = Salir de Yerd
desktop-tray-starting = Iniciando…
desktop-tray-restarting = Reiniciando…
desktop-tray-stopping = Deteniendo…

desktop-menu-file = Archivo
desktop-menu-edit = Edición
desktop-menu-view = Visualización
desktop-menu-window = Ventana
desktop-menu-close = Cerrar
desktop-menu-minimize = Minimizar
desktop-menu-zoom = Zoom
desktop-menu-about = Acerca de { $app }
desktop-menu-services = Servicios
desktop-menu-hide = Ocultar { $app }
desktop-menu-hide-others = Ocultar otros
desktop-menu-quit = Salir de { $app }
desktop-menu-undo = Deshacer
desktop-menu-redo = Rehacer
desktop-menu-cut = Cortar
desktop-menu-copy = Copiar
desktop-menu-paste = Pegar
desktop-menu-select-all = Seleccionar todo
desktop-menu-fullscreen = Activar/desactivar pantalla completa

desktop-window-dumps = Dumps de Yerd
desktop-window-mails = Correos

## Daemon start diagnostics hints (one actionable line each).

desktop-hint-pending-approval = Aprueba Yerd en Ajustes del Sistema → Ítems de inicio; se conectará automáticamente.
desktop-hint-translocated = Yerd se está ejecutando desde una ubicación temporal. Mueve Yerd.app a tu carpeta Aplicaciones y vuelve a intentarlo.
desktop-hint-yerdd-missing = No se encontró el demonio incluido (yerdd). Reinstala Yerd.
desktop-hint-dns-port = Otro servicio está usando el puerto DNS. Cambia `dns_port` en yerd.toml o detén el resolvedor en conflicto.
desktop-hint-already-running = Ya hay otro demonio de Yerd en ejecución.
desktop-hint-older-daemon = El demonio en segundo plano está ejecutando una versión anterior de Yerd y no puede leer la configuración actual; puede que no haya terminado de actualizarse. Vuelve a registrarlo (desactiva y vuelve a activar el ítem de inicio del demonio en Ajustes) o elimina las copias antiguas de Yerd.app.
desktop-hint-detached-spawn = No se detectó systemd --user en esta sesión, así que el demonio se inició en modo independiente y no se ejecutará al iniciar sesión.
desktop-hint-start-error = Error al iniciar: { $error }
