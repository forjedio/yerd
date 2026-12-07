# Exec y Which {#exec-and-which}

`yerd exec` ejecuta las herramientas de PHP con la versión de PHP que usa un
**sitio**, en lugar de la
[predeterminada global](../../guide/php-versions#the-global-default), y las
herramientas de Node (`node`, `npm`, `npx`) con la versión de Node seleccionada
para el proyecto (consulta [Resolución de Node](#node-resolution)). `yerd which`
indica qué binario sería, sin ejecutar nada.

La versión de un sitio determina cómo se **sirve**, pero los shims `php` y
`composer` a secas siempre se resuelven a la predeterminada global. Dentro de un
sitio con 8.3 mientras tu predeterminada es 8.5, `php artisan` y
`composer install` se ejecutan por tanto con un PHP distinto del de las propias
peticiones web del sitio. Estos dos comandos cierran esa brecha; los shims en sí
no cambian.

Igual que `coverage`, `path` y `elevate`, ninguno de los dos comandos se
corresponde con una petición IPC: `exec` se sustituye a sí mismo directamente por
PHP (heredando tu stdin/stdout/stderr, los argumentos y el código de salida), y
`which` solo imprime una ruta. (Intentar enviar cualquiera de los dos por IPC es
un error de uso explícito). El único viaje de ida y vuelta al demonio es la
búsqueda del sitio que se hace internamente.

```sh
yerd exec [--site <NAME>] <php|composer|node|npm|npx> [ARGS...]
yerd which [--json] [--site <NAME>] <php|node|npm|npx>
```

| Comando | Descripción |
| --- | --- |
| `yerd exec php [ARGS...]` | Ejecuta la CLI de PHP del sitio y pasa `ARGS` a PHP. |
| `yerd exec composer [ARGS...]` | Ejecuta el phar de Composer incluido con el PHP del sitio. |
| `yerd exec --site <NAME> …` | Usa la versión del sitio indicado en lugar de la del directorio actual. |
| `yerd which php` | Imprime la ruta absoluta del binario de PHP que usaría `yerd exec`. |
| `yerd which --json php` | Imprime `{path, version, site, source}` de ese binario. |

| Opción | Descripción |
| --- | --- |
| `--site <NAME>` | Resuelve con este sitio en lugar del directorio actual. Nunca recurre a otra opción: un nombre desconocido es un error. |
| `--json` | Solo `which`. Emite la ruta resuelta junto con su versión y su origen como JSON. |

```sh
cd ~/Sites/my-app                # served on 8.3
yerd exec php -v                 # PHP 8.3.x
yerd exec php artisan migrate
yerd exec composer install       # the bundled phar, under 8.3
yerd exec --site blog php -v     # blog's version, from anywhere

yerd which php                   # /…/php/php-8.3/bin/php
yerd --json which php            # {"path":"…","version":"8.3","site":"my-app","source":"site"}
```

`which` comparte exactamente la ruta de resolución de `exec`, así que nunca puede
imprimir una ruta que `exec` no fuera a ejecutar de verdad.

## Resolución {#resolution}

| Dónde lo ejecutas | Qué PHP |
| --- | --- |
| Dentro de un sitio registrado | la versión guardada de ese sitio |
| Fuera de cualquier sitio | la predeterminada global |
| Con `--site <NAME>` | la versión guardada de ese sitio, desde cualquier lugar |

Los sitios anidados se resuelven a la coincidencia **más específica**, y la
coincidencia se hace con la raíz del proyecto del sitio, no con su raíz servida;
así, un sitio Laravel servido desde `public/` sigue resolviéndose desde la raíz
del proyecto, donde están `artisan` y `composer.json`.

Cada sitio registrado se resuelve a una versión concreta, así que `source` es
`site` incluso para un sitio que nunca fijaste explícitamente: no existe un
estado "sin fijar". Un sitio **enlazado** toma una instantánea de la
predeterminada global al enlazarse y **no** cambia cuando cambias la
predeterminada después; un sitio **estacionado** sigue la predeterminada actual
salvo que esté fijado. Consulta
[CLI consciente del sitio](../../guide/php-versions#site-aware-cli-yerd-exec-and-yerd-which)
para saber por qué y cómo cambiar la versión de un sitio de forma deliberada.

En modo `--json`, `source` es `site` cuando la versión viene de un sitio y
`default` en otro caso, con `site` entonces a `null`.

## Resolución de Node {#node-resolution}

Para `node`, `npm` y `npx`, ambos comandos comparten esta prioridad:

1. El `.nvmrc` o `.node-version` más cercano en el directorio actual o sus
   padres, parando en la raíz del proyecto registrado. Dentro de un mismo
   directorio gana `.nvmrc`; si no, gana el directorio más cercano.
2. La preferencia guardada con `yerd node use <version> --site <name>`.
3. La predeterminada global de `yerd node use <version>`.

Fuera de los sitios registrados se aplica el archivo de proyecto más cercano en
cualquier directorio padre. Con `--site`, la búsqueda empieza en la raíz del
proyecto de ese sitio, así que su archivo de proyecto raíz se aplica desde
cualquier directorio desde el que lo llames. Los sitios registrados anidados usan
la raíz más específica. Un archivo de proyecto en un subdirectorio sobrescribe al
archivo raíz dentro de su proyecto, así que un `.node-version` más cercano gana a
un `.nvmrc` más lejano.

`.nvmrc` y `.node-version` aceptan una única versión mayor, menor o exacta
numérica con un prefijo `v` opcional, además de `node` (la versión instalada más
reciente), `lts/*` (la versión instalada más reciente registrada como LTS) y
`lts/<codename>`, como `lts/iron` (la versión instalada más reciente de esa línea
LTS; el nombre en clave no distingue mayúsculas y minúsculas). Se ignoran los
espacios en blanco al principio y al final. `default`, los comentarios y el resto
de la sintaxis de nvm no se admiten y fallan con un error claro. Una instalación
antigua de una sola versión (`{data}/tools/node`) cuenta como LTS, porque ese
instalador solo descargaba la última LTS, así que `lts/*` también puede
seleccionarla; no tiene un nombre en clave registrado, así que `lts/<codename>`
no puede. Los alias también funcionan con `yerd install tool node <alias>` y
`yerd node use <alias>`.

Un archivo de proyecto vacío, ilegible, no compatible o sin coincidencia es un
error (salida `2`); nunca recurre a una preferencia del sitio ni a la
predeterminada. Las versiones instaladas que faltan también fallan con una
indicación de instalación. Un `yerd.toml` que falta cuenta como una configuración
vacía; otros fallos de E/S de la configuración salen con `74`.
La resolución de Node por proyecto necesita la lista de sitios en vivo del
demonio: un demonio inaccesible sale con `69`, también fuera de los sitios. El
comportamiento de PHP de avisar y recurrir a la predeterminada no cambia.

npm y npx ejecutan su punto de entrada incluido a través del intérprete de Node
seleccionado. El directorio bin de la versión seleccionada se antepone a `PATH`,
así que los procesos `node`, `npm` y `npx` que se lancen usan la misma versión.
`which` indica el binario de node o el punto de entrada de npm/npx y, con
`--json`, una versión exacta y un `source` de `nvmrc`, `node-version`, `site` o
`default`.

El inspector de sitios de la app de escritorio define la misma preferencia
guardada y avisa cuando un archivo de proyecto la sobrescribe.

## Paso de argumentos {#passthrough-behaviour}

Todo lo que va después de la herramienta se entrega directamente a esa
herramienta, así que no hace falta el separador `--`, y las opciones propias de
yerd deben ir **antes** de ella:

```sh
yerd exec --site blog php -v     # --site is yerd's
yerd exec composer show --json   # --json is Composer's
yerd exec php -r 'echo PHP_VERSION;'
```

- **`-h` / `--help` van a la herramienta**, así que `yerd exec composer --help`
  imprime la ayuda de Composer, no la de yerd. Usa `yerd help exec` para la ayuda
  de este comando. Esto es distinto de [`coverage`](./coverage), donde un
  `--help` al principio es de yerd.
- `yerd exec` **no** interpreta la opción global `--json`: llega a la
  herramienta, porque `yerd exec composer show --json` tiene que producir el JSON
  de Composer. Junto con `coverage`, es una excepción a la nota de "`--json` en
  todos los comandos" de la [visión general](./). `yerd which --json` no se ve
  afectado: `which` no ejecuta nada, así que ahí `--json` es de yerd.
- `yerd exec` sale con el código de salida de la propia herramienta, así que se
  integra en CI exactamente igual que el intérprete que envuelve.

`yerd exec composer` ejecuta el mismo phar incluido que el shim `composer`, solo
que con el PHP del sitio, y además apunta `PHPRC` al ini de CLI generado para esa
versión.

## Modos de fallo {#failure-modes}

Ambos comandos fallan en lugar de ejecutar en silencio el PHP equivocado:

- **Una versión guardada pero no instalada es un error** (salida `2`), no un
  recurso silencioso a la predeterminada: ese desajuste silencioso es justo lo
  que estos comandos existen para evitar. Instálala (`yerd install php 8.3`) y
  vuelve a intentarlo.
- **`--site` nunca recurre a otra opción.** Un nombre desconocido es un error de
  uso (salida `2`); si el demonio no está en ejecución para resolverlo, sale con
  `69`. Nombrar un sitio es una instrucción, no una sugerencia.
- **Sin `--site`, un demonio inaccesible solo significa "no estás dentro de un
  sitio"** para PHP (`php`, `composer`): se usa la predeterminada global, con un
  aviso en stderr, porque dentro de un sitio eso se resolvería en silencio a la
  versión equivocada. Los comandos de Node (`yerd exec node|npm|npx`,
  `yerd which node|npm|npx`) necesitan la lista de sitios del demonio y salen con
  `69` en su lugar, incluso fuera de un sitio.
- **Solo Unix.** Ambos comandos están disponibles en macOS y Linux.

Consulta [Códigos de salida](./#exit-codes) para la tabla completa.

## Consulta también {#see-also}

- [Guía de versiones de PHP](../../guide/php-versions#site-aware-cli-yerd-exec-and-yerd-which): la versión narrativa de esta página.
- [PHP](./php): instalar versiones, la predeterminada global y fijar un sitio.
- [Herramientas](./tooling): el shim `composer` y el resto del directorio de shims.
- [Cobertura](./coverage): el otro comando de paso de argumentos.
