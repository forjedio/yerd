# Procesos {#processes}

`yerd processes` gestiona los **procesos bajo demanda** de un sitio: comandos como
`npm run dev` o `php artisan horizon` que Yerd inicia con la primera petición al sitio,
retiene la petición hasta que están listos y los detiene cuando el sitio lleva
un tiempo inactivo. La [guía de procesos de sitio](../../guide/site-processes) explica cómo
se comportan; esta página lista cada comando y opción.

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd processes list [SITE]` | Lista los procesos de todos los sitios con su estado, o los de un sitio. | `yerd processes list acme-shop` |
| `yerd processes add <SITE> <NAME> <COMMAND>` | Añade un proceso a un sitio. | `yerd processes add acme-shop vite "npm run dev" --ready file:public/hot` |
| `yerd processes edit <SITE> <NAME>` | Cambia un proceso. Solo cambian las opciones indicadas. | `yerd processes edit acme-shop vite --ready tcp:5173` |
| `yerd processes remove <SITE> <NAME>` | Quita un proceso, deteniéndolo primero. | `yerd processes remove acme-shop vite` |
| `yerd processes start <SITE> [NAME]` | Inicia los procesos de un sitio y espera a que estén listos (hasta dos minutos). | `yerd processes start acme-shop` |
| `yerd processes stop <SITE> [NAME]` | Detiene los procesos de un sitio. | `yerd processes stop acme-shop` |
| `yerd processes restart <SITE> <NAME>` | Reinicia por separado un proceso en ejecución. | `yerd processes restart acme-shop horizon` |
| `yerd processes logs <SITE> <NAME>` | Imprime el final del registro de un proceso. | `yerd processes logs acme-shop vite -n 50` |
| `yerd processes settings <SITE>` | Muestra o cambia el tiempo de inactividad y el ajuste de despertar de un sitio. | `yerd processes settings acme-shop --idle-timeout 60` |
| `yerd processes defaults` | Muestra o cambia los valores predeterminados globales. | `yerd processes defaults --idle-minutes 30` |

Todos los comandos aceptan `--json` para obtener salida para máquinas.

```sh
$ yerd processes list
acme-shop: ready, idle timeout 15 min (default), tunnel/LAN wake on (default)
  NAME     KIND    MODE        STATE    PID    COMMAND
  vite     daemon  on_request  running  48213  npm run dev
    ready: file:public/hot
  horizon  daemon  on_request  running  48231  php artisan horizon
```

## add y edit {#add-and-edit}

`add` recibe el sitio, un nombre de proceso y el comando. El nombre usa letras
minúsculas, dígitos, `-` y `_` (empezando por una letra o un dígito), tiene como máximo 32
caracteres y es único dentro del sitio. Pon el comando entre comillas: se ejecuta con tu
shell de inicio de sesión y tu usuario, con los shims de PHP, Node y Composer de Yerd primero en el `PATH`.

`edit` recibe el sitio y el nombre actual, y cambia solo las opciones que pases.

| Opción | `add` | `edit` | Significado |
| --- | --- | --- | --- |
| `--kind <run\|daemon>` | sí | sí | `daemon` (predeterminado) sigue en ejecución mientras el sitio está activo; `run` debe salir con 0 antes de que el sitio sirva. |
| `--mode <on-request\|always\|manual>` | sí | sí | `on-request` (predeterminado) se inicia con la primera petición y se detiene por inactividad; `always` se inicia con Yerd; `manual` solo se inicia con `yerd processes start`. |
| `--cwd <DIR>` | sí | sí | Directorio de trabajo, relativo a la carpeta raíz del sitio. |
| `--no-cwd` | | sí | Vuelve a ejecutar desde la carpeta raíz del sitio. |
| `--ready <CHECK>` | sí | sí | Cómo demuestra un daemon que está listo: `tcp:<port>`, `file:<path>`, `delay:<secs>` o `default` (sigue en ejecución pasados los `alive_secs` globales). |
| `--stop-signal <SIGNAL>` | sí | sí | La señal de parada ordenada: `term` (predeterminada), `int` o `quit`. Sin distinguir mayúsculas, prefijo `SIG` opcional. |
| `--stop-grace <SECS\|default>` | sí | sí | Segundos entre la señal de parada y una terminación forzada, o `default` para el `stop_grace_secs` global. |
| `--name <NEW_NAME>` | | sí | Renombra el proceso. |
| `--command <COMMAND>` | | sí | Sustituye la línea de comandos. |

```sh
yerd processes add acme-shop migrate "php artisan migrate --force" --kind run
yerd processes add acme-shop horizon "php artisan horizon" --stop-grace 70
yerd processes add acme-shop vite "npm run dev" --cwd frontend --ready tcp:5173 --stop-signal int
yerd processes edit acme-shop vite --no-cwd --ready file:public/hot
```

Horizon y `queue:work` terminan su tarea actual cuando reciben `SIGTERM`, lo que
puede tardar hasta el `timeout` de la cola (60 segundos por defecto). Dales un
`--stop-grace` mayor que ese para que una parada nunca mate una tarea a medias.

Añadir, cambiar o quitar un proceso se aplica al momento. Si los procesos bajo demanda
del sitio estaban en ejecución, todo el conjunto se detiene y vuelve a iniciarse con
la siguiente petición. Un proceso `always` modificado se reinicia, y un proceso `manual` modificado
se detiene hasta que lo vuelvas a iniciar.

## start, stop y restart {#start-stop-and-restart}

- `start <SITE>` activa el sitio igual que lo haría su primera petición, y además inicia
  sus procesos `always` y `manual`. `start <SITE> <NAME>` inicia un
  proceso; nombrar un proceso `on_request` inicia todo el conjunto bajo demanda del sitio,
  porque se activan juntos. Ambos esperan a que los procesos estén listos, hasta
  dos minutos, y fallan con el error del proceso si uno falla.
- `stop <SITE>` detiene todos los procesos del sitio. Nombrar un proceso `on_request`
  detiene todo el conjunto bajo demanda; nombrar un proceso `always` o `manual` detiene
  solo ese.
- `restart <SITE> <NAME>` reinicia un proceso en ejecución y deja el resto del
  sitio funcionando, por ejemplo Horizon tras un cambio de código. Un proceso detenido
  se inicia en su lugar. Un proceso `run` no se puede reiniciar, porque se ejecuta una vez por
  activación. Espera a que el nuevo proceso esté listo.

## logs {#logs}

```sh
yerd processes logs acme-shop vite        # last 100 lines
yerd processes logs acme-shop vite -n 500
```

`-n, --lines <LINES>` define cuántas líneas finales imprimir (100 por defecto). Los registros
están en el directorio de estado de Yerd, en `site-processes/<site>/<name>.log`, y
rotan a `<name>.log.1` al alcanzar el `log_max_mb` global.

## settings {#settings}

Sin opciones, `settings` muestra los procesos del sitio y sus dos ajustes. Cada
opción acepta un valor o `default`, que borra la sobrescritura del sitio para que se aplique el
valor predeterminado global.

| Opción | Significado |
| --- | --- |
| `--idle-timeout <MINUTES\|default>` | Minutos sin peticiones antes de que se detengan los procesos `on_request`. Alias `--idle-minutes`. |
| `--wake-on-shared <on\|off\|default>` | Si las peticiones de enlaces compartidos y de la LAN pueden iniciar procesos detenidos. Alias `--wake-on-share`. |

```sh
yerd processes settings acme-shop --idle-timeout 60 --wake-on-shared off
yerd processes settings acme-shop --idle-timeout default
```

## defaults {#defaults}

Sin opciones, `defaults` muestra los valores predeterminados globales y si cada uno es el
valor integrado. Cada opción acepta un número (o `true`/`false`) o `default` para
restaurar el valor integrado.

```sh
$ yerd processes defaults
Site process defaults:
  idle_minutes           15  (built-in)
  hold_secs              30  (built-in)
  failure_cooldown_secs  10  (built-in)
  run_timeout_secs       600  (built-in)
  alive_secs             3  (built-in)
  stop_grace_secs        10  (built-in)
  wake_on_shared         true  (built-in)
  log_max_mb             10  (built-in)
```

| Opción | Integrado | Significado |
| --- | --- | --- |
| `--idle-minutes <N\|default>` | 15 | Minutos de inactividad antes de que se detengan los procesos `on_request`. |
| `--hold-secs <N\|default>` | 30 | Segundos que se retiene una petición que no viene de un navegador mientras se inician los procesos. |
| `--failure-cooldown-secs <N\|default>` | 10 | Segundos que un inicio fallido muestra su error antes de que las peticiones lo reintenten. |
| `--run-timeout-secs <N\|default>` | 600 | Segundos que puede tardar un proceso `run`. |
| `--alive-secs <N\|default>` | 3 | Segundos que un daemon sin comprobación de disponibilidad debe seguir vivo para considerarse listo. |
| `--stop-grace-secs <N\|default>` | 10 | Segundos entre la señal de parada y una terminación forzada. |
| `--log-max-mb <N\|default>` | 10 | MiB que puede alcanzar el registro de un proceso antes de rotarse. |
| `--wake-on-shared <true\|false\|default>` | true | Si las peticiones de enlaces compartidos y de la LAN pueden iniciar procesos. |
| `--reset [<FIELD>]` | | Restaura los valores integrados: todos los campos si no se indica valor, o uno (`--reset idle-minutes`). Se puede repetir. |

El tiempo de inactividad y el ajuste de despertar propios de un sitio (consulta [settings](#settings)) prevalecen sobre
el valor predeterminado correspondiente. Los cambios se aplican a partir del siguiente inicio o parada.

## Consulta también {#see-also}

- [Guía de procesos de sitio](../../guide/site-processes)
- [`[[processes]]` del archivo de proyecto](../project-file#processes) para incluir los procesos en el repositorio
  junto con un proyecto
- [`[site_processes]` del archivo de configuración](../configuration#site-processes) para ver cómo
  se guardan
