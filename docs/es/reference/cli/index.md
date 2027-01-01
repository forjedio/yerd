# Referencia de la CLI {#cli-reference}

El comando `yerd` es un cliente ligero que habla con el demonio `yerdd` a través de un socket IPC local. Casi cada subcomando corresponde exactamente a una petición al demonio: `yerd` valida tus argumentos en local, envía la petición y muestra la respuesta del demonio como un bloque legible o como JSON para máquinas.

Esta referencia documenta cada comando, subcomando, argumento posicional y opción exactamente como los define la CLI. Si una opción no aparece aquí, no existe.

::: tip Consejo
`yerd --help` y `yerd <command> --help` siempre muestran el uso oficial, acorde a la versión que tienes instalada. Esta referencia refleja esa superficie y explica lo que hace cada comando por debajo.
:::

## Sinopsis {#synopsis}

```sh
yerd [--json] <COMMAND> [ARGS...]
```

### Opciones globales {#global-flags}

| Opción | Descripción |
| --- | --- |
| `--json` | Emite JSON para máquinas en lugar de texto legible. Disponible en todos los comandos excepto [`coverage`](./coverage) y [`exec`](./exec), que reenvían todo lo que va detrás (incluido `--json`) a la herramienta que ejecutan. |
| `--help`, `-h` | Muestra la ayuda del comando. |
| `--version`, `-V` | Muestra la versión de `yerd`. |

`--json` es una opción global, así que puedes ponerla antes o después del subcomando: `yerd --json status` y `yerd status --json` son equivalentes. En modo JSON se imprime la respuesta completa del demonio como JSON formateado; el código de salida del proceso sigue indicando éxito o fallo (consulta [Códigos de salida](#exit-codes)).

Las excepciones son los dos comandos de paso directo. Todo lo que va detrás de [`coverage`](./coverage) (`--json` incluido) va a PHP, y todo lo que va detrás de la herramienta de [`exec`](./exec) va a esa herramienta, así que `yerd exec composer show --json` produce el JSON de Composer y no una respuesta del demonio. `yerd which --json` *no* es una excepción: `which` no ejecuta nada, así que ahí `--json` es de `yerd`.

::: info Información
`yerd` es la interfaz de línea de comandos. El demonio (`yerdd`) hace el trabajo real: ejecuta el proxy, el servidor DNS, los pools de PHP-FPM y la autoridad de certificación. Consulta [El demonio](../../guide/daemon) para saber cómo se ejecuta, y el [Protocolo IPC](/developer/ipc-protocol) para el formato de petición/respuesta.
:::

## Comandos {#commands}

| Grupo | Comandos |
| --- | --- |
| [Sitios](./sites) | `sites`, `park`, `unpark`, `link`, `unlink`, `root`, `edit`, `term` |
| [Init](./init) | `init` (aplica, crea o exporta el `.yerd.toml` de un proyecto) |
| [Dominios](./domains) | `domain list`, `domain add`, `domain remove`, `domain primary`, `domain reset` |
| [Proxies](./proxies) | `proxy add`, `proxy edit`, `proxy remove`, `proxy list` |
| [Reglas de enrutamiento](./routes) | `route add`, `route remove`, `route list` |
| [Encabezados de respuesta](./headers) | `header set`, `header remove`, `header list` |
| [Procesos](./processes) | `processes list`, `add`, `edit`, `remove`, `start`, `stop`, `restart`, `logs`, `settings`, `defaults` |
| [Worktrees](./worktree) | `worktree add`, `worktree list`, `worktree remove`, `worktree wait`, `worktree setup`, `worktree db isolate`, `worktree db share`, `worktree location` |
| [Laravel Rust](./laravel-rust) | `laravel-rust new`, `laravel-rust on`, `laravel-rust off`, `laravel-rust status` |
| [Laravel Go](./laravel-go) | `laravel-go new`, `laravel-go on`, `laravel-go off`, `laravel-go status` |
| [HTTPS](./https) | `secure`, `unsecure` |
| [PHP](./php) | `use`, `install php`, `uninstall php`, `update php`, `restart php`, `list php`, `list parked`, `set php`, `unset php`, `php ext add`/`remove`/`list`, `php ini set`/`unset`/`list`, `php pool set`/`unset`/`list`, [`coverage`](./coverage) |
| [Xdebug](./xdebug) | `xdebug on`, `xdebug off`, `xdebug status`, además de los shims `phpdebug` / `php<version>debug` |
| [Exec y Which](./exec) | `exec php`, `exec composer`, `which php` |
| [Tinker](./tinker) | `tinker -e` |
| [Herramientas](./tooling) | `tools`, `install tool`, `uninstall tool`, `adminer open`, `adminer domain`, `path install`, `path uninstall`, `path print` |
| [Servicios](./services) | `services`, `service available`, `service install`, `service change-version`, `service uninstall`, `service start`, `service stop`, `service restart`, `service set-port`, `service set`, `service unset`, `service overrides`, `service logs`, `service add`, `service remove`, `service set-autostart`, `service set-site` |
| [Bases de datos](./db) | `db list`, `db create`, `db drop`, `db backup`, `db restore` |
| [Almacenamiento S3](./s3) | `s3 buckets`, `s3 create-bucket`, `s3 drop-bucket`, `s3 bucket-stats`, `s3 creds` |
| [Correo](./mail) | `mail list`, `mail show`, `mail clear` |
| [Compartir en la LAN](./lan) | `lan enable`, `lan disable`, `lan status`, `lan open`, `lan close`, `remote-setup` |
| [Red](./network) | `network proxy status`, `network proxy set`, `network proxy system`, `network proxy off`, `network proxy test` |
| [Idioma](./language) | `language` (muestra o cambia el idioma de la interfaz) |
| [Túnel](./tunnel) | `tunnel share`, `tunnel stop`, `tunnel status`, `tunnel login`, `tunnel create`, `tunnel delete`, `tunnel list`, `tunnel route`, `tunnel set-host`, `tunnel password`, `tunnel publish`, `tunnel unpublish` |
| [Diagnóstico](./diagnostics) | `ping`, `status`, `doctor`, `doctor fix` |
| [Elevación](./elevation) | `elevate`, `unelevate`, `tld set`, `tld reset` |
| [Control del demonio](./daemon) | `restart daemon`, `daemon install`, `daemon start`, `daemon stop` |
| [Autoactualización](./update) | `update` (comprueba/aplica una autoactualización de Yerd) |
| [Desinstalar](./uninstall) | `uninstall` (autodesinstalación completa), `uninstall php`, `uninstall tool` |

## Códigos de salida {#exit-codes}

`yerd` devuelve un código de salida con significado, así que encaja bien en scripts y CI:

| Código | Significado |
| --- | --- |
| `0` | Éxito. |
| `1` | El demonio devolvió una respuesta de error, o una ejecución de `doctor` tuvo un hallazgo de gravedad `Fail`. |
| `2` | Error de uso en el cliente (nombre de sitio incorrecto, dominio no válido, versión de PHP no válida, ajuste de PHP desconocido o no válido). |
| `69` | No se pudo contactar con el demonio (en comandos que no son `doctor`). |
| `74` | Otro fallo de transporte o de E/S. |

`yerd worktree wait` añade tres: `3` cuando la carpeta no es un worktree que gestione Yerd, `4` cuando su preparación falló o no se ha ejecutado, y `5` cuando se acaba el tiempo; consulta [`worktree wait`](./worktree#wait).

En la ruta de `elevate`/`unelevate` pueden aparecer códigos adicionales: `77` si no se ejecuta como root, `69` si no se pueden obtener los datos del demonio, `74` si no se encuentran los binarios hermanos del helper/demonio, y `1` si falló algún paso con privilegios. `yerd tld` usa los mismos códigos, además de `2` para un TLD no válido y `74` cuando hay que revisar el resultado del cambio; consulta [Cambiar el TLD](./elevation#changing-the-tld).

```sh
# Use the exit code in a script
if yerd doctor; then
  echo "yerd is healthy"
else
  echo "yerd reported problems (exit $?)"
fi
```

## Salida JSON {#json-output}

Pasa `--json` para obtener la respuesta en bruto del demonio como JSON formateado, ideal para scripts o para la [app de escritorio](../../guide/desktop-app) y otras herramientas:

```sh
yerd --json status
yerd --json list php --available
yerd --json sites
```

El código de salida en modo JSON coincide exactamente con el de la ruta legible, incluido el comportamiento de doctor con `Fail`, así que puedes ramificar según el código y analizar el cuerpo por separado.

## Consulta también {#see-also}

- [Sitios](../../guide/sites): estacionar frente a enlazar
- [Versiones de PHP](../../guide/php-versions): instalar, cambiar y ajustar PHP
- [Servicios y bases de datos](../../guide/services): MySQL · MariaDB · Postgres · Redis nativos
- [HTTPS y certificados](../../guide/https): proteger sitios
- [Compartir sitios](../../guide/sharing): publicar un sitio en una URL pública mediante Cloudflare Tunnel
- [Elevación y privilegios](../../guide/elevation): qué hace `sudo yerd elevate`
- [Referencia de configuración](../configuration): claves y ubicaciones del archivo de configuración
- [Protocolo IPC](/developer/ipc-protocol): la superficie de petición/respuesta a la que corresponde cada comando
- Código fuente: [`forjedio/yerd`](https://github.com/forjedio/yerd)
