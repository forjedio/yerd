---
description: "Una guía paso a paso para cambiar a Yerd desde Laravel Herd, Valet o Lerd: detén primero los servicios de la otra herramienta, eleva Yerd, verifica y vuelve atrás limpiamente si quieres."
---

# Cambiar a Yerd {#switching-to-yerd}

Yerd, [Laravel Herd](https://herd.laravel.com), [Valet](https://laravel.com/docs/valet) y [Lerd](https://github.com/lerd-env/lerd) hacen el mismo trabajo a nivel de sistema operativo para el desarrollo local, lo que significa que todos recurren a los **mismos tres recursos del sistema**:

- **Los puertos 80 y 443**: solo un proceso puede escuchar en cada uno a la vez.
- **El resolvedor de `*.test`**: una ruta de resolución del sistema por TLD (`/etc/resolver/test` en macOS, o fragmentos de systemd-resolved/NetworkManager en Linux).
- **Una CA local de confianza**: cada herramienta instala la suya en el almacén de confianza del sistema.

Como cada uno solo puede tener un dueño, **dos herramientas no pueden funcionar a la vez** sin pelearse por los puertos y el DNS. Por eso, cambiar consiste sobre todo en traspasar esas tres cosas limpiamente: detener la herramienta antigua, dejar que Yerd tome los puertos y el resolvedor, y (si alguna vez vuelves) devolvérselos.

::: tip La única regla
**Detén los servicios de la otra herramienta antes de ejecutar `sudo yerd elevate`.** Todo lo demás son detalles.
:::

¿Aún lo estás decidiendo? Mira cómo [se compara Yerd con Herd, Lerd, Flock y EnvKit](/es/vs/).

Esta guía es para cambiar en *máquinas que ya usas* para desarrollar en PHP. En una máquina limpia no hay nada que migrar: sigue [Primeros pasos](./getting-started).

## Antes de empezar {#before-you-start}

- **El código de tus proyectos está a salvo.** Ninguna de estas herramientas es dueña de tu código fuente: solo sirven carpetas. Cambiar modifica *quién sirve* `*.test`, no tus archivos. No necesitas mover ni copiar ningún proyecto.
- **Las versiones de PHP no se trasladan.** Yerd instala sus propias [compilaciones de PHP ya preparadas](./php-versions); no reutiliza el PHP de Herd/Valet/Homebrew. [Primeros pasos](./getting-started) explica cómo instalar las versiones que necesitas.
- **Puedes mantener instalada la herramienta antigua.** No tienes que desinstalar Herd/Valet/Lerd para probar Yerd; simplemente no puedes tener ambas *sirviendo* a la vez. Mantenerla instalada hace que volver atrás sea trivial.
- **Los ajustes de cada sitio pueden venir contigo.** Yerd [importa](./importing-from-other-tools) la versión de PHP, el HTTPS, los dominios y los servicios de cada proyecto desde Herd, Valet, Lerd, Flock y EnvKit a un `.yerd.toml`. Solo lee los archivos de la otra herramienta, así que ejecuta la importación antes de desinstalarla.

::: warning Los subdominios son solo del dominio raíz por defecto
Si dependías de que Valet/Herd resolviera implícitamente *cualquier* subdominio de un sitio (`api.my-app.test`, `admin.my-app.test`, ...), ten en cuenta que en Yerd un sitio responde por defecto solo a su dominio raíz exacto `my-app.test`. Registra explícitamente los que necesites, o recupera el antiguo comportamiento comodín con `yerd domain add my-app '*.my-app.test'`. Consulta la [referencia de dominios](../reference/cli/domains).
:::

## Paso 1: detener la otra herramienta {#step-1-stop-the-other-tool}

Detén lo que esté sirviendo `*.test` ahora mismo para que libere los puertos 80/443 y deje de responder al DNS de `.test`. Elige tu herramienta:

### Desde Laravel Herd {#from-laravel-herd}

Herd ejecuta `nginx` + `dnsmasq` como servicios en segundo plano.

- **Cierra Herd** (o, en la app, pausa/detén sus servicios), **o** desde la terminal:
  ```sh
  herd stop          # stop Herd's nginx/php/dnsmasq services
  ```
- Herd puede volver a lanzar sus servicios al iniciar sesión. Si cambias de forma definitiva, cierra Herd por completo (y plantéate quitarlo de los Ítems de inicio) para que no vuelva a quedarse con el puerto 80 en el próximo reinicio.

### Desde Laravel Valet {#from-laravel-valet}

Valet ejecuta `nginx` + `dnsmasq` mediante Homebrew.

```sh
valet stop         # stop nginx + dnsmasq (releases 80/443 and *.test DNS)
```

Para ir más allá y que Valet elimine también sus propios ganchos de DNS/loopback:

```sh
valet uninstall    # removes Valet's nginx/dnsmasq config (keeps your sites list)
```

`valet stop` basta para cambiar; `valet uninstall` es para una migración permanente. Ejecuta
`yerd migrate valet` antes de `valet uninstall --force`, que borra `~/.config/valet` y, con ella,
la lista de sitios que importa Yerd.

### Desde Lerd {#from-lerd}

Lerd ejecuta tu stack en **contenedores Podman sin root**.

```sh
lerd stop          # stop Lerd's containers (frees 80/443)
```

Si algún contenedor suelto sigue ocupando un puerto, detenlo directamente con `podman stop <name>` (o usa `podman ps` para encontrarlo).

### Cualquier otra herramienta {#any-other-tool}

El principio es el mismo: **detén lo que esté escuchando en 80/443 y respondiendo a `*.test`.** Para encontrar quién ocupa los puertos:

```sh
# macOS / Linux - who holds 80 and 443?
sudo lsof -nP -iTCP:80 -sTCP:LISTEN
sudo lsof -nP -iTCP:443 -sTCP:LISTEN
```

## Paso 2: instalar Yerd {#step-2-install-yerd}

Con la otra herramienta detenida, sigue **[Primeros pasos](./getting-started)** para instalar Yerd y completar su recorrido de bienvenida del primer inicio: instala e inicia el demonio, instala una versión de PHP y estaciona una carpeta de proyectos, todo desde la app.

Después trae tus sitios: **Importar desde…** en la página **Sitios**, o `yerd migrate herd` (o `valet`, `lerd`, `flock`), estaciona las mismas carpetas, enlaza los mismos sitios y escribe los ajustes de cada proyecto. Consulta [Importar desde otras herramientas](./importing-from-other-tools).

Puedes hacer todo esto **antes** de elevar: sin elevación, Yerd sirve en los [puertos alternativos sin root](./elevation#the-rootless-fallback) `8080`/`8443`, así que puedes comprobar que funciona (`http://my-app.test:8080`) mientras la herramienta antigua está detenida.

## Paso 3: elevar Yerd {#step-3-elevate-yerd}

Entrega a Yerd los tres ganchos del sistema. En la app de escritorio es el botón **Diagnóstico → Corregir todo**; desde la terminal:

```sh
sudo yerd elevate          # trust the CA · route *.test · allow 80/443
```

Esto confía en la CA local de Yerd, apunta el resolvedor de `*.test` al DNS de Yerd y permite que el demonio sirva en 80/443 (un reenviador de puertos de launchd en macOS, `setcap` en Linux). Consulta [Elevación y privilegios](./elevation) para saber exactamente qué hace cada paso.

::: tip macOS guarda una copia de tu resolvedor anterior
En macOS, si ya existe un `/etc/resolver/test` (un resto de Valet/Herd), `yerd elevate resolver` **guarda una copia de seguridad** antes de reemplazarlo, para que [volver atrás](#switching-back) pueda restaurar exactamente tu DNS anterior. Linux no tiene mecanismo de copia de seguridad; el archivo drop-in simplemente se añade o se elimina.
:::

## Paso 4: verificar {#step-4-verify}

```sh
yerd doctor        # checks CA trust, the *.test resolver, ports, PHP, and sites
```

`doctor` es la referencia para comprobar que el cambio es limpio. Fíjate en:

- **`ForeignWebListener`**: algo *que no es Yerd* sigue ocupando el 80 o el 443. Es la herramienta antigua, que no se ha detenido del todo (vuelve al [Paso 1](#step-1-stop-the-other-tool)). Yerd lo detecta comprobando si el puerto tiene su propia marca `Server: yerd`.
- **Los puertos han vuelto a 8080/8443**: la elevación no ha conseguido los puertos privilegiados (a menudo por la misma causa). Vuelve a detener la otra herramienta y ejecuta de nuevo `sudo yerd elevate ports`.
- **Resolvedor / CA sin configurar**: vuelve a ejecutar el `sudo yerd elevate <target>` correspondiente.

Después abre `https://my-app.test`, con candado incluido.

::: warning Vacía el DNS / reinicia el navegador
Tras los cambios en el resolvedor, tu sistema operativo o tu navegador pueden seguir guardando en caché la respuesta antigua (o un HSTS/redirección de la herramienta anterior). Si un sitio `.test` no se resuelve o muestra un aviso de certificado:

```sh
# macOS - flush the DNS cache
sudo dscacheutil -flushcache; sudo killall -HUP mDNSResponder
```

En Linux, Yerd recarga por ti el gestor de resolución compatible que detecta. Reinicia el navegador si un sitio se queda atascado en la CA antigua o en una redirección HTTPS.
:::

## Usarlas en paralelo (sin cambiar) {#running-side-by-side-without-switching}

Si solo quieres *probar* Yerd sin renunciar a tu herramienta actual, **no lo eleves**. Deja que la otra herramienta siga siendo dueña de 80/443 y de `*.test`, y accede a los sitios de Yerd en sus puertos sin root:

- `http://my-app.test:8080` / `https://my-app.test:8443`

Así se evita cualquier conflicto, pero es un modo de prueba, no la experiencia de "escribir la URL y listo". Para que Yerd sea la opción predeterminada, detén la otra herramienta y eleva Yerd.

## Volver atrás {#switching-back}

Volver atrás es el proceso inverso: devolver los tres ganchos a la otra herramienta.

1. **Revierte la elevación de Yerd** para que libere el resolvedor, la confianza en la CA y los puertos:
   ```sh
   sudo yerd unelevate        # revert all three
   ```
   - En **macOS**, `unelevate resolver` **restaura la copia de seguridad del resolvedor** hecha en el Paso 3 (devolviendo el DNS a su estado anterior a Yerd), y `unelevate ports` elimina el reenviador de puertos. Si usaste el [acceso por LAN](../reference/cli/lan), ejecuta también `sudo yerd unelevate lan`; si no, el reenviador de LAN sigue ocupando 80/443 y la otra herramienta no puede enlazarlos.
   - En **Linux**, elimina los fragmentos de resolución de systemd-resolved y NetworkManager del TLD, y mantiene el interruptor compartido de NetworkManager mientras otro TLD de Yerd lo siga usando. `setcap` no tiene una reversión limpia, así que `unelevate ports` solo imprime el comando manual (`sudo setcap -r <path-to-yerdd>`): no pasa nada por dejarlo, pero ejecútalo si quieres eliminarlo.

2. **Detén el demonio de Yerd** para que no ocupe los puertos cuando arranque la otra herramienta:
   ```sh
   yerd stop          # or quit the desktop app (which stops the daemon)
   ```

3. **Vuelve a iniciar los servicios de la otra herramienta** y deja que recupere los puertos, el DNS y su propia CA:
   ```sh
   valet start        # Valet  (or `valet install` if you uninstalled it)
   # herd start / launch Herd
   # lerd start
   ```

4. **Vacía el DNS** (consulta el aviso anterior) y reinicia el navegador.

::: tip No pasa nada por confiar en ambas CA
Volver atrás no *requiere* eliminar la CA de Yerd: tener más de una CA local de confianza en el almacén del sistema es inofensivo (el navegador confía en los certificados de cualquiera de ellas). `sudo yerd unelevate trust` elimina la de Yerd si quieres un almacén ordenado; el asistente solo elimina el certificado cuyo sujeto es `Yerd Local CA`, nunca la raíz de nadie más.
:::

## Eliminar Yerd por completo {#removing-yerd-entirely}

Si no vas a volver, haz una desinstalación completa, que ejecuta el mismo `unelevate` (los tres objetivos) **antes** de borrar los binarios, para que los cambios del sistema se reviertan mientras `yerd-helper` sigue existiendo para revertirlos:

```sh
sudo yerd uninstall        # un-elevates, then removes daemon, config, data, binaries
```

Ejecútalo **con `sudo`**: los cambios de confianza/resolvedor/puertos no se pueden deshacer una vez que el asistente ha desaparecido. Consulta la [referencia de Desinstalar](../reference/cli/uninstall).

## Consulta también {#see-also}

- [Primeros pasos](./getting-started): instalación y primer sitio
- [Importar desde otras herramientas](./importing-from-other-tools): trae los ajustes de cada sitio
- [Elevación y privilegios](./elevation): exactamente qué cambian `elevate`/`unelevate`
- [DNS y dominios .test](./dns): cómo funciona la resolución de `*.test`
- [HTTPS y certificados](./https): la CA local y los certificados por sitio
- [Diagnóstico](./diagnostics): `yerd doctor` y lo que comprueba
