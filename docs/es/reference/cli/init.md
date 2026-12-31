# Init {#init}

`yerd init` aplica el [`.yerd.toml`](../project-file) del directorio actual,
o crea uno con un breve asistente y luego lo aplica. Con `--export`, en cambio, escribe los
ajustes actuales del sitio en ese archivo. La
[guía del archivo de proyecto](../../guide/project-file) cubre el flujo de trabajo; esta página
es la referencia del comando.

## Comandos {#commands}

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd init` | Aplica `./.yerd.toml`, o ejecuta el asistente para crearlo cuando no existe. | `cd ~/code/shop && yerd init` |
| `yerd init --export` | Escribe los ajustes actuales del sitio en `./.yerd.toml` y borra `./.yerd.local.toml`. | `yerd init --export` |

```sh
# A teammate's clone: the file is committed, so this just applies it
git clone git@github.com:acme/shop.git && cd shop
yerd init

# Run it again at any time; anything already in place is "unchanged"
yerd init

# In CI or a script: apply and get one JSON object back
yerd --json init

# Share this machine's settings: write them to .yerd.toml, then commit it
yerd init --export
```

## `yerd init` {#yerd-init}

Siempre trabaja sobre el directorio actual. El demonio lee,
escribe y aplica el archivo, así que el resultado es el mismo que al aplicarlo desde la
app de escritorio.

### Con un `.yerd.toml` {#with-a-yerd-toml}

Aplica el archivo con los [ajustes locales](../project-file#local-overrides) de esta máquina,
tomados de `.yerd.local.toml`, por encima; el archivo local prevalece donde coinciden.

Imprime `Aplicando <path>` y luego una línea por elemento a medida que el demonio lo aplica:

| Prefijo | Significado |
| --- | --- |
| `aplicado:` | El elemento se cambió para que coincida con el archivo (incluido `<name> enlazado`). |
| `instalado:` | Se instaló una versión de PHP, una versión de Node o un motor de servicio que faltaba. |
| `iniciado:` | Se inició un servicio instalado. |
| `sin cambios:` | El elemento ya coincidía. |
| `warning:` | El elemento se dejó como estaba, por ejemplo un dominio que sirve otro sitio (`...; omitido`), un servicio instalado en otra versión o una extensión que falta. El comando sigue teniendo éxito. |
| `failed:` | El elemento no se pudo aplicar, por ejemplo una descarga que falló. Los demás elementos se siguen ejecutando. |

La última línea es un resumen como
`terminado: 3 aplicado(s), 5 sin cambios, 1 advertencia(s), 0 con error`. Cualquier elemento `failed:` termina
la ejecución con `yerd: N elementos no se pudieron aplicar` y el código de salida `1`. Muchas
líneas incluyen el comando que las corrige, como
`yerd install php 8.1 --legacy`, `yerd service change-version mysql <version>`,
`yerd xdebug on 8.4` o `yerd php ext add 8.4 <path-to.so>`.

Un `.yerd.toml` o `.yerd.local.toml` no válido, que sea un enlace simbólico o que supere los
64 KiB se rechaza antes de aplicar nada, indicando el motivo (código de salida `1`).

### Sin un `.yerd.toml` {#without-a-yerd-toml}

Ejecuta un asistente en la terminal. Cada pregunta muestra su valor predeterminado entre corchetes;
pulsa Intro para conservarlo. Los valores predeterminados vienen del sitio que ya sirve la carpeta,
o del nombre de la carpeta y tu versión de PHP predeterminada si es un sitio nuevo.

| Pregunta | Acepta |
| --- | --- |
| `Nombre del sitio` | Un nombre de sitio; se normaliza como el nombre de una carpeta estacionada. |
| `Versión de PHP` | `major.minor`, como `8.4`. |
| `¿Servir por HTTPS?` | `s` o `n`. |
| ``Versión de Node (vacío = no gestionada, `none` la borra)`` | Un selector de Node como `22` o `lts/*`. Vacío mantiene el valor predeterminado; `none` deja Node sin gestionar. |
| `Servicios (lista separada por comas de motor[@versión], p. ej. mysql@8.4, redis)` | Motores con un prefijo de versión opcional; sin versión significa cualquiera (`*`). |
| `Dominios adicionales sin el TLD (lista separada por comas, p. ej. admin.acme, *.acme)` | Dominios, subdominios y comodines sin `.test`; una respuesta que termina en tu TLD se vuelve a preguntar. |
| `Extensiones de PHP necesarias (lista separada por comas, p. ej. redis, imagick)` | Nombres de módulo. |

En cada lista, `none` borra el valor precargado. Una respuesta no válida muestra el
motivo y se vuelve a preguntar. Cuando la carpeta tiene un `.nvmrc` o `.node-version`, una nota
antes de la pregunta de Node indica que tiene prioridad sobre una versión definida aquí. Los
encabezados de respuesta, las reglas de proxy por ruta y el tiempo de inactividad que ya tiene el
sitio se incluyen sin preguntar.

Después, el asistente imprime el archivo y pregunta `¿Escribir .yerd.toml y aplicarlo? [S/n]`.
Responder que sí escribe el archivo y lo aplica como se describe arriba. Responder que no imprime
`No se escribió nada.` y sale con `1`.

Un `.yerd.local.toml` que ya esté en la carpeta se conserva, y sus ajustes siguen prevaleciendo
sobre el archivo nuevo después del asistente o de una importación.

### Importar los ajustes de otra herramienta {#importing-another-tool-s-settings}

Cuando la carpeta no tiene `.yerd.toml` pero Herd, Valet, Lerd, Flock o EnvKit tienen ajustes para ella,
`yerd init` ofrece importarlos antes del asistente. Si coincide más de una herramienta, primero
pregunta cuál usar. Después imprime el `.yerd.toml` al que se traducen los ajustes y los ajustes
que no se importan, y pregunta `¿Importar estos ajustes? (no inicia el asistente)`. Responder que sí
escribe el archivo y lo aplica como se describe arriba, después de preguntar por los procesos que
declare; responder que no ejecuta el asistente. Consulta
[Importar desde otras herramientas](../../guide/importing-from-other-tools).

Sin una terminal, o con `--json`, imprime
``yerd: no hay ningún .yerd.toml aquí, pero esta carpeta tiene ajustes de <tools> - ejecuta `yerd init` en una terminal para importarlos, o `yerd migrate <herramienta>` para importar todos los sitios que conoce una herramienta``
y sale con `2`.

### Sin terminal {#without-a-terminal}

El asistente necesita una terminal interactiva. Si stdin no es una terminal, o con
`--json`, `yerd init` en una carpeta sin `.yerd.toml` imprime
``yerd: no hay ningún .yerd.toml aquí - ejecuta `yerd init` en una terminal para crear uno`` en
stderr y sale con `2` (con `--json`, el objeto de fallo de abajo también se imprime en
stdout). Terminar la entrada antes de tiempo (Ctrl-D) cancela sin escribir
nada.

### Exportar un sitio {#exporting-a-site}

`yerd init --export` escribe en `.yerd.toml` los ajustes actuales del sitio que sirve el
directorio actual: su versión de PHP, HTTPS, los dominios, los encabezados, las reglas de ruta,
la preferencia de Node y el tiempo de inactividad, que se omite cuando el sitio no tiene uno
propio. Crea el archivo cuando no existe y conserva el `name`, `services`, `extensions` y
`[[processes]]` de un archivo existente. Después borra
`.yerd.local.toml`, no pregunta nada y muestra una línea:

```text
$ yerd init --export
Exported the settings of shop to /Users/me/Code/shop/.yerd.toml
```

Termina con `1` cuando ningún sitio sirve la carpeta o cuando se rechaza cualquiera de los dos
archivos; en ambos casos no se cambia nada. Si `.yerd.toml` se escribe pero `.yerd.local.toml` no
se puede borrar, también termina con `1` e indica el archivo local. Puedes ejecutarlo de nuevo
sin riesgo.

### Salida JSON {#json-output}

`yerd --json init` (solo con un archivo existente) no imprime nada mientras se ejecuta,
y luego un objeto cuando termina el trabajo:

```json
{
  "state": "succeeded",
  "log": [
    "unchanged: site shop",
    "unchanged: PHP 8.4",
    "done: 0 applied, 2 unchanged, 0 warning(s), 0 failed"
  ],
  "error": null
}
```

`state` es `succeeded`, `failed` o `cancelled`; `error` es el mensaje de error del trabajo
o `null`. Cualquier otro fallo también imprime exactamente un objeto, con
`state` `failed`, el motivo en `error` y en `log` las líneas recibidas
antes del fallo (vacío cuando la aplicación ni siquiera empezó), y luego sale con el
código de abajo. Eso cubre la lectura del archivo (un `.yerd.toml` no válido, o una carpeta
que no existe), que el demonio no esté en ejecución o que se corte la conexión, que no haya
`.yerd.toml` en la carpeta, y que el demonio se niegue a iniciar o seguir la
aplicación. El mismo motivo también se imprime en stderr como `yerd: <reason>`.

```json
{ "state": "failed", "log": [], "error": "<reason>" }
```

`yerd --json init --export` muestra el mismo objeto, con su única línea de éxito en `log`:

```json
{
  "state": "succeeded",
  "log": ["Exported the settings of shop to /Users/me/Code/shop/.yerd.toml"],
  "error": null
}
```

### Códigos de salida {#exit-codes}

| Código | Significado |
| --- | --- |
| `0` | Se aplicó el archivo (con advertencias incluidas) o se exportó. |
| `1` | Falló un elemento, se canceló el trabajo, el demonio rechazó un archivo (incluido un `.yerd.toml` o `.yerd.local.toml` no válido), se rechazó o canceló el asistente, o una exportación falló o no encontró ningún sitio para la carpeta. |
| `2` | No hay `.yerd.toml` ni terminal para ejecutar el asistente o la importación (o se usó `--json`). |
| `69` | El demonio no está en ejecución. |
| `74` | Otro fallo de transporte o de E/S. |

## Consulta también {#see-also}

- [Guía del archivo de proyecto](../../guide/project-file): flujo de trabajo, cambios locales y limitaciones.
- [Referencia de `.yerd.toml`](../project-file): cada clave y regla.
- [Sitios](./sites): `yerd link` y compañía.
