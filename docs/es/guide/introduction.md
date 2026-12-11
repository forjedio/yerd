# ¿Qué es Yerd? {#what-is-yerd}

Yerd es un entorno de desarrollo PHP local rápido, sin root y de código abierto. Sirve tus proyectos en dominios `.test` por HTTP y HTTPS, ejecuta una versión de PHP distinta en cada sitio y lo gestiona todo desde un pequeño demonio en segundo plano. Sin Docker, sin `sudo` para el trabajo diario y sin suscripción.

Si has usado [Laravel Herd](https://herd.laravel.com), ya conoces el atractivo: abres `https://my-app.test` y simplemente funciona: la versión de PHP correcta, un certificado de confianza, sin complicaciones. Yerd hace lo mismo, en macOS y Linux, y es completamente de código abierto.

<ThemedImage light="/images/overview-light.webp" dark="/images/overview-dark.webp" alt="El panel Resumen de la app de escritorio de Yerd" />

## ¿Por qué Yerd? {#why-yerd}

Montar PHP en local de la forma tradicional implica combinar un servidor web, una herramienta DNS, un flujo para certificados y alguna manera de alternar entre versiones de PHP. Docker oculta ese cableado, pero a cambio de descargas de imágenes y una máquina virtual que no querías. Yerd te da el mismo resultado con procesos nativos y sencillos:

- **Sitios sin configuración.** Pon un proyecto en una carpeta estacionada y estará disponible al instante en `<name>.test`, sin archivos de configuración ni hosts virtuales. [Sitios →](./sites)
- **HTTPS que simplemente funciona.** Yerd emite bajo demanda un certificado de confianza para cada sitio: candado verde, sin avisos del navegador y sin pelearte con `mkcert`. [HTTPS →](./https)
- **Cualquier versión de PHP, por sitio.** Instala tantas versiones como necesites y asigna a cada proyecto la que quiera. [Versiones de PHP →](./php-versions)
- **Sin root por diseño.** Tras una única configuración inicial, nada se ejecuta como administrador: el demonio, la CLI y la app se ejecutan con tu usuario. [Elevación →](./elevation)
- **Ligero y nativo.** Un pequeño demonio (menos de 32 MB), sin contenedores, sin máquina virtual y sin Electron. Las compilaciones de PHP solo se descargan cuando las pides.
- **Todo incluido.** Bases de datos, cachés y búsqueda (MySQL, MariaDB, PostgreSQL, MongoDB, Redis mediante Valkey, Meilisearch), captura de correo, envío en directo de los dumps de Laravel y [uso compartido](./sharing) público con un clic mediante Cloudflare Tunnel vienen integrados, no como añadidos.
- **También apps de Laravel Rust.** Un proyecto de [Laravel Rust](./laravel-rust) obtiene el mismo dominio `.test` y HTTPS. Yerd compila y ejecuta el propio servidor de la app cuando abres el sitio, sin configuración. [Laravel Rust →](./laravel-rust) Las apps de [Laravel Go](./laravel-go) se sirven de la misma forma.
- **Autodiagnóstico.** Las comprobaciones de estado integradas muestran qué falla y reparan por ti los problemas seguros. [Diagnóstico →](./diagnostics)

## Una herramienta, dos formas de manejarla {#one-tool-two-ways-to-drive-it}

Por dentro, Yerd es un único demonio en segundo plano que se encarga de todo: tus sitios, PHP, HTTPS y DNS. Lo manejas como prefieras:

- la **[app de escritorio](./desktop-app)**, una app nativa en la bandeja del sistema (la que se ve arriba), o
- la **[línea de comandos `yerd`](../reference/cli/)**, de primera clase y totalmente automatizable.

Ambas son simples clientes del mismo demonio, así que un cambio en una aparece en la otra al instante: nunca pueden discrepar sobre lo que está en marcha.

## Cómo funciona {#how-it-works}

Cuando abres `https://my-app.test`:

1. El DNS integrado de Yerd responde a `*.test` con tu propia máquina (`127.0.0.1`).
2. Su proxy inverso asocia la dirección con un sitio y pasa la petición a la versión de PHP correcta.
3. En los sitios seguros sirve HTTPS con un certificado de la autoridad de certificación local de Yerd: se confía en ella una vez y vale en todas partes.

Ese es todo el recorrido, y todo vive dentro del único demonio. ¿Te interesan los detalles internos? Consulta la descripción de la [arquitectura](/developer/architecture).

## Una pequeña muestra {#a-quick-taste}

```sh
yerd install php 8.5          # grab a PHP version
yerd park ~/Sites             # serve every project in a folder
yerd secure my-app            # turn on trusted HTTPS
# open https://my-app.test - done
```

La guía [Primeros pasos](./getting-started) lo recorre desde una máquina limpia.

## Para quién es Yerd {#who-yerd-is-for}

- **Desarrolladores de PHP y Laravel** que quieren sitios `.test` al estilo de Herd y HTTPS de confianza en macOS o Linux.
- **Quien alterna entre varias versiones de PHP** y necesita una concreta para cada proyecto.
- **Quien prefiere no usar Docker** para el desarrollo local y opta por procesos nativos y ligeros.
- **Desarrolladores afines al código abierto** que quieren una herramienta que puedan leer, auditar y a la que puedan contribuir.

## Próximos pasos {#next-steps}

- [Primeros pasos](./getting-started): instala Yerd y sirve tu primer sitio.
- [Funciones](./desktop-app): un recorrido por todo lo que Yerd puede hacer, pantalla a pantalla.
- [Comparativas](/es/vs/): cómo se compara Yerd con [Laravel Herd](/es/vs/laravel-herd), [Lerd](/es/vs/lerd), [Flock](/es/vs/flock) y [EnvKit](/es/vs/envkit).
