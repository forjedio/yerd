# Sitios {#sites}

Un **sitio** es un destino que Yerd sirve en el TLD `.test`. Cada uno tiene un nombre, una raíz de documentos, una **raíz web servida** (detectada automáticamente según el framework), una versión de PHP y un indicador de HTTPS. El demonio mantiene un registro y resuelve el encabezado `Host:` de cada petición a exactamente un sitio.

Registras sitios de dos formas:

- **Estacionar** apunta Yerd a un directorio *padre*, y cada carpeta hija se convierte en un sitio (`<folder>.test`). Ideal para un espacio de trabajo `~/Sites` al que añades proyectos a menudo.
- **Enlazar** registra *un* directorio con el nombre que elijas. Ideal para un proyecto fuera de tu espacio de trabajo estacionado, o cuando el nombre del sitio no debe coincidir con el de la carpeta.

Ambos se enrutan igual; solo cambia el registro.

Un proyecto de [Laravel Rust](./laravel-rust) o [Laravel Go](./laravel-go) también es un sitio, pero no tiene versión de PHP ni
raíz web: Yerd reenvía sus peticiones al propio servidor de la app y ejecuta ese servidor
por ti.

## En la app de escritorio {#in-the-desktop-app}

La página **Sitios** de la barra lateral es la base para gestionar tus sitios. Lista todos los sitios `.test` en secciones agrupadas junto a un inspector del sitio seleccionado, con **Estacionar carpeta**, **Nuevo grupo** y **Nuevo sitio** en la barra de herramientas. La mayor parte del trabajo diario con sitios se hace aquí sin tocar la terminal.

<ThemedImage light="/images/sites-light.webp" dark="/images/sites-dark.webp" alt="La página Sitios de la app de escritorio de Yerd" />

- **Estacionar carpeta** abre un selector de directorios y estaciona el elegido; **Nuevo grupo** crea un [grupo](#site-groups) vacío; **Nuevo sitio** abre el diálogo [Nuevo sitio](#create-a-new-site).
- Una **franja ámbar** bajo la barra de herramientas avisa de lo que dificulta llegar a los sitios: los puertos web 80/443 ocupados o sin reenviar (así que las URL llevan un puerto), o la CA local de Yerd sin confianza (los navegadores avisan en HTTPS). Su acción **Ejecutar diagnóstico** / **Confiar ahora** abre Diagnóstico (consulta [Diagnóstico](./diagnostics)).
- Los **chips de filtro** de la parte superior acotan la lista: **Todos**, **HTTPS**, **Enlazados**, un chip por cada framework detectado (Laravel, WordPress, ...) y **Sin** la versión de PHP predeterminada, cada uno con su recuento. El campo de filtro junto a ellos (⌘F / Ctrl+F) busca en nombres, rutas y todos los dominios a los que responde un sitio. Cuando nada coincide, puedes **Crear** un sitio con ese nombre o **Borrar filtro**.
- La lista está **dividida en secciones**: primero tus [grupos](#site-groups), luego una sección por cada carpeta estacionada (con sus sitios sin grupo) y después los sitios **Enlazados**. Las secciones se pueden contraer, y una sección larga muestra sus diez primeros sitios con una línea **+ N más**. La cabecera de la sección de una carpeta tiene **Mostrar carpeta** y **Desestacionar carpeta…** (visibles al pasar el ratón).
- Cada fila muestra el dominio y la ruta del sitio, un recuento `+N alias` cuando responde a dominios adicionales, un candado cuando se sirve por HTTPS y su versión de PHP (en ámbar cuando difiere de la predeterminada).
- Con la lista enfocada, **↑/↓** mueven la selección, **Intro** abre el sitio en tu navegador, **⌘E** / **Ctrl+E** lo abre en tu editor y **⌘T** / **Ctrl+T** en una terminal; **⌘C** / **Ctrl+C** copia su URL. En la tabla estrecha, **Espacio** o **→** abre el inspector del sitio seleccionado. Estas teclas solo actúan sobre un sitio visible en la lista.

En una ventana ancha (el tamaño predeterminado) el inspector queda junto a la lista. Sigue mostrando el sitio que elegiste aunque un filtro o un cambio (por ejemplo, desactivar HTTPS bajo el chip **HTTPS**) lo oculte de la lista. En una ventana más estrecha la lista se convierte en una tabla con las columnas **PHP**, **Node**, **Framework** y **TLS**, y al hacer clic en una fila el inspector se desliza desde la derecha (Escape o el fondo lo cierran). Consulta [Ventanas más pequeñas](./desktop-app#smaller-windows).

### El inspector del sitio {#the-site-inspector}

- **Abrir sitio**, una **estrella** (añade el sitio a los favoritos del Resumen), **Editor**, **Terminal** y **Finder** (**Archivos** en Linux), además de un menú **⋯**.
- La **URL** del sitio con un botón de copiar; un puerto no estándar aparece resaltado.
- **Entorno**: la **Versión de PHP**, la **Versión de Node** del sitio (consulta [Node](./node#per-site-versions)), **HTTPS**, **Inicio de sesión auto en WordPress** para sitios WordPress, el **framework** detectado y si el sitio está **estacionado** o **enlazado**. Con el teclado, las flechas se mueven entre las versiones de PHP o de Node y **Espacio** cambia a la enfocada.
- **Dominios**: todos los dominios a los que responde el sitio, marcados como principal o comodín. Cada fila tiene **Hacer principal** (estrella), **Editar** y **Quitar**; **Añadir dominio** y Editar abren un pequeño diálogo, y **Restablecer** junto al encabezado devuelve el sitio solo a su dominio raíz.
- **Encabezados de respuesta**: los encabezados de respuesta personalizados del sitio, cada uno con **Editar** y **Quitar**; **Añadir encabezado** abre un diálogo.
- **Desestacionar carpeta…** (un sitio estacionado) o **Eliminar sitio…** (un sitio enlazado) al final. Desestacionar deja de servir toda la carpeta estacionada, todos sus sitios, no solo este; la confirmación indica cuántos sitios son. Ambas piden confirmación; tus archivos nunca se borran.

<ThemedImage light="/images/site-inspector-domains-light.webp" dark="/images/site-inspector-domains-dark.webp" alt="El inspector del sitio desplazado hasta su tarjeta Dominios (un dominio principal, un alias, un subdominio y un comodín) y su tarjeta Encabezados de respuesta" />

<ThemedImage light="/images/site-unpark-confirm-light.webp" dark="/images/site-unpark-confirm-dark.webp" alt="La confirmación ¿Desestacionar ~/Sites?, que indica que 8 sitios de la carpeta dejarán de servirse" />

El menú **⋯** tiene **Copiar URL**, **Compartir públicamente…**, **Abrir en la red local…** (sirve el sitio en su propio [puerto en la red local](../reference/cli/lan#opening-a-site-on-its-own-port) con un código QR), **Cambiar raíz web…** (no para WordPress), **Mover a grupo**, **Reglas de enrutamiento…** (incluido el interruptor del controlador frontal), **Editor** (un editor específico del sitio), **WP Admin** para sitios WordPress o **Insights** (abre la página Insights en ese sitio) para los demás, y **Desestacionar** o **Eliminar sitio…**.

<ThemedImage light="/images/site-actions-menu-light.webp" dark="/images/site-actions-menu-dark.webp" alt="El menú ⋯ del inspector del sitio abierto, con el submenú Mover a grupo mostrando Sin grupo, Client work y Nuevo grupo…" />

Para el recorrido completo de la app, consulta [Funciones](./desktop-app#sites).

### Grupos de sitios {#site-groups}

Los sitios se pueden organizar en grupos con nombre: una capa estética, solo de la GUI, para recorrer una lista de sitios grande (trabajo para clientes, proyectos personales, la agrupación que tenga sentido para ti). Los grupos no afectan al enrutamiento, a PHP ni a HTTPS; la CLI no tiene este concepto.

- **Crea un grupo y mueve un sitio a él** desde el menú **⋯** del sitio → **Mover a grupo** → **Nuevo grupo…**, y luego **Crear y mover**. **Nuevo grupo** en la barra de herramientas crea uno vacío.
- **Mueve un sitio** entre grupos, o sácalo con **Sin grupo**, desde el mismo menú **Mover a grupo**.
- **Reordena los grupos** con las flechas arriba/abajo junto al nombre de un grupo (visibles al pasar el ratón).
- **Renombra o elimina un grupo** desde el icono del lápiz junto a él, que abre un único diálogo **Editar grupo**: cambia el nombre y pulsa **Guardar**, o haz clic en **Eliminar grupo** para un segundo paso de confirmación que nombra el grupo. Eliminar un grupo no quita sus sitios: vuelven a la sección de su carpeta (o a **Enlazados**).
- Los grupos aparecen primero y se contraen como cualquier sección; el estado contraído se recuerda.
- Un sitio sin grupo, o cuyo grupo se eliminó, queda en la sección de su carpeta estacionada, o en **Enlazados**.

Los nombres de grupo son únicos sin distinguir mayúsculas (como los nombres de sitio) y no pueden ser `Unallocated`, que queda reservado.

<ThemedImage light="/images/site-new-group-light.webp" dark="/images/site-new-group-dark.webp" alt="El desplegable Nuevo grupo de Mover a grupo, nombrando un nuevo grupo Side projects con un botón Crear y mover" />

### Enlazar una carpeta existente {#link-an-existing-folder}

**Nuevo sitio** → **Carpeta existente** (o **Enlazar sitio** en la paleta de comandos) abre **Enlazar una carpeta existente**: elige la carpeta del proyecto, ponle nombre al sitio (rellenado a partir de la carpeta) y elige su versión de PHP y HTTPS. **Enlazar sitio** lo registra como sitio [enlazado](#linking-a-directory).

Si la carpeta tiene un [`.yerd.toml`](./project-file) versionado, el diálogo ofrece aplicarlo en su lugar: el nombre del sitio, PHP, HTTPS y lo demás vienen del archivo.

<ThemedImage light="/images/site-link-folder-light.webp" dark="/images/site-link-folder-dark.webp" alt="El diálogo Enlazar una carpeta existente con ~/Code/storefront elegida, el nombre de sitio storefront, PHP 8.4 y el interruptor HTTPS" />

## Crear un sitio nuevo {#create-a-new-site}

Además de registrar carpetas que ya tienes, la app puede **generar un proyecto totalmente nuevo** por ti. **Nuevo sitio** abre un único diálogo en dos pasos, **Proyecto** y luego **Opciones**, que ejecuta el instalador del framework con la versión de PHP que elijas y registra el resultado como sitio `.test` automáticamente.

**Proyecto** pide:

- **Partir de** - **Laravel** (PHP, Rust o Go), **WordPress** o **Slim**, u **Otra plantilla** (CodeIgniter, CakePHP) de una lista con búsqueda. **Carpeta existente** enlaza en su lugar una carpeta que ya tienes. Cambiar de plantilla conserva todo lo demás que hayas escrito.
- **Nombre del proyecto** - el sitio se sirve en `<name>.test`; la línea de debajo muestra la URL y la carpeta que se creará. Se rechaza un nombre que ya use un sitio existente (enlazado o estacionado, con cualquier combinación de mayúsculas).
- **Lenguaje** - se pregunta tras el nombre del proyecto cuando se elige **Laravel**: **PHP** (el predeterminado), **Rust** para una app de [Laravel Rust](#laravel-rust) o **Go** para una app de [Laravel Go](#laravel-go). Volver a hacer clic en el mosaico de Laravel conserva tu elección; volver a él desde otra plantilla elige PHP.
- **Ubicación** - elige la carpeta padre. Si es una raíz [estacionada](#parking-a-directory), el nuevo sitio se sirve automáticamente; **Elegir otra carpeta…** elige cualquier otra carpeta, y el sitio se [enlaza](#linking-a-directory) allí con el nombre del proyecto.
- **Versión de PHP** - la versión con la que se ejecutan el sitio (y el instalador). Solo se ofrecen las versiones que admite la plantilla. Laravel Rust y Laravel Go no tienen selector de PHP, ya que la app ejecuta su propio servidor.
- **HTTPS** - servirlo por TLS desde el primer día (también puedes cambiarlo después).

<ThemedImage light="/images/create-laravel-1-light.webp" dark="/images/create-laravel-1-dark.webp" alt="El paso Proyecto del diálogo Nuevo sitio con el mosaico de Laravel seleccionado y PHP elegido en Lenguaje, el nombre de proyecto bookings, la ubicación ~/Sites, PHP 8.4 y HTTPS activado" />

**Siguiente** comprueba las herramientas que necesita la plantilla. Si falta algo, un paso **Herramientas que faltan** lista cada herramienta e **Instalar lo que falta** las instala (una vez, sin tocar el perfil de tu shell; rustup, necesario para Laravel Rust, es la excepción y le añade `~/.cargo/bin`). Para Laravel Go lista Go, ofreciendo **Instalar Go**, o **Actualizar Go** cuando el Go de Yerd es anterior a 1.27, y **Actualizar la CLI de Laravel** cuando la CLI de Laravel instalada es anterior a 0.5.0, y luego continúa a **Opciones**. Cuentan las herramientas que ya tengas [instaladas externamente](./tooling#external-tools), como un Composer global.

**Crear sitio** cambia el diálogo a una vista de progreso: cada fase se marca como completada, con la última salida del instalador bajo la que está en curso, y **Ocultar registro** / **Mostrar registro** alterna el registro completo. Puedes cerrar el diálogo, o salir de la página Sitios, mientras se ejecuta: la creación sigue en segundo plano, aparece en el indicador de actividad de la barra lateral y una notificación avisa cuando termina o falla; al volver a abrir **Nuevo sitio** se ve su progreso. Solo se crea un sitio a la vez. Del mismo modo, cerrar el diálogo mientras se ejecuta **Instalar lo que falta** deja la instalación en marcha, y al volver a abrirlo se muestra. Al terminar, el diálogo muestra la URL y un resumen, con **Abrir en el editor**, **Finder** y **Abrir sitio**. Si falla, **Atrás** vuelve a Opciones conservando tus elecciones.

<ThemedImage light="/images/create-laravel-3-light.webp" dark="/images/create-laravel-3-dark.webp" alt="El diálogo Nuevo sitio creando storefront.test: Comprobaciones completadas, Generando el proyecto en curso y el registro del instalador debajo" />

### Laravel {#laravel}

::: tip Requisitos previos
Crear un sitio Laravel requiere una versión de PHP entre 8.3 y 8.5, **Composer** y el **instalador de Laravel**, que compila el propio Composer de Yerd. La compilación del frontend instala Node, Bun o pnpm cuando faltan. pnpm también necesita Node, así que elegirlo instala el que falte de los dos (cuenta un Node que ya esté en tu `PATH`).
:::

**Opciones** para Laravel:

- **Kit de inicio** - **Ninguno** (un esqueleto simple, sin andamiaje de autenticación), los kits oficiales **React**, **Vue** o **Svelte** (Inertia + TypeScript), **Livewire** (Blade + PHP) o **Kit de la comunidad** para generar a partir de cualquier `--using <package>`.
- **Autenticación** (con un kit) - **Integrada**, **WorkOS** o **Ninguna** (solo kits oficiales: instala la variante vacía del kit sin andamiaje de autenticación, por lo que se ocultan Compatibilidad con equipos y los componentes de clase), además de **Compatibilidad con equipos** y **Componentes de clase Livewire independientes** para Livewire.
- **Pruebas** - **Pest** o **PHPUnit**.
- **Base de datos** - SQLite, MySQL, MariaDB, PostgreSQL o SQL Server.
- **Dependencias de frontend** - cómo se instala y compila el frontend, para cualquier kit (todos incluyen una compilación con Vite): **npm** (el predeterminado), **Bun**, **pnpm** o **Después** para omitirlo.
- **Versión de Node** - se muestra cuando hay dos o más [versiones de Node](./node) de Yerd instaladas y no se omite el frontend: **Predeterminada** o una versión concreta, que se usa para la compilación y se guarda como la [versión de Node](./node#per-site-versions) del nuevo sitio.
- **Inicializar git** y **Laravel Boost** (instala [Boost](https://laravel.com/docs) para programar con ayuda de IA).

Una franja **Lo que hará Yerd** muestra el comando `laravel new` que producen tus elecciones y lo que Yerd instala a su alrededor. Las fases de progreso son **Comprobaciones → Generando el proyecto → Registrando en Yerd → Listo**.

<ThemedImage light="/images/create-laravel-2-light.webp" dark="/images/create-laravel-2-dark.webp" alt="El paso Opciones de Nuevo sitio Laravel con el kit de inicio Vue, autenticación integrada, Pest, SQLite, npm, el selector de versión de Node y la franja Lo que hará Yerd" />

<ThemedImage light="/images/create-laravel-4-light.webp" dark="/images/create-laravel-4-dark.webp" alt="El diálogo Nuevo sitio Laravel terminado: storefront.test está listo, con Abrir en el editor, Finder y Abrir sitio" />

### WordPress {#wordpress}

::: tip Requisitos previos
Crear un sitio WordPress requiere una versión de PHP y **WP-CLI**. WP-CLI debe ser la compilación propia de Yerd: Yerd lo ejecuta directamente en lugar de usar un `wp` de tu `PATH`, así que un `wp` [instalado externamente](./tooling#external-tools) no cuenta y tu propia copia no se toca. El **Composer** de Yerd compila WP-CLI, así que también aparece mientras WP-CLI siga pendiente de instalar; consulta [Herramientas](./tooling).
:::

Elige **WordPress** en **Partir de** en el paso Proyecto; solo se ofrecen las versiones de PHP que admite WordPress.

<ThemedImage light="/images/create-wordpress-1-light.webp" dark="/images/create-wordpress-1-dark.webp" alt="El paso Proyecto del diálogo Nuevo sitio con WordPress seleccionado y el nombre de proyecto journal" />

**Opciones** para WordPress:

- **Título del sitio** - el nombre del sitio en el propio WordPress, que se fija al instalar.
- **Usuario admin / Correo del admin / Contraseña admin** - la primera cuenta de administrador. **Generar** rellena una contraseña aleatoria; el demonio vuelve a validar los tres en el servidor, sea lo que sea lo que haya enviado el diálogo.
- **Versión del núcleo** - una versión concreta de WordPress compatible con el PHP elegido, o **Última**; y el **Idioma** (p. ej. `en_US`, `en_GB`).
- **Motor de base de datos** - **MySQL** o **MariaDB** (los dos únicos que admite el núcleo de WordPress), preseleccionando uno que ya esté en marcha.
- **Nombre de la base** y **Prefijo de tablas** - el nombre se deriva del nombre del proyecto hasta que lo editas.

Yerd prepara la base de datos como parte de la creación del sitio, instalando e iniciando antes el motor elegido si aún no está en marcha; consulta [Servicios y bases de datos](./services). Después ejecuta `core download`/`config create`/`core install` de WP-CLI y configura los enlaces permanentes legibles. Las fases son **Comprobaciones → Creando la base de datos → Descargando WordPress → Configurando → Instalando → Registrando en Yerd → Listo**, y la pantalla final añade **WP Admin** para iniciar sesión como el administrador que acabas de crear (ver más abajo).

<ThemedImage light="/images/create-wordpress-2-light.webp" dark="/images/create-wordpress-2-dark.webp" alt="El paso Opciones de Nuevo sitio WordPress: título del sitio, usuario, correo y contraseña del admin, versión del núcleo, idioma y los ajustes de la base de datos MySQL" />

<ThemedImage light="/images/create-wordpress-3-light.webp" dark="/images/create-wordpress-3-dark.webp" alt="El diálogo Nuevo sitio creando journal.test, con la base de datos creada, WordPress descargado y Configurando en curso" />

<ThemedImage light="/images/create-wordpress-4-light.webp" dark="/images/create-wordpress-4-dark.webp" alt="El diálogo Nuevo sitio WordPress terminado: journal.test está listo, con Abrir en el editor, Finder, WP Admin y Abrir sitio" />

### Laravel Rust {#laravel-rust}

::: tip Requisitos previos
Crear un sitio Laravel Rust requiere **rustup** con **Rust 1.99 o superior**. Yerd instala Node cuando falta y descarga la CLI de Laravel en el primer uso.
:::

Elige **Laravel** en **Partir de**, escribe el **Nombre del proyecto** y luego elige **Rust** en **Lenguaje**. El paso Proyecto quita el selector de PHP, ya que la app ejecuta su propio servidor, y el nombre debe empezar por una letra y usar solo letras, dígitos y `-`.

<ThemedImage light="/images/create-laravel-rust-1-light.webp" dark="/images/create-laravel-rust-1-dark.webp" alt="El paso Proyecto del diálogo Nuevo sitio con el mosaico de Laravel seleccionado y Rust elegido en Lenguaje, el nombre de proyecto orders, la ubicación ~/Sites y HTTPS activado, sin selector de versión de PHP" />

Las **Opciones** de Laravel Rust se limitan a la **Base de datos**: **SQLite** (la predeterminada), **PostgreSQL** o **MySQL**; las dos últimas usan el servicio de Yerd y una base de datos con el nombre del sitio. Las fases son **Comprobaciones → Creando la base de datos** (solo PostgreSQL y MySQL) **→ Generando el proyecto → Configurando → Migrando → Registrando en Yerd → Listo**. El recorrido completo, con lo que hace cada paso, está en [Crear un sitio Laravel Rust nuevo](./laravel-rust#create-a-new-laravel-rust-site).

### Laravel Go {#laravel-go}

::: tip Requisitos previos
Crear un sitio Laravel Go requiere **Go 1.27 o superior** y, una vez instalada, una **CLI de Laravel** 0.5.0 o superior. Yerd instala Node cuando falta y descarga la última CLI de Laravel en el primer uso.
:::

Elige **Laravel** en **Partir de**, escribe el **Nombre del proyecto** y luego elige **Go** en **Lenguaje**. Igual que con Laravel Rust, no hay selector de PHP, y el nombre debe empezar por una letra y usar solo letras, dígitos y `-`. Las **Opciones** se limitan a la **Base de datos**: **SQLite** (la predeterminada), **PostgreSQL** o **MySQL**. El recorrido completo está en [Crear un sitio Laravel Go nuevo](./laravel-go#create-a-new-laravel-go-site).

<ThemedImage light="/images/create-laravel-go-1-light.webp" dark="/images/create-laravel-go-1-dark.webp" alt="El paso Proyecto del diálogo Nuevo sitio con el mosaico de Laravel seleccionado y Go elegido en Lenguaje, el nombre de proyecto orders, la ubicación ~/Sites y HTTPS activado, sin selector de versión de PHP" />

### CodeIgniter, CakePHP y Slim {#codeigniter-cakephp-and-slim}

Se generan a partir de la plantilla oficial de Composer del framework con `composer create-project`; no hay más opciones que las de Proyecto.

| Framework | Plantilla | PHP |
|---|---|---|
| CodeIgniter 4 | `codeigniter4/appstarter` | 8.1+ |
| CakePHP | `cakephp/app` | 8.1+ |
| Slim 4 | `slim/skeleton` | 7.4+ |

::: tip Requisitos previos
Necesitan una versión de PHP que admita el framework y **Composer**. También sirve un Composer [instalado externamente](./tooling#external-tools).
:::

La raíz web se detecta automáticamente: `public/` para CodeIgniter y Slim, `webroot/` para CakePHP. Un sitio CodeIgniter nuevo también recibe un `.env` creado a partir de su plantilla `env`, con `CI_ENVIRONMENT = development` y `app.baseURL` apuntando a la URL del sitio, para que los errores se muestren mientras trabajas. Yerd mantiene sincronizado un `app.baseURL` activo cuando más adelante cambias HTTPS o el dominio principal del sitio. Uno comentado no se toca. No se crea ninguna base de datos. Configura una en el proyecto como de costumbre; consulta [Servicios y bases de datos](./services).

## Inicio de sesión de administrador en WordPress con un clic {#wordpress-one-click-admin-login}

Un sitio WordPress creado con **Nuevo sitio** tiene el **inicio de sesión de administrador con un clic** activado por defecto: abrir **WP Admin** inicia tu sesión como administrador del sitio en lugar de mostrar la pantalla de inicio de sesión de WordPress. Los sitios WordPress existentes o estacionados pueden activarlo de la misma forma.

- El inspector de un sitio WordPress tiene **WP Admin** en su menú **⋯**, que abre el `/wp-admin/` del sitio ya autenticado cuando el inicio de sesión con un clic está activado.
- Actívalo o desactívalo, y elige **con quién** iniciar sesión, desde la tarjeta **Entorno** del inspector: el interruptor **Inicio de sesión auto en WordPress** y un selector **Iniciar sesión como** (por defecto, el primer administrador creado). Si no se puede leer la lista de administradores (por ejemplo, la base de datos del sitio está detenida), la tarjeta lo indica con un enlace **Reintentar** y deja tu ajuste como está.

<ThemedImage light="/images/site-wordpress-light.webp" dark="/images/site-wordpress-dark.webp" alt="El inspector de blog.test, un sitio WordPress, con el interruptor Inicio de sesión auto en WordPress activado e Iniciar sesión como establecido en Alex Morgan" />

::: info Cómo funciona
Abrir **WP Admin** genera un token de inicio de sesión de un solo uso y corta duración, y lo añade a la URL de `/wp-admin/`. El proxy reconoce y consume el token en la primera petición e inicia tu sesión antes de redirigir: nunca vale una segunda vez y no hace nada fuera de esa petición. Si el resolvedor está desactivado ([Acceso a localhost](./localhost-access)) o la generación falla por cualquier motivo, **WP Admin** recurre a la pantalla de inicio de sesión normal de WordPress.
:::

## Desde la línea de comandos {#from-the-command-line}

Todo lo que hace la página Sitios corresponde a un comando `yerd`. Son las mismas operaciones contra el mismo demonio, así que lo que hagas aquí aparece en la app al instante.

### Estacionar un directorio {#parking-a-directory}

`yerd park <dir>` registra un directorio como **raíz estacionada**. Cada directorio hijo directo se convierte en un sitio con el nombre de la carpeta:

```sh
yerd park ~/Sites
#   ~/Sites/blog      ->  http://blog.test
#   ~/Sites/shop      ->  http://shop.test
#   ~/Sites/my-app    ->  http://my-app.test
#   ~/Sites/laravel.com          ->  http://laravel.test
#   ~/Sites/example.mysite.com   ->  http://example-mysite.test
```

Añade una carpeta y su sitio está disponible; bórrala y el sitio desaparece. La carpeta hija es la raíz de documentos.

Una carpeta con nombre de dominio pierde su sufijo público: `.com`, `.co.uk`, `.app`, `.github.io` y cualquier otro sufijo de la [Public Suffix List](https://publicsuffix.org/) (incluidos sufijos de alojamiento como `.us.com` o `.netlify.app`). Los puntos que queden, y otros caracteres que un nombre de sitio no admite, se convierten en `-`. Una carpeta sin sufijo conocido conserva su nombre habitual (`foo.local` es `foo-local.test`), y lo mismo una carpeta que no es más que un sufijo (`com`).

Si el nombre corto ya está ocupado, por otra carpeta, un sitio [enlazado](#linking-a-directory), un [proxy](./proxies) o un dominio que añadiste a otro sitio, la carpeta conserva su nombre completo. Cuando dos o más carpetas se acortarían al mismo nombre, ninguna lo obtiene: con `laravel.com` y `laravel.org` estacionadas, son `laravel-com.test` y `laravel-org.test`, y el nombre corto vuelve cuando solo queda una. Una vez que una carpeta se sirve con su nombre corto, Yerd recuerda que lo tiene, así que añadir una carpeta después nunca se lo quita: un `laravel.app` nuevo junto a un `laravel.com` existente (servido como `laravel.test`) pasa a ser `laravel-app.test`, y una carpeta `laravel` nueva a secas queda oculta (el registro del demonio indica qué carpeta tiene el nombre). Quita o renombra la carpeta que tiene el nombre para liberarlo.

::: info Actualizar desde una versión anterior
Los sitios estacionados en carpetas con nombre de dominio cambian de nombre la primera vez que arranca la nueva versión (`laravel-com.test` pasa a ser `laravel.test`). Yerd traslada al nuevo nombre su estrella de favorito, su grupo, el nombre de host y la contraseña de uso compartido, los servicios del sitio y los ajustes de dominio, y apunta la dirección de un sitio WordPress y el `app.baseURL` de CodeIgniter a la nueva URL en cuanto sus servicios están en marcha. Actualiza los marcadores y cualquier otra URL que guarde tu app, como el `APP_URL` de Laravel. Un [proxy](./proxies) que una carpeta así ocultaba (un proxy `laravel-com` junto a una carpeta `laravel.com`) empieza a servirse cuando la carpeta adopta su nombre corto.
:::

::: tip Consejo
Puedes estacionar varias raíces. Todas aportan hijos a un único espacio de nombres plano de nombres `.test`.
:::

Para dejar de servir una raíz estacionada, desestaciónala. Esto quita solo la raíz estacionada, no los sitios enlazados:

```sh
yerd unpark ~/Sites
```

Desestacionar compara la ruta guardada de forma exacta. Si no sabes qué se registró, lista antes las raíces estacionadas:

```sh
yerd list parked
```

::: info Información
`yerd list parked` muestra todas las raíces estacionadas, incluidas las vacías. Una raíz vacía no produce sitios, así que no aparece en `yerd sites`, pero sigue estacionada.
:::

### Enlazar un directorio {#linking-a-directory}

`yerd link <name> <dir>` registra un único directorio como sitio con nombre. El nombre se convierte en `<name>.test`; el directorio es su raíz de documentos:

```sh
yerd link my-app ~/code/my-app
#   ->  http://my-app.test
```

Tanto el nombre como el directorio son opcionales y, si se omiten, se refieren al directorio actual:

```sh
cd ~/code/my-app

yerd link              # links the cwd, named "my-app" after its folder
yerd link my-app       # same, with an explicit name
yerd link ../other-app # links a relative path, named "other-app" after its folder
```

Un nombre derivado de la carpeta sigue la misma regla que al estacionar, así que `~/code/laravel.com` se enlaza como
`laravel`. Un único argumento posicional se trata como directorio (y el nombre se deriva de su
carpeta) cuando contiene un separador de ruta o es `.`/`..`; si no, se trata como un
nombre a secas y se enlaza el directorio actual. La detección de la raíz web (`public/` para
Laravel, etc.; consulta [Raíz web](#web-root-the-served-directory)) se ejecuta automáticamente la
primera vez que se enlaza un sitio, así que el directorio `SERVED` de una app Laravel suele estar ya
correcto sin ningún paso `yerd root` adicional.

Para quitarlo, desenlázalo por su nombre:

```sh
yerd unlink my-app
```

Para un proyecto con un [`.yerd.toml`](./project-file) versionado, ejecuta
[`yerd init`](../reference/cli/init) en su lugar: enlaza la carpeta y aplica la
versión de PHP, HTTPS, los dominios y los servicios que declara el archivo.

### Reglas de los nombres de sitio {#site-name-rules}

Un nombre de sitio es una única etiqueta DNS, que se valida y se pasa a minúsculas antes de llegar al demonio (un nombre incorrecto falla como error de uso, sin llegar a conectar):

- Solo letras ASCII, dígitos y guion (`[a-z0-9-]`).
- Sin puntos; un nombre es una etiqueta, no un dominio.
- Sin guion al principio ni al final.
- De 1 a 63 caracteres.
- Sin distinguir mayúsculas: `My-App` se guarda y se sirve como `my-app`.

Válidos: `my-app`, `api2`, `wp-site`. No válidos: `my.app`, `my_app`, `-app`, `app-`.

::: warning Advertencia
Los nombres son únicos. Como primero se pasan a minúsculas, `Foo` y `foo` chocan, así que el segundo registro es un duplicado.
:::

### Listar tus sitios {#listing-your-sites}

`yerd sites` lista todos los sitios (estacionados y enlazados) con su tipo, versión de PHP, indicador de seguridad, subdirectorio servido y raíz de documentos:

```sh
yerd sites
```

```
NAME     KIND     PHP   SECURE   SERVED   DOCROOT
blog     parked   8.5   false    public   /Users/you/Sites/blog
my-app   linked   8.3   true     /        /Users/you/code/my-app
shop     parked   8.5   false    public   /Users/you/Sites/shop
```

La columna `SERVED` es la raíz web relativa a la raíz de documentos; `/` significa que se sirve la propia raíz del proyecto.

Los sitios se muestran por orden de nombre; un registro vacío muestra `no sites`. Añade `--json` para obtener una salida legible por máquinas:

```sh
yerd sites --json
```

### Referencia de comandos {#command-reference}

| Comando | Qué hace |
|---|---|
| `yerd park <dir>` | Estaciona un directorio; cada carpeta hija se sirve en `<name>.test`. |
| `yerd unpark <dir>` | Desestaciona un directorio. Los sitios enlazados no se tocan. |
| `yerd link [name] [dir]` | Sirve un directorio como sitio con nombre; ambos argumentos son opcionales y, si se omiten, se refieren al directorio actual. |
| `yerd unlink <name>` | Quita un sitio por su nombre. |
| `yerd sites` | Lista todos los sitios (nombre, tipo, PHP, seguridad, ruta servida, raíz de documentos). |
| `yerd list parked` | Lista las raíces estacionadas, incluidas las vacías. |
| `yerd secure <name>` / `yerd unsecure <name>` | Activa / desactiva HTTPS en un sitio. |
| `yerd root <name> <path>` | Fija el directorio servido (raíz web) de un sitio. |
| `yerd root <name> --auto` | Devuelve un sitio a la detección automática de la raíz web. |
| `yerd domain <list\|add\|remove\|primary\|reset>` | Gestiona los dominios de un sitio (principal, alias, subdominios, comodines). Consulta [Dominios](../reference/cli/domains). |

Para PHP por sitio, consulta [Versiones de PHP](./php-versions). Para todos los comandos, consulta la [Referencia de la CLI](../reference/cli/sites).

## Cómo funciona el enrutamiento {#how-routing-works}

Yerd normaliza el encabezado `Host:` y la resuelve a un sitio con las reglas siguientes.

### El TLD `.test` {#the-test-tld}

Por defecto Yerd sirve en `.test`, un TLD reservado y seguro para el desarrollo local. Un host solo se resuelve si termina en el TLD configurado:

```
blog.test        ->  site "blog"
blog.example     ->  no match (wrong TLD)
blog.notthetest  ->  no match (suffix collision doesn't count)
```

El TLD a secas (`test` o `test.`) no tiene etiqueta de sitio y nunca se resuelve.

::: info Información
El TLD es configurable (por ejemplo `dev.local`); el predeterminado es `.test`, y `yerd status` muestra el activo. Consulta [DNS y dominios .test](./dns) para ver cómo llegan al demonio las peticiones a `*.test`.
:::

### Limpieza del host {#host-cleanup}

La coincidencia no distingue mayúsculas y tolera los detalles cosméticos que envían los clientes. Antes de comparar, Yerd:

- Pasa el host a minúsculas (`FOO.TEST` coincide con `foo`).
- Quita el puerto (`foo.test:8443` pasa a ser `foo.test`; un `:` final no es problema).
- Quita un punto FQDN final (`foo.test.` pasa a ser `foo.test`).

Los hosts que no pueden ser un nombre `.test` nunca coinciden: literales IPv6 (`[::1]`), caracteres no ASCII (`föö.test`), un host vacío, un punto inicial o un puerto mal formado (`foo.test:abc`).

### Dominios, subdominios y comodines {#domains-subdomains-and-wildcards}

Por defecto un sitio responde a **exactamente un** host: su dominio raíz `<name>.test`. Un sitio puede tener más de un dominio y responder a subdominios y comodines, pero cada uno es **explícito**: lo registras con [`yerd domain`](../reference/cli/domains). Tras confirmar que el host termina en `.test`, Yerd lo resuelve con una búsqueda exacta y luego con una búsqueda de comodín de una sola etiqueta:

```text
foo.test          ->  foo            (exact apex)
corp.test         ->  foo            (only if `corp` was added to foo)
api.foo.test      ->  no match       (404 by default; subdomains are not implicit)
api.foo.test      ->  foo            (once `*.foo.test` is added to foo)
x.api.foo.test    ->  no match       (a wildcard matches one label; needs `*.api.foo.test`)
```

**Esto cambió en la v2.** Las versiones anteriores hacían que cualquier subdominio recayera implícitamente en su sitio padre. Ese comodín general ya no existe: `api.foo.test` da 404 hasta que lo registras. Recupera el comportamiento anterior en un sitio con `yerd domain add foo '*.foo.test'`. La ventaja es que `foo.test` y `*.foo.test` ahora pueden ser **dos sitios distintos**.

**Lo exacto gana al comodín.** La búsqueda exacta va primero, así que un `api.foo.test` registrado (exacto) gana a un comodín `*.foo.test` de otro sitio. Un comodín nunca es el dominio principal (canónico) de un sitio: solo los dominios exactos pueden ser principales.

Gestiona los dominios de un sitio desde la CLI:

```sh
yerd domain list blog                  # show blog's domains, primary marked
yerd domain add blog corp.test         # add an alias
yerd domain add blog '*.blog.test'     # add a wildcard (quote it for the shell)
yerd domain primary blog corp.test     # make corp.test the canonical address
yerd domain remove blog blog.test      # drop a domain (a site keeps >=1 exact)
yerd domain reset blog                 # back to the default apex only
```

En un sitio WordPress, cambiar el dominio principal también reescribe su `siteurl`/`home`. En la app de escritorio, lo mismo está en la tarjeta **Dominios** del inspector del sitio, donde **Añadir dominio** y el **Editar** de cada fila abren este diálogo:

<ThemedImage light="/images/site-domain-dialog-light.webp" dark="/images/site-domain-dialog-dark.webp" alt="El diálogo Añadir dominio con api.acme-shop.test escrito" />

Consulta la [referencia de dominios](../reference/cli/domains) para todos los comandos y reglas.

### Raíces de documentos y la raíz web servida {#document-roots-and-the-served-web-root}

La **raíz de documentos** es el directorio del proyecto al que corresponde un sitio: la carpeta hija en un sitio estacionado, o la ruta que pasaste a `yerd link`. Se muestra en `yerd sites`.

El directorio que realmente se sirve al navegador es la **raíz web** de la raíz de documentos, que en la mayoría de los frameworks modernos es un subdirectorio y no la raíz del proyecto. Yerd la detecta automáticamente (consulta [Raíz web](#web-root-the-served-directory) más abajo), así que una app Laravel estacionada en `~/Sites/blog` se sirve desde `~/Sites/blog/public` sin ninguna configuración.

### El indicador de seguridad (HTTPS) {#the-secure-https-flag}

Los sitios empiezan sin seguridad (solo HTTP). Protegerlo hace que se sirva por HTTPS con un certificado de la CA local de Yerd:

```sh
yerd secure my-app      # serve over HTTPS
yerd unsecure my-app    # back to HTTP only
```

::: tip Consejo
`yerd secure` convierte un sitio estacionado en una entrada registrada (enlazada) para que el indicador tenga dónde guardarse, y luego lo cambia. Consulta [HTTPS y certificados](./https) para ver cómo funcionan la CA y los certificados de cada sitio.
:::

## Raíz web (el directorio servido) {#web-root-the-served-directory}

La mayoría de los frameworks PHP no sirven desde la raíz del proyecto: ponen un controlador frontal en un subdirectorio y mantienen el código de la aplicación fuera de la raíz de documentos. Yerd detecta automáticamente el directorio correcto y lo sirve, así que no tienes que configurar a mano un servidor web:

| Framework | Se sirve desde |
|---|---|
| Laravel, Symfony (4+), CodeIgniter 4 | `public/` |
| CakePHP | `webroot/` |
| Drupal (Composer), Yii2 | `web/` |
| Magento 2 | `pub/` |
| WordPress, PHP simple | la raíz del proyecto |

La detección se ejecuta en el demonio cuando se registra un sitio y cada vez que cambia su proyecto: lee `composer.json`, busca archivos característicos del framework (`artisan`, `wp-config.php`, `bin/console`, …) y comprueba si hay un controlador frontal (`index.php`) en los subdirectorios habituales. Un sitio en el que aún no hay nada que detectar (una carpeta vacía) sirve de momento la raíz del proyecto, y Yerd lo vigila, de modo que **clonar un proyecto en una carpeta estacionada hace que se sirva desde el directorio correcto en un segundo o así, sin reiniciar ni refrescar**.

La ruta servida aparece en `yerd sites` (la columna `SERVED`; `/` significa la propia raíz del proyecto).

::: info Los archivos estáticos se sirven directamente
Una petición que se resuelve a un archivo real bajo la raíz servida (una hoja de estilos, una imagen, `favicon.ico`, JS compilado, …) la devuelve el proxy directamente desde el disco, con un `Content-Type` deducido: nunca pasa por PHP. Una petición a un directorio (incluida la raíz del sitio) recurre a `index.html` o `index.htm` de ese directorio cuando no hay un `index.php`, así que un sitio estático simple (sin nada de PHP) funciona sin configuración adicional. Todo lo demás se entrega al controlador frontal del framework (`index.php`). Los archivos de código PHP nunca se sirven como bytes estáticos. Un enlace simbólico puede apuntar a cualquier lugar dentro del directorio del proyecto del sitio, así que el enlace `public/storage -> ../storage/app/public` de Laravel funciona sin configuración adicional; pero un enlace simbólico que sale por completo del directorio del proyecto se rechaza con un `403 Forbidden` explícito que nombra la ruta pedida, en lugar de entregarse a PHP en silencio. En los sitios PHP, una ruta de petición con un segmento que empieza por punto (`.git`, `.env`, `.htpasswd`, …, pero no `.well-known`) recibe un `403 Forbidden` en lugar de un archivo estático, un índice de directorio o el controlador frontal, y también se rechaza un archivo estático cuyo enlace simbólico lleva a un archivo o directorio oculto. Ese enlace simbólico sí puede llevar a un directorio de almacén de un gestor de paquetes situado directamente dentro de `node_modules` (como `.pnpm`). El texto que sigue a un segmento `.php` (`PATH_INFO`) se pasa sin cambios.
:::

::: info Las peticiones a directorios reciben una redirección con barra final
En un sitio en modo **directo** (controlador frontal desactivado, donde los archivos `.php` con nombre se ejecutan por URL), un `GET /sub` que nombra un directorio real responde `301` a `/sub/`, igual que hacen `DirectorySlash` de Apache y `try_files $uri $uri/` de nginx. La forma con barra se resuelve después con normalidad: `sub/index.php` si lo tiene, y si no `sub/index.html`. Esto es lo que hace funcionar una app PHP heredada con varios directorios: sin ello, `/sub` recaía en el `index.php` *raíz*, y una app cuyo script raíz redirige al subdirectorio entraba en un bucle hasta que el navegador se rendía.

Los sitios con controlador frontal no se ven afectados a propósito: en ellos, `/sub` es una ruta del framework, no un directorio. La redirección además se limita a `GET` y `HEAD`, así que un `POST` nunca se redirige.
:::

### Cambiar la ruta servida {#overriding-the-served-path}

Cuando la detección se equivoca, o tienes una estructura poco convencional, fija explícitamente el directorio servido:

```sh
yerd root my-app public      # serve my-app.test from <docroot>/public
yerd root my-app web/app     # a nested directory is fine
yerd root my-app --auto      # forget the override; go back to auto-detection
```

`yerd root <site>` sin ruta también vuelve a la detección automática. La ruta es relativa al directorio del sitio (también vale una ruta absoluta dentro de él); Yerd valida que se resuelva a un directorio **dentro** del proyecto y rechaza cualquier cosa que salga de él. Un valor manual siempre gana y la nueva detección nunca lo sobrescribe.

::: tip En la app de escritorio
La [vista Sitios](./desktop-app#sites) muestra la ruta servida en el inspector del sitio, y su menú **⋯** → **Cambiar raíz web…** la fija directamente; deja el campo vacío para volver a la detección automática.
:::

<ThemedImage light="/images/site-web-root-light.webp" dark="/images/site-web-root-dark.webp" alt="El diálogo Cambiar raíz web con public como raíz web" />

## Reglas de enrutamiento {#routing-rules}

La detección y la raíz web cubren las estructuras habituales, pero hay dos casos que necesitan una regla.

Un **portal heredado con una app anidada** (un sitio PHP antiguo al que le creció una API de Yii o CodeIgniter en un subdirectorio) tiene *dos* controladores frontales, y solo se encuentra automáticamente el de la raíz. Una regla dirige el resto al anidado:

```sh
yerd route add portal /api api/index.php
# portal.test/api/user/login  → api/index.php (POST included)
# portal.test/anything-else   → the root index.php
```

Una **SPA de JavaScript** necesita que los enlaces profundos de la API de historial sirvan el armazón de la app:

```sh
yerd route add dashboard / index.html
# dashboard.test/settings/profile → index.html
```

Una regla solo se aplica cuando la petición no coincidió con ningún archivo real, así que los recursos y los directorios reales siguen ganando. Un sitio cuya raíz web contiene un `index.html` y ningún `index.php` obtiene el comportamiento de SPA automáticamente, sin ninguna regla.

En la app de escritorio, el menú **⋯** del sitio → **Reglas de enrutamiento…** lista las reglas, las añade y las quita, y contiene el interruptor **Enrutar por el controlador frontal**:

<ThemedImage light="/images/site-routing-rules-light.webp" dark="/images/site-routing-rules-dark.webp" alt="El diálogo Reglas de enrutamiento de portal.test, con el interruptor del controlador frontal activado y reglas que envían /api a api/index.php y /reports a reports/index.html" />

Consulta [Reglas de enrutamiento](../reference/cli/routes) para la semántica completa, y ten en cuenta que esto es distinto de una [regla de ruta de proxy inverso](./proxies), que reenvía a un servicio independiente en ejecución en lugar de a un archivo dentro del sitio.

## Encabezados de respuesta {#response-headers}

Un sitio puede enviar encabezados HTTP adicionales en cada respuesta. El caso habitual es CORS entre dos sitios locales, un frontend en `app.test` que llama a un backend en `api.test`:

```sh
yerd header set api Access-Control-Allow-Origin https://app.test
# every api.test response now carries Access-Control-Allow-Origin: https://app.test
```

Un encabezado configurado sustituye a cualquier encabezado del mismo nombre que envíe la app, y se aplica por igual a las respuestas de PHP, los archivos estáticos, las páginas de error propias de Yerd y las redirecciones. Define encabezados desde la tarjeta **Encabezados de respuesta** del inspector del sitio en la app de escritorio (cada fila tiene **Editar** y **Quitar**; **Añadir encabezado** abre un diálogo), o consulta [Encabezados de respuesta](../reference/cli/headers) para la semántica completa.

<ThemedImage light="/images/site-header-dialog-light.webp" dark="/images/site-header-dialog-dark.webp" alt="El diálogo Añadir encabezado de respuesta con el nombre Access-Control-Allow-Credentials y el valor true" />

## Respuestas en streaming (SSE / `wire:stream` de Livewire) {#streaming-responses-sse-livewire-wire-stream}

Las respuestas en streaming pasan tal cual a medida que PHP las vacía: los server-sent events, `response()->stream()`, el `wire:stream` de Livewire y la salida token a token de la IA llegan al navegador de forma incremental. No hay ningún ajuste que activar ni encabezado que enviar: `X-Accel-Buffering: no` es innecesario (Yerd lo consume en lugar de reenviarlo), y una respuesta que no fija `Content-Length` se envía por fragmentos.

Cada stream abierto ocupa un worker de PHP-FPM mientras sigue abierto, así que una página con varios streams de eventos, o unas cuantas pestañas abiertas en una, puede alcanzar el límite de 16 workers por versión y dejar en cola las peticiones siguientes. Súbelo con [`yerd php pool`](./php-versions#pool-size) si trabajas con streaming a menudo.

Si un stream sigue llegando de golpe, el búfer está en la aplicación. Revisa `output_buffering` y cualquier manejador `ob_*` que instale tu framework, y `zlib.output_compression`, que acumula en búfer para comprimir:

```php
while (ob_get_level() > 0) {
    ob_end_flush();
}
flush();
```

## Relacionado {#related}

- [Archivo de proyecto](./project-file) - versiona un `.yerd.toml` para que `yerd init` configure un proyecto tras clonarlo.
- [Versiones de PHP](./php-versions) - fija la versión predeterminada global y asigna una versión a un sitio.
- [Reglas de enrutamiento](../reference/cli/routes) - controladores frontales anidados y enlaces profundos de SPA.
- [Encabezados de respuesta](../reference/cli/headers) - encabezados personalizados en cada respuesta, como CORS.
- [HTTPS y certificados](./https) - la CA local y el indicador `secure`.
- [DNS y dominios .test](./dns) - cómo llegan al demonio las peticiones a `*.test`.
- [Referencia de configuración](../reference/configuration) - dónde se guardan los sitios y el TLD.
