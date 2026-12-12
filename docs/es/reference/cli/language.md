# Idioma {#language}

`yerd language` muestra o define el idioma de la interfaz. Un único ajuste,
guardado por el demonio en [`yerd.toml`](../configuration#language), controla la
CLI `yerd`, la aplicación de escritorio (ventanas, bandeja y menús) y los propios
mensajes del demonio.

## Comandos {#commands}

| Comando | Descripción |
| --- | --- |
| `yerd language` | Imprime el idioma actual. Funciona con el demonio detenido. |
| `yerd language <en\|fr\|es\|nl\|de\|zh>` | Cambia a inglés, francés, español, neerlandés, alemán o chino simplificado. Necesita el demonio en ejecución. |

Ambos aceptan `--json`, que imprime `{"language":"fr"}`.

## Ejemplos {#examples}

```sh
yerd language          # Language: English (en)
yerd language fr       # Langue définie sur Français (fr).
yerd language es       # Idioma cambiado a Español (es).
yerd language nl       # Taal ingesteld op Nederlands (nl).
yerd language de       # Sprache auf Deutsch (de) gesetzt.
yerd language zh       # 已将语言设为简体中文（zh）。
```

La confirmación se imprime en el nuevo idioma. La aplicación de escritorio lo
sigue en unos segundos; el siguiente comando `yerd` usa el nuevo idioma al
momento.

## Cómo se elige el idioma {#how-the-language-is-chosen}

- **Idioma guardado.** El ajuste `language` de `yerd.toml` tiene prioridad.
- **Detección automática.** En el primer arranque, el demonio guarda el idioma
  del sistema si Yerd lo admite. Por ejemplo, `fr_CA` selecciona el francés.
  En macOS, si tu shell define `LANG=C` o `LC_ALL=C`, Yerd recurre al idioma
  del sistema.
- **Configuraciones regionales chinas.** Una escritura explícita tiene
  prioridad sobre la región. `Hans` selecciona chino simplificado (incluso
  `zh-Hans-TW`) y `Hant` identifica chino tradicional (incluso `zh-Hant-CN`).
  Si se omite la escritura, solo `zh`, `zh-CN` (incluido `zh_CN.UTF-8`),
  `zh-SG` y `zh-MY` seleccionan el chino simplificado. Para el chino
  tradicional (incluidos `zh-TW`, `zh-HK` y `zh-MO`) y otras configuraciones
  regionales no admitidas, Yerd usa el inglés y deja `language` sin definir,
  para poder adoptar un idioma admitido en un arranque posterior.
- **Al actualizar desde una versión sin idiomas:** Yerd sigue en inglés.
  Cambia el idioma con `yerd language` o en Ajustes.
- **Los comandos elevados** (`sudo yerd …`, `pkexec yerd …`) leen el ajuste del
  usuario que los invoca, no el de root.

El idioma también se puede cambiar en la aplicación de escritorio en **Ajustes ›
Apariencia › Idioma**, o en la primera pantalla de la bienvenida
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
