# Sites {#sites}

Un **site** est une cible que Yerd sert sur le TLD `.test`. Chacun a un nom, une racine de document, une **racine web servie** (détectée automatiquement selon le framework), une version de PHP et un indicateur HTTPS. Le démon tient un registre et associe l'en-tête `Host:` de chaque requête à exactement un site.

Vous enregistrez des sites de deux façons :

- Le **parcage** fait pointer Yerd vers un répertoire *parent*, et chaque dossier enfant devient un site (`<folder>.test`). Idéal pour un espace de travail `~/Sites` auquel vous ajoutez souvent des projets.
- La **liaison** enregistre *un seul* répertoire sous le nom de votre choix. Idéal pour un projet hors de votre espace de travail parqué, ou quand le nom du site ne doit pas correspondre au nom du dossier.

Les deux sont routés de la même manière ; seul l'enregistrement diffère.

Un projet [Laravel Rust](./laravel-rust) ou [Laravel Go](./laravel-go) est aussi un site, mais il n'a ni version de PHP ni
racine web : Yerd transmet ses requêtes au serveur propre de l'application et exécute ce serveur
pour vous.

## Dans l'application de bureau {#in-the-desktop-app}

La page **Sites** de la barre latérale est le point central de la gestion de vos sites. Elle liste tous les sites `.test` en sections groupées à côté d'un inspecteur pour le site sélectionné, avec **Parquer un dossier**, **Nouveau groupe** et **Nouveau site** dans la barre d'outils. L'essentiel du travail quotidien sur les sites se fait ici sans toucher au terminal.

<ThemedImage light="/images/sites-light.webp" dark="/images/sites-dark.webp" alt="La page Sites dans l'application de bureau Yerd" />

- **Parquer un dossier** ouvre un sélecteur de répertoire et parque le dossier choisi ; **Nouveau groupe** crée un [groupe](#site-groups) vide ; **Nouveau site** ouvre la boîte de dialogue [Nouveau site](#create-a-new-site).
- Un **bandeau orange** sous la barre d'outils signale tout ce qui rend les sites plus difficiles à atteindre : ports web 80/443 occupés ou non redirigés (les URL portent alors un port), ou AC locale de Yerd non approuvée (les navigateurs avertissent en HTTPS). Son action **Lancer le diagnostic** / **Approuver** ouvre Diagnostic (voir [Diagnostics](./diagnostics)).
- Des **puces de filtre** en haut restreignent la liste : **Tous**, **HTTPS**, **Liés**, une puce par framework détecté (Laravel, WordPress, ...), et **Hors** la version de PHP par défaut, chacune avec son nombre. Le champ de filtre à côté (⌘F / Ctrl+F) cherche dans les noms, les chemins et tous les domaines auxquels un site répond. Quand rien ne correspond, vous pouvez **Créer** un site portant ce nom ou **Effacer le filtre**.
- La liste est **organisée en sections** : vos [groupes](#site-groups) d'abord, puis une section par dossier parqué (avec ses sites hors groupe), puis les sites **Liés**. Les sections se replient, et une section longue affiche ses dix premiers sites avec une ligne **+ N de plus**. L'en-tête d'une section de dossier propose **Afficher le dossier** et **Déparquer le dossier…** (visibles au survol).
- Chaque ligne affiche le domaine et le chemin du site, un compteur `+N alias` quand il répond sur des domaines supplémentaires, un cadenas quand il est servi en HTTPS, et sa version de PHP (en orange quand elle diffère de la version par défaut).
- Quand la liste a le focus, **↑/↓** déplacent la sélection, **Entrée** ouvre le site dans votre navigateur, **⌘E** / **Ctrl+E** l'ouvre dans votre éditeur et **⌘T** / **Ctrl+T** dans un terminal ; **⌘C** / **Ctrl+C** copie son URL. Dans le tableau étroit, **Espace** ou **→** ouvre l'inspecteur du site sélectionné. Ces touches n'agissent que sur un site visible dans la liste.

Dans une fenêtre large (la taille par défaut), l'inspecteur se trouve à côté de la liste. Il continue d'afficher le site choisi même quand un filtre ou une modification (par exemple désactiver le HTTPS sous la puce **HTTPS**) le masque dans la liste. Dans une fenêtre plus étroite, la liste devient un tableau avec les colonnes **PHP**, **Node**, **Framework** et **TLS**, et cliquer sur une ligne fait glisser l'inspecteur depuis la droite (Échap ou un clic sur l'arrière-plan le ferme). Voir [Fenêtres plus petites](./desktop-app#smaller-windows).

### L'inspecteur de site {#the-site-inspector}

- **Ouvrir le site**, une **étoile** (ajoute le site aux favoris de l'Aperçu), **Éditeur**, **Terminal** et **Finder** (**Fichiers** sous Linux), plus un menu **⋯**.
- L'**URL** du site avec un bouton de copie ; un port non standard est mis en évidence.
- **Environnement** : la **Version de PHP**, la **Version de Node** du site (voir [Node](./node#per-site-versions)), **HTTPS**, **Connexion auto WordPress** pour les sites WordPress, le **framework** détecté et si le site est **parqué** ou **lié**. Au clavier, les flèches passent d'une version de PHP ou de Node à l'autre et **Espace** bascule sur celle qui a le focus.
- **Domaines** : chaque domaine auquel le site répond, marqué principal ou générique. Chaque ligne propose **Définir comme principal** (étoile), **Modifier** et **Supprimer** ; **Ajouter un domaine** et Modifier ouvrent une petite boîte de dialogue, et **Rétablir par défaut** à côté du titre ramène le site à son seul apex.
- **En-têtes de réponse** : les en-têtes de réponse personnalisés du site, chacun avec **Modifier** et **Supprimer** ; **Ajouter un en-tête** ouvre une boîte de dialogue.
- **Déparquer le dossier…** (site parqué) ou **Supprimer le site…** (site lié) en bas. Déparquer cesse de servir tout le dossier parqué, chacun de ses sites et pas seulement celui-ci ; la confirmation indique combien de sites sont concernés. Les deux demandent confirmation ; vos fichiers ne sont jamais supprimés.

<ThemedImage light="/images/site-inspector-domains-light.webp" dark="/images/site-inspector-domains-dark.webp" alt="L'inspecteur de site défilé jusqu'à sa carte Domaines (un domaine principal, un alias, un sous-domaine et un domaine générique) et sa carte En-têtes de réponse" />

<ThemedImage light="/images/site-unpark-confirm-light.webp" dark="/images/site-unpark-confirm-dark.webp" alt="La confirmation Déparquer ~/Sites ?, indiquant que 8 sites du dossier ne seront plus servis" />

Le menu **⋯** propose **Copier l'URL**, **Partager publiquement…**, **Ouvrir sur le réseau local…** (sert le site sur son propre [port sur le réseau local](../reference/cli/lan#opening-a-site-on-its-own-port) avec un QR code), **Modifier la racine web…** (sauf pour WordPress), **Déplacer vers un groupe**, **Règles de routage…** (avec l'interrupteur du contrôleur frontal), **Éditeur** (un éditeur propre au site), **WP Admin** pour les sites WordPress ou **Insights** (ouvre la page Insights sur ce site) pour les autres, et **Déparquer** ou **Supprimer le site…**.

<ThemedImage light="/images/site-actions-menu-light.webp" dark="/images/site-actions-menu-dark.webp" alt="Le menu ⋯ de l'inspecteur de site ouvert, avec le sous-menu Déplacer vers un groupe affichant Aucun groupe, Projets clients et Nouveau groupe…" />

Pour la visite complète de l'application, voir [Fonctionnalités](./desktop-app#sites).

### Groupes de sites {#site-groups}

Les sites peuvent être organisés en groupes nommés : une couche purement cosmétique, propre à l'interface graphique, pour parcourir une longue liste de sites (travail client, projets personnels, tout regroupement qui a du sens pour vous). Les groupes n'affectent ni le routage, ni PHP, ni le HTTPS ; la CLI ne les connaît pas.

- **Créer un groupe et y déplacer un site** depuis le menu **⋯** du site → **Déplacer vers un groupe** → **Nouveau groupe…**, puis **Créer et déplacer**. **Nouveau groupe** dans la barre d'outils crée un groupe vide.
- **Déplacer un site** d'un groupe à l'autre, ou le sortir avec **Aucun groupe**, depuis le même menu **Déplacer vers un groupe**.
- **Réordonner les groupes** avec les flèches haut/bas à côté du nom d'un groupe (visibles au survol).
- **Renommer ou supprimer un groupe** via l'icône crayon à côté, qui ouvre une boîte de dialogue **Modifier le groupe** : changez le nom et cliquez sur **Enregistrer**, ou cliquez sur **Supprimer le groupe** pour une seconde étape de confirmation qui nomme le groupe. Supprimer un groupe ne supprime pas ses sites : ils retournent dans la section de leur dossier (ou dans **Liés**).
- Les groupes sont listés en premier et se replient comme toutes les sections ; l'état replié est mémorisé.
- Un site sans groupe, ou dont le groupe a été supprimé, se trouve dans la section de son dossier parqué, ou dans **Liés**.

Les noms de groupe sont uniques sans distinction de casse (comme les noms de site) et ne peuvent pas être `Unallocated`, qui reste réservé.

<ThemedImage light="/images/site-new-group-light.webp" dark="/images/site-new-group-dark.webp" alt="La fenêtre contextuelle Nouveau groupe ouverte depuis Déplacer vers un groupe, nommant un nouveau groupe Projets perso avec un bouton Créer et déplacer" />

### Lier un dossier existant {#link-an-existing-folder}

**Nouveau site** → **Dossier existant** (ou **Lier le site** dans la palette de commandes) ouvre **Lier un dossier existant** : choisissez le dossier du projet, nommez le site (prérempli d'après le dossier), puis choisissez sa version de PHP et le HTTPS. **Lier le site** l'enregistre comme site [lié](#linking-a-directory).

Si le dossier contient un [`.yerd.toml`](./project-file) commité, la boîte de dialogue propose de l'appliquer à la place : le nom du site, PHP, HTTPS et le reste proviennent du fichier.

<ThemedImage light="/images/site-link-folder-light.webp" dark="/images/site-link-folder-dark.webp" alt="La boîte de dialogue Lier un dossier existant avec ~/Code/storefront choisi, le nom de site storefront, PHP 8.4 et l'interrupteur HTTPS" />

## Créer un nouveau site {#create-a-new-site}

Au-delà de l'enregistrement de dossiers existants, l'application peut **générer un tout nouveau projet** pour vous. **Nouveau site** ouvre une boîte de dialogue en deux étapes, **Projet** puis **Options**, qui exécute l'installateur du framework avec la version de PHP choisie et enregistre automatiquement le résultat comme site `.test`.

**Projet** demande :

- **Partir de** : **Laravel** (PHP, Rust ou Go), **WordPress** ou **Slim**, ou **Autre modèle** (CodeIgniter, CakePHP) dans une liste avec recherche. **Dossier existant** lie plutôt un dossier que vous avez déjà. Changer de modèle conserve tout ce que vous avez déjà saisi.
- **Nom du projet** : le site est servi à `<name>.test` ; la ligne en dessous indique l'URL et le dossier qui sera créé. Un nom déjà utilisé par un site existant (lié ou parqué, quelle que soit la casse) est refusé.
- **Langage** : demandé après le nom du projet quand **Laravel** est choisi : **PHP** (par défaut), **Rust** pour une application [Laravel Rust](#laravel-rust) ou **Go** pour une application [Laravel Go](#laravel-go). Cliquer de nouveau sur la tuile Laravel conserve votre choix ; y revenir depuis un autre modèle sélectionne PHP.
- **Emplacement** : choisissez le dossier parent. S'il s'agit d'une racine [parquée](#parking-a-directory), le nouveau site est servi automatiquement ; **Choisir un autre dossier…** permet de choisir n'importe quel autre dossier, et le site y est [lié](#linking-a-directory) sous le nom du projet.
- **Version de PHP** : la version sur laquelle tourne le site (et l'installateur). Seules les versions prises en charge par le modèle sont proposées. Laravel Rust et Laravel Go n'ont pas de sélecteur de PHP, car l'application exécute son propre serveur.
- **HTTPS** : servez-le en TLS dès le premier jour (vous pourrez aussi changer cela plus tard).

<ThemedImage light="/images/create-laravel-1-light.webp" dark="/images/create-laravel-1-dark.webp" alt="L'étape Projet de la boîte de dialogue Nouveau site avec la tuile Laravel sélectionnée et PHP choisi sous Langage, le nom de projet bookings, l'emplacement ~/Sites, PHP 8.4 et HTTPS activé" />

**Suivant** vérifie les outils requis par le modèle. S'il manque quelque chose, une étape **Outils manquants** liste chaque outil et **Installer les outils manquants** les installe (une seule fois, sans toucher à votre profil shell ; rustup, nécessaire pour Laravel Rust, fait exception et y ajoute `~/.cargo/bin`). Pour Laravel Go, elle liste Go en proposant **Installer Go**, ou **Mettre à jour Go** quand le Go de Yerd est antérieur à 1.27, et **Mettre à jour la CLI Laravel** quand la CLI Laravel installée est antérieure à 0.5.0, puis passe à **Options**. Les outils que vous avez déjà [installés en dehors de Yerd](./tooling#external-tools), comme un Composer global, sont pris en compte.

**Créer le site** fait passer la boîte de dialogue en vue de progression : chaque phase est cochée au fur et à mesure, avec la dernière sortie de l'installateur sous la phase en cours, et **Masquer le journal** / **Afficher le journal** affiche ou masque le journal complet. Vous pouvez fermer la boîte de dialogue, ou quitter la page Sites, pendant l'opération : la création se poursuit en arrière-plan, apparaît dans l'indicateur d'activité de la barre latérale, et une notification annonce sa fin ou son échec ; rouvrir **Nouveau site** affiche sa progression. Un seul site est créé à la fois. De même, fermer la boîte de dialogue pendant **Installer les outils manquants** laisse l'installation se poursuivre, et la rouvrir l'affiche. Une fois terminé, la boîte de dialogue affiche l'URL et un résumé, avec **Ouvrir dans l'éditeur**, **Finder** et **Ouvrir le site**. En cas d'échec, **Retour** ramène aux Options en conservant vos choix.

<ThemedImage light="/images/create-laravel-3-light.webp" dark="/images/create-laravel-3-dark.webp" alt="La boîte de dialogue Nouveau site en train de créer storefront.test : Vérifications terminées, Génération du projet en cours, et le journal de l'installateur en dessous" />

### Laravel {#laravel}

::: tip Prérequis
Créer un site Laravel nécessite une version de PHP entre 8.3 et 8.5, **Composer** et l'**Installateur Laravel**, que construit le Composer de Yerd. La compilation du frontend installe Node, Bun ou pnpm s'il manque. pnpm a aussi besoin de Node : le choisir installe celui des deux qui manque (un Node déjà présent dans votre `PATH` compte).
:::

**Options** pour Laravel :

- **Kit de démarrage** : **Aucun** (un squelette simple, sans authentification), les kits officiels **React**, **Vue** ou **Svelte** (Inertia + TypeScript), **Livewire** (Blade + PHP), ou **Kit communautaire** pour générer le projet à partir de n'importe quel `--using <package>`.
- **Authentification** (avec un kit) : **Intégrée**, **WorkOS** ou **Aucune** (kits officiels uniquement : installe la variante vierge du kit, sans authentification, si bien que Gestion des équipes et les composants de classe sont masqués), plus **Gestion des équipes**, et **Composants de classe Livewire autonomes** pour Livewire.
- **Tests** : **Pest** ou **PHPUnit**.
- **Base de données** : SQLite, MySQL, MariaDB, PostgreSQL ou SQL Server.
- **Dépendances frontend** : comment le frontend est installé et compilé, pour chaque kit (chacun fournit une compilation Vite) : **npm** (par défaut), **Bun**, **pnpm**, ou **Plus tard** pour passer cette étape.
- **Version de Node** : affiché quand au moins deux [versions de Node](./node) de Yerd sont installées et que le frontend n'est pas ignoré : **Par défaut** ou une version précise, utilisée pour la compilation et enregistrée comme [version de Node](./node#per-site-versions) du nouveau site.
- **Initialiser git** et **Laravel Boost** (installe [Boost](https://laravel.com/docs) pour coder avec l'IA).

Un bandeau **Ce que Yerd va faire** affiche la commande `laravel new` produite par vos choix et ce que Yerd installe autour. Les phases de progression sont **Vérifications → Génération du projet → Enregistrement dans Yerd → Prêt**.

<ThemedImage light="/images/create-laravel-2-light.webp" dark="/images/create-laravel-2-dark.webp" alt="L'étape Options du nouveau site Laravel avec le kit de démarrage Vue, l'authentification intégrée, Pest, SQLite, npm, le sélecteur de version de Node et le bandeau Ce que Yerd va faire" />

<ThemedImage light="/images/create-laravel-4-light.webp" dark="/images/create-laravel-4-dark.webp" alt="La boîte de dialogue du nouveau site Laravel terminée : storefront.test est prêt, avec Ouvrir dans l'éditeur, Finder et Ouvrir le site" />

### WordPress {#wordpress}

::: tip Prérequis
Créer un site WordPress nécessite une version de PHP et **WP-CLI**. WP-CLI doit être la version de Yerd : Yerd l'exécute directement plutôt que via un `wp` de votre `PATH`, si bien qu'un `wp` [installé en dehors de Yerd](./tooling#external-tools) ne compte pas et que votre propre copie n'est pas touchée. Le **Composer** de Yerd construit WP-CLI, il est donc aussi listé tant que WP-CLI reste à installer ; voir [Outils](./tooling).
:::

Choisissez **WordPress** sous **Partir de** à l'étape Projet ; seules les versions de PHP prises en charge par WordPress sont proposées.

<ThemedImage light="/images/create-wordpress-1-light.webp" dark="/images/create-wordpress-1-dark.webp" alt="L'étape Projet de la boîte de dialogue Nouveau site avec WordPress sélectionné et le nom de projet journal" />

**Options** pour WordPress :

- **Titre du site** : le nom du site propre à WordPress, défini à l'installation.
- **Identifiant admin / E-mail admin / Mot de passe admin** : le premier compte administrateur. **Générer** remplit un mot de passe aléatoire ; le démon revalide les trois côté serveur, quoi qu'ait envoyé la boîte de dialogue.
- **Version du cœur** : une version précise de WordPress compatible avec le PHP choisi, ou **Dernière** ; et la **Langue** (par ex. `en_US`, `en_GB`).
- **Moteur de base de données** : **MySQL** ou **MariaDB** (les deux seuls que WordPress prend en charge nativement), en présélectionnant celui qui tourne déjà.
- **Nom de la base** et **préfixe des tables** : le nom est dérivé du nom du projet tant que vous ne le modifiez pas.

Yerd crée la base de données pendant la création du site, en installant/démarrant d'abord le moteur choisi s'il ne tourne pas déjà ; voir [Services et bases de données](./services). Il exécute ensuite `core download`/`config create`/`core install` de WP-CLI et active les permaliens lisibles. Les phases sont **Vérifications → Création de la base de données → Téléchargement de WordPress → Configuration → Installation → Enregistrement dans Yerd → Prêt**, et l'écran final ajoute **WP Admin** pour vous connecter en tant que l'administrateur que vous venez de créer (voir plus bas).

<ThemedImage light="/images/create-wordpress-2-light.webp" dark="/images/create-wordpress-2-dark.webp" alt="L'étape Options du nouveau site WordPress : titre du site, identifiant, e-mail et mot de passe admin, version du cœur, langue et réglages de la base MySQL" />

<ThemedImage light="/images/create-wordpress-3-light.webp" dark="/images/create-wordpress-3-dark.webp" alt="La boîte de dialogue Nouveau site en train de créer journal.test, avec la base de données créée, WordPress téléchargé et Configuration en cours" />

<ThemedImage light="/images/create-wordpress-4-light.webp" dark="/images/create-wordpress-4-dark.webp" alt="La boîte de dialogue du nouveau site WordPress terminée : journal.test est prêt, avec Ouvrir dans l'éditeur, Finder, WP Admin et Ouvrir le site" />

### Laravel Rust {#laravel-rust}

::: tip Prérequis
Créer un site Laravel Rust nécessite **rustup** avec **Rust 1.99 ou plus récent**. Yerd installe Node s'il manque et télécharge la CLI Laravel à la première utilisation.
:::

Choisissez **Laravel** sous **Partir de**, saisissez le **Nom du projet**, puis choisissez **Rust** sous **Langage**. L'étape Projet retire le sélecteur de PHP, car l'application exécute son propre serveur, et le nom doit commencer par une lettre et ne contenir que des lettres, des chiffres et `-`.

<ThemedImage light="/images/create-laravel-rust-1-light.webp" dark="/images/create-laravel-rust-1-dark.webp" alt="L'étape Projet de la boîte de dialogue Nouveau site avec la tuile Laravel sélectionnée et Rust choisi sous Langage, le nom de projet orders, l'emplacement ~/Sites, HTTPS activé et aucun sélecteur de version de PHP" />

Les **Options** de Laravel Rust se résument à la **Base de données** : **SQLite** (par défaut), **PostgreSQL** ou **MySQL**, ces deux dernières utilisant le service de Yerd et une base nommée d'après le site. Les phases sont **Vérifications → Création de la base de données** (PostgreSQL et MySQL uniquement) **→ Génération du projet → Configuration → Migrations → Enregistrement dans Yerd → Prêt**. Le guide complet, avec le détail de chaque étape, se trouve dans [Créer un nouveau site Laravel Rust](./laravel-rust#create-a-new-laravel-rust-site).

### Laravel Go {#laravel-go}

::: tip Prérequis
Créer un site Laravel Go nécessite **Go 1.27 ou plus récent** et, une fois Go installé, une **CLI Laravel** en version 0.5.0 ou plus récente. Yerd installe Node s'il manque et télécharge la dernière CLI Laravel à la première utilisation.
:::

Choisissez **Laravel** sous **Partir de**, saisissez le **Nom du projet**, puis choisissez **Go** sous **Langage**. Comme pour Laravel Rust, il n'y a pas de sélecteur de PHP, et le nom doit commencer par une lettre et ne contenir que des lettres, des chiffres et `-`. Les **Options** se résument à la **Base de données** : **SQLite** (par défaut), **PostgreSQL** ou **MySQL**. Le guide complet se trouve dans [Créer un nouveau site Laravel Go](./laravel-go#create-a-new-laravel-go-site).

<ThemedImage light="/images/create-laravel-go-1-light.webp" dark="/images/create-laravel-go-1-dark.webp" alt="L'étape Projet de la boîte de dialogue Nouveau site avec la tuile Laravel sélectionnée et Go choisi sous Langage, le nom de projet orders, l'emplacement ~/Sites, HTTPS activé et aucun sélecteur de version de PHP" />

### CodeIgniter, CakePHP et Slim {#codeigniter-cakephp-and-slim}

Ces projets sont générés à partir du modèle Composer officiel du framework avec `composer create-project` ; il n'y a pas d'options au-delà de l'étape Projet.

| Framework | Modèle | PHP |
|---|---|---|
| CodeIgniter 4 | `codeigniter4/appstarter` | 8.1+ |
| CakePHP | `cakephp/app` | 8.1+ |
| Slim 4 | `slim/skeleton` | 7.4+ |

::: tip Prérequis
Ils nécessitent une version de PHP prise en charge par le framework et **Composer**. Un Composer [installé en dehors de Yerd](./tooling#external-tools) fonctionne aussi.
:::

La racine web est détectée automatiquement : `public/` pour CodeIgniter et Slim, `webroot/` pour CakePHP. Un nouveau site CodeIgniter reçoit aussi un `.env` créé à partir de son modèle `env`, avec `CI_ENVIRONMENT = development` et `app.baseURL` réglé sur l'URL du site, pour que les erreurs s'affichent pendant que vous travaillez. Yerd maintient à jour un `app.baseURL` actif quand vous changez ensuite le HTTPS ou le domaine principal du site. Une ligne commentée n'est pas touchée. Aucune base de données n'est créée. Configurez-en une dans le projet comme d'habitude ; voir [Services et bases de données](./services).

## Connexion admin WordPress en un clic {#wordpress-one-click-admin-login}

Un site WordPress créé via **Nouveau site** a la **connexion admin en un clic** activée par défaut : ouvrir **WP Admin** vous connecte en tant qu'administrateur du site au lieu d'afficher l'écran de connexion de WordPress. Les sites WordPress existants ou parqués peuvent l'activer de la même façon.

- L'inspecteur d'un site WordPress propose **WP Admin** dans son menu **⋯**, qui ouvre le `/wp-admin/` du site déjà authentifié quand la connexion en un clic est activée.
- Activez-la ou désactivez-la, et choisissez **sous quel compte** vous connecter, depuis la carte **Environnement** de l'inspecteur : l'interrupteur **Connexion auto WordPress** et un sélecteur **Se connecter en tant que** (par défaut, le premier administrateur créé). Si la liste des administrateurs ne peut pas être lue (par exemple, la base de données du site est arrêtée), la carte le signale avec un lien **Réessayer** et laisse votre réglage tel quel.

<ThemedImage light="/images/site-wordpress-light.webp" dark="/images/site-wordpress-dark.webp" alt="L'inspecteur de blog.test, un site WordPress, avec l'interrupteur Connexion auto WordPress activé et Se connecter en tant que réglé sur Alex Morgan" />

::: info Fonctionnement
Ouvrir **WP Admin** génère un jeton de connexion à usage unique et de courte durée, et l'ajoute à l'URL `/wp-admin/`. Le proxy reconnaît et consomme le jeton à la première requête, vous connecte puis redirige : il n'est jamais valide une seconde fois, et il n'a aucun effet en dehors de cette requête. Si le résolveur est désactivé ([Accès localhost](./localhost-access)) ou si la génération échoue pour une raison quelconque, **WP Admin** se rabat sur l'écran de connexion ordinaire de WordPress.
:::

## Depuis la ligne de commande {#from-the-command-line}

Tout ce que fait la page Sites correspond à une commande `yerd`. Ce sont les mêmes opérations sur le même démon : tout ce que vous faites ici apparaît immédiatement dans l'application.

### Parquer un répertoire {#parking-a-directory}

`yerd park <dir>` enregistre un répertoire comme **racine parquée**. Chaque sous-répertoire direct devient un site nommé d'après le dossier :

```sh
yerd park ~/Sites
#   ~/Sites/blog      ->  http://blog.test
#   ~/Sites/shop      ->  http://shop.test
#   ~/Sites/my-app    ->  http://my-app.test
#   ~/Sites/laravel.com          ->  http://laravel.test
#   ~/Sites/example.mysite.com   ->  http://example-mysite.test
```

Ajoutez un dossier et son site est en ligne ; supprimez-le et le site disparaît. Le dossier enfant est la racine de document.

Un dossier nommé d'après un domaine perd son suffixe public : `.com`, `.co.uk`, `.app`, `.github.io` et tous les autres suffixes de la [Public Suffix List](https://publicsuffix.org/) (y compris les suffixes d'hébergement comme `.us.com` ou `.netlify.app`). Les points restants, et les autres caractères qu'un nom de site ne peut pas contenir, deviennent `-`. Un dossier sans suffixe connu garde son nom habituel (`foo.local` devient `foo-local.test`), de même qu'un dossier qui n'est qu'un suffixe (`com`).

Si le nom raccourci est déjà pris, par un autre dossier, un site [lié](#linking-a-directory), un [proxy](./proxies) ou un domaine que vous avez ajouté à un autre site, le dossier garde son nom complet. Quand plusieurs dossiers se raccourciraient en un même nom, aucun ne l'obtient : avec `laravel.com` et `laravel.org` tous deux parqués, ils deviennent `laravel-com.test` et `laravel-org.test`, et le nom court revient dès qu'il n'en reste qu'un. Une fois qu'un dossier est servi sous son nom raccourci, Yerd retient qu'il le détient, si bien qu'un dossier ajouté plus tard ne le lui prend jamais : un nouveau `laravel.app` à côté d'un `laravel.com` existant (servi en `laravel.test`) devient `laravel-app.test`, et un nouveau dossier `laravel` tout court est masqué (le journal du démon indique quel dossier détient le nom). Supprimez ou renommez le dossier qui détient le nom pour le libérer.

::: info Mise à niveau depuis une version antérieure
Les sites parqués dans des dossiers nommés d'après un domaine changent de nom au premier démarrage de la nouvelle version (`laravel-com.test` devient `laravel.test`). Yerd reporte sur le nouveau nom leur étoile de favori, leur groupe, leur nom d'hôte et mot de passe de partage, leurs services par site et leurs réglages de domaines, et fait pointer l'adresse d'un site WordPress et l'`app.baseURL` d'un CodeIgniter vers la nouvelle URL dès que leurs services tournent. Mettez à jour vos favoris et toute autre URL stockée par votre application, comme l'`APP_URL` de Laravel. Un [proxy](./proxies) qu'un tel dossier masquait (un proxy `laravel-com` à côté d'un dossier `laravel.com`) commence à être servi dès que le dossier prend son nom raccourci.
:::

::: tip Astuce
Vous pouvez parquer plusieurs racines. Elles alimentent toutes un même espace de noms `.test` à plat.
:::

Pour cesser de servir une racine parquée, déparquez-la. Cela ne supprime que la racine parquée, pas les sites liés :

```sh
yerd unpark ~/Sites
```

Le déparcage compare exactement le chemin enregistré. Listez d'abord les racines parquées si vous ne savez plus ce qui a été enregistré :

```sh
yerd list parked
```

::: info Info
`yerd list parked` affiche toutes les racines parquées, y compris les vides. Une racine vide ne produit aucun site et n'apparaît donc pas dans `yerd sites`, mais elle reste parquée.
:::

### Lier un répertoire {#linking-a-directory}

`yerd link <name> <dir>` enregistre un seul répertoire comme site nommé. Le nom devient `<name>.test` ; le répertoire est sa racine de document :

```sh
yerd link my-app ~/code/my-app
#   ->  http://my-app.test
```

Le nom et le répertoire sont tous deux facultatifs, avec le répertoire courant comme valeur implicite :

```sh
cd ~/code/my-app

yerd link              # links the cwd, named "my-app" after its folder
yerd link my-app       # same, with an explicit name
yerd link ../other-app # links a relative path, named "other-app" after its folder
```

Un nom dérivé du dossier suit la même règle que le parcage : `~/code/laravel.com` est donc lié sous
`laravel`. Un argument positionnel unique est traité comme un répertoire (et le nom dérivé de son
dossier) quand il contient un séparateur de chemin ou vaut `.`/`..` ; sinon il est traité comme un
simple nom et c'est le répertoire courant qui est lié. La détection de la racine web (`public/` pour
Laravel, etc. ; voir [Racine web](#web-root-the-served-directory)) s'exécute automatiquement la
première fois qu'un site est lié : le répertoire `SERVED` d'une application Laravel est donc généralement déjà
correct, sans étape `yerd root` supplémentaire.

Pour le retirer, déliez-le par son nom :

```sh
yerd unlink my-app
```

Pour un projet avec un [`.yerd.toml`](./project-file) commité, lancez plutôt
[`yerd init`](../reference/cli/init) : il lie le dossier et applique la version
de PHP, le HTTPS, les domaines et les services déclarés dans le fichier.

### Règles de nommage des sites {#site-name-rules}

Un nom de site est un libellé DNS unique, validé et mis en minuscules avant d'atteindre le démon (un nom invalide échoue en erreur d'utilisation, sans connexion) :

- Lettres ASCII, chiffres et trait d'union uniquement (`[a-z0-9-]`).
- Pas de points ; un nom est un libellé, pas un domaine.
- Pas de trait d'union au début ni à la fin.
- 1 à 63 caractères.
- Insensible à la casse : `My-App` est enregistré et servi en tant que `my-app`.

Valides : `my-app`, `api2`, `wp-site`. Invalides : `my.app`, `my_app`, `-app`, `app-`.

::: warning Attention
Les noms sont uniques. Comme ils sont d'abord mis en minuscules, `Foo` et `foo` entrent en collision : le second enregistrement est un doublon.
:::

### Lister vos sites {#listing-your-sites}

`yerd sites` liste tous les sites (parqués et liés) avec leur type, leur version de PHP, leur indicateur de sécurité, leur sous-répertoire servi et leur racine de document :

```sh
yerd sites
```

```
NAME     KIND     PHP   SECURE   SERVED   DOCROOT
blog     parked   8.5   false    public   /Users/you/Sites/blog
my-app   linked   8.3   true     /        /Users/you/code/my-app
shop     parked   8.5   false    public   /Users/you/Sites/shop
```

La colonne `SERVED` est la racine web relative à la racine de document ; `/` signifie que la racine du projet elle-même est servie.

Les sites sont affichés par ordre de nom ; un registre vide affiche `no sites`. Ajoutez `--json` pour une sortie exploitable par une machine :

```sh
yerd sites --json
```

### Référence des commandes {#command-reference}

| Commande | Rôle |
|---|---|
| `yerd park <dir>` | Parque un répertoire ; chaque dossier enfant est servi à `<name>.test`. |
| `yerd unpark <dir>` | Déparque un répertoire. Les sites liés ne sont pas touchés. |
| `yerd link [name] [dir]` | Sert un répertoire comme site nommé ; les deux arguments sont facultatifs et valent par défaut le répertoire courant. |
| `yerd unlink <name>` | Supprime un site par son nom. |
| `yerd sites` | Liste tous les sites (nom, type, PHP, sécurité, chemin servi, racine de document). |
| `yerd list parked` | Liste les racines parquées, y compris les vides. |
| `yerd secure <name>` / `yerd unsecure <name>` | Active / désactive le HTTPS pour un site. |
| `yerd root <name> <path>` | Définit le répertoire servi (racine web) d'un site. |
| `yerd root <name> --auto` | Rétablit la détection automatique de la racine web pour un site. |
| `yerd domain <list\|add\|remove\|primary\|reset>` | Gère les domaines d'un site (principal, alias, sous-domaines, domaines génériques). Voir [Domaines](../reference/cli/domains). |

Pour le PHP par site, voir [Versions de PHP](./php-versions). Pour l'ensemble des commandes, voir la [référence CLI](../reference/cli/sites).

## Fonctionnement du routage {#how-routing-works}

Yerd normalise l'en-tête `Host:` et l'associe à un site selon les règles ci-dessous.

### Le TLD `.test` {#the-test-tld}

Par défaut, Yerd sert sur `.test`, un TLD réservé et sans risque pour le développement local. Un hôte n'est résolu que s'il se termine par le TLD configuré :

```
blog.test        ->  site "blog"
blog.example     ->  no match (wrong TLD)
blog.notthetest  ->  no match (suffix collision doesn't count)
```

Le TLD seul (`test`, ou `test.`) n'a pas de libellé de site et n'est jamais résolu.

::: info Info
Le TLD est configurable (par exemple `dev.local`) ; la valeur par défaut est `.test`, et `yerd status` affiche celui qui est actif. Voir [DNS et domaines .test](./dns) pour savoir comment les requêtes `*.test` atteignent le démon.
:::

### Nettoyage de l'hôte {#host-cleanup}

La correspondance est insensible à la casse et tolère les détails cosmétiques envoyés par les clients. Avant la correspondance, Yerd :

- Met l'hôte en minuscules (`FOO.TEST` correspond à `foo`).
- Retire un port (`foo.test:8443` devient `foo.test` ; un `:` final est accepté).
- Retire un point final de FQDN (`foo.test.` devient `foo.test`).

Les hôtes qui ne peuvent pas être un nom `.test` ne correspondent jamais : littéraux IPv6 (`[::1]`), caractères non ASCII (`föö.test`), hôte vide, point initial ou port mal formé (`foo.test:abc`).

### Domaines, sous-domaines et domaines génériques {#domains-subdomains-and-wildcards}

Par défaut, un site répond pour **un seul** hôte : son apex `<name>.test`. Un site peut porter plusieurs domaines et répondre à des sous-domaines et des domaines génériques, mais chacun est **explicite** : vous l'enregistrez avec [`yerd domain`](../reference/cli/domains). Après avoir vérifié que l'hôte se termine par `.test`, Yerd le résout avec une recherche exacte, puis une recherche générique sur un seul libellé :

```text
foo.test          ->  foo            (exact apex)
corp.test         ->  foo            (only if `corp` was added to foo)
api.foo.test      ->  no match       (404 by default; subdomains are not implicit)
api.foo.test      ->  foo            (once `*.foo.test` is added to foo)
x.api.foo.test    ->  no match       (a wildcard matches one label; needs `*.api.foo.test`)
```

**Ceci a changé en v2.** Les versions antérieures renvoyaient implicitement chaque sous-domaine vers son site parent. Ce comportement fourre-tout a disparu : `api.foo.test` renvoie une 404 tant que vous ne l'enregistrez pas. Rétablissez l'ancien comportement pour un site avec `yerd domain add foo '*.foo.test'`. L'avantage est que `foo.test` et `*.foo.test` peuvent désormais être **deux sites différents**.

**L'exact l'emporte sur le générique.** La recherche exacte s'exécute en premier : un `api.foo.test` enregistré (exact) l'emporte donc sur un domaine générique `*.foo.test` d'un autre site. Un domaine générique n'est jamais le domaine principal (canonique) d'un site : seuls les domaines exacts peuvent être principaux.

Gérez les domaines d'un site depuis la CLI :

```sh
yerd domain list blog                  # show blog's domains, primary marked
yerd domain add blog corp.test         # add an alias
yerd domain add blog '*.blog.test'     # add a wildcard (quote it for the shell)
yerd domain primary blog corp.test     # make corp.test the canonical address
yerd domain remove blog blog.test      # drop a domain (a site keeps >=1 exact)
yerd domain reset blog                 # back to the default apex only
```

Pour un site WordPress, changer le domaine principal réécrit aussi ses `siteurl`/`home`. Dans l'application de bureau, la même chose se trouve dans la carte **Domaines** de l'inspecteur de site, où **Ajouter un domaine** et le bouton **Modifier** de chaque ligne ouvrent cette boîte de dialogue :

<ThemedImage light="/images/site-domain-dialog-light.webp" dark="/images/site-domain-dialog-dark.webp" alt="La boîte de dialogue Ajouter un domaine avec api.acme-shop.test saisi" />

Consultez la [référence des domaines](../reference/cli/domains) pour l'ensemble des commandes et des règles.

### Racines de document et racine web servie {#document-roots-and-the-served-web-root}

La **racine de document** est le répertoire de projet auquel un site est associé : le dossier enfant pour un site parqué, ou le chemin passé à `yerd link`. Elle est affichée dans `yerd sites`.

Le répertoire réellement servi au navigateur est la **racine web** de la racine de document, qui, pour la plupart des frameworks modernes, est un sous-répertoire plutôt que la racine du projet elle-même. Yerd la détecte automatiquement (voir [Racine web](#web-root-the-served-directory) plus bas) : une application Laravel parquée dans `~/Sites/blog` est ainsi servie depuis `~/Sites/blog/public` sans aucune configuration.

### L'indicateur de sécurité (HTTPS) {#the-secure-https-flag}

Les sites démarrent non sécurisés (HTTP uniquement). Sécuriser un site le sert en HTTPS avec un certificat de l'AC locale de Yerd :

```sh
yerd secure my-app      # serve over HTTPS
yerd unsecure my-app    # back to HTTP only
```

::: tip Astuce
`yerd secure` promeut un site parqué en entrée suivie (liée) pour que l'indicateur ait un endroit où être stocké, puis l'active. Voir [HTTPS et certificats](./https) pour le fonctionnement de l'AC et des certificats par site.
:::

## Racine web (le répertoire servi) {#web-root-the-served-directory}

La plupart des frameworks PHP ne servent pas depuis la racine du projet : ils placent un contrôleur frontal dans un sous-répertoire et gardent le code de l'application hors de la racine de document. Yerd détecte automatiquement le bon répertoire et le sert, pour que vous n'ayez pas à configurer un serveur web à la main :

| Framework | Servi depuis |
|---|---|
| Laravel, Symfony (4+), CodeIgniter 4 | `public/` |
| CakePHP | `webroot/` |
| Drupal (Composer), Yii2 | `web/` |
| Magento 2 | `pub/` |
| WordPress, PHP simple | la racine du projet |

La détection s'exécute dans le démon quand un site est enregistré et chaque fois que son projet change : elle lit `composer.json`, cherche les fichiers marqueurs des frameworks (`artisan`, `wp-config.php`, `bin/console`, …) et cherche un contrôleur frontal (`index.php`) dans les sous-répertoires conventionnels. Un site où il n'y a encore rien à détecter (un dossier vide) sert pour l'instant la racine du projet, et Yerd le surveille : **cloner un projet dans un dossier parqué le fait servir depuis le bon répertoire en une seconde environ, sans redémarrage ni actualisation**.

Le chemin servi apparaît dans `yerd sites` (la colonne `SERVED`, `/` désignant la racine du projet elle-même).

::: info Les fichiers statiques sont servis directement
Une requête qui correspond à un vrai fichier sous la racine servie (une feuille de style, une image, `favicon.ico`, du JS compilé, …) est renvoyée directement depuis le disque par le proxy, avec un `Content-Type` déduit : elle ne passe jamais par PHP. Une requête de répertoire (y compris la racine du site) se rabat sur `index.html` ou `index.htm` de ce répertoire quand il n'y a pas d'`index.php`, si bien qu'un site purement statique (sans aucun PHP) fonctionne sans configuration supplémentaire. Tout le reste est confié au contrôleur frontal du framework (`index.php`). Les fichiers source PHP ne sont jamais servis comme octets statiques. Un lien symbolique peut pointer n'importe où à l'intérieur du répertoire du projet du site, ce qui permet au lien `public/storage -> ../storage/app/public` de Laravel de fonctionner sans configuration, mais un lien symbolique qui sort entièrement du répertoire du projet est refusé avec un `403 Forbidden` explicite nommant le chemin demandé, au lieu d'être transmis silencieusement à PHP. Sur les sites PHP, un chemin de requête dont un segment commence par un point (`.git`, `.env`, `.htpasswd`, …, mais pas `.well-known`) reçoit un `403 Forbidden` au lieu d'un fichier statique, d'un index de répertoire ou du contrôleur frontal, et un fichier statique dont le lien symbolique mène à un fichier ou répertoire caché est refusé lui aussi. Ce lien symbolique peut toutefois mener à un répertoire de stockage d'un gestionnaire de paquets situé directement dans `node_modules` (comme `.pnpm`). Le texte qui suit un segment `.php` (`PATH_INFO`) est transmis tel quel.
:::

::: info Les requêtes de répertoire reçoivent une redirection avec barre oblique finale
Sur un site en mode **direct** (contrôleur frontal désactivé, où les fichiers `.php` nommés sont exécutables via leur URL), un `GET /sub` désignant un vrai répertoire répond `301` vers `/sub/`, exactement comme le font `DirectorySlash` d'Apache et `try_files $uri $uri/` de nginx. La forme avec barre oblique est ensuite résolue normalement : `sub/index.php` s'il existe, sinon `sub/index.html`. C'est ce qui permet à une ancienne application PHP multi-répertoires de fonctionner : sans cela, `/sub` retombait sur l'`index.php` *racine*, et une application dont le script racine redirige vers le sous-répertoire bouclait jusqu'à ce que le navigateur abandonne.

Les sites avec contrôleur frontal ne sont volontairement pas concernés : pour eux, `/sub` est une route du framework, pas un répertoire. La redirection est aussi limitée à `GET` et `HEAD`, si bien qu'un `POST` n'est jamais redirigé.
:::

### Remplacer le chemin servi {#overriding-the-served-path}

Quand la détection se trompe, ou si votre organisation n'est pas conventionnelle, définissez explicitement le répertoire servi :

```sh
yerd root my-app public      # serve my-app.test from <docroot>/public
yerd root my-app web/app     # a nested directory is fine
yerd root my-app --auto      # forget the override; go back to auto-detection
```

`yerd root <site>` sans chemin rétablit aussi la détection automatique. Le chemin est relatif au répertoire du site (un chemin absolu à l'intérieur fonctionne aussi) ; Yerd vérifie qu'il correspond à un répertoire **à l'intérieur** du projet et refuse tout ce qui en sort. Un remplacement manuel l'emporte toujours et n'est jamais écrasé par une nouvelle détection.

::: tip Dans l'application de bureau
La [vue Sites](./desktop-app#sites) affiche le chemin servi dans l'inspecteur de site, et son menu **⋯** → **Modifier la racine web…** le définit directement ; laissez le champ vide pour revenir à la détection automatique.
:::

<ThemedImage light="/images/site-web-root-light.webp" dark="/images/site-web-root-dark.webp" alt="La boîte de dialogue Modifier la racine web avec public comme racine web" />

## Règles de routage {#routing-rules}

La détection et la racine web couvrent les organisations courantes, mais deux cas nécessitent une règle.

Un **ancien portail avec une application imbriquée** (un vieux site PHP auquel s'est greffée une API Yii ou CodeIgniter dans un sous-répertoire) a *deux* contrôleurs frontaux, et seul celui de la racine est trouvé automatiquement. Une règle envoie le reste vers celui qui est imbriqué :

```sh
yerd route add portal /api api/index.php
# portal.test/api/user/login  → api/index.php (POST included)
# portal.test/anything-else   → the root index.php
```

Une **SPA JavaScript** a besoin que les liens profonds de l'API History servent le shell de l'application :

```sh
yerd route add dashboard / index.html
# dashboard.test/settings/profile → index.html
```

Une règle ne s'applique que lorsque la requête ne correspond à aucun vrai fichier : les ressources et les vrais répertoires restent prioritaires. Un site dont la racine web contient un `index.html` sans `index.php` obtient automatiquement le comportement SPA, sans aucune règle.

Dans l'application de bureau, le menu **⋯** du site → **Règles de routage…** liste les règles, permet d'en ajouter et d'en supprimer, et contient l'interrupteur **Router via le contrôleur frontal** :

<ThemedImage light="/images/site-routing-rules-light.webp" dark="/images/site-routing-rules-dark.webp" alt="La boîte de dialogue Règles de routage pour portal.test, avec l'interrupteur du contrôleur frontal activé et des règles envoyant /api vers api/index.php et /reports vers reports/index.html" />

Consultez [Règles de routage](../reference/cli/routes) pour la sémantique complète, et notez que c'est différent d'une [règle de chemin de proxy inverse](./proxies), qui transmet vers un service distinct en cours d'exécution plutôt que vers un fichier du site.

## En-têtes de réponse {#response-headers}

Un site peut envoyer des en-têtes HTTP supplémentaires sur chaque réponse. Le cas courant est le CORS entre deux sites locaux, un frontend sur `app.test` appelant un backend sur `api.test` :

```sh
yerd header set api Access-Control-Allow-Origin https://app.test
# every api.test response now carries Access-Control-Allow-Origin: https://app.test
```

Un en-tête configuré remplace tout en-tête de même nom envoyé par l'application, et s'applique aussi bien aux réponses PHP qu'aux fichiers statiques, aux pages d'erreur de Yerd et aux redirections. Définissez les en-têtes depuis la carte **En-têtes de réponse** de l'inspecteur de site dans l'application de bureau (chaque ligne propose **Modifier** et **Supprimer** ; **Ajouter un en-tête** ouvre une boîte de dialogue), ou consultez [En-têtes de réponse](../reference/cli/headers) pour la sémantique complète.

<ThemedImage light="/images/site-header-dialog-light.webp" dark="/images/site-header-dialog-dark.webp" alt="La boîte de dialogue Ajouter un en-tête de réponse avec le nom Access-Control-Allow-Credentials et la valeur true" />

## Réponses en streaming (SSE / Livewire `wire:stream`) {#streaming-responses-sse-livewire-wire-stream}

Les réponses en streaming passent directement à mesure que PHP les vide : les server-sent events, `response()->stream()`, le `wire:stream` de Livewire et la sortie d'IA jeton par jeton arrivent toutes progressivement dans le navigateur. Il n'y a aucun réglage à activer ni aucun en-tête à envoyer : `X-Accel-Buffering: no` est inutile (Yerd le consomme au lieu de le transmettre), et une réponse sans `Content-Length` est envoyée en chunked.

Chaque flux ouvert occupe un worker PHP-FPM tant qu'il reste ouvert : une page qui maintient plusieurs flux d'événements, ou quelques onglets laissés ouverts dessus, peut atteindre le plafond de 16 workers par version et mettre en file d'attente les requêtes suivantes. Augmentez-le avec [`yerd php pool`](./php-versions#pool-size) si vous travaillez régulièrement avec du streaming.

Si un flux arrive encore d'un seul bloc, la mise en tampon se fait côté application. Vérifiez `output_buffering` et les éventuels gestionnaires `ob_*` installés par votre framework, ainsi que `zlib.output_compression`, qui met en tampon pour compresser :

```php
while (ob_get_level() > 0) {
    ob_end_flush();
}
flush();
```

## Voir aussi {#related}

- [Fichier de projet](./project-file) : commitez un `.yerd.toml` pour que `yerd init` configure un projet après un clone.
- [Versions de PHP](./php-versions) : définir la version globale par défaut et fixer la version d'un site.
- [Règles de routage](../reference/cli/routes) : contrôleurs frontaux imbriqués et liens profonds de SPA.
- [En-têtes de réponse](../reference/cli/headers) : en-têtes personnalisés sur chaque réponse, comme le CORS.
- [HTTPS et certificats](./https) : l'AC locale et l'indicateur `secure`.
- [DNS et domaines .test](./dns) : comment les requêtes `*.test` atteignent le démon.
- [Référence de configuration](../reference/configuration) : où sont stockés les sites et le TLD.
