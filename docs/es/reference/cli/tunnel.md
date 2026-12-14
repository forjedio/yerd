# Túnel {#tunnel}

Los comandos `yerd tunnel` publican un sitio local en internet a través de un
proveedor de túneles:
[Cloudflare Tunnel](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/)
(`cloudflared`), ngrok o zrok. La conexión es solo saliente: sin puertos
entrantes y sin `sudo`. La [guía de compartir sitios](../../guide/sharing) cubre
el modelo, los dos niveles de Cloudflare (túneles rápidos y túneles con nombre) y
los demás proveedores; esta página es la referencia de comandos.

::: info Cada proveedor necesita su binario
Un enlace compartido necesita el agente de su proveedor: `cloudflared` (2023.3.0
o posterior), `ngrok` o `zrok2`. Yerd usa uno que ya esté en tu `PATH`, o
`yerd install tool cloudflared|ngrok|zrok` (consulta [Herramientas](./tooling))
descarga la compilación oficial (con la suma de comprobación verificada) en el
directorio de datos del demonio; no se incluye ninguno. Una vez instalada, la
copia de Yerd tiene prioridad sobre la del `PATH`. Un enlace rápido de
Cloudflare no necesita cuenta; los túneles con nombre necesitan un
`yerd tunnel login` único, ngrok necesita un authtoken (`yerd tunnel ngrok token`)
y zrok necesita que esta máquina esté activada (`yerd tunnel zrok enable`).
:::

## Comandos {#commands}

| Comando | Descripción |
| --- | --- |
| `yerd tunnel share <SITE> [--provider P] [--random-url]` | Comparte un sitio a través del proveedor por defecto, o de `P` (`cloudflare`, `ngrok`, `zrok`). |
| `yerd tunnel stop <SITE> [--provider P]` | Deja de compartir un sitio (todos sus enlaces compartidos, o solo el de `P`). |
| `yerd tunnel status [--qr]` | Muestra los enlaces compartidos activos con su proveedor y el estado de instalación de `cloudflared`. `--qr` añade un código QR por cada URL compartida. |
| `yerd tunnel login` | Inicia sesión en una cuenta de Cloudflare (abre un navegador) para los túneles con nombre. |
| `yerd tunnel create <NAME>` | Crea un túnel con nombre en la cuenta con la sesión iniciada. |
| `yerd tunnel delete <NAME>` | Borra un túnel con nombre y lo olvida localmente. |
| `yerd tunnel list` | Lista el túnel con nombre, los sitios expuestos y el dominio autorizado. |
| `yerd tunnel route <TUNNEL> <HOSTNAME>` | Crea el registro DNS con proxy para un nombre de host. |
| `yerd tunnel set-host <SITE> [HOSTNAME] [--clear]` | Define o quita el nombre de host público de un sitio (inicia el túnel con nombre si hace falta). |
| `yerd tunnel password <SITE> [PASSWORD] [--clear]` | Define o quita la contraseña del enlace compartido de un sitio. |
| `yerd tunnel publish` | Inicia el túnel con nombre si no está en ejecución. Nunca reinicia un túnel activo. |
| `yerd tunnel unpublish` | Detiene el túnel con nombre hasta el siguiente cambio de nombre de host o inicio del demonio. |
| `yerd tunnel providers` | Muestra los proveedores de túnel, si están listos y sus ajustes. |
| `yerd tunnel ngrok token [TOKEN] [--clear]` | Guarda o quita el authtoken de ngrok (se lee de stdin si se omite). |
| `yerd tunnel ngrok domain <DOMAIN> \| --clear` | Guarda o quita el dominio estático de ngrok. |
| `yerd tunnel zrok enable [TOKEN]` | Activa esta máquina para zrok (el token se lee de stdin si se omite). |
| `yerd tunnel zrok disable` | Desactiva el entorno de zrok de Yerd. |
| `yerd tunnel default <cloudflare\|ngrok\|zrok>` | Define el proveedor que usan por defecto los nuevos enlaces compartidos. |

```sh
yerd install tool cloudflared
yerd tunnel share app
yerd tunnel status
yerd tunnel stop app
```

## Túneles rápidos {#quick-tunnels}

### `yerd tunnel share <SITE> [--provider P] [--random-url]` {#yerd-tunnel-share-site-provider-p-random-url}

Publica `<SITE>` (un nombre de sitio como `app`, o su host `app.test`) a través
del [proveedor por defecto](#yerd-tunnel-default-cloudflare-ngrok-zrok), o del
que indique `--provider`, e imprime la URL junto con los [avisos de comprobación
previa](../../guide/sharing#preflight-warnings) que haya. Un sitio puede tener un
enlace compartido por proveedor al mismo tiempo.

| Opción | Descripción |
| --- | --- |
| `--provider <cloudflare\|ngrok\|zrok>` | Comparte a través de este proveedor en lugar del predeterminado. |
| `--random-url` | Solo ngrok: no usa el dominio estático guardado; el enlace compartido recibe en su lugar la dirección que ngrok asigna a tu cuenta. Cuando el dominio estático guardado es el dominio de desarrollo de tu cuenta, acaba en ese mismo dominio, así que no puede convivir con un enlace compartido que ya esté en él; usa otro proveedor u otro dominio de ngrok para un segundo enlace compartido. |

Con Cloudflare, el sitio recibe una URL aleatoria
`https://<name>.trycloudflare.com`. El comando espera hasta que el edge de
Cloudflare informa de que el túnel está en línea; si no llega a estarlo, el
enlace compartido se detiene y el comando falla con `no se pudo iniciar el túnel
para <site>: <reason>`. Requiere `cloudflared` (`yerd install tool cloudflared`,
salvo que haya uno compatible en el `PATH`).

Con ngrok, el enlace compartido usa el dominio estático guardado salvo que se
indique `--random-url`, y espera hasta que ngrok registra su URL pública.
Necesita ngrok instalado y un authtoken guardado (`yerd tunnel ngrok token`); un
fallo dice `no se pudo iniciar el enlace compartido de ngrok para <site>: <reason>`.
Con zrok, antes hay que activar la máquina (`yerd tunnel zrok
enable`). Un proveedor que no está listo da un error que indica qué hay que
configurar; no se recurre a otro proveedor.

Todos los enlaces compartidos se desmontan con `stop` o al apagar el demonio.
Una URL temporal (un enlace rápido de Cloudflare o zrok) cambia en el siguiente
enlace compartido, y un enlace compartido que se cae se reinicia
automáticamente, pero con una URL **nueva**. Un enlace compartido de ngrok en el
dominio estático guardado conserva ese dominio entre enlaces compartidos y
reinicios. Un enlace compartido de ngrok sin dominio estático guardado, o con
`--random-url`, usa la dirección que ngrok asigna a tu cuenta: en el plan
gratuito es un dominio de desarrollo fijo que no cambia entre enlaces
compartidos, y en los planes de pago depende de los ajustes de la cuenta. Los
enlaces compartidos nunca se reanudan tras reiniciar el demonio. Compartir un
sitio que ya está compartido (aunque esté reintentando) mantiene el túnel
existente.

### `yerd tunnel stop <SITE> [--provider P]` {#yerd-tunnel-stop-site-provider-p}

Sin `--provider`, desmonta todos los enlaces compartidos del sitio (enlace
rápido de Cloudflare, ngrok, zrok); la asignación del dominio propio del sitio en
el túnel con nombre no se toca (usa `set-host --clear` para eso). Con
`--provider`, solo se detiene el enlace compartido de ese proveedor y los demás
siguen en marcha. No hace nada si el sitio no está compartido.

### `yerd tunnel status` {#yerd-tunnel-status}

Lista los enlaces compartidos activos (sitio, proveedor, estado, URL o nombre de
host) y la versión instalada de `cloudflared` (o que no está instalado). Un
enlace compartido de ngrok en el dominio estático guardado aparece como
`ngrok (static domain)`; la fila del túnel con nombre dice `Cloudflare`. La
salida `--json` indica además si has iniciado sesión y de dónde viene
`cloudflared`: `managed` (la descarga propia de Yerd) o `system` (encontrado en
tu `PATH`).

`STATE` es uno de:

| Estado | Significado |
| --- | --- |
| `connecting` | Arrancando; todavía no está conectado al edge del proveedor. |
| `online` | Conectado y sirviendo. (`running` en la salida `--json`). |
| `reconnecting` | Estaba en línea; la conexión con el edge se cortó y se está recuperando. |
| `failed` | El proceso terminó o nunca llegó a conectarse. Se imprime como `failed, retrying`, ya que se reinicia tras una espera de como mucho 30 segundos. Un enlace rápido que no llega a levantarse se elimina y se informa como error. |

Un enlace compartido protegido con contraseña se marca con `(password)`. Bajo
cada fila, una línea `error: …` muestra el error más reciente del agente del
proveedor, y las líneas `warning: …` muestran los avisos de comprobación previa
del enlace compartido (en el túnel con nombre, cada uno lleva delante el sitio al
que se aplica).

`--qr` muestra, después de la tabla, la URL pública de cada enlace compartido con
un código QR para escanear con el móvil. Un enlace compartido que aún espera su
URL no recibe ninguno. Los detalles del enlace compartido en la aplicación de
escritorio tienen el mismo código tras el botón QR.

```text
cloudflared: 2026.6.1

SITE	PROVIDER	STATE	URL
app	Cloudflare	online	https://calm-river-1234.trycloudflare.com	(password)
  warning: Vite dev server is running (the web root has a `hot` file), ...
app	ngrok (static domain)	online	https://name.ngrok-free.app	(password)
blog	zrok	connecting	-
```

## Túneles con nombre {#named-tunnels}

Los túneles con nombre sirven un nombre de host estable en un dominio que
gestionas en Cloudflare. Usan un único túnel consolidado para todos los sitios
expuestos.

### `yerd tunnel login` {#yerd-tunnel-login}

Abre un navegador para autorizar a Yerd en una zona de Cloudflare. El
certificado de la cuenta se guarda en el directorio de datos del demonio.
Ejecútalo una vez por máquina.

### `yerd tunnel create <NAME>` {#yerd-tunnel-create-name}

Crea un túnel con nombre en la cuenta con la sesión iniciada y lo registra
localmente. Yerd admite un túnel con nombre a la vez; borra el existente con
`delete` antes de crear un túnel con otro nombre.

### `yerd tunnel set-host <SITE> [HOSTNAME] [--clear]` {#yerd-tunnel-set-host-site-hostname-clear}

Asigna `<SITE>` a un `HOSTNAME` público en tu dominio autorizado y registra la
asignación para que el túnel consolidado lo sirva. Crea el registro DNS del
nombre de host con [`route`](#yerd-tunnel-route-tunnel-hostname) (la aplicación
de escritorio hace ambas cosas en un solo paso). `HOSTNAME` es **obligatorio
salvo que** se indique `--clear`: `--clear` quita la asignación del sitio (y los
dos son mutuamente excluyentes, para que olvidar el nombre de host no lo borre
sin avisar).

Definir un nombre de host inicia el túnel con nombre en segundo plano si no está
en ejecución (cuando has iniciado sesión y tienes un túnel); nunca reinicia un
túnel activo, así que los demás sitios expuestos siguen funcionando. Quitar el
**último** nombre de host detiene el túnel con nombre, y este sigue apagado
entre reinicios del demonio hasta que se vuelve a definir un nombre de host.

```sh
yerd tunnel set-host app app.example.com
yerd tunnel set-host app --clear
```

### `yerd tunnel publish` / `yerd tunnel unpublish` {#yerd-tunnel-publish-yerd-tunnel-unpublish}

`publish` inicia el túnel con nombre consolidado si no está en ejecución,
sirviendo todos los sitios que tienen un nombre de host definido, y espera a que
esté en línea. Es idempotente: un túnel activo (o reintentando) no se toca. Si el
túnel no consigue conectarse, `publish` tiene éxito igualmente y el estado
muestra `failed, retrying` con el error, porque el demonio sigue reintentando.
Solo falla de entrada cuando falta algo: `cloudflared` no está instalado, no has
iniciado sesión, no se ha creado ningún túnel, ningún sitio tiene nombre de host
o el listener de origen del túnel no está en ejecución.

`unpublish` detiene el túnel con nombre, dejando sin conexión todos los sitios
con nombre, **hasta el siguiente cambio de nombre de host o inicio del demonio**.
Mientras algún sitio tenga nombre de host, definir otro nombre de host o
reiniciar el demonio lo vuelve a iniciar; quita los nombres de host para
mantenerlo sin conexión.

### `yerd tunnel password <SITE> [PASSWORD] [--clear]` {#yerd-tunnel-password-site-password-clear}

Protege `<SITE>` con una contraseña de enlace compartido. A los visitantes que
llegan por el túnel (rápido o con nombre) se les pide mediante autenticación
básica HTTP; sirve cualquier nombre de usuario. El acceso local por `.test` no se
ve afectado. `PASSWORD` es **obligatorio salvo que** se indique `--clear`, y
`--clear` quita la contraseña (los dos son mutuamente excluyentes). Las
contraseñas tienen de 1 a 128 bytes sin caracteres de control, se aplican en la
siguiente petición y se guardan en el archivo de configuración `0600`. Los sitios
protegidos se marcan con `(password)` en `status` y `list`.

```sh
yerd tunnel password app 's3cret'
yerd tunnel password app --clear
```

::: tip Mantenla fuera del historial de tu shell
La contraseña es un argumento posicional, así que acaba en el historial de tu
shell. Empieza el comando con un espacio (con `HISTCONTROL=ignorespace` en bash,
o `setopt HIST_IGNORE_SPACE` en zsh), o defínela desde la aplicación de
escritorio.
:::

### `yerd tunnel route <TUNNEL> <HOSTNAME>` {#yerd-tunnel-route-tunnel-hostname}

Crea el CNAME con proxy que dirige `HOSTNAME` a `TUNNEL` en tu zona de
Cloudflare. Ejecútalo una vez por nombre de host, antes (o después) de
`set-host`.

### `yerd tunnel list` {#yerd-tunnel-list}

Muestra el túnel con nombre registrado, las asignaciones de nombre de host por
sitio que están expuestas (los sitios protegidos se marcan con `(password)`) y
el **dominio autorizado** obtenido de tu cuenta.

### `yerd tunnel delete <NAME>` {#yerd-tunnel-delete-name}

Borra el túnel con nombre de tu cuenta de Cloudflare y lo olvida localmente:
detiene el proceso, elimina las credenciales y quita las asignaciones de sitios
expuestos. Solo se puede borrar el único túnel configurado. Los registros DNS
creados por `set-host`/`route` siguen en tu cuenta; elimínalos en el panel de
Cloudflare si ya no los quieres.

## Proveedores {#providers}

Estos comandos configuran los [proveedores de
túnel](../../guide/sharing#tunnel-providers). Los tokens nunca se vuelven a
imprimir: las respuestas muestran el authtoken de ngrok enmascarado.

### `yerd tunnel providers` {#yerd-tunnel-providers}

Muestra el estado de cada proveedor (`ready`, `needs setup`, `not installed`),
el binario en uso (`(Yerd)` para la copia de Yerd, `(PATH <path>)` para uno
encontrado en tu `PATH`, más cualquier actualización pendiente en Herramientas) y
sus ajustes, y después el proveedor por defecto para los nuevos enlaces
compartidos. `--json` imprime la respuesta del demonio tal cual.

```text
PROVIDER    STATUS       BINARY                                  SETTINGS
Cloudflare  ready        cloudflared 2026.6.1 (Yerd)             account connected
ngrok       ready        ngrok 3.18.4 (PATH /opt/homebrew/bin/ngrok)  token 2fXk••••••••Qa, domain demo.ngrok-free.app
zrok        needs setup  zrok2 2.0.11 (Yerd)                     not enabled

default for new shares: Cloudflare
```

### `yerd tunnel ngrok token [TOKEN] [--clear]` {#yerd-tunnel-ngrok-token-token-clear}

Guarda el authtoken de ngrok en la configuración de Yerd, desde donde se pasa a
ngrok como `NGROK_AUTHTOKEN`. Omite el token para leerlo de stdin, lo que lo
mantiene fuera del historial de tu shell (en una terminal, Yerd te lo pide sin
mostrar lo que escribes):

```sh
pbpaste | yerd tunnel ngrok token
yerd tunnel ngrok token 2fXk...
yerd tunnel ngrok token --clear
```

El token debe tener de 1 a 256 caracteres ASCII visibles, sin espacios.

### `yerd tunnel ngrok domain <DOMAIN> | --clear` {#yerd-tunnel-ngrok-domain-domain-clear}

Guarda el dominio estático opcional como un nombre de host simple: se quitan un
`https://` pegado y una `/` final, y un valor vacío lo borra. `--clear` lo
elimina.

```sh
yerd tunnel ngrok domain name.ngrok-free.app
yerd tunnel ngrok domain --clear
```

### `yerd tunnel zrok enable [TOKEN]` {#yerd-tunnel-zrok-enable-token}

Ejecuta `zrok2 enable` con el token de tu cuenta de zrok en el entorno de zrok
propio de Yerd (`{data}/tunnel/zrok`), así que `~/.zrok2` no se toca. Omite el
token para leerlo de stdin. Falla si esta máquina ya está activada (desactívala
primero) o si zrok no está instalado.

```sh
pbpaste | yerd tunnel zrok enable
```

### `yerd tunnel zrok disable` {#yerd-tunnel-zrok-disable}

Ejecuta `zrok2 disable`, que desvincula esta máquina de la cuenta de zrok. Si
zrok se niega (por ejemplo, por un token revocado), el entorno local se conserva
y se imprime el motivo. Se rechaza mientras haya un enlace compartido de zrok en
ejecución; deténlo primero (`yerd tunnel stop <SITE> --provider zrok`).

### `yerd tunnel default <cloudflare|ngrok|zrok>` {#yerd-tunnel-default-cloudflare-ngrok-zrok}

Define el proveedor que usan los nuevos enlaces compartidos salvo que se elija
otro.

::: tip Aplicación de escritorio
La página **Compartir** de la aplicación de escritorio (en **Integraciones**)
gestiona todo esto con un selector de sitios con búsqueda, un interruptor de
exposición por sitio, el estado en directo del túnel y contraseñas de enlace
compartido por sitio. Consulta la [guía de compartir sitios](../../guide/sharing).
:::
