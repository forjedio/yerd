# HTTPS y certificados {#https-certificates}

Yerd da a cada sitio `.test` un certificado HTTPS real y de confianza sin trabajo manual: sin OpenSSL, sin `mkcert`, sin copiar archivos `.pem` de un lado a otro. Confías en una única autoridad de certificación local **una sola vez** durante la configuración, y a partir de ahí cada sitio que proteges recibe un certificado nuevo y válido para el navegador en el momento en que lo necesita.

Esta página explica cómo funciona, cómo activar y desactivar HTTPS por sitio, y la pequeña cantidad de confianza que concedes durante el paso único de elevación.

## Resumen rápido {#the-short-version}

```sh
# One-time: trust Yerd's local CA in your OS trust store (run via sudo).
sudo yerd elevate trust

# Per site: turn HTTPS on, then off.
yerd secure my-app      # -> https://my-app.test  (green padlock)
yerd unsecure my-app    # -> back to http://my-app.test only
```

Después de `elevate trust`, `https://my-app.test` carga en tu navegador con un certificado válido: sin avisos y sin excepciones que aceptar.

## Cómo funciona el HTTPS automático {#how-automatic-https-works}

El TLS de Yerd vive en el crate `yerd-tls`, construido por completo sobre bibliotecas en Rust puro:

- **[rcgen](https://github.com/rustls/rcgen)** genera y firma los certificados.
- **[rustls](https://github.com/rustls/rustls)** termina el TLS en el proxy inverso.

**No hay OpenSSL en ningún punto** de la pila, ni llamadas externas a `mkcert`. Emitir un certificado es una llamada a una biblioteca, no un proceso externo.

Hay dos capas de certificados:

```mermaid
flowchart TD
    CA["CA local de Yerd<br/>(raíz autofirmada, de confianza una vez)"] -->|firma| Leaf["certificado hoja por sitio<br/>(p. ej. my-app.test)"]
    Leaf -->|servido por| Proxy["proxy inverso rustls"]
    Proxy --> Browser["tu navegador (candado verde)"]
```

### 1. La autoridad de certificación local {#_1-the-local-certificate-authority}

Cuando el demonio (`yerdd`) arranca por primera vez, genera una única CA local, un certificado raíz autofirmado llamado **"Yerd Local CA"**, y guarda su certificado y su clave privada en el directorio de datos del demonio. La clave queda restringida a tu cuenta de usuario (`0600`), y el certificado público se escribe legible para todos pero no *escribible* por el grupo ni por otros, para que el asistente de confianza pueda rechazar un archivo manipulado.

Algunas propiedades deliberadas de esta CA:

- Es una clave **ECDSA P-256** (fijada de forma explícita, no la predeterminada de una biblioteca).
- Está marcada como CA con una **restricción de longitud de ruta de 0**, así que solo puede firmar certificados hoja, nunca CA intermedias.
- Su periodo de validez es de unos **10 años** desde su generación.

La CA expone una **huella SHA-256** estable calculada sobre el DER de su certificado. Esa huella es el límite de seguridad que se usa allí donde se instala o comprueba la confianza; el nombre del archivo en disco y cualquier valor mostrado son solo etiquetas legibles.

::: info Una CA, muchos sitios
Nunca generas una CA por sitio. Hay exactamente una CA por máquina, y todos los certificados de sitio los firma ella. Por eso solo confías una vez.
:::

### 2. Certificados hoja por sitio {#_2-per-site-leaf-certificates}

Yerd **no** emite por adelantado certificados para sitios que no has visitado. En su lugar, el proxy emite un certificado hoja **de forma diferida, en la primera petición HTTPS** a un host. El flujo dentro del almacén de certificados del demonio es:

1. Llega un handshake TLS con un nombre de host SNI (por ejemplo `my-app.test`).
2. El almacén consulta su caché en memoria. Si acierta, reutiliza la clave en caché.
3. Si **falla**, pide a la CA que emita una hoja nueva para ese nombre de host, guarda el certificado hoja y su clave como archivos PEM junto a la CA, los convierte en una clave de firma de rustls, la guarda en caché y completa el handshake.

Los nombres de host SNI se normalizan primero (se quita el punto final y se pasan a minúsculas), así que `my-app.test`, `MY-APP.TEST` y `my-app.test.` resuelven al mismo certificado en caché.

Cada hoja es un certificado moderno que solo usa SAN:

- **Sin Common Name**: la identidad vive por completo en los Subject Alternative Names, como esperan los navegadores actuales.
- **Extended Key Usage: `serverAuth`**, además de los usos de clave `digitalSignature` y `keyEncipherment`.
- Un **Authority Key Identifier** que lo vincula a la CA.
- Un periodo de validez corto (algo más de un año) con un inicio ligeramente retrasado para tolerar desfases de reloj.
- Su propia **clave privada recién generada**: las claves de las hojas nunca se comparten con la CA ni entre sí.

### SAN comodín {#wildcard-sans}

La capa de emisión acepta **nombres DNS comodín** como `*.my-app.test` como Subject Alternative Names, junto al nombre de host sin comodín. Las entradas SAN se validan como nombres DNS `IA5String` (ASCII); los nombres no ASCII se rechazan con un error claro que señala la entrada problemática. Esto es lo que permite que un único certificado cubra un sitio y sus subhosts cuando hace falta. Se emite una hoja comodín cuando registras un dominio comodín para un sitio con `yerd domain add <site> '*.<site>.test'`.

::: tip Por qué una hoja por host en lugar de un certificado grande
Emitir bajo demanda mantiene los certificados limitados exactamente a los nombres de host que usas, y hace que añadir un sitio nuevo nunca requiera volver a confiar en nada: la nueva hoja ya está firmada por la CA en la que confiaste el primer día.
:::

## Confiar en la CA (una vez) {#trusting-the-ca-once}

Ni tu sistema operativo ni tus navegadores confían en una CA autofirmada hasta que la añades a un almacén de confianza. Ese único acto es el paso que se hace una sola vez:

```sh
sudo yerd elevate trust
```

Esta es la **única** parte de HTTPS que necesita root, y forma parte de la configuración única más amplia. Consulta [Elevación y privilegios](./elevation) para ver el panorama completo de qué se ejecuta con privilegios y por qué.

Por dentro, `yerd elevate trust` no hace el trabajo privilegiado por sí mismo. Pide al demonio la ruta del certificado de la CA, verifica que ese archivo pertenece a tu usuario y no es escribible por todos, y luego invoca el pequeño binario auditable **`yerd-helper`** para instalar la CA en el almacén de confianza del sistema. El asistente recibe argumentos tipados, nunca invoca un shell, nunca toca la red, hace exactamente una cosa y termina.

Cómo llega la CA al almacén del sistema depende de la plataforma:

| Plataforma | Qué hace `yerd-helper` |
|---|---|
| macOS | `security add-trusted-cert -d -r trustRoot -k /Library/Keychains/System.keychain` (el mismo enfoque que usa `mkcert`) |
| Debian / Ubuntu / Alpine | escribe en `/usr/local/share/ca-certificates` y luego ejecuta `update-ca-certificates` |
| RHEL / Fedora / CentOS | escribe en `/etc/pki/ca-trust/source/anchors` y luego ejecuta `update-ca-trust extract` |
| Arch | escribe en `/etc/ca-certificates/trust-source/anchors` y luego ejecuta `trust extract-compat` |

La instalación es **idempotente**. En macOS, `security` devuelve un código distinto de cero inofensivo cuando el certificado ya está presente; Yerd reconoce ese caso (confirmando que la huella está realmente en el llavero System) y lo trata como un éxito. Un fallo real, como un aviso de autenticación cancelado o un llavero bloqueado, sigue mostrándose como error.

### Firefox y otras apps NSS {#firefox-and-other-nss-apps}

Firefox (y algunas otras herramientas) **no usan el almacén de confianza del sistema operativo**. Mantienen su propia base de datos de certificados NSS por perfil. Yerd lo gestiona por separado: puede instalar la CA en cada base de datos NSS que encuentre (los perfiles de Firefox y `~/.pki/nssdb`) usando `certutil`.

Este paso se hace **en la medida de lo posible**:

- Si `certutil` no está en tu `PATH`, Yerd lo registra y continúa en lugar de hacer fallar toda la operación. (Instala las herramientas NSS de tu distribución, a menudo `libnss3-tools`, para habilitar la confianza en Firefox.)
- Los resultados de cada perfil se registran por separado, así que una base de datos que falte no bloquea las demás.

::: warning ¿Firefox sigue avisando? Instala certutil
Si Chrome/Safari muestran el candado verde pero Firefox muestra un aviso de certificado, casi seguro que la instalación NSS se omitió porque `certutil` no estaba disponible. Instálalo y vuelve a ejecutar el paso de confianza.
:::

## PHP y la CA local {#php-and-the-local-ca}

Tu navegador y el `curl` de tu shell confían en el HTTPS de `.test` en cuanto ejecutas `sudo yerd elevate trust`, porque leen el almacén de confianza del sistema operativo. El **PHP incluido es distinto**: verifica TLS con su propio paquete de certificados de OpenSSL, no con el llavero del sistema. Sin ayuda, una llamada HTTPS desde PHP a un sitio `.test` protegido falla aunque el navegador esté conforme:

```php
Http::get('https://site-b.test/api/example');
// cURL error 60: SSL certificate problem: unable to get local issuer certificate
```

Yerd lo soluciona automáticamente. Al arrancar el demonio, escribe un paquete gestionado, `cacert.pem`, en su directorio de datos (los certificados raíz públicos de tu host **más** la CA de Yerd) y apunta el PHP incluido hacia él mediante `openssl.cafile` y `curl.cainfo`, tanto para FPM (apps servidas) como para la CLI (`artisan`, `tinker`, `composer`). Así, `Http`/Guzzle de Laravel, `file_get_contents('https://…')` y curl verifican los certificados `.test` igual que el navegador.

::: info El HTTPS público nunca se sacrifica
El paquete gestionado siempre incluye las raíces públicas de tu host, así que PHP sigue verificando el HTTPS de internet real (Composer, API externas). Si Yerd no encuentra ninguna raíz del host, deja a propósito intacto el almacén de confianza predeterminado de PHP en lugar de arriesgarse a romper el HTTPS público, y `yerd doctor` lo señalará.
:::

Si una llamada HTTPS desde PHP a un sitio `.test` sigue fallando con `cURL error 60` tras actualizar Yerd, lo más probable es que el demonio aún no se haya reiniciado (el paquete se escribe al arrancar). Ejecuta `yerd doctor`: detecta un paquete ausente u obsoleto y puede reconstruirlo:

```sh
yerd doctor        # reports "PHP doesn't trust the local CA" if wrong
yerd doctor fix    # rebuilds cacert.pem
```

Para llamadas directas a `php` en tu shell, asegúrate de que el entorno de Yerd está configurado con `yerd path install` (exporta `PHPRC` para que la CLI lea el `php.ini` de Yerd).

## Activar y desactivar HTTPS por sitio {#turning-https-on-and-off-per-site}

HTTPS es un interruptor por sitio. Ambos comandos reciben el **nombre** de un sitio (no una URL):

```sh
yerd secure my-app      # serve my-app over HTTPS
yerd unsecure my-app    # stop serving my-app over HTTPS
```

| Comando | Efecto |
|---|---|
| `yerd secure <site>` | Marca el sitio con HTTPS activado. (En un sitio estacionado, lo convierte en una entrada enlazada explícita para que el indicador tenga dónde guardarse.) |
| `yerd unsecure <site>` | Quita el indicador de HTTPS; el sitio solo se sirve por HTTP plano. |

Ambos son comandos normales **sin privilegios**: llamadas ligeras de la CLI que el demonio aplica a su configuración de sitios. No necesitas `sudo` para proteger o desproteger un sitio; el único paso privilegiado es confiar en la CA, y eso ya lo hiciste una vez.

Puedes ver de un vistazo qué sitios están protegidos:

```sh
yerd sites
```

La lista de sitios muestra el tipo de cada sitio, la versión de PHP, la raíz de documentos y si HTTPS está activado. Para una instantánea completa del demonio, incluido si la CA es de confianza en el almacén de tu sistema, usa:

```sh
yerd status
```

Si `yerd status` indica que la CA no es de confianza, es la señal para ejecutar `sudo yerd elevate trust`. El diagnóstico de Yerd también te llevará ahí:

```sh
yerd doctor
```

::: tip Añade --json en cualquier sitio
Todos los comandos aceptan `--json` para obtener una salida legible por máquinas, útil si automatizas la configuración de sitios con scripts o integras Yerd en CI.
:::

## Retirar la confianza {#removing-trust}

Si alguna vez quieres sacar la CA de tus almacenes de confianza, revierte la elevación:

```sh
sudo yerd unelevate trust
```

También es idempotente: si la huella de la CA no está en el almacén del sistema, simplemente no hay nada que quitar y el comando termina con éxito sin decir nada.

## Ver también {#see-also}

- [Elevación y privilegios](./elevation): el modelo completo de configuración única y el límite de privilegios de `yerd-helper`.
- [Sitios](./sites): estacionar, enlazar y gestionar los sitios que proteges.
- [DNS y dominios .test](./dns): cómo llega `*.test` al proxy en primer lugar.
- [Referencia CLI](../reference/cli/): todos los comandos y opciones.
- Código fuente: [`yerd-tls`](https://github.com/forjedio/yerd/tree/main/crates/yerd-tls) y [`yerd-helper`](https://github.com/forjedio/yerd/tree/main/bin/yerd-helper) en GitHub.
