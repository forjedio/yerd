# Referencia de configuración {#configuration-reference}

Yerd guarda todo su estado persistente en un único archivo TOML: `yerd.toml`. Esta página documenta dónde está ese archivo, cada campo del esquema, los valores por defecto, cómo funcionan el versionado y la migración del esquema, y cómo se mantienen seguros los guardados. Todo lo que aparece aquí se basa en el crate [`yerd-config`](/developer/crates/yerd-config).

::: tip Rara vez lo editas a mano
El demonio (`yerdd`) es el dueño de `yerd.toml`. En el día a día lo cambias desde la [CLI](./cli/) o la [app de escritorio](../guide/desktop-app), y el demonio reescribe el archivo de forma atómica. Editarlo a mano también funciona (Yerd analiza y vuelve a validar el archivo en cada carga), pero la CLI es el camino más seguro.
:::

::: tip ¿Buscas `.yerd.toml`?
Esta página trata del `yerd.toml` propio de Yerd, por usuario. El `.yerd.toml` que confirmas dentro de un proyecto (nombre del sitio, PHP, servicios y más para `yerd init`) se documenta en la [referencia del archivo de proyecto](./project-file).
:::

## Dónde está el archivo de configuración {#where-the-config-file-lives}

El archivo siempre se llama `yerd.toml` y está en el directorio de configuración de tu usuario, que depende del sistema operativo:

| SO    | Directorio de configuración               | Ruta completa                                          |
| ----- | ----------------------------------------- | ------------------------------------------------------ |
| macOS | `~/Library/Application Support/io.yerd.Yerd` | `~/Library/Application Support/io.yerd.Yerd/yerd.toml` |
| Linux | `$XDG_CONFIG_HOME/yerd` (por defecto `~/.config/yerd`) | `~/.config/yerd/yerd.toml`                       |

Estas rutas vienen del resolvedor de directorios de [`yerd-platform`](/developer/crates/yerd-platform), que usa el crate `directories` con el calificador `io` / `yerd` / `Yerd`. El directorio se crea cuando hace falta, la primera vez que el demonio guarda; no se garantiza que exista antes.

El demonio resuelve la ruta una sola vez al arrancar y recurre a `<config dir>/yerd.toml` salvo que se haya pasado una ruta explícita en la línea de comandos de `yerdd serve`. Si el archivo no existe, el demonio parte de los valores por defecto integrados y escribe el archivo con el primer cambio.

::: info Configuración frente a datos frente a ejecución
`yerd.toml` es el único archivo del directorio de *configuración*. Los certificados están en el directorio de *datos*, los registros en el de *caché* y el socket IPC en el de *ejecución*. Consulta [Arquitectura](/developer/architecture) y [El demonio](../guide/daemon) para ver la estructura completa.
:::

## Esquema de nivel superior {#top-level-schema}

Cada campo de abajo corresponde uno a uno con un campo de `schema.rs`. En disco, el archivo siempre empieza con la línea `version`, seguida de las claves escalares y después de las subtablas.

| Clave       | Tipo TOML            | Significado                                                        | Por defecto    |
| ----------- | -------------------- | ----------------------------------------------------------------- | -------------- |
| `version`   | entero               | Versión del esquema en disco. **Obligatoria**; esta versión escribe `46`. | `n/a (required)` |
| `tld`       | cadena               | TLD que sirve el resolvedor de Yerd.                              | `"test"`       |
| `dns_port`  | entero (u16)         | Puerto de loopback del responder DNS `.test` integrado.           | `1053`         |
| `update_channel` | cadena          | Canal de autoactualización: `"stable"` o `"edge"`.                | `"stable"`     |
| `symlink_protection` | booleano    | Se niega a servir recursos o scripts alcanzados mediante un enlace simbólico que resuelve fuera de la raíz de documentos del sitio. | `true` |
| `mcp_enabled` | booleano           | Ofrece las herramientas de Yerd a agentes de IA locales por MCP (`yerd mcp`). | `false`        |
| `lan_enabled` | booleano           | Expone los sitios `.test` a otros dispositivos de la LAN ([`yerd lan`](cli/lan)). | `false`   |
| `lan_setup_port` | entero (u16)    | Puerto del endpoint de configuración de dispositivos remotos en la LAN. | `7073`         |
| `language`  | cadena               | Idioma de la interfaz de la CLI y la app de escritorio: `"en"`, `"fr"`, `"es"`, `"nl"`, `"de"` o `"zh"` ([`yerd language`](cli/language)). | tomado del locale del SO (`"en"` al actualizar) |
| `db_snapshot_keep` | entero (u32) | Cuántas instantáneas sin nombre de base de datos se conservan por base de datos ([`yerd db snapshot keep`](cli/db)). Debe ser 1 o más. | `10` |
| `worktree_location` | cadena       | Dónde crea Yerd los worktrees de git: dentro (`"inside"`) del proyecto o junto a él (`"sibling"`). | `"inside"` |
| `scanned_repos` | array de cadenas | Checkouts principales cuyos worktrees Yerd ya ha examinado. Gestionado por el demonio. | vacío |
| `ports`     | tabla                | Puertos de escucha HTTP / HTTPS.                                  | `80` / `443`   |
| `php`       | tabla                | Valores por defecto de PHP, ajustes ini globales, sobrescrituras por versión y ajustes del pool. | ver abajo |
| `parked`    | tabla                | Rutas de los directorios estacionados.                            | vacío          |
| `linked`    | array de tablas      | Sitios enlazados explícitamente.                                  | vacío          |
| `overrides` | array de tablas      | Sobrescrituras por sitio para sitios **estacionados**.            | vacío          |
| `services`  | tabla                | Tablas `[services.<id>]` por servicio; solo los servicios con `enabled` activado se inician al arrancar. | vacío          |
| `mail`      | tabla                | Servidor SMTP integrado de captura de correo.                     | activado / `2525` |
| `dumps`     | tabla                | Ajustes de telemetría de la extensión: el interruptor global de captura, el puerto y las señales capturadas. | activado / `2304` |
| `tunnel`    | tabla                | Compartir sitios: túneles con nombre de Cloudflare, contraseñas de compartición, proveedores de túnel. | vacío          |
| `groups`    | tabla                | Grupos de sitios definidos por el usuario y pertenencia de cada sitio. | vacío          |
| `domains`   | tabla                | Conjuntos de dominios por sitio y por proxy (principal, alias, subdominios, comodines). | vacío |
| `proxies`   | array de tablas      | Proxies inversos de host completo (`reverb.test` → una URL de destino). | vacío          |
| `proxy_rules` | tabla              | Reglas de proxy inverso por prefijo de ruta, por sitio.           | vacío          |
| `route_rules` | tabla              | Reglas de enrutamiento por prefijo de ruta, por sitio (prefijo → un archivo dentro del sitio). | vacío       |
| `response_headers` | tabla         | Encabezados de respuesta personalizados por sitio y por proxy (nombre + valor) que se añaden a cada respuesta. | vacío       |
| `network`   | tabla                | Proxy HTTP saliente para las descargas de Yerd y las herramientas que ejecuta. | detección del sistema |
| `favourites` | tabla              | Sitios marcados con estrella en la app de escritorio.             | vacío          |
| `added`     | tabla                | Cuándo se añadió cada sitio, para la lista Añadidos recientemente de la app de escritorio. | vacío       |
| `insights`  | tabla                | Sitios con la grabación de Insights activada y los umbrales de detección de problemas. | vacío / ver abajo |
| `laravel_rust` | tabla             | Puertos de loopback de los sitios Laravel Rust.                   | vacío          |
| `laravel_go` | tabla               | Puertos de loopback de los sitios Laravel Go.                     | vacío          |
| `web_tools` | tabla                | Dominios de las herramientas web que Yerd sirve él mismo (Adminer). | vacío          |
| `lan_ports` | tabla                | El puerto de LAN propio de cada sitio abierto con [`yerd lan open`](cli/lan). | vacío |
| `external_apps` | tabla              | Editor y terminal preferidos para la aplicación de escritorio y `yerd edit` / `yerd term`. | vacío |

::: warning Las claves desconocidas se rechazan
El analizador usa `deny_unknown_fields` en todos los niveles. Una clave mal escrita o sobrante (en el nivel superior o dentro de `[ports]`, `[php]`, `[parked]`, una entrada `[parked.claims."<docroot>"]`, `[mail]`, `[dumps]`, `[dumps.features]`, `[domains]`, una entrada `[domains.linked.<name>]` / `[domains.parked."<docroot>"]` / `[domains.proxy.<name>]`, `[proxy_rules]`, `[route_rules]`, `[response_headers]`, `[network]`, `[favourites]`, `[added]`, `[insights]`, `[insights.thresholds]`, `[laravel_rust]`, `[laravel_go]`, `[web_tools]`, `[web_tools.adminer]`, `[lan_ports]`, `[external_apps]`, `[external_apps.editor]`, `[external_apps.terminal]`, `[external_apps.site_editors.<name>]`, una entrada `[[proxies]]`, una tabla `[services.<id>]`, una entrada `[[linked]]`, una entrada `[[overrides]]` o una entrada `[[php.extensions.<version>]]`) es un error de análisis grave: el demonio se negará a cargar el archivo en lugar de ignorarla en silencio.

Los mapas libres son la excepción, porque sus claves *son* los datos. `[services.<id>.overrides]` (igual que `[php.directives."<version>"]`) acepta nombres de directiva arbitrarios, así que `deny_unknown_fields` no se aplica *dentro* de él: en su lugar se comprueba la forma de las claves, y una clave incorrecta se descarta en vez de hacer fallar la carga. Sí se sigue aplicando a la tabla `[services.<id>]` que lo contiene.
:::

### `version` {#version}

La versión del esquema. Esta clave es **obligatoria**: si falta `version` es un error grave (`MissingVersion`), y un valor no entero o negativo se rechaza (`NonIntegerVersion`). La versión actual del esquema es `46`, y Yerd siempre escribe `version = 46`. Los archivos antiguos, de `version = 1` a `version = 45`, se migran automáticamente al cargarse. Consulta [Versionado del esquema](#schema-versioning-and-migration) más abajo.

### `tld` {#tld}

El dominio de nivel superior al que responde el resolvedor de Yerd, sin punto inicial. El valor por defecto es `test`, lo que te da `myapp.test`. El valor lo valida `yerd-core`: se rechazan los espacios en blanco, y un punto final se elimina en silencio (`"test."` pasa a ser `"test"`). Consulta [DNS y dominios .test](../guide/dns).

Para cambiarlo, usa `sudo yerd tld set <name>` (o los Ajustes de la aplicación de escritorio) en lugar de editar el archivo: el comando también traslada el resolvedor del sistema y reescribe los nombres que guarda Yerd. Un nuevo TLD debe ser una sola etiqueta que no sea un TLD público, `local`, `localhost`, `onion`, `invalid`, un número (`123`, `0x1f`) ni una etiqueta `xn--`. Consulta [Cambiar el TLD](../guide/dns#changing-the-tld).

### `dns_port` {#dns-port}

El puerto UDP/TCP de loopback en el que escucha el responder DNS `.test` integrado. El valor por defecto es `1053`. Un puerto fijo (no efímero) mantiene válida, entre reinicios del demonio, la configuración del resolvedor instalada por `yerd elevate resolver`. Un valor de `0` significa "efímero" y está pensado solo para desarrollo y pruebas: no se mantiene entre reinicios.

::: tip ¿Puerto ya en uso?
Si otro proceso ocupa `dns_port`, el demonio no consigue escuchar en él y te indica que cambies `dns_port` en `yerd.toml` o que liberes el puerto.
:::

### `symlink_protection` {#symlink-protection}

Por defecto (`true`), el proxy se niega a servir un recurso estático (o a resolver un script) alcanzado a través de un enlace simbólico cuyo destino resuelve **fuera** de la raíz de documentos del propio sitio solicitado, y responde con un `403` explícito. Es una medida de seguridad: de lo contrario, un enlace simbólico dentro de un sitio podría apuntar el servidor a archivos arbitrarios de cualquier otra parte del equipo.

Ponlo en `false` para permitir esos enlaces simbólicos. El caso que lo motiva es un tema padre/hijo de WordPress compartido, guardado en su propio directorio junto a tus sitios y enlazado simbólicamente en `wp-content/themes/`: con la protección activada, sus recursos dan 403; con ella desactivada, se sirven. El ajuste es global (todos los sitios) y se puede cambiar desde la app de escritorio en **Ajustes › Seguridad**; el cambio surte efecto de inmediato, sin reiniciar el demonio.

::: warning Desactivado, confía en todos los enlaces simbólicos del árbol
Mientras está desactivado, un enlace simbólico se sigue allí donde resuelva, no solo dentro de la carpeta estacionada. Combinado con un túnel público (`yerd-tunnel`), eso puede exponer archivos más allá de la raíz de un sitio. Déjalo activado salvo que necesites específicamente un enlace simbólico entre directorios como el del tema compartido de arriba.
:::

### `mcp_enabled` {#mcp-enabled}

Si `yerd mcp` ofrece las herramientas de Yerd a agentes de IA locales mediante el Model Context Protocol. Por defecto es `false`: exponer Yerd a los agentes es algo que activas explícitamente, desde la app de escritorio en **Ajustes › Integraciones y seguridad › Agentes de IA (MCP)**.

El demonio no ejecuta ningún servidor MCP propio: guarda este indicador y lo muestra en su estado. Cada sesión de agente ejecuta un proceso `yerd mcp` de corta duración que lo lee, así que **activarlo** llega a las sesiones de agente que ya están en marcha (en su siguiente llamada a una herramienta), mientras que **desactivarlo** se aplica a las sesiones que se inicien después. Consulta la [guía de agentes de IA](../guide/ai-agents).

::: warning No es una barrera de seguridad
El indicador controla el *descubrimiento* de las herramientas, no el acceso. Cualquier proceso que se ejecute con tu usuario ya puede hablar con el demonio de Yerd a través de su socket (así funciona la CLI `yerd`), así que desactivarlo no aísla a Yerd del software local.
:::

### `language` {#language}

El idioma de la interfaz que usan la CLI `yerd`, la app de escritorio (ventanas, bandeja y menús) y los mensajes propios del demonio: `"en"` (inglés), `"fr"` (francés), `"es"` (español), `"nl"` (neerlandés), `"de"` (alemán) o `"zh"` (chino simplificado). Cámbialo con [`yerd language`](cli/language) o desde la app de escritorio en **Ajustes › Apariencia › Idioma**; ambos surten efecto de inmediato y el otro cliente lo sigue.

En el primer arranque, el demonio guarda el idioma del sistema si Yerd lo admite. Un valor ya guardado en `language` tiene prioridad.

En chino, la escritura tiene prioridad sobre la región. `Hans` indica chino simplificado (`zh-Hans-TW`) y `Hant`, chino tradicional (`zh-Hant-CN`). Si se omite la escritura, solo `zh`, `zh-CN`, `zh-SG` y `zh-MY` seleccionan el chino simplificado. Para el chino tradicional (incluidos `zh-TW`, `zh-HK` y `zh-MO`) y otras configuraciones regionales no admitidas, Yerd usa el inglés y deja `language` sin definir.

Los usuarios que actualizan desde una versión sin idiomas siguen en inglés: una instalación actualizada se lee como `"en"`, valor que se guarda en `yerd.toml` con el siguiente cambio de configuración (o al arrancar si la instalación anterior nunca lo escribió) y que puedes cambiar con `yerd language` o en Ajustes. Hasta que se rellena, la CLI y la app de escritorio recurren por su cuenta al locale del SO.

El texto traducido es solo para mostrar. La salida legible por máquinas (`--json`, los `code` de error, los nombres de las herramientas MCP) y las líneas de registro siguen en inglés, igual que los mensajes que vienen de otras herramientas que ejecuta Yerd.

### `db_snapshot_keep` {#db-snapshot-keep}

Cuántas [instantáneas de base de datos](cli/db) sin nombre se conservan por base de datos. Tras cada `yerd db snapshot create` correcto, se borran las instantáneas sin nombre más antiguas de esa base de datos que superen este número; las instantáneas tomadas con nombre nunca se podan. Un único valor se aplica a todas las bases de datos. Cámbialo con `yerd db snapshot keep <count>` o desde la tarjeta **Bases de datos** de la app de escritorio. La clave no existe hasta que se define, lo que equivale a `10`; `0` se rechaza.

### `worktree_location` {#worktree-location}

Dónde crea Yerd un worktree de git cuando no se indica una ruta. `"inside"` lo pone en la carpeta del proyecto, en `<project>/<project>-<branch>`; `"sibling"` lo pone junto al proyecto, en `<project>-<branch>`. Los worktrees existentes se quedan donde están. La clave no aparece mientras tiene el valor por defecto, `"inside"`.

### `scanned_repos` {#scanned-repos}

Los checkouts principales cuyos worktrees Yerd ha leído correctamente al menos una vez. Los worktrees que ya existen en el primer examen de un repositorio se sirven pero no se preparan; los que aparecen después se preparan por completo. Lo gestiona el demonio; no deberías necesitar editarlo.

### `[ports]` {#ports}

Los puertos de escucha HTTP y HTTPS del proxy, más los puertos sin root a los que recurre el demonio cuando no puede usar los privilegiados.

| Clave            | Tipo TOML     | Significado                                                                      | Por defecto |
| ---------------- | ------------- | --------------------------------------------------------------------------------- | ------- |
| `http`           | entero (u16)  | Puerto de escucha HTTP.                                                          | `80`    |
| `https`          | entero (u16)  | Puerto de escucha HTTPS.                                                         | `443`   |
| `fallback_http`  | entero (u16)  | Puerto HTTP sin root al que pasa el demonio cuando no puede escuchar en `http` sin elevación. | `8080`  |
| `fallback_https` | entero (u16)  | Puerto HTTPS sin root al que pasa el demonio cuando no puede escuchar en `https` sin elevación. | `8443`  |

El valor por defecto es el par conocido de la IANA `80 / 443`. Escuchar en estos puertos privilegiados puede requerir elevación en macOS y Linux: consulta [Elevación y privilegios](../guide/elevation). Si prefieres evitar la elevación, cambia al par alternativo sin privilegios `8080 / 8443`:

```toml
[ports]
http = 8080
https = 8443
```

`fallback_http` y `fallback_https` son los puertos en los que escucha el demonio en lugar de `http`/`https` cuando arranca en modo degradado (sin poder obtener los puertos privilegiados sin elevación), de modo que el proxy se levanta igualmente en vez de no arrancar. Se pueden editar desde la tarjeta Puertos web de los Ajustes de la app de escritorio, además de a mano.

Reglas de validación (aplicadas por `Config::validate`): ni `http` ni `https` pueden ser `0`, y deben ser distintos (`HttpPortZero`, `HttpsPortZero`, `HttpHttpsPortsEqual`). Ambos puertos alternativos deben ser `>= 1024` (la alternativa existe precisamente para no necesitar elevación, así que una alternativa privilegiada se rechaza con `FallbackPortPrivileged`), y `fallback_http`/`fallback_https` deben ser distintos entre sí (`FallbackPortsEqual`).

### `[php]` {#php}

Valores por defecto de PHP que se aplican a todos los sitios.

| Clave              | Tipo TOML | Significado                                                  | Por defecto |
| ------------------ | --------- | ------------------------------------------------------------ | ------- |
| `default`          | cadena    | Versión de PHP por defecto para los sitios nuevos (p. ej. `"8.3"`). | `"8.3"` |
| `settings`         | tabla     | Directivas ini de PHP globales aplicadas al pool FPM de cada versión instalada. | vacío   |
| `version_settings` | tabla     | Sobrescrituras dispersas de `settings` por versión, indexadas por versión de PHP. | vacío   |
| `directives`       | tabla     | Directivas ini libres por versión, indexadas por versión de PHP. | vacío   |
| `pool`             | tabla     | Ajustes del pool FPM por versión, indexados por versión de PHP. | vacío   |
| `xdebug`           | tabla     | Ajustes del Xdebug incluido por versión, indexados por versión de PHP. | vacío   |
| `extensions`       | tabla     | Extensiones `.so` personalizadas que cargar, indexadas por versión de PHP. | vacío   |

`default` es una cadena de versión `MAJOR.MINOR` que valida el `PhpVersion` de `yerd-core`; una versión menor fuera de rango o un valor no numérico se rechazan. Consulta [Versiones de PHP](../guide/php-versions).

`[php.settings]` es un mapa de cadena a cadena con directivas ini de PHP que se escriben en el pool FPM de **cada** versión instalada. Un mapa vacío significa "usar los valores por defecto de PHP", y entonces la tabla se omite del archivo por completo. Solo se acepta un conjunto de directivas de una lista permitida, y cada valor se valida como barrera de seguridad (sin caracteres de control, sin ninguno de los metacaracteres FPM/ini `[ ] = ; #`, longitud ≤ 256 bytes). Las directivas admitidas son:

| Directiva             | Forma del valor                                               |
| --------------------- | ------------------------------------------------------------- |
| `memory_limit`        | tamaño en bytes (`512M`); también acepta `-1` para ilimitado  |
| `max_execution_time`  | entero no negativo                                            |
| `max_input_time`      | entero no negativo                                            |
| `max_file_uploads`    | entero no negativo                                            |
| `upload_max_filesize` | tamaño en bytes (`64M`)                                       |
| `post_max_size`       | tamaño en bytes (`64M`)                                       |
| `display_errors`      | indicador booleano (`On` / `Off`, se escribe como `php_flag`) |
| `error_reporting`     | entero o expresión de constantes (p. ej. `E_ALL & ~E_DEPRECATED`) |
| `ffi.enable`          | activado/desactivado; ausente por defecto (el `preload` de PHP). Activado escribe `php_admin_value[ffi.enable] = true` solo en los pools FPM, nunca en los pools antiguos (< 8.2) |

```toml
[php.settings]
memory_limit = "512M"
max_execution_time = "300"
upload_max_filesize = "64M"
```

`ffi.enable` contiene un punto, así que su clave TOML debe ir entre comillas: `"ffi.enable" = "On"`. Yerd la escribe así por su cuenta.

::: warning Una directiva no admitida hace fallar la carga
Un nombre de directiva desconocido o un valor mal formado invalida toda la configuración (`InvalidPhpSetting`). Cíñete a la tabla de arriba.
:::

`[php.version_settings."<version>"]` (esquema v16) contiene **sobrescrituras por
versión** de los mismos ajustes de la lista permitida, indexadas por la cadena de
versión de PHP. El valor efectivo de una versión es su sobrescritura cuando existe;
si no, el valor global de `[php.settings]`; y si no, el valor por defecto de PHP.
Se omite por completo cuando no hay sobrescrituras.

`[php.directives."<version>"]` (esquema v18) contiene **directivas ini libres**
por versión, normalmente ajustes de extensiones que la lista permitida no cubre
(`xdebug.mode`, `opcache.*`, …). Los nombres deben empezar por una letra o `_` y
usar solo letras, dígitos, `.`, `_`, `-`; los valores siguen las mismas reglas
contra inyección que `[php.settings]` (sin caracteres de control ni `[ ] = ; #`, ≤ 256 bytes).
Las directivas que Yerd gestiona mediante rutas tipadas están reservadas: los ocho
ajustes de la lista permitida, `extension` / `zend_extension` y `openssl.cafile` / `curl.cainfo`.

`[php.pool."<version>"]` (esquema v20) contiene **ajustes del pool FPM** para el
pool de workers de esa versión. La única clave es `max_children`, el límite de
workers de PHP simultáneos, que admite valores entre `1` y `1024` y vale `16`
cuando no está. Son ajustes del bloque del pool, no directivas ini, así que se
aplican solo al pool FPM y nunca llegan al `php.ini` de la CLI de esa versión. El
pool funciona en modo `ondemand`, así que un límite más alto no cuesta nada mientras
está inactivo. Como los nombres `pm.*` están reservados fuera de `[php.directives]`,
este es el único sitio donde se puede fijar un ajuste del pool.

```toml
[php.version_settings."8.3"]
memory_limit = "1G"

[php.directives."8.3"]
"xdebug.mode" = "debug"

[php.pool."8.3"]
max_children = "32"
```

::: tip Estas tres tablas se cargan con tolerancia
A diferencia de `[php.settings]`, una entrada no válida o reservada editada a mano en
`version_settings` / `directives` / `pool` nunca hace fallar la carga: se descarta
en silencio mientras las entradas hermanas válidas se conservan, así que una edición
errónea no puede detener el demonio. Fijar valores desde la CLI o la GUI sigue
validando de forma estricta. Una *clave de versión* mal formada (p. ej. `"eight"`)
sigue siendo un error grave.
:::

Gestiona estos ajustes con [`yerd set php --only <version>`, `yerd php ini` y `yerd php pool`](cli/php#custom-ini-directives) o con la tarjeta **Configuración por versión** de la app de escritorio.

`[php.xdebug."<version>"]` (esquema v29) contiene los ajustes del interruptor del
[Xdebug incluido](../guide/xdebug) para una versión instalada.

| Clave     | Tipo TOML        | Significado                                                             |
| --------- | ---------------- | ----------------------------------------------------------------------- |
| `enabled` | bool             | Si el pool FPM de esa versión carga Xdebug.                            |
| `modes`   | array de cadenas | La lista de `xdebug.mode`: cualquiera de `debug`, `develop`, `coverage`, `profile`, `trace`, `gcstats`. No puede estar vacía; `off` no es un modo. |
| `start`   | cadena           | `always` (`xdebug.start_with_request = yes`) o `trigger` (`= trigger`). |

```toml
[php.xdebug."8.4"]
enabled = true
modes = ["debug"]
start = "always"
```

Una entrada solo se escribe cuando difiere del valor por defecto (desactivado,
`["debug"]`, `always`), así que desactivar Xdebug con los modos por defecto elimina
la tabla de esa versión, y una configuración sin tocar no tiene `[php.xdebug]` en
absoluto. Los modos se guardan ordenados y sin duplicados. Igual que las tres tablas
anteriores, esta tabla se carga con tolerancia: una entrada con una lista de modos
desconocida o vacía, un `start` desconocido o ausente, un `modes` ausente o una
clave de versión [antigua](../guide/php-versions#legacy-php-versions) se descarta
en silencio (un `enabled` ausente se lee como `false`). Una clave de versión mal
formada, o una clave distinta de estas tres dentro de una entrada, sigue siendo un
error grave. Desinstalar una versión elimina su entrada.

Mientras el Xdebug de una versión está activado, Yerd pasa `xdebug.mode`,
`xdebug.start_with_request` y `opcache.jit` en la línea de comandos de FPM, así que
cualquier entrada libre de `[php.directives]` con uno de esos tres nombres **no se
escribe** en el pool de esa versión (vuelve cuando se desactiva Xdebug). Las demás
directivas `xdebug.*`, como `xdebug.client_port` o `xdebug.idekey`, se siguen
aplicando y sobrescriben los valores gestionados. Gestiona esta tabla con
[`yerd xdebug`](cli/xdebug) o con la sección Xdebug de la tarjeta
**Configuración por versión** de la app de escritorio.

`[php.extensions]` asocia una **cadena de versión de PHP** a un array de extensiones personalizadas que se cargan tanto en el pool FPM como en la CLI de esa versión. Se escribe como un array de tablas por versión y se omite por completo cuando está vacío. Como un `.so` nativo está ligado por ABI a una versión menor de PHP, una entrada solo se aplica a la versión bajo la que está indexada.

| Campo  | Tipo TOML | Significado                                                             |
| ------ | --------- | ----------------------------------------------------------------------- |
| `name` | cadena    | Identificador para quitarla y mostrarla (por defecto, el nombre base del `.so` al añadirla). |
| `path` | cadena    | Ruta absoluta al `.so`. Se valida como barrera de seguridad: debe ser absoluta, terminar en `.so` y no contener caracteres de control, NUL, `"` ni `$` (se permiten espacios, porque el valor ini resultante va entre comillas dobles, y `$` se rechaza porque PHP interpolaría `${VAR}` dentro de él). |
| `zend` | bool      | Cargarla como `zend_extension` en lugar de como `extension` normal.     |

```toml
[[php.extensions."8.5"]]
name = "scrypt"
path = "/opt/homebrew/lib/php/pecl/20250925/scrypt.so"
zend = false
```

Gestiona esto con [`yerd php ext`](cli/php#custom-extensions) o con la sección Extensiones adicionales de la tarjeta **Configuración por versión** de la app de escritorio en lugar de editarlo a mano: la CLI y el demonio hacen una **prueba de carga** de cada `.so` antes de guardar. Los nombres deben ser únicos dentro de una versión; un duplicado o una ruta no válida invalida toda la configuración.

### `[parked]` {#parked}

Los directorios que has "estacionado": cada subdirectorio inmediato pasa a ser un sitio servido como `<dirname>.<tld>`. Consulta [Sitios](../guide/sites).

| Clave   | Tipo TOML        | Significado                          | Por defecto |
| ------- | ---------------- | ------------------------------------ | ------- |
| `paths` | array de cadenas | Rutas de los directorios estacionados. | `[]`    |
| `claims` | tabla (`docroot → claim`) | Nombres sin sufijo que reservan las carpetas estacionadas. Los mantiene el demonio. | vacío |

Las rutas se guardan **tal cual** como cadenas UTF-8 y la capa de configuración **no las canonicaliza**: `"/srv/foo"` y `"/srv/foo/"` son entradas distintas. Se mantienen ordenadas y sin duplicados. Una ruta vacía se rechaza (`ParkedPathEmpty`).

```toml
[parked]
paths = ["/Users/you/Sites", "/Users/you/work"]
```

`claims` lo escribe el demonio, no tú a mano. Una carpeta con nombre de dominio (`laravel.com`) se sirve con su nombre sin sufijo (`laravel`), y cada carpeta así recibe una entrada `[parked.claims."<docroot>"]` indexada por su raíz de documentos exacta byte a byte, con el `name` que reserva y `url_synced` (`false` solo mientras un sitio renombrado en una actualización sigue esperando su actualización única de URL de `WordPress`/`CodeIgniter`). Una reserva mantiene el nombre con esa carpeta cuando otra carpeta lo quiere más tarde; el demonio añade y poda entradas tras cada escaneo. Una entrada con un `name` no válido se descarta al cargar. Consulta [Sitios](../guide/sites#parking-a-directory).

```toml
[parked.claims."/Users/you/Sites/laravel.com"]
name = "laravel"
url_synced = true
```

### `[[linked]]` {#linked}

Sitios registrados explícitamente, cada uno como su propia entrada de array de tablas. El orden se conserva al leer y volver a escribir.

| Clave           | Tipo TOML | Significado                                        |
| --------------- | --------- | -------------------------------------------------- |
| `name`          | cadena    | Nombre del sitio (el subdominio bajo tu TLD).      |
| `document_root` | cadena    | Ruta al directorio del proyecto del sitio.         |
| `web_subpath`   | cadena    | Raíz web servida, relativa a `document_root`. Opcional. |
| `php`           | cadena    | Versión de PHP fijada para este sitio (p. ej. `"8.3"`). Opcional: sin ella, el sitio sigue `[php] default`. |
| `secure`        | booleano  | Si HTTPS está activado para este sitio.            |
| `kind`          | cadena    | `"linked"` o `"parked"`.                           |

`name`, `document_root`, `secure` y `kind` son obligatorios en cada entrada. `php` solo se escribe para un sitio con versión fijada (`yerd use <site> <version>`); `yerd link` lo omite y `yerd use <site> --default` lo elimina. `name`, `php` y `kind` los valida `yerd-core`; por ejemplo, un nombre de sitio no válido como `"FOO.BAR"` se rechaza. Los nombres de los sitios enlazados deben ser únicos: un duplicado produce `DuplicateLinkedSite`.

`web_subpath` es el directorio que realmente se sirve, relativo a `document_root` (p. ej. `"public"` en Laravel; vacío o ausente significa "servir la propia raíz de documentos"). Es **opcional y se omite del archivo cuando está vacío**, así que un sitio servido desde la raíz de su proyecto no tiene línea `web_subpath`. Debe ser una ruta relativa simple: una ruta absoluta o que contenga `..` se rechaza (`WebRootEscapes`), de modo que un valor editado a mano nunca pueda salirse del proyecto. Normalmente Yerd lo fija por ti mediante la detección del framework; consulta [Raíz web](../guide/sites#web-root-the-served-directory).

```toml
[[linked]]
name = "api"
document_root = "/Users/you/projects/api"
web_subpath = "public"
php = "8.3"
secure = true
kind = "linked"
```

### `[[overrides]]` {#overrides}

Sobrescrituras por sitio para sitios **estacionados**, cada una como su propia entrada de array de tablas. Un sitio estacionado se deriva únicamente de un listado de directorio, así que no tiene dónde guardar una versión de PHP personalizada o el indicador de HTTPS. En lugar de convertirlo en un sitio enlazado (lo que cambiaría su tipo), el demonio registra aquí la sobrescritura y la vuelve a aplicar durante el escaneo del directorio, dejando el sitio estacionado.

| Clave      | Tipo TOML | Significado                                                   |
| ---------- | --------- | ------------------------------------------------------------- |
| `path`     | cadena    | La ruta de la raíz de documentos del sitio estacionado. **Obligatoria.** |
| `php`      | cadena    | Versión de PHP fijada. Omítela para heredar la global por defecto. |
| `secure`   | booleano  | Indicador de HTTPS fijado. Omítelo para heredar (desactivado). |
| `web_root` | cadena    | Raíz web fijada, relativa a `path`. Omítela para detectarla automáticamente. |
| `front_controller` | booleano | Modo de controlador frontal fijado. Omítelo para derivarlo de la detección. |

`php`, `secure`, `web_root` y `front_controller` son todos opcionales: omitir una clave significa "heredar" (o, para `web_root`/`front_controller`, "derivar automáticamente en cada escaneo"). Una entrada puede fijar una, varias o (sin ninguna utilidad) ninguna. El serializador se salta las claves omitidas, así que una sobrescritura parcial queda limpia en disco. Igual que `web_subpath` en un sitio enlazado, `web_root` debe ser una ruta relativa simple dentro del proyecto (si no, `WebRootEscapes`). Fijar `web_root` es lo que hace `yerd root <parked-site> <path>`; fijar `front_controller` es lo que hace `yerd front-controller <parked-site> on|off`.

`front_controller = true` canaliza cada petición por el `index.php` de la raíz del sitio (el comportamiento correcto para un framework con un único controlador frontal, como Laravel o Symfony); `false` ejecuta directamente un `.php` con nombre bajo la raíz servida (PHP clásico de varias páginas). Cuando se omite, el modo se deriva automáticamente: un framework servido desde un subdirectorio (`web_root`/`web_subpath` no vacío) usa por defecto el modo de controlador frontal, mientras que WordPress (con cualquier estructura) y los sitios simples servidos desde la raíz usan por defecto la ejecución directa. La misma clave se acepta dentro de una entrada `[[linked]]`.

::: warning La ejecución directa expone cada `.php` de la raíz servida
Con ejecución directa (el valor por defecto en un sitio simple servido desde la raíz), cualquier archivo `.php` real bajo la raíz servida se puede ejecutar por URL, incluido un `phpinfo.php` olvidado o una herramienta de administración que quedó por ahí. Si el sitio se expone más allá del loopback mediante un túnel, esos archivos son accesibles en remoto. Fija `front_controller = true` (o apunta `web_root` a un directorio público limpio) para canalizarlo todo por `index.php`.
:::

```toml
# Pin PHP, HTTPS, and the served web root for one parked site...
[[overrides]]
path = "/Users/you/Sites/blog"
php = "8.4"
secure = true
web_root = "public"

# ...and only HTTPS for another (PHP and web root inherit / auto-detect).
[[overrides]]
path = "/Users/you/Sites/wiki"
secure = false
```

::: warning `path` debe coincidir byte a byte
La clave `path` es la cadena de la raíz de documentos del sitio estacionado, guardada **exacta byte a byte y nunca canonicalizada**: debe coincidir exactamente con la ruta que produce el escaneo de directorios del demonio. No la canonicalices, recortes ni le añadas una barra final a mano, o la sobrescritura no se aplicará. Un `path` vacío se rechaza (`OverridePathEmpty`).
:::

### `[services.<id>]` {#services-id}

Servicios instalados, una tabla por motor, indexada por su `id`
(`mysql`, `mariadb`, `postgres`, `mongodb`, `clickhouse`, `redis`, `meilisearch`, `elasticsearch` o `versitygw`). Un id de servicio desconocido no
supera la validación (`UnknownService`). Consulta [Servicios y bases de datos](../guide/services).

| Clave       | Tipo TOML      | Significado                                        | Por defecto |
| ----------- | -------------- | -------------------------------------------------- | ------- |
| `version`   | cadena         | Versión instalada a la que está fijado este motor. | sin fijar |
| `port`      | entero (u16)   | Puerto de loopback en el que escucha el motor.     | sin fijar |
| `secondary_port` | entero (u16) | Un segundo puerto de loopback, para un motor que escucha en dos. Hoy solo lo usa ClickHouse: su puerto del protocolo nativo (`yerd service set-port clickhouse <port> --native`). Esquema v44. | el predeterminado del tipo (`9000` para ClickHouse), se omite cuando no está fijado |
| `enabled`   | booleano       | Si el demonio arranca el servicio al iniciarse (`yerd service set-autostart`). | `true` (`false` para `[services."reverb:<site>"]` por sitio) |
| `overrides` | tabla          | Directivas libres de configuración del motor (ver abajo). | vacío   |

`version`, `port` y `secondary_port` se omiten del formato cuando no están fijados; `enabled` siempre lleva un valor.

::: tip Consejo
`enabled` decide si el demonio inicia automáticamente el servicio al arrancar. `stop` no lo cambia; `yerd service set-autostart <id> off` mantiene un motor apagado al arrancar, pero no lo detiene si está en marcha. Consulta [Servicios y bases de datos](../guide/services#auto-start-on-boot).
:::

```toml
[services.mysql]
version = "8.4"
port = 3306
enabled = true

[services.redis]
version = "8"
port = 6379
enabled = true

[services.clickhouse]
version = "26.8.78.4"
port = 8123
secondary_port = 9000
enabled = true
```

Normalmente los gestionas con los comandos [`yerd service`](../reference/cli/services) en lugar de a mano.

`[services.<id>.overrides]` (esquema v22) es un mapa de cadena a cadena con **directivas
libres para el propio archivo de configuración del motor**. En cada inicio, Yerd las
escribe en el archivo complementario `conf.d/10-yerd.<ext>` de ese servicio, que la
configuración propiedad de Yerd incluye *después* de sus propios ajustes, así que una
sobrescritura gana al valor por defecto de Yerd para la misma directiva. Vacío por
defecto, y se omite del archivo por completo cuando está vacío. Fijar una nunca
reinicia nada: llega al motor en el siguiente inicio o reinicio, exactamente igual que `port`.

Solo los motores con archivo de configuración aceptan sobrescrituras: `mysql`, `mariadb`,
`postgres`, `redis`, `clickhouse` y `elasticsearch`. Cada uno tiene su propio dialecto: líneas de `my.cnf`
para MySQL/MariaDB (`.cnf`), líneas de `postgresql.conf` para PostgreSQL y
líneas de `redis.conf` para Redis (`.conf`), elementos XML de nivel superior de
`<clickhouse>` para ClickHouse (`.xml`), que solo acepta ajustes de servidor de nivel
superior, así que un nombre con puntos se rechaza (consulta
[ClickHouse](../guide/services#clickhouse-overrides)), y ajustes planos de
`elasticsearch.yml` para Elasticsearch (`.yml`), que Yerd copia en el
`elasticsearch.yml` que genera porque Elasticsearch no tiene directiva de
inclusión (consulta [Elasticsearch](../guide/services#elasticsearch-overrides)). Meilisearch, MongoDB y Reverb se configuran por argumentos y
variables de entorno, así que no tienen archivo de configuración que sobrescribir y no guardan ninguna.

Los nombres deben empezar por una letra o `_` y usar solo letras, dígitos, `.`, `_`,
`-`. Los valores ocupan ≤ 512 bytes, sin caracteres de control, `;` ni `#` (y, fuera
de PostgreSQL, ClickHouse y Elasticsearch, sin comillas: una comilla sin cerrar aborta la carga de toda la
configuración). La validación es **solo de forma**: si el motor acepta una directiva
es asunto del motor. Las directivas que Yerd gestiona mediante rutas tipadas están reservadas:
el puerto, el directorio de datos, el socket, el archivo pid, el registro, el
`init-file` de arranque de MySQL/MariaDB, la escucha en loopback y las propias
directivas `include` de los motores (en ClickHouse, también sus otros puertos de escucha, los usuarios y
los ajustes de copias de seguridad; en Elasticsearch, también los nombres del clúster y del nodo, el descubrimiento,
el aprendizaje automático, el descargador de GeoIP, todos los ajustes `xpack.security.` y `transport.profiles.`, y las formas de elemento de lista como `http.bind_host.0`). La comparación no distingue mayúsculas en ningún dialecto, y la
familia MySQL además equipara `-` y `_`, así que `Bind_Address` se rechaza igual que
`bind-address`.

```toml
[services.mysql.overrides]
max_allowed_packet = "256M"
max_connections = "500"
sql_mode = "STRICT_TRANS_TABLES,NO_ZERO_IN_DATE,NO_ZERO_DATE"

[services.redis.overrides]
maxmemory = "256mb"
maxmemory-policy = "allkeys-lru"
```

::: tip Esta tabla se carga con tolerancia
Igual que `[php.directives]`, una entrada no válida o reservada editada a mano aquí nunca
hace fallar la carga: se descarta en silencio mientras sus entradas hermanas válidas se
conservan, así que una edición errónea no puede detener el demonio. Una tabla de
sobrescrituras bajo un servicio que no acepta ninguna (`meilisearch`, `mongodb`,
`versitygw`, `reverb:<site>`) queda inerte en lugar de ser fatal. Fijar un valor
desde la CLI o la app de escritorio sigue validando de forma estricta, y rechaza una
directiva reservada con una indicación que nombra el comando que la gestiona.
:::

Gestiona estas sobrescrituras con [`yerd service set` / `unset` / `overrides`](cli/services#configuration)
o con el diálogo **Sobrescrituras de configuración** de la app de escritorio. Las ediciones a mano que deban
conservarse intactas van en el propio archivo `conf.d/50-local.<ext>` del servicio, no
aquí; consulta [Sobrescrituras de configuración de servicios](../guide/services#service-configuration-overrides).

### `[mail]` {#mail}

El servidor SMTP integrado de captura de correo: un receptor al estilo de Herd que acepta correo en un puerto de loopback y lo guarda para revisarlo en la app de escritorio. **La captura está activada por defecto.**

| Clave     | Tipo TOML     | Significado                                            | Por defecto |
| --------- | ------------- | ------------------------------------------------------ | ------- |
| `enabled` | booleano      | Si el demonio inicia el servidor de captura al arrancar. | `true`  |
| `port`    | entero (u16)  | Puerto de loopback en el que escucha el servidor de captura en `127.0.0.1`. | `2525`  |

Cuando está activado, el demonio escucha en `port` en `127.0.0.1`; un puerto ocupado no es fatal: el demonio lo registra y sigue funcionando sin que la captura escuche. La validación rechaza `port = 0` (`MailPortZero`).

Como el valor por defecto de la sección (activado, puerto `2525`) es el caso habitual, el serializador **omite `[mail]` por completo cuando coincide con el valor por defecto**, así que un archivo por defecto no tiene ninguna tabla `[mail]`. La tabla solo se escribe cuando un valor difiere del valor por defecto.

```toml
[mail]
enabled = true
port = 2525
```

### `[dumps]` {#dumps}

Ajustes de telemetría de la extensión que comparten [Insights](../guide/laravel-dumps) y su Feed en vivo. El servidor de dumps recibe tramas de telemetría por petición de la extensión `yerd-php-ext`; esta sección es la fuente de verdad duradera. **Activado por defecto**: `enabled` es el interruptor global de captura, y qué sitios se graban realmente se elige sitio por sitio en [`[insights]`](#insights).

| Clave     | Tipo TOML     | Significado                                                         | Por defecto |
| --------- | ------------- | ------------------------------------------------------------------- | ------- |
| `enabled` | booleano      | Interruptor global de captura de la extensión. Cuando es `false`, ningún sitio envía los parámetros de traza de la extensión, así que solo se graba el tiempo de las peticiones. | `true`  |
| `port`    | entero (u16)  | Puerto de loopback en el que escucha el servidor de dumps / al que se conecta la extensión. | `2304`  |
| `persist` | booleano      | Cuando es `false`, el búfer se vacía con cada petición nueva (vista de la última petición); `true` acumula entre peticiones. | `false` |
| `features`| tabla         | Interruptores de captura por función (ver abajo).                   | vacío   |

La validación rechaza `port = 0` (`DumpsPortZero`).

`[dumps.features]` es un mapa de nombre de función → bool. Las claves son `dumps`, `queries`, `jobs`, `views`, `requests`, `logs`, `cache` y `http`. **Una clave ausente significa "activado"** (salvo `http`, que por defecto está desactivado), así que la tabla solo necesita entradas para las funciones que hayas cambiado. Un mapa vacío se omite del archivo, y también toda la tabla `[dumps]` cuando coincide con el valor por defecto (activado, puerto `2304`, sin sobrescrituras).

El demonio sigue escribiendo un espejo en tiempo de ejecución `{state}/dumps/state.json` para extensiones antiguas, pero su `enabled` siempre es `false`: una extensión actual recibe sus instrucciones del proxy en cada petición, y una antigua queda inerte en lugar de capturar todos los sitios.

```toml
[dumps]
enabled = false   # only written when capture is switched off
port = 2304
persist = false

[dumps.features]
queries = false   # absent keys default to on; only the off ones need listing
```

### `[tunnel]` {#tunnel}

Estado persistente para [compartir sitios](../guide/sharing): túneles con nombre de Cloudflare, contraseñas de compartición y los [proveedores de túnel](../guide/sharing#tunnel-providers). Todo está **vacío o con su valor por defecto de inicio**: toda la tabla `[tunnel]` se omite del archivo hasta que creas un túnel con nombre, expones un sitio, fijas una contraseña de compartición, eliges un proveedor por defecto o configuras ngrok. El estado de los túneles rápidos nunca se guarda (solo vive en el demonio en ejecución).

| Clave / subtabla | Forma                     | Significado                                                    |
| ---------------- | ------------------------- | ------------------------------------------------------------- |
| `default_provider` | `cloudflare` \| `ngrok` \| `zrok` | El proveedor que usan los nuevos enlaces compartidos. Por defecto `cloudflare` (omitido del archivo mientras lo sea). |
| `[tunnel.named]` | mapa `name → uuid`        | Los túneles con nombre creados en tu cuenta de Cloudflare.    |
| `[tunnel.sites]` | mapa `site → hostname`    | Nombres de host públicos por sitio expuestos a través del túnel con nombre. |
| `[tunnel.passwords]` | mapa `site → password` | Contraseñas de compartición por sitio (autenticación HTTP básica, cualquier nombre de usuario) para todos los tipos de túnel. |
| `[tunnel.ngrok]` | `authtoken`, `domain` (ambas cadenas opcionales) | El authtoken del agente de ngrok y un dominio estático opcional como nombre de host sin más (`name.ngrok-free.app`). |

La validación rechaza claves o valores vacíos (`TunnelEntryEmpty`), un nombre de host de `[tunnel.sites]` que no sea un nombre DNS plausible (`TunnelHostnameInvalid`), cualquier clave o UUID con caracteres no seguros para rutas o YAML (`TunnelKeyInvalid`), y una contraseña vacía, de más de 128 bytes o que contenga un carácter de control (`TunnelPasswordInvalid`). Las contraseñas se guardan en texto plano en el archivo de configuración `0600` y nunca se devuelven por IPC; fíjalas con `yerd tunnel password` en lugar de a mano. Un authtoken de `[tunnel.ngrok]` debe tener de 1 a 256 caracteres ASCII visibles, sin espacios en blanco y sin empezar por `-` (`TunnelNgrokAuthtokenInvalid`), y su dominio debe ser un nombre DNS plausible (`TunnelNgrokDomainInvalid`). El authtoken está en texto plano en el archivo de configuración `0600` y solo se devuelve enmascarado por IPC; fíjalo con `yerd tunnel ngrok token` en lugar de a mano. El token de la cuenta de zrok no se guarda aquí: zrok lo guarda en su propio entorno, bajo el directorio de datos. El certificado de la cuenta y las credenciales de cada túnel **no** se guardan aquí: viven en un directorio `0700` propiedad del demonio, nunca en el archivo de configuración.

```toml
[tunnel]
default_provider = "ngrok"

[tunnel.named]
my-tunnel = "6ff42ae2-765d-4adf-8112-31c55c1551ef"

[tunnel.sites]
app = "app.example.com"

[tunnel.passwords]
app = "let-me-in"

[tunnel.ngrok]
authtoken = "2fXk..."
domain = "demo.ngrok-free.app"
```

Mientras exista al menos una entrada en `[tunnel.sites]` (y hayas iniciado sesión con un túnel creado), el demonio inicia el túnel con nombre en cada arranque. Al quitar el último nombre de host se detiene y se mantiene apagado entre reinicios.

### `[groups]` {#groups}

Grupos de sitios definidos por el usuario para la vista Sitios de la app de escritorio. Es solo una capa de organización: los grupos no afectan al enrutamiento. Ambos campos están **vacíos por defecto**, así que toda la tabla `[groups]` se omite del archivo hasta que creas un grupo.

| Clave     | Tipo TOML         | Significado                                                     |
| --------- | ----------------- | --------------------------------------------------------------- |
| `order`   | array de cadenas  | Nombres visibles de los grupos, en el orden en que se muestran. |
| `members` | tabla (`site → group`) | Pertenencia de cada sitio a un grupo, indexada por nombre de sitio. |

La pertenencia se indexa por **nombre de sitio**, no por raíz de documentos, así que un grupo se aplica igual a sitios estacionados y enlazados sin tocar el registro propio de ninguno. Un sitio que no está en `members` no tiene grupo: la GUI lo muestra en la sección de su carpeta estacionada, o en Enlazados. `Unallocated` sigue reservado como nombre de grupo.

Reglas de validación (aplicadas por `Config::validate`): cada nombre de `order` debe ser no vacío (`GroupNameEmpty`) y único, sin distinguir mayúsculas ASCII (`GroupDuplicate`); el nombre `Unallocated` está reservado con cualquier combinación de mayúsculas y se rechaza (`GroupNameReserved`); y cada valor de `members` debe hacer referencia a un grupo presente en `order`, también sin distinguir mayúsculas (`GroupMemberDangling`). No se comprueba si un sitio indexado sigue existiendo: los sitios estacionados se descubren en disco en cada escaneo y no tienen un registro de configuración con el que comparar.

```toml
[groups]
order = ["Blog", "Shop"]

[groups.members]
api = "Blog"
```

### `[favourites]` {#favourites}

Sitios marcados con estrella en la app de escritorio. Es solo una capa de organización: los favoritos no afectan al enrutamiento. **Vacío por defecto**, así que toda la tabla `[favourites]` se omite del archivo hasta que marcas un sitio con estrella.

| Clave   | Tipo TOML        | Significado                                     |
| ------- | ---------------- | ----------------------------------------------- |
| `sites` | array de cadenas | Nombres en minúsculas de los sitios favoritos.  |

Igual que la pertenencia de `[groups]`, las entradas se indexan por **nombre de sitio** y no se comprueban frente a los sitios activos, así que un favorito de un sitio que ya se ha desenlazado o desestacionado simplemente se ignora.

```toml
[favourites]
sites = ["blog"]
```

### `[added]` {#added}

Cuándo se añadió cada sitio a Yerd, en segundos Unix. El Resumen de la app de escritorio lo usa para la lista **Añadidos recientemente**; no afecta al enrutamiento. Lo mantiene el demonio, así que nunca necesitas editarlo: enlazar o crear un sitio registra la hora (enlazar una carpeta estacionada conserva su hora de estacionamiento), y un sitio estacionado se registra la primera vez que un escaneo lo encuentra. **Vacío por defecto**, así que toda la tabla `[added]` se omite del archivo hasta que se registra algo.

| Clave              | Tipo TOML                     | Significado                                                             |
| ------------------ | ----------------------------- | ----------------------------------------------------------------------- |
| `baseline_pending` | array de cadenas              | Raíces estacionadas cuyos sitios existentes aún deben registrarse sin fecha. La fija la migración v33 → v34; una raíz sale de la lista en cuanto un escaneo encuentra un sitio bajo ella. Se omite cuando está vacía. |
| `[added.linked]`   | tabla (`name → seconds`)      | Horas de alta de los sitios **enlazados**, indexadas por nombre de sitio. |
| `[added.parked]`   | tabla (`docroot → seconds`)   | Horas en que se vieron por primera vez los sitios **estacionados**, indexadas por raíz de documentos exacta byte a byte. |

Un valor de `0` significa que el sitio ya existía antes de que Yerd registrara las horas de alta. Se muestra sin fecha, y conservar la entrada evita que el sitio reciba una hora más adelante. Al actualizar a la v34 se registra como `0` cada sitio estacionado que ya se sirve, para que los proyectos existentes no inunden la lista Añadidos recientemente; los sitios enlazados existentes simplemente no tienen entrada.

Igual que en `[domains]`, los sitios estacionados se indexan por raíz de documentos, así que renombrar una carpeta le da al sitio una hora nueva. Una entrada se elimina cuando su sitio se desenlaza o deja de servirse, salvo mientras falta su carpeta estacionada (un disco desmontado), para que la hora sobreviva hasta que vuelva. Desenlazar un sitio que está dentro de una carpeta estacionada traslada su hora a la entrada de estacionado.

```toml
[added.linked]
blog = 1764100000

[added.parked]
"/Users/you/Sites/api" = 0
```

### `[insights]` {#insights}

Ajustes de [Insights](../guide/laravel-dumps). **Vacío por defecto**: toda la tabla se omite hasta que un sitio empieza a grabar o cambia un umbral, y `[insights.thresholds]` se omite mientras todos los umbrales tengan su valor por defecto.

| Clave   | Tipo TOML        | Significado                                                |
| ------- | ---------------- | ---------------------------------------------------------- |
| `sites` | array de cadenas | Nombres en minúsculas de los sitios con la grabación de Insights activada. Igual que en `[favourites]`, las entradas se indexan por nombre de sitio y no se comprueban frente a los sitios activos. Se omite cuando está vacío. |

`[insights.thresholds]` ajusta la detección de problemas. Cada clave tiene su propio valor por defecto, y un cambio se aplica a las peticiones que se graben después.

| Clave             | Tipo TOML     | Significado                                                         | Por defecto |
| ----------------- | ------------- | ------------------------------------------------------------------- | ------- |
| `n_plus_one_min`  | entero (u32)  | Repeticiones de una misma forma de consulta desde un mismo punto de llamada que cuentan como N+1. | `5`     |
| `duplicate_min`   | entero (u32)  | Consultas idénticas (mismo SQL y mismos parámetros) que cuentan como duplicado. | `2`     |
| `slow_query_ms`   | entero (u32)  | Una consulta más lenta que estos milisegundos es lenta.             | `100`   |
| `large_read_rows` | entero (u32)  | Una lectura sin `LIMIT` que devuelve al menos estas filas es una lectura grande. | `1000` |
| `max_queries`     | entero (u32)  | Se marca una petición que ejecuta más de estas consultas.           | `50`    |

La validación rechaza un umbral de `0` y un `duplicate_min` por debajo de `2` (`InsightsThresholdInvalid`).

```toml
[insights]
sites = ["blog"]

[insights.thresholds]
n_plus_one_min = 5
duplicate_min = 2
slow_query_ms = 250
large_read_rows = 1000
max_queries = 50
```

### `[domains]` {#domains}

Personalización de dominios para un sitio **o un proxy de host completo**: el dominio principal (canónico) más los alias, subdominios y comodines adicionales a los que responde. **Vacío por defecto**: toda la tabla `[domains]` se omite hasta que personalizas algo con [`yerd domain`](./cli/domains). Un sitio o proxy sin personalizar solo responde a su dominio raíz por defecto `<name>.<tld>`; los subdominios **no** resuelven de forma implícita.

La tabla se divide por clase de titular; las dos primeras reflejan `[[overrides]]`:

| Clave              | Tipo TOML                 | Significado                                                     |
| ------------------ | ------------------------- | --------------------------------------------------------------- |
| `[domains.linked]` | tabla (`name → delta`)    | Deltas para sitios **enlazados**, indexados por nombre de sitio. |
| `[domains.parked]` | tabla (`docroot → delta`) | Deltas para sitios **estacionados**, indexados por raíz de documentos exacta byte a byte. |
| `[domains.proxy]`  | tabla (`name → delta`)    | Deltas para **proxies de host completo**, indexados por nombre de proxy. |

Indexar los enlazados por nombre y los estacionados por raíz de documentos coincide con `[[overrides]]`, así que el enrutamiento sobrevive al renombrado de un directorio y un sitio estacionado conserva sus dominios sin un registro de configuración propio.

Cada entrada es un **delta** sobre el dominio raíz por defecto, con tres campos opcionales:

| Campo        | Tipo TOML        | Significado                                                          |
| ------------ | ---------------- | -------------------------------------------------------------------- |
| `added`      | array de cadenas | Dominios adicionales a los que responde el sitio (exactos o comodín de una sola etiqueta). |
| `suppressed` | array de cadenas | Dominios por defecto que se quitan (solo puede ser el dominio raíz). |
| `primary`    | cadena           | El dominio canónico (debe ser exacto, nunca un comodín).             |

Los valores se guardan como **subpartes** (la parte a la izquierda del TLD, tal como compara el enrutador), no como FQDN completos. Con el TLD `test`, `corp.test` se guarda como `corp`, `*.blog.test` como `*.blog` y el dominio raíz `blog.test` como `blog`. Un `*` en el extremo izquierdo es un comodín de una sola etiqueta (`*.blog` coincide con `api.blog.test`, nunca con `x.api.blog.test`).

`Config::validate` solo aplica reglas estructurales (sin duplicados en `added`; `added` y `suppressed` disjuntos; `primary` no es un comodín). La pertenencia al TLD, la unicidad entre sitios y "conservar al menos un dominio exacto" las aplica el demonio, que es el único que puede ver los sitios estacionados en disco.

```toml
[domains.linked.blog]
added = ["corp", "*.blog"]
suppressed = ["blog"]
primary = "corp"

[domains.parked."/Users/me/Sites/shop"]
added = ["shop-staging"]
```

### `[[proxies]]` {#proxies}

Proxies inversos de host completo: un host `<name>.<tld>` que se reenvía entero a un
servicio en ejecución, sin PHP ni raíz de documentos. **Vacío por defecto** (el array
se omite del archivo) hasta que añades uno con [`yerd proxy`](./cli/proxies).
El orden se conserva al leer y volver a escribir.

| Campo    | Tipo TOML | Significado                                                     |
| -------- | --------- | --------------------------------------------------------------- |
| `name`   | cadena    | Una o más etiquetas DNS separadas por puntos (`reverb`, `api.account`). `<name>.<tld>` es su dominio **por defecto**; [`[domains.proxy]`](#domains) puede añadir más y, una vez que existe otro dominio exacto, sustituir o suprimir el dominio por defecto. |
| `target` | cadena    | La URL de destino, `http://host:port` o `https://host:port`.    |
| `secure` | bool      | Si el proxy se sirve por HTTPS (se cambia con `yerd secure`).   |

```toml
[[proxies]]
name = "reverb"
target = "http://127.0.0.1:8080"
secure = true
```

### `[proxy_rules]` {#proxy-rules}

Reglas de proxy por prefijo de ruta, por sitio: una ruta de un sitio existente que se
reenvía a un servicio mientras PHP sirve todas las demás rutas. **Vacío por defecto**
(toda la tabla se omite) hasta que añades una regla. Se divide por clase de sitio
exactamente igual que `[domains]`: las reglas de sitios enlazados se indexan por nombre de sitio, y las de
estacionados por raíz de documentos exacta byte a byte, así que el enrutamiento sobrevive al renombrado de un directorio.

| Clave                  | Tipo TOML                       | Significado                                   |
| ---------------------- | ------------------------------- | --------------------------------------------- |
| `[proxy_rules.linked]` | tabla (`name → array of rules`) | Reglas para sitios **enlazados**, indexadas por nombre. |
| `[proxy_rules.parked]` | tabla (`docroot → array`)       | Reglas para sitios **estacionados**, indexadas por docroot. |

Cada regla es una tabla `{ prefix, target }`. Al quitar la última regla de un sitio se
elimina su clave por completo, así que el archivo se vuelve a escribir idéntico byte a byte.

```toml
[[proxy_rules.linked.myapp]]
prefix = "/app"
target = "http://127.0.0.1:8080"
```

`Config::validate` aplica las reglas estructurales que puede ver (nombres de proxy únicos
entre los proxies y frente a los sitios enlazados; prefijos de regla únicos dentro de un sitio; ningún destino
apuntando a un host `.<tld>`). Las colisiones con sitios estacionados y la protección
contra bucles de loopback hacia su propio puerto las aplica el demonio, que es el único que conoce
los puertos en uso y ve los sitios estacionados en disco.

### `[route_rules]` {#route-rules}

Reglas de **enrutamiento** por prefijo de ruta, por sitio (esquema v21): las URI bajo un prefijo que
no coinciden con ningún archivo real las atiende un destino *dentro del sitio*. **Vacío por
defecto** (toda la tabla se omite) hasta que añades una regla. Se divide por clase de sitio
exactamente igual que `[proxy_rules]` y `[domains]`: las reglas de sitios enlazados se indexan por nombre de sitio, y las de
estacionados por raíz de documentos exacta byte a byte, así que el enrutamiento sobrevive al renombrado
de un directorio.

| Clave                  | Tipo TOML                       | Significado                                   |
| ---------------------- | ------------------------------- | --------------------------------------------- |
| `[route_rules.linked]` | tabla (`name → array of rules`) | Reglas para sitios **enlazados**, indexadas por nombre. |
| `[route_rules.parked]` | tabla (`docroot → array`)       | Reglas para sitios **estacionados**, indexadas por docroot. |

Cada regla es una tabla `{ prefix, target }`, donde `target` es una ruta **relativa a
la raíz servida del sitio**. Al quitar la última regla de un sitio se elimina su clave por completo, así que
el archivo se vuelve a escribir idéntico byte a byte.

```toml
# A legacy portal with a nested Yii/CodeIgniter API at /api
[[route_rules.linked.portal]]
prefix = "/api"
target = "api/index.php"

# A JavaScript SPA: history-API deep links serve the app shell
[[route_rules.linked.dashboard]]
prefix = "/"
target = "index.html"
```

Una regla solo se aplica cuando la petición no coincidió con ningún archivo real, exactamente como el
`try_files $uri $uri/ <target>` de nginx. Un destino `.php` se ejecuta como controlador frontal
anidado y acepta cualquier método HTTP; cualquier otro se sirve como documento
estático y solo responde a `GET`/`HEAD`. El `target` se valida como **ruta relativa
segura** al cargar, así que una ruta absoluta editada a mano o una que contenga `..` es
un error de análisis grave en lugar de un agujero de seguridad silencioso.

::: warning No es lo mismo que `[proxy_rules]`
Una regla de proxy reenvía a un servicio HTTP independiente en ejecución; una regla de enrutamiento resuelve
a un archivo dentro del propio árbol del sitio. Cuando un sitio tiene ambas en el mismo prefijo,
gana la regla de proxy: intercepta antes de que se llegue a resolver PHP.
:::

Gestiona estas reglas con [`yerd route`](cli/routes) o con **Reglas de enrutamiento…** en el
inspector de sitios de la app de escritorio. Un sitio cuya raíz web contiene un `index.html`
y ningún `index.php` obtiene enrutamiento SPA automáticamente, sin que se guarde ninguna regla aquí.

### `[response_headers]` {#response-headers}

**Encabezados de respuesta** personalizados por sitio (esquema v25) y por proxy (esquema
v33): cada uno se añade a todas las respuestas que Yerd produce para el sitio o el
proxy de host completo, sustituyendo cualquier encabezado con el mismo nombre. **Vacío por defecto** (toda
la tabla se omite) hasta que fijas un encabezado. Los encabezados de sitio se dividen por clase de
sitio exactamente igual que `[route_rules]`: los de sitios enlazados se indexan por nombre de sitio, y los de
estacionados por raíz de documentos exacta byte a byte. Los encabezados de proxy se indexan por nombre de proxy.

| Clave                       | Tipo TOML                         | Significado                                     |
| --------------------------- | --------------------------------- | ----------------------------------------------- |
| `[response_headers.linked]` | tabla (`name → array of headers`) | Encabezados para sitios **enlazados**, indexados por nombre. |
| `[response_headers.parked]` | tabla (`docroot → array`)         | Encabezados para sitios **estacionados**, indexados por docroot. |
| `[response_headers.proxy]`  | tabla (`name → array of headers`) | Encabezados para **proxies de host completo**, indexados por nombre de proxy. |

Cada encabezado es una tabla `{ name, value }`, en el orden en que se fijó. Al quitar
el último encabezado de un sitio se elimina su clave por completo, así que el archivo se vuelve a escribir
idéntico byte a byte.

```toml
# CORS for a frontend on app.test calling the api site
[[response_headers.linked.api]]
name = "Access-Control-Allow-Origin"
value = "https://app.test"
```

Cada entrada se valida al cargar: el nombre debe ser un nombre de encabezado HTTP válido y
no uno que gestione Yerd (`Connection`, `Keep-Alive`, `Transfer-Encoding`,
`Upgrade`, `TE`, `Trailer`, `Content-Length`, `Host` ni ningún `Proxy-*`), y el
valor no puede estar vacío ni contener caracteres de control. Una entrada editada a mano que
no lo cumple es un error de análisis grave, y dos entradas de un mismo sitio con el mismo nombre
(sin distinguir mayúsculas) no superan la validación. Una clave de proxy que no nombra ningún proxy configurado se
ignora, y quitar un proxy elimina su clave.

Gestiona estos encabezados con [`yerd header`](cli/headers) o con la tarjeta **Encabezados de respuesta**
de los inspectores de sitios y proxies de la app de escritorio.

### `[site_processes]` {#site-processes}

Definiciones y sobrescrituras de [procesos](../guide/site-processes) por sitio (esquema
v36). **Se omite** hasta que un sitio tiene un proceso o una sobrescritura. Se divide por clase de sitio
igual que `[route_rules]`: los sitios enlazados se indexan por nombre, y los estacionados por raíz de
documentos exacta byte a byte.

| Clave | Tipo TOML | Significado |
| --- | --- | --- |
| `idle_timeout` | entero | El tiempo de inactividad del sitio en minutos, que sobrescribe `[site_process_defaults].idle_minutes`. Si falta, sigue el valor por defecto. |
| `wake_on_shared` | booleano | Si las peticiones de compartición y de la LAN pueden iniciar los procesos del sitio, sobrescribiendo el valor por defecto. Si falta, sigue el valor por defecto. |
| `project_trust` | cadena | `sha256:<hex>` del bloque `[[processes]]` del `.yerd.toml` que aprobaste por última vez. Lo escribe Yerd. |
| `[[...processes]]` | array de tablas | Las definiciones, en orden. Las mismas claves que el [`[[processes]]` del archivo de proyecto](./project-file#processes): `name`, `command`, `cwd`, `kind`, `mode`, `ready`, `stop_signal`, `stop_grace`. Los valores por defecto se omiten. |

```toml
[site_processes.linked.acme-shop]
idle_timeout = 60

[[site_processes.linked.acme-shop.processes]]
name = "vite"
command = "npm run dev"
ready = { file = "public/hot" }

[[site_processes.linked.acme-shop.processes]]
name = "horizon"
command = "php artisan horizon"
stop_grace = 70
```

Las definiciones se validan al cargar (nombre, comando, directorio de trabajo y
comprobación de disponibilidad); una que no lo supera es un error de análisis grave. Al quitar el
último proceso y la última sobrescritura de un sitio se elimina su clave. Gestiónalas con
[`yerd processes`](cli/processes) o con la tarjeta **Procesos** del inspector de sitios
de la app de escritorio.

### `[site_process_defaults]` {#site-process-defaults}

Los valores por defecto globales que usan los procesos de todos los sitios, salvo que el sitio los sobrescriba
(esquema v36). **Se omite** mientras todos los valores sean los integrados, y cada clave se escribe
solo cuando difiere de su valor integrado. Todos los números deben ser al menos 1.

| Clave | Tipo TOML | Significado | Integrado |
| --- | --- | --- | --- |
| `idle_minutes` | entero | Minutos sin peticiones antes de que se detengan los procesos `on_request`. | `15` |
| `hold_secs` | entero | Segundos que se retiene una petición que no es de página mientras arrancan los procesos, antes de un `503`. | `30` |
| `failure_cooldown_secs` | entero | Segundos que un inicio fallido muestra su error antes de que la siguiente petición lo reintente. | `10` |
| `run_timeout_secs` | entero | Segundos que puede tardar un proceso `run`. | `600` |
| `alive_secs` | entero | Segundos que un demonio sin comprobación de disponibilidad debe seguir en marcha para contar como listo. | `3` |
| `stop_grace_secs` | entero | Segundos entre la señal de parada y la terminación forzada. | `10` |
| `wake_on_shared` | booleano | Si las peticiones de compartición y de la LAN pueden iniciar procesos. | `true` |
| `log_max_mb` | entero | MiB que puede alcanzar el registro de un proceso antes de rotarse a `<name>.log.1`. | `10` |

```toml
[site_process_defaults]
idle_minutes = 30
stop_grace_secs = 20
```

Gestiónalos con [`yerd processes defaults`](cli/processes#defaults) o con la
tarjeta **Procesos de sitios** de los ajustes de la app de escritorio.

### `[laravel_rust]` {#laravel-rust}

El puerto de loopback de cada sitio [Laravel Rust](../guide/laravel-rust) (esquema
v37). **Se omite** hasta que Yerd detecta un sitio Laravel Rust. Se divide por clase de sitio igual que
`[site_processes]`: los sitios enlazados se indexan por nombre, y los estacionados por raíz de documentos
exacta byte a byte. Yerd asigna un puerto de `8100`-`8999` la primera vez que ve el sitio y
nunca lo cambia; las peticiones a los dominios del sitio se reenvían a
`127.0.0.1:<port>`. Al mismo tiempo, Yerd añade a `[site_processes]` el proceso gestionado
`laravel-rust` del sitio, para que la app se inicie con la primera petición. Un puerto
que ya está aquí marca un sitio que Yerd ha visto, así que quitar ese proceso
(`yerd laravel-rust off`) no se deshace en el siguiente escaneo.

```toml
# Laravel Rust app ports, assigned by Yerd.
[laravel_rust.linked]
my-app = 8100

[laravel_rust.parked]
"/Users/you/Sites/shop" = 8101
```

Los puertos deben ser distintos de cero y únicos entre ambos mapas, y una clave de enlazado debe nombrar un
sitio `[[linked]]`; cualquier otra cosa no supera la validación. Las entradas se conservan cuando se borra
una carpeta, y enlazar, desenlazar y desestacionar las trasladan igual que
`[site_processes]`. Si Yerd ejecuta la app no se guarda aquí: es el proceso
`laravel-rust` del sitio en `[site_processes]`, que se gestiona con
[`yerd laravel-rust`](cli/laravel-rust).

### `[laravel_go]` {#laravel-go}

El puerto de loopback de cada sitio [Laravel Go](../guide/laravel-go) (esquema v38),
con exactamente la misma forma que `[laravel_rust]`. **Se omite** hasta que Yerd detecta un sitio
Laravel Go. Los puertos salen del mismo rango `8100`-`8999` y deben ser únicos entre ambas
tablas. El proceso gestionado correspondiente en `[site_processes]` es `laravel-go`,
que se gestiona con [`yerd laravel-go`](cli/laravel-go).

```toml
# Laravel Go app ports, assigned by Yerd.
[laravel_go.linked]
api = 8102

[laravel_go.parked]
"/Users/you/Sites/shop" = 8103
```

### `[web_tools]` {#web-tools}

Las herramientas web que Yerd sirve él mismo (esquema v41). Hoy solo es
[Adminer](../guide/tooling#adminer), servido en `adminer.<tld>` una vez
instalado. **Se omite** mientras no haya ningún dominio definido (un `domain = "adminer"` explícito se conserva).

| Clave                | Tipo TOML | Significado                                                             | Predeterminado |
| -------------------- | --------- | ----------------------------------------------------------------------- | -------------- |
| `adminer.domain`     | cadena    | El dominio en el que responde Adminer, sin el TLD (`"db"` sirve `db.test`). Nunca un comodín. | `"adminer"` |

```toml
[web_tools.adminer]
domain = "db"
```

Un dominio comodín es un error de carga grave (`WebToolWildcardDomain`). Un sitio
o un proxy que reclama el mismo dominio siempre tiene prioridad; Adminer vuelve a
estar accesible en cuanto desaparece ese reclamo. Gestiónalo con
[`yerd adminer domain`](cli/tooling#adminer) o **Cambiar** en la fila de Adminer
en Herramientas de la app de escritorio.

### `[lan_ports]` {#lan-ports}

El puerto en el que se sirve cada sitio [abierto en la LAN](cli/lan#opening-a-site-on-its-own-port)
(esquema v42), con la misma forma que `[laravel_rust]`: los sitios enlazados por
nombre y los estacionados por raíz de documentos. **Se omite** mientras no haya
ningún sitio abierto. Yerd elige el primer puerto libre en `7400`-`7599` cuando
abres un sitio y lo conserva hasta que lo cierras, así que una URL guardada en
marcadores o un código QR escaneado siguen siendo válidos.

```toml
# Sites served on their own LAN port, assigned by Yerd.
[lan_ports.linked]
shop = 7400

[lan_ports.parked]
"/Users/you/Sites/blog" = 7401
```

Los puertos deben ser 1024 o mayores, únicos y no estar reservados por otro
ajuste (los puertos web y de respaldo, `dns_port`, `lan_setup_port`, `mail.port`, `dumps.port`, el `port` explícito de un servicio,
`[laravel_rust]` y `[laravel_go]`). Una clave de enlazado debe nombrar un sitio
`[[linked]]`. Enlazar, desenlazar y desestacionar trasladan las entradas. Un
puerto solo se sirve mientras el modo LAN (`lan_enabled`) está activo.

### `[network]` {#network}

El proxy HTTP saliente (esquema v28) que Yerd usa para sus propias descargas, las comprobaciones
de actualizaciones y las herramientas que ejecuta. **Se omite** mientras tenga los valores por defecto (detección
del sistema, sin URL manuales, sin entradas de exclusión). Consulta la
[guía del proxy saliente](../guide/corporate-networks).

| Clave         | Tipo TOML        | Significado                                                             | Por defecto |
| ------------- | ---------------- | ----------------------------------------------------------------------- | ---------- |
| `mode`        | cadena           | `"system"` (detectar), `"manual"` (usar las URL de abajo) u `"off"` (directo). | `"system"` |
| `http_proxy`  | cadena           | Proxy manual para peticiones `http://`, p. ej. `"http://user:pass@proxy.corp:3128"`. | ausente |
| `https_proxy` | cadena           | Proxy manual para peticiones `https://`. Si falta, recurre a `http_proxy`. | ausente |
| `no_proxy`    | array de cadenas | Tus entradas de exclusión, guardadas normalizadas (`*.corp.com` pasa a ser `.corp.com` y se quitan los puertos). El loopback y `.<tld>` se excluyen siempre y no se guardan aquí. | `[]` |

```toml
[network]
mode = "manual"
http_proxy = "http://alice:s3cret@proxy.corp:3128"
no_proxy = [".corp.com", "10.0.0.0/8"]
```

Las URL deben ser `http://` o `https://` sin ruta; una URL incorrecta es un error de
carga grave que nunca muestra la URL. `mode = "manual"` sin ninguna URL fijada no supera la
validación (`ManualProxyMissingUrl`). Las URL se guardan con sus credenciales, que
es una de las razones por las que el archivo se escribe solo para el propietario (consulta [Guardados atómicos](#atomic-saves)).
Gestiona esto con [`yerd network proxy`](cli/network) o con la tarjeta **Red** de
los ajustes de la app de escritorio.

### `[external_apps]` {#external-apps}

El editor y la terminal preferidos (esquema v45), que se eligen en la aplicación de escritorio en Ajustes › Aplicaciones externas. Los botones **Editor** y **Terminal**, el panel rápido y [`yerd edit` / `yerd term`](cli/sites#yerd-edit-and-yerd-term) los usan. **Se omite** mientras no hay nada elegido.

| Clave | Significado |
| --- | --- |
| `editor` | El editor preferido. Si falta, se detecta automáticamente. |
| `terminal` | La terminal preferida. Si falta, se usa la predeterminada del sistema. |
| `site_editors.<name>` | El editor de un sitio concreto, con el nombre del sitio en minúsculas como clave. |

Cada entrada es una tabla con un `kind`:

| `kind` | Otras claves | Significado |
| --- | --- | --- |
| `system` | ninguna | La opción predeterminada del sistema: el gestor de archivos para un editor, la terminal predeterminada para una terminal. |
| `known` | `id` | Una app que Yerd conoce, como `phpstorm`, `zed`, `nova`, `iterm2` o `ghostty`. |
| `custom` | `target`, `name` | Una app que elegiste. `target` es la ruta absoluta a un paquete `.app` (macOS) o el id de un archivo `.desktop`, como `org.gnome.Ptyxis.desktop` (Linux); `name`, de 128 caracteres como máximo, es el nombre que muestra Yerd. |

```toml
[external_apps.editor]
kind = "known"
id = "phpstorm"

[external_apps.terminal]
kind = "custom"
target = "/Applications/Ghostty.app"
name = "Ghostty"

[external_apps.site_editors.blog]
kind = "system"
```

Como en `[favourites]`, las claves de sitio no se comprueban contra los sitios existentes; al renombrar un sitio aparcado, su editor se mueve con él. Una app que no está instalada en esta máquina no es un error: Yerd la muestra como no instalada y pasa a la siguiente opción. Un `target` mal formado (una ruta relativa, o un nombre que no es ni una ruta `.app` ni un id `.desktop`) no pasa la validación.

### `[worktrees]` {#worktrees}

Los worktrees de git que sirve Yerd (esquema v46), una tabla por worktree con la ruta absoluta de su carpeta como clave. **Gestionado por el demonio**, y omitido mientras no hay ninguno.

| Clave | Significado |
| --- | --- |
| `repo` | La ruta absoluta del checkout principal. |
| `branch` | La rama que tenía en el último examen. |
| `domain` | El dominio del worktree sin el TLD, como `feature-a.shop`. |
| `created` | Si Yerd creó el worktree. Yerd solo quita los que él creó. |
| `added` | Lo que Yerd añadió al sitio que lo sirve: `link`, `domain`, `primary`, `php`, `node`, `secure`, `web_root`, `processes`. Solo esto se deshace cuando el worktree desaparece. |
| `state` | `adding`, `pending`, `provisioned`, `ready`, `failed`, `needs_setup` o `missing`. |
| `state_before_missing` | El estado al que volver cuando una carpeta `missing` regresa. |
| `failure` | Por qué falló la última preparación. |
| `service`, `database` | La base de datos aislada que usa; se definen juntas. Ausentes cuando comparte la base de datos de su sitio principal o usa SQLite. |
| `db`, `build`, `migrate`, `database_done`, `seed_done` | Lo que se pidió a una preparación sin terminar y hasta dónde llegó. |

```toml
[worktrees."/Users/you/code/shop/shop-feature-a"]
repo = "/Users/you/code/shop"
branch = "feature/a"
domain = "feature-a.shop"
created = true
added = ["link", "domain", "primary"]
state = "ready"
```

### `[[worktree_databases]]` {#worktree-databases}

Las bases de datos que Yerd creó para worktrees (esquema v46): `service`, `name`, `repo`, `branch` y `complete`. Una entrada sobrevive a su worktree, así que una base de datos conservada se puede volver a ofrecer cuando la rama regresa. Yerd nunca elimina una base de datos de worktree que no figure aquí o que no esté `complete`. **Gestionado por el demonio**, y omitido mientras no hay ninguna.

## Versionado y migración del esquema {#schema-versioning-and-migration}

Todo archivo de configuración **debe** llevar una clave `version = N` de nivel superior: es el único disparador de la migración hacia delante. La versión actual del esquema es `46`.

Cuando el demonio carga un archivo, actúa según la versión que encuentra:

```text
found  > CURRENT (46)   →  error (UnsupportedVersion) - a newer Yerd wrote this file
found == CURRENT (46)   →  parse directly
found  < CURRENT (46)   →  walk forward migration steps, then parse
```

Un archivo escrito por un Yerd *más reciente* que el que estás ejecutando se rechaza en lugar de leerse mal. Los archivos antiguos se migran hacia delante en el sitio, de versión en versión, antes de la deserialización y la validación normales:

- **`v1 → v2`** es un simple cambio de versión: la v2 solo **añadió** las claves opcionales `web_subpath` (`[[linked]]`) y `web_root` (`[[overrides]]`), que toman su valor por defecto cuando faltan, así que un archivo v1 no necesita reescritura estructural.
- **`v2 → v3`** es la primera migración *estructural*: reescribe la antigua forma de `[services]` (un array plano `enabled = ["redis", ...]` de identificadores) en tablas `[services.<id>]` por servicio, y traslada cada id antes activado como una instancia `enabled = true`.
- **`v3 → v4`** es un simple cambio de versión: la v4 solo **añadió** la sección opcional `[mail]`, que toma su valor por defecto cuando falta, así que un archivo v3 no necesita reescritura estructural. El cambio existe para que un binario *más antiguo* rechace limpiamente un archivo que use `[mail]` con `UnsupportedVersion`, en lugar de fallar con la tabla desconocida.
- **`v4 → v5`** es igualmente un simple cambio de versión: la v5 solo **añadió** la tabla opcional `[dumps]`, que toma su valor por defecto cuando falta. El mismo motivo: el cambio permite que un binario más antiguo rechace limpiamente un archivo con `[dumps]` en lugar de tropezar con `deny_unknown_fields`.
- **`v5 → v6`** es un simple cambio de versión: la v6 solo **añadió** el escalar de nivel superior `update_channel` (por defecto `"stable"` cuando falta).
- **`v6 → v7`** es un simple cambio de versión: la v7 solo **añadió** las claves `fallback_http` / `fallback_https` de `[ports]` (por defecto `8080` / `8443`).
- **`v7 → v8`** es un simple cambio de versión: la v8 solo **añadió** la tabla opcional `[tunnel]`, vacía por defecto cuando falta. El mismo motivo: el cambio permite que un binario más antiguo rechace limpiamente un archivo con `[tunnel]` en lugar de tropezar con `deny_unknown_fields`.
- **`v8 → v9`** es un simple cambio de versión: la v9 solo **añadió** la tabla opcional `[groups]`, vacía por defecto cuando falta. El mismo motivo: el cambio permite que un binario más antiguo rechace limpiamente un archivo con `[groups]` en lugar de tropezar con `deny_unknown_fields`.
- **`v9 → v10`** es un simple cambio de versión: la v10 **añadió** el registro opcional `[php.extensions]` y las claves `wp_auto_login` / `wp_auto_login_user` (dentro de `[[linked]]` y `[[overrides]]`, para el inicio de sesión de administrador de `WordPress` con un clic), todas con valor por defecto cuando faltan. El mismo motivo: el cambio permite que un binario más antiguo rechace limpiamente un archivo que las use en lugar de tropezar con `deny_unknown_fields`.
- **`v10 → v11`** es un simple cambio de versión: la v11 solo **añadió** la tabla opcional `[domains]` (conjuntos de dominios por sitio), vacía por defecto cuando falta. El mismo motivo: el cambio permite que un binario más antiguo rechace limpiamente un archivo con `[domains]` en lugar de tropezar con `deny_unknown_fields`. No cambia ninguna clave existente, así que un archivo v10 no necesita reescritura estructural.
- **`v11 → v12`** es un simple cambio de versión: la v12 solo **añadió** el escalar de nivel superior `symlink_protection` (por defecto `true` cuando falta).
- **`v12 → v13`** es un simple cambio de versión: la v13 solo **añadió** la clave opcional por sitio `front_controller` (dentro de `[[linked]]` y `[[overrides]]`), que por defecto es automática cuando falta.
- **`v13 → v14`** es un simple cambio de versión: la v14 solo **añadió** el array opcional `[[proxies]]` y la tabla `[proxy_rules]` (proxies inversos y reglas de ruta por sitio), ambos vacíos por defecto cuando faltan. El mismo motivo: el cambio permite que un binario más antiguo rechace limpiamente un archivo con proxies en lugar de tropezar con `deny_unknown_fields`.
- **`v14 → v15`** es la reforma de los servicios multiinstancia: la v15 **añadió** el campo opcional por instancia `site` y los ids de formato `"{type}:{site}"` (ambos aditivos), e hizo que el indicador `enabled` controlara de verdad el inicio automático al arrancar. La migración marca cada motor de instancia única existente con `enabled = true` para que los motores ya instalados sigan arrancando con Yerd tras la actualización.
- **`v15 → v16`** es un simple cambio de versión: la v16 solo **añadió** la tabla opcional `[php.version_settings]` (sobrescrituras por versión de los ajustes globales de PHP), vacía por defecto cuando falta.
- **`v16 → v17`** es un simple cambio de versión: la v17 solo **añadió** el escalar de nivel superior `mcp_enabled` (por defecto `false` cuando falta).
- **`v17 → v18`** es un simple cambio de versión: la v18 solo **añadió** la tabla opcional `[php.directives]` (directivas ini libres por versión), vacía por defecto cuando falta.
- **`v18 → v19`** es un simple cambio de versión: la v19 solo **añadió** los escalares de nivel superior `lan_enabled` y `lan_setup_port` (exposición a la LAN y su puerto de configuración remota), que valen `false` / `7073` por defecto cuando faltan.
- **`v19 → v20`** es un simple cambio de versión: la v20 solo **añadió** la tabla opcional `[php.pool]` (ajustes del pool FPM por versión), vacía por defecto cuando falta.
- **`v20 → v21`** es un simple cambio de versión: la v21 solo **añadió** la tabla opcional `[route_rules]` (reglas de enrutamiento por prefijo de ruta, por sitio), vacía por defecto cuando falta.
- **`v21 → v22`** es un simple cambio de versión: la v22 solo **añadió** la subtabla opcional `[services.<id>.overrides]` (directivas libres de configuración del motor), vacía por defecto cuando falta.
- **`v22 → v23`** es un simple cambio de versión: la v23 solo **añadió** la tabla opcional `[domains.proxy]` (deltas de dominios enrutables para proxies de host completo), vacía por defecto cuando falta.
- **`v23 → v24`** es un simple cambio de versión: la v24 solo **añadió** la tabla opcional `[tunnel.passwords]` (contraseñas de compartición por sitio), vacía por defecto cuando falta.
- **`v24 → v25`** es un simple cambio de versión: la v25 solo **añadió** la tabla opcional `[response_headers]` (encabezados de respuesta personalizados por sitio), vacía por defecto cuando falta.
- **`v25 → v26`** es un simple cambio de versión: la v26 solo **añadió** la clave opcional `"ffi.enable"` en `[php.settings]` y `[php.version_settings."<version>"]` (el interruptor Permitir FFI en peticiones web), que está ausente salvo que se fije.
- **`v26 → v27`** es un simple cambio de versión: la v27 solo **añadió** la tabla opcional `[node]` (Node global por defecto) y `[node.sites]` (preferencias de Node por proyecto), vacías por defecto cuando faltan.
- **`v27 → v28`** es un simple cambio de versión: la v28 solo **añadió** la tabla opcional `[network]` (proxy saliente), que por defecto usa la detección del sistema cuando falta.
- **`v28 → v29`** es un simple cambio de versión: la v29 solo **añadió** la tabla opcional `[php.xdebug]` (ajustes del Xdebug incluido por versión), vacía por defecto cuando falta.
- **`v29 → v30`** es un simple cambio de versión: la v30 solo **añadió** la tabla opcional `[favourites]` (sitios marcados con estrella), vacía por defecto cuando falta.
- **`v30 → v31`** es un simple cambio de versión: la v31 solo **añadió** el mapa opcional `[parked.claims]` (nombres sin sufijo que reservan las carpetas estacionadas), vacío por defecto cuando falta.
- **`v31 → v32`** es un simple cambio de versión: la v32 solo **añadió** `[tunnel] default_provider` y la tabla opcional `[tunnel.ngrok]`, ambos con valor por defecto cuando faltan.
- **`v32 → v33`** es un simple cambio de versión: la v33 solo **añadió** la tabla opcional `[response_headers.proxy]` (encabezados de respuesta de proxies de host completo), vacía por defecto cuando falta.
- **`v33 → v34`** es una pequeña migración *estructural*: la v34 **añadió** la tabla opcional `[added]` (horas de alta por sitio), y la migración copia las raíces estacionadas en `[added] baseline_pending` para que el demonio registre los sitios estacionados que ya existen como sin fecha en lugar de como añadidos recientemente.
- **`v34 → v35`** es una pequeña migración *estructural*: la v35 **añadió** la tabla opcional `[insights]` (sitios que graban y umbrales) e hizo de `[dumps] enabled` el interruptor global de captura de la extensión, activado por defecto. La migración fija `[dumps] enabled = true` una vez (creando `[dumps]` si falta), porque un `false` explícito anterior significaba "ningún dump en ninguna parte", lo que la v35 expresa dejando todos los sitios de Insights desactivados.
- **`v35 → v36`** es un simple cambio de versión: la v36 **añadió** la tabla opcional `[site_processes]` (definiciones de procesos bajo demanda por sitio) y la tabla opcional `[site_process_defaults]` (sus valores por defecto globales). Ambas toman su valor por defecto cuando faltan.
- **`v36 → v37`** es un simple cambio de versión: la v37 **añadió** la tabla opcional `[laravel_rust]` (puertos de los sitios Laravel Rust), vacía por defecto cuando falta.
- **`v37 → v38`** es un simple cambio de versión: la v38 **añadió** la tabla opcional `[laravel_go]` (puertos de los sitios Laravel Go), vacía por defecto cuando falta.
- **`v38 → v39`** añade `language = "en"` si no existe: la v39 **añadió** el escalar opcional de nivel superior `language`, que una instalación nueva rellena a partir del locale del SO en el primer arranque del demonio, mientras que una instalación actualizada sigue en inglés.
- **`v39 → v40`** es un simple cambio de versión: la v40 **añadió** el escalar opcional de nivel superior `db_snapshot_keep` (el número de instantáneas sin nombre de base de datos que se conservan), que vale 10 si no existe.
- **`v40 → v41`** es un simple cambio de versión: la v41 **añadió** la tabla opcional `[web_tools]` (el dominio en el que se sirve Adminer), que queda vacía si no existe.
- **`v41 → v42`** es un simple cambio de versión: la v42 **añadió** la tabla opcional `[lan_ports]` (el puerto de LAN propio de cada sitio abierto en la LAN), vacía por defecto cuando falta.
- **`v42 → v43`** es un simple cambio de versión: la v43 hizo **opcional** `php` en una entrada `[[linked]]`, de modo que un sitio sin él sigue `[php] default`. Las entradas existentes conservan su `php` y siguen fijadas.
- **`v43 → v44`** es un simple cambio de versión: la v44 **añadió** la clave opcional `secondary_port` en una entrada `[services.<id>]` (el puerto nativo de ClickHouse), que equivale al predeterminado del tipo cuando falta.
- **`v44 → v45`** es un simple cambio de versión: la v45 **añadió** la tabla opcional `[external_apps]` (el editor y la terminal preferidos, y los editores por sitio), que queda vacía cuando falta.
- **`v45 → v46`** es un simple cambio de versión: la v46 **añadió** los worktrees de git: las claves opcionales de nivel superior `worktree_location` y `scanned_repos`, la tabla `[worktrees]` y el array `[[worktree_databases]]`, que toman su valor por defecto cuando faltan.

La versión del esquema en disco está desacoplada a propósito de la versión del protocolo IPC; ambas evolucionan de forma independiente.

::: warning Las regresiones de versión se rechazan, no se leen mal
Como las versiones posteriores cambiaron formas que el analizador comprueba de forma estricta (las claves *dentro* de `[[linked]]` / `[[overrides]]` en la v2, y toda la forma de `[services]` en la v3), un demonio antiguo que lea un archivo más nuevo fallaría. El enrutamiento por versión convierte eso en un error `UnsupportedVersion` limpio: no hay migración automática hacia atrás, pero falla de forma visible en lugar de corromper el estado. Consulta [Historial del esquema de configuración](/developer/config-schema-history#downgrading-in-practice) para ver las ediciones manuales exactas con las que bajar un archivo de versión paso a paso.
:::

::: tip Compatible hacia delante por diseño
El analizador tolera las formas antiguas: un archivo v1 escrito antes de que existieran `web_subpath`/`web_root` se migra a la v2 y se analiza sin problemas (los campos nuevos toman su valor por defecto). Los campos opcionales nuevos se añaden de forma aditiva, así que las actualizaciones no rompen tu configuración existente.
:::

## Preferencias de Node {#node-preferences}

La sección opcional `[node]` guarda el valor global por defecto. `[node.sites]` guarda
las preferencias de los proyectos enlazados y estacionados, indexadas por la raíz absoluta
canónica del proyecto. El demonio guarda versiones instaladas exactas al usar `yerd node use`.

```toml
[node]
default = "24.2.0"

[node.sites]
"/srv/example" = "22.9.0"
```

Un `.nvmrc` o `.node-version` del proyecto sobrescribe su preferencia guardada. Si no hay
preferencia, se usa el valor global por defecto; una instalación antigua de Node de una sola versión
sigue siendo la predeterminada hasta que se guarda una. Los selectores guardados deben ser numéricos y
las claves de proyecto, absolutas. Un valor puede ser un selector parcial (`"22"` o `"22.9"`),
que se resuelve a la versión instalada más alta que coincida cuando se usa.

Desinstalar una versión (la página Node de la app de escritorio o `yerd node uninstall`)
borra cualquier preferencia que solo resuelva a esa versión y, mientras queden otras,
se niega a quitar una versión si `default` dejara de resolver a algo.
`yerd node unset --site <name>` quita la preferencia de un sitio. `yerd uninstall tool
node` quita todas las versiones y borra tanto `default` como todo `[node.sites]`.
Una actualización sustituye los parches anteriores de esa versión mayor: `default` y las preferencias
que solo resolverían a un parche eliminado pasan al parche nuevo, y los demás
selectores se conservan. El primer arranque tras la actualización conserva solo el parche
instalado más reciente de cada versión mayor, quita todos los parches anteriores instalados en paralelo, y
redirige al conservado `default` y las preferencias que nombraban un parche eliminado. Un simple `yerd install tool node` fija
`default` solo cuando no existe ninguno. Consulta [Resolución de Node](./cli/exec#node-resolution).

## Guardados atómicos {#atomic-saves}

Los guardados son atómicos. El demonio serializa la configuración, la escribe en un archivo temporal en el mismo directorio y después la mueve con `rename` sobre `yerd.toml`. Como el archivo temporal está en el mismo sistema de archivos que el destino, el renombrado es atómico en Unix: un lector nunca ve un archivo a medio escribir, y un fallo a mitad del guardado deja intacta la configuración anterior. Si algo falla, el archivo temporal se limpia automáticamente, así que no quedan archivos huérfanos.

En Unix, el archivo se crea con modo `0600` (lectura/escritura solo para el propietario): el demonio es el único escritor previsto. Los directorios padre intermedios se crean según haga falta.

::: info Compromiso de durabilidad
Yerd no hace `fsync` del archivo ni de su directorio padre tras un guardado. Para un archivo de configuración solo de desarrollo, el coste en portabilidad supera la ganancia en durabilidad, así que se acepta por diseño una pérdida ante un corte de luz repentino.
:::

## Un ejemplo completo comentado {#a-complete-annotated-example}

Este es un `yerd.toml` válido que cubre los campos principales (consulta las secciones anteriores para las tablas opcionales más recientes: `update_channel`, `[tunnel]`, `[groups]`, `[php.extensions]`, `[php.pool]`, `[domains]`, `[[proxies]]`, `[proxy_rules]`, `[route_rules]`, `[response_headers]`, `[services.<id>.overrides]`, `wp_auto_login`, que aquí se omiten por brevedad):

```toml
# Schema version - mandatory, always written as 24 by this release.
version = 24

# TLD served by the resolver; sites resolve as <name>.test
tld = "test"

# Loopback port for the embedded .test DNS responder (default 1053).
dns_port = 1053

# Proxy listen ports. Defaults are 80 / 443 (may need elevation).
# Swap for the rootless 8080 / 8443 pair to avoid privileged binds.
[ports]
http = 80
https = 443

[php]
# Default PHP version applied to new sites.
default = "8.3"

# Global ini directives written into every installed version's FPM pool.
# Allowlisted directives only; values are validated as a security boundary.
[php.settings]
memory_limit = "512M"
upload_max_filesize = "64M"
post_max_size = "64M"

# Parked directories: each immediate subdirectory becomes a site.
# Paths are stored verbatim and are NOT canonicalised.
[parked]
paths = ["/Users/you/Sites"]

# Explicitly linked sites (order preserved). web_subpath is optional (the
# served web root relative to document_root; omitted when the root is served).
[[linked]]
name = "api"
document_root = "/Users/you/projects/api"
web_subpath = "public"
php = "8.3"
secure = true
kind = "linked"

# Per-site overrides for PARKED sites, keyed by exact document-root path.
# Omit php / secure / web_root to inherit / auto-detect. `path` must match the
# scan byte-for-byte.
[[overrides]]
path = "/Users/you/Sites/blog"
php = "8.4"
secure = true
web_root = "public"

# Installed services, one table per engine.
# Known ids: mysql, mariadb, postgres, mongodb, clickhouse, redis, meilisearch, elasticsearch, versitygw. Usually managed via `yerd service`.
[services.redis]
version = "8"
port = 6379
enabled = true

# Built-in mail-capture SMTP server. ON by default - this table is written only
# when a value differs from the default (enabled, port 2525); a default config
# omits [mail] entirely. Shown here for completeness.
[mail]
enabled = true
port = 2525

# Extension telemetry. Capture is ON by default - omitted from a default file.
# When present, absent [dumps.features] keys take their defaults, so only
# changed features need listing.
[dumps]
enabled = true
port = 2304
persist = false

[dumps.features]
queries = false

# Insights. Omitted until a site records or a threshold changes.
[insights]
sites = ["blog"]

[insights.thresholds]
n_plus_one_min = 5
duplicate_min = 2
slow_query_ms = 250
large_read_rows = 1000
max_queries = 50
```

## Páginas relacionadas {#related-pages}

- [Sitios](../guide/sites): estacionar y enlazar explicado
- [Versiones de PHP](../guide/php-versions): gestionar las versiones instaladas y el PHP por sitio
- [HTTPS y certificados](../guide/https): qué activa `secure`
- [DNS y dominios .test](../guide/dns): cómo se usan `tld` y `dns_port`
- [Referencia de la CLI](./cli/): los comandos que editan este archivo por ti
- [Crate yerd-config](/developer/crates/yerd-config): la implementación detrás de este esquema
