# Encabezados de respuesta {#response-headers}

Un **encabezado de respuesta** es un nombre y un valor que Yerd añade a cada respuesta que sirve un sitio
o un [proxy de host completo](./proxies). El motivo habitual es CORS: un frontend en
`app.test` que llama a una API en `api.test` necesita que la API responda con
`Access-Control-Allow-Origin`.

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd header set <SITE> <NAME> <VALUE>` | Define un encabezado en cada respuesta del sitio o del proxy de host completo. Definir un nombre que ya existe lo sustituye. | `yerd header set api Access-Control-Allow-Origin https://app.test` |
| `yerd header remove <SITE> <NAME>` | Quita un encabezado por su nombre (sin distinguir mayúsculas). | `yerd header remove api Access-Control-Allow-Origin` |
| `yerd header list [SITE]` | Lista los encabezados de respuesta personalizados, opcionalmente de un solo sitio o proxy. | `yerd header list api` |

`<SITE>` es el nombre de un sitio o de un proxy de host completo (funcionan nombres con puntos como
`api.account`). Si se enlaza o estaciona un sitio con el mismo nombre que un
proxy, el sitio se queda con el nombre: los comandos llegan entonces al sitio, y los
encabezados guardados del proxy quedan ocultos hasta que el sitio desaparezca.

```sh
# A frontend on app.test calling a backend on api.test
yerd header set api Access-Control-Allow-Origin https://app.test
yerd header set api Access-Control-Allow-Credentials true
curl -sI http://api.test/ | grep -i access-control

yerd header list api
yerd header remove api access-control-allow-credentials
```

Los valores con espacios necesitan comillas en el shell:
`yerd header set api Access-Control-Allow-Headers "Content-Type, Authorization"`.

## Cómo se aplican los encabezados {#how-headers-are-applied}

Un encabezado configurado **sustituye** a cualquier encabezado con el mismo nombre que ya tenga la
respuesta, así que aparece exactamente una vez con tu valor. Se aplica a cada
respuesta que Yerd produce para el sitio, en cada dominio al que responde el sitio y
a través de un túnel público de compartición:

- respuestas de PHP, sea cual sea su estado (incluidos los `404` de la propia app y sus
  respuestas a peticiones `OPTIONS`);
- archivos estáticos y páginas de índice de directorio;
- las páginas de error propias de Yerd para el sitio, como el `500` que se muestra cuando no se
  puede contactar con PHP;
- las redirecciones de Yerd, incluida la redirección de HTTP a HTTPS de un sitio protegido;
- los handshakes de WebSocket.

La solicitud de contraseña `401` de un [enlace compartido protegido con contraseña](../../guide/sharing#password-protection)
recibe solo tus encabezados `Access-Control-*`, para que un llamante de otro origen pueda leer
el `401`; todos los demás encabezados quedan tras la contraseña. Una petición de comprobación previa de CORS
(`OPTIONS`) se envía sin credenciales, así que en un enlace compartido protegido sigue
recibiendo el `401` y el navegador bloquea la petición.

Las respuestas que una [regla de ruta de proxy](./proxies) reenvía a un servicio independiente
no se tocan. En un enlace compartido protegido con contraseña, a todas las respuestas, incluidas las de las reglas de ruta
de proxy, se les ajustan los encabezados de caché para que la CDN del enlace compartido nunca las guarde.
Yerd tampoco responde nunca por sí mismo a una petición de comprobación previa de CORS (`OPTIONS`); la responde tu app,
y los encabezados configurados se añaden a esa respuesta.

::: warning Configura CORS en un solo sitio
Como un encabezado configurado sustituye al valor de la propia app, una app que ya
define el mismo encabezado (por ejemplo, el middleware `HandleCors` de Laravel que define
`Access-Control-Allow-Origin`) ve su valor sustituido. Elige Yerd o la
app como el lugar donde se configura CORS, no ambos.
:::

## Proxies de host completo {#whole-host-proxies}

Un [proxy de host completo](./proxies) acepta encabezados de la misma forma, por ejemplo un servidor de desarrollo de Vite
o de Node en `frontend.test` al que llama otro sitio local:

```sh
yerd proxy add frontend http://localhost:5173
yerd header set frontend Access-Control-Allow-Origin https://app.test
curl -sI http://frontend.test/ | grep -i access-control
```

El encabezado se añade a cada respuesta del proxy, en cada dominio, alias
y comodín al que responde: las propias respuestas del destino sea cual sea su estado,
el `502` que Yerd devuelve cuando el destino está caído, la redirección de HTTP a HTTPS de
un proxy protegido y los handshakes de WebSocket. Un encabezado con el mismo nombre enviado por el
destino se sustituye. Las reglas de validación de abajo son las mismas que para un sitio.
Quitar el proxy quita sus encabezados.

## Validación {#validation}

El nombre debe ser un nombre de encabezado HTTP válido, y el valor no puede estar vacío ni
contener caracteres de control (se permite un tabulador); se recortan los espacios de alrededor.
Se rechazan los encabezados que gestiona el propio Yerd: `Connection`, `Keep-Alive`,
`Transfer-Encoding`, `Upgrade`, `TE`, `Trailer`, `Content-Length`, `Host` y
cualquier nombre que empiece por `Proxy-`. También aquellos cuya sustitución rompería
la respuesta: `Set-Cookie` (eliminaría todas las cookies que define la app),
`Content-Encoding` y `Content-Range` (describen los bytes del cuerpo) y
`Location` (secuestraría las redirecciones).

## Dónde se guardan los encabezados {#where-headers-are-stored}

En la tabla `[response_headers]` de `yerd.toml` (esquema v25+), con el nombre del sitio como clave
para los sitios enlazados y la raíz de documentos para los estacionados, la misma división que usa
[`yerd route`](./routes). Los encabezados de los proxies de host completo (esquema v33+) están
bajo `[response_headers.proxy]`, con el nombre del proxy como clave. Los encabezados sobreviven a que un sitio se enlace o desenlace,
y se eliminan cuando se desestaciona su raíz estacionada. Los cambios se aplican de inmediato; no
hace falta reiniciar.
