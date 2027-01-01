# Worktrees {#worktrees}

`yerd worktree` crea, configura y quita worktrees de git de un sitio Laravel. Cada
uno se sirve en `<branch>.<site>.test`. La [guía de worktrees de
Git](../../guide/worktrees) explica cómo se comportan; esta página lista cada
comando y opción.

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd worktree add <BRANCH> [BASE]` | Crea un worktree y lo configura. | `yerd worktree add feature/a` |
| `yerd worktree list` | Lista los worktrees que sirve Yerd, y las bases de datos conservadas de los que se quitaron. | `yerd worktree list` |
| `yerd worktree remove [PATH]` | Quita un worktree creado por Yerd, con su sitio. | `yerd worktree remove --drop-database` |
| `yerd worktree wait [PATH]` | Espera a que un worktree esté configurado. | `yerd worktree wait --timeout 600` |
| `yerd worktree setup [PATH]` | Configura un worktree, o continúa una configuración sin terminar. | `yerd worktree setup --build skip` |
| `yerd worktree db isolate [PATH]` | Da a un worktree su propia base de datos. | `yerd worktree db isolate --db clone-main` |
| `yerd worktree db share [PATH]` | Vuelve a usar la base de datos del sitio principal. | `yerd worktree db share` |
| `yerd worktree location [LOCATION]` | Muestra o define dónde van los worktrees nuevos. | `yerd worktree location sibling` |

`PATH` es la carpeta del worktree, y por defecto es la que contiene el directorio
actual. Todos los comandos aceptan `--json`.

## add {#add}

```sh
yerd worktree add feature/a                  # check out the branch, or create it
yerd worktree add feature/a develop          # create it from develop
yerd worktree add --site shop feature/a      # from outside the project
yerd worktree add -b feature/a ../shop-a     # arguments for git worktree add
```

Con solo una rama, y opcionalmente una base desde la que crearla, la carpeta la
elige la [ubicación](#location). Cualquier otro argumento se pasa a `git worktree
add`, y la ruta puede seguir omitiéndose.

Las opciones propias de Yerd pueden ir en cualquier lugar antes de `--`:

| Opción | Significado |
| --- | --- |
| `--site <NAME>` | El sitio Laravel. Por defecto, el que contiene el directorio actual, o el sitio principal cuando ese es un worktree. |
| `--db <MODE>` | La [base de datos](#database-modes). |
| `--build <BUILD>` | El [build del frontend](#builds). Por defecto `auto`. |
| `--no-migrate` | No ejecuta las migraciones. |
| `--json` | Imprime el resultado como JSON. |

`add` imprime el registro de la configuración mientras se ejecuta. Ctrl-C cancela
la configuración. Un worktree del que ya se hizo checkout se queda, y `setup`
continúa con él.

Si se conservó una base de datos de un worktree anterior de la rama y el modo la
sustituiría, `add` pregunta si reutilizarla, restablecerla o compartir la del
sitio principal. Sin una terminal, falla y nombra los modos en su lugar.

### Modos de base de datos {#database-modes}

| `--db` | Resultado |
| --- | --- |
| omitido | La base de datos del sitio principal. Con SQLite, una copia de su archivo. |
| `share` | La base de datos del sitio principal. |
| `auto` | Compartida, una copia o vacía, según la comparación de las migraciones. Con SQLite, una copia. |
| `empty` | Una base de datos nueva, migrada. |
| `clone-main` | Una copia de la base de datos del sitio principal, migrada. |
| `clone-<branch>` | Una copia de la base de datos de ese worktree, migrada. |
| `reuse` | La base de datos conservada para esta rama. |
| `reset` | Elimina y crea de nuevo la base de datos del worktree, y después migra. |
| `reseed` | Una base de datos nueva, migrada y con los seeders ejecutados. Sustituye a una existente. |

Las copias de un archivo SQLite no se migran. Consulta [Bases de datos](../../guide/worktrees#databases)
en la guía.

### Builds {#builds}

| `--build` | Resultado |
| --- | --- |
| `auto` | Nada cuando el worktree tiene un proceso de Vite que se inicia solo y, si no, el script `build` cuando existe. |
| `skip` | Sin build. |
| `script:<name>` | Ejecuta `build`, `prod`, `build:prod`, `build-prod` o `production` de `package.json`. |
| `worker:<name>` | Inicia en su lugar ese proceso del worktree. |

## list {#list}

Muestra cada worktree con su sitio principal, su rama, su estado, su base de
datos y su carpeta.

| Estado | Significado |
| --- | --- |
| `adding` | Git lo está creando. |
| `pending` | Se sirve, y se está configurando o espera a que se configure. |
| `provisioned` | Las dependencias están instaladas; faltan las migraciones y el build. |
| `ready` | Configurado. |
| `failed` | La configuración falló o se canceló. Ejecuta `setup`. |
| `needs_setup` | Ya existía cuando Yerd examinó el proyecto por primera vez. Ejecuta `setup`. |
| `missing` | Su carpeta ya no está. No se sirve, y sus ajustes se conservan. |

## remove {#remove}

| Opción | Significado |
| --- | --- |
| `--force` | Descarta los cambios sin confirmar. |
| `--drop-database` | Elimina también la base de datos propia del worktree, si la creó Yerd. |

En una terminal, `remove` pide confirmación, y pregunta por la base de datos y
por los cambios sin confirmar cuando los hay. Cada opción responde solo a su
propia pregunta.

Sin una terminal, o con `--json`, no se pregunta nada: un worktree con cambios
sin confirmar se rechaza salvo que se pase `--force`, y la base de datos se
conserva salvo que se pase `--drop-database`.

La rama siempre se conserva. Cualquier archivo de base de datos SQLite de la
carpeta **se borra con ella**.

Un worktree que Yerd no creó se rechaza, sean cuales sean las opciones. El error
muestra el comando `git worktree remove` que hay que ejecutar en su lugar.

## wait {#wait}

Espera a una configuración que está en curso o a punto de empezar, por ejemplo justo
después de un simple `git worktree add` en un script.

| Opción | Significado |
| --- | --- |
| `--timeout <SECONDS>` | El tiempo máximo de espera, de 1 a 1800. Por defecto 300. |

| Código de salida | Significado |
| --- | --- |
| `0` | El worktree está listo. |
| `3` | La carpeta no es un worktree que gestione Yerd. |
| `4` | La configuración falló o no se ha ejecutado, o falta la carpeta. |
| `5` | Se acabó el tiempo. La configuración continúa. |

Los demás fallos usan los [códigos de salida habituales](./#exit-codes).

```sh
git worktree add ../shop-a feature/a
yerd worktree wait ../shop-a && open https://feature-a.shop.test
```

## setup {#setup}

| Opción | Significado |
| --- | --- |
| `--db <MODE>` | Un [modo de base de datos](#database-modes). |
| `--build <BUILD>` | Un [build](#builds). |
| `--migrate` | Ejecuta las migraciones, también cuando antes se desactivaron. |
| `--no-migrate` | No ejecuta las migraciones. |

Una opción que omites conserva lo que se pidió antes. Una base de datos que ya se
copió o en la que ya se ejecutaron los seeders no se vuelve a preparar salvo que
pases `--db`.

## db {#db}

`db isolate` acepta `--db <MODE>`, cualquier modo menos `share` (por defecto
`empty`), y `--no-migrate`. `db share` conserva la base de datos propia del
worktree, así que `db isolate --db reuse` la recupera.

En un worktree que todavía no está listo, ambos guardan la elección y ejecutan
toda la configuración.

## location {#location}

`inside` (el valor por defecto) pone los worktrees nuevos en el proyecto, en
`<project>/<project>-<branch>`. `sibling` los pone junto a él, en
`<project>-<branch>`. Sin argumento, el comando imprime la ubicación actual. Los
worktrees existentes no se mueven.

## Consulta también {#see-also}

- [Worktrees de Git](../../guide/worktrees)
- [Procesos](./processes): iniciar los workers de un worktree.
- [Archivo de proyecto](../project-file#worktrees): archivos y valores de `.env` para los worktrees nuevos.
