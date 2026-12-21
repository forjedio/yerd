# Control del demonio {#daemon-control}

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd restart daemon` | Reinicia el propio demonio. | `yerd restart daemon` |
| `yerd daemon install` | Registra el demonio para que arranque con el sistema y lo inicia ahora (solo en [instalaciones sin interfaz](../../guide/headless)). | `yerd daemon install` |
| `yerd daemon start` | Inicia el demonio registrado. | `yerd daemon start` |
| `yerd daemon stop` | Detiene el demonio en ejecución. | `yerd daemon stop` |

## `restart daemon` {#restart-daemon}

```sh
yerd restart daemon
```

::: warning Advertencia
`yerd restart daemon` interrumpe brevemente todos los sitios, y también este mismo comando, ya que es un cliente del demonio que está reiniciando.
:::

`yerd update --yes` (consulta [Autoactualización](./update)) también reinicia el demonio, como último paso de la instalación de una nueva versión de Yerd; ese reinicio pasa por el mismo mecanismo de servicio del sistema operativo que `restart daemon`, no por un proceso `yerdd` nuevo iniciado desde cero.

## `daemon install|start|stop` {#daemon-install-start-stop}

Con la aplicación de escritorio, es la aplicación la que registra y controla el demonio (consulta [El demonio](../../guide/daemon) para ver cómo se lanza y supervisa `yerdd`, y la [página del binario yerdd](/developer/binaries/yerdd) para los detalles internos). Una [instalación sin interfaz](../../guide/headless) no tiene aplicación, así que estos tres comandos locales hacen ese mismo trabajo. No hablan con el demonio, así que funcionan mientras está detenido.

```sh
# Linux: as your user, never with sudo
yerd daemon install
yerd daemon stop
yerd daemon start

# macOS: install and start need root (the job is a system LaunchDaemon)
sudo ~/.yerd/bin/yerd daemon install
yerd daemon stop
sudo ~/.yerd/bin/yerd daemon start
```

| Verbo | Linux | macOS |
| --- | --- | --- |
| `install` | Escribe la unidad de usuario de systemd `yerd.service` (en `$XDG_CONFIG_HOME/systemd/user` o `~/.config/systemd/user`), ejecuta `systemctl --user enable --now yerd` y activa lingering para que arranque con el sistema sin que nadie haya iniciado sesión. Detiene antes un `yerdd` iniciado a mano y lo vuelve a iniciar si falla el registro de la unidad. Se niega a ejecutarse con `sudo`. Cuando la configuración del sistema proporciona `/etc/systemd/user/yerd.service`, no escribe ninguna unidad de usuario: elimina la que Yerd escribió antes y habilita e inicia la unidad del sistema. Una unidad que hayas modificado se conserva y, como oculta la unidad del sistema, es la que se habilita e inicia (consulta [Una unidad de la configuración del sistema](../../guide/daemon#a-unit-from-the-system-configuration)). | Ejecútalo con `sudo`. Hace que `yerd-helper` escriba `/Library/LaunchDaemons/dev.yerd.daemon.plist` (propiedad de root, `UserName` = tú) y lo cargue, para que arranque ahora y con el sistema como tu usuario. Se niega mientras haya un `yerdd` iniciado a mano en ejecución. |
| `start` | Inicia el servicio de usuario `yerd`. | Ejecútalo con `sudo`: recarga el LaunchDaemon, lo que lo inicia. Se niega si el trabajo registrado ejecuta un `yerdd` distinto o con otra cuenta, en lugar de apropiárselo. Sin `sudo` y antes de `install`, se niega y te remite a `sudo <path>/yerd daemon install`. |
| `stop` | Detiene el demonio. Sigue detenido hasta que se inicie o hasta el siguiente arranque. | Igual. Ejecútalo sin `sudo`. |

Usa la ruta absoluta con `sudo`: su `secure_path` no incluye `~/.yerd/bin`.

`yerd daemon install` solo se ejecuta desde una instalación sin interfaz (una con un `yerd-install-receipt` junto a los binarios). Se niega, sin cambiar nada, cuando:

- el `yerd` que ejecutaste pertenece a la aplicación de escritorio, que gestiona el demonio por sí misma;
- está presente la aplicación de escritorio (en `/Applications` o `~/Applications`) o su registro del demonio (un agente de launchd cargado o su plist);
- en macOS, el LaunchDaemon ya está registrado para otra cuenta;
- en Linux, `yerd.service` ya existe en tu directorio de unidades y ejecuta un `yerdd` distinto, o no lo escribió Yerd (una unidad que escribió Yerd se elimina en su lugar cuando la configuración del sistema proporciona la unidad);
- en Linux, la ruta de instalación contiene espacios en blanco, `%`, `$`, comillas o barras invertidas (el `ExecStart=` de systemd la reescribiría), así que vuelve a instalar con `YERD_INSTALL_DIR` apuntando a una ruta sencilla;
- en Linux, no se puede contactar con ningún gestor de usuario de systemd o no se puede escribir en el directorio de unidades. Esto se comprueba antes de detener un demonio en ejecución, así que este sigue funcionando.

No existe `daemon uninstall`: [`yerd uninstall`](./uninstall) elimina el registro junto con todo lo demás.

| Código de salida | Significado |
| --- | --- |
| `0` | Hecho. |
| `1` | Falló el gestor de servicios. Un fallo de `yerd-helper` (macOS) sale con el propio código del helper. |
| `64` | Se ejecutó `stop` (o `start` en Linux) con `sudo`. |
| `75` | El demonio no terminó a tiempo (`stop`, o el demonio iniciado a mano que `install` detiene en Linux). |
| `77` | Necesita root (`install`/`start` en macOS sin `sudo`), o no debe ser root (`install` en Linux con `sudo`). |
| `78` | No es una instalación sin interfaz, una instalación o un registro de la aplicación de escritorio lo impide, el trabajo de macOS pertenece a otra instalación o cuenta, todavía no hay ningún trabajo registrado (`start` en macOS), o el registro en Linux no puede seguir adelante (un carácter no admitido en la ruta, no hay gestor de usuario de systemd, no se puede escribir en el directorio de unidades). |
