# DNS y dominios .test {#dns-test-domains}

Abres `http://blog.test` y algo tiene que convertir ese nombre en una dirección en la que tu máquina escuche. Yerd lo resuelve con un pequeño resolvedor DNS integrado que responde por un TLD (`.test` por defecto), más un cambio único que apunta tu sistema operativo hacia él.

## Resumen rápido {#the-short-version}

- El demonio `yerdd` ejecuta un servidor DNS integrado. Responde a `*.test` con `127.0.0.1` (`A`) y `::1` (`AAAA`).
- Le dices a tu sistema operativo que envíe ahí las consultas de `.test`, una sola vez: `sudo yerd elevate resolver`.
- A partir de ahí es automático. Estaciona o enlaza un proyecto y `<name>.test` resuelve a loopback, donde espera el proxy inverso de Yerd.

```mermaid
flowchart TD
    B1["navegador"] -->|"¿blog.test?"| OS["resolvedor del SO<br/>(.test enrutado a Yerd)"]
    OS --> DNS["DNS integrado de yerdd"]
    DNS -->|responde| IP["A 127.0.0.1 / AAAA ::1"]
    B2["navegador"] -->|HTTP/HTTPS| Proxy["proxy inverso de yerdd en 127.0.0.1"]
```

::: tip ¿Por qué `.test`?
`.test` está reservado (RFC 6761) y nunca puede existir en internet, así que enrutarlo a tu máquina no puede ocultar un sitio real. El TLD es configurable; consulta la [Referencia de configuración](../reference/configuration).
:::

## El resolvedor integrado {#the-embedded-resolver}

El resolvedor vive en el crate `yerd-dns`, construido sobre `hickory-dns`. Es autoritativo exactamente para una zona (tu TLD) y nada más: nunca reenvía, nunca guarda en caché y nunca toca la red.

| Consulta | Respuesta en la red |
|---|---|
| `app.test`, `A` | `NOERROR`, `A 127.0.0.1` |
| `app.test`, `AAAA` | `NOERROR`, `AAAA ::1` |
| `app.test`, cualquier otro qtype (MX, TXT, …) | `NOERROR`, respuesta vacía |
| `test` (vértice del TLD sin nombre) | `NOERROR`, respuesta vacía |
| etiqueta mal formada dentro de la zona (`.test`, `app..test`) | `NXDOMAIN` autoritativo |
| fuera de la zona (`app.com`, `testify`) | `REFUSED`, bit `AA` desactivado |

Conviene saber:

- Se resuelve cualquier profundidad de subdominio. `a.b.c.app.test` apunta a loopback igual que `app.test`, y la coincidencia no distingue mayúsculas de minúsculas. Que un nombre resuelva a loopback no significa que un sitio responda por él: el enrutamiento es tarea del proxy inverso, y desde la v2 un sitio solo responde a los dominios registrados para él, así que un nombre que resuelve en DNS puede seguir dando 404 en el proxy hasta que lo asocies con `yerd domain add`.
- Los registros llevan un TTL de 60 segundos (`ANSWER_TTL_SECS`), así que los resolvedores no se aferran a respuestas obsoletas cuando cambia tu configuración.
- Las consultas fuera de la zona devuelven `REFUSED` con el bit `AA` desactivado. Si tu sistema operativo enruta aquí por error una consulta que no es de `.test`, el bit desactivado le indica que pregunte en otro sitio en lugar de fiarse de una respuesta falsa.
- No se emite ningún `SOA` en la sección de autoridad de las respuestas `NXDOMAIN`/`NODATA`.

::: info Solo lectura por diseño
El servidor DNS no contiene ninguna lógica sobre tus sitios. Dice "eso es loopback" para toda la zona; el enrutamiento al proyecto y la versión de PHP correctos ocurre después, en el proxy inverso. Consulta [Sitios](./sites) y [El demonio](./daemon).
:::

### Cómo lo vincula el demonio {#how-the-daemon-binds-it}

El demonio vincula el resolvedor en `127.0.0.1` en el [`dns_port`](../reference/configuration) de `yerd.toml`. El valor predeterminado es **1053** (`DEFAULT_DNS_PORT`): ni el `5353` disputado por mDNS ni el `53` privilegiado, para que el demonio sin privilegios pueda vincularlo.

UDP y TCP se vinculan en la misma dirección. Con `dns_port = 0`, el kernel elige un puerto efímero y se reintenta hasta que UDP y TCP coinciden. Aun así, es mejor un puerto fijo, porque la configuración del resolvedor que guarda tu sistema operativo fija `127.0.0.1:<port>`, y un puerto estable mantiene ese archivo válido entre reinicios.

::: warning Mantén el puerto estable
Si `dns_port` cambia (o usaste `0`), la configuración escrita por `yerd elevate resolver` puede apuntar a un puerto en el que no escucha nada. `yerd doctor` lo detecta comparando la configuración con la dirección DNS actual del demonio. Reinicia Yerd para que vincule el puerto configurado y luego vuelve a ejecutar `sudo yerd elevate resolver`.
:::

::: warning Un fallo al vincular no es fatal
Si otro proceso ya ocupa `dns_port`, el demonio **no** aborta: arranca en modo degradado, sin resolución de `*.test`, mientras el proxy inverso, los pools de PHP y el servidor IPC siguen funcionando con normalidad. `yerd status` muestra `dns       not resolving - couldn't bind port <port> (run yerd doctor)` en lugar de la dirección vinculada, y `yerd doctor` emite un aviso `DnsPortUnbound`. Libera el puerto o cambia `dns_port` en Ajustes ▸ Puertos de la aplicación y reinicia el demonio. Consulta [Diagnóstico](./diagnostics).
:::

## Apuntar el sistema operativo a Yerd {#pointing-the-os-at-yerd}

Configurar el resolvedor del sistema operativo necesita root, así que lo hace el binario auditable `yerd-helper`, una sola vez:

```sh
sudo yerd elevate resolver
```

Esta es una parte de la configuración única. El comando completo también hace la confianza de la CA y la capacidad de puertos:

```sh
sudo yerd elevate            # trust + resolver + ports, in one go
```

El uso diario nunca vuelve a necesitar root. Para deshacerlo:

```sh
sudo yerd unelevate resolver
```

En macOS, deshacer es una **restauración**: si se guardó una copia de seguridad de un resolvedor anterior cuando Yerd tomó el control (ver abajo), `unelevate resolver` la vuelve a poner y borra las copias guardadas; sin copia de seguridad, elimina el archivo de Yerd. En Linux elimina los fragmentos del TLD de ambos backends (el drop-in de systemd-resolved y la regla dnsmasq de NetworkManager), y también el interruptor compartido de NetworkManager `yerd-dnsmasq.conf`, salvo que otro TLD de Yerd siga teniendo una regla en `dnsmasq.d`.

Instalar y desinstalar son operaciones idempotentes: reinstalar una configuración que ya es correcta no cambia nada (y no escribe ninguna copia de seguridad), y desinstalar algo que no existe termina con éxito sin decir nada.

Consulta [Elevación y privilegios](./elevation) para el modelo de privilegios y la [Referencia CLI](../reference/cli/) para todas las opciones.

### Mecanismo por plataforma {#per-platform-mechanism}

| Plataforma | Mecanismo | Archivo escrito | Recarga |
|---|---|---|---|
| **macOS** | archivo `resolver(5)` por TLD | `/etc/resolver/<tld>` | Ninguna (se lee en la siguiente consulta) |
| **Linux** (systemd-resolved) | configuración drop-in | `/etc/systemd/resolved.conf.d/yerd-<tld>.conf` | `systemctl reload-or-restart systemd-resolved` |
| **Linux** (NetworkManager) | plugin dnsmasq y ruta por dominio | `/etc/NetworkManager/conf.d/yerd-dnsmasq.conf`, `/etc/NetworkManager/dnsmasq.d/yerd-<tld>.conf` | `nmcli general reload conf,dns-full` |
| **Linux** (otro resolvedor) | rechazado | - | - |
| **Windows** | regla NRPT | - | *planificado* |

#### macOS {#macos}

Yerd escribe un archivo con el nombre del TLD (p. ej. `/etc/resolver/test`) con un comentario marcador y dos directivas:

```text
# Managed by Yerd.
nameserver 127.0.0.1
port 1053
```

Yerd considera suyo un archivo de aquí cuando lleva ese marcador o, en el caso de archivos escritos antes de que existiera el marcador, cuando apunta a la dirección DNS de Yerd.

macOS lo lee en la siguiente consulta, así que no hay nada que recargar.

Si ya existe un archivo ahí (un resto de Valet o Herd) y no apunta a Yerd, el asistente hace una copia de seguridad antes de sobrescribirlo. Un archivo de una versión anterior de Yerd (uno con el marcador) simplemente se sobrescribe, así que nunca se restaura después. Las copias se guardan en `/Library/Application Support/io.yerd.Yerd/resolver-backups/` como `<tld>-<unix-seconds>.conf`, y `yerd doctor` informa de la más reciente. Un archivo que ya es correcto se deja como está.

`sudo yerd unelevate resolver` revierte esto: restaura la copia de seguridad más reciente sobre `/etc/resolver/<tld>` y luego borra las copias guardadas. La restauración está protegida: el asistente solo vuelve a escribir una copia que pertenece a root, no es un enlace simbólico y se interpreta como un archivo de resolvedor válido, así que una copia manipulada o basura se omite y se hace una simple eliminación.

::: tip La línea `port` es imprescindible
Un `nameserver 127.0.0.1` a secas (lo que dejan Valet/Herd) usa por defecto el puerto `53`, donde no escucha nada de Yerd. La comprobación `is_installed` exige que tanto el servidor de nombres como el puerto coincidan con el demonio en marcha, así que un archivo obsoleto se lee como "no instalado" y se reescribe en la siguiente elevación.
:::

#### Linux: drop-in de systemd-resolved {#linux-systemd-resolved-drop-in}

En sistemas con systemd-resolved, Yerd escribe `/etc/systemd/resolved.conf.d/yerd-<tld>.conf`:

```ini
[Resolve]
DNS=127.0.0.1:1053
Domains=~test
```

El prefijo `~` es el marcador de solo enrutamiento de systemd: usa este servidor solo para nombres bajo `test`, sin convertir a Yerd en el resolvedor global. Después, el asistente ejecuta:

```sh
systemctl reload-or-restart systemd-resolved
```

La detección es conservadora. Yerd solo considera que systemd-resolved está al mando si existe `/run/systemd/resolve` o si `/etc/resolv.conf` lleva el marcador `systemd-resolved` en sus primeras líneas.

Una ruta solo cuenta como instalada cuando el backend activo envía el TLD a la dirección y el puerto DNS de Yerd. Mientras el interruptor de NetworkManager de Yerd está activado, decide su regla dnsmasq; si no, decide el drop-in de systemd-resolved, así que un archivo sobrante del backend inactivo nunca cuenta. Si no hay drop-in, Yerd también acepta un archivo `/etc/systemd/dns-delegate.d/yerd-<tld>.dns-delegate` que proporcione la configuración del sistema (consulta [Sistemas declarativos](./elevation#declarative-systems-nixos)). Yerd nunca escribe ni elimina ese archivo.

#### Linux: NetworkManager con dnsmasq {#linux-networkmanager-with-dnsmasq}

Cuando resolved no está y se detecta NetworkManager, Yerd escribe una sobrescritura `[main] dns=dnsmasq` y una regla acotada como `server=/test/127.0.0.1#1053`. Los ejecutables `dnsmasq` y `nmcli` ya deben estar instalados; Yerd no instala paquetes del sistema. Tras la recarga solo de DNS, Yerd comprueba durante un máximo de cinco segundos hasta que el resolvedor local de NetworkManager responde a una consulta de prueba de `.test`, mientras el DNS de destino normal y el de la VPN siguen pasando por NetworkManager.

Si la recarga falla, el asistente restaura los dos fragmentos anteriores e intenta recargar la configuración previa. Al revertir la elevación se elimina la regla del TLD en `dnsmasq.d`. El interruptor compartido `[main] dns=dnsmasq` se mantiene mientras otro TLD de Yerd siga teniendo una regla ahí, y desaparece con la última, lo que restaura el modo DNS anterior de NetworkManager. Otros gestores de resolvedor siguen sin soporte; Yerd nunca edita `/etc/resolv.conf` directamente porque suele regenerarse.

#### Windows: NRPT (planificado) {#windows-nrpt-planned}

Windows está en la [hoja de ruta](./services). El plan enruta `.test` mediante la Name Resolution Policy Table (NRPT), el mecanismo nativo de Windows por sufijo, junto con IPC por named pipes y el almacén de certificados del sistema. Hoy no está implementado; en plataformas sin soporte, las operaciones del resolvedor devuelven un error `Unsupported`.

## Cambiar el TLD {#changing-the-tld}

Yerd sirve `.test` por defecto. Puedes cambiar a otro TLD de una sola etiqueta, como `.yerd`, desde **Ajustes ▸ Sufijo de dominio** en la aplicación de escritorio, o desde una terminal:

```sh
sudo yerd tld set yerd    # serve sites on *.yerd
sudo yerd tld reset       # back to *.test
```

Un cambio necesita root porque sustituye el resolvedor del sistema. Yerd instala el resolvedor del nuevo TLD, quita el del antiguo, y después guarda el nuevo TLD y reinicia el demonio con él. Si algún paso falla, o cancelas la petición de contraseña, Yerd deshace los pasos anteriores y se queda en el TLD antiguo. Si no se puede confirmar la reversión o el reinicio, `yerd tld set` termina con el código `74`; ejecuta `yerd doctor` para ver qué hay que corregir. Solo se ejecuta un cambio a la vez: un segundo `yerd tld set` iniciado mientras tanto, desde la aplicación o una terminal, se rechaza. Pulsar Ctrl-C o cerrar la terminal no detiene un cambio a medias; Yerd lo termina o lo deshace antes. Salir de `.test` requiere que su resolvedor ya esté instalado (`sudo yerd elevate resolver`); volver a `.test` siempre funciona.

Yerd rechaza:

- los TLD públicos, es decir, cualquier TLD de ICANN como `com`, `dev` o `app`, porque dirigir uno a tu máquina ocultaría sitios reales;
- `local`, `localhost`, `onion` y `invalid`, que las redes, Tor y los navegadores tratan de forma especial;
- los nombres que parecen un número, como `123` o `0x1f`, porque los navegadores interpretan un host que termina en uno como una dirección IP;
- las etiquetas `xn--` (Punycode), que los navegadores rechazan salvo que se decodifiquen como nombres internacionalizados válidos;
- los nombres con más de una etiqueta (`dev.test`) o con caracteres no válidos en una etiqueta DNS.

::: warning Cambiar el TLD puede causar problemas inesperados
Yerd traslada sus propios nombres: los sitios, los proxies y los túneles responden en el nuevo TLD, y los certificados HTTPS se emiten bajo demanda para los nuevos nombres. Nada fuera de Yerd se actualiza. Las URL de los proyectos como `APP_URL` en `.env` o el `siteurl` de WordPress, los marcadores del navegador y los demás dispositivos configurados para acceder a Yerd conservan el TLD antiguo hasta que los cambies.
:::

Tras un cambio, `yerd doctor` comprueba que un nombre bajo el nuevo TLD se resuelve hacia Yerd, e informa de cualquier resolvedor de Yerd que haya quedado para un TLD antiguo, apunte a la dirección que apunte, junto con el comando que lo elimina. `sudo yerd uninstall` también los elimina.

## Comprobar que funciona {#verifying-it-works}

`yerd status` muestra la dirección DNS que vinculó el demonio y si el sistema operativo apunta a ella:

```sh
yerd status
# …
# dns       127.0.0.1:1053
```

Cuando la resolución falla, `yerd doctor` lo señala e indica la solución (normalmente `sudo yerd elevate resolver`):

```sh
yerd doctor
yerd doctor fix     # auto-repairs the safe ones
```

Puedes consultar el resolvedor directamente. Es autoritativo para toda la zona, así que cualquier nombre `.test` devuelve loopback:

```sh
# Ask Yerd's resolver on its port:
dig @127.0.0.1 -p 1053 anything.test A
#   anything.test.   60   IN   A   127.0.0.1

dig @127.0.0.1 -p 1053 anything.test AAAA
#   anything.test.   60   IN   AAAA   ::1
```

Para confirmar que el sistema operativo enruta `.test` (no solo el puerto de Yerd): en macOS, `dscacheutil -q host -a name app.test` devuelve `127.0.0.1`; en Linux con systemd-resolved, `resolvectl query app.test` muestra la respuesta de `127.0.0.1:1053`.

## Relacionado {#related}

- [HTTPS y certificados](./https): confiar en la CA local para que los sitios `.test` muestren el candado
- [Sitios](./sites): estacionar y enlazar proyectos con nombres `.test`
- [Acceso a localhost](./localhost-access): llegar a los sitios cuando `.test` no se puede enrutar
- [Elevación y privilegios](./elevation): el `sudo` único y lo que toca
- [El demonio](./daemon): cómo `yerdd` vincula y supervisa el resolvedor
- [Referencia de configuración](../reference/configuration): `dns_port` y el TLD
- Para profundizar como desarrollador: [yerd-dns](/developer/crates/yerd-dns) y [yerd-platform](/developer/crates/yerd-platform)

Código fuente: [github.com/forjedio/yerd](https://github.com/forjedio/yerd).
