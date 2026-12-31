# Archivo de proyecto (.yerd.toml) {#project-file-yerd-toml}

Un `.yerd.toml` en la raíz de un proyecto describe cómo debe servir Yerd ese
proyecto: su nombre de sitio, la versión de PHP, HTTPS, una versión de Node opcional, dominios
adicionales, encabezados de respuesta, reglas de ruta de proxy, los servicios que necesita y las
extensiones de PHP que espera. Versiónalo, y un compañero de equipo tendrá un sitio funcionando con dos
comandos:

```sh
git clone git@github.com:acme/shop.git && cd shop
yerd init
```

`yerd init` lee el archivo, enlaza la carpeta, instala las versiones de PHP y de Node
que pide cuando faltan, instala e inicia sus servicios
e informa de cada elemento sobre la marcha. Volver a ejecutarlo no cambia nada que ya
coincida.

```toml
# Yerd project file. Commit it, then teammates run `yerd init`.
# Reference: https://yerd.app/reference/project-file

name = "acme"
php = "8.4"
secure = true
node = "22"
domains = ["*.acme", "admin.acme"]
extensions = ["imagick", "redis"]

[headers]
Access-Control-Allow-Origin = "*"

[proxy_rules]
"/app" = "http://127.0.0.1:3000"

[services]
mysql = "8.4"
redis = "*"
```

Todas las claves son opcionales. Consulta la [referencia de `.yerd.toml`](../reference/project-file)
para cada campo, su validación y cómo se escribe.

::: tip `.yerd.toml` no es `yerd.toml`
[`yerd.toml`](../reference/configuration) es el archivo de estado por usuario de Yerd,
que pertenece al demonio. `.yerd.toml` (con el punto inicial) es un pequeño archivo que
versionas dentro de un proyecto. Yerd solo lo lee cuando lo aplicas; nunca se
consulta al servir peticiones.
:::

## Crear uno {#creating-one}

Ejecuta `yerd init` en una carpeta de proyecto que no tenga `.yerd.toml`. Un breve asistente
pregunta el nombre del sitio, la versión de PHP, HTTPS, la versión de Node, los servicios, los dominios
adicionales y las extensiones de PHP necesarias, cada uno rellenado a partir del sitio que ya
sirve la carpeta (o a partir del nombre de la carpeta y tu PHP predeterminado si es
nuevo). Después muestra el archivo que va a escribir y pregunta antes de escribirlo:

```text
$ yerd init
Site name [shop]:
PHP version [8.4]:
Serve over HTTPS? [y/N]: y
Node version (blank = not managed, `none` clears): 22
Services (comma list of engine[@version], e.g. mysql@8.4, redis): mysql@8.4, redis
Extra domains without the TLD (comma list, e.g. admin.acme, *.acme): admin.shop
Required PHP extensions (comma list, e.g. redis, imagick): redis

# Yerd project file. Commit it, then teammates run `yerd init`.
...
Write .yerd.toml and apply it? [Y/n]:
```

Los encabezados de respuesta, las reglas de ruta de proxy y el tiempo de inactividad que ya
tenga el sitio pasan al archivo sin preguntar. El demonio escribe el archivo y lo aplica de
inmediato. El asistente necesita una terminal: sin ella (o con `--json`), `yerd init`
en una carpeta sin archivo termina con un error de uso.

Para escribir el archivo a partir de los ajustes actuales de un sitio sin ninguna pregunta,
ejecuta `yerd init --export` o usa **Exportar a .yerd.toml** en la app de escritorio (consulta
[más abajo](#sharing-your-changes)).

## Aplicar uno {#applying-one}

Con un `.yerd.toml` presente, `yerd init` lo aplica, junto con tus
[cambios locales](#local-changes) si los hay, y muestra una línea por elemento. Lo único que pregunta es si ejecutar los
[`[[processes]]`](./site-processes#sharing-processes-with-your-team) del archivo, y solo
cuando declaran comandos que aún no has aprobado:

```text
$ yerd init
Applying /Users/me/Code/shop/.yerd.toml
applied: linked shop
installed: PHP 8.4
applied: PHP 8.4
applied: HTTPS on
applied: domain admin.shop.test
installed: Node 22
applied: Node 22
installed: mysql 8.4.9
unchanged: redis *
unchanged: extension redis
done: 8 applied, 2 unchanged, 0 warning(s), 0 failed
```

Cada línea empieza por lo que ocurrió: `applied:`, `installed:`, `started:`,
`unchanged:`, `warning:` o `failed:`. La tarea se ejecuta en el demonio, así que la
app de escritorio y la CLI aplican un archivo de forma idéntica.

Lo que hace la aplicación, en orden:

1. **Sitio.** Una carpeta que aún no es un sitio se enlaza con `name` (o con el
   nombre de la carpeta si falta `name`, la misma regla que `yerd link`). Una carpeta
   que ya está enlazada conserva su nombre. Una carpeta estacionada cuyo nombre difiere
   de `name` se enlaza con `name`; su versión de PHP y su ajuste de HTTPS como carpeta estacionada
   se mantienen salvo que el archivo los fije, y lo mismo una raíz web que hayas fijado
   a mano (si no, el sitio enlazado la detecta automáticamente).
2. **PHP, HTTPS, dominios, encabezados y reglas de ruta.** Cada valor declarado se fija
   en el sitio. A los dominios se les añade tu TLD, así que `admin.acme` pasa a ser
   `admin.acme.test`. Una regla de ruta cuyo prefijo ya tiene el sitio con un
   destino distinto se redirige al nuevo.
3. **Node.** El selector `node` pasa a ser la preferencia de Node guardada del sitio.
4. **Procesos.** Cada entrada `[[processes]]` se añade al sitio, o sustituye al
   proceso del mismo nombre; luego los procesos del sitio se ordenan como en el
   archivo (los que añadiste localmente van detrás) y se fija `idle_timeout`. Como son comandos
   que se ejecutarán en tu máquina, la aplicación primero los muestra todos completos y pregunta;
   consulta [Procesos de sitio](./site-processes#sharing-processes-with-your-team).
5. **Servicios.** Cada servicio se instala y se inicia según haga falta.
6. **Extensiones.** Cada extensión se comprueba contra la versión de PHP del sitio.

La aplicación solo **añade y actualiza**. No se quita nada que falte en el archivo: un
dominio, encabezado o regla de ruta que añadiste localmente se queda.

### Instalaciones {#installs}

La aplicación instala lo que el archivo necesita y aún no tienes: una versión de PHP, una
versión de Node que coincida con `node` y motores de servicios. Cada instalación es su propia
línea `installed:`, y solo ocurre cuando ejecutas `yerd init` o aplicas desde la
app. Las versiones antiguas de PHP (anteriores a 8.2) nunca se instalan así: ese elemento
falla indicando el comando `yerd install php <version> --legacy` que hay que ejecutar antes.

### Advertencias y fallos {#warnings-and-failures}

La aplicación nunca sobrescribe algo que pertenece a otro lugar. Estos casos se notifican como
líneas `warning:` y la tarea termina con éxito igualmente:

- un dominio que ya sirve otro sitio (`...; skipped`);
- una carpeta enlazada con un nombre distinto de `name`;
- un servicio instalado solo en una versión fuera de la declarada (con el
  comando `yerd service change-version` para cambiarla);
- una extensión necesaria que no está disponible (con el comando `yerd xdebug on` o
  `yerd php ext add` para solucionarlo);
- un `.nvmrc` o `.node-version` que fija otra versión de Node.

Una línea `failed:` es un elemento que no se pudo aplicar, como una descarga
que falló sin conexión o una versión antigua de PHP que no está instalada. Los
demás elementos se siguen ejecutando, el sitio sigue enlazado y la tarea termina como fallida con
"N item(s) could not be applied". `yerd init` sale entonces con `1`. Corrige la causa
y vuelve a ejecutar `yerd init`.

## Servicios y prefijos de versión {#services-and-version-prefixes}

El valor de un servicio es un **prefijo** de versión, que se compara parte por parte: `"8.4"`
coincide con `8.4.9` pero no con `8.40.1`, `"8"` coincide con cualquier `8.x`, y `"*"` coincide con
cualquier versión.

- Hay instalada una versión que coincide: se inicia si no está en marcha.
- No hay nada instalado: se instala e inicia la versión disponible más reciente que coincide con el
  prefijo.
- Solo hay instaladas otras versiones, o el servicio está configurado para ejecutar una que
  no coincide: una advertencia, y no se cambia nada.

Los motores son `mysql`, `mariadb`, `postgres`, `mongodb`, `clickhouse`, `redis`,
`meilisearch` y `elasticsearch`. Para `mongodb`, fija una versión mayor o menor (`mongodb = "8"`): MongoDB
solo ofrece el parche actual de cada rama, así que un parche completo no se puede
instalar de nuevo una vez sale el siguiente. Una versión coincidente que ya está
instalada sigue cumpliendo la fijación, ya que primero se comprueban las versiones instaladas.
Para `clickhouse`, fija una rama de versiones (`clickhouse = "26.8"`): ClickHouse solo ofrece
el parche más reciente de cada rama que lista. Para `elasticsearch`, fija una versión mayor
o la rama 8.19 (`elasticsearch = "9"` o `"8.19"`): Elasticsearch solo ofrece
las 9.x y 8.19.x más recientes publicadas.
La aplicación no crea bases de datos; usa [`yerd db create`](../reference/cli/db).

## Cambios locales {#local-changes}

`.yerd.toml` contiene lo que comparte el equipo. Una vez que un proyecto tiene uno, cambiar
el sitio con los comandos habituales o en la app de escritorio no toca ese archivo: el
cambio se guarda a su lado, en `.yerd.local.toml`:

| Cambio | Se guarda en `.yerd.local.toml` como |
| --- | --- |
| `yerd use`, el selector de PHP | `php` |
| `yerd secure` / `unsecure`, el interruptor de HTTPS | `secure` |
| `yerd domain add` / `remove` / `primary` / `reset` | `domains` |
| `yerd header set` / `remove` | `[headers]` |
| `yerd proxy add` / `edit` / `remove` para una regla de ruta | `[proxy_rules]` |
| `yerd node use <v> --site`, `yerd node unset --site` | `node` |
| `yerd processes settings <SITE> --idle-timeout`, **Detener tras inactividad** en la app | `idle_timeout` |

El archivo local es solo de tu máquina. Yerd no modifica tu `.gitignore`, así que añade el
archivo una vez:

```txt
.yerd.local.toml
```

Contiene solo lo que difiere de `.yerd.toml`, así que todo lo demás sigue al archivo
versionado. Devolver un ajuste a su valor versionado lo quita del archivo local. Al aplicar
el proyecto (`yerd init`, o **Aplicar .yerd.toml** en la app) se leen los dos archivos, y el
local prevalece donde coinciden.

Yerd solo crea el archivo local en una carpeta que tiene un `.yerd.toml`. Hacer principal un
dominio nuevo lo añade a `domains` (qué dominio es el principal no se guarda). Los cambios en
los servicios, las extensiones y los procesos no se guardan en ninguno de los dos archivos.

### Eliminaciones {#removals}

Cuando quitas algo que `.yerd.toml` declara, como un dominio o un encabezado, el archivo
local lo incluye en `[removed]`, así que volver a aplicar el proyecto no lo recupera. Si lo
añades de nuevo, la entrada desaparece.

Una eliminación solo impide que la aplicación añada el elemento. Aplicar nunca quita nada de
un sitio, así que un elemento que pongas a mano en `[removed]` permanece en un sitio que ya lo
tiene hasta que lo quites también allí.

### Compartir tus cambios {#sharing-your-changes}

Para que los ajustes actuales del sitio pasen a ser los del equipo, expórtalos: elige
**Exportar a .yerd.toml** en la app de escritorio, o ejecuta esto en la carpeta del proyecto:

```sh
yerd init --export
```

La exportación escribe los ajustes en `.yerd.toml` y luego borra `.yerd.local.toml`. Si el
archivo local no se puede borrar, la exportación informa de un error, pero `.yerd.toml` ya se
ha escrito; puedes exportar de nuevo sin riesgo.

Solo la exportación borra el archivo local. Si ya hay uno en la carpeta cuando el asistente de
`yerd init` o una [importación](./importing-from-other-tools) crea `.yerd.toml`, se conserva y
sigue prevaleciendo sobre el archivo nuevo.

::: warning No se conservan los comentarios
Cuando Yerd escribe cualquiera de los dos archivos lo genera de nuevo: claves en un orden
fijo, arrays y tablas ordenados, y un comentario de cabecera de dos líneas al principio. Al
exportar se pierden tus propios comentarios y formato en `.yerd.toml`; un cambio local
posterior los pierde en `.yerd.local.toml`.
:::

Si cualquiera de los dos archivos es un enlace simbólico, ocupa más de 64 KiB o no es válido,
`yerd init` se niega a aplicar el proyecto, y los cambios posteriores del sitio no se guardan
hasta que lo corrijas. Consulta la
[referencia de los ajustes locales](../reference/project-file#local-overrides) para ver todas
las claves.

## Precedencia de Node {#node-precedence}

La clave `node` fija la **preferencia de Node guardada** del sitio, la misma que fija
`yerd node use <version> --site`. Se sigue aplicando el orden habitual de Node:

1. el `.nvmrc` o `.node-version` más cercano, buscando en el directorio actual
   y luego en cada padre hasta el directorio del proyecto (en un directorio que tenga
   ambos, gana `.nvmrc`; un archivo más cercano al directorio actual gana a uno
   más arriba, sea del tipo que sea),
2. después, la preferencia guardada (lo que fija `node`),
3. después, la predeterminada global.

Así que un `.nvmrc` que nombra otra versión gana a `node`; la aplicación avisa de ello
y el asistente lo menciona antes de la pregunta sobre Node. Omite `node` para que
Yerd no gestione Node en absoluto en el proyecto. Consulta [Node.js](./node#per-site-versions).

## En la app de escritorio {#in-the-desktop-app}

- **Enlazar una carpeta existente** busca un `.yerd.toml` en cuanto eliges una
  carpeta o escribes su ruta. Cuando lo hay, muestra **Esta carpeta tiene un
  .yerd.toml.** con un interruptor **Aplicarlo después de enlazar**, activado por defecto. El
  nombre del sitio sale entonces del archivo y los controles de PHP y HTTPS se ocultan;
  **Enlazar sitio** aplica el archivo, y un aviso informa del resultado con su
  número de advertencias. Desactiva el interruptor para enlazar la carpeta con un nombre que
  elijas, con la versión de PHP predeterminada y HTTPS desactivado; los controles de PHP y HTTPS
  siguen ocultos, y los cambios posteriores en cualquiera de ellos se guardan en
  `.yerd.local.toml`. Un archivo no válido se notifica en el diálogo y aun así
  puedes enlazar con normalidad. Si haces clic en **Enlazar sitio** antes de que termine la búsqueda
  y esta encuentra un archivo, todavía no se enlaza nada: el diálogo muestra el
  archivo y espera un segundo clic.
- El menú **···** de un sitio tiene **Aplicar .yerd.toml**, que aplica el archivo de la
  carpeta del sitio (útil para sitios estacionados, que nunca pasan por el diálogo de
  enlace), y **Exportar a .yerd.toml**, que escribe en el archivo el PHP, HTTPS,
  los dominios, los encabezados, las reglas de ruta, la preferencia de Node y el tiempo de
  inactividad actuales del sitio, y luego borra `.yerd.local.toml`. El tiempo de inactividad se
  omite cuando el sitio sigue el valor global predeterminado. Exportar conserva el `name`,
  `[services]`, `extensions` y `[[processes]]` del archivo, y un selector `node`
  que coincida con la preferencia guardada (así `node = "22"` se mantiene después de
  instalar una 22.x más reciente). No añade procesos que el archivo no declare ya. Cuando una
  carpeta estacionada también se ha enlazado con otro nombre, el archivo pertenece al sitio
  enlazado: exportar el estacionado se rechaza con un error que nombra el sitio enlazado que hay
  que exportar en su lugar.

## Limitaciones {#limitations}

- **Las carpetas estacionadas también conservan su nombre de estacionadas.** Aplicar un archivo cuyo `name`
  difiere del nombre de una carpeta estacionada enlaza la carpeta con `name`, pero el
  nombre de host estacionado también sigue apuntando a ella hasta que desestacionas el directorio
  padre o renombras la carpeta.
- **No se admiten los proxies de host completo.** `[proxy_rules]` cubre las reglas de ruta del
  sitio, incluido el caso de Reverb; los proxies de host completo son nombres globales no
  ligados a un proyecto, así que añádelos con [`yerd proxy add`](../reference/cli/proxies).
- **Las extensiones solo se comprueban.** Xdebug, FFI y las extensiones personalizadas se aplican a
  todos los sitios de una versión de PHP, y una extensión personalizada es una ruta en una sola máquina,
  así que la aplicación informa de lo que falta y nunca las cambia. Reconoce
  las extensiones compiladas en PHP, las extensiones personalizadas registradas, Xdebug cuando
  está activado y el pcov incluido, que es solo para la CLI (usa `phpcover`).
- **Solo Node.** Bun es una herramienta única y global en Yerd, sin versión por sitio,
  así que no se puede declarar.
- **Sin servicios por sitio.** El servicio Reverb de un sitio (`reverb:<site>`) y otros
  servicios por sitio no forman parte del archivo.
- **Los dominios principales** y los dominios predeterminados suprimidos no se representan.
- **Se rechazan los enlaces simbólicos.** Un `.yerd.toml` o `.yerd.local.toml` que es un enlace
  simbólico no se lee, ni se aplica ni se reescribe.
- **Los comentarios se pierden** cuando Yerd reescribe cualquiera de los dos archivos (ver más arriba).

## Consulta también {#see-also}

- [Referencia de `.yerd.toml`](../reference/project-file) - todos los campos y reglas.
- [`yerd init`](../reference/cli/init) - el comando, su salida y sus códigos de salida.
- [Sitios](./sites) - estacionar, enlazar y dominios.
- [Servicios y bases de datos](./services) - instalar y ejecutar motores.
