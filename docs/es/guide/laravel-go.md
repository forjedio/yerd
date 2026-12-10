# Laravel Go {#laravel-go}

Las apps de Laravel Go (Laravel para Go) no son PHP: cada una ejecuta su propio
servidor HTTP. Igual que con las apps de [Laravel Rust](./laravel-rust), Yerd les da un
dominio `.test`, HTTPS, dominios adicionales, encabezados de respuesta, compartir y acceso por LAN.
Reenvía las peticiones del sitio a la app en un puerto local en lugar de a
PHP-FPM, e inicia la app por ti cuando abres el sitio.

## Crear un sitio Laravel Go nuevo {#create-a-new-laravel-go-site}

Yerd puede crear por ti una app Laravel Go nueva con la CLI oficial de Laravel
(`laravel new <name> --go`), preparar su base de datos, registrarla y servirla
al momento. No hay nada que ejecutar después: la primera visita compila e
inicia la app (consulta [Ejecutar la app](#running-the-app)).

### Qué necesitas {#what-you-need}

- **Go 1.27 o posterior.** Yerd comprueba el Go que usará la creación (primero el Go
  propio de Yerd, luego el primer `go` del `PATH` de tu shell de inicio de sesión, consulta
  [Go 1.27](#go-1-27)) antes de crear nada, y se detiene con un mensaje
  cuando falta Go, es demasiado antiguo o no se puede leer su versión. Haz clic en
  **Instalar Go** (o **Actualizar Go** si el Go de Yerd es antiguo) en Nuevo sitio, usa la
  fila de Go en [Herramientas](./tooling) o ejecuta `yerd install tool go`.
- **Node.** Yerd lo instala cuando falta.
- **La CLI de Laravel, 0.5.0 o posterior.** Yerd descarga la última versión en
  el primer uso. Cuando hay una más antigua instalada, Nuevo sitio muestra
  **Actualizar la CLI de Laravel**; `yerd install tool laravel-cli` hace lo mismo. No
  se añade a tu `PATH`, y un `laravel` instalado con Composer no se toca
  (consulta [Herramientas](./tooling#laravel-cli)).

### En la app de escritorio {#in-the-desktop-app}

1. En la página **Sitios**, haz clic en **Nuevo sitio** y elige el mosaico **Laravel**.
   Escribe el **Nombre del proyecto**: debe empezar por una letra y usar solo letras,
   dígitos y `-`. Luego elige **Go** en **Lenguaje**. No hay selector de
   PHP, ya que la app ejecuta su propio servidor. Elige la **Ubicación** y si se
   sirve por **HTTPS**, y luego **Siguiente: opciones**.

   <ThemedImage light="/images/create-laravel-go-1-light.webp" dark="/images/create-laravel-go-1-dark.webp" alt="El paso Proyecto del diálogo Nuevo sitio con el mosaico de Laravel seleccionado y Go elegido en Lenguaje, el nombre de proyecto orders, la ubicación ~/Sites y HTTPS activado, sin selector de versión de PHP" />

   Si Go falta o es demasiado antiguo, o la CLI de Laravel instalada es anterior a
   0.5.0, un paso **Herramientas que faltan** lista lo que necesita atención con un botón
   **Instalar Go**, **Actualizar Go** o **Actualizar la CLI de Laravel**
   (**Instalar lo que falta** los ejecuta todos).

2. **Opciones** solo pide la **Base de datos**. La franja **Lo que hará Yerd**
   muestra los comandos que ejecuta el trabajo. Haz clic en **Crear sitio**.

   <ThemedImage light="/images/create-laravel-go-2-light.webp" dark="/images/create-laravel-go-2-dark.webp" alt="El paso Opciones del nuevo sitio Laravel Go: la elección de Base de datos con SQLite seleccionada (PostgreSQL y MySQL al lado), y la franja Lo que hará Yerd con laravel new orders --go, go mod tidy y laravel migrate" />

3. La vista de progreso marca cada fase, con la última salida bajo la que está
   en curso. **Generando el proyecto** descarga la app inicial, ejecuta `npm install`
   y la compila. Puedes cerrar el diálogo: la creación sigue en segundo
   plano.

   <ThemedImage light="/images/create-laravel-go-3-light.webp" dark="/images/create-laravel-go-3-dark.webp" alt="El diálogo Nuevo sitio creando orders.test tras 25 segundos: Comprobaciones terminado, Generando el proyecto en curso con la salida de npm y de la descarga de módulos de Go en el registro de abajo, y Configurando, Migrando, Registrando en Yerd y Listo aún pendientes" />

4. Al terminar, el diálogo muestra la dirección del sitio con **Abrir en el editor**,
   **Finder** y **Abrir sitio**.

   <ThemedImage light="/images/create-laravel-go-4-light.webp" dark="/images/create-laravel-go-4-dark.webp" alt="El diálogo del nuevo sitio Laravel Go terminado: orders.test está listo en https://orders.test, Laravel Go con SQLite, tardó 48s, con Abrir en el editor, Finder y Abrir sitio" />

### Desde la CLI {#from-the-cli}

```sh
yerd laravel-go new shop
yerd laravel-go new storefront --path ~/Sites --database postgres --secure
```

La app se crea en el directorio actual salvo que `--path` indique otra
carpeta; `--database` elige la base de datos y `--secure` la sirve por HTTPS. El
comando sigue la salida del trabajo hasta que termina. Consulta
[`yerd laravel-go new`](../reference/cli/laravel-go#create-a-site).

### La base de datos {#the-database}

La **base de datos** es **SQLite** por defecto: un archivo en la carpeta `storage/`
del proyecto, sin nada que ejecutar. **PostgreSQL** y **MySQL** usan el servicio propio de Yerd,
que lo instala e inicia cuando hace falta, y crean una base de datos con el nombre del
sitio (los guiones pasan a ser guiones bajos). Yerd ajusta `DATABASE_URL` en `.env` para que coincida;
la app elige su controlador de base de datos a partir de esa URL, así que no hay
`DB_CONNECTION`. La app inicial viene preparada para PostgreSQL, así que para SQLite y
MySQL Yerd también cambia el controlador en `bootstrap/app.go` (el import y la entrada
`Drivers`, como describe la guía de instalación del framework) y ejecuta
`go mod tidy`. Después ejecuta `laravel migrate` para que la primera página funcione.

### Qué ocurre {#what-happens}

| Fase | Qué hace Yerd |
| --- | --- |
| Comprobaciones | Comprueba el nombre y la carpeta, comprueba Go, instala Node si hace falta y obtiene o comprueba la CLI de Laravel. Todavía no se crea nada. |
| Creando la base de datos | Solo PostgreSQL y MySQL: inicia el servicio y crea la base de datos. |
| Generando el proyecto | Ejecuta `laravel new <name> --go`: descarga la plantilla inicial, ejecuta `npm install`, la compila y genera `APP_KEY`. |
| Configurando | Ajusta `DATABASE_URL` y, para SQLite y MySQL, cambia el controlador en `bootstrap/app.go` y ejecuta `go mod tidy`. |
| Migrando | Ejecuta `laravel migrate`. |
| Registrando en Yerd | Sirve la carpeta como sitio. Se detecta como Laravel Go, recibe su puerto y el proceso `laravel-go`, y `APP_URL` se ajusta a su dirección. |

`go mod tidy` se ejecuta con el mismo Go que comprobaron las Comprobaciones, a través de los ajustes de
[proxy de salida](./corporate-networks) de Yerd; Yerd no fija `GOTOOLCHAIN` ni `GOFLAGS`.
Si un paso hasta la migración incluida falla o se cancela, Yerd elimina la
carpeta nueva y borra la base de datos que haya creado. Una vez terminada la migración,
cancelar llega tarde: Yerd registra el sitio igualmente y ajusta `APP_URL`. Yerd
se niega a crear en una carpeta que ya tiene archivos. Con la CLI,
Ctrl-C cancela la creación del mismo modo.

## Detección {#detection}

Una carpeta estacionada o enlazada es un sitio Laravel Go cuando el `go.mod` de su raíz requiere
`go.laravel.com`, o una versión mayor como `go.laravel.com/v2`, en un
`require` de una sola línea o en un bloque `require ( ... )`. Otro módulo bajo esa
ruta (como `go.laravel.com/inertia`), una línea `replace` o un espacio de trabajo
`go.work` no cuentan. Yerd etiqueta el sitio como
**Laravel Go** en la app de escritorio y `laravel-go` en la columna PHP de
`yerd sites`, y nunca lo sirve con PHP. Una carpeta nueva en un directorio estacionado
se detecta en cuanto aparece, y los cambios en `go.mod` se notan en el siguiente
escaneo.

En la app de escritorio, selecciona el sitio en la página **Sitios**. El inspector muestra
el framework como **Laravel Go** y oculta los ajustes exclusivos de PHP. Su tarjeta
**Laravel Go** muestra la dirección a la que reenvía Yerd, el interruptor **Ejecutar con Yerd**,
un aviso cuando Go necesita atención (consulta [Go 1.27](#go-1-27)) y un
aviso cuando la app aún no confía en el proxy de Yerd (consulta
[Confiar en los encabezados de proxy de Yerd](#trusting-yerd-s-proxy-headers)).

## El puerto {#the-port}

Cada sitio Laravel Go recibe su propio puerto de loopback del mismo rango y con las mismas reglas
que los sitios Laravel Rust, `8100`-`8999`: un puerto libre que ningún otro ajuste ni sitio
de Yerd use. Yerd lo guarda en su configuración y lo conserva entre reinicios.
Cada petición a los dominios del sitio, por HTTP o HTTPS, se reenvía a
`127.0.0.1:<port>` con su encabezado `Host` intacto, añadiendo `X-Forwarded-For`,
`X-Forwarded-Host` y `X-Forwarded-Proto`, y dejando pasar las actualizaciones a
WebSocket.

```sh
yerd laravel-go status shop
```

## Ejecutar la app {#running-the-app}

### Yerd la ejecuta por ti {#yerd-runs-it-for-you}

Cuando Yerd detecta por primera vez un sitio Laravel Go, añade un
[proceso del sitio](./site-processes) llamado `laravel-go` que ejecuta

```sh
[ -d node_modules ] || npm install && SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev
```

en la carpeta del sitio con la primera petición. El `npm install` se ejecuta una vez, cuando
falta `node_modules`. El `npm run dev` de la app inicia air, que compila y
ejecuta el servidor Go y lo recompila cuando guardas un archivo `.go`, `go.mod`,
`go.sum` o `.env`, junto con Vite.

Yerd muestra la página de carga mientras la app se compila e inicia. Un primer `go build`
descarga los módulos de la app, así que el proceso `laravel-go` tiene hasta 20 minutos
para empezar a escuchar en su puerto. Abre **Show output** en la página de carga para
seguirlo. Yerd mantiene la app en marcha mientras usas el sitio y la detiene tras
30 minutos de inactividad (o el tiempo de inactividad global cuando es mayor). Un tiempo de
inactividad por sitio en la tarjeta **Procesos** del sitio tiene prioridad sobre ambos.

Para ejecutar la app tú mismo, desactívalo:

```sh
yerd laravel-go off shop
```

o desactiva **Ejecutar con Yerd** en la tarjeta **Laravel Go** del sitio. Yerd
recuerda la elección en los nuevos escaneos y reinicios. `yerd laravel-go on shop`
lo vuelve a activar.

### Ejecutarla tú mismo {#run-it-yourself}

Mientras Yerd no la ejecuta, `yerd laravel-go status` y la app de escritorio muestran
el comando que debes ejecutar en la carpeta del sitio, con el puerto del sitio ya incluido:

```sh
SERVER_HOST=127.0.0.1 SERVER_PORT=8101 npm run dev
```

### El worker de colas de la plantilla {#the-skeleton-s-queue-worker}

El `npm run dev` de la plantilla de app nueva también inicia un worker de colas, bajo
`concurrently --kill-others`. El `.env` de la plantilla apunta a PostgreSQL, así que
sin una base de datos accesible el worker puede terminar y arrastrar consigo al
servidor. Apunta `.env` a una base de datos que esté en marcha (por ejemplo, uno de los
[servicios](./services) de Yerd), o quita `dev:queue` del script `dev` en
`package.json`.

### Registros {#logs}

```sh
yerd processes logs shop laravel-go
```

o **Registros** en la fila `laravel-go` de la tarjeta **Procesos** del sitio.

## Go 1.27 {#go-1-27}

Laravel Go necesita Go 1.27 o posterior. El proceso `laravel-go` ejecuta el primer `go`
de su `PATH`:

1. El Go propio de Yerd, cuando lo has instalado desde [Herramientas](./tooling) o con
   `yerd install tool go`. Va primero.
2. Si no, el primer `go` del `PATH` de tu shell de inicio de sesión.

Justo antes de iniciar el proceso, Yerd ejecuta `go version` con ese mismo `go` en
la carpeta del sitio con `GOTOOLCHAIN=local`, de modo que un gestor de versiones (asdf, mise,
goenv) elige el Go que fija tu proyecto, igual que hará para el servidor, y no se
descarga ninguna cadena de herramientas. Yerd detiene el arranque cuando Go falta o es demasiado antiguo. La página de carga
muestra entonces el motivo, con la solución, y lo mismo hacen la tarjeta **Procesos**, la tarjeta
**Laravel Go** y `yerd laravel-go status`:

| Qué encontró Yerd | Mensaje |
| --- | --- |
| Ningún Go | "Go no está instalado. Laravel Go necesita Go 1.27 o posterior: ejecuta `yerd install tool go` o haz clic en Instalar en la tarjeta de Go en Herramientas de Yerd." |
| Tu Go es más antiguo | "Go 1.26.1 está instalado en /usr/local/go/bin/go, pero se necesita 1.27 o posterior. Ejecuta `yerd install tool go` o haz clic en Instalar Go en la tarjeta de Go en Herramientas de Yerd; el Go de Yerd va antes que él en el PATH." |
| El Go de Yerd es más antiguo | "El Go 1.26.1 de Yerd es anterior a 1.27, la versión que necesita Laravel Go. Ejecuta `yerd install tool go` para actualizarlo (o usa Actualizar en la fila de Go en Herramientas de Yerd cuando muestre una actualización)." |

Instalar el Go de Yerd no toca el tuyo: solo va por delante de él en los
procesos que ejecuta Yerd. Tras un fallo, la siguiente petición vuelve a intentarlo una vez
transcurrido el tiempo de espera tras fallo.

A veces Yerd no puede saberlo. Cuando no puede leer el `PATH` de tu shell de inicio de sesión, o un
`go` no informa de su versión, la tarjeta y `yerd laravel-go status` lo indican,
pero el proceso arranca igualmente. Si después falla, su salida en la página de carga
explica el motivo, y `yerd install tool go` te da un Go que siempre va primero.

La tarjeta **Laravel Go** comprueba Go cuando seleccionas el sitio. Después de instalar Go,
vuelve a seleccionar el sitio para actualizarla.

### GOTOOLCHAIN {#gotoolchain}

Yerd no toca `GOTOOLCHAIN`: el proceso hereda el tuyo, así que un Go 1.27 o
posterior todavía puede descargar una cadena de herramientas más nueva que pida el `go.mod` de un proyecto.
La comprobación de versión, en cambio, solo mira el Go instalado
(`GOTOOLCHAIN=local`), y un Go más antiguo se detiene aunque hubiera podido
cambiar por sí mismo a una cadena de herramientas más nueva. Que pueda o no depende de cómo se
empaquetó (algunos paquetes de Linux fijan `GOTOOLCHAIN=local`), del acceso a la red y
de la base de datos de sumas de comprobación, y no se puede comprobar de forma segura sin ejecutar `go` en
tu proyecto. Instala el Go de Yerd para ir sobre seguro.

## Confiar en los encabezados de proxy de Yerd {#trusting-yerd-s-proxy-headers}

Una app Laravel Go ignora los encabezados `X-Forwarded-*` de proxies que no tiene en su lista,
y no hay ninguna variable de entorno para cambiarlo. Sin ellos, genera enlaces
`http://` en un sitio HTTPS. El host ya es correcto, porque Yerd conserva
el encabezado `Host` original.

Cuando `bootstrap/app.go` no tiene ninguna línea `m.Proxies`, `yerd laravel-go status` y
la app de escritorio muestran un aviso con la línea que debes añadir dentro de la función
`Middleware`:

```go
Middleware: func(m *laravel.Middleware, cfg *config.Config) {
	m.Proxies = []string{"127.0.0.1", "::1"}
	// ...
},
```

Yerd nunca edita tu código fuente.

## APP_URL {#app-url}

Cuando el `.env` del sitio tiene una línea `APP_URL=` activa, Yerd la mantiene al día con
la dirección del sitio: que Yerd detecte el sitio por primera vez, activar o desactivar HTTPS,
cambiar el dominio principal o activar **Ejecutar con Yerd** la reescribe a
`https://shop.test` (o al esquema y dominio actuales). Un `APP_URL` comentado o
ausente no se toca.

## Conviene saber {#good-to-know}

- Renombrar el proceso `laravel-go` lo convierte en un proceso normal: pierde
  el margen de 20 minutos para arrancar y la comprobación de Go, y `yerd laravel-go on`
  se niega mientras ese proceso espere en el puerto del sitio.
- Las reglas de enrutamiento (`yerd route add`) se rechazan en un sitio Laravel Go: su propio
  servidor hace todo el enrutamiento.
- El proceso `laravel-go` nunca se escribe en una exportación del
  [archivo de proyecto](./project-file).
- Los ajustes de PHP, Xdebug e Insights no se aplican a los sitios Laravel Go.

## Consulta también {#see-also}

- [`yerd laravel-go`](../reference/cli/laravel-go) - la referencia del comando.
- [Laravel Rust](./laravel-rust) - el mismo modelo de servicio para las apps Laravel Rust.
- [Procesos del sitio](./site-processes) - cómo se inician, esperan y detienen los procesos bajo demanda.
- [Herramientas](./tooling) - instalar el Go de Yerd.
- [Referencia de configuración](../reference/configuration#laravel-go) - la tabla `[laravel_go]`.
