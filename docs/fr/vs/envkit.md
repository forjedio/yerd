---
layout: CompareLayout
pageClass: compare-page
slug: envkit
title: 'Alternative à EnvKit : Yerd vs EnvKit'
description: Vous comparez EnvKit et Yerd ? Les deux sont des environnements PHP locaux gratuits. Yerd est open source sous licence MIT, léger et natif, avec des builds Linux arm64 et une installation sans interface. Un comparatif honnête entre Yerd et EnvKit.

hero:
  pill: COMPARATIF · MIS À JOUR EN DÉCEMBRE 2026
  lines:
    - YERD VS ENVKIT.
  accent: OPEN SOURCE PAR CONCEPTION.
  tagline: EnvKit et Yerd sont deux stacks locales tout-en-un et gratuites pour PHP. Le code source d'EnvKit est fermé. Celui de Yerd est sous licence MIT, construit autour d'un petit démon Rust que vous pouvez lire de bout en bout.
  actions:
    - theme: brand
      text: Commencer →
      link: /fr/guide/getting-started
    - theme: alt
      text: Comparer les fonctionnalités
      link: '#features'

verdict:
  yerd:
    title: Choisissez Yerd si
    points:
      - Vous voulez le code source, sous une licence qui vous permet de le forker et de le distribuer.
      - Vous utilisez Linux sur arm64, ou voulez Yerd sans interface sur un serveur.
      - Vous voulez partager des sites sur votre propre domaine, ou via ngrok ou zrok.
      - Vous voulez un seul petit démon Rust que vous pouvez lire de bout en bout.
  them:
    title: Choisissez EnvKit si
    points:
      - Vous êtes sous Windows. EnvKit y fonctionne, Yerd pas encore.
      - Vous avez besoin de Typesense, Memcached, Apache ou FrankenPHP, ou de phpMyAdmin et pgAdmin en un clic.
      - Vous voulez un panneau Git dans l'application.
      - Vous venez de Laragon, XAMPP ou WampServer et voulez un outil d'import.

table:
  eyebrow: FONCTIONNALITÉ PAR FONCTIONNALITÉ
  heading: TOUS DEUX GRATUITS. UN SEUL EST OUVERT.
  sub: Les deux donnent à chaque projet un domaine .test de confiance, sa propre version de PHP, des bases de données et la capture des e-mails. Voici en quoi ils diffèrent.
  caption: Comparatif des fonctionnalités de Yerd et EnvKit
  columns:
    - name: Yerd
      primary: true
    - name: EnvKit
  groups:
    - name: Plateforme et licence
      rows:
        - feature: Prix
          cells: [Gratuit, Gratuit]
        - feature: Open source (MIT)
          cells: [yes, 'no: Propriétaire']
        - feature: macOS (Apple Silicon)
          cells: [yes, yes]
        - feature: Linux
          cells: ['yes: x86-64 et arm64', 'partial: x86-64 uniquement']
        - feature: Windows
          cells: ['no: Prévu', yes]
        - feature: Installation sans interface pour serveurs et CI
          cells: [yes, 'Non documenté']
    - name: Sites et runtimes
      rows:
        - feature: Domaines .test avec HTTPS de confiance
          cells: [yes, yes]
        - feature: Version de PHP par site
          cells: [yes, yes]
        - feature: Version de Node par site
          cells: [yes, yes]
        - feature: Choix du serveur web
          cells: ['no: Proxy intégré', 'yes: nginx, Apache, Caddy, FrankenPHP']
        - feature: Workers de file d'attente, planificateur et Vite par site
          cells: ['yes: Démarrés à la demande, arrêtés quand inactifs', yes]
        - feature: Applications Laravel Rust et Laravel Go
          cells: [yes, 'yes: Bêta']
        - feature: Ligne de commande
          cells: [yes, yes]
        - feature: Fichier de projet versionné
          cells: ['yes: .yerd.toml', 'yes: envkit.json']
        - feature: Importe vos réglages envkit.json
          cells: ['yes: Un projet à la fois', 'Sans objet']
    - name: Services et débogage
      rows:
        - feature: MySQL, MariaDB, PostgreSQL, Redis
          cells: [yes, yes]
        - feature: Meilisearch et stockage S3
          cells: [yes, yes]
        - feature: MongoDB
          cells: [yes, yes]
        - feature: Typesense, Memcached
          cells: [no, yes]
        - feature: phpMyAdmin, pgAdmin
          cells: [no, yes]
        - feature: Capture des e-mails
          cells: [yes, yes]
        - feature: Dumps, requêtes et détection des N+1
          cells: [yes, yes]
        - feature: Xdebug
          cells: [yes, yes]
        - feature: Panneau Git dans l'application
          cells: [no, yes]
        - feature: Tinker dans l'application
          cells: [yes, yes]
    - name: Partage et IA
      rows:
        - feature: Liens de partage publics
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Cloudflare']
        - feature: Partage sur votre propre domaine
          cells: [yes, 'partial: Sous-domaines envkit.net']
        - feature: Accès LAN depuis votre téléphone
          cells: ['yes: Configuration de l''appareil en une commande (bêta)', 'partial: Lignes du fichier hosts à copier à la main']
        - feature: Serveur MCP pour les agents IA
          cells: [yes, yes]
  checked: Informations sur EnvKit vérifiées le 4 décembre 2026 sur
  sources:
    - text: envkit.net
      link: https://envkit.net
    - text: le comparatif avec Yerd publié par EnvKit
      link: https://envkit.net/vs/yerd

gains:
  eyebrow: CE QUE VOUS Y GAGNEZ
  heading: POURQUOI L'OPEN SOURCE COMPTE ICI.
  items:
    - title: Lisez ce qui tourne sous votre nom
      text: Un outil de développement local installe une autorité de certification et modifie votre DNS. Avec Yerd, vous pouvez lire exactement comment, dans un seul dépôt public.
      link: /fr/guide/elevation
    - title: Une licence sur laquelle bâtir
      text: Le MIT vous permet de forker Yerd, de le patcher pour votre équipe ou de l'intégrer à vos propres outils. Un logiciel propriétaire ne peut pas le promettre.
      link: https://github.com/forjedio/yerd
    - title: Léger et natif
      text: Un seul démon Rust de moins de 32 Mo, avec PHP et les services téléchargés uniquement quand vous les demandez. Aucun runtime embarqué dont vous ne vous servez jamais.
      link: /fr/guide/introduction
    - title: Plus de façons de partager
      text: Liens rapides Cloudflare ou tunnel nommé sur votre propre domaine, ngrok et zrok, plus une configuration en une commande qui permet à votre téléphone de faire confiance à Yerd via le LAN.
      link: /fr/guide/sharing
    - title: Linux sur arm64, et les serveurs
      text: Des paquets pour Debian, Ubuntu et Fedora en x86-64 et arm64, un paquet Arch, et une installation sans interface pour les serveurs et la CI.
      link: /fr/guide/headless
    - title: Sans root par conception
      text: Un seul sudo yerd elevate à l'installation, puis le démon, la CLI et l'application tournent tous sous votre utilisateur. Un seul petit assistant touche au système.
      link: /fr/guide/elevation

fits:
  eyebrow: EN TOUTE HONNÊTETÉ
  heading: QUAND ENVKIT EST LE MEILLEUR CHOIX.
  sub: EnvKit réunit beaucoup de choses dans une seule application gratuite, et pour certaines configurations, il convient mieux.
  items:
    - title: Vous êtes sous Windows
      text: EnvKit fonctionne sous Windows 10 et 11. Yerd est pour l'instant limité à macOS et Linux.
    - title: Vous avez besoin de Typesense ou d'Apache
      text: EnvKit intègre Typesense et Memcached, et vous laisse choisir nginx, Apache, Caddy ou FrankenPHP. Yerd ne fait rien de tout cela.
    - title: Vous voulez des interfaces d'administration intégrées
      text: phpMyAdmin, pgAdmin et mongo-express sont à un clic dans EnvKit. Avec Yerd, vous utilisez votre propre client de base de données.
    - title: Vous quittez Laragon ou XAMPP
      text: EnvKit peut importer vos sites depuis Laragon, XAMPP, WampServer et Herd. Yerd importe uniquement depuis Herd, Valet, Lerd, Flock et EnvKit.

switching:
  eyebrow: VENIR D'ENVKIT
  heading: LES MÊMES PROJETS, DÉSORMAIS EN OPEN SOURCE.
  text: Arrêtez EnvKit pour qu'il libère les ports 80 et 443, installez Yerd et parquez le dossier où se trouvent vos projets. Chaque projet revient sur son propre domaine .test, et Yerd propose de transformer chaque envkit.json en .yerd.toml. Vous pouvez d'abord essayer Yerd sur les ports 8080 et 8443 sans élévation.
  link:
    text: Lire le guide de migration
    href: /fr/guide/switching-to-yerd

faq:
  head:
    eyebrow: QUESTIONS
    heading: YERD VS ENVKIT, EN RÉPONSES.
  items:
    - q: EnvKit est-il open source ?
      a: Non. EnvKit est gratuit, mais son code source n'est pas public. Yerd est open source sous licence MIT.
    - q: Yerd et EnvKit sont-ils tous deux gratuits ?
      a: Oui. Aucun n'a d'offre payante ni ne demande de compte.
    - q: Yerd fonctionne-t-il sous Windows ?
      a: Pas encore. Yerd fonctionne sur les Mac Apple Silicon et sous Linux Debian, Ubuntu, Arch et Fedora. La prise en charge de Windows est prévue.
    - q: Puis-je utiliser Yerd et EnvKit sur la même machine ?
      a: Pas tous les deux sur les ports 80 et 443. Arrêtez d'abord EnvKit, ou faites tourner Yerd sans élévation sur les ports 8080 et 8443 pendant votre essai.

others:
  eyebrow: AUTRES COMPARATIFS
  heading: COMPARER YERD À D'AUTRES OUTILS.

closing:
  lines:
    - TOUTE VOTRE STACK PHP,
    - ET LE CODE SOURCE QUI VA AVEC.
  sub: Gratuit et sous licence MIT. macOS et Linux. Pas de compte, pas d'abonnement.
  actions:
    - theme: brand
      text: Commencer →
      link: /fr/guide/getting-started
    - theme: alt
      text: Voir sur GitHub
      link: https://github.com/forjedio/yerd
---
