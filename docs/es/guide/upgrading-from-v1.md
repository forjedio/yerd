# Guía de actualización {#upgrade-guide}

¿Vienes del Yerd original basado en Go (`LumoSolutions/yerd`, "v1")? Esta página explica qué ha cambiado y cómo trasladar tus sitios locales a la v2.

::: warning Es un reemplazo, no una actualización en el sitio.
Yerd v2 (`forjedio/yerd`) es una reescritura completa en Rust. Binarios distintos, una estructura en disco distinta, un formato de configuración incompatible y un conjunto de comandos rediseñado. No hay migración automática. Desinstalas la v1 y configuras la v2 desde cero.
:::

## Qué ha cambiado {#what-changed}

| Área | v1 (Go) | v2 (Rust) |
|---|---|---|
| Privilegios | dependía de `sudo` para la mayoría de las operaciones | sin root; se eleva una vez y después se ejecuta con tu usuario |
| PHP | compilado desde el código fuente | compilaciones estáticas, firmadas y ya preparadas, descargadas bajo demanda |
| Plataformas | - | macOS + Linux hoy (Windows en la [hoja de ruta](./services)) |
| Configuración y estructura | el formato de la v1 | configuración TOML y estructura nuevas e incompatibles |
| Comandos | los nombres de la v1 | rediseñados; no des por hecho que los nombres se mantienen |

Así, la v2 se instala de forma ligera y rápida (no hace falta compilador para PHP), no te pide la contraseña cada vez que tocas un sitio y se comporta igual en todos los sistemas operativos.

::: info Sin root por diseño
`sudo` solo aparece en dos sitios: al instalar el paquete del sistema (lo normal para cualquier `.deb`/`.pkg.tar.zst`) y en el `sudo yerd elevate` de una sola vez. Después, el uso diario nunca toca root. Consulta [Elevación y privilegios](./elevation).
:::

## Qué no se traslada {#what-does-not-carry-over}

- **La configuración de la v1 no se lee.** La v2 usa su propia configuración TOML; consulta la [Referencia de configuración](../reference/configuration).
- **Las versiones de PHP no se reutilizan.** Reinstala las versiones que necesites (rápido, sin compilar).
- **Los sitios no se migran.** Vuelve a estacionarlos y enlazarlos con los comandos de la v2 que verás abajo.
- **Los nombres de los comandos pueden cambiar.** Usa la [Referencia CLI](../reference/cli/) o `yerd --help`.
- **La CA local se regenera.** Confías en la nueva CA una vez durante la configuración.

## Migración paso a paso {#migration-step-by-step}

### 1. Detén y elimina la instalación de la v1 {#_1-stop-and-remove-the-v1-install}

Apaga todo lo que esté ejecutando la v1 para que no se pelee con la v2 por los puertos 80/443, el resolvedor DNS o tus dominios `.test`. Detén su demonio/servicio y después desinstala el binario de Go y sus archivos.

Si la v1 cambió el resolvedor DNS de tu sistema o instaló una CA en tu almacén de confianza, deshaz eso también (la propia desinstalación de la v1 es la herramienta adecuada). Un resolvedor obsoleto o una CA de confianza antigua es la causa más habitual de los síntomas de "funciona a medias" tras el cambio.

::: tip Consejo
Tras eliminar la v1, reinicia o vacía el DNS para que el sistema operativo olvide el resolvedor de la v1 antes de que la v2 instale el suyo.
:::

### 2. Instala Yerd v2 {#_2-install-yerd-v2}

Sigue **[Primeros pasos](./getting-started)** para instalar la app y completar su recorrido de bienvenida del primer inicio: instala e inicia el demonio por ti. También puedes instalar ahí una versión de PHP y estacionar una carpeta de proyectos, o esperar y hacerlo de forma explícita en los pasos específicos de la migración que siguen.

### 3. Ejecuta la configuración privilegiada de una sola vez {#_3-run-the-one-time-privileged-setup}

El único comando que usa root en el uso normal. Confía en la CA local, dirige `*.test` al servidor DNS de Yerd y permite que el demonio enlace los puertos 80/443:

```sh
sudo yerd elevate
```

Puedes conceder las partes por separado:

```sh
sudo yerd elevate trust       # trust the local CA in the system store
sudo yerd elevate resolver    # route *.test queries to Yerd's DNS responder
sudo yerd elevate ports       # allow the daemon to bind ports 80/443
```

Revierte cualquiera de ellas con `sudo yerd unelevate` (opcionalmente `trust`, `resolver` o `ports`). Consulta [Elevación y privilegios](./elevation).

::: tip Puertos sin elevación
Omite `sudo yerd elevate ports` y el demonio recurre a `8080`/`8443`. `yerd doctor` informa de lo que está en vigor.
:::

### 4. Reinstala las versiones de PHP que necesites {#_4-reinstall-the-php-versions-you-need}

Se descargan compilaciones estáticas ya preparadas, así que es rápido:

```sh
yerd install php 8.5
yerd install php 8.3
```

Establece una predeterminada global (determina el shim `php` de la terminal y la versión de respaldo por sitio):

```sh
yerd use 8.5
```

Comprueba qué hay instalado y qué actualizaciones hay disponibles:

```sh
yerd list php                 # installed versions + the global default
yerd list php --available     # versions installable from the distribution
yerd list php --check         # refresh "update available" status (polls now)
```

Consulta [Versiones de PHP](./php-versions) para instalaciones, actualizaciones y fijar versiones por sitio.

### 5. Vuelve a estacionar y enlazar tus sitios {#_5-re-park-and-re-link-your-sites}

Para convertir un directorio cuyas subcarpetas deben ser cada una un sitio `.test`, **estaciónalo**:

```sh
yerd park ~/Sites
#   ~/Sites/blog  ->  http://blog.test
```

Para un único proyecto servido con un nombre que elijas tú, **enlázalo**:

```sh
yerd link my-app ~/code/my-app
#   ->  http://my-app.test
```

Verifica:

```sh
yerd sites                    # every parked or linked site
yerd list parked              # the registered parked directory roots
```

Más adelante, `yerd unlink <name>` elimina un sitio enlazado y `yerd unpark <path>` desestaciona un directorio. Consulta [Sitios](./sites).

### 6. Vuelve a activar HTTPS por sitio {#_6-turn-https-back-on-per-site}

HTTPS no está activado por defecto. Actívalo en los sitios que lo necesiten:

```sh
yerd secure my-app
#   ->  https://my-app.test  (trusted, via the local CA)
```

Usa `yerd unsecure <name>` para desactivarlo. Como confiaste en la CA en el paso 3, los sitios seguros muestran un candado verde sin avisos del navegador. Consulta [HTTPS y certificados](./https).

### 7. Fija versiones de PHP por sitio (opcional) {#_7-pin-per-site-php-versions-optional}

La forma de dos argumentos de `yerd use` se aplica a un único sitio:

```sh
yerd use my-app 8.3
```

### 8. Confirma que todo está en buen estado {#_8-confirm-everything-is-healthy}

```sh
yerd status                   # daemon, proxy, DNS, ports, CA, PHP health
yerd doctor                   # diagnose common problems
yerd doctor fix               # attempt safe, unprivileged repairs
```

`yerd doctor` es especialmente útil justo después de migrar: señala un resolvedor que haya quedado de la v1, un conflicto de puertos o una CA sin confianza, y te dice qué hacer. Añade `--json` para obtener una salida legible por máquina. Consulta [Diagnóstico](./diagnostics).

## Tabla de comandos {#command-map}

Los comandos que más usarás durante la migración. Para el resto, consulta `yerd --help` y la [Referencia CLI](../reference/cli/).

| Tarea | Comando de la v2 |
|---|---|
| Estacionar un directorio de proyectos | `yerd park <dir>` |
| Enlazar un proyecto como sitio con nombre | `yerd link <name> <dir>` |
| Eliminar un sitio enlazado | `yerd unlink <name>` |
| Desestacionar un directorio | `yerd unpark <dir>` |
| Listar los sitios | `yerd sites` |
| Listar las raíces estacionadas | `yerd list parked` |
| Instalar una versión de PHP | `yerd install php <version>` |
| Establecer la versión de PHP predeterminada global | `yerd use <version>` |
| Fijar la versión de PHP de un sitio | `yerd use <site> <version>` |
| Listar / actualizar PHP | `yerd list php` · `yerd update php [<version>]` |
| Activar / desactivar HTTPS | `yerd secure <site>` · `yerd unsecure <site>` |
| Gestionar los dominios de un sitio | `yerd domain list\|add\|remove\|primary\|reset <site>` |
| Configuración privilegiada de una sola vez | `sudo yerd elevate [trust\|resolver\|ports]` |
| Revertir la configuración | `sudo yerd unelevate [...]` |
| Estado y reparación | `yerd status` · `yerd doctor` · `yerd doctor fix` |

La v2 permite que un sitio responda a varios dominios, subdominios y comodines mediante `yerd domain` (consulta la [referencia de dominios](../reference/cli/domains)). A diferencia de otras configuraciones, los subdominios son explícitos: un sitio solo responde a su dominio raíz exacto hasta que añadas más.

::: details Linaje
Yerd v2 es una reescritura completa de nuestro propio paquete v1 ([`LumoSolutions/yerd`](https://github.com/LumoSolutions/yerd)). La v1 es solo de referencia: no hay compatibilidad de comandos ni de formato de configuración. El proyecto completo está en [github.com/forjedio/yerd](https://github.com/forjedio/yerd).
:::

## Adónde ir después {#where-to-go-next}

- ¿Los conceptos son nuevos para ti? Consulta la [Introducción](./introduction) y [Funciones](./desktop-app).
- Configurar desde cero: [Primeros pasos](./getting-started).
- La lista completa de comandos: [Referencia CLI](../reference/cli/).
- El nuevo formato de configuración y la estructura: [Referencia de configuración](../reference/configuration).
