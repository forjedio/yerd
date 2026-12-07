# Proxies {#proxies}

Un **proxy inverso** pone una dirección `.test` de Yerd delante de un servicio que ya está en ejecución,
así que obtiene el mismo DNS, HTTPS y experiencia en el navegador que un sitio PHP,
sin que Yerd ejecute el servicio. Hay dos formas:

- Un **proxy de host completo** asigna un nuevo host a un servicio: `reverb.test` → un servicio de Reverb,
  Node, Vite o Docker en algún puerto.
- Una **regla de ruta** asigna una ruta *de un sitio existente* a un servicio:
  `myapp.test/app` → un servicio, mientras PHP sigue sirviendo todas las demás rutas de
  `myapp.test`. Es la configuración de mismo origen que necesita Laravel Reverb
  (`wss://myapp.test/app`), así que las cookies y CORS simplemente funcionan.

Las dos formas de `yerd proxy add` se distinguen por el número de argumentos: dos argumentos
crean un proxy de host completo y tres añaden una regla de ruta a un sitio. `yerd proxy edit`
sigue la misma convención para cambiar el destino de un proxy existente.

::: tip ¿Buscas una ruta que apunte a un *archivo*?
Una regla de ruta de proxy reenvía a un servicio independiente en ejecución. Para enviar las URI sin coincidencia
bajo un prefijo a un archivo **dentro del sitio** (un `api/index.php` anidado, o
`index.html` para una SPA de JavaScript), usa [`yerd route`](./routes). Cuando un
sitio tiene ambos en el mismo prefijo, gana la regla de proxy.
:::

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd proxy add <NAME> <URL>` | Crea un proxy de host completo (`<NAME>.test` → `<URL>`). | `yerd proxy add reverb http://localhost:8080` |
| `yerd proxy add <SITE> <PREFIX> <URL>` | Añade una regla de ruta: las peticiones bajo `<PREFIX>` en `<SITE>.test` se reenvían a `<URL>`. | `yerd proxy add myapp /app http://127.0.0.1:8080` |
| `yerd proxy edit <NAME> <URL>` | Cambia el destino de un proxy de host completo; se conservan sus dominios, comodines y HTTPS. | `yerd proxy edit reverb http://localhost:8081` |
| `yerd proxy edit <SITE> <PREFIX> <URL>` | Cambia el destino de una regla de ruta. | `yerd proxy edit myapp /app http://127.0.0.1:8081` |
| `yerd proxy remove <NAME>` | Quita un proxy de host completo. | `yerd proxy remove reverb` |
| `yerd proxy remove <SITE> <PREFIX>` | Quita una regla de ruta de un sitio. | `yerd proxy remove myapp /app` |
| `yerd proxy list` | Lista todos los proxies de host completo y las reglas de ruta de cada sitio. | `yerd proxy list` |

```sh
# Whole-host: front a Reverb server on its own .test domain
yerd proxy add reverb http://localhost:8080
curl http://reverb.test/          # → the Reverb service

# Serve it over HTTPS - a proxy secures exactly like a site
yerd secure reverb
curl https://reverb.test/

# Path rule (the Reverb same-origin case): /app on an existing Laravel site
yerd proxy add myapp /app http://127.0.0.1:8080
# https://myapp.test/        → PHP (Laravel)
# https://myapp.test/app     → Reverb (websockets included)

# Point the path rule at a different port, keeping everything else
yerd proxy edit myapp /app http://127.0.0.1:8081

# List, then remove
yerd proxy list
yerd proxy remove myapp /app
yerd proxy remove reverb
```

Una regla de ruta hereda el TLS de su sitio padre: proteger `myapp` (`yerd secure
myapp`) también protege su regla `/app`. Un proxy de host completo se protege con su propio
nombre (`yerd secure reverb` / `yerd unsecure reverb`), exactamente igual que un sitio.

## Nombres y dominios {#names-and-domains}

El nombre de un proxy de host completo puede llevar **puntos**, de modo que la propia dirección del proxy puede ser un
subdominio. Además de esa dirección, un proxy admite dominios adicionales, subdominios y
comodines exactamente igual que un sitio, con los mismos
comandos [`yerd domain`](./domains): pasa el nombre del proxy donde iría el nombre
de un sitio.

```sh
# A dotted name gives the proxy a subdomain address of its own
yerd proxy add api.account http://127.0.0.1:9011
curl http://api.account.test/

# Extra domains and wildcards, exactly as for a site
yerd proxy add account-dev http://127.0.0.1:48087
yerd domain add account-dev custom-domain.test
yerd domain add account-dev '*.account-dev.test'
yerd domain primary account-dev custom-domain.test
```

`yerd proxy list` muestra los dominios de un proxy personalizado en una línea sangrada debajo
de él, y marca el principal cuando has elegido uno distinto del predeterminado
`<name>.<tld>`. `yerd domain list` sigue siendo solo para sitios.

## Destinos {#upstreams}

La `<URL>` de destino es `http://host:port` o `https://host:port`. El puerto es
obligatorio salvo que sea el predeterminado (`80`/`443`). Para un destino `https://`,
Yerd verifica el certificado de un host público real, pero **omite
la verificación para un host local** (`localhost`, una IP de loopback o privada, o un
nombre `.test`): ahí lo normal son backends de desarrollo con certificados autofirmados.

La ruta de la petición se pasa al destino **sin cambios** (un `proxy_pass` de nginx
sin ruta final), así que el prefijo de una regla de ruta también llega al
destino: `myapp.test/app/foo` → `<URL>/app/foo`. Yerd conserva el
encabezado `Host` original y añade los habituales `X-Forwarded-For`,
`X-Forwarded-Proto`, `X-Forwarded-Host` y `X-Real-IP`. El tráfico de websockets
(`Connection: Upgrade`) se tuneliza, así que Reverb y el HMR de Vite funcionan.

Si el destino está caído, una petición reenviada devuelve **`502 Bad Gateway`** en lugar
de quedarse colgada.

## Cómo se enruta una petición {#how-a-request-routes}

Para un host entrante, Yerd lo resuelve a un sitio o a un proxy de host completo, y luego:

- un **proxy de host completo** reenvía todas las peticiones a su destino (sin PHP);
- un **sitio** con una **regla de ruta** coincidente reenvía esa petición al destino de la
  regla; todas las demás rutas las sirve PHP como siempre. La coincidencia es
  por el prefijo más largo respetando los límites de ruta, así que `/app` coincide con `/app` y `/app/x`
  pero **no** con `/apple`.

Si el nombre de un proxy de host completo choca con el ápex de un sitio real, gana el sitio y
el proxy se descarta. Cualquier **otro** dominio en disputa se resuelve dominio a
dominio: un dominio añadido explícitamente gana a una reclamación sobre un ápex predeterminado, y entre reclamaciones
iguales gana la primera: todos los sitios se consideran antes que cualquier proxy, y
los proxies entre sí en el orden de la configuración. Un proxy que pierde un dominio conserva los
demás. [`yerd doctor`](./diagnostics) informa de cada dominio en disputa con su
ganador y los que lo perdieron.

::: details Validación y protecciones en el cliente
`proxy add` valida la URL de destino y, para una regla de ruta, que el prefijo
empiece por `/`, antes de conectar: un valor mal formado falla con un error de uso
(código de salida `2`). El demonio rechaza un destino que **volvería a entrar en Yerd**:
un host `.test`, o un host de loopback en uno de los puertos de proxy que escucha el propio Yerd. Un
nombre de proxy que choca con un sitio o proxy existente se rechaza porque
"ya existe".

`proxy edit` valida exactamente igual que `add`. Un proxy o una regla de ruta desconocidos
se indican como no encontrados, y una edición rechazada deja el destino existente
como estaba. Las reglas que gestiona un servicio (como el `/app` de Reverb) siguen el
puerto del servicio y no se pueden editar directamente; usa `yerd service set-port <service> <port>`
en su lugar. `proxy list` las marca como `(gestionado por <service>)`.
:::

## Consulta también {#see-also}

- [HTTPS y certificados](../../guide/https): cómo `secure` emite un certificado de confianza.
- [Proxies inversos](../../guide/proxies): el recorrido a nivel de guía.
- [Dominios](./domains): da a un proxy o sitio más nombres `.test`.
- [Encabezados de respuesta](./headers): añade encabezados como `Access-Control-Allow-Origin` a un proxy de host completo.
