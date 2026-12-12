# Herramientas {#tooling}

Yerd instala herramientas de desarrollo (**Composer**, **Node.js**
(`node`/`npm`/`npx`), **Bun** (`bun`/`bunx`), **pnpm** (`pnpm`/`pnpx`), el
**instalador de Laravel** (`laravel`), **WP-CLI** (`wp`), **cloudflared** (el
conector de Cloudflare Tunnel que usa la función de
[compartir](../../guide/sharing)), los agentes de túnel **ngrok** (`ngrok`) y
**zrok** (`zrok2`), y **Go** (`go`/`gofmt`)) como binarios autónomos en tu
`PATH`, además de la **CLI de Laravel** oficial, que **Nuevo sitio** usa para
Laravel Rust y Go y que se mantiene fuera de tu `PATH`, y el gestor de bases de
datos **Adminer**, que Yerd sirve en `adminer.test`. Cada una se identifica
con un `id` corto: `composer`, `node`, `bun`, `pnpm`, `laravel`, `wp-cli`,
`cloudflared`, `ngrok`, `zrok`, `go`, `laravel-cli` o `adminer`. La
[guía de herramientas](../../guide/tooling) cubre el modelo en profundidad; esta
página es la referencia de comandos.

::: info Versiones gestionadas
Las versiones de Node se conservan unas junto a otras. Las demás herramientas
instalan su última versión. Instalar tu primera herramienta desde la CLI añade
automáticamente el directorio bin de Yerd a tu `PATH`; también puedes ejecutar
[`yerd path install`](#path-setup).
:::

## Listado {#listing}

| Comando | Descripción |
| --- | --- |
| `yerd tools` | Lista todas las herramientas: estado de instalación, versión instalada y los comandos que proporciona. |

```sh
yerd tools
```

```text
TOOL         STATUS                               COMMANDS            LOCATION
composer     2.10.1                               composer            -
node         external                             node,npm,npx        /opt/homebrew/bin/node
bun          not installed                        bun,bunx            -
pnpm         not installed                        pnpm,pnpx           -
cloudflared  2025.11.1                            cloudflared         -
ngrok        not installed                        ngrok               -
zrok         not installed                        zrok2               -
rustup       1.29.0 (cargo 1.96.0, rustc 1.96.0)  rustup,cargo,rustc  -
go           external 1.27.4                      go,gofmt            /usr/local/go/bin/go
laravel-cli  0.5.0                                -                   -
adminer      v6.3.2                               -                   -
```

`laravel-cli` y `adminer` no proporcionan comandos, así que `COMMANDS` muestra `-`.

`LOCATION` se rellena para las herramientas `external` (las que ya están en tu
`PATH` desde otro sitio que no es Yerd: Homebrew, `nvm`/`fnm`, un Composer
global, …) y para un `go` que se encontró pero es demasiado antiguo. Consulta la
[guía de herramientas](../../guide/tooling#external-tools) para saber qué
significa eso y por qué no hay acción de instalar/actualizar para ellas.

Un `go` en tu `PATH` cuenta como `external` solo a partir de Go 1.27, y su estado
muestra la versión que indica (`external 1.27.4`). Uno más antiguo aparece como
`not installed (found 1.26.1, needs 1.27+)`, con su ubicación; ejecuta
`yerd install tool go` para instalar la copia de Yerd, que va por delante en tu
`PATH`. Ejecuta el mismo comando de nuevo para actualizar el Go de Yerd a la
última versión.

Añade `--json` para obtener una salida legible por máquinas.

## Instalar y actualizar {#installing-updating}

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd install tool <ID>` | Instala la última versión de la herramienta y luego expone sus comandos en el `PATH`: una **descarga verificada de la release** para `node` / `bun` / `pnpm` / `composer` / `cloudflared` / `ngrok` / `zrok` / `go`, o una **compilación con Composer** (`create-project`) para `laravel` / `wp-cli`. **Idempotente**: ejecútalo de nuevo para actualizar a la última versión actual. En `node` la nueva versión se instala junto a la anterior y se conserva la predeterminada existente, así que selecciónala con `yerd node use <version>` para mover los shims `node`/`npm`/`npx`. | `yerd install tool node` |
| `yerd uninstall tool <ID>` | Elimina los archivos de la herramienta y sus comandos del `PATH`. `cloudflared` se rechaza mientras haya algún túnel en ejecución, y conserva tu sesión de Cloudflare y tus túneles. | `yerd uninstall tool bun` |

```sh
yerd install tool composer    # PHP dependency manager (needs a PHP version)
yerd install tool node        # latest Node LTS - node, npm, npx
yerd install tool bun         # bun + bunx
yerd install tool pnpm        # pnpm + pnpx
yerd install tool laravel     # the laravel new installer (needs Composer)
yerd install tool wp-cli      # the wp command for WordPress (needs Composer)
yerd install tool cloudflared # the Cloudflare Tunnel connector for sharing
yerd install tool ngrok       # the ngrok agent
yerd install tool zrok        # the zrok agent (zrok2)
yerd install tool go          # go + gofmt (run again to update)
yerd install tool adminer     # Adminer, served on adminer.test
yerd install tool node        # run again to add the newest LTS beside the old one
yerd node use 24              # then select it; the default isn't moved for you
yerd uninstall tool bun       # remove bun and prune its shims
```

`<ID>` es uno de `composer`, `node`, `bun`, `pnpm`, `laravel`, `wp-cli`,
`cloudflared`, `ngrok`, `zrok`, `rustup`, `go`, `laravel-cli` o `adminer`. Un id desconocido
devuelve un error `not_found`.

`yerd install tool laravel-cli` descarga la última versión oficial de la CLI de
Laravel (verificada con su `digest` de GitHub y su `sha256.sum`) en la carpeta de
datos de Yerd sin añadir nada a tu `PATH`; `laravel` sigue siendo el instalador
de Laravel. Laravel Go necesita la 0.5.0 o posterior.

Con un rustup que ya está en tu máquina, `yerd install tool rustup` ejecuta `rustup update stable --no-self-update` para actualizar la toolchain estable de Rust, y `yerd uninstall tool rustup` se rechaza (usa `rustup self uninstall`).

::: warning Composer necesita PHP
`composer` se ejecuta con el PHP gestionado por Yerd, así que instala antes al
menos una [versión de PHP](./php). Node, Bun y pnpm son autónomos. El instalador
de Laravel y WP-CLI son paquetes de Composer, así que también necesitan tener
instalado antes el Composer de Yerd.
:::

::: tip WP-CLI no tiene autoactualización del phar
El `wp-cli` de Yerd es una instalación con Composer, así que el subcomando
`wp cli update` del propio WP-CLI no se aplica y dará error: para actualizar,
vuelve a ejecutar `yerd install tool wp-cli`.
:::

## Versiones de Node {#node-versions}

```sh
yerd install tool node 24       # latest available 24.x release
yerd install tool node v22.9.0  # exact release
yerd install tool node lts/iron # newest release of the Iron LTS line
yerd node list                  # installed releases and global default
yerd node use 24                # select highest installed 24.x globally
yerd node use 22 --site blog    # save a preference for blog
yerd node unset --site blog     # clear blog's saved preference
yerd node uninstall 22.9.0      # remove one installed release
yerd exec npm install           # use the project's selected Node and npm
yerd which --json node          # show version, path, site, and source
```

| Comando | Descripción |
| --- | --- |
| `yerd node list` | Las versiones instaladas, marcando con `(por defecto)` aquella a la que se resuelve la predeterminada global (una predeterminada parcial como `22` marca su 22.x instalada más alta). |
| `yerd node use <SELECTOR> [--site <NAME>]` | Resuelve el selector con las versiones instaladas y guarda la versión exacta como predeterminada global o como preferencia del sitio. |
| `yerd node unset --site <NAME>` | Borra la preferencia guardada de un sitio, para que siga su archivo de proyecto o la predeterminada global. Idempotente. |
| `yerd node uninstall <VERSION>` | Elimina una versión instalada exacta e imprime las versiones que quedan. Se rechaza mientras la predeterminada global se resuelva solo a ella; las preferencias de sitio que quedarían colgando se borran. |

Los selectores numéricos aceptan una versión mayor, mayor.menor o exacta
mayor.menor.parche, con un prefijo `v` opcional. Los selectores parciales eligen
la versión coincidente más alta. `node` selecciona la versión más reciente,
`lts/*` la LTS más reciente y `lts/<codename>` (por ejemplo `lts/iron`, sin
distinguir mayúsculas) la versión más reciente de esa línea LTS. Entrecomilla
`'lts/*'` en zsh. La instalación se resuelve con el índice de versiones de Node
del proyecto original; `node use`, `exec` y `which` se resuelven solo con las
versiones instaladas completas, y comparan `lts/<codename>` con el nombre en
clave registrado al instalar. No se descarga ningún runtime al ejecutar un
comando.

`yerd install tool node [<SELECTOR>]` muestra su progreso como las demás
instalaciones de herramientas (con `--json` se bloquea e imprime el resultado).
Una instalación con versión conserva la predeterminada global existente. La
primera instalación pasa a ser la predeterminada si no hay ninguna.
`yerd install tool node` instala la LTS más reciente y conserva las versiones
instaladas antes; solo pasa a ser la predeterminada cuando no hay ninguna, así
que se mantiene la predeterminada existente. Las versiones anteriores a la mayor
9 no se pueden instalar, incluida `yerd install tool node 8`. En la app de
escritorio, la [página de Node](../../guide/node) permite explorar, instalar,
actualizar y desinstalar versiones individuales.

`yerd exec node`, `npm` y `npx` seleccionan el `.nvmrc` o `.node-version` del
proyecto más cercano, luego una preferencia de sitio guardada y luego la
predeterminada global. Consulta [Resolución de Node](./exec#node-resolution). Los
comandos `node`, `npm` y `npx` a secas en el `PATH` de Yerd siguen usando la
predeterminada global. `yerd tools` muestra la versión de esa predeterminada; la
página de Node de la app de escritorio la marca con una estrella.

`yerd uninstall tool node` elimina todas las versiones de Node gestionadas y sus
comandos, y borra la predeterminada global y todas las preferencias de sitio
guardadas. Las instalaciones existentes en `{data}/tools/node` siguen siendo
utilizables sin migración. Las nuevas versiones se guardan en
`{data}/tools/node-versions/<version>`.

## Adminer {#adminer}

`yerd install tool adminer` descarga la última versión de Adminer (verificada con
su `digest` de GitHub), que después Yerd sirve en `adminer.test`, solo desde este
equipo, con tu versión de PHP predeterminada. Consulta la
[guía de herramientas](../../guide/tooling#adminer).

| Comando | Descripción |
| --- | --- |
| `yerd adminer open <SERVICE> [<DATABASE>]` | Abre Adminer en tu navegador con la sesión iniciada en un servicio SQL en ejecución (`mysql`, `mariadb` o `postgres`) como su superusuario sin contraseña, en `<DATABASE>` o en el resumen del servidor. Muestra la URL de inicio de sesión de un solo uso, válida durante 30 segundos; si no se puede abrir el navegador, abre esa URL tú mismo. |
| `yerd adminer domain` | Muestra el dominio en el que responde Adminer y el sitio o proxy que lo usa, si lo hay (un sitio o un proxy siempre tiene prioridad). |
| `yerd adminer domain <DOMAIN>` | Mueve Adminer a otro dominio bajo tu TLD, p. ej. `db.test`. Se rechazan los comodines y los dominios que ya usa un sitio o un proxy. `adminer.test` restaura el predeterminado. |

```sh
yerd adminer open mysql app     # sign in to MySQL and open the app database
yerd adminer open postgres      # the PostgreSQL server overview
yerd adminer domain db.test     # serve Adminer on db.test instead
yerd adminer domain             # show the current domain
```

`open` falla con un mensaje claro cuando Adminer no está instalado, cuando un sitio
o un proxy usa su dominio, cuando tu versión de PHP predeterminada no está
instalada, cuando el proxy web de Yerd no está en ejecución o los nombres `.test`
no se resuelven, o cuando el servicio no es un motor SQL en ejecución. Con
`--json`, `open` muestra la respuesta `adminer_url` sin abrir el navegador, ya
que el enlace de inicio de sesión solo funciona una vez, y `domain` muestra
`{"domain": …, "conflict": …}`.

## Configuración del PATH {#path-setup}

Los comandos de las herramientas están en el directorio `{data}/bin` de Yerd.
Gestiona la entrada del `PATH` de tu shell para él con `yerd path`:

| Comando | Descripción |
| --- | --- |
| `yerd path install` | Añade `{data}/bin` al archivo de arranque de tu shell (idempotente; cubre zsh, bash y fish). |
| `yerd path uninstall` | Quita el bloque `PATH` de Yerd del archivo de arranque de tu shell. |
| `yerd path print` | Imprime el fragmento de shell sin modificar ningún archivo (para `eval` o uso manual). |

```sh
yerd path install     # then open a new terminal
```

## Códigos de salida {#exit-codes}

Estos comandos siguen los [códigos de salida](./#exit-codes) estándar de la CLI:
`0` si todo va bien, `1` ante un error del demonio (p. ej. un id de herramienta
desconocido, una descarga fallida o una suma de comprobación que no coincide) y
`69` si el demonio no es accesible.

## Consulta también {#see-also}

- [Guía de herramientas](../../guide/tooling): el modelo completo y dónde se guardan los archivos.
- [Referencia de PHP](./php): el modelo de versiones que siguen estas herramientas.
- [Referencia de servicios](./services): el mismo enfoque de instalar bajo demanda.
