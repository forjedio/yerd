# Sitios {#sites}

Un árbol de directorios se sirve de una de dos formas: **estaciona** un directorio padre para que cada carpeta hija se convierta automáticamente en un sitio `<child>.test`, o **enlaza** un único directorio con un nombre explícito. Consulta la [guía de sitios](../../guide/sites) para el modelo completo.

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd sites` | Lista todos los sitios estacionados o enlazados. | `yerd sites` |
| `yerd park <PATH>` | Estaciona un directorio: cada uno de sus directorios hijos se convierte en un sitio `.test`. | `yerd park ~/Sites` |
| `yerd unpark <PATH>` | Desestaciona un directorio para que sus hijos dejen de servirse. Los sitios enlazados no se tocan. | `yerd unpark ~/Sites` |
| `yerd link` | Enlaza el directorio actual, con el nombre de su carpeta. | `yerd link` |
| `yerd link <NAME>` | Enlaza el directorio actual con un nombre explícito. | `yerd link blog` |
| `yerd link <PATH>` | Enlaza un directorio, con el nombre de su carpeta. | `yerd link ~/code/blog` |
| `yerd link <NAME> <PATH>` | Enlaza un directorio con un nombre explícito. | `yerd link blog ~/code/blog` |
| `yerd unlink <NAME>` | Quita un sitio enlazado por su nombre. | `yerd unlink blog` |
| `yerd root <NAME> <PATH>` | Define el directorio servido (raíz web) de un sitio, relativo a su carpeta. | `yerd root blog public` |
| `yerd root <NAME> --auto` | Devuelve un sitio a la detección automática de la raíz web. | `yerd root blog --auto` |
| `yerd migrate <TOOL>` | Importa todos los sitios que Herd, Valet, Lerd o Flock conocen en esta máquina. | `yerd migrate lerd` |
| `yerd edit [NAME]` | Abre la carpeta de un sitio en tu editor preferido. Sin nombre, el sitio que contiene el directorio actual. | `yerd edit blog` |
| `yerd term [NAME]` | Abre una terminal en la carpeta de un sitio con tu terminal preferida. | `yerd term` |

```sh
# Park a folder of projects: every subdirectory is reachable at <name>.test
yerd park ~/Sites

# Link one project under a specific name (serves https://blog.test once secured)
yerd link blog ~/code/blog

# Link the current project, named after its folder
cd ~/code/blog && yerd link

# See everything yerd is serving
yerd sites
```

`yerd sites` imprime una tabla con las columnas `NAME`, `KIND` (`parked` o `linked`), `PHP` (la versión, seguida de ` (default)` cuando el sitio sigue la predeterminada global en lugar de una versión fijada), `SECURE`, `SERVED` y `DOCROOT`. `SERVED` es la raíz web relativa a la raíz de documentos (`/` significa que se sirve la propia raíz del proyecto). Cuando no hay sitios imprime `no hay sitios`. Una columna `DOMAIN` aparece solo cuando al menos un sitio tiene un dominio principal personalizado o un ápex ocultado; cada celda contiene el FQDN principal del sitio, o `ápex ocultado por <site>` cuando otro sitio reclama su ápex, o `-`. Usa [`yerd domain list`](./domains) para ver el conjunto completo de dominios de cada sitio (incluidos subdominios y comodines).

Cuando la carpeta que enlazas, o un proyecto de la carpeta que estacionas, tiene ajustes de Herd,
Valet, Lerd, Flock o EnvKit, `link` y `park` imprimen una pista cuando terminan con éxito. `link` remite a
[`yerd init`](./init#importing-another-tool-s-settings) en esa carpeta; `park` cuenta los proyectos
y además menciona `yerd migrate <tool>` cuando se encontró la configuración de esa herramienta en
esta máquina. La pista nunca se imprime con `--json`.

::: details Cómo se validan los nombres de sitio
`link`, `unlink`, `secure`, `unsecure` y `root` validan el nombre en el cliente antes de conectar: un nombre debe ser una única etiqueta DNS válida. Un nombre incorrecto (p. ej. `bad name` o `bad/name`) falla de inmediato con un error de uso y el código de salida `2`, antes de que ninguna petición llegue al demonio.

`link` acepta un único argumento posicional como nombre o como ruta: un argumento que contiene un separador de ruta (o `.`/`..`) se trata como directorio, y el nombre del sitio se deriva del nombre de su carpeta (se quita un sufijo público final como `.com` o `.co.uk`, se pasa a minúsculas y cada secuencia de caracteres no válidos se reduce a un único `-`, así que `laravel.com` se enlaza como `laravel`); una palabra suelta siempre se trata como nombre, aunque exista un subdirectorio con el mismo nombre. Sin ningún argumento, se enlaza el directorio actual con el nombre de su propia carpeta.
:::

::: tip Detección de la raíz web
Yerd detecta automáticamente el directorio desde el que se sirve cada sitio (p. ej. `public/` para Laravel, la raíz del proyecto para WordPress). En un sitio **estacionado** la vuelve a detectar continuamente a medida que cambia el proyecto. En un sitio **enlazado** la detección se ejecuta una vez, cuando se enlaza el sitio por primera vez; después no se vuelve a ejecutar automáticamente. `yerd root <name> <path>` la fija de forma explícita para ambos tipos. `yerd root <name> --auto` (o sin ruta) vuelve a la detección automática: en un sitio enlazado vuelve a ejecutar la detección única de inmediato y fija el nuevo resultado; en un sitio estacionado quita la fijación y devuelve el sitio a la detección continua vigilada. La ruta debe resolverse a un directorio dentro de la carpeta del sitio. Consulta la [guía de sitios](../../guide/sites#web-root-the-served-directory).
:::

::: warning Sobre `unpark`
El demonio guarda las raíces estacionadas por su ruta canónica y compara `unpark` con esa cadena guardada **exactamente**. `yerd` intenta canonicalizar la ruta que escribes (resolviendo enlaces simbólicos y rutas relativas) para que coincida. Si el directorio se ha borrado del disco no se puede canonicalizar, así que pasa la ruta guardada exacta. Ejecuta `yerd list parked` para ver las rutas canónicas que tiene el demonio, incluidas las raíces vacías que no producen sitios y que, por tanto, no aparecen en `yerd sites`.
:::

## `yerd edit` y `yerd term` {#yerd-edit-and-yerd-term}

```sh
yerd edit            # the site containing the current directory
yerd edit blog       # a named site
yerd term
yerd term blog
```

`yerd edit` abre la carpeta de un sitio en tu editor preferido, y `yerd term` abre allí una terminal con tu terminal preferida. Ambos usan lo que elegiste en [Ajustes › Aplicaciones externas](../../guide/desktop-app#settings) de la aplicación de escritorio, que guarda el daemon (consulta [`[external_apps]`](../configuration#external-apps)); no hay comandos de la CLI para cambiarlo.

| Argumento | Significado |
| --- | --- |
| `NAME` | El sitio que se abre, sin distinguir mayúsculas. Sin él, el sitio cuya carpeta contiene el directorio actual (el más profundo cuando hay sitios anidados). |

El editor se elige igual que en el botón **Editor** de la aplicación de escritorio: el editor propio del sitio, luego el editor preferido, luego el mejor editor que detecte Yerd y, por último, el gestor de archivos del sistema. La terminal es la terminal preferida, o la predeterminada del sistema si no hay ninguna. La CLI inicia la app en tu máquina, separada de tu shell, así que cerrar el shell o pulsar Ctrl-C la deja abierta.

Si una app elegida ya no está instalada, se abre la siguiente en ese orden y una nota en stderr indica qué app falta, por ejemplo `yerd: Nova no está instalado, así que se usó Zed en su lugar; elige otra aplicación en Ajustes`.

Con `--json`, muestra el sitio, su carpeta, la app que se abrió (`null` para la predeterminada del sistema) y la app que falta, si la hay:

```json
{
  "site": "blog",
  "path": "/Users/you/code/blog",
  "app": "Zed",
  "missing": null
}
```

| Código | Significado |
| --- | --- |
| `0` | Abierto. |
| `1` | Ningún sitio tiene ese nombre, el daemon devolvió un error o la app no pudo iniciarse. |
| `2` | No se indicó ningún nombre y el directorio actual no está dentro de ningún sitio. |
| `69` | El daemon no está en ejecución. |
| `74` | Otro fallo de transporte o de E/S. |

## `yerd migrate` {#yerd-migrate}

```sh
yerd migrate herd          # macOS only
yerd migrate valet         # macOS only
yerd migrate lerd
yerd migrate flock --yes   # import without asking
```

Importa todos los sitios que la herramienta conoce en esta máquina: estaciona sus carpetas
estacionadas, enlaza sus sitios enlazados, escribe los ajustes de cada proyecto en un `.yerd.toml`
nuevo y lo aplica, y vuelve a crear sus proxies de host completo (con HTTPS cuando la herramienta
los servía de forma segura). Los archivos de la otra herramienta solo se leen. Consulta
[Importar desde otras herramientas](../../guide/importing-from-other-tools) para ver qué lee la
importación de cada herramienta.

Primero imprime el plan: las carpetas estacionadas, cada sitio con lo que le ocurre (enlazado, ya es
un sitio de Yerd o servido desde su carpeta estacionada; y si se escribe un `.yerd.toml` o se aplica
el que ya hay en la carpeta), los proxies, cualquier conflicto que haga omitir un elemento y los ajustes
que no se importan. Luego pregunta
`¿Importar N sitio(s), N carpeta(s) estacionada(s) y N proxy(s)?`. Cuando hay sitios que declaran
procesos, lista sus comandos y pregunta `¿Permitir que se ejecuten estos comandos?` (por defecto,
no); si lo rechazas, el resto se importa igualmente sin ellos.

| Opción | Descripción |
| --- | --- |
| `--yes` | Importa sin preguntar. Los procesos nunca se permiten de esta forma. |

Sin una terminal y sin `--yes`, imprime el plan y termina con
``Simulación: no se cambió nada.``. Con `--json`, el plan se imprime como un único objeto JSON o,
con `--yes`, el resultado del trabajo como en [`yerd init`](./init#json-output). Mientras se ejecuta
la importación, cada línea se imprime en cuanto ocurre, con `warning:` para un elemento omitido,
como un nombre que ya usa otro sitio.

| Código | Significado |
| --- | --- |
| `0` | Importado (con advertencias incluidas), o una simulación. |
| `1` | Falló un elemento, se rechazó el plan o el demonio rechazó la importación. |
| `69` | El demonio no está en ejecución. |
| `74` | Otro fallo de transporte o de E/S. |
