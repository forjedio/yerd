---
layout: CompareLayout
pageClass: compare-page
slug: laravel-herd
title: 'Alternativa a Laravel Herd para macOS y Linux: Yerd vs Herd'
description: ¿Buscas una alternativa a Laravel Herd? Yerd es gratis, tiene licencia MIT y funciona en Linux y macOS, con bases de datos, captura de correo e Insights incluidos sin coste. Una comparación honesta de Yerd vs Herd.

hero:
  pill: COMPARACIÓN · ACTUALIZADA EN DICIEMBRE DE 2026
  lines:
    - YERD VS LARAVEL HERD.
  accent: LA ALTERNATIVA DE CÓDIGO ABIERTO.
  tagline: Herd hizo que los dominios .test y PHP en un clic parecieran fáciles. Yerd te da la misma experiencia en Linux además de macOS, gratis y con licencia MIT, con las bases de datos, el correo y los Insights que Herd reserva para Pro.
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
      - Desarrollas en Linux, o alternas entre un Mac y una máquina Linux.
      - Quieres MySQL, PostgreSQL, Redis, captura de correo y detección de N+1 sin una suscripción de 99 $.
      - Quieres una herramienta que puedas leer, auditar, bifurcar y mejorar.
      - Prefieres que nada se ejecute como administrador en el trabajo diario.
  them:
    title: Elige Laravel Herd si
    points:
      - Usas Windows. Yerd todavía no funciona ahí.
      - Despliegas con Forge o Laravel Cloud y lo quieres en la misma app.
      - Necesitas Typesense o un perfilador SPX integrado.
      - Quieres la herramienta que crea y recomienda el equipo de Laravel.

table:
  eyebrow: FUNCIÓN POR FUNCIÓN
  heading: EN QUÉ SE DIFERENCIAN, Y EN QUÉ NO.
  sub: Los dos sirven sitios .test por HTTPS de confianza con una versión de PHP distinta por proyecto. Las diferencias están en las plataformas, el precio y lo que obtienes gratis.
  caption: Comparación de funciones entre Yerd y Laravel Herd
  columns:
    - name: Yerd
      primary: true
    - name: Laravel Herd
  groups:
    - name: Plataforma y licencia
      rows:
        - feature: Precio
          cells: ['Gratis, todo incluido', 'Plan gratuito, Pro desde 99 $/año']
        - feature: Código abierto (MIT)
          cells: [yes, 'no: Privativo']
        - feature: macOS (Apple Silicon)
          cells: [yes, yes]
        - feature: Linux
          hint: Paquetes para Debian, Ubuntu, Arch y Fedora
          cells: [yes, 'no: Aún no disponible']
        - feature: Windows
          cells: ['no: Previsto', yes]
        - feature: Instalación sin interfaz para servidores y CI
          cells: [yes, no]
    - name: Sitios y entornos de ejecución
      rows:
        - feature: Dominios .test con HTTPS de confianza
          cells: [yes, yes]
        - feature: Versión de PHP por sitio
          cells: ['yes: De 7.4 a 8.5', 'yes: De 7.4 a 8.5']
        - feature: Versión de Node por sitio
          cells: [yes, yes]
        - feature: Sin root en el día a día
          hint: Sin un servicio de administrador ejecutándose en segundo plano
          cells: [yes, 'no: Servicio auxiliar de administrador']
        - feature: Proxies inversos
          cells: ['yes: Host completo y reglas de ruta', 'yes: Host completo']
        - feature: Archivo de proyecto versionado
          cells: ['yes: .yerd.toml', 'yes: herd.yml']
        - feature: Importa tus sitios y ajustes de Herd
          cells: ['yes: Un proyecto o todos a la vez', 'No aplica']
        - feature: Apps de Laravel Rust y Laravel Go
          cells: [yes, 'partial: Solo macOS']
        - feature: Procesos de colas, Horizon y Vite por sitio
          cells: ['yes: Se inician bajo demanda y se detienen en reposo', 'yes: artisan dev']
    - name: Servicios
      rows:
        - feature: MySQL, MariaDB, PostgreSQL, Redis
          cells: ['yes: Gratis', 'partial: Pro']
        - feature: Meilisearch
          cells: ['yes: Gratis', 'partial: Pro']
        - feature: Almacenamiento compatible con S3
          cells: ['yes: Gratis', 'partial: Pro']
        - feature: Laravel Reverb
          cells: ['yes: Gratis', 'partial: Pro']
        - feature: MongoDB
          cells: ['yes: Gratis', 'partial: Pro']
        - feature: Typesense
          cells: [no, 'partial: Pro']
    - name: Depuración
      rows:
        - feature: Captura de correo
          cells: ['yes: Gratis', 'partial: Pro']
        - feature: Dumps, consultas y detección de N+1
          cells: ['yes: Insights, gratis', 'partial: Insights, Pro']
        - feature: Xdebug
          cells: ['yes: Interruptor por versión', 'yes: Detección automática en Pro']
        - feature: Cobertura de código
          cells: ['yes: pcov', yes]
        - feature: Perfilador
          cells: [no, 'yes: SPX']
        - feature: Tinker en la app
          cells: ['yes: Gratis', 'partial: Pro']
    - name: Compartir, IA y despliegues
      rows:
        - feature: Enlaces públicos para compartir
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Expose']
        - feature: Servidor MCP para agentes de IA
          cells: [yes, yes]
        - feature: Espacio de trabajo para agentes integrado
          cells: [no, 'yes: Herd Studio']
        - feature: Despliegues con Forge y Laravel Cloud
          cells: [no, yes]
  checked: Datos de Herd comprobados el 4 de diciembre de 2026 en
  sources:
    - text: herd.laravel.com
      link: https://herd.laravel.com
    - text: la documentación de Herd
      link: https://herd.laravel.com/docs
    - text: el anuncio de Herd 2
      link: https://laravel-news.com/laravel-herd-2

gains:
  eyebrow: LO QUE GANAS
  heading: POR QUÉ LOS USUARIOS DE HERD SE PASAN A YERD.
  items:
    - title: Linux, por fin
      text: Herd no tiene versión para Linux. Yerd ofrece paquetes .deb, .rpm y de Arch para x86-64 y arm64, con la misma app y la misma CLI que en el Mac.
      link: /es/guide/getting-started
    - title: Sin plan Pro
      text: Las bases de datos, MongoDB, Redis, Meilisearch, el almacenamiento S3, Reverb, el correo e Insights son gratis. Nada está bloqueado y nada caduca.
      link: /es/guide/services
    - title: Sin root por diseño
      text: Un sudo yerd elevate durante la instalación, y después el demonio, la CLI y la app se ejecutan con tu usuario. Solo un pequeño auxiliar toca el sistema.
      link: /es/guide/elevation
    - title: Abierto y auditable
      text: Rust con licencia MIT, con todo el proyecto en un único repositorio público. Léelo, bifúrcalo o envía un pull request.
      link: https://github.com/forjedio/yerd
    - title: Tres proveedores de túneles
      text: Comparte a través de Cloudflare, ngrok o zrok, incluido un túnel de Cloudflare con nombre en tu propio dominio, y abre los sitios en tu móvil por la LAN.
      link: /es/guide/sharing
    - title: Ligero y nativo
      text: Un solo demonio en Rust de menos de 32 MB, sin Electron y sin contenedores. Las compilaciones de PHP solo se descargan cuando las pides.
      link: /es/guide/introduction

fits:
  eyebrow: PARA SER JUSTOS
  heading: DÓNDE HERD ES MEJOR OPCIÓN.
  sub: Herd es una herramienta pulida del equipo de Laravel, y para algunas personas es la adecuada.
  items:
    - title: Trabajas en Windows
      text: Herd funciona de forma nativa en Windows 10 y 11. Yerd es, por ahora, solo para macOS y Linux.
    - title: Despliegas con Forge o Laravel Cloud
      text: Herd puede desplegar, abrir SSH y sincronizar archivos .env con Forge, y publicar en Laravel Cloud, desde la misma ventana. Yerd no tiene integración de despliegue.
    - title: Necesitas Typesense o un perfilador
      text: Herd Pro incluye Typesense, y todos los planes traen un perfilador SPX. Yerd aún no ofrece ninguno de los dos.
    - title: Quieres un espacio de trabajo con IA y sitios por worktree
      text: Herd Studio da a los agentes un chat, una vista de diferencias y una terminal, y Workspaces da a cada worktree de git su propio sitio y su propia copia de la base de datos.

switching:
  eyebrow: SI VIENES DE HERD
  heading: CÁMBIATE EN UNA TARDE, O SIMPLEMENTE PRUÉBALO.
  text: Tus proyectos se quedan donde están. Detén Herd para que libere los puertos 80 y 443, instala Yerd y ejecuta yerd migrate herd para estacionar las mismas carpetas, enlazar los mismos sitios y traer la versión de PHP, el HTTPS y los ajustes de herd.yml de cada sitio. Los archivos de Herd solo se leen. También puedes ejecutar Yerd junto a Herd en los puertos 8080 y 8443 sin cambiar nada.
  link:
    text: Lee la guía para cambiarte
    href: /es/guide/switching-to-yerd

faq:
  head:
    eyebrow: PREGUNTAS
    heading: YERD VS HERD, RESPONDIDAS.
  items:
    - q: ¿Es Yerd una alternativa gratuita a Laravel Herd Pro?
      a: Sí. Yerd no tiene ningún plan de pago. MySQL, MariaDB, PostgreSQL, MongoDB, Redis (Valkey), Meilisearch, el almacenamiento S3, Reverb, la captura de correo e Insights, que señala las consultas N+1 y lentas, están incluidos gratis.
    - q: ¿Funciona Laravel Herd en Linux?
      a: No a diciembre de 2026. La web de Herd dice que el soporte para Linux está en desarrollo, pero aún no está listo. Yerd ya funciona en Debian, Ubuntu, Arch y Fedora, además de en los Mac con Apple Silicon.
    - q: ¿Puedo ejecutar Yerd y Herd en el mismo Mac?
      a: No los dos en los puertos 80 y 443 a la vez. Detén Herd antes de elevar Yerd, o deja Herd en marcha y accede a los sitios de Yerd por los puertos 8080 y 8443 mientras lo pruebas.
    - q: ¿Hay que cambiar mis proyectos de Herd para que funcionen en Yerd?
      a: No. Yerd sirve carpetas, así que estaciona el mismo directorio y tus sitios conservarán sus nombres .test. Yerd instala sus propias compilaciones de PHP, así que instala las versiones que usan tus proyectos.
    - q: ¿Yerd lo hace el equipo de Laravel?
      a: No. Yerd es un proyecto de código abierto independiente de Forjed. No está afiliado a Laravel ni a Beyond Code.

others:
  eyebrow: MÁS COMPARACIONES
  heading: COMPARA YERD CON OTRAS HERRAMIENTAS.

closing:
  lines:
    - LA EXPERIENCIA DE HERD,
    - GRATIS EN MAC Y LINUX.
  sub: Gratis y con licencia MIT. macOS y Linux. Sin cuenta y sin suscripción.
  actions:
    - theme: brand
      text: Empezar →
      link: /es/guide/getting-started
    - theme: alt
      text: Ver en GitHub
      link: https://github.com/forjedio/yerd
---
