# Insights {#insights}

**Insights** muestra cómo rinden las peticiones de un sitio y dónde falla su trabajo con la
base de datos. Añade un sitio y Yerd cronometra cada petición PHP que sirve,
las agrupa por ruta y señala problemas de consultas como N+1, consultas duplicadas,
consultas lentas y lecturas demasiado grandes. Junto a las cifras tienes el **Feed en vivo**:
la salida de `dump()` / `dd()`, consultas, jobs, vistas, logs, eventos de caché y llamadas
HTTP salientes, transmitidos mientras se ejecuta tu app.

Todo está en la página **Insights** de la
navegación lateral de la [app de escritorio](./desktop-app). **Tu aplicación no necesita
cambios**: ni `composer require`, ni service provider, ni `auto_prepend_file`.

::: info La grabación es por sitio
Insights no graba nada hasta que empiezas a grabar un sitio, e iniciar uno
no afecta a ningún otro. Los sitios que no se graban apenas cuestan
nada: no se guardan tiempos para ellos y la extensión PHP no hace ningún trabajo en sus
peticiones.
:::

::: tip Funciona mejor con Laravel
Los tiempos, las rutas y los códigos de estado funcionan con cualquier sitio PHP que Yerd sirva mediante
PHP-FPM. Las consultas y los dumps no dependen del framework (las consultas se observan a nivel de
`PDO`). Las plantillas de ruta como `/orders/{order}`, y las categorías de jobs, vistas, logs
y caché, vienen de Laravel; las demás apps se agrupan por su ruta de URL
normalizada, o por script en los sitios que ejecutan archivos `.php` directamente.
:::

## Empezar a grabar {#start-recording}

1. Abre **Insights**. Mientras no se grabe ningún sitio, la página dice **No se está grabando
   ningún sitio**; haz clic en **Añadir un sitio** (o en la pestaña **+ Añadir un sitio** de
   la barra bajo la cabecera de la página).
2. Elige un sitio de la lista con búsqueda (primero los favoritos). Yerd empieza a grabarlo
   de inmediato y le da una pestaña.
3. Carga cualquier página del sitio. Los archivos estáticos (CSS, JS, imágenes) se omiten y se
   cuentan aparte; la primera petición PHP aparece en un par de segundos.

<ThemedImage light="/images/insights-empty-light.webp" dark="/images/insights-empty-dark.webp" alt="La página Insights sin ningún sitio grabándose: la barra de sitios muestra solo + Añadir un sitio, y la página explica Insights con un botón Añadir un sitio" />

### Pestañas de sitio {#site-tabs}

Cada sitio que estás grabando, o que has pausado, tiene una pestaña en la barra bajo la
cabecera de la página, primero los favoritos. Haz clic en una pestaña para cambiar de sitio; la barra se desplaza cuando
hay muchos. Un punto verde indica que el sitio se está grabando y uno gris que
está en pausa.

- **+** abre el selector de sitios para añadir otro. Los sitios que ya tienen pestaña
  aparecen atenuados.
- **×** en una pestaña deja de grabar ese sitio y cierra la pestaña. Sus datos se quedan
  en disco hasta que caducan (consulta [Almacenamiento](#storage)).

Si abres un sitio que no tiene pestaña (por ejemplo, desde el menú **⋯ ▸ Insights**
de un sitio), ves lo que se grabó para él en las últimas 24 horas o, si no hay
nada, un botón **Iniciar la grabación**. Si sus datos son anteriores al intervalo
seleccionado, la página también ofrece **Mostrar las últimas 24 horas**. Un sitio en pausa sin nada grabado todavía
ofrece **Reanudar la grabación**.

### Controles de la página {#page-controls}

La parte derecha de la cabecera de la página contiene:

- **5m / 1h / 24h** elige el intervalo de tiempo que muestran todas las pestañas.
- **Pausar** deja de grabar el sitio abierto, pero conserva su pestaña y todo lo
  grabado, para que puedas seguir consultándolo sin que entren peticiones nuevas. Vuelve a pulsarlo
  para reanudar. Usa la **×** de la pestaña cuando hayas terminado con un sitio.
- El botón de **papelera** borra todo lo grabado para el sitio (peticiones, puntos del
  gráfico y problemas descartados). La grabación sigue activada, en pausa o desactivada, como estaba.
- El botón de **controles deslizantes** abre los [Ajustes de Insights](#thresholds-and-capture-settings).

Qué sitios se están grabando se guarda en la configuración de Yerd, así que sobrevive a los reinicios.
Qué sitios están en pausa lo recuerda la app de escritorio en esta máquina.

La página tiene cuatro pestañas: **Resumen**, **Peticiones**, **Problemas** y **Feed en vivo**.

## Resumen {#overview}

El Resumen sintetiza el intervalo seleccionado:

- **Indicadores KPI:** **P50 · en caliente** y **P95 · en caliente** (mediana y percentil 95 del
  tiempo de respuesta de las peticiones en caliente), **Peticiones** (con una tasa por minuto y el
  número de archivos estáticos omitidos), **Con error** (la proporción de peticiones que devolvieron un
  5xx o nunca llegaron a PHP, con los recuentos de 5xx y 4xx) y **Consultas / petición** (la media, más el
  máximo de consultas que ejecutó una sola petición y en qué ruta). En 5m y 1h, el indicador P50
  se compara con la ventana anterior de la misma duración, y el indicador P95 señala
  un pico cuando un punto del intervalo fue mucho más lento que el resto.
- **Línea de estado:** cuántas [peticiones en frío](#cold-starts) se apartaron, y
  si se perdió algo ("Todas las peticiones grabadas, 0 muestras perdidas", o
  cuántas peticiones y tramas de la extensión se perdieron).
- **Latencia en el tiempo:** la línea p50, la banda p95 y puntos de error a lo largo del
  intervalo. Los minutos sin peticiones en caliente se unen con una línea discontinua y una banda
  atenuada, y un punto ámbar marca el pico p95 (pasa el ratón por encima para ver la hora y el valor).
- **En qué se va el tiempo:** una petición en caliente media dividida en **PHP /
  aplicación**, **Base de datos**, **HTTP saliente** y **Esperando un worker**.
- **Problemas detectados:** los principales problemas del intervalo (consulta [Problemas](#issues)).
- **Rutas / Peticiones / Consultas:** las rutas con su método, tipos de problema,
  número de peticiones, latencia (p50, con el p95 debajo), consultas por petición y parte
  del tiempo total; las 10 peticiones más lentas del intervalo; y las formas de consulta
  más costosas con su número de ejecuciones, tiempo total y tiempo medio. Haz clic en la cabecera de una
  columna para ordenar por ella, y otra vez para invertir el orden. Las rutas empiezan ordenadas por
  ruta, de la A a la Z; ordena por **% del tiempo** para poner primero las más pesadas. Las rutas y
  las consultas son las 50 principales por tiempo total, y el pie lo indica cuando un sitio tiene
  más.

<ThemedImage light="/images/insights-overview-light.webp" dark="/images/insights-overview-dark.webp" alt="El Resumen de Insights de acme.test en la última hora, con pestañas de sitio para acme, crm, acme-api, un invoicing en pausa y portal: indicadores de P50, P95, peticiones, errores y consultas por petición, la línea de estado de peticiones en frío, el gráfico de latencia con algunos minutos vacíos unidos y un punto ámbar de pico p95, en qué se va el tiempo y la lista de problemas detectados" />

El tiempo es el del proxy: lo que el navegador esperó realmente. El trabajo que hace tu app
después de enviar la respuesta (por ejemplo, el middleware terminate de Laravel) no
se cuenta.

## Peticiones {#requests}

La pestaña **Peticiones** lista las peticiones grabadas con su método, ruta, estado,
tiempo y recuentos de consultas y dumps. Filtra por ruta de URL, estado o ruta, y alterna entre
**Lentas primero** y **Recientes**.

Elige una petición para ver en qué se fue su tiempo:

- **Cabecera y desglose:** la ruta, el estado y el tiempo, y una barra que divide la
  petición en tiempo de aplicación, base de datos, HTTP y espera en cola.
- **Problemas:** cada problema que provocó la petición, con botones de icono para **abrir el
  código en tu editor**, **copiar un prompt de IA** que pide a un agente de código
  investigarlo y corregirlo, y **descartarlo**. Dos o más problemas comparten un mismo
  cuadro de aviso que empieza contraído en un recuento ("3 problemas detectados"); haz clic en él
  para desplegarlo. Un problema descartado se reduce a una nota de una línea con **Restaurar**.
- **Cronología de eventos:** las consultas, dumps, caché, logs, HTTP, jobs y
  vistas de la petición, cada uno con una breve etiqueta de tipo (pasa el ratón para ver el nombre), un botón para copiar
  y una pista que muestra dónde empezó y terminó dentro de la petición. Las etiquetas filtran
  la cronología por tipo, y las consultas repetidas de un N+1 se agrupan en una
  fila que puedes desplegar para ver cada binding.
- **Fases de Laravel:** en las apps Laravel, la cronología se agrupa en **Boot**,
  **Middleware**, **Controlador** y **Terminate**, en orden, cada una con su
  inicio, duración y número de eventos. Haz clic en una fase para contraerla o desplegarla.
  Las fases necesitan la [extensión PHP actualizada](#the-php-extension); las demás apps tienen una
  cronología plana.

En una ventana estrecha, la lista se convierte en una tabla y la petición se abre en un panel lateral.

<ThemedImage light="/images/insights-requests-light.webp" dark="/images/insights-requests-dark.webp" alt="La pestaña Peticiones con GET /orders/1042 seleccionada: su barra de desglose de tiempos, un cuadro contraído que dice 3 problemas detectados y la cronología de eventos agrupada en las fases Boot, Middleware y Controlador, con las 48 consultas repetidas en una fila" />

## Problemas {#issues}

Insights comprueba las consultas de cada petición con cinco reglas:

| Problema | Se señala cuando |
|---|---|
| **N+1** | La misma forma de consulta se ejecuta desde la misma línea de código al menos 5 veces en una petición, con valores distintos (enlazados o en línea). |
| **Duplicada** | Exactamente el mismo SQL con los mismos bindings se ejecuta al menos dos veces en una petición. |
| **Consulta lenta** | Una sola consulta tarda más de 100 ms. |
| **Lectura grande** | Una lectura sin `LIMIT` devuelve al menos 1.000 filas. |
| **Demasiadas consultas** | Una petición ejecuta más de 50 consultas. |

Las cifras son los valores por defecto; cámbialas en
[los ajustes](#thresholds-and-capture-settings). La pestaña **Problemas** lista todos los
problemas del intervalo con cuántas veces ocurrieron, a cuántas peticiones afectaron y
el tiempo que costaron, y las etiquetas acotan la lista a un tipo. Cada problema puede copiar un
prompt de IA para un agente de código, y **Copiar prompt de IA**, encima de la lista, copia un
prompt que cubre todos los problemas mostrados. **Descarta** un problema que
no pienses corregir; pasa a la etiqueta **Descartados** y deja de contar
para la insignia junto a **Insights** en la barra lateral, que muestra los problemas abiertos
de los sitios que estás grabando.

<ThemedImage light="/images/insights-issues-light.webp" dark="/images/insights-issues-dark.webp" alt="La pestaña Problemas con cinco problemas abiertos de acme.test: dos N+1, una consulta duplicada, una consulta lenta y una lectura grande, cada uno con su ruta y su coste en tiempo, más las etiquetas de tipo y una etiqueta Descartados" />

## Feed en vivo {#live-feed}

La pestaña **Feed en vivo** es el flujo de eventos en bruto del sitio seleccionado, agrupado por
petición: dumps, consultas, jobs, vistas, resúmenes de peticiones, escrituras de log, eventos de caché
y llamadas HTTP salientes. El detalle de una petición tiene etiquetas de categoría con recuentos
por petición, un filtro de eventos y una insignia de origen en cada evento: pasa el ratón por encima para ver la
ruta relativa al proyecto y haz clic para abrir el archivo en tu editor.

Por defecto, el feed conserva las **25 peticiones más recientes**. Activa **Conservar
historial** para conservar todas las peticiones, hasta un búfer de 2.000 eventos. El
botón de papelera encima de la lista lo vacía.

**Separar** abre el feed en su propia ventana **Feed en vivo**, para que puedas tenerlo
junto a tu editor y tu navegador. Sigue al sitio seleccionado en Insights, lo muestra
en su barra de título y tiene un botón para **mantenerla encima**. El elemento **Dumps** de la bandeja
y `⇧⌘D` (`Ctrl+Shift+D`) abren la misma ventana.

<ThemedImage light="/images/insights-live-feed-light.webp" dark="/images/insights-live-feed-dark.webp" alt="La ventana separada Feed en vivo de acme con el servidor de dumps activo en el puerto 2304: las peticiones recientes a la izquierda y GET /orders/1042 seleccionada, con su acierto de caché, consultas, un dump del modelo Order, un job en cola y una vista Blade" />

El Feed en vivo solo muestra los sitios que se están grabando, ya que son las únicas
peticiones de las que informa la extensión.

| Categoría | Qué captura |
|---|---|
| **Dumps** | Llamadas a `dump()`, `dd()` y `ddd()` (HTML renderizado más una alternativa en texto plano) |
| **Consultas** | Consultas de base de datos de Eloquent / PDO, con SQL, bindings y tiempos |
| **Jobs** | Jobs de cola despachados y su resultado (processing / processed / failed) |
| **Vistas** | Vistas Blade renderizadas y las claves de los datos que reciben |
| **Peticiones** | Un resumen de cada petición HTTP entrante (método, URI, estado, duración) |
| **Logs** | Escrituras de log, con nivel y contexto |
| **Caché** | Aciertos, fallos, escrituras y borrados de caché |
| **HTTP** | Llamadas salientes del cliente HTTP (curl / Guzzle / PSR-18) |

El array de contexto de una entrada de log se imprime como JSON indentado bajo su mensaje, y las
entradas sin contexto muestran solo el nivel y el mensaje. Se muestra cada valor del contexto,
incluidos los que no son cadenas: los números, los booleanos y `null` aparecen como
texto (`"1"`, `"true"`, `"null"`), y los arrays y objetos con su representación
al estilo de dump.

## Arranques en frío {#cold-starts}

PHP-FPM inicia los workers bajo demanda y los detiene cuando están inactivos, así que la primera petición
tras un rato de calma paga por un worker nuevo. Insights detecta estos **arranques
en frío** (la primera petición que sirve un worker nuevo), los deja fuera de las cifras de
latencia para que no distorsionen el p50 y el p95, y los cuenta en la línea de estado.
Siguen apareciendo en la lista de peticiones, marcados como **arranque en frío, fuera de las estadísticas**.

La detección de arranques en frío necesita la [extensión PHP actualizada](#the-php-extension).

## Umbrales y ajustes de captura {#thresholds-and-capture-settings}

El botón de **controles deslizantes** de la barra de herramientas abre los **Ajustes de Insights**:

- **Umbrales de problemas:** **Consultas N+1** (al menos 5 veces), **Consultas duplicadas**
  (al menos 2 veces; una sola consulta nunca es un duplicado), **Consulta lenta** (más lenta
  que 100 ms), **Lectura grande** (al menos 1.000 filas) y **Demasiadas consultas**
  (más de 50). Cada valor debe ser al menos 1. Los cambios se aplican a las peticiones
  grabadas a partir de ese momento.
- **Captura desde la extensión PHP:** el interruptor global para los datos de la extensión en
  todos los sitios que se graban. Desactivado conserva solo los tiempos: las peticiones se siguen cronometrando y
  agrupando, pero no se recogen consultas, dumps ni otros eventos, y el Feed en vivo
  queda vacío.
- **Servidor de dumps:** la dirección de loopback a la que informa la extensión
  (`127.0.0.1:2304` por defecto) y si está en ejecución. **Cambiar puerto** abre
  **Ajustes ▸ Puertos de la aplicación**.
- **Señales capturadas:** un interruptor por categoría del Feed en vivo. **HTTP saliente** está
  desactivado por defecto porque añade algo de sobrecarga; los demás están activados. Los cambios
  se aplican en la siguiente petición, sin reiniciar PHP.
- **Extensión PHP:** cada versión de PHP instalada con **INSTALADA**, **NO
  INSTALADA** o **DEMASIADO ANTIGUA: SOLO TIEMPOS** para las versiones antiguas.

<ThemedImage light="/images/insights-settings-light.webp" dark="/images/insights-settings-dark.webp" alt="El diálogo Ajustes de Insights: los cinco umbrales de problemas, el interruptor Captura desde la extensión PHP, el servidor de dumps en 127.0.0.1:2304 con Cambiar puerto, los interruptores de señales capturadas con HTTP saliente desactivado y el estado de la extensión para PHP 7.4, 8.3, 8.4 y 8.5" />

## La extensión PHP {#the-php-extension}

Los tiempos vienen del proxy de Yerd y funcionan con cualquier versión de PHP. Todo lo demás
(consultas, dumps, arranques en frío, nombres de ruta de Laravel) viene de una extensión
nativa de PHP, `yerd-dump`, que observa tu app a nivel del motor.

Yerd la descarga automáticamente mientras la captura está activada (el valor por defecto): al arrancar, obtiene la compilación correspondiente para
**cada versión de PHP instalada** de las versiones publicadas de
[`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext),
la verifica por SHA-256 y la guarda junto a tus instalaciones de PHP en
`{data}/php-ext/php-<version>/yerd-dump.so`. Cuando una compilación más nueva sustituye a la que hay
en disco, Yerd reinicia solo el pool PHP-FPM en marcha de esa versión para que la cargue. La
misma comprobación se ejecuta cada vez que empiezas a grabar un sitio, así que una compilación más nueva
se recoge sin reiniciar Yerd.

::: info Solo tiempos sin la extensión actualizada
Insights necesita una versión de la extensión que hable el protocolo actual de Yerd. Una
compilación más antigua se carga pero queda inerte, así que nunca captura todos los sitios a la vez.
Hasta que la actualización esté instalada, los sitios que se graban muestran solo tiempos, con la indicación
**"Solo tiempos: instala o actualiza la extensión PHP de Yerd para ver consultas, dumps
y arranques en frío."**
:::

::: info Necesita una compilación publicada que coincida
La extensión es específica de la ABI: hay una compilación por versión menor de PHP, por sistema operativo y por
arquitectura. Si todavía no se ha publicado una compilación para tu versión exacta de PHP y tu plataforma,
Yerd omite esa versión sin avisar, y sus sitios solo tienen tiempos
hasta que se publique una compilación que coincida. El diálogo de ajustes muestra, para cada versión de PHP
instalada, si la extensión está presente.

La descarga es de **mejor esfuerzo**: un fallo de red o de verificación se registra y
deja tus sitios funcionando con normalidad, solo que sin datos de la extensión.
:::

::: warning El PHP antiguo solo tiene tiempos
Las [versiones antiguas de PHP](./php-versions#legacy-php-versions) (7.4 / 8.0 / 8.1) no tienen
compilación de `yerd-dump`. Los sitios que las usan siguen teniendo tiempos de petición, rutas por URL y
códigos de estado, pero no consultas, dumps ni detección de arranques en frío. El diálogo de ajustes
las marca como **DEMASIADO ANTIGUA: SOLO TIEMPOS**.
:::

## Almacenamiento {#storage}

Insights conserva un periodo móvil de **24 horas** por sitio:

- Los últimos minutos están en memoria; los datos más antiguos se escriben en disco por lotes
  (cada 5 minutos, o antes en un sitio con mucho tráfico), así que la grabación nunca espera al
  disco.
- Los datos se guardan en el directorio de estado de Yerd, en una carpeta `insights/`, con una carpeta
  por sitio, y **sobreviven a los reinicios del demonio y del equipo**.
- Los datos de más de 24 horas se eliminan automáticamente, y todos los sitios juntos tienen
  un límite de **2 GiB**. Si un sitio con mucho tráfico supera el límite, se eliminan primero las horas más antiguas
  de todos los sitios.
- Al detener la grabación de un sitio se escribe lo que tiene; los datos siguen visibles
  hasta que caducan. Usa el botón de papelera para eliminarlos en el momento.

Un fallo del demonio puede perder el último lote sin escribir (hasta unos 5 minutos).

## Cómo funciona {#how-it-works}

**El proxy es el reloj; la extensión, el narrador.** Para un sitio que se graba,
el proxy integrado de Yerd cronometra cada petición que entrega a PHP-FPM, desde su llegada hasta
el último byte de la respuesta, y le asigna un trace id único. Pasa
ese id a PHP con la petición, y la extensión `yerd-dump` etiqueta con él todo lo que
observa durante la petición, y al final envía un breve resumen
(incluido qué worker la sirvió y qué ruta de Laravel coincidió). El
[demonio](./daemon) de Yerd une ambos por el id, calcula la ruta, el desglose de tiempos
y cualquier problema, y añade la petición a los resúmenes por minuto de los gráficos.

En los sitios que no se graban, el proxy no envía ningún trace id y la extensión
no hace nada en la petición: ni lectura de archivos, ni socket, ni eventos.

Las peticiones a las rutas propias de Laravel Boost (todo lo que esté bajo `/_boost/`) nunca
se graban, para que los logs del navegador que envía no saturen tu lista de peticiones.

La extensión envía sus eventos a un pequeño servidor TCP que el demonio ejecuta **solo en
loopback** (`127.0.0.1`, puerto **2304** por defecto). Todo se queda en tu
máquina: no se envía nada a ningún otro sitio, y si el puerto ya está en uso, el
demonio lo registra y vuelve a intentarlo en lugar de fallar. La grabación nunca puede
tumbar tus sitios ni ralentizarlos de forma apreciable.

::: info Sin comandos de CLI
Insights se controla desde la app de escritorio; no hay subcomandos de la CLI `yerd` para
ello. Sus ajustes se guardan en tu [archivo de configuración](../reference/configuration):
los sitios que se graban y los umbrales en `[insights]`, y el interruptor de captura, el
puerto y las señales capturadas en `[dumps]`. La app mantiene ambos sincronizados.
:::

## Consulta también {#see-also}

- [Versiones de PHP](./php-versions) - los pools FPM en los que se carga la extensión.
- [La app de escritorio](./desktop-app) - donde viven la página Insights y la ventana Feed en vivo.
- [Referencia de configuración](../reference/configuration) - las tablas `[insights]` y `[dumps]` en disco.
