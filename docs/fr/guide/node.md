# Node.js {#node-js}

Yerd installe [Node.js](https://nodejs.org) (avec `npm` et `npx`) sous forme de
versions autonomes dans son propre répertoire de données, côte à côte, pour que
différents projets puissent utiliser différentes versions sans `nvm`, Homebrew
ni installation système. Une version est la **version globale par défaut** ; un
projet peut en demander une autre avec un fichier `.nvmrc` ou `.node-version`,
ou une préférence enregistrée par site.

## Dans l'application de bureau {#in-the-desktop-app}

Ouvrez la page **Node** depuis la barre latérale (sous **Environnement**) :

<ThemedImage light="/images/node-versions-light.png" dark="/images/node-versions-dark.png" alt="La page Node : Node 24.11.1 (la version par défaut, LTS Krypton, utilisée par 7 sites) et Node 22.21.0 (LTS Jod, 2 sites), la carte Comment un site choisit son Node, et Sites hors de la version par défaut listant api.test et crm.test sur Node 22 et legacy-app.test avec Node 18 manquant" />

- **Actualiser** et **Installer** se trouvent dans la barre d'outils de la page.
  Un bandeau rappelle que `node`, `npm` et `npx` seuls utilisent toujours la
  version globale par défaut.
- **Versions installées** liste chaque version avec des pastilles : une étoile
  sur la version globale par défaut, son nom de code LTS, et **Current** ou
  **EOL** une fois l'index des versions chargé pendant la session (par
  **Installer** ou **Actualiser**). **Utilisée par** compte les sites qui se
  résolvent vers cette version, et **Mettre à jour** signale un correctif plus
  récent en attente pour cette majeure. Le menu `⋯` de chaque ligne propose
  **Mettre à jour vers …**, **Définir par défaut** et **Désinstaller…**. Le démon
  vérifie les nouveaux correctifs toutes les 12 heures en même temps que la
  vérification des mises à jour de PHP (uniquement quand une version de Node est
  installée ; simple notification, rien n'est téléchargé hormis l'index des
  versions). Les mises à jour en attente apparaissent sous forme de compteur sur
  l'entrée **Node** de la barre latérale, d'un point rouge sur l'icône de la
  barre d'état et d'une entrée **Mettre à jour Node** dans son menu, qui ouvre
  cette page. **Actualiser** vérifie immédiatement.
- **Comment un site choisit son Node** montre l'ordre de résolution (`.nvmrc`,
  `.node-version`, la préférence enregistrée, puis la version globale par
  défaut), et **Sites hors de la version par défaut** liste chaque site dont le
  Node diffère de la version par défaut, avec son origine. Les sites dont le
  fichier ou la préférence désigne une version non installée sont listés avec
  une pastille rouge.
- **Installer** ouvre une boîte de dialogue avec une liste déroulante des
  branches que vous n'avez pas encore, de la plus récente à la plus ancienne,
  chacune avec son dernier correctif, son nom de code LTS et un badge **EOL**
  pour les majeures en fin de vie ; la LTS prise en charge la plus récente est
  présélectionnée. Les majeures en fin de vie sont masquées sauf si vous activez
  **Afficher les versions en fin de vie**. Un interrupteur dans la boîte de
  dialogue permet de saisir une version exacte à la place. Les majeures
  inférieures à 9 ne sont pas proposées. Si le calendrier des versions ne peut
  pas être récupéré, la liste se charge quand même, sans badges EOL.

<ThemedImage light="/images/node-install-light.png" dark="/images/node-install-dark.png" alt="La boîte de dialogue Installer une version de Node, avec les interrupteurs de version exacte et de fin de vie, et Node 26 (LTS Lithium) présélectionné" />

- Les installations s'exécutent en arrière-plan avec un journal en direct ;
  **Masquer** le ferme pendant que l'installation continue, et l'indicateur
  d'opérations continue de la suivre. Les autres actions sur les versions sont
  désactivées jusqu'à la fin de l'installation. La première installation devient
  la version globale par défaut.
- **Mettre à jour** installe le dernier correctif de cette majeure et remplace
  l'ancien : la version globale par défaut et les préférences de site
  enregistrées qui désignaient l'ancienne version passent au nouveau correctif,
  puis l'ancien correctif est désinstallé. Un `.nvmrc` ou `.node-version` de
  projet qui épingle l'ancienne version exacte affiche l'indication
  d'installation habituelle. Au premier démarrage après une mise à niveau, Yerd
  ne conserve que le correctif installé le plus récent de chaque majeure et
  supprime tous les correctifs plus anciens installés côte à côte (pas seulement
  ceux laissés par des mises à jour précédentes) ; les préférences enregistrées
  qui désignaient un correctif supprimé passent à celui conservé.
- **Désinstaller** supprime une seule version. Tant que d'autres versions sont
  installées, une version ne peut pas être supprimée si la version globale par
  défaut ne se résoudrait alors plus vers rien (par exemple une valeur par défaut
  exacte qui la désigne) - définissez d'abord une autre version par défaut.
  Supprimer la dernière version est autorisé et efface la valeur par défaut. Les
  préférences de site enregistrées qui ne se résolvent que vers la version
  supprimée sont effacées ; la confirmation les liste d'abord, et ces sites se
  rabattent sur leur fichier de projet ou sur la version globale par défaut.

## Versions par site {#per-site-versions}

L'inspecteur de chaque site, sur la page Sites, comporte une ligne **Version de
Node** dans sa carte Environnement : choisissez une préférence enregistrée, ou
**Par défaut** pour l'effacer (le fichier de projet, puis la version globale par
défaut, décident). La ligne en dessous indique la version utilisée pour les
builds et pourquoi, et un avertissement s'affiche quand un fichier de projet
prend le pas sur la préférence enregistrée.
Un [`.yerd.toml`](./project-file#node-precedence) versionné peut aussi définir
cette préférence, via sa clé `node`.
`node` et `npm` dans votre PATH utilisent toujours la version globale par
défaut ; exécutez `yerd exec node …` ou `yerd exec npm …` dans le dossier du
projet pour utiliser la version du site. Rien ne s'installe automatiquement :
quand le fichier de projet ou la préférence enregistrée désigne une version non
installée, la ligne affiche l'erreur avec un bouton **Installer Node X** qui
l'installe sur place (avec la progression en direct), et un lien vers la page
Node.

<ThemedImage light="/images/node-site-selectversion-light.png" dark="/images/node-site-selectversion-dark.png" alt="L'inspecteur de api.test : version de Node 24 enregistrée comme préférence, avec un avertissement indiquant que le .nvmrc du projet (22) est prioritaire" />

Quand vous créez un site Laravel depuis **Nouveau site**, son étape Options
comporte un sélecteur **Version de Node** dès que deux versions ou plus sont
installées : le build utilise cette version, et elle est enregistrée comme
préférence du nouveau site.

<ThemedImage light="/images/node-newsite-version-light.png" dark="/images/node-newsite-version-dark.png" alt="L'étape Options du nouveau site Laravel avec Node 22.21.0 choisi comme version de Node" />

## Depuis la ligne de commande {#from-the-command-line}

Les versions de Node peuvent être installées côte à côte et sélectionnées depuis
la CLI :

```sh
yerd install tool node 24
yerd install tool node lts/iron
yerd node use 24
yerd node use 22 --site blog
yerd node unset --site blog
yerd node uninstall 22.9.0
yerd exec npm install
```

`yerd exec node`, `npm` et `npx` respectent le `.nvmrc` ou le `.node-version`
d'un projet (y compris `lts/*` et `lts/<codename>` comme `lts/iron`), puis sa
préférence enregistrée, puis la version globale par défaut. `node`, `npm` et
`npx` seuls dans votre `PATH` utilisent toujours la version globale par défaut ;
exécutez `yerd exec npm …` dans un projet pour utiliser sa version. Les
installations en CLI affichent leur progression en continu et conservent une
valeur par défaut existante. `yerd uninstall tool node` supprime toutes les
versions et efface la valeur par défaut ainsi que toutes les préférences de
site. Voir [Commandes de version de Node](../reference/cli/tooling#node-versions)
et [règles de résolution](../reference/cli/exec#node-resolution).

## Emplacement des fichiers {#where-things-live}

| Chemin | Contenu |
|---|---|
| `{data}/tools/node-versions/<version>/` | Une version de Node décompressée (côte à côte). |
| `{data}/tools/node/node-<ver>-<os>-<arch>/` | Une ancienne installation de Node à version unique, toujours utilisable. |
| `{data}/bin/{node,npm,npx}` | Les shims du `PATH`, qui pointent vers la version globale par défaut. |

Les téléchargements sont vérifiés avec le `SHASUMS256.txt` de la version avant
d'être décompressés. `{data}` est le répertoire de données de Yerd propre à
chaque utilisateur (`yerd status` l'affiche) ; ajoutez `{data}/bin` à votre
`PATH` comme décrit dans [Outils](./tooling#put-yerd-s-bin-directory-on-your-path).

## Voir aussi {#see-also}

- [Commandes de version de Node](../reference/cli/tooling#node-versions) - l'interface CLI.
- [Résolution de Node](../reference/cli/exec#node-resolution) - comment `yerd exec` choisit une version.
- [Configuration : préférences Node](../reference/configuration#node-preferences).
- [Outils](./tooling) - Composer, Bun, pnpm, l'installateur Laravel et WP-CLI.
