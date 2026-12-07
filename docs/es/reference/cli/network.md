# Red {#network}

`yerd network proxy` controla el proxy HTTP saliente que usa Yerd para sus
propias descargas, las comprobaciones de actualizaciones y las herramientas que
ejecuta. Consulta la [guía del proxy saliente](/es/guide/corporate-networks) para
ver cómo funcionan la detección, la lista de exclusiones y las credenciales.

## Comandos {#commands}

| Comando | Descripción |
| --- | --- |
| `yerd network proxy status` | Muestra el modo, el proxy en uso (con la contraseña ocultada) y de dónde viene, y la lista de exclusiones. |
| `yerd network proxy set <URL> [--https <URL>] [--no-proxy <HOSTS>]` | Usa un proxy manual. HTTPS usa el mismo proxy salvo que se indique `--https`. `--no-proxy` acepta una lista separada por comas y sustituye tus entradas de exclusión. |
| `yerd network proxy system` | Detecta el proxy automáticamente (el valor por defecto). Las URL manuales guardadas se conservan. |
| `yerd network proxy off` | Conecta directamente, ignorando las variables de entorno de proxy. Las URL manuales guardadas se conservan. |
| `yerd network proxy test` | Vuelve a detectar el proxy (incluido tu shell de inicio de sesión) y descarga `https://files.yerd.app/latest.json` a través de él. Sale con `1` si falla. |

Todos los comandos aceptan `--json`, que imprime la respuesta del demonio como
JSON.

## Ejemplos {#examples}

```sh
yerd network proxy set http://proxy.corp:3128 --no-proxy corp.com,10.0.0.0/8
yerd network proxy set http://alice:s3cret@proxy.corp:3128
yerd network proxy set http://127.0.0.1:3128      # a local px or cntlm
yerd network proxy status
yerd network proxy test
```

`URL` es `http://` o `https://`, con un `user:password@` y un puerto opcionales.
El esquema por defecto es `http` y el puerto, 80 o 443. Se rechazan las rutas, las
consultas y las URL SOCKS.
