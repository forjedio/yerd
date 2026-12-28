# Bases de datos {#databases}

Los comandos `yerd db` gestionan las bases de datos *dentro* de un servicio SQL en
ejecución. Se aplican a los motores SQL (`mysql`, `mariadb` y `postgres`) y a
`clickhouse`, que admite todos los comandos salvo `import` (consulta
[ClickHouse](#clickhouse)). (Redis es una caché y no tiene bases de datos SQL). Para instalar, iniciar o
detener los propios motores, consulta [Servicios](./services).

::: tip El motor debe estar en ejecución
Cada comando `yerd db` se conecta a un servidor activo, así que el servicio de
destino debe estar instalado e iniciado antes (`yerd service start <svc>`). Las
operaciones de base de datos no necesitan elevación: se conectan por el socket
local o el loopback como un superusuario de desarrollo local sin contraseña.
:::

## Comandos {#commands}

| Comando | Descripción |
| --- | --- |
| `yerd db list <SVC>` | Lista las bases de datos del servicio (se filtran las bases de datos del sistema). |
| `yerd db create <SVC> <NAME>` | Crea una base de datos nueva. |
| `yerd db drop <SVC> <NAME> [--yes]` | Elimina una base de datos (irreversible). |
| `yerd db backup <SVC> <NAME> <FILE>` | Vuelca una base de datos a un archivo `.sql`, comprimido con gzip cuando `<FILE>` termina en `.gz`. |
| `yerd db restore <SVC> <NAME> <FILE> [--yes] [--no-snapshot]` | Sustituye una base de datos por un archivo `.sql` o `.sql.gz`: guarda una instantánea de su estado actual, la elimina, la vuelve a crear y reproduce el archivo. |
| `yerd db import <SVC> <NAME> <FILE>` | Importa un archivo `.sql` o `.sql.gz` en una base de datos y la crea si no existe. |
| `yerd db snapshot create <SVC> <NAME> [SNAPSHOT_NAME]` | Crea una instantánea gzip de una base de datos, con nombre opcional. |
| `yerd db snapshot list <SVC> <NAME>` | Lista las instantáneas de una base de datos, de la más reciente a la más antigua. |
| `yerd db snapshot restore <SVC> <NAME> <ID> [--yes] [--no-snapshot]` | Sustituye una base de datos por una de sus instantáneas, guardando antes una instantánea de su estado actual. |
| `yerd db snapshot delete <SVC> <NAME> <ID> [--yes]` | Elimina una instantánea. |
| `yerd db snapshot keep <COUNT>` | Fija cuántas instantáneas sin nombre se conservan por base de datos. |

```sh
yerd db create mysql my_app
yerd db list mysql
yerd db backup mysql my_app ./my_app.sql.gz
yerd db restore mysql my_app ./my_app.sql.gz
yerd db snapshot create mysql my_app before-upgrade
yerd db drop mysql my_app
```

`drop` y `snapshot delete` no se pueden deshacer, así que, como `restore`, piden confirmación antes: en una terminal preguntan por stderr y solo continúan si respondes `yes`; sin terminal (scripts, CI) se niegan salvo que pases `--yes` (`-y`).

## Nombres de base de datos {#database-names}

`create` usa la política de nombres portable de Yerd. El demonio valida el nombre
antes de construir el SQL. Un nombre nuevo debe:

- no estar vacío y tener como máximo **63 caracteres** (el límite más bajo entre los motores);
- empezar por una letra ASCII o un guion bajo (`_`);
- contener solo letras, dígitos y guiones bajos.

En `drop`, `backup`, `restore`, `import` y `snapshot`, el nombre identifica una base
de datos que normalmente ya existe. Esas operaciones aceptan nombres válidos para el
motor exactamente como se listan, incluidos espacios en blanco, signos de puntuación,
Unicode, comillas, comillas invertidas, puntos y guiones iniciales. Solo se rechazan
los nombres vacíos y los que contienen NUL. Los identificadores SQL se entrecomillan y
escapan según el motor, y los nombres de backup/restore se pasan directamente como un
único argumento del proceso, sin shell. Cuando `restore`, `import` o
`snapshot restore` tienen que crear una base de datos que aún no existe, el nombre
nuevo debe cumplir las reglas de creación anteriores.

::: warning Las bases de datos del sistema están protegidas
Las bases de datos internas del motor (`mysql`, `information_schema`,
`performance_schema`, `sys`, `postgres`, `template0`, `template1`, y `system` e
`information_schema` / `INFORMATION_SCHEMA` de ClickHouse) se filtran de
`db list` y no se pueden eliminar, sobrescribir con una restauración ni usar
como destino de una importación. La base de datos `default` de ClickHouse
aparece en la lista, pero tampoco se puede eliminar ni sobrescribir con una
restauración. Los nombres de ClickHouse que terminan en `__yerd_old` están
reservados para las restauraciones y se rechazan en `create` y `restore`.
:::

## Copia de seguridad y restauración {#backup-restore}

`backup` ejecuta la herramienta de volcado del motor (`mysqldump`, `mariadb-dump` o
`pg_dump`) y escribe SQL. La salida se envía a un archivo temporal junto al
destino y se renombra de forma atómica a su sitio, así que un volcado fallido nunca
trunca un archivo existente. Un `<FILE>` relativo se resuelve respecto al
directorio actual.

Cuando `<FILE>` termina en `.gz`, el volcado se comprime con gzip a medida que se
escribe; cualquier otro nombre produce SQL plano.

`restore` **sustituye** la base de datos: la elimina, la vuelve a crear vacía y
reproduce el archivo a través del cliente interactivo del motor (`mysql`, `mariadb`
o `psql`). El resultado es exactamente lo que contiene el archivo. Si la base de
datos no existe, simplemente se crea. Una fuente que termina en `.gz` se
descomprime sobre la marcha; antes de eliminar nada se comprueba el archivo frente a
su extensión y su comienzo debe ser texto SQL, así que un archivo mal nombrado,
vacío o binario se rechaza sin tocar la base de datos. Esta comprobación es una
heurística sobre el comienzo del archivo: detecta esos errores, pero no garantiza
que el SQL sea válido. Un SQL no válido más adelante en el archivo sigue haciendo
fallar la reproducción después de eliminar la base de datos, y el error incluye
entonces un aviso de que la base de datos puede haberse restaurado solo en parte.

Como la restauración es destructiva, pide confirmación:

- En una terminal pregunta (por stderr, para que la salida `--json` quede limpia) y
  solo continúa si respondes `yes`.
- Sin terminal (scripts, CI) se niega salvo que pases `--yes` (`-y`).

```sh
# round-trip a database
yerd db backup postgres shop ./shop-$(date +%F).sql.gz
yerd db restore postgres shop ./shop-2026-12-09.sql.gz --yes
```

Antes de eliminar una base de datos existente, `restore` guarda su estado actual
como una [instantánea](#snapshots) sin nombre, así que una restauración desde el
archivo equivocado se puede deshacer con `yerd db snapshot restore`: es la instantánea
sin nombre más reciente de `yerd db snapshot list`, y una restauración que falla después
de crearla la indica en el error. Si no se puede crear la
instantánea, la restauración se detiene antes de eliminar nada e indica que no se ha
cambiado nada. Una base de datos que no existe no tiene nada que guardar, así que no
se crea ninguna instantánea. Pasa `--no-snapshot` para omitirla, por ejemplo con una
base de datos grande de la que ya tienes copia de seguridad.

Al eliminar y volver a crear se usan los valores predeterminados del servidor para la
base de datos nueva, así que los ajustes a nivel de base de datos que difieran de ellos
(un juego de caracteres o una intercalación predeterminados de MySQL, un propietario o
una codificación de Postgres) no se conservan. Los ajustes a nivel de tabla del
volcado, sí.

## Importación {#import}

`import` carga un archivo `.sql` o `.sql.gz` en una base de datos. Yerd nunca elimina
la propia base de datos: si no existe, primero se crea, y en una existente se importa
tal como está. Aun así, las sentencias del propio archivo se ejecutan, así que
cualquier `DROP` o `CREATE` que contenga (como el `DROP TABLE IF EXISTS` de
mysqldump) sustituye esas tablas.

```sh
yerd db import mysql shop ./shop-from-production.sql.gz
```

La importación se ejecuta como un trabajo: muestra el progreso (bytes leídos del
tamaño del archivo) y se puede cancelar con Ctrl-C (un segundo Ctrl-C sale sin esperar
a que termine la cancelación). Una importación cancelada o fallida puede dejar la base
de datos importada en parte.

## Instantáneas {#snapshots}

Una instantánea es un volcado comprimido con gzip que Yerd guarda y gestiona por ti,
para que puedas guardar el estado de una base de datos antes de una migración
arriesgada y volver a él más tarde.

```sh
yerd db snapshot create mysql shop                  # unnamed
yerd db snapshot create mysql shop before-upgrade   # named
yerd db snapshot list mysql shop
yerd db snapshot restore mysql shop 20261209T143005123Z-before-upgrade
yerd db snapshot delete mysql shop 20261209T143005123Z
yerd db snapshot keep 20
```

- **ID.** El ID de una instantánea es su hora de creación en UTC con milisegundos,
  `YYYYMMDDTHHMMSSmmmZ`, seguida de `-<name>` cuando tiene nombre. `snapshot list`
  muestra el ID, el nombre, la hora de creación (UTC) y el tamaño comprimido. Se
  rechazan dos instantáneas de la misma base de datos en el mismo milisegundo.
- **Nombres.** Opcionales; de 1 a 64 caracteres entre letras, dígitos, `-` y `_`,
  empezando por una letra o un dígito.
- **Almacenamiento.** Las instantáneas se guardan en el directorio de datos de Yerd,
  en `<data>/snapshots/<service>/<database>/<id>.sql.gz` (`<data>` es
  `~/Library/Application Support/io.yerd.Yerd` en macOS y `~/.local/share/yerd` en
  Linux). Un nombre de base de datos formado solo por minúsculas, dígitos y `_` se
  usa tal cual como nombre de carpeta; cualquier otro nombre se guarda como `x-`
  seguido del hexadecimal de sus bytes UTF-8 (`App` pasa a ser `x-417070`) o, si eso
  superara los 255 bytes, como `h-` seguido del SHA-256 en hexadecimal del nombre.
  Así, dos nombres que solo difieren en mayúsculas y minúsculas nunca comparten
  carpeta en un disco que no distingue entre ellas. Las carpetas son privadas para tu
  usuario. Al eliminar la última instantánea de una base de datos también se elimina su
  carpeta, una vez que esta queda vacía. Cualquier carpeta de base de datos vacía que
  quede se elimina la próxima vez que se inicie el demonio. Cada archivo es un volcado
  SQL gzip normal, así que también puedes restaurarlo a mano
  (`gunzip -c <file> | mysql <db>`).
- **Retención.** Tras cada `snapshot create` correcto, y tras la instantánea de
  seguridad que crea una restauración, se eliminan las instantáneas *sin nombre* más
  antiguas de esa base de datos que superen el número a conservar. Las instantáneas de
  seguridad no tienen nombre, así que cuentan para el número a conservar. Las
  instantáneas con nombre nunca se eliminan, y tampoco la instantánea que se está
  restaurando, aunque sea la más antigua. El número a conservar es un ajuste
  global, `10` por defecto, que se fija con `yerd db snapshot keep <COUNT>` (1 o
  más) o desde la aplicación de escritorio, y se guarda como `db_snapshot_keep` en la
  [configuración](../configuration). Un valor nuevo se aplica a partir de la
  siguiente instantánea.
- **Restaurar** funciona como `yerd db restore`: el estado actual se guarda como una
  instantánea sin nombre (omítela con `--no-snapshot`), y después la base de datos se
  elimina, se vuelve a crear y se reproduce, con las mismas reglas de confirmación y `--yes`. No
  se puede restaurar sobre las bases de datos del sistema, aunque sí puedes crear una
  instantánea de una.
- **Trabajos.** `snapshot create` y `snapshot restore` se ejecutan como trabajos con
  progreso y se cancelan con Ctrl-C. Una creación cancelada no deja ningún archivo.
  Una restauración cancelada mientras guarda la instantánea de seguridad no deja ningún
  archivo y no toca la base de datos; una cancelada o fallida más tarde puede dejar la
  base de datos restaurada en parte, pero la instantánea no se toca, así que puedes volver a ejecutar la
  restauración.

En la aplicación de escritorio, abre el menú `···` de una base de datos en la tarjeta
Bases de datos y elige **Instantáneas…** para crear, restaurar y eliminar instantáneas
y cambiar el número a conservar.

## ClickHouse {#clickhouse}

ClickHouse no tiene herramienta de volcado, así que sus instantáneas, copias de seguridad y
restauraciones usan los propios `BACKUP` y `RESTORE` de ClickHouse, y cada archivo es un
`.zip` en lugar de SQL:

```sh
yerd db create clickhouse app
yerd db list clickhouse                     # app and default
yerd db snapshot create clickhouse app before-upgrade
yerd db backup clickhouse app ./app.zip
yerd db restore clickhouse app2 ./app.zip   # restores under a new name
```

- **Archivos.** Las instantáneas se guardan como
  `<data>/snapshots/clickhouse/<database>/<id>.zip`. `backup` escribe un archivo
  `.zip`, y `restore` lee uno. Cualquier archivo que haya escrito Yerd se restaura en cualquier
  nombre de base de datos, así que puedes restaurar una copia de seguridad como copia con un nombre nuevo.
  Los archivos creados fuera de Yerd (con tu propia sentencia `BACKUP`, por ejemplo)
  no se admiten.
- **Restaurar** guarda una instantánea del estado actual de la base de datos,
  con las mismas reglas de confirmación, `--yes` y `--no-snapshot` que los
  motores SQL, y después renombra la base de datos a `<name>__yerd_old`,
  restaura el archivo con el nombre real y elimina la copia antigua. Si
  ClickHouse rechaza el archivo o la restauración falla, Yerd elimina la copia
  parcial y devuelve su nombre a la base de datos antigua. Si ese cambio de
  nombre falla (por ejemplo, porque vuelve a existir una base de datos llamada
  `<name>`), la base de datos antigua se queda como `<name>__yerd_old` y el
  error la nombra. Una restauración se niega a reutilizar un `<name>` existente,
  así que una base de datos que ya exista con ese nombre cuando la restauración
  va a crearla no se toca; pero una que otro cliente cree justo entre una
  restauración fallida y la limpieza de Yerd sí puede eliminarse, así que no
  crees `<name>` mientras se restaura. Una restauración de instantánea (desde la
  app de escritorio o con `yerd db snapshot restore`) se ejecuta como trabajo, y
  si falla la eliminación de `<name>__yerd_old`, el registro del trabajo lo
  advierte. Una restauración desde archivo (**Restaurar desde archivo…** en la
  app de escritorio o `yerd db restore`) no tiene registro de trabajo: informa
  igualmente de éxito y el fallo solo aparece en el registro del daemon, así que
  después de restaurar desde un archivo comprueba en la lista de bases de datos
  (o con `yerd db list`) si queda una `<name>__yerd_old`. Una `<name>__yerd_old`
  existente (una restauración cancelada la nombra en su aviso) hace que la
  siguiente restauración de `<name>` falle antes de guardar ninguna instantánea;
  haz `backup` de ella si necesitas sus datos y después `drop` antes de
  reintentarlo. Una base de datos cuyo motor no se puede renombrar (como
  `Memory`) no se puede sobrescribir; no se cambia nada.
- **`default`** aparece en la lista, y puedes crear una instantánea o una copia
  de seguridad de ella, pero no se puede eliminar ni sobrescribir con una
  restauración. `system`, `information_schema` e `INFORMATION_SCHEMA` se
  ocultan. Los nombres que terminan en `__yerd_old` se rechazan en `create` y
  `restore`; una que haya quedado aparece en la lista y se puede eliminar.
- **Sin importación.** `import` se rechaza: no hay volcados `.sql` para ClickHouse.

Consulta [ClickHouse](../../guide/services#clickhouse-databases) en la guía de
servicios.

## Consulta también {#see-also}

- [Servicios](./services): instalar y supervisar los motores
- [Guía de servicios y bases de datos](../../guide/services): el modelo completo
- [yerd-services](/developer/crates/yerd-services): `database.rs`, la frontera pura de administración SQL
