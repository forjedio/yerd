### yerd CLI response rendering in map.rs (keys: cli-map-*).

## Usage errors

cli-map-php-legacy-not-default = PHP { $version } es una versión antigua sin soporte y no puede ser la versión global predeterminada (`yerd use`). Aún puede servir sitios individuales (`yerd use <site> { $version }`) y ejecutarse con `php{ $version }`.
cli-map-use-default-needs-site = `--default` quita la versión de PHP fijada de un sitio: `yerd use <site> --default`. Para establecer PHP { $version } como versión global predeterminada, ejecuta `yerd use { $version }`.
cli-map-php-legacy-needs-flag = PHP { $version } es una versión antigua sin soporte. Puede contener vulnerabilidades de seguridad sin parchear, no tiene cobertura de código (phpcover) ni yerd-dumps, y no puede definirse como versión predeterminada. Vuelve a ejecutar con `--legacy` para instalarla de todos modos: `yerd install php { $version } --legacy`.
cli-map-tool-version-node-only = solo Node admite un selector de versión de herramienta
cli-map-node-exact-version = se esperaba una versión exacta de Node instalada, como 22.12.0; se recibió { $version }
cli-map-update-php-no-flags = --yes/--edge/--stable/--force se aplican a `yerd update` (sin subcomando); `yerd update php` no admite ninguno
cli-map-service-no-overrides = { $service } no admite sobrescrituras de configuración
cli-map-managed-by-yerd = { $key } lo gestiona Yerd: { $hint }
cli-map-proxy-edit-missing-url = falta la URL de destino para la regla { $site }{ $prefix }: uso: yerd proxy edit <site> <prefix> <url>
cli-map-invalid-prefix = prefijo de ruta { $prefix } no válido: debe empezar por '/'
cli-map-invalid-domain = dominio { $domain } no válido: { $reason }
cli-map-domain-empty = no puede estar vacío
cli-map-domain-needs-tld = debe ser un dominio completo, incluido el TLD
cli-map-domain-empty-label = contiene una etiqueta vacía
cli-map-domain-wildcard-leftmost = '*' solo se permite como la etiqueta más a la izquierda
cli-map-domain-bad-chars = las etiquetas solo pueden contener [a-z0-9-] (o un '*' inicial)
cli-map-token-required = se requiere un token
cli-map-no-token-action = esta acción de túnel no admite token
cli-map-invalid-php-version = versión de PHP { $input } no válida: { $error }
cli-map-ext-path-utf8 = la ruta de la extensión debe ser UTF-8 válido
cli-map-unknown-php-setting = ajuste de PHP { $setting } desconocido; ajustes admitidos: { $supported }
cli-map-invalid-site-name = nombre de sitio { $name } no válido: { $error }
cli-map-invalid-target-name = nombre de sitio o proxy { $name } no válido: { $error }

## Tunnels and secrets

cli-map-cleanup-unknown = puede que se haya iniciado un enlace rápido de Cloudflare que siga siendo público - revisa `yerd tunnel status` y detenlo con `yerd tunnel stop <site> --provider cloudflare`
cli-map-unsupported-provider = El demonio de Yerd en ejecución aún no admite compartir con { $provider } - reinicia Yerd e inténtalo de nuevo
cli-map-cleanup-failed = { $site } puede seguir siendo público a través de su enlace rápido de Cloudflare - detenlo con `yerd tunnel stop { $site } --provider cloudflare`
cli-map-prompt-ngrok-token = Pega tu authtoken de ngrok:{ " " }
cli-map-prompt-zrok-token = Pega el token de tu cuenta de zrok:{ " " }

## Service notes

cli-map-meilisearch-note = los índices de Meilisearch no se transfieren entre versiones; reconstrúyelos con Laravel Scout (scout:sync-index-settings y scout:import). Los datos de la versión anterior se conservan hasta uninstall --purge.
cli-map-release-line-note = { $name } { $new } usa su propio directorio de datos (vacío salvo que ya hayas ejecutado { $new } antes); tus datos de { $old } se quedan en data-{ $old } y vuelven si regresas a { $old }.
cli-map-service-updated = { $service } se ha actualizado al parche más reciente de su línea de versiones

## Shared words

cli-map-unknown = desconocido
cli-map-yes = sí
cli-map-no = no
cli-map-not-installed = no instalado
cli-map-default-tag = (por defecto)
cli-map-default-suffix = { $value } (por defecto)
cli-map-installed-suffix = { $value } (instalado)
cli-map-primary-suffix = { $domain } (principal)
cli-map-apex-shadowed-by = ápex ocultado por { $by }
cli-map-managed-by = (gestionado por { $service })
cli-map-state-running = en ejecución
cli-map-state-stopped = detenido
cli-map-state-failed = con errores

## Table column headings

cli-map-col-name = NOMBRE
cli-map-col-kind = TIPO
cli-map-col-php = PHP
cli-map-col-secure = PROTEGIDO
cli-map-col-served = SERVIDO
cli-map-col-docroot = RAÍZ
cli-map-col-front-ctrl = CONTROLADOR
cli-map-col-domain = DOMINIO
cli-map-col-wordpress = WORDPRESS
cli-map-col-id = ID
cli-map-col-from = DE
cli-map-col-subject = ASUNTO
cli-map-col-service = SERVICIO
cli-map-col-state = ESTADO
cli-map-col-port = PUERTO
cli-map-col-version = VERSIÓN
cli-map-col-enabled = ACTIVADO
cli-map-col-installed = INSTALADO
cli-map-col-update = ACTUALIZACIÓN
cli-map-col-available = DISPONIBLE
cli-map-col-tool = HERRAMIENTA
cli-map-col-status = ESTADO
cli-map-col-commands = COMANDOS
cli-map-col-location = UBICACIÓN
cli-map-col-site = SITIO
cli-map-col-provider = PROVEEDOR
cli-map-col-url = URL
cli-map-col-binary = BINARIO
cli-map-col-settings = AJUSTES
cli-map-col-exposed-site = SITIO EXPUESTO
cli-map-col-hostname = NOMBRE DE HOST
cli-map-col-created = CREADO
cli-map-col-size = TAMAÑO

## Network

cli-map-network-mode = modo: { $mode }
cli-map-network-manual = manual: http { $http } / https { $https }
cli-map-network-same-as-http = igual que http
cli-map-network-in-use = en uso: http { $http } / https { $https } (origen: { $source })
cli-map-network-direct = directo
cli-map-network-bypass = excepciones: { $list }
cli-map-network-in-use-direct = en uso: directo (sin proxy)
cli-map-network-your-bypass = tus excepciones: { $list }
cli-map-network-via = vía { $via } ({ $source })
cli-map-network-request-failed = la petición falló

## Sites and domains

cli-map-domains-no-site = no hay ningún sitio llamado { $name } (los dominios de un proxy se listan con `yerd proxy list`)
cli-map-domains-none = Aún no hay sitios.
cli-map-sites-none = no hay sitios
cli-map-site-parked = estacionado
cli-map-site-linked = enlazado
cli-map-site-direct = directo
cli-map-parked-none = no hay carpetas estacionadas

## Self-update

cli-map-update-current = Actual:
cli-map-update-latest-stable = Última estable:
cli-map-update-latest-edge = Última edge:
cli-map-update-channel = Canal:
cli-map-update-status = Estado:
cli-map-update-source = Origen:
cli-map-update-available = actualización disponible: { $version }
cli-map-update-up-to-date-prerelease = actualizado (en una versión preliminar por delante de stable)
cli-map-update-up-to-date = actualizado
cli-map-update-source-cached = en caché (sin conexión - últimos valores conocidos)
cli-map-update-source-live = en directo
cli-map-update-source-unverified = en caché (el manifiesto de actualización no superó la verificación de firma - últimos valores conocidos)

## Node

cli-map-node-none = no hay versiones de Node instaladas
cli-map-node-installed = versiones de Node instaladas:

## Generic replies

cli-map-no-log-output = no hay salida de registro
cli-map-no-overrides = no hay sobrescrituras
cli-map-no-databases = no hay bases de datos
cli-map-no-snapshots = no hay instantáneas
cli-map-snapshot-keep = se conservan las { $count } instantánea(s) sin nombre más recientes por base de datos; las instantáneas con nombre nunca se eliminan
cli-map-db-job-snapshot = instantánea
cli-map-db-job-restore = restauración
cli-map-db-job-import = importación
cli-map-no-buckets = no hay buckets
cli-map-bucket-stats = { $objects } { $objects ->
        [one] objeto
       *[other] objetos
    }, { $size } ({ $bytes } { $bytes ->
        [one] byte
       *[other] bytes
    })
cli-map-bucket-dropped = bucket eliminado - { $objects } { $objects ->
        [one] objeto eliminado
       *[other] objetos eliminados
    }
cli-map-s3-endpoint = endpoint: { $endpoint }
cli-map-s3-access-key = clave de acceso: { $key }
cli-map-s3-secret-key = clave secreta: { $key }
cli-map-s3-secret-hidden = (oculta - pasa --show-secret)
cli-map-unexpected-response = respuesta inesperada del demonio

## PHP and Xdebug

cli-map-php-none-installed = no hay versiones de PHP instaladas (por defecto: { $default }) - `yerd install php { $default }`
cli-map-xdebug-on-modes = activado   modos: { $modes }  inicio: { $start }
cli-map-xdebug-on-not-loaded = activado (no disponible en esta plataforma, no cargado)
cli-map-xdebug-off = desactivado
cli-map-xdebug-not-available = no disponible
cli-map-xdebug-ide-port = Tu IDE debería escuchar en el puerto { $port } por defecto (o en el que indique cualquier sobrescritura de `xdebug.client_port`).
cli-map-php-update-available = actualización disponible: { $installed } → { $latest }
cli-map-php-settings = ajustes:
cli-map-php-overrides = (sobrescribe { $value })
cli-map-php-overrides-default = (sobrescribe el valor predeterminado { $default })
cli-map-php-default = valor predeterminado de PHP
cli-map-php-global = global { $value }
cli-map-php-none-available = no se encontraron versiones de PHP instalables para esta plataforma
cli-map-php-legacy-heading = Versiones antiguas (sin soporte - sin cobertura, sin dumps, no pueden ser la versión predeterminada):
cli-map-php-ext-none = no hay extensiones de PHP personalizadas registradas
cli-map-php-ext-missing = (¡falta!)

## Proxies, headers and routes

cli-map-proxies-none = no hay proxies configurados
cli-map-proxies-whole-host = Proxies de host completo:
cli-map-proxies-domains = dominios: { $list }
cli-map-proxies-path-rules = Reglas de ruta:
cli-map-headers-none-for = no hay encabezados de respuesta configurados para { $site }
cli-map-headers-none = no hay encabezados de respuesta configurados
cli-map-headers-title = Encabezados de respuesta:
cli-map-routes-none-for = no hay reglas de enrutamiento configuradas para { $site }
cli-map-routes-none = no hay reglas de enrutamiento configuradas
cli-map-routes-title = Reglas de enrutamiento:

## Laravel Rust and Go

cli-map-laravel-rust-app-on = { $site }: aplicación Laravel Rust en 127.0.0.1:{ $port }
cli-map-laravel-go-app-on = { $site }: aplicación Laravel Go en 127.0.0.1:{ $port }
cli-map-laravel-go-problem = Go requiere atención: { $problem }
cli-map-app-managed = Yerd ejecuta `npm run dev` con la primera petición (proceso { $process }), tras un `npm install` único si falta node_modules. Para ejecutarlo tú mismo: { $command }
cli-map-app-unmanaged-start = Yerd no la ejecuta. Iníciala en la carpeta del sitio con:
cli-map-app-unmanaged-let = o deja que Yerd la ejecute: { $command }
cli-map-laravel-rust-trust-proxies = src/app.rs no llama a trust_proxies, así que la aplicación no confiará en los encabezados X-Forwarded-* de Yerd (HTTPS y host). Añade:
cli-map-laravel-go-trust-proxies = bootstrap/app.go no define m.Proxies, así que la aplicación ignora los encabezados X-Forwarded-* de Yerd y genera URL http:// en HTTPS. Añade dentro de la función Middleware:

## Remote setup

cli-map-remote-setup-intro = Ejecuta esto en el OTRO dispositivo (necesita sudo, curl y openssl):
cli-map-remote-setup-how =
    Cómo funciona: descarga el instalador autónomo de Yerd por HTTP, comprueba que
    su SHA-256 coincide con el que aparece EN ESTA PANTALLA (el ancla de confianza)
    y luego lo ejecuta - instalando la CA incluida (almacén del sistema, más
    Firefox/Chromium/Brave en Linux) y apuntando los dominios de los sitios de Yerd a este host. Si el hash no
    coincide, la cadena '&&' se detiene antes de sudo. El código caduca en { $minutes } { $minutes ->
        [one] minuto
       *[other] minutos
    } y es de un solo uso.
    El hash es lo que lo hace seguro - no te lo saltes. Para deshacerlo más tarde en
    el dispositivo:  sudo bash yerd-setup.sh uninstall

## Mail

cli-map-mails-none = no hay correos capturados
cli-map-mail-no-subject = (sin asunto)
cli-map-mail-from = De:
cli-map-mail-to = Para:
cli-map-mail-subject = Asunto:
cli-map-mail-html-only = (mensaje solo HTML - ábrelo en el visor de la interfaz gráfica)
cli-map-mail-empty = (mensaje vacío)

## Services and tools

cli-map-services-none = no hay servicios
cli-map-services-none-available = no hay servicios disponibles
cli-map-tools-none = no hay herramientas
cli-map-tool-installed = instalado
cli-map-tool-external = externo
cli-map-tool-external-version = externo { $version }
cli-map-tool-found = encontrado
cli-map-tool-found-version = encontrado { $version }
cli-map-tool-not-installed-found-needs = no instalado ({ $found }, requiere { $min }+)
cli-map-tool-not-installed-found = no instalado ({ $found })

## Tunnels

cli-map-tunnels-cloudflared-missing = no instalado (ejecuta `yerd install tool cloudflared`)
cli-map-tunnels-none = no hay túneles activos
cli-map-tunnel-password = (contraseña)
cli-map-tunnel-static-domain = (dominio estático)
cli-map-tunnel-online = en línea
cli-map-tunnel-retrying = con errores, reintentando
cli-map-tunnel-connecting = conectando
cli-map-tunnel-reconnecting = reconectando
cli-map-provider-ready = listo
cli-map-provider-needs-setup = requiere configuración
cli-map-provider-update = actualiza a { $version } en Herramientas
cli-map-provider-account-connected = cuenta conectada
cli-map-provider-no-account = sin cuenta
cli-map-provider-no-token = sin token
cli-map-provider-token = token { $hint }
cli-map-provider-token-domain = { $token }, dominio { $domain }
cli-map-provider-enabled = activado
cli-map-provider-not-enabled = no activado
cli-map-provider-default = por defecto para nuevos enlaces compartidos: { $provider }
cli-map-named-tunnels-none = no hay túneles con nombre
cli-map-named-tunnels-zone = dominio autorizado: { $zone }

## Status

cli-map-status-label-daemon = demonio
cli-map-status-label-version = versión
cli-map-status-label-tld = tld
cli-map-status-label-http = http
cli-map-status-label-https = https
cli-map-status-label-ports = puertos
cli-map-status-label-dns = dns
cli-map-status-label-ca = ca
cli-map-status-label-resolver = resolvedor
cli-map-status-label-load = carga
cli-map-status-label-sites = sitios
cli-map-status-label-php = php
cli-map-status-daemon-running = en ejecución (pid { $pid }, activo desde hace { $uptime }{ $rss })
cli-map-status-http-unbound = sin servir - no se pudo escuchar en { $port } (ejecuta `yerd doctor`)
cli-map-status-https-unbound = sin servir - no se pudo escuchar en { $port }
cli-map-status-ports-conflict = conflicto: otro proceso está usando 80/443 (ejecuta `yerd doctor`)
cli-map-status-stale-redirect = redirección obsoleta: el redireccionador apunta a un puerto inactivo (ejecuta `sudo yerd elevate ports` y luego `sudo yerd elevate lan` si la LAN está activada; consulta `yerd doctor`)
cli-map-status-stale-lan-redirect = redirección LAN obsoleta: otros dispositivos llegan a un puerto inactivo (ejecuta `sudo yerd elevate lan`; consulta `yerd doctor`)
cli-map-status-dns-unbound = sin resolver - no se pudo escuchar en el puerto { $port } (ejecuta `yerd doctor`)
cli-map-status-ca-trusted = de confianza: { $trusted }  ({ $path })
cli-map-status-resolver-installed = instalado: { $installed }
cli-map-status-resolver-hint = no instalado: accede a los sitios en http://localhost{ $port }/~<name>.{ $tld }
cli-map-status-sites = { $parked } { $parked ->
        [one] estacionado
       *[other] estacionados
    }, { $linked } { $linked ->
        [one] enlazado
       *[other] enlazados
    }, { $secured } { $secured ->
        [one] protegido
       *[other] protegidos
    }
cli-map-status-php-none = ninguna instalada
cli-map-port-redirected = redirigido
cli-map-port-fallback = alternativo

## Doctor

cli-map-doctor-no-findings = sin hallazgos
cli-map-doctor-no-fixes = no había correcciones automáticas aplicables
cli-map-doctor-applied-fixes = correcciones aplicadas:
cli-map-doctor-needs-attention = aún requiere atención:
