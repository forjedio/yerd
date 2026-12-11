---
layout: HomeLayout
pageClass: home-page

# A descriptive <title> for the homepage (the default would just be "Yerd").
title: Yerd - Environnement de développement PHP local pour macOS et Linux
titleTemplate: false
description: Servez chaque projet d'un dossier sur son propre domaine .test en HTTPS, utilisez une version de PHP différente par site, et gérez bases de données, e-mails et outils depuis un seul démon Rust de moins de 32 Mo. Gratuit, sous licence MIT, sans droits root et sans Docker.

hero:
  pill: OPEN SOURCE · SANS ROOT · MIT
  # Shown in place of the pill while set; remove to bring the pill back.
  announce:
    badge: NOUVEAU
    text: YERD 2.1.1 · DÉCOUVREZ LES NOUVEAUTÉS
    link: /fr/releases/v2-1-1
  lines:
    - PHP EN LOCAL,
    - SANS LA
  accent: LOURDEUR.
  tagline: Chaque projet d'un dossier parqué est en ligne sur son propre domaine .test - HTTPS, PHP par site, bases de données et e-mails. Un minuscule démon Rust, et aucun Docker nulle part.
  actions:
    - theme: brand
      text: Commencer →
      link: /fr/guide/getting-started
    - theme: alt
      text: Voir sur GitHub
      link: https://github.com/forjedio/yerd
  platforms: macOS (Apple Silicon) · Debian · Ubuntu · Arch · Fedora
  shot:
    light: /images/sites-light.webp
    dark: /images/sites-dark.webp
    alt: La page Sites de l'application de bureau Yerd, avec les détails d'un site ouverts à côté de la liste

stats:
  - value: < 32 Mo
    label: UN SEUL DÉMON RUST
  - value: '0'
    label: CONTENEUR OU VM
  - value: 1 CMD
    label: DU DOSSIER AUX SITES EN LIGNE
  - value: MIT
    label: GRATUIT ET OPEN SOURCE

footprint:
  eyebrow: EMPREINTE
  heading: LE MINCE TRAIT BLEU, C'EST YERD.
  sub: La barre ci-dessous représente 1,6 Go - à peu près ce que coûte un runtime de conteneurs avant même de servir un seul site. Le démon de Yerd, ce sont les quelques pixels qui brillent à gauche.
  scaleMax: 1600
  ticks: ['0', 400 Mo, 800 Mo, '1,2 Go', '1,6 Go']
  yerd:
    label: YERD · < 32 Mo
    mb: 32
  middle:
    label: APPLICATION ELECTRON · ~180 Mo
    mb: 180
  full:
    label: RUNTIME DE CONTENEURS · ~1,6 Go

capabilities:
  eyebrow: CE QU'IL FAIT
  heading: CHAQUE FONCTIONNALITÉ A SA COMMANDE.
  sub: L'application de bureau et la CLI pilotent le même démon. Tout ce que vous pouvez cliquer, vous pouvez l'automatiser.
  items:
    - icon: grid
      title: Sites sans configuration
      details: Déposez un projet dans un dossier parqué et il est aussitôt en ligne sur son propre domaine .test.
      command: yerd park ~/Code
      link: /fr/guide/sites
    - icon: lock
      title: HTTPS automatique
      details: Une autorité de certification locale émet un certificat par site à la demande. Pas de mkcert, pas d'avertissement du navigateur.
      command: yerd secure my-app
      link: /fr/guide/https
    - icon: stack
      title: PHP par site
      details: Installez autant de versions de PHP que nécessaire, définissez une version par défaut globale, puis épinglez les sites qui font exception.
      command: yerd use 8.4
      link: /fr/guide/php-versions
    - icon: database
      title: Bases de données et caches
      details: MySQL, MariaDB, PostgreSQL, MongoDB, Redis et Meilisearch, supervisés comme processus natifs et démarrés avec le démon.
      command: yerd db create app
      link: /fr/guide/services
    - icon: mail
      title: E-mails capturés en local
      details: Chaque message envoyé par vos applications est capturé sur la machine et consultable dans l'application. Rien ne s'échappe.
      command: yerd mail list
      link: /fr/guide/mail
    - icon: shield
      title: Autodiagnostic
      details: Le statut montre ce qui tourne. Le diagnostic vous dit exactement ce qui ne va pas et répare les problèmes sans risque.
      command: yerd doctor fix
      link: /fr/guide/diagnostics

steps:
  eyebrow: EN PARTANT DE ZÉRO
  heading: TROIS COMMANDES POUR UN SITE QUI MARCHE.
  items:
    - command: yerd install php 8.5
      details: PHP n'est pas inclus. Yerd télécharge à la demande une build statique précompilée et supervise son pool FPM pour vous.
    - command: yerd park ~/Code
      details: Chaque projet du dossier est servi sur son propre domaine .test, immédiatement et sans fichier de configuration.
    - command: yerd secure my-app
      details: Un certificat émis à la demande par votre propre autorité de certification locale. Cadenas vert, pas d'avertissement du navigateur, pas de mkcert.

app:
  eyebrow: L'APPLICATION
  heading: UNE SEULE FENÊTRE SUR TOUTE LA CHAÎNE D'OUTILS.
  sub: Sites, versions de PHP, services, e-mails et télémétrie Laravel - l'application de bureau est une fine fenêtre sur le même démon que pilote la CLI.
  primary:
    light: /images/overview-light.webp
    dark: /images/overview-dark.webp
    alt: Le tableau de bord Aperçu de l'application de bureau Yerd
  secondary:
    - light: /images/mail-light.webp
      dark: /images/mail-dark.webp
      alt: La page E-mails de l'application de bureau Yerd, avec un e-mail capturé ouvert
    - light: /images/services-light.webp
      dark: /images/services-dark.webp
      alt: La page Services de l'application de bureau Yerd
  captions:
    - APERÇU · tous les projets et services d'un coup d'œil
    - E-MAILS · SERVICES · gérés sur place
  chipsLabel: ÉGALEMENT INSTALLÉS À LA DEMANDE
  chips:
    - MySQL
    - MariaDB
    - PostgreSQL
    - MongoDB
    - Redis
    - Meilisearch
    - E-mails SMTP
    - Composer
    - Node
    - Bun
    - pnpm
    - Dumps Laravel
    - Partage sur le LAN

compare:
  eyebrow: COMPARER
  heading: YERD FACE AUX AUTRES.
  sub: Des comparaisons honnêtes, côte à côte, avec les autres outils PHP locaux, y compris quand ils sont le meilleur choix.
  more: Voir toutes les alternatives dans un seul tableau

closing:
  lines:
    - ARRÊTEZ DE FAIRE TOURNER UN DATA CENTER
    - POUR CRÉER UN SITE WEB.
  sub: Gratuit et sous licence MIT. macOS et Linux. Pas de compte, pas d'abonnement.
  actions:
    - theme: brand
      text: Commencer →
      link: /fr/guide/getting-started
    - theme: alt
      text: Voir sur GitHub
      link: https://github.com/forjedio/yerd
---
