---
layout: CompareLayout
pageClass: compare-page
slug: flock
title: 'Alternative à Flock PHP : Yerd vs Flock'
description: Vous comparez Flock et Yerd pour le développement Laravel et PHP en local ? Les deux tournent nativement, sans Docker. Yerd y ajoute la licence MIT, PHP 7.4 à 8.5 sur tous les OS, le partage sur le LAN et des workers par site. Un comparatif honnête.

hero:
  pill: COMPARATIF · MIS À JOUR EN DÉCEMBRE 2026
  lines:
    - YERD VS FLOCK.
  accent: DEUX OUTILS NATIFS, COMPARÉS.
  tagline: Flock et Yerd s'accordent sur l'essentiel - processus natifs, pas de Docker, pas d'offre payante, open source. Ils diffèrent sur la licence, la portée de la CLI et le flux de travail Laravel au quotidien.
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
      - Vous voulez une licence MIT permissive plutôt que l'AGPL-3.0.
      - Vous maintenez d'anciennes applications sous PHP 7.4 ou 8.0 sur Mac ou Linux.
      - Vous voulez des workers de file d'attente, Horizon et Vite démarrés par site et arrêtés quand ils sont inactifs.
      - Vous testez sur votre téléphone via le LAN, ou partagez via ngrok ou zrok en plus de Cloudflare.
  them:
    title: Choisissez Flock si
    points:
      - Vous êtes sous Windows. Flock y fonctionne nativement, Yerd pas encore.
      - Vous avez besoin de Typesense, pgvector ou TimescaleDB.
      - Vous utilisez des worktrees git et voulez que chaque branche soit servie automatiquement.
      - Vous voulez FrankenPHP ou Octane, ou une interface entièrement native sur chaque OS.

table:
  eyebrow: FONCTIONNALITÉ PAR FONCTIONNALITÉ
  heading: PROCHES COUSINS, POINTS FORTS DIFFÉRENTS.
  sub: Les deux servent des sites .test en HTTPS de confiance à partir de processus natifs, sans conteneurs et sans compte. Voici où leurs chemins se séparent.
  caption: Comparatif des fonctionnalités de Yerd et Flock
  columns:
    - name: Yerd
      primary: true
    - name: Flock
  groups:
    - name: Plateforme et licence
      rows:
        - feature: Prix
          cells: [Gratuit, Gratuit]
        - feature: Open source (MIT)
          cells: [yes, 'partial: AGPL-3.0']
        - feature: macOS (Apple Silicon)
          cells: [yes, 'yes: macOS 15 ou plus récent']
        - feature: Linux
          cells: ['yes: Debian, Ubuntu, Arch, Fedora', 'yes: Ubuntu 24.04+, Fedora, Arch']
        - feature: Windows
          cells: ['no: Prévu', yes]
    - name: Sites et runtimes
      rows:
        - feature: Processus natifs, sans Docker ni VM
          cells: [yes, yes]
        - feature: Domaines .test avec HTTPS de confiance
          cells: [yes, yes]
        - feature: Version de PHP par site
          cells: ['yes: 7.4 à 8.5', 'partial: 8.1 à 8.5 sur macOS et Linux']
        - feature: Version de Node par site
          cells: [yes, yes]
        - feature: Importe vos sites et réglages Flock
          cells: ['yes: Un projet ou tous à la fois', 'Sans objet']
        - feature: Processus de file d'attente, Horizon et Vite par site
          cells: ['yes: Démarrés à la demande, arrêtés quand inactifs', no]
        - feature: Proxys inverses avec règles de chemin
          cells: [yes, 'partial: Hôte entier']
        - feature: Applications Laravel Rust et Laravel Go
          cells: [yes, 'partial: Laravel Rust uniquement']
        - feature: FrankenPHP et mode worker d'Octane
          cells: [no, yes]
        - feature: Sites par worktree git
          cells: [no, yes]
    - name: Services et débogage
      rows:
        - feature: MySQL, MariaDB, PostgreSQL, Redis (Valkey)
          cells: [yes, yes]
        - feature: Meilisearch et stockage S3
          cells: [yes, yes]
        - feature: PostGIS
          cells: [yes, yes]
        - feature: MongoDB
          cells: [yes, yes]
        - feature: Typesense, pgvector, TimescaleDB
          cells: [no, yes]
        - feature: Capture des e-mails
          cells: [yes, yes]
        - feature: Dumps et requêtes, sans paquet à installer
          cells: [yes, yes]
        - feature: Signalement automatique des requêtes N+1 et lentes
          cells: ['yes: Insights', no]
        - feature: Xdebug
          cells: [yes, yes]
        - feature: Couverture de code
          cells: ['yes: pcov', 'yes: pcov']
    - name: Partage et IA
      rows:
        - feature: Liens de partage publics
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Cloudflare']
        - feature: Tunnel Cloudflare sur votre propre domaine
          cells: [yes, no]
        - feature: Accès LAN depuis votre téléphone
          cells: ['yes: Bêta', no]
        - feature: Serveur MCP pour les agents IA
          cells: [yes, yes]
  checked: Informations sur Flock vérifiées le 4 décembre 2026 sur
  sources:
    - text: flockphp.com
      link: https://flockphp.com
    - text: le dépôt et la documentation de Flock
      link: https://github.com/flock-php/flock

gains:
  eyebrow: CE QUE VOUS Y GAGNEZ
  heading: POURQUOI CHOISIR YERD PLUTÔT QUE FLOCK.
  items:
    - title: Une licence permissive
      text: Yerd est sous MIT. Utilisez-le, forkez-le ou construisez dessus au sein de votre entreprise, sans les obligations d'usage réseau de l'AGPL.
      link: https://github.com/forjedio/yerd
    - title: L'ancien PHP, partout
      text: PHP 7.4, 8.0 et 8.1 s'installent sur macOS et Linux après une activation explicite, à côté de toutes les versions prises en charge.
      link: /fr/guide/php-versions#legacy-php-versions
    - title: Des workers qui se mettent en veille
      text: Ajoutez Vite, Horizon ou un worker de file d'attente à un site. Yerd les démarre à la première requête et les arrête après 15 minutes d'inactivité.
      link: /fr/guide/site-processes
    - title: Plus de façons de partager
      text: Liens rapides Cloudflare et tunnels nommés sur votre propre domaine, ngrok, zrok, et accès LAN avec une configuration du téléphone en une commande.
      link: /fr/guide/sharing
    - title: Insights, pas seulement des dumps
      text: Les temps de requête par route, avec les requêtes N+1, dupliquées et lentes signalées pour vous, en plus du flux en direct des dumps et des requêtes.
      link: /fr/guide/laravel-dumps
    - title: Serveurs et CI aussi
      text: Une archive CLI seule et un script d'installation font tourner Yerd sans interface sur un serveur, avec les mêmes commandes que sur le bureau.
      link: /fr/guide/headless

fits:
  eyebrow: EN TOUTE HONNÊTETÉ
  heading: QUAND FLOCK EST LE MEILLEUR CHOIX.
  sub: Flock est un outil bien conçu, avec un objectif clair, et il a de l'avance sur certains points.
  items:
    - title: Vous êtes sous Windows
      text: Flock fonctionne nativement sous Windows 10 et 11 avec une application WinUI. Yerd est pour l'instant limité à macOS et Linux.
    - title: Vous avez besoin d'un catalogue de services plus large
      text: Flock fournit Typesense, pgvector et TimescaleDB. Yerd, non.
    - title: Vous travaillez dans des worktrees git
      text: Flock sert chaque worktree sur le sous-domaine de sa branche et prépare pour vous les dépendances, le .env et la base de données.
    - title: Vous voulez des partages publics renforcés
      text: Les partages de Flock désactivent le mode debug, bloquent des outils comme Telescope et Horizon, et peuvent exiger un code à usage unique envoyé par e-mail. Son autorité de certification est en outre limitée à votre TLD local.

switching:
  eyebrow: VENIR DE FLOCK
  heading: MÊMES DOSSIERS, MÊMES NOMS .TEST.
  text: Arrêtez Flock pour qu'il libère les ports 80 et 443, installez Yerd et lancez yerd migrate flock pour parquer les mêmes dossiers, lier les mêmes sites et recréer vos proxys, avec le PHP, le Node et le HTTPS de chaque site. Les fichiers de Flock sont seulement lus. Pour essayer d'abord, sautez l'élévation et utilisez les ports 8080 et 8443.
  link:
    text: Lire le guide de migration
    href: /fr/guide/switching-to-yerd

faq:
  head:
    eyebrow: QUESTIONS
    heading: YERD VS FLOCK, EN RÉPONSES.
  items:
    - q: Yerd et Flock sont-ils tous deux gratuits ?
      a: Oui. Aucun n'a d'offre payante ni ne demande de compte. Yerd est sous licence MIT et Flock sous AGPL-3.0.
    - q: Yerd et Flock utilisent-ils Docker ?
      a: Ni l'un ni l'autre. Les deux exécutent PHP, le serveur web et les bases de données comme des processus natifs sur votre machine.
    - q: Lequel prend en charge les anciennes versions de PHP ?
      a: Yerd installe PHP 7.4, 8.0 et 8.1 sur macOS et Linux via un canal legacy optionnel, en plus de 8.2 à 8.5. Flock prend en charge 8.1 à 8.5 sur macOS et Linux, et ajoute 7.4 et 8.0 sous Windows.
    - q: Yerd peut-il lancer les workers de file d'attente Laravel et Vite pour moi ?
      a: Oui. Les processus de site démarrent Vite, Horizon, des workers de file d'attente ou n'importe quelle commande quand vous ouvrez le site, attendent qu'ils soient prêts, et les arrêtent quand le site devient inactif.
    - q: Puis-je utiliser Yerd et Flock ensemble ?
      a: Pas tous les deux sur les ports 80 et 443. Arrêtez l'un avant d'élever l'autre, ou faites tourner Yerd sans élévation sur les ports 8080 et 8443.

others:
  eyebrow: AUTRES COMPARATIFS
  heading: COMPARER YERD À D'AUTRES OUTILS.

closing:
  lines:
    - LE DÉVELOPPEMENT PHP NATIF,
    - SOUS LICENCE MIT ET COMPLET.
  sub: Gratuit et sous licence MIT. macOS et Linux. Pas de compte, pas d'abonnement.
  actions:
    - theme: brand
      text: Commencer →
      link: /fr/guide/getting-started
    - theme: alt
      text: Voir sur GitHub
      link: https://github.com/forjedio/yerd
---
