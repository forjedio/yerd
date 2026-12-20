# Elevación y privilegios {#elevation-privileges}

Yerd funciona sin root por diseño. El demonio (`yerdd`), la CLI (`yerd`) y la app de escritorio se ejecutan como tu usuario normal. Solo un paso necesita derechos de administrador: una configuración única que conecta Yerd con tres subsistemas del sistema operativo que tu cuenta no puede tocar por sí sola. Todo lo demás (estacionar sitios, cambiar de PHP, proteger un sitio, reiniciar un pool) se ejecuta sin privilegios.

## Por qué hace falta elevar {#why-elevation-is-needed}

Hay tres cosas que un usuario sin privilegios no puede hacer, en ningún sistema operativo:

1. **Confiar en la CA local.** Yerd emite certificados por sitio desde una CA local. Para que el navegador muestre un candado, esa CA tiene que ir al almacén de confianza del sistema, propiedad de root.
2. **Configurar el resolvedor del sistema.** Enrutar `*.test` al servidor DNS de Yerd implica editar la configuración del resolvedor del sistema operativo bajo `/etc` (`/etc/resolver/<tld>` en macOS, o fragmentos de systemd-resolved/NetworkManager propiedad de Yerd en Linux).
3. **Vincular los puertos 80 y 443.** Son puertos privilegiados; un proceso sin privilegios no puede vincularlos sin ayuda.

Herd y Valet requieren los mismos pasos de administrador por los mismos motivos.

::: tip No estás obligado a elevar
Si omites la configuración, Yerd sigue funcionando: recurre a los [puertos sin root `8080`/`8443`](#the-rootless-fallback) y sirve en `http://...:8080` (o confías tú mismo en la CA). La elevación te da la experiencia de "escribir la URL y ya", no la funcionalidad básica.
:::

## El único comando {#the-one-command}

Ejecútalo una vez para tener la experiencia completa. Es el único comando de Yerd que necesita root (una [instalación sin interfaz](./headless) en macOS también ejecuta `yerd daemon install` con `sudo`, una vez):

```sh
sudo yerd elevate
```

Sin subcomando, `elevate` hace los tres pasos en orden (confianza, resolvedor, puertos). Cada uno se ejecuta de forma independiente, así que un fallo u omisión en uno no aborta el resto.

Puedes ejecutar cada parte por separado:

```sh
sudo yerd elevate trust       # add the local CA to the system trust store
sudo yerd elevate resolver    # route *.test to yerd's DNS responder
sudo yerd elevate ports       # allow the daemon to serve on 80/443
```

::: tip Instalaciones sin interfaz: usa la ruta absoluta
`sudo` restablece `PATH` a un `secure_path` fijo, que no incluye el `~/.yerd/bin` de una [instalación sin interfaz](./headless), así que `sudo yerd ...` responde `command not found`. Indica la ruta completa en su lugar, en todos los comandos `sudo` de esta página:

```sh
sudo ~/.yerd/bin/yerd elevate
```
:::

La elevación del resolvedor comprueba primero el estado del DNS del demonio. Si Yerd no pudo vincular su puerto DNS configurado, el comando se detiene antes de cambiar los archivos del resolvedor del sistema e indica el puerto que hay que liberar (o cambiar); reinicia Yerd después de corregirlo y vuelve a intentarlo.

| Destino | Qué configura |
|---|---|
| `trust` | Añade la CA local de Yerd al almacén de confianza del sistema operativo. |
| `resolver` | Enruta las consultas `*.<tld>` (p. ej. `*.test`) al servidor DNS de Yerd. |
| `ports` | Permite que el demonio sirva en los puertos privilegiados 80/443. |

::: tip O usa la interfaz gráfica
La página **Diagnóstico** de la app de escritorio replica esto exactamente: un botón **Corregir** por fila (confianza de la CA, resolvedor de `.test`, puertos privilegiados) ejecuta el mismo asistente `yerd elevate` bajo un aviso del sistema operativo, y cuando una fila ya está configurada, un botón **Revertir** la revierte.
:::

<ThemedImage light="/images/doctor-permissions-light.webp" dark="/images/doctor-permissions-dark.webp" alt="Los permisos del sistema de la página Diagnóstico: la CA local y el resolvedor de .test aún sin conceder, con Corregir y Corregir todo" />

Revierte cualquiera de ellos con `unelevate`, usando los mismos destinos:

```sh
sudo yerd unelevate           # revert everything elevate configured
sudo yerd unelevate trust     # remove the CA from the system trust store
sudo yerd unelevate resolver  # restore the prior resolver (macOS) / remove the route
```

::: tip Unelevate restaura tu resolvedor anterior
En macOS, si `elevate resolver` sustituyó un `/etc/resolver/<tld>` existente (un resto de Valet/Herd), guardó una copia de seguridad. `unelevate resolver` **restaura esa copia**, devolviendo el DNS a su estado previo a Yerd, y luego borra las copias guardadas; sin copia, simplemente elimina el archivo de Yerd. En Linux elimina los fragmentos de systemd-resolved y NetworkManager del TLD, y mantiene el interruptor compartido de NetworkManager mientras otro TLD de Yerd lo siga usando. `unelevate ports` solo es reversible en macOS (consulta [Puertos](#ports)).
:::

::: tip Eliminar Yerd por completo
`sudo yerd uninstall` ejecuta este mismo `unelevate` (los tres destinos) como parte de una eliminación completa, y luego borra el demonio, la configuración, los datos y los binarios. Ejecútalo **con `sudo`** para que se reviertan los cambios de confianza, resolvedor y puertos: no se pueden deshacer una vez que el binario `yerd-helper` ha desaparecido. Consulta la [referencia de Desinstalar](../reference/cli/uninstall).
:::

::: info El asistente solo elimina su propia CA
`unelevate trust` (y la desinstalación completa) piden a `yerd-helper` que elimine una CA del almacén de confianza del sistema **por huella**. Antes de borrar, el asistente confirma que el certificado encontrado es realmente el de Yerd (su Subject CN es `Yerd Local CA`), así que una huella errónea o extraviada nunca puede hacer que el asistente privilegiado borre una raíz de confianza ajena. Si no puede confirmar la propiedad, se niega y deja el certificado en su sitio.
:::

::: warning Inicia primero el demonio
`elevate` lee datos de tu demonio en marcha a través del socket por usuario (ruta y huella de la CA, TLD, dirección DNS, puertos sin root). Si no está en marcha, verás `start the yerd daemon first, then re-run`. Inicia `yerdd` como tu usuario y vuelve a ejecutar `sudo yerd elevate`.
:::

## Qué hace cada destino, por sistema operativo {#what-each-target-does-per-os}

La mecánica cambia según la plataforma; la intención es la misma.

### Confianza {#trust}

El certificado de la CA se añade al almacén del sistema y luego se actualiza el almacén:

- **macOS:** se añade a `/Library/Keychains/System.keychain` como raíz de confianza (`security add-trusted-cert ... -r trustRoot`).
- **Linux:** se copia en el directorio de anclas de la distribución y se reconstruye el almacén:
  - `/usr/local/share/ca-certificates` y luego `update-ca-certificates` (Debian/Ubuntu)
  - `/etc/pki/ca-trust/source/anchors` y luego `update-ca-trust extract` (RHEL/Fedora)
  - `/etc/ca-certificates/trust-source/anchors` y luego `trust extract-compat` (Arch)

Después, `elevate trust` también actualiza tus **navegadores**. En Linux (y para Firefox en macOS), los navegadores de la familia Chromium (Brave, Chrome, Chromium, Edge) y Firefox mantienen su **propio** almacén de certificados por usuario (NSS) e ignoran el almacén del sistema anterior, así que el paso del almacén del sistema no basta para ellos. Yerd añade la CA a `~/.pki/nssdb` (compartido por la familia Chromium) y a cada perfil de Firefox, incluidas las copias Snap y Flatpak. Esto se ejecuta sin privilegios como tu usuario, así que los almacenes de los navegadores siguen siendo tuyos.

::: warning Los navegadores necesitan `certutil`
Actualizar los almacenes de los navegadores requiere `certutil`, que **no viene instalado por defecto** en muchas distribuciones. Si Yerd indica que falta (y `yerd doctor` avisa con `CaNotTrustedByBrowsers`), instálalo y vuelve a ejecutar `sudo yerd elevate trust`:

- Debian/Ubuntu/Zorin: `sudo apt install libnss3-tools`
- Fedora: `sudo dnf install nss-tools`
- Arch: `sudo pacman -S nss`
- macOS (solo hace falta para Firefox; Safari/Chrome/Brave usan el llavero): `brew install nss`

Un navegador recién instalado que nunca se ha abierto todavía no tiene almacén; ábrelo una vez y luego vuelve a ejecutar `sudo yerd elevate trust`.
:::

Consulta [HTTPS y certificados](./https) para ver cómo se generan la CA y los certificados hoja.

### Resolvedor {#resolver}

- **macOS:** escribe `/etc/resolver/<tld>` apuntando a la dirección DNS de Yerd, que se aplica en la siguiente consulta (sin reiniciar). Un archivo existente se copia primero, y `unelevate resolver` restaura esa copia.
- **Linux:** prefiere un drop-in de `systemd-resolved`. Cuando `/etc/resolv.conf` identifica con certeza a NetworkManager como su generador, Yerd puede en su lugar activar el plugin dnsmasq de NetworkManager y añadir una regla de reenvío por TLD; esto requiere `dnsmasq` y `nmcli`. Otras configuraciones de resolvedor se omiten, y Yerd nunca edita `/etc/resolv.conf` directamente.

Consulta [DNS y dominios .test](./dns) para el modelo de resolución.

### Puertos {#ports}

Aquí es donde más difieren las plataformas.

- **Linux:** concede `cap_net_bind_service=+ep` al binario `yerdd` (`setcap`). Así el demonio sin privilegios puede vincular 80/443 directamente. Reinicia el demonio (como tu usuario) para que surta efecto.

  ::: warning Las actualizaciones restablecen setcap
  La capacidad vive en el archivo del binario, así que sustituir ese archivo (una actualización de paquete) la borra. Los paquetes de Linux la vuelven a aplicar en cada actualización (el post-install del `.deb` y el scriptlet `.install` del paquete de Arch); otros métodos de instalación necesitan `sudo yerd elevate ports` de nuevo tras actualizar. Eso incluye una [instalación sin interfaz](./headless): `yerd update --yes` coloca un `yerdd` nuevo sin root, así que el demonio vuelve a `8080`/`8443` hasta que vuelvas a ejecutar `sudo ~/.yerd/bin/yerd elevate ports` (el actualizador muestra el comando). Si `/home` está montado con `nosuid`, el kernel ignora la capacidad por completo; consulta la página de instalación sin interfaz. No hay forma limpia de revertirlo, así que `sudo yerd unelevate ports` solo muestra el comando manual (`sudo setcap -r <path-to-yerdd>`).
  :::

- **macOS:** no hay `setcap`. El asistente instala dos LaunchDaemons propiedad de root en `/Library/LaunchDaemons`, `dev.yerd.forward.http` y `dev.yerd.forward.https`, cuyos sockets hacen que **launchd** escuche en `127.0.0.1:80` y `127.0.0.1:443`. En la primera conexión, launchd inicia `yerd-forward` (un pequeño reenviador incluido en `Yerd.app/Contents/MacOS/` junto a `yerd-helper`) **como tu usuario, nunca como root**, y le entrega el socket a la escucha. El reenviador pasa cada conexión a los puertos sin root que el demonio ya vinculó (`8080`/`8443` por defecto). El demonio conserva sus puertos altos; el reenviador se encarga de los privilegiados. launchd carga los trabajos al arrancar, así que la configuración sobrevive a un reinicio. Funciona de inmediato (sin reiniciar) y es totalmente reversible con `sudo yerd unelevate ports`. El demonio también comprueba la redirección cada pocos segundos, así que la redirección `http://` → `https://` de un sitio protegido deja de incluir el puerto estilo `:8443` en la URL poco después de elevar (y lo vuelve a añadir si haces `unelevate`); tampoco hace falta reiniciar para eso.

  Tras la instalación, `elevate ports` comprueba que el puerto 80 llega realmente a Yerd. Si no es así, muestra `installed, but port 80 isn't reaching Yerd yet`: probablemente otro servidor web (Apache, nginx, Valet) ocupa 80/443. Detenlo, vuelve a ejecutar `sudo yerd elevate ports` y consulta `yerd doctor`.

  ::: warning Lo que detiene el reenviador de macOS
  - Ejecuta `sudo yerd elevate ports` con `sudo` desde tu propia cuenta, no desde una sesión de root: el reenviador se ejecuta como el usuario que invocó `sudo`.
  - Los trabajos del reenviador aparecen como "Yerd" en Ajustes del Sistema ▸ General ▸ Ítems de inicio ▸ Permitir en segundo plano. Si lo desactivas, puede que los trabajos no se carguen. (Los reenviadores instalados por Yerd 2.1.1 o anterior pueden aparecer con el nombre de un desarrollador hasta que vuelvas a ejecutar `sudo yerd elevate ports`, y `sudo yerd elevate lan` si usas el acceso por LAN.)
  - Si mueves o borras `Yerd.app`, los trabajos apuntan a un reenviador que no existe: las peticiones a 80/443 se quedan colgadas en lugar de fallar, y `yerd doctor` indica que la redirección está instalada pero no llega a Yerd. Vuelve a ejecutar `sudo yerd elevate ports` desde la nueva ubicación de la app.
  :::

  ::: info Actualizar desde un Yerd basado en pf
  Las versiones antiguas de Yerd usaban una redirección `pf` (anclas `dev.yerd` y `dev.yerd.lan`, más los trabajos de arranque `dev.yerd.pf.plist` / `dev.yerd.lan.pf.plist`). Podía romperse cuando OrbStack, Docker o Compartir Internet recargaban pf, y activar pf rompía iCloud Private Relay. Yerd ya no usa pf. Tras actualizar, vuelve a ejecutar `sudo yerd elevate ports` una vez (y `sudo yerd elevate lan` si usabas el [acceso LAN](../reference/cli/lan)). Hasta que lo hagas, `yerd doctor` (y el diagnóstico de la app) muestra un aviso `LegacyPortRedirect`.

  Todo `elevate` / `unelevate` en macOS (ports o lan) y `sudo yerd uninstall` eliminan también todo el estado antiguo de pf de una vez (`elevate` solo lo hace cuando los nuevos reenviadores ya están en marcha, así que un `elevate` fallido lo deja en su sitio hasta que una ejecución posterior funcione): los trabajos de arranque antiguos, las líneas de Yerd en `/etc/pf.conf`, las anclas cargadas (esto restaura Private Relay sin reiniciar) y los archivos de anclas. Yerd nunca desactiva pf con `pfctl -d`; solo libera las referencias de activación tomadas mediante `pfctl`, y solo cuando el estado restante de pf son únicamente los valores predeterminados de Apple (así que nada más, como el kill switch de una VPN o Compartir Internet, depende de pf). Si no, muestra `pf may stay enabled until the next reboot`. Puede que `sudo pfctl -s info` siga mostrando pf activado después, porque macOS lo activa para su propio uso (una referencia que mantiene `pfd`); es normal y no afecta a Yerd.

  Como esa limpieza elimina ambas redirecciones antiguas, ejecutar solo uno de los dos comandos muestra un recordatorio para ejecutar el otro: `elevate ports` te recuerda ejecutar `sudo yerd elevate lan`, y `elevate lan` te recuerda ejecutar `sudo yerd elevate ports`. El botón **Corregir** de la app de escritorio no muestra ese mensaje, así que si usabas el acceso LAN, ejecuta `sudo yerd elevate lan` desde una terminal después de corregir los puertos en la app.
  :::

  Para eliminar el reenviador a mano (por ejemplo, antes de volver a un Yerd basado en pf):

  ```sh
  sudo launchctl bootout system/dev.yerd.forward.http
  sudo launchctl bootout system/dev.yerd.forward.https
  sudo launchctl bootout system/dev.yerd.lan.forward.http
  sudo launchctl bootout system/dev.yerd.lan.forward.https
  sudo rm -f /Library/LaunchDaemons/dev.yerd.forward.http.plist /Library/LaunchDaemons/dev.yerd.forward.https.plist \
    /Library/LaunchDaemons/dev.yerd.lan.forward.http.plist /Library/LaunchDaemons/dev.yerd.lan.forward.https.plist
  sudo launchctl bootout system/dev.yerd.ports.http
  sudo launchctl bootout system/dev.yerd.ports.https
  sudo launchctl bootout system/dev.yerd.lan.ports.http
  sudo launchctl bootout system/dev.yerd.lan.ports.https
  sudo rm -f /Library/LaunchDaemons/dev.yerd.ports.http.plist /Library/LaunchDaemons/dev.yerd.ports.https.plist \
    /Library/LaunchDaemons/dev.yerd.lan.ports.http.plist /Library/LaunchDaemons/dev.yerd.lan.ports.https.plist
  ```

## Sistemas declarativos (NixOS) {#declarative-systems-nixos}

Algunos sistemas Linux generan `/etc` a partir de una configuración y guardan los programas en un almacén de solo lectura, así que `yerd-helper` no tiene dónde escribir. En un sistema así, deja que la configuración proporcione esas mismas tres cosas:

| Destino | Qué proporciona el sistema |
|---|---|
| `trust` | El certificado de la CA de Yerd (`ca.cert.pem` en el [directorio de datos](./daemon#where-the-daemon-keeps-its-files)) en el almacén de certificados raíz del sistema. Solo cuenta cuando no existe ninguno de los [directorios de anclas](#trust). |
| `resolver` | Un archivo [`systemd.dns-delegate`](https://www.freedesktop.org/software/systemd/man/latest/systemd.dns-delegate.html), `/etc/systemd/dns-delegate.d/yerd-<tld>.dns-delegate`, que envía `~<tld>` a la dirección DNS de Yerd. |
| `ports` | El sysctl `net.ipv4.ip_unprivileged_port_start` con un valor de `80` o inferior. |

Yerd detecta cada uno. `yerd status` y `yerd doctor` lo muestran entonces como configurado, y `sudo yerd elevate` muestra `ya lo proporciona la configuración del sistema` para ese destino en lugar de ejecutar el helper. `elevate trust` sigue actualizando tus navegadores.

En NixOS, los ajustes son:

```nix
{
  security.pki.certificateFiles = [ ./yerd-ca.cert.pem ];
  services.resolved = {
    enable = true;
    dnsDelegates.yerd-test.Delegate = {
      DNS = "127.0.0.1:1053";
      Domains = [ "~test" ];
    };
  };
  boot.kernel.sysctl."net.ipv4.ip_unprivileged_port_start" = 80;
}
```

`unelevate` no puede deshacer ajustes que vienen de la configuración del sistema. Quítalos allí. Consulta [El demonio](./daemon#a-unit-from-the-system-configuration) para la unidad de systemd correspondiente.

## La alternativa sin root {#the-rootless-fallback}

Si nunca ejecutas `elevate ports` (o no se puede aplicar), el demonio recurre a puertos altos. Cuando vincular el par deseado falla con un error recuperable (`PermissionDenied`, `AddrInUse` o `AddrNotAvailable`), descarta cualquier escucha parcial y vuelve a intentarlo con la alternativa:

| Servicio | Privilegiado | Alternativa sin root |
|---|---|---|
| HTTP | 80 | 8080 |
| HTTPS | 443 | 8443 |

Así que sin elevar puedes llegar a los sitios en `http://my-app.test:8080`, **siempre que** el resolvedor esté instalado.

::: tip ¿No puedes instalar el resolvedor de ninguna forma?
Si no tienes derechos de administrador para enrutar `.test`, esos nombres no resolverán en ningún sitio. Yerd sigue sirviendo todos los sitios a través de `localhost` a secas: abre `http://localhost:8080/~my-app.test`, o simplemente `http://localhost:8080/` y elige de la lista. Consulta [Acceso a localhost](./localhost-access) para la historia completa (el cambio `/~`, el selector, el encabezado de API `X-Yerd-Site` y las salvedades).
:::

Ejecuta [`yerd doctor`](./diagnostics) para ver qué puertos están activos y qué hacer.

::: warning Si ni siquiera la alternativa se puede vincular
Es raro, pero posible si algo más ocupa también los puertos sin root: el demonio arranca sin ninguna escucha web. `yerd status` muestra "not serving" para ambos puertos, y `yerd doctor` emite un fallo grave `WebPortsUnbound`. En este estado, `sudo yerd elevate ports` **se niega** en macOS: el reenviador de puertos necesita un puerto vinculado y activo al que apuntar, y no lo hay. Libera un puerto o cambia el par alternativo en Ajustes ▸ Puertos de la aplicación, y reinicia el demonio antes de elevar. Consulta [Diagnóstico](./diagnostics).
:::

::: info Estado de los puertos en macOS
El demonio de macOS siempre vincula sus puertos altos (el reenviador de puertos de launchd hace el reenvío de 80/443), así que Yerd comprueba la accesibilidad en lugar de fiarse de que exista un archivo de configuración. La comprobación también **confirma que llega al propio proxy de Yerd**: habla HTTP con `127.0.0.1:80` y busca la marca `Server: yerd` del proxy, así que una redirección que has desmontado (o un servidor web ajeno que ocupa el puerto) se indica correctamente como *no* redirigida. Si algo que no es Yerd ocupa 80/443, `doctor` emite un aviso [`ForeignWebListener`](./diagnostics); si hay un reenviador de Yerd instalado pero el puerto 80 sigue sin llegar a Yerd, indica `PortFallback` en su lugar.
:::

## El modelo de seguridad {#the-security-model}

La elevación es mínima y está muy acotada. Yerd se divide en tres binarios con privilegios distintos (más, en macOS, un pequeño reenviador de puertos):

```mermaid
flowchart LR
    CLI["yerd (CLI, tu usuario)"] -->|socket IPC| D["yerdd (demonio, tu usuario)"]
    Elev["sudo yerd elevate"] -->|"lanza, una vez por destino"| H["yerd-helper (root, de un solo uso)"]
```

- **`yerdd`** posee todo el estado en tiempo de ejecución, el proxy, el DNS y los pools de PHP-FPM. Nunca se ejecuta como root.
- **`yerd`** es un cliente ligero. Bajo `sudo yerd elevate` se ejecuta como root solo para orquestar; nunca hace la operación privilegiada por sí mismo.
- **`yerd-helper`** es un binario estricto de un solo uso. Cada invocación hace exactamente una operación validada y termina con un código al estilo de `sysexits.h`.
- **`yerd-forward`** (solo macOS) es el pequeño relé TCP que launchd inicia para el [reenviador de puertos](#ports). Se ejecuta como tu usuario, se niega a ejecutarse como root y solo copia bytes entre 80/443 y los puertos sin root del demonio.

La app de escritorio también es solo un cliente del demonio y nunca se ejecuta como root; sus acciones "Corregir" invocan `sudo yerd elevate ...` igual que lo harías tú, y los botones **Revertir** correspondientes invocan `sudo yerd unelevate ...` (tras una confirmación en la app y el aviso del sistema operativo). Consulta [Funciones](./desktop-app).

### Qué hace seguro a `yerd-helper` {#what-makes-yerd-helper-safe}

El asistente no confía en ningún llamante, ni siquiera en el demonio:

- **Control del UID efectivo.** Se niega a ejecutarse salvo que su UID efectivo sea 0 (Linux lee `/proc/self/status`; macOS invoca `/usr/bin/id` por ruta absoluta). Si falta `/proc`, indica "not root" en lugar de suponer privilegios.
- **Contrato de argv fijo y tipado.** La CLI le pasa una operación tipada (`install-ca`, `uninstall-ca`, `install-resolver`, `uninstall-resolver`, `setcap`, `install-port-redirect`, `uninstall-port-redirect`, `install-lan-port-redirect`, `uninstall-lan-port-redirect` y, en una instalación sin interfaz de macOS, `install-daemon-job`, `uninstall-daemon-job`), nada más.
- **Revalidación.** Cada argumento se vuelve a analizar antes de cualquier efecto: las rutas deben ser absolutas y existir, el TLD pasa por el tipo `Tld` de `yerd-core`, `setcap` se rechaza en cualquier binario cuyo nombre base no sea `yerdd`, y las operaciones del reenviador de puertos y del trabajo del demonio reciben el uid del usuario que invoca (nunca `0`), así que ni `yerd-forward` ni `yerdd` se ejecutan nunca como root.
- **Instalación de la CA anclada a la huella.** El asistente lee el PEM, exige exactamente un bloque `CERTIFICATE` y verifica que su SHA-256 coincide con la huella pasada en argv. Esto impide colar un PEM distinto.
- **Subprocesos reforzados.** Cualquier herramienta que ejecuta (`security`, `launchctl`, `update-ca-certificates`, `systemctl`, ...) se lanza con `env_clear()` y un `PATH` fijo (`/usr/sbin:/usr/bin:/sbin:/bin`), con el directorio de trabajo en `/`. Nunca toca la red.
- **Escrituras atómicas.** Los archivos se escriben en un temporal hermano, se hace `fsync` y se colocan en su sitio con `rename(2)`, con el modo establecido al crearlos, así que no hay carrera entre crear y hacer chmod.

En la parte de orquestación, `sudo yerd elevate` añade dos protecciones:

- Deriva las rutas de `yerd-helper` y `yerdd` de sus propios hermanos de confianza junto a `current_exe`, nunca de lo que diga el demonio, así que un demonio falsificado no puede apuntar el `setcap` de root a un binario arbitrario.
- Antes de fiarse de la ruta de la CA que da el demonio, comprueba que la ruta pertenece al usuario que invoca (mediante `SUDO_UID`) y que no es escribible por el grupo ni por otros.

::: tip Leer el código fuente
Consulta [`bin/yerd/src/elevate.rs`](https://github.com/forjedio/yerd/blob/main/bin/yerd/src/elevate.rs) y el asistente en [`bin/yerd-helper/src`](https://github.com/forjedio/yerd/tree/main/bin/yerd-helper/src). Para el desglose para desarrolladores, consulta [yerd-helper (privileged)](/developer/binaries/yerd-helper) y el [Cross-Platform Model](/developer/cross-platform).
:::

## Leer la salida {#reading-the-output}

`elevate` narra cada paso. Una ejecución completa tiene este aspecto:

```
==> trust: trusting the local CA in the system store
    ok
==> resolver: routing *.test → 127.0.0.1:1053
    ok
==> ports: granting cap_net_bind_service to yerdd
    ok
    restart the yerd daemon (as your user) for 80/443 to take effect.
```

Resultados:

- **`ok`**: correcto (las operaciones son idempotentes, así que volver a ejecutarlas es seguro).
- **`ya lo proporciona la configuración del sistema`**: no había nada que instalar (consulta [Sistemas declarativos](#declarative-systems-nixos)).
- **`skipped (unsupported on this host)`**: el destino no aplica aquí (p. ej. `resolver` en Linux sin un gestor compatible detectado con certeza). La ejecución continúa.
- **`failed: ...`**: un error real; se informa del estado de salida de ese destino y el comando termina con un código distinto de cero, pero los demás destinos se siguen ejecutando.

## Ver también {#see-also}

- [HTTPS y certificados](./https): la CA local y los certificados por sitio
- [DNS y dominios .test](./dns): cómo funciona la resolución de `*.test`
- [Diagnóstico](./diagnostics): `yerd doctor` y lo que comprueba
- [Referencia CLI](../reference/cli/): la gramática completa de `elevate` / `unelevate`
- [yerd-helper (privileged)](/developer/binaries/yerd-helper): el funcionamiento interno del asistente
