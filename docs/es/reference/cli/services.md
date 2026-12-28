# Servicios {#services}

Yerd instala y supervisa motores locales de bases de datos, caché, búsqueda y
almacenamiento S3 como procesos nativos por usuario, sin Docker. Cada servicio se
identifica con un `id` corto: `redis`, `mysql`, `mariadb`, `postgres`, `mongodb`,
`clickhouse`, `meilisearch`, `elasticsearch`, `versitygw` o, por sitio, `reverb:<site>` (consulta
[Instancias](#instances)). La [guía de servicios y bases de
datos](../../guide/services) cubre el modelo en profundidad; esta página es la
referencia de comandos. Para crear y gestionar las bases de datos *dentro* de un
motor SQL, consulta [Bases de datos](./db); para los buckets dentro del
almacenamiento S3, consulta [Almacenamiento S3](./s3).

::: info Redis es Valkey
El hueco de `redis` lo ocupa **Valkey** (el fork con licencia BSD y compatible a
nivel de protocolo). Se muestra como `Redis (Valkey)` y tus clientes no se ven
afectados.
:::

## Listado {#listing}

| Comando | Descripción |
| --- | --- |
| `yerd services` | Lista todos los servicios conocidos: versión instalada, estado de ejecución (running / stopped / failed), puerto (ClickHouse muestra sus puertos HTTP y nativo como `8123/9000`) y si aloja bases de datos. La columna `UPDATE` indica un parche más reciente de la línea de versiones instalada cuando se publica uno, o `-`. |
| `yerd service available` | Lista las versiones que se pueden instalar desde la distribución alojada por Yerd para tu plataforma (las de MongoDB vienen del propio canal de descargas de MongoDB, las de ClickHouse de sus versiones en GitHub y las de Elasticsearch de las descargas de Elastic), marcando las que ya están instaladas. |

```sh
yerd services             # what's installed and running
yerd service available    # what you could install
```

## Instalar y cambiar de versión {#installing-versioning}

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd service install <SVC> <VERSION>` | Descarga e instala una compilación del servicio, y luego lo inicia y lo habilita. | `yerd service install redis 8` |
| `yerd service change-version <SVC> <VERSION>` | Cambia un servicio instalado a otra versión. El directorio de datos se conserva, salvo entre versiones mayores de PostgreSQL y Elasticsearch y líneas de versión de MongoDB y ClickHouse: cada versión mayor de PostgreSQL o Elasticsearch y cada línea de versión de MongoDB o ClickHouse (`8.0`, `26.8`) tiene el suyo, así que uno nuevo empieza vacío y el antiguo se queda en disco para volver atrás (la CLI imprime una nota cuando un cambio de MongoDB cruza líneas de versión). Los motores no pueden abrir datos escritos por una versión más reciente, así que no bajes de versión MySQL, MariaDB ni PostgreSQL; Yerd se niega a cambiar Elasticsearch a una versión más antigua dentro de la misma versión mayor. | `yerd service change-version postgres 16.2` |
| `yerd service update <SVC>` | Lleva un servicio instalado al parche más reciente de su línea de versiones, conservando sus datos. Solo se reinicia si estaba en ejecución y, si el nuevo parche no arranca, se restaura la versión anterior. Nunca cambia de línea de versiones, y Meilisearch nunca se actualiza así. Las actualizaciones se comprueban cada 12 horas y nunca se instalan automáticamente. Consulta [Actualizar un servicio](../../guide/services#updating-a-service). | `yerd service update redis` |
| `yerd service uninstall <SVC> <VERSION> [--purge]` | Elimina una versión instalada. Añade `--purge` para borrar también los datos guardados del motor (destructivo); la purga se rechaza, sin cambiar nada, mientras otra versión instalada siga usando el mismo directorio de datos. | `yerd service uninstall mysql 8.4 --purge` |

```sh
yerd service install redis 8           # install + start + enable
yerd service change-version redis 8.1  # upgrade in place, keep data
yerd service update redis              # newest patch of the same line, keep data
yerd service uninstall redis 8         # remove binaries, keep data
yerd service uninstall redis 8 --purge # remove binaries AND data
```

::: warning `--purge` borra datos
Sin `--purge`, desinstalar conserva el directorio de datos para que una
reinstalación posterior continúe donde lo dejaste. Con `--purge` se borran los
datos guardados del motor y no se puede deshacer. En `versitygw`, `--purge`
también borra las claves de acceso generadas, así que una reinstalación recibe
claves nuevas. Una purga se rechaza, sin cambiar nada, mientras otra versión
instalada del servicio siga usando el mismo directorio de datos; desinstala antes
esa versión, o desinstala sin `--purge`.
Desinstalar la última versión instalada de un motor también borra sus ajustes
(puerto, inicio automático, sobrescrituras de configuración), y con `--purge`
también sus registros y archivos de configuración.
:::

::: info MongoDB viene de MongoDB, bajo la SSPL
`mongodb` instala MongoDB Community Server directamente desde los servidores de
MongoDB; Yerd no aloja nada para él. `install`, `change-version`,
`update` y `add --type mongodb` imprimen en stderr un aviso de licencia SSPL de una línea
antes de la descarga (en stderr, para que la salida `--json` quede limpia). Solo
existe el parche actual de cada línea de versión, e `install`, `change-version` y
`add` reciben una versión exacta de `yerd service available` (un prefijo como `8`
no se resuelve en la CLI). Para fijar una línea de versión en un proyecto, usa
una tabla `[services]` de `.yerd.toml` con `mongodb = "8"`, que se resuelve a la
versión coincidente más reciente. La instalación también pone `mongosh` en tu
PATH. Consulta [MongoDB](../../guide/services#mongodb) para la selección de
compilación en Linux y las bibliotecas del sistema que necesita.
:::

::: info ClickHouse viene de las versiones de ClickHouse en GitHub
`clickhouse` instala la compilación oficial y sin modificar de ClickHouse directamente
desde sus versiones en GitHub y la comprueba con el digest SHA-256 que publica GitHub;
Yerd no aloja nada para él. `yerd service available` ofrece todas las líneas LTS más
la línea estable más reciente, en el parche más reciente de cada una, a partir de una lista
guardada en caché durante 15 minutos (GitHub permite 60 peticiones sin autenticar por hora).
`install`, `change-version` y `add` reciben una versión exacta de `yerd service available`;
en un proyecto, fija una línea con `clickhouse = "26.8"` en `.yerd.toml`. Escucha
en el puerto HTTP `8123` y en el puerto nativo `9000` (cambia el nativo con
`set-port --native`), y la instalación pone `clickhouse-client` en tu PATH. Consulta
[ClickHouse](../../guide/services#clickhouse) para los valores de memoria predeterminados,
las sobrescrituras y las copias de seguridad.
:::

::: info Elasticsearch viene de Elastic, bajo la Elastic License 2.0
`elasticsearch` instala el tarball oficial y sin modificar de Elastic directamente desde
los servidores de Elastic y lo comprueba con el SHA-512 que Elastic publica a su lado;
Yerd no aloja nada para él. `install`, `change-version`, `update` y
`add --type elasticsearch` imprimen en stderr un aviso de una línea sobre la Elastic License 2.0
antes de la descarga. `yerd service available` ofrece las 9.x y 8.19.x más recientes
publicadas, solo para macOS en Apple silicon y Linux en x86_64 y arm64 (Elastic ya no
publica compilaciones para Mac con Intel para las versiones actuales). `install`, `change-version` y `add` reciben una
versión exacta; en un proyecto, fija `elasticsearch = "9"` o `"8.19"` en `.yerd.toml`.
Escucha en el puerto `9200` con la seguridad desactivada (HTTP sin cifrar, sin contraseña),
así que nunca expongas ese puerto. Consulta
[Elasticsearch](../../guide/services#elasticsearch) para el heap, los directorios de
datos y las sobrescrituras.
:::

::: info PostgreSQL tiene una variante `full` (PostGIS)
`postgres` publica dos compilaciones por versión mayor: la base ligera (`17`) y
una compilación con PostGIS (`17-full`). Instala cualquiera de las dos por su
etiqueta, p. ej. `yerd service install postgres 17-full`. Son dos instalaciones
separadas que **comparten un directorio de datos** (fijado a la versión mayor
numérica), así que `change-version` entre ellas conserva tus bases de datos;
consulta
[PostgreSQL: compilaciones base y PostGIS](../../guide/services#postgresql-base-and-postgis-full-builds)
para las listas de extensiones, el comportamiento del directorio de datos
compartido y la postura GPL de `full`.
:::

## Ciclo de vida {#lifecycle}

| Comando | Descripción |
| --- | --- |
| `yerd service start <SVC>` | Inicia el servicio ahora. |
| `yerd service stop <SVC>` | Detiene el servicio ahora. El inicio automático no cambia, así que un motor configurado para arrancar con Yerd vuelve en el siguiente inicio del demonio; `yerd service set-autostart <SVC> off` lo mantiene apagado. |
| `yerd service restart <SVC>` | Reinicia el servicio en ejecución. |

```sh
yerd service start postgres
yerd service stop postgres
yerd service restart postgres
```

## Configuración {#configuration}

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd service set-port <SVC> <PORT> [--native]` | Define el puerto de loopback en el que escucha el servicio. Se aplica en el siguiente inicio o reinicio. `--native` define el puerto del protocolo nativo de ClickHouse en lugar de su puerto HTTP; cualquier otro servicio lo rechaza. | `yerd service set-port clickhouse 9100 --native` |
| `yerd service set <SVC> <KEY> <VALUE>` | Define una directiva de configuración libre para el motor. Se aplica en el siguiente inicio o reinicio. | `yerd service set mysql max_allowed_packet 256M` |
| `yerd service unset <SVC> <KEY>` | Quita una directiva que Yerd está sobrescribiendo, para que vuelva a aplicarse el valor predeterminado del propio motor. | `yerd service unset mysql max_allowed_packet` |
| `yerd service overrides <SVC>` | Lista las directivas definidas actualmente para un servicio (`no hay sobrescrituras` cuando no hay ninguna). | `yerd service overrides mysql` |
| `yerd service logs <SVC> [--lines <N>]` | Imprime el final del registro del servicio. `--lines` vale 100 por defecto. | `yerd service logs mysql --lines 200` |

`set-port`, `set` / `unset` y `set-autostart` necesitan que el motor esté instalado: en un motor sin ninguna versión instalada se rechazan con el comando `yerd service install` que debes ejecutar.

```sh
yerd service set-port redis 6380
yerd service set-port clickhouse 9100 --native  # ClickHouse's native port
yerd service logs mysql              # last 100 lines
yerd service logs mysql --lines 50
```

Puertos predeterminados: Redis `6379`, MySQL / MariaDB `3306` (comparten el
puerto, así que solo uno puede estar habilitado en él a la vez), PostgreSQL
`5432`, MongoDB `27017`, ClickHouse `8123` (HTTP) y `9000` (nativo), Meilisearch
`7700`, Elasticsearch `9200`. Cuando añades ClickHouse y `9000` está ocupado, Yerd elige el siguiente
puerto libre para el puerto nativo.

### Sobrescrituras de configuración {#configuration-overrides}

`set` / `unset` / `overrides` gestionan directivas libres para el archivo de
configuración *propio* del motor, igual que hace `yerd php ini` para una versión
de PHP. Yerd las escribe en un archivo auxiliar que el motor lee después de los
ajustes del propio Yerd, así que una sobrescritura tiene prioridad:

```sh
yerd service set mysql max_allowed_packet 256M
yerd service set mysql sql_mode STRICT_TRANS_TABLES,NO_ZERO_DATE
yerd service overrides mysql
#   max_allowed_packet = 256M
#   sql_mode = STRICT_TRANS_TABLES,NO_ZERO_DATE
yerd service unset mysql sql_mode
yerd service restart mysql           # overrides apply on the next start
```

Solo lo admiten los motores basados en archivo de configuración: `mysql`,
`mariadb`, `postgres`, `redis`, `clickhouse` y `elasticsearch`. ClickHouse solo acepta ajustes de
servidor de nivel superior, así que un nombre con puntos como
`merge_tree.parts_to_throw_insert` se rechaza con una indicación hacia
`conf.d/50-local.xml` (consulta
[ClickHouse](../../guide/services#clickhouse-overrides)). Elasticsearch acepta
ajustes de `elasticsearch.yml`, que Yerd copia en la configuración que genera
(consulta [Elasticsearch](../../guide/services#elasticsearch-overrides)). Meilisearch, MongoDB y Reverb se configuran por
argv/env, así que responden `no admite sobrescrituras de configuración`.

Los nombres y valores se **validan en su forma** en el cliente antes de conectar
(y de nuevo en el demonio), pero no en su significado: si el motor acepta una
directiva es asunto del motor, y una incorrecta aparece la próxima vez que se
inicia el servicio. Las directivas que Yerd gestiona por vías tipadas se rechazan
con una indicación del comando correcto: el puerto (usa
`yerd service set-port`), el directorio de datos, el socket, el archivo pid, el
registro (léelo con `yerd service logs`), el `init-file` de arranque de
MySQL/MariaDB, el enlace a loopback y las propias directivas `include` de los
motores. La comprobación no distingue mayúsculas en ningún dialecto, ni `-`/`_`
en MySQL/MariaDB, así que `Bind_Address` se rechaza igual que `bind-address`.

::: warning Reinicia para aplicar
Igual que `set-port`, definir una sobrescritura nunca reinicia nada. Ejecuta
`yerd service restart <SVC>` cuando quieras que surta efecto. Si después el
motor se niega a arrancar, el error incluye el final de su propio registro y la
ruta al archivo de edición manual; consulta la
[guía de servicios y bases de datos](../../guide/services#getting-a-directive-wrong).
:::

Las ediciones manuales que Yerd nunca debe tocar van en el archivo
`conf.d/50-local.<ext>` del servicio, que se crea una vez y nunca se reescribe.
`yerd doctor` lo analiza y avisa de las líneas reservadas o mal formadas.
Consulta
[Sobrescrituras de configuración de servicios](../../guide/services#service-configuration-overrides)
para el modelo de dos archivos, y la [Referencia de
configuración](../configuration#services-id) para saber cómo se guardan las
sobrescrituras.

## Instancias {#instances}

Los comandos de arriba se refieren a un servicio por su **id de protocolo**. En
un motor que solo tiene una instancia, el id es simplemente el tipo (`mysql`,
`redis`). Los tipos por sitio (hoy, Laravel Reverb) pueden tener una instancia
por sitio, y sus ids incluyen el sitio: `reverb:blog`.

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd service add --type <TYPE> [--site <SITE>] [--port <PORT>] [--version <VERSION>] [--autostart on\|off]` | Añade una instancia nueva de un tipo de servicio. | `yerd service add --type reverb --site blog` |
| `yerd service remove <SVC> [--purge]` | Elimina una instancia por sitio. Añade `--purge` para borrar también su estado guardado. | `yerd service remove reverb:blog` |
| `yerd service set-autostart <SVC> on\|off` | Define si la instancia arranca con Yerd. | `yerd service set-autostart redis off` |
| `yerd service set-site <SVC> <SITE>` | Vuelve a vincular una instancia por sitio a otro sitio. | `yerd service set-site reverb:blog shop` |

```sh
yerd service add --type reverb --site blog     # reverb:blog, on the next free port
yerd service add --type postgres --version 17  # an engine instance, explicit version
yerd service set-autostart reverb:blog on
yerd service set-site reverb:blog shop         # becomes reverb:shop
yerd service remove reverb:blog --purge
```

- `--type` es un id de tipo (`redis`, `mysql`, `mariadb`, `postgres`, `mongodb`,
  `clickhouse`, `meilisearch`, `elasticsearch`, `versitygw`, `reverb`), no un id de protocolo.
- `--site` es **obligatorio** para un tipo por sitio, y debe nombrar un sitio
  **Laravel enlazado** (uno con un archivo `artisan`). La instancia se ejecuta con
  el PHP y la raíz de documentos de ese sitio, por eso `--version` no se le
  aplica.
- `--version` es obligatorio para un tipo con versiones: `add` instala esa
  versión como parte de la llamada.
- `--port` toma por defecto el siguiente puerto de loopback libre igual o
  superior al predeterminado del tipo. Un puerto explícito ya reservado por otra
  instancia se rechaza.
- `--autostart` tiene un valor predeterminado por tipo: los motores arrancan con
  Yerd, los servidores de aplicación por sitio no.
- `remove` es para instancias por sitio. Eliminar la *versión instalada* de un
  motor se hace con [`yerd service uninstall`](#installing-versioning).

## Consulta también {#see-also}

- [Guía de servicios y bases de datos](../../guide/services): el modelo de supervisión y su postura
- [Bases de datos](./db): crear, eliminar y hacer copias de seguridad de bases de datos dentro de un motor SQL
- [Almacenamiento S3](./s3): gestionar los buckets dentro de `versitygw`
- [Referencia de configuración](../configuration): las tablas de configuración `[services.<id>]`
- [yerd-services](/developer/crates/yerd-services): el crate detrás de estos comandos
