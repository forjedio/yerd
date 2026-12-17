---
layout: CompareLayout
pageClass: compare-page
slug: lerd
title: 'Alternative à Lerd sans conteneurs : Yerd vs Lerd'
description: Vous cherchez une alternative à Lerd ? Yerd vous offre des sites .test, un HTTPS de confiance et PHP par site sous Linux et macOS avec des processus natifs, sans Podman, sans VM et sans modifier les ports à l'échelle du système. Un comparatif honnête entre Yerd et Lerd.

hero:
  pill: COMPARATIF · MIS À JOUR EN DÉCEMBRE 2026
  lines:
    - YERD VS LERD.
  accent: DU NATIF, PAS DES CONTENEURS.
  tagline: Lerd et Yerd apportent tous deux les sites .test et le HTTPS de confiance sous Linux, et tous deux sont sous licence MIT. Lerd exécute votre stack dans des conteneurs Podman sans droits root. Yerd l'exécute sous forme de simples processus natifs pilotés par un petit démon, avec une application de bureau par-dessus.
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
      - Vous ne voulez ni Podman, ni images de conteneurs, ni, sur un Mac, une VM Linux qui monopolise des gigaoctets de RAM.
      - Vous voulez un accès aux fichiers à pleine vitesse sur macOS sans changer de runtime.
      - Vous préférez que l'accès aux ports bas soit accordé à un seul binaire plutôt qu'à tous les utilisateurs de la machine.
      - Vous voulez une application de bureau native en plus d'une CLI complète.
  them:
    title: Choisissez Lerd si
    points:
      - Vous avez besoin de services que Yerd ne fournit pas, comme OpenSearch, Solr, Kafka ou LocalStack.
      - Vous utilisez des worktrees git et voulez que chaque branche soit servie comme un site à part.
      - Vous voulez FrankenPHP ou le mode worker d'Octane par site.
      - Vous aimez un tableau de bord web accessible depuis une autre machine.

table:
  eyebrow: FONCTIONNALITÉ PAR FONCTIONNALITÉ
  heading: MÊME OBJECTIF, FONDATIONS DIFFÉRENTES.
  sub: Les deux sont gratuits, open source et servent des sites .test en HTTPS de confiance avec une version de PHP par projet. La vraie différence, c'est ce qui tourne en dessous.
  caption: Comparatif des fonctionnalités de Yerd et Lerd
  columns:
    - name: Yerd
      primary: true
    - name: Lerd
  groups:
    - name: Plateforme et licence
      rows:
        - feature: Prix
          cells: [Gratuit, Gratuit]
        - feature: Open source (MIT)
          cells: [yes, yes]
        - feature: Linux
          cells: [yes, yes]
        - feature: macOS
          cells: ['yes: Processus natifs', 'partial: VM Podman, runtime natif en option']
        - feature: Windows
          cells: ['no: Prévu', 'partial: Via WSL2']
    - name: Fonctionnement
      rows:
        - feature: Exécution de la stack
          cells: ['Processus natifs', 'Conteneurs Podman sans droits root']
        - feature: Aucun runtime de conteneurs requis
          cells: [yes, no]
        - feature: Accès aux ports bas limité à un seul binaire
          hint: Lerd abaisse le seuil des ports non privilégiés pour tout le système
          cells: ['yes: setcap ou sockets launchd', no]
        - feature: Application de bureau native
          cells: [yes, 'partial: Tableau de bord web, enveloppe Electron']
        - feature: Ligne de commande complète
          cells: [yes, yes]
    - name: Sites et runtimes
      rows:
        - feature: Domaines .test avec HTTPS de confiance
          cells: [yes, yes]
        - feature: Version de PHP par site
          cells: ['yes: 7.4 à 8.5', 'yes: 7.4 à 8.6']
        - feature: Version de Node par site
          cells: [yes, yes]
        - feature: Fichier de projet versionné
          cells: ['yes: .yerd.toml', 'yes: .lerd.yaml']
        - feature: Importe vos sites et réglages Lerd
          cells: ['yes: Un projet ou tous à la fois', 'Sans objet']
        - feature: Processus de file d'attente, Horizon et Vite par site
          cells: ['yes: Démarrés à la demande, arrêtés quand inactifs', yes]
        - feature: Applications Laravel Rust et Laravel Go
          cells: [yes, 'yes: Serveur de développement générique']
        - feature: FrankenPHP et mode worker d'Octane
          cells: [no, yes]
        - feature: Sites par worktree git
          cells: [no, yes]
    - name: Services et débogage
      rows:
        - feature: MySQL, MariaDB, PostgreSQL, Redis
          cells: [yes, yes]
        - feature: Meilisearch et stockage S3
          cells: [yes, yes]
        - feature: OpenSearch, Solr, Kafka, LocalStack
          cells: [no, yes]
        - feature: Capture des e-mails
          cells: [yes, yes]
        - feature: Capture des dumps et des requêtes
          cells: ['yes: Insights, avec détection des N+1', yes]
        - feature: Xdebug
          cells: [yes, yes]
    - name: Partage et IA
      rows:
        - feature: Liens de partage publics
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Six fournisseurs']
        - feature: Accès LAN depuis votre téléphone
          cells: ['yes: Bêta', yes]
        - feature: Serveur MCP pour les agents IA
          cells: ['yes: Aucun outil destructif', yes]
  checked: Informations sur Lerd vérifiées le 4 décembre 2026 sur
  sources:
    - text: lerd.sh
      link: https://lerd.sh
    - text: le dépôt et la documentation de Lerd
      link: https://github.com/lerd-env/lerd

gains:
  eyebrow: CE QUE VOUS Y GAGNEZ
  heading: POURQUOI CHOISIR LE NATIF PLUTÔT QUE LES CONTENEURS.
  items:
    - title: Rien entre vous et PHP
      text: Pas de Podman, pas d'images à télécharger ou à reconstruire, pas de VM. PHP-FPM, les bases de données et le proxy sont des processus ordinaires, visibles dans votre liste de processus.
      link: /fr/guide/daemon
    - title: Rapide sur Mac, par défaut
      text: Les fichiers de vos projets sont lus directement sur le disque. Aucun montage de VM ne ralentit les requêtes et aucun second runtime n'est à activer.
      link: /fr/guide/php-versions
    - title: Des privilèges restreints
      text: Les ports 80 et 443 sont attribués au démon de Yerd lui-même, via setcap sous Linux et les sockets launchd sous macOS. Le reste du système conserve ses règles de ports.
      link: /fr/guide/elevation
    - title: Une vraie application de bureau
      text: Une application native dans la barre système, avec les pages Sites, PHP, Services, E-mails et Insights, qui pilote le même démon que la CLI.
      link: /fr/guide/desktop-app
    - title: Insights intégré
      text: Les temps de requête par route, plus la détection des requêtes N+1, dupliquées et lentes, sans aucun paquet à installer dans votre application.
      link: /fr/guide/laravel-dumps
    - title: Des agents prudents
      text: Le serveur MCP de Yerd peut créer et configurer, mais n'a aucun outil destructif et ne peut pas envoyer vos données hors de la machine.
      link: /fr/guide/ai-agents

fits:
  eyebrow: EN TOUTE HONNÊTETÉ
  heading: QUAND LERD EST LE MEILLEUR CHOIX.
  sub: Lerd est un projet riche en fonctionnalités qui évolue vite, et les conteneurs lui apportent une réelle flexibilité.
  items:
    - title: Vous avez besoin de services inhabituels
      text: Le catalogue de services de Lerd couvre OpenSearch, Solr, Kafka, LocalStack, Selenium et d'autres, et se met à jour sans nouvelle version de Lerd. Yerd fournit sept moteurs.
    - title: Vous vivez dans les worktrees git
      text: Lerd sert chaque worktree sur son propre domaine de branche, avec sa propre base de données. Yerd ne prend pas en charge les worktrees.
    - title: Vous voulez FrankenPHP ou Octane
      text: Lerd peut exécuter un site sur FrankenPHP, y compris en mode worker. Yerd sert PHP uniquement via PHP-FPM.
    - title: Vous êtes sous Windows
      text: Lerd fonctionne déjà sous Windows via WSL2. Yerd ne fonctionne pas encore sous Windows.

switching:
  eyebrow: VENIR DE LERD
  heading: ARRÊTEZ LES CONTENEURS, PARQUEZ LE DOSSIER.
  text: Lancez lerd stop pour que ses conteneurs libèrent les ports 80 et 443, installez Yerd et lancez yerd migrate lerd. Il parque les mêmes dossiers, lie les mêmes sites et transforme chaque .lerd.yaml en .yerd.toml, et vos sites reviennent sous les mêmes noms .test, servis nativement. Les fichiers de Lerd sont seulement lus, il peut donc rester installé le temps que vous vous décidiez.
  link:
    text: Lire le guide de migration
    href: /fr/guide/switching-to-yerd

faq:
  head:
    eyebrow: QUESTIONS
    heading: YERD VS LERD, EN RÉPONSES.
  items:
    - q: Quelle est la principale différence entre Yerd et Lerd ?
      a: Lerd exécute nginx, PHP-FPM et vos services dans des conteneurs Podman sans droits root, et sur macOS dans une VM Podman. Yerd exécute les mêmes briques sous forme de processus natifs supervisés par un petit démon Rust, sans aucun runtime de conteneurs.
    - q: Yerd et Lerd sont-ils tous deux gratuits et open source ?
      a: Oui. Les deux sont sous licence MIT, sans offre payante.
    - q: Yerd est-il une bonne alternative à Herd pour Linux ?
      a: Oui. Herd n'a pas de version Linux, et Yerd vous offre les mêmes domaines .test, le même HTTPS de confiance et PHP par site sur Debian, Ubuntu, Arch et Fedora, avec une application de bureau et une CLI.
    - q: Yerd a-t-il besoin de sudo ?
      a: Une seule fois. sudo yerd elevate fait approuver l'autorité de certification de Yerd, route .test vers le DNS de Yerd et permet au démon de Yerd d'écouter sur les ports 80 et 443. Ensuite, le démon, la CLI et l'application tournent tous sous votre utilisateur.
    - q: Puis-je utiliser Yerd et Lerd en même temps ?
      a: Pas tous les deux sur les ports 80 et 443. Arrêtez d'abord Lerd, ou essayez Yerd sans élévation et accédez à ses sites sur les ports 8080 et 8443.

others:
  eyebrow: AUTRES COMPARATIFS
  heading: COMPARER YERD À D'AUTRES OUTILS.

closing:
  lines:
    - PHP EN LOCAL,
    - SANS LES CONTENEURS.
  sub: Gratuit et sous licence MIT. macOS et Linux. Pas de compte, pas d'abonnement.
  actions:
    - theme: brand
      text: Commencer →
      link: /fr/guide/getting-started
    - theme: alt
      text: Voir sur GitHub
      link: https://github.com/forjedio/yerd
---
