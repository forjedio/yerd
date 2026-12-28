### Daemon (yerdd) tools messages (keys: daemon-*).

daemon-tools-error-download = error en la descarga: { $detail }
daemon-tools-error-integrity = error en la comprobación de integridad: { $detail }
daemon-tools-error-unpack = error al descomprimir: { $detail }
daemon-tools-error-unsupported-host = { $tool } no está disponible para esta plataforma
daemon-tools-error-needs-php = { $tool } (requiere una versión de PHP instalada) no está disponible para esta plataforma
daemon-tools-error-needs-composer = { $tool } (instala Composer primero) no está disponible para esta plataforma
daemon-tools-error-unknown = herramienta desconocida { $id }

daemon-tools-installing = Instalando { $tool }…
daemon-tools-installed = { $tool } instalado
daemon-tools-install-error = Error: { $error }
daemon-tools-fetching-release = Obteniendo la información de la versión de { $tool }…
daemon-tools-downloading = Descargando { $asset }…
daemon-tools-installed-version = { $tool } { $version } instalado
daemon-tools-extracting = Extrayendo…

daemon-tools-node-resolving = Resolviendo Node { $selector }
daemon-tools-node-downloading = Descargando { $asset }
daemon-tools-node-verifying = Verificando el SHA-256
daemon-tools-node-unpacking = Descomprimiendo

daemon-tools-rustup-no-home = no se puede determinar tu directorio personal
daemon-tools-rustup-updating = Actualizando la cadena de herramientas estable de Rust con { $rustup }…
daemon-tools-rustup-init-missing = rustup-init terminó, pero falta { $path }
daemon-tools-rustup-downloading-init = Descargando rustup-init…
daemon-tools-rustup-verifying = Verificando…
daemon-tools-rustup-running-init = Ejecutando rustup-init (stable, perfil predeterminado)…

daemon-tools-go-missing = Go no está instalado. Laravel Go necesita Go { $min } o posterior: ejecuta `yerd install tool go` o haz clic en Instalar en la tarjeta de Go en Herramientas de Yerd.
daemon-tools-go-path-unknown = Yerd no pudo leer el PATH de tu shell de inicio de sesión, así que no puede saber qué Go usará el sitio. Laravel Go necesita { $min } o posterior; `yerd install tool go` instala uno que siempre va primero.
daemon-tools-go-version-unknown = Yerd no pudo leer la versión del Go en { $path }. Laravel Go necesita { $min } o posterior; si el sitio no arranca, ejecuta `yerd install tool go`.
daemon-tools-go-managed-too-old = El Go { $version } de Yerd es anterior a { $min }, la versión que necesita Laravel Go. Ejecuta `yerd install tool go` para actualizarlo (o usa Actualizar en la fila de Go en Herramientas de Yerd cuando muestre una actualización).
daemon-tools-go-external-too-old = Go { $version } está instalado en { $path }, pero se necesita { $min } o posterior. Ejecuta `yerd install tool go` o haz clic en Instalar Go en la tarjeta de Go en Herramientas de Yerd; el Go de Yerd va antes que él en el PATH.
daemon-tools-go-create-fix = haz clic en Instalar Go en Nuevo sitio o en Herramientas, o ejecuta `yerd install tool go`.
daemon-tools-go-create-missing = Go no está instalado. Laravel Go necesita Go { $min } o posterior: haz clic en Instalar Go en Nuevo sitio o en la tarjeta de Go en Herramientas, o ejecuta `yerd install tool go`.
daemon-tools-go-create-path-unknown = Yerd no pudo leer el PATH de tu shell de inicio de sesión para encontrar Go. Laravel Go necesita { $min } o posterior: { $fix }
daemon-tools-go-create-version-unknown = Yerd no pudo leer la versión del Go en { $path }. Laravel Go necesita { $min } o posterior: { $fix }
daemon-tools-go-create-managed-too-old = Go { $version } está instalado, pero se necesita { $min } o posterior: haz clic en Actualizar Go en Nuevo sitio, usa Actualizar en la fila de Go en Herramientas de Yerd, o ejecuta `yerd install tool go`.
daemon-tools-go-create-external-too-old = Go { $version } está instalado en { $path }, pero se necesita { $min } o posterior: haz clic en Instalar Go en Nuevo sitio o en Herramientas (el Go de Yerd va antes que él en el PATH), o ejecuta `yerd install tool go`.

daemon-tools-laravel-cli-version-mismatch = el Laravel CLI descargado indica la versión { $reported }, se esperaba { $version }
daemon-tools-laravel-cli-install-failed = no se pudo instalar el Laravel CLI: { $error }
daemon-tools-laravel-cli-go-fix = haz clic en Actualizar Laravel CLI en Nuevo sitio, o ejecuta `yerd install tool laravel-cli` (o usa Actualizar en la fila de Laravel CLI en Herramientas de Yerd cuando muestre una actualización).
daemon-tools-laravel-cli-too-old = Laravel CLI { $version } está instalado, pero Laravel Go necesita { $min } o posterior: { $fix }
daemon-tools-laravel-cli-version-unknown = Yerd no pudo leer la versión del Laravel CLI. Laravel Go necesita { $min } o posterior: { $fix }

daemon-adminer-not-installed = Adminer no está instalado. Ejecuta `yerd install tool adminer` o haz clic en Instalar en la tarjeta de Adminer en Herramientas de Yerd.
daemon-adminer-unsupported = Adminer no puede abrir este motor de base de datos. Usa su propio cliente, por ejemplo `clickhouse-client`.
daemon-adminer-not-routed = Adminer está instalado, pero Yerd no pudo escribir los archivos que necesita para servirlo (consulta el registro del daemon). Reinstálalo con `yerd install tool adminer`.
daemon-adminer-files-failed = Adminer se descargó, pero Yerd no pudo escribir los archivos que necesita para servirlo (consulta el registro del daemon), así que todavía no se sirve. Ejecuta `yerd install tool adminer` para volver a intentarlo.
daemon-adminer-domain-in-use = { $domain } lo usa { $owner }, así que Adminer no se sirve ahí. Asigna otro dominio a Adminer con `yerd adminer domain <dominio>` o en la fila de Adminer en Herramientas de Yerd.
daemon-adminer-php-missing = Adminer funciona con tu versión de PHP predeterminada ({ $php }), que no está instalada. Instálala con `yerd install php { $php }`.
daemon-adminer-invalid-database = nombre de base de datos no válido { $name }: { $detail }
daemon-adminer-unreachable = El proxy web de Yerd no está en ejecución o los nombres .{ $tld } no se resuelven, así que no se puede abrir Adminer. Ejecuta `yerd doctor` para ver por qué.
daemon-web-tool-invalid-domain = { $domain } no se puede usar como dominio de una herramienta web: { $detail }
daemon-web-tool-wildcard-domain = el dominio de una herramienta web no puede ser un comodín
daemon-web-tool-domain-claimed = { $domain } ya lo usa { $owner }. Elige un dominio que no use ningún sitio ni proxy.
