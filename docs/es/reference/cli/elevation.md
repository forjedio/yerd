# Elevación {#elevation}

`elevate` y `unelevate` realizan una configuración única de privilegios a nivel de sistema operativo y deben ejecutarse con `sudo`. A diferencia de los demás comandos, **no** se corresponden con una única petición IPC: la CLI obtiene datos de solo lectura del demonio en ejecución y después lanza el `yerd-helper` auditado para cada operación privilegiada. (Intentar enviarlos por IPC es un error de uso explícito).

| Comando | Descripción |
| --- | --- |
| `sudo yerd elevate [TARGET]` | Concede a yerd privilegios a nivel de sistema operativo. Sin destino = concede todos. |
| `sudo yerd unelevate [TARGET]` | Revierte lo que configuró `elevate`. Sin destino = revierte todo. |

## Destinos {#targets}

| Destino | Descripción |
| --- | --- |
| `trust` | Confía en la CA local en el almacén del sistema operativo. |
| `resolver` | Envía las consultas `*.<tld>` al resolvedor DNS de yerd. |
| `ports` | Permite que el demonio enlace los puertos privilegiados 80/443. |
| `lan` | Permite llegar a 80/443 desde **otros dispositivos** de la LAN (consulta [Compartir en la LAN](./lan)). |

```sh
sudo yerd elevate            # grant all three, in order: trust -> resolver -> ports
sudo yerd elevate trust      # just trust the local CA
sudo yerd elevate resolver   # just route *.test to the yerd DNS responder
sudo yerd elevate ports      # just allow binding 80/443
sudo yerd elevate lan        # allow LAN devices to reach 80/443 (after `yerd lan enable`)
sudo yerd unelevate          # revert everything
sudo yerd unelevate trust    # just untrust the CA
sudo yerd unelevate lan      # remove the LAN port forwarder (macOS)
```

Sin destino, `elevate`/`unelevate` aplican **solo** los tres principales en el orden `trust -> resolver -> ports`. `lan` va aparte y es opcional: **no** forma parte del "todo" sin destino, y solo lo ejecutas después de `yerd lan enable`, así que `unelevate` sin destino no quita la redirección de LAN. Un [`yerd uninstall`](./uninstall) completo sí desmonta además el reenviador de puertos de LAN, para que no quede nada tras una desinstalación completa.

::: warning Diferencias entre plataformas
- **Linux:** `ports` es una concesión única de `setcap cap_net_bind_service` sobre `yerdd`. Después de concederla, reinicia el demonio para que 80/443 surtan efecto. No hay una operación inversa limpia, así que `unelevate ports` solo imprime el comando manual `setcap -r` en lugar de ejecutarlo. Las actualizaciones de paquetes restablecen `setcap`, así que vuelve a ejecutar `elevate ports` después. `lan` reutiliza la misma concesión `setcap` (un enlace comodín necesita la misma capacidad), así que en Linux `elevate lan` equivale a `elevate ports`. Cuando el sysctl `net.ipv4.ip_unprivileged_port_start` ya vale `80` o menos, `ports` no ejecuta `setcap` e informa `ya lo proporciona la configuración del sistema`; `trust` y `resolver` hacen lo mismo con una CA en el almacén de certificados raíz del sistema y con un archivo `systemd.dns-delegate(5)`. Consulta [Sistemas declarativos (NixOS)](../../guide/elevation#declarative-systems-nixos).
- **macOS:** `ports` instala dos LaunchDaemons propiedad de root (`dev.yerd.forward.http` / `dev.yerd.forward.https`) para que launchd escuche en `127.0.0.1:80`/`443` e inicie el relé `yerd-forward` como tu usuario, llevando el 80 al puerto HTTP sin root del demonio y el 443 a su puerto HTTPS. Funciona al instante (sin reiniciar el demonio), sobrevive a los reinicios, y `unelevate ports` lo elimina. Ejecútalo con `sudo` desde tu propia cuenta, no desde una sesión de root. Después comprueba que el puerto 80 llega a Yerd y, si no, te dice que detengas cualquier otro servidor web (Apache, nginx, Valet) y vuelvas a ejecutarlo. `lan` instala un par **aparte** (`dev.yerd.lan.forward.http` / `dev.yerd.lan.forward.https`) en `0.0.0.0:80`/`443` para que otros dispositivos lleguen a 80/443; requiere `ports` como requisito previo para el acceso desde el propio equipo, y `unelevate lan` quita solo el par de LAN.
- **Al actualizar en macOS:** las versiones antiguas usaban una redirección de `pf`. Cada `elevate`/`unelevate` de `ports` o `lan` en macOS elimina también ese estado antiguo de pf (tanto la redirección de loopback como la de LAN; `elevate` solo lo hace cuando los nuevos reenviadores ya están en marcha, así que un `elevate` fallido lo deja en su sitio), así que vuelve a ejecutar `sudo yerd elevate ports` una vez tras actualizar, y también `sudo yerd elevate lan` si usabas el acceso por LAN. Si una ejecución elimina una redirección antigua que no sustituye (por ejemplo, `elevate lan` eliminando la antigua redirección de loopback), la CLI te dice qué comando la restaura. Consulta [Elevación y privilegios](../../guide/elevation#ports) para ver los detalles y los comandos de eliminación manual.

En un equipo donde un destino no es compatible (por ejemplo, `resolver` sin systemd-resolved ni NetworkManager), ese paso se **omite**, no falla, y se imprimen indicaciones. La compatibilidad con NetworkManager requiere `dnsmasq` y `nmcli`.
:::

`sudo yerd uninstall` revierte estos tres (ejecuta el mismo `unelevate`) como parte de la eliminación completa de yerd; consulta [Desinstalar](./uninstall). Al quitar una CA del almacén de confianza, `yerd-helper` confirma primero que el certificado encontrado es el de Yerd (Subject CN `Yerd Local CA`) y se niega en caso contrario, para que una huella equivocada no pueda borrar una raíz de confianza ajena.

## Cambiar el TLD {#changing-the-tld}

`yerd tld` cambia el TLD en el que Yerd sirve los sitios. Como `elevate`, debe ejecutarse con `sudo`: instala el resolvedor del nuevo TLD y quita el antiguo mediante `yerd-helper`, y después pide al demonio que guarde el nuevo TLD y se reinicie con él.

| Comando | Descripción |
| --- | --- |
| `sudo yerd tld set <NAME>` | Servir los sitios en `*.<NAME>` en lugar del TLD actual. |
| `sudo yerd tld reset` | Volver al TLD `.test` por defecto. |

```sh
sudo yerd tld set yerd    # serve sites on *.yerd
sudo yerd tld reset       # back to *.test
```

`<NAME>` debe ser una sola etiqueta, y no puede ser un TLD público (cualquier TLD de ICANN como `com` o `dev`), `local`, `localhost`, `onion`, `invalid`, un número como `123` o `0x1f` (los navegadores interpretarían los nombres como direcciones IP) ni una etiqueta `xn--` (Punycode). Si un paso falla, Yerd deshace los anteriores para mantener el TLD antiguo. Si no se puede confirmar esa reversión, o el reinicio final, el comando termina con el código `74`: ejecuta `yerd doctor` para ver qué hay que corregir. Solo se ejecuta un cambio a la vez, y Ctrl-C o cerrar la terminal no lo interrumpe a medias. Las URL de los proyectos y los demás dispositivos no se actualizan; consulta [Cambiar el TLD](../../guide/dns#changing-the-tld).

| Código de salida | Significado |
| --- | --- |
| `0` | El TLD cambió y el demonio se reinició con él, incluso cuando un paso falló después de que otra ejecución ya hubiera cambiado el demonio a ese TLD. |
| `1` | El cambio fue rechazado (también mientras se ejecuta otro cambio de TLD), o falló y no cambió nada o se deshizo. |
| `2` | El nombre no es un TLD válido. |
| `69` | No se pudo contactar con el demonio, o no se pudo leer el estado de su DNS. No se cambió nada. |
| `74` | No se encontró el binario `yerd-helper` o no se pudo obtener el bloqueo del cambio de TLD (no se cambió nada), o hay que revisar el resultado: el cambio se guardó pero no se pudo confirmar el reinicio, el resultado es desconocido, o la reversión no se completó. Ejecuta `yerd doctor`. |
| `77` | No se ejecutó como root. |

La [guía de elevación y privilegios](../../guide/elevation) explica en detalle el modelo de seguridad y la frontera de `yerd-helper`.
