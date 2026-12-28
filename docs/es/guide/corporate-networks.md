# Proxy saliente {#outbound-proxy}

En una red corporativa, el tráfico hacia internet a menudo tiene que pasar por un proxy HTTP. Yerd hace sus propias peticiones salientes (descargar PHP, Node, pnpm, Bun, Composer, motores de servicios, cloudflared, ngrok y zrok, buscar actualizaciones, crear sitios) y puede enviarlas todas a través de un proxy.

## Modos {#modes}

| Modo | Qué hace Yerd |
| --- | --- |
| **Sistema** (predeterminado; **Detectar automáticamente** en la app) | Detecta el proxy automáticamente (ver abajo). |
| **Manual** (**Proxy manual**) | Usa las URL de proxy que introduces. |
| **Desactivado** (**Sin proxy**) | Se conecta directamente e ignora cualquier variable de entorno de proxy. |

Cambia de modo desde **Ajustes ▸ Red** en la app de escritorio, o con la CLI:

```sh
yerd network proxy status                          # mode, proxy in use, where it came from
yerd network proxy set http://proxy.corp:3128      # manual proxy for HTTP and HTTPS
yerd network proxy set http://a:3128 --https http://b:3129 --no-proxy corp.com,10.0.0.0/8
yerd network proxy system                          # back to automatic detection
yerd network proxy off                             # direct connections only
yerd network proxy test                            # fetch Yerd's release manifest through the proxy
```

## Cómo detecta el proxy el modo Sistema {#how-system-mode-detects-the-proxy}

Yerd revisa estas fuentes en orden y usa la primera que indique un proxy:

1. **El propio entorno del demonio**: `http_proxy`, `https_proxy`, `all_proxy` y `no_proxy`, en minúsculas o mayúsculas (ganan las minúsculas). `all_proxy` solo rellena un esquema que no esté definido de otra forma.
2. **Los ajustes del sistema operativo**: en macOS, **Ajustes del Sistema ▸ Red ▸ Proxies** (Proxy web y Proxy web seguro, más la lista de exclusiones), o los ajustes de proxy de GNOME en Linux (`gsettings org.gnome.system.proxy`).
3. **Tu shell de inicio de sesión**: las variables `*_proxy` exportadas por los archivos de arranque de tu shell (`~/.zshrc`, `~/.bashrc`, `~/.config/fish/config.fish`, ...).

La fuente ganadora se muestra en `yerd network proxy status` y en la tarjeta Red, por ejemplo `http://proxy.corp:8080 (macOS System Settings)`.

El entorno y los ajustes del sistema operativo se vuelven a leer como mucho una vez por minuto, así que una VPN que cambia el proxy del sistema se detecta en aproximadamente un minuto. Tu shell de inicio de sesión solo se lee cuando Yerd arranca, cuando guardas los ajustes de red y cuando ejecutas una prueba de conexión.

::: tip ¿Has cambiado las exportaciones de proxy de tu shell?
Después de editar las variables de proxy en los archivos de arranque de tu shell, pulsa **Probar conexión** en la tarjeta Red (o ejecuta `yerd network proxy test`), o reinicia Yerd, para que vuelva a leerlas.
:::

Los ajustes de proxy de KDE no se leen; configura el proxy manualmente en su lugar.

## Qué pasa por el proxy {#what-goes-through-the-proxy}

- Toda descarga y comprobación de actualizaciones que hace el demonio: PHP (incluidas las compilaciones antiguas y las extensiones), Node, pnpm, Bun, Composer, los motores de servicios (incluidos MongoDB y `mongosh` desde los propios servidores y feeds de MongoDB, ClickHouse desde sus versiones en GitHub: `api.github.com`, `github.com` y `release-assets.githubusercontent.com`, y Elasticsearch desde Elastic: `artifacts-api.elastic.co` y `artifacts.elastic.co`), cloudflared, ngrok, zrok, la lista de versiones de WordPress, la autoactualización de Yerd y las llamadas a la API de Cloudflare detrás de los túneles con nombre.
- Las herramientas que el demonio ejecuta al crear sitios o instalar herramientas: Composer, el instalador de Laravel, WP-CLI, npm, pnpm, Bun y git reciben `HTTP_PROXY`, `HTTPS_PROXY`, `NO_PROXY` (en ambas formas) y `NODE_USE_ENV_PROXY=1`.
- Los comandos del directorio bin de Yerd (`php`, `composer`, `laravel`, `wp`, `node`, `npm`, `npx`, `pnpm`, `pnpx`, `bun`, `bunx`, `ngrok`, `zrok2` y `mongosh`) cuando los ejecutas tú. Yerd escribe el proxy resuelto en `network.env` en su directorio de datos y estos comandos lo aplican, **pero solo cuando tu shell no indica un proxy propio**. Si cualquiera de `http_proxy`, `https_proxy` o `all_proxy` (en cualquier forma) está definida en tu entorno, Yerd no añade nada y gana tu configuración. Si solo defines `no_proxy`, Yerd sigue añadiendo su proxy y define tanto `no_proxy` como `NO_PROXY` con tus entradas seguidas de las suyas (loopback y `.test`), así que tu lista de exclusiones se conserva.

Ejecutar el agente de ngrok a través de un proxy es una función de pago de ngrok: en un plan gratuito, `ngrok` se niega a arrancar (`ERR_NGROK_9009`) en cuanto Yerd aplica un proxy. El plan gratuito necesita una conexión directa a ngrok: pon el modo de proxy en Desactivado en una red que deje salir a ngrok sin proxy. Definir tus propias variables de proxy en el shell no ayuda, ya que ngrok sigue pasando por un proxy.

El código PHP de tus propios sitios (las peticiones que hace la app que estás desarrollando) no se modifica.

## Lista de exclusiones {#bypass-list}

Algunos hosts siempre se alcanzan directamente: `localhost`, `127.0.0.1`, `127.0.0.0/8`, `::1` y todos los sitios de tu TLD de Yerd (`.test`). Tus propias entradas de exclusión se añaden a estas, junto con las entradas de la fuente detectada (por ejemplo, la lista de macOS "Omitir la configuración proxy para estos hosts y dominios").

Las entradas se normalizan a una forma que entienden curl, Node y Composer:

| Introduces | Yerd usa |
| --- | --- |
| `corp.com` | `corp.com` (el dominio y todos sus subdominios) |
| `*.corp.com` | `.corp.com` (el dominio y todos sus subdominios) |
| `.corp.com` | `.corp.com` (se mantiene tal cual) |
| `intranet` | `intranet` |
| `169.254/16` | `169.254.0.0/16` |
| `host.corp:8080` | `host.corp` (se descartan los puertos) |

La casilla **Excluir nombres simples de host** de macOS no se aplica; añade esos nombres a la lista de exclusiones si los necesitas.

## Credenciales {#credentials}

Los proxies que usan autenticación **Basic** funcionan poniendo el nombre de usuario y la contraseña en la URL:

```sh
yerd network proxy set http://alice:s3cret@proxy.corp:3128
```

Codifica con porcentaje los caracteres especiales de la contraseña (`@` como `%40`, `:` como `%3A`, `/` como `%2F`). La URL se guarda en `yerd.toml`, que Yerd escribe legible solo por tu usuario. En todos los demás sitios (`status`, la app de escritorio, los registros, los mensajes de error) la contraseña se muestra como `***`.

Cuando editas los ajustes en la app, el campo de contraseña sigue mostrando `***`; guardar sin cambiar el host conserva la contraseña guardada. Si cambias el esquema, el usuario, el host o el puerto, vuelve a introducir la contraseña.

No se leen las credenciales de los Ajustes del Sistema de macOS (guardadas en el llavero) ni de GNOME. Si tu proxy necesita contraseña, usa el modo Manual.

## Archivos PAC, NTLM y Kerberos {#pac-files-ntlm-and-kerberos}

Yerd no evalúa scripts de configuración automática de proxy (PAC) ni WPAD, y no admite autenticación NTLM, Kerberos ni Negotiate. En esas configuraciones, ejecuta un pequeño proxy local que sí lo haga y apunta Yerd hacia él:

- [px](https://github.com/genotrance/px) gestiona PAC y NTLM/Kerberos y escucha en `127.0.0.1:3128` por defecto.
- [cntlm](https://cntlm.sourceforge.net/) gestiona NTLM.

```sh
yerd network proxy set http://127.0.0.1:3128
```

Cuando el modo Sistema encuentra un script PAC o WPAD pero ningún proxy fijo, `yerd doctor` indica `OutboundProxyPacUnsupported`.

Los proxies SOCKS no son compatibles.

## Certificados corporativos {#corporate-certificates}

Muchos proxies corporativos inspeccionan el HTTPS con su propio certificado raíz. Yerd confía en los certificados en los que confía tu sistema operativo, así que una vez que TI ha instalado esa raíz en el almacén del sistema, las descargas a través del proxy funcionan sin configuración adicional.

## Túneles de Cloudflare {#cloudflare-tunnels}

Compartir un sitio con `yerd tunnel` usa cloudflared, cuya conexión con el edge de Cloudflare nunca pasa por un proxy HTTP, así que los túneles necesitan acceso saliente directo. Los comandos de gestión de cloudflared (`tunnel login`, `tunnel
create`, `tunnel route`) tampoco reciben todavía los ajustes de proxy. La descarga de cloudflared y las consultas a la API de Cloudflare que hace el propio Yerd sí usan el proxy.

## Solución de problemas {#troubleshooting}

- `yerd network proxy test` vuelve a detectar el proxy y descarga a través de él el manifiesto de versiones de Yerd, mostrando el estado HTTP y la ruta que siguió. Termina con estado 1 si falla.
- `yerd doctor` avisa con `OutboundProxyUnreachable` cuando el proxy en uso no acepta conexiones.
- `yerd network proxy off` desactiva la función de inmediato si un proxy detectado es incorrecto.
