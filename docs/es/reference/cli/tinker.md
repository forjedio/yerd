# Tinker

`yerd tinker` ejecuta código PHP una vez dentro del contexto de la aplicación de
un sitio Laravel, el mismo que te da `php artisan tinker`, y muestra el
resultado. La aplicación de escritorio tiene el mismo ejecutor: abre el menú
`···` de un sitio Laravel y elige **Tinker**.

<ThemedImage light="/images/site-tinker-light.webp" dark="/images/site-tinker-dark.webp" alt="El diálogo de Tinker para acme-shop: una consulta de Order agrupada por estado en el editor y, debajo, su resultado, una colección con paid 18, pending 4 y refunded 1" />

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

## Qué se muestra {#what-gets-printed}

- Todo lo que imprime el propio código (`echo`, `dump()`, `print_r`).
- El valor de la **última expresión**, como lo muestra la REPL de Tinker, en el
  formato `dump()` de Laravel. `User::count()` muestra `42` sin necesidad de
  `dump()`. Si la última sentencia no es una expresión, como un `foreach`, no se
  muestra ningún valor.

Una excepción, un error de sintaxis, un error de PHP o un `exit(n)` con un `n`
distinto de cero termina la ejecución con código de salida 1, y se muestra el
mensaje si lo hay. Ctrl-C cancela la ejecución; pulsa otra vez para dejar de
esperar.

Con [`--json`](./#json-output) no se transmite nada sobre la marcha: `yerd`
espera a que termine la ejecución y muestra la respuesta `job_progress` final,
con la salida recogida en `log`. El daemon conserva las 5.000 líneas más
recientes de una ejecución, así que si imprime más entre dos consultas se
pierden las primeras. El código de salida es el mismo que sin `--json`.

## Cómo se ejecuta {#how-it-runs}

El daemon ejecuta `php artisan tinker` en la raíz del proyecto del sitio, con la
**versión de PHP del sitio** y su configuración de CLI. El código llega a PHP
por stdin, así que el proceso de PHP nunca lo tiene en sus argumentos. Con
`-e '<código>'`, el propio proceso `yerd` sí lo tiene en sus argumentos
mientras dura la ejecución; usa `-e -` y pasa el código por una tubería si no
debe aparecer en la lista de procesos. Una ejecución se detiene a los 5 minutos
y el código está limitado a 256 KB.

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
propio almacenamiento, para volver a ejecutarlos desde **Historial**. Los
fragmentos se guardan como texto plano, así que evita pegar secretos que no
quieras conservar. La CLI no
guarda historial; el de tu shell ya tiene tus comandos.

<ThemedImage light="/images/site-tinker-history-light.webp" dark="/images/site-tinker-history-dark.webp" alt="El menú Historial del diálogo de Tinker abierto, con los seis fragmentos más recientes de acme-shop, del más nuevo al más antiguo" />
