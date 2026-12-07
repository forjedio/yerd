# Bases de datos {#databases}

Los comandos `yerd db` gestionan las bases de datos *dentro* de un servicio SQL en
ejecución. Solo se aplican a los motores SQL: `mysql`, `mariadb` y `postgres`.
(Redis es una caché y no tiene bases de datos SQL). Para instalar, iniciar o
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
| `yerd db drop <SVC> <NAME>` | Elimina una base de datos (irreversible). |
| `yerd db backup <SVC> <NAME> <FILE>` | Vuelca una base de datos a un archivo SQL plano. |
| `yerd db restore <SVC> <NAME> <FILE>` | Restaura una base de datos desde un archivo SQL plano. |

```sh
yerd db create mysql my_app
yerd db list mysql
yerd db backup mysql my_app ./my_app.sql
yerd db restore mysql my_app ./my_app.sql
yerd db drop mysql my_app
```

## Nombres de base de datos {#database-names}

`create` usa la política de nombres portable de Yerd. El demonio valida el nombre
antes de construir el SQL. Un nombre nuevo debe:

- no estar vacío y tener como máximo **63 caracteres** (el límite más bajo entre los motores);
- empezar por una letra ASCII o un guion bajo (`_`);
- contener solo letras, dígitos y guiones bajos.

En `drop`, `backup` y `restore`, el nombre identifica una base de datos que ya
existe. Esas operaciones aceptan nombres válidos para el motor exactamente como se
listan, incluidos espacios en blanco, signos de puntuación, Unicode, comillas,
comillas invertidas, puntos y guiones iniciales. Solo se rechazan los nombres
vacíos y los que contienen NUL. Los identificadores SQL se entrecomillan y escapan
según el motor, y los nombres de backup/restore se pasan directamente como un único
argumento del proceso, sin shell.

::: warning Las bases de datos del sistema están protegidas
Las bases de datos internas del motor (`mysql`, `information_schema`,
`performance_schema`, `sys`, `postgres`, `template0`, `template1`) se filtran de
`db list` y no se pueden eliminar ni sobrescribir con una restauración.
:::

## Copia de seguridad y restauración {#backup-restore}

`backup` ejecuta la herramienta de volcado del motor (`mysqldump`, `mariadb-dump` o
`pg_dump`) y escribe SQL plano. La salida se envía a un archivo temporal junto al
destino y se renombra de forma atómica a su sitio, así que un volcado fallido nunca
trunca un archivo existente. Un `<FILE>` relativo se resuelve respecto al
directorio actual.

`restore` reproduce un archivo SQL plano en una base de datos existente a través
del cliente interactivo del motor (`mysql`, `mariadb` o `psql`), así que la base de
datos de destino ya debe existir (créala antes con `yerd db create` si hace falta).

```sh
# round-trip a database
yerd db create postgres shop
yerd db restore postgres shop ./shop.sql
yerd db backup postgres shop ./shop-$(date +%F).sql
```

## Consulta también {#see-also}

- [Servicios](./services): instalar y supervisar los motores
- [Guía de servicios y bases de datos](../../guide/services): el modelo completo
- [yerd-services](/developer/crates/yerd-services): `database.rs`, la frontera pura de administración SQL
