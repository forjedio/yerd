---
layout: CompareLayout
pageClass: compare-page
title: 'Alternativas a Laravel Herd comparadas: Yerd, Lerd, Flock y EnvKit'
description: Las mejores alternativas a Laravel Herd para macOS y Linux, comparadas lado a lado. Yerd, Lerd, Flock y EnvKit en precio, licencia, plataformas, servicios y funciones, y cuándo conviene cada una.

hero:
  pill: COMPARACIÓN · ACTUALIZADA EN DICIEMBRE DE 2026
  lines:
    - ALTERNATIVAS A LARAVEL HERD,
  accent: LADO A LADO.
  tagline: Herd puso el listón del PHP local. Hoy hay varias formas de tener sitios .test, HTTPS de confianza y PHP por sitio. Así se comparan Yerd, Herd, Lerd, Flock y EnvKit, y cuál te conviene.
  actions:
    - theme: brand
      text: Empieza con Yerd →
      link: /es/guide/getting-started
    - theme: alt
      text: Ver la tabla
      link: '#features'

table:
  eyebrow: LAS CINCO, EN UNA TABLA
  heading: EN POCAS PALABRAS.
  sub: Todas estas herramientas sirven sitios .test por HTTPS de confianza con una versión de PHP por proyecto, y todas tienen un servidor MCP para agentes de IA. Estas son las filas en las que se diferencian.
  caption: Comparación de funciones de Yerd, Laravel Herd, Lerd, Flock y EnvKit
  columns:
    - name: Yerd
      primary: true
    - name: Herd
    - name: Lerd
    - name: Flock
    - name: EnvKit
  groups:
    - name: Plataforma y licencia
      rows:
        - feature: Precio
          cells: [Gratis, 'Gratis, Pro 99 $/año', Gratis, Gratis, Gratis]
        - feature: Código abierto (MIT)
          cells: [yes, no, yes, 'partial: AGPL-3.0', no]
        - feature: macOS
          cells: [yes, yes, 'partial: VM de Podman', yes, yes]
        - feature: Linux
          cells: [yes, no, yes, yes, yes]
        - feature: Windows
          cells: ['no: Previsto', yes, 'partial: WSL2', yes, yes]
        - feature: Funciona sin contenedores
          cells: [yes, yes, no, yes, yes]
    - name: Incluido gratis
      rows:
        - feature: MySQL, PostgreSQL, Redis
          cells: [yes, 'partial: Pro', yes, yes, yes]
        - feature: Captura de correo
          cells: [yes, 'partial: Pro', yes, yes, yes]
        - feature: Captura de dumps y consultas
          cells: [yes, 'partial: Pro', yes, yes, yes]
    - name: Flujo de trabajo
      rows:
        - feature: Procesos de colas y Vite por sitio
          cells: [yes, yes, yes, no, yes]
        - feature: Enlaces públicos para compartir
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Expose', 'yes: Seis proveedores', 'yes: Cloudflare', yes]
  checked: Comprobado el 4 de diciembre de 2026 en
  sources:
    - text: herd.laravel.com
      link: https://herd.laravel.com
    - text: lerd.sh
      link: https://lerd.sh
    - text: flockphp.com
      link: https://flockphp.com
    - text: envkit.net
      link: https://envkit.net

fits:
  eyebrow: LA RESPUESTA RÁPIDA
  heading: ¿CUÁL DEBERÍAS ELEGIR?
  sub: No hay una herramienta ideal para todo el mundo. Esta es nuestra opinión sincera, incluido dónde Yerd no es la respuesta.
  items:
    - title: Gratis, de código abierto, macOS y Linux - Yerd
      text: Procesos nativos desde un solo demonio de menos de 32 MB, una app de escritorio y una CLI completa, con bases de datos, correo e Insights incluidos. Licencia MIT, sin root en el día a día.
    - title: Windows - Herd, Flock o EnvKit
      text: Yerd todavía no funciona en Windows. Herd es el más pulido ahí, Flock es de código abierto y nativo, y EnvKit es gratis y de código cerrado.
    - title: Despliegues con Forge o Laravel Cloud - Herd
      text: Herd despliega, sincroniza archivos .env y abre sesiones SSH desde la app. Ninguno de los demás se integra con el hosting de Laravel.
    - title: Servicios poco comunes o aislamiento total - Lerd
      text: El catálogo de contenedores de Lerd incluye OpenSearch, Solr, Kafka y LocalStack, a costa de ejecutar Podman, y una VM en macOS.

faq:
  head:
    eyebrow: PREGUNTAS
    heading: ALTERNATIVAS A HERD, RESPONDIDAS.
  items:
    - q: ¿Cuál es la mejor alternativa a Laravel Herd para Linux?
      a: Herd no tiene versión para Linux. Yerd, Lerd y Flock funcionan en Linux. Yerd y Flock se ejecutan de forma nativa, sin contenedores; Lerd usa Podman sin root. Yerd tiene licencia MIT, ofrece paquetes para Debian, Ubuntu, Arch y Fedora en x86-64 y arm64, e incluye una app de escritorio y una CLI completa.
    - q: ¿Hay una alternativa gratuita a Herd Pro?
      a: Sí. Yerd, Lerd, Flock y EnvKit son gratis. Yerd incluye MySQL, MariaDB, PostgreSQL, MongoDB, Redis, Meilisearch, almacenamiento S3, captura de correo e Insights sin ningún plan de pago.
    - q: ¿Qué alternativas a Herd son de código abierto?
      a: Yerd y Lerd tienen licencia MIT, y Flock es AGPL-3.0. Laravel Herd y EnvKit son de código cerrado.
    - q: ¿Qué alternativas evitan Docker?
      a: Yerd, Flock, EnvKit y Herd ejecutan PHP y los servicios como procesos nativos. Lerd usa contenedores de Podman sin root en lugar de Docker.

others:
  eyebrow: EN DETALLE
  heading: LEE UNA COMPARACIÓN COMPLETA.

closing:
  lines:
    - PHP LOCAL,
    - SIN EL PESO.
  sub: Gratis y con licencia MIT. macOS y Linux. Sin cuenta y sin suscripción.
  actions:
    - theme: brand
      text: Empezar →
      link: /es/guide/getting-started
    - theme: alt
      text: Ver en GitHub
      link: https://github.com/forjedio/yerd
---
