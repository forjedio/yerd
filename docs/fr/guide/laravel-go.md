# Laravel Go {#laravel-go}

Les applications Laravel Go (Laravel pour Go) ne sont pas en PHP : chacune
exécute son propre serveur HTTP. Comme pour les applications
[Laravel Rust](./laravel-rust), Yerd leur donne quand même un domaine `.test`,
HTTPS, des domaines supplémentaires, des en-têtes de réponse, le partage et
l'accès LAN. Il transmet les requêtes du site à l'application sur un port local
au lieu de PHP-FPM, et démarre l'application pour vous quand vous ouvrez le
site.

## Créer un nouveau site Laravel Go {#create-a-new-laravel-go-site}

Yerd peut créer pour vous une nouvelle application Laravel Go avec la CLI
Laravel officielle (`laravel new <name> --go`), configurer sa base de données,
l'enregistrer et la servir immédiatement. Il n'y a rien à lancer ensuite : la
première visite compile et démarre l'application (voir
[Exécuter l'application](#running-the-app)).

### Ce qu'il vous faut {#what-you-need}

- **Go 1.27 ou plus récent.** Yerd vérifie le Go que la création utilisera (le
  Go de Yerd d'abord, puis le premier `go` du `PATH` de votre shell de
  connexion, voir [Go 1.27](#go-1-27)) avant de créer quoi que ce soit, et
  s'arrête avec un message quand Go est absent, trop ancien, ou que sa version
  est illisible. Cliquez sur **Installer Go** (ou **Mettre à jour Go** pour un
  Go de Yerd plus ancien) dans Nouveau site, utilisez la ligne Go de la page
  [Outils](./tooling), ou exécutez `yerd install tool go`.
- **Node.** Yerd l'installe s'il est absent.
- **La CLI Laravel, 0.5.0 ou plus récente.** Yerd télécharge la dernière release
  à la première utilisation. Quand une version plus ancienne est installée,
  Nouveau site affiche **Mettre à jour la CLI Laravel** ;
  `yerd install tool laravel-cli` fait de même. Elle n'est pas ajoutée à votre
  `PATH`, et un `laravel` installé via Composer n'est pas touché (voir
  [Outils](./tooling#laravel-cli)).

### Dans l'application de bureau {#in-the-desktop-app}

1. Sur la page **Sites**, cliquez sur **Nouveau site** et choisissez la tuile
   **Laravel**. Saisissez le **Nom du projet** : il doit commencer par une lettre
   et ne contenir que des lettres, des chiffres et `-`. Choisissez ensuite
   **Go** sous **Langage**. Il n'y a pas de sélecteur de PHP, puisque
   l'application exécute son propre serveur. Choisissez l'**Emplacement** et s'il
   faut servir le site en **HTTPS**, puis **Suivant : options**.

   <ThemedImage light="/images/create-laravel-go-1-light.webp" dark="/images/create-laravel-go-1-dark.webp" alt="L'étape Projet de la boîte de dialogue Nouveau site, avec la tuile Laravel sélectionnée et Go choisi sous Langage, le nom de projet orders, l'emplacement ~/Sites et HTTPS activé, sans sélecteur de version de PHP" />

   Si Go est absent ou trop ancien, ou si la CLI Laravel installée est antérieure
   à 0.5.0, une étape **Outils manquants** liste ce qui demande votre attention
   avec un bouton **Installer Go**, **Mettre à jour Go** ou
   **Mettre à jour la CLI Laravel** (**Installer les outils manquants** les
   exécute tous).

2. **Options** ne demande que la **Base de données**. Le bandeau
   **Ce que Yerd va faire** montre les commandes que la tâche exécute. Cliquez
   sur **Créer le site**.

   <ThemedImage light="/images/create-laravel-go-2-light.webp" dark="/images/create-laravel-go-2-dark.webp" alt="L'étape Options du nouveau site Laravel Go : le choix de base de données avec SQLite sélectionné (PostgreSQL et MySQL à côté), et le bandeau Ce que Yerd va faire listant laravel new orders --go, go mod tidy et laravel migrate" />

3. La vue de progression coche chaque phase et affiche la dernière sortie sous
   celle en cours. **Génération du projet** télécharge l'application de départ,
   lance `npm install` et la compile. Vous pouvez fermer la boîte de dialogue :
   la création continue en arrière-plan.

   <ThemedImage light="/images/create-laravel-go-3-light.webp" dark="/images/create-laravel-go-3-dark.webp" alt="La boîte de dialogue Nouveau site en train de créer orders.test après 25 secondes : Vérifications terminées, Génération du projet en cours avec la sortie de npm et du téléchargement des modules Go dans le journal en dessous, puis Configuration, Migrations, Enregistrement dans Yerd et Prêt encore à venir" />

4. Une fois terminé, la boîte de dialogue affiche l'adresse du site avec
   **Ouvrir dans l'éditeur**, **Finder** et **Ouvrir le site**.

   <ThemedImage light="/images/create-laravel-go-4-light.webp" dark="/images/create-laravel-go-4-dark.webp" alt="La boîte de dialogue du nouveau site Laravel Go terminée : orders.test est prêt sur https://orders.test, Laravel Go avec SQLite, en 48 s, avec Ouvrir dans l'éditeur, Finder et Ouvrir le site" />

### Depuis la CLI {#from-the-cli}

```sh
yerd laravel-go new shop
yerd laravel-go new storefront --path ~/Sites --database postgres --secure
```

L'application est créée dans le répertoire courant, sauf si `--path` désigne un
autre dossier ; `--database` choisit la base de données et `--secure` la sert en
HTTPS. La commande suit la sortie de la tâche jusqu'à la fin. Voir
[`yerd laravel-go new`](../reference/cli/laravel-go#create-a-site).

### La base de données {#the-database}

La **base de données** est **SQLite** par défaut : un fichier dans le dossier
`storage/` du projet, rien à lancer. **PostgreSQL** et **MySQL** utilisent le
service de Yerd, qu'il installe et démarre si nécessaire, et créent une base de
données nommée d'après le site (les tirets deviennent des underscores). Yerd
règle `DATABASE_URL` dans le `.env` en conséquence ; l'application choisit son
pilote de base de données à partir de cette URL, il n'y a donc pas de
`DB_CONNECTION`. L'application de départ est configurée pour PostgreSQL : pour
SQLite et MySQL, Yerd change donc aussi le pilote dans `bootstrap/app.go`
(l'import et l'entrée `Drivers`, comme le décrit le guide d'installation du
framework) et lance `go mod tidy`. Il lance ensuite `laravel migrate` pour que
la première page fonctionne.

### Ce qui se passe {#what-happens}

| Phase | Ce que fait Yerd |
| --- | --- |
| Vérifications | Vérifie le nom et le dossier, vérifie Go, installe Node si nécessaire, et récupère ou vérifie la CLI Laravel. Rien n'est encore créé. |
| Création de la base de données | PostgreSQL et MySQL uniquement : démarre le service et crée la base de données. |
| Génération du projet | Lance `laravel new <name> --go` : télécharge l'application de départ, lance `npm install`, la compile et génère `APP_KEY`. |
| Configuration | Règle `DATABASE_URL` et, pour SQLite et MySQL, change le pilote dans `bootstrap/app.go` et lance `go mod tidy`. |
| Migrations | Lance `laravel migrate`. |
| Enregistrement dans Yerd | Sert le dossier comme site. Il est détecté comme Laravel Go, reçoit son port et le processus `laravel-go`, et `APP_URL` est réglé sur son adresse. |

`go mod tidy` s'exécute avec le même Go que celui vérifié par l'étape
Vérifications, en passant par les réglages de [proxy sortant](./corporate-networks)
de Yerd ; Yerd ne définit ni `GOTOOLCHAIN` ni `GOFLAGS`. Si une étape jusqu'aux
migrations incluses échoue ou est annulée, Yerd supprime le nouveau dossier et
supprime la base de données qu'il a créée. Une fois les migrations terminées, il
est trop tard pour annuler : Yerd enregistre quand même le site et règle
`APP_URL`. Yerd refuse de créer dans un dossier qui contient déjà des fichiers.
Avec la CLI, Ctrl-C annule la création de la même manière.

## Détection {#detection}

Un dossier parqué ou lié est un site Laravel Go quand le `go.mod` à sa racine
requiert `go.laravel.com`, ou une version majeure de celui-ci comme
`go.laravel.com/v2`, dans un `require` sur une seule ligne ou dans un bloc
`require ( ... )`. Un autre module sous ce chemin (comme
`go.laravel.com/inertia`), une ligne `replace` ou un workspace `go.work` ne
comptent pas. Yerd étiquette le site **Laravel Go** dans l'application de bureau
et `laravel-go` dans la colonne PHP de `yerd sites`, et ne le sert jamais avec
PHP. Un nouveau dossier dans un répertoire parqué est pris en compte dès qu'il
apparaît, et une modification de `go.mod` est remarquée au prochain rescan.

Dans l'application de bureau, sélectionnez le site sur la page **Sites**.
L'inspecteur affiche le framework **Laravel Go** et masque les réglages propres
à PHP. Sa carte **Laravel Go** affiche l'adresse vers laquelle Yerd transmet,
l'interrupteur **Exécuter avec Yerd**, un avertissement quand Go demande votre
attention (voir [Go 1.27](#go-1-27)), et un avertissement quand l'application ne
fait pas encore confiance au proxy de Yerd (voir
[Faire confiance aux en-têtes de proxy de Yerd](#trusting-yerd-s-proxy-headers)).

## Le port {#the-port}

Chaque site Laravel Go reçoit son propre port de loopback, selon la même plage
et les mêmes règles que les sites Laravel Rust, `8100`-`8999` : un port libre
qu'aucun autre réglage ni site de Yerd n'utilise. Yerd l'enregistre dans sa
configuration et le conserve d'un redémarrage à l'autre. Chaque requête vers les
domaines du site, en HTTP ou en HTTPS, est transmise à `127.0.0.1:<port>` avec
son en-tête `Host` intact, les en-têtes `X-Forwarded-For`, `X-Forwarded-Host` et
`X-Forwarded-Proto` ajoutés, et les upgrades WebSocket transmis.

```sh
yerd laravel-go status shop
```

## Exécuter l'application {#running-the-app}

### Yerd l'exécute pour vous {#yerd-runs-it-for-you}

Quand Yerd détecte un site Laravel Go pour la première fois, il ajoute un
[processus de site](./site-processes) nommé `laravel-go` qui exécute

```sh
[ -d node_modules ] || npm install && SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev
```

dans le dossier du site à la première requête. Le `npm install` ne s'exécute
qu'une fois, quand `node_modules` est absent. Le `npm run dev` de l'application
démarre air, qui compile et exécute le serveur Go et le recompile quand vous
enregistrez un fichier `.go`, `go.mod`, `go.sum` ou `.env`, en parallèle de
Vite.

Yerd affiche la page d'attente pendant que l'application se compile et démarre.
Un premier `go build` télécharge les modules de l'application : le processus
`laravel-go` dispose donc de jusqu'à 20 minutes pour commencer à écouter sur son
port. Ouvrez **Show output** sur la page d'attente pour suivre l'opération. Yerd
laisse l'application tourner pendant que vous utilisez le site et l'arrête après
30 minutes d'inactivité (ou après le délai d'inactivité global s'il est plus
long). Un délai d'inactivité propre au site, dans la carte **Processus** du
site, l'emporte sur les deux.

Pour exécuter l'application vous-même, désactivez-le :

```sh
yerd laravel-go off shop
```

ou désactivez **Exécuter avec Yerd** dans la carte **Laravel Go** du site. Yerd
retient ce choix lors des rescans et des redémarrages.
`yerd laravel-go on shop` le réactive.

### L'exécuter vous-même {#run-it-yourself}

Tant que Yerd ne l'exécute pas, `yerd laravel-go status` et l'application de
bureau affichent la commande à lancer dans le dossier du site, avec le port du
site déjà renseigné :

```sh
SERVER_HOST=127.0.0.1 SERVER_PORT=8101 npm run dev
```

### Le worker de file du squelette {#the-skeleton-s-queue-worker}

Le `npm run dev` du squelette de nouvelle application démarre aussi un worker de
file, sous `concurrently --kill-others`. Le `.env` du squelette pointe vers
PostgreSQL : sans base de données joignable, le worker peut donc s'arrêter et
entraîner le serveur avec lui. Faites pointer le `.env` vers une base de données
en cours d'exécution (par exemple l'un des [services](./services) de Yerd), ou
retirez `dev:queue` du script `dev` dans `package.json`.

### Journaux {#logs}

```sh
yerd processes logs shop laravel-go
```

ou **Journaux** sur la ligne `laravel-go` de la carte **Processus** du site.

## Go 1.27 {#go-1-27}

Laravel Go nécessite Go 1.27 ou plus récent. Le processus `laravel-go` exécute le
premier `go` de son `PATH` :

1. Le Go de Yerd, si vous l'avez installé depuis [Outils](./tooling) ou avec
   `yerd install tool go`. Il passe en premier.
2. Sinon, le premier `go` du `PATH` de votre shell de connexion.

Juste avant de démarrer le processus, Yerd exécute le `go version` de ce même
`go` dans le dossier du site avec `GOTOOLCHAIN=local` : un gestionnaire de
versions (asdf, mise, goenv) choisit ainsi le Go que votre projet épingle, comme
il le fera pour le serveur, et aucune toolchain n'est téléchargée. Yerd bloque le
démarrage quand Go est absent ou trop ancien. La page d'attente en indique alors
la raison, avec la solution, tout comme la carte **Processus**, la carte
**Laravel Go** et `yerd laravel-go status` :

| Ce que Yerd a trouvé | Message |
| --- | --- |
| Aucun Go | « Go n'est pas installé. Laravel Go nécessite Go 1.27 ou une version plus récente : exécutez `yerd install tool go`, ou cliquez sur Installer dans la carte Go de l'onglet Outils de Yerd. » |
| Votre Go est plus ancien | « Go 1.26.1 est installé à /usr/local/go/bin/go, mais 1.27 ou une version plus récente est requis. Exécutez `yerd install tool go`, ou cliquez sur Installer Go dans la carte Go de l'onglet Outils de Yerd ; le Go de Yerd passe avant lui dans le PATH. » |
| Le Go de Yerd est plus ancien | « Le Go 1.26.1 de Yerd est antérieur à 1.27, la version requise par Laravel Go. Exécutez `yerd install tool go` pour le mettre à jour (ou utilisez Mettre à jour sur la ligne Go de l'onglet Outils de Yerd dès qu'une mise à jour y apparaît). » |

Installer le Go de Yerd ne touche pas au vôtre : il passe seulement avant lui
pour les processus que Yerd exécute. Après un échec, la requête suivante réessaie
une fois le délai d'attente après échec écoulé.

Parfois, Yerd ne peut pas trancher. Quand il ne peut pas lire le `PATH` de votre
shell de connexion, ou qu'un `go` n'indique pas sa version, la carte et
`yerd laravel-go status` le signalent, mais le processus démarre quand même.
S'il échoue ensuite, sa sortie sur la page d'attente en donne la raison, et
`yerd install tool go` vous fournit un Go qui passe toujours en premier.

La carte **Laravel Go** vérifie Go quand vous sélectionnez le site. Après avoir
installé Go, sélectionnez de nouveau le site pour la rafraîchir.

### GOTOOLCHAIN {#gotoolchain}

Yerd ne touche pas à `GOTOOLCHAIN` : le processus hérite de la vôtre, si bien
qu'un Go 1.27 ou plus récent peut toujours télécharger une toolchain plus
récente demandée par le `go.mod` d'un projet. La vérification de version, en
revanche, ne regarde que le Go installé (`GOTOOLCHAIN=local`), et un Go plus
ancien est bloqué même s'il aurait pu basculer de lui-même vers une toolchain
plus récente. Cela dépend de la façon dont il a été empaqueté (certains paquets
Linux définissent `GOTOOLCHAIN=local`), de l'accès réseau et de la base de
données de sommes de contrôle, et ne peut pas être vérifié sans risque sans
exécuter `go` dans votre projet. Installez le Go de Yerd pour en être sûr.

## Faire confiance aux en-têtes de proxy de Yerd {#trusting-yerd-s-proxy-headers}

Une application Laravel Go ignore les en-têtes `X-Forwarded-*` provenant de
proxys qu'elle ne liste pas, et aucune variable d'environnement ne permet de
changer cela. Sans eux, elle génère des liens `http://` sur un site HTTPS.
L'hôte est déjà correct, car Yerd conserve l'en-tête `Host` d'origine.

Quand `bootstrap/app.go` ne contient aucune ligne `m.Proxies`,
`yerd laravel-go status` et l'application de bureau affichent un avertissement
avec la ligne à ajouter dans la fonction `Middleware` :

```go
Middleware: func(m *laravel.Middleware, cfg *config.Config) {
	m.Proxies = []string{"127.0.0.1", "::1"}
	// ...
},
```

Yerd ne modifie jamais votre code source.

## APP_URL {#app-url}

Quand le `.env` du site contient une ligne `APP_URL=` active, Yerd la maintient
en phase avec l'adresse du site : la première détection du site par Yerd,
l'activation ou la désactivation de HTTPS, le changement du domaine principal ou
l'activation de **Exécuter avec Yerd** la réécrivent en `https://shop.test` (ou
avec le schéma et le domaine actuels). Une `APP_URL` commentée ou absente n'est
pas touchée.

## Bon à savoir {#good-to-know}

- Renommer le processus `laravel-go` en fait un processus ordinaire : il perd le
  délai de démarrage de 20 minutes et la vérification de Go, et
  `yerd laravel-go on` refuse tant qu'il attend sur le port du site.
- Les règles de routage (`yerd route add`) sont refusées sur un site Laravel
  Go : son propre serveur gère tout le routage.
- Le processus `laravel-go` n'est jamais écrit lors d'un export vers un
  [fichier de projet](./project-file).
- Les réglages PHP, Xdebug et Insights ne s'appliquent pas aux sites Laravel Go.

## Voir aussi {#see-also}

- [`yerd laravel-go`](../reference/cli/laravel-go) - la référence de la commande.
- [Laravel Rust](./laravel-rust) - le même modèle de service pour les applications Laravel Rust.
- [Processus des sites](./site-processes) - comment les processus à la demande démarrent, attendent et s'arrêtent.
- [Outils](./tooling) - installer le Go de Yerd.
- [Référence de configuration](../reference/configuration#laravel-go) - la table `[laravel_go]`.
