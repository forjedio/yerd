# Captura de correo {#mail-capture}

Yerd incluye un **servidor SMTP de captura de correo** integrado: un sumidero local que atrapa
cada correo que tus apps "envían" y lo guarda para que lo inspecciones, al estilo de Herd. Apunta
el mailer de tu app hacia él y los restablecimientos de contraseña, las confirmaciones de pedido y las
notificaciones en cola llegan a Yerd en lugar de a una bandeja de entrada real. Nunca se reenvía nada:
**el correo capturado nunca sale de tu máquina**.

Es el equivalente para desarrollo local de Mailpit / MailHog / Mailtrap, salvo que no hay
nada que instalar ni ejecutar: forma parte del [demonio `yerdd`](./daemon) que
ya ejecuta tus sitios, PHP, HTTPS y DNS.

## En la app de escritorio {#in-the-desktop-app}

<ThemedImage light="/images/mail-light.webp" dark="/images/mail-dark.webp" alt="La página Correo: la bandeja de entrada junto a una confirmación de pedido en HTML en la pestaña Vista previa, con su adjunto PDF y una imagen remota bloqueada" />

La [app de escritorio](./desktop-app) muestra la captura de correo en su propia página **Correo**
de la barra lateral. Es la forma más completa de controlar
la captura y leer lo que se ha atrapado.

- La página es la **bandeja de entrada**: los mensajes capturados a la izquierda (los no leídos
  marcados con un punto y contados junto a **Bandeja de entrada**) y el mensaje abierto a la
  derecha. En una ventana estrecha, la lista se convierte en una tabla y un mensaje se abre en un
  panel lateral.
- La barra de herramientas muestra el **estado de la captura**: **Capturando en 2525** cuando el
  receptor está activo, **Puerto 2525 en uso** cuando la captura está activada pero el puerto estaba ocupado
  al arrancar, o **Captura desactivada**. Justo después de activar o desactivar la captura muestra
  **Reinicia Yerd para aplicar** hasta que el demonio se reinicia.
- **Configuración** contiene el interruptor **Capturar el correo saliente**, la dirección SMTP con un
  enlace **Cambiar puerto** a Ajustes ▸ Puertos de la aplicación (ambos cambios se aplican
  en el próximo reinicio del demonio) y las claves de correo del `.env` de Laravel
  (`MAIL_HOST`, `MAIL_PORT`, …) listas para copiar, con un nombre y una
  dirección de remitente editables.
- **Todas las apps** filtra la bandeja de entrada por una app remitente (el nombre visible del remitente,
  si no el sitio que lo envió, si no la dirección), y el botón de papelera borra
  todos los mensajes capturados.
- El botón para separar abre la ventana **Correos** independiente, con la misma bandeja de entrada y el mismo
  lector, para que puedas tener el correo capturado junto a tu editor y tu navegador.

<ThemedImage light="/images/mail-setup-light.webp" dark="/images/mail-setup-dark.webp" alt="El diálogo de configuración del correo: el interruptor de captura, la dirección SMTP con Cambiar puerto y las claves del .env de Laravel rellenadas con el nombre y la dirección del remitente" />

En una ventana estrecha, la bandeja de entrada se convierte en una tabla con la app remitente, el destinatario
y la hora, y un mensaje se abre en un panel lateral sobre ella:

<ThemedImage light="/images/mail-compact-light.webp" dark="/images/mail-compact-dark.webp" alt="La página Correo en una ventana estrecha, con el correo capturado en forma de tabla" />

El correo capturado se marca como **leído o no leído**. Los mensajes nuevos cuentan para una
insignia de no leídos que aparece en tres sitios: una píldora en el elemento **Correo** de la barra lateral
(haz clic para abrir la ventana Correos), un punto naranja en el icono de la bandeja y una
etiqueta **Correo (N)** en el menú de la bandeja. Al hacer clic en un mensaje se marca como leído, y los mensajes
no leídos se resaltan en la lista (el mensaje seleccionado automáticamente al abrir sigue
sin leer hasta que haces clic en él), así que la insignia siempre refleja lo que aún no has
mirado.

## Desde la línea de comandos {#from-the-command-line}

```sh
# Mail capture is already on (loopback SMTP on 127.0.0.1:2525).
# Point your app's mailer at it, send a mail, then:

yerd mail list          # newest-first table of captured emails
yerd mail show 000003   # one email's headers + body
yerd mail clear         # delete everything captured so far
```

## Activada por defecto {#on-by-default}

La captura de correo está **activada por defecto**. El demonio abre un pequeño receptor SMTP en
`127.0.0.1:2525` (el `DEFAULT_MAIL_PORT`) al arrancar: sin configuración, sin elevación, sin
necesidad de resolución `.test`. Habla el SMTP justo para un mailer de desarrollo (`EHLO`,
`MAIL FROM`, `RCPT TO`, `DATA`, `QUIT`); **no hay AUTH ni TLS**, y se acepta cualquier
destinatario.

::: info Solo local, nunca se reenvía
El servidor es un *sumidero*, no un relé. Un mensaje capturado se escribe en disco y
se muestra para inspeccionarlo: nunca se reenvía a un servidor de correo real, así que puedes
probar los flujos de correo de tu app sin ningún riesgo de que un mensaje perdido llegue a una
persona real.
:::

::: tip Un fallo al abrir el puerto no es fatal
Si el puerto `2525` ya está en uso (por otra herramienta de captura, por ejemplo), el demonio registra un
aviso y funciona con la captura *sin escuchar*: un puerto de correo ocupado nunca tumba
tus sitios. `yerd status` indica si el receptor llegó a abrirse.
:::

## Apuntar una app a Yerd {#pointing-an-app-at-yerd}

Configura el mailer de tu app para que hable SMTP plano con `127.0.0.1:2525`, sin
autenticación ni cifrado. Para una app Laravel, es un cambio de cuatro líneas en
`.env`:

```ini
MAIL_MAILER=smtp
MAIL_HOST=127.0.0.1
MAIL_PORT=2525
MAIL_ENCRYPTION=null
# No MAIL_USERNAME / MAIL_PASSWORD - the capture server has no auth.
```

Envía un correo (un restablecimiento de contraseña, `php artisan tinker` + `Mail::raw(...)`, un job
en cola) y se captura al instante. Cualquier framework o lenguaje funciona igual:
cualquier cosa que pueda enviar SMTP a un puerto de loopback sin autenticación ni TLS.

::: warning No apuntes producción hacia aquí
Es una comodidad de desarrollo sin autenticación ni seguridad de
transporte. Solo escucha en loopback y no está pensado para ser accesible desde una red.
Limita estos ajustes a tu `.env` local.
:::

## Leer el correo capturado desde la CLI {#reading-captured-mail-from-the-cli}

Tres subcomandos cubren el ciclo habitual. Consulta la
[referencia de la CLI de correo](../reference/cli/mail) para el formato exacto de la salida.

```sh
yerd mail list
# ID      FROM                        SUBJECT
# 000003  Example <hi@example.com>    Password Reset
# 000002  shop@acme.test              Your order shipped
# 000001  no-reply@acme.test          Welcome
```

`yerd mail list` imprime una tabla, de más nuevo a más antiguo, con `ID`, `FROM` y `SUBJECT`. Pasa
un id a `yerd mail show` para leer un mensaje:

```sh
yerd mail show 000003
# From:    Example <hi@example.com>
# To:      you@app.test
# Subject: Password Reset
#
# Your OTP is 416063.
```

`show` imprime los encabezados y el **cuerpo de texto**. Un mensaje que solo lleva un
cuerpo HTML (sin parte de texto plano) muestra una breve nota que te remite al visor de la interfaz gráfica,
que sí puede renderizarlo. `yerd mail clear` elimina todos los correos capturados.

::: tip Salida legible por máquinas
Como todos los comandos de `yerd`, los comandos de correo aceptan la opción global `--json` para
scripts: `yerd mail list --json` emite los metadatos de los correos capturados como JSON, y
`yerd mail show <id> --json` emite el mensaje completo decodificado (encabezados y ambos
cuerpos).
:::

## El visor {#the-viewer}

El lector de la página **Correo** de la [app de escritorio](./desktop-app) y de la
ventana independiente **Correos** (que se abre con el botón para separar de la página Correo, la
insignia de no leídos de la barra lateral, el elemento **Correo** de la bandeja o ⇧⌘M) decodifica cada mensaje por
ti: un cuerpo **HTML** renderizado en la pestaña **Vista previa**, el código HTML original como texto en
**HTML**, el cuerpo de texto plano en **Texto** y todos los encabezados en **Encabezados**. Desde la interfaz gráfica puedes leer, eliminar mensajes
individuales, borrarlo todo, abrir **archivos adjuntos** y seguir enlaces **http(s) /
mailto / tel** tanto en cuerpos HTML como de texto plano (se abren en el navegador /
gestor de tu sistema operativo).

<ThemedImage light="/images/mails-light.webp" dark="/images/mails-dark.webp" alt="La ventana independiente Correos con un correo de restablecimiento de contraseña abierto" />

El cuerpo HTML se sanea con **DOMPurify** y se renderiza en un **Shadow DOM**
dentro del lector (así los clics en enlaces funcionan de forma fiable en WKWebView de macOS). Los enlaces
`http(s)` / `mailto` / `tel` que se pueden abrir se marcan y se abren con el navegador /
gestor del sistema operativo; los enlaces `#section` internos desplazan el mensaje, y cualquier otro enlace no hace
nada, así que un mensaje nunca puede hacer navegar a la app. El mensaje queda contenido en
su panel: sus estilos no pueden posicionar nada sobre el resto de la ventana.
Las imágenes en línea referenciadas con `cid:` se incrustan como URL `data:`.
Las imágenes remotas, las hojas de estilo, los fondos CSS (incluido `image-set()`) y los
atributos `background` de las tablas (p. ej., un logo servido por `https://`) se **bloquean
por defecto**, para que el simple hecho de abrir un mensaje no pueda avisar a nadie. Los locales siempre
se cargan: cualquier cosa en tu TLD de Yerd (un logo en `https://shop.test/logo.png`),
`localhost` o una dirección de loopback la sirve tu propia máquina. Una barra junto a las
pestañas indica qué se ha bloqueado (por ejemplo, "1 imagen remota bloqueada"); usa **Cargar**
cuando lo quieras ver y **Ocultar** para volver a bloquearlo. La pestaña **Encabezados** lista esas
URL bajo **Contenido remoto**.

Con la **Vista previa** abierta, un selector **Auto / Claro / Oscuro** junto a las pestañas
cambia cómo se muestra el propio mensaje, nunca el tema de la app, y se
recuerda. **Auto** sigue a tu sistema; **Claro** y **Oscuro** aplican los estilos claros u
oscuros del propio mensaje. Un mensaje sin estilos oscuros se ve igual en todos los modos.

<ThemedImage light="/images/mail-headers-light.webp" dark="/images/mail-headers-dark.webp" alt="La pestaña Encabezados de un correo capturado, con todos los encabezados y la imagen de seguimiento bloqueada bajo Contenido remoto" />

Los adjuntos que no van en línea aparecen en una franja bajo el
encabezado del mensaje y se abren con la app predeterminada del sistema operativo; **Eliminar** borra el mensaje
abierto tras una confirmación. Un mensaje cuyo cuerpo no se puede leer (por ejemplo, porque falta
su archivo `.eml`) sigue ofreciendo **Eliminar** en el lector.

## Configuración {#configuration}

Los ajustes de la captura de correo están en tu [archivo de configuración](../reference/configuration), en
una tabla `[mail]`:

```toml
[mail]
enabled = true
port = 2525
```

Ambas claves tienen valor por defecto (activada, puerto `2525`), así que una configuración escrita antes de que existiera la
captura de correo sigue funcionando, y una instalación por defecto no emite ninguna tabla `[mail]`. Normalmente
no la editas a mano; contrólala desde la [app de escritorio](./desktop-app),
que mantiene la configuración sincronizada.

::: warning Los cambios se aplican en el próximo reinicio del demonio
Cambiar el puerto o activar y desactivar la captura se guarda de inmediato, pero se aplica
en el **próximo inicio o reinicio del demonio**: no se vuelve a abrir el puerto en caliente. Ejecuta
`yerd restart daemon` para aplicar un cambio en el momento.
:::

El correo capturado se guarda en el directorio de datos del demonio, en `<data>/mail`: un
archivo `.eml` por mensaje más una caché de metadatos `index.json`. El almacén conserva un
número limitado de mensajes recientes (los más antiguos se descartan al superar el límite) y está
siempre disponible: el correo ya capturado se puede listar y borrar aunque la
captura esté desactivada.

## Consulta también {#see-also}

- [Referencia de la CLI de correo](../reference/cli/mail) - `list`, `show` y `clear` en detalle
- [La app de escritorio](./desktop-app) - donde viven la vista Correo y el visor Correos
- [Referencia de configuración](../reference/configuration) - la tabla `[mail]`
- [El demonio](./daemon) - cómo `yerdd` abre el servidor de captura
- Análisis a fondo para desarrolladores: [yerd-mail](/developer/crates/yerd-mail)
