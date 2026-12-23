---
description: Installez l'application de bureau Yerd et laissez-vous guider par le parcours d'accueil du premier lancement, d'une machine vierge jusqu'à votre premier site en ligne sur https://my-app.test.
---

# Premiers pas {#getting-started}

Ce guide vous mène d'une machine vierge à votre premier site en ligne sur
`https://my-app.test`, avec l'**application de bureau Yerd** - la manière
recommandée, centrée sur l'interface graphique, d'utiliser Yerd.

Yerd s'exécute entièrement **sous votre compte utilisateur**. `sudo` n'apparaît
qu'à deux endroits, et jamais de façon récurrente : l'installation du paquet
système (comme pour tout `.deb`/`.pkg.tar.zst`/`.rpm`) et une unique étape de
configuration privilégiée, facultative et **ponctuelle**, que l'application vous
fait suivre. L'utilisation quotidienne ne touche jamais à root.

::: info Plateformes prises en charge
Yerd fournit une seule application de bureau pour **macOS** (Apple Silicon) et
**Linux** (`.deb` Debian/Ubuntu pour x86-64 et arm64, `.pkg.tar.zst` Arch pour
x86-64 et `.rpm` Fedora pour x86-64 et arm64). Le démon, la CLI `yerd` et
l'assistant privilégié sont tous inclus - il n'y a rien d'autre à installer. PHP
lui-même n'est **pas** inclus : Yerd télécharge à la demande des builds PHP
statiques précompilés dès que vous choisissez une version, si bien que
l'installation reste légère et rapide.
:::

::: warning Mac Intel non pris en charge
Yerd prend en charge uniquement les Mac Apple Silicon (arm64). Il n'existe pas de
build macOS pour Intel (x86-64).
:::

::: tip Installation sur un serveur ?
Sur une machine que vous n'atteignez qu'en SSH, laissez de côté l'application de
bureau et utilisez l'[installation sans interface](./headless) : uniquement la
CLI, le démon et l'assistant, installés avec une seule commande `curl | sh`, le
démon démarrant au boot.
:::

## Installation {#install}

Sur macOS, installez Yerd avec [Homebrew](https://brew.sh) :

```sh
brew install --cask forjedio/tap/yerd
```

Homebrew installe la dernière version stable. Ensuite, Yerd se met à jour
lui-même depuis l'application, comme avec une installation par le `.dmg`.

Vous avez déjà installé Yerd depuis le `.dmg` ? Lancez plutôt
`brew install --cask --adopt forjedio/tap/yerd`, pour que Homebrew prenne en
charge l'application existante au lieu de s'arrêter parce que
`/Applications/Yerd.app` existe déjà.

Sans Homebrew, ou sur Linux, récupérez la dernière **version stable** depuis la
[page des versions](https://github.com/forjedio/yerd/releases) :

| Plateforme | Architecture | Téléchargement |
|---|---|---|
| macOS | Apple Silicon | `Yerd_MacOS_AppleSilicon_v<ver>.dmg` |
| Debian / Ubuntu | x86-64 | `Yerd_Linux_x86_64_v<ver>.deb` |
| Debian / Ubuntu | arm64 | `Yerd_Linux_Arm64_v<ver>.deb` |
| Arch | x86-64 | `Yerd_Linux_x86_64_v<ver>.pkg.tar.zst` |
| Fedora | x86-64 | `Yerd_Linux_x86_64_v<ver>.rpm` |
| Fedora | arm64 | `Yerd_Linux_Arm64_v<ver>.rpm` |

Installez-la ensuite. Sur macOS, ouvrez le `.dmg` et faites glisser Yerd dans
Applications. Sur Linux, installez le paquet avec votre gestionnaire de paquets
(remplacez `x86_64` par `Arm64` sur une machine arm64) :

::: code-group

```sh [Debian / Ubuntu]
sudo apt install ./Yerd_Linux_x86_64_v<ver>.deb
```

```sh [Arch]
sudo pacman -U ./Yerd_Linux_x86_64_v<ver>.pkg.tar.zst
```

```sh [Fedora]
sudo dnf install ./Yerd_Linux_x86_64_v<ver>.rpm
```

:::

::: tip Arch Linux
Supprimez d'abord tout `/usr/bin/yerd` restant de l'ancien projet v1 (Go) -
pacman refuse d'écraser un fichier qui ne lui appartient pas - et lancez
`pacman -Syu` avant l'installation pour que les bibliothèques WebKit/GTK de
l'interface incluse correspondent à votre système.

Si vous mettez à jour depuis Yerd v2.0.3 ou antérieur, la mise à jour intégrée
ne voit pas cette version : réinstallez donc une fois à la main avec la même
commande `sudo pacman -U ./Yerd_Linux_x86_64_v<ver>.pkg.tar.zst` depuis la
[page des versions](https://github.com/forjedio/yerd/releases). Vos réglages et
vos sites sont conservés, puisqu'il s'agit d'une mise à niveau de paquet normale,
et les mises à jour intégrées fonctionnent de nouveau à partir de cette version.
:::

<ThemedImage light="/images/dmg-install.png" dark="/images/dmg-install.png" alt="Fenêtre de l'installateur .dmg macOS : faites glisser Yerd dans le dossier Applications" />

La fenêtre de l'installateur `.dmg` macOS - faites glisser **Yerd** sur
**Applications** pour l'installer.

Sur macOS, l'installation se résume donc à une **seule commande**, ou à un
glisser-déposer avec le `.dmg` : installez Yerd et lancez-le. Sur Linux, le paquet place `yerd`
dans votre `PATH` automatiquement. Tout le reste ci-dessous se passe dans
l'application.

::: tip Vous préférez le terminal, ou compiler depuis les sources ?
Tout ce qui figure dans ce guide a un équivalent en CLI `yerd` - consultez la
[référence CLI](../reference/cli/). L'application inclut la CLI : ouvrez
**Réglages → CLI du terminal** et cliquez sur **Installer** sur macOS (le paquet
Linux la place automatiquement dans le `PATH`). Pour compiler et exécuter depuis
les sources, consultez [Building from Source](/developer/building).
:::

## Premier lancement : le parcours d'accueil {#first-launch-the-onboarding-journey}

La première fois que vous ouvrez Yerd sur une machine neuve, il vous accueille
avec un court **parcours d'accueil** guidé au lieu de vous déposer directement
sur le tableau de bord. Il vous fait suivre les quelques étapes ponctuelles qui
transforment une installation vierge en environnement `.test` fonctionnel :
démarrer le démon, installer une version de PHP, indiquer à Yerd où se trouvent
vos projets et accorder les privilèges système nécessaires au HTTPS et aux ports
80/443.

Le parcours s'ouvre dans la langue de votre système si Yerd la parle (anglais,
français, espagnol, néerlandais, allemand ou chinois simplifié), et le premier écran propose un sélecteur de langue si
vous préférez en utiliser une autre. Votre choix est enregistré dès que le démon
tourne, et la CLI `yerd` le suit également. Vous pourrez le modifier plus tard
dans **Réglages › Apparence › Langue** (voir
[`yerd language`](../reference/cli/language)).

Chaque étape, sauf l'installation du démon, propose **Passer pour l'instant**, et
vous pouvez revenir en arrière avec **Retour** à tout moment - rien de ce que
vous passez n'est perdu, cela reste simplement disponible sur sa page habituelle
dans l'application. En le suivant jusqu'au bout, vous passez de l'installation à
des sites servis en quelques minutes.

### Étape 1 - Installer le démon {#step-1-install-the-daemon}

<ThemedImage light="/images/welcome1-light.webp" dark="/images/welcome1-dark.webp" alt="Étape 1 du parcours d'accueil : installer et démarrer le démon Yerd" />

Le parcours commence par présenter **`yerdd`**, le petit service d'arrière-plan
qui fait tout le vrai travail - il supervise PHP-FPM, sert vos sites `.test` en
HTTP/HTTPS, répond aux requêtes DNS et exécute les bases de données.
L'application n'en est qu'un client et **ne s'exécute jamais en root**.

Cliquez sur **Installer et démarrer le démon**. Le bouton tourne jusqu'à ce que
le démon se connecte réellement, puis devient un badge vert **Actif** et
**Continuer** se déverrouille. C'est la seule étape obligatoire - toutes les
suivantes peuvent être passées.

Installer le démon ici définit aussi des réglages de connexion par défaut
raisonnables : **le démon et l'application démarrent tous deux à la
connexion**, l'**application démarrant réduite** dans la barre d'état. Modifiez
l'un de ces trois réglages plus tard dans **Réglages → Démarrage**.

::: tip Autorisation en arrière-plan sur macOS
Sur macOS, le démon s'enregistre comme élément de connexion **SMAppService** en
arrière-plan (il apparaît sous le nom « Yerd » dans Réglages Système →
Ouverture). Si macOS vous demande d'abord de l'autoriser, l'étape affiche un
bouton **Ouvrir les réglages Ouverture** pour vous y emmener ; une fois
l'autorisation donnée, la connexion se fait automatiquement.
:::

### Étape 2 - Installer une version de PHP {#step-2-install-a-php-version}

<ThemedImage light="/images/welcome2-light.webp" dark="/images/welcome2-dark.webp" alt="Étape 2 du parcours d'accueil : installer une version de PHP" />

Choisissez une version de PHP à installer - la **plus récente** est
présélectionnée, et la **première version que vous installez devient
automatiquement celle par défaut**. Yerd télécharge un build précompilé et
autonome (cela peut prendre une minute ou deux, sans barre de progression).
Ajoutez ou changez de version à tout moment plus tard sur la
[page PHP](./php-versions).

Pas encore prêt ? Cliquez sur **Passer pour l'instant** et installez-en une plus
tard.

### Étape 3 - Parquer un dossier de projets {#step-3-park-a-projects-folder}

<ThemedImage light="/images/welcome3-light.webp" dark="/images/welcome3-dark.webp" alt="Étape 3 du parcours d'accueil : parquer un dossier de projets" />

Indiquez à Yerd un dossier de projets et chaque sous-dossier est servi
automatiquement sur `<name>.test`. Cliquez sur **Choisir un dossier…**,
sélectionnez votre `~/Sites` (ou l'emplacement de vos projets), et c'est fait.
C'est le moyen le plus rapide d'obtenir de nombreux sites d'un coup ; vous
pouvez aussi lier des projets individuels plus tard. Consultez [Sites](./sites)
pour la différence entre parquer et lier.

Facultatif - parquez un dossier quand vous serez prêt.

### Étape 4 - Confiance et accès système {#step-4-trust-amp-system-access}

<ThemedImage light="/images/welcome4-light.webp" dark="/images/welcome4-dark.webp" alt="Étape 4 du parcours d'accueil : approuver l'autorité de certification locale, installer le résolveur .test et utiliser les ports privilégiés" />

Pour le HTTPS sur `.test` et le service sur les ports standard 80/443, Yerd a
besoin de trois privilèges au niveau du système :

- **Approuver l'autorité de certification locale** pour que les navigateurs
  acceptent vos certificats HTTPS `.test` sans avertissement.
- **Installer le résolveur `.test`** pour que les noms `*.test` soient résolus
  vers Yerd.
- **Utiliser les ports privilégiés 80/443** (sinon Yerd se rabat sur
  `8080`/`8443`).

Utilisez **Tout corriger** pour les accorder en une fois - le système vous
demandera votre mot de passe. Cette étape est facultative ; vous pourrez la
faire plus tard depuis la [page Diagnostic](./diagnostics), et Yerd fonctionne
sur des ports élevés en attendant. Pour savoir exactement ce qui s'exécute et
pourquoi c'est sûr, consultez [Élévation et privilèges](./elevation).

::: tip Revenir en arrière plus tard
Tout ce que vous accordez ici est réversible depuis Diagnostic (ou avec
`sudo yerd unelevate`). Consultez [Élévation et privilèges](./elevation) pour
les détails.
:::

### Étape 5 - Tout est prêt {#step-5-you-re-all-set}

<ThemedImage light="/images/welcome5-light.webp" dark="/images/welcome5-dark.webp" alt="Étape 5 du parcours d'accueil : configuration terminée" />

C'est tout. Cliquez sur **Commencer** : Yerd marque la configuration comme
terminée et vous dépose sur le tableau de bord **Aperçu**.

<ThemedImage light="/images/overview-light.webp" dark="/images/overview-dark.webp" alt="L'application de bureau Yerd, ouverte sur le tableau de bord Aperçu" />

Le parcours ne s'affichera plus sur cette machine - la prochaine fois,
l'application s'ouvrira directement sur le tableau de bord, ou sur l'écran
**Démarrer Yerd** si le démon est arrêté. Si vous souhaitez le revoir un jour,
lancez [`yerd uninstall`](../reference/cli/uninstall) pour revenir à un état
vierge, puis rouvrez l'application. Consultez le guide
[Fonctionnalités](./desktop-app) pour la visite complète de chaque page.

## Servir, sécuriser et vérifier votre premier site {#serve-secure-and-check-on-your-first-site}

Tout ce que vous avez passé dans le parcours se trouve sur sa page habituelle
dans l'application :

- **PHP** - installez ou changez de version, définissez une version globale par
  défaut, ou fixez-en une pour un site.
- **Sites** - parquez un dossier, liez un projet individuel et activez le HTTPS
  site par site.
- **Diagnostic** - accordez ou révoquez les privilèges autorité de
  certification/résolveur/ports, et consultez une vérification de santé avec
  des corrections en un clic.

Ouvrez `https://my-app.test` une fois le projet parqué ou lié, et sécurisé - c'est
tout.

## Désinstallation {#uninstall}

Pour supprimer complètement Yerd, lancez la commande `uninstall` seule (sans
sous-commande) depuis un terminal. Elle demande une confirmation, puis supprime
le démon, l'entrée du PATH, toute la configuration, les données et les
téléchargements, ainsi que les binaires :

```sh
sudo yerd uninstall      # recommended - also reverts the one-time elevate changes
yerd uninstall           # without root - removes everything except the elevate changes
```

Lancez-la avec **`sudo`** pour qu'elle annule aussi les modifications système
d'`elevate` (l'autorité de certification dans votre magasin de confiance, le
résolveur `*.test` et la redirection de ports macOS). Celles-ci nécessitent root
pour être annulées, et elles **ne peuvent plus** l'être une fois les binaires
supprimés - sans `sudo`, yerd vous avertit donc et affiche les commandes exactes
à exécuter manuellement pour les nettoyer plus tard. Ajoutez `--yes` pour passer
la confirmation dans des scripts. Une installation `.deb` se supprime de la
manière habituelle (`sudo apt purge yerd`) ; l'application macOS se glisse dans
la Corbeille. Si vous avez installé Yerd avec Homebrew, lancez plutôt
`brew uninstall --cask yerd` après `sudo yerd uninstall` ; ajoutez `--zap` pour
supprimer aussi les caches et préférences de l'application, sa tâche du démon en
arrière-plan et son dossier de données. `--zap` ne peut pas annuler les
modifications système : lancez donc d'abord `sudo yerd uninstall`. Tous les détails se trouvent dans la
[référence de désinstallation](../reference/cli/uninstall).

## Et ensuite {#where-to-next}

- [Fonctionnalités](./desktop-app) - une visite de chaque page de l'application.
- [Sites](./sites) - le parcage, la liaison et les réglages par site en détail.
- [Versions de PHP](./php-versions) - pools, valeurs ini par défaut et mises à jour.
- [HTTPS et certificats](./https) et [DNS et domaines .test](./dns).
- [Élévation et privilèges](./elevation) - exactement ce qu'accorde la
  configuration ponctuelle.
- [Installation sans interface](./headless) - exécuter Yerd sur un serveur sans
  l'application.
- [Référence CLI](../reference/cli/) et
  [référence de configuration](../reference/configuration) pour l'ensemble des
  possibilités.
