# Tinker

`yerd tinker` ejecuta código PHP una vez dentro del contexto de la aplicación de
un sitio Laravel, el mismo que te da `php artisan tinker`, y muestra el
resultado. La aplicación de escritorio tiene el mismo ejecutor: abre el menú
`···` de un sitio Laravel y elige **Tinker**.

```sh
yerd tinker [SITE] -e <CODE>
```

| Argumento / opción | Descripción |
| --- | --- |
| `SITE` | Nombre del sitio. Por defecto, el sitio cuyo proyecto contiene el directorio actual. |
| `-e`, `--execute <CODE>` | El código a ejecutar, sin `<?php`. Pasa `-` para leerlo desde stdin. |

```sh
cd ~/Sites/my-app
yerd tinker -e 'User::count()'
# 42

yerd tinker my-app -e 'config("app.env")'
# "local"

yerd tinker -e - < scripts/backfill.php
```

## Qué se muestra

- Todo lo que imprime el propio código (`echo`, `dump()`, `print_r`).
- El valor de la **última expresión**, como lo muestra la REPL de Tinker, en el
  formato `dump()` de Laravel. `User::count()` muestra `42` sin necesidad de
  `dump()`. Si la última sentencia no es una expresión, como un `foreach`, no se
  muestra ningún valor.

Una excepción, un error de sintaxis o un error de PHP termina la ejecución con
código de salida 1 y se muestra su mensaje. Ctrl-C cancela la ejecución; pulsa
otra vez para dejar de esperar.

## Cómo se ejecuta

El daemon ejecuta `php artisan tinker` en la raíz del proyecto del sitio, con la
**versión de PHP del sitio** y su configuración de CLI. El código llega a PHP
por stdin, así que nunca aparece en la lista de procesos. Una ejecución se
detiene a los 5 minutos y el código está limitado a 256 KB.

El proyecto necesita `laravel/tinker`, que las nuevas aplicaciones Laravel ya
incluyen. Si falta, la ejecución se rechaza con la indicación
`composer require laravel/tinker`.

::: info No disponible para agentes de IA
Tinker no se ofrece por [MCP](./mcp): los agentes ya tienen una shell, y
ejecutar código a través de Yerd sería una nueva vía de entrada. La salida
también puede contener valores de configuración o datos de usuarios, así que el
daemon oculta las ejecuciones de Tinker también a la herramienta `job_status` de
los agentes.
:::

La aplicación de escritorio guarda los últimos 20 fragmentos de cada sitio en su
propio almacenamiento, para volver a ejecutarlos desde **Historial**. La CLI no
guarda historial; el de tu shell ya tiene tus comandos.
