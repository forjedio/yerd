# Compartir en la LAN <Badge type="warning" text="Beta" /> {#lan-sharing}

::: info Función beta
Compartir en la LAN es nuevo y todavía se está asentando. Si encuentras un
problema, [repórtalo en GitHub](https://github.com/forjedio/yerd/issues/new):
incluye tu sistema operativo, la salida de `yerd lan status` y lo que esperabas.
:::

Por defecto, Yerd sirve tus sitios `.test` solo a la máquina en la que se
ejecutan: cada listener se enlaza a `127.0.0.1`. `yerd lan` permite exponerlos a
**otros dispositivos de tu red local** (un móvil, una tableta, otro portátil) en
los mismos puertos 80/443, y `yerd remote-setup` prepara un dispositivo para que
confíe en la CA de Yerd y resuelva `.test`.

::: warning Esto expone tus sitios de desarrollo a la red
Compartir en la LAN enlaza el proxy web y el resolvedor DNS a `0.0.0.0`, así que
cualquier cosa que pueda enrutar hasta tu máquina puede llegar a tus sitios (sujeto
al filtro de pares y al cortafuegos de tu equipo). Es opcional y está desactivado
por defecto. Desactívalo con `yerd lan disable` cuando termines. No lo actives en
una red que no sea de confianza.
:::

## Comandos {#commands}

| Comando | Descripción |
| --- | --- |
| `yerd lan enable` | Expone los sitios `.test` a la LAN y reinicia el demonio para volver a enlazar. |
| `yerd lan disable` | Vuelve a solo loopback y reinicia el demonio. |
| `yerd lan status` | Muestra el estado configurado frente al efectivo, la IP de la LAN, los sitios abiertos con un código QR cada uno y el siguiente paso. |
| `yerd lan open <site>` | Sirve un sitio en su propio puerto en `http://<lan-ip>:<port>` y muestra un código QR. |
| `yerd lan close <site>` | Deja de servir el sitio en su propio puerto y olvida el puerto. |
| `yerd remote-setup` | Genera un comando de un solo uso para preparar otro dispositivo. |

En la aplicación de escritorio, la página **Red local** hace lo mismo: activa y
desactiva el modo LAN, muestra la dirección de LAN, crea códigos de remote-setup
y lista los sitios abiertos con sus códigos QR. El menú `···` de un sitio tiene
**Abrir en la red local…**.

## Abrir un sitio en su propio puerto {#opening-a-site-on-its-own-port}

Un móvil no puede resolver nombres `.test` ni confiar en la CA de Yerd sin
[prepararlo](#provisioning-a-device-—-yerd-remote-setup), y eso suele ser más de
lo que quieres para un vistazo rápido. `yerd lan open` sirve en su lugar un solo
sitio en su propio puerto en tu IP de LAN, así que cualquier dispositivo de la
red puede abrirlo por su dirección:

```sh
$ yerd lan open shop
shop is open on the LAN at http://192.168.1.42:7400

Scan this on a phone on the same network:
  █▀▀▀▀▀█ ▄▀ ▄ █▀▀▀▀▀█
  …
```

- **Cada sitio conserva su puerto.** Yerd elige el primer puerto libre en
  `7400`-`7599` y lo guarda en [`[lan_ports]`](../configuration#lan-ports), así
  que un marcador o un código escaneado siguen funcionando tras reiniciar.
  `yerd lan open` sobre un sitio ya abierto vuelve a mostrar la misma URL.
- **Solo se exponen los sitios que abres** en estos puertos, y solo mientras el
  modo LAN está activo. Abrir un sitio con el modo LAN desactivado guarda el
  puerto; se sirve después de `yerd lan enable`. El filtro de pares de rangos
  privados se aplica igual que en 80/443.
- **HTTP simple, sin elevación.** El demonio enlaza el puerto por sí mismo tanto
  en macOS como en Linux, así que no hay reenviador ni paso con `sudo`, y PHP ve
  la dirección real del dispositivo en `REMOTE_ADDR`. La petición conserva el
  `Host` que envió el dispositivo (`192.168.1.42:7400`); los servidores de
  aplicaciones reciben `X-Forwarded-Host` y `X-Forwarded-Proto: http`, y
  WordPress recibe la URL de LAN como su URL pública.
- **Cuidado con las URL `.test` en la aplicación.** Si `APP_URL` o `ASSET_URL`
  en el `.env` del sitio apuntan a un host `.test`, los enlaces y recursos
  construidos a partir de ellas no cargarán en el dispositivo. Yerd muestra un
  aviso; ponlas a la URL de LAN mientras pruebas, o construye las URL a partir
  de la petición.
- **El servidor de desarrollo de Vite sigue siendo local.** La recarga en vivo y
  los recursos de desarrollo de `@vite` apuntan al servidor de Vite de tu
  máquina, al que el dispositivo no puede llegar. Detén primero el servidor de
  desarrollo (`npm run dev`): mientras está en marcha, su archivo `hot` hace que
  `@vite` apunte a él. Después ejecuta `npm run build` para servir recursos
  compilados. Yerd lo indica cuando encuentra un archivo `vite.config.*`.
- **Se accede por dirección IP.** El puerto responde a un `Host` que sea una
  dirección IP (o el propio nombre `.test` del sitio) y rechaza cualquier otro
  nombre con `421 Misdirected Request`, para que una página web no pueda usar DNS
  rebinding para leer el sitio. Cerrar un sitio también corta las conexiones
  abiertas de los dispositivos con él.

`--json` muestra el puerto del sitio, su URL, si está escuchando y sus avisos.

## Cómo funciona {#how-it-works}

- **El proxy web, el resolvedor DNS y los puertos de los sitios que abres con
  `yerd lan open` se enlazan a `0.0.0.0`** mientras el modo LAN está activo. Un filtro de pares descarta cualquier conexión cuya dirección
  de origen no sea privada (RFC 1918 / enlace local / loopback): reduce el radio
  de impacto, **no** es autenticación, así que se sigue recomendando un
  cortafuegos en el equipo.
- **El DNS responde con horizonte dividido.** Tu propia máquina sigue resolviendo
  `.test` a `127.0.0.1`; los demás dispositivos de la LAN reciben la IP de LAN de
  tu máquina. IPv6 (`AAAA`) no se sirve en modo LAN.
- **Las bases de datos, la captura de correo, los dumps y el socket IPC siguen
  solo en loopback.** Solo la web, el DNS, el endpoint de arranque y los
  puertos de los sitios que abres con `yerd lan open` salen de loopback.
- Activarlo o desactivarlo **reinicia el demonio** (la dirección de enlace de un
  socket de escucha se fija al abrirlo), así que el cambio se aplica de verdad, no
  solo se guarda.

## Configuración privilegiada para los puertos 80/443 {#privileged-setup-for-ports-80-443}

Los dispositivos de la LAN esperan los puertos estándar. Enlazarlos requiere un
paso privilegiado único por máquina, el mismo mecanismo que el uso normal de
Yerd:

- **macOS:** ejecuta `sudo yerd elevate ports` (si no lo has hecho ya) **y**
  `sudo yerd elevate lan`. El primero instala el reenviador de puertos de
  loopback para el acceso desde el propio equipo; el segundo instala un
  reenviador de puertos de LAN que lleva el tráfico entrante de la LAN en 80/443
  a Yerd en tu IP de LAN. Quítalo más adelante con `sudo yerd unelevate lan`.

  El reenviador de LAN escucha en `0.0.0.0:80`/`443` (un comodín, para que se
  cargue al arrancar antes de que la red esté lista y sobreviva a cambios de tu
  IP de LAN). Descarta las conexiones dirigidas a loopback y las que vienen de
  direcciones que no están en rangos privados o de LAN (`10/8`, `172.16/12`,
  `192.168/16`, `169.254/16`). Reenvía a Yerd en tu IP de LAN, así que después de
  `yerd lan disable` las conexiones de la LAN se rechazan. Si usabas el acceso
  por LAN con una versión antigua de Yerd basada en `pf`, vuelve a ejecutar
  `sudo yerd elevate ports` y después `sudo yerd elevate lan` tras actualizar
  (cualquiera de los dos elimina ambas redirecciones antiguas de pf).
- **Linux:** ejecuta `sudo yerd elevate ports` una vez (concede
  `cap_net_bind_service`, que cubre el enlace a `0.0.0.0`). No hay un paso
  aparte para la LAN.

`yerd lan status` te dice si todo esto está en su sitio.

::: info `REMOTE_ADDR` en macOS
El reenviador de macOS es un relé TCP, así que en las peticiones que llegan desde
otro dispositivo el `REMOTE_ADDR` de PHP muestra la propia dirección de LAN de tu
Mac en lugar de la del dispositivo cliente. Las peticiones desde el propio equipo
no se ven afectadas.
:::

## Cortafuegos {#firewall}

Yerd no configura tu cortafuegos. Permite estos puertos solo desde tu subred de
LAN:

| Puerto | Protocolo | Uso |
| --- | --- | --- |
| 80, 443 | TCP | proxy web |
| 1053 | UDP + TCP | resolvedor DNS de `.test` (o el `dns_port` que hayas configurado) |
| 7073 | TCP | arranque de remote-setup (o el `lan_setup_port` que hayas configurado) |
| 7400-7599 | TCP | sitios abiertos con `yerd lan open` |

Ejemplo (`ufw`, sustituye la subred):

```sh
sudo ufw allow from 192.168.1.0/24 to any port 80,443,7073 proto tcp
sudo ufw allow from 192.168.1.0/24 to any port 7400:7599 proto tcp
sudo ufw allow from 192.168.1.0/24 to any port 1053
```

En macOS, el cortafuegos de aplicaciones pregunta una vez si permitir que `yerdd`
acepte conexiones entrantes; permítelo.

::: info IPv6
Yerd solo enlaza listeners IPv4 (`0.0.0.0`), así que hoy no hay nada a lo que
llegar por IPv6. Ten en cuenta, eso sí, que en general las reglas de cortafuegos
de IPv4 no cubren IPv6.
:::

## Preparar un dispositivo: `yerd remote-setup` {#provisioning-a-device-—-yerd-remote-setup}

Un dispositivo remoto necesita dos cosas para usar tus sitios `.test`: debe
**confiar en la CA de Yerd** (para HTTPS) y **resolver `.test`** hacia tu
máquina. `yerd remote-setup` imprime un comando que hace ambas cosas. Solo
funciona mientras el modo LAN está activo.

```sh
$ yerd remote-setup
Run this on the OTHER device (needs sudo, curl, and openssl):

  curl -fsS --retry 3 -o yerd-setup.sh 'http://192.168.1.42:7073/remote-setup?code=…' && [ "$(openssl dgst -sha256 -r yerd-setup.sh | cut -d' ' -f1)" = "<sha256>" ] && sudo bash yerd-setup.sh
```

Es una sola línea: descarga el instalador autocontenido, comprueba que su SHA-256
coincide y después lo ejecuta. El instalador incluye la CA de Yerd, así que no hay
nada más que descargar.

::: danger El hash es el ancla de confianza: compruébalo
El instalador se sirve por HTTP sin cifrar, así que su integridad depende por
completo del **SHA-256 que se imprime en tu pantalla**. El comando que pegas
comprueba la descarga contra ese hash y, ante cualquier discrepancia, la cadena
`&&` se detiene antes de que se ejecute `sudo`. El hash viaja por tus ojos, no por
la red: eso es lo que lo hace seguro. No lo quites del comando. El código es de un
solo uso y caduca en 15 minutos.
:::

Dispositivos compatibles: **macOS** y **Linux con dnsmasq o NetworkManager**. Un
equipo Linux que use **solo systemd-resolved** no es compatible (no puede
reenviar un único dominio a un puerto personalizado): instala dnsmasq o usa
NetworkManager. En Linux, la CA se instala en el directorio de anclas de
confianza que ofrezca la distribución (Debian/Ubuntu, RHEL/Fedora o Arch) **y** en
las bases de datos NSS del usuario del escritorio, para que Firefox, Chromium y
Brave también confíen en ella (en la medida de lo posible, cuando está presente
`certutil` de `nss` / `libnss3-tools`).

**Los dispositivos Windows no son compatibles.** Windows no tiene una forma
integrada de reenviar un único dominio a un servidor de nombres en un puerto no
estándar: sus reglas NRPT (`Add-DnsClientNrptRule`) aceptan una dirección de
servidor pero no un puerto, y el archivo `hosts` no puede expresar un comodín.
Apuntar un equipo Windows a Yerd requiere un proxy DNS local (como Acrylic)
configurado a mano, así que no hay script de arranque para él.

### Deshacerlo en un dispositivo {#undoing-it-on-a-device}

Yerd no puede revertir un dispositivo que no controla. En cada dispositivo
preparado, ejecuta el modo de desinstalación del instalador para quitar la CA
(almacén del sistema y bases de datos NSS de los navegadores) y la entrada del
resolvedor:

```sh
sudo bash yerd-setup.sh uninstall
```

## Equipos sin interfaz o siempre encendidos {#headless-always-on-hosts}

Si compartes desde una máquina en la que no mantienes la sesión iniciada, activa
una sesión de usuario persistente para que `yerdd` siga en ejecución (Linux):

```sh
sudo loginctl enable-linger "$(whoami)"
```

Consulta la [guía del demonio](./daemon) para más detalles.

## Desactivarlo {#turning-it-off}

```sh
yerd lan disable
```

Esto reinicia el demonio de vuelta en loopback. En macOS, el reenviador de puertos
de LAN es un estado privilegiado aparte: `yerd lan status` lo señala como residual
hasta que ejecutes `sudo yerd unelevate lan`. Un `yerd uninstall` completo también
lo elimina.
