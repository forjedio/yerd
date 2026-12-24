---
description: Instala la app de escritorio de Yerd y usa su recorrido de bienvenida del primer inicio para pasar de una máquina limpia a tu primer sitio funcionando en https://my-app.test.
---

# Primeros pasos {#getting-started}

Esta guía te lleva de una máquina limpia a tener tu primer sitio funcionando en
`https://my-app.test`, usando la **app de escritorio de Yerd**, la forma
recomendada y basada en la interfaz gráfica de usar Yerd.

Yerd se ejecuta por completo **con tu usuario**. `sudo` aparece exactamente en dos
momentos puntuales: al instalar el paquete del sistema (lo habitual para cualquier
`.deb`/`.pkg.tar.zst`/`.rpm`) y en un único paso de configuración privilegiada,
opcional y **de una sola vez**, que la app te guía a completar. El uso diario nunca
toca root.

::: info Plataformas compatibles
Yerd distribuye una única app de escritorio para **macOS** (Apple Silicon) y **Linux**
(`.deb` de Debian/Ubuntu para x86-64 y arm64, un `.pkg.tar.zst` de Arch para x86-64
y un `.rpm` de Fedora para x86-64 y arm64). El demonio, la CLI `yerd` y el
asistente privilegiado
vienen incluidos en ella: no hay nada más que instalar. PHP en sí **no** viene
incluido: Yerd descarga bajo demanda compilaciones estáticas de PHP ya preparadas
cuando eliges una versión, así que la instalación sigue siendo pequeña y rápida.
:::

::: warning Los Mac con Intel no son compatibles
Yerd solo es compatible con Mac con Apple Silicon (arm64). No hay compilaciones
de macOS para Intel (x86-64).
:::

::: tip ¿Instalas en un servidor?
En una máquina a la que solo accedes por SSH, omite la app de escritorio y usa la
[instalación sin interfaz](./headless): solo la CLI, el demonio y el asistente,
configurados con un único comando `curl | sh` y con el demonio arrancando al iniciar
el sistema.
:::

## Instalación {#install}

En macOS, instala Yerd con [Homebrew](https://brew.sh):

```sh
brew install --cask forjedio/tap/yerd
```

Homebrew instala la última versión estable. A partir de ahí, Yerd se actualiza
solo desde dentro de la app, igual que una instalación con el `.dmg`.

¿Ya instalaste Yerd desde el `.dmg`? Ejecuta
`brew install --cask --adopt forjedio/tap/yerd` en su lugar, para que Homebrew
se haga cargo de la app existente en vez de detenerse porque
`/Applications/Yerd.app` ya existe.

Sin Homebrew, o en Linux, descarga la última **versión estable** desde la
[página de versiones](https://github.com/forjedio/yerd/releases):

| Plataforma | Arquitectura | Descarga |
|---|---|---|
| macOS | Apple Silicon | `Yerd_MacOS_AppleSilicon_v<ver>.dmg` |
| Debian / Ubuntu | x86-64 | `Yerd_Linux_x86_64_v<ver>.deb` |
| Debian / Ubuntu | arm64 | `Yerd_Linux_Arm64_v<ver>.deb` |
| Arch | x86-64 | `Yerd_Linux_x86_64_v<ver>.pkg.tar.zst` |
| Fedora | x86-64 | `Yerd_Linux_x86_64_v<ver>.rpm` |
| Fedora | arm64 | `Yerd_Linux_Arm64_v<ver>.rpm` |

Después, instálala. En macOS, abre el `.dmg` y arrastra Yerd a Aplicaciones. En
Linux, instala el paquete con tu gestor de paquetes (usa `Arm64` en lugar de
`x86_64` en una máquina arm64):

::: code-group

```sh [Debian / Ubuntu]
sudo apt install ./Yerd_Linux_x86_64_v<ver>.deb
```

```sh [Arch]
sudo pacman -U ./Yerd_Linux_x86_64_v<ver>.pkg.tar.zst
```

```sh [Fedora]
sudo dnf install ./Yerd_Linux_x86_64_v<ver>.rpm
```

:::

::: tip Arch Linux
Elimina primero cualquier `/usr/bin/yerd` que quede del antiguo proyecto v1 (Go), ya
que pacman no instala sobre un archivo que no le pertenece, y ejecuta `pacman -Syu`
antes de instalar para que las bibliotecas WebKit/GTK de la interfaz incluida
coincidan con las de tu sistema.

Si actualizas desde Yerd v2.0.3 o anterior, la actualización desde la app no puede
ver esta versión, así que reinstala una vez a mano con el mismo comando
`sudo pacman -U ./Yerd_Linux_x86_64_v<ver>.pkg.tar.zst` desde la
[página de versiones](https://github.com/forjedio/yerd/releases); tus ajustes y
sitios se conservan, ya que es una actualización de paquete normal, y las
actualizaciones desde la app vuelven a funcionar a partir de esta versión.
:::

<ThemedImage light="/images/dmg-install.png" dark="/images/dmg-install.png" alt="Ventana del instalador .dmg de macOS: arrastra Yerd a la carpeta Aplicaciones" />

La ventana del instalador `.dmg` de macOS: arrastra **Yerd** sobre **Aplicaciones** para instalarlo.

En macOS eso convierte la configuración en un **único comando**, o en arrastrar y
soltar con el `.dmg`: instala Yerd y ábrelo. En Linux, el paquete añade `yerd` a tu `PATH`
automáticamente. Todo lo demás ocurre dentro de la app.

::: tip ¿Prefieres la terminal o compilar desde el código fuente?
Todo lo de esta guía tiene un equivalente en la CLI `yerd`: consulta la [Referencia CLI](../reference/cli/).
La app incluye la CLI: abre **Ajustes → CLI de terminal** y haz clic en
**Instalar** en macOS (el paquete de Linux la añade al `PATH` automáticamente). Para
compilar y ejecutar desde el código fuente, consulta [Compilar desde el código fuente](/developer/building).
:::

## Primer inicio: el recorrido de bienvenida {#first-launch-the-onboarding-journey}

La primera vez que abres Yerd en una máquina nueva, te recibe con un breve
**recorrido de bienvenida** guiado en lugar de llevarte directamente al
panel. Te guía por los pocos pasos de una sola vez que convierten una
instalación limpia en un entorno `.test` funcional: iniciar el demonio,
instalar una versión de PHP, indicar a Yerd dónde están tus proyectos y conceder
al sistema operativo los privilegios para HTTPS y los puertos 80/443.

El recorrido se abre en el idioma de tu sistema cuando Yerd lo habla (inglés,
francés, español, neerlandés, alemán o chino simplificado), y la primera pantalla tiene un selector de idioma por si
prefieres otro. Tu elección se guarda en cuanto el demonio está en marcha, y la
CLI `yerd` también la sigue. Puedes cambiarla más tarde en **Ajustes › Apariencia › Idioma** (consulta [`yerd language`](../reference/cli/language)).

Todos los pasos excepto la instalación del demonio tienen **Omitir por ahora**, y
puedes volver **Atrás** en cualquier momento: nada de lo que omitas se pierde,
simplemente queda en su página habitual de la app. Si lo sigues de principio a fin,
pasarás de la instalación a servir sitios en un par de minutos.

### Paso 1: instalar el demonio {#step-1-install-the-daemon}

<ThemedImage light="/images/welcome1-light.webp" dark="/images/welcome1-dark.webp" alt="Paso 1 del recorrido de bienvenida: instalar e iniciar el demonio de Yerd" />

El recorrido empieza presentando **`yerdd`**, el pequeño servicio en segundo plano
que hace todo el trabajo real: supervisa PHP-FPM, sirve tus sitios `.test` por
HTTP/HTTPS, responde al DNS y ejecuta las bases de datos. La app es solo un
cliente suyo y **nunca se ejecuta como root**.

Haz clic en **Instalar e iniciar el demonio**. El botón sigue girando hasta que el
demonio se conecta de verdad; entonces se convierte en una insignia verde **En
ejecución** y **Continuar** se desbloquea. Este es el único paso obligatorio: todo
lo que viene después se puede omitir.

Instalar el demonio aquí también establece valores de inicio razonables: **tanto el
demonio como la app se inician al iniciar sesión**, con la **app iniciada
minimizada** en la bandeja. Cambia cualquiera de los tres más tarde en
**Ajustes → Inicio**.

::: tip Aprobación en segundo plano en macOS
En macOS el demonio se registra como ítem de inicio en segundo plano de
**SMAppService** (aparece como "Yerd" en Ajustes del Sistema → Ítems de inicio). Si
macOS te pide que lo apruebes primero, el paso muestra un botón **Abrir ítems de
inicio** que te lleva allí; una vez aprobado, se conecta automáticamente.
:::

### Paso 2: instalar una versión de PHP {#step-2-install-a-php-version}

<ThemedImage light="/images/welcome2-light.webp" dark="/images/welcome2-dark.webp" alt="Paso 2 del recorrido de bienvenida: instalar una versión de PHP" />

Elige una versión de PHP para instalar: la **más reciente** ya viene seleccionada, y
la **primera versión que instales se convierte automáticamente en la predeterminada**.
Se descarga una compilación ya preparada y autocontenida (puede tardar un minuto o
dos sin barra de progreso). Añade o cambia versiones cuando quieras más tarde en la
[página de PHP](./php-versions).

¿Aún no estás listo? Haz clic en **Omitir por ahora** e instala una más tarde.

### Paso 3: estacionar una carpeta de proyectos {#step-3-park-a-projects-folder}

<ThemedImage light="/images/welcome3-light.webp" dark="/images/welcome3-dark.webp" alt="Paso 3 del recorrido de bienvenida: estacionar una carpeta de proyectos" />

Indica a Yerd una carpeta de proyectos y cada subcarpeta se servirá automáticamente
en `<name>.test`. Haz clic en **Elegir una carpeta…**, selecciona tu `~/Sites` (o
donde tengas tus proyectos) y listo. Es la forma más rápida de tener muchos
sitios a la vez; también puedes enlazar proyectos individuales más tarde. Consulta
[Sitios](./sites) para ver la diferencia entre estacionar y enlazar.

Se puede omitir: estaciona una carpeta cuando estés listo.

### Paso 4: confianza y acceso al sistema {#step-4-trust-amp-system-access}

<ThemedImage light="/images/welcome4-light.webp" dark="/images/welcome4-dark.webp" alt="Paso 4 del recorrido de bienvenida: confiar en la CA local, instalar el resolvedor .test y enlazar los puertos privilegiados" />

Para tener HTTPS en `.test` y servir en los puertos estándar 80/443, Yerd necesita
tres privilegios del sistema operativo:

- **Confiar en la CA local** para que los navegadores acepten tus certificados HTTPS
  de `.test` sin avisos.
- **Instalar el resolvedor `.test`** para que los nombres `*.test` se resuelvan a Yerd.
- **Enlazar los puertos privilegiados 80/443** (si no, Yerd recurre a `8080`/`8443`).

Usa **Corregir todo** para concederlos de una vez: el sistema operativo te pedirá tu
contraseña. Este paso es opcional; puedes hacerlo más tarde desde la
[página de Diagnóstico](./diagnostics), y Yerd funciona en puertos altos hasta
entonces. Para saber exactamente qué se ejecuta y por qué es seguro, consulta
[Elevación y privilegios](./elevation).

::: tip Revertirlo más tarde
Todo lo que concedas aquí se puede revertir desde Diagnóstico (o con `sudo yerd unelevate`).
Consulta [Elevación y privilegios](./elevation) para más detalles.
:::

### Paso 5: todo listo {#step-5-you-re-all-set}

<ThemedImage light="/images/welcome5-light.webp" dark="/images/welcome5-dark.webp" alt="Paso 5 del recorrido de bienvenida: configuración completada" />

Eso es todo. Haz clic en **Empezar**; Yerd marca la configuración como completada y
te lleva al panel **Resumen**.

<ThemedImage light="/images/overview-light.webp" dark="/images/overview-dark.webp" alt="La app de escritorio de Yerd, abierta en el panel Resumen" />

El recorrido no volverá a aparecer en esta máquina: la próxima vez la app se abre
directamente en el panel, o en la pantalla **Iniciar Yerd** si el demonio está
detenido. Si alguna vez quieres volver a verlo, ejecuta
[`yerd uninstall`](../reference/cli/uninstall) para volver a un estado limpio y
después abre de nuevo la app. Consulta la guía [Funciones](./desktop-app) para ver
el recorrido completo por todas las páginas.

## Sirve, protege y revisa tu primer sitio {#serve-secure-and-check-on-your-first-site}

Lo que hayas omitido en el recorrido está en su página habitual de la app:

- **PHP**: instala o cambia versiones, establece una predeterminada global o fija una
  para un sitio.
- **Sitios**: estaciona una carpeta, enlaza un proyecto suelto y activa o desactiva HTTPS
  por sitio.
- **Diagnóstico**: concede o revierte los privilegios de CA/resolvedor/puertos y
  consulta una comprobación de estado con correcciones de un clic.

Abre `https://my-app.test` una vez que esté estacionado o enlazado y protegido: eso es todo.

## Desinstalación {#uninstall}

Para eliminar Yerd por completo, ejecuta el comando `uninstall` a secas (sin
subcomando) desde una terminal. Pide confirmación y después desmonta el demonio, la
entrada del PATH, toda la configuración, los datos y las descargas, y los binarios:

```sh
sudo yerd uninstall      # recommended - also reverts the one-time elevate changes
yerd uninstall           # without root - removes everything except the elevate changes
```

Ejecútalo con **`sudo`** para que también pueda revertir los cambios de sistema de
`elevate` (la CA en tu almacén de confianza, el resolvedor `*.test` y la redirección
de puertos de macOS). Deshacerlos requiere root, y **no** se pueden deshacer una vez
que los binarios han desaparecido: por eso, sin `sudo`, yerd te avisa e imprime los
comandos manuales exactos para limpiarlos más tarde. Añade `--yes` para omitir la
confirmación en scripts. Una instalación `.deb` se elimina de la forma habitual
(`sudo apt purge yerd`); la app de macOS se arrastra a la Papelera. Si instalaste
con Homebrew, ejecuta `brew uninstall --cask yerd` después de `sudo yerd uninstall`
en su lugar; añade `--zap` para eliminar también las cachés y preferencias de la
app, su tarea del demonio en segundo plano y su carpeta de datos. `--zap` no puede
deshacer los cambios de sistema, así que ejecuta primero `sudo yerd uninstall`. Todos los detalles
en la [referencia de Desinstalar](../reference/cli/uninstall).

## Y ahora, ¿qué? {#where-to-next}

- [Funciones](./desktop-app): un recorrido por todas las páginas de la app.
- [Sitios](./sites): estacionar, enlazar y los ajustes por sitio en detalle.
- [Versiones de PHP](./php-versions): pools, valores ini predeterminados y actualizaciones.
- [HTTPS y certificados](./https) y [DNS y dominios .test](./dns).
- [Elevación y privilegios](./elevation): exactamente qué concede la configuración de una sola vez.
- [Instalación sin interfaz](./headless): ejecutar Yerd en un servidor sin la app.
- [Referencia CLI](../reference/cli/) y
  [Referencia de configuración](../reference/configuration) para ver todo lo disponible.
