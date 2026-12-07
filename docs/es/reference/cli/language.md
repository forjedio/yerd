# Idioma {#language}

`yerd language` muestra o define el idioma de la interfaz. Un único ajuste,
guardado por el demonio en [`yerd.toml`](../configuration#language), controla la
CLI `yerd`, la aplicación de escritorio (ventanas, bandeja y menús) y los propios
mensajes del demonio.

## Comandos {#commands}

| Comando | Descripción |
| --- | --- |
| `yerd language` | Imprime el idioma actual. Funciona con el demonio detenido. |
| `yerd language <en\|fr\|es\|nl\|de>` | Cambia a inglés, francés, español, neerlandés o alemán. Necesita el demonio en ejecución. |

Ambos aceptan `--json`, que imprime `{"language":"fr"}`.

## Ejemplos {#examples}

```sh
yerd language          # Language: English (en)
yerd language fr       # Langue définie sur Français (fr).
yerd language es       # Idioma cambiado a Español (es).
yerd language nl       # Taal ingesteld op Nederlands (nl).
yerd language de       # Sprache auf Deutsch (de) gesetzt.
```

La confirmación se imprime en el nuevo idioma. La aplicación de escritorio lo
sigue en unos segundos; el siguiente comando `yerd` usa el nuevo idioma al
momento.

## Cómo se elige el idioma {#how-the-language-is-chosen}

- **Después del primer inicio del demonio:** el `language` guardado en
  `yerd.toml`.
- **Antes de eso:** la configuración regional del sistema operativo. Una
  configuración `fr*` elige francés, `es*` elige español, `nl*` elige
  neerlandés, `de*` elige alemán y cualquier otra, inglés. El demonio inicializa
  el ajuste a partir de esa misma configuración regional en su primer inicio y
  lo guarda, pero solo cuando es inglés, francés, español, neerlandés o alemán: con cualquier otra se queda sin definir, para que Yerd adopte el idioma
  más adelante si cambias el sistema operativo a uno que incluya. En macOS, un
  `LANG=C` o `LC_ALL=C` neutro en tu shell recurre al idioma del sistema.
- **Al actualizar desde una versión sin este ajuste:** el primer inicio tras la
  actualización cuenta como primer inicio, así que en un sistema operativo en
  francés, español, neerlandés o alemán Yerd cambia a ese idioma. Lo mismo
  ocurre en un sistema operativo en alemán cuyo idioma nunca se definió porque
  el alemán aún no estaba disponible: el primer inicio tras actualizar a una
  versión que lo incluye cambia Yerd a alemán. Ejecuta `yerd language en` para
  volver a inglés.
- **Los comandos elevados** (`sudo yerd …`, `pkexec yerd …`) leen el ajuste del
  usuario que los invoca, no el de root.

El idioma también se puede cambiar en la aplicación de escritorio en **Ajustes ›
General › Apariencia › Idioma**, o en la primera pantalla de la bienvenida
inicial, antes de que el demonio esté en ejecución (la elección se guarda en
cuanto arranca).

## Lo que se queda en inglés {#what-stays-english}

El texto traducido es para personas, así que todo lo que un script pueda
interpretar se queda como está: la salida de `--json`, los `code` de error, los
nombres de las herramientas MCP, los archivos de registro, los prefijos
`warning:` / `failed:` / `error:` de la salida de los trabajos, y los encabezados
de columna y los valores de estado de las listas separadas por tabuladores como
`yerd sites` y `yerd services` (las notas de texto libre de esas listas sí se
traducen). La salida de otras herramientas que ejecuta Yerd (Composer, npm, PHP,
cloudflared, …) no se traduce, y las causas técnicas citadas dentro de un mensaje
(como un error del sistema operativo) se quedan en inglés. Las descripciones de
las opciones de `--help` propias de `clap`, las etiquetas `[possible values: …]` y
los errores de análisis de argumentos también se quedan en inglés.
