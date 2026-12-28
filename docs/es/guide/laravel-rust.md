# Laravel Rust {#laravel-rust}

Las apps de Laravel Rust no son PHP: cada una
ejecuta su propio servidor HTTP. Aun así, Yerd les da un dominio `.test`, HTTPS,
dominios adicionales, encabezados de respuesta, compartir y acceso por LAN. Reenvía
las peticiones del sitio a la app en un puerto local en lugar de a PHP-FPM, y puede
iniciar la app por ti cuando abres el sitio.

## Crear un sitio Laravel Rust nuevo {#create-a-new-laravel-rust-site}

Yerd puede crear por ti una app Laravel Rust nueva con la CLI oficial de Laravel
(`laravel new <name> --rust`), preparar su base de datos, registrarla y servirla
al momento. No hay nada que ejecutar después: la primera visita compila e
inicia la app (consulta [Ejecutar la app](#running-the-app)).

### Qué necesitas {#what-you-need}

- **Rust 1.99 o posterior, mediante rustup.** Yerd lo comprueba antes de crear
  nada y se detiene con un mensaje cuando falta Rust, es demasiado antiguo o rustup
  no tiene una cadena de herramientas utilizable. Instálalo o actualízalo desde la fila de rustup en
  [Herramientas](./tooling), o ejecuta `yerd install tool rustup`, que ejecuta
  `rustup update stable` cuando rustup ya está instalado. Si tu cadena de herramientas predeterminada
  está fijada o es una nightly, ejecuta primero `rustup default stable`. Yerd usa el propio `rustc` de rustup en `~/.cargo/bin`, incluso
  cuando un Rust de Homebrew o de la distribución aparece antes en tu `PATH`.
- **Una cadena de herramientas de C** para compilar la app: en macOS las Xcode Command Line Tools
  (`xcode-select --install`), en Linux un enlazador de C (`cc`, por ejemplo de
  `build-essential`) además de `curl` y `tar`.
- **Node.** Yerd lo instala cuando falta.
- **La CLI de Laravel.** Yerd la descarga en su propia carpeta de datos en el primer uso.
  No se añade a tu `PATH`, y un `laravel` instalado con Composer no se toca.

### En la app de escritorio {#in-the-desktop-app}

1. En la página **Sitios**, haz clic en **Nuevo sitio** y elige el mosaico **Laravel**.
   Escribe el **Nombre del proyecto**: debe empezar por una letra y usar solo letras,
   dígitos y `-`. Luego elige **Rust** en **Lenguaje**. No hay selector de
   PHP, ya que la app ejecuta su propio servidor. Elige la **Ubicación** y si se sirve por **HTTPS**, y luego
   **Siguiente: opciones**.

   <ThemedImage light="/images/create-laravel-rust-1-light.webp" dark="/images/create-laravel-rust-1-dark.webp" alt="El paso Proyecto del diálogo Nuevo sitio con el mosaico de Laravel seleccionado y Rust elegido en Lenguaje, el nombre de proyecto orders, la ubicación ~/Sites y HTTPS activado, sin selector de versión de PHP" />

   Si falta rustup, un paso **Herramientas que faltan** ofrece instalarlo primero.
   Cuando rustup está pero Rust es anterior a 1.99, la fila indica qué versión
   tienes y ofrece **Actualizar Rust**, que ejecuta `rustup update stable`
   (**Instalar lo que falta** hace lo mismo). El equivalente en la CLI es
   `yerd install tool rustup`. Si tu cadena de herramientas predeterminada está fijada o es una nightly,
   actualizar stable no la cambia: la fila te indica entonces que ejecutes
   `rustup default stable`.

2. **Opciones** solo pide la **Base de datos**. La franja **Lo que hará Yerd**
   muestra los comandos que ejecuta el trabajo. Haz clic en **Crear sitio**.

   <ThemedImage light="/images/create-laravel-rust-2-light.webp" dark="/images/create-laravel-rust-2-dark.webp" alt="El paso Opciones del nuevo sitio Laravel Rust: la elección de Base de datos con SQLite seleccionada (PostgreSQL y MySQL al lado), y la franja Lo que hará Yerd con laravel new orders --rust y laravel migrate" />

3. La vista de progreso marca cada fase, con la última salida bajo la que está
   en curso. **Generando el proyecto** descarga la app inicial, ejecuta `npm install`
   y la compila, así que la primera creación puede tardar varios minutos. Puedes cerrar
   el diálogo: la creación sigue en segundo plano.

   <ThemedImage light="/images/create-laravel-rust-3-light.webp" dark="/images/create-laravel-rust-3-dark.webp" alt="El diálogo Nuevo sitio creando orders.test tras 1 minuto y 35 segundos: Comprobaciones terminado, Generando el proyecto en curso con la salida de cargo build en el registro de abajo, y Configurando, Migrando, Registrando en Yerd y Listo aún pendientes" />

4. Al terminar, el diálogo muestra la dirección del sitio con **Abrir en el editor**,
   **Finder** y **Abrir sitio**.

   <ThemedImage light="/images/create-laravel-rust-4-light.webp" dark="/images/create-laravel-rust-4-dark.webp" alt="El diálogo del nuevo sitio Laravel Rust terminado: orders.test está listo en https://orders.test, Laravel Rust con SQLite, tardó 4m 12s, con Abrir en el editor, Finder y Abrir sitio" />

### Desde la CLI {#from-the-cli}

```sh
yerd laravel-rust new orders
yerd laravel-rust new storefront --path ~/Sites --database postgres --secure
```

La app se crea en el directorio actual salvo que `--path` indique otra
carpeta; `--database` elige la base de datos y `--secure` la sirve por HTTPS. El
comando sigue la salida del trabajo hasta que termina. Consulta
[`yerd laravel-rust new`](../reference/cli/laravel-rust#create-a-site).

### La base de datos {#the-database}

La **base de datos** es **SQLite** por defecto: un archivo dentro del proyecto, sin nada
que ejecutar. **PostgreSQL** y **MySQL** usan el servicio propio de Yerd, que lo instala e
inicia cuando hace falta, y crean una base de datos con el nombre del sitio (los guiones
pasan a ser guiones bajos). Yerd cambia la feature de Cargo `laravel-rust` de la app y
las líneas `DB_CONNECTION` y `DATABASE_URL` de `.env` para que coincidan, y luego ejecuta
`laravel migrate` para que la primera página funcione.

### Qué ocurre {#what-happens}

| Fase | Qué hace Yerd |
| --- | --- |
| Comprobaciones | Comprueba el nombre y la carpeta, comprueba Rust, instala Node si hace falta y obtiene la CLI de Laravel. Todavía no se crea nada. |
| Creando la base de datos | Solo PostgreSQL y MySQL: inicia el servicio y crea la base de datos. |
| Generando el proyecto | Ejecuta `laravel new <name> --rust`: descarga la plantilla inicial, ejecuta `npm install`, la compila y genera `APP_KEY`. |
| Configurando | Cambia la feature de Cargo y `.env` a la base de datos elegida. |
| Migrando | Ejecuta `laravel migrate`. |
| Registrando en Yerd | Sirve la carpeta como sitio. Se detecta como Laravel Rust, recibe su puerto y el proceso `laravel-rust`, y `APP_URL` se ajusta a su dirección. |

La compilación y la migración tienen hasta una hora, para las primeras compilaciones lentas. Si un paso
hasta la migración incluida falla o se cancela, Yerd elimina la carpeta nueva
y borra la base de datos que haya creado. Una vez terminada la migración, cancelar llega
tarde: Yerd registra el sitio igualmente y ajusta `APP_URL`, y conserva la carpeta y la
base de datos. Yerd se niega a crear en una carpeta que ya tiene
archivos. Una carpeta vacía existente se reemplaza: se elimina antes de que la
CLI de Laravel la vuelva a crear, y no se restaura si la creación falla. La CLI de
Laravel puede dejar una pequeña caché de comprobación de actualizaciones en `~/.laravel/`.

Con la CLI, Ctrl-C cancela la creación del mismo modo: antes de que termine la migración,
Yerd detiene la compilación, elimina la carpeta nueva y borra la base de datos que haya
creado; después, la creación termina con normalidad. Pulsa Ctrl-C otra vez para dejar
de esperar.

## Detección {#detection}

Una carpeta estacionada o enlazada es un sitio Laravel Rust cuando su `Cargo.toml` incluye
`laravel-rust` en `[dependencies]`. Yerd etiqueta el sitio como **Laravel Rust** en
la app de escritorio y `laravel-rust` en la columna PHP de `yerd sites`, y nunca
lo sirve con PHP. Una carpeta nueva en un directorio estacionado se detecta en cuanto
aparece; un sitio enlazado, o un sitio estacionado que Yerd ya conoce, se vuelve a detectar en el
siguiente cambio de sitio, nuevo escaneo o reinicio del demonio.

Una dependencia renombrada (`framework = { package = "laravel-rust", ... }`) también
cuenta. Una dependencia declarada solo mediante `[workspace.dependencies]` no se
detecta.

En la app de escritorio, selecciona el sitio en la página **Sitios**. El inspector muestra el
framework como **Laravel Rust** y oculta los ajustes exclusivos de PHP. Su tarjeta **Laravel Rust**
muestra la dirección a la que reenvía Yerd, el interruptor **Ejecutar con Yerd** y un
aviso cuando la app aún no confía en el proxy de Yerd (consulta
[Confiar en los encabezados de proxy de Yerd](#trusting-yerd-s-proxy-headers)).

<ThemedImage light="/images/laravel-rust-site-light.webp" dark="/images/laravel-rust-site-dark.webp" alt="La página Sitios con storefront.test seleccionado: la lista lo etiqueta como Laravel Rust sin versión de PHP, y el inspector muestra el framework 'Laravel Rust, servido por su propio servidor' y luego una tarjeta Laravel Rust con la dirección 127.0.0.1:8100, el interruptor Ejecutar con Yerd activado y un aviso 'Proxy sin marcar como de confianza' con la línea trust_proxies para copiar" />

## El puerto {#the-port}

Cada sitio Laravel Rust recibe su propio puerto de loopback del rango `8100`-`8999`.
Yerd elige un puerto libre que ningún otro ajuste de Yerd (servicios, correo,
web, DNS o puertos de configuración de LAN, o el destino de un proxy local) use, lo guarda en su configuración y lo conserva: el
sitio recibe el mismo puerto tras un reinicio. Cada petición a los dominios del sitio,
por HTTP o HTTPS, se reenvía a `127.0.0.1:<port>` (o a `[::1]:<port>` cuando
la app solo escucha en IPv6) con su encabezado `Host`
intacto, añadiendo `X-Forwarded-For`, `X-Forwarded-Host` y `X-Forwarded-Proto`, y
dejando pasar las actualizaciones a WebSocket.

Consulta el puerto con:

```sh
yerd laravel-rust status my-app
```

## Ejecutar la app {#running-the-app}

### Yerd la ejecuta por ti {#yerd-runs-it-for-you}

No hay nada que configurar. Cuando Yerd detecta por primera vez un sitio Laravel Rust, añade un
[proceso del sitio](./site-processes) llamado `laravel-rust` que ejecuta

```sh
[ -d node_modules ] || npm install && SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev
```

en la carpeta del sitio con la primera petición, de modo que un clon recién hecho ejecuta su `npm install`
una vez y uno ya instalado arranca al momento. Yerd muestra la página de carga mientras
la app se compila e inicia, la mantiene en marcha mientras usas el sitio y la detiene
tras 30 minutos de inactividad (o el tiempo de inactividad global cuando es mayor), ya que un
reinicio en frío puede suponer un `cargo build` lento. Un tiempo de inactividad por sitio fijado en la
tarjeta **Procesos** del sitio tiene prioridad sobre ambos.

Para ejecutar la app tú mismo, desactívalo:

```sh
yerd laravel-rust off my-app
```

o desactiva **Ejecutar con Yerd** en la tarjeta **Laravel Rust** del sitio en la app de
escritorio. Yerd recuerda la elección: el proceso no se vuelve a añadir en un nuevo escaneo o
reinicio. Quitar el sitio (desenlazarlo o desestacionar su carpeta) lo olvida, así que
al volver a añadir el sitio el servidor se activa de nuevo. `yerd laravel-rust on my-app`
lo vuelve a activar.

### Ejecutarla tú mismo {#run-it-yourself}

Mientras Yerd no la ejecuta, `yerd laravel-rust status` y la app de escritorio muestran
el comando que debes ejecutar en la carpeta del sitio, con el puerto del sitio ya incluido:

```sh
SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev
```

## La primera compilación y las recompilaciones {#the-first-build-and-rebuilds}

Un `cargo build` en frío puede tardar varios minutos, así que el proceso gestionado `laravel-rust`
tiene hasta 20 minutos para empezar a escuchar en su puerto, en lugar del
minuto habitual. Abre **Show output** en la página de carga para seguir la compilación mientras
ocurre. Mientras la app se compila, o se reinicia después de guardar un archivo,
nada escucha en el puerto. En ese intervalo, Yerd muestra a un
navegador la página de carga, que se actualiza sola, y a cualquier otro cliente un `503` con `Retry-After`, en lugar de
un error, y pasa a tu página en cuanto la app vuelve.

<ThemedImage light="/images/laravel-rust-loading-light.png" dark="/images/laravel-rust-loading-dark.png" alt="La página de carga de storefront.test: 'Starting processes 1:05', con Show output desplegado en un panel con la salida de la ejecución actual: el cargo build del servidor compilando crates, etiquetado [server], y las líneas de listo del servidor de desarrollo de Vite, etiquetadas [vite]" />

El panel de salida sigue la línea más reciente a medida que llega, salvo que te desplaces hacia arriba para
leer algo. Solo aparece en peticiones desde esta máquina: un teléfono de tu LAN
o un visitante de un enlace compartido ve la página de carga sin él.

La página de carga también aparece cuando ejecutas la app tú mismo y no está
en marcha. Si nunca desaparece, revisa la salida de la compilación:

```sh
yerd processes logs my-app laravel-rust
```

o **Registros** en la fila `laravel-rust` de la tarjeta **Procesos** del sitio.

## cargo y node {#cargo-and-node}

El proceso se ejecuta a través de tu shell de inicio de sesión, como todo proceso del sitio. Los
`node` y `npm` gestionados por Yerd van primero en el `PATH`, luego `~/.cargo/bin` (donde rustup
instala `cargo`) cuando existe, y después el `PATH` de tu sesión. Así la app se compila con
la cadena de herramientas de rustup, la misma que Yerd comprueba al crear una app, incluso cuando un
Rust de Homebrew o de la distribución aparece antes en el `PATH` de tu sesión. Los demás procesos del sitio
mantienen `~/.cargo/bin` al final. Puedes instalar rustup desde la página
[Herramientas](./tooling) de la app de escritorio.

## Confiar en los encabezados de proxy de Yerd {#trusting-yerd-s-proxy-headers}

La app solo cree los encabezados `X-Forwarded-*` cuando se le indica que confíe en el
proxy. Sin eso, genera enlaces `http://` en un sitio HTTPS. Cuando
`src/app.rs` no tiene ninguna llamada a `trust_proxies`, `yerd laravel-rust status` y la
app de escritorio muestran un aviso con la línea que debes añadir a la configuración de tu middleware:

```rust
middleware.trust_proxies(["127.0.0.1", "::1"]);
```

Yerd nunca edita tu código fuente.

## APP_URL {#app-url}

Cuando el `.env` del sitio tiene una línea `APP_URL=` activa, Yerd la mantiene al día con
la dirección del sitio: que Yerd detecte el sitio por primera vez, activar o desactivar HTTPS,
cambiar el dominio principal o activar **Ejecutar con Yerd** la reescribe a
`https://my-app.test` (o al esquema y dominio actuales). Un `APP_URL` comentado o ausente no se toca.

## Conviene saber {#good-to-know}

- Renombrar el proceso `laravel-rust` con `yerd processes edit` lo convierte en un
  proceso normal: pierde el margen de 20 minutos para arrancar y el interruptor aparece
  desactivado. `yerd laravel-rust on` se niega entonces mientras ese proceso espere en el
  puerto del sitio; elimínalo o vuelve a llamarlo `laravel-rust`.
- Un proceso al que tú mismo llamaste `laravel-rust` se reemplaza con `on` y se elimina con
  `off`. Solo el comando exacto que escribe Yerd recibe el margen de 20 minutos para arrancar.
- Las reglas de enrutamiento (`yerd route add`) se rechazan en un sitio Laravel Rust: su propio servidor
  hace todo el enrutamiento.
- El proceso `laravel-rust` nunca se escribe en una exportación del [archivo de proyecto](./project-file),
  porque su comando contiene el puerto de esta máquina.
- Los ajustes de PHP, Xdebug e Insights no se aplican a los sitios Laravel Rust.

## Consulta también {#see-also}

- [`yerd laravel-rust`](../reference/cli/laravel-rust) - la referencia del comando.
- [Crear un sitio nuevo](./sites#create-a-new-site) - el diálogo Nuevo sitio.
- [Procesos del sitio](./site-processes) - cómo se inician, esperan y detienen los procesos bajo demanda.
- [Referencia de configuración](../reference/configuration#laravel-rust) - la tabla `[laravel_rust]`.
