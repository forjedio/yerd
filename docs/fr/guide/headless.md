---
description: Installez Yerd sans l'application de bureau - uniquement la CLI et le démon - sur un serveur Linux ou macOS, et gardez le démon actif au démarrage sans qu'aucun utilisateur soit connecté.
---

# Installation sans interface (serveurs) {#headless-install-servers}

L'[application de bureau](./getting-started) est la manière recommandée
d'utiliser Yerd sur votre propre machine. Sur un **serveur** - une VM Linux, une
machine en baie, un Mac mini que vous n'atteignez qu'en SSH - vous ne voulez ni
interface graphique, ni ses dépendances WebKit/GTK, ni session de connexion.
L'**installation sans interface** vous fournit uniquement les éléments qui font
le travail :

| Binaire | Rôle |
|---|---|
| `yerdd` | Le [démon](./daemon) : proxy, DNS, pools PHP-FPM, services. |
| `yerd` | La [CLI](../reference/cli/) - tout ce que fait l'application, depuis un terminal. |
| `yerd-helper` | L'assistant ponctuel audité pour les quelques [étapes privilégiées](./elevation). |
| `yerd-forward` | macOS uniquement : le redirecteur de ports derrière `sudo yerd elevate ports`. |

Il fonctionne comme une installation de bureau : **sans root**. Le démon
s'exécute sous votre compte ; `sudo` n'apparaît que pour des étapes de
configuration ponctuelles.

::: info Plateformes prises en charge
Linux **x86-64** et **arm64** avec **glibc 2.34 ou plus récent** et `systemd`
(par exemple Ubuntu 22.04, Debian 12, RHEL/Rocky 9, Fedora, Arch ou plus
récent), et macOS sur **Apple Silicon**. Les distributions musl comme Alpine,
les glibc plus anciennes (Debian 11, Ubuntu 20.04), les Mac Intel et Windows ne
sont pas pris en charge. Le script d'installation vérifie la version de glibc
avant de télécharger quoi que ce soit.
:::

## Installation {#install}

Lancez le script d'installation avec **votre utilisateur habituel** (pas root) :

```sh
curl -fsSL https://yerd.app/install.sh | sh
```

Il :

1. Détecte votre système d'exploitation et votre architecture.
2. Télécharge l'archive sans interface correspondante pour la dernière version
   **stable**.
3. Vérifie le téléchargement avec le `SHA256SUMS` de la version.
4. Installe les binaires dans `~/.yerd/bin`.
5. Si vous avez relancé le script pour mettre à jour et que le démon de cette
   installation tourne, le redémarre sur la nouvelle version : via son unité
   systemd `yerd` sur Linux, sur place sur macOS. Un démon que vous avez lancé
   à la main sur Linux reste actif ; redémarrez-le vous-même.
6. Exécute `yerd path install` pour que `yerd` (et les shims `php`/`composer`)
   soient dans votre `PATH`. Ouvrez un nouveau shell, ou faites un `source` de
   votre profil shell, pour en bénéficier.

Il refuse de s'exécuter en root, refuse sur Linux sans glibc 2.34+, et refuse si
l'application de bureau est déjà installée
(voir [Cohabitation avec l'application de bureau](#coexisting-with-the-desktop-app)).

### Options {#options}

Définissez ces variables d'environnement du côté `sh` du pipe :

| Variable | Effet |
|---|---|
| `YERD_VERSION=<tag>` | Installe une version précise (par exemple `v2.2.0`, ou une release candidate comme `v2.2.0-rc.1` ; le `v` initial est facultatif) au lieu de la dernière version stable. Les téléchargements proviennent de `files.yerd.app`. |
| `YERD_INSTALL_DIR=<dir>` | Installe ailleurs que dans `~/.yerd/bin`. Choisissez un répertoire qui vous appartient, pour que la mise à jour automatique n'ait jamais besoin de root. Le chemin ne peut pas contenir d'espaces, de `%`, de `$`, de guillemets ni de barres obliques inverses (systemd les réécrirait dans la ligne de commande du service) : le script le refuse alors. |
| `YERD_NO_MODIFY_PATH=1` | Ne modifie pas votre profil shell ; ajoutez vous-même le répertoire d'installation au `PATH`. |

```sh
curl -fsSL https://yerd.app/install.sh | YERD_VERSION=v2.2.0 sh
```

::: tip Pas encore de build stable sans interface ?
Sans `YERD_VERSION`, le script ne regarde que la dernière version **stable** et
ne se rabat jamais sur une release candidate. Si cette version n'a pas d'archive
sans interface pour votre plateforme, il s'arrête et vous indique de définir
`YERD_VERSION`.
:::

### Installation manuelle {#installing-by-hand}

Chaque version de la [page des versions](https://github.com/forjedio/yerd/releases)
fournit une archive par plateforme :

| Plateforme | Archive |
|---|---|
| Linux (x86-64) | `Yerd_Linux_x86_64_v<ver>.headless.tar.gz` |
| Linux (arm64) | `Yerd_Linux_Arm64_v<ver>.headless.tar.gz` |
| macOS (Apple Silicon) | `Yerd_MacOS_AppleSilicon_v<ver>.headless.tar.gz` |

Chacune se décompresse en un répertoire `yerd/` contenant les binaires et un
petit fichier `yerd-install-receipt`. Vérifiez-la avec `SHA256SUMS` (et, si vous
avez [minisign](https://jedisct1.github.io/minisign/), avec son `.minisig`),
puis copiez **tout** le contenu du répertoire, reçu compris, dans un répertoire
qui vous appartient :

```sh
tar -xzf Yerd_Linux_x86_64_v<ver>.headless.tar.gz
mkdir -p ~/.yerd/bin
cp yerd/* ~/.yerd/bin/
~/.yerd/bin/yerd path install
```

::: warning Conservez le reçu
`yerd-install-receipt` est ce qui permet à Yerd de savoir qu'il s'agit d'une
installation sans interface. La mise à jour automatique l'utilise pour
récupérer l'archive sans interface plutôt que le paquet de l'application de
bureau, et `yerd daemon install` refuse de s'exécuter sans lui. Gardez-le à côté
des binaires. Sans lui, Yerd suppose une installation de bureau, et
`yerd update` refuse de mettre à jour plutôt que d'installer le paquet de bureau
par-dessus vos binaires sans interface. Réinstallez avec le script pour le
restaurer.
:::

## Exécuter le démon comme service {#run-the-daemon-as-a-service}

La CLI ne démarre pas le démon d'elle-même. Enregistrez-le une fois comme
service et il démarre immédiatement **et à chaque démarrage de la machine**,
que quelqu'un se connecte ou non.

### Linux {#linux}

```sh
yerd daemon install
```

Sous votre compte (jamais avec `sudo`), cette commande :

- écrit l'unité utilisateur systemd `~/.config/systemd/user/yerd.service`,
- exécute `systemctl --user enable --now yerd`,
- active le **lingering** pour votre compte (`loginctl enable-linger`), afin que
  vos services utilisateur démarrent au boot et continuent de tourner après
  votre déconnexion.

Si un `yerdd` que vous avez lancé à la main tourne déjà, il est d'abord arrêté.

Certaines distributions ne permettent qu'à un administrateur d'activer le
lingering. Dans ce cas, la commande vous le signale ; exécutez la ligne
qu'elle affiche :

```sh
sudo loginctl enable-linger "$USER"
```

Gérez-le comme n'importe quel service utilisateur :

```sh
systemctl --user status yerd
journalctl --user -u yerd -f
```

### macOS {#macos}

```sh
sudo ~/.yerd/bin/yerd daemon install
```

Un LaunchAgent de session (celui qu'utilise l'application de bureau) ne
s'exécute pas tant que personne ne s'est connecté sur le Mac. Une installation
sans interface enregistre donc plutôt un **LaunchDaemon** : un
`/Library/LaunchDaemons/dev.yerd.daemon.plist` appartenant à root, écrit par le
`yerd-helper` audité, avec `UserName` défini sur **vous**. launchd le démarre au
boot, mais `yerdd` s'exécute toujours sous votre compte, jamais en root. Le
`sudo` ne sert qu'à écrire ce plist, selon le même modèle que
`sudo yerd elevate ports`.

Si un `yerdd` que vous avez lancé à la main tourne encore, la commande refuse.
Exécutez d'abord `yerd daemon stop` (sous votre compte, sans `sudo`).

::: tip Pourquoi le chemin absolu ?
`sudo` remplace le `PATH` par un `secure_path` fixe qui n'inclut pas
`~/.yerd/bin`, si bien que `sudo yerd …` ne trouve pas le binaire. Utilisez le
chemin complet pour chaque commande `sudo` de cette page.
:::

::: warning FileVault bloque le démarrage sans surveillance
Avec FileVault activé (la valeur par défaut sur les Mac récents), un Mac Apple
Silicon attend que le disque soit déverrouillé après un redémarrage, et le démon
ne peut pas démarrer avant. Sur macOS 26 ou plus récent avec la Connexion à
distance activée, vous pouvez le déverrouiller à distance en vous connectant en
SSH. Sur les macOS plus anciens, rien ne s'exécute, pas même SSH, tant que
quelqu'un ne l'a pas déverrouillé devant le Mac. Dans tous les cas, quelqu'un
doit le déverrouiller : pour un serveur réellement sans surveillance,
désactivez FileVault. Pour le garder, redémarrez avec
`sudo fdesetup authrestart`, qui déverrouille le disque une fois pour le
prochain démarrage.
:::

::: warning Gardez les sites hors des dossiers protégés
Les contrôles de confidentialité de macOS (TCC) protègent `~/Documents`,
`~/Desktop` et `~/Downloads`. Un démon en arrière-plan ne peut pas afficher la
demande « autoriser l'accès », si bien que les sites situés dans ces dossiers
échouent avec des erreurs de permission. Placez vos projets ailleurs (par
exemple `~/Sites`), ou accordez à `yerdd` l'**accès complet au disque** dans
Réglages Système → Confidentialité et sécurité.
:::

### Démarrer et arrêter {#start-and-stop}

```sh
yerd daemon stop                     # stop it (it stays down until started)
yerd daemon start                    # Linux
sudo ~/.yerd/bin/yerd daemon start   # macOS: starting a LaunchDaemon needs root
yerd restart daemon                  # restart in place, no sudo on either OS
```

`yerd daemon stop` s'exécute toujours sous votre compte, sans `sudo`. Le service
redémarre quand même au prochain boot. Sur macOS, `sudo … daemon start` ne
démarre qu'une tâche enregistrée pour cette installation et votre compte ; la
tâche d'une autre installation n'est pas touchée.

## Configurer PHP et les sites {#set-up-php-and-sites}

À partir d'ici, tout passe par la CLI habituelle. Un premier lancement minimal :

```sh
yerd install php 8.5
yerd use 8.5
yerd park ~/Sites
yerd status
```

Consultez la [référence CLI](../reference/cli/) pour le reste.

## Élévation via SSH {#elevation-over-ssh}

`sudo yerd elevate` fonctionne via SSH, avec le chemin absolu :

```sh
sudo ~/.yerd/bin/yerd elevate            # trust, resolver, ports
sudo ~/.yerd/bin/yerd elevate ports      # just 80/443
```

Le rôle de chaque étape est décrit dans [Élévation et privilèges](./elevation).
Quelques points sont propres aux serveurs :

- **Ports sur Linux.** `elevate ports` accorde à `~/.yerd/bin/yerdd` la
  capability `cap_net_bind_service`. Les capabilities de fichier sont effacées
  chaque fois que le binaire est remplacé : **après chaque mise à jour
  automatique**, le démon revient donc à `8080`/`8443` jusqu'à ce que vous
  relanciez `sudo ~/.yerd/bin/yerd elevate ports` puis `yerd restart daemon`
  (la capability s'applique au prochain démarrage de `yerdd`). Si le démon
  avait la capability avant la mise à jour, l'outil de mise à jour vous le
  rappelle.
- **Répertoires personnels `nosuid`.** Si `/home` est monté en `nosuid`, le
  noyau y ignore les capabilities de fichier et le démon reste sur
  `8080`/`8443`. Accommodez-vous des ports élevés, ou installez dans un
  répertoire situé sur un système de fichiers sans `nosuid` grâce à
  `YERD_INSTALL_DIR`.
- **L'approbation de l'autorité de certification sur macOS exige une session
  locale.** Depuis macOS 11, approuver un certificat affiche une boîte de
  dialogue de confirmation, et une session SSH n'a pas d'écran pour
  l'afficher. `elevate trust` ne peut donc pas aboutir dans ce cas. Cela ne
  concerne que les requêtes HTTPS faites *sur le serveur lui-même*. Approuvez
  l'autorité une fois depuis une session locale ou de Partage d'écran, ou
  passez cette étape.

### Accéder aux sites depuis d'autres machines {#reaching-sites-from-other-machines}

Un serveur sans interface est généralement consulté depuis une autre machine.
Utilisez le [partage LAN](../reference/cli/lan) pour exposer les sites `.test`
sur votre réseau, et `yerd remote-setup` pour que chaque appareil client
approuve l'autorité de certification de Yerd et résolve `.test`. C'est ainsi que
les clients obtiennent le HTTPS sans avertissement du navigateur, quoi que le
serveur lui-même approuve.

## Mise à jour {#updating}

```sh
yerd update          # check
yerd update --yes    # download, verify, install, restart
```

Une installation sans interface se met à jour **sur place**. Le démon télécharge
l'archive sans interface pour votre plateforme et vérifie son SHA-256 et sa
signature minisign. La CLI vérifie à nouveau la signature, remplace chaque
binaire de manière atomique dans votre répertoire d'installation (en gardant une
sauvegarde et en revenant en arrière si une étape échoue), puis redémarre le
démon. Si une version plus récente ajoute un fichier à l'archive, il est
installé avec les autres. Votre répertoire d'installation vous appartient : nul
besoin de `sudo`. Les canaux (`--edge`/`--stable`) fonctionnent comme décrit
dans [Mise à jour automatique](../reference/cli/update).

Sur Linux, si vous utilisez les ports 80/443, exécutez ensuite
`sudo ~/.yerd/bin/yerd elevate ports` puis `yerd restart daemon`
([pourquoi](#elevation-over-ssh)).

## Cohabitation avec l'application de bureau {#coexisting-with-the-desktop-app}

Utilisez **soit** une installation sans interface, **soit** l'application de
bureau sur une même machine, pas les deux. Elles partagent le même démon, le
même socket et la même configuration ; Yerd refuse donc de les mélanger plutôt
que de deviner :

- `install.sh` refuse lorsque `Yerd.app` se trouve dans `/Applications` ou
  `~/Applications` (macOS), ou que `/usr/bin/yerdd` existe (Linux).
- `yerd daemon install` refuse lorsque l'application de bureau ou
  l'enregistrement de son démon est présent.
- `yerd update` refuse si la CLI que vous avez lancée et le démon appartiennent
  à des installations différentes, et vous indique quel `yerd` utiliser.

Pour changer, [désinstallez](#uninstall) l'une avant d'installer l'autre.

## Désinstallation {#uninstall}

```sh
sudo ~/.yerd/bin/yerd uninstall
```

Comme pour une désinstallation de bureau, cette commande arrête le démon et
supprime votre configuration, vos données et les binaires de `~/.yerd/bin`, reçu
compris. Sur Linux, elle supprime aussi l'unité utilisateur systemd `yerd`.
L'exécuter avec `sudo` annule également toutes les modifications d'`elevate` et,
sur macOS, supprime le LaunchDaemon `dev.yerd.daemon`.

Sur Linux, vous pouvez exécuter `yerd uninstall` sans `sudo`. La commande
supprime tout ce qu'elle peut et affiche les commandes permettant d'annuler
vous-même les modifications d'`elevate`. Sur macOS, une fois que
`yerd daemon install` a enregistré le LaunchDaemon, la désinstallation **exige**
`sudo`. Sans lui, la commande refuse avant de modifier quoi que ce soit, car
launchd continuerait de redémarrer le démon pendant la suppression de ses
fichiers.

Sur Linux, le lingering reste activé, car d'autres services utilisateur peuvent
en dépendre. Désactivez-le vous-même si rien d'autre n'en a besoin :

```sh
sudo loginctl disable-linger "$USER"
```

Consultez la [référence de désinstallation](../reference/cli/uninstall) pour la
liste complète.
