# Cobertura {#coverage}

`yerd coverage` ejecuta tu versión de PHP **predeterminada** con el driver de
cobertura de líneas [pcov](../../guide/code-coverage) incluido activado, y luego
pasa todo lo que va después del subcomando `coverage` tal cual a PHP. Es la
puerta de entrada fácil de descubrir al shim `phpcover`: el mismo mecanismo de
cobertura, pero accesible desde `yerd --help` sin tener el directorio de shims en
tu `PATH`.

Igual que `elevate`/`path`, **no** se corresponde con una petición IPC: hace
`exec` de PHP directamente en tu terminal (heredando tu stdin/stdout/stderr, los
argumentos y el código de salida) en lugar de pedirle nada al demonio. (Intentar
enviarlo por IPC es un error de uso explícito).

```sh
yerd coverage [ARGS...]
```

| Comando | Descripción |
| --- | --- |
| `yerd coverage [ARGS...]` | Ejecuta la versión de PHP predeterminada con pcov activado y pasa `ARGS` a PHP. |

```sh
yerd coverage artisan test --coverage         # Laravel / Pest / PHPUnit
yerd coverage vendor/bin/phpunit --coverage-text
yerd coverage -r 'var_dump(extension_loaded("pcov"));'   # prints bool(true)
```

El código de salida del proceso es el del propio PHP, así que `yerd coverage` se
integra en CI exactamente igual que el intérprete que envuelve.

::: tip ¿Necesitas el driver de cobertura de Xdebug?
pcov solo ofrece cobertura de líneas. Para cobertura de rutas y ramas, ejecuta tu
suite con el shim de depuración de Xdebug usando `XDEBUG_MODE=coverage phpdebug
vendor/bin/phpunit --path-coverage`. Es más lento que pcov; consulta
[Depuración con Xdebug](../../guide/xdebug#code-coverage-with-xdebug) y
[`yerd xdebug`](./xdebug).
:::

## Fijar una versión {#pinning-a-version}

`yerd coverage` siempre sigue tu versión [predeterminada global](../../guide/php-versions#the-global-default).
Para fijar la cobertura a una versión concreta, usa directamente el shim de
cobertura de esa versión:

```sh
php8.4cover vendor/bin/pest --coverage
php8.5cover artisan test --coverage
```

## Paso de argumentos {#passthrough-behaviour}

Todo lo que va después del subcomando `coverage` se entrega directamente a PHP,
así que las opciones pertenecen a tu script o a tu ejecutor de pruebas, no a
`yerd`:

- Un `yerd coverage --help` (o `-h`) **al principio** imprime la ayuda del propio
  `yerd` para el comando, porque `--help` es una opción integrada de `yerd`. Para
  pasar `--help` a tu script, ponlo después del nombre del script:
  `yerd coverage artisan --help`.
- Cualquier otra opción, incluidas `--version` y la opción global `--json`, se
  pasa a PHP. Por eso `yerd coverage` produce la salida de PHP, nunca una respuesta
  JSON del demonio, y `--json` no tiene efecto. Es el único comando al que no se
  aplica la nota de "`--json` en todos los comandos" de la [visión general](./).

## Entorno {#environment}

Las tres puertas de entrada a la cobertura (`yerd coverage`, `phpcover` y
`php<version>cover`) definen `YERD_COVER=1` en el entorno del proceso PHP al que
hacen `exec`, y todos los procesos que este lanza lo heredan.

| Variable | Valor | Efecto |
| --- | --- | --- |
| `YERD_COVER` | `1` | Los shims simples `php` / `php<version>` cargan pcov para la versión que **ellos** resuelven, en lugar del ini limpio por versión. |
| `YERD_COVER` | sin definir, vacío, `0`, cualquier otro valor | Sin efecto: los shims simples se comportan con normalidad. |

Solo el valor literal `1` activa la cobertura; la lectura es estricta a propósito
para que un valor perdido no instrumente en silencio cada ejecución de PHP.
Defínela tú mismo para los ejecutores de pruebas que lanzan sus propios procesos
PHP en lugar de ejecutarse con un shim de cobertura:

```sh
YERD_COVER=1 vendor/bin/phpunit-watcher watch
```

Si pcov no está disponible para la versión que resuelve un shim simple (una
versión antigua, o una compilación que aún no se ha descargado), el shim imprime
un aviso de una línea en stderr y **ejecuta el comando con normalidad, sin
cobertura**. No falla. Solo los shims `php` / `php<version>` respetan la variable:
los shims `wp`, `composer` y `laravel` y `yerd exec` definen su propio `PHPRC` en
cualquier caso. Consulta
[Cobertura de código · Activar la cobertura con `YERD_COVER`](../../guide/code-coverage#enabling-coverage-with-yerd-cover).

## Modos de fallo {#failure-modes}

Esto se aplica a las puertas de entrada a la cobertura (`yerd coverage` y los
shims `phpcover` / `php<version>cover`), que fallan en lugar de ejecutarse sin
cobertura. **No** describe la vía de `YERD_COVER` de arriba, en la que un shim
simple recurre a una ejecución normal.

- Si la versión predeterminada resuelta aún no tiene una compilación de pcov
  publicada para tu sistema operativo y arquitectura, `yerd coverage` informa de
  que pcov no está instalado para esa versión en lugar de ejecutarse sin
  cobertura. La descarga en segundo plano se hace en la medida de lo posible y
  nunca bloquea la instalación de PHP.
- **Sin soporte para versiones antiguas.** pcov no se compila para las
  [versiones antiguas de PHP](../../guide/php-versions#legacy-php-versions)
  (7.4 / 8.0 / 8.1, PHP < 8.2). `yerd coverage`, `phpcover` y los shims con
  versión `php7.4cover` / `php8.0cover` / `php8.1cover` dan error con una versión
  antigua en lugar de ejecutarse.
- **Solo Unix.** La cobertura está disponible en macOS y Linux; no se genera en
  otras plataformas.

## Consulta también {#see-also}

- [Guía de cobertura de código](../../guide/code-coverage): cómo se incluye pcov y cómo funcionan los shims de cobertura.
- [PHP](./php): instalar versiones y definir la predeterminada global que sigue `yerd coverage`.
- [Xdebug](./xdebug): el shim `phpdebug`, para cobertura basada en Xdebug.
