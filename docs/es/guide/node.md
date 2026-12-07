# Node.js {#node-js}

Yerd instala [Node.js](https://nodejs.org) (con `npm` y `npx`) como
versiones autónomas en su propio directorio de datos, una junto a otra, para que distintos
proyectos puedan usar distintas versiones sin `nvm`, Homebrew ni una instalación del sistema.
Una versión es la **predeterminada global**; un proyecto puede pedir otra con un
archivo `.nvmrc` o `.node-version`, o con una preferencia guardada por sitio.

## En la app de escritorio {#in-the-desktop-app}

Abre la página **Node** desde la barra lateral (en **Entorno**):

<ThemedImage light="/images/node-versions-light.png" dark="/images/node-versions-dark.png" alt="La página Node: Node 24.11.1 (la predeterminada, LTS Krypton, usada por 7 sitios) y Node 22.21.0 (LTS Jod, 2 sitios), la tarjeta Cómo elige un sitio su Node, y Sitios fuera de la predeterminada, que lista api.test y crm.test con Node 22 y legacy-app.test con Node 18 sin instalar" />

- **Actualizar** e **Instalar** están en la barra de herramientas de la página. Un aviso indica que
  `node`, `npm` y `npx` a secas siempre usan la predeterminada global.
- **Versiones instaladas** lista cada versión con etiquetas: una estrella en la
  predeterminada global, su nombre en clave LTS, y **Current** o **EOL** una vez que el índice de versiones
  se ha cargado en esta sesión (con **Instalar** o **Actualizar**). **Usada por**
  cuenta los sitios que se resuelven a esa versión, y **Actualizar** muestra un parche
  más nuevo pendiente de esa versión mayor. El menú `⋯` de cada fila ofrece **Actualizar a …**,
  **Hacer predeterminada** y **Desinstalar…**. El demonio busca
  parches más nuevos cada 12 horas junto con la comprobación de actualizaciones de PHP (solo mientras haya una
  versión de Node instalada; solo avisa, no se descarga nada salvo el
  índice de versiones). Las actualizaciones pendientes aparecen como un contador en el elemento **Node**
  de la barra lateral, un punto rojo en el icono de la bandeja y un elemento **Actualizar Node** en la bandeja que
  abre esta página. **Actualizar** comprueba al momento.
- **Cómo elige un sitio su Node** muestra el orden de resolución (`.nvmrc`,
  `.node-version`, la preferencia guardada y luego la predeterminada global), y **Sitios
  fuera de la predeterminada** lista cada sitio cuyo Node difiere del predeterminado,
  con su origen. Los sitios cuyo archivo o preferencia nombra una versión que
  no está instalada aparecen con una etiqueta roja.
- **Instalar** abre un diálogo con un desplegable de las ramas de versiones que aún no
  tienes, de más nueva a más antigua, cada una con su último parche, su nombre en clave LTS y una
  insignia **EOL** para las versiones mayores sin soporte; la LTS compatible más nueva viene preseleccionada.
  Las versiones mayores sin soporte se ocultan salvo que actives **Mostrar versiones
  sin soporte**. Un interruptor del diálogo te permite escribir una versión exacta. Las versiones mayores por debajo de 9
  no se ofrecen. Si no se puede obtener el calendario de versiones, la lista se carga
  igualmente, sin insignias EOL.

<ThemedImage light="/images/node-install-light.png" dark="/images/node-install-dark.png" alt="El diálogo Instalar una versión de Node, con los interruptores de versión exacta y de versiones sin soporte y Node 26 (LTS Lithium) preseleccionado" />

- Las instalaciones se ejecutan en segundo plano con un registro en vivo; **Ocultar** lo cierra mientras la
  instalación continúa, y el indicador de operaciones sigue su progreso. Las demás acciones de versión quedan desactivadas hasta que
  termina la instalación. La primera instalación pasa a ser la predeterminada global.
- **Actualizar** instala el parche más nuevo de esa versión mayor y reemplaza el antiguo:
  la predeterminada global y las preferencias de sitio guardadas que nombraban la versión antigua pasan
  al nuevo parche, y luego se desinstala el parche antiguo. Un `.nvmrc` o
  `.node-version` de proyecto que fija la versión exacta antigua muestra la indicación de instalación habitual.
  La primera vez que Yerd arranca tras actualizarse, conserva solo el parche
  instalado más nuevo de cada versión mayor y elimina todos los parches anteriores instalados en paralelo (no
  solo los que dejaron actualizaciones anteriores); las preferencias guardadas que nombraban un
  parche eliminado pasan al que se conserva.
- **Desinstalar** elimina una sola versión. Mientras haya otras versiones instaladas, una
  versión no se puede eliminar si la predeterminada global dejara de resolverse
  (por ejemplo, una predeterminada exacta que la nombra): define antes otra predeterminada. Eliminar la última versión está permitido y borra la predeterminada. Las preferencias
  de sitio guardadas que solo se resuelven a la versión eliminada se borran; la
  confirmación las lista primero, y esos sitios vuelven a su archivo del proyecto
  o a la predeterminada global.

## Versiones por sitio {#per-site-versions}

El inspector de cada sitio en la página Sitios tiene una fila **Versión de Node** en su
tarjeta Entorno: elige una preferencia guardada, o **Predeterminada** para borrarla (deciden el
archivo del proyecto y luego la predeterminada global). La línea de debajo indica qué
versión usan las compilaciones y por qué, y aparece un aviso cuando un archivo del proyecto tiene
prioridad sobre la preferencia guardada.
Un [`.yerd.toml`](./project-file#node-precedence) confirmado en el repositorio también puede definir esta
preferencia, mediante su clave `node`.
`node` y `npm` en tu PATH siguen usando la predeterminada global; ejecuta `yerd exec node …`
o `yerd exec npm …` en la carpeta del proyecto para usar la versión del sitio. Nada se instala
automáticamente: cuando el archivo del proyecto o la preferencia guardada nombra una versión que
no está instalada, la fila muestra el error con un botón **Instalar Node X** que
la instala ahí mismo (con progreso en vivo), y un enlace a la página Node.

<ThemedImage light="/images/node-site-selectversion-light.png" dark="/images/node-site-selectversion-dark.png" alt="El inspector de api.test: Node 24 guardado como preferencia en Versión de Node, con un aviso de que el .nvmrc del proyecto (22) tiene prioridad" />

Cuando creas un sitio Laravel desde **Nuevo sitio**, su paso de Opciones tiene un selector de **Versión
de Node** en cuanto hay dos o más versiones instaladas: la compilación usa esa
versión y se guarda como preferencia del nuevo sitio.

<ThemedImage light="/images/node-newsite-version-light.png" dark="/images/node-newsite-version-dark.png" alt="El paso de Opciones de Nuevo sitio Laravel con Node 22.21.0 elegido como versión de Node" />

## Desde la línea de comandos {#from-the-command-line}

Las versiones de Node se pueden instalar en paralelo y seleccionar desde la CLI:

```sh
yerd install tool node 24
yerd install tool node lts/iron
yerd node use 24
yerd node use 22 --site blog
yerd node unset --site blog
yerd node uninstall 22.9.0
yerd exec npm install
```

`yerd exec node`, `npm` y `npx` respetan el `.nvmrc` o `.node-version` de un proyecto
(incluidos `lts/*` y `lts/<codename>`, como `lts/iron`), luego su
preferencia guardada y luego la predeterminada global. `node`, `npm` y `npx` a secas en tu `PATH`
siempre usan la predeterminada global; ejecuta `yerd exec npm …` dentro de un proyecto para usar su
versión. Las instalaciones desde la CLI muestran su progreso en directo y mantienen la predeterminada existente.
`yerd uninstall tool node` elimina todas las versiones y borra la predeterminada y todas las
preferencias de sitio. Consulta [Comandos de versiones de Node](../reference/cli/tooling#node-versions)
y las [reglas de resolución](../reference/cli/exec#node-resolution).

## Dónde se guarda cada cosa {#where-things-live}

| Ruta | Contenido |
|---|---|
| `{data}/tools/node-versions/<version>/` | Una versión de Node desempaquetada (en paralelo). |
| `{data}/tools/node/node-<ver>-<os>-<arch>/` | Una instalación antigua de Node de una sola versión, que sigue funcionando. |
| `{data}/bin/{node,npm,npx}` | Los shims del `PATH`, que apuntan a la predeterminada global. |

Las descargas se verifican con el `SHASUMS256.txt` de la versión antes de
desempaquetarse. `{data}` es el directorio de datos por usuario de Yerd (`yerd status` lo muestra);
pon `{data}/bin` en tu `PATH` como se describe en
[Herramientas](./tooling#put-yerd-s-bin-directory-on-your-path).

## Ver también {#see-also}

- [Comandos de versiones de Node](../reference/cli/tooling#node-versions) - la interfaz de la CLI.
- [Resolución de Node](../reference/cli/exec#node-resolution) - cómo elige versión `yerd exec`.
- [Configuración: preferencias de Node](../reference/configuration#node-preferences).
- [Herramientas](./tooling) - Composer, Bun, pnpm, el instalador de Laravel y WP-CLI.
