---
layout: CompareLayout
pageClass: compare-page
title: 'Alternatives à Laravel Herd comparées : Yerd, Lerd, Flock et EnvKit'
description: Les meilleures alternatives à Laravel Herd pour macOS et Linux, comparées côte à côte. Yerd, Lerd, Flock et EnvKit sur le prix, la licence, les plateformes, les services et les fonctionnalités, y compris quand chacun est le bon choix.

hero:
  pill: COMPARATIF · MIS À JOUR EN DÉCEMBRE 2026
  lines:
    - LES ALTERNATIVES À LARAVEL HERD,
  accent: CÔTE À CÔTE.
  tagline: Herd a placé la barre haut pour le PHP local. Il existe aujourd'hui plusieurs façons d'obtenir des sites .test, un HTTPS de confiance et PHP par site. Voici comment se comparent Yerd, Herd, Lerd, Flock et EnvKit, et lequel vous convient.
  actions:
    - theme: brand
      text: Commencer avec Yerd →
      link: /fr/guide/getting-started
    - theme: alt
      text: Voir le tableau
      link: '#features'

table:
  eyebrow: LES CINQ, UN SEUL TABLEAU
  heading: LA VERSION COURTE.
  sub: Chaque outil présenté ici sert des sites .test en HTTPS de confiance avec une version de PHP par projet, et tous ont un serveur MCP pour les agents IA. Voici les lignes où ils diffèrent.
  caption: Comparatif des fonctionnalités de Yerd, Laravel Herd, Lerd, Flock et EnvKit
  columns:
    - name: Yerd
      primary: true
    - name: Herd
    - name: Lerd
    - name: Flock
    - name: EnvKit
  groups:
    - name: Plateforme et licence
      rows:
        - feature: Prix
          cells: [Gratuit, 'Gratuit, Pro 99 $/an', Gratuit, Gratuit, Gratuit]
        - feature: Open source (MIT)
          cells: [yes, no, yes, 'partial: AGPL-3.0', no]
        - feature: macOS
          cells: [yes, yes, 'partial: VM Podman', yes, yes]
        - feature: Linux
          cells: [yes, no, yes, yes, yes]
        - feature: Windows
          cells: ['no: Prévu', yes, 'partial: WSL2', yes, yes]
        - feature: Fonctionne sans conteneurs
          cells: [yes, yes, no, yes, yes]
    - name: Inclus gratuitement
      rows:
        - feature: MySQL, PostgreSQL, Redis
          cells: [yes, 'partial: Pro', yes, yes, yes]
        - feature: Capture des e-mails
          cells: [yes, 'partial: Pro', yes, yes, yes]
        - feature: Capture des dumps et des requêtes
          cells: [yes, 'partial: Pro', yes, yes, yes]
    - name: Flux de travail
      rows:
        - feature: Processus de file d'attente et Vite par site
          cells: [yes, yes, yes, no, yes]
        - feature: Liens de partage publics
          cells: ['yes: Cloudflare, ngrok, zrok', 'yes: Expose', 'yes: Six fournisseurs', 'yes: Cloudflare', yes]
  checked: Vérifié le 4 décembre 2026 sur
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
  eyebrow: LA RÉPONSE RAPIDE
  heading: LEQUEL CHOISIR ?
  sub: Il n'existe pas d'outil idéal pour tout le monde. Voici notre avis honnête, y compris quand Yerd n'est pas la réponse.
  items:
    - title: Gratuit, open source, macOS et Linux - Yerd
      text: Des processus natifs pilotés par un seul démon de moins de 32 Mo, une application de bureau et une CLI complète, avec bases de données, e-mails et Insights inclus. Sous licence MIT, sans droits root au quotidien.
    - title: Windows - Herd, Flock ou EnvKit
      text: Yerd ne fonctionne pas encore sous Windows. Herd y est le plus abouti, Flock est open source et natif, et EnvKit est gratuit mais propriétaire.
    - title: Déploiement avec Forge ou Laravel Cloud - Herd
      text: Herd déploie, synchronise les fichiers .env et ouvre des sessions SSH depuis l'application. Aucun des autres ne s'intègre à l'hébergement de Laravel.
    - title: Services inhabituels ou isolation complète - Lerd
      text: Le catalogue de conteneurs de Lerd couvre OpenSearch, Solr, Kafka et LocalStack, au prix de l'exécution de Podman, et d'une VM sur macOS.

faq:
  head:
    eyebrow: QUESTIONS
    heading: LES ALTERNATIVES À HERD, EN RÉPONSES.
  items:
    - q: Quelle est la meilleure alternative à Laravel Herd pour Linux ?
      a: Herd n'a pas de version Linux. Yerd, Lerd et Flock fonctionnent tous sous Linux. Yerd et Flock tournent nativement, sans conteneurs ; Lerd utilise Podman sans droits root. Yerd est sous licence MIT, fournit des paquets pour Debian, Ubuntu, Arch et Fedora en x86-64 et arm64, et inclut une application de bureau et une CLI complète.
    - q: Existe-t-il une alternative gratuite à Herd Pro ?
      a: Oui. Yerd, Lerd, Flock et EnvKit sont tous gratuits. Yerd inclut MySQL, MariaDB, PostgreSQL, MongoDB, Redis, Meilisearch, le stockage S3, la capture des e-mails et Insights, sans offre payante.
    - q: Quelles alternatives à Herd sont open source ?
      a: Yerd et Lerd sont sous licence MIT, et Flock sous AGPL-3.0. Laravel Herd et EnvKit sont propriétaires.
    - q: Quelles alternatives se passent de Docker ?
      a: Yerd, Flock, EnvKit et Herd exécutent PHP et les services comme des processus natifs. Lerd utilise des conteneurs Podman sans droits root plutôt que Docker.

others:
  eyebrow: EN DÉTAIL
  heading: LIRE UN COMPARATIF COMPLET.

closing:
  lines:
    - PHP EN LOCAL,
    - SANS LA LOURDEUR.
  sub: Gratuit et sous licence MIT. macOS et Linux. Pas de compte, pas d'abonnement.
  actions:
    - theme: brand
      text: Commencer →
      link: /fr/guide/getting-started
    - theme: alt
      text: Voir sur GitHub
      link: https://github.com/forjedio/yerd
---
