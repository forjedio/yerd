---
layout: CompareLayout
pageClass: compare-page
slug: envkit
title: 'Alternativa a EnvKit: Yerd vs EnvKit'
description: ¿Comparas EnvKit y Yerd? Los dos son entornos PHP locales gratuitos. Yerd es de código abierto con licencia MIT, ligero y nativo, con compilaciones para Linux arm64 y una instalación sin interfaz. Una comparación honesta de Yerd vs EnvKit.

hero:
  pill: COMPARACIÓN · ACTUALIZADA EN DICIEMBRE DE 2026
  lines:
    - YERD VS ENVKIT.
  accent: CÓDIGO ABIERTO, POR DISEÑO.
  tagline: EnvKit y Yerd son stacks locales todo en uno para PHP, y los dos son gratis. El código de EnvKit es cerrado. El de Yerd tiene licencia MIT y se basa en un pequeño demonio en Rust que puedes leer de principio a fin.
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
      - Quieres el código fuente, con una licencia que te permita bifurcarlo y distribuirlo.
      - Usas Linux en arm64, o quieres Yerd sin interfaz en un servidor.
      - Quieres compartir sitios en tu propio dominio, o a través de ngrok o zrok.
      - Quieres un pequeño demonio en Rust que puedas leer de principio a fin.
  them:
    title: Elige EnvKit si
    points:
      - Usas Windows. EnvKit funciona ahí y Yerd todavía no.
      - Necesitas Typesense, Memcached, Apache o FrankenPHP, o phpMyAdmin y pgAdmin en un clic.
      - Quieres un panel de Git dentro de la app.
      - Vienes de Laragon, XAMPP o WampServer y quieres un importador.

table:
  eyebrow: FUNCIÓN POR FUNCIÓN
  heading: LOS DOS GRATIS. SOLO UNO ES ABIERTO.
  sub: Los dos dan a cada proyecto un dominio .test de confianza, su propia versión de PHP, bases de datos y captura de correo. Así se diferencian.
  caption: Comparación de funciones entre Yerd y EnvKit
  columns:
    - name: Yerd
      primary: true
    - name: EnvKit
  groups:
    - name: Plataforma y licencia
      rows:
        - feature: Precio
          cells: [Gratis, Gratis]
        - feature: Código abierto (MIT)
          cells: [yes, 'no: Código cerrado']
        - feature: macOS (Apple Silicon)
          cells: [yes, yes]
        - feature: Linux
          cells: ['yes: x86-64 y arm64', 'partial: Solo x86-64']
        - feature: Windows
          cells: ['no: Previsto', yes]
        - feature: Instalación sin interfaz para servidores y CI
          cells: [yes, 'Sin documentar']
    - name: Sitios y entornos de ejecución
      rows:
        - feature: Dominios .test con HTTPS de confianza
          cells: [yes, yes]
        - feature: Versión de PHP por sitio
          cells: [yes, yes]
        - feature: Versión de Node por sitio
          cells: [yes, yes]
        - feature: Elección de servidor web
          cells: ['no: Proxy integrado', 'yes: nginx, Apache, Caddy, FrankenPHP']
        - feature: Workers de colas, programador y Vite por sitio
          cells: ['yes: Se inician bajo demanda y se detienen en reposo', yes]
        - feature: Apps de Laravel Rust y Laravel Go
          cells: [yes, 'yes: Beta']
        - feature: Línea de comandos
          cells: [yes, yes]
        - feature: Archivo de proyecto versionado
          cells: ['yes: .yerd.toml', 'yes: envkit.json']
        - feature: Importa tus ajustes de envkit.json
          cells: ['yes: Un proyecto cada vez', 'No aplica']
    - name: Servicios y depuración
      rows:
        - feature: MySQL, MariaDB, PostgreSQL, Redis
          cells: [yes, yes]
        - feature: Meilisearch y almacenamiento S3
          cells: [yes, yes]
        - feature: MongoDB
          cells: [yes, yes]
        - feature: Typesense, Memcached
          cells: [no, yes]
        - feature: phpMyAdmin, pgAdmin
          cells: [no, yes]
        - feature: Captura de correo
          cells: [yes, yes]
        - feature: Dumps, consultas y detección de N+1
          cells: [yes, yes]
        - feature: Xdebug
          cells: [yes, yes]
        - feature: Panel de Git en la app
          cells: [no, yes]
        - feature: Tinker en la app
          cells: [yes, yes]
    - name: Compartir e IA
      rows:
        - feature: Enlaces públicos para compartir
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Cloudflare']
        - feature: Compartir en tu propio dominio
          cells: [yes, 'partial: Subdominios de envkit.net']
        - feature: Acceso por LAN desde tu móvil
          cells: ['yes: Configuración del dispositivo en un comando (beta)', 'partial: Copiar a mano líneas del archivo hosts']
        - feature: Servidor MCP para agentes de IA
          cells: [yes, yes]
  checked: Datos de EnvKit comprobados el 4 de diciembre de 2026 en
  sources:
    - text: envkit.net
      link: https://envkit.net
    - text: la propia comparación de EnvKit con Yerd
      link: https://envkit.net/vs/yerd

gains:
  eyebrow: LO QUE GANAS
  heading: POR QUÉ AQUÍ IMPORTA EL CÓDIGO ABIERTO.
  items:
    - title: Lee lo que se ejecuta con tu usuario
      text: Una herramienta de desarrollo local instala una autoridad de certificación y modifica tu DNS. Con Yerd puedes leer exactamente cómo, en un único repositorio público.
      link: /es/guide/elevation
    - title: Una licencia sobre la que construir
      text: MIT significa que puedes bifurcar Yerd, adaptarlo para tu equipo o distribuirlo dentro de tus propias herramientas. El código cerrado no puede prometer eso.
      link: https://github.com/forjedio/yerd
    - title: Ligero y nativo
      text: Un solo demonio en Rust de menos de 32 MB, con PHP y los servicios descargados solo cuando los pides. Sin entornos incluidos que nunca usas.
      link: /es/guide/introduction
    - title: Más formas de compartir
      text: Enlaces rápidos de Cloudflare o un túnel con nombre en tu propio dominio, ngrok y zrok, además de una configuración en un solo comando para que tu móvil confíe en Yerd por la LAN.
      link: /es/guide/sharing
    - title: Linux en arm64, y servidores
      text: Paquetes para Debian, Ubuntu y Fedora en x86-64 y arm64, un paquete de Arch y una instalación sin interfaz para servidores y CI.
      link: /es/guide/headless
    - title: Sin root por diseño
      text: Un sudo yerd elevate durante la instalación, y después el demonio, la CLI y la app se ejecutan con tu usuario. Solo un pequeño auxiliar toca el sistema.
      link: /es/guide/elevation

fits:
  eyebrow: PARA SER JUSTOS
  heading: DÓNDE ENVKIT ES MEJOR OPCIÓN.
  sub: EnvKit reúne muchas cosas en una sola app gratuita, y para algunas configuraciones encaja mejor.
  items:
    - title: Usas Windows
      text: EnvKit funciona en Windows 10 y 11. Yerd es, por ahora, solo para macOS y Linux.
    - title: Necesitas Typesense o Apache
      text: EnvKit incluye Typesense y Memcached, y te deja elegir entre nginx, Apache, Caddy o FrankenPHP. Yerd no hace nada de esto.
    - title: Quieres interfaces de administración integradas
      text: phpMyAdmin, pgAdmin y mongo-express están a un clic en EnvKit. Con Yerd usas tu propio cliente de bases de datos.
    - title: Vienes de Laragon o XAMPP
      text: EnvKit puede importar tus sitios desde Laragon, XAMPP, WampServer y Herd. Yerd solo importa desde Herd, Valet, Lerd, Flock y EnvKit.

switching:
  eyebrow: SI VIENES DE ENVKIT
  heading: LOS MISMOS PROYECTOS, AHORA EN CÓDIGO ABIERTO.
  text: Detén EnvKit para que libere los puertos 80 y 443, instala Yerd y estaciona la carpeta donde están tus proyectos. Cada proyecto vuelve en su propio dominio .test, y Yerd se ofrece a convertir cada envkit.json en un .yerd.toml. Puedes probar Yerd antes en los puertos 8080 y 8443 sin elevar.
  link:
    text: Lee la guía para cambiarte
    href: /es/guide/switching-to-yerd

faq:
  head:
    eyebrow: PREGUNTAS
    heading: YERD VS ENVKIT, RESPONDIDAS.
  items:
    - q: ¿EnvKit es de código abierto?
      a: No. EnvKit es gratis, pero su código fuente no es público. Yerd es de código abierto con licencia MIT.
    - q: ¿Yerd y EnvKit son gratis?
      a: Sí. Ninguno tiene un plan de pago ni necesita una cuenta.
    - q: ¿Yerd funciona en Windows?
      a: Todavía no. Yerd funciona en los Mac con Apple Silicon y en Linux Debian, Ubuntu, Arch y Fedora. El soporte para Windows está previsto.
    - q: ¿Puedo ejecutar Yerd y EnvKit en la misma máquina?
      a: No los dos en los puertos 80 y 443. Detén EnvKit primero, o ejecuta Yerd sin elevar en los puertos 8080 y 8443 mientras lo pruebas.

others:
  eyebrow: MÁS COMPARACIONES
  heading: COMPARA YERD CON OTRAS HERRAMIENTAS.

closing:
  lines:
    - TODO TU STACK DE PHP,
    - Y EL CÓDIGO FUENTE CON ÉL.
  sub: Gratis y con licencia MIT. macOS y Linux. Sin cuenta y sin suscripción.
  actions:
    - theme: brand
      text: Empezar →
      link: /es/guide/getting-started
    - theme: alt
      text: Ver en GitHub
      link: https://github.com/forjedio/yerd
---
