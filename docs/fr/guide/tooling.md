# Outils {#tooling}

Yerd peut installer les **outils de développement** dont un projet
PHP/Laravel/WordPress typique a besoin - [Composer](https://getcomposer.org), [Bun](https://bun.sh), [pnpm](https://pnpm.io), l'**installateur Laravel**,
**WP-CLI**, **cloudflared** (le connecteur Cloudflare Tunnel utilisé pour le
[partage](./sharing)), les agents de tunnel **ngrok** et **zrok**, **Go**, et le
gestionnaire de bases de données **Adminer** - de la même manière qu'il installe les [versions de PHP](./php-versions) :
des binaires autonomes récupérés à la demande (l'installateur Laravel et WP-CLI
sont construits via Composer) et placés dans votre `PATH`. Pas de gestionnaire
de paquets système, pas d'installation globale, rien à désinstaller à la main.
Vous en avez déjà un installé ailleurs ? Yerd [le détecte](#external-tools) et,
pour la plupart des outils, l'utilise à la place.

Node.js a sa propre page avec des versions côte à côte, une version globale par
défaut et des préférences par site : voir [Node.js](./node).

| Outil | `id` | Fournit | Source |
|---|---|---|---|
| Composer | `composer` | `composer` | getcomposer.org (phar) |
| Bun | `bun` | `bun`, `bunx` | github.com/oven-sh/bun |
| pnpm | `pnpm` | `pnpm`, `pnpx` | github.com/pnpm/pnpm |
| Installateur Laravel | `laravel` | `laravel` | Composer (`laravel/installer`) |
| WP-CLI | `wp-cli` | `wp` | Composer (`wp-cli/wp-cli-bundle`) |
| cloudflared | `cloudflared` | `cloudflared` | github.com/cloudflare/cloudflared |
| ngrok | `ngrok` | `ngrok` | ngrok.com (archive de téléchargement officielle) |
| zrok | `zrok` | `zrok2` | github.com/openziti/zrok |
| rustup | `rustup` | `rustup`, `cargo`, `rustc` | static.rust-lang.org (`rustup-init` officiel, s'installe dans `~/.cargo`) |
| Go | `go` | `go`, `gofmt` | go.dev (archive officielle de la version) |
| CLI Laravel | `laravel-cli` | aucune (hors de votre `PATH`) | github.com/laravel/cli-releases |
| Adminer | `adminer` | aucune : une page web sur `adminer.test` (voir [Adminer](#adminer)) | github.com/vrana/adminer |

rustup fournit le `cargo` avec lequel les sites [Laravel Rust](./laravel-rust) sont construits.
Go est ce dont les sites [Laravel Go](./laravel-go) ont besoin, en version 1.27 ou plus récente. Le Go de Yerd passe en premier dans le `PATH` du processus `laravel-go`, devant tout autre Go que vous avez.

::: tip Pourquoi les fournir ?
Une machine neuve équipée de Yerd ne devrait pas avoir besoin en plus de
Homebrew, de `nvm` ou d'un Composer global simplement pour faire tourner une
application Laravel avec un front Vite. Yerd conserve ces outils dans son propre
répertoire de données, isolés du reste de votre système, et les supprime
proprement à la désinstallation.
:::

## Dans l'application de bureau {#in-the-desktop-app}

Ouvrez la page **Outils** depuis la barre latérale. Une barre d'outils surmonte les outils, regroupés en sections :

<ThemedImage light="/images/tooling-light.webp" dark="/images/tooling-dark.webp" alt="La page Outils sur l'onglet Installés : Composer (avec une mise à jour vers 2.9.1), l'installateur Laravel et WP-CLI sous PHP, cloudflared, ngrok et zrok sous Tunnels de partage, et Adminer (sur adminer.test) sous Outils généraux, avec un 1 sur l'élément Outils de la barre latérale" />

- Les onglets **Installés**, **Mises à jour**, **Disponibles** et **Tous**
  indiquent chacun combien d'outils ils contiennent, le nombre de **Mises à
  jour** étant en ambre. La page s'ouvre toujours sur **Installés**.
  **Filtrer les outils** restreint les tuiles par nom.
- Les outils sont répartis en cinq sections, dans cet ordre : **PHP**
  (Composer, l'installateur Laravel, la CLI Laravel, WP-CLI), **JavaScript**
  (pnpm, Bun), **Langages** (Rust, Go), **Tunnels de partage** (cloudflared,
  ngrok, zrok) et **Outils généraux** (Adminer). Une section sans rien à
  afficher dans l'onglet actuel est masquée.
- Une tuile installée affiche la version de l'outil et les commandes qu'il
  fournit. Quand Yerd sait qu'une version plus récente existe, la tuile prend
  une bordure ambre, la nouvelle version s'affiche en ambre à côté de
  l'actuelle et son bouton **Mettre à jour** l'installe. Sinon, **Mettre à
  jour** attend, désactivé, dans le menu **…** de la tuile, avec la raison en
  dessous (par exemple *À jour*). Le menu **…** contient aussi
  **Désinstaller**, qui retire l'outil après confirmation ; `cloudflared` ne
  peut pas être désinstallé tant qu'un tunnel est actif.
  `yerd install tool <id>` récupère toujours la dernière version.
- **Rust** correspond à rustup, qui se trouve dans `~/.cargo`. Sa tuile affiche
  la version de votre `rustc` par défaut. Quand la vérification des mises à jour
  trouve une version stable de Rust plus récente que votre `rustc` par défaut,
  la tuile passe en ambre et son bouton **Mettre à jour** exécute
  `rustup update stable --no-self-update` ; sinon, **Mettre à jour** attend,
  désactivé, dans le menu **…** comme pour tout autre outil. Ce menu n'a pas de
  **Désinstaller** : Yerd ne met jamais à jour rustup lui-même et ne le
  désinstalle jamais.
- La tuile d'**Adminer** affiche son domaine sous forme de lien qui l'ouvre dans
  votre navigateur, avec **Modifier** pour le changer (voir [Adminer](#adminer)).
- **Installer des outils** passe à l'onglet **Disponibles**, où chaque outil
  que vous n'avez pas installé dispose d'un bouton **Installer** qui récupère
  la dernière version.
- Un outil que vous avez installé vous-même affiche la mention **Externe**,
  l'emplacement où il a été trouvé dans votre `PATH` (avec un bouton pour
  l'afficher), et **Installer la copie de Yerd** - voir
  [Outils externes](#external-tools) ci-dessous.
- L'installateur Laravel et WP-CLI sont construits avec Composer : tant que le
  Composer de Yerd n'est pas installé, leur tuile indique *Nécessite Composer -
  installez-le d'abord* (ce qui installe Composer) et **Installer** reste
  désactivé.
- Pendant l'installation d'un outil, sa tuile affiche la progression et **Voir
  le journal** ; si l'installation échoue, la tuile affiche l'erreur avec **Voir
  le journal** et **Réessayer**. Fermer le journal n'arrête pas l'installation.

  <ThemedImage light="/images/tooling-install-log-light.webp" dark="/images/tooling-install-log-dark.webp" alt="La boîte de dialogue du journal Mise à jour de Composer, qui affiche en continu les étapes de téléchargement, de somme de contrôle et d'installation, avec Continue si vous fermez ceci" />

- Yerd vérifie toutes les 12 heures si vos outils installés ont de nouvelles
  versions. **Rechercher des mises à jour** vérifie immédiatement, et **Tout
  mettre à jour** (affiché quand une mise à jour est disponible) met à jour
  chacun de ces outils l'un après l'autre. S'il n'y a rien à mettre à jour,
  l'onglet **Mises à jour** l'indique, affiche la dernière vérification et
  propose le même bouton.
- L'élément **Outils** de la barre latérale indique combien d'outils installés
  ont une mise à jour en attente, et rien quand ils sont tous à jour.

- Chaque outil, sauf la CLI Laravel, est placé dans votre `PATH` à côté de PHP
  et entièrement géré par Yerd, pour ne pas entrer en conflit avec une
  installation système. La CLI Laravel n'a pas de shim dans le `PATH` : `laravel`
  dans votre terminal est l'installateur Laravel, pas cette CLI (voir
  [CLI Laravel](#laravel-cli)).

## Depuis la ligne de commande {#from-the-command-line}

```sh
yerd tools                      # list the tools and their install status
yerd install tool bun
yerd install tool composer
yerd install tool laravel       # build the Laravel installer (needs Composer)
yerd install tool wp-cli        # build WP-CLI (needs Composer)
yerd install tool go            # go + gofmt
yerd install tool laravel-cli   # the official Laravel CLI, for New site
yerd install tool adminer       # the Adminer database manager, on adminer.test
yerd uninstall tool bun         # remove a tool and its PATH commands
```

`yerd install tool <id>` est idempotent - relancez-le pour mettre à jour vers
la dernière version. Consultez la [référence CLI des outils](../reference/cli/tooling)
pour l'interface exacte des commandes.

::: tip Mettre à jour WP-CLI
Comme le `wp-cli` de Yerd est une installation Composer et non un phar, la
commande `wp cli update` de WP-CLI (sa sous-commande d'auto-mise à jour du phar)
ne s'applique pas et échouera - utilisez plutôt `yerd install tool wp-cli` (ou
**Mettre à jour** sur la page Outils), de la même façon que vous n'exécuteriez
pas `composer self-update` sur le Composer géré par Yerd.
:::

::: tip Mettre à jour Rust
Cliquez sur **Mettre à jour** sur la ligne rustup, ou exécutez
`yerd install tool rustup`, pour mettre à jour la chaîne d'outils Rust stable.
Si votre chaîne d'outils par défaut est épinglée ou en nightly, basculez-la
d'abord avec `rustup default stable` ; **Mettre à jour** apparaît dès que votre
chaîne par défaut suit stable et qu'une version stable plus récente existe.
:::

::: tip Mettre à jour ngrok
Mettez à jour ngrok avec **Mettre à jour** sur la page Outils ou
`yerd install tool ngrok`, pas avec `ngrok update` : l'auto-mise à jour de ngrok
réécrit le binaire géré par Yerd à son insu, et la page Outils continuerait
d'afficher l'ancienne version.
:::

::: tip Go
Yerd installe un seul Go, la dernière version stable, et ne définit ni `GOPATH`,
ni `GOMODCACHE`, ni `GOTOOLCHAIN`, ni `GOPROXY`. Les modules et les chaînes
d'outils téléchargées vont dans `~/go` comme d'habitude, et un projet dont le
`go.mod` demande un Go plus récent fait récupérer cette chaîne d'outils par `go`
lui-même. Mettez à jour le Go de Yerd avec **Mettre à jour** sur la page Outils
ou `yerd install tool go`, pas en remplaçant ses fichiers. Les commandes `go` et
`gofmt` de Yerd ignorent un `GOROOT` défini dans votre shell, pour qu'un ancien
`export GOROOT=...` provenant d'une autre installation de Go ne puisse pas les
faire pointer vers la mauvaise bibliothèque standard.
:::

## CLI Laravel {#laravel-cli}

La **CLI Laravel** (`laravel-cli`) est l'outil officiel en ligne de commande de
Laravel que [Nouveau site](./sites#create-a-new-site) exécute pour créer des
applications [Laravel Rust](./laravel-rust) et [Laravel Go](./laravel-go). Yerd
la télécharge à la première utilisation, ou quand vous l'installez ici, et la
vérifie avec le `digest` de la version GitHub et le `sha256.sum` de la version
avant de l'installer. Elle n'est pas placée dans votre `PATH` : `laravel` reste
donc l'[installateur Laravel](#from-the-command-line) (ou votre propre `laravel`
installé via Composer) ; sa ligne dans Outils n'affiche aucune commande et
indique *Hors de votre PATH*. Laravel Go nécessite la version 0.5.0 ou plus
récente : **Mettre à jour** sur sa ligne, **Mettre à jour la CLI Laravel** dans
Nouveau site, ou `yerd install tool laravel-cli` récupère la dernière version.
La désinstaller la supprime du dossier de données de Yerd ; la création suivante
la télécharge de nouveau.

## Adminer {#adminer}

[Adminer](https://www.adminer.org) est un gestionnaire de bases de données web.
Installez-le avec **Installer** sur sa carte dans Outils ou avec
`yerd install tool adminer` : Yerd télécharge la version en un seul fichier
depuis GitHub et la vérifie avec le condensé `sha256` de la release. Yerd la sert
ensuite lui-même sur **`adminer.test`**, avec votre
[version de PHP par défaut](./php-versions) (qui doit être installée), sans site,
dossier ni commande dans le `PATH` à gérer.

- **Ouvrir une base de données.** Dans [Services](./services#in-the-desktop-app),
  le menu de la ligne d'une base de données propose **Ouvrir dans Adminer**, ou
  exécutez `yerd adminer open mysql app` (ou `postgres`, `mariadb` ; omettez la
  base pour la vue d'ensemble du serveur). Yerd ouvre votre navigateur déjà
  connecté, avec le superutilisateur sans mot de passe du service. Le lien est à
  usage unique et valable 30 secondes.
- **Depuis cette machine uniquement.** `adminer.test` ne répond qu'aux requêtes
  en boucle locale : un appareil passant par l'[accès LAN](../reference/cli/lan)
  ou une URL [partagée](./sharing) reçoit un `403`. Visiter `adminer.test`
  directement affiche le formulaire de connexion normal d'Adminer, qui refuse
  comme d'habitude les mots de passe vides ; utilisez donc **Ouvrir dans
  Adminer** pour les services Yerd sans mot de passe.
- **Vos sites et proxys passent en premier.** Si un site ou un proxy utilise
  `adminer.test` (ou un joker qui le couvre), c'est lui qui s'ouvre, et la ligne
  d'Adminer dans Outils vous en avertit. Déplacez Adminer avec **Modifier** sur
  sa ligne ou `yerd adminer domain db.test` ; `yerd adminer domain` affiche le
  domaine actuel. Redéfinir `adminer.test` rétablit le domaine par défaut.
- **Mises à jour.** Yerd vérifie les nouvelles versions d'Adminer comme pour
  tout autre outil ; mettez-le à jour avec **Mettre à jour** ou
  `yerd install tool adminer`. Le désinstaller supprime Adminer et cesse de
  servir son domaine.

## Outils externes {#external-tools}

Vous n'êtes pas obligé de laisser Yerd gérer la plupart de ces outils. Si vous
avez déjà `composer`, `node`, `bun`, `pnpm`, l'installateur `laravel`, `ngrok`,
`zrok2` ou `go` disponible dans votre `PATH` - via Homebrew, `nvm`/`fnm`, un
`composer require` global, etc. - Yerd le **détecte** et le considère comme déjà
disponible :

- Sur la page **Outils**, l'outil affiche une pastille **Externe** et
  l'emplacement depuis lequel votre terminal l'exécute - c'est à vous de le
  gérer, pas à Yerd. Vous pouvez toujours appuyer sur **Installer la copie de
  Yerd**, qui passe devant la vôtre dans votre `PATH` et dont vous aurez besoin
  si vous voulez que Yerd construise l'installateur Laravel ou WP-CLI.
- L'[assistant de site Laravel](./sites#create-a-new-laravel-site) et la
  génération de sites acceptent un Composer / Node / Bun / pnpm / Laravel externe
  comme satisfaisant leurs prérequis, pour qu'on ne vous demande pas d'installer
  une deuxième copie. Le Composer et l'installateur Laravel installés en externe
  s'exécutent quand même avec la **version de PHP de Yerd que vous
  sélectionnez**, pour que les versions restent cohérentes.

Quelques points à connaître :

- **WP-CLI est l'exception : un `wp` externe ne compte pas.** Yerd exécute
  WP-CLI en lançant directement son propre build plutôt qu'en appelant `wp` dans
  votre `PATH` ; il a donc toujours besoin de sa propre copie et ne signale
  jamais comme *Externe* une copie que vous avez installée vous-même. Votre `wp`
  continue de fonctionner exactement comme avant ;
  l'[assistant de site WordPress](./sites#create-a-new-wordpress-site) proposera
  simplement d'installer le WP-CLI de Yerd comme prérequis.
- **Les outils gérés l'emportent.** Si un outil est à la fois installé par Yerd
  et présent dans votre `PATH`, celui géré par Yerd est prioritaire (son shim
  `{data}/bin` est plus tôt dans le `PATH`). Cela inclut `composer` : installer
  la copie de Yerd change donc le `composer` qu'utilisent vos autres projets.
- **Construire l'installateur Laravel ou WP-CLI *gérés* nécessite le Composer de
  Yerd.** Un Composer externe convient pour la *génération de sites*, mais il ne
  peut pas construire les outils gérés `laravel`/`wp-cli` de Yerd - leur bouton
  **Installer** reste donc désactivé jusqu'à ce que vous installiez le Composer
  de Yerd. Pour l'installateur Laravel, vous pouvez vous en passer entièrement
  et continuer à utiliser votre copie externe ; WP-CLI n'a pas cette
  alternative, comme indiqué ci-dessus.
- **Un Go externe ne compte qu'en version 1.27 ou plus récente.** Yerd exécute
  votre `go version` pour la lire. Un Go plus ancien n'apparaît pas comme
  *Externe* : sa carte indique « Go 1.26.1 installé dans …, nécessite 1.27 ou
  plus récent » et propose **Installer Go**, ou exécutez `yerd install tool go`.
  Le Go de Yerd passe devant le vôtre dans votre `PATH`, donc le `go` de votre
  terminal devient le nouveau ; le vôtre reste en place, à vous de le mettre à
  jour ou de le supprimer. Cela s'applique aussi quand votre
  `go env -w GOTOOLCHAIN` sélectionnerait une chaîne d'outils plus récente : Yerd
  juge le binaire `go` lui-même. `yerd tools` l'affiche comme
  `not installed (found 1.26.1, needs 1.27+)`.
- **zrok est détecté sous le nom `zrok2`.** Le binaire officiel de zrok v2 est
  `zrok2`, et c'est le nom que Yerd cherche. La formule `zrok` de Homebrew
  l'installe sous le nom `zrok`, qui n'est pas détecté comme Externe ;
  installez la copie de Yerd pour obtenir `zrok2`.

::: tip Fonctionnement de la détection
Comme le démon s'exécute avec un environnement minimal, Yerd lit le `PATH` de
votre shell de connexion pour trouver les outils visibles par votre terminal
(Homebrew, `fnm`, le dossier bin d'un Composer global, …). Il ne cherche
qu'**en dehors** de son propre `{data}/bin`, pour qu'un shim de Yerd ne soit
jamais pris pour une installation externe.
:::

## Fonctionnement {#how-it-works}

Le modèle reprend celui des [versions de PHP](./php-versions) et des
[services](./services) :

- **Binaires autonomes.** Chaque outil est un build relocalisable - Bun,
  cloudflared, ngrok et zrok sont des binaires uniques, pnpm est un binaire
  natif accompagné de son `dist/`, Go est l'arborescence officielle de la chaîne
  d'outils, Composer est un phar exécuté par le PHP géré par Yerd. Rien n'est
  compilé et rien ne touche aux chemins système.
- **Téléchargements vérifiés.** Chaque artefact est vérifié avant installation
  avec le `SHASUMS256.txt` de l'éditeur (Bun), le `digest` de la version GitHub
  (pnpm, cloudflared, zrok), le SHA256 indiqué dans l'archive de téléchargement
  officielle de ngrok (ngrok), le sha256 du flux de téléchargement de go.dev
  (Go) ou `composer.phar.sha256sum` (Composer). Une somme de contrôle manquante
  fait refuser l'installation.
- **Installés dans le répertoire de données de Yerd.** Les outils se trouvent
  dans `{data}/tools/<id>/` (par ex.
  `~/Library/Application Support/io.yerd.Yerd/tools` sur macOS), à côté de vos
  installations de PHP - une mise à jour de PHP ne les perturbe donc jamais.
- **Exposés dans le `PATH`.** Leurs commandes sont liées symboliquement dans
  `{data}/bin`, le même répertoire que les shims `php`/`php<ver>`. Ajoutez ce
  répertoire à votre `PATH` une fois (voir ci-dessous) et `composer`, `node`,
  `npm`, `bun`, … fonctionnent directement.
- **Compatibles avec le proxy.** Chaque commande passe par Yerd, qui renseigne
  le [proxy sortant](./corporate-networks) quand votre shell n'indique pas de
  proxy à lui ; cela inclut `ngrok`, `zrok2` et `go`. `cloudflared` est
  l'exception : Yerd le télécharge via le proxy, mais sa commande pointe
  directement vers le binaire et les tunnels s'exécutent sans réglages de proxy.
- **Sans privilèges root.** Tout s'exécute sous votre utilisateur, sans
  élévation.

## Ajouter le répertoire bin de Yerd à votre PATH {#put-yerd-s-bin-directory-on-your-path}

Les commandes des outils se trouvent dans le répertoire `{data}/bin` de Yerd.
Installer votre premier outil depuis la CLI **l'ajoute automatiquement à votre
shell** - il n'y a donc généralement rien à faire. Si vous avez installé via
l'application de bureau, ou si vous voulez gérer l'entrée vous-même, exécutez
une fois :

```sh
yerd path install     # adds {data}/bin to your shell startup file
```

Ouvrez ensuite un nouveau terminal (ou faites `source` sur votre fichier de
shell). Puis :

```sh
which composer        # → …/io.yerd.Yerd/bin/composer
node --version
npm --version
bun --version
```

`yerd path install` écrit un petit bloc protégé dans le fichier de démarrage de
votre shell (`.zshrc`, `config.fish`, ou pour Bash `.bashrc` plus le fichier de
connexion que Bash lit réellement : `.bash_profile`, sinon `.bash_login`, sinon
`.profile`, en ne créant `.bash_profile` que si aucun n'existe).
`yerd path uninstall` le supprime ; `yerd path print` affiche l'extrait sans
toucher à aucun fichier.

::: info Cohabiter avec Herd, Homebrew ou nvm
Le répertoire `bin` de Yerd est **ajouté en tête** du `PATH`, donc ses
`node`/`composer` sont prioritaires sur les autres copies de votre machine. Si
vous préférez que vos outils existants l'emportent, placez leurs répertoires plus tôt
dans votre fichier de shell. Rien de ce qu'installe Yerd ne masque jamais un
outil que vous ne lui avez pas demandé de gérer.
:::

## Composer a besoin de PHP {#composer-needs-php}

Composer est un phar, il s'exécute donc avec le PHP géré par Yerd - `composer`
se résout vers votre [version de PHP par défaut](./php-versions). Installez
d'abord au moins une version de PHP (`yerd install php 8.4`) ; sinon,
`composer` signale qu'aucun PHP n'est disponible. Node, Bun et pnpm sont
autonomes et n'ont pas cette dépendance.

Le shim `composer` utilise toujours la **version globale par défaut**, y compris
dans un site épinglé sur une autre version. Pour exécuter Composer avec la
version épinglée d'un site, utilisez `yerd exec composer …` - il exécute le même
phar avec le PHP de ce site. Voir
[CLI adaptée au site](./php-versions#site-aware-cli-yerd-exec-and-yerd-which).
Le shim lui-même n'est pas modifié.

::: tip ext-intl et compagnie
Les builds PHP de Yerd fournissent le jeu d'extensions **bulk**, qui inclut
`intl`, `sodium`, `mysqli` et d'autres - les paquets Composer qui en ont besoin
s'installent donc sans étape supplémentaire. Consultez
[Versions de PHP](./php-versions) pour la liste des extensions fournies.
:::

## Emplacement des fichiers {#where-things-live}

| Chemin | Contenu |
|---|---|
| `{data}/tools/composer/composer.phar` | Le phar de Composer. |
| `{data}/tools/bun/bun-<os>-<arch>/bun` | Le binaire de Bun. |
| `{data}/tools/pnpm/pnpm-<os>-<arch>/pnpm` | Le binaire de pnpm (`pnpx` à côté). |
| `{data}/tools/laravel/bin/laravel` | L'installateur Laravel (construit via Composer). |
| `{data}/tools/wp-cli/vendor/wp-cli/wp-cli/php/boot-fs.php` | WP-CLI (construit via Composer). |
| `{data}/tools/cloudflared/cloudflared` | Le binaire de cloudflared. |
| `{data}/tools/ngrok/ngrok` | Le binaire de ngrok. |
| `{data}/tools/zrok/zrok2` | Le binaire de zrok. |
| `{data}/tools/go/go/bin/{go,gofmt}` | La chaîne d'outils Go. |
| `{data}/tools/laravel-cli/laravel` | La CLI Laravel (pas de shim dans le `PATH`). |
| `{data}/tools/adminer/adminer.php` | La version d'Adminer. |
| `{data}/web-tools/adminer/` | Le petit script d'entrée et le plugin par lesquels Yerd sert Adminer, réécrits à chaque démarrage. |
| `{data}/bin/{composer,bun,bunx,pnpm,pnpx,laravel,wp,cloudflared,ngrok,zrok2,go,gofmt}` | Les shims du `PATH` (ceux de Node sont sur la page [Node.js](./node#where-things-live)). `cloudflared` pointe directement vers le binaire géré. |
| `{data}/bin/{mysql,mysqldump,mariadb,mariadb-dump,psql,pg_dump,pg_dumpall,pg_restore,createdb,valkey-cli}` | Commandes clientes des services, présentes tant que le moteur est installé. Voir [Services et bases de données](./services#client-commands-on-your-path). |

`{data}` est le répertoire de données de Yerd propre à chaque utilisateur
(`yerd status` et `yerd path print` affichent tous deux le chemin exact pour
votre plateforme).

## Voir aussi {#see-also}

- [Référence CLI des outils](../reference/cli/tooling) - chaque commande et option.
- [Node.js](./node) - versions de Node, valeurs par défaut et préférences par site.
- [Versions de PHP](./php-versions) - le modèle de versions que suivent ces outils.
- [Services et bases de données](./services) - la même approche d'installation à
  la demande pour les bases de données et les caches.
