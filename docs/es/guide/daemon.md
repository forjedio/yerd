# El demonio {#the-daemon}

`yerdd` es un proceso en segundo plano, sin privilegios y por usuario, que posee todo lo que Yerd hace en tiempo de ejecución: el proxy inverso que responde a las peticiones `.test`, el servidor DNS integrado para `*.test` y los pools de PHP-FPM supervisados. La CLI `yerd` y la app de escritorio son clientes ligeros que hablan con él por un socket local; nunca reimplementan su lógica.

::: info Una única fuente de verdad
El demonio posee la configuración y la tabla de enrutamiento activa. Cuando ejecutas `yerd link` o `yerd secure`, la CLI envía una petición, el demonio la valida, la guarda en `yerd.toml` y sustituye su enrutador en memoria. Así, la CLI y la interfaz gráfica no pueden discrepar. Consulta [Sitios](./sites) y el [IPC Protocol](/developer/ipc-protocol).
:::

Para la arquitectura interna (conexión de tareas, canal de apagado, orden de los bloqueos), consulta [yerdd internals](/developer/binaries/yerdd).

## Lo que posee el demonio {#what-the-daemon-owns}

`yerdd serve` levanta y supervisa:

| Subsistema | Qué hace |
|---|---|
| Proxy inverso | Un proxy `hyper` + `tokio-rustls` en los puertos HTTP/HTTPS, que enruta cada host `.test` a su sitio y su pool de PHP. Consulta [HTTPS y certificados](./https). |
| Servidor DNS | Un resolvedor solo de loopback que responde a `*.test`. Consulta [DNS y dominios .test](./dns). |
| Pools de PHP-FPM | Un pool supervisado por cada versión de PHP instalada, iniciado bajo demanda. Consulta [Versiones de PHP](./php-versions). |
| Servidor IPC | Una escucha en un socket Unix para la CLI y la app de escritorio. Consulta [la app de escritorio](./desktop-app). |
| Comprobador de actualizaciones | Busca nuevas versiones de parche de PHP cada 12 horas (y nuevos parches de Node con el mismo temporizador, mientras haya alguna versión de Node instalada), y nuevas versiones de Yerd aproximadamente cada 4 horas (se comprueba de inmediato si está desfasado cuando se abre la app de escritorio). Solo notifica: nunca instala nada. |
| CA local | Carga (o en el primer arranque genera) la autoridad de certificación local que se usa para emitir los certificados por sitio. |

Todo esto se ejecuta como tú, nunca como root. Las únicas operaciones que necesitan privilegios (confiar en la CA, configurar el resolvedor del sistema, conceder la capacidad de puertos) las gestiona una sola vez un asistente auditado aparte. Consulta [Elevación y privilegios](./elevation).

## Ejecutar el demonio {#running-the-daemon}

Hay un único comando, `serve`, que se ejecuta en primer plano.

```sh
yerdd serve
```

Dos opciones:

| Opción | Efecto |
|---|---|
| `-v`, `--verbose` | Aumenta el nivel de detalle. `-v` es debug, `-vv` es trace. Se puede repetir. |
| `-c`, `--config <PATH>` | Usa un archivo de configuración en una ruta personalizada en lugar del `yerd.toml` predeterminado. |

```sh
# Debug logging and a custom config
yerdd serve -v --config ~/my-yerd.toml
```

Ejecutar `yerdd` sin subcomando equivale a `yerdd serve` con los valores predeterminados.

::: tip Normalmente no ejecutas yerdd a mano
En una instalación típica, deja que la app (o el gestor de servicios de tu sistema operativo) lo mantenga en marcha (ver abajo). La forma `yerdd serve &` a secas es útil para ejecutarlo desde el código fuente y para depurar, y en ese caso vincula `8080`/`8443`.
:::

### La CLI no lo inicia automáticamente {#the-cli-does-not-auto-start-it}

La CLI `yerd` es un cliente puro. Si el demonio no está en marcha, los comandos fallan enseguida en lugar de lanzarlo en silencio:

```text
daemon not running - start `yerdd`
```

Inicia `yerdd` (con tu gestor de servicios o con `yerdd serve &`) antes de usar la CLI. `yerd doctor` también señala un demonio detenido. Consulta [Diagnóstico](./diagnostics).

## Inicio automático {#autostart}

Cómo se configura el inicio automático depende de tu plataforma y de si instalaste la app de escritorio o la [instalación sin interfaz](./headless). Las secciones siguientes describen la app de escritorio; una instalación sin interfaz registra el demonio por sí misma con `yerd daemon install` (consulta [Instalaciones sin interfaz](#headless-installs)).

::: tip Iniciar el demonio desde la app tiene un límite de tiempo
Cuando la app de escritorio inicia el demonio (al iniciar sesión o con el botón Iniciar de la bandeja), limita la llamada al servicio subyacente a 15 segundos. Una llamada a `launchctl` o `systemctl` atascada no puede colgar la app indefinidamente; pasado ese tiempo, la app informa de que se agotó el tiempo en lugar de quedarse girando para siempre.
:::

### Linux: servicio de usuario de systemd {#linux-systemd-user-service}

Yerd usa una unidad `--user` de systemd llamada `yerd`. La app la escribe en `~/.config/systemd/user/yerd.service` cuando inicias el demonio o activas "Ejecutar el demonio de Yerd al iniciar sesión"; no la instalas a mano. Tiene este aspecto:

```ini
[Unit]
Description=Yerd local PHP development daemon

[Service]
Type=simple
ExecStart=/usr/bin/yerdd serve
Restart=on-failure

[Install]
WantedBy=default.target
```

Actívala e iníciala como tu usuario (nunca con `sudo`):

```sh
systemctl --user daemon-reload      # only for a freshly-dropped unit
systemctl --user enable --now yerd
```

`Restart=on-failure` vuelve a levantar el demonio tras un fallo, pero no tras una salida limpia (p. ej. una detención deliberada).

::: tip Mantenerlo en marcha tras cerrar sesión
Un servicio de usuario se detiene cuando termina tu última sesión, salvo que esté activado el lingering:

```sh
loginctl enable-linger "$USER"
```
:::

::: info Vincular 80/443 sin privilegios
En una instalación por paquete en Linux (el post-install del `.deb` o el scriptlet `.install` del paquete de Arch), ese paso concede a `yerdd` la capacidad `cap_net_bind_service` para que el demonio sin privilegios pueda vincular 80/443, y la vuelve a aplicar en cada actualización (el gestor de paquetes sustituye el binario, lo que borra las capacidades del archivo). Sin la capacidad, el demonio recurre a `8080`/`8443` y `yerd doctor` te lo indica. Consulta [Elevación y privilegios](./elevation).
:::

#### Una unidad de la configuración del sistema {#a-unit-from-the-system-configuration}

Si existe `/etc/systemd/user/yerd.service` (lo proporciona un administrador o un sistema declarativo como NixOS), Yerd usa esa unidad. La app no escribe la suya, porque una unidad en `~/.config/systemd/user` la ocultaría. Cuando inicias el demonio desde la app o ejecutas `yerd daemon install`, Yerd también elimina una unidad que escribió allí antes, pero conserva una que hayas modificado.

Una unidad que hayas modificado sigue ocultando la unidad del sistema, así que systemd no ejecuta `/etc/systemd/user/yerd.service`. La app no gestiona tu unidad: su ajuste **Ejecutar el demonio de Yerd al iniciar sesión** sigue siendo de solo lectura, y activas o desactivas la unidad con `systemctl --user`. Para usar la unidad del sistema, elimina o mueve `~/.config/systemd/user/yerd.service` y luego recarga systemd y reinicia el demonio:

```sh
systemctl --user daemon-reload
systemctl --user restart yerd
```

Mientras systemd ejecuta la unidad del sistema, la configuración del sistema decide si el demonio se inicia al iniciar sesión (en NixOS, mediante `wantedBy`), así que el ajuste **Ejecutar el demonio de Yerd al iniciar sesión** de la app es de solo lectura. `yerd daemon install` es distinto: ejecuta `systemctl --user enable --now yerd`. Si la sección `[Install]` de la unidad la vincula a un target de inicio de sesión (por ejemplo `WantedBy=default.target`, o `RequiredBy=` con un target así), esto hace que el demonio se inicie al iniciar sesión con tu usuario. Si la unidad no tiene una línea así (las unidades de NixOS no tienen sección `[Install]`), el comando solo inicia el demonio.

Cuando cada versión de Yerd se instala en un directorio nuevo, define también en la unidad `YERD_CLI` con una ruta que no cambie, como `/run/current-system/sw/bin/yerd`. Los comandos gestionados `php`, `node` y `composer` enlazan entonces a esa ruta, así que siguen funcionando después de eliminar una versión antigua. Debe ser una ruta absoluta a un archivo existente llamado `yerd`. Si no, el demonio registra una advertencia y los enlaza al `yerd` que está junto a `yerdd`.

### macOS {#macos}

La app **incluye el demonio** y lo registra como agente en segundo plano de **`SMAppService`**, así que aparece como **Yerd** en Ajustes del Sistema → General → Ítems de inicio → Permitir en segundo plano (atribuido a la app, con su icono, no al equipo de firma). Gestiónalo desde **Ajustes → "Ejecutar el demonio de Yerd al iniciar sesión"** en la app; Iniciar/Detener/Reiniciar del menú de la bandeja controlan el proceso en marcha durante la sesión actual.

::: tip Primera aprobación
La primera vez que el demonio se registra, puede que macOS te pida activar Yerd en Ítems de inicio. La app muestra un aviso con un botón que te lleva directamente ahí. Un LaunchAgent se ejecuta como tu usuario, en línea con el modelo sin root de Yerd.
:::

::: info Autorreparación tras una actualización
Una actualización de la app, manual o automática, sustituye todo el paquete pero no mueve por sí misma el registro de launchd: si no se hace nada, seguiría ejecutando el `yerdd` anterior a la actualización. Por eso, en cada arranque la app compara su propia versión con la versión que registró el demonio por última vez:

- Si la versión de la app ha avanzado, fuerza un nuevo registro de `SMAppService` que apunta al nuevo paquete (anula el registro y vuelve a registrarlo), para que launchd use el binario actualizado.
- Si el registro ya está al día pero launchd ha perdido el trabajo de todos modos (`SMAppService` sigue indicando `.enabled`, pero un fallo o un `bootout` manual no dejaron ningún trabajo activo), la app fuerza el mismo nuevo registro aunque la versión no haya cambiado, ya que un simple kickstart no puede recrear un trabajo que launchd ha perdido.
- Si la app en ejecución es *más antigua* que la versión que registró el demonio, se niega a reconfigurarlo o anular su registro, así que una compilación obsoleta o anterior de la app nunca puede hacer retroceder un demonio más nuevo.

Los intentos de autorreparación y sus resultados se añaden a `{cache}/yerd-gui-repair.log`, que el panel de diagnóstico de la app de escritorio sigue en directo e incluye en "Copiar diagnóstico" junto con los registros del propio demonio. Consulta [Diagnóstico](./diagnostics).
:::

Para ejecutarlo desde el código fuente o la terminal sin la app, inicia el demonio directamente:

```sh
yerdd serve &
```

### Instalaciones sin interfaz {#headless-installs}

Una [instalación sin interfaz](./headless) no tiene app que registre el demonio, así que lo hace la CLI:

```sh
yerd daemon install                      # Linux, as your user
sudo ~/.yerd/bin/yerd daemon install     # macOS
```

- **Linux** escribe la misma unidad `~/.config/systemd/user/yerd.service` mostrada arriba (apuntando al `yerdd` sin interfaz), ejecuta `systemctl --user enable --now yerd` y activa el lingering para que arranque al iniciar el equipo sin nadie con la sesión iniciada. Si tu distribución solo permite a un administrador activar el lingering, el comando muestra la línea `sudo loginctl enable-linger <user>` que debes ejecutar.
- **macOS** no puede usar un LaunchAgent, que solo se ejecuta cuando alguien inicia sesión en el Mac. En su lugar, `yerd-helper` escribe un LaunchDaemon propiedad de root, `/Library/LaunchDaemons/dev.yerd.daemon.plist`, con `UserName` establecido a tu usuario, así que launchd lo inicia al arrancar el equipo pero `yerdd` sigue ejecutándose como tu usuario.

Después, `yerd daemon start` y `yerd daemon stop` lo controlan (en macOS, `start` necesita `sudo` porque el trabajo vive en el dominio del sistema de launchd). Consulta [Control del demonio](../reference/cli/daemon).

## Ciclo de vida: iniciar, detener, reiniciar {#lifecycle-start-stop-restart}

Con systemd (Linux):

```sh
systemctl --user start yerd        # start
systemctl --user stop yerd         # stop
systemctl --user restart yerd      # restart
systemctl --user status yerd       # is it running?
```

Ejecutado a mano, el demonio se apaga de forma ordenada con `Ctrl-C` (`SIGINT`) o `SIGTERM`: difunde un apagado a todos los subsistemas, da a cada uno un breve margen para terminar, detiene los pools de PHP-FPM, libera su bloqueo y sale.

```sh
# Foreground: press Ctrl-C
# Backgrounded with `yerdd serve &`:
kill "$(pgrep -x yerdd)"           # sends SIGTERM
```

### Reiniciar desde la CLI {#restarting-via-the-cli}

Para reiniciar el demonio sin tu gestor de servicios:

```sh
yerd restart daemon
```

Esto interrumpe brevemente todos los sitios (y la propia conexión del comando). El demonio hace un desmontaje ordenado y luego se vuelve a ejecutar en el mismo sitio (mismo PID, mismos argumentos), así que funciona igual esté supervisado o no.

::: tip Recargar la configuración frente a reiniciar
Los cambios del día a día rara vez necesitan un reinicio completo. Los cambios de sitios, versiones de PHP y HTTPS pasan por IPC y surten efecto de inmediato, porque el demonio vuelve a explorar las raíces estacionadas y sustituye su enrutador en caliente. Usa `yerd restart daemon` cuando cambies algo que solo se lee al arrancar, como `dns_port` (que debe mantenerse fijo para que una configuración de resolvedor instalada siga apuntando a él). Consulta la [Referencia de configuración](../reference/configuration).
:::

## Protección de instancia única {#single-instance-protection}

Solo se ejecuta un `yerdd` por usuario. Al arrancar, restringe su directorio de ejecución a `0o700` y toma un bloqueo consultivo exclusivo sobre `<runtime>/yerd.lock` (al estilo de `flock` en Linux/macOS). El bloqueo se mantiene durante toda la vida del demonio y se libera al salir.

Una segunda instancia falla de inmediato en lugar de competir por el socket:

```text
another yerdd is already running (lock held at …/yerd.lock)
```

Es el código de salida 75 (`EX_TEMPFAIL`). Los demás fallos de arranque usan códigos al estilo de sysexits:

| Código | Significado | Causa |
|---|---|---|
| `0` | Éxito | Apagado limpio |
| `70` | `EX_SOFTWARE` | Fallo genérico (DNS/proxy/PHP/IPC) |
| `71` | `EX_OSERR` | Error de la plataforma o de TLS |
| `74` | `EX_IOERR` | Error de E/S del sistema de archivos |
| `75` | `EX_TEMPFAIL` | Ya hay otro `yerdd` en marcha |
| `78` | `EX_CONFIG` | Error de configuración o de validación del núcleo |

::: tip ¿"Ya está en marcha" pero no se sirve nada?
Un proceso antiguo sigue teniendo el bloqueo. Comprueba `pgrep -x yerdd`, detenlo y vuelve a empezar. El directorio de ejecución también contiene el socket IPC (`yerd.sock`), restringido a tu usuario como límite de acceso.
:::

## Registros {#logging}

`yerdd` usa `tracing` y escribe en dos destinos a la vez: un flujo compacto a stderr y un archivo duradero con rotación diaria en `{cache}/yerdd.<date>.log` (consulta [Dónde guarda sus archivos el demonio](#where-the-daemon-keeps-its-files)). El archivo es incondicional: se escribe en cada ejecución, sin importar cómo se inició el demonio ni si algo está capturando stderr. La rotación conserva como máximo 3 días de archivos; los más antiguos se eliminan automáticamente. El nivel de detalle corresponde a las opciones `-v` y se aplica a ambos destinos:

| Opción | Nivel |
|---|---|
| (ninguna) | `INFO` |
| `-v` | `DEBUG` |
| `-vv` | `TRACE` |

En el nivel predeterminado, el registro por consulta del servidor DNS está limitado a `WARN`. Si no, registraría cada consulta entrante (incluidos los resultados `NXDomain` rutinarios para nombres que no son `.test` y que reenvía tu sistema operativo) e inundaría el registro. Aumentar el nivel de detalle levanta ese límite para que puedas ver el tráfico DNS.

Adónde va stderr depende de cómo se inició el demonio:

- Con systemd (Linux), stderr va al journal:

  ```sh
  journalctl --user -u yerd -f
  ```

- Ejecutado a mano, stderr se muestra en tu terminal. Redirígelo para conservarlo:

  ```sh
  yerdd serve > ~/yerd.log 2>&1 &
  ```

::: tip El archivo de registro sobrevive aunque stderr no
Con launchd o systemd, un fallo al arrancar puede no dejar nada útil en stderr. `yerdd.<date>.log` se escribe de todos modos, así que es el primer sitio donde mirar: un fallo o un error de arranque (una configuración incorrecta, un runtime que no se puede construir) acaba ahí aunque nada estuviera capturando el stderr del proceso. Si no se puede resolver o crear el directorio de caché, el demonio pasa a usar solo stderr en lugar de no arrancar.
:::

::: info Diagnóstico antes que registros en bruto
Para una visión rápida del estado, mejor `yerd status` (demonio, puertos, DNS, confianza de la CA, pools de PHP con PID/RAM, carga) o `yerd doctor` que leer registros. Ambos consultan al demonio en marcha por IPC. Consulta [Diagnóstico](./diagnostics).
:::

## Dónde guarda sus archivos el demonio {#where-the-daemon-keeps-its-files}

`yerdd` resuelve un pequeño conjunto de directorios por usuario al arrancar (basados en XDG en Linux y sus equivalentes en macOS):

| Directorio | Contiene |
|---|---|
| config | `yerd.toml` (la configuración de referencia) |
| data | La CA local (`ca.cert.pem`, `ca.key.pem`) y los certificados hoja emitidos |
| state | Estado de larga duración |
| cache | Descargas, otros archivos regenerables y el `yerdd.<date>.log` con rotación |
| runtime | El socket IPC (`yerd.sock`) y el bloqueo de instancia única (`yerd.lock`) |

El directorio de ejecución es sensible para la seguridad: se fuerza a `0o700` y el socket IPC queda restringido a tu usuario, ya que los permisos del directorio y del socket son el único control de acceso al socket. La clave privada de la CA queda restringida a su propietario; el certificado de la CA es legible por todos pero nunca escribible por el grupo ni por otros, así que el asistente de confianza lo acepta.

::: warning Nunca ejecutes yerdd como root
Yerd funciona sin root por diseño. Ejecutarlo como root crea archivos propiedad de root en tus directorios de configuración, datos y ejecución, y rompe el límite de privilegios. Cuando un comando necesita privilegios, Yerd eleva un pequeño asistente auditado solo para ese paso. Consulta [Elevación y privilegios](./elevation).
:::

## Ver también {#see-also}

- [Primeros pasos](./getting-started): instalación y primer arranque
- [Diagnóstico](./diagnostics): `status` y `doctor`
- [Referencia de configuración](../reference/configuration): todas las claves de `yerd.toml`
- [Referencia CLI](../reference/cli/): todos los comandos de `yerd`
- [yerdd internals](/developer/binaries/yerdd): conexión del arranque, canal de apagado, orden de los bloqueos
- [IPC Protocol](/developer/ipc-protocol): cómo hablan los clientes con el demonio
- Código fuente: [`bin/yerdd` en GitHub](https://github.com/forjedio/yerd/tree/main/bin/yerdd)
