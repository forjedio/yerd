---
layout: CompareLayout
pageClass: compare-page
slug: lerd
title: 'Alternativa a Lerd sin contenedores: Yerd vs Lerd'
description: ¿Buscas una alternativa a Lerd? Yerd te da sitios .test, HTTPS de confianza y PHP por sitio en Linux y macOS como procesos nativos, sin Podman, sin VM y sin cambios de puertos en todo el sistema. Una comparación honesta de Yerd vs Lerd.

hero:
  pill: COMPARACIÓN · ACTUALIZADA EN DICIEMBRE DE 2026
  lines:
    - YERD VS LERD.
  accent: NATIVO, NO CONTENEDORES.
  tagline: Lerd y Yerd llevan sitios .test y HTTPS de confianza a Linux, y los dos tienen licencia MIT. Lerd ejecuta tu stack en contenedores de Podman sin root. Yerd lo ejecuta como simples procesos nativos desde un pequeño demonio, con una app de escritorio encima.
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
      - No quieres Podman, imágenes de contenedores ni, en un Mac, una VM de Linux acaparando gigabytes de RAM.
      - Quieres acceso a archivos a máxima velocidad en macOS sin cambiar de entorno de ejecución.
      - Prefieres que el acceso a los puertos bajos se conceda a un solo binario y no a todos los usuarios de la máquina.
      - Quieres una app de escritorio nativa además de una CLI completa.
  them:
    title: Elige Lerd si
    points:
      - Necesitas servicios que Yerd no incluye, como OpenSearch, Solr, Kafka o LocalStack.
      - Usas worktrees de git y quieres que cada rama se sirva como su propio sitio.
      - Quieres FrankenPHP o el modo worker de Octane por sitio.
      - Te gusta tener un panel en el navegador al que puedas acceder desde otra máquina.

table:
  eyebrow: FUNCIÓN POR FUNCIÓN
  heading: MISMO OBJETIVO, BASES DISTINTAS.
  sub: Los dos son gratis, de código abierto y sirven sitios .test por HTTPS de confianza con una versión de PHP por proyecto. La verdadera diferencia es lo que se ejecuta por debajo.
  caption: Comparación de funciones entre Yerd y Lerd
  columns:
    - name: Yerd
      primary: true
    - name: Lerd
  groups:
    - name: Plataforma y licencia
      rows:
        - feature: Precio
          cells: [Gratis, Gratis]
        - feature: Código abierto (MIT)
          cells: [yes, yes]
        - feature: Linux
          cells: [yes, yes]
        - feature: macOS
          cells: ['yes: Procesos nativos', 'partial: VM de Podman, entorno nativo opcional']
        - feature: Windows
          cells: ['no: Previsto', 'partial: A través de WSL2']
    - name: Cómo funciona
      rows:
        - feature: Cómo se ejecuta el stack
          cells: ['Procesos nativos', 'Contenedores de Podman sin root']
        - feature: No requiere entorno de contenedores
          cells: [yes, no]
        - feature: Acceso a puertos bajos limitado a un binario
          hint: Lerd rebaja el límite de puertos sin privilegios para todo el sistema
          cells: ['yes: setcap o sockets de launchd', no]
        - feature: App de escritorio nativa
          cells: [yes, 'partial: Panel web, envoltorio de Electron']
        - feature: Línea de comandos completa
          cells: [yes, yes]
    - name: Sitios y entornos de ejecución
      rows:
        - feature: Dominios .test con HTTPS de confianza
          cells: [yes, yes]
        - feature: Versión de PHP por sitio
          cells: ['yes: De 7.4 a 8.5', 'yes: De 7.4 a 8.6']
        - feature: Versión de Node por sitio
          cells: [yes, yes]
        - feature: Archivo de proyecto versionado
          cells: ['yes: .yerd.toml', 'yes: .lerd.yaml']
        - feature: Importa tus sitios y ajustes de Lerd
          cells: ['yes: Un proyecto o todos a la vez', 'No aplica']
        - feature: Procesos de colas, Horizon y Vite por sitio
          cells: ['yes: Se inician bajo demanda y se detienen en reposo', yes]
        - feature: Apps de Laravel Rust y Laravel Go
          cells: [yes, 'yes: Servidor de desarrollo genérico']
        - feature: FrankenPHP y modo worker de Octane
          cells: [no, yes]
        - feature: Sitios por worktree de git
          cells: [no, yes]
    - name: Servicios y depuración
      rows:
        - feature: MySQL, MariaDB, PostgreSQL, Redis
          cells: [yes, yes]
        - feature: Meilisearch y almacenamiento S3
          cells: [yes, yes]
        - feature: OpenSearch, Solr, Kafka, LocalStack
          cells: [no, yes]
        - feature: Captura de correo
          cells: [yes, yes]
        - feature: Captura de dumps y consultas
          cells: ['yes: Insights, con detección de N+1', yes]
        - feature: Xdebug
          cells: [yes, yes]
    - name: Compartir e IA
      rows:
        - feature: Enlaces públicos para compartir
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Seis proveedores']
        - feature: Acceso por LAN desde tu móvil
          cells: ['yes: Beta', yes]
        - feature: Servidor MCP para agentes de IA
          cells: ['yes: Sin herramientas destructivas', yes]
  checked: Datos de Lerd comprobados el 4 de diciembre de 2026 en
  sources:
    - text: lerd.sh
      link: https://lerd.sh
    - text: el repositorio y la documentación de Lerd
      link: https://github.com/lerd-env/lerd

gains:
  eyebrow: LO QUE GANAS
  heading: POR QUÉ ELEGIR LO NATIVO EN LUGAR DE CONTENEDORES.
  items:
    - title: Nada entre tú y PHP
      text: Sin Podman, sin imágenes que descargar o reconstruir y sin VM. PHP-FPM, las bases de datos y el proxy son procesos normales que puedes ver en tu lista de procesos.
      link: /es/guide/daemon
    - title: Rápido en un Mac, de serie
      text: Los archivos de tu proyecto se leen directamente del disco. No hay un montaje de archivos de una VM que ralentice las peticiones ni un segundo entorno que activar.
      link: /es/guide/php-versions
    - title: Privilegios acotados
      text: Los puertos 80 y 443 se conceden al propio demonio de Yerd mediante setcap en Linux y sockets de launchd en macOS. El resto del sistema conserva sus reglas de puertos.
      link: /es/guide/elevation
    - title: Una app de escritorio de verdad
      text: Una app nativa en la bandeja del sistema con las páginas Sitios, PHP, Servicios, Correo e Insights, que controla el mismo demonio que la CLI.
      link: /es/guide/desktop-app
    - title: Insights integrado
      text: Tiempos de las peticiones por ruta, además de detección de consultas N+1, duplicadas y lentas, sin instalar ningún paquete en tu app.
      link: /es/guide/laravel-dumps
    - title: Agentes prudentes
      text: El servidor MCP de Yerd puede crear y configurar, pero no tiene herramientas destructivas y no puede enviar tus datos fuera de la máquina.
      link: /es/guide/ai-agents

fits:
  eyebrow: PARA SER JUSTOS
  heading: DÓNDE LERD ES MEJOR OPCIÓN.
  sub: Lerd es un proyecto que avanza rápido y está lleno de funciones, y los contenedores le dan una flexibilidad real.
  items:
    - title: Necesitas servicios poco comunes
      text: El catálogo de servicios de Lerd incluye OpenSearch, Solr, Kafka, LocalStack, Selenium y más, y se actualiza sin necesidad de una nueva versión de Lerd. Yerd incluye siete motores.
    - title: Vives en worktrees de git
      text: Lerd sirve cada worktree en el dominio de su rama con su propia base de datos. Yerd no admite worktrees.
    - title: Quieres FrankenPHP u Octane
      text: Lerd puede ejecutar un sitio con FrankenPHP, incluido el modo worker. Yerd sirve PHP solo a través de PHP-FPM.
    - title: Usas Windows
      text: Lerd ya funciona en Windows a través de WSL2. Yerd todavía no funciona en Windows.

switching:
  eyebrow: SI VIENES DE LERD
  heading: DETÉN LOS CONTENEDORES, ESTACIONA LA CARPETA.
  text: Ejecuta lerd stop para que sus contenedores liberen los puertos 80 y 443, instala Yerd y ejecuta yerd migrate lerd. Estaciona las mismas carpetas, enlaza los mismos sitios y convierte cada .lerd.yaml en un .yerd.toml, así que tus sitios vuelven con los mismos nombres .test, servidos de forma nativa. Los archivos de Lerd solo se leen, así que puedes dejarlo instalado mientras decides.
  link:
    text: Lee la guía para cambiarte
    href: /es/guide/switching-to-yerd

faq:
  head:
    eyebrow: PREGUNTAS
    heading: YERD VS LERD, RESPONDIDAS.
  items:
    - q: ¿Cuál es la principal diferencia entre Yerd y Lerd?
      a: Lerd ejecuta nginx, PHP-FPM y tus servicios como contenedores de Podman sin root, y en macOS dentro de una VM de Podman. Yerd ejecuta esas mismas piezas como procesos nativos supervisados por un pequeño demonio en Rust, así que no hay ningún entorno de contenedores.
    - q: ¿Yerd y Lerd son gratis y de código abierto?
      a: Sí. Los dos tienen licencia MIT y ningún plan de pago.
    - q: ¿Es Yerd una buena alternativa a Herd para Linux?
      a: Sí. Herd no tiene versión para Linux, y Yerd te da los mismos dominios .test, HTTPS de confianza y PHP por sitio en Debian, Ubuntu, Arch y Fedora, con una app de escritorio y una CLI.
    - q: ¿Yerd necesita sudo?
      a: Una vez. sudo yerd elevate hace que se confíe en la autoridad de certificación de Yerd, envía .test al DNS de Yerd y permite que el demonio de Yerd use los puertos 80 y 443. A partir de ahí, el demonio, la CLI y la app se ejecutan con tu usuario.
    - q: ¿Puedo ejecutar Yerd y Lerd a la vez?
      a: No los dos en los puertos 80 y 443. Detén Lerd primero, o prueba Yerd sin elevar y accede a sus sitios por los puertos 8080 y 8443.

others:
  eyebrow: MÁS COMPARACIONES
  heading: COMPARA YERD CON OTRAS HERRAMIENTAS.

closing:
  lines:
    - PHP LOCAL,
    - SIN CONTENEDORES.
  sub: Gratis y con licencia MIT. macOS y Linux. Sin cuenta y sin suscripción.
  actions:
    - theme: brand
      text: Empezar →
      link: /es/guide/getting-started
    - theme: alt
      text: Ver en GitHub
      link: https://github.com/forjedio/yerd
---
