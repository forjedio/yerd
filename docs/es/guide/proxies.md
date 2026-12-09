# Proxies inversos {#reverse-proxies}

Yerd puede poner una dirección `.test` delante de un servicio que no ejecuta él mismo: un
servidor de Reverb, un servidor de desarrollo de Node o Vite, un contenedor de Docker, cualquier cosa que ya
escuche en un puerto. El servicio obtiene el DNS de Yerd, su HTTPS de confianza y un nombre de host
`.test` limpio, sin configuración adicional en el lado del servicio.

Hay dos formas, y para trabajar con Laravel normalmente querrás la segunda:

- Un **proxy de host completo** da a un servicio su propio nombre de host: `reverb.test` → un
  servicio en `localhost:8080`.
- Una **regla de ruta** dirige una ruta *de un sitio existente* a un servicio:
  `myapp.test/app` → un servicio, mientras PHP sigue sirviendo todas las demás rutas de `myapp.test`.
  Así todo queda en el **mismo origen**, que es justo lo que
  necesita Laravel Reverb (`wss://myapp.test/app`) para que las cookies y CORS funcionen sin
  un segundo dominio.

A diferencia de [Herd](https://herd.laravel.com), que escribe un vhost de nginx, el
proxy de Yerd está integrado en su propio recorrido de peticiones: no hay nada que configurar ni
servidor web que recargar.

## Proxies de host completo {#whole-host-proxies}

Apunta un nuevo host `.test` a un servicio en ejecución:

```sh
yerd proxy add reverb http://localhost:8080
```

Ahora `http://reverb.test/` llega al servicio. Sírvelo por HTTPS igual que
harías con un sitio; un proxy se protege con su propio nombre:

```sh
yerd secure reverb
# https://reverb.test/  (trusted cert, HTTP redirects to HTTPS)
```

Apúntalo a otro destino con `yerd proxy edit reverb http://localhost:8081`.
Sus dominios adicionales, comodines y ajuste de HTTPS se quedan como están. Quítalo con
`yerd proxy remove reverb`.

### Nombres y dominios adicionales {#names-and-extra-domains}

El nombre de un proxy puede **llevar puntos**, así que su propia dirección puede ser un subdominio:

```sh
yerd proxy add api.account http://127.0.0.1:9011
# http://api.account.test/
```

Además de esa dirección, un proxy de host completo admite dominios adicionales, subdominios y
comodines exactamente igual que un sitio, mediante los mismos comandos [`yerd domain`](../reference/cli/domains),
con el nombre del proxy donde iría el nombre de un sitio:

```sh
yerd proxy add account-dev http://127.0.0.1:48087
yerd domain add account-dev custom-domain.test
yerd domain add account-dev '*.account-dev.test'
yerd domain primary account-dev custom-domain.test
```

`yerd proxy list` muestra debajo de un proxy personalizado sus dominios y marca el
principal; `yerd domain list` sigue siendo solo para sitios. En la app de escritorio, los mismos controles
son la tarjeta **Dominios** del inspector de un proxy en la página Proxies.

<ThemedImage light="/images/proxies-light.webp" dark="/images/proxies-dark.webp" alt="La página Proxies: proxies de dominio completo y rutas de sitios, con la ruta de un proxy (Reenviar a con su botón Editar), el interruptor de HTTPS y los dominios en el inspector" />

Un dominio solo puede reclamarlo un sitio o un proxy. Si dos reclaman el mismo,
se tiene en cuenta cada **sitio** antes que cualquier proxy, y un dominio añadido explícitamente
gana a la reclamación de un dominio raíz predeterminado; un proxy que pierde un dominio conserva los
demás, y [`yerd doctor`](../reference/cli/diagnostics) informa de cada dominio en disputa
con su ganador.

## Reglas de ruta (el caso de Reverb) {#path-rules-the-reverb-case}

Asocia una ruta a un sitio existente. Supongamos que `myapp` es una app Laravel y Reverb se
ejecuta en `:8080`:

```sh
yerd proxy add myapp /app http://127.0.0.1:8080
```

- `https://myapp.test/` y todo lo demás → **PHP** (Laravel), sin cambios.
- `https://myapp.test/app` (y `/app/...`) → **Reverb**, websockets incluidos.

La regla hereda el TLS del sitio, así que en cuanto `myapp` está protegido, la ruta `/app` también
lo está: tu cliente JS se conecta a `wss://myapp.test/app` en el mismo origen. La
ruta completa se pasa al destino sin cambios (`/app/...` llega a
Reverb como `/app/...`), que es lo que Reverb espera.

Apunta una regla a otro destino con
`yerd proxy edit myapp /app http://127.0.0.1:8081`; el sitio y la ruta se quedan
como están. Las reglas que gestiona un servicio (como la regla `/app` que añade el servicio
Reverb de un sitio) siguen el puerto del servicio y no se pueden editar directamente: cámbialo
con `yerd service set-port reverb:myapp <port>`. Quita una regla con
`yerd proxy remove myapp /app`.

En la app de escritorio, **Nuevo proxy** en la página Proxies añade cualquiera de las dos formas: elige
**Un dominio completo** o **Una ruta de un sitio**, luego el nombre o el sitio y la ruta,
y el destino.

<ThemedImage light="/images/proxies-new-light.webp" dark="/images/proxies-new-dark.webp" alt="El diálogo Nuevo proxy en modo Una ruta de un sitio, reenviando invoicing.test/app a 127.0.0.1:8081" />

Para cambiar el destino de un proxy o una ruta existente, selecciónalo y usa el
botón **Editar** de su fila "Reenviar a" en el inspector. El diálogo admite la
misma dirección `http://` que Nuevo proxy, y **Guardar** sigue desactivado hasta que la
dirección cambia de verdad. Una ruta que gestiona un servicio muestra "Gestionado por" en lugar
del botón.

<ThemedImage light="/images/proxies-edit-light.webp" dark="/images/proxies-edit-dark.webp" alt="El diálogo Editar destino de account.test, cambiando su dirección Reenviar a de 127.0.0.1:48087 a 127.0.0.1:48088" />

## Destinos y encabezados {#upstreams-and-headers}

El destino es `http://host:port` o `https://host:port`. En la app de escritorio,
si falta el esquema se entiende `http://`, y un puerto a secas (`3000`) significa ese puerto en
`127.0.0.1`. Para un destino `https://`, Yerd verifica el certificado de un host público real, pero **omite
la verificación para un host local** (`localhost`, una IP de loopback o privada, o un nombre
`.test`): ahí lo normal son backends de desarrollo con certificados autofirmados.

Yerd conserva el encabezado `Host` original (muchos destinos eligen el vhost según él) y
añade `X-Forwarded-For`, `X-Forwarded-Proto`, `X-Forwarded-Host` y `X-Real-IP`.
Las actualizaciones a websocket se transmiten por el túnel. Si el destino está caído, la petición
devuelve **`502 Bad Gateway`** en lugar de quedarse colgada.

::: warning No puedes hacer proxy hacia el propio Yerd
Un destino que apunta de vuelta a Yerd (un host `.test`, o `localhost` en el puerto
en el que escucha el propio proxy de Yerd) se rechaza, porque entraría en un bucle infinito.
Apunta el destino al puerto real del servicio. En modo sin root Yerd usa
`8080`/`8443`, así que un servidor de desarrollo en uno de esos puertos tendrá que cambiar.
:::

## Encabezados de respuesta {#response-headers}

Un proxy de host completo puede añadir sus propios encabezados de respuesta, igual que
[un sitio](./sites#response-headers). El caso habitual es CORS para un servidor de desarrollo
de frontend o una app de Node a la que llama otro sitio local. El nombre de un sitio tiene
prioridad sobre el de un proxy: si un sitio también se llama `frontend`, el comando de abajo
cambia los encabezados de ese sitio, y no se puede llegar al proxy con este nombre hasta
que se quite o se renombre el sitio.

```sh
yerd header set frontend Access-Control-Allow-Origin https://app.test
```

El encabezado se añade a todas las respuestas del proxy, en todos sus dominios: las
respuestas del destino, el `502` de Yerd cuando el destino está caído, la redirección a
HTTPS y los handshakes de WebSocket. Un encabezado del mismo nombre que venga del destino se
sustituye. En la app de escritorio, el inspector de un proxy de dominio completo tiene una
tarjeta **Encabezados de respuesta** con **Añadir encabezado**, **Editar** y **Quitar**. Las reglas
de ruta no admiten encabezados. Consulta [Encabezados de respuesta](../reference/cli/headers) para
las reglas de validación.

<ThemedImage light="/images/proxies-header-dialog-light.webp" dark="/images/proxies-header-dialog-dark.webp" alt="El diálogo Añadir encabezado de respuesta del proxy frontend.test, con el nombre Access-Control-Allow-Origin y el valor https://app.test" />

## Ver lo que está configurado {#listing-what-s-configured}

```sh
yerd proxy list
```

muestra todos los proxies de host completo y todas las reglas de ruta por sitio. `yerd --json proxy
list` da los mismos datos en JSON para scripts o para la app de escritorio.

Para todos los comandos, opciones y reglas de validación, consulta la
[referencia de la CLI de Proxies](../reference/cli/proxies).
