---
layout: HomeLayout
pageClass: home-page

# A descriptive <title> for the homepage (the default would just be "Yerd").
title: Yerd - Entorno de desarrollo PHP local para macOS y Linux
titleTemplate: false
description: Sirve cada proyecto de una carpeta en su propio dominio .test por HTTPS, usa una versión de PHP distinta en cada sitio y gestiona bases de datos, correo y herramientas desde un solo demonio en Rust de menos de 32 MB. Gratis, con licencia MIT, sin root y sin Docker.

hero:
  pill: CÓDIGO ABIERTO · SIN ROOT · MIT
  # Shown in place of the pill while set; remove to bring the pill back.
  announce:
    badge: NUEVO
    text: YERD 2.1.1 · DESCUBRE LAS NOVEDADES
    link: /es/releases/v2-1-1
  lines:
    - PHP LOCAL,
    - SIN EL
  accent: PESO.
  tagline: Cada proyecto de una carpeta estacionada está en línea en su propio dominio .test, con HTTPS, PHP por sitio, bases de datos y correo. Un diminuto demonio en Rust, y ni rastro de Docker.
  actions:
    - theme: brand
      text: Empezar →
      link: /es/guide/getting-started
    - theme: alt
      text: Ver en GitHub
      link: https://github.com/forjedio/yerd
  platforms: macOS (Apple Silicon) · Debian · Ubuntu · Arch · Fedora
  shot:
    light: /images/sites-light.webp
    dark: /images/sites-dark.webp
    alt: La página Sitios de la app de escritorio de Yerd, con los detalles de un sitio abiertos junto a la lista

stats:
  - value: < 32 MB
    label: UN DEMONIO EN RUST
  - value: '0'
    label: CONTENEDORES O MÁQUINAS VIRTUALES
  - value: 1 CMD
    label: DE CARPETA A SITIOS EN LÍNEA
  - value: MIT
    label: GRATIS Y DE CÓDIGO ABIERTO

footprint:
  eyebrow: HUELLA
  heading: LA FRANJA AZUL ES YERD.
  sub: La barra de abajo representa 1,6 GB, más o menos lo que te cuesta un entorno de contenedores antes de servir un solo sitio. El demonio de Yerd son los pocos píxeles que brillan a la izquierda.
  scaleMax: 1600
  ticks: ['0', 400 MB, 800 MB, '1,2 GB', '1,6 GB']
  yerd:
    label: YERD · < 32 MB
    mb: 32
  middle:
    label: APP DE ELECTRON · ~180 MB
    mb: 180
  full:
    label: ENTORNO DE CONTENEDORES · ~1,6 GB

capabilities:
  eyebrow: QUÉ HACE
  heading: CADA FUNCIÓN TIENE SU COMANDO.
  sub: La app de escritorio y la CLI controlan el mismo demonio. Todo lo que puedes hacer con un clic, lo puedes automatizar.
  items:
    - icon: grid
      title: Sitios sin configuración
      details: Pon un proyecto en una carpeta estacionada y estará en línea al instante en su propio dominio .test.
      command: yerd park ~/Code
      link: /es/guide/sites
    - icon: lock
      title: HTTPS automático
      details: Una autoridad de certificación local emite un certificado por sitio cuando hace falta. Sin mkcert y sin avisos del navegador.
      command: yerd secure my-app
      link: /es/guide/https
    - icon: stack
      title: PHP por sitio
      details: Instala tantas versiones de PHP como necesites, define una predeterminada global y fija la versión de los sitios que necesiten otra.
      command: yerd use 8.4
      link: /es/guide/php-versions
    - icon: database
      title: Bases de datos y cachés
      details: MySQL, MariaDB, PostgreSQL, MongoDB, Redis y Meilisearch, supervisados como procesos nativos e iniciados con el demonio.
      command: yerd db create app
      link: /es/guide/services
    - icon: mail
      title: Correo capturado en local
      details: Cada mensaje que envían tus apps se captura en la máquina y se lee en la app. No se escapa nada.
      command: yerd mail list
      link: /es/guide/mail
    - icon: shield
      title: Autodiagnóstico
      details: El estado muestra qué está en marcha. Diagnóstico te dice exactamente qué falla y repara los problemas seguros.
      command: yerd doctor fix
      link: /es/guide/diagnostics

steps:
  eyebrow: DESDE CERO
  heading: TRES COMANDOS HASTA UN SITIO QUE FUNCIONA.
  items:
    - command: yerd install php 8.5
      details: PHP no viene incluido. Yerd descarga una compilación estática ya preparada cuando la necesitas y supervisa su pool de FPM por ti.
    - command: yerd park ~/Code
      details: Cada proyecto de la carpeta se sirve en su propio dominio .test, al momento y sin archivo de configuración.
    - command: yerd secure my-app
      details: Un certificado emitido al momento por tu propia CA local. Candado verde, sin avisos del navegador y sin mkcert.

app:
  eyebrow: LA APP
  heading: UNA VENTANA PARA TODA LA CADENA DE HERRAMIENTAS.
  sub: Sitios, versiones de PHP, servicios, correo y telemetría de Laravel. La app de escritorio es una ventana ligera sobre el mismo demonio que controla la CLI.
  primary:
    light: /images/overview-light.webp
    dark: /images/overview-dark.webp
    alt: El panel Resumen de la app de escritorio de Yerd
  secondary:
    - light: /images/mail-light.webp
      dark: /images/mail-dark.webp
      alt: La página Correo de la app de escritorio de Yerd, con un correo capturado abierto
    - light: /images/services-light.webp
      dark: /images/services-dark.webp
      alt: La página Servicios de la app de escritorio de Yerd
  captions:
    - RESUMEN · todos los proyectos y servicios de un vistazo
    - CORREO · SERVICIOS · gestionados en el mismo sitio
  chipsLabel: TAMBIÉN SE INSTALAN CUANDO HACEN FALTA
  chips:
    - MySQL
    - MariaDB
    - PostgreSQL
    - MongoDB
    - Redis
    - Meilisearch
    - Correo SMTP
    - Composer
    - Node
    - Bun
    - pnpm
    - Dumps de Laravel
    - Acceso por LAN

compare:
  eyebrow: COMPARAR
  heading: CÓMO SE COMPARA YERD.
  sub: Comparaciones honestas, lado a lado, con las demás herramientas de PHP local, incluso donde ellas son mejor opción.
  more: Ver todas las alternativas en una tabla

closing:
  lines:
    - DEJA DE MONTAR UN CENTRO DE DATOS
    - PARA HACER UNA WEB.
  sub: Gratis y con licencia MIT. macOS y Linux. Sin cuenta y sin suscripción.
  actions:
    - theme: brand
      text: Empezar →
      link: /es/guide/getting-started
    - theme: alt
      text: Ver en GitHub
      link: https://github.com/forjedio/yerd
---
