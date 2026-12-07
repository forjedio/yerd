# Cobertura de código {#code-coverage}

Yerd incluye [**pcov**](https://github.com/krakjoe/pcov), un driver rápido de cobertura
de líneas, con cada versión de PHP que instala, así que puedes ejecutar tu suite de pruebas con
cobertura (PHPUnit, Pest, `artisan test --coverage`) sin instalar ni
configurar una extensión tú mismo.

La forma más cómoda de empezar es el subcomando **`yerd coverage`**: ejecuta tu versión de PHP
**predeterminada** con pcov activado y reenvía todo lo que va después del subcomando
`coverage` directamente a PHP. Es el mismo mecanismo de cobertura que el shim
`phpcover`, pero se descubre desde `yerd --help` sin necesidad de tener el directorio
de shims en tu `PATH`.

Por dentro, la cobertura se ofrece mediante **shims de cobertura** dedicados: `phpcover`
para tu versión de PHP predeterminada y `php<version>cover` (por ejemplo `php8.4cover`)
para una concreta. Están en el mismo directorio `{data}/bin` que el shim
`php` normal. `yerd coverage` ejecuta el mismo mecanismo de cobertura que `phpcover`
(PHP predeterminado + pcov); usa un shim `php<version>cover` cuando necesites fijar la cobertura
a una versión concreta.

::: info Sin sobrecarga salvo que la pidas
Los shims `php` y `php<version>` normales no cargan pcov por sí mismos, así que los scripts
de CLI normales y tus sitios `.test` se ejecutan sin instrumentación de cobertura. pcov se
carga cuando invocas un shim `…cover`, o cuando el entorno lleva
[`YERD_COVER=1`](#enabling-coverage-with-yerd-cover), que esos shims exportan
para que las ejecuciones de PHP anidadas mantengan la cobertura, y que puedes fijar tú mismo. En cualquier caso,
la cobertura es opcional: nada carga pcov salvo que algo lo haya pedido.
:::

## Ejecutar pruebas con cobertura {#running-tests-with-coverage}

Usa `yerd coverage` (o un shim de cobertura) donde normalmente usarías `php`:

```sh
# Default PHP version, via the subcommand - args pass straight through to PHP
yerd coverage artisan test --coverage
yerd coverage vendor/bin/phpunit --coverage-text

# The same coverage mechanism, via the shim
phpcover artisan test --coverage

# Pin coverage to a specific PHP version with a versioned shim
php8.4cover vendor/bin/pest --coverage
```

::: tip `yerd coverage` reenvía todo
Todo lo que va después del subcomando `coverage` se pasa tal cual a PHP, así que opciones
como `--coverage` pertenecen a tu ejecutor de pruebas, no a `yerd`. Dos detalles: un
`yerd coverage --help` al principio imprime la ayuda propia de `yerd` para el comando (pon
`--help` después de tu script para reenviarlo, p. ej. `yerd coverage artisan --help`),
y la opción global `--json` no tiene efecto aquí: como cualquier otra opción, se
pasa a PHP en lugar de producir una respuesta JSON.
:::

Cada shim de cobertura apunta `PHPRC` a una copia del ini de CLI de Yerd con pcov activado, y luego
cede el control a tu script. Como `PHPRC` es una variable de entorno y no
una opción de la CLI, la hereda cualquier proceso PHP que lance tu script **por la ruta absoluta
del intérprete**: el estilo `PHP_BINARY` que usan el `Process` de Symfony,
paratest y la ejecución hija de PHPUnit/Pest de `artisan test`, de modo que también ven el driver
de cobertura, no solo el proceso `artisan` de nivel superior.

Un proceso hijo que en cambio resuelve `php` desde tu `PATH` (un shebang
`#!/usr/bin/env php`, phpunit-watcher, un `Process` al que se le pasa un `php` a secas)
vuelve a entrar en el propio shim `php` de Yerd, que fija su propio `PHPRC` y, si no, perdería el
driver de cobertura por el camino. Para esos casos, los shims de cobertura también exportan
`YERD_COVER=1`, que se describe a continuación.

::: tip Añade el directorio de shims a tu PATH
Los shims de cobertura están en el mismo directorio `{data}/bin` que `php` (Yerd imprime la
ruta exacta). Cuando esté en tu `PATH`, `phpcover` y `php<version>cover` estarán
disponibles en todas partes, junto a los shims de versión descritos en
[Versiones de PHP](./php-versions).
:::

## Activar la cobertura con `YERD_COVER` {#enabling-coverage-with-yerd-cover}

`yerd coverage` y los shims `phpcover` / `php<version>cover` fijan
`YERD_COVER=1` en el entorno del proceso PHP que ejecutan, y todo
proceso que este lance lo hereda. Los shims `php` y `php<version>` normales
lo leen: cuando el entorno lleva exactamente `1`, el shim carga pcov para la
versión de PHP que **él** resuelve, en lugar del ini limpio por versión que usaría
normalmente. Así la cobertura sobrevive a un salto por el `PATH`, y un hijo que se ejecuta en
otra versión de PHP recibe la compilación de pcov de esa versión.

También puedes fijarla tú mismo, que es la solución para los ejecutores de pruebas que lanzan
sus propios procesos PHP en lugar de ejecutarse bajo un shim de cobertura:

```sh
# Pest / PHPUnit watch mode - the watcher spawns the php runs itself
YERD_COVER=1 vendor/bin/phpunit-watcher watch

# Or turn it on for a whole shell session
export YERD_COVER=1
```

::: warning Exactamente `1`, nada más
Solo el valor literal `1` activa la cobertura. Sin definir, vacío, `0`, `true` o cualquier
otro valor significa desactivada, así que un `YERD_COVER` olvidado no puede instrumentar en silencio
todo lo que ejecutas.
:::

Dos límites que conviene conocer:

- **Se aplica a los shims `php` y `php<version>`.** Los shims `wp`, `composer`
  y `laravel` y `yerd exec` apuntan `PHPRC` al ini limpio por versión
  en cualquier caso, así que no tienen en cuenta `YERD_COVER`. Por tanto, un `composer` anidado
  dentro de un shim de cobertura se ejecuta sin cobertura, aunque cualquier `php` que inicie desde
  tu `PATH` sigue respetando el `YERD_COVER` heredado.
- **Nunca hace fallar tu comando.** Si pcov no está disponible para la versión que
  resuelve el shim (una [versión antigua](./php-versions#legacy-php-versions), o una
  compilación que aún no se ha descargado), el shim imprime un aviso de una línea en
  stderr y ejecuta tu comando con normalidad, sin cobertura.

## Automática, por versión {#automatic-per-version}

No tienes que instalar ni activar nada. Cada vez que instalas una versión de PHP, Yerd
descarga en segundo plano la compilación de pcov correspondiente y (re)crea su shim
de cobertura. La extensión se descarga de las versiones publicadas de
[`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext),
se verifica con SHA-256 y se guarda junto a tus instalaciones de PHP en
`{data}/php-ext/php-<version>/pcov.so`, al lado de la instalación, así que una actualización de **parche**
de PHP nunca la borra.

- **`phpcover`** siempre sigue tu versión [predeterminada global](./php-versions#the-global-default),
  resuelta en tiempo de ejecución: cambia la predeterminada con `yerd use` y
  `phpcover` la sigue.
- **`php<version>cover`** se crea para cada versión instalada y se elimina cuando
  desinstalas esa versión.

::: info Necesita una compilación publicada que coincida
Igual que la [extensión `yerd-dump`](./laravel-dumps#the-php-extension), pcov depende de la ABI: una compilación por
versión menor de PHP, por sistema operativo y por arquitectura. Si aún no se ha publicado una compilación para tu versión
exacta de PHP y tu plataforma, el shim de cobertura indica que pcov no está
instalado para esa versión en lugar de ejecutarse sin cobertura. La descarga se hace
en la medida de lo posible y nunca bloquea la instalación de PHP.
:::

::: warning Sin cobertura en PHP antiguo
pcov no se compila para las [versiones antiguas](./php-versions#legacy-php-versions) (7.4 /
8.0 / 8.1, PHP < 8.2). `phpcover`, `php7.4cover` / `php8.0cover` / `php8.1cover`
y `yerd coverage` dan todos un **error** con una versión antigua en lugar de ejecutarse.
:::

::: warning Solo Unix
Los shims de cobertura solo se crean en macOS y Linux. No se generan en otras
plataformas.
:::

## Cómo funciona {#how-it-works}

El binario `yerd` es un binario **multillamada**: antes de analizar ningún argumento de la CLI,
comprueba el nombre con el que se invocó. Las entradas `phpcover` y `php<version>cover`
de `{data}/bin` son enlaces simbólicos al propio `yerd`; cuando `yerd` ve uno
de esos nombres, resuelve el binario de PHP CLI correcto más el
`pcov.so` de esa versión, escribe una copia del ini de CLI de Yerd con las directivas
`extension`/`pcov.enabled` de pcov añadidas al final, y hace `exec` de PHP con `PHPRC` apuntando a
esa copia. Invocado con cualquier otro nombre, pasa a la CLI normal, así que
los shims limpios `php`/`php<version>` no se tocan.

`yerd coverage` llega a esa **misma** ruta de código desde el otro lado: en lugar
de depender del nombre invocado, el subcomando pasa sus argumentos reenviados
a la misma lógica de shim de cobertura para la versión predeterminada. Así las dos
puertas de entrada, subcomando y shim, comparten una sola implementación.

## Consulta también {#see-also}

- [Versiones de PHP](./php-versions) - instalar versiones y los shims `php`/`php<version>`.
- [Insights](./laravel-dumps) - usa la otra extensión servida desde `yerd-php-ext`.
- [Depuración con Xdebug](./xdebug#code-coverage-with-xdebug) - cobertura de ramas y rutas con `XDEBUG_MODE=coverage phpdebug`.
