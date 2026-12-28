# Herramientas {#tooling}

Yerd puede instalar las **herramientas de desarrollo** que suele necesitar un proyecto PHP/Laravel/WordPress
típico: [Composer](https://getcomposer.org), [Bun](https://bun.sh), [pnpm](https://pnpm.io), el **instalador de Laravel**,
**WP-CLI**, **cloudflared** (el conector de Cloudflare Tunnel que se usa para
[compartir](./sharing)), los agentes de túnel **ngrok** y **zrok**, **Go** y el
gestor de bases de datos **Adminer**, del mismo modo que instala [versiones de PHP](./php-versions):
binarios autónomos que se descargan bajo demanda (el instalador de Laravel y WP-CLI se
compilan mediante Composer) y se colocan en tu `PATH`. Sin gestor de paquetes del sistema, sin
instalación global, nada que desinstalar a mano. ¿Ya tienes una instalada
en otro sitio? Yerd [la detecta](#external-tools) y, para la mayoría de las herramientas, la usa
en su lugar.

Node.js tiene su propia página, con versiones en paralelo, una predeterminada global y
preferencias por sitio: consulta [Node.js](./node).

| Herramienta | `id` | Proporciona | Origen |
|---|---|---|---|
| Composer | `composer` | `composer` | getcomposer.org (phar) |
| Bun | `bun` | `bun`, `bunx` | github.com/oven-sh/bun |
| pnpm | `pnpm` | `pnpm`, `pnpx` | github.com/pnpm/pnpm |
| Instalador de Laravel | `laravel` | `laravel` | Composer (`laravel/installer`) |
| WP-CLI | `wp-cli` | `wp` | Composer (`wp-cli/wp-cli-bundle`) |
| cloudflared | `cloudflared` | `cloudflared` | github.com/cloudflare/cloudflared |
| ngrok | `ngrok` | `ngrok` | ngrok.com (archivo oficial de descargas) |
| zrok | `zrok` | `zrok2` | github.com/openziti/zrok |
| rustup | `rustup` | `rustup`, `cargo`, `rustc` | static.rust-lang.org (`rustup-init` oficial, se instala en `~/.cargo`) |
| Go | `go` | `go`, `gofmt` | go.dev (tarball oficial de la versión) |
| CLI de Laravel | `laravel-cli` | ninguno (no está en tu `PATH`) | github.com/laravel/cli-releases |
| Adminer | `adminer` | ninguno: una página web en `adminer.test` (consulta [Adminer](#adminer)) | github.com/vrana/adminer |

rustup proporciona el `cargo` con el que se compilan los sitios [Laravel Rust](./laravel-rust).
Go es lo que necesitan los sitios [Laravel Go](./laravel-go), en la versión 1.27 o posterior. El Go de Yerd va primero en el `PATH` del proceso `laravel-go`, por delante de cualquier otro Go que tengas.

::: tip ¿Por qué incluirlas?
Una máquina nueva que tenga Yerd no debería necesitar además Homebrew, `nvm` ni un Composer
global solo para ejecutar una app Laravel con un front-end en Vite. Yerd guarda estas herramientas
en su propio directorio de datos, aisladas de todo lo demás de tu sistema, y
las elimina limpiamente al desinstalar.
:::

## En la app de escritorio {#in-the-desktop-app}

Abre la página **Herramientas** desde la barra lateral. Encima de las herramientas hay una barra de herramientas, y las herramientas se agrupan en secciones:

<ThemedImage light="/images/tooling-light.webp" dark="/images/tooling-dark.webp" alt="La página Herramientas en la pestaña Instaladas: Composer (con una actualización a 2.9.1), el instalador de Laravel y WP-CLI en PHP, cloudflared, ngrok y zrok en Túneles para compartir, y Adminer (en adminer.test) en Herramientas generales, con un 1 en el elemento Herramientas de la barra lateral" />

- Las pestañas **Instaladas**, **Actualizaciones**, **Disponibles** y **Todas**
  muestran cuántas herramientas contiene cada una, con el número de
  **Actualizaciones** en ámbar. La página siempre se abre en **Instaladas**.
  **Filtrar herramientas** reduce los mosaicos por nombre.
- Las herramientas se reparten en cinco secciones, en este orden: **PHP**
  (Composer, el instalador de Laravel, la CLI de Laravel, WP-CLI),
  **JavaScript** (pnpm, Bun), **Lenguajes** (Rust, Go), **Túneles para
  compartir** (cloudflared, ngrok, zrok) y **Herramientas generales**
  (Adminer). Una sección sin nada que mostrar en la pestaña actual se oculta.
- Un mosaico instalado muestra la versión de la herramienta y los comandos que
  proporciona. Cuando Yerd sabe que existe una versión más nueva, el mosaico
  recibe un borde ámbar, la nueva versión aparece en ámbar junto a la actual y
  su botón **Actualizar** la instala. Si no, **Actualizar** espera desactivado
  en el menú **…** del mosaico, con el motivo debajo (por ejemplo *Al día*). El
  menú **…** también incluye **Desinstalar**, que quita la herramienta tras una
  confirmación; `cloudflared` no se puede desinstalar mientras haya un túnel en
  ejecución. `yerd install tool <id>` siempre descarga la última versión.
- **Rust** es rustup, que vive en `~/.cargo`. Su mosaico muestra la versión de
  tu `rustc` predeterminado. Cuando la comprobación de actualizaciones encuentra
  un Rust estable más reciente que tu `rustc` predeterminado, el mosaico se pone
  en ámbar y su botón **Actualizar** ejecuta
  `rustup update stable --no-self-update`; si no, **Actualizar** espera
  desactivado en el menú **…** como en cualquier otra herramienta. El menú no
  tiene **Desinstalar**: Yerd nunca actualiza rustup en sí y nunca lo
  desinstala.
- El mosaico de **Adminer** muestra su dominio como un enlace que lo abre en tu
  navegador, con **Cambiar** para moverlo (consulta [Adminer](#adminer)).
- **Instalar herramientas** cambia a la pestaña **Disponibles**, donde cada
  herramienta que no has instalado tiene un botón **Instalar** que descarga la
  última versión.
- Una herramienta que has instalado tú mismo muestra la indicación **Externo**,
  dónde se encontró en tu `PATH` (con un botón para mostrarla) e **Instalar la
  copia de Yerd**; consulta [Herramientas externas](#external-tools) más abajo.
- El instalador de Laravel y WP-CLI se compilan con Composer, así que hasta que esté instalado el
  Composer propio de Yerd su mosaico dice *Necesita Composer — instálalo primero*
  (lo que instala Composer) e **Instalar** sigue desactivado.
- Mientras una herramienta se instala, su mosaico muestra el progreso y **Ver
  registro**; si la instalación falla, el mosaico muestra el error con **Ver
  registro** y **Reintentar**. Cerrar el registro no detiene la instalación.

  <ThemedImage light="/images/tooling-install-log-light.webp" dark="/images/tooling-install-log-dark.webp" alt="El diálogo de registro Actualizando Composer, que muestra en directo los pasos de descarga, suma de comprobación e instalación, con Sigue aunque cierres esto" />

- Yerd comprueba cada 12 horas si tus herramientas instaladas tienen versiones
  nuevas. **Buscar actualizaciones** lo comprueba ahora, y **Actualizar todo**
  (visible cuando hay alguna actualización) actualiza esas herramientas una
  tras otra. Si no hay nada que actualizar, la pestaña **Actualizaciones** lo
  indica, muestra cuándo se comprobaron por última vez y ofrece el mismo botón.
- El elemento **Herramientas** de la barra lateral muestra cuántas herramientas
  instaladas tienen una actualización pendiente, y nada cuando todas están al
  día.

- Cada herramienta salvo la CLI de Laravel se coloca en tu `PATH` junto a PHP y
  la gestiona por completo Yerd, así que no choca con una instalación del sistema. La
  CLI de Laravel no tiene shim en el `PATH`: `laravel` en tu terminal es el instalador
  de Laravel, no esta CLI (consulta [CLI de Laravel](#laravel-cli)).

## Desde la línea de comandos {#from-the-command-line}

```sh
yerd tools                      # list the tools and their install status
yerd install tool bun
yerd install tool composer
yerd install tool laravel       # build the Laravel installer (needs Composer)
yerd install tool wp-cli        # build WP-CLI (needs Composer)
yerd install tool go            # go + gofmt
yerd install tool laravel-cli   # the official Laravel CLI, for New site
yerd install tool adminer       # the Adminer database manager, on adminer.test
yerd uninstall tool bun         # remove a tool and its PATH commands
```

`yerd install tool <id>` es idempotente: vuelve a ejecutarlo para actualizar a la última
versión. Consulta la [referencia de la CLI de herramientas](../reference/cli/tooling) para ver
los comandos exactos.

::: tip Actualizar WP-CLI
Como el `wp-cli` de Yerd es una instalación de Composer y no un phar, el
`wp cli update` propio de WP-CLI (su subcomando de autoactualización del phar) no es aplicable y dará
error: usa `yerd install tool wp-cli` (o **Actualizar** en la página Herramientas)
en su lugar, igual que no ejecutarías `composer self-update` en el Composer
gestionado por Yerd.
:::

::: tip Actualizar Rust
Haz clic en **Actualizar** en la fila de rustup, o ejecuta `yerd install tool rustup`, para poner
al día la cadena de herramientas estable de Rust. Si tu cadena de herramientas predeterminada está fijada o es una
nightly, cámbiala primero con `rustup default stable`; **Actualizar** aparece cuando tu cadena predeterminada
sigue stable y existe una versión estable más reciente.
:::

::: tip Actualizar ngrok
Actualiza ngrok con **Actualizar** en la página Herramientas o con `yerd install tool ngrok`,
no con `ngrok update`: la autoactualización de ngrok reescribe el binario gestionado por Yerd a
sus espaldas, así que Herramientas seguiría mostrando la versión antigua.
:::

::: tip Go
Yerd instala un solo Go, la última versión estable, y no define `GOPATH`,
`GOMODCACHE`, `GOTOOLCHAIN` ni `GOPROXY`. Los módulos y las cadenas de herramientas descargadas van
a `~/go` como siempre, y un proyecto cuyo `go.mod` pide un Go más nuevo hace que `go`
descargue esa cadena de herramientas por sí mismo. Actualiza el Go de Yerd con **Actualizar** en la página
Herramientas o con `yerd install tool go`, no reemplazando sus archivos. Los `go` y
`gofmt` de Yerd ignoran un `GOROOT` definido en tu shell, así que un `export GOROOT=...` antiguo de
otra instalación de Go no puede apuntarlos a la biblioteca estándar equivocada.
:::

## CLI de Laravel {#laravel-cli}

La **CLI de Laravel** (`laravel-cli`) es la herramienta de línea de comandos oficial de Laravel
que [Nuevo sitio](./sites#create-a-new-site) ejecuta para crear apps
[Laravel Rust](./laravel-rust) y [Laravel Go](./laravel-go). Yerd
la descarga en el primer uso, o cuando la instalas aquí, y la verifica con
el `digest` de la versión de GitHub y el `sha256.sum` de la versión antes de
instalarla. No se pone en tu `PATH`, así que `laravel` sigue siendo el
[instalador de Laravel](#from-the-command-line) (o tu propio `laravel` instalado con
Composer); su fila de Herramientas no muestra comandos y dice *No está en tu PATH*.
Laravel Go necesita la 0.5.0 o posterior: **Actualizar** en su fila, **Actualizar la CLI de Laravel**
en Nuevo sitio, o `yerd install tool laravel-cli` descarga la última versión.
Desinstalarla la elimina de la carpeta de datos de Yerd; la siguiente creación la descarga
de nuevo.

## Adminer {#adminer}

[Adminer](https://www.adminer.org) es un gestor de bases de datos web. Instálalo
con **Instalar** en su tarjeta de Herramientas o con `yerd install tool adminer`:
Yerd descarga la versión de un solo archivo desde GitHub y la comprueba con el
resumen `sha256` de la release. Después Yerd la sirve él mismo en
**`adminer.test`**, con tu [versión de PHP predeterminada](./php-versions) (que
debe estar instalada), sin sitio, carpeta ni comando en el `PATH` que gestionar.

- **Abrir una base de datos.** En [Servicios](./services#in-the-desktop-app), el
  menú de la fila de una base de datos tiene **Abrir en Adminer**, o ejecuta
  `yerd adminer open mysql app` (o `postgres`, `mariadb`; omite la base de datos
  para ver el resumen del servidor). Yerd abre tu navegador con la sesión ya
  iniciada, como el superusuario sin contraseña del servicio. El enlace es de un
  solo uso y vale durante 30 segundos.
- **Solo desde este equipo.** `adminer.test` solo responde a peticiones de
  loopback: un dispositivo que usa el [acceso LAN](../reference/cli/lan) o una URL
  [compartida](./sharing) recibe un `403`. Visitar `adminer.test` directamente
  muestra el formulario de inicio de sesión normal de Adminer, que rechaza las
  contraseñas vacías como siempre, así que usa **Abrir en Adminer** para los
  servicios de Yerd sin contraseña.
- **Tus sitios y proxies tienen prioridad.** Si un sitio o un proxy usa
  `adminer.test` (o un comodín que lo cubre), eso es lo que se abre, y la fila
  de Adminer en Herramientas te avisa. Mueve Adminer con **Cambiar** en su fila o
  con `yerd adminer domain db.test`; `yerd adminer domain` muestra el dominio
  actual. Volver a establecer `adminer.test` restaura el predeterminado.
- **Actualizaciones.** Yerd busca nuevas versiones de Adminer como con cualquier
  otra herramienta; actualízalo con **Actualizar** o `yerd install tool adminer`.
  Al desinstalarlo se elimina Adminer y se deja de servir su dominio.

## Herramientas externas {#external-tools}

No tienes por qué dejar que Yerd gestione la mayoría de estas herramientas. Si ya tienes
`composer`, `node`, `bun`, `pnpm`, el instalador `laravel`, `ngrok`, `zrok2` o
`go` disponibles en tu `PATH`
(mediante Homebrew, `nvm`/`fnm`, un `composer require` global, etc.), Yerd **la detecta**
y la trata como ya disponible:

- En la página **Herramientas**, la herramienta muestra una etiqueta **Externo** y la ubicación
  desde la que la ejecuta tu terminal: es tuya, no de Yerd. Aun así puedes
  pulsar **Instalar la copia de Yerd**, que va por delante de la tuya en tu `PATH` y
  que necesitarás si quieres que Yerd compile el instalador de Laravel o WP-CLI.
- El [asistente de sitios Laravel](./sites#create-a-new-laravel-site) y la creación de sitios
  aceptan Composer / Node / Bun / pnpm / Laravel externos como requisitos previos
  cumplidos, así que no se te pedirá instalar una segunda copia. Composer y el instalador de Laravel
  instalados externamente siguen ejecutándose con la **versión de PHP de Yerd
  que selecciones**, así que las versiones se mantienen coherentes.

Un par de cosas que conviene saber:

- **WP-CLI es la excepción: un `wp` externo no cuenta.** Yerd ejecuta WP-CLI
  lanzando directamente su propia compilación en lugar de llamar a `wp` en tu `PATH`,
  así que siempre necesita su propia copia y nunca marca como
  *Externo* una que hayas instalado tú. Tu `wp` sigue funcionando exactamente igual; el
  [asistente de sitios WordPress](./sites#create-a-new-wordpress-site) simplemente ofrecerá
  instalar el WP-CLI de Yerd como requisito previo.
- **Las herramientas gestionadas ganan.** Si una herramienta está instalada por Yerd y además en tu `PATH`, la
  gestionada por Yerd tiene prioridad (su shim de `{data}/bin` va antes en el `PATH`).
  Eso incluye `composer`, así que instalar la copia de Yerd cambia qué `composer`
  usan tus otros proyectos.
- **Compilar el instalador de Laravel o WP-CLI *gestionados* requiere el
  Composer propio de Yerd.** Un Composer externo sirve para *crear sitios*, pero no puede compilar
  las herramientas `laravel`/`wp-cli` gestionadas por Yerd, así que su **Instalar** sigue desactivado
  hasta que instales el Composer de Yerd. Para el instalador de Laravel puedes saltarte eso
  por completo y seguir usando tu copia externa; WP-CLI no tiene esa alternativa, según
  la excepción anterior.
- **Un Go externo solo cuenta a partir de la 1.27.** Yerd ejecuta tu `go version`
  para leerla. Un Go más antiguo no aparece como *Externo*: su tarjeta dice "Go 1.26.1
  instalado en …, necesita 1.27 o posterior" y ofrece **Instalar Go**, o puedes ejecutar
  `yerd install tool go`. El Go de Yerd va por delante del tuyo en tu `PATH`, así que el
  `go` de tu terminal pasa a ser el nuevo; el tuyo se queda donde está para que lo actualices o
  lo elimines tú. Esto también se aplica cuando tu `go env -w GOTOOLCHAIN`
  seleccionaría una cadena de herramientas más nueva: Yerd juzga el binario `go` en sí. `yerd tools`
  lo muestra como `not installed (found 1.26.1, needs 1.27+)`.
- **zrok se detecta como `zrok2`.** El binario oficial de zrok v2 es `zrok2`, y
  ese es el nombre que busca Yerd. La fórmula `zrok` de Homebrew lo instala como
  `zrok`, que no se detecta como Externo; instala la copia de Yerd para obtener `zrok2`.

::: tip Cómo funciona la detección
Como el demonio se ejecuta con un entorno mínimo, Yerd lee el `PATH` de tu shell
de inicio de sesión para encontrar las herramientas que ve tu terminal (Homebrew, `fnm`, el bin de un
Composer global, …). Solo busca **fuera** de su propio `{data}/bin`, así que un shim de Yerd nunca
se confunde con una instalación externa.
:::

## Cómo funciona {#how-it-works}

El modelo es el mismo que el de las [versiones de PHP](./php-versions) y los [servicios](./services):

- **Binarios autónomos.** Cada herramienta es una compilación reubicable: Bun, cloudflared, ngrok y zrok son binarios únicos, pnpm es un
  binario nativo con su `dist/` incluido, Go es el árbol oficial de la cadena de herramientas, y Composer es un phar que ejecuta
  el PHP gestionado por Yerd. No se compila nada y nada toca rutas del sistema.
- **Descargas verificadas.** Cada artefacto se comprueba con el
  `SHASUMS256.txt` del publicador (Bun), el `digest` de la versión de GitHub (pnpm, cloudflared, zrok),
  el SHA256 que figura en el archivo oficial de descargas de ngrok (ngrok), el sha256
  del feed de descargas de go.dev (Go) o
  `composer.phar.sha256sum` (Composer) antes de
  instalarse. Si falta la suma de comprobación, la instalación se rechaza.
- **Instaladas en el directorio de datos de Yerd.** Las herramientas viven en `{data}/tools/<id>/`
  (p. ej. `~/Library/Application Support/io.yerd.Yerd/tools` en macOS), junto a
  tus instalaciones de PHP, así que una actualización de PHP nunca las altera.
- **Expuestas en el `PATH`.** Sus comandos se enlazan simbólicamente en `{data}/bin`, el mismo
  directorio que contiene los shims `php`/`php<ver>`. Pon ese directorio en tu
  `PATH` una vez (ver más abajo) y `composer`, `node`, `npm`, `bun`, … simplemente funcionan.
- **Compatibles con proxy.** Cada comando se ejecuta a través de Yerd, que añade el
  [proxy de salida](./corporate-networks) cuando tu shell no nombra un proxy
  propio; eso incluye `ngrok`, `zrok2` y `go`. `cloudflared` es la excepción: Yerd lo descarga a través del
  proxy, pero su comando enlaza directamente al binario y los túneles se ejecutan sin
  ajustes de proxy.
- **Sin root.** Todo se ejecuta como tu usuario, sin elevación.

## Pon el directorio bin de Yerd en tu PATH {#put-yerd-s-bin-directory-on-your-path}

Los comandos de las herramientas viven en el directorio `{data}/bin` de Yerd. Instalar tu primera
herramienta desde la CLI **lo añade a tu shell automáticamente**, así que normalmente no hay
nada que hacer. Si instalaste mediante la app de escritorio, o quieres gestionar la entrada
tú mismo, ejecuta esto una vez:

```sh
yerd path install     # adds {data}/bin to your shell startup file
```

Después abre una terminal nueva (o haz `source` de tu archivo de shell). Luego:

```sh
which composer        # → …/io.yerd.Yerd/bin/composer
node --version
npm --version
bun --version
```

`yerd path install` escribe un bloque pequeño y protegido en el archivo de inicio de tu shell
(`.zshrc`, `config.fish`, o para Bash `.bashrc` más el archivo de inicio de sesión que Bash
lee realmente: `.bash_profile`, si no `.bash_login`, si no `.profile`, y crea
`.bash_profile` solo cuando no existe ninguno). `yerd path uninstall`
lo elimina; `yerd path print` muestra el fragmento sin tocar ningún archivo.

::: info Convivir con Herd, Homebrew o nvm
El directorio `bin` de Yerd se **antepone** al `PATH`, así que sus `node`/`composer` tienen
prioridad sobre otras copias de tu máquina. Si prefieres que ganen tus herramientas
existentes, pon sus directorios antes en tu archivo de shell. Nada de lo que Yerd
instala oculta nunca una herramienta que no le pediste gestionar.
:::

## Composer necesita PHP {#composer-needs-php}

Composer es un phar, así que se ejecuta con el PHP gestionado por Yerd: `composer` se resuelve a
tu [versión de PHP predeterminada](./php-versions). Instala antes al menos una versión de PHP
(`yerd install php 8.4`); si no, `composer` informa de que no hay PHP
disponible. Node, Bun y pnpm son independientes y no tienen esa dependencia.

El shim `composer` siempre usa la **predeterminada global**, incluso dentro de un sitio
fijado a otra versión. Para ejecutar Composer con la versión fijada de un sitio,
usa `yerd exec composer …`: ejecuta el mismo phar con el PHP de ese sitio. Consulta
[CLI consciente del sitio](./php-versions#site-aware-cli-yerd-exec-and-yerd-which). El
shim en sí no cambia.

::: tip ext-intl y compañía
Las compilaciones de PHP de Yerd incluyen el conjunto de extensiones **bulk**, con
`intl`, `sodium`, `mysqli` y más, así que los paquetes de Composer que las requieren
se instalan sin pasos adicionales. Consulta [Versiones de PHP](./php-versions) para ver la lista de
extensiones incluidas.
:::

## Dónde se guarda cada cosa {#where-things-live}

| Ruta | Contenido |
|---|---|
| `{data}/tools/composer/composer.phar` | El phar de Composer. |
| `{data}/tools/bun/bun-<os>-<arch>/bun` | El binario de Bun. |
| `{data}/tools/pnpm/pnpm-<os>-<arch>/pnpm` | El binario de pnpm (`pnpx` a su lado). |
| `{data}/tools/laravel/bin/laravel` | El instalador de Laravel (compilado mediante Composer). |
| `{data}/tools/wp-cli/vendor/wp-cli/wp-cli/php/boot-fs.php` | WP-CLI (compilado mediante Composer). |
| `{data}/tools/cloudflared/cloudflared` | El binario de cloudflared. |
| `{data}/tools/ngrok/ngrok` | El binario de ngrok. |
| `{data}/tools/zrok/zrok2` | El binario de zrok. |
| `{data}/tools/go/go/bin/{go,gofmt}` | La cadena de herramientas de Go. |
| `{data}/tools/laravel-cli/laravel` | La CLI de Laravel (sin shim en el `PATH`). |
| `{data}/tools/adminer/adminer.php` | La versión de Adminer. |
| `{data}/web-tools/adminer/` | El pequeño script de entrada y el plugin con los que Yerd sirve Adminer, reescritos en cada arranque. |
| `{data}/bin/{composer,bun,bunx,pnpm,pnpx,laravel,wp,cloudflared,ngrok,zrok2,go,gofmt}` | Los shims del `PATH` (los de Node están en la página de [Node.js](./node#where-things-live)). `cloudflared` enlaza directamente al binario gestionado. |
| `{data}/bin/{mysql,mysqldump,mariadb,mariadb-dump,psql,pg_dump,pg_dumpall,pg_restore,createdb,valkey-cli}` | Comandos cliente de los servicios, presentes mientras el motor está instalado. Consulta [Servicios y bases de datos](./services#client-commands-on-your-path). |

`{data}` es el directorio de datos por usuario de Yerd (`yerd status` y
`yerd path print` muestran la ruta exacta para tu plataforma).

## Ver también {#see-also}

- [Referencia de la CLI de herramientas](../reference/cli/tooling) - todos los comandos y opciones.
- [Node.js](./node) - versiones de Node, predeterminadas y preferencias por sitio.
- [Versiones de PHP](./php-versions) - el modelo de versiones que siguen estas herramientas.
- [Servicios y bases de datos](./services) - el mismo enfoque de instalación bajo demanda para
  bases de datos y cachés.
