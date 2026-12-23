# Diagnóstico {#diagnostics}

Dos comandos cubren casi todo:

- **`yerd status`**: una instantánea del demonio en directo: puertos, DNS, CA, pools de PHP (PID y memoria) y carga.
- **`yerd doctor`**: ejecuta todas las comprobaciones de estado, ordena los hallazgos por gravedad y muestra el comando exacto para corregir cada uno. Después, **`yerd doctor fix`** repara automáticamente los que son seguros y no necesitan privilegios.

Ambos leen del demonio, que posee todo el estado en tiempo de ejecución. La CLI es un cliente ligero, así que `status`, `doctor` y la app de escritorio nunca discrepan sobre lo que está en marcha.

## En la app de escritorio {#in-the-desktop-app}

La página **Diagnóstico** (fijada en la parte inferior de la barra lateral) refleja el diagnóstico de la CLI como una lista con un panel de detalles al lado. La lista agrupa cada hallazgo en **Problemas**, **Advertencias** e **Información**; selecciona uno para ver todos sus detalles y un comando de solución que se puede copiar. **Aplicar correcciones seguras** en la barra de herramientas aplica las reparaciones seguras de un clic (reiniciar un pool de PHP-FPM que ha fallado, o eliminar los ajustes sobrantes de un servicio), y **Volver a comprobar** vuelve a ejecutar el diagnóstico. En una máquina sana, el panel muestra **No se encontraron problemas**; si el demonio no puede ejecutar el diagnóstico, muestra **Diagnóstico no disponible** con un botón **Volver a comprobar**.

<ThemedImage light="/images/doctor-light.webp" dark="/images/doctor-dark.webp" alt="La página Diagnóstico de la app de escritorio de Yerd, con un aviso de actualización de PHP seleccionado y su comando de solución" />

Debajo de los hallazgos, **Permisos del sistema** muestra el estado a nivel del sistema operativo, cada uno con una acción de un clic tras un aviso del sistema operativo (la interfaz gráfica nunca se ejecuta como root):

- **CA local de confianza**: si los sitios HTTPS son de confianza en el almacén del sistema.
- **Resolvedor `.<tld>` instalado**: si el sistema operativo enruta `*.<tld>` al DNS de Yerd, donde `<tld>` es el TLD en el que sirves tus sitios (`.test` por defecto).
- **Puertos privilegiados 80/443**: si el demonio puede vincular los puertos estándar.

Selecciona un permiso que no esté concedido y **Corregir** ejecuta la acción privilegiada; una vez que Yerd lo ha concedido, **Revertir** lo deshace tras una confirmación en la app y el aviso del sistema operativo. **Corregir todo**, junto a la etiqueta Permisos del sistema, aparece cuando hay dos o más por corregir. Revertir el resolvedor restaura el anterior en macOS; revertir los puertos solo está disponible en macOS.

<ThemedImage light="/images/doctor-permissions-light.webp" dark="/images/doctor-permissions-dark.webp" alt="Diagnóstico con dos problemas y dos advertencias, el permiso de la CA local seleccionado y su botón Corregir" />

Consulta [Funciones](./desktop-app#doctor) para el resto de la interfaz gráfica.

### Cuando el demonio no arranca {#when-the-daemon-won-t-start}

Si la app no consigue iniciar el demonio, muestra un panel de diagnóstico con pistas extraídas de los propios registros del demonio, más las últimas líneas del registro de autorreparación de macOS (`yerd-gui-repair.log`; consulta [El demonio](./daemon#autostart)). Un caso que reconoce: un demonio en marcha cuyo esquema de configuración es más nuevo de lo que entiende la compilación del demonio (una actualización que no se aplicó del todo). El panel lo nombra de forma explícita y sugiere desactivar y volver a activar el elemento de inicio de sesión del demonio en Ajustes para forzar un nuevo registro, o eliminar cualquier copia antigua de `Yerd.app` que quede.

<ThemedImage light="/images/overview-start-failed-light.webp" dark="/images/overview-start-failed-dark.webp" alt="El Resumen tras un fallo al iniciar el demonio: la pista, el extracto del registro de arranque y Copiar diagnóstico" />

"Copiar diagnóstico" en ese panel reúne el final del registro del demonio, el final del registro de reparación y las pistas detectadas, para que un informe de error lo lleve todo en un solo pegado.

## Desde la línea de comandos {#from-the-command-line}

::: tip Consejo
Añade `--json` a cualquiera de los dos comandos para obtener una salida legible por máquinas. Los códigos de salida también importan: `yerd doctor` sale con `1` ante cualquier fallo grave y, si no, con `0`.
:::

### `yerd status` {#yerd-status}

Una instantánea de solo lectura, mostrada como un bloque. No tiene opciones aparte de la global `--json`.

```sh
yerd status
```

Una máquina sana tiene más o menos este aspecto:

```text
daemon    running (pid 4821, up 2h 13m, rss 6.2 MB)
version   2.0.2
tld       .test
http      80
https     443
dns       127.0.0.1:1053
ca        trusted: yes  (/Users/you/Library/Application Support/io.yerd.Yerd/ca/ca.cert.pem)
resolver  installed: yes
load      0.42 0.51 0.48
sites     3 parked, 1 linked, 2 secured

php
  8.5 (default)  running  pid 4830  /run/user/501/yerd/fpm-8.5.sock  rss 18.4 MB
  8.3            running  pid 4844  /run/user/501/yerd/fpm-8.3.sock  rss 17.1 MB
```

### Qué significa cada línea {#what-each-line-means}

| Línea | Notas |
|---|---|
| `daemon` | pid, tiempo en marcha, RSS. El proxy inverso y el servidor DNS se ejecutan dentro del demonio, así que una sola cifra de RSS cubre los tres. Se omite cuando no se puede leer (fuera de Linux o por un fallo transitorio). |
| `version` | La versión del demonio en marcha. Muestra `unknown` en demonios anteriores a que se informara de la versión. |
| `tld` | El TLD servido, p. ej. `.test`. |
| `http` / `https` | El puerto vinculado. Una alternativa al puerto privilegiado muestra `80 → 8080 (fallback)`; una redirección activa de macOS muestra `80 → 8080 (redirected)`. En ambos casos se puede llegar por el puerto solicitado. Cuando no se pudo vincular ni el puerto privilegiado ni su alternativa, la línea muestra en su lugar `not serving - couldn't bind 8080 (run yerd doctor)`: el demonio está en marcha pero no sirve ningún sitio. Consulta `WebPortsUnbound` de `doctor`. |
| `ports` (conflicto) | Solo se muestra cuando un proceso **que no es de Yerd** ocupa 80/443. Yerd confirma que la redirección llega realmente a *su* proxy (mediante una marca `Server: yerd`), así que un servidor web ajeno se indica como conflicto en lugar de confundirse con una redirección activa. Ejecuta `yerd doctor`. |
| `dns` | La dirección en la que está vinculado el servidor DNS integrado, o `not resolving - couldn't bind port 1053 (run yerd doctor)` cuando otra cosa ya ocupa ese puerto. Es un fallo leve: el demonio sigue en marcha (proxy, pools de PHP, IPC), solo que sin resolución de nombres `.test`. Consulta `DnsPortUnbound` de `doctor`. |
| `ca` | `trusted: yes / no / unknown`, más la ruta del certificado de la CA. `unknown` significa que la comprobación no pudo determinarlo, y no se trata como no fiable. |
| `resolver` | Si el resolvedor del sistema operativo enruta `*.<tld>` a Yerd. Tres estados (`yes` / `no` / `unknown`). |
| `load` | Cargas medias de 1/5/15 minutos. Se omite donde no está disponible. |
| `sites` | Recuentos de sitios estacionados, enlazados y protegidos (HTTPS). |
| `php` | Una línea por versión instalada: estado (`running` / `stopped` / `failed`), `pid` del maestro FPM, socket de escucha, RSS y `update→<patch>` cuando hay un parche más reciente. La predeterminada se marca con `(default)`. |

::: info Por qué los puertos indican "fallback"
Vincular 80 y 443 necesita elevación. Sin ella, el demonio recurre a los puertos sin root `8080`/`8443`. En macOS, `sudo yerd elevate ports` instala un reenviador de puertos de launchd para que 80/443 sigan llegando a la escucha sin root; `status` muestra `(redirected)` y `doctor` lo da por resuelto. Consulta [Elevación y privilegios](./elevation) y [HTTPS y certificados](./https).
:::

### `yerd doctor` {#yerd-doctor}

Ejecuta el conjunto completo de comprobaciones y muestra cada hallazgo con una marca de gravedad, una explicación y el comando de solución cuando corresponde.

```sh
yerd doctor
```

```text
⚠ Local CA not trusted
    HTTPS sites will show certificate warnings until the CA is trusted.
    → sudo yerd elevate trust
✗ PHP-FPM pool failed
    The PHP 8.5 FPM pool is not running.
    → fixed automatically by `yerd doctor fix`, or restart with `yerd use 8.5`
```

Cuando no hay ningún problema:

```text
✓ All checks passed
    Daemon, ports, DNS, CA, and PHP look healthy.
```

#### Gravedades {#severities}

| Marca | Gravedad | Significado |
|---|---|---|
| `✓` | `Ok` | Informativo o en buen estado. Nunca afecta al código de salida. |
| `⚠` | `Warn` | Un problema no fatal que conviene resolver (p. ej. la CA no es de confianza). |
| `✗` | `Fail` | Rompe el comportamiento esperado (p. ej. no hay PHP, un pool caído). Cualquier `Fail` sale con `1`. |

#### Qué comprueba doctor {#what-doctor-checks}

| Código | Gravedad | Significado | Solución |
|---|---|---|---|
| `DaemonDown` | `Fail` | La CLI no pudo contactar con el demonio por IPC. | `yerdd` |
| `WebPortsUnbound` | `Fail` | No se pudieron vincular ni los puertos web privilegiados ni su alternativa sin root (otra cosa ocupa ambos): el demonio está en marcha pero no sirve ningún sitio. Sustituye a `PortFallback`. | Libera los puertos o cambia los puertos alternativos en Ajustes ▸ Puertos de la aplicación, y reinicia el demonio |
| `PortFallback` | `Warn` | Un puerto privilegiado (por debajo de 1024) recurrió a la alternativa sin root y no se puede llegar a él por el puerto solicitado. En macOS esto también cubre un reenviador de puertos de Yerd (o una redirección pf antigua de una versión anterior de Yerd) que está instalado pero no llega a Yerd, lo que suele significar que otro servidor web ocupa 80/443. | `sudo yerd elevate ports` |
| `ForeignWebListener` | `Warn` | Un proceso **distinto de Yerd** escucha en 80/443 (confirmado mediante la marca `Server` del proxy, así que Yerd nunca se confunde con el intruso). Multiplataforma. Sustituye a `PortFallback` (salvo que haya un reenviador de puertos de Yerd instalado): la elevación no puede vincular un puerto que es de otro. | Detén el otro servidor web y luego `sudo yerd elevate ports` |
| `PortRedirectStale` | `Warn` | macOS: el reenviador de puertos instalado envía 80/443 a puertos en los que Yerd ya no escucha, así que los sitios `.test` de este Mac fallan aunque el demonio esté en marcha. | Reinicia el demonio si cambió de puertos hace poco y luego `sudo yerd elevate ports` (y `sudo yerd elevate lan` si el modo LAN está activado) |
| `LanRedirectStale` | `Warn` | macOS, con el modo LAN activado: el reenviador de puertos LAN envía 80/443 a puertos en los que Yerd ya no escucha, así que los demás dispositivos llegan a un puerto muerto. | `sudo yerd elevate lan` |
| `LegacyPortRedirect` | `Warn` | macOS: los puertos 80/443 siguen pasando por la redirección pf que instaló una versión anterior de Yerd. Puede que siga funcionando, pero OrbStack, Docker o Compartir Internet pueden romperla, e impide que funcione iCloud Private Relay. | `sudo yerd elevate ports` (y luego `sudo yerd elevate lan` si el modo LAN está activado) |
| `DnsPortUnbound` | `Warn` | Otro proceso ocupa el puerto DNS (`dns_port`). El demonio sigue en marcha, solo que sin resolución de `*.test`; es independiente de las comprobaciones de puertos web anteriores, así que aparece incluso junto a `WebPortsUnbound`. | Libera ese puerto o cámbialo en Ajustes ▸ Puertos de la aplicación y reinicia. Vuelve a ejecutar `sudo yerd elevate resolver` si el puerto cambió |
| `CaNotTrusted` | `Warn` | La CA local no está en el almacén de confianza del sistema, así que HTTPS muestra avisos. | `sudo yerd elevate trust` |
| `PhpCaNotTrusted` | `Warn` | El paquete de CA del PHP incluido (`cacert.pem`) falta o está obsoleto, así que el HTTPS de PHP hacia `.test` falla con el cURL error 60. **Se corrige automáticamente.** | `yerd doctor fix` (reconstruye el paquete; reinicia Yerd si persiste) |
| `ResolverNotInstalled` | `Warn` | El resolvedor del sistema operativo no enruta `*.<tld>` al DNS de Yerd. | `sudo yerd elevate resolver` |
| `ResolverPointsElsewhere` | `Warn` | Hay un resolvedor para `*.<tld>` instalado, pero envía las consultas a otro sitio que no es la dirección DNS de Yerd (por ejemplo, un resto de Valet o Herd en el puerto 53). Se notifica en lugar de `ResolverNotInstalled`. | `sudo yerd elevate resolver` |
| `StaleResolver` | `Warn` | Sigue instalado un resolvedor de Yerd para un TLD que ya no usas, normalmente porque un cambio de TLD no pudo eliminarlo. Un hallazgo por archivo, con su ruta. | El hallazgo muestra el comando exacto: `sudo rm <ruta>`, más una recarga de systemd-resolved o NetworkManager cuando el archivo lo necesita. Con NetworkManager también elimina el interruptor dnsmasq de Yerd cuando ningún TLD de Yerd lo necesita ya |
| `TldNotResolving` | `Warn` | El resolvedor de tu TLD apunta a Yerd, pero un nombre de prueba bajo él sigue sin resolverse hacia este equipo. Reinstalar el resolvedor no ayuda: en macOS la causa suele ser una respuesta en caché o una VPN o un perfil DNS; en Linux, un resolvedor del sistema que omite systemd-resolved (`/etc/resolv.conf` debe indicar `127.0.0.53`) o el dnsmasq de NetworkManager, o una VPN o una configuración DNS personalizada. | macOS: `sudo dscacheutil -flushcache; sudo killall -HUP mDNSResponder`. Linux: revisa `cat /etc/resolv.conf` |
| `NoPhpInstalled` | `Fail` | No hay ninguna versión de PHP instalada. | `yerd install php <default>` |
| `DefaultPhpNotInstalled` | `Fail` | La versión de PHP predeterminada no está instalada (otras sí). | `yerd install php <default>` |
| `FpmPoolFailed` | `Fail` | Un maestro FPM supervisado ha muerto. **Se corrige automáticamente.** | `yerd doctor fix`, o `yerd use <version>` |
| `PhpUpdateAvailable` | `Ok` | Hay un parche más reciente (solo se notifica; Yerd nunca actualiza en silencio). | `yerd update php <version>` |
| `ResolverBackupSaved` | `Ok` | Al instalar el resolvedor se sustituyó un `/etc/resolver/<tld>` existente (p. ej. un resto de Valet/Herd); se guardó una copia de seguridad con marca de tiempo. `sudo yerd unelevate resolver` la restaura automáticamente. | _(ninguna)_ |
| `NoSites` | `Ok` | Aún no hay sitios configurados. | `yerd park <dir>` o `yerd link <name> <dir>` |
| `DomainShadowed` | `Warn` | Dos sitios reclaman el mismo dominio, así que uno se ha quitado del enrutamiento. Qué sitio gana puede depender del orden de exploración de directorios, así que puede cambiar al reiniciar (suele ser resultado de una configuración editada a mano). | Haz que los dominios de cada sitio sean únicos con `yerd domain remove` o `yerd domain primary` |
| `ServiceOverrideInvalid` | `Warn` | Una línea del archivo `conf.d/50-local.<ext>` editado a mano de un servicio indica una directiva que gestiona el propio Yerd, o no se interpreta como ninguna directiva. Un hallazgo por cada línea incorrecta, con el nombre del archivo y el número de línea. | Edita el archivo (Yerd nunca lo reescribe) y luego `yerd service restart <SVC>` |
| `StaleServiceEntry` | `Warn` | Un servicio no tiene ninguna versión instalada, pero Yerd aún guarda sus ajustes, normalmente por una desinstalación en una versión anterior de Yerd, así que Añadir servicio lo rechaza. **Se corrige automáticamente**; los datos se conservan. | `yerd doctor fix` |
| `OutboundProxyUnreachable` | `Warn` | El proxy saliente que usa Yerd (manual o detectado) no aceptó una conexión TCP, así que las descargas y las comprobaciones de actualizaciones fallarán. El mensaje indica el proxy (con la contraseña oculta) y de dónde procede. | `yerd network proxy test`, y luego corrige el proxy o ejecuta `yerd network proxy off` |
| `OutboundProxyPacUnsupported` | `Warn` | El modo Sistema encontró un script PAC o WPAD y ningún proxy fijo. Yerd no puede evaluar PAC, así que se conecta directamente. Consulta [Proxy saliente](./corporate-networks). | Configura el proxy manualmente o ejecuta un proxy local compatible con PAC, como px: `yerd network proxy set http://127.0.0.1:3128` |
| `AllGood` | `Ok` | No hay ningún otro problema. | _(ninguna)_ |

::: tip Sin falsas alarmas
Varias comprobaciones tienen tres estados. La confianza en la CA y la instalación del resolvedor solo se señalan cuando el demonio está seguro de que faltan; un resultado `unknown` no dice nada. Del mismo modo, `NoPhpInstalled` suprime `DefaultPhpNotInstalled`, una redirección de puertos activa en macOS suprime `PortFallback`, y un conflicto `ForeignWebListener` también suprime `PortFallback` (el aviso del proceso ajeno es el hallazgo preciso y accionable: elevar no servirá mientras otro proceso sea dueño del puerto).
:::

### `yerd doctor fix` {#yerd-doctor-fix}

Realiza las reparaciones seguras y sin privilegios, vuelve a diagnosticar y lista lo que todavía necesita tu intervención.

```sh
yerd doctor fix
```

```text
applied fixes:
  ✓ restarted PHP 8.5 FPM pool

still needs attention:
  ⚠ Local CA not trusted
      → sudo yerd elevate trust
```

Si no había nada que se pudiera corregir automáticamente:

```text
no automatic fixes were applicable
```

#### Las correcciones automáticas son solo las seguras {#auto-fixes-are-safe-only}

`doctor fix` solo aplica por su cuenta reparaciones rápidas, idempotentes y sin privilegios: **reiniciar un pool de PHP-FPM que ha fallado**, **reconstruir el paquete de CA del PHP incluido** (`cacert.pem`) cuando falta o está obsoleto, y **eliminar los ajustes sobrantes de un servicio** (sus datos se conservan). Todo lo privilegiado o con consecuencias se deja para que lo ejecutes tú, y aparece en "still needs attention" con el comando exacto:

- Confiar en la CA (`sudo yerd elevate trust`)
- Instalar el resolvedor DNS (`sudo yerd elevate resolver`)
- Conceder la capacidad o la redirección de puertos (`sudo yerd elevate ports`)
- Instalar o actualizar PHP (`yerd install php …`, `yerd update php …`)

::: warning Advertencia
`yerd doctor fix` no ejecutará `sudo` por ti. Las correcciones privilegiadas siempre requieren que ejecutes tú mismo el comando `sudo yerd elevate …` sugerido. Consulta [Elevación y privilegios](./elevation).
:::

#### Cómo funciona fix {#how-fix-works}

```text
1. daemon builds a StatusReport
2. plan_auto_fixes(report)  ->  failed FPM pools become RestartFpm; a stale PHP CA bundle becomes RebuildPhpCaBundle; a stale service entry becomes ClearStaleServiceEntry
3. daemon performs each restart, recording success/failure  ->  "applied fixes"
4. daemon re-builds a fresh StatusReport and re-diagnoses
5. remaining Warn/Fail findings  ->  "still needs attention"
```

El paso 4 vuelve a diagnosticar sobre el estado posterior a la corrección, así que un pool reiniciado con éxito no vuelve a aparecer; un reinicio fallido se muestra con `✗` en "applied fixes" y el hallazgo persiste. El código de salida sigue a lo que queda: `1` solo si sigue habiendo algún `Fail`.

### Todo junto {#putting-it-together}

Un ciclo típico de resolución de problemas:

```sh
yerd status          # what's the daemon doing now?
yerd doctor          # what's wrong and how do I fix it?
yerd doctor fix      # repair the safe stuff
sudo yerd elevate trust   # run any privileged command doctor surfaced
yerd doctor          # confirm everything is green
```

## Relacionado {#related}

- [El demonio](./daemon): qué supervisa `yerdd` y cómo se compone `status`.
- [Elevación y privilegios](./elevation): las correcciones privilegiadas que señala doctor.
- [Versiones de PHP](./php-versions): la instalación, la versión predeterminada y los pools de FPM.
- [HTTPS y certificados](./https) y [DNS y dominios .test](./dns): las comprobaciones de confianza de la CA y del resolvedor.
- [Referencia CLI](../reference/cli/): todos los comandos y opciones.
- Para la lógica del diagnóstico, consulta el [crate yerd-doctor](/developer/crates/yerd-doctor) y su [código fuente en GitHub](https://github.com/forjedio/yerd).
