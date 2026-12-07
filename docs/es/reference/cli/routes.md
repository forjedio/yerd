# Reglas de enrutamiento {#routing-rules}

Una **regla de enrutamiento** dice: las URI bajo un prefijo de ruta que no coinciden con ningún archivo real
las gestiona un destino *dentro del sitio*. Es el equivalente con archivos locales de una
[regla de ruta de proxy](./proxies), que reenvía a un servicio independiente en ejecución.

Dos formas, un mismo mecanismo:

- Un **controlador frontal anidado**: `/api` → `api/index.php`, para un portal PHP
  antiguo al que le creció una API (una app de Yii, CodeIgniter o Slim montada en un
  subdirectorio). Peticiones como `POST /api/user/login` llegan a la app anidada con
  su URI original intacta, así que su propio enrutador puede gestionarlas.
- Una **SPA de JavaScript**: `/` → `index.html`, para que los enlaces profundos de la History API como
  `/dashboard/settings` sirvan el shell de la app en lugar de dar un 404.

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd route add <SITE> <PREFIX> <TARGET>` | Añade una regla: las URI bajo `<PREFIX>` sin archivo real las gestiona `<TARGET>`. | `yerd route add portal /api api/index.php` |
| `yerd route remove <SITE> <PREFIX>` | Quita una regla por su prefijo de ruta. | `yerd route remove portal /api` |
| `yerd route list [SITE]` | Lista las reglas de enrutamiento, opcionalmente de un solo sitio. | `yerd route list portal` |

```sh
# A legacy portal with a Yii API mounted at /api
yerd route add portal /api api/index.php
curl -X POST http://portal.test/api/user/login   # → api/index.php

# A Vite/Vue/React build: deep links serve the app shell
yerd route add dashboard / index.html
curl http://dashboard.test/settings/profile      # → index.html

yerd route list
yerd route remove portal /api
```

## Cómo se aplica una regla {#how-a-rule-is-applied}

Exactamente como `try_files $uri $uri/ <target>` de nginx:

1. Un **archivo real** gana. `portal.test/api/openapi.json` sirve ese archivo si
   existe en disco, haya regla o no.
2. Un **directorio real** sigue recibiendo su redirección con barra final y su propio
   `index.php` o `index.html`.
3. Solo entonces se aplica la regla, y el destino gestiona la petición.

El `<TARGET>` es una ruta relativa a la raíz web del sitio, nunca una ruta
absoluta y nunca con `..`. Se comprueba contra el sistema de archivos real en
cada petición, así que un enlace simbólico que se resuelve fuera de la raíz de documentos del sitio
se rechaza en lugar de servirse o ejecutarse.

La coincidencia de prefijos respeta los límites y gana el prefijo más largo: `/api` coincide con
`/api` y `/api/user` pero no con `/apix`, y un sitio con `/` y `/api` a la vez
envía `/api/user` a la regla de `/api`. Un prefijo `/` lo captura todo.

Un destino `.php` se ejecuta con PHP-FPM como controlador frontal y acepta **todos** los
métodos HTTP: eso es lo que hace que `POST /api/user/login` funcione. Cualquier otro destino
se sirve como archivo estático y solo responde a `GET` y `HEAD`; todo lo demás recibe
`405 Method Not Allowed`.

::: warning Un recurso que falta bajo una regla `/` devuelve 200, no 404
Con una regla general `/` → `index.html`, una petición de un
`/assets/app.js` que de verdad falta sirve `index.html` con un `200`, así que el navegador informa de un error de
sintaxis de JavaScript en lugar de un 404 limpio. Es deliberado, y es lo que hacen
`try_files` y el propio servidor de vista previa de Vite: la regla no puede distinguir "una ruta que
gestiona la SPA" de "un recurso que debería haberse compilado" sin adivinar a partir de la
extensión del archivo. Si un script no se puede analizar, comprueba que el recurso se compiló.
:::

## Enrutamiento automático de SPA {#automatic-spa-routing}

Un sitio cuya raíz web contiene un `index.html` y **ningún** `index.php` recibe
enrutamiento de History API automáticamente, sin configurar ninguna regla. Enlaza una app
compilada de Vue/React/Svelte y sus enlaces profundos funcionan de inmediato.

Añadir un `index.php` lo desactiva, para que un `index.html` suelto nunca oculte
una app PHP.

## Comparación con los otros comandos de enrutamiento {#compared-with-the-other-routing-commands}

| | Qué hace |
| --- | --- |
| `yerd route` | URI sin coincidencia bajo un prefijo → **un archivo dentro del sitio**. |
| [`yerd proxy`](./proxies) | Un host completo o un prefijo de ruta → **un servicio independiente en ejecución** por HTTP. |
| `yerd front-controller <site> on\|off` | Si las peticiones pueden ejecutar directamente un `.php` concreto, o deben pasar por el único `index.php` del sitio. |

Las reglas de enrutamiento funcionan en ambos modos de controlador frontal. Cuando un sitio tiene a la vez una
regla de ruta de proxy y una regla de enrutamiento en el mismo prefijo, gana la regla de proxy:
intercepta la petición antes de que se ejecute la resolución de PHP.

## Dónde se guardan las reglas {#where-rules-are-stored}

En la tabla `[route_rules]` de `yerd.toml` (esquema v21+), con el nombre del sitio como clave para
los sitios enlazados y la raíz de documentos para los estacionados: la misma división que usan
[`[proxy_rules]`](./proxies) y `[domains]`. Las reglas sobreviven a que un sitio se
enlace o desenlace, y se eliminan cuando se desestaciona su raíz estacionada. Los cambios
se aplican de inmediato; no hace falta reiniciar.
