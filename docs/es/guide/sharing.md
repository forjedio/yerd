# Compartir sitios {#sharing-sites}

Yerd puede **publicar un sitio local en internet** mediante una URL HTTPS segura,
para que compartas trabajo en curso, pruebes un webhook o hagas una demo desde tu propia máquina
sin desplegar nada. Funciona a través de un proveedor de túneles:
[Cloudflare Tunnel](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/)
(`cloudflared`), [ngrok](https://ngrok.com) o [zrok](https://zrok.io). Todas las
conexiones son **solo salientes** (sin puertos de entrada, sin configurar el router, sin `sudo`),
lo que encaja con el modelo sin root de Yerd.

Compartir es opcional y por sitio. Un sitio nunca es accesible desde internet hasta que
lo compartes explícitamente. Un sitio puede compartirse a través de **varios proveedores a
la vez**: cada enlace compartido tiene su propia URL pública, y detener uno deja los demás
en marcha.

Cloudflare tiene dos modalidades, y puedes usar cualquiera:

- **Compartir rápido**: un clic te da una URL aleatoria `https://<name>.trycloudflare.com`.
  Sin cuenta de Cloudflare, sin configuración, nada que preparar. Ideal para una demo
  rápida o una prueba puntual de un webhook.
- **Túneles con nombre**: un nombre de host estable en **tu propio** dominio gestionado por Cloudflare
  (p. ej., `app.example.com`), respaldado por un túnel en tu cuenta. Ideal cuando
  quieres una URL que no cambie.

::: warning Cualquiera con la URL puede acceder a tu sitio
Compartir sirve tu sitio local tal cual. Mientras un túnel está activo, cualquiera que tenga la
URL puede cargarlo, a menos que [definas una contraseña](#password-protection). Detén
el túnel cuando termines. Las URL de los túneles rápidos son imposibles de adivinar, pero públicas; los nombres de host
de los túneles con nombre son los que tú elijas.
:::

## Antes de compartir {#before-you-share}

Cada proveedor ejecuta su propio binario de agente, y un enlace compartido solo necesita el del
proveedor por el que pasa:

| Proveedor | Binario | Cuenta necesaria |
| --- | --- | --- |
| Cloudflare | `cloudflared` (2023.3.0 o posterior) | Ninguna para un enlace rápido; una cuenta de Cloudflare para [tu propio dominio](#named-tunnels) |
| ngrok | `ngrok` (3.16.0 o posterior para un dominio estático) | Un authtoken de ngrok |
| zrok | `zrok2` (zrok v2) | Un token de cuenta de zrok, usado una vez para activar este equipo |

Los tres son [herramientas](./tooling) gestionadas: Yerd **los descarga bajo demanda**
(compilaciones oficiales, verificadas por checksum) en `{data}/tools/`; ninguno viene incluido,
y no se toca nada de tu sistema. Si ya hay una copia en tu `PATH`, se detecta y
se usa en su lugar; cuando instalas la copia propia de Yerd, esa pasa por delante.

```sh
yerd install tool cloudflared
yerd install tool ngrok
yerd install tool zrok
```

Las herramientas instaladas también son comandos en `{data}/bin`, así que están en tu `PATH`
después de `yerd path install`. Las actualizaciones aparecen en **Herramientas** como las de cualquier otra herramienta
(vuelve a ejecutar `yerd install tool <name>` para actualizar desde la CLI). Desinstalar una herramienta
se rechaza mientras haya un enlace compartido en marcha a través de ella.

En la app de escritorio, instálalas, actualízalas y desinstálalas desde **Herramientas**. El
panel [Proveedores](#tunnel-providers) de la página **Compartir** muestra qué binario usa cada
proveedor (**Copia de Yerd** o **Encontrado en el PATH**), con **Abrir Herramientas**
cuando falta y **Actualizar** cuando hay una actualización disponible.

## Proveedores de túnel {#tunnel-providers}

Yerd comparte a través de tres proveedores de túnel: Cloudflare,
[ngrok](https://ngrok.com) y [zrok](https://zrok.io). Cada uno tiene su propia
cuenta y sus propias URL. En la página **Compartir**, **Proveedores** abre el
panel **Proveedores de túnel**: los proveedores aparecen a la izquierda con un estado,
los ajustes del proveedor seleccionado a la derecha, y **Predeterminado para
compartir** queda debajo de la lista.

| Estado | Significado |
| --- | --- |
| **Listo** | El proveedor puede compartir. |
| **Por configurar** | El binario está, pero el paso de la cuenta aún no se ha hecho (ngrok: no hay authtoken guardado; zrok: este equipo no está activado). |
| **No instalado** | No se encontró ningún binario. Instálalo desde **Herramientas** (o con `yerd install tool ngrok` / `yerd install tool zrok`). |

Cada apartado empieza con el binario en uso (consulta [Antes de compartir](#before-you-share))
y un botón **Volver a comprobar** para usar después de instalar uno.

Desde la CLI, `yerd tunnel providers` imprime el mismo resumen.

### Cloudflare {#cloudflare}

El apartado de Cloudflare muestra el binario `cloudflared`, conecta tu cuenta de
Cloudflare y crea, reinicia o elimina el túnel de tu dominio (consulta
[Túneles con nombre](#named-tunnels)). Los enlaces rápidos no necesitan
cuenta, así que Cloudflare está listo en cuanto se instala `cloudflared`.

Desinstalar `cloudflared` conserva tu inicio de sesión de Cloudflare y tus túneles.

<ThemedImage light="/images/share-setup-light.webp" dark="/images/share-setup-dark.webp" alt="El apartado de Cloudflare del panel Proveedores: el cloudflared de Yerd instalado, la cuenta de Cloudflare conectada y el túnel del dominio activo con dos sitios" />

### ngrok {#ngrok}

1. Instala ngrok desde **Herramientas**.
2. Copia tu authtoken de [dashboard.ngrok.com](https://dashboard.ngrok.com)
   y pégalo en el campo **Authtoken**; luego pulsa **Guardar**.
3. Opcionalmente, introduce tu **Dominio estático** (los planes gratuitos incluyen uno), como
   `name.ngrok-free.app`. Se eliminan un `https://` pegado y una `/` final.
   Déjalo vacío para usar la dirección que ngrok asigna a tu cuenta (en los planes
   gratuitos, un dominio de desarrollo fijo que no cambia entre enlaces compartidos).

El authtoken se guarda en el [archivo de configuración](../reference/configuration#tunnel) de Yerd
(que solo tu usuario puede leer) y se pasa a ngrok como `NGROK_AUTHTOKEN`. Nunca
se escribe en el perfil de tu shell ni en la configuración propia de ngrok, y Yerd solo
lo muestra enmascarado (`2fXk••••••••Qa`). **Reemplazar** lo cambia y **Eliminar token**
lo borra. ngrok comprueba el token cuando se inicia un enlace compartido, así que un token mal escrito
aparece como **Listo** hasta entonces.

<ThemedImage light="/images/share-providers-ngrok-light.webp" dark="/images/share-providers-ngrok-dark.webp" alt="El apartado de ngrok del panel Proveedores: el ngrok 3.39.13 de Yerd, un authtoken guardado mostrado enmascarado y el dominio estático acme-demo.ngrok-free.app" />

```sh
pbpaste | yerd tunnel ngrok token          # read the token from stdin
yerd tunnel ngrok domain name.ngrok-free.app
yerd tunnel ngrok token --clear
```

### zrok {#zrok}

zrok se activa una vez por equipo con un token de cuenta de zrok:

1. Instala zrok desde **Herramientas**.
2. Copia tu token de cuenta de [zrok.io](https://zrok.io), pégalo en
   **Activar este equipo** y haz clic en **Activar**.

Yerd ejecuta `zrok2 enable` en **su propio entorno de zrok**, dentro del directorio
de datos (`{data}/tunnel/zrok`), así que tu `~/.zrok2` nunca se toca, y
un zrok que hayas activado tú no afecta a Yerd. zrok guarda el token de cuenta
en ese entorno; Yerd no guarda una segunda copia. Mientras se ejecuta `zrok2 enable`
(unos segundos), el token se pasa en su línea de comandos, así que otros usuarios
del mismo equipo podrían verlo brevemente en la lista de procesos.

**Desactivar** ejecuta `zrok2 disable`, que libera este equipo de tu cuenta de zrok,
para que puedas volver a activarlo con cualquier token de cuenta. Si zrok rechaza la desactivación
(por ejemplo, porque el token de cuenta se revocó), el entorno local se
conserva y se muestra el error.

<ThemedImage light="/images/share-providers-zrok-light.webp" dark="/images/share-providers-zrok-dark.webp" alt="El apartado de zrok del panel Proveedores: el zrok2 2.0.11 de Yerd con este equipo activado y un botón Desactivar" />

```sh
pbpaste | yerd tunnel zrok enable
yerd tunnel zrok disable
```

### Proveedor predeterminado {#default-provider}

**Predeterminado para compartir** (o `yerd tunnel default <cloudflare|ngrok|zrok>`)
elige el proveedor que usa un nuevo enlace compartido salvo que elijas otro. Al principio es
Cloudflare.

## Compartir rápido {#quick-share}

La forma más rápida de poner un sitio en línea:

```sh
yerd tunnel share app        # -> https://calm-river-1234.trycloudflare.com
yerd tunnel status           # see live shares, their provider and URLs
yerd tunnel status --qr      # ... with a QR code under each URL, for a phone
yerd tunnel stop app         # take it back offline
```

`share` usa el [proveedor predeterminado](#default-provider) (Cloudflare, salvo que lo
hayas cambiado); `--provider cloudflare|ngrok|zrok` elige otro. Un proveedor
que no está listo da un error que indica qué hay que configurar; Yerd nunca recurre a
otro proveedor. `stop` sin `--provider` detiene todos los enlaces compartidos del
sitio (su asignación a tu propio dominio no se toca); con `--provider` detiene solo
ese.

`share` espera hasta que el proveedor indica que el enlace compartido está en línea y luego imprime
la URL. Si no puede ponerse en línea (por ejemplo, sin red), el enlace compartido se detiene
y el comando falla indicando el motivo, así que un enlace compartido que se reportó como fallido nunca se activa
más tarde.

Los túneles rápidos son **efímeros**:

- La URL cambia cada vez que inicias uno, y se desmontan cuando los detienes
  o cuando el demonio se cierra. Nunca se reanudan cuando el demonio se reinicia.
- Una vez en línea, un túnel rápido cuyo `cloudflared` falla se reinicia
  automáticamente, pero Cloudflare asigna una **URL nueva** en cada reinicio. Consulta
  `yerd tunnel status` (o la página Compartir) para ver la actual.
- Tienen los límites de los túneles rápidos de Cloudflare (unas 200 peticiones simultáneas
  y sin server-sent events), así que son para desarrollo, no para tráfico de
  producción.

::: tip ¿"No se ha podido encontrar la dirección IP del servidor"?
Es el resolvedor DNS de tu máquina, no Yerd: algunos resolvedores de ISP no resuelven
los nombres `*.trycloudflare.com` recién creados. Apunta el DNS de tu sistema a `1.1.1.1` o
`8.8.8.8` y la URL se resuelve al instante.
:::

## Compartir con ngrok {#share-through-ngrok}

```sh
yerd tunnel share app --provider ngrok                 # your static domain, if saved
yerd tunnel share blog --provider ngrok --random-url   # your account's ngrok address
yerd tunnel stop app --provider ngrok
```

- Instala ngrok desde **Herramientas** (o con `yerd install tool ngrok`). Una copia en tu
  `PATH` también sirve, pero debe ser **ngrok 3.16.0 o posterior** para usar un dominio
  estático (los agentes más antiguos no conocen la opción `--url`).
- Guarda tu authtoken en el panel **Proveedores** (o con `yerd tunnel ngrok token`).
- Con un [dominio estático](#ngrok) guardado, los enlaces compartidos lo usan salvo que elijas la
  **URL de la cuenta** (`--random-url`). Solo un enlace compartido puede tener el dominio estático
  a la vez; la app de escritorio lo desactiva mientras lo usa el enlace compartido de otro sitio,
  y desde la CLI te lo indica el propio error de ngrok. `--random-url` solo ayuda cuando
  la dirección de tu cuenta es distinta del dominio estático guardado. Si el dominio
  guardado **es** el dominio de desarrollo de tu cuenta (el caso habitual en el plan gratuito),
  `--random-url` acaba en el mismo dominio y falla igual, así que comparte el
  segundo sitio a través de otro proveedor o de otro dominio de ngrok.
- Sin dominio estático, o con `--random-url`, el enlace compartido usa la dirección
  que ngrok asigna a tu cuenta. En los planes gratuitos es un dominio de desarrollo fijo, así que
  no cambia entre enlaces compartidos; `--random-url` solo significa "no uses el
  dominio estático guardado en Yerd", no "dame una dirección nueva".
- Los planes gratuitos limitan cuántos agentes pueden ejecutarse a la vez, así que un segundo enlace compartido de ngrok puede
  fallar con el propio error de ngrok (por ejemplo, `ERR_NGROK_108`). Yerd muestra ese
  error tal cual.
- El plan gratuito de ngrok muestra a los navegadores una página de aviso única antes de tu sitio;
  los webhooks y los clientes de API no se ven afectados.
- El inspector web local de ngrok (puerto 4040) está desactivado en los enlaces compartidos de Yerd, para que
  varios agentes nunca compitan por él.

## Compartir con zrok {#share-through-zrok}

```sh
yerd tunnel share app --provider zrok
yerd tunnel stop app --provider zrok
```

- Instala zrok desde **Herramientas** y [activa este equipo](#zrok) primero. Hasta
  entonces, un enlace compartido de zrok se rechaza con una indicación hacia `yerd tunnel zrok enable`.
- Cada enlace compartido de zrok es público y tiene una **URL nueva cada vez que se inicia**.
- Detener un enlace compartido lo elimina de tu cuenta de zrok. Un enlace compartido que hubo que
  matar a la fuerza (ignoró la señal de parada durante cinco segundos) puede quedar en la
  consola de zrok hasta que zrok lo caduque.
- Desactivar zrok se rechaza mientras haya un enlace compartido de zrok en marcha, y desinstalar
  ngrok o zrok se rechaza mientras haya un enlace compartido en marcha a través de él.

Los enlaces compartidos de ngrok y zrok se desmontan cuando el demonio se cierra y no se
reanudan cuando vuelve a arrancar. Un cambio en el [proxy saliente](./corporate-networks)
se aplica a los enlaces compartidos iniciados después del cambio; reinicia un enlace compartido para que lo tome.

## Túneles con nombre de Cloudflare (tu propio dominio) {#named-tunnels}

Los túneles con nombre publican un sitio en un **nombre de host estable en un dominio que ya gestionas
en Cloudflare**. Necesitan iniciar sesión una vez en tu cuenta de Cloudflare desde el navegador.

::: tip Solo Cloudflare
Los túneles con nombre solo existen en Cloudflare. Lo más parecido en ngrok es un
[dominio estático](#ngrok): todos los enlaces compartidos de ngrok usan esa misma dirección, pero está en
el dominio de ngrok (como `name.ngrok-free.app`), no en el tuyo, y solo un sitio puede
tenerlo a la vez. Los enlaces compartidos de zrok reciben una URL nueva cada vez que se inician.
:::

Yerd usa un único túnel consolidado que sirve todos los sitios que expones (un
proceso, una configuración), así que creas el túnel una vez y luego solo eliges qué
sitios están activos.

### 1. Conecta tu cuenta de Cloudflare {#_1-connect-your-cloudflare-account}

```sh
yerd tunnel login
```

Esto abre tu navegador para autorizar a Yerd en una de tus zonas de Cloudflare. El
certificado de la cuenta se guarda en el directorio de datos del demonio y nunca sale de
tu máquina. Tras iniciar sesión, Yerd resuelve y muestra el **dominio autorizado**
(p. ej., `example.com`) para que sepas qué nombres de host puedes usar.

### 2. Crea un túnel {#_2-create-a-tunnel}

```sh
yerd tunnel create my-tunnel
```

Yerd admite un túnel con nombre a la vez; elimínalo antes de crear otro.

### 3. Expón un sitio {#_3-expose-a-site}

Crea el registro DNS de un nombre de host público en tu dominio autorizado y luego asigna
un sitio a él:

```sh
yerd tunnel route my-tunnel app.example.com   # create the proxied DNS record
yerd tunnel set-host app app.example.com      # record the mapping, go live
yerd tunnel list                              # show the tunnel, exposed sites, and domain
```

Basta con definir un nombre de host: el demonio inicia el túnel con nombre si
no está ya en marcha. Añadir o quitar un sitio nunca reinicia el túnel, así que
los sitios ya expuestos siguen activos mientras cambias los demás.

Para dejar de exponer un sitio:

```sh
yerd tunnel set-host app --clear           # remove the mapping
```

Borrar el **último** nombre de host detiene el túnel con nombre.

### Mantenerse en línea {#staying-online}

El demonio supervisa el túnel con nombre mientras al menos un sitio tenga un
nombre de host:

- **Reinicio automático.** Si `cloudflared` se cierra o pierde la conexión con
  Cloudflare, se reinicia con una espera de como máximo 30 segundos, y sigue
  reintentándolo el tiempo que haga falta (incluidas horas de caída). No hay
  un estado de rendición.
- **Reanudación al arrancar.** Cuando el demonio arranca, vuelve a levantar el túnel con nombre
  si algún sitio tiene un nombre de host (y has iniciado sesión con un túnel creado).
  Cualquier `cloudflared` huérfano que haya dejado un demonio que falló se detiene primero,
  para que un conector antiguo no pueda seguir sirviendo una configuración obsoleta.
- **Detener.** `yerd tunnel unpublish` detiene el túnel hasta el siguiente cambio de nombre de host
  o el siguiente arranque del demonio. Para mantener el túnel con nombre
  fuera de línea entre reinicios, borra sus nombres de host (`set-host <site> --clear`).
  `yerd tunnel publish` lo vuelve a iniciar (nunca reinicia un túnel activo).

### Estados del túnel {#tunnel-states}

`yerd tunnel status` y la página Compartir informan del estado real de la conexión con el edge, no solo
de si existe un proceso:

| Estado | Significado |
| --- | --- |
| `connecting` | `cloudflared` está arrancando y aún no ha llegado al edge de Cloudflare. |
| `online` | Conectado al edge y sirviendo peticiones. |
| `reconnecting` | Estaba en línea, pero la conexión con el edge se cayó; `cloudflared` se está recuperando. |
| `failed` | El proceso se cerró o nunca llegó a conectarse. Se muestra como `failed, retrying` porque se reinicia tras la espera. Un enlace compartido rápido que no llega a levantarse se elimina y se informa como error. |

Cuando algo ha ido mal, el error más reciente de `cloudflared` se muestra
bajo el túnel (como una línea `error:` en la CLI).

## En la app de escritorio {#in-the-desktop-app}

La [app de escritorio](./desktop-app) tiene una página **Compartir** en la barra lateral (también
accesible desde la paleta de comandos). Cuando hay algún sitio compartido, el elemento de la barra lateral
muestra un recuento.

- Las tarjetas de **Proveedores** de la parte superior muestran el estado de cada proveedor (Cloudflare
  **Conectado**, ngrok **Token guardado**, zrok **Activado**, o **No instalado** /
  **Sin configurar**); **Gestionar** abre el panel Proveedores.
- Debajo, **Enlaces compartidos** lista cada enlace compartido con el icono del proveedor, el sitio,
  el proveedor y el tipo (Cloudflare **Enlace rápido** o **Tu dominio**, ngrok
  **Dominio reservado** o **URL de la cuenta**, zrok **Enlace compartido público**), un punto de estado
  y su dirección pública. El filtro **Todos / Cloudflare / ngrok / zrok** acota
  la lista. En una ventana más estrecha, la lista se convierte en una tabla (sitio, proveedor,
  URL pública y estado) y los detalles de un enlace compartido se abren en un panel lateral.

  <ThemedImage light="/images/share-light.webp" dark="/images/share-dark.webp" alt="La página Compartir con las tarjetas de proveedor de Cloudflare, ngrok y zrok, el filtro Todos / Cloudflare / ngrok / zrok y un enlace rápido de Cloudflare protegido con contraseña seleccionado, cuyo sitio también se comparte con ngrok" />

- Al seleccionar un enlace compartido se muestran sus detalles: la insignia del proveedor, la **URL pública**
  con **Copiar**, **Abrir** y un botón QR que muestra un código para escanear con un teléfono
  (oculto mientras el enlace compartido ha fallado), una franja **Proveedor** / **Sitio local** / **Estado**
  con el estado del enlace compartido (Conectando, En ejecución, Reconectando, Error, reintentando),
  su último error y el binario en uso, los otros enlaces compartidos del sitio bajo **también se
  comparte** (cada uno con **Abrir**), además de **Compartir también con** para los proveedores con los que
  aún no se comparte, cualquier [aviso de comprobación previa](#preflight-warnings) en
  ámbar, y notas sobre los límites de un enlace rápido de Cloudflare o la página de aviso del
  navegador de ngrok. Un enlace compartido por sitio tiene **Dejar de compartir**; uno de dominio tiene
  **Quitar del dominio**, más **Iniciar túnel** cuando hay sitios expuestos pero no hay
  ningún túnel en marcha (por ejemplo, tras `yerd tunnel unpublish`) o
  **Reiniciar túnel** cuando ha fallado. Un túnel que ha fallado ya se reintenta solo;
  reiniciarlo hace que use un `cloudflared` recién instalado. Los demás sitios expuestos
  nunca se interrumpen.
- El botón con una llave define o quita la [contraseña del enlace
  compartido](#password-protection). Los enlaces compartidos protegidos muestran un icono de llave en la lista.
- **Compartir un sitio** abre un único diálogo: elige un sitio, un **Proveedor** (el predeterminado viene
  preseleccionado; un proveedor que no está listo ofrece **Configurar**, que abre el
  panel Proveedores en él) y luego la URL. En ngrok con un dominio estático guardado,
  elige **Dominio estático** o **URL de la cuenta**. Si el sitio ya se comparte
  con otro proveedor, una nota indica que el nuevo enlace compartido añade una segunda URL pública.
  En Cloudflare, elige **Enlace rápido** o **Tu dominio**. Para tu dominio, el
  **Nombre de host público** viene
  prerrellenado con `{site}.{your-domain}` y debe quedarse en ese dominio; hasta que
  Yerd conozca tu dominio autorizado, el campo queda vacío y **Compartir** sigue
  desactivado. Al compartir se crea el registro DNS y el demonio levanta el túnel.
  Quitar el último sitio lo vuelve a desmontar.

  <ThemedImage light="/images/share-new-light.webp" dark="/images/share-new-dark.webp" alt="El diálogo Compartir un sitio compartiendo portal con ngrok, con las tarjetas de proveedor de Cloudflare, ngrok y zrok y la opción Dominio estático seleccionada" />

- **Proveedores** abre el panel [Proveedores de túnel](#tunnel-providers). Su
  apartado de Cloudflare contiene el resto: qué `cloudflared` está en uso (con un enlace a
  Herramientas para instalarlo o actualizarlo), la conexión de tu cuenta de Cloudflare y la
  creación, el inicio o la eliminación del túnel de tu dominio. Los apartados de ngrok y zrok
  configuran esos proveedores, y **Predeterminado para compartir** elige el
  predeterminado. Cerrar el diálogo de conexión antes de autorizar en el navegador
  cancela el inicio de sesión.
- El menú `⋯` de cada sitio en la [página Sitios](./sites) también tiene un atajo **Compartir
  públicamente…** que va directamente a compartir ese sitio, sin pasar
  antes por la página Compartir:

  <ThemedImage light="/images/share-site-light.webp" dark="/images/share-site-dark.webp" alt="El menú ··· del inspector del sitio en la página Sitios, con Compartir públicamente… resaltado" />

## Cómo llegan las peticiones a tu sitio {#how-requests-reach-your-site}

Todos los túneles, sea cual sea el proveedor, se conectan a un receptor dedicado, solo de
loopback, dentro del demonio, en lugar de a los puertos que sirven el tráfico `.test`,
así que cambiar las redirecciones
de puertos o la [elevación](./elevation) mientras compartes no rompe el túnel.
Ese receptor busca el nombre de host **público**, encuentra el sitio al que pertenece
y lo sirve con el mismo recorrido que las peticiones locales (reglas de proxy, archivos
estáticos, reglas de enrutamiento, PHP). Cloudflare, ngrok y zrok reenvían el nombre de host
público sin cambios, así que el mismo sitio y su [contraseña del enlace
compartido](#password-protection) se aplican en todos los proveedores. Un nombre de host público que
no está asignado a ningún sitio recibe un `404`.

Para tu aplicación, una petición por túnel tiene este aspecto:

- `HTTP_HOST` y `SERVER_NAME` son el nombre de host **público** (por ejemplo,
  `app.example.com` o `calm-river-1234.trycloudflare.com`), nunca el nombre
  `.test`, así que las URL que genera tu app apuntan a la dirección pública.
- `HTTPS=on` y `SERVER_PORT=443`, porque los visitantes usan HTTPS en el
  edge del proveedor. No hay redirección de HTTP a HTTPS, y los frameworks no necesitan
  configurar `TrustProxies` para obtener bien el host y el esquema.
- `REMOTE_ADDR` es `127.0.0.1` para todos los visitantes.

::: danger Las herramientas solo para localhost se vuelven públicas
Como todos los visitantes por túnel parecen venir de `127.0.0.1`, cualquier cosa que tu
app solo active para peticiones locales (Laravel Debugbar, Telescope, Clockwork,
el profiler de Symfony, una página de administración restringida por IP) es visible para cualquiera que tenga la
URL compartida. Desactiva esas herramientas (o define una [contraseña del enlace
compartido](#password-protection)) mientras un sitio esté compartido.
:::

### Laravel {#laravel}

Un sitio Laravel funciona en su mayor parte tal cual a través de un enlace compartido: Yerd le pasa el host público,
`HTTPS=on` y el puerto 443, así que `url()`, `route()`, las redirecciones y `asset()` apuntan a
la dirección pública sin configurar `TrustProxies`, y Livewire, Inertia y los
formularios normales siguen funcionando. Algunas cosas necesitan atención antes.

::: warning Compila tus assets de Vite
El servidor de desarrollo de Vite (`npm run dev`) se ejecuta en tu máquina en `localhost:5173`, al que
los visitantes no pueden llegar a través de un enlace compartido, así que las páginas cargan sin su CSS y su JS.
Detén el servidor de desarrollo y ejecuta `npm run build` antes de compartir, y vuelve a compilar
después de cambiar código del front-end. Yerd avisa al iniciar un enlace compartido si el servidor de desarrollo
está en marcha (la raíz web tiene un archivo `hot`), o cuando un sitio Laravel tiene una configuración
de Vite pero no una compilación de producción (falta `public/build/manifest.json`). Un
sitio cuyas páginas no usan `@vite` (la página de bienvenida de una app nueva, por ejemplo) puede ignorar
ese segundo aviso.
:::

::: warning No fijes SESSION_DOMAIN a .test
Si `.env` define `SESSION_DOMAIN` como `.app.test`, los navegadores rechazan la cookie de
sesión en el nombre de host público, así que los inicios de sesión y los formularios protegidos con CSRF fallan. Quítalo,
o ponlo a `null`, mientras compartes. Yerd avisa de ello cuando se inicia un enlace
compartido.
:::

::: info Lo que lee APP_URL sigue apuntando a .test
Todo lo que construye una URL a partir de `APP_URL` en lugar de la petición actual sigue
usando la dirección `.test`: los enlaces de correos y notificaciones en cola, los jobs programados
y los comandos `artisan`, `Storage::url()` en el disco `public`, un
`ASSET_URL` que hayas definido y las URL firmadas generadas en una cola. Define `APP_URL`
(y `ASSET_URL`, si lo usas) con la URL del enlace compartido mientras pruebas esas cosas, y luego vuelve a
dejarla como estaba.
:::

::: info Los websockets y la autenticación de SPA necesitan su propia configuración
Laravel Reverb y otros servidores de websockets no pasan por el enlace compartido: Echo
se conecta al host integrado en tu bundle de JS (como `VITE_REVERB_HOST`), así que
las funciones en tiempo real solo funcionan en local. La autenticación de SPA basada en cookies de Sanctum
necesita el nombre de host del enlace compartido en `SANCTUM_STATEFUL_DOMAINS`.
:::

::: info Las herramientas solo locales se vuelven públicas
Debugbar, Telescope, la puerta local de Horizon, Clockwork y las páginas restringidas por IP
tratan a cada visitante por túnel como `127.0.0.1` (consulta el aviso de arriba). Desactívalas
o define una [contraseña del enlace compartido](#password-protection) mientras el sitio esté compartido.
Mientras un enlace compartido está protegido con contraseña, la autenticación Basic o por bearer token de tu propia app
no recibirá su encabezado `Authorization`.
:::

### WordPress {#wordpress}

WordPress construye los enlaces a partir de sus opciones guardadas `home` y `siteurl`, así que un sitio
instalado como `https://app.test` normalmente redirigiría a los visitantes públicos de vuelta a
`.test`. En las peticiones por túnel a un sitio WordPress, Yerd inyecta un pequeño
script `auto_prepend_file` que cambia el host de `home` y `siteurl` por el
público (conservando la ruta de cada URL) solo para esa petición. Las peticiones locales a `.test` no se ven afectadas, y no se cambia
nada en los archivos del sitio.

Límites de esta sustitución:

- **No se escribe nada en la base de datos.** Guardar **Ajustes > Generales** a través del
  túnel conserva la URL local guardada, así que el sitio sigue funcionando en `.test`
  después. Las URL absolutas ya guardadas en el contenido de las entradas (imágenes, enlaces) no
  se reescriben y siguen apuntando a `.test`.
- **Interacciones con `auto_prepend_file`.** La sustitución se pasa a PHP-FPM como un
  `PHP_VALUE` por petición, que FPM conserva en el worker que la sirvió. Hasta que
  ese worker se recicle, puede ocultar un `auto_prepend_file` que hayas definido en tu
  propio `php.ini` para peticiones posteriores en el mismo worker (el script en sí no hace
  nada en peticiones que no vienen del túnel). Un `auto_prepend_file` en un `.user.ini` del sitio
  (por ejemplo, de un plugin de seguridad) tiene prioridad, y en ese caso
  la sustitución de la URL pública no se aplica. El [inicio de sesión de WordPress
  con un clic](./sites#wordpress-one-click-admin-login) usa el mismo mecanismo y
  tiene la misma propiedad.

## Protección con contraseña {#password-protection}

Cualquier sitio compartido puede requerir una contraseña. El navegador pide la contraseña a los visitantes
(autenticación HTTP basic); **cualquier nombre de usuario** sirve con la contraseña correcta.

```sh
yerd tunnel password app 's3cret'   # protect app on every tunnel
yerd tunnel password app --clear    # remove it
```

- La contraseña se aplica al sitio en todos los enlaces compartidos (rápidos, con nombre, de ngrok y
  de zrok), y entra en vigor en la siguiente petición, sin reiniciar nada.
- El acceso local por `.test` nunca la pide.
- Yerd comprueba la contraseña por sí mismo y elimina el encabezado `Authorization` antes de que
  la petición llegue a PHP. Mientras un enlace compartido está protegido, tu app nunca recibe
  un encabezado `Authorization` de las peticiones por túnel, así que su propia autenticación Basic o por bearer
  token (una API, por ejemplo) no funcionará a través de ese enlace compartido.
- Se guarda en texto plano en el [archivo de configuración](../reference/configuration#tunnel) con permisos `0600`
  y nunca se devuelve a la CLI ni a la app de escritorio. Trátala como una barrera
  ligera para un enlace compartido de desarrollo, no como autenticación de producción. No hay límite
  de intentos.
- Las respuestas servidas tras la contraseña se mantienen fuera de la caché compartida de
  Cloudflare: Yerd las marca con `Cache-Control: private` (quitando `public` y
  `s-maxage`) y elimina los encabezados del estilo de `CDN-Cache-Control`, ya que la caché
  del edge no distingue por contraseña. Los navegadores siguen guardando en caché según indiquen tu app o los
  [encabezados de respuesta](../reference/cli/headers). Las páginas que el edge guardó en caché
  mientras el enlace compartido estaba abierto pueden seguir sirviéndose hasta que caduquen, así que define la
  contraseña antes de compartir cualquier cosa que tu app marque como cacheable públicamente.

## Avisos de comprobación previa {#preflight-warnings}

Cuando se inicia un enlace compartido (`share`, `set-host`, `publish` o el demonio reanudando el
túnel con nombre), Yerd revisa el sitio en busca de configuraciones que fallan para los visitantes públicos
y muestra un aviso: como líneas `warning:` en la salida de share y status de la CLI,
y en la app de escritorio como una notificación al iniciarse el enlace compartido y en ámbar
en sus detalles. Los avisos nunca bloquean el enlace compartido.

- **Servidor de desarrollo de Vite en marcha.** La raíz web tiene un archivo `hot`, así que los
  navegadores de los visitantes intentan cargar los assets desde `localhost` en su propia máquina. Detén
  `npm run dev` y ejecuta `npm run build` antes de compartir.
- **Sin compilación de producción de Vite.** Un sitio Laravel (tiene un archivo `artisan`) con un
  `vite.config.*` pero sin `public/build/manifest.json`. Las páginas que cargan assets
  con `@vite` se quedarían sin su CSS y su JS, así que ejecuta `npm run build` antes de
  compartir.
- **`SESSION_DOMAIN` fijado al TLD local.** Si `.env` define `SESSION_DOMAIN`
  como `.app.test` (o cualquier cosa bajo tu TLD), las cookies de sesión se rechazan en
  el nombre de host público y los inicios de sesión fallan. Quítalo, o ponlo a `null`, mientras
  compartes.

Los avisos se calculan una sola vez, cuando se inicia el enlace compartido. Tras corregir la causa,
desaparecen la próxima vez que se inicie el enlace compartido (detenlo y vuelve a compartir, o vuelve a definir el nombre de host).

## Eliminar un túnel con nombre {#removing-a-named-tunnel}

```sh
yerd tunnel delete my-tunnel
```

Esto detiene el túnel, lo elimina de tu cuenta de Cloudflare, borra sus credenciales
locales y borra las asignaciones de sitios expuestos, dejando todo limpio. Los
**registros DNS** que creaste con `set-host`/`route` *no* se eliminan: bórralos
en el panel de Cloudflare si ya no los quieres.

## Cómo se mantiene seguro {#how-it-stays-safe}

- Todos los agentes de túnel se ejecutan **sin privilegios**, como el usuario del demonio. Compartir nunca invoca
  al ayudante privilegiado ni abre un puerto de escucha público: el túnel
  se conecta hacia fuera, y el receptor de origen al que se conecta escucha solo en `127.0.0.1`.
- El certificado de la cuenta y las credenciales de cada túnel están en un directorio `0700`
  propiedad del demonio; la app de escritorio nunca los lee.
- No se comparte nada hasta que lo pides, y los túneles rápidos y los enlaces compartidos de ngrok y zrok se
  desmontan cuando se apaga el demonio.
- El authtoken de ngrok se pasa a ngrok solo como `NGROK_AUTHTOKEN`, nunca en su
  línea de comandos, y Yerd ejecuta ngrok con su propio archivo de configuración, así que tu
  `ngrok.yml` nunca se lee. Si ngrok repite el token en un error, Yerd
  lo sustituye por `***` en el error que informa y en el log del enlace compartido cuando este
  falla, se cae o se detiene. Un enlace compartido que sigue en marcha después de repetirlo
  (por ejemplo, tras revocarse el token) lo conserva en su log, que solo tu usuario
  puede leer, hasta que el enlace compartido se detiene.

## Referencia de comandos {#command-reference}

Consulta la [referencia de la CLI `yerd tunnel`](../reference/cli/tunnel) para ver todos los comandos
y opciones. Las asignaciones persistentes están en la sección `[tunnel]` del [archivo de
configuración](../reference/configuration#tunnel).
