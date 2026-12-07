# Versiones de PHP {#php-versions}

Yerd ejecuta **tantas versiones de PHP como quieras en paralelo** y te deja elegir cuál usa cada sitio. PHP no viene incluido, así que la instalación sigue siendo pequeña. La primera vez que pides una versión, Yerd descarga una compilación de PHP precompilada y enlazada estáticamente que publica el propio Yerd (firmada y con suma de comprobación) y supervisa un pool de PHP-FPM por versión detrás del [proxy inverso](./sites).

## En la app de escritorio {#in-the-desktop-app}

La forma más rápida de gestionar PHP es la página **PHP** (en el grupo **Entorno**) de la [app de escritorio](./desktop-app#php). Es una vista en vivo de cada versión instalada y de los controles para cambiarlas, sin comandos que recordar.

<ThemedImage light="/images/php-light.png" dark="/images/php-dark.png" alt="La página PHP: Valores compartidos y PHP 8.4, 8.3 y 7.4 en la lista, un aviso de actualización para 8.3, y el inspector de PHP 8.4 con su cuadrícula de ajustes, extensiones adicionales, directivas ini e interruptor de Xdebug" />

- La lista empieza con una fila **Valores compartidos** y luego tus versiones instaladas, de la más nueva a la más antigua. Cada versión muestra una etiqueta **Predeterminada** o **Antigua**, su parche y el estado en vivo de su pool FPM (en ejecución, inactivo o con error), **Xdebug activado** cuando su pool carga [Xdebug](./xdebug), y una etiqueta de actualización (p. ej. `↑ 8.4.15`) o una tenue etiqueta **personalizada** cuando tiene su propia configuración. **Instalar otra versión** está al final. En una ventana más estrecha la lista se convierte en una tabla (columnas de parche, FPM, memoria (RSS), Xdebug y actualización) y al elegir una fila sus detalles se abren en un panel lateral.

  <ThemedImage light="/images/php-compact-light.png" dark="/images/php-compact-dark.png" alt="La página PHP con una ventana más estrecha: una tabla con columnas de parche, FPM, memoria, Xdebug y actualización para cada versión" />

- **Buscar actualizaciones** vuelve a buscar actualizaciones de parche. Cuando hay alguna pendiente, un aviso bajo la lista ofrece **Actualizar** (una versión) o **Actualizar todo**: [las actualizaciones solo se notifican](#updates-are-notify-only).
- **Instalar PHP** abre una única lista de versiones instalables: primero las que tienen soporte y luego las [versiones menores antiguas](#legacy-php-versions) (7.4 / 8.0 / 8.1), con las instaladas marcadas. Elegir una versión antigua muestra un aviso de falta de soporte y una casilla **Lo entiendo — instalarla de todos modos** que hay que marcar antes de que se active **Instalar**. Un diálogo de progreso muestra la descarga; puedes cerrarlo y Yerd sigue instalando en segundo plano (la barra lateral muestra la instalación y una notificación avisa cuando termina).

  <ThemedImage light="/images/php-install-light.png" dark="/images/php-install-dark.png" alt="El diálogo Instalar PHP: las versiones con soporte de 8.5 a 8.2 por encima de las antiguas 8.1, 8.0 y 7.4, con la antigua 8.1 elegida y su aviso de falta de soporte y la casilla de confirmación" />

- Al elegir una versión se muestra su inspector: su estado, **Reiniciar pool** (cuando el pool está en ejecución o con error) y un menú `···` con **Hacer predeterminada** (desactivado para la predeterminada y para las versiones antiguas), **Actualizar a …** (cuando está disponible) y **Desinstalar PHP …**.
- La cuadrícula **Ajustes** del inspector sobrescribe los [valores compartidos](#tuning-php-settings) para esa versión (los campos vacíos los heredan; consulta [Configuración por versión](#per-version-configuration)). Las filas cambiadas llevan un punto azul, y **Volver a los comunes** las vacía todas. La cuadrícula también incluye **Workers FPM** (cuántos workers de PHP puede ejecutar esa versión a la vez) y, cuando la compilación incluye FFI, **FFI en peticiones web**. **Guardar cambios**, en una barra fija al pie del inspector, aplica los campos que cambiaste (se conserva lo que se haya fijado mientras tanto desde la CLI) y reinicia solo el pool de esa versión.

  <ThemedImage light="/images/php-version-settings-light.png" dark="/images/php-version-settings-dark.png" alt="El inspector de PHP 8.3 con dos cambios sin guardar: Límite de memoria 1G y Workers FPM 24 marcados con puntos azules, el resto de campos con los valores compartidos heredados, y la barra fija Guardar cambios" />

- Bajo la cuadrícula, **Extensiones adicionales** registra [extensiones personalizadas](#custom-extensions) y **Otras directivas ini** edita directivas libres (p. ej. `apc.shm_size = 128M`); ambas se aplican a medida que añades, editas o quitas. La sección **Xdebug** contiene el interruptor de [Xdebug incluido](./xdebug), sus modos y su disparador de inicio.
- El panel **Valores compartidos** edita los [valores ini predeterminados globales](#tuning-php-settings) aplicados a todas las versiones, además del interruptor de FFI y **Reiniciar todos los pools**. Deja un campo vacío para usar el valor predeterminado de PHP; **Guardar cambios** (fijo al pie) aplica solo los campos que cambiaste y reinicia todos los pools en ejecución.

  <ThemedImage light="/images/php-shared-defaults-light.png" dark="/images/php-shared-defaults-dark.png" alt="El panel Valores compartidos: ajustes de memoria, subida, ejecución y errores aplicados a todas las versiones, el interruptor FFI en peticiones web y Reiniciar todos los pools" />

- Las ediciones sin guardar se marcan en la lista y se conservan al cambiar de versión; cerrar el panel lateral con ediciones sin guardar pide confirmación.

## Desde la línea de comandos {#from-the-command-line}

### Instalar una versión {#installing-a-version}

```sh
yerd install php 8.5
```

Yerd detecta tu plataforma (`linux`/`macos`, `x86_64`/`aarch64`), obtiene el manifiesto firmado `php.json` de Yerd, resuelve la única compilación publicada para tu plataforma y versión menor, descarga los tarballs de CLI y FPM, verifica cada uno con su SHA-256 publicado y luego los coloca en su sitio de forma atómica. El manifiesto es la fuente de verdad de lo que se puede instalar, así que un nuevo parche de PHP está disponible en cuanto la cadena de compilación de Yerd lo publica.

Las instalaciones son **idempotentes**: volver a ejecutarla reemplaza el directorio con una descarga nueva de la compilación actual. Si la versión no está publicada para tu plataforma, la instalación falla limpiamente sin escribir nada. El demonio en marcha detecta una versión nueva automáticamente, sin necesidad de reiniciar.

::: info Una versión siempre es major.minor
Una "versión de PHP" significa un par `major.minor` como `8.5`, nunca un parche completo como `8.3.12`. Yerd instala y sigue el último parche de la versión menor que pides, y las actualizaciones te llevan a un parche más nuevo de esa misma versión menor. La entrada es `8.5` (o `php8.5`); la versión mayor debe estar en `5..=9` y la menor en `0..=99`.
:::

::: info Las descargas están firmadas y verificadas por hash
El manifiesto `php.json` está firmado con una clave minisign dedicada cuya mitad pública va integrada en Yerd; el demonio verifica esa firma antes de confiar en el manifiesto y luego verifica cada tarball descargado con el SHA-256 que indica el manifiesto. Como PHP se ejecuta con tu usuario, esta verificación forma parte del camino crítico de instalación, no solo de las actualizaciones.
:::

### Versiones de PHP antiguas {#legacy-php-versions}

Yerd también sirve tres versiones menores **sin soporte** (**7.4**, **8.0** y **8.1**)
desde un manifiesto `php-legacy.json` aparte y firmado de forma independiente. Usa la misma
clave minisign y la misma verificación SHA-256 por tarball que `php.json`; solo cambia
el listado.

Estas versiones han superado su fin de vida oficial y pueden contener **vulnerabilidades
de seguridad sin parchear**, así que instalar una requiere una aceptación explícita:

```sh
yerd install php 7.4 --legacy
```

Ejecutar `yerd install php 7.4` sin `--legacy` se niega e imprime un
aviso de falta de soporte en lugar de instalar. En la app de escritorio, el diálogo
**Instalar PHP** lista las versiones menores antiguas bajo su propio encabezado; elegir una
muestra un aviso de falta de soporte y una casilla de confirmación obligatoria
("Lo entiendo — instalarla de todos modos") antes de que se active el botón
Instalar.

Una versión antigua tiene restricciones estrictas una vez instalada:

- **No puede ser la predeterminada global.** `yerd use 7.4` se rechaza; la app de escritorio
  desactiva **Hacer predeterminada** para las versiones antiguas.
- **Sin cobertura de código.** `phpcover`, `php7.4cover` / `php8.0cover` / `php8.1cover`
  y `yerd coverage` dan error en lugar de ejecutarse; consulta [Cobertura de código](./code-coverage).
- **Insights solo mide tiempos.** Las peticiones se siguen cronometrando, pero no hay
  consultas, dumps ni arranques en frío; los ajustes de Insights marcan las filas antiguas como **DEMASIADO ANTIGUA:
  SOLO TIEMPOS**; consulta [Insights](./laravel-dumps).
- **Sin compilaciones `.so` de `pcov` ni de `yerd-dump`.** Ninguna de las dos extensiones se compila para PHP
  sin soporte, por eso la cobertura y los datos de la extensión de Insights no funcionan en las versiones antiguas.

Una versión antigua **sí** puede asignarse a un sitio concreto
(`yerd use my-app 7.4`), solo que no como predeterminada global. Consulta
[Versiones por sitio](#per-site-versions).

### Extensiones incluidas {#bundled-extensions}

Las compilaciones de Yerd traen el conjunto de extensiones **bulk**, así que una app Laravel real tiene
lo que necesita desde el primer momento. Entre lo más destacado están **`intl`** (ICU, necesaria para
el helper `Number` de Laravel), **`sodium`**, **`mysqli`**, **`gd`**, **`imagick`**,
**`redis`**, **`opcache`** y **`swoole`**. El acceso a bases de datos lo cubren los
drivers PDO **`pdo_mysql`**, **`pdo_pgsql`** y **`pdo_sqlite`** (así que
`PDO::getAvailableDrivers()` devuelve los tres) junto a las extensiones nativas `mysqli`,
`pgsql` y `sqlite3`. La cobertura la proporciona aparte `pcov`; consulta
[Cobertura de código](./code-coverage).

La lista de referencia para cualquier instalación es `php -m` (mediante el
[shim `php`](#the-global-default)); el conjunto completo de las compilaciones actuales está abajo.
Rara vez cambia entre actualizaciones de parche.

<details>
<summary><b>Lista completa de extensiones incluidas</b> (PHP 8.5; 8.4 es idéntica salvo <code>lexbor</code> y <code>uri</code>)</summary>

Las entradas marcadas *(núcleo)* forman parte de toda compilación estándar de PHP; el resto son los
extras que añade la compilación "bulk" de Yerd. Dos extensiones son **nuevas en PHP 8.5** y no están
en 8.4, como se indica.

| Extensión | Qué hace |
| --- | --- |
| `apcu` | Caché en memoria compartida dentro del proceso (APCu) para guardar datos de usuario entre las peticiones de un pool. |
| `bcmath` | Aritmética decimal de precisión arbitraria para dinero y otros cálculos exactos. |
| `bz2` | Compresión y descompresión de flujos bzip2. |
| `calendar` | Conversiones entre sistemas de calendario (día juliano, gregoriano, judío, francés). |
| `Core` | *(núcleo)* El propio motor de PHP: construcciones del lenguaje y funciones integradas. |
| `ctype` | *(núcleo)* Comprobaciones rápidas de clases de caracteres como `ctype_digit()` y `ctype_alpha()`. |
| `curl` | Transferencias de red mediante libcurl (HTTP/S, FTP y más); el backend predeterminado de Guzzle. |
| `date` | *(núcleo)* Manejo de fechas y horas, incluidos `DateTime` y los datos de zonas horarias. |
| `dba` | Abstracción de bases de datos clave/valor sobre motores de tipo dbm (GDBM y similares). |
| `dom` | *(núcleo)* API DOM basada en árbol para leer y manipular documentos XML y HTML. |
| `event` | Bindings de libevent para bucles de E/S no bloqueantes y dirigidos por eventos. |
| `exif` | Lee los metadatos EXIF (cámara, orientación, GPS) incrustados en archivos de imagen. |
| `ffi` | Foreign Function Interface: llama a bibliotecas C nativas desde PHP, como hace php-vips con libvips. Consulta [FFI y php-vips](#ffi-and-php-vips). |
| `fileinfo` | *(núcleo)* Detecta el tipo MIME de un archivo a partir de su contenido en lugar de su nombre. |
| `filter` | *(núcleo)* Valida y sanea datos con `filter_var()` (correos, URL, enteros, …). |
| `ftp` | Soporte del protocolo FTP en el lado del cliente. |
| `gd` | Creación y manipulación de imágenes: redimensionar, recortar, dibujar y convertir formatos comunes. |
| `gmp` | Aritmética de enteros de precisión arbitraria mediante GNU MP, más rápida que `bcmath` para enteros grandes. |
| `hash` | *(núcleo)* Framework general de hash (`hash()`, HMAC) que cubre muchos algoritmos. |
| `iconv` | *(núcleo)* Conversión de juegos de caracteres entre codificaciones de texto. |
| `imagick` | Bindings de ImageMagick para procesamiento avanzado de imágenes y una amplia gama de formatos. |
| `imap` | Acceso a buzones IMAP, POP3 y NNTP. |
| `intl` | Internacionalización Unicode/ICU: formato de números y fechas, ordenación, transliteración; necesaria para el helper `Number` de Laravel. |
| `json` | *(núcleo)* Codificación y decodificación JSON. |
| `ldap` | Cliente de directorio LDAP (OpenLDAP), con controles de resultados paginados para Active Directory y servidores similares. |
| `lexbor` | **Nueva en PHP 8.5.** El motor HTML5 Lexbor en el que se basa el nuevo parser `\Dom\HTMLDocument`. |
| `libxml` | *(núcleo)* La base compartida de libxml2 sobre la que se construyen las demás extensiones XML. |
| `mbstring` | Funciones de cadenas seguras para multibyte, para UTF-8 y otras codificaciones. |
| `mysqli` | El driver de MySQL/MariaDB mejorado y completo. |
| `mysqlnd` | El backend de driver nativo sobre el que funcionan `mysqli` y el driver MySQL de PDO. |
| `openssl` | TLS, cifrado simétrico/asimétrico, firmas y manejo de certificados X.509. |
| `opentelemetry` | Hooks del motor que permiten a OpenTelemetry instrumentar el código automáticamente para trazas y métricas. |
| `pcntl` | Control de procesos Unix (fork, señales, `waitpid`) para procesos worker de CLI. |
| `pcre` | *(núcleo)* Expresiones regulares compatibles con Perl, es decir, las funciones `preg_*`. |
| `PDO` | *(núcleo)* La capa de abstracción de acceso a bases de datos; los drivers incluidos cubren MySQL, PostgreSQL y SQLite. |
| `pdo_mysql` | Driver PDO para MySQL/MariaDB. |
| `pdo_pgsql` | Driver PDO para PostgreSQL. |
| `pdo_sqlite` | Driver PDO para SQLite. |
| `pgsql` | Biblioteca cliente nativa de PostgreSQL (funciones `pg_*` basadas en libpq). |
| `Phar` | *(núcleo)* Soporte de PHP Archive: empaqueta una aplicación entera en un único archivo distribuible. |
| `posix` | Bindings de llamadas al sistema POSIX (usuarios, grupos, información de procesos) en Unix. |
| `protobuf` | Runtime de Google Protocol Buffers para (de)serialización binaria compacta y rápida. |
| `random` | *(núcleo)* La API moderna de aleatoriedad (motores `Randomizer`, `random_int()`). |
| `readline` | Edición de líneas interactiva e historial para programas de CLI y REPL. |
| `redis` | Cliente para el almacén de datos en memoria Redis / Valkey (phpredis). |
| `Reflection` | *(núcleo)* Introspección en tiempo de ejecución de clases, funciones y atributos. |
| `session` | *(núcleo)* Gestión del estado de sesión en el servidor. |
| `shmop` | Acceso directo de lectura/escritura a segmentos de memoria compartida. |
| `SimpleXML` | *(núcleo)* Acceso sencillo y orientado a objetos a documentos XML. |
| `soap` | Cliente y servidor SOAP para servicios web XML. |
| `sockets` | API de sockets BSD de bajo nivel para construir protocolos de red propios. |
| `sodium` | *(núcleo)* Criptografía moderna con libsodium: cifrado autenticado, firma y hash. |
| `SPL` | *(núcleo)* Standard PHP Library: clases de estructuras de datos, iteradores e interfaces. |
| `sqlite3` | El motor de base de datos SQLite, autocontenido y embebido. |
| `standard` | *(núcleo)* La biblioteca de funciones estándar de PHP (cadenas, arrays, matemáticas, archivos, URL, …). |
| `swoole` | Runtime asíncrono basado en corrutinas y framework de servidor de alto rendimiento. |
| `sysvmsg` | Comunicación entre procesos mediante colas de mensajes de System V. |
| `sysvsem` | Semáforos de System V para coordinar procesos. |
| `sysvshm` | Comunicación entre procesos mediante memoria compartida de System V. |
| `tokenizer` | *(núcleo)* Divide en tokens el código fuente PHP; lo usan linters y herramientas de análisis estático. |
| `uri` | **Nueva en PHP 8.5.** Un parser de URI integrado y conforme a la especificación (RFC 3986 y WHATWG). |
| `xml` | *(núcleo)* Análisis de XML basado en eventos (SAX/Expat). |
| `xmlreader` | *(núcleo)* Lector en streaming de tipo pull para documentos XML grandes. |
| `xmlwriter` | *(núcleo)* Escritor en streaming para generar XML. |
| `xsl` | Transformaciones con hojas de estilo XSLT 1.0 sobre el DOM. |
| `Zend OPcache` | Guarda en caché en memoria compartida el bytecode PHP compilado, para no volver a analizar los scripts en cada petición (una extensión Zend). El JIT funciona junto a `swoole`. |
| `zip` | Lectura y escritura de archivos ZIP. |
| `zlib` | Compresión de flujos gzip / deflate. |

</details>

¿Necesitas algo que no está en este conjunto? Registra el tuyo con
[`yerd php ext`](#custom-extensions).

Las [versiones antiguas](#legacy-php-versions) (7.4 / 8.0 / 8.1) traen un conjunto de extensiones más pequeño
y uniforme, compilado una vez para las tres versiones menores sin soporte, sin `ffi` ni algunas
extensiones que necesitan PHP 8.0+ o un `swoole` más nuevo del que puede ejecutar 7.4.

<details>
<summary><b>Lista de extensiones de la compilación antigua</b> (7.4 / 8.0 / 8.1, idéntica en las tres)</summary>

| Extensión | Qué hace |
| --- | --- |
| `apcu` | Caché en memoria compartida dentro del proceso (APCu) para guardar datos de usuario entre las peticiones de un pool. |
| `bcmath` | Aritmética decimal de precisión arbitraria para dinero y otros cálculos exactos. |
| `bz2` | Compresión y descompresión de flujos bzip2. |
| `calendar` | Conversiones entre sistemas de calendario (día juliano, gregoriano, judío, francés). |
| `ctype` | Comprobaciones rápidas de clases de caracteres como `ctype_digit()` y `ctype_alpha()`. |
| `curl` | Transferencias de red mediante libcurl (HTTP/S, FTP y más); el backend predeterminado de Guzzle. |
| `dba` | Abstracción de bases de datos clave/valor sobre motores de tipo dbm (GDBM y similares). |
| `dom` | API DOM basada en árbol para leer y manipular documentos XML y HTML. |
| `event` | Bindings de libevent para bucles de E/S no bloqueantes y dirigidos por eventos. |
| `exif` | Lee los metadatos EXIF (cámara, orientación, GPS) incrustados en archivos de imagen. |
| `fileinfo` | Detecta el tipo MIME de un archivo a partir de su contenido en lugar de su nombre. |
| `filter` | Valida y sanea datos con `filter_var()` (correos, URL, enteros, …). |
| `ftp` | Soporte del protocolo FTP en el lado del cliente. |
| `gd` | Creación y manipulación de imágenes: redimensionar, recortar, dibujar y convertir formatos comunes. |
| `gmp` | Aritmética de enteros de precisión arbitraria mediante GNU MP, más rápida que `bcmath` para enteros grandes. |
| `iconv` | Conversión de juegos de caracteres entre codificaciones de texto. |
| `imagick` | Bindings de ImageMagick para procesamiento avanzado de imágenes y una amplia gama de formatos. |
| `imap` | Acceso a buzones IMAP, POP3 y NNTP. |
| `intl` | Internacionalización Unicode/ICU: formato de números y fechas, ordenación, transliteración. |
| `ldap` | Cliente de directorio LDAP (OpenLDAP), con controles de resultados paginados para Active Directory y servidores similares. |
| `mbregex` | Expresiones regulares compatibles con multibyte (las funciones `mb_ereg*`). |
| `mbstring` | Funciones de cadenas seguras para multibyte, para UTF-8 y otras codificaciones. |
| `mysqli` | El driver de MySQL/MariaDB mejorado y completo. |
| `mysqlnd` | El backend de driver nativo sobre el que funcionan `mysqli` y el driver MySQL de PDO. |
| `opcache` | Guarda en caché en memoria compartida el bytecode PHP compilado, para no volver a analizar los scripts en cada petición. |
| `openssl` | TLS, cifrado simétrico/asimétrico, firmas y manejo de certificados X.509. |
| `pcntl` | Control de procesos Unix (fork, señales, `waitpid`) para procesos worker de CLI. |
| `pdo` | La capa de abstracción de acceso a bases de datos. |
| `pdo_mysql` | Driver PDO para MySQL/MariaDB. |
| `pdo_pgsql` | Driver PDO para PostgreSQL. |
| `pdo_sqlite` | Driver PDO para SQLite. |
| `pgsql` | Biblioteca cliente nativa de PostgreSQL (funciones `pg_*` basadas en libpq). |
| `phar` | Soporte de PHP Archive: empaqueta una aplicación entera en un único archivo distribuible. |
| `posix` | Bindings de llamadas al sistema POSIX (usuarios, grupos, información de procesos) en Unix. |
| `protobuf` | Runtime de Google Protocol Buffers para (de)serialización binaria compacta y rápida. |
| `readline` | Edición de líneas interactiva e historial para programas de CLI y REPL. |
| `redis` | Cliente para el almacén de datos en memoria Redis / Valkey (phpredis). |
| `session` | Gestión del estado de sesión en el servidor. |
| `shmop` | Acceso directo de lectura/escritura a segmentos de memoria compartida. |
| `simplexml` | Acceso sencillo y orientado a objetos a documentos XML. |
| `soap` | Cliente y servidor SOAP para servicios web XML. |
| `sockets` | API de sockets BSD de bajo nivel para construir protocolos de red propios. |
| `sodium` | Criptografía moderna con libsodium: cifrado autenticado, firma y hash. |
| `sqlite3` | El motor de base de datos SQLite, autocontenido y embebido. |
| `sysvmsg` | Comunicación entre procesos mediante colas de mensajes de System V. |
| `sysvsem` | Semáforos de System V para coordinar procesos. |
| `sysvshm` | Comunicación entre procesos mediante memoria compartida de System V. |
| `tokenizer` | Divide en tokens el código fuente PHP; lo usan linters y herramientas de análisis estático. |
| `xml` | Análisis de XML basado en eventos (SAX/Expat). |
| `xmlreader` | Lector en streaming de tipo pull para documentos XML grandes. |
| `xmlwriter` | Escritor en streaming para generar XML. |
| `xsl` | Transformaciones con hojas de estilo XSLT 1.0 sobre el DOM. |
| `zip` | Lectura y escritura de archivos ZIP. |
| `zlib` | Compresión de flujos gzip / deflate. |

Lo que falta respecto a las compilaciones estables:

- **`opentelemetry`**: requiere PHP 8.0+, lo que rompe directamente la compilación de 7.4.
- **`swoole`**: la compilación fijada de `swoole` necesita un PHP más nuevo que 7.4 y se
  fragmentaría entre las tres versiones menores sin soporte, así que se omite para mantener un único
  conjunto antiguo uniforme.
- **`swoole-hook-mysql`**: depende de `swoole`.
- **`ffi`**: solo la traen las compilaciones estables, por eso el ajuste
  [Permitir FFI en peticiones web](#ffi-and-php-vips) no se aplica a las versiones
  antiguas.
- **`pcov` y `yerd-dump`**: los `.so` externos complementarios de
  [`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext) no se
  compilan para PHP sin soporte, por eso la [cobertura](./code-coverage) y las consultas y
  dumps de [Insights](./laravel-dumps) no funcionan en las versiones antiguas.

</details>

### Extensiones personalizadas {#custom-extensions}

Cuando necesitas una extensión que las compilaciones de Yerd no incluyen (un módulo PECL como `scrypt`,
o tu propio `.so` compilado), regístrala con `yerd php ext`. Yerd la carga en
**ambos** entornos, el web (FPM) y la CLI de esa versión, así que `extension_loaded()`
devuelve `true` en una ruta `.test` y `php -m` la lista (antes ambos podían diferir).
Composer y el instalador de Laravel se ejecutan con el mismo ini de CLI por versión, así que
la comprobación de plataforma de Composer también ve la extensión.

```sh
yerd php ext add 8.5 /opt/homebrew/lib/php/pecl/20250925/scrypt.so
yerd php ext list
yerd php ext remove 8.5 scrypt
```

En la app de escritorio, **Añadir extensión** en el inspector de una versión hace lo mismo: elige el `.so`, ponle un nombre si quieres y activa **Cargar como extensión Zend** para las extensiones Zend.

<ThemedImage light="/images/php-add-extension-light.png" dark="/images/php-add-extension-dark.png" alt="El diálogo para añadir una extensión a PHP 8.4, con una ruta swoole.so elegida, el nombre swoole y el interruptor de extensión Zend desactivado" />

- **Las extensiones están ligadas a una versión de PHP.** Un `.so` nativo se compila para una
  versión *menor* de PHP, así que lo registras bajo la versión para la que se compiló (`8.5` arriba);
  solo se carga para esa versión.
- **Cada alta se prueba cargándola.** Antes de guardar, Yerd carga de verdad el `.so` en
  el PHP de esa versión y lo rechaza si no puede cargarse: una compilación de otra versión, una
  dependencia que falta o una extensión Zend registrada sin `--zend` fallan con un
  mensaje claro en lugar de romper tus pools en silencio.
- **Las extensiones Zend** (del estilo de opcache) usan `--zend`:
  `yerd php ext add 8.5 /path/ioncube_loader.so --zend`.
- **Xdebug viene integrado.** No registres tu propio `xdebug.so`: activa el
  incluido con `yerd xdebug on` (consulta [Depuración con Xdebug](./xdebug)).
  Yerd se niega a cargar Xdebug dos veces para la misma versión.
- **Nombres.** El identificador para quitarla es por defecto el nombre del archivo `.so` (`scrypt` arriba);
  cámbialo con `--name`.
- **Los archivos que faltan** se gestionan sin problemas: si un `.so` registrado desaparece más tarde
  (p. ej. Homebrew cambia su directorio PECL al actualizarse), Yerd lo omite con un aviso
  en lugar de no poder iniciar el pool, y `yerd php ext list` lo marca como
  `(missing!)`.
- **¿Ahora viene incluida?** Si registraste tu propia compilación de una extensión que Yerd ya
  incluye (como `ldap` o `ffi`), quítala con `yerd php ext remove`. Cargarla
  dos veces hace que PHP avise con `Module "ldap" is already loaded`.

Añadir o quitar una extensión reinicia el pool FPM en ejecución de esa versión para
aplicarlo. En la app de escritorio, el mismo registro está en la tarjeta **Extensiones adicionales**
del inspector de una versión en la página **PHP**: elige la versión en la lista y luego
**Añadir extensión** y **Elegir** para buscar un `.so`. Una extensión cuyo archivo ha
desaparecido se marca, y su menú `⋯` puede crear una directiva ini correspondiente. Las extensiones
registradas se guardan por versión en el archivo de configuración; consulta la
[Referencia de configuración](../reference/configuration#php).

### Cómo se guardan las versiones {#how-versions-are-stored}

Cada instalación queda en el directorio de datos del usuario:

```text
{data}/php/php-8.5/bin/php          # the CLI interpreter
{data}/php/php-8.5/sbin/php-fpm     # the FastCGI process manager
{data}/php/php-8.5/.yerd-version    # the exact patch installed, e.g. "8.5.6"
{data}/bin/php                      # the default-version CLI shim
{data}/bin/php8.5                   # a per-version CLI shim
```

El directorio lleva el nombre de la versión **major.minor** (`php-8.5`); `.yerd-version` registra el parche exacto (`8.5.6`). Las comprobaciones de actualizaciones leen ese marcador para decidir si existe un parche más nuevo. Al arrancar, el demonio descubre las versiones instaladas recorriendo este directorio y buscando cada `sbin/php-fpm`.

### La predeterminada global {#the-global-default}

Yerd tiene una versión **predeterminada global**, que usa el shim `php` en `{data}/bin/php` y que sirve de respaldo para cualquier sitio que no haya fijado la suya. Se fija con un argumento:

```sh
yerd install php 8.5
yerd use 8.5
```

Una configuración nueva usa por defecto **PHP 8.3**, pero normalmente fijarás la tuya justo después de instalar.

::: warning Las versiones antiguas no pueden ser la predeterminada
Una [versión antigua](#legacy-php-versions) (7.4 / 8.0 / 8.1) no puede ser la
predeterminada global: `yerd use 7.4` se rechaza en el cliente, y la app de escritorio
desactiva **Hacer predeterminada** para las versiones antiguas. Aun así, puede fijarse para un
sitio concreto.
:::

::: tip Añade el directorio de shims a tu PATH
Pon `{data}/bin` (Yerd imprime la ruta exacta) en tu `PATH` para que un `php` a secas coincida con la versión que ejecutan tus sitios. El shim `php` resuelve la predeterminada actual en tiempo de ejecución, así que `yerd use` surte efecto al instante sin nada que volver a apuntar.
:::

Junto al shim `php` predeterminado, Yerd mantiene un shim `php<version>` para cada versión instalada (`php8.4`, `php8.3`, ...) para que puedas llegar a una versión concreta directamente, además de los shims `phpcover` / `php<version>cover`, que ejecutan PHP con el driver de cobertura pcov activado. Consulta [Cobertura de código](./code-coverage). Cada shim ejecuta el PHP correcto con el ini de esa versión y las [extensiones personalizadas](#custom-extensions) que hayas registrado.

### Versiones por sitio {#per-site-versions}

Cualquier sitio puede fijar su propia versión. Pasa a `yerd use` dos argumentos, un nombre de sitio y una versión:

```sh
yerd use my-app 8.3
```

Ahora `my-app.test` se ejecuta con 8.3 mientras los demás sitios siguen la predeterminada global.

| Ajuste del sitio | Versión efectiva |
|---|---|
| Fijada (`yerd use <site> 8.3`) | `8.3` |
| Sin fijar | la predeterminada global |

Quitar una versión fijada devuelve el sitio a la predeterminada global que haya en ese momento.

Comprueba a qué resuelve cada sitio con `yerd sites`, que lista todos los sitios con su tipo, versión de PHP, estado de HTTPS y raíz de documentos. Consulta [Sitios](./sites) para estacionar y enlazar.

::: warning Fija una versión que tengas instalada
Fijar un sitio (o la predeterminada) a una versión no instalada significa que no hay binario FPM que iniciar cuando llega una petición. Instálala primero (`yerd install php 8.3`) y luego fíjala. `yerd doctor` señala un pool que no puede arrancar.
:::

### CLI consciente del sitio: `yerd exec` y `yerd which` {#site-aware-cli-yerd-exec-and-yerd-which}

La versión de un sitio determina cómo se **sirve**, pero los shims `php` y `composer` a secas siempre usan la **predeterminada global**. Así que dentro de un sitio con 8.3 mientras tu predeterminada es 8.5, `php artisan` y `composer install` se ejecutan con 8.5, una versión distinta de la de las peticiones web del propio sitio.

`yerd exec` cierra esa brecha. Ejecuta una herramienta con la versión del sitio que contiene tu directorio actual:

```sh
cd ~/Sites/my-app     # served on 8.3
yerd exec php -v      # PHP 8.3.x
yerd exec php artisan migrate
yerd exec composer install
```

Todo lo que va después de la herramienta se reenvía tal cual, así que no hace falta el separador `--`; eso también significa que las opciones propias de yerd (`--site`, `--json`) deben ir **antes** de la herramienta:

```sh
yerd exec --site my-app php -v      # from anywhere
yerd exec composer show --json      # --json here belongs to Composer
```

`yerd which php` imprime la ruta absoluta del binario que usaría `yerd exec`, resuelto de forma idéntica:

```sh
$ cd ~/Sites/my-app && yerd which php
/Users/you/Library/Application Support/io.yerd.Yerd/php/php-8.3/bin/php

$ yerd --json which php
{"path":"…/php-8.3/bin/php","version":"8.3","site":"my-app","source":"site"}
```

`source` es `site` cuando la versión viene de un sitio y `default` en otro caso (y entonces `site` es `null`), para que los scripts puedan distinguirlos.

Cómo se resuelve:

| Dónde lo ejecutas | Qué PHP |
|---|---|
| Dentro de un sitio registrado | la versión guardada de ese sitio |
| Fuera de todos los sitios | la predeterminada global |
| Con `--site <name>` | la versión guardada de ese sitio, desde cualquier lugar |

::: warning La versión de un sitio enlazado no sigue a la predeterminada
Todo sitio registrado se resuelve a una versión concreta, así que `source` es `site` incluso en uno contra el que nunca ejecutaste `yerd use <site> <version>`: no existe un estado "sin fijar" que informar.

Los dos tipos de sitio obtienen esa versión de forma distinta, lo que importa cuando cambias la predeterminada global:

- Los sitios **enlazados** toman una **instantánea** de la predeterminada al enlazarlos. Cambiar la predeterminada más tarde no los mueve.
- Los sitios **estacionados** siguen la predeterminada actual, salvo que hayas fijado uno explícitamente.

```sh
yerd link my-app      # default is 8.4 → my-app stores 8.4
yerd use 8.5          # global default moves to 8.5
php -v                # 8.5 - the bare shim follows the default
yerd exec php -v      # 8.4 - my-app is still *served* on 8.4
```

`yerd exec` acierta aquí: coincide con cómo se ejecuta realmente el sitio. Pero a propósito no equivale a "hereda la predeterminada". Para mover también un sitio enlazado, fíjalo explícitamente con `yerd use my-app 8.5`. `yerd sites` muestra a qué resuelve cada sitio en ese momento.
:::

Dos reglas de fallo deliberadas:

- **Una versión guardada pero no instalada es un error**, no un respaldo silencioso: ejecutarse con un PHP predeterminado que no tiene nada que ver, sin indicar por qué, es peor que detenerse. Instálala (`yerd install php 8.3`) y vuelve a intentarlo.
- **`--site` nunca recurre a la predeterminada.** Nombraste un sitio, así que un nombre desconocido (o un demonio que no está en marcha para resolverlo) es un error y no un cambio silencioso a la predeterminada. Sin `--site`, un demonio inaccesible solo significa "no estás dentro de un sitio", y se usa la predeterminada global, con un aviso en stderr, ya que dentro de un sitio eso ejecutaría en silencio la versión equivocada.

`yerd exec composer` ejecuta el mismo phar incluido que el shim `composer`, solo que con el PHP del sitio (y el ini de CLI de esa versión).

::: tip Los shims no cambian
`php`, `php<version>` y `composer` se comportan exactamente igual que antes: `php` sigue significando la predeterminada global en todas partes. `yerd exec` es un añadido, no un cambio en lo que hacen tus comandos existentes.
:::

Como todo lo que va después de la herramienta se reenvía, `-h`/`--help` también llegan a la herramienta: `yerd exec composer --help` imprime la ayuda de Composer. Usa `yerd help exec` para la del propio comando. Consulta la [referencia de Exec y Which](../reference/cli/exec) para todas las opciones y códigos de salida.

### Listar versiones {#listing-versions}

```sh
yerd list php
```

Muestra todas las versiones instaladas, marca la predeterminada y señala las que tienen un parche más nuevo disponible. Por defecto, los indicadores de actualización vienen de la **caché del demonio**, así que no se hace ninguna llamada de red y el comando es instantáneo.

| Comando | Qué obtienes |
|---|---|
| `yerd list php` | Versiones instaladas, predeterminada, indicadores de actualización en caché (sin red) |
| `yerd list php --check` | Lo mismo, pero consulta ahora la distribución para refrescar los indicadores de actualización |
| `yerd list php --available` | Versiones instalables desde la distribución, marcando las instaladas |

`--available` tiene prioridad sobre `--check`. Añade `--json` (una opción global) para una salida legible por máquina.

### Las actualizaciones solo se notifican {#updates-are-notify-only}

Yerd busca **parches** más nuevos de las versiones menores que tienes y te avisa, pero nunca instala por su cuenta. El demonio consulta periódicamente la distribución, compara el último parche de cada versión menor instalada con su marcador `.yerd-version` y, ante un parche más nuevo, registra:

```text
a newer PHP patch is available (run `yerd update php`)
```

Lo anota en la caché que lee `yerd list php`. La consulta tolera fallos: un fallo de red o de plataforma se registra discretamente y tu estado en caché no se toca.

Actualiza cuando tú quieras:

```sh
yerd update php 8.5     # update just 8.5 to its latest patch
yerd update php         # update every installed version
```

Una actualización es el mismo flujo de instalación atómico: pasa de `8.5.4` → `8.5.6` y nunca salta a otra versión menor. Para cambiar de versión menor, ejecuta explícitamente `yerd install php 8.6` y `yerd use 8.6`.

::: tip Nada se actualiza a tus espaldas
Las actualizaciones solo se notifican, sin excepción. La única llamada de red automática es la ligera comprobación de actualizaciones, que no descarga nada más que un listado. Yerd solo descarga o sustituye una versión de PHP cuando ejecutas `yerd update php`.
:::

### Ajustar la configuración de PHP {#tuning-php-settings}

Yerd mantiene un pequeño conjunto de **valores ini de PHP predeterminados globales** que se aplican al pool FPM de *todas*
las versiones instaladas. Fíjalos y quítalos con `set` / `unset`:

```sh
yerd set php memory_limit 512M
yerd set php upload_max_filesize 64M
yerd unset php memory_limit          # reset to PHP's built-in default
```

Solo se aceptan las directivas de una lista permitida (p. ej. `memory_limit`,
`max_execution_time`, `upload_max_filesize`, `post_max_size`, `display_errors`,
`error_reporting`), y el valor se valida en el cliente antes de enviarse, así que una
errata da un error limpio en lugar de un pool roto. `yerd list php` muestra los valores
configurados en un bloque `settings:`. Consulta la [referencia de la CLI
de PHP](../reference/cli/php#global-php-ini-settings) para la lista completa y la
[Referencia de configuración](../reference/configuration#php) para ver cómo se guardan
y se vuelcan en la configuración de FPM.

#### FFI y php-vips {#ffi-and-php-vips}

Las compilaciones estables (8.2+) incluyen la extensión `ffi`, así que funcionan las bibliotecas FFI como
[php-vips](https://github.com/libvips/php-vips). El valor predeterminado de PHP
`ffi.enable=preload` ya permite FFI desde la CLI (artisan, workers de colas,
pruebas), pero php-vips no admite la precarga, así que las peticiones web fallan hasta que
activas **Permitir FFI en peticiones web**:

```sh
yerd set php ffi.enable on               # every version whose build has FFI
yerd set php ffi.enable on --only 8.5    # just one version
yerd unset php ffi.enable                # back to PHP's preload default
```

Está desactivado por defecto. Al activarlo, Yerd escribe `php_admin_value[ffi.enable] = true`
en los pools FPM de las versiones 8.2+ que incluyen FFI, y nunca en los pools
[antiguos](#legacy-php-versions). Activarlo permite que el código del sitio llame a bibliotecas C
nativas, así que déjalo desactivado salvo que lo necesites. El mismo interruptor está en la página
**PHP** de la app de escritorio, y los agentes pueden activarlo globalmente mediante la
herramienta MCP `set_php_setting`.

Las bibliotecas nativas no vienen incluidas. Instala libvips tú mismo: `brew install vips`
en macOS, `libvips42` (o `libvips42t64`) en Debian/Ubuntu, `vips` en Fedora
o `libvips` en Arch. La app de escritorio muestra una pista cuando FFI está activado pero no
se encuentra libvips.

### Configuración por versión {#per-version-configuration}

Cualquier ajuste también puede fijarse para una **sola** versión instalada con la
opción `--only`: la sobrescritura tiene prioridad sobre la predeterminada global solo para esa versión,
y se aplica tanto a su pool FPM como a su CLI:

```sh
yerd set php memory_limit 1G --only 8.3   # only PHP 8.3 gets 1G
yerd unset php memory_limit --only 8.3    # 8.3 inherits the global value again
```

Más allá de la lista permitida, `yerd php ini` fija **directivas ini libres** por
versión, normalmente los ajustes de una extensión personalizada. Cargar y
configurar una son dos comandos:

```sh
yerd php ext add 8.3 /opt/php/pecl/mongodb.so   # load the extension
yerd php ini set 8.3 mongodb.debug stderr       # configure it
```

Para Xdebug, usa en su lugar el interruptor integrado: `yerd xdebug on 8.3` lo descarga y
lo carga con valores razonables, y `yerd php ini` solo hace falta para sobrescribirlos
(consulta [Depuración con Xdebug](./xdebug#changing-the-port-and-other-settings)).

Los nombres y valores de las directivas se comprueban en su forma para que nunca puedan corromper la
configuración generada, pero Yerd no cuestiona su significado: una directiva que PHP
no reconoce simplemente la ignora PHP. Un cambio por versión reinicia solo
el pool de esa versión, y la configuración por versión sobrevive a desinstalar y
reinstalar la versión.

#### Tamaño del pool {#pool-size}

`yerd php pool` fija cuántos workers de PHP puede ejecutar una versión a la vez: el
`pm.max_children` de FPM, aplicado solo al pool web de esa versión:

```sh
yerd php pool set 8.4 max_children 32   # raise the ceiling for PHP 8.4
yerd php pool unset 8.4 max_children    # back to the default of 16
```

El valor predeterminado es 16 y el rango va de 1 a 1024. Yerd ejecuta los pools bajo demanda, así que
los workers arrancan a medida que llegan peticiones en lugar de mantenerse abiertos: un límite más alto
no cuesta nada mientras el pool está inactivo. Súbelo cuando las peticiones empiecen a hacer cola
detrás de trabajos largos: workers de colas, ejecuciones de pruebas en paralelo o muchas pestañas
abiertas contra el mismo sitio. Ten en cuenta que los nombres `pm.*` son ajustes del pool y no
directivas ini, así que `yerd php ini` los rechaza y te remite aquí.

En la app de escritorio, lo mismo está en el inspector de una versión en la página PHP: elige
una versión de la lista para ver su cuadrícula **Ajustes** (los campos vacíos heredan los
valores compartidos, y **Workers FPM** es el tamaño del pool), sus **Extensiones adicionales**
y sus **Otras directivas ini**. Una versión que sigue teniendo extensiones
registradas después de desinstalarla permanece en la lista, para que esos registros puedan
quitarse. Consulta la
[referencia de la CLI de PHP](../reference/cli/php#custom-ini-directives) para las reglas
y la lista de directivas que Yerd gestiona en otro lugar.

### Resumen de comandos {#command-summary}

| Comando | Qué hace |
|---|---|
| `yerd install php <version>` | Descarga e instala el último parche de una versión menor. |
| `yerd use <version>` | Fija la versión predeterminada global (y el shim `php`). |
| `yerd use <site> <version>` | Fija un sitio a una versión. |
| `yerd exec [--site <name>] <php\|composer> [args…]` | Ejecuta una herramienta con la versión propia del sitio en lugar de la predeterminada global. |
| `yerd which [--site <name>] php` | Imprime el binario de PHP que usaría `yerd exec`. |
| `yerd list php [--check]` | Lista las versiones instaladas; `--check` refresca los indicadores de actualización. |
| `yerd list php --available` | Lista las versiones instalables desde la distribución. |
| `yerd update php [<version>]` | Actualiza una versión (o todas) al último parche. |
| `yerd uninstall php <version>` | Elimina los archivos de una versión (se bloquea si un sitio la usa). |
| `yerd restart php [<version>]` | Reinicia uno (o todos) los pools FPM en ejecución. |
| `yerd set php <setting> <value> [--only <version>]` | Fija un valor ini de PHP predeterminado global, o una sobrescritura por versión con `--only`. |
| `yerd unset php <setting> [--only <version>]` | Devuelve un ajuste global al valor integrado de PHP. Con `--only`, quita la sobrescritura de una versión para que vuelva a aplicarse el valor global. |
| `yerd php ini set <version> <name> <value>` | Fija una directiva ini libre (p. ej. `apc.shm_size`) para una versión. |
| `yerd php ini unset <version> <name>` | Quita una directiva ini libre. |
| `yerd php ini list` | Muestra las sobrescrituras por versión, las directivas y los tamaños de pool. |
| `yerd php pool set <version> max_children <n>` | Fija cuántos workers de PHP puede ejecutar esa versión a la vez (1-1024, por defecto 16). |
| `yerd php pool unset <version> max_children` | Devuelve el límite de workers al valor predeterminado. |
| `yerd php pool list` | Muestra las sobrescrituras por versión, las directivas y los tamaños de pool. |
| `yerd php ext add <version> <path> [--zend] [--name <name>]` | Registra una extensión personalizada (probada al cargar) para una versión. |
| `yerd php ext remove <version> <name>` | Quita una extensión registrada. |
| `yerd php ext list` | Lista las extensiones personalizadas registradas, agrupadas por versión. |
| `yerd xdebug on [<version>] [--mode …] [--trigger\|--always]` | Activa el [Xdebug incluido](./xdebug) para una versión (el PHP predeterminado si se omite). |
| `yerd xdebug off [<version>]` | Lo vuelve a desactivar. |
| `yerd xdebug status` | Muestra el estado de Xdebug de cada versión instalada. |

Añade `--json` a cualquier comando para una salida legible por máquina.

## Relacionado {#related}

- [Sitios](./sites) - estacionar, enlazar y cómo llega una petición a un pool FPM.
- [HTTPS y certificados](./https) - HTTPS de confianza por sitio.
- [Diagnóstico](./diagnostics) - `yerd status` y `yerd doctor` para cuando un pool no arranca.
- [Referencia de la CLI](../reference/cli/) - todos los comandos y opciones.
- [Referencia de configuración](../reference/configuration) - dónde se guardan en disco la predeterminada y las versiones fijadas por sitio.
- [Crate yerd-php](/developer/crates/yerd-php) - el supervisor, la resolución de versiones y los detalles internos de las descargas.
