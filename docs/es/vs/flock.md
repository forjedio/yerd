---
layout: CompareLayout
pageClass: compare-page
slug: flock
title: 'Alternativa a Flock PHP: Yerd vs Flock'
description: ¿Comparas Flock y Yerd para el desarrollo local con Laravel y PHP? Los dos funcionan de forma nativa, sin Docker. Yerd añade licencia MIT, PHP de 7.4 a 8.5 en todos los sistemas, acceso por LAN y workers por sitio. Una comparación honesta.

hero:
  pill: COMPARACIÓN · ACTUALIZADA EN DICIEMBRE DE 2026
  lines:
    - YERD VS FLOCK.
  accent: DOS HERRAMIENTAS NATIVAS, COMPARADAS.
  tagline: Flock y Yerd coinciden en lo importante (procesos nativos, sin Docker, sin plan de pago, código abierto). Se diferencian en la licencia, el alcance de la CLI y el flujo de trabajo diario con Laravel.
  actions:
    - theme: brand
      text: Empezar →
      link: /es/guide/getting-started
    - theme: alt
      text: Comparar funciones
      link: '#features'

verdict:
  yerd:
    title: Elige Yerd si
    points:
      - Quieres una licencia MIT permisiva en lugar de AGPL-3.0.
      - Mantienes apps antiguas en PHP 7.4 u 8.0 en un Mac o en Linux.
      - Quieres que los workers de colas, Horizon y Vite se inicien por sitio y se detengan en reposo.
      - Pruebas en tu móvil por la LAN, o compartes a través de ngrok o zrok además de Cloudflare.
  them:
    title: Elige Flock si
    points:
      - Usas Windows. Flock funciona ahí de forma nativa y Yerd todavía no.
      - Necesitas Typesense, pgvector o TimescaleDB.
      - Usas worktrees de git y quieres que cada rama se sirva automáticamente.
      - Quieres FrankenPHP u Octane, o una interfaz totalmente nativa en cada sistema.

table:
  eyebrow: FUNCIÓN POR FUNCIÓN
  heading: PRIMOS CERCANOS, PUNTOS FUERTES DISTINTOS.
  sub: Los dos sirven sitios .test por HTTPS de confianza desde procesos nativos, sin contenedores y sin cuenta. Aquí es donde se separan sus caminos.
  caption: Comparación de funciones entre Yerd y Flock
  columns:
    - name: Yerd
      primary: true
    - name: Flock
  groups:
    - name: Plataforma y licencia
      rows:
        - feature: Precio
          cells: [Gratis, Gratis]
        - feature: Código abierto (MIT)
          cells: [yes, 'partial: AGPL-3.0']
        - feature: macOS (Apple Silicon)
          cells: [yes, 'yes: macOS 15 o posterior']
        - feature: Linux
          cells: ['yes: Debian, Ubuntu, Arch, Fedora', 'yes: Ubuntu 24.04+, Fedora, Arch']
        - feature: Windows
          cells: ['no: Previsto', yes]
    - name: Sitios y entornos de ejecución
      rows:
        - feature: Procesos nativos, sin Docker ni VM
          cells: [yes, yes]
        - feature: Dominios .test con HTTPS de confianza
          cells: [yes, yes]
        - feature: Versión de PHP por sitio
          cells: ['yes: De 7.4 a 8.5', 'partial: De 8.1 a 8.5 en macOS y Linux']
        - feature: Versión de Node por sitio
          cells: [yes, yes]
        - feature: Importa tus sitios y ajustes de Flock
          cells: ['yes: Un proyecto o todos a la vez', 'No aplica']
        - feature: Procesos de colas, Horizon y Vite por sitio
          cells: ['yes: Se inician bajo demanda y se detienen en reposo', no]
        - feature: Proxies inversos con reglas de ruta
          cells: [yes, 'partial: Host completo']
        - feature: Apps de Laravel Rust y Laravel Go
          cells: [yes, 'partial: Solo Laravel Rust']
        - feature: FrankenPHP y modo worker de Octane
          cells: [no, yes]
        - feature: Sitios por worktree de git
          cells: [no, yes]
    - name: Servicios y depuración
      rows:
        - feature: MySQL, MariaDB, PostgreSQL, Redis (Valkey)
          cells: [yes, yes]
        - feature: Meilisearch y almacenamiento S3
          cells: [yes, yes]
        - feature: PostGIS
          cells: [yes, yes]
        - feature: MongoDB
          cells: [yes, yes]
        - feature: Typesense, pgvector, TimescaleDB
          cells: [no, yes]
        - feature: Captura de correo
          cells: [yes, yes]
        - feature: Dumps y consultas, sin instalar paquetes
          cells: [yes, yes]
        - feature: Avisos automáticos de consultas N+1 y lentas
          cells: ['yes: Insights', no]
        - feature: Xdebug
          cells: [yes, yes]
        - feature: Cobertura de código
          cells: ['yes: pcov', 'yes: pcov']
    - name: Compartir e IA
      rows:
        - feature: Enlaces públicos para compartir
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Cloudflare']
        - feature: Túnel de Cloudflare en tu propio dominio
          cells: [yes, no]
        - feature: Acceso por LAN desde tu móvil
          cells: ['yes: Beta', no]
        - feature: Servidor MCP para agentes de IA
          cells: [yes, yes]
  checked: Datos de Flock comprobados el 4 de diciembre de 2026 en
  sources:
    - text: flockphp.com
      link: https://flockphp.com
    - text: el repositorio y la documentación de Flock
      link: https://github.com/flock-php/flock

gains:
  eyebrow: LO QUE GANAS
  heading: POR QUÉ ELEGIR YERD EN LUGAR DE FLOCK.
  items:
    - title: Una licencia permisiva
      text: Yerd es MIT. Úsalo, bifúrcalo o construye sobre él dentro de tu empresa sin las obligaciones de uso en red de la AGPL.
      link: https://github.com/forjedio/yerd
    - title: PHP antiguo, en todas partes
      text: PHP 7.4, 8.0 y 8.1 se instalan en macOS y Linux tras activarlos de forma explícita, junto a todas las versiones con soporte.
      link: /es/guide/php-versions#legacy-php-versions
    - title: Workers que duermen
      text: Añade Vite, Horizon o un worker de colas a un sitio. Yerd los inicia con la primera petición y los detiene tras 15 minutos en reposo.
      link: /es/guide/site-processes
    - title: Más formas de compartir
      text: Enlaces rápidos de Cloudflare y túneles con nombre en tu propio dominio, ngrok, zrok y acceso por LAN con la configuración del móvil en un solo comando.
      link: /es/guide/sharing
    - title: Insights, no solo dumps
      text: Tiempos de las peticiones por ruta, con las consultas N+1, duplicadas y lentas señaladas automáticamente, junto al flujo en directo de dumps y consultas.
      link: /es/guide/laravel-dumps
    - title: También servidores y CI
      text: Un tarball solo con la CLI y un script de instalación ejecutan Yerd sin interfaz en un servidor, con los mismos comandos que en el escritorio.
      link: /es/guide/headless

fits:
  eyebrow: PARA SER JUSTOS
  heading: DÓNDE FLOCK ES MEJOR OPCIÓN.
  sub: Flock es una herramienta bien hecha y con un enfoque claro, y en algunas áreas va por delante.
  items:
    - title: Usas Windows
      text: Flock funciona de forma nativa en Windows 10 y 11 con una app WinUI. Yerd es, por ahora, solo para macOS y Linux.
    - title: Necesitas un catálogo de servicios más amplio
      text: Flock incluye Typesense, pgvector y TimescaleDB. Yerd no.
    - title: Trabajas con worktrees de git
      text: Flock sirve cada worktree en el subdominio de su rama y prepara por ti las dependencias, el .env y la base de datos.
    - title: Quieres enlaces públicos reforzados
      text: Los enlaces compartidos de Flock desactivan la depuración, bloquean herramientas como Telescope y Horizon, y pueden exigir un código de un solo uso por correo. Su CA además está restringida por nombre a tu TLD local.

switching:
  eyebrow: SI VIENES DE FLOCK
  heading: MISMAS CARPETAS, MISMOS NOMBRES .TEST.
  text: Detén Flock para que libere los puertos 80 y 443, instala Yerd y ejecuta yerd migrate flock para estacionar las mismas carpetas, enlazar los mismos sitios y volver a crear tus proxies, con el PHP, el Node y el HTTPS de cada sitio. Los archivos de Flock solo se leen. Para probarlo antes, omite la elevación y usa los puertos 8080 y 8443.
  link:
    text: Lee la guía para cambiarte
    href: /es/guide/switching-to-yerd

faq:
  head:
    eyebrow: PREGUNTAS
    heading: YERD VS FLOCK, RESPONDIDAS.
  items:
    - q: ¿Yerd y Flock son gratis?
      a: Sí. Ninguno tiene un plan de pago ni necesita una cuenta. Yerd tiene licencia MIT y Flock es AGPL-3.0.
    - q: ¿Yerd y Flock usan Docker?
      a: Ninguno de los dos. Ambos ejecutan PHP, el servidor web y las bases de datos como procesos nativos en tu máquina.
    - q: ¿Cuál admite versiones antiguas de PHP?
      a: Yerd instala PHP 7.4, 8.0 y 8.1 en macOS y Linux como canal heredado opcional, además de 8.2 a 8.5. Flock admite de 8.1 a 8.5 en macOS y Linux, y añade 7.4 y 8.0 en Windows.
    - q: ¿Puede Yerd ejecutar por mí los workers de colas de Laravel y Vite?
      a: Sí. Los procesos del sitio inician Vite, Horizon, workers de colas o cualquier comando cuando abres el sitio, esperan a que estén listos y los detienen cuando el sitio queda en reposo.
    - q: ¿Puedo ejecutar Yerd y Flock a la vez?
      a: No los dos en los puertos 80 y 443. Detén uno antes de elevar el otro, o ejecuta Yerd sin elevar en los puertos 8080 y 8443.

others:
  eyebrow: MÁS COMPARACIONES
  heading: COMPARA YERD CON OTRAS HERRAMIENTAS.

closing:
  lines:
    - DESARROLLO PHP NATIVO,
    - CON LICENCIA MIT Y COMPLETO.
  sub: Gratis y con licencia MIT. macOS y Linux. Sin cuenta y sin suscripción.
  actions:
    - theme: brand
      text: Empezar →
      link: /es/guide/getting-started
    - theme: alt
      text: Ver en GitHub
      link: https://github.com/forjedio/yerd
---
