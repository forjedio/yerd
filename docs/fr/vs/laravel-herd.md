---
layout: CompareLayout
pageClass: compare-page
slug: laravel-herd
title: 'Alternative à Laravel Herd pour macOS et Linux : Yerd vs Herd'
description: Vous cherchez une alternative à Laravel Herd ? Yerd est gratuit, sous licence MIT et fonctionne sous Linux et macOS, avec bases de données, capture des e-mails et Insights inclus sans frais. Un comparatif honnête entre Yerd et Herd.

hero:
  pill: COMPARATIF · MIS À JOUR EN DÉCEMBRE 2026
  lines:
    - YERD VS LARAVEL HERD.
  accent: L'ALTERNATIVE OPEN SOURCE.
  tagline: Herd a rendu les domaines .test et PHP en un clic d'une simplicité déconcertante. Yerd vous offre la même expérience sous Linux comme sous macOS, gratuitement et sous licence MIT, avec les bases de données, les e-mails et Insights que Herd réserve à Pro.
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
      - Vous développez sous Linux, ou passez d'un Mac à une machine Linux.
      - Vous voulez MySQL, PostgreSQL, Redis, la capture des e-mails et la détection des N+1 sans abonnement à 99 $.
      - Vous voulez un outil que vous pouvez lire, auditer, forker et auquel vous pouvez contribuer.
      - Vous préférez que rien ne tourne en administrateur au quotidien.
  them:
    title: Choisissez Laravel Herd si
    points:
      - Vous êtes sous Windows. Yerd n'y fonctionne pas encore.
      - Vous déployez avec Forge ou Laravel Cloud et voulez le faire depuis la même application.
      - Vous avez besoin de Typesense ou d'un profileur SPX intégré.
      - Vous voulez l'outil que l'équipe Laravel développe et recommande.

table:
  eyebrow: FONCTIONNALITÉ PAR FONCTIONNALITÉ
  heading: OÙ ILS DIFFÈRENT, ET OÙ ILS SE RESSEMBLENT.
  sub: Les deux servent des sites .test en HTTPS de confiance avec une version de PHP différente par projet. Les différences portent sur les plateformes, le prix et ce que vous obtenez gratuitement.
  caption: Comparatif des fonctionnalités de Yerd et Laravel Herd
  columns:
    - name: Yerd
      primary: true
    - name: Laravel Herd
  groups:
    - name: Plateforme et licence
      rows:
        - feature: Prix
          cells: ['Gratuit, tout inclus', 'Offre gratuite, Pro à partir de 99 $/an']
        - feature: Open source (MIT)
          cells: [yes, 'no: Propriétaire']
        - feature: macOS (Apple Silicon)
          cells: [yes, yes]
        - feature: Linux
          hint: Paquets Debian, Ubuntu, Arch et Fedora
          cells: [yes, 'no: Pas encore disponible']
        - feature: Windows
          cells: ['no: Prévu', yes]
        - feature: Installation sans interface pour serveurs et CI
          cells: [yes, no]
    - name: Sites et runtimes
      rows:
        - feature: Domaines .test avec HTTPS de confiance
          cells: [yes, yes]
        - feature: Version de PHP par site
          cells: ['yes: 7.4 à 8.5', 'yes: 7.4 à 8.5']
        - feature: Version de Node par site
          cells: [yes, yes]
        - feature: Sans droits root au quotidien
          hint: Aucun service administrateur ne tourne en arrière-plan
          cells: [yes, 'no: Service d''aide administrateur']
        - feature: Proxys inverses
          cells: ['yes: Hôte entier et règles de chemin', 'yes: Hôte entier']
        - feature: Fichier de projet versionné
          cells: ['yes: .yerd.toml', 'yes: herd.yml']
        - feature: Importe vos sites et réglages Herd
          cells: ['yes: Un projet ou tous à la fois', 'Sans objet']
        - feature: Applications Laravel Rust et Laravel Go
          cells: [yes, 'partial: macOS uniquement']
        - feature: Processus de file d'attente, Horizon et Vite par site
          cells: ['yes: Démarrés à la demande, arrêtés quand inactifs', 'yes: artisan dev']
    - name: Services
      rows:
        - feature: MySQL, MariaDB, PostgreSQL, Redis
          cells: ['yes: Gratuit', 'partial: Pro']
        - feature: Meilisearch
          cells: ['yes: Gratuit', 'partial: Pro']
        - feature: Stockage compatible S3
          cells: ['yes: Gratuit', 'partial: Pro']
        - feature: Laravel Reverb
          cells: ['yes: Gratuit', 'partial: Pro']
        - feature: MongoDB
          cells: ['yes: Gratuit', 'partial: Pro']
        - feature: Typesense
          cells: [no, 'partial: Pro']
    - name: Débogage
      rows:
        - feature: Capture des e-mails
          cells: ['yes: Gratuit', 'partial: Pro']
        - feature: Dumps, requêtes et détection des N+1
          cells: ['yes: Insights, gratuit', 'partial: Insights, Pro']
        - feature: Xdebug
          cells: ['yes: Interrupteur par version', 'yes: Détection automatique avec Pro']
        - feature: Couverture de code
          cells: ['yes: pcov', yes]
        - feature: Profileur
          cells: [no, 'yes: SPX']
        - feature: Tinker dans l'application
          cells: ['yes: Gratuit', 'partial: Pro']
    - name: Partage, IA et déploiements
      rows:
        - feature: Liens de partage publics
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Expose']
        - feature: Serveur MCP pour les agents IA
          cells: [yes, yes]
        - feature: Espace de travail intégré pour agents
          cells: [no, 'yes: Herd Studio']
        - feature: Déploiements Forge et Laravel Cloud
          cells: [no, yes]
  checked: Informations sur Herd vérifiées le 4 décembre 2026 sur
  sources:
    - text: herd.laravel.com
      link: https://herd.laravel.com
    - text: la documentation de Herd
      link: https://herd.laravel.com/docs
    - text: l'annonce de Herd 2
      link: https://laravel-news.com/laravel-herd-2

gains:
  eyebrow: CE QUE VOUS Y GAGNEZ
  heading: POURQUOI LES UTILISATEURS DE HERD PASSENT À YERD.
  items:
    - title: Linux, enfin
      text: Herd n'a pas de version Linux. Yerd fournit des paquets .deb, .rpm et Arch pour x86-64 et arm64, avec la même application et la même CLI que sur Mac.
      link: /fr/guide/getting-started
    - title: Pas d'offre Pro
      text: Bases de données, MongoDB, Redis, Meilisearch, stockage S3, Reverb, e-mails et Insights sont tous gratuits. Rien n'est verrouillé, rien n'expire.
      link: /fr/guide/services
    - title: Sans root par conception
      text: Un seul sudo yerd elevate à l'installation, puis le démon, la CLI et l'application tournent tous sous votre utilisateur. Un seul petit assistant touche au système.
      link: /fr/guide/elevation
    - title: Ouvert et auditable
      text: Du Rust sous licence MIT, avec toute la stack dans un seul dépôt public. Lisez-le, forkez-le ou envoyez une pull request.
      link: https://github.com/forjedio/yerd
    - title: Trois fournisseurs de tunnel
      text: Partagez via Cloudflare, ngrok ou zrok, y compris avec un tunnel Cloudflare nommé sur votre propre domaine, et ouvrez vos sites sur votre téléphone via le LAN.
      link: /fr/guide/sharing
    - title: Léger et natif
      text: Un seul démon Rust de moins de 32 Mo, pas d'Electron, pas de conteneurs. Les builds PHP ne se téléchargent que lorsque vous les demandez.
      link: /fr/guide/introduction

fits:
  eyebrow: EN TOUTE HONNÊTETÉ
  heading: QUAND HERD EST LE MEILLEUR CHOIX.
  sub: Herd est un outil abouti signé par l'équipe Laravel, et pour certains, c'est le bon.
  items:
    - title: Vous travaillez sous Windows
      text: Herd fonctionne nativement sous Windows 10 et 11. Yerd est pour l'instant limité à macOS et Linux.
    - title: Vous déployez avec Forge ou Laravel Cloud
      text: Herd peut déployer, ouvrir une session SSH et synchroniser les fichiers .env avec Forge, et pousser vers Laravel Cloud, depuis la même fenêtre. Yerd n'a aucune intégration de déploiement.
    - title: Vous avez besoin de Typesense ou d'un profileur
      text: Herd Pro intègre Typesense, et toutes les offres incluent un profileur SPX. Yerd ne propose encore ni l'un ni l'autre.
    - title: Vous voulez un espace de travail IA et des sites par worktree
      text: Herd Studio offre aux agents un chat, une vue des différences et un terminal, et les Workspaces donnent à chaque worktree git son propre site et sa propre copie de base de données.

switching:
  eyebrow: VENIR DE HERD
  heading: MIGREZ EN UN APRÈS-MIDI, OU ESSAYEZ SIMPLEMENT.
  text: Vos projets restent où ils sont. Arrêtez Herd pour qu'il libère les ports 80 et 443, installez Yerd et lancez yerd migrate herd pour parquer les mêmes dossiers, lier les mêmes sites et reprendre la version de PHP, le HTTPS et les réglages herd.yml de chaque site. Les fichiers de Herd sont seulement lus. Vous pouvez aussi faire tourner Yerd à côté de Herd sur les ports 8080 et 8443 sans rien changer.
  link:
    text: Lire le guide de migration
    href: /fr/guide/switching-to-yerd

faq:
  head:
    eyebrow: QUESTIONS
    heading: YERD VS HERD, EN RÉPONSES.
  items:
    - q: Yerd est-il une alternative gratuite à Laravel Herd Pro ?
      a: Oui. Yerd n'a pas d'offre payante. MySQL, MariaDB, PostgreSQL, MongoDB, Redis (Valkey), Meilisearch, le stockage S3, Reverb, la capture des e-mails et Insights, qui signale les requêtes N+1 et lentes, sont tous inclus gratuitement.
    - q: Laravel Herd fonctionne-t-il sous Linux ?
      a: Pas en décembre 2026. Le site de Herd indique que la prise en charge de Linux est en cours mais pas encore prête. Yerd fonctionne dès aujourd'hui sur Debian, Ubuntu, Arch et Fedora, ainsi que sur les Mac Apple Silicon.
    - q: Puis-je utiliser Yerd et Herd sur le même Mac ?
      a: Pas tous les deux sur les ports 80 et 443 en même temps. Arrêtez Herd avant d'élever Yerd, ou laissez Herd tourner et accédez aux sites de Yerd sur les ports 8080 et 8443 pendant votre essai.
    - q: Mes projets Herd doivent-ils être modifiés pour fonctionner avec Yerd ?
      a: Non. Yerd sert des dossiers, donc parquez le même répertoire et vos sites gardent leurs noms .test. Yerd installe ses propres builds PHP, donc installez les versions qu'utilisent vos projets.
    - q: Yerd est-il développé par l'équipe Laravel ?
      a: Non. Yerd est un projet open source indépendant de Forjed. Il n'est affilié ni à Laravel ni à Beyond Code.

others:
  eyebrow: AUTRES COMPARATIFS
  heading: COMPARER YERD À D'AUTRES OUTILS.

closing:
  lines:
    - L'EXPÉRIENCE HERD,
    - GRATUITE SUR MAC ET LINUX.
  sub: Gratuit et sous licence MIT. macOS et Linux. Pas de compte, pas d'abonnement.
  actions:
    - theme: brand
      text: Commencer →
      link: /fr/guide/getting-started
    - theme: alt
      text: Voir sur GitHub
      link: https://github.com/forjedio/yerd
---
