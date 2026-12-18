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
