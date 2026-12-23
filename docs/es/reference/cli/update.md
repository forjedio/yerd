# Autoactualización {#self-update}

El comando `yerd update` a secas (sin subcomando) busca, y opcionalmente instala,
una versión más reciente del propio Yerd. `yerd update php` es otro comando, que
actualiza una versión de PHP instalada; consulta [PHP](./php).

| Comando | Descripción |
| --- | --- |
| `yerd update` | Busca una versión más reciente de Yerd en tu canal configurado e informa de ella. No instala nada. |
| `yerd update --yes` | Busca y después descarga, verifica e instala la actualización, y reinicia el demonio. |
| `yerd update --edge` / `--stable` | Busca (o, con `--yes`, aplica) en el canal edge o stable solo en esta ejecución. |
| `yerd update --edge --yes` / `--stable --yes` | Además guarda el canal indicado como tu valor por defecto. |
| `yerd update --yes --force` | Permite volver a una versión anterior (p. ej. pasar de una preversión más reciente de vuelta a stable). |

```sh
yerd update                    # check only, using your saved channel
yerd update --edge              # check against edge, without changing your saved channel
yerd update --yes               # check and install on your saved channel
yerd update --edge --yes        # switch to (and install from) the edge channel
```

## Canales {#channels}

Yerd publica dos canales de versiones, guardados como `update_channel` en
[`yerd.toml`](../configuration) (`"stable"` por defecto):

- **`stable`**: la versión publicada más alta que no es una preversión.
- **`edge`**: la versión publicada más alta, incluidas preversiones y versiones
  candidatas.

`--edge`/`--stable` sustituyen el canal guardado **solo en esa invocación**.
Añade `--yes` y la sustitución pasa también a ser el nuevo valor guardado por
defecto: una ejecución que solo comprueba (sin `--yes`) nunca toca tu
preferencia guardada, pero imprime un recordatorio de que está mostrando un canal
distinto del que usará la próxima vez.

El canal stable nunca instala una **versión anterior**: si ejecutas una
preversión que ya es más reciente que la última stable, `yerd update --yes` (sin
`--edge`) informa de que vas por delante de stable y no cambia nada. `--force`
(que requiere `--yes`) es la vía de escape para ese caso, aunque la vuelta
automática a una versión anterior todavía no está implementada; por ahora solo lo
indica.

## Qué hace `--yes` {#what-yes-does}

1. Guarda la sustitución de canal, si se indicó `--edge`/`--stable`.
2. Pide al demonio que compruebe el canal (`yerd_ipc::Request::CheckUpdate`). Si
   no hay nada disponible, lo informa y sale con `0`: no se descarga nada.
   Si los datos del servidor de actualizaciones no coinciden con su firma (por
   ejemplo, un nodo de la CDN que aún no tiene una versión), indica que no pudo
   verificar la información de actualización y sale con `1` sin descargar nada.
   Vuelve a intentarlo en unos minutos.
3. Si no, pide al demonio que descargue y verifique el artefacto de la versión
   de destino (`Request::StageUpdate`): el demonio descarga el recurso
   específico de la plataforma (`.app.tar.gz` en macOS,
   `.deb`/`.pkg.tar.zst`/`.rpm` en Linux, o el `.headless.tar.gz` en una
   [instalación sin interfaz](../../guide/headless)), comprueba su SHA-256 con
   el manifiesto `SHA256SUMS` de la versión y verifica una firma minisign
   separada (el recurso `<artifact>.minisig`, con un `<artifact>.sig` antiguo
   aceptado como alternativa) con una clave pública integrada.
4. Vuelve a verificar la firma localmente una segunda vez (cerrando el intervalo
   entre la verificación del demonio y la instalación), después instala el
   artefacto y reinicia el demonio para que vuelva a arrancar con la nueva
   versión.

`--yes` no es compatible con `--json`: la ruta de aplicación es una salida de
progreso interactiva, no una única respuesta estructurada.

::: warning Dónde debe estar Yerd
En macOS, la aplicación de escritorio solo se autoactualiza cuando está
instalada en `/Applications/Yerd.app` y puedes escribir en esa ubicación. Las
instalaciones en otros sitios (p. ej. una compilación de desarrollo) se rechazan
con un error claro en lugar de fallar en silencio. Una [instalación sin
interfaz](#headless-installs) no tiene paquete de aplicación y actualiza sus
binarios en su sitio, dondequiera que los hayas instalado.
:::

## Instalaciones sin interfaz {#headless-installs}

Una [instalación sin interfaz](../../guide/headless) se reconoce por el archivo
`yerd-install-receipt` que hay junto a sus binarios. El demonio lo lee y prepara
el tarball sin interfaz para tu plataforma
(`Yerd_<OS>_<Arch>_v<ver>.headless.tar.gz`) en lugar del paquete de la
aplicación de escritorio, con las mismas comprobaciones de SHA-256 y minisign.
Después, la CLI:

1. Toma el bloqueo de actualización del directorio de instalación (una segunda
   actualización que se ejecute a la vez se detiene sin cambiar nada), copia el
   tarball a un directorio de preparación dentro de tu directorio de
   instalación, vuelve a comprobar la firma de la copia y desempaqueta esa
   copia. Después comprueba que el resultado contiene los archivos necesarios
   (`yerd`, `yerdd`, `yerd-helper`, `yerd-forward` en macOS, y un recibo que
   diga `headless`). Los archivos adicionales que añada una versión más reciente
   también se aceptan e instalan, siempre que cada uno sea un archivo regular
   normal directamente dentro de `yerd/` cuyo nombre sea `yerd-` seguido de al
   menos un carácter más, que use solo letras ASCII, dígitos, `.`, `_` y `-`, y
   que no contenga `.yerd-old-` (reservado para copias de seguridad).
   Cualquier otra cosa (enlaces simbólicos, directorios, nombres ocultos o
   anidados, otros caracteres) hace que se rechace el archivo entero.
2. Sustituye cada archivo con un renombrado atómico, conservando una copia de
   seguridad hasta que todos los archivos estén en su sitio; si falla cualquier
   paso, se restauran los archivos ya sustituidos y se eliminan los recién
   añadidos. Si falla la propia restauración, el error lo indica y nombra las
   copias de seguridad que quedan en disco.
3. Reinicia el demonio: en Linux mediante el servicio de usuario de systemd
   `yerd` (o una alternativa de detener e iniciar), en macOS con un reinicio en
   el sitio, igual que `yerd restart daemon`, ya que el LaunchDaemon del sistema
   no se puede reiniciar sin root. Si el demonio no está en ejecución, la nueva
   versión arranca con él la próxima vez. Si el reinicio falla, el comando sale
   con `1` e indica que los nuevos archivos están instalados (no se revierte
   nada); ejecuta `yerd restart daemon` para cargarlos.

No hace falta `sudo`: el directorio de instalación es tuyo. En Linux, sustituir
`yerdd` le quita su capacidad de puertos. Si usas los puertos 80/443, ejecuta
`sudo ~/.yerd/bin/yerd elevate ports` y después
`~/.yerd/bin/yerd restart daemon`: la capacidad solo se aplica la próxima vez que
arranca `yerdd`. Si instalaste en otro lugar con `YERD_INSTALL_DIR`, usa el
`yerd` de ese directorio en ambos comandos. El actualizador imprime los dos
comandos con la ruta de tu instalación cuando `yerdd` tenía la capacidad, o
cuando `getcap` no puede saberlo.

La CLI también se niega, antes de cambiar nada, cuando el demonio pertenece a una
instalación sin interfaz distinta de la del `yerd` que ejecutaste: o bien el
demonio en ejecución informa de un directorio distinto junto con la
actualización preparada, o bien el servicio del demonio registrado (el
`ExecStart=` de la unidad de systemd, o el programa del LaunchDaemon de macOS)
ejecuta un `yerdd` de otro directorio. Actualizar los archivos de esta
instalación dejaría ese demonio en su versión antigua.

En Linux, una unidad en `~/.config/systemd/user` es el servicio registrado, ya
que oculta la que proporciona la configuración del sistema. Sin ella, la
comprobación usa `/etc/systemd/user/yerd.service` a través del comando que
systemd ha cargado (`systemctl --user show yerd`), así que un drop-in que
reemplaza `ExecStart=` cuenta. Una ruta registrada que es un enlace simbólico
al `yerdd` de esta instalación pasa la comprobación. La unidad del sistema no
se comprueba cuando no responde ningún gestor de usuario de systemd, o cuando
su comando no es una ruta simple a `yerdd` (un envoltorio como `env`), porque
no hay nada con qué compararla.

La CLI se niega a aplicar una actualización que pertenece al otro tipo de
instalación: a un `yerd` de la aplicación de escritorio que habla con un demonio
sin interfaz se le indica que ejecute el `yerd update --yes` de la instalación
sin interfaz, y a un `yerd` sin interfaz que habla con el demonio de la
aplicación de escritorio se le indica que use el actualizador de la aplicación.
En Linux, las rutas de paquete (`dpkg`/`pacman`/`rpm`) también se niegan a
ejecutarse salvo que el propio `yerd` esté donde lo pone un paquete:
`/usr/bin/yerd`, o la alternativa `/usr/lib/<dir>/yerd` del paquete de Debian.
Una instalación desde tarball nunca instala el paquete de escritorio. Un recibo
que Yerd no puede leer o no reconoce es un error, no una alternativa: vuelve a
instalar con el [script de instalación](../../guide/headless#install).

## Compatibilidad de plataformas {#platform-support}

| Plataforma | Mecanismo de instalación |
| --- | --- |
| macOS (Apple Silicon) | Extrae el `.app.tar.gz`, lo sustituye en `/Applications` y reinicia el demonio mediante `launchctl kickstart -k`. |
| Linux (compilación `.deb`) | Reinstala mediante `dpkg -i`, elevando con `pkexec` si hace falta; reinicia el demonio mediante `systemctl --user restart` (o una alternativa de detener e iniciar si no hay instancia de usuario de systemd). |
| Linux (compilación `.pkg.tar.zst` de Arch) | Reinstala mediante `pacman -U`, con la misma elevación y el mismo reinicio que la compilación `.deb`. |
| Linux (compilación `.rpm` de Fedora) | Reinstala mediante `rpm -U --oldpackage`, con la misma elevación y el mismo reinicio que la compilación `.deb`. |
| Instalación sin interfaz (Linux x86-64/arm64, macOS Apple Silicon) | Sustituye los binarios desde el `.headless.tar.gz` en su sitio, sin elevación; reinicia el demonio como se describe [más arriba](#headless-installs). |
| macOS Intel, otras plataformas | No se publica ningún artefacto de autoactualización; `yerd update` informa de que no hay nada disponible. |

## Consulta también {#see-also}

- [PHP](./php): el comando `yerd update php [VERSION]`, que no tiene relación con este.
- [Referencia de configuración](../configuration): la clave guardada `update_channel`.
- [yerd-update](/developer/crates/yerd-update): la lógica de resolución de canales y de selección y verificación de artefactos.
- [yerd-service-ctl](/developer/crates/yerd-service-ctl): el paso de reinicio del demonio del aplicador.
- [Control del demonio](./daemon): el comando aparte `yerd restart daemon`.
