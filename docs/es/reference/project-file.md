# Referencia del archivo de proyecto (.yerd.toml) {#project-file-reference-yerd-toml}

`.yerd.toml` es el archivo por proyecto, incluido en el repositorio, que leen [`yerd init`](./cli/init)
y la app de escritorio. Está en el directorio raíz del proyecto (la carpeta que
enlazas, no su raíz web `public/`). Esta página lista cada clave y regla; la
[guía del archivo de proyecto](../guide/project-file) explica el flujo de trabajo.

::: tip No es lo mismo que `yerd.toml`
[`yerd.toml`](./configuration) es el estado propio de Yerd por usuario, que gestiona el
demonio. `.yerd.toml` es un pequeño archivo de proyecto que incluyes en el repositorio. Aplicarlo escribe
en el estado del sitio en `yerd.toml`; las peticiones siempre se sirven desde
`yerd.toml`, nunca desde el archivo de proyecto.
:::

## Ejemplo {#example}

```toml
# Yerd project file. Commit it, then teammates run `yerd init`.
# Reference: https://yerd.app/reference/project-file

name = "acme"
php = "8.4"
secure = true
node = "22"
domains = ["*.acme", "admin.acme"]
extensions = ["imagick", "redis"]

[headers]
Access-Control-Allow-Origin = "*"

[proxy_rules]
"/app" = "http://127.0.0.1:3000"

[services]
mysql = "8.4"
redis = "*"

[[processes]]
name = "vite"
command = "npm run dev"
ready = { file = "public/hot" }
```

## Campos {#fields}

Todas las claves son opcionales. Un archivo vacío es válido y enlaza la carpeta con el nombre
de la carpeta.

| Clave | Tipo | Validación | Al aplicar | Se escribe de vuelta con |
| --- | --- | --- | --- | --- |
| `name` | string | Un [nombre de sitio](../guide/sites#site-name-rules). Se normaliza igual que el nombre de una carpeta estacionada (en minúsculas, con el resto de caracteres convertidos en guiones), y se rechaza un nombre que no deja nada válido. | Enlaza una carpeta nueva con este nombre; si falta, se usa el nombre de la carpeta. Una carpeta estacionada con otro nombre se enlaza con este. Una carpeta ya enlazada con otro nombre se deja como está, con una advertencia. | Nunca lo cambia la escritura de vuelta. La exportación solo lo rellena si falta. |
| `php` | string | Una versión de PHP, `"major.minor"` (por ejemplo `"8.3"`). | Instala la versión si falta (no las versiones antiguas) y luego la asigna al sitio. Si falta, no se toca el PHP del sitio. | `yerd use` |
| `secure` | boolean | | Activa o desactiva HTTPS. Si falta, se deja como está. | `yerd secure` / `yerd unsecure` |
| `node` | string | Un selector de Node: una versión mayor (`"22"`), una versión menor o completa (`"22.12.0"`), `"node"` (la más reciente), `"lts/*"` o `"lts/<codename>"`. | Instala una versión que coincida si no hay ninguna y luego la guarda como preferencia de Node del sitio. Si falta, Yerd no gestiona Node para el proyecto. | `yerd node use <v> --site` la define; `yerd node unset --site` la quita. |
| `domains` | array de strings | Dominios **sin el TLD**: `"admin.acme"`, `"*.acme"`, `"acme-api"`. Los duplicados se descartan. Uno que termina en tu TLD (`"admin.acme.test"`) se rechaza antes de aplicar nada. | Cada uno se añade al sitio con tu TLD al final. Uno que sirve otro sitio genera una advertencia. | `yerd domain add` / `remove` / `reset`; `yerd domain primary` añade un dominio nuevo (cuál es el principal no se guarda) |
| `extensions` | array de strings | Nombres de módulos de PHP con letras minúsculas, dígitos y `_`. Los duplicados se descartan. | Solo se comprueban, contra la versión de PHP del sitio. Una que falta genera una advertencia. | No se escribe de vuelta. |
| `[headers]` | tabla, nombre = valor | Cada uno debe ser un [encabezado de respuesta](./cli/headers#validation) válido; se rechazan dos nombres que solo difieren en mayúsculas. | Cada uno se define en el sitio, sustituyendo a un encabezado con el mismo nombre. | `yerd header set` / `remove` |
| `[proxy_rules]` | tabla, prefijo de ruta = URL | Un prefijo de ruta que empieza por `/` y un destino `http://` o `https://`, como en [`yerd proxy add`](./cli/proxies). Dos reglas no pueden compartir prefijo. | Cada una se añade; un prefijo que el sitio ya tiene con otro destino se redirige al nuevo. | `yerd proxy add` / `edit` / `remove` sobre una regla de ruta |
| `[services]` | tabla, motor = versión | El motor es `mysql`, `mariadb`, `postgres`, `mongodb`, `clickhouse`, `redis`, `meilisearch` o `elasticsearch`. La versión es `"*"` o un prefijo con puntos como `"8.4"`. | Consulta [Versiones de servicios](#service-versions). | No se escribe de vuelta. |
| `idle_timeout` | integer | Minutos, como mínimo 1. | Define el tiempo de inactividad de los [procesos](../guide/site-processes) del sitio. Si falta, no se toca. | No se escribe de vuelta. La exportación lo incluye. |
| `[[processes]]` | array de tablas | Consulta [Procesos](#processes). | Añade o actualiza cada proceso después de que confirmes los comandos, y luego los pone en el orden del archivo, ya que los procesos `run` se ejecutan en ese orden. Los procesos que tiene el sitio y no están en el archivo se dejan como están y van después. | No se escribe de vuelta. La exportación los incluye. |

Cualquier otra clave es un error que nombra esa clave, así que una errata como `phpp` falla de forma visible
en lugar de ignorarse. No hay clave de versión del esquema.

### Versiones de servicios {#service-versions}

Una versión se compara **parte a parte** con las etiquetas exactas publicadas
(`8.4.9`, `17.10`):

| Valor | Coincide con | No coincide con |
| --- | --- | --- |
| `"8.4"` | `8.4.0`, `8.4.9` | `8.40.1`, `8.3.2` |
| `"8"` | `8.0.2`, `8.4.9` | `9.0.0` |
| `"*"` | cualquiera | |

Al aplicar, para cada servicio:

- hay instalada una versión que coincide: se inicia si no está en ejecución;
- no hay nada instalado: se instala e inicia la versión disponible más reciente que coincide con el
  valor;
- solo hay instaladas versiones que no coinciden: una advertencia con el comando
  `yerd service change-version <engine> <version>`, y no cambia nada;
- el servicio está configurado para ejecutar una versión que no coincide: la misma advertencia, aunque
  también haya en disco una versión que coincida (solo cuenta la versión que ejecuta);
- no hay nada instalado y ninguna versión disponible coincide: el elemento falla.

Las versiones disponibles de MongoDB son solo el parche actual de cada línea de versiones
(consulta [MongoDB](../guide/services#mongodb)), así que fija una versión mayor o menor (`"8"`,
`"8.0"`), que se resuelve a la versión más reciente que coincida, en lugar de un parche
completo, que ya no se puede instalar de nuevo cuando MongoDB publica el siguiente. Una
versión que coincide y ya está instalada sigue cumpliendo la fijación, porque
las versiones instaladas se comprueban antes que el catálogo. Instalar MongoDB añade su aviso de licencia SSPL a la salida de la aplicación.

ClickHouse también ofrece solo el parche más reciente de cada línea de versiones que lista
(consulta [ClickHouse](../guide/services#clickhouse-versions)), así que fija una línea
de versiones como `clickhouse = "26.8"`.

Elasticsearch solo ofrece las 9.x y 8.19.x más recientes publicadas (consulta
[Elasticsearch](../guide/services#elasticsearch-versions)), así que fija una versión mayor o
la rama 8.19: `elasticsearch = "9"` o `elasticsearch = "8.19"`. Instalar
Elasticsearch añade su aviso de Elastic License 2.0 a la salida de la aplicación.

### Procesos {#processes}

Cada tabla `[[processes]]` es un [proceso de sitio](../guide/site-processes), con
los mismos campos que [`yerd processes add`](./cli/processes#add-and-edit):

| Clave | Tipo | Obligatoria | Significado |
| --- | --- | --- | --- |
| `name` | string | sí | `[a-z0-9][a-z0-9_-]*`, como máximo 32 caracteres, único en el archivo. |
| `command` | string | sí | La línea de comandos, que se ejecuta con el shell de inicio de sesión del usuario. |
| `cwd` | string | | Directorio de trabajo relativo a la raíz del proyecto. Debe quedar dentro de ella. |
| `kind` | string | | `"daemon"` (predeterminado) o `"run"`. |
| `mode` | string | | `"on_request"` (predeterminado), `"always"` o `"manual"`. |
| `ready` | tabla en línea | | `{ tcp = 5173 }`, `{ file = "public/hot" }` o `{ delay = 5 }`. Si falta, significa seguir en ejecución pasada la comprobación de actividad global. |
| `stop_signal` | string | | `"term"` (predeterminado), `"int"` o `"quit"`. |
| `stop_grace` | integer | | Segundos entre la señal de parada y una terminación forzada. Si falta, se usa el valor predeterminado global. |

```toml
idle_timeout = 30

[[processes]]
name = "migrate"
command = "php artisan migrate --force"
kind = "run"

[[processes]]
name = "horizon"
command = "php artisan horizon"
stop_grace = 70
```

Cualquier otra clave en una tabla de proceso es un error.

**Confirmación.** Los procesos de un archivo de proyecto son comandos que se ejecutan en la
máquina de quien lo aplica, así que nunca se importan en silencio. `yerd init`
imprime cada proceso completo (nombre, tipo, modo, directorio de trabajo y el comando
entero) y pregunta primero; la app de escritorio muestra la misma lista. Yerd guarda un
resumen del bloque que aprobaste, así que una aplicación posterior de los mismos procesos no
vuelve a preguntar, y cualquier cambio en ellos (un comando, una opción, el orden) pregunta de nuevo.
Rechazarlo, o ejecutar `yerd init` sin una terminal, aplica el resto del
archivo y omite los procesos con una advertencia.

### Extensiones {#extensions}

Los nombres de módulo se comparan sin distinguir mayúsculas, con los espacios como `_` y quitando un
`zend_` inicial, así que `opcache` coincide con `Zend OPcache` de PHP. Una extensión cuenta
como disponible cuando está compilada en la build de PHP del sitio, es una
[extensión personalizada](./cli/php) registrada para esa versión, es `xdebug` con
Xdebug activado para esa versión, o es `pcov` con el pcov incluido en Yerd
presente para esa versión. pcov es solo para la CLI: se carga con los comandos `phpcover` /
`php<version>cover`, no en `php` ni en PHP-FPM, y la aplicación lo indica.
Las extensiones cargadas de cualquier otra forma (una línea `extension=` que añadiste tú mismo a un `php.ini`)
no se detectan, porque la comprobación ejecuta PHP sin archivos ini.
En los demás casos la aplicación avisa con la solución:
`yerd xdebug on <version>` para `xdebug`, o `yerd php ext add <version> <path-to.so>`.

## Cómo escribe Yerd el archivo {#how-yerd-writes-the-file}

Yerd escribe `.yerd.toml` cuando termina el asistente de `yerd init`, cuando exportas un
sitio desde la app de escritorio y cuando un cambio en un sitio se escribe de vuelta. Cada
escritura genera el archivo completo de la misma forma:

- el comentario de cabecera de dos líneas;
- `name`, `php`, `secure`, `node`, `domains`, `extensions`, `idle_timeout`, en
  ese orden;
- después las tablas `[headers]`, `[proxy_rules]` y `[services]`, y las
  tablas `[[processes]]` al final, en el orden en que se declararon;
- los arrays y las claves de tabla ordenados, y las claves y tablas vacías omitidas.

Tus propios comentarios y formato no se conservan. Una escritura de vuelta solo ocurre
cuando el archivo ya existe y su contenido analizado cambia, y solo difiere la
clave que cambió. El archivo se escribe de forma atómica (un archivo temporal en la
misma carpeta y luego un renombrado) con el modo `0644`.

## Archivos rechazados {#refused-files}

Yerd no lee ni escribe un `.yerd.toml` que:

- es un enlace simbólico o cualquier cosa que no sea un archivo normal;
- ocupa más de 64 KiB;
- no se puede analizar o validar (la escritura de vuelta tampoco lo toca).

`yerd init` y la app de escritorio indican que ese archivo no es válido, con el motivo.

## Consulta también {#see-also}

- [Guía del archivo de proyecto](../guide/project-file): flujo de trabajo, sincronización y limitaciones.
- [`yerd init`](./cli/init): el comando.
- [Referencia de configuración](./configuration): el `yerd.toml` propio de Yerd.
