# Worktrees de Git {#git-worktrees}

Un [worktree de git](https://git-scm.com/docs/git-worktree) es un segundo checkout
del mismo repositorio, en su propia carpeta y en su propia rama. Yerd sirve cada
worktree de un sitio **Laravel** como un sitio propio, así que puedes tener varias
ramas abiertas en el navegador a la vez, y configura lo que le falta a un checkout
recién hecho: el `.env`, las dependencias, la base de datos y el build del frontend.

```sh
cd ~/code/shop
yerd worktree add feature/a
# → https://feature-a.shop.test
```

También funciona con worktrees creados de cualquier otra forma. Ejecuta
`git worktree add` a mano, o deja que lo haga un editor o un agente de IA, y Yerd
detecta la carpeta nueva, la sirve y la configura.

::: info Qué no cubre
Yerd no toca tu trabajo con git. No tiene diff, stage, commit, push ni cambio de
rama: un worktree es un checkout normal, así que usa las herramientas que ya usas.
:::

## Requisitos {#requirements}

- El sitio es una app Laravel, y su carpeta raíz es el **checkout principal** del
  repositorio. No se detectan una app Laravel en un subdirectorio de su
  repositorio ni un repositorio bare con los worktrees al lado.
- `git` está instalado.

## Direcciones {#addresses}

Un worktree se sirve en `<branch>.<site>.test`. La rama se convierte en una sola
etiqueta en minúsculas, con todo lo que no sea una letra o un dígito cambiado por `-`:

| Rama | Dirección |
| --- | --- |
| `feature/a` | `feature-a.shop.test` |
| `JIRA-123_Fix` | `jira-123-fix.shop.test` |

Si el nombre está ocupado, se añade un número (`feature-a-2`). Un nombre de rama
demasiado largo para una etiqueta se corta y recibe un hash corto. La dirección
queda fijada cuando Yerd sirve el worktree por primera vez: no cambia cuando
cambias de rama o la renombras dentro de él.

El worktree empieza con la versión de PHP, la versión de Node.js, el ajuste de
HTTPS y la carpeta web del sitio principal. A partir de ahí es un sitio como
cualquier otro, y puedes cambiarlos.

Una carpeta de worktree que **ya era un sitio por sí misma** (la enlazaste, o está
en una carpeta aparcada y has cambiado sus ajustes) conserva su nombre, sus
ajustes y sus procesos. Solo gana la dirección adicional.

## Añadir un worktree {#add-a-worktree}

::: code-group

```text [App]
Sites → the site's menu → Add worktree…
```

```sh [Terminal]
yerd worktree add feature/a                # check out the branch, or create it
yerd worktree add feature/a develop        # create it from develop
yerd worktree add feature/a --db clone-main
```

:::

<ThemedImage light="/images/worktrees-add-light.webp" dark="/images/worktrees-add-dark.webp" alt="El diálogo Añadir un worktree a acme-shop con la rama feature/reports, la base develop, la base de datos en una copia de la del sitio principal y la compilación en Automático" />

Yerd hace checkout de la rama, o la crea si no existe, y después:

1. sirve la carpeta en su dirección,
2. copia el `.env` del sitio principal y cambia lo que tiene que ser distinto,
3. prepara la [base de datos](#databases),
4. instala las dependencias de Composer y de JavaScript (las de JavaScript solo
   cuando el proyecto tiene un lockfile),
5. ejecuta las migraciones, cuando el worktree tiene una base de datos propia,
6. hace el build del frontend.

<ThemedImage light="/images/worktrees-add-progress-light.webp" dark="/images/worktrees-add-progress-dark.webp" alt="La vista de progreso Configurando feature/reports: crear el worktree, registrar, copiar archivos, configurar y preparar la base de datos están hechos, la instalación de dependencias está en curso, y migrar y compilar quedan pendientes, con el registro debajo" />

En la app, los worktrees aparecen bajo su sitio principal con su rama y su
estado.

<ThemedImage light="/images/worktrees-sites-light.webp" dark="/images/worktrees-sites-dark.webp" alt="La página Sitios con tres worktrees sangrados bajo acme-shop.test, cada uno con su rama y su estado: Falta configurar, Listo y Falló la configuración" />

La **Compilación** queda en **Automático** salvo que elijas otra cosa: nada cuando el worktree
tiene un proceso de Vite que se inicia solo y, si no, el script `build` cuando
existe. También puedes omitirlo, elegir uno de los scripts `build`, `prod`,
`build:prod`, `build-prod` o `production`, o iniciar en su lugar uno de los
procesos del worktree.

::: warning La configuración ejecuta los scripts de la rama
Instalar las dependencias ejecuta los scripts de Composer y de npm de la rama de
la que se hizo checkout, igual que si ejecutaras `composer install` allí. Esto
también ocurre con un worktree que Yerd detecta por sí mismo, así que haz
checkout solo de ramas en las que confíes.
:::

### Dónde van los worktrees {#where-worktrees-go}

Por defecto, un worktree nuevo va **dentro** del proyecto, en
`shop/shop-feature-a`. Yerd añade la carpeta a `.git/info/exclude`, así que nunca
aparece en `git status`. Para ponerlos **junto** al proyecto, en
`shop-feature-a` al lado de `shop`, cambia **Ajustes → Worktrees de Git**, o ejecuta:

```sh
yerd worktree location sibling
```

<ThemedImage light="/images/worktrees-location-light.webp" dark="/images/worktrees-location-dark.webp" alt="El grupo Worktrees de Git en Ajustes, con Ubicación de los nuevos worktrees en Dentro del proyecto" />

Los worktrees que ya tienes se quedan donde están.

### El archivo `.env` {#the-env-file}

Cuando el worktree no tiene `.env`, Yerd copia el del sitio principal. Después
pone en `APP_URL` la dirección del worktree, y da a `REDIS_PREFIX` y
`HORIZON_PREFIX` valores propios, para que los dos sitios no compartan entradas de
caché ni colas en Redis.

Un `.env` que ya existe conserva su contenido. Solo se cambian `APP_URL`, si
todavía contiene la dirección del sitio principal, los dos prefijos y, cuando
eliges una base de datos, `DB_DATABASE`.

Un `.env` que está **versionado en git** nunca se edita. El worktree usa entonces
la base de datos que indica ese archivo, y no se le puede dar una propia.

## Bases de datos {#databases}

En MySQL, MariaDB y PostgreSQL, un worktree **comparte** la base de datos del
sitio principal salvo que pidas otra cosa. Una migración que ejecutes en el
worktree cambia entonces también la base de datos del sitio principal, así que
dale una propia a una rama con migraciones nuevas.

| Opción | CLI | Qué obtienes |
| --- | --- | --- |
| Compartida | `share` | La base de datos del sitio principal. |
| Automática | `auto` | Yerd compara las migraciones de los dos checkouts y elige compartida, una copia o una base de datos vacía. |
| Vacía | `empty` | Una base de datos nueva, migrada. |
| Con seeders | `reseed` | Una base de datos nueva, migrada y con los seeders ejecutados. Sustituye a la que ya tiene el worktree. |
| Copia de la del sitio principal | `clone-main` | Una copia con todos sus datos, migrada después. |
| Copia de la de otro worktree | `clone-<branch>` | Lo mismo, a partir de ese worktree. |
| Conservada | `reuse` | La base de datos conservada de un worktree anterior de esta rama. |
| Empezar de cero | `reset` | La base de datos del worktree, o la conservada, eliminada y creada de nuevo, y después migrada. Sus datos se pierden. |

Cambia de idea más adelante con:

```sh
yerd worktree db isolate --db clone-main   # its own database
yerd worktree db share                     # back to the main site's
```

<ThemedImage light="/images/worktrees-inspector-light.webp" dark="/images/worktrees-inspector-dark.webp" alt="El inspector de feature-checkout.acme-shop.test con su rama feature/checkout, Worktree de acme-shop, su base de datos propia acme_shop_feature_checkout y el estado Listo" />

Volver a compartir conserva la base de datos propia del worktree. Solo `reset` y
`reseed` sustituyen una base de datos que el worktree o su rama ya tienen. Con
cualquier otra opción que lo haría, Yerd se detiene y te deja elegir entre
usarla, restablecerla y compartir.

<ThemedImage light="/images/worktrees-add-kept-light.webp" dark="/images/worktrees-add-kept-dark.webp" alt="El diálogo de añadir worktree para la rama feature/search, que indica que la base de datos acme_shop_feature_search se conservó de un worktree anterior, con Usar la base de datos conservada seleccionado" />

Esto funciona con las bases de datos de los [servicios](./services) propios de
Yerd. Justo antes de migrar, Yerd vuelve a leer el `.env` del worktree y se
detiene si no apunta a la base de datos propia del worktree.

### SQLite {#sqlite}

La base de datos es un archivo del checkout, así que por defecto no hay nada que
compartir:

- Sin elegir nada, y con `auto`, `clone-main`, `clone-<branch>` o `reuse`, el
  worktree recibe una **copia** del archivo, salvo que ya tenga uno. Las
  migraciones **no** se ejecutan sobre una copia. Ejecuta `php artisan migrate` tú
  mismo cuando la rama lo necesite.
- `share` apunta el worktree al archivo del sitio principal.
- `empty`, `reseed` y `reset` empiezan con un archivo nuevo y ejecutan las
  migraciones.

Un archivo de base de datos que está **fuera** de la carpeta del proyecto sigue
compartido, y `empty`, `reseed` y `reset` se rechazan.

Si el sitio principal estaba escribiendo mientras se copiaba el archivo, la copia
puede quedar dañada. Bórrala y vuelve a copiar:

```sh
rm database/database.sqlite
yerd worktree setup --db clone-main
```

## Vite, colas y otros procesos {#vite-queues-and-other-processes}

Un worktree recibe copias de los [procesos](./site-processes) del sitio principal,
a partir de las definiciones que ya aprobaste allí. Los procesos que solo define
el `.yerd.toml` de la rama nunca se inician.

- **Vite** recibe un puerto propio, del 5200 al 5999, así que el sitio principal y
  cualquier número de worktrees pueden ejecutarlo a la vez.
- **Los workers de colas, Horizon, el programador** y todo lo demás se copian como
  `manual`, así que nada se inicia hasta que lo inicias tú. Eso incluye
  `composer run dev` y Vite envuelto en otra herramienta, porque Yerd no puede
  darles un puerto. El registro de la configuración lo indica cuando ocurre.
- **Reverb** no se copia. El worktree usa el que se ejecuta para el sitio
  principal.

Inicia uno cuando lo necesites, o haz que se inicie con el sitio:

```sh
yerd processes start shop-feature-a horizon
yerd processes edit shop-feature-a horizon --mode on-request
```

::: warning Colas sobre una base de datos compartida
Con el driver de colas `database` y una base de datos compartida, un worker del
worktree toma también las tareas del sitio principal. Dale al worktree su propia
base de datos antes de iniciar uno.
:::

## Compartir {#sharing}

Un worktree es un sitio, así que los [túneles](./sharing) y el [uso compartido en la LAN](../reference/cli/lan)
funcionan como con cualquier otro.

## Ajustes del proyecto {#project-settings}

Dos claves del [`.yerd.toml`](../reference/project-file#worktrees) del proyecto
indican qué más necesita un worktree nuevo: archivos ignorados por git que hay que
copiar, y valores para su `.env`.

```toml
[worktrees]
include = ["auth.json", "storage/keys"]

[worktrees.env]
SESSION_DOMAIN = ".{{domain}}"
```

Los valores pueden usar <code v-pre>{{domain}}</code>, <code v-pre>{{scheme}}</code>,
<code v-pre>{{branch}}</code>, <code v-pre>{{parent}}</code> y
<code v-pre>{{site}}</code>. Yerd lee estas claves solo del checkout principal,
así que una rama no puede cambiarlas. Mientras el worktree tiene su propia base
de datos, un `DB_DATABASE` puesto aquí se ignora.

El resto del `.yerd.toml` del propio worktree se le aplica como de costumbre,
salvo `name`, `domains` y `processes`. Las reglas de proxy se aplican tal como
están escritas, así que apuntan al mismo destino que las del sitio principal.

## Cuando la configuración no termina {#when-setup-doesn-t-finish}

Una configuración que falla o se cancela deja el worktree en su sitio y servido,
marcado como fallido. Corrige la causa y continúa con **Configurar** en la app, o:

```sh
yerd worktree setup
```

Recuerda lo que pediste y no vuelve a copiar ni a ejecutar los seeders en una
base de datos ya terminada. Usa el mismo comando para un worktree marcado como
**Falta configurar**.

::: warning Worktrees que ya existían
Los worktrees que existen cuando Yerd **examina un proyecto por primera vez** se
sirven, pero no se configuran: Yerd no toca sus archivos, sus dependencias ni su
base de datos. Quedan marcados como pendientes de configurar hasta que ejecutes
`setup` en ellos. Esto se aplica después de actualizar a la primera versión de
Yerd con worktrees, y cuando enlazas o aparcas un proyecto que ya tiene algunos.
:::

<ThemedImage light="/images/worktrees-needs-setup-light.webp" dark="/images/worktrees-needs-setup-dark.webp" alt="El inspector de un worktree que Yerd no creó, marcado Falta configurar con un botón Configurar, y una nota con el comando git worktree remove que hay que ejecutar en su lugar" />

Causas habituales:

- **La configuración está en caché.** Laravel ignora el `.env` mientras existe
  `bootstrap/cache/config.php`, así que Yerd se niega a cambiar la base de datos.
  Ejecuta `php artisan config:clear` en el worktree.
- **El usuario de la base de datos no tiene acceso.** Cuando el `.env` usa un
  usuario de base de datos distinto del predeterminado del servicio, puede que
  ese usuario no tenga permiso para abrir la base de datos nueva, y las
  migraciones fallan con el mensaje del motor. Dale acceso y vuelve a ejecutar
  `setup`.

Si un `add` fallido o cancelado no deja ningún worktree, puede que aun así se
haya creado una rama nueva. Al ejecutar `add` otra vez se hace checkout de ella.

## Quitar un worktree {#remove-a-worktree}

En la app, elige **Eliminar worktree…**. En una terminal:

```sh
yerd worktree remove
```

Esto borra la carpeta y quita el sitio con sus ajustes. La **rama se conserva**,
igual que una base de datos creada por Yerd, que se te vuelve a ofrecer la
próxima vez que añadas un worktree de esa rama. Hay dos opciones, ambas
desactivadas salvo que las actives:

- **Descartar los cambios sin confirmar.** Sin ella, un worktree con cambios no
  se quita.
- **Eliminar también la base de datos.** Solo se ofrece para una que creó Yerd.

<ThemedImage light="/images/worktrees-remove-light.webp" dark="/images/worktrees-remove-dark.webp" alt="El diálogo ¿Eliminar feature-checkout.acme-shop.test?, con los interruptores Descartar los cambios sin confirmar y Eliminar también la base de datos acme_shop_feature_checkout, ambos desactivados" />

::: danger Los archivos SQLite se van con la carpeta
Una base de datos SQLite del worktree es un archivo de su carpeta, así que quitar
el worktree la borra. No se puede conservar.
:::

Yerd solo quita los worktrees **que él creó**. Para uno que hiciste con git,
ejecuta en el proyecto el comando que te muestra Yerd:

```sh
git worktree remove /path/to/shop-feature-a
```

Yerd lo detecta y retira el sitio.

Si la carpeta de un worktree solo falta, porque la borraste a mano o un disco no
está conectado, Yerd deja de servirlo pero conserva sus ajustes. Se vuelve a
servir cuando la carpeta regresa. `yerd worktree list` lo muestra como ausente
(`missing`).

## Límites {#limits}

- **Una base de datos que vuelves a crear tú no se detecta.** Si eliminas la base
  de datos de un worktree en un cliente externo y creas otra con el mismo nombre,
  Yerd puede seguir tomándola por suya. `reset`, o elegir eliminar la base de
  datos, borraría entonces la tuya. La app y la CLI nombran la base de datos
  cuando preguntan, así que comprueba que es la que quieres.
- **`git worktree move` no se sigue.** La carpeta movida se trata como un worktree
  nuevo que Yerd no creó.
- **Los worktrees nuevos de un proyecto que acabas de enlazar** pueden tardar
  hasta un minuto en aparecer.

## Consulta también {#see-also}

- [`yerd worktree`](../reference/cli/worktree): todos los comandos y opciones.
- [Agentes de IA](./ai-agents): las herramientas de worktrees para agentes.
- [Procesos de sitio](./site-processes)
- [Archivo de proyecto](../reference/project-file#worktrees)
