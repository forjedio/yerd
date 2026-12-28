# Servicios y bases de datos {#services-databases}

Yerd instala y supervisa motores locales de **bases de datos, caché, búsqueda y almacenamiento S3** como procesos nativos
por usuario, como hace [DBngin](https://dbngin.com), pero integrados en
el mismo [demonio `yerdd`](./daemon) que ya ejecuta tus sitios, PHP, HTTPS y
DNS. Sin Docker, sin contenedores, sin VM. Un solo `yerd status` muestra todo el
stack.

Los nueve motores:

| Servicio | `id` | Tipo | Puerto predeterminado |
|---|---|---|---|
| Redis (Valkey) | `redis` | Caché / clave-valor | 6379 |
| MySQL | `mysql` | Base de datos SQL | 3306 |
| MariaDB | `mariadb` | Base de datos SQL | 3306 |
| PostgreSQL | `postgres` | Base de datos SQL | 5432 |
| MongoDB | `mongodb` | Base de datos de documentos | 27017 |
| ClickHouse | `clickhouse` | Base de datos analítica (orientada a columnas) | 8123 (HTTP), 9000 (nativo) |
| Meilisearch | `meilisearch` | Índice de búsqueda | 7700 |
| Elasticsearch | `elasticsearch` | Motor de búsqueda | 9200 |
| S3 (versitygw) | `versitygw` | Almacenamiento de objetos compatible con S3 | 7070 |

::: info Redis lo sirve Valkey
El hueco de `redis` lo ocupa **Valkey**, el fork con licencia BSD, porque las versiones recientes
de Redis ya no se pueden redistribuir sin problemas. Es compatible a nivel de protocolo, así que
tus clientes de Redis funcionan sin cambios. Yerd lo muestra como `Redis (Valkey)`.
:::

::: tip Disponibilidad de los motores
Los nueve motores están implementados de principio a fin. Que un motor o versión concretos
se instalen depende de si hay una compilación precompilada publicada para tu plataforma en la
distribución alojada de Yerd (o, para MongoDB, en las
[propias descargas de MongoDB](#mongodb), para ClickHouse, en las
[versiones de ClickHouse en GitHub](#clickhouse), y para Elasticsearch, en las
[propias descargas de Elastic](#elasticsearch)): ejecuta `yerd service available` para ver qué
puedes instalar ahora mismo. MySQL/MariaDB comparten el puerto 3306, así que solo uno puede
estar activado en él a la vez.
:::

## Cómo funciona {#how-it-works}

El soporte de servicios sigue el mismo modelo que las [versiones de PHP](./php-versions):

- **Procesos nativos, no Docker.** Los binarios precompilados se descargan bajo demanda
  desde la distribución alojada propia de Yerd y se ejecutan como tu usuario en loopback.
  MongoDB, ClickHouse y Elasticsearch son las excepciones: Yerd descarga sus compilaciones
  oficiales directamente de MongoDB (consulta [MongoDB](#mongodb)), de las versiones de
  ClickHouse en GitHub (consulta [ClickHouse](#clickhouse)) y de Elastic
  (consulta [Elasticsearch](#elasticsearch)).
- **Supervisados.** `yerdd` ejecuta un proceso por cada servicio activado, lo reinicia si
  falla con espera progresiva e informa de su estado: la misma base de supervisión que usan los pools
  de PHP ([`yerd-supervise`](/developer/crates/yerd-supervise)).
- **Sin root.** Todo se ejecuta como tu usuario sin elevación. Consulta el
  [modelo de privilegios](./elevation).
- **Enfoque de desarrollo local.** Los motores solo escuchan en loopback, y los motores de base de datos y
  de caché aceptan conexiones sin contraseña de tu usuario. El almacenamiento S3 es
  la excepción: S3 exige peticiones firmadas, así que usa
  [claves de acceso generadas](#access-keys). Esto es cómodo para el desarrollo
  local y no está pensado para exponerse a una red.

## En la app de escritorio {#in-the-desktop-app}

La [app de escritorio](./desktop-app) muestra todos los motores en su página **Servicios**
de la barra lateral.

<ThemedImage light="/images/services-light.webp" dark="/images/services-dark.webp" alt="La página Servicios de la app de escritorio de Yerd" />

**Añadir servicio** abre un diálogo
de un solo paso: elige un recuadro (los motores instalados dicen *Añadido*), luego la versión (solo se ofrece
el parche más reciente de cada rama) o, para Reverb, el sitio Laravel, el puerto (se rellena el siguiente libre) y si
arranca con Yerd. El demonio arranca automáticamente todos los motores configurados para iniciarse con Yerd,
así que lo que instalas sigue en ejecución tras reiniciar.

<ThemedImage light="/images/services-add-light.webp" dark="/images/services-add-dark.webp" alt="El diálogo Añadir un servicio con MariaDB elegido, su versión, el siguiente puerto libre e Iniciar con Yerd" />

La lista agrupa los servicios en **Bases de datos**, **Caché y búsqueda**, **Almacenamiento**
y **Por sitio**, y cada fila muestra su versión, estado, puerto y (para un motor SQL
en ejecución) cuántas bases de datos contiene, o (para el almacenamiento S3 en ejecución) cuántos
buckets. Al seleccionar uno se abre su inspector:

- **Registros** abre una vista en vivo del registro del servicio (las últimas 500 líneas, actualizadas
  cada dos segundos, con Copiar). **Iniciar**, **Reiniciar** y **Detener** aparecen cuando
  corresponden.

  <ThemedImage light="/images/services-logs-light.webp" dark="/images/services-logs-dark.webp" alt="El diálogo de registros de MySQL, una vista en vivo del registro del servicio con una línea de error en rojo" />

- El menú `···` contiene **Desinstalar** para un motor, con una opción *Eliminar también los
  datos guardados* (sin ella, tus datos se quedan en disco para una reinstalación), o
  **Eliminar esta instancia** para un Reverb por sitio.
- La franja de datos muestra la **Dirección** con **Editar puerto** (se aplica en el siguiente
  arranque; para ClickHouse el diálogo también incluye el puerto nativo), la **Versión** con **Cambiar** o, para Reverb, el **Sitio** con
  **Abrir**, y el interruptor **Iniciar con Yerd**. **Cambiar** instala la
  versión elegida, reinicia el motor con ella y elimina los binarios antiguos. Los parches
  superados no aparecen en la lista. Preselecciona la versión más nueva por encima de la que
  ejecutas, y no ofrece versiones anteriores de MySQL, MariaDB ni PostgreSQL, porque un motor
  más antiguo no puede leer los datos que escribió uno más nuevo. MySQL, MariaDB y Redis conservan sus datos con
  el cambio, igual que PostgreSQL dentro de una misma versión mayor. Una nueva versión mayor de PostgreSQL arranca
  con un clúster vacío: las bases de datos de la versión mayor anterior se quedan en disco (cada versión mayor tiene
  su propio directorio de datos) y vuelven si regresas a esa versión mayor.
  MongoDB funciona igual por rama de versiones (`8.0`, `8.2`, ...): cada rama
  tiene su propio directorio de datos (vacío la primera vez que usas esa rama), y los
  datos de la rama anterior vuelven si regresas a ella, así que **Cambiar** puede pasar MongoDB a una
  rama de versiones anterior. ClickHouse hace lo mismo por rama de versiones (`26.3`,
  `26.8`, ...). Los índices de Meilisearch no se trasladan; reconstrúyelos con
  Laravel Scout.

  <ThemedImage light="/images/services-change-version-light.webp" dark="/images/services-change-version-dark.webp" alt="El diálogo Cambiar la versión de MySQL, con una versión más nueva preseleccionada" />

- Cuando se publica un parche más reciente de la versión que ejecutas, la fila
  muestra una etiqueta **Actualizar** junto a la versión, la fila **Servicios**
  de la barra lateral cuenta los motores que lo tienen, y el inspector muestra
  sobre la franja de datos un aviso con la nueva versión y un botón
  **Actualizar**. Lleva el motor a ese parche igual que
  [`yerd service update`](#updating-a-service), conservando sus datos.

- **Bases de datos** (motores SQL): **Nueva base**, **Importar**, un filtro y **Ocultar copias
  de prueba**, que agrupa las copias de pruebas paralelas de Laravel (`app_test_1`, …)
  bajo la base de datos de la que proceden. El menú `···` de cada fila ofrece **Copia de seguridad en
  archivo…**, **Restaurar desde archivo…**, **Instantáneas…**, **Usar para conectar**,
  **Abrir en Adminer** (cuando [Adminer](./tooling#adminer) está instalado: abre la
  base de datos en tu navegador con la sesión ya iniciada) y
  **Eliminar base de datos**; la eliminación y la restauración se confirman en la propia fila.
  Restaurar guarda una instantánea del estado actual de la base de datos y después la
  elimina y la vuelve a crear antes de reproducir el archivo.
  **Importar** elige un archivo `.sql` o `.sql.gz` y pregunta en qué base de datos cargarlo,
  y la crea si no existe. **Instantáneas…** (con el número de instantáneas de la base de
  datos) abre un diálogo para crear una
  instantánea (con nombre opcional), restaurar o eliminar una y fijar cuántas instantáneas
  sin nombre se conservan. Las importaciones y las instantáneas muestran su progreso con un
  botón **Cancelar**, y las demás acciones de base de datos esperan a que terminen.
  ClickHouse no tiene botón **Importar** ni opción **Abrir en Adminer**, sus copias de
  seguridad son archivos `.zip`, y su base de datos `default` no se puede eliminar ni
  sobrescribir con una restauración (consulta [ClickHouse](#clickhouse-databases)).

  <ThemedImage light="/images/manage-databases-light.webp" dark="/images/manage-databases-dark.webp" alt="La tarjeta Bases de datos de MySQL con el menú de una base de datos abierto: Copia de seguridad en archivo, Restaurar desde archivo, Instantáneas…, Usar para conectar, Abrir en Adminer y Eliminar base de datos" />

  <ThemedImage light="/images/database-snapshots-light.webp" dark="/images/database-snapshots-dark.webp" alt="El diálogo Instantáneas de crm: un campo de nombre con Crear instantánea, una lista de instantáneas con y sin nombre con su fecha, su tamaño y botones para restaurar y eliminar, y el número de instantáneas sin nombre que se conservan" />

- **Conectar una app Laravel**: el bloque `.env` listo para usar del motor, con un
  selector de base de datos que rellena `DB_DATABASE` en los motores SQL, y **Copiar para
  .env**. MongoDB muestra un bloque fijo (consulta [MongoDB](#mongodb)), y ClickHouse un
  bloque genérico `CLICKHOUSE_*` (consulta [ClickHouse](#clickhouse-laravel)). Una instancia de Reverb muestra sus mitades de servidor y de navegador (Echo) una
  junto a otra.

  <ThemedImage light="/images/services-reverb-light.webp" dark="/images/services-reverb-dark.webp" alt="Una instancia de Reverb por sitio en el inspector de Servicios, con sus bloques .env de servidor y de navegador uno junto a otro" />

- **Sobrescrituras de configuración**: tus propias directivas de configuración del motor (solo motores
  con archivo de configuración; consulta [más abajo](#service-configuration-overrides)). Se aplican en el siguiente
  reinicio.
- **Buckets** y **Credenciales** (solo almacenamiento S3; consulta
  [Almacenamiento S3 (versitygw)](#s3-storage-versitygw)).

En una ventana estrecha, la lista se convierte en una tabla (versión, puerto, estado, detalles)
y el inspector aparece como un panel lateral al hacer clic en una fila.

<ThemedImage light="/images/services-compact-light.webp" dark="/images/services-compact-dark.webp" alt="La página Servicios en una ventana estrecha, que lista los servicios como una tabla con versión, puerto, estado y detalles" />

## Desde la línea de comandos {#from-the-command-line}

### Gestionar servicios {#managing-services}

```sh
yerd service available            # versions installable for your platform
yerd service install redis 8      # download, install, and start
yerd service install postgres 17-full  # PostGIS build (see below)
yerd services                     # list everything: version, state, port

yerd service start redis        # start it now
yerd service stop redis         # stop now (auto-start unchanged; see set-autostart)
yerd service restart redis

yerd service set-port redis 6380   # change the loopback port (next start)
yerd service logs redis --lines 50 # tail the service log

yerd service set mysql max_allowed_packet 256M  # engine config directive (next start)
yerd service unset mysql max_allowed_packet     # drop it again
yerd service overrides mysql                    # what's currently set

yerd service change-version redis 8.1   # upgrade in place, keep data
yerd service uninstall redis 8          # remove binaries, keep data
yerd service uninstall redis 8 --purge  # remove binaries AND data
```

Consulta la [referencia de la CLI de servicios](../reference/cli/services) para ver todas las opciones.

### Actualizar un servicio {#updating-a-service}

```sh
yerd services               # the UPDATE column names a newer patch, or -
yerd service update redis   # move to the newest patch of its release line
```

`yerd service update` lleva un motor instalado al parche publicado más reciente
de su propia línea de versiones, por ejemplo Redis `9.1.0` a `9.1.5` o
PostgreSQL `17.10` a `17.12`. Nunca cambia de línea de versiones (MySQL 8.4 se
queda en 8.4 y PostgreSQL 17 en 17; para eso usa `change-version`), y una build
`full` de PostgreSQL sigue siendo `full`.

- Los datos se conservan: el nuevo parche usa el mismo directorio de datos.
- El motor solo se reinicia con el nuevo parche si estaba en ejecución. Un motor
  detenido sigue detenido.
- Si el nuevo parche no arranca, Yerd reinicia la versión anterior, elimina la
  nueva y muestra por qué falló.

Yerd busca parches nuevos cada 12 horas, junto con sus comprobaciones de PHP,
Node y herramientas, y nunca los instala por su cuenta. Los parches de MongoDB
vienen del feed de descargas de MongoDB, los de ClickHouse de sus versiones en
GitHub, y los de Elasticsearch de las descargas de Elastic. A Meilisearch nunca se le ofrece una
actualización, porque cada versión de Meilisearch guarda su propio directorio de
datos: usa `change-version` y reconstruye los índices.

### Gestionar bases de datos {#managing-databases}

Para los motores SQL (`mysql`, `mariadb`, `postgres`), Yerd puede crear, eliminar, listar,
hacer copias de seguridad, restaurar, importar y crear instantáneas de bases de datos sin que
tengas que recurrir a un cliente aparte. El
motor debe estar en ejecución. ClickHouse (`clickhouse`) admite los mismos comandos
salvo `import`, con archivos `.zip` en lugar de volcados SQL
(consulta [ClickHouse](#clickhouse-databases)).

```sh
yerd db create mysql my_app
yerd db list mysql
yerd db backup mysql my_app ./my_app.sql.gz   # gzip dump (plain SQL without .gz)
yerd db restore mysql my_app ./my_app.sql.gz  # snapshot, drop, recreate, replay (asks first)
yerd db import mysql other ./dump.sql         # create if missing, never drops
yerd db snapshot create mysql my_app before-upgrade
yerd db snapshot list mysql my_app
yerd db drop mysql my_app
```

Los nombres de base de datos se validan con una lista estricta de caracteres permitidos (letras, dígitos y
guiones bajos; deben empezar por una letra o `_`; como máximo 63 caracteres) para que el
SQL generado sea inmune a inyecciones. Las bases de datos internas del motor están protegidas y
no se pueden eliminar. `backup` escribe en un archivo temporal y lo renombra de forma atómica, así que un
volcado fallido nunca machaca uno existente. `restore` sustituye la base de datos, así que
pide confirmación antes (pasa `--yes` en scripts) y guarda el estado actual como una
instantánea sin nombre antes de eliminar nada (`--no-snapshot` la omite). `import` nunca
elimina la base de datos,
pero las sentencias `DROP` o `CREATE` del archivo se ejecutan igualmente. Las instantáneas
son volcados gzip guardados en `<data>/snapshots/<service>/<database>/` (un nombre con
caracteres distintos de minúsculas, dígitos y `_` se guarda codificado en hexadecimal como
`x-<hex>`, o como `h-<sha256>` si fuera demasiado largo); se conservan las 10 instantáneas
sin nombre más recientes de cada base de datos (configurable, y la instantánea de
seguridad de una restauración cuenta para ese número), las que tienen nombre nunca se
eliminan y una restauración nunca elimina la instantánea desde la que restaura. Consulta la [referencia de la CLI de bases de
datos](../reference/cli/db) para más detalles.

Para explorar una base de datos en [Adminer](./tooling#adminer), ejecuta
`yerd adminer open mysql my_app`: abre tu navegador con la sesión ya iniciada.

## Almacenamiento S3 (versitygw) {#s3-storage-versitygw}

El servicio `versitygw` es un almacén de objetos local compatible con S3 para el código que
habla con Amazon S3: el disco de sistema de archivos `s3` de Laravel, los SDK de AWS o cualquier otro
cliente de S3. Ejecuta [Versity S3 Gateway](https://github.com/versity/versitygw)
con su backend POSIX: cada bucket es una carpeta normal y cada objeto un archivo
normal dentro del directorio de datos del servicio.

```sh
yerd service available                  # find the published versitygw version
yerd service install versitygw 1.7.0    # download, generate keys, start
yerd s3 create-bucket user-uploads
yerd s3 creds --show-secret             # endpoint + keys for your .env
```

| | |
|---|---|
| Endpoint | `http://127.0.0.1:7070` (cámbialo con `yerd service set-port versitygw <port>`) |
| Región | `us-east-1` |
| Direccionamiento | Estilo de ruta (`http://127.0.0.1:7070/<bucket>/<key>`) |
| Buckets en disco | `<data>/services/versitygw/data/<bucket>/` |
| Claves de acceso | `<state>/services/versitygw/credentials` |

`<data>` es `~/Library/Application Support/io.yerd.Yerd` en macOS y
`~/.local/share/yerd` en Linux; `<state>` es `~/Library/Application
Support/io.yerd.Yerd` en macOS y `~/.local/state/yerd` en Linux. La pasarela
solo escucha en `127.0.0.1` y no ofrece interfaz web ni puerto de administración.

### Claves de acceso {#access-keys}

Yerd genera una clave de acceso (`yerd_` seguido de 10 letras y dígitos) y una
clave secreta de 40 caracteres la primera vez que arranca la pasarela, o la primera vez
que las pides con `yerd s3 creds`. Se escriben en el archivo `credentials`
indicado arriba, legible solo por tu usuario (modo `0600`), y se pasan a la
pasarela a través de su entorno: nunca aparecen en `yerd.toml`, en la línea de comandos
de un proceso ni en un registro. Se reutiliza la misma pareja en cada arranque,
reinicio y cambio de versión.

`yerd s3 creds` imprime el endpoint y la clave de acceso; añade `--show-secret` para
incluir la secreta. Si editas el archivo a mano y lo rompes, Yerd se niega a
arrancar la pasarela y nombra el archivo en lugar de rotar las claves en silencio:
bórralo y reinicia `versitygw` para generar una pareja nueva.

### Conectar una app Laravel {#connect-a-laravel-app}

El driver S3 de Laravel necesita el adaptador de Flysystem:

```sh
composer require league/flysystem-aws-s3-v3 "^3.0"
```

Luego apunta el disco `s3` a Yerd:

```ini
FILESYSTEM_DISK=s3
AWS_ACCESS_KEY_ID=yerd_7Kq2XH9PmA
AWS_SECRET_ACCESS_KEY=your_secret_key
AWS_DEFAULT_REGION=us-east-1
AWS_BUCKET=user-uploads
AWS_ENDPOINT=http://127.0.0.1:7070
AWS_USE_PATH_STYLE_ENDPOINT=true
```

`AWS_USE_PATH_STYLE_ENDPOINT=true` es obligatorio: un host `<bucket>.127.0.0.1` no
se resuelve. Yerd no crea buckets por ti, así que crea primero el que nombres
en `AWS_BUCKET`.

### Gestionar buckets {#managing-buckets}

Los comandos [`yerd s3`](../reference/cli/s3) listan, crean y eliminan buckets
y muestran el número de objetos y el tamaño de un bucket. Hablan con la pasarela mediante la API
de S3, así que versitygw debe estar **en ejecución**; una pasarela detenida recibe
`inicia primero S3 (versitygw)`. Eliminar un bucket elimina primero todos sus objetos,
uno a uno, así que un bucket con muchos objetos tarda un rato.

En la app de escritorio, el inspector de S3 contiene tres tarjetas:

- **Buckets**: **Nuevo bucket** (el nombre se comprueba mientras escribes), un filtro y
  una fila por bucket con su número de objetos y su tamaño, más un total en el
  pie. El menú `···` de cada fila ofrece **Usar para conectar** y **Eliminar bucket**,
  que se confirma en la propia fila. Cuando la pasarela está detenida, la tarjeta lo
  indica y ofrece **Iniciar S3**; tus buckets se quedan en disco.
- **Conectar una app Laravel**: el bloque `.env` anterior con un selector de bucket. La
  clave secreta se enmascara en pantalla; **Copiar para .env** la copia completa.
- **Credenciales**: el endpoint, la clave de acceso y la clave secreta, cada uno con un botón
  de copiar. La clave secreta sigue enmascarada hasta que la muestres.

### Desinstalar {#uninstalling}

`yerd service uninstall versitygw <version>` (o **Desinstalar** en el inspector)
elimina el binario y conserva tus buckets y claves de acceso, así que al reinstalar se recuperan
ambos. `--purge` (*Eliminar también los buckets guardados* en la app) también
elimina todos los buckets y el archivo `credentials`; la siguiente instalación genera claves
nuevas, así que actualiza cualquier `.env` que usara las antiguas. Si otra versión instalada
de versitygw sigue usando los mismos buckets, la purga se rechaza y no se
elimina nada.

::: info Requisitos del sistema de archivos
El backend POSIX guarda los metadatos de los objetos en atributos extendidos, así que el
directorio de datos debe estar en un sistema de archivos que admita xattrs de usuario (APFS, ext4, btrfs
y XFS los admiten; algunos tmpfs y montajes de red no). Si no los admite, la pasarela
no arranca y `yerd service logs versitygw` muestra por qué.
:::

## Comandos cliente en tu PATH {#client-commands-on-your-path}

Cuando un motor está instalado, Yerd pone los clientes de línea de comandos que incluye su compilación
en `{data}/bin`, el mismo directorio que los comandos gestionados `php` y `composer`:

| Servicio | Comandos |
|---|---|
| MySQL | `mysql`, `mysqldump` |
| MariaDB | `mariadb`, `mariadb-dump` |
| PostgreSQL | `psql`, `pg_dump`, `pg_dumpall`, `pg_restore`, `createdb` |
| Redis (Valkey) | `valkey-cli` |
| MongoDB | `mongosh` |
| ClickHouse | `clickhouse-client` |

Cada comando ejecuta el cliente de la versión que ejecuta Yerd: la versión configurada
si está instalada y, si no, la versión instalada más nueva. Cambiar o
actualizar la versión de un servicio no requiere volver a enlazar nada, y desinstalar la
última versión de un motor elimina sus comandos. Ejecuta `yerd path install` una vez para añadir
`{data}/bin` a tu `PATH`.

Por defecto, los clientes se conectan a la instancia de Yerd:

- **MySQL / MariaDB** se conectan por el socket Unix de Yerd (el shim define
  `MYSQL_UNIX_PORT`), así que funcionan en cualquier puerto.
- **PostgreSQL** recibe `PGHOST=127.0.0.1`, `PGPORT` con el puerto del servicio
  y `PGUSER=postgres` (el superusuario que crea Yerd), salvo que nombres un host
  tú mismo (`-h`, una cadena de conexión `host=` o `service=`, una URI con un
  host, o `PGHOST`/`PGHOSTADDR`/`PGSERVICE` en tu entorno), en cuyo
  caso no se añade ninguno.
- **Valkey** recibe `-p <port>` cuando el servicio no está en el puerto predeterminado 6379.
- **mongosh** recibe `--port <port>` cuando el servicio no está en el puerto predeterminado
  27017, salvo que nombres un servidor tú mismo (`--host`, `--port`, o una
  URI `mongodb://`, una URI `mongodb+srv://` o una dirección `host:port/db` como
  primer argumento que no sea una opción ni un script `.js`/`.mongodb`). El
  valor que sigue a una opción como `--eval`, `--file` o `--password` nunca se interpreta
  como dirección, así que `mongosh --eval 'db.t.find({a: 1})'` sigue llegando al
  puerto de Yerd. `--nodb` también desactiva el puerto. Además
  recibe los ajustes del [proxy de salida](./corporate-networks) de Yerd, ya que puede conectarse a
  servidores remotos.
- **clickhouse-client** recibe `--host 127.0.0.1 --port <native port>` (9000 por
  defecto), salvo que nombres un servidor tú mismo con `--host`, `-h`, `--port` o
  `--connection`. El texto que sigue a `--query` o `-q` nunca se interpreta como una opción, así que
  `clickhouse-client --query 'SELECT 1'` sigue llegando a la instancia de Yerd.

Tus propios ajustes siempre ganan: una opción explícita `-h`, `-S` o `--protocol`, un
`host` o `socket` de `[client]` en `~/.my.cnf`, un `-U`/`--username` de Postgres o
un usuario en una cadena de conexión o URI, o tus propios `MYSQL_UNIX_PORT`, `PGHOST`,
`PGPORT` o `PGUSER`. Ten en cuenta que apuntar un cliente MySQL/MariaDB a TCP (con
`-h` o `MYSQL_HOST`) desactiva el socket predeterminado, así que un puerto no predeterminado
necesita entonces también `-P` o `MYSQL_TCP_PORT`.

Nunca se inyectan contraseñas. MySQL y MariaDB reciben el usuario como siempre, mientras que
Postgres se conecta a la instancia de Yerd como el superusuario `postgres` salvo que pases
`-U` o definas `PGUSER`:

```sh
mysql -u root my_app
mysqldump -u root my_app > my_app.sql
psql my_app
valkey-cli ping
mongosh --eval 'db.runCommand({ ping: 1 })'
clickhouse-client --query 'SELECT version()'
```

Si creaste un rol de Postgres con tu nombre de usuario del sistema y contabas con
conectarte con él por defecto, exporta `PGUSER` con ese nombre para seguir haciéndolo.

::: warning Ocultar otros clientes
Cuando `{data}/bin` está en tu `PATH`, los `mysql`, `psql` y compañía de Yerd tienen
prioridad sobre los clientes instalados de otra forma (por ejemplo, con Homebrew)
allí donde `{data}/bin` va primero.
:::

## Configuración {#configuration}

Los servicios instalados se registran en tu [archivo de configuración](../reference/configuration)
en tablas `[services.<id>]` por servicio, cada una con la `version` fijada,
el `port` y una marca `enabled` (si el demonio lo arranca al iniciarse; consulta
`yerd service set-autostart`):

```toml
[services.redis]
version = "8"
port = 6379
enabled = true
```

Normalmente no se edita a mano: manéjalo con la CLI (o la
[app de escritorio](./desktop-app)), que mantiene sincronizados la configuración y los procesos en
ejecución. Tus propias directivas de motor viven a su lado en una subtabla
`[services.<id>.overrides]`; consulta [Sobrescrituras de configuración de servicios](#service-configuration-overrides)
más abajo.

### Arranque automático al iniciar {#auto-start-on-boot}

El demonio arranca automáticamente **todos los servicios con el inicio automático (`enabled`) activado** al iniciarse (en
segundo plano, para que el arranque en frío lento de una base de datos nunca retrase el proxy ni el DNS). El
inicio automático de un motor está activado por defecto en cuanto Yerd guarda ajustes para él
(al añadirlo o instalarlo, al arrancarlo por primera vez o al cambiar su puerto o sus sobrescrituras), salvo que lo añadieras con
`yerd service add --autostart off`. Los servidores de aplicación por sitio vienen desactivados al añadirlos,
pero un primer arranque (o cualquier otro ajuste guardado) en uno sin entrada guardada lo activa. `stop`
no cambia este ajuste: un servicio detenido solo vuelve en el siguiente arranque del demonio si tiene el
inicio automático activado. Para mantener uno apagado, ejecuta `yerd service set-autostart <id> off`.

::: tip MySQL y MariaDB comparten el puerto 3306
Solo uno puede escuchar en `3306` a la vez. Si ambos están instalados, gana el que se enlace
primero y el otro registra un "port in use" no fatal y se queda parado. Ejecuta
un solo motor SQL, o asigna a uno un `port` distinto.
:::

## Sobrescrituras de configuración de servicios {#service-configuration-overrides}

Yerd es dueño del archivo de configuración de cada motor que usa uno y **lo regenera en cada
arranque**: eso es lo que mantiene el puerto, el directorio de datos, el socket, la ruta del
registro y la escucha solo en loopback en sintonía con el resto de Yerd. El precio
era que cualquier directiva que añadieras a mano a ese archivo desaparecía la siguiente vez
que arrancaba el servicio.

Ya no es así. Todo motor que tiene archivo de configuración lee ahora dos archivos
adicionales de un directorio `conf.d/` junto a él, y ambos se leen **después** de los ajustes
propios de Yerd:

```text
<state>/services/mysql/
├─ mysql.conf                # generated by Yerd on every start - don't edit
└─ conf.d/
   ├─ 10-yerd.cnf            # your `yerd service set` overrides - regenerated on every start
   └─ 50-local.cnf           # yours - created once, never rewritten
```

`<state>` es `~/Library/Application Support/io.yerd.Yerd` en macOS y
`~/.local/state/yerd` en Linux. La extensión es `.cnf` para MySQL/MariaDB,
`.xml` para ClickHouse, `.yml` para Elasticsearch y `.conf` para PostgreSQL y Redis, porque la directiva de inclusión de MySQL solo lee
`*.cnf`.

La configuración generada termina con la inclusión nativa del propio motor: `!includedir` para
MySQL/MariaDB, `include_dir` para PostgreSQL y, como Redis/Valkey no tiene
forma de directorio, dos líneas `include` explícitas que nombran ambos archivos en orden. Todas
ellas leen sus archivos al final y por orden de nombre, que es de donde sale la
precedencia. ClickHouse no necesita línea de inclusión: fusiona por sí mismo todos los
`conf.d/*.xml` que hay junto a su configuración, por orden de nombre. Elasticsearch no tiene
ninguna directiva de inclusión, así que Yerd copia ambos archivos en el `elasticsearch.yml`
que genera, después de sus propios ajustes (consulta
[Elasticsearch](#elasticsearch-overrides)).

**Precedencia:** `50-local` gana a `10-yerd`, que gana a los valores predeterminados de Yerd.
Elasticsearch es la excepción: se niega a arrancar cuando un ajuste aparece dos veces, así que
un ajuste debe estar en uno solo de los dos archivos (consulta
[Elasticsearch](#elasticsearch-overrides)).

::: info Qué motores lo admiten
`mysql`, `mariadb`, `postgres`, `redis`, `clickhouse` y `elasticsearch`
(ClickHouse solo acepta ajustes de servidor de nivel superior; consulta
[ClickHouse](#clickhouse-overrides); para Elasticsearch, consulta
[Elasticsearch](#elasticsearch-overrides)).
Meilisearch, MongoDB y S3 (versitygw) toman sus ajustes de opciones de línea de comandos y variables de
entorno en lugar de un archivo de configuración, así que se niegan con `no admite sobrescrituras de configuración` (lo mismo vale para
los servidores de aplicaciones por sitio, como Reverb). En la app de escritorio, la tarjeta **Sobrescrituras
de configuración** simplemente no aparece para ellos.
:::

### Definir una sobrescritura {#setting-an-override}

El caso habitual: igualar los ajustes del servidor MySQL de producción contra el que tu app
se ejecuta realmente:

```sh
yerd service set mysql max_allowed_packet 256M
yerd service set mysql max_connections 500
yerd service set mysql sql_mode STRICT_TRANS_TABLES,NO_ZERO_DATE

yerd service overrides mysql
#   max_allowed_packet = 256M
#   max_connections = 500
#   sql_mode = STRICT_TRANS_TABLES,NO_ZERO_DATE

yerd service restart mysql
```

`yerd service unset mysql sql_mode` la vuelve a quitar. Cada sobrescritura se guarda en
`yerd.toml` (así sobrevive a un reinicio, una actualización y un `change-version`) y
se vuelca en `10-yerd.cnf` en cada arranque. La app de escritorio ofrece lo mismo
en la tarjeta **Sobrescrituras de configuración** del inspector de un servicio.

::: warning Reinicia para aplicar
Definir una sobrescritura nunca reinicia nada, exactamente igual que
`yerd service set-port`. El motor la recoge la siguiente vez que arranca: ejecuta
`yerd service restart <service>` cuando estés listo.
:::

### ¿Qué archivo debo editar? {#which-file-should-i-edit}

| Lo que quieres | Dónde va |
|---|---|
| Una directiva con un nombre y un valor: `max_connections`, `maxmemory`, `work_mem` | `yerd service set`, que la vuelca en `10-yerd.<ext>` |
| Comentarios, bloques agrupados, bloques largos o cualquier cosa que quieras mantener con tu propio formato | tu editor, en `conf.d/50-local.<ext>` |
| El puerto, el directorio de datos, el socket, el archivo pid, la ruta del registro o la escucha en loopback | en ninguna parte: Yerd los gestiona (usa `yerd service set-port` para el puerto) |

`50-local.<ext>` se crea una vez, como un esqueleto todo de comentarios que explica las reglas,
y **nunca se reescribe**: es tuyo, así que lo que pongas ahí sobrevive a todos los
reinicios. Se lee el último, así que también gana a todo lo definido con
`yerd service set`. Si lo borras, Yerd vuelve a crear el esqueleto en el siguiente arranque.

Las directivas que gestiona el propio Yerd se rechazan cuando las defines mediante
`yerd service set` o la app de escritorio, con una indicación que nombra el comando que sí
las gestiona:

```sh
yerd service set mysql port 3307
# error: port is managed by Yerd: the port is managed with `yerd service set-port <service>`
```

La comprobación ignora mayúsculas y minúsculas en todos los motores, y trata `-` y `_` como iguales en
MySQL/MariaDB, así que `Bind_Address` se detecta igual que `bind-address`: los propios
motores son así de permisivos, y una sobrescritura que se colara podría deshacer la
escucha solo en loopback.

`50-local.<ext>` es otra historia. Yerd nunca reescribe ese archivo y el
motor lo lee directamente, así que nada puede *rechazar* lo que pongas ahí: una
directiva reservada en él sí tiene efecto. `yerd doctor` es la red de seguridad, que informa de cada
una con el archivo, la línea y la misma indicación:

```sh
yerd doctor
# ⚠ Service override needs attention
#     …/services/mysql/conf.d/50-local.cnf line 20: bind-address - this directive
#     is managed by Yerd: Yerd pins this service to loopback
```

Ejecútalo después de editar a mano. Es un aviso, no un bloqueo, así que una directiva que
deshace la escucha en loopback seguirá en vigor hasta que la quites y reinicies.

::: tip Algunas directivas se acumulan en lugar de reemplazarse
La regla de que gana la última se cumple para las directivas escalares normales. Unas pocas son acumulativas: el
`plugin-load-add` de MySQL y el `save` / `client-output-buffer-limit` de Redis **se añaden** al
valor de Yerd en lugar de reemplazarlo. Y en PostgreSQL, todo lo que escribe
`ALTER SYSTEM` va a parar a `postgresql.auto.conf`, que se lee después de cada inclusión
y por tanto tiene prioridad sobre ambos archivos. Los comentarios del esqueleto de `50-local.<ext>` repiten
la advertencia para el motor que estás viendo.
:::

### Equivocarse con una directiva {#getting-a-directive-wrong}

Yerd comprueba la **forma** de un nombre y un valor: un nombre empieza por una letra o
`_` y solo usa letras, dígitos, `.`, `_`, `-`; un valor no lleva caracteres de
control, `;` ni `#`, y no llega a 512 bytes. No comprueba el significado:
Yerd no tiene una tabla de todas las directivas de todos los motores, así que una
directiva bien formada que el motor no reconoce se acepta aquí y se rechaza allí.

La mayoría de los motores se niegan a arrancar ante una opción desconocida, y lo dicen al
analizar el archivo. Así que si un reinicio falla tras una sobrescritura, el error incluye el
final del propio registro del motor y la ruta del archivo de edición manual:

```sh
yerd service restart mysql
# error: mysql crashed repeatedly (last exit: exit status 1)
# last lines of the service log:
# [ERROR] [MY-000067] unknown variable 'max_allowd_packet=256M'
# check ~/Library/Application Support/io.yerd.Yerd/services/mysql/conf.d/50-local.cnf and `yerd service logs mysql`
```

El mensaje siempre nombra el archivo de edición manual, porque es el que Yerd no puede
inspeccionar por ti. Si la línea problemática venía de `yerd service set`,
`yerd service overrides mysql` lista lo que está definido; quítala con
`yerd service unset` y vuelve a reiniciar.

`yerd doctor` también lee `50-local.<ext>` de cada motor que admite sobrescrituras y
emite un aviso por cada línea que nombra una directiva que gestiona Yerd o que no es
una directiva en absoluto, con el archivo y el número de línea. Nunca edita el archivo: ese
es tuyo, que es precisamente su razón de ser.

## MongoDB {#mongodb}

El servicio `mongodb` ejecuta **MongoDB Community Server** en `127.0.0.1:27017`,
con la shell `mongosh` en tu PATH.

```sh
yerd service available               # MongoDB's current patch of each release line
yerd service install mongodb 8.0.38  # download, verify, install and start
mongosh                              # connects to Yerd's instance
```

::: info Licencia: SSPL, descargado de MongoDB
MongoDB Community Server tiene licencia de MongoDB, Inc. bajo la
[Server Side Public License (SSPL)](https://www.mongodb.com/legal/licensing/server-side-public-license).
Yerd no aloja ni redistribuye nada de él: cada instalación descarga los archivos
oficiales y sin modificar de MongoDB directamente de los servidores de MongoDB
(`fastdl.mongodb.org` para el servidor, `downloads.mongodb.com` para `mongosh`),
a través de los ajustes del [proxy de salida](./corporate-networks) de Yerd, y comprueba cada
uno con el SHA-256 que publica MongoDB antes de desempaquetarlo. Si el `mongosh`
más nuevo no pasa esa comprobación (el feed de MongoDB ya ha listado antes un digest erróneo para una nueva
versión), Yerd prueba hasta dos versiones anteriores de `mongosh` en lugar de
saltarse la comprobación; un archivo del servidor que no la pase detiene la instalación. Un
aviso de una línea lo indica cuando instalas MongoDB: la CLI lo imprime en `install`,
`change-version` y `add`, la app de escritorio lo muestra en el diálogo **Añadir servicio**,
y `yerd init` lo añade a la salida de la aplicación.
:::

<ThemedImage light="/images/services-add-mongodb-light.webp" dark="/images/services-add-mongodb-dark.webp" alt="El diálogo Añadir un servicio con MongoDB elegido, versión 8.0.38, puerto 27017, Iniciar con Yerd activado y el aviso de licencia SSPL debajo" />

### Versiones {#versions}

La lista de versiones procede del feed de descargas de MongoDB, que solo lista el
**parche actual de cada rama de versiones** (por ejemplo `8.0.38`, `7.0.48`). En cuanto
MongoDB publica `8.0.39`, `8.0.38` ya no se puede instalar de nuevo. Una copia que
ya tienes sigue funcionando y sigue satisfaciendo una versión fijada en `.yerd.toml` que
coincida, porque las versiones instaladas se comprueban antes que el feed. En la CLI,
`install`, `change-version` y `add` aceptan una versión exacta de
`yerd service available`; un prefijo como `8` no se resuelve ahí. En
[`.yerd.toml`](./project-file), fija un prefijo en su lugar:

```toml
[services]
mongodb = "8"   # or "8.0"
```

Cuando no hay nada coincidente instalado, se resuelve a la versión coincidente más nueva
que ofrece el feed. Las ramas de versiones sin compilación para tu plataforma se omiten (por ejemplo,
MongoDB 6.0 no tiene compilación para macOS en el feed).

### Qué compilación elige Yerd {#which-build-yerd-picks}

- **macOS**: la compilación `arm64` o `x86_64` para tu Mac.
- **Linux**: Yerd lee `/etc/os-release` y usa la compilación de MongoDB para tu
  distribución y versión cuando el feed tiene una: Ubuntu, Debian, RHEL y sus
  recompilaciones (CentOS, Rocky, AlmaLinux, Oracle Linux), Amazon Linux y SUSE.
  En hosts de la familia RHEL elige la compilación `rhel` más cercana que no sea más nueva que
  tu versión menor. Si todas las compilaciones `rhel` de tu versión mayor son más nuevas que tu
  versión menor (por ejemplo, solo `rhel93` en un host RHEL 9.1), toma la más baja
  para esa versión mayor, que puede esperar bibliotecas del sistema más nuevas que las que tienes. En Ubuntu 22.04 o posterior y Debian 12 o posterior sin
  compilación propia, en derivadas como Linux Mint y en cualquier otra
  distribución (Arch, Fedora, ...), recurre a la **compilación de Ubuntu
  22.04**, o a la compilación de Ubuntu más nueva más antigua que ofrezca la rama de versiones.
- **Sin alternativa**: RHEL y sus recompilaciones, Amazon Linux, SUSE, Ubuntu anterior a
  22.04 y Debian anterior a 12 nunca reciben la compilación de Ubuntu, porque necesita una glibc
  más nueva y OpenSSL 3, que no incluyen. Una rama de versiones que MongoDB no compila para
  tu versión simplemente no se ofrece.

::: warning La alternativa de Ubuntu necesita OpenSSL 3 y libcurl
Las compilaciones de MongoDB para Linux se enlazan con el OpenSSL y el libcurl del sistema. La
alternativa de Ubuntu necesita **OpenSSL 3** (`libssl.so.3`) y **libcurl** instalados.
Si faltan, la instalación funciona pero `mongod` no arranca, y
`yerd service logs mongodb` muestra el error del cargador.
:::

También se aplican los requisitos de hardware de MongoDB: MongoDB 5.0 y posteriores necesitan una CPU
con AVX en x86_64, y ARMv8.2-A en aarch64 (una Raspberry Pi 4 no puede ejecutarlo).

En Linux la shell es la compilación autónoma de `mongosh`, así que funciona con cualquier
compilación de servidor que se haya elegido.

### Datos y cambios de versión {#data-and-version-changes}

Los datos viven en un directorio por rama de versiones (`data-8.0`, `data-8.2`,
`data-7.0`, ... dentro de `<data>/services/mongodb/`), porque un directorio de datos
de MongoDB está ligado a su rama de versiones. Cambiar a otra rama de versiones, más nueva
o más antigua, usa el directorio de datos propio de esa rama, que está vacío salvo que ya hayas
ejecutado esa rama antes; los datos de la rama anterior se quedan en disco y vuelven si regresas a esa rama, y tanto la CLI como la
app de escritorio lo indican al cambiar. Yerd no migra datos entre
ramas de versiones ni toca `featureCompatibilityVersion`; usa `mongodump` y
`mongorestore` (MongoDB Database Tools, que se instalan por separado) para trasladar los datos.
Un parche más nuevo de la misma rama conserva los datos.

`yerd service uninstall mongodb <version>` conserva el directorio de datos;
`--purge` elimina el directorio de datos de esa rama de versiones, salvo que otra versión
instalada de la misma rama lo siga usando, en cuyo caso la purga se
rechaza y no se elimina nada.

MongoDB no tiene bases de datos SQL, así que los comandos `yerd db` y la tarjeta
**Bases de datos** de la app de escritorio no se aplican a él: MongoDB crea una base de datos la primera vez
que escribes en ella. No hay autenticación; `mongod` solo escucha en `127.0.0.1`,
como todos los demás motores.

### Conectar una app Laravel {#connect-a-laravel-app-1}

Laravel habla con MongoDB mediante el paquete
[`mongodb/laravel-mongodb`](https://www.mongodb.com/docs/drivers/php/laravel-mongodb/),
que necesita la extensión `mongodb` de PHP. Yerd no incluye esa
extensión: compila o instala `mongodb.so` (por ejemplo, con PECL) y cárgala
en una versión de PHP con [`yerd php ext add`](./php-versions#custom-extensions):

```sh
yerd php ext add 8.4 /path/to/mongodb.so
composer require mongodb/laravel-mongodb
```

El `config/database.php` predeterminado de Laravel no tiene una conexión `mongodb`, así que añade
una que lea las dos variables siguientes:

```php
'connections' => [
    // ...
    'mongodb' => [
        'driver' => 'mongodb',
        'dsn' => env('MONGODB_URI', 'mongodb://127.0.0.1:27017'),
        'database' => env('MONGODB_DATABASE', 'laravel'),
    ],
],
```

Luego apunta Laravel a la instancia de Yerd (la tarjeta **Conectar una app Laravel** de la app de escritorio muestra
este bloque con tu puerto):

```ini
DB_CONNECTION=mongodb
MONGODB_URI=mongodb://127.0.0.1:27017
MONGODB_DATABASE=your_database
```

<ThemedImage light="/images/services-mongodb-light.webp" dark="/images/services-mongodb-dark.webp" alt="MongoDB 8.0.38 seleccionado en la página Servicios, con su inspector mostrando la dirección 127.0.0.1:27017 y la tarjeta Conectar con el bloque .env de laravel-mongodb" />

## ClickHouse {#clickhouse}

El servicio `clickhouse` ejecuta el servidor **ClickHouse**, una base de datos orientada a
columnas para analítica, en `127.0.0.1`: su interfaz HTTP en el puerto `8123` y
su protocolo nativo en el puerto `9000`. La instalación pone `clickhouse-client` en tu
PATH.

```sh
yerd service available                     # every LTS line plus the newest stable line
yerd service install clickhouse 26.8.78.4  # download, verify, install and start
clickhouse-client --query 'SELECT version()'
```

::: info Descargado de las versiones de ClickHouse en GitHub
Yerd no aloja nada de ClickHouse. Cada instalación descarga la compilación oficial y sin
modificar de ClickHouse directamente de sus versiones en GitHub (`api.github.com`
para la lista de versiones, `github.com` y `release-assets.githubusercontent.com`
para la descarga), a través de los ajustes del [proxy de salida](./corporate-networks)
de Yerd, y la comprueba con el digest SHA-256 que GitHub publica para ella
antes de instalarla. Una compilación que no pasa la comprobación detiene la instalación.
:::

### Versiones {#clickhouse-versions}

La lista de versiones ofrece **todas las ramas LTS más la rama estable más
nueva**, cada una en su parche más reciente (por ejemplo `26.3` y `26.8` LTS y
`26.12` estable). Yerd la lee de la primera página de versiones de ClickHouse en
GitHub y la guarda en caché durante 15 minutos. GitHub permite 60 peticiones sin
autenticar por hora desde una misma red; cuando se agotan, Yerd sigue mostrando
la última lista que guardó en caché, aunque tenga más de 15 minutos, y solo
avisa del límite cuando no tiene ninguna lista en caché. La primera página cubre
aproximadamente las últimas semanas de versiones, así que una rama sin un parche
nuevo en ese tiempo desaparece de la lista hasta su siguiente parche. Una
versión que ya tienes sigue funcionando, y sus datos no se tocan.

En la CLI, `install`, `change-version` y `add` aceptan una versión exacta de
`yerd service available`. En [`.yerd.toml`](./project-file), fija una rama de versiones
en su lugar:

```toml
[services]
clickhouse = "26.8"
```

Cada versión instalada ocupa unos **770 MB** en macOS y **550 MB** en Linux.
En macOS el binario descargado se desempaqueta a sí mismo la primera vez que se ejecuta, así que Yerd
lo ejecuta una vez durante la instalación, y la instalación necesita brevemente unos
**1,7 GB** mientras lo hace.

### Puertos {#clickhouse-ports}

ClickHouse escucha en dos puertos de loopback, y cada uno es un ajuste propio:

- **HTTP** (`8123`): el puerto del servicio, que se cambia con
  `yerd service set-port clickhouse <port>`. Las apps Laravel y la mayoría de las bibliotecas
  cliente HTTP usan este.
- **Nativo** (`9000`): el puerto que usan `clickhouse-client` y los comandos `yerd db`,
  que se cambia con `yerd service set-port clickhouse <port> --native`. Se
  guarda como `secondary_port` en el
  [archivo de configuración](../reference/configuration#services-id).

Cuando añades ClickHouse y `9000` ya está ocupado, Yerd elige el siguiente puerto libre
en su lugar, igual que hace con el puerto HTTP. En la app de escritorio, **Editar puerto**
muestra ambos. Como cualquier cambio de puerto, uno nuevo se aplica en el siguiente arranque.
`yerd services` muestra ambos puertos como `8123/9000`. Los puertos de los protocolos de
MySQL y PostgreSQL de ClickHouse nunca se abren.

### Datos y cambios de versión {#clickhouse-data}

Los datos viven en un directorio por rama de versiones (`data-26.3`, `data-26.8`, ...
dentro de `<data>/services/clickhouse/`). Cambiar a otra rama de versiones, más nueva
o más antigua, usa el directorio de datos propio de esa rama, que está vacío salvo que ya hayas
ejecutado esa rama antes; los datos de la rama anterior se quedan en disco y vuelven si
regresas a ella. Yerd no migra datos entre ramas de versiones. Un parche más nuevo
de la misma rama conserva los datos.

`yerd service uninstall clickhouse <version>` conserva el directorio de datos;
`--purge` elimina el directorio de datos de esa rama de versiones.

### Memoria {#clickhouse-memory}

Por defecto, ClickHouse se dimensiona para un servidor, así que Yerd lo limita para un portátil:

| Ajuste | Valor predeterminado de Yerd |
|---|---|
| `max_server_memory_usage` | 2 GiB (`2147483648`) |
| `mark_cache_size` | 256 MiB (`268435456`) |
| `index_mark_cache_size` | 64 MiB (`67108864`) |
| `uncompressed_cache_size` | 16 MiB (`16777216`) |

Para darle más margen, define un valor en bytes y reinicia:

```sh
yerd service set clickhouse max_server_memory_usage 4294967296
yerd service restart clickhouse
```

### Sobrescrituras de configuración {#clickhouse-overrides}

ClickHouse acepta [sobrescrituras de configuración](#service-configuration-overrides)
en XML: `yerd service set` las escribe en `conf.d/10-yerd.xml`, y tus propias
ediciones a mano van en `conf.d/50-local.xml`. ClickHouse fusiona ambos por sí mismo, en ese
orden, después de la configuración de Yerd.

`yerd service set` acepta **solo ajustes de servidor de nivel superior**, cada uno escrito como
un elemento `<name>value</name>`. Un nombre con puntos se rechaza: `logger.level` (y
cualquier otro bajo `logger`) porque Yerd gestiona el registro, y cualquier otro, como
`merge_tree.parts_to_throw_insert`, con una indicación de ponerlo en
`50-local.xml` como XML anidado:

```xml
<clickhouse>
    <merge_tree>
        <parts_to_throw_insert>500</parts_to_throw_insert>
    </merge_tree>
    <profiles>
        <default>
            <max_threads>2</max_threads>
        </default>
    </profiles>
</clickhouse>
```

Los ajustes de consulta y de usuario (`max_memory_usage`, `max_threads`, ...) van
bajo `<profiles><default>` en `50-local.xml`, como arriba: definidos en el nivel superior,
hacen que ClickHouse se niegue a arrancar.

Yerd gestiona estos nombres de nivel superior, así que `yerd service set` los rechaza y
`yerd doctor` avisa cuando `50-local.xml` define alguno: `http_port`, `tcp_port`,
`https_port`, `tcp_port_secure`, `mysql_port`, `postgresql_port`,
`interserver_http_port`, `interserver_https_port`, `grpc_port`, `prometheus`,
`keeper_server`, `listen_host`, `interserver_listen_host`, `path`, `tmp_path`,
`user_files_path`, `format_schema_path`, `logger`, `users`, `users_config`,
`user_directories`, `include_from` y `backups`. `yerd doctor` también avisa cuando
el anidamiento de `50-local.xml` no está equilibrado.

### Bases de datos y copias de seguridad {#clickhouse-databases}

ClickHouse no tiene usuario ni contraseña que configurar: la instancia de Yerd tiene el usuario
`default` con una contraseña vacía, accesible solo desde `127.0.0.1`.

::: warning Cualquier programa de este equipo puede consultarlo
El puerto HTTP (`8123`) está enlazado a `127.0.0.1` y el usuario `default` no
tiene contraseña, así que cualquier proceso local puede ejecutar consultas en
él. Una página web abierta en tu navegador también puede enviarle peticiones,
porque ClickHouse acepta SQL en el cuerpo de un POST normal. No cargues datos de
producción ni secretos que no puedas permitirte perder, y mantén ClickHouse
detenido cuando no lo uses.
:::

Los comandos [`yerd db`](../reference/cli/db) y la tarjeta **Bases de datos** de
la app de escritorio listan, crean y eliminan bases de datos de ClickHouse.
`system`, `information_schema` e `INFORMATION_SCHEMA` se ocultan. `default`
aparece en la lista, pero no se puede eliminar ni sobrescribir con una
restauración (sí puedes crear una instantánea o una copia de seguridad). Los
nombres que terminan en `__yerd_old` están reservados para las restauraciones y
se rechazan al crear y al restaurar; una `<name>__yerd_old` que quede de una
restauración interrumpida aparece en la lista como cualquier otra base de datos
y se puede eliminar con normalidad.

Las instantáneas, las copias de seguridad en archivo y las restauraciones desde archivo usan los
propios `BACKUP` y `RESTORE` de ClickHouse, así que son archivos `.zip` en lugar de volcados SQL:

```sh
yerd db snapshot create clickhouse app before-upgrade
yerd db backup clickhouse app ./app.zip
yerd db restore clickhouse app2 ./app.zip   # any Yerd archive restores under any name
```

Una restauración sustituye la base de datos después de guardar una instantánea
de su estado actual, igual que en los motores SQL. Yerd renombra la base de
datos existente a `<name>__yerd_old`, restaura el archivo con el nombre real y
después elimina la copia antigua. Si ClickHouse rechaza el archivo o la
restauración falla, Yerd elimina la copia parcial y devuelve su nombre a la base
de datos antigua. Si ese cambio de nombre falla (por ejemplo, porque vuelve a
existir una base de datos llamada `<name>`), la base de datos antigua se queda
como `<name>__yerd_old` y el error la nombra. Una restauración se niega a
reutilizar un `<name>` existente, así que una base de datos que ya exista con
ese nombre cuando la restauración va a crearla no se toca; pero una que otro
cliente cree justo entre una restauración fallida y la limpieza de Yerd sí puede
eliminarse, así que no crees `<name>` mientras se restaura. Una restauración de
instantánea (desde la app de escritorio o con `yerd db snapshot restore`) se
ejecuta como trabajo, y si falla la eliminación de `<name>__yerd_old`, el
registro del trabajo lo advierte. Una restauración desde archivo
(**Restaurar desde archivo…** en la app de escritorio o `yerd db restore`) no
tiene registro de trabajo: informa igualmente de éxito y el fallo solo aparece
en el registro del daemon, así que después de restaurar desde un archivo
comprueba en la lista de bases de datos (o con `yerd db list`) si queda una
`<name>__yerd_old`. Si ya existe una `<name>__yerd_old` (una restauración
cancelada la nombra en su aviso), la siguiente restauración de `<name>` se
rechaza antes de guardar ninguna instantánea; haz una copia de seguridad con
`yerd db backup` si necesitas sus datos y después elimínala con `yerd db drop`
antes de reintentarlo. Una base de datos cuyo motor no se puede renombrar (como
`Memory`) no se puede sobrescribir con una restauración, y no se cambia nada.
Una restauración solo acepta archivos `.zip` creados por la propia copia de
seguridad o instantánea de ClickHouse de Yerd: cualquier otro zip, como un
`BACKUP` de ClickHouse hecho fuera de Yerd, se rechaza antes de tocar la base de
datos. No hay importación de `.sql` (`yerd db import` rechaza ClickHouse), y
[Adminer](./tooling#adminer) no abre bases de datos de ClickHouse.

### Conectar una app Laravel {#clickhouse-laravel}

Laravel no tiene un driver de ClickHouse integrado, así que te comunicas con él mediante el
paquete cliente de ClickHouse que elijas. La tarjeta **Conectar** de la app de escritorio
muestra un bloque genérico para la interfaz HTTP, con la base de datos que elijas:

```ini
CLICKHOUSE_HOST=127.0.0.1
CLICKHOUSE_PORT=8123
CLICKHOUSE_USERNAME=default
CLICKHOUSE_PASSWORD=
CLICKHOUSE_DATABASE=default
```

Consulta la documentación de tu paquete para ver qué nombres de variables lee.

## Elasticsearch {#elasticsearch}

El servicio `elasticsearch` ejecuta **Elasticsearch** como un clúster de un solo nodo en
`127.0.0.1:9200`. Conéctate con cualquier cliente de Elasticsearch en
`http://127.0.0.1:9200`. Yerd no instala ningún driver de Laravel Scout ni cliente de PHP
por ti, y Elasticsearch no tiene un cliente de línea de comandos que poner en tu PATH.

```sh
yerd service available                        # the newest 9.x and the newest 8.19.x
yerd service install elasticsearch 9.6.0      # download, verify, install and start
curl -s http://127.0.0.1:9200/                # the node answers with its version
```

::: info Licencia: Elastic License 2.0, descargado de Elastic
Elasticsearch tiene licencia de Elasticsearch B.V. bajo la
[Elastic License 2.0](https://www.elastic.co/licensing/elastic-license).
Yerd no aloja ni redistribuye nada de él: cada instalación descarga el tarball
oficial y sin modificar de Elastic directamente de los servidores de Elastic
(`artifacts-api.elastic.co` para la lista de versiones, `artifacts.elastic.co` para
la descarga), a través de los ajustes del [proxy de salida](./corporate-networks) de Yerd,
y lo comprueba con el SHA-512 que Elastic publica a su lado antes de desempaquetarlo.
Un tarball que no pasa la comprobación detiene la instalación. Un aviso de una línea
lo indica cuando instalas Elasticsearch: la CLI lo imprime en `install`,
`change-version`, `update` y `add`, la app de escritorio lo muestra en el diálogo **Añadir
servicio**, y `yerd init` lo añade a la salida de la aplicación.
:::

### Versiones {#elasticsearch-versions}

La lista de versiones ofrece **la 9.x más reciente publicada y la 8.19.x más reciente
publicada**. Yerd lee la lista de versiones de Elastic y comprueba que la descarga de cada
candidata esté realmente publicada para tu plataforma antes de ofrecerla, así que una
versión que Elastic ha anunciado pero aún no ha subido se salta en favor de la
anterior. Elastic publica compilaciones solo para **macOS en Apple silicon** y
**Linux en x86_64 y arm64**; dejó de publicar compilaciones para Mac con Intel,
así que Elasticsearch no se puede instalar en uno.

En la CLI, `install`, `change-version` y `add` aceptan una versión exacta de
`yerd service available`. En [`.yerd.toml`](./project-file), fija una versión mayor o la
rama 8.19 en su lugar:

```toml
[services]
elasticsearch = "9"   # or "8.19"
```

La descarga ocupa unos **500-850 MB** según la versión y la plataforma,
cada versión instalada ocupa unos **950 MB**, y la instalación necesita brevemente
unos **1,8 GB** libres mientras existen a la vez el tarball y la copia desempaquetada.

### Seguridad {#elasticsearch-security}

::: danger La seguridad está desactivada
Yerd ejecuta Elasticsearch con sus funciones de seguridad desactivadas: HTTP sin cifrar, sin
contraseña y sin TLS, enlazado solo a `127.0.0.1`. Cualquier programa que se ejecute en este
equipo puede leer y cambiar todos los índices. Nunca reenvíes ni expongas el puerto `9200` (ni el puerto de transporte) a una red, y
no cargues en él datos de producción ni secretos.
:::

No se admite volver a activar la seguridad: `yerd service set` rechaza todos los ajustes
`xpack.security.`, y `yerd doctor` avisa cuando `50-local.yml` define alguno.

### Memoria {#elasticsearch-memory}

Por defecto, Elasticsearch dimensiona el heap de su JVM a la mitad de la memoria del equipo, así que
Yerd lo limita a **1 GiB** (`-Xms1g` y `-Xmx1g`), lo que supone unos
**1,5 GB** de memoria en uso. El aprendizaje automático está desactivado, así que no arranca ningún
proceso de ML adicional, y también lo está el descargador de la base de datos GeoIP, así que Elasticsearch
no hace conexiones salientes por su cuenta.

Para darle más heap, añade tu propio archivo junto al de Yerd en el `jvm.options.d/` del
directorio de configuración de Yerd (`<state>/services/elasticsearch/config/jvm.options.d/`,
con `<state>` como en [Sobrescrituras de configuración de servicios](#service-configuration-overrides)),
por ejemplo `50-local.options`:

```text
-Xms2g
-Xmx2g
```

Elasticsearch lee los archivos de ahí por orden de nombre y el último gana, así que
`50-local.options` gana a `10-yerd-heap.options` de Yerd. Reinicia para aplicarlo:
`yerd service restart elasticsearch`. Yerd reescribe solo su propio archivo en cada
arranque y nunca toca el tuyo. Los ajustes de heap de `ES_JAVA_OPTS` en el
entorno se ignoran.

### Datos y cambios de versión {#elasticsearch-data}

Los datos viven en un directorio por versión mayor (`data-8` y `data-9` dentro de
`<data>/services/elasticsearch/`). Un parche o versión menor más nuevo de la 9.x, como de 9.5 a
9.6, conserva los datos: `yerd service update elasticsearch` lo ofrece. Cambiar
entre 8.19 y 9.x usa el directorio de datos propio de la otra versión mayor, que está vacío
salvo que ya hayas ejecutado esa versión mayor antes; los índices de la versión mayor anterior se quedan en disco
y vuelven si regresas a ella, y la app de escritorio lo indica cuando cambias.
Elasticsearch se niega a abrir datos escritos por una versión más reciente, así que Yerd se niega
a cambiar a una versión más antigua dentro de la misma versión mayor (por ejemplo, de 9.6.0 a 9.5.9)
antes de detener o instalar nada: instala un parche más nuevo de esa versión mayor, o
cambia a la otra versión mayor.

Los registros y archivos temporales propios del nodo están junto a su configuración en el
directorio de estado, nunca dentro de la instalación, y `yerd service logs elasticsearch`
muestra el registro del nodo. `yerd service uninstall elasticsearch <version>` conserva el
directorio de datos; `--purge` elimina el directorio de datos de esa versión mayor, y una purga de
la última versión instalada también elimina el directorio de configuración (con su
keystore) y los registros.

### Sobrescrituras de configuración {#elasticsearch-overrides}

Elasticsearch acepta [sobrescrituras de configuración](#service-configuration-overrides)
como ajustes de `elasticsearch.yml`. Por ejemplo, para que Elasticsearch no ponga los
índices en solo lectura cuando el disco de tu portátil está casi lleno:

```sh
yerd service set elasticsearch cluster.routing.allocation.disk.threshold_enabled false
yerd service restart elasticsearch
```

`yerd service set` los escribe en `conf.d/10-yerd.yml`, una línea `name: "value"`
por ajuste, y tus propias ediciones a mano van en `conf.d/50-local.yml`, donde también
funcionan los bloques YAML anidados. Elasticsearch no tiene directiva de inclusión, así que en cada arranque
Yerd copia ambos archivos en el `elasticsearch.yml` que genera, después de sus propios
ajustes. Cada ajuste solo puede aparecer una vez entre los ajustes de Yerd,
`yerd service set` y `50-local.yml`: Elasticsearch se niega a arrancar con una
clave duplicada, y el registro del servicio dice cuál. Por eso `50-local.yml` no
sobrescribe un valor de `yerd service set` como hace con los demás motores: para
mover un ajuste a `50-local.yml`, primero quítalo con
`yerd service unset elasticsearch <name>` (o en la tarjeta **Sobrescrituras de
configuración** de la app de escritorio).

Yerd gestiona estos ajustes, así que `yerd service set` los rechaza y
`yerd doctor` avisa cuando `50-local.yml` define alguno: `cluster.name`, `node.name`,
`path.data`, `path.logs`, `network.host`, `network.bind_host`,
`network.publish_host`, `http.host`, `http.bind_host`, `http.publish_host`,
`transport.host`, `transport.bind_host`, `transport.publish_host`,
`http.port`, `transport.port`, `discovery.type`, `discovery.seed_hosts`,
`cluster.initial_master_nodes`, `xpack.ml.enabled`,
`ingest.geoip.downloader.enabled`, todos los ajustes bajo `xpack.security.` y
`transport.profiles.`, y las formas de elemento de lista de estos nombres, como
`http.bind_host.0`.
`yerd doctor` lee `50-local.yml` línea a línea y no comprueba los ajustes
escritos como bloques YAML anidados.

## PostgreSQL: compilaciones base y PostGIS (`full`) {#postgresql-base-and-postgis-full-builds}

PostgreSQL se ofrece en **dos variantes**, y eliges cuál instalas por su
etiqueta de versión. `full` es la variante con PostGIS, que se añade a la versión como etiqueta
`<version>-full`:

| Etiqueta | Qué obtienes | Tamaño comprimido | Licencia |
|---|---|---|---|
| `17` | La compilación base ligera. | ≈ 6.5 MB | 100% PostgreSQL License (permisiva) |
| `17-full` | La base más **PostGIS** y su stack geoespacial. | ≈ 60-64 MB | Con componentes GPL (ver más abajo) |

```sh
yerd service install postgres 17        # lean base
yerd service install postgres 17-full   # PostGIS build
```

Ambas aparecen como versiones instalables distintas en `yerd service available` y en
el selector de versiones de la app de escritorio. La compilación se descarga una vez por instalación y
se guarda en caché.

### Qué incluye cada compilación {#what-each-build-bundles}

Ambas compilaciones incluyen las extensiones contrib estándar: `pg_stat_statements`,
`pg_trgm`, `citext`, `unaccent`, `hstore`, `ltree`, `btree_gin`, `btree_gist`,
`fuzzystrmatch`, `tablefunc`, `intarray`, `cube`, `earthdistance`,
`postgres_fdw`, `dblink`, `pageinspect`, `amcheck`, `pgstattuple`,
`pg_buffercache`, además de **`pgvector`** (Linux y macOS).

La compilación **`full`** añade encima el stack geoespacial y criptográfico:

- **PostGIS** con raster y topología: `postgis`, `postgis_raster`,
  `postgis_topology`, `postgis_tiger_geocoder`, `address_standardizer`.
- `pgcrypto`, `uuid-ossp`, `sslinfo` y `xml2`.

### La base y `full` comparten un directorio de datos: cambia entre ellas libremente {#base-and-full-share-one-datadir-switch-between-them-freely}

`17` y `17-full` son *instalaciones* separadas pero **comparten un único directorio de datos**
(los directorios de datos de Postgres están ligados a la versión mayor, y la variante `full` corresponde a
la misma versión mayor). Así que puedes instalar la compilación base, crear bases de datos y luego cambiar
con `yerd service change-version postgres 17-full` (o al revés) **sin perder tus
datos**: las bases de datos se mantienen con el cambio.

Una salvedad: los objetos de PostGIS creados mientras se ejecuta `full` necesitan el `.so` de PostGIS para
*usarse*. La compilación base sigue arrancando con el directorio de datos compartido y tus tablas
normales funcionan, pero las consultas que tocan tipos o funciones de PostGIS solo funcionan mientras
se ejecuta `full`, así que activa `full` antes de empezar a usar PostGIS.

Como ambas variantes comparten el directorio de datos, `yerd service uninstall postgres <label>
--purge` se rechaza mientras la otra variante (u otra versión de esa versión mayor) siga
instalada, para que sus bases de datos nunca se borren a sus espaldas. Desinstala primero la
otra, o desinstala sin `--purge` para conservar los datos.

::: warning `full` incluye componentes GPL
La compilación base sigue siendo **100% PostgreSQL License** (permisiva). La compilación `full`
incluye componentes GPL/LGPL: **PostGIS** es GPLv2 y **GEOS** es LGPL-2.1 (PROJ,
GDAL, json-c y protobuf-c son permisivos). Instala `full` solo si esa
licencia encaja con tu proyecto. El aviso de cada componente se incluye dentro del tarball
descargado (`LICENSE-postgis`, `LICENSE-geos`, `LICENSE-proj`, `LICENSE-gdal` y
otros).
:::

La copia de seguridad y la restauración no cambian: ambas compilaciones incluyen las mismas herramientas `pg_dump` /
`pg_restore` / `psql`, así que [`yerd db backup` / `restore`](../reference/cli/db)
funcionan igual. Un volcado que usa objetos de PostGIS solo se restaura en un destino
`full`, porque esos objetos necesitan el `.so` de PostGIS.

## Windows y la licencia de Redis {#windows-and-redis-licensing}

[El soporte de servicios en Windows sigue en la hoja de ruta](/developer/cross-platform)
junto con el resto del trabajo de la plataforma Windows. En macOS y Linux todos los
motores funcionan hoy (siempre que haya una compilación publicada para tu arquitectura).

## Ver también {#see-also}

- [Referencia de la CLI de servicios](../reference/cli/services), [referencia de la CLI de bases de datos](../reference/cli/db) y [referencia de la CLI de S3](../reference/cli/s3)
- [Versiones de PHP](./php-versions) - el modelo de supervisión que comparten los servicios
- [Referencia de configuración](../reference/configuration) - las tablas `[services.<id>]`
- [yerd-services](/developer/crates/yerd-services) y [yerd-supervise](/developer/crates/yerd-supervise) - los crates que hay detrás
