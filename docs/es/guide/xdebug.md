# Depuración con Xdebug {#debugging-with-xdebug}

Yerd incluye [**Xdebug**](https://xdebug.org) 3.5 para PHP 8.2-8.5, así que puedes
depurar paso a paso tus sitios `.test`, perfilar peticiones lentas o depurar un comando de CLI
sin compilar ni registrar una extensión tú mismo. Es un **interruptor por
versión**: actívalo para la versión de PHP que estás depurando, y todas las demás
versiones siguen funcionando a toda velocidad.

::: info Sin sobrecarga mientras está desactivado
Cuando el Xdebug de una versión está desactivado, Yerd no lo carga en absoluto: el pool de
PHP-FPM de esa versión arranca exactamente igual que sin soporte de Xdebug. Los comandos `php`,
`composer` y `laravel` normales tampoco lo cargan nunca. Xdebug solo se carga donde
lo pediste.
:::

## Activarlo {#turning-it-on}

### En la app de escritorio {#in-the-desktop-app}

Abre la página **PHP**, elige una versión de la lista y activa el interruptor de la
sección **Xdebug** de su inspector. El interruptor se aplica al momento: la primera
vez, Yerd descarga Xdebug para esa versión, comprueba que se carga y reinicia el
pool de esa versión con él. La lista muestra entonces **Xdebug activado** para la versión.

<ThemedImage light="/images/xdebug-settings-light.webp" dark="/images/xdebug-settings-dark.webp" alt="La página PHP con PHP 8.4 seleccionado y desplazada hasta su sección Xdebug: el interruptor activado, los modos Depuración paso a paso y Ayudas de desarrollo seleccionados, la opción de inicio Solo con un disparador con un botón Aplicar, y la indicación del puerto del IDE; la lista muestra Xdebug activado para 8.4" />

La misma sección te permite elegir los [modos](#modes) y si Xdebug
arranca en **cada petición** o solo **con un disparador**. Esos cambios quedan pendientes: cámbialos
y pulsa **Aplicar**. Aplicar guarda solo lo que cambiaste y deja el
interruptor como está, así que puedes configurar los modos de una versión con Xdebug desactivado. Si
tienes cambios sin aplicar cuando **activas** el interruptor, se guardan con él,
sin necesidad de **Aplicar**. Al **desactivarlo**, quedan pendientes.

La primera vez que activas una versión, la descarga y la comprobación de carga pueden tardar
un momento. Si no ha terminado en 90 segundos, Yerd se rinde, te dice que se
agotó el tiempo y no cambia nada; comprueba tu conexión y vuelve a intentarlo.

### Desde la línea de comandos {#from-the-command-line}

```sh
yerd xdebug on          # your default PHP version
yerd xdebug on 8.4      # a specific version
yerd xdebug status      # which versions have it on
yerd xdebug off 8.4     # back to full speed
```

Solo se reinicia el pool de esa versión. Los sitios de otras versiones no se tocan. Consulta
la [referencia de `yerd xdebug`](../reference/cli/xdebug) para ver todas las opciones.

Los agentes de IA conectados mediante [`yerd mcp`](./ai-agents) pueden hacer lo mismo con la
herramienta `set_xdebug`. Su argumento `enabled` es opcional: omítelo para cambiar
solo los modos o el inicio y dejar Xdebug activado o desactivado como esté.

## Qué configura Yerd {#what-yerd-sets-up}

De entrada, activar Xdebug te da:

| Ajuste | Valor | Por qué |
| --- | --- | --- |
| Modo | `debug` | Depuración paso a paso. |
| Inicio | cada petición (`xdebug.start_with_request = yes`) | Tu IDE recibe una conexión en cuanto cargas una página. |
| Dirección del IDE | `127.0.0.1:9003` | El puerto predeterminado de Xdebug 3 en tu propia máquina. |
| Registro | silencioso (`xdebug.log_level = 0`) | Ningún mensaje "Could not connect to debugging client" en cada petición cuando tu IDE no está escuchando. |
| JIT | desactivado (`opcache.jit = disable`) | Xdebug y el JIT de OPcache no pueden funcionar juntos. OPcache sigue activado. |

Así que lo único que queda es decirle a tu IDE que escuche en el puerto 9003 (o en
tu propio `xdebug.client_port`, si lo [sobrescribes](#changing-the-port-and-other-settings)).

::: tip Desactívalo cuando termines
Aunque nadie esté escuchando, Xdebug ralentiza cada petición en la que está cargado. Desactívalo
cuando hayas terminado de depurar, o cambia al [modo disparador](#trigger-mode)
para que solo arranque cuando lo pidas.
:::

## Configurar tu IDE {#setting-up-your-ide}

Tus sitios se sirven directamente desde las carpetas de tus proyectos, así que las rutas de archivo son las
mismas para Xdebug y tu editor y **no hacen falta mapeos de rutas**.

### VS Code {#vs-code}

Instala la extensión [PHP Debug](https://marketplace.visualstudio.com/items?itemName=xdebug.php-debug)
y añade un `.vscode/launch.json` a tu proyecto:

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "name": "Listen for Xdebug",
      "type": "php",
      "request": "launch",
      "port": 9003
    }
  ]
}
```

Inicia **Listen for Xdebug** desde el panel Run and Debug, pon un punto de interrupción y
carga la página en tu navegador.

### PhpStorm {#phpstorm}

1. En **Settings → PHP → Debug**, asegúrate de que el **Debug port** de Xdebug incluye
   `9003` (el valor predeterminado es `9000,9003`).
2. Haz clic en **Start Listening for PHP Debug Connections** en la barra de herramientas.
3. Pon un punto de interrupción y carga la página. La primera vez, PhpStorm te pide
   aceptar la conexión entrante de tu sitio; acéptala y creará una
   entrada de servidor para ese host `.test`.

::: info ¿Abriste el proyecto mediante un enlace simbólico?
Si abriste el proyecto en tu editor mediante una ruta distinta de la que
sirve Yerd (por ejemplo, a través de un enlace simbólico), Xdebug informa de la ruta real y
los puntos de interrupción no coincidirán. Abre la carpeta real o añade un mapeo de rutas.
:::

## Modo disparador {#trigger-mode}

Arrancar en cada petición es la forma más fácil de empezar, pero significa que cada carga de página
(incluidos los recursos servidos por PHP y las llamadas `fetch` en segundo plano) intenta iniciar una
sesión. El **modo disparador** solo inicia una cuando la petición lo pide:

```sh
yerd xdebug on 8.4 --trigger
```

o elige la opción de disparador en la sección Xdebug de la app de escritorio y pulsa
**Aplicar**.

El disparador es una cookie o un parámetro de consulta o POST, y cuál funciona depende
del modo:

- **`XDEBUG_TRIGGER`** inicia todos los modos: depuración, perfilado y trazado. Añade
  `?XDEBUG_TRIGGER=1` a una URL o defínelo como cookie.
- **`XDEBUG_SESSION`** solo inicia la **depuración paso a paso**. No genera
  un perfil ni una traza.

La forma más fácil de activar un disparador es una extensión Xdebug helper para tu navegador
(busca "Xdebug helper" en la tienda de extensiones de tu navegador): haz clic en su icono,
elige **Debug** (o **Profile** / **Trace**) y recarga. Vuelve al
modo de cada petición con `yerd xdebug on 8.4 --always`.

## Modos {#modes}

Xdebug hace más que depuración paso a paso. Elige cualquier combinación con `--mode` (o las
casillas de la app de escritorio):

| Modo | Qué hace |
| --- | --- |
| `debug` | Depuración paso a paso con tu IDE (el predeterminado). |
| `develop` | Ayudas de desarrollo: salida de `var_dump()` más completa y trazas de pila en los errores. |
| `coverage` | Cobertura de código, incluida la cobertura de ramas y de caminos. |
| `profile` | Escribe un perfil cachegrind por petición. |
| `trace` | Escribe una traza de funciones por petición. |
| `gcstats` | Estadísticas de recolección de basura, recogidas automáticamente desde el inicio de cada petición. Esa recogida automática solo ocurre cuando cada petición inicia una sesión, nunca con un disparador, así que Yerd no activará Xdebug con `gcstats` y el modo disparador a la vez. (Llamar a `xdebug_start_gcstats()` desde tu propio código inicia la recogida explícitamente, sea cual sea el ajuste de inicio.) Desactivar Xdebug siempre está permitido, aunque esa pareja esté guardada. |

```sh
yerd xdebug on 8.4 --mode debug,develop
```

Hace falta al menos un modo. Para desactivar Xdebug, usa `yerd xdebug off` (`off` no
es un modo). Tu elección se recuerda, así que `yerd xdebug off` seguido de
`yerd xdebug on` recupera los mismos modos e inicio.

::: warning El perfilado y el trazado son pesados
`profile` y `trace` escriben un archivo por **cada** petición en la que se ejecutan, y ralentizan
mucho esas peticiones. Combínalos con `--trigger` para perfilar solo las
peticiones que elijas.
:::

### Salida de perfiles y trazas {#profile-and-trace-output}

Cuando se selecciona `profile`, `trace` o `gcstats`, Yerd apunta `xdebug.output_dir`
a una carpeta `xdebug` de su directorio de datos y la crea por ti:

| SO | Carpeta de salida |
| --- | --- |
| macOS | `~/Library/Application Support/io.yerd.Yerd/xdebug` |
| Linux | `~/.local/share/yerd/xdebug` (o `$XDG_DATA_HOME/yerd/xdebug`) |

Los perfiles se llaman `cachegrind.out.<pid>` y se abren en KCachegrind,
QCachegrind o el visor de perfiles de PhpStorm. La carpeta no se limpia sola,
así que borra los archivos antiguos cuando termines. Para escribir en otro sitio, sobrescribe el
directorio (consulta la siguiente sección).

Si Yerd no puede crear esa carpeta mientras Xdebug está activado con uno de esos modos (por
ejemplo, porque ya hay un archivo en esa ruta), la petición falla con un
error que nombra la carpeta y dice qué corregir, y no se guarda nada. Corrige la
ruta y envía la misma petición otra vez: Yerd crea entonces la carpeta, aunque
los ajustes en sí no hayan cambiado.

## Cambiar el puerto y otros ajustes {#changing-the-port-and-other-settings}

Los valores predeterminados sirven para un IDE local, pero puedes sobrescribirlos por versión con
[`yerd php ini`](../reference/cli/php#custom-ini-directives). Por ejemplo, para
mantener una configuración de IDE antigua que escucha en el puerto de Xdebug 2:

```sh
yerd php ini set 8.4 xdebug.client_port 9000
```

Tus propias directivas `xdebug.client_host`, `xdebug.client_port`, `xdebug.log_level`,
`xdebug.output_dir`, `xdebug.idekey` y otras `xdebug.*` prevalecen sobre los
valores de Yerd. Tres ajustes pertenecen al interruptor y solo se pueden cambiar
a través de él: `xdebug.mode` y `xdebug.start_with_request` (usa `--mode` y
`--trigger` / `--always`), y `opcache.jit`, que sigue desactivado mientras Xdebug
está activado. Una directiva que definas con uno de esos nombres se ignora en el pool de esa versión
hasta que desactives Xdebug.

Mientras Xdebug está activado, el pool de una versión también ignora `XDEBUG_MODE`, `XDEBUG_CONFIG`
y las variables de disparador (como `XDEBUG_SESSION`) del entorno del
demonio, para que una variable de la shell no pueda cambiar en silencio los ajustes del interruptor. Usa
`yerd php ini` para todo lo que habrías puesto en `XDEBUG_CONFIG`.

## Depurar comandos de CLI con `phpdebug` {#debugging-cli-commands-with-phpdebug}

El interruptor web solo afecta a tus sitios. Para depurar un comando artisan, un trabajo de cola
ejecutado a mano o una sola prueba, ejecútalo mediante un **shim de depuración**:

```sh
phpdebug artisan migrate:fresh --seed
php8.4debug vendor/bin/phpunit --filter InvoiceTest
```

- **`phpdebug`** ejecuta tu versión de PHP [predeterminada](./php-versions#the-global-default)
  con Xdebug cargado.
- **`php<version>debug`** (por ejemplo `php8.4debug`) fija una versión. Hay uno
  por cada versión instalada para la que Xdebug está publicado en tu plataforma, así que
  las versiones antiguas y los Mac Intel no tienen uno.

Yerd solo gestiona un alias de depuración que sea un enlace que apunte a un binario contenedor
de `yerd`, incluida una copia antigua que quedó atrás cuando la app se movió. Si ya hay
cualquier otra cosa en `{data}/bin/phpdebug` (o en un alias de depuración con versión), incluido
un enlace a otro programa o un enlace roto a otro destino que falta,
Yerd lo deja en paz y registra un aviso en lugar de reemplazarlo. Renombra o elimina ese archivo y reinicia Yerd para obtener el shim de depuración.

Están en `{data}/bin` junto a los shims `php` y `phpcover`, así que cuando esa
carpeta está en tu `PATH` funcionan en todas partes. Usan los mismos valores predeterminados que el
interruptor web y recogen tus directivas `yerd php ini` por versión, esté o no
activado el interruptor web de la versión. Tus directivas `xdebug.*` sobrescriben los
valores predeterminados del shim, pero el JIT de OPcache siempre sigue desactivado con un shim de depuración.

Un shim de depuración necesita la descarga de Xdebug de esa versión. Si todavía no está, el
shim te dice que ejecutes `yerd xdebug on <version>` una vez. Eso también activa
la depuración para tus sitios; si solo quieres la CLI, ejecuta
`yerd xdebug off <version>` justo después. La descarga se conserva.

::: info Las actualizaciones siguen al interruptor web
Mientras el interruptor web de una versión está activado, Yerd compara su `xdebug.so` con la
última versión publicada cada vez que arranca el demonio y lo actualiza si hace falta. Una versión
que solo usas mediante `phpdebug` conserva la copia que ya descargó; activa su
interruptor una vez para actualizarla.
:::

Solo el propio proceso del shim (y los procesos PHP que lanza por ruta absoluta,
como los procesos hijos de PHPUnit) cargan Xdebug. Un hijo que ejecuta `php` desde tu
`PATH` obtiene el shim `php` normal, sin Xdebug.

### Cobertura de código con Xdebug {#code-coverage-with-xdebug}

Yerd también incluye pcov, que es la forma más rápida de obtener cobertura de líneas: consulta
[Cobertura de código](./code-coverage) y `phpcover`. Usa la cobertura de Xdebug cuando
necesites **cobertura de ramas o de caminos**, que pcov no ofrece. La propia variable
`XDEBUG_MODE` de Xdebug cambia el shim de depuración de depuración a cobertura para
una ejecución:

```sh
XDEBUG_MODE=coverage phpdebug vendor/bin/phpunit --coverage-text
XDEBUG_MODE=coverage phpdebug vendor/bin/phpunit --path-coverage --coverage-html coverage
```

| | `phpcover` (pcov) | `XDEBUG_MODE=coverage phpdebug` |
| --- | --- | --- |
| Cobertura de líneas | sí | sí |
| Cobertura de ramas / caminos | no | sí |
| Velocidad | rápida | notablemente más lenta |
| Descarga | automática con cada instalación de PHP | en el primer `yerd xdebug on <version>` |

## Dónde está disponible {#where-it-s-available}

Xdebug está compilado para **PHP 8.2, 8.3, 8.4 y 8.5** en:

- **macOS** en Apple Silicon
- **Linux** en x86_64 y aarch64

No está disponible para [PHP antiguo](./php-versions#legacy-php-versions) (7.4,
8.0, 8.1) ni en Mac Intel. Esas versiones aparecen como **no disponible** en
`yerd xdebug status` y en la app de escritorio, y `yerd xdebug on` explica por qué. El
`.so` se descarga de las versiones publicadas de [`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext),
se verifica con SHA-256 y se guarda en
`{data}/php-ext/php-<version>/xdebug.so`. Desinstalar una versión de PHP elimina su
copia y sus ajustes de Xdebug.

## Solución de problemas {#troubleshooting}

**Nunca se alcanza el punto de interrupción.**

- Comprueba que tu IDE está escuchando de verdad en el puerto de Xdebug: **9003** por
  defecto, o el `xdebug.client_port` que definiste para esa versión.
  `lsof -nP -iTCP:9003 -sTCP:LISTEN` (con tu puerto en lugar de 9003) debería
  mostrar tu editor. Si otro programa ocupa el puerto, detenlo o
  [mueve Xdebug a otro puerto](#changing-the-port-and-other-settings).
- Comprueba que Xdebug está activado para la versión que usa ese sitio: `yerd xdebug status`, y
  `yerd sites` para la versión de PHP del sitio.
- En [modo disparador](#trigger-mode), asegúrate de que la extensión helper está en
  **Debug** y recarga la página.
- Xdebug se conecta desde PHP a tu IDE por `127.0.0.1`, así que un cortafuegos rara vez
  se interpone. Si tu IDE se ejecuta en otro sitio (una VM, un contenedor, una máquina
  remota), define `xdebug.client_host` con su dirección mediante `yerd php ini set` y
  permite las conexiones entrantes en ese puerto (9003 salvo que hayas cambiado
  `xdebug.client_port`) en el cortafuegos de esa máquina.
- Para ver qué hace Xdebug, apunta su registro a un archivo en el que puedas escribir y
  sube el nivel de registro un momento; luego lee ese archivo después de cargar la página:
  `yerd php ini set 8.4 xdebug.log /tmp/xdebug.log` y
  `yerd php ini set 8.4 xdebug.log_level 7`. Definir solo el nivel no escribe
  nada, porque Xdebug no tiene archivo de registro por defecto. Haz `unset` de ambos después.

**Composer u otra herramienta descarta Xdebug al ejecutarse con `phpdebug`.** Composer, PHPStan,
Psalm y otras herramientas usan [`composer/xdebug-handler`](https://github.com/composer/xdebug-handler),
que reinicia el proceso sin Xdebug para mantenerlo rápido. Para depurar una de ellas,
define la variable de exclusión de la herramienta, p. ej.
`COMPOSER_ALLOW_XDEBUG=1 phpdebug path/to/composer.phar install` para Composer
(otras herramientas documentan su propia variable u opción `<TOOL>_ALLOW_XDEBUG`). El shim
`composer` normal nunca carga Xdebug, así que las ejecuciones normales de Composer no se ven afectadas.

**"hay un Xdebug registrado a mano … cargado".** Registraste tu propio `xdebug.so`
con `yerd php ext add` antes de que Xdebug viniera integrado. Cargar dos copias rompe
PHP, así que Yerd se niega. Elimina el tuyo y usa el incluido:

```sh
yerd php ext list                  # find the name, e.g. xdebug
yerd php ext remove 8.4 xdebug
yerd xdebug on 8.4
```

Si también habías definido `xdebug.mode` con `yerd php ini`, puedes eliminarlo
(`yerd php ini unset 8.4 xdebug.mode`): ahora lo define el interruptor.

**"Xdebug no está compilado para PHP … en …".** Esa versión o tu plataforma no está
[cubierta](#where-it-s-available). Usa una versión compatible para el sitio que estás
depurando.

**"no se pudo descargar Xdebug para PHP …".** El primer `on` necesita descargar la
extensión. Comprueba tu conexión, o tu [proxy de salida](./corporate-networks)
si estás detrás de uno, y vuelve a intentarlo. No se guarda nada cuando falla la descarga.

**Se agota el tiempo al activar Xdebug.** La descarga y la comprobación de carga tienen 90 segundos para
terminar. Si no lo consiguen, Yerd se detiene con un error `xdebug_unavailable` que indica que
se agotó el tiempo, y nada cambia: Xdebug sigue como estaba. La causa habitual es una conexión
lenta o atascada; vuelve a intentarlo.

**La página va lenta incluso sin ningún IDE abierto.** Es Xdebug iniciando una sesión en
cada petición. Desactívalo o cambia al [modo disparador](#trigger-mode).

## Relacionado {#related}

- [Referencia de `yerd xdebug`](../reference/cli/xdebug) - todos los comandos, opciones y errores.
- [Versiones de PHP](./php-versions) - ajustes por versión, extensiones personalizadas y directivas ini.
- [Cobertura de código](./code-coverage) - pcov y los shims `phpcover`.
- [Referencia de configuración](../reference/configuration#php) - cómo se guarda `[php.xdebug]`.
