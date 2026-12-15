# Desinstalar {#uninstall}

`uninstall` tiene dos formas: quitar un único **componente** o quitar **el propio yerd**.

| Comando | Descripción |
| --- | --- |
| `yerd uninstall php <VERSION>` | Desinstala una versión de PHP (elimina sus archivos; se bloquea si algún sitio la usa). Consulta [PHP](./php). |
| `yerd uninstall tool <ID>` | Desinstala una herramienta de desarrollo (`composer`, `node`, `bun`, `pnpm`, `laravel`, `wp-cli`, `cloudflared`, `ngrok`, `zrok`). `cloudflared` se rechaza mientras haya algún túnel en ejecución y conserva tu inicio de sesión de Cloudflare y tus túneles. Consulta [Herramientas](./tooling). |
| `yerd uninstall` | **Desinstalación completa**: elimina yerd por completo de esta máquina. |
| `yerd uninstall --yes`, `-y` | Desinstalación completa sin la pregunta de confirmación (para scripts o la aplicación de escritorio). |

Las formas de componente (`php` / `tool`) pasan por el demonio y se documentan en sus propias páginas. El resto de esta página trata el **`yerd uninstall` a secas**: la desinstalación completa del propio yerd.

## Desinstalación completa {#full-uninstall}

`yerd uninstall` sin subcomando elimina todo lo que yerd ha puesto en la máquina. Es **local** (no pasa por el demonio; detiene el demonio como parte del desmontaje) y **pide confirmación** antes de tocar nada.

```sh
sudo yerd uninstall          # recommended: also reverts the elevate system changes
yerd uninstall               # without root: removes everything except the elevate changes
yerd uninstall --yes         # skip the prompt (non-interactive)
```

Elimina, por este orden:

1. **Los cambios en el sistema de [`elevate`](./elevation)**: la CA del almacén de confianza del sistema, todas las entradas de resolvedor DNS de Yerd (la del TLD configurado y cualquiera que haya quedado de un TLD anterior) y (en macOS) los reenviadores de puertos de launchd, además de cualquier redirección antigua de `pf` que haya dejado una versión anterior de Yerd. **Solo como root**: consulta [Ejecútalo con `sudo`](#run-it-with-sudo).
2. **El demonio**: detiene y desactiva el servicio por usuario (systemd `--user` / launchd) y termina el `yerdd` en ejecución (que a su vez detiene sus pools de PHP-FPM y los servicios gestionados).
3. **La entrada del PATH**: quita el bloque de yerd de los archivos de inicio de tu shell (el mismo bloque que gestiona [`yerd path`](./tooling)).
4. **Configuración, datos y caché**: la configuración `yerd.toml`, las versiones de PHP instaladas, las herramientas de desarrollo, las descargas, la CA local y el directorio del socket de ejecución.
5. **Los binarios**: `yerd`, `yerdd`, `yerd-helper` y (en macOS) `yerd-forward`. Una instalación desde paquete se deja a tu gestor de paquetes (`sudo apt purge yerd` en Debian/Ubuntu, `sudo pacman -R yerd` en Arch, `sudo dnf remove yerd` en Fedora): yerd nunca hace `rm` de archivos gestionados por paquetes.

Cuando algo no se puede eliminar automáticamente, se lista al final como resto para que lo gestiones a mano.

## Instalaciones sin interfaz {#headless-installs}

En una [instalación sin interfaz](../../guide/headless), ejecútalo con la ruta absoluta, ya que `sudo` no encontrará `~/.yerd/bin` en su `PATH`:

```sh
sudo ~/.yerd/bin/yerd uninstall
```

Además de los pasos anteriores:

- **macOS:** con `sudo`, el helper elimina primero el LaunchDaemon de arranque que registró `yerd daemon install` (`system/dev.yerd.daemon`, `/Library/LaunchDaemons/dev.yerd.daemon.plist`). Si eso falla, la desinstalación se detiene ahí (sale con `1`) sin eliminar nada más, para que el helper siga disponible para reintentarlo. Sin root no puede eliminar el trabajo, y launchd reiniciaría un demonio terminado, así que `yerd uninstall` se niega de entrada (sale con `77`, sin cambiar nada) y te dice que ejecutes `sudo <path>/yerd uninstall`.
- **Linux:** la unidad de usuario de systemd `yerd` se detiene, se desactiva y se elimina igual que la de la aplicación de escritorio, desde donde la haya cargado systemd (se le pregunta antes de desactivarla, para encontrar un `$XDG_CONFIG_HOME` personalizado incluso con `sudo`), `$XDG_CONFIG_HOME/systemd/user` (si está definido) y `~/.config/systemd/user`. Un archivo de unidad que no se puede eliminar aparece en el resumen. Lingering se deja activado, porque otros servicios de usuario pueden depender de él; el comando te lo recuerda, y `sudo loginctl disable-linger <user>` lo desactiva.
- El `yerd-install-receipt` se elimina junto con los binarios, igual que cualquier otro archivo `yerd-*` que haya añadido allí una actualización posterior, y también el directorio de instalación (`~/.yerd/bin`) una vez vacío. Los archivos sin el prefijo `yerd-` no se tocan, así que un `YERD_INSTALL_DIR` compartido conserva tus propios archivos.

## Ejecútalo con `sudo` {#run-it-with-sudo}

Los cambios de `elevate` (almacén de confianza, resolvedor, puertos) necesitan root para revertirse, y **no se pueden revertir una vez desinstalado yerd**, porque el binario `yerd-helper` ya no está. Por tanto:

- **`sudo yerd uninstall`** revierte esos cambios en el sistema y después elimina todo lo demás (resuelto para tu usuario real, incluso con `sudo`).
- **`yerd uninstall`** (sin root) imprime una advertencia clara, lista los comandos manuales exactos para deshacer más tarde los cambios en el sistema y después elimina todo lo demás.

::: tip Deshaz antes la elevación, o simplemente usa sudo
Si empezaste sin root, lo más sencillo es ejecutar `sudo yerd uninstall` para que los cambios de confianza, resolvedor y puertos se limpien automáticamente. Si no, sigue los pasos manuales que se imprimen (incluyen tu TLD y la huella de la CA para que la CA restante siga siendo identificable). Consulta [Elevación y privilegios](../../guide/elevation).
:::

## Confirmación y uso no interactivo {#confirmation-non-interactive-use}

Se te pedirá confirmación antes de eliminar nada. Pasa `--yes` (`-y`) para omitir la pregunta en scripts. Sin TTY y sin `--yes`, el comando se niega en lugar de destruir nada en silencio.

## Compatibilidad de plataformas {#platform-support}

La desinstalación completa es compatible con **macOS** y **Linux**. La propia aplicación de escritorio (el `.app` / `.deb` / `.pkg.tar.zst` / `.rpm`) se elimina de la forma habitual en tu plataforma: arrastrándola a la Papelera en macOS, o con `sudo apt purge yerd` (Debian/Ubuntu) / `sudo pacman -R yerd` (Arch) / `sudo dnf remove yerd` (Fedora) en Linux.

## Consulta también {#see-also}

- [Elevación](./elevation): los cambios de `elevate` / `unelevate` que la desinstalación completa revierte con `sudo`.
- [PHP](./php) y [Herramientas](./tooling): las formas de componente `uninstall php` / `uninstall tool`.
- [Primeros pasos → Desinstalar](../../guide/getting-started#uninstall).
