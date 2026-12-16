# PHP {#php}

Yerd descarga compilaciones estáticas precompiladas de PHP y ejecuta un pool FPM por cada versión instalada. La [guía de versiones de PHP](../../guide/php-versions) lo cubre en profundidad.

## Elegir la versión {#choosing-the-version}

El comando `use` cambia de significado según el número de argumentos:

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd use <VERSION>` | Define la predeterminada **global**: el shim `php` de la terminal y la versión de respaldo por sitio. | `yerd use 8.5` |
| `yerd use <SITE> <VERSION>` | Define la versión de PHP de un único sitio con nombre. | `yerd use blog 8.3` |
| `yerd use <SITE> --default` | Quita la versión fijada de un sitio, para que siga la predeterminada global. | `yerd use blog --default` |

```sh
yerd use 8.5          # global default for the `php` shim and new sites
yerd use blog 8.3     # pin one site to 8.3
```

Después de un `yerd use <version>` global correcto (solo en la salida para humanos), `yerd` imprime una indicación de qué directorio contiene el shim `php` gestionado y avisa si se encuentra antes en tu `PATH` otro `php` que lo ocultaría.

::: warning `yerd use` rechaza una versión antigua como predeterminada
`yerd use <VERSION>` se rechaza para una [versión antigua](../../guide/php-versions#legacy-php-versions)
sin soporte (7.4 / 8.0 / 8.1): las versiones antiguas no pueden ser la predeterminada global. `yerd use <SITE> <VERSION>`
sí acepta una, fijándola solo a ese sitio.
:::

## Gestionar las versiones instaladas {#managing-installed-versions}

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd install php <VERSION> [--legacy]` | Instala una versión de PHP (descarga una compilación estática precompilada). | `yerd install php 8.5` |
| `yerd uninstall php <VERSION>` | Desinstala una versión de PHP (elimina sus archivos; se bloquea si está en uso). | `yerd uninstall php 8.3` |
| `yerd update php [VERSION]` | Actualiza una versión de PHP a la última release. Omite la versión para actualizar todas las versiones instaladas. | `yerd update php` |
| `yerd restart php [VERSION]` | Reinicia un pool PHP FPM. Omite la versión para reiniciar todos los pools en ejecución. | `yerd restart php 8.5` |
| `yerd list php [--check] [--available]` | Lista las versiones de PHP instaladas y la predeterminada global. | `yerd list php` |

```sh
yerd install php 8.5      # download + run an 8.5 FPM pool
yerd update php           # update all installed versions to latest
yerd update php 8.5       # update just 8.5
yerd restart php          # restart every running pool
yerd uninstall php 8.3    # remove 8.3 (refused if a site still uses it)
```

### La opción `--legacy` {#the-legacy-flag}

`7.4`, `8.0` y `8.1` son [versiones antiguas](../../guide/php-versions#legacy-php-versions) sin soporte
que se sirven desde un manifiesto aparte. Instalar una requiere la opción explícita `--legacy`:

```sh
yerd install php 7.4 --legacy
```

Sin `--legacy`, `yerd install php 7.4` imprime un aviso de versión sin soporte y
se niega a instalarla. Con una versión con soporte, `--legacy` no hace nada (se
acepta, pero no es necesaria).

### Opciones de `yerd list php` {#yerd-list-php-flags}

| Opción | Descripción |
| --- | --- |
| `--check` | Consulta ahora la distribución para refrescar el estado de "actualización disponible". Sin ella, el estado sale de la caché del demonio (sin red). |
| `--available` | Lista en su lugar las versiones que se pueden instalar desde la distribución, marcando las que ya están instaladas. **Tiene prioridad sobre `--check`.** |

```sh
yerd list php                 # installed versions, from cache (no network)
yerd list php --check         # installed versions, freshly checking for updates
yerd list php --available     # everything installable, tagging what you have
```

Las versiones instaladas se imprimen una por línea; la predeterminada actual se marca con `(por defecto)`, y cualquier versión con una release más reciente muestra `actualización disponible: <installed> → <latest>`. Después, cada versión instalada recibe una sección `PHP <version>:` con sus sobrescrituras por versión, sus directivas ini personalizadas y su [tamaño del pool FPM](#fpm-pool-size); la línea del pool siempre se imprime y muestra `(por defecto)` para una versión que no has cambiado. Si no hay nada instalado, `yerd list php` sugiere `yerd install php <default>`.

`yerd list php --available` imprime además al final una sección **Versiones
antiguas (sin soporte - sin cobertura, sin dumps, no pueden ser la versión
predeterminada)** con las [versiones antiguas](../../guide/php-versions#legacy-php-versions)
instalables, marcando las que ya están instaladas; la sección se omite cuando no
hay ninguna.

## Ajustes ini globales de PHP {#global-php-ini-settings}

`set` y `unset` gestionan valores ini predeterminados globales de PHP que se aplican a **todas** las versiones instaladas. `set` escribe un valor; `unset` devuelve un ajuste al valor integrado de PHP (en el protocolo, la convención es un valor vacío).

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd set php <SETTING> <VALUE> [--only <VERSION>]` | Define un valor ini predeterminado de PHP. Con `--only`, solo se ve afectada esa versión instalada (una sobrescritura por versión). | `yerd set php memory_limit 512M` |
| `yerd unset php <SETTING> [--only <VERSION>]` | Devuelve un ajuste al valor integrado de PHP. Con `--only`, solo se quita la sobrescritura de esa versión (vuelve a aplicarse el valor global). | `yerd unset php memory_limit` |

```sh
yerd set php memory_limit 512M
yerd set php display_errors On
yerd unset php memory_limit
yerd set php memory_limit 1G --only 8.3    # only PHP 8.3 gets 1G
yerd unset php memory_limit --only 8.3     # 8.3 inherits the global value again
```

**Precedencia:** el valor efectivo de una versión es su sobrescritura `--only`
cuando existe; si no, el valor global; si no, el valor integrado de PHP. Cambiar
un valor por versión reinicia **solo** el pool de esa versión; un cambio global
reinicia todos los pools en ejecución. Los valores por versión sobreviven a
desinstalar y reinstalar la versión.

El nombre del ajuste (y, en `set`, el valor) se valida en el cliente antes de conectar, así que una errata o un valor con forma incorrecta da un error de uso limpio en lugar de un viaje de ida y vuelta. Los ajustes admitidos son:

| Ajuste | Forma |
| --- | --- |
| `memory_limit` | tamaño en bytes (p. ej. `512M`), o `-1` para ilimitado |
| `max_execution_time` | entero |
| `max_input_time` | entero |
| `max_file_uploads` | entero |
| `upload_max_filesize` | tamaño en bytes (p. ej. `64M`) |
| `post_max_size` | tamaño en bytes (p. ej. `64M`) |
| `display_errors` | indicador booleano (p. ej. `On` / `Off`) |
| `error_reporting` | una expresión de `error_reporting` |
| `ffi.enable` | on/off (p. ej. `on` / `off`); desactivado por defecto. Solo web (FPM): `on` escribe `php_admin_value[ffi.enable] = true` para que FFI funcione en las peticiones web (necesario para php-vips); `off` o sin definir mantiene el valor predeterminado `preload` de PHP. La CLI ya permite FFI. libvips se instala por separado |

::: tip Consejo
`yerd list php` muestra los ajustes configurados en un bloque `ajustes:`, y las sobrescrituras, directivas y tamaño del pool de cada versión siguen en una sección `PHP <version>:`, así que puedes confirmar lo que está aplicado ahora mismo. Consulta la [Referencia de configuración](../configuration) para saber cómo se guardan y cómo se escriben en la configuración de FPM.
:::

## Extensiones personalizadas {#custom-extensions}

`yerd php ext` registra extensiones de PHP adicionales (`.so`) que las
compilaciones de Yerd no incluyen. Una extensión registrada se carga **tanto** en
el runtime FPM (web) como en la CLI de su versión. Las extensiones nativas están
ligadas por ABI a una versión menor de PHP, así que cada una se registra para una
sola versión.

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd php ext add <VERSION> <PATH> [--zend] [--name <NAME>]` | Registra una extensión para una versión. | `yerd php ext add 8.5 /opt/php/pecl/scrypt.so` |
| `yerd php ext remove <VERSION> <NAME>` | Elimina una extensión registrada por su nombre. | `yerd php ext remove 8.5 scrypt` |
| `yerd php ext list` | Lista las extensiones registradas, agrupadas por versión. | `yerd php ext list` |

```sh
yerd php ext add 8.5 /opt/homebrew/lib/php/pecl/20250925/scrypt.so
yerd php ext add 8.5 /opt/php/ioncube_loader.so --zend --name ioncube
yerd php ext list
yerd php ext remove 8.5 scrypt
```

- `VERSION` es un `major.minor` (p. ej. `8.5`) y debe estar instalada.
- `PATH` debe ser una ruta absoluta que termine en `.so`, sin caracteres de
  control, NUL, `"` ni `$` (se permiten espacios). Se valida en el cliente antes
  de conectar, así que una ruta incorrecta da un error de uso limpio en lugar de
  un viaje de ida y vuelta.
- `--zend` la carga como `zend_extension` (al estilo de opcache) en lugar de como
  `extension` normal.
- `--name` define el identificador para eliminarla y mostrarla; por defecto es el
  nombre base del `.so`.

En `add`, el demonio hace una **prueba de carga** del `.so` con el PHP de esa
versión y lo rechaza si no se puede cargar (compilación para otra versión,
dependencia que falta o una extensión Zend registrada sin `--zend`), así que una
extensión incorrecta da un error claro en lugar de un pool roto. `add`/`remove`
reinician el pool FPM en ejecución de esa versión.

::: tip Xdebug viene integrado
No necesitas registrar Xdebug tú mismo: Yerd lo incluye para PHP 8.2-8.5 y lo
activa por versión con [`yerd xdebug on`](./xdebug). Mientras el Xdebug
gestionado de una versión está activado, `add` rechaza un `xdebug.so` para esa
versión, y `yerd xdebug on` se niega mientras haya un Xdebug registrado a mano
cargado, así que nunca se carga dos veces. Consulta
[Depuración con Xdebug](../../guide/xdebug).
:::
`yerd php ext list` marca con `(¡falta!)` cualquier extensión cuyo `.so` no esté
en disco. Consulta la [Referencia de configuración](../configuration#php) para
saber cómo se guarda el registro.

## Directivas ini personalizadas {#custom-ini-directives}

`yerd php ini` define directivas ini libres para **una** versión instalada: las
directivas que la lista de permitidos tipada de Yerd no cubre, normalmente
ajustes de extensiones como `apc.shm_size` u `opcache.jit_buffer_size`. Se
aplican al pool FPM (web) de esa versión y a su CLI.

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd php ini set <VERSION> <NAME> <VALUE>` | Define una directiva para una versión instalada. | `yerd php ini set 8.3 apc.shm_size 128M` |
| `yerd php ini unset <VERSION> <NAME>` | Quita una directiva. | `yerd php ini unset 8.3 apc.shm_size` |
| `yerd php ini list` | Lista las sobrescrituras, directivas y tamaños de pool por versión (la misma salida que `yerd list php`). | `yerd php ini list` |

```sh
yerd php ext add 8.3 /opt/php/pecl/mongodb.so          # 1. load the extension
yerd php ini set 8.3 mongodb.debug stderr               # 2. configure it
yerd php ini list
yerd php ini unset 8.3 mongodb.debug
```

Los nombres y valores se **validan en su forma** (sin caracteres de control ni
los metacaracteres ini `[ ] = ; #`), pero no en su significado: PHP simplemente
ignora una directiva bien formada que no reconoce. Las directivas que Yerd
gestiona por vías tipadas se rechazan con una indicación del comando correcto:
los ocho [ajustes permitidos](#global-php-ini-settings) (usa `yerd set php`,
opcionalmente con `--only`), `extension`/`zend_extension` (usa `yerd php ext`) y
`openssl.cafile`/`curl.cainfo` (Yerd gestiona el paquete de CA).

En la configuración del pool FPM una directiva se escribe como
`php_value[name] = value` (FPM convierte las directivas con valor booleano); en
el ini de CLI de la versión se escribe como una línea `name = value` normal.
Definir o quitar una directiva reinicia solo el pool de esa versión, y las
directivas sobreviven a desinstalar y reinstalar la versión.

Mientras el [Xdebug gestionado](./xdebug) de una versión está activado, las
directivas `xdebug.mode`, `xdebug.start_with_request` y `opcache.jit` definidas
aquí no se escriben en el pool de esa versión (Yerd las define en la línea de
comandos de FPM). Cualquier otra directiva `xdebug.*`, como `xdebug.client_port`,
sigue aplicándose y sobrescribe el valor de Yerd.

Los ajustes propios del bloque del pool de FPM (todo lo que empieza por `pm.`)
**no** son directivas ini y aquí se rechazan con una indicación hacia
[`yerd php pool`](#fpm-pool-size).

## Tamaño del pool FPM {#fpm-pool-size}

`yerd php pool` define cuántos workers de PHP puede ejecutar a la vez una versión
instalada. Es el `pm.max_children` de FPM, y solo se aplica al pool web (FPM) de
esa versión, nunca a su CLI.

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd php pool set <VERSION> max_children <N>` | Define el límite de workers para una versión instalada. | `yerd php pool set 8.4 max_children 32` |
| `yerd php pool unset <VERSION> max_children` | Devuelve el límite al valor predeterminado de 16. | `yerd php pool unset 8.4 max_children` |
| `yerd php pool list` | Lista las sobrescrituras, directivas y tamaños de pool por versión (la misma salida que `yerd list php`). | `yerd php pool list` |

```sh
yerd php pool set 8.4 max_children 32
yerd php pool list
#   pm.max_children = 32  (overrides default 16)
yerd php pool unset 8.4 max_children
```

El valor predeterminado es **16** y el rango aceptado va de **1 a 1024**. Yerd
ejecuta cada pool en el modo `ondemand` de FPM, así que los workers se crean a
medida que llegan peticiones en lugar de reservarse de antemano: subir el límite
no cuesta nada mientras el pool está inactivo. Un worker inactivo se mantiene
diez minutos antes de salir, así que las páginas que recargas durante una sesión
de trabajo reutilizan un worker ya caliente.
Súbelo cuando las peticiones empiecen a hacer cola detrás de trabajo de larga
duración: workers de cola, ejecuciones de pruebas en paralelo o muchas pestañas
del navegador abiertas contra el mismo sitio.

Definir o restablecer el límite reinicia solo el pool de esa versión, y el valor
sobrevive a desinstalar y reinstalar la versión. En la app de escritorio, el
mismo control está en la tarjeta **Configuración por versión**, en **Workers
FPM**.

## Registro de FPM {#fpm-log}

`yerd php logs` muestra el final del registro de FPM de una versión. Contiene
lo que escribe el propio PHP, no lo que registra tu app: errores fatales y de
sintaxis, «Allowed memory size exhausted», tiempos de `max_execution_time`
agotados, advertencias, workers caídos y los mensajes propios del pool de FPM.
Es donde mirar cuando una página devuelve un 500 en blanco y no aparece nada en
el registro de tu app ni en [Insights](../../guide/laravel-dumps).

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd php logs <VERSION> [-n N]` | Mostrar las últimas `N` líneas (100 por defecto). | `yerd php logs 8.4 -n 50` |

El registro solo cubre el proceso del demonio en ejecución: cada arranque nuevo
del demonio empieza un archivo nuevo, así que no aparecen las líneas de una
ejecución anterior. `yerd restart daemon` reinicia en el mismo proceso y sigue
escribiendo en el mismo archivo. Las líneas salen de los últimos 64 KiB del
archivo, así que un `-n` grande puede mostrar menos líneas de las pedidas. Para
una versión cuyo pool aún no ha arrancado se muestra `no hay salida de registro`.
En la app de escritorio, abre el menú **···** de un sitio PHP y elige
**Registro de PHP** para seguir en directo el registro de la versión de ese sitio
(los sitios Laravel Rust y Laravel Go no lo tienen).
