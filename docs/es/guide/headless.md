---
description: Instala Yerd sin la app de escritorio, solo la CLI y el demonio, en un servidor Linux o macOS, y mantén el demonio en marcha al arrancar sin que nadie inicie sesión.
---

# Instalación sin interfaz (servidores) {#headless-install-servers}

La [app de escritorio](./getting-started) es la forma recomendada de ejecutar Yerd en
tu propia máquina. En un **servidor** (una máquina virtual Linux, un equipo en un rack,
un Mac mini al que solo accedes por SSH) no quieres una interfaz gráfica, ni sus
dependencias WebKit/GTK, ni una sesión iniciada. La **instalación sin interfaz** te da
solo las piezas que hacen el trabajo:

| Binario | Función |
|---|---|
| `yerdd` | El [demonio](./daemon): proxy, DNS, pools de PHP-FPM, servicios. |
| `yerd` | La [CLI](../reference/cli/): todo lo que puede hacer la app, desde una terminal. |
| `yerd-helper` | El asistente auditado de un solo uso para los pocos [pasos privilegiados](./elevation). |
| `yerd-forward` | Solo macOS: el reenviador de puertos detrás de `sudo yerd elevate ports`. |

Funciona igual que una instalación de escritorio: **sin root**. El demonio se ejecuta
con tu usuario; `sudo` solo aparece en los pasos de configuración de una sola vez.

::: info Plataformas compatibles
Linux **x86-64** y **arm64** con **glibc 2.34 o posterior** y `systemd`
(por ejemplo Ubuntu 22.04, Debian 12, RHEL/Rocky 9, Fedora, Arch o posteriores), y
macOS en **Apple Silicon**. Las distribuciones con musl como Alpine, las glibc más
antiguas (Debian 11, Ubuntu 20.04), los Mac con Intel y Windows no son compatibles. El
script de instalación comprueba la versión de glibc antes de descargar nada.
:::

## Instalación {#install}

Ejecuta el script de instalación como **tu usuario normal** (no como root):

```sh
curl -fsSL https://yerd.app/install.sh | sh
```

El script:

1. Detecta tu sistema operativo y tu arquitectura.
2. Descarga el tarball sin interfaz correspondiente de la última versión **estable**.
3. Comprueba la descarga con el `SHA256SUMS` de la versión.
4. Instala los binarios en `~/.yerd/bin`.
5. Si has vuelto a ejecutar el script para actualizar y el demonio de esta instalación
   está en marcha, lo reinicia con la nueva versión: mediante su unidad systemd `yerd`
   en Linux y en el sitio en macOS. Un demonio que iniciaste a mano en Linux se deja
   en marcha; reinícialo tú.
6. Ejecuta `yerd path install` para que `yerd` (y los shims de `php`/`composer`)
   estén en tu `PATH`. Abre una shell nueva o haz `source` de tu perfil de shell para
   que surta efecto.

Se niega a ejecutarse como root, se niega en Linux sin glibc 2.34+ y se niega si la
app de escritorio ya está instalada
(consulta [Convivencia con la app de escritorio](#coexisting-with-the-desktop-app)).

### Opciones {#options}

Define estas variables de entorno en el lado `sh` de la tubería:

| Variable | Efecto |
|---|---|
| `YERD_VERSION=<tag>` | Instala una versión concreta (por ejemplo `v2.2.0`, o una versión candidata como `v2.2.0-rc.1`; la `v` inicial es opcional) en lugar de la última estable. Las descargas vienen de `files.yerd.app`. |
| `YERD_INSTALL_DIR=<dir>` | Instala en un lugar distinto de `~/.yerd/bin`. Elige un directorio que te pertenezca, para que la autoactualización nunca necesite root. La ruta no puede contener espacios, `%`, `$`, comillas ni barras invertidas (systemd los reescribiría en la línea de comandos del servicio), así que el script la rechaza. |
| `YERD_NO_MODIFY_PATH=1` | No toca tu perfil de shell; añade tú el directorio de instalación al `PATH`. |

```sh
curl -fsSL https://yerd.app/install.sh | YERD_VERSION=v2.2.0 sh
```

::: tip ¿Aún no hay compilación estable sin interfaz?
Sin `YERD_VERSION`, el script solo mira la última versión **estable** y nunca recurre
a una versión candidata. Si esa versión no tiene tarball sin interfaz para tu
plataforma, se detiene y te indica que definas `YERD_VERSION`.
:::

### Instalar a mano {#installing-by-hand}

Cada versión de la [página de versiones](https://github.com/forjedio/yerd/releases)
incluye un tarball por plataforma:

| Plataforma | Tarball |
|---|---|
| Linux (x86-64) | `Yerd_Linux_x86_64_v<ver>.headless.tar.gz` |
| Linux (arm64) | `Yerd_Linux_Arm64_v<ver>.headless.tar.gz` |
| macOS (Apple Silicon) | `Yerd_MacOS_AppleSilicon_v<ver>.headless.tar.gz` |

Cada uno se descomprime en un directorio `yerd/` que contiene los binarios y un pequeño
archivo `yerd-install-receipt`. Compruébalo con `SHA256SUMS` (y, si tienes
[minisign](https://jedisct1.github.io/minisign/), con su `.minisig`) y después copia
el contenido **completo** del directorio, recibo incluido, en un directorio que te
pertenezca:

```sh
tar -xzf Yerd_Linux_x86_64_v<ver>.headless.tar.gz
mkdir -p ~/.yerd/bin
cp yerd/* ~/.yerd/bin/
~/.yerd/bin/yerd path install
```

::: warning Conserva el recibo
`yerd-install-receipt` es la forma en que Yerd sabe que se trata de una instalación
sin interfaz. La autoactualización lo usa para descargar el tarball sin interfaz en
lugar del paquete de la app de escritorio, y `yerd daemon install` se niega a
ejecutarse sin él. Mantenlo junto a los binarios. Sin él, Yerd asume una instalación
de escritorio y `yerd update` se niega a actualizar en lugar de instalar el paquete de
escritorio sobre tus binarios sin interfaz. Reinstala con el script para recuperarlo.
:::

## Ejecutar el demonio como servicio {#run-the-daemon-as-a-service}

La CLI no inicia el demonio por sí sola. Regístralo una vez como servicio y se iniciará
ahora **y en cada arranque**, haya o no alguien con la sesión iniciada.

### Linux {#linux}

```sh
yerd daemon install
```

Con tu usuario (nunca con `sudo`), esto:

- escribe la unidad de usuario de systemd `~/.config/systemd/user/yerd.service`,
- ejecuta `systemctl --user enable --now yerd`,
- activa el **lingering** para tu cuenta (`loginctl enable-linger`), de modo que tus
  servicios de usuario se inician al arrancar y siguen en marcha cuando cierras sesión.

Si ya hay en marcha un `yerdd` que iniciaste a mano, primero se detiene.

Algunas distribuciones solo permiten activar el lingering a un administrador. En ese
caso el comando lo indica; ejecuta la línea que imprime:

```sh
sudo loginctl enable-linger "$USER"
```

Gestiónalo como cualquier servicio de usuario:

```sh
systemctl --user status yerd
journalctl --user -u yerd -f
```

### macOS {#macos}

```sh
sudo ~/.yerd/bin/yerd daemon install
```

Un LaunchAgent de sesión (lo que usa la app de escritorio) no se ejecuta hasta que
alguien inicia sesión en el Mac. Por eso una instalación sin interfaz registra en su
lugar un **LaunchDaemon**: un `/Library/LaunchDaemons/dev.yerd.daemon.plist`
propiedad de root, escrito por el `yerd-helper` auditado, con `UserName` establecido
en **tu usuario**. launchd lo inicia al arrancar, pero `yerdd` sigue ejecutándose con
tu usuario, nunca como root. El `sudo` solo sirve para escribir ese plist, el mismo
modelo que `sudo yerd elevate ports`.

Si sigue en marcha un `yerdd` que iniciaste a mano, el comando se niega. Ejecuta
primero `yerd daemon stop` (con tu usuario, sin `sudo`).

::: tip ¿Por qué la ruta absoluta?
`sudo` restablece `PATH` a un `secure_path` fijo que no incluye `~/.yerd/bin`, así que
`sudo yerd …` no encontrará el binario. Usa la ruta completa en todos los comandos
`sudo` de esta página.
:::

::: warning FileVault bloquea el arranque desatendido
Con FileVault activado (lo predeterminado en los Mac nuevos), un Mac con Apple Silicon
espera a que se desbloquee el disco tras un reinicio, y el demonio no puede iniciarse
hasta entonces. En macOS 26 o posterior con Sesión remota activada, puedes
desbloquearlo a distancia iniciando sesión por SSH. En versiones anteriores de macOS no
se ejecuta nada, ni siquiera SSH, hasta que alguien lo desbloquea en el propio Mac. En
cualquier caso alguien tiene que desbloquearlo, así que para un servidor realmente
desatendido desactiva FileVault. Para mantenerlo activado, reinicia con
`sudo fdesetup authrestart`, que desbloquea el disco una vez para el siguiente arranque.
:::

::: warning Mantén los sitios fuera de las carpetas protegidas
Los controles de privacidad de macOS (TCC) protegen `~/Documents`, `~/Desktop` y
`~/Downloads`. Un demonio en segundo plano no puede mostrar el aviso de "permitir
acceso", así que los sitios en esas carpetas fallan con errores de permisos. Guarda los
proyectos en otro lugar (por ejemplo `~/Sites`) o concede a `yerdd` **Acceso total al
disco** en Ajustes del Sistema → Privacidad y seguridad.
:::

### Iniciar y detener {#start-and-stop}

```sh
yerd daemon stop                     # stop it (it stays down until started)
yerd daemon start                    # Linux
sudo ~/.yerd/bin/yerd daemon start   # macOS: starting a LaunchDaemon needs root
yerd restart daemon                  # restart in place, no sudo on either OS
```

`yerd daemon stop` siempre se ejecuta con tu usuario, sin `sudo`. El servicio se
vuelve a iniciar en el siguiente arranque. En macOS, `sudo … daemon start` solo inicia
un job registrado para esta instalación y tu cuenta; el job de otra instalación no se
toca.

## Configurar PHP y los sitios {#set-up-php-and-sites}

A partir de aquí todo es la CLI de siempre. Un primer uso mínimo:

```sh
yerd install php 8.5
yerd use 8.5
yerd park ~/Sites
yerd status
```

Consulta la [Referencia CLI](../reference/cli/) para el resto.

## Elevación por SSH {#elevation-over-ssh}

`sudo yerd elevate` funciona por SSH, usando la ruta absoluta:

```sh
sudo ~/.yerd/bin/yerd elevate            # trust, resolver, ports
sudo ~/.yerd/bin/yerd elevate ports      # just 80/443
```

Qué hace cada paso se explica en [Elevación y privilegios](./elevation). Algunas
cosas son específicas de los servidores:

- **Puertos en Linux.** `elevate ports` concede a `~/.yerd/bin/yerdd` la capacidad
  `cap_net_bind_service`. Las capacidades de archivo se borran cada vez que se
  reemplaza el binario, así que **tras cada autoactualización** el demonio vuelve a
  `8080`/`8443` hasta que vuelvas a ejecutar `sudo ~/.yerd/bin/yerd elevate ports` y
  después `yerd restart daemon` (la capacidad se aplica la próxima vez que `yerdd`
  se inicia). Si el demonio tenía la capacidad antes de la actualización, el
  actualizador te lo recuerda.
- **Directorios personales `nosuid`.** Si `/home` está montado con `nosuid`, el kernel
  ignora ahí las capacidades de archivo y el demonio se queda en `8080`/`8443`. O
  te conformas con los puertos altos, o instalas en un directorio de un sistema de
  archivos sin `nosuid` usando `YERD_INSTALL_DIR`.
- **La confianza en la CA en macOS necesita una sesión local.** Desde macOS 11, confiar
  en un certificado abre un diálogo de confirmación, y una sesión SSH no tiene pantalla
  en la que mostrarlo. Por eso `elevate trust` no puede completarse ahí. Esto solo
  afecta a las peticiones HTTPS hechas *en el propio servidor*. Confía en la CA una vez
  desde una sesión local o de Compartir pantalla, u omítelo.

### Acceder a los sitios desde otras máquinas {#reaching-sites-from-other-machines}

A un servidor sin interfaz se suele acceder con el navegador desde otra máquina. Usa
[Compartir en LAN](../reference/cli/lan) para exponer los sitios `.test` a tu red, y
`yerd remote-setup` para que cada dispositivo cliente confíe en la CA de Yerd y
resuelva `.test`. Así los clientes obtienen HTTPS sin avisos del navegador, confíe en
lo que confíe el propio servidor.

## Actualizar {#updating}

```sh
yerd update          # check
yerd update --yes    # download, verify, install, restart
```

Una instalación sin interfaz se actualiza **en el sitio**. El demonio descarga el
tarball sin interfaz para tu plataforma y comprueba su SHA-256 y su firma minisign. La
CLI vuelve a comprobar la firma, sustituye cada binario de forma atómica en tu
directorio de instalación (guardando una copia de seguridad y revirtiendo si algún paso
falla) y reinicia el demonio. Si una versión más reciente añade un archivo al tarball,
se instala junto al resto. Tu directorio de instalación es tuyo, así que no se
necesita `sudo`. Los canales (`--edge`/`--stable`) funcionan como se describe en
[Autoactualización](../reference/cli/update).

En Linux, si usas los puertos 80/443, ejecuta después `sudo ~/.yerd/bin/yerd elevate ports`
y luego `yerd restart daemon` ([por qué](#elevation-over-ssh)).

## Convivencia con la app de escritorio {#coexisting-with-the-desktop-app}

Ejecuta **o bien** una instalación sin interfaz **o bien** la app de escritorio en una
máquina, no ambas. Comparten el mismo demonio, socket y configuración, así que Yerd se
niega a mezclarlas en lugar de adivinar:

- `install.sh` se niega cuando `Yerd.app` está en `/Applications` o
  `~/Applications` (macOS), o cuando existe `/usr/bin/yerdd` (Linux).
- `yerd daemon install` se niega cuando la app de escritorio o el registro de su
  demonio están presentes.
- `yerd update` se niega si la CLI que ejecutaste y el demonio pertenecen a
  instalaciones distintas, y te indica qué `yerd` usar.

Para cambiar, [desinstala](#uninstall) una antes de instalar la otra.

## Desinstalación {#uninstall}

```sh
sudo ~/.yerd/bin/yerd uninstall
```

Igual que una desinstalación de escritorio, esto detiene el demonio y elimina tu
configuración, tus datos y los binarios de `~/.yerd/bin`, recibo incluido. En Linux
también elimina la unidad de usuario de systemd `yerd`. Ejecutarlo con `sudo` también
revierte los cambios de `elevate` y, en macOS, elimina el LaunchDaemon
`dev.yerd.daemon`.

En Linux puedes ejecutar `yerd uninstall` sin `sudo`. Elimina todo lo que puede e
imprime los comandos para que reviertas tú los cambios de `elevate`. En macOS, una vez
que `yerd daemon install` ha registrado el LaunchDaemon, la desinstalación **requiere**
`sudo`. Sin él, el comando se niega antes de cambiar nada, porque launchd seguiría
reiniciando el demonio mientras se borran sus archivos.

En Linux, el lingering se deja activado, porque otros servicios de usuario pueden
depender de él. Desactívalo tú si nada más lo necesita:

```sh
sudo loginctl disable-linger "$USER"
```

Consulta la [referencia de Desinstalar](../reference/cli/uninstall) para ver la lista completa.
