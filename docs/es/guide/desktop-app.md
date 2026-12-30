---
description: Un recorrido por la app de escritorio de Yerd, pantalla a pantalla. Es la forma recomendada de instalar y ejecutar Yerd, un entorno PHP local rápido, sin root y de código abierto para macOS y Linux.
---

# Funciones {#features}

Yerd es un entorno PHP local rápido, sin root y de código abierto para macOS y Linux. Sirve proyectos en dominios `.test` por HTTP y HTTPS, ejecuta una versión de PHP distinta en cada sitio y lo gestiona todo desde un pequeño demonio. Sin Docker, sin `sudo` para el trabajo diario y sin suscripción.

La **app de escritorio** es la forma recomendada de usarlo todo: una pequeña ventana centrada en la bandeja del sistema que cubre todo lo que hace la CLI. Construida con Tauri v2, Vue 3, TypeScript y Tailwind, es un cliente ligero del [demonio](./daemon), igual que la CLI `yerd`: cada botón corresponde a una petición IPC a `yerdd`, así que la interfaz gráfica y la CLI no pueden desincronizarse. Esta página recorre todo lo que puede hacer, pantalla a pantalla; cada sección enlaza a la guía completa de esa función.

Si vives en la terminal, la [CLI](../reference/cli/) es una alternativa de primera clase. ¿Aún no lo tienes instalado? Consulta [Primeros pasos](./getting-started).

## La ventana de un vistazo {#the-window-at-a-glance}

Los controles de la ventana están arriba a la izquierda de la barra lateral, encima del logotipo de Yerd, la versión del demonio y una línea de estado que indica si el demonio está en marcha. La ventana se abre a 1312×860, o se reduce para caber en la pantalla (con un pequeño margen) cuando la pantalla es más pequeña. La barra lateral se abre en **Resumen** y muestra las páginas en una sola lista:

- **Resumen**: un panel en directo de lo que está en marcha
- **Sitios** · **Proxies** · **PHP** · **Node** · **Herramientas** · **Servicios** · **Correo** · **Insights**
- **Red local**: sirve tus sitios a teléfonos y otros ordenadores de tu red ([referencia](../reference/cli/lan))
- **Compartir**: publica un sitio en una URL pública ([guía](./sharing))
- Fijadas abajo: **Diagnóstico** · **Ajustes**

Algunas filas llevan una insignia: Sitios muestra tu número de sitios, PHP y Node sus actualizaciones disponibles, Correo su número de mensajes sin leer (haz clic para abrir el visor de correo), Compartir cuántos sitios están compartidos, Red local una marca «activado» mientras el modo red local está activado, Insights sus problemas abiertos en los sitios que estás grabando, Diagnóstico un punto ámbar cuando un privilegio del sistema necesita elevación, y Ajustes una insignia cuando hay una actualización de Yerd disponible.

Cada página se abre con una barra de herramientas: el título de la página, un cuadro de búsqueda que abre la [paleta de comandos](#keyboard-shortcuts), un enlace a **Docs** y las acciones propias de la página. Arrastra la ventana desde la barra de herramientas o desde la parte superior de la barra lateral; haz doble clic en cualquiera de ellas para ampliarla.

### Resumen {#overview}

<ThemedImage light="/images/overview-light.webp" dark="/images/overview-dark.webp" alt="Panel Resumen" />

El panel de inicio. En la parte superior, acciones rápidas: **Nuevo sitio** y **Enlazar carpeta** abren la página Sitios con ese diálogo preparado, **Añadir servicio** hace lo mismo en la página Servicios, y a la derecha están **Buscar actualizaciones** y un enlace a **GitHub** (solo iconos en una ventana más estrecha). Cuando una comprobación encuentra una versión nueva, su aviso incluye un botón **Ver actualización** que abre **Ajustes › Acerca de**, donde la aplicas. Las acciones se desactivan mientras el demonio está detenido, salvo GitHub.

Debajo, una franja de estado muestra si Yerd está **sirviendo**, cuántos sitios `.test` sirve, la versión del demonio, el tiempo en marcha, el pid y los servicios en ejecución, y filas de estado para la CA local, el resolvedor `.test`, el puerto DNS y los puertos web (una fila con un problema enlaza a Diagnóstico, o a Ajustes cuando no se pueden enlazar los puertos web o DNS), con botones **Reiniciar** y **Detener** que piden confirmación antes de actuar. A continuación aparece una breve lista de configuración (confiar en la CA, instalar PHP, estacionar una carpeta) hasta que PHP está instalado y hay una carpeta estacionada o un sitio enlazado. Si el demonio responde pero no se puede leer su estado (por ejemplo, tras actualizar solo la app o solo el demonio), la franja muestra el error con **Reintentar** y **Reiniciar el demonio**.

Después, en dos columnas (se apilan en una ventana más estrecha), la tarjeta de sitios a la izquierda y **Entornos y servicios** y **Colaboradores** a la derecha. La tarjeta de sitios tiene dos pestañas. **Fijados** muestra tus sitios favoritos, agrupados bajo sus [grupos de sitios](./sites#site-groups) con un recuento de cuántos sitios de cada grupo tienen estrella, y los favoritos sin grupo debajo. **Añadidos recientemente** muestra los últimos sitios que enlazaste, creaste o estacionaste, del más nuevo al más antiguo; los sitios que ya existían antes de actualizar Yerd no aparecen. Cada fila muestra el dominio del sitio (haz clic en él para abrir el sitio en tu navegador) y su ruta (con un botón para copiar), las insignias **Compartido** y **WordPress** cuando corresponde (haz clic en **WordPress** para abrir WP Admin, con la sesión iniciada si el inicio de sesión automático está activado), si es seguro y su versión de PHP (haz clic en ella para cambiar el sitio a otra versión instalada), además de una estrella para marcarlo o desmarcarlo como favorito y un lápiz que lo abre en la página Sitios. **Todos los sitios** salta a la página Sitios. **Entornos y servicios** muestra cada versión de PHP instalada con su versión de parche, si es la predeterminada, cuántos sitios la usan, un aviso cuando hay una actualización disponible y un botón **Reiniciar**; Node, Bun, Go y Rust cuando Yerd los gestiona o están en tu PATH; tus servicios con su versión y puerto (pasa el cursor por el **?** junto a una instancia de Reverb por sitio para ver el dominio de su sitio) e **Iniciar** o **Reiniciar**; y la captura de correo mientras está activada. La flecha de cada fila abre su página. Colaboradores muestra las personas que contribuyen a Yerd, por commits, y se contrae con su flecha; Yerd recuerda si la dejaste, igual que **Novedades**, desplegada o contraída.

Abajo del todo, **Novedades** muestra un resumen de una línea de la versión que estás usando. Despliégalo para ver las nuevas funciones y correcciones de esa versión a la izquierda (las listas largas se recortan, y **Notas de la versión completas** abre el resto en GitHub) y las versiones recientes a la derecha; haz clic en una versión para leerla, o vuelve a hacer clic en la seleccionada para ocultar sus detalles.

<ThemedImage light="/images/overview-whats-new-light.webp" dark="/images/overview-whats-new-dark.webp" alt="El Resumen desplazado hacia abajo con Novedades desplegado: nuevas funciones y correcciones a la izquierda, versiones recientes a la derecha" />

Las notas de la versión y los colaboradores llegan a través del demonio (y necesitan conexión a la red la primera vez); mientras el demonio está detenido muestran lo que ya estuviera cargado. Cuando el demonio está detenido, un bloque destacado **Iniciar Yerd** sustituye a la franja de estado, la tarjeta de sitios y Entornos y servicios. Mientras el demonio está en marcha, esta página lo consulta cada 5 segundos, así que un cambio hecho desde la CLI u otra ventana aparece sin actualizar a mano. Las filas de Node, Bun, Go y Rust son la excepción: se recargan al abrir la página, cuando el demonio se vuelve a conectar o al actualizar.

<ThemedImage light="/images/overview-daemon-down-light.webp" dark="/images/overview-daemon-down-dark.webp" alt="El Resumen con el demonio detenido: el bloque destacado Iniciar Yerd" />

<ThemedImage light="/images/overview-restart-light.webp" dark="/images/overview-restart-dark.webp" alt="La confirmación ¿Reiniciar el demonio? en el Resumen" />

### Ajustes {#settings}

<ThemedImage light="/images/settings-light.webp" dark="/images/settings-dark.webp" alt="Página Ajustes" />

Ajustes de la app y del demonio, en grupos a lo largo de una única columna desplazable. En una ventana ancha, la información de Acerca de queda en una columna a la derecha; en una más estrecha se convierte en una tarjeta en la parte superior. La página sigue siendo utilizable con el demonio detenido: los grupos Puertos de la aplicación y Red se ocultan hasta que vuelve. Iniciar, detener y reiniciar el demonio se hace en la página Resumen y en el menú de la bandeja.

Los avisos aparecen arriba de la columna: en macOS, un recordatorio para aprobar el demonio o la app en Ajustes del Sistema › Ítems de inicio (con un botón **Abrir ítems de inicio**) y, mientras el demonio está en marcha, un banner rojo cuando no ha podido enlazar sus puertos web o DNS.

- **Inicio.** Cinco interruptores: ejecutar el demonio de Yerd al iniciar sesión, abrir la app de Yerd al iniciar sesión, iniciarla minimizada (oculta en la bandeja; solo disponible cuando la app se abre al iniciar sesión), **Iniciar el demonio al abrir la app de Yerd** (activado por defecto) y **Detener el demonio al salir de la app de Yerd** (desactivado por defecto). El interruptor del demonio al iniciar sesión se desactiva donde no hay un gestor de servicios por usuario. Con el inicio junto a la app desactivado, abrir la app deja detenido un demonio detenido y muestra su botón **Iniciar Yerd**; un demonio que ya está en marcha siempre se reutiliza. En macOS, el primer inicio tras una actualización puede iniciar el demonio una vez igualmente, porque Yerd renueva su registro en segundo plano. Con la detención al salir activada, salir de la app también detiene el demonio, y con él tus sitios locales, tus servicios y la mayoría de los comandos de la CLI `yerd`, hasta que lo vuelvas a iniciar. Estos dos interruptores son independientes entre sí y de los de inicio de sesión.
- **Apariencia.** Un selector de **Tema** Sistema / Claro / Oscuro; un selector de **Icono de la bandeja** (Automático, Y clara, Y oscura, Icono completo) para el icono de la barra de menús / bandeja del sistema; y un selector de **Barra de título** (Automático, macOS, Linux, Windows) que fuerza un estilo de controles de ventana sin importar la plataforma (los controles siempre quedan a la izquierda). Todo se aplica en directo y se recuerda entre ejecuciones.
- **Aplicaciones externas** (macOS y Linux). El **Editor preferido** es lo que abre el botón **Editor** de un sitio: Detectar, cualquier editor detectado (VS Code, VSCodium, Cursor, Zed, Sublime Text, PhpStorm, Windsurf, y Nova en macOS) o **Abrir carpeta** (la abre en tu gestor de archivos). Detectar elige el editor mejor clasificado que tengas instalado, prefiriendo un IDE dedicado a PHP antes que un editor general. La **Terminal preferida** es lo que abren los botones **Terminal** y el panel rápido: **Predeterminada del sistema** (Terminal en macOS, la terminal predeterminada de tu escritorio en Linux) o una terminal detectada (Terminal, iTerm2, Ghostty, Warp, Kitty y WezTerm en macOS; GNOME Terminal, Konsole, Xfce Terminal, Kitty, Alacritty, WezTerm y Ghostty en Linux). Solo aparecen las apps instaladas en esta máquina. **Elegir app…** te deja usar cualquier otra aplicación: cualquier paquete `.app` en macOS, o una aplicación instalada de una lista con filtro en Linux. Una terminal personalizada se abre en la carpeta del sitio: a una que Yerd conoce (como GNOME Terminal, Kitty o WezTerm) también se le pasa la carpeta de forma explícita cuando su lanzador no tiene opciones adicionales, y en Linux la mayoría de las demás terminales respetan la carpeta de inicio, pero no todas. **Volver a buscar** repite la detección si instalas una app con Yerd abierto. Si más tarde se desinstala una app elegida, sigue seleccionada y aparece como **(no instalada)**; al abrir se usa la siguiente opción (para un editor, el editor detectado y luego tu gestor de archivos; para una terminal, la predeterminada del sistema) y una notificación indica qué app falta. El daemon guarda estas elecciones (la tabla [`[external_apps]`](../reference/configuration#external-apps)), así que el grupo se desactiva mientras está detenido, y [`yerd edit` y `yerd term`](../reference/cli/sites#yerd-edit-and-yerd-term) también las usan. Un Editor preferido elegido en una versión anterior se conserva.
- **Puertos de la aplicación** (con el demonio en marcha). Puertos HTTP/HTTPS editables (los puertos alternativos sin root que se usan cuando 80/443 necesitan elevación), DNS, captura de correo y dumps. Cambia un valor y **Guardar y reiniciar** pide confirmación, valida, guarda, reinicia el demonio y vuelve a comprobar. HTTP/HTTPS quedan bloqueados mientras los puertos están elevados, con un enlace **Abrir diagnóstico** para revertir primero la elevación.
- **Sufijo de dominio** (con el demonio en marcha). El **TLD** en el que se sirven tus sitios. Escribe uno nuevo y **Cambiar** lo comprueba con el demonio, te pide confirmación y aplica el cambio tras una solicitud de contraseña del sistema; **Volver a .test** restablece el valor predeterminado. Para dejar `.test` primero tiene que estar instalado el resolvedor. Consulta [Cambiar el TLD](./dns#changing-the-tld).
- **Integraciones y seguridad.** **Agentes de IA (MCP)** activa el [servidor MCP](./ai-agents) de Yerd; mientras está activo, **Conectar un agente** muestra el comando de registro y la configuración para copiar. **CLI de terminal** (macOS y Linux) instala o quita `yerd` (y tus herramientas instaladas: `php`, `composer`, ...) del `PATH` de tu shell; en una instalación de Linux por paquete, `yerd` ya está en el `PATH`, así que esto sirve sobre todo para que los usuarios de Linux tengan también en el `PATH` los shims de PHP y de las herramientas. **Protección de enlaces simbólicos** bloquea los archivos a los que se llega mediante enlaces simbólicos que apuntan fuera de la carpeta del sitio; desactivarla pide confirmación primero.
- **Red** (con el demonio en marcha). El proxy saliente que Yerd usa para descargas, actualizaciones, Composer, npm, pnpm, Bun, ngrok, zrok, el instalador de Laravel y WP-CLI: detección automática, un proxy HTTP/HTTPS manual o ninguno, además de una lista de exclusiones. **Probar conexión** comprueba los ajustes guardados.
- **Procesos de sitios** (con el demonio en marcha). Los valores predeterminados globales de los [procesos del sitio](./site-processes#global-defaults): tiempo de inactividad, retención de peticiones, espera tras fallo, tiempo máximo de ejecución, comprobación de actividad, margen de parada, tamaño de rotación de registros y si los enlaces compartidos y las peticiones de LAN pueden iniciar procesos. Cada uno muestra su valor integrado hasta que se cambia y tiene su propio botón para restablecerlo.
- **Acerca de.** Las versiones de la app, del demonio y del protocolo IPC negociado. **Actualizaciones** muestra si estás al día y cuándo comprobó Yerd por última vez (pasa el ratón por el estado para ver la versión actual, la última estable y la última edge), un selector de canal de versiones Stable / Edge y **Comprobar**; cuando hay una actualización disponible, **Actualizar** ocupa su lugar y la descarga, verifica e instala, reiniciando la app. **Enlaces** abre yerd.app, el repositorio de GitHub, la licencia MIT y mdbin.app (la herramienta de Forjed para compartir Markdown). **Solución de problemas**: **Registros** abre un diálogo que sigue el registro de sesión de la propia interfaz gráfica (`yerd-gui.log`) junto al registro del demonio, alternable entre los dos, con botones para actualizar y copiar; **Datos de diagnóstico** recopila una instantánea en texto, para compartir, del estado de la app y el demonio, con su propio botón para copiar; útil al informar de un problema.

<ThemedImage light="/images/settings-network-light.webp" dark="/images/settings-network-dark.webp" alt="Ajustes desplazado hasta Puertos de la aplicación, Integraciones y seguridad y el grupo de proxy de Red" />

<ThemedImage light="/images/yerd-logs-light.webp" dark="/images/yerd-logs-dark.webp" alt="El diálogo Registros, siguiendo el registro de sesión de la interfaz gráfica" />

<ThemedImage light="/images/yerd-diagnostics-light.webp" dark="/images/yerd-diagnostics-dark.webp" alt="El diálogo Datos de diagnóstico, una instantánea JSON copiable del estado de la app y el demonio" />

### PHP {#php}

<ThemedImage light="/images/php-light.webp" dark="/images/php-dark.webp" alt="La página PHP: la lista de versiones con un banner de actualización junto al inspector de PHP 8.4 (cuadrícula de ajustes, extensiones adicionales, directivas ini y Xdebug)" />

Gestiona tus [versiones de PHP](./php-versions) instaladas:

- Una lista de tus versiones, de la más nueva a la más antigua, tras una fila **Valores compartidos**: cada una muestra una etiqueta Predeterminada o Antigua, su parche y el estado en directo de su pool FPM, **Xdebug activado** cuando su pool carga Xdebug, y una etiqueta de actualización o una marca **personalizada**. En una ventana más estrecha se convierte en una tabla (columnas de parche, FPM, memoria (RSS), Xdebug y actualización) y los detalles de una versión se abren en un panel lateral.
- **Buscar actualizaciones** vuelve a buscar actualizaciones de parche; después, un banner bajo la lista ofrece **Actualizar** o **Actualizar todo**. Las actualizaciones solo se notifican.
- **Instalar PHP** (o **Instalar otra versión** al final de la lista) abre una única lista de versiones instalables, primero las compatibles y debajo las antiguas, con las instaladas marcadas. Al elegir una versión antigua se te pide que confirmes que entiendes que ya no tiene soporte. Las instalaciones descargan una compilación estática ya preparada; el diálogo de progreso se puede cerrar y la instalación continúa en segundo plano.
- El inspector de una versión muestra su estado, **Reiniciar pool** (solo cuando el pool está en marcha o ha fallado) y un menú `···` con Hacer predeterminada (no para versiones antiguas), Actualizar (solo cuando está disponible) y Desinstalar.
- Su cuadrícula de **Ajustes** sobrescribe los valores compartidos para esa versión (los campos vacíos heredan; las filas cambiadas llevan un punto azul y **Volver a los comunes** las vacía), además de **Workers FPM** (`pm.max_children`, 1-1024, 16 por defecto, solo el pool web; el pool es bajo demanda, así que un límite más alto no cuesta nada mientras está inactivo) y **FFI en peticiones web** cuando la compilación incluye FFI. **Guardar cambios**, en una barra fijada al pie del inspector, reinicia el pool de esa versión. Consulta [Configuración por versión](./php-versions#per-version-configuration) y [Tamaño del pool](./php-versions#pool-size).
- **Extensiones adicionales** registra extensiones `.so` adicionales para la versión (cargadas tanto en FPM como en la CLI): **Añadir extensión** elige el archivo, opcionalmente le da un nombre y activa o desactiva Zend extension. Cada una se prueba cargándola antes de guardar, y se marca cualquiera cuyo archivo haya desaparecido. **Otras directivas ini** edita directivas libres. Consulta [Extensiones personalizadas](./php-versions#custom-extensions).
- La sección **Xdebug** activa o desactiva el [Xdebug incluido](./xdebug) para la versión (el interruptor se aplica de inmediato) y elige sus modos y si se inicia en cada petición o solo con un disparador (se aplica con **Aplicar**, que deja el interruptor como está). Activar el interruptor mientras tienes cambios de modo o de inicio sin aplicar guarda esos cambios con él, sin pulsar **Aplicar**; desactivarlo los mantiene pendientes. La primera activación puede tardar mientras Yerd descarga y comprueba Xdebug; el demonio se rinde a los 90 segundos y no cambia nada. Mientras Xdebug está activado, la tarjeta **Otras directivas ini** indica que la sección Xdebug controla `xdebug.mode` y `xdebug.start_with_request` para el pool web y que `opcache.jit` está desactivado. Las versiones sin compilación publicada lo muestran como no disponible.
- El panel **Valores compartidos** edita los valores ini globales que se aplican a todas las versiones: `memory_limit`, `upload_max_filesize`, `post_max_size`, `max_execution_time`, `max_file_uploads`, `max_input_time`, `display_errors` y `error_reporting`. Deja un campo vacío para usar el valor integrado de PHP. Su interruptor **FFI en peticiones web** establece `ffi.enable` para las peticiones web (desactivado por defecto; aparece una indicación cuando libvips no está instalado), y cada versión puede sobrescribirlo cuando su compilación incluye FFI. Al guardar se reinician los pools en marcha para aplicarlo; **Reiniciar todos los pools** reinicia todos los pools en marcha.

### Node {#node}

Gestiona tus [versiones de Node.js](./node) instaladas:

<ThemedImage light="/images/node-versions-light.webp" dark="/images/node-versions-dark.webp" alt="La página Node: Node 24.11.1 (la predeterminada) y Node 22.21.0 con sus nombres en clave LTS y su número de sitios, junto a Cómo elige un sitio su Node y Sitios fuera de la predeterminada" />

- **Actualizar** e **Instalar** están en la barra de herramientas de la página. La tabla Versiones instaladas muestra cada versión con etiquetas (una estrella en la predeterminada global, su nombre en clave LTS, y Current o EOL una vez que Instalar o Actualizar ha cargado el índice de versiones), cuántos sitios la usan y cualquier actualización pendiente. El menú `⋯` de cada fila ofrece Actualizar, Hacer predeterminada y Desinstalar. Las actualizaciones pendientes aparecen como un recuento en el elemento Node de la barra lateral y como un elemento **Actualizar Node** en el menú de la bandeja. Desinstalar se desactiva mientras existan otras versiones si la predeterminada global se quedara sin resolver a nada (por ejemplo, una predeterminada exacta que nombra esa versión); su confirmación muestra las preferencias de sitio que borraría.
- Junto a la tabla (debajo en ventanas estrechas), **Cómo elige un sitio su Node** muestra el orden de resolución y **Sitios fuera de la predeterminada** muestra los sitios que resuelven a otra versión, con el origen (`.nvmrc`, `.node-version` o guardada) y una etiqueta roja para aquellos cuya versión no está instalada.
- Instalar abre un diálogo con un desplegable de las líneas de versión aún no instaladas, de la más nueva a la más antigua, con nombres en clave LTS e insignias EOL (las versiones principales sin soporte solo con **Mostrar versiones sin soporte** activado); instala el parche más reciente de la línea elegida, o puedes cambiar a escribir una versión exacta. Las instalaciones muestran un registro en directo; **Ocultar** lo cierra mientras siguen en marcha.
- Actualizar instala el parche más reciente y reemplaza el antiguo, trasladando al nuevo parche la predeterminada global y las preferencias de sitio que lo nombraban.
- Un banner recuerda que `node`, `npm` y `npx` a secas siempre usan la predeterminada global; ejecuta `yerd exec npm …` dentro de un proyecto para usar su versión.

### Sitios {#sites}

<ThemedImage light="/images/sites-light.webp" dark="/images/sites-dark.webp" alt="La página Sitios: sitios en un grupo Client work, una carpeta ~/Sites y Enlazados, junto al inspector de acme-shop.test" />

El centro de operaciones para [gestionar sitios](./sites). Consulta el demonio cada 5 segundos mientras está en marcha, así que los sitios añadidos o cambiados en otro lugar aparecen sin actualizar a mano.

La barra de herramientas tiene **Estacionar carpeta** (un selector de directorios nativo), **Nuevo grupo** y **Nuevo sitio**, que abre un único diálogo de dos pasos, **Proyecto** y después **Opciones**, para Laravel (PHP, Rust o Go), WordPress, Slim, CodeIgniter o CakePHP, o enlaza una **Carpeta existente**. Ejecuta una creación cada vez: cerrar el diálogo o salir de la página la deja en marcha (aparece en el pie de la barra lateral y una notificación anuncia el resultado), y volver a abrir **Nuevo sitio** muestra su progreso. Se rechaza un nombre que ya use un sitio existente. Consulta [Crear un sitio nuevo](./sites#create-a-new-site).

<ThemedImage light="/images/create-laravel-1-light.webp" dark="/images/create-laravel-1-dark.webp" alt="El paso Proyecto del diálogo Nuevo sitio con el mosaico de Laravel seleccionado y PHP elegido en Lenguaje, el nombre de proyecto bookings, la ubicación ~/Sites, PHP 8.4 y HTTPS activado" />

Una franja ámbar bajo la barra de herramientas señala puertos web ocupados o sin redirigir y una CA local sin confianza; su acción abre la página **Diagnóstico**, donde un clic aplica la corrección. Consulta [HTTPS y certificados](./https).

La lista está agrupada: tus [grupos](./sites#site-groups), después cada carpeta estacionada (la cabecera de una carpeta permite mostrarla o desestacionarla) y luego **Enlazados**. Cada fila muestra el dominio `name.test`, su ruta, un recuento `+N alias` cuando responde a dominios adicionales, un candado para HTTPS y su versión de PHP (en ámbar cuando no es la predeterminada; haz clic en ella para elegir otra versión instalada, con la predeterminada indicada). Las **etiquetas de filtro** acotan la lista por HTTPS, enlazados, framework o "no está en la versión de PHP predeterminada", y el campo de filtro busca en nombres, rutas y **cualquier** dominio al que responda un sitio: escribir `admin.` encuentra `codestash.test` cuando su única coincidencia es un `admin.codestash.test` añadido. Con la lista enfocada, ↑/↓ seleccionan, Retorno abre el sitio, ⌘E / Ctrl+E abre tu editor, ⌘T / Ctrl+T una terminal y ⌘C / Ctrl+C copia la URL; en la tabla estrecha, Espacio o → abre el inspector del sitio seleccionado. Estas teclas ignoran un sitio seleccionado que un filtro oculta.

#### El inspector del sitio {#the-site-inspector}

Los detalles del sitio seleccionado aparecen junto a la lista con el tamaño de ventana predeterminado, o se deslizan desde la derecha como un panel lateral cuando haces clic en una fila en una [ventana más pequeña](#smaller-windows):

- **Acciones.** **Abrir sitio**, una estrella que lo añade a los favoritos del Resumen, el botón **Editor** (macOS y Linux), **Terminal** (abre tu terminal preferida en el directorio del proyecto) y **Finder** / **Archivos**, además de la URL del sitio con un botón para copiarla.
- **Entorno.** La versión de PHP; **Node** (**Predeterminada** o una versión, un aviso cuando un archivo del proyecto sobrescribe la preferencia guardada, un botón **Instalar Node X** cuando la versión solicitada no está instalada, y una ayuda emergente que te recuerda ejecutar `yerd exec node …` / `yerd exec npm …` en el proyecto para usar la versión del sitio); el interruptor **HTTPS**; **Inicio de sesión auto en WordPress** con un selector de administrador en los sitios WordPress; el framework detectado y cómo llegan las peticiones a PHP; y si el sitio está estacionado o enlazado.
- **Dominios.** Todos los dominios a los que responde el sitio, cada uno con **Hacer principal**, **Editar** y **Quitar**. **Añadir dominio** abre un diálogo para nuevos alias, subdominios y comodines, y **Restablecer** vuelve solo al dominio raíz. Consulta [Dominios](../reference/cli/domains).
- **Encabezados de respuesta.** [Encabezados de respuesta](../reference/cli/headers) personalizados como `Access-Control-Allow-Origin`, cada uno con **Editar** y **Quitar**; **Añadir encabezado** abre un diálogo.
- **Procesos.** Los [procesos bajo demanda](./site-processes) del sitio (`npm run dev`, Horizon, un worker de colas) con su estado, además de **Ajustes** (tiempo de inactividad y activación desde enlaces compartidos y LAN), **Iniciar todo** y **Detener todo**. Cada fila tiene **Reiniciar** para un proceso de tipo demonio en marcha, **Iniciar** / **Detener** para procesos siempre activos y manuales, **Registros**, **Editar** y **Quitar**; **Añadir proceso** abre un diálogo con plantillas para comandos habituales.
- **Desestacionar carpeta…** (que deja de servir todos los sitios de esa carpeta estacionada) o, para un sitio enlazado, **Eliminar sitio…**, en una barra fijada al pie del inspector, cada uno con una confirmación. Tus archivos nunca se borran.

El menú **⋯** contiene el resto: **Copiar URL**; **Compartir públicamente…** (un [Cloudflare Quick Tunnel](#share)); **Abrir en la red local…**, que da al sitio su propio [puerto en la red local](#lan) y muestra su dirección con un código QR; **Cambiar raíz web…** (vacío significa detección automática); **Mover a grupo**, incluido **Nuevo grupo…**; **Reglas de enrutamiento…**, con el interruptor **Enrutar por el controlador frontal** (activado: todo pasa por `index.php`, como quieren Laravel y Symfony; desactivado: los archivos `.php` con nombre se ejecutan directamente) encima de las [reglas de enrutamiento](../reference/cli/routes) por prefijo que crean excepciones a ese comportamiento; **Registro de PHP**, un seguimiento en directo del registro de FPM de la versión de PHP del sitio (errores fatales, límites de memoria y tiempos de espera que nunca llegan a Insights; consulta [`yerd php logs`](../reference/cli/php#fpm-log)); **Editor**, el editor usado para este sitio; **WP Admin** o **Insights** (abre la página Insights en ese sitio); y **Desestacionar** o **Eliminar sitio…**.

<ThemedImage light="/images/site-actions-menu-light.webp" dark="/images/site-actions-menu-dark.webp" alt="El menú ⋯ del inspector del sitio abierto, con el submenú Mover a grupo mostrando Sin grupo, Client work y Nuevo grupo…" />

El submenú **Editor** usa por defecto el Editor preferido definido en [Ajustes](#settings), mostrado como `Predeterminado (…)`; elige un editor concreto para sobrescribirlo solo en ese sitio, y la elección se recuerda. **Elegir otra app…** te deja usar cualquier otra aplicación para ese sitio, igual que **Elegir app…** en Ajustes.

### Herramientas {#tooling}

<ThemedImage light="/images/tooling-light.webp" dark="/images/tooling-dark.webp" alt="La página Herramientas: Composer instalado (con actualización disponible), el instalador de Laravel, WP-CLI, cloudflared, ngrok, zrok y Adminer, con Bun (externo) y pnpm disponibles" />

Instala herramientas de desarrollo autocontenidas (Composer, Bun, pnpm, el instalador de Laravel, WP-CLI, cloudflared (usado por [Compartir](#share)) y los agentes de túnel de ngrok y zrok) en tu PATH junto a PHP, cada una gestionada por Yerd (instalar / actualizar / desinstalar) para que no choquen con las instalaciones del sistema. Node.js no aparece aquí: tiene su propia página [Node](#node). Consulta [Herramientas](./tooling).

### Proxies {#proxies}

<ThemedImage light="/images/proxies-light.webp" dark="/images/proxies-dark.webp" alt="Página Proxies" />

Pone una dirección `.test` delante de un servicio que Yerd no ejecuta. La lista tiene dos secciones, que corresponden a las dos formas de [proxy inverso](./proxies), y etiquetas **Todos / Dominios / Rutas** para filtrarlas:

- **Dominios**: proxies de dominio completo, `grafana.test` → una URL de destino. Al seleccionar uno se abre su inspector: **Abrir** y **Copiar URL**, una tarjeta **Ruta** con el destino (su botón **Editar** cambia adónde apunta el proxy, manteniendo sus dominios y HTTPS) y un interruptor **HTTPS**, y una tarjeta **Dominios** con los dominios principal, comodín y alias del proxy. Sus filas y **Añadir dominio** gestionan los dominios, subdominios y comodines adicionales del proxy exactamente igual que los de un sitio. Una tarjeta **Encabezados de respuesta** añade [encabezados de respuesta](../reference/cli/headers) personalizados como `Access-Control-Allow-Origin` a todo lo que sirve el proxy, cada uno con **Editar** y **Quitar**. **Eliminar proxy…**, en una barra fijada al pie del inspector, pide confirmación antes de eliminarlo. Los nombres de proxy pueden llevar **puntos**, así que la dirección de un proxy puede ser un subdominio (`api.account.test`).
- **Rutas en sitios**: una ruta de un sitio existente reenviada a un servicio (`myapp.test/app` → Reverb), manteniéndolo todo en el mismo origen. Su inspector muestra el destino con un botón **Editar** y, fijado abajo, **Eliminar ruta…**. Una ruta que pertenece a un servicio (como `/app` de Reverb) muestra "Gestionado por" en lugar de **Editar**, ya que sigue el puerto del servicio. El HTTPS de una ruta sigue al de su sitio.

**Nuevo proxy** abre un diálogo con dos modos. **Un dominio completo** pide el nombre (el sufijo `.test` se añade por ti), el destino (se asume `http://` si omites el esquema) y si se sirve por HTTPS. **Una ruta de un sitio** pide el sitio, el prefijo de la ruta (que empieza por `/`) y el destino. Un destino no se puede editar en el sitio: elimina el proxy y vuelve a añadirlo.

En una ventana estrecha, la lista se convierte en una tabla (reenvía a, dominios adicionales, TLS) y el inspector se desliza como un panel lateral cuando haces clic en una fila. Consulta [Proxies inversos](./proxies).

### Servicios {#services}

<ThemedImage light="/images/services-light.webp" dark="/images/services-dark.webp" alt="Página Servicios" />

Los motores que Yerd supervisa (MySQL, PostgreSQL, MariaDB, MongoDB, Redis (Valkey), Meilisearch y una instancia de Reverb por sitio de Laravel), agrupados como Bases de datos, Caché y búsqueda y Por sitio. **Añadir servicio** abre un diálogo de un solo paso (elige un mosaico y después la versión o el sitio, el puerto e Iniciar con Yerd). Al seleccionar un servicio se abre su inspector: **Registros** (un seguimiento en directo con Copiar), Iniciar / Reiniciar / Detener cuando corresponden, y un menú `···` con **Desinstalar** (borrando opcionalmente los datos guardados) o **Eliminar esta instancia**; una franja de datos con la dirección y **Editar puerto**, la versión y **Cambiar** (o el sitio de Reverb y **Abrir**; Cambiar solo lleva los motores SQL a versiones más recientes, una nueva versión principal de PostgreSQL empieza con un clúster vacío y una nueva línea de versiones de MongoDB empieza con un directorio de datos vacío), y el interruptor **Iniciar con Yerd**. Los motores SQL tienen una tarjeta **Bases de datos** (nueva, importar, filtrar, ocultar las copias de prueba de Laravel y, por fila, copia de seguridad / restaurar / instantáneas / usar en Conectar / eliminar, con confirmación en el sitio para eliminar y restaurar; las importaciones y las instantáneas muestran su progreso con Cancelar). Todos los motores tienen una tarjeta **Conectar una app Laravel** con el bloque `.env` y **Copiar para .env**. En una ventana estrecha, la lista se convierte en una tabla y el inspector en un panel lateral. Consulta [Servicios y bases de datos](./services).

La tarjeta **Sobrescrituras de configuración** muestra las [sobrescrituras de configuración](./services#service-configuration-overrides) guardadas del motor (directivas libres para su propio archivo de configuración, como `max_allowed_packet` o `maxmemory-policy`) con **Añadir sobrescritura** y un botón para quitar cada entrada. Igual que Editar puerto, una sobrescritura surte efecto en el **siguiente inicio o reinicio**, no de inmediato. La tarjeta solo aparece en los motores que tienen un archivo de configuración que sobrescribir; Meilisearch y Reverb se configuran por argumentos, así que no la tienen.

### Correo {#mail}

<ThemedImage light="/images/mail-light.webp" dark="/images/mail-dark.webp" alt="La página Correo: correo capturado junto a una confirmación de pedido en HTML" />

El servidor SMTP de **captura de correo** integrado: apunta el mailer de tu app a `127.0.0.1` en el puerto indicado y cada correo saliente se captura para previsualizarlo en lugar de enviarse. La página es una bandeja de entrada: los mensajes junto a un lector con pestañas **Vista previa**, **Texto** y **Encabezados**, imágenes remotas bloqueadas hasta que las **Cargues** (las imágenes de tus sitios `.test` siempre se cargan), adjuntos y **Eliminar** (una tabla y un panel lateral en una ventana estrecha). Un menú **Todas las apps** filtra por la app que envía y el botón de la papelera vacía el buzón. La barra de herramientas muestra si la captura está en marcha; **Configuración** activa o desactiva la captura, enlaza al puerto en Ajustes ▸ Puertos de la aplicación y genera las claves de correo `.env` de Laravel (`MAIL_HOST`, `MAIL_PORT`, …) con nombre y dirección de remitente editables, y el botón para separar abre la misma bandeja en la ventana independiente **Correos**. El correo capturado se marca como leído/no leído: el elemento **Correo** de la barra lateral muestra una pastilla con el número de no leídos (haz clic para abrir la ventana Correos), y abrir un mensaje lo marca como leído. Consulta [Captura de correo](./mail).

### Insights {#insights}

Rendimiento de las peticiones y problemas de consultas por sitio. Cada sitio que estás grabando o has pausado tiene una pestaña bajo la cabecera de la página (primero los favoritos; la barra se desplaza cuando hay muchos). **+** añade un sitio y empieza a grabarlo, la **×** de una pestaña deja de grabarlo y cierra la pestaña, y sin nada grabado la página te lleva a **Añadir un sitio**. La cabecera de la página contiene el intervalo **5m / 1h / 24h**, **Pausar** (deja de grabar el sitio abierto pero conserva su pestaña y sus datos; vuelve a pulsarlo para reanudar), un botón de papelera que borra los datos grabados del sitio y un botón de controles deslizantes para los **Ajustes de Insights**: los cinco umbrales de problemas, el interruptor **Captura desde la extensión PHP**, la dirección del servidor de dumps con **Cambiar puerto** (Ajustes ▸ Puertos de la aplicación), las señales capturadas y el estado de la extensión por versión. Cuatro pestañas:

- **Resumen**: indicadores KPI (p50 y p95 de las peticiones en caliente, peticiones, % de fallos, consultas por petición), peticiones en frío apartadas y muestras descartadas, un gráfico de latencia, en qué se va el tiempo, problemas detectados y tablas de Rutas / Peticiones / Consultas.
- **Peticiones**: una lista filtrable (primero las lentas o las recientes) con vista de detalle: desglose de tiempos, avisos de problemas con **Abrir en el editor** y una cronología de eventos con filas N+1 agrupadas (una tabla y un panel lateral en una ventana estrecha).
- **Problemas**: problemas de N+1, consultas duplicadas, consultas lentas, lecturas grandes y demasiadas consultas, filtrables por tipo, con **Descartar**.
- **Feed en vivo**: la salida de `dump()`/`dd()` del sitio, consultas, jobs, vistas, registros, caché y HTTP saliente a medida que llegan, con etiquetas de categoría, un filtro de eventos, llamadores en los que se puede hacer clic y **Conservar historial**. **Separar** lo abre en la ventana independiente **Feed en vivo** (con la opción de mantenerla siempre encima), que sigue al sitio seleccionado en Insights.

Consulta [Insights](./laravel-dumps).

### Compartir {#share}

<ThemedImage light="/images/share-light.webp" dark="/images/share-dark.webp" alt="La página Compartir con las tarjetas de proveedor de Cloudflare, ngrok y zrok, el filtro de proveedores y acme-shop compartido a la vez por Cloudflare y ngrok" />

Publica un sitio local en internet a través de un proveedor de túneles: Cloudflare Tunnel, ngrok o zrok. Las tarjetas de proveedor de la parte superior muestran si cada proveedor está configurado (**Gestionar** abre el panel Proveedores). Tus enlaces compartidos aparecen debajo con el icono, el proveedor y el tipo de cada una, un punto de estado y su dirección pública, y un filtro **Todos / Cloudflare / ngrok / zrok**; un sitio puede compartirse a través de varios proveedores a la vez. Al seleccionar una se muestra su URL pública (**Copiar**, **Abrir** y un botón QR que muestra un código para escanear con un teléfono), su proveedor, el sitio local y el estado (Conectando, En ejecución, Reconectando, Error) con el último error y cualquier aviso de comprobación previa, los otros enlaces compartidos del sitio con **Compartir también con** para los proveedores restantes, y **Dejar de compartir** o **Quitar del dominio**. En una ventana más estrecha, la lista se convierte en una tabla y los detalles se abren en un panel lateral. **Compartir un sitio** elige un sitio y un proveedor (con **Configurar** para uno que aún no esté listo) y, para Cloudflare, un enlace Quick temporal o tu propio dominio, o para ngrok su dominio estático o la URL que ngrok asigna a tu cuenta; **Proveedores** abre el panel Proveedores de túnel: el apartado de Cloudflare muestra qué `cloudflared` se está usando (instálalo o actualízalo desde [Herramientas](#tooling)), conecta tu cuenta de Cloudflare y gestiona el túnel de tu dominio; el apartado de ngrok guarda un authtoken y un dominio estático opcional; el apartado de zrok habilita esta máquina con un token de cuenta de zrok; y **Predeterminado para compartir** elige el proveedor que usan los nuevos enlaces compartidos. Un botón con una llave en cada enlace compartido establece una contraseña opcional. Consulta [Compartir sitios](./sharing).

### Red local {#lan}

<ThemedImage light="/images/lan-light.webp" dark="/images/lan-dark.webp" alt="La página Red local con el modo red local activado, la dirección local y la configuración remota escuchando, un código de configuración con su comando, y dos sitios abiertos en la red local con sus códigos QR" />

Sirve tus sitios a teléfonos y otros ordenadores de la misma red. Consulta [`yerd lan`](../reference/cli/lan) y [Abrir un sitio en su propio puerto](../reference/cli/lan#opening-a-site-on-its-own-port).

- **Modo red local.** Un interruptor que activa o desactiva el modo red local. Cambiarlo reinicia el daemon. Mientras está activado, la tarjeta muestra la dirección local de este ordenador, si el servicio de configuración remota está escuchando y consejos de cortafuegos; en macOS también muestra el comando `sudo yerd elevate lan` (con un botón para copiarlo) que lleva los puertos 80 y 443 de la red a Yerd. Si un reinicio falla, la tarjeta indica que el ajuste guardado y el daemon en marcha no coinciden, para que puedas volver a intentarlo.
- **Configurar otro equipo.** **Crear código de configuración** genera un código de un solo uso y muestra el comando que hay que ejecutar en una terminal del otro ordenador, que así confía en el certificado de Yerd y resuelve los nombres `.test`. El código caduca a los pocos minutos; la tarjeta muestra una cuenta atrás y pide un código nuevo cuando ha caducado.
- **Sitios en la red local.** Elige un sitio y pulsa **Abrir en la red local** para darle su propio puerto (de `7400`-`7599`), de modo que un teléfono pueda llegar a él en `http://<lan-ip>:<port>` sin nombres `.test` ni confiar en el certificado. Cada sitio abierto muestra su dirección con un código QR, los botones **Copiar** y **Abrir**, los avisos que haya (una URL del `.env` en un host `.test`, o un servidor de desarrollo de Vite al que el dispositivo no puede llegar) y **Dejar de servir**. Un sitio conserva su puerto hasta que dejes de servirlo.

### Diagnóstico {#doctor}

<ThemedImage light="/images/doctor-light.webp" dark="/images/doctor-dark.webp" alt="Página Diagnóstico" />

Refleja [`yerd doctor`](./diagnostics):

- **Resultados.** La lista agrupa cada resultado en **Problemas**, **Advertencias** e **Información**, cada uno con un recuento. Se selecciona el primer problema o advertencia; el panel junto a la lista muestra su gravedad, el detalle completo y, cuando lo hay, un comando **Corrígelo tú mismo** con un botón para copiarlo. **Aplicar correcciones seguras** en la barra de herramientas aplica las reparaciones seguras de un clic, y el botón **Volver a comprobar** repite el diagnóstico y actualiza los permisos de abajo. Sin nada que corregir, el panel muestra **No se encontraron problemas**; si el demonio no puede ejecutar el diagnóstico, muestra **Diagnóstico no disponible** con un botón **Volver a comprobar**.
- **Permisos del sistema.** Debajo de los resultados: CA local de confianza, resolvedor `.test` instalado y Puertos privilegiados 80/443. Selecciona uno para ver su estado y, si no está concedido, un botón **Corregir** que ejecuta la acción privilegiada. Una vez que Yerd *ha* concedido un permiso, **Revertir** lo deshace, tras un diálogo de confirmación en la app y el aviso del sistema operativo. Cuando hay dos o más por corregir, **Corregir todo** en la etiqueta Permisos del sistema los corrige juntos (en macOS con una sola petición de contraseña para el resolvedor y los puertos). Revertir el resolvedor `.test` restaura tu resolvedor anterior en macOS; revertir los puertos privilegiados solo es posible en macOS (`setcap` de Linux no tiene una reversión limpia, así que ahí no se muestra el botón).

<ThemedImage light="/images/doctor-permissions-light.webp" dark="/images/doctor-permissions-dark.webp" alt="Diagnóstico con el permiso de la CA local seleccionado, mostrando su botón Corregir y Corregir todo" />

::: info Las acciones "Corregir" nunca ejecutan la interfaz gráfica como root
Los botones Corregir ejecutan el asistente auditado `yerd elevate` bajo un aviso del sistema operativo; la interfaz gráfica nunca se ejecuta elevada. En Linux usa `pkexec`; en macOS, un aviso `osascript … with administrator privileges`. Puede que se te pida tu contraseña. Consulta [Elevación y privilegios](./elevation).

En macOS, corregir los Puertos privilegiados desde la app también elimina cualquier redirección `pf` de LAN que haya dejado una versión antigua de Yerd, sin mostrar ningún mensaje. Si usas el [acceso por LAN](../reference/cli/lan), ejecuta después `sudo yerd elevate lan` desde una terminal.
:::

## Ventanas más pequeñas {#smaller-windows}

Las páginas están diseñadas para el tamaño de ventana predeterminado. Por debajo de unos 1280 píxeles de ancho, en la pantalla de un portátil pequeño o con la ventana más estrecha, las páginas de listas cambian a un diseño compacto: la lista se convierte en una tabla a todo el ancho con más columnas, y el inspector que normalmente está a su lado se convierte en un panel lateral que se desliza desde la derecha cuando haces clic en una fila. Escape, el botón de cerrar del panel o un clic en el fondo lo vuelven a cerrar. Ensancha la ventana por encima del punto de corte y vuelve el diseño en paralelo.

En la página Sitios, la tabla muestra las columnas **PHP**, **Node**, **Framework** y **TLS** de cada sitio, aún en las mismas secciones, y con una fila seleccionada **Espacio** o **→** abre su panel lateral:

<ThemedImage light="/images/sites-compact-light.webp" dark="/images/sites-compact-dark.webp" alt="La página Sitios en una ventana más estrecha: etiquetas de filtro sobre una tabla de sitios a todo el ancho con columnas PHP, Node, Framework y TLS" />

<ThemedImage light="/images/sites-compact-drawer-light.webp" dark="/images/sites-compact-drawer-dark.webp" alt="La misma página Sitios estrecha con el inspector de acme-shop.test abierto como panel lateral desde la derecha sobre una tabla atenuada" />

Lo mismo se aplica a las otras páginas de listas: **PHP**, **Servicios**, **Proxies**, **Correo**, **Insights** y **Compartir**.

## Atajos de teclado {#keyboard-shortcuts}

La ventana se puede manejar por completo con el teclado. Los atajos siguen la convención de cada plataforma: donde macOS usa **Cmd** (`⌘`), Linux usa **Ctrl** con la misma letra. Solo necesitas recordar dos: la **paleta de comandos** (`⌘K` / `Ctrl+K`) salta a cualquier página o ejecuta cualquier acción escribiendo, y la superposición de **atajos** (`⌘/` / `Ctrl+/`) muestra en la propia app todo lo que aparece a continuación.

<ThemedImage light="/images/command-search-light.webp" dark="/images/command-search-dark.webp" alt="La paleta de comandos, mostrando acciones de Ir a página" />

La paleta de comandos también muestra tus sitios al final (agrupados por dominio): **Abrir** un sitio en el navegador o hacerlo **seguro / no seguro** (alternar HTTPS), sin soltar el teclado.

<ThemedImage light="/images/keyboard-shortcuts-light.webp" dark="/images/keyboard-shortcuts-dark.webp" alt="La superposición de atajos de teclado" />

| Acción | macOS | Linux | Qué hace |
|---|---|---|---|
| Paleta de comandos | `⌘K` | `Ctrl+K` | Superposición de búsqueda y ejecución para todas las páginas y acciones |
| Atajos | `⌘/` | `Ctrl+/` | Muestra esta lista dentro de la app |
| Ir a una página | `⌘1` … `⌘9` | `Ctrl+1` … `Ctrl+9` | Salta directamente a una página de la barra lateral (consulta el orden abajo) |
| Ajustes | `⌘,` | `Ctrl+,` | Abre la página Ajustes |
| Buscar | `⌘F` | `Ctrl+F` | Enfoca el cuadro de filtro de la página (Sitios, el filtro de eventos de la ventana Feed en vivo) |
| Nuevo | `⌘N` | `Ctrl+N` | Inicia la acción principal de la página (añadir sitio, instalar PHP) |
| Actualizar | `⌘R` | `Ctrl+R` | Vuelve a cargar los datos de la página actual |
| Reiniciar el demonio | `⇧⌘R` | `Ctrl+Shift+R` | Reinicia `yerdd` |
| Alternar tema | `⇧⌘L` | `Ctrl+Shift+L` | Cambia entre claro / oscuro (se aplica a todas las ventanas) |
| Abrir visor de correo | `⇧⌘M` | `Ctrl+Shift+M` | Abre la ventana independiente de captura de correo |
| Abrir visor de dumps | `⇧⌘D` | `Ctrl+Shift+D` | Abre la ventana independiente Feed en vivo para el sitio seleccionado en Insights |
| Enlazar sitio | `⇧⌘N` | `Ctrl+Shift+N` | Abre el diálogo para enlazar un sitio en la página Sitios |
| Estacionar carpeta | `⇧⌘P` | `Ctrl+Shift+P` | Abre el selector para estacionar una carpeta en la página Sitios |
| Recorrer categorías de dumps | `⌃⇥` / `⌃⇧⇥` | `Ctrl+Tab` / `Ctrl+Shift+Tab` | Se mueve entre las etiquetas de categoría en la ventana Feed en vivo |
| Cerrar ventana | `⌘W` | `Ctrl+W` | Oculta la ventana en la bandeja |
| Cerrar diálogo | `Esc` | `Esc` | Cierra el diálogo modal abierto |

`⌘1`…`⌘9` son: **1** Resumen, **2** PHP, **3** Sitios, **4** Herramientas, **5** Servicios, **6** Correo, **7** Insights, **8** Ajustes, **9** Diagnóstico. Node, Proxies, Compartir y Red local no tienen número: accede a ellos desde la barra lateral o la paleta de comandos.

::: info Salir de la app
No hay atajo para salir: cerrar la ventana (`⌘W` / `Ctrl+W`) la oculta en la bandeja y siempre deja el demonio en marcha. Sal desde el menú de la bandeja o, en macOS, con el habitual `⌘Q`. Salir también deja el demonio en marcha, salvo que **Detener el demonio al salir de la app de Yerd** esté activado en Ajustes › Inicio; entonces también detiene el demonio, tus sitios locales y la mayoría de los comandos de la CLI `yerd` hasta que lo vuelvas a iniciar.
:::

En macOS, un clic izquierdo en el icono de la barra de menús abre un panel rápido donde puedes filtrar tus sitios y abrir uno en el navegador, tu editor preferido o tu terminal preferida (los definidos en [Ajustes](#settings)); el clic derecho abre el menú de la bandeja. En Linux, el elemento **Ir a un sitio…** del menú de la bandeja abre la app con la paleta de comandos lista.

<ThemedImage light="/images/tray-panel-light.webp" dark="/images/tray-panel-dark.webp" alt="El panel rápido de macOS: un campo de filtro, luego Favoritos, Recientes y Sitios con acciones de abrir, editor, terminal, carpeta y estrella, y una línea de estado con Abrir el panel" width="360" />

## Relacionado {#related}

- [Primeros pasos](./getting-started): instala Yerd y completa el recorrido de bienvenida del primer inicio
- [El demonio](./daemon): qué es `yerdd` y cómo se ejecuta
- [Sitios](./sites) · [Versiones de PHP](./php-versions) · [HTTPS y certificados](./https): las funciones que muestra la interfaz gráfica
- [Elevación y privilegios](./elevation): cómo las acciones "Corregir" se mantienen sin root
- [Referencia CLI](../reference/cli/): la línea de comandos `yerd`, una alternativa de primera clase
- [Funcionamiento interno de la app de escritorio](/developer/gui): la arquitectura Tauri/Vue para colaboradores
- [Código fuente en GitHub](https://github.com/forjedio/yerd): `apps/yerd-gui`
