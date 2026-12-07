# Xdebug {#xdebug}

`yerd xdebug` activa y desactiva el **Xdebug incluido** para una versión de PHP
instalada. Yerd descarga un `xdebug.so` precompilado y verificado con SHA-256 la
primera vez que activas una versión, y lo carga en el pool FPM (web) de esa
versión solo mientras el interruptor está activado. Cuando está desactivado,
Xdebug no se carga en absoluto. Los shims `phpdebug` / `php<version>debug` lo
cargan para un único comando de CLI.

Para el recorrido completo (configuración del IDE, modo disparador, perfilado,
solución de problemas) consulta la guía
[Depuración con Xdebug](../../guide/xdebug).

## Sinopsis {#synopsis}

```sh
yerd xdebug on [VERSION] [--mode <MODE>[,<MODE>...]] [--trigger | --always]
yerd xdebug off [VERSION]
yerd xdebug status
```

| Comando | Descripción |
| --- | --- |
| `yerd xdebug on [VERSION]` | Activa Xdebug para el pool web de una versión, descargándolo antes si hace falta. |
| `yerd xdebug off [VERSION]` | Lo desactiva. El pool se reinicia sin Xdebug; la descarga se conserva. |
| `yerd xdebug status` | Muestra cada versión instalada como `activado`, `desactivado` o `no disponible`, con sus modos y su disparador de inicio. |

`VERSION` es un `major.minor` (p. ej. `8.4`) y debe estar instalada. Si se omite,
se usa tu versión [predeterminada global](../../guide/php-versions#the-global-default).

## Opciones de `on` {#flags-for-on}

| Opción | Descripción |
| --- | --- |
| `--mode <MODES>` | Lista de `xdebug.mode` separada por comas entre `debug`, `develop`, `coverage`, `profile`, `trace` y `gcstats`. Se rechaza `off` (usa `yerd xdebug off`), y también una lista vacía. Xdebug solo recoge estadísticas de GC automáticamente cuando cada petición inicia una sesión, así que se rechaza activar Xdebug con `gcstats` y `--trigger` (una llamada explícita a `xdebug_start_gcstats()` en tu código es una vía aparte). `yerd xdebug off` siempre funciona, aunque esa pareja esté guardada. |
| `--trigger` | Inicia una sesión solo cuando hay un disparador (`xdebug.start_with_request = trigger`), como cookie, parámetro de consulta o parámetro POST. `XDEBUG_TRIGGER` inicia todos los modos; `XDEBUG_SESSION` solo inicia la depuración paso a paso (`debug`), no el perfilado ni la traza. |
| `--always` | Inicia una sesión en cada petición (`xdebug.start_with_request = yes`). Entra en conflicto con `--trigger`. |

Una opción que omites conserva el valor actual de la versión, así que
`yerd xdebug on` después de `yerd xdebug off` recupera los modos y el inicio que
elegiste la última vez. Una versión que nunca se ha configurado empieza con los
valores predeterminados: `--mode debug` y `--always`.

```sh
yerd xdebug on                              # default PHP, step debugging on every request
yerd xdebug on 8.4 --trigger                # only when the browser sends a trigger
yerd xdebug on 8.4 --mode debug,develop     # debugging plus Xdebug's dev helpers
yerd xdebug on 8.3 --mode profile --trigger # profile the requests you trigger
yerd xdebug off 8.4
yerd xdebug status
```

## Qué define `on` {#what-on-sets}

Mientras una versión está activada, su pool FPM arranca con
`zend_extension=<xdebug.so>` y estas directivas en la línea de comandos:

| Directiva | Valor |
| --- | --- |
| `xdebug.mode` | los modos seleccionados, unidos por comas (por defecto `debug`) |
| `xdebug.start_with_request` | `yes` (`--always`) o `trigger` (`--trigger`) |
| `xdebug.client_host` | `127.0.0.1` |
| `xdebug.client_port` | `9003` (el predeterminado; tu IDE debe coincidir con cualquier sobrescritura) |
| `xdebug.log_level` | `0` (sin el ruido de "Could not connect to debugging client" cuando ningún IDE está escuchando) |
| `opcache.jit` | `disable` (Xdebug y el JIT no pueden funcionar a la vez) |
| `xdebug.output_dir` | `{data}/xdebug`, solo cuando se selecciona `profile`, `trace` o `gcstats` |

`client_host`, `client_port`, `log_level` y `output_dir` se pueden sobrescribir
por versión con [`yerd php ini set`](./php#custom-ini-directives), por ejemplo
`yerd php ini set 8.4 xdebug.client_port 9000`. `xdebug.mode`,
`xdebug.start_with_request` y `opcache.jit` pertenecen al interruptor: una
directiva libre con uno de esos nombres no se escribe en el pool mientras Xdebug
está activado.

## Comportamiento {#behaviour}

- **Solo se reinicia el pool de esa versión.** Activar o desactivar una versión,
  o cambiar sus modos o su inicio mientras está activada, reinicia el pool en
  ejecución de esa versión y de ninguna otra. Una petición que no cambia nada no
  guarda ni reinicia nada. (En la app de escritorio puedes cambiar los modos de
  una versión desactivada; eso solo los guarda para la próxima vez. El botón
  **Aplicar** de la app envía solo los campos que has editado y nunca cambia si
  Xdebug está activado).
- **Espera limitada.** La descarga y la prueba de carga tienen 90 segundos.
  Pasado ese tiempo el demonio se rinde con `xdebug_unavailable` ("se agotó el
  tiempo …") y no se guarda, reinicia ni reemplaza nada.
- **Descarga y prueba de carga en el primer uso.** El primer `on` de una versión
  descarga su `xdebug.so` de la release de
  [`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext), verifica
  su SHA-256, lo guarda en `{data}/php-ext/php-<version>/xdebug.so` y prueba a
  cargarlo con el PHP de esa versión antes de guardar nada. Mientras una versión
  está activada, Yerd vuelve a comprobar el archivo contra la release en cada
  arranque del demonio. Desinstalar la versión de PHP borra el archivo y sus
  ajustes.
- **Nunca se carga dos veces.** `on` se niega mientras tengas un Xdebug
  registrado con [`yerd php ext`](./php#custom-extensions) para esa versión
  (llamado `xdebug`, o cualquier `xdebug.so`), y `yerd php ext add` rechaza un
  Xdebug mientras el gestionado está activado.
- **La CLI normal no se toca.** `php`, `php<version>`, `composer`, `laravel`,
  `wp` y `yerd exec` nunca cargan Xdebug. Usa los shims de depuración de abajo.

`--json` imprime la respuesta `PhpVersions` del demonio, cuyo mapa `xdebug`
contiene el `{enabled, modes, start}` de cada versión configurada y cuya lista
`xdebug_versions` contiene las versiones instaladas para las que Xdebug está
disponible. Los tres subcomandos responden con ella.

## Disponibilidad {#availability}

Xdebug se publica para **PHP 8.2, 8.3, 8.4 y 8.5** en **macOS (Apple Silicon)**
y **Linux (x86_64 y aarch64)**. No está disponible para
[PHP antiguo](../../guide/php-versions#legacy-php-versions) (7.4 / 8.0 / 8.1) ni
en Macs Intel. `yerd xdebug status` muestra esas versiones como `no disponible`.

## Errores {#errors}

| Situación | Error |
| --- | --- |
| La versión no está instalada | `not_found`: instálala antes con `yerd install php <version>`. |
| Activar una versión antigua | `legacy_restricted`: "Xdebug no está disponible para la versión antigua PHP …". *Desactivarla* funciona y no cambia nada. |
| No hay compilación para esta versión o plataforma | `xdebug_unavailable`: "Xdebug no está compilado para PHP … en …". |
| La descarga falló (sin conexión, proxy, release sin el archivo) | `xdebug_unavailable`: "no se pudo descargar Xdebug para PHP …". No se guarda nada. |
| Hay un Xdebug registrado a mano cargado para esa versión | `already_exists`: elimínalo con `yerd php ext remove <version> <name>`. |
| La descarga o la prueba de carga tarda más de 90 segundos | `xdebug_unavailable`, indicando que se agotó el tiempo. No se guarda nada. |
| El `.so` descargado no se carga | `extension_load_failed`. No se guarda nada. |
| Un ajuste que el demonio rechaza, como una lista de modos vacía | `invalid_setting`. No se guarda nada. |
| No se puede crear `{data}/xdebug` mientras `profile`, `trace` o `gcstats` está activado (por ejemplo, hay un archivo en esa ruta) | Un error que nombra la carpeta y qué corregir. No se guarda nada; repetir la petición después de corregir la ruta crea la carpeta. |
| `--mode off`, un modo desconocido, o `--trigger` con `--always` | Error de uso (código de salida `2`), antes de contactar con el demonio. |

## Shims de depuración: `phpdebug` y `php<version>debug` {#debug-shims-phpdebug-and-php-version-debug}

Los shims de depuración ejecutan un comando de CLI con Xdebug cargado, diga lo
que diga el interruptor web. Están en `{data}/bin` junto a los shims `php` y
`phpcover`:

- **`phpdebug`** sigue tu versión predeterminada global.
- **`php<version>debug`** (p. ej. `php8.4debug`) existe para cada versión
  instalada para la que Xdebug se publica en esta plataforma (no para versiones
  antiguas ni en Macs Intel).

Yerd solo gestiona un alias de depuración que sea un enlace que apunta a un
binario envoltorio de `yerd`, ya sea el actual o una copia anterior (por ejemplo,
después de mover la app). Si `{data}/bin/phpdebug` (o un alias con versión) es
cualquier otra cosa, incluido un enlace a otro programa o un enlace roto a algún
otro destino que falta, Yerd lo deja donde está y registra una advertencia en
lugar de sobrescribirlo. Un enlace a un binario de `yerd` se vuelve a apuntar al
actual si hace falta.

```sh
phpdebug artisan migrate                         # step-debug an artisan command
php8.4debug vendor/bin/phpunit --filter MyTest   # step-debug a single test
XDEBUG_MODE=coverage phpdebug vendor/bin/phpunit --coverage-text
phpdebug -m | grep -i xdebug                     # prints Xdebug
```

Usan los mismos valores predeterminados que el interruptor (modo `debug`, inicio
en cada ejecución, `127.0.0.1:9003`, registro silencioso, JIT desactivado) y
luego aplican encima tus directivas de CLI por versión, así que las
sobrescrituras de `yerd php ini set` también se aplican aquí. La variable de
entorno `XDEBUG_MODE` del propio Xdebug sobrescribe el modo para una ejecución.

Un shim de depuración necesita el `xdebug.so` de esa versión en disco. Si aún no
se ha descargado, el shim te indica que ejecutes `yerd xdebug on <version>` una
vez; puedes volver a ponerlo en `off` justo después si solo quieres depurar en la
CLI, y la descarga se conserva. Los shims fallan en lugar de ejecutarse sin
Xdebug, y se niegan cuando ya hay un Xdebug registrado a mano cargado para esa
versión. Solo existen en macOS y Linux.

Consulta [Cobertura de código](../../guide/code-coverage) para `phpcover`, el
shim de cobertura más rápido basado en pcov.

## Consulta también {#see-also}

- [Depuración con Xdebug](../../guide/xdebug): configuración del IDE, modo disparador, perfilado y solución de problemas.
- [PHP](./php): extensiones personalizadas y directivas ini por versión.
- [Referencia de configuración](../configuration#php): la tabla `[php.xdebug]`.
