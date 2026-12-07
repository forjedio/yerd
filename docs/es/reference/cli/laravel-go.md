# Laravel Go {#laravel-go}

`yerd laravel-go` crea sitios de [Laravel Go](../../guide/laravel-go) y
controla cómo los sirve Yerd: si Yerd ejecuta por ti el servidor de desarrollo de la app, y cómo son el puerto,
la configuración y el Go del sitio. Yerd la ejecuta por defecto en todos los sitios detectados, así que
`off` solo hace falta para ejecutar la app tú mismo.

## Sinopsis {#synopsis}

```sh
yerd laravel-go new <NAME> [--path DIR] [--database sqlite|postgres|mysql] [--secure]
yerd laravel-go on <SITE>
yerd laravel-go off <SITE>
yerd laravel-go status <SITE>
```

| Comando | Descripción |
| --- | --- |
| `yerd laravel-go new <NAME>` | Crea una nueva app de Laravel Go con la CLI oficial de Laravel y la sirve. Consulta [Crear un sitio](#create-a-site). |
| `yerd laravel-go on <SITE>` | Vuelve a añadir el proceso `laravel-go` del sitio, que con la primera petición ejecuta `npm install` si falta `node_modules` y luego `SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev` en la carpeta del sitio. También sincroniza un `APP_URL=` activo en el `.env` del sitio. |
| `yerd laravel-go off <SITE>` | Quita el proceso `laravel-go` (deteniéndolo) y lo mantiene desactivado entre reescaneos y reinicios. Después ejecuta la app tú mismo. |
| `yerd laravel-go status <SITE>` | Muestra el puerto del sitio, si Yerd ejecuta la app, el comando manual, una línea cuando Go falta, es demasiado antiguo o no se puede comprobar, y un aviso cuando `bootstrap/app.go` no tiene ninguna línea `m.Proxies`. |

`on` sustituye un proceso `laravel-go` existente por uno con el puerto actual. `off` en un
sitio sin el proceso tiene éxito y no cambia nada.

```sh
$ yerd laravel-go status shop
shop: Laravel Go app on 127.0.0.1:8101
Go needs attention: Go 1.26.1 installed at /usr/local/go/bin/go, needs 1.27 or newer. Run `yerd install tool go`, or click Install Go on the Go card in Yerd's Tooling; Yerd's Go goes ahead of it on the PATH.

Yerd runs `npm run dev` on the first request (process laravel-go), after a one-time `npm install` when node_modules is missing. Run it yourself instead: yerd laravel-go off shop

warning: bootstrap/app.go doesn't set m.Proxies, so the app ignores Yerd's X-Forwarded-* headers and builds http:// URLs on HTTPS. Add inside the Middleware func:
  m.Proxies = []string{"127.0.0.1", "::1"}
```

`status` ejecuta la misma comprobación de Go que Yerd hace antes de iniciar el proceso; consulta
[Go 1.27](../../guide/laravel-go#go-1-27) para ver todos los mensajes.

`--json` imprime la respuesta del demonio: `on` y `off` responden `{"type":"ok"}`, y
`status` responde

```json
{
  "type": "laravel_go_status",
  "status": {
    "site": "shop",
    "port": 8101,
    "managed": true,
    "manual_command": "SERVER_HOST=127.0.0.1 SERVER_PORT=8101 npm run dev",
    "trust_proxies_hint": "m.Proxies = []string{\"127.0.0.1\", \"::1\"}",
    "go_problem": "Go 1.26.1 installed at /usr/local/go/bin/go, needs 1.27 or newer. ..."
  }
}
```

`trust_proxies_hint` se omite cuando `bootstrap/app.go` define `m.Proxies` o
no se puede leer, y `go_problem` cuando Go está bien.

## Crear un sitio {#create-a-site}

`yerd laravel-go new <NAME>` ejecuta `laravel new <NAME> --go` en la carpeta
de destino, conecta la app a la base de datos elegida, ejecuta `laravel migrate` y
registra el sitio. Imprime el registro del trabajo mientras se ejecuta. `<NAME>` es el nombre de la app y
del sitio: una letra, seguida de letras, dígitos o `-`; se pasa a minúsculas, así que `Shop`
crea `shop`. Necesita Go 1.27 o posterior y, si ya hay uno instalado, Laravel
CLI 0.5.0 o posterior; la última versión de Laravel CLI se descarga en el primer uso.

| Opción | Predeterminado | Descripción |
| --- | --- | --- |
| `--path <DIR>` | el directorio actual | La carpeta en la que crear el proyecto. Una carpeta estacionada lo sirve automáticamente; cualquier otra carpeta lo enlaza. |
| `--database <DB>` | `sqlite` | `sqlite`, `postgres` o `mysql`. `postgres` y `mysql` instalan e inician el servicio de Yerd cuando hace falta y crean una base de datos con el nombre del sitio. `sqlite` y `mysql` cambian el driver en `bootstrap/app.go` y ejecutan `go mod tidy`. |
| `--secure` | desactivado | Sirve el nuevo sitio por HTTPS. |

```sh
$ yerd laravel-go new storefront --path ~/Sites --database mysql
Creating storefront in /Users/me/Sites
$ laravel new storefront --go
...
$ go mod tidy
...
$ laravel migrate --no-interaction
...
serving http://storefront.test
```

`--json` imprime un objeto, `{"state", "log", "error"}`, cuando termina el trabajo, y
la misma forma cuando el nombre no es válido o la carpeta no se puede resolver. El
comando sale con `0` cuando se crea el sitio, `1` cuando el trabajo falla o se
cancela, y `2` cuando el nombre no es válido o la carpeta no se puede resolver.

Ctrl-C pide a Yerd que cancele la creación y sigue observándola. Si se cancela antes de que
`laravel migrate` termine, la creación se detiene y se eliminan la nueva carpeta y cualquier
base de datos que haya creado (salida `1`). Una vez terminada la migración, la
cancelación llega tarde: Yerd registra igualmente el sitio y define `APP_URL`, y el
comando sale con `0`. Un segundo Ctrl-C deja de esperar (salida `130`); la creación
continúa en segundo plano en cualquier caso.

## Errores {#errors}

| Situación | Error |
| --- | --- |
| El sitio no existe o no es un sitio de Laravel Go | `not_found`: "`<site>` no es un sitio Laravel Go". |
| `on` cuando otro proceso del sitio ya espera en su puerto | `invalid_path`: "el proceso `<name>` ya espera en el puerto `<port>`; elimínalo o vuelve a llamarlo laravel-go". |
| Un nombre de sitio no válido | Error de uso (código de salida `2`), antes de contactar con el demonio. |
| `new` con un nombre que no empieza por una letra, o que usa caracteres distintos de letras, dígitos y `-` | Error de uso (código de salida `2`), antes de contactar con el demonio: "Laravel Go app names must start with a letter ...". |
| `new` sin Go | "Go no está instalado. Laravel Go necesita Go 1.27 o posterior: haz clic en Instalar Go en Nuevo sitio o en la tarjeta de Go en Herramientas, o ejecuta `yerd install tool go`." |
| `new` con Go anterior a 1.27 | "Go `<version>` está instalado, pero se necesita 1.27 o posterior: ..." indicando Actualizar Go (el Go de Yerd) o Instalar Go (tu propio Go) y `yerd install tool go`. Una versión de Go desconocida o un `PATH` de inicio de sesión ilegible se rechazan de la misma forma. |
| `new` con un Laravel CLI anterior a 0.5.0 | "Laravel CLI `<version>` está instalado, pero Laravel Go necesita 0.5.0 o posterior: haz clic en Actualizar Laravel CLI en Nuevo sitio, o ejecuta `yerd install tool laravel-cli` (o usa Actualizar en la fila de Laravel CLI en Herramientas de Yerd cuando muestre una actualización)." |
| `new` con `postgres`/`mysql` cuando ya existe una base de datos con el nombre del sitio | El error de la base de datos; no se crea nada. |
| `new` con un nombre que ya usa un sitio, o una carpeta de destino no vacía | "ya existe un sitio llamado ..." o "... ya existe y no está vacío". |

## Consulta también {#see-also}

- [Guía de Laravel Go](../../guide/laravel-go): detección, el puerto, Go 1.27 y `APP_URL`.
- [Procesos](./processes): `yerd processes logs <SITE> laravel-go` para la salida de la compilación.
- [Herramientas](./tooling): `yerd install tool go` y `yerd install tool laravel-cli`.
- [Referencia de configuración](../configuration#laravel-go): la tabla `[laravel_go]`.
