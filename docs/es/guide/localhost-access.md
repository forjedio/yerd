# Acceso a localhost {#localhost-access}

La experiencia de Yerd de "escribe `app.test` y ya" necesita que el resolvedor del sistema operativo esté enrutado a su DNS (`sudo yerd elevate resolver`). En una máquina bloqueada donde **no puedes** hacerlo, los nombres `*.test` no resuelven en absoluto, así que normalmente te quedarías atascado.

Esta página es la salida. Yerd sirve **todos** los sitios a través de `http://localhost` a secas y te deja elegir cuál, así que puedes seguir trabajando sin derechos de administrador.

## Resumen rápido {#the-short-version}

- ¿`*.test` no resuelve? Abre **`http://localhost:8080/~app.test`**: Yerd fija ese origen a `app.test` y listo.
- ¿No tienes una URL en mente? Abre **`http://localhost:8080/`** y elige un sitio de la lista.
- ¿Fijado al sitio equivocado? Abre **`http://localhost:8080/~`** para quitar la fijación y volver a ver el selector.
- ¿Lo usas desde scripts? Envía **`X-Yerd-Site: app.test`** y olvídate de las cookies.
- Es **solo HTTP** y **un sitio por navegador a la vez** (consulta [las salvedades](#the-caveats)).

::: tip Esta es la alternativa, no lo predeterminado
Si puedes instalar el resolvedor, hazlo: la experiencia con `.test` es mejor. Esta página es para cuando de verdad no puedes. (`8080` es el *puerto HTTP sin root*; es el predeterminado pero es [configurable](../reference/configuration), así que sustitúyelo por tu puerto real en toda la página.)
:::

## Por qué lo necesitarías {#why-you-d-need-it}

Llegar a `app.test` requiere dos cambios a nivel del sistema operativo, ambos con `sudo` una vez: enrutar `.test` al DNS de Yerd y (opcionalmente) vincular los puertos 80/443. Consulta [Elevación y privilegios](./elevation). Si no puedes ejecutar `sudo yerd elevate resolver` (un portátil gestionado, una máquina de CI, un contenedor), entonces:

- El navegador no puede resolver `app.test`, así que la barra de direcciones es un callejón sin salida.
- Pero el proxy del demonio **sí** escucha en `127.0.0.1:8080` (el [puerto sin root](./elevation#the-rootless-fallback)).
- Una petición a `http://localhost:8080` llega con `Host: localhost`, que no coincide con ningún sitio, así que Yerd necesita otra forma de saber *a qué* sitio te refieres.

Esa "otra forma" son los tres mecanismos siguientes.

## Tres formas de llegar a un sitio {#three-ways-to-reach-a-site}

### 1. La URL de cambio `/~` (recomendada) {#_1-the-switch-url-recommended}

Abre:

```
http://localhost:8080/~app.test
```

Yerd reconoce el prefijo `/~<domain>`, **fija** el origen `localhost:8080` a `app.test` (con una cookie) y te redirige a `/`. A partir de ahí, cada petición `http://localhost:8080/...` la sirve `app.test`, incluidos los enlaces absolutos y recursos propios de la app (`/css/app.css`, `redirect('/dashboard')`), porque el origen del navegador *es* realmente `localhost:8080`.

Para **cambiar** a otro sitio, abre su URL `/~` (`http://localhost:8080/~blog.test`); la fijación se mueve. Una ruta después del dominio se conserva tras la redirección, así que `…/~app.test/orders/42` te lleva a `/orders/42` de `app.test`.

```mermaid
sequenceDiagram
    participant B as Navegador
    participant P as proxy de yerdd (127.0.0.1:8080)
    B->>P: GET /~app.test/orders/42
    P-->>B: 303 → /orders/42  (Set-Cookie: yerd-site=app)
    B->>P: GET /orders/42  (Cookie: yerd-site=app)
    P-->>B: 200  (servido por app.test)
```

También funciona una **etiqueta sin TLD**: `http://localhost:8080/~app` fija `app` igual que `/~app.test`.

**Volver al selector:** abre `http://localhost:8080/~` (sin dominio) para quitar la fijación y ser redirigido a `/`, que vuelve a mostrar el selector.

### 2. El selector de sitios {#_2-the-site-picker}

¿No recuerdas el nombre? Abre el origen a secas (o cualquier ruta) en un navegador:

```
http://localhost:8080/
```

Si aún no hay ningún sitio fijado, Yerd devuelve una pequeña **página de selección** con la lista de tus sitios. Haz clic en uno y Yerd lo fija y te lleva a la ruta que pediste en un principio. El selector es una página normal del navegador: solo aparece en navegaciones (peticiones HTML), así que nunca interfiere con los recursos ni con las llamadas a la API.

### 3. El encabezado `X-Yerd-Site` (para clientes de API) {#_3-the-x-yerd-site-header-for-api-clients}

Los scripts y los clientes de API no deberían tener que seguir redirecciones y llevar cookies. Envía un encabezado en su lugar:

```sh
curl -H 'X-Yerd-Site: app.test' http://localhost:8080/api/orders
```

Esa petición, y solo esa, la sirve `app.test`. Sin redirección, sin cookie, sin estado. Funcionan tanto una etiqueta sin TLD (`X-Yerd-Site: app`) como el alias sin guion `X-Yerdsite`.

## En la app de escritorio y la CLI {#in-the-desktop-app-cli}

Rara vez escribirás estas URL a mano. Cuando el resolvedor no está instalado, Yerd muestra automáticamente los enlaces correctos:

- Los botones "Abrir" de la **app de escritorio** (Sitios, Resumen y el asistente de creación de sitios) apuntan a `http://localhost:8080/~<name>.test` en lugar de `https://<name>.test`, y sus descripciones emergentes indican la salvedad de solo HTTP.
- **`yerd status`** muestra una línea de ayuda: `reach sites at http://localhost:8080/~<name>.test`.

Así que los botones simplemente funcionan; la mecánica anterior es para cuando lo manejas a mano o desde un script.

## Las salvedades {#the-caveats}

::: warning Solo HTTP
No hay certificado TLS para `localhost` (los certificados de Yerd son por sitio `.test`), así que esta vía es solo `http://`. Aquí el proxy no redirige un sitio protegido a HTTPS.

Las apps que **fijan su propio esquema o host** pueden seguir dando problemas:

- `URL::forceScheme('https')` o un middleware que fuerce HTTPS te mandará a un `https://localhost` que no está escuchando.
- Un `APP_URL=http://app.test` fijo (usado para generar URL, correos, etc.) o URL absolutas guardadas en una base de datos (WordPress) apuntarán fuera de `localhost`.

La solución es apuntarlos temporalmente al origen localhost (p. ej. `APP_URL=http://localhost:8080`) o instalar el resolvedor.
:::

::: warning Un sitio por navegador a la vez
La fijación es una cookie en el origen `localhost`, así que un navegador sirve **un** sitio fijado a la vez. Cambiar es un clic (otro enlace `/~` o el selector); `http://localhost:8080/~` quita la fijación directamente y te devuelve al selector. Varios sitios a la vez implica varios navegadores o perfiles, o instalar el resolvedor. Los clientes de API que usan `X-Yerd-Site` no se ven afectados; cada petición es independiente.
:::

::: info ¿No se sirve nada?
Si `yerd doctor` indica que el demonio no pudo vincular sus puertos web en absoluto (otro proceso los ocupa), no hay ningún origen al que llegar y estos enlaces no servirán: libera el puerto o cambia el [puerto configurado](../reference/configuration) de Yerd primero. Consulta [Diagnóstico](./diagnostics).
:::

## Ver también {#see-also}

- [DNS y dominios .test](./dns): cómo funciona la resolución de `.test` cuando *sí* puedes elevar
- [Elevación y privilegios](./elevation): la configuración única con `sudo` y la alternativa de puertos sin root
- [HTTPS y certificados](./https): por qué no hay certificado para `localhost`
- [Diagnóstico](./diagnostics): `yerd doctor` y el estado de los puertos
