# Guide de mise à niveau {#upgrade-guide}

Vous venez du Yerd original écrit en Go (`LumoSolutions/yerd`, « v1 ») ? Cette page présente ce qui a changé et comment transférer vos sites locaux vers la v2.

::: warning Il s'agit d'un remplacement, pas d'une mise à niveau sur place.
Yerd v2 (`forjedio/yerd`) est une réécriture complète en Rust. Des binaires différents, une organisation sur disque différente, un format de configuration incompatible et un ensemble de commandes repensé. Il n'existe pas de migration automatique. Vous désinstallez la v1 et installez la v2 de zéro.
:::

## Ce qui a changé {#what-changed}

| Domaine | v1 (Go) | v2 (Rust) |
|---|---|---|
| Privilèges | s'appuyait sur `sudo` pour la plupart des opérations | sans root ; élévation une seule fois, puis exécution sous votre compte |
| PHP | compilé depuis les sources | builds statiques précompilés et signés, téléchargés à la demande |
| Plateformes | - | macOS + Linux aujourd'hui (Windows sur la [feuille de route](./services)) |
| Configuration et organisation | format de la v1 | nouvelle configuration TOML et organisation incompatibles |
| Commandes | noms de la v1 | repensées ; ne supposez pas que les noms sont repris |

La v2 s'installe donc de façon légère et rapide (aucun compilateur nécessaire pour PHP), ne vous demande pas votre mot de passe chaque fois que vous touchez à un site et se comporte de la même manière sur tous les systèmes d'exploitation.

::: info Sans root par conception
`sudo` n'apparaît qu'à deux endroits : l'installation du paquet système (normal pour tout `.deb`/`.pkg.tar.zst`) et l'unique `sudo yerd elevate`. Ensuite, l'utilisation quotidienne ne touche jamais à root. Consultez [Élévation et privilèges](./elevation).
:::

## Ce qui n'est pas repris {#what-does-not-carry-over}

- **La configuration v1 n'est pas lue.** La v2 utilise sa propre configuration TOML ; consultez la [référence de configuration](../reference/configuration).
- **Les versions de PHP ne sont pas réutilisées.** Réinstallez les versions dont vous avez besoin (rapide, sans compilation).
- **Les sites ne sont pas migrés.** Parquez-les et liez-les de nouveau avec les commandes v2 ci-dessous.
- **Les noms de commandes peuvent différer.** Utilisez la [référence CLI](../reference/cli/) ou `yerd --help`.
- **L'autorité de certification locale est régénérée.** Vous approuvez la nouvelle une fois pendant la configuration.

## Migration, étape par étape {#migration-step-by-step}

### 1. Arrêter et supprimer l'installation v1 {#_1-stop-and-remove-the-v1-install}

Arrêtez tout ce que la v1 exécute pour qu'elle ne dispute pas à la v2 les ports 80/443, le résolveur DNS ou vos domaines `.test`. Arrêtez son démon ou son service, puis désinstallez le binaire Go et ses fichiers.

Si la v1 a modifié le résolveur DNS de votre système ou installé une autorité de certification dans votre magasin de confiance, annulez aussi ces changements (la désinstallation propre à la v1 est le bon outil). Un résolveur obsolète ou une autorité de certification encore approuvée est la cause la plus fréquente des symptômes « ça marche à moitié » après le changement.

::: tip Astuce
Après avoir supprimé la v1, redémarrez ou videz le cache DNS pour que le système oublie le résolveur de la v1 avant que la v2 n'installe le sien.
:::

### 2. Installer Yerd v2 {#_2-install-yerd-v2}

Suivez **[Premiers pas](./getting-started)** pour installer l'application et parcourir son accueil du premier lancement - il installe et démarre le démon pour vous. Vous pouvez aussi y installer une version de PHP et parquer un dossier de projets, ou attendre et le faire explicitement dans les étapes propres à la migration ci-dessous.

### 3. Lancer la configuration privilégiée ponctuelle {#_3-run-the-one-time-privileged-setup}

C'est la seule commande qui utilise root en usage normal. Elle approuve l'autorité de certification locale, dirige `*.test` vers le serveur DNS de Yerd et permet au démon d'utiliser les ports 80/443 :

```sh
sudo yerd elevate
```

Vous pouvez accorder les éléments séparément :

```sh
sudo yerd elevate trust       # trust the local CA in the system store
sudo yerd elevate resolver    # route *.test queries to Yerd's DNS responder
sudo yerd elevate ports       # allow the daemon to bind ports 80/443
```

Annulez n'importe lequel avec `sudo yerd unelevate` (éventuellement suivi de `trust`, `resolver` ou `ports`). Consultez [Élévation et privilèges](./elevation).

::: tip Ports sans élévation
Si vous passez `sudo yerd elevate ports`, le démon se rabat sur `8080`/`8443`. `yerd doctor` indique ce qui est en vigueur.
:::

### 4. Réinstaller les versions de PHP nécessaires {#_4-reinstall-the-php-versions-you-need}

Ces commandes téléchargent des builds statiques précompilés, c'est donc rapide :

```sh
yerd install php 8.5
yerd install php 8.3
```

Définissez une version globale par défaut (elle pilote le shim `php` du terminal et la version de repli par site) :

```sh
yerd use 8.5
```

Vérifiez ce qui est installé et quelles mises à jour sont disponibles :

```sh
yerd list php                 # installed versions + the global default
yerd list php --available     # versions installable from the distribution
yerd list php --check         # refresh "update available" status (polls now)
```

Consultez [Versions de PHP](./php-versions) pour les installations, les mises à jour et l'attribution d'une version par site.

### 5. Parquer et lier à nouveau vos sites {#_5-re-park-and-re-link-your-sites}

Pour qu'un répertoire dont chaque sous-dossier doit devenir un site `.test` soit servi, **parquez-le** :

```sh
yerd park ~/Sites
#   ~/Sites/blog  ->  http://blog.test
```

Pour un projet unique servi sous un nom de votre choix, **liez-le** :

```sh
yerd link my-app ~/code/my-app
#   ->  http://my-app.test
```

Vérifiez :

```sh
yerd sites                    # every parked or linked site
yerd list parked              # the registered parked directory roots
```

Plus tard, `yerd unlink <name>` supprime un site lié et `yerd unpark <path>` retire un répertoire parqué. Consultez [Sites](./sites).

### 6. Réactiver le HTTPS site par site {#_6-turn-https-back-on-per-site}

Le HTTPS n'est pas activé par défaut. Activez-le pour les sites qui en ont besoin :

```sh
yerd secure my-app
#   ->  https://my-app.test  (trusted, via the local CA)
```

Utilisez `yerd unsecure <name>` pour le désactiver. Comme l'autorité de certification a été approuvée à l'étape 3, les sites sécurisés obtiennent un cadenas vert sans avertissement du navigateur. Consultez [HTTPS et certificats](./https).

### 7. Fixer une version de PHP par site (facultatif) {#_7-pin-per-site-php-versions-optional}

La forme à deux arguments de `yerd use` cible un seul site :

```sh
yerd use my-app 8.3
```

### 8. Vérifier que tout fonctionne {#_8-confirm-everything-is-healthy}

```sh
yerd status                   # daemon, proxy, DNS, ports, CA, PHP health
yerd doctor                   # diagnose common problems
yerd doctor fix               # attempt safe, unprivileged repairs
```

`yerd doctor` est particulièrement utile juste après la migration : il signale un résolveur v1 restant, un conflit de ports ou une autorité de certification non approuvée, et vous indique quoi faire. Ajoutez `--json` pour une sortie lisible par une machine. Consultez [Diagnostic](./diagnostics).

## Correspondance des commandes {#command-map}

Les commandes que vous utiliserez le plus pendant la migration. Pour les autres, consultez `yerd --help` et la [référence CLI](../reference/cli/).

| Tâche | Commande v2 |
|---|---|
| Parquer un répertoire de projets | `yerd park <dir>` |
| Lier un projet comme site nommé | `yerd link <name> <dir>` |
| Supprimer un site lié | `yerd unlink <name>` |
| Retirer un répertoire parqué | `yerd unpark <dir>` |
| Lister les sites | `yerd sites` |
| Lister les racines parquées | `yerd list parked` |
| Installer une version de PHP | `yerd install php <version>` |
| Définir la version de PHP globale par défaut | `yerd use <version>` |
| Fixer la version de PHP d'un site | `yerd use <site> <version>` |
| Lister / mettre à jour PHP | `yerd list php` · `yerd update php [<version>]` |
| Activer / désactiver le HTTPS | `yerd secure <site>` · `yerd unsecure <site>` |
| Gérer les domaines d'un site | `yerd domain list\|add\|remove\|primary\|reset <site>` |
| Configuration privilégiée ponctuelle | `sudo yerd elevate [trust\|resolver\|ports]` |
| Annuler la configuration | `sudo yerd unelevate [...]` |
| Santé et réparation | `yerd status` · `yerd doctor` · `yerd doctor fix` |

La v2 permet à un site de répondre à plusieurs domaines, sous-domaines et jokers grâce à `yerd domain` (consultez la [référence des domaines](../reference/cli/domains)). Contrairement à certaines configurations, les sous-domaines sont explicites : un site ne répond qu'à son apex exact tant que vous n'en ajoutez pas d'autres.

::: details Filiation
Yerd v2 est une réécriture complète de notre propre paquet v1 ([`LumoSolutions/yerd`](https://github.com/LumoSolutions/yerd)). La v1 ne sert que de référence : aucune compatibilité de commandes ni de format de configuration. Le projet complet se trouve sur [github.com/forjedio/yerd](https://github.com/forjedio/yerd).
:::

## Et ensuite {#where-to-go-next}

- Nouveau dans ces concepts ? Consultez l'[introduction](./introduction) et les [fonctionnalités](./desktop-app).
- Installation de zéro : [Premiers pas](./getting-started).
- La liste complète des commandes : [référence CLI](../reference/cli/).
- Le nouveau format de configuration et l'organisation : [référence de configuration](../reference/configuration).
