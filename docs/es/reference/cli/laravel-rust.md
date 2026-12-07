# Laravel Rust {#laravel-rust}

`yerd laravel-rust` crea sitios de [Laravel Rust](../../guide/laravel-rust) y
controla cómo los sirve Yerd: si Yerd ejecuta por ti el servidor de desarrollo de la app, y
cómo son el puerto y la configuración del sitio. Yerd la ejecuta por defecto en todos los
sitios detectados, así que `off` solo hace falta para ejecutar la app tú mismo.

## Sinopsis {#synopsis}

```sh
yerd laravel-rust new <NAME> [--path DIR] [--database sqlite|postgres|mysql] [--secure]
yerd laravel-rust on <SITE>
yerd laravel-rust off <SITE>
yerd laravel-rust status <SITE>
```

| Comando | Descripción |
| --- | --- |
| `yerd laravel-rust new <NAME>` | Crea una nueva app de Laravel Rust con la CLI oficial de Laravel y la sirve. Consulta [Crear un sitio](#create-a-site). |
| `yerd laravel-rust on <SITE>` | Vuelve a añadir el proceso `laravel-rust` del sitio, que con la primera petición ejecuta `npm install` si falta `node_modules` y luego `SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev` en la carpeta del sitio. También sincroniza un `APP_URL=` activo en el `.env` del sitio. |
| `yerd laravel-rust off <SITE>` | Quita el proceso `laravel-rust` (deteniéndolo) y lo mantiene desactivado entre reescaneos y reinicios. Después ejecuta la app tú mismo. |
| `yerd laravel-rust status <SITE>` | Muestra el puerto del sitio, si Yerd ejecuta la app, el comando manual y un aviso cuando `src/app.rs` no tiene ninguna llamada a `trust_proxies`. |

`on` sustituye un proceso `laravel-rust` existente por uno con el puerto actual, así que
volver a ejecutarlo repara una definición cuyo puerto se editó a mano. `off` en un
sitio sin el proceso tiene éxito y no cambia nada.

```sh
$ yerd laravel-rust status my-app
my-app: Laravel Rust app on 127.0.0.1:8100
Yerd does not run it. Start it in the site folder with:
  SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev
or let Yerd run it: yerd laravel-rust on my-app

warning: src/app.rs has no trust_proxies call, so the app will not trust Yerd's X-Forwarded-* headers (HTTPS and host). Add:
  middleware.trust_proxies(["127.0.0.1", "::1"]);
```

`--json` imprime la respuesta del demonio: `on` y `off` responden `{"type":"ok"}`, y
`status` responde

```json
{
  "type": "laravel_rust_status",
  "status": {
    "site": "my-app",
    "port": 8100,
    "managed": false,
    "manual_command": "SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev",
    "trust_proxies_hint": "middleware.trust_proxies([\"127.0.0.1\", \"::1\"]);"
  }
}
```

`trust_proxies_hint` se omite cuando `src/app.rs` llama a `trust_proxies` o
no se puede leer.

## Crear un sitio {#create-a-site}

`yerd laravel-rust new <NAME>` ejecuta `laravel new <NAME> --rust` en la carpeta
de destino, conecta la app a la base de datos elegida, ejecuta `laravel migrate` y
registra el sitio. Imprime el registro del trabajo mientras se ejecuta. `<NAME>` es el nombre de la app y
del sitio: una letra, seguida de letras, dígitos o `-`; se pasa a minúsculas, así que `Blog`
crea `blog`. Los pasos de compilación y migración tienen hasta una hora cada uno.

| Opción | Predeterminado | Descripción |
| --- | --- | --- |
| `--path <DIR>` | el directorio actual | La carpeta en la que crear el proyecto. Una carpeta estacionada lo sirve automáticamente; cualquier otra carpeta lo enlaza. |
| `--database <DB>` | `sqlite` | `sqlite`, `postgres` o `mysql`. `postgres` y `mysql` instalan e inician el servicio de Yerd cuando hace falta y crean una base de datos con el nombre del sitio. |
| `--secure` | desactivado | Sirve el nuevo sitio por HTTPS. |

```sh
$ yerd laravel-rust new storefront --path ~/Sites --database postgres
Creating storefront in /Users/me/Sites
$ laravel new storefront --rust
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
cancelación llega tarde: Yerd registra igualmente el sitio y define `APP_URL`, conserva la
carpeta y la base de datos, y el comando sale con `0`. Un segundo Ctrl-C deja de esperar
(salida `130`); la creación continúa en segundo plano en cualquier caso.

## Errores {#errors}

| Situación | Error |
| --- | --- |
| El sitio no existe o no es un sitio de Laravel Rust | `not_found`: "`<site>` no es un sitio Laravel Rust". |
| `on` cuando otro proceso del sitio ya espera en su puerto | `invalid_path`: "el proceso `<name>` ya espera en el puerto `<port>`; elimínalo o vuelve a llamarlo laravel-rust". |
| Un nombre de sitio no válido | Error de uso (código de salida `2`), antes de contactar con el demonio. |
| `new` con un nombre que no empieza por una letra, o que usa caracteres distintos de letras, dígitos y `-` | Error de uso (código de salida `2`), antes de contactar con el demonio: "Laravel Rust app names must start with a letter ...". |
| `new` sin Rust o con una versión anterior a 1.99 | "Laravel Rust necesita Rust 1.99 o posterior (encontrado `<version>`): actualízalo con Actualizar en la fila de rustup en Herramientas o ejecuta `yerd install tool rustup`; si tu toolchain predeterminada está fijada, ejecuta después `rustup default stable`" (o cómo instalar rustup). |
| `new` cuando `rustc` está pero no se ejecuta (rustup sin toolchain predeterminada, o una toolchain fijada que no está instalada) | "rustc no se ejecutó (`<rustc's message>`): configura la toolchain estable con la fila de rustup en Herramientas o `yerd install tool rustup`, o instala la toolchain que indica". |
| `new` con `postgres`/`mysql` cuando ya existe una base de datos con el nombre del sitio | El error de la base de datos; no se crea nada. |
| `new` con un nombre que ya usa un sitio, o una carpeta de destino no vacía | "ya existe un sitio llamado ..." o "... ya existe y no está vacío". |

## Consulta también {#see-also}

- [Guía de Laravel Rust](../../guide/laravel-rust): detección, el puerto, las recompilaciones y `APP_URL`.
- [Procesos](./processes): `yerd processes logs <SITE> laravel-rust` para la salida de la compilación.
- [Referencia de configuración](../configuration#laravel-rust): la tabla `[laravel_rust]`.
