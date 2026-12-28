# Services et bases de données {#services-databases}

Yerd installe et supervise des moteurs locaux de **base de données, de cache, de
recherche et de stockage S3** sous forme de processus natifs propres à chaque
utilisateur - à la manière de [DBngin](https://dbngin.com), mais intégrés au
même [démon `yerdd`](./daemon) qui fait déjà tourner vos sites, PHP, HTTPS et le
DNS. Pas de Docker, pas de conteneurs, pas de VM. Un seul `yerd status` affiche
toute la pile.

Les neuf moteurs :

| Service | `id` | Type | Port par défaut |
|---|---|---|---|
| Redis (Valkey) | `redis` | Cache / clé-valeur | 6379 |
| MySQL | `mysql` | Base de données SQL | 3306 |
| MariaDB | `mariadb` | Base de données SQL | 3306 |
| PostgreSQL | `postgres` | Base de données SQL | 5432 |
| MongoDB | `mongodb` | Base de données orientée documents | 27017 |
| ClickHouse | `clickhouse` | Base de données analytique (orientée colonnes) | 8123 (HTTP), 9000 (natif) |
| Meilisearch | `meilisearch` | Index de recherche | 7700 |
| Elasticsearch | `elasticsearch` | Moteur de recherche | 9200 |
| S3 (versitygw) | `versitygw` | Stockage d'objets compatible S3 | 7070 |

::: info Redis est servi par Valkey
L'emplacement `redis` est occupé par **Valkey**, le fork sous licence BSD, car
les versions récentes de Redis ne sont plus redistribuables proprement. Il est
compatible au niveau du protocole, donc vos clients Redis fonctionnent sans
modification. Yerd l'affiche comme `Redis (Valkey)`.
:::

::: tip Disponibilité des moteurs
Les neuf moteurs sont entièrement implémentés. Qu'un moteur ou une version
précis s'installe dépend de la publication d'un build précompilé pour votre
plateforme dans la distribution hébergée par Yerd (ou, pour MongoDB, dans
[les téléchargements de MongoDB](#mongodb), pour ClickHouse, dans
[les versions publiées de ClickHouse sur GitHub](#clickhouse), et pour
Elasticsearch, dans [les téléchargements d'Elastic](#elasticsearch)) - exécutez `yerd service available`
pour voir ce que vous pouvez installer dès maintenant. MySQL et MariaDB
partagent le port 3306, donc un seul des deux peut y être activé à la fois.
:::

## Fonctionnement {#how-it-works}

La prise en charge des services suit le même modèle que les
[versions de PHP](./php-versions) :

- **Des processus natifs, pas Docker.** Des binaires précompilés sont
  téléchargés à la demande depuis la distribution hébergée par Yerd, puis
  exécutés sous votre utilisateur sur l'interface de bouclage. MongoDB,
  ClickHouse et Elasticsearch sont les exceptions : Yerd télécharge leurs builds
  officiels directement depuis MongoDB (voir [MongoDB](#mongodb)), depuis les
  versions publiées de ClickHouse sur GitHub (voir [ClickHouse](#clickhouse)) et
  depuis Elastic (voir [Elasticsearch](#elasticsearch)).
- **Supervisés.** `yerdd` exécute un processus par service activé, le redémarre
  en cas de plantage avec un délai progressif et remonte son état de santé - la
  même base de supervision que les pools PHP
  ([`yerd-supervise`](/developer/crates/yerd-supervise)).
- **Sans privilèges root.** Tout s'exécute sous votre utilisateur, sans
  élévation. Voir le [modèle de privilèges](./elevation).
- **Pensés pour le développement local.** Les moteurs n'écoutent que sur
  l'interface de bouclage, et les moteurs de base de données et de cache
  acceptent les connexions sans mot de passe depuis votre utilisateur. Le
  stockage S3 est l'exception : S3 exige des requêtes signées, il utilise donc
  des [clés d'accès générées](#access-keys). C'est pratique pour le
  développement local et n'est pas fait pour être exposé sur un réseau.

## Dans l'application de bureau {#in-the-desktop-app}

L'[application de bureau](./desktop-app) présente chaque moteur sur sa page
**Services**, dans la barre latérale.

<ThemedImage light="/images/services-light.webp" dark="/images/services-dark.webp" alt="La page Services de l'application de bureau Yerd" />

**Ajouter un service** ouvre une boîte de dialogue en une seule étape :
choisissez une tuile (les moteurs installés indiquent *Ajouté*), puis la version
(seul le correctif le plus récent de chaque branche est proposé) ou, pour Reverb,
le site Laravel, le port (le prochain port libre est
pré-rempli) et s'il démarre avec Yerd. Le démon démarre automatiquement chaque
moteur réglé pour démarrer avec Yerd, de sorte que ce que vous installez reste
actif d'un redémarrage à l'autre.

<ThemedImage light="/images/services-add-light.webp" dark="/images/services-add-dark.webp" alt="La boîte de dialogue Ajouter un service avec MariaDB choisi, sa version, le prochain port libre et Démarrer avec Yerd" />

La liste regroupe les services sous **Bases de données**, **Cache et
recherche**, **Stockage** et **Par site** ; chaque ligne affiche sa version, son
état, son port et (pour un moteur SQL en cours d'exécution) le nombre de bases
de données qu'il contient, ou (pour un stockage S3 en cours d'exécution) le
nombre de buckets. En sélectionner un ouvre son inspecteur :

- **Journaux** ouvre un suivi en direct du journal du service (les 500 dernières
  lignes, actualisées toutes les deux secondes, avec Copier). **Démarrer**,
  **Redémarrer** et **Arrêter** apparaissent quand ils s'appliquent.

  <ThemedImage light="/images/services-logs-light.webp" dark="/images/services-logs-dark.webp" alt="La boîte de dialogue des journaux de MySQL, un suivi en direct du journal du service avec une ligne d'erreur en rouge" />

- Le menu `···` contient **Désinstaller** pour un moteur, avec une option
  *Supprimer aussi les données stockées* (sans elle, vos données restent sur le
  disque en vue d'une réinstallation), ou **Supprimer cette instance** pour un
  Reverb par site.
- La bande d'informations affiche l'**Adresse** avec **Modifier le port**
  (appliqué au prochain démarrage ; pour ClickHouse, la boîte de dialogue
  contient aussi le port natif), la **Version** avec **Changer** ou, pour
  Reverb, le **Site** avec **Ouvrir**, et l'interrupteur **Démarrer avec Yerd**.
  **Changer** installe la version choisie, redémarre le moteur sur celle-ci et
  supprime les anciens binaires. Les correctifs dépassés ne figurent pas dans
  la liste. Il présélectionne la version la plus récente parmi celles plus
  récentes que la vôtre, et ne propose pas de versions plus anciennes de MySQL,
  MariaDB ou PostgreSQL, car un moteur plus ancien ne peut pas lire les données
  écrites par un plus récent. MySQL, MariaDB et
  Redis conservent leurs données lors du changement, de même que PostgreSQL au
  sein d'une même majeure. Une nouvelle majeure de PostgreSQL démarre avec un
  cluster vide : les bases de données de l'ancienne majeure restent sur le
  disque (chaque majeure a son propre répertoire de données) et reviennent si
  vous repassez à cette majeure. MongoDB fonctionne de la même manière par
  branche de versions (`8.0`, `8.2`, ...) : chaque branche a son propre
  répertoire de données (vide la première fois que vous utilisez cette
  branche), et les données de l'ancienne branche reviennent si vous y repassez ;
  **Changer** peut donc aussi faire passer MongoDB à une branche plus ancienne.
  ClickHouse fait de même par branche de versions (`26.3`, `26.8`, ...).
  Les index Meilisearch ne sont pas conservés ; reconstruisez-les avec Laravel
  Scout.

  <ThemedImage light="/images/services-change-version-light.webp" dark="/images/services-change-version-dark.webp" alt="La boîte de dialogue Changer la version de MySQL, qui présélectionne une version plus récente" />

- Lorsqu'un correctif plus récent de la version que vous exécutez est publié,
  la ligne affiche une pastille **Mise à jour** à côté de la version, la ligne
  **Services** de la barre latérale compte les moteurs concernés, et
  l'inspecteur affiche au-dessus de la bande d'informations une bannière qui
  indique la nouvelle version, avec un bouton **Mettre à jour**. Ce bouton fait
  passer le moteur à ce correctif comme
  [`yerd service update`](#updating-a-service), en conservant ses données.

- **Bases de données** (moteurs SQL) : **Ajouter**, **Importer**, un filtre, et
  **Masquer les copies de test**, qui regroupe les copies de test parallèle de
  Laravel (`app_test_1`, …) sous la base de données dont elles proviennent. Le
  menu `···` de chaque ligne propose **Sauvegarder dans un fichier…**,
  **Restaurer depuis un fichier…**, **Instantanés…**, **Utiliser pour la
  connexion**, **Ouvrir dans Adminer** (une fois [Adminer](./tooling#adminer)
  installé : ouvre la base dans votre navigateur, déjà connecté) et
  **Supprimer la base de données** ; la suppression et la
  restauration se confirment dans la ligne elle-même. La restauration enregistre
  un instantané de l'état actuel de la base, puis la supprime et la recrée avant
  de rejouer le fichier. **Importer** choisit un fichier
  `.sql` ou `.sql.gz` et demande dans quelle base le charger, en la créant si
  elle n'existe pas. **Instantanés…** (avec le nombre d'instantanés de la base)
  ouvre une boîte de dialogue pour prendre
  un instantané (nommé ou non), en restaurer ou en supprimer un, et définir le
  nombre d'instantanés sans nom à conserver. Les imports et les instantanés
  affichent leur progression avec un bouton **Annuler**, et les autres actions
  sur les bases attendent qu'ils se terminent.
  ClickHouse n'a ni bouton **Importer** ni élément **Ouvrir dans Adminer**, ses
  sauvegardes sont des archives `.zip`, et sa base `default` ne peut être ni
  supprimée ni écrasée par une restauration (voir [ClickHouse](#clickhouse-databases)).

  <ThemedImage light="/images/manage-databases-light.webp" dark="/images/manage-databases-dark.webp" alt="La carte Bases de données de MySQL avec le menu d'une base de données ouvert : Sauvegarder dans un fichier, Restaurer depuis un fichier, Instantanés…, Utiliser pour la connexion, Ouvrir dans Adminer et Supprimer la base de données" />

  <ThemedImage light="/images/database-snapshots-light.webp" dark="/images/database-snapshots-dark.webp" alt="La boîte de dialogue Instantanés de crm : un champ de nom avec Prendre un instantané, une liste d'instantanés nommés et sans nom avec leur date, leur taille et des boutons pour restaurer et supprimer, et le nombre d'instantanés sans nom à conserver" />

- **Connecter une app Laravel** : le bloc `.env` prêt à l'emploi pour le moteur,
  avec un sélecteur de base de données qui renseigne `DB_DATABASE` pour les
  moteurs SQL, et **Copier pour .env**. MongoDB affiche un bloc fixe (voir
  [MongoDB](#mongodb)), et ClickHouse un bloc générique `CLICKHOUSE_*` (voir
  [ClickHouse](#clickhouse-laravel)). Une instance Reverb affiche côte à côte sa partie
  serveur et sa partie navigateur (Echo).

  <ThemedImage light="/images/services-reverb-light.webp" dark="/images/services-reverb-dark.webp" alt="Une instance Reverb par site dans l'inspecteur Services, avec ses blocs .env serveur et navigateur côte à côte" />

- **Surcharges de configuration** : vos propres directives de configuration du
  moteur (moteurs à fichier de configuration uniquement ; voir
  [plus bas](#service-configuration-overrides)). Elles s'appliquent au prochain
  redémarrage.
- **Buckets** et **Identifiants** (stockage S3 uniquement ; voir
  [Stockage S3 (versitygw)](#s3-storage-versitygw)).

Dans une fenêtre étroite, la liste devient un tableau (version, port, état,
détails) et l'inspecteur s'ouvre en tiroir quand vous cliquez sur une ligne.

<ThemedImage light="/images/services-compact-light.webp" dark="/images/services-compact-dark.webp" alt="La page Services dans une fenêtre étroite, listant les services sous forme de tableau avec version, port, état et détails" />

## Depuis la ligne de commande {#from-the-command-line}

### Gérer les services {#managing-services}

```sh
yerd service available            # versions installable for your platform
yerd service install redis 8      # download, install, and start
yerd service install postgres 17-full  # PostGIS build (see below)
yerd services                     # list everything: version, state, port

yerd service start redis        # start it now
yerd service stop redis         # stop now (auto-start unchanged; see set-autostart)
yerd service restart redis

yerd service set-port redis 6380   # change the loopback port (next start)
yerd service logs redis --lines 50 # tail the service log

yerd service set mysql max_allowed_packet 256M  # engine config directive (next start)
yerd service unset mysql max_allowed_packet     # drop it again
yerd service overrides mysql                    # what's currently set

yerd service change-version redis 8.1   # upgrade in place, keep data
yerd service uninstall redis 8          # remove binaries, keep data
yerd service uninstall redis 8 --purge  # remove binaries AND data
```

Consultez la [référence CLI des services](../reference/cli/services) pour toutes
les options.

### Mettre à jour un service {#updating-a-service}

```sh
yerd services               # the UPDATE column names a newer patch, or -
yerd service update redis   # move to the newest patch of its release line
```

`yerd service update` fait passer un moteur installé au dernier correctif publié
de sa propre ligne de versions, par exemple Redis `9.1.0` vers `9.1.5` ou
PostgreSQL `17.10` vers `17.12`. Il ne change jamais de ligne de versions (MySQL
8.4 reste en 8.4, PostgreSQL 17 en 17 ; utilisez `change-version` pour cela), et
une build PostgreSQL `full` reste une build `full`.

- Les données sont conservées : le nouveau correctif utilise le même répertoire
  de données.
- Le moteur ne redémarre sur le nouveau correctif que s'il était en cours
  d'exécution. Un moteur arrêté reste arrêté.
- Si le nouveau correctif ne démarre pas, Yerd redémarre la version précédente,
  supprime la nouvelle et affiche la raison de l'échec.

Yerd recherche de nouveaux correctifs toutes les 12 heures, en même temps que ses
vérifications PHP, Node et outils, et ne les installe jamais de lui-même. Les
correctifs MongoDB proviennent du flux de téléchargements de MongoDB, les
correctifs ClickHouse des versions publiées de ClickHouse sur GitHub, et les
correctifs Elasticsearch des téléchargements d'Elastic. Aucune mise
à jour n'est proposée pour Meilisearch, car chaque version de Meilisearch garde
son propre répertoire de données : utilisez `change-version` et reconstruisez les
index.

### Gérer les bases de données {#managing-databases}

Pour les moteurs SQL (`mysql`, `mariadb`, `postgres`), Yerd peut créer,
supprimer, lister, sauvegarder, restaurer, importer des bases de données et en
prendre des instantanés sans que vous ayez besoin d'un client séparé. Le moteur doit être en cours d'exécution.
ClickHouse (`clickhouse`) prend en charge les mêmes commandes sauf `import`, avec
des archives `.zip` au lieu de dumps SQL (voir [ClickHouse](#clickhouse-databases)).

```sh
yerd db create mysql my_app
yerd db list mysql
yerd db backup mysql my_app ./my_app.sql.gz   # gzip dump (plain SQL without .gz)
yerd db restore mysql my_app ./my_app.sql.gz  # snapshot, drop, recreate, replay (asks first)
yerd db import mysql other ./dump.sql         # create if missing, never drops
yerd db snapshot create mysql my_app before-upgrade
yerd db snapshot list mysql my_app
yerd db drop mysql my_app
```

Les noms de bases de données sont validés selon une liste stricte de caractères
autorisés (lettres, chiffres et tirets bas ; doit commencer par une lettre ou
`_` ; 63 caractères au maximum), pour que le SQL généré soit à l'abri des
injections. Les bases de données internes du moteur sont protégées et ne
peuvent pas être supprimées. `backup` écrit dans un fichier temporaire puis le
renomme de façon atomique, pour qu'un dump raté n'écrase jamais un dump
existant. `restore` remplace la base de données, il demande donc une
confirmation (passez `--yes` dans les scripts) et enregistre l'état actuel dans
un instantané sans nom avant toute suppression (`--no-snapshot` l'ignore).
`import` ne supprime jamais la
base, mais les instructions `DROP` ou `CREATE` du fichier s'exécutent tout de
même. Les instantanés sont des exports gzip stockés sous
`<data>/snapshots/<service>/<database>/` (un nom contenant d'autres caractères
que des minuscules, des chiffres et `_` est stocké encodé en hexadécimal sous la
forme `x-<hex>`, ou `h-<sha256>` si c'était trop long) ; les 10 instantanés sans
nom les plus récents de chaque base sont conservés (configurable, et
l'instantané de sécurité d'une restauration compte dans ce nombre), les
instantanés nommés ne sont jamais élagués, et une restauration n'élague jamais
l'instantané à partir duquel elle restaure. Consultez la [référence CLI des bases
de données](../reference/cli/db) pour les détails.

Pour parcourir une base de données dans [Adminer](./tooling#adminer), exécutez
`yerd adminer open mysql my_app` : votre navigateur s'ouvre, déjà connecté.

## Stockage S3 (versitygw) {#s3-storage-versitygw}

Le service `versitygw` est un stockage d'objets local compatible S3 pour le code
qui communique avec Amazon S3 - le disque `s3` du système de fichiers de
Laravel, les SDK AWS ou tout autre client S3. Il exécute la
[Versity S3 Gateway](https://github.com/versity/versitygw) avec son backend
POSIX : chaque bucket est un simple dossier et chaque objet un simple fichier
dans le répertoire de données du service.

```sh
yerd service available                  # find the published versitygw version
yerd service install versitygw 1.7.0    # download, generate keys, start
yerd s3 create-bucket user-uploads
yerd s3 creds --show-secret             # endpoint + keys for your .env
```

| | |
|---|---|
| Point de terminaison | `http://127.0.0.1:7070` (modifiable avec `yerd service set-port versitygw <port>`) |
| Région | `us-east-1` |
| Adressage | Style chemin (`http://127.0.0.1:7070/<bucket>/<key>`) |
| Buckets sur le disque | `<data>/services/versitygw/data/<bucket>/` |
| Clés d'accès | `<state>/services/versitygw/credentials` |

`<data>` vaut `~/Library/Application Support/io.yerd.Yerd` sur macOS et
`~/.local/share/yerd` sur Linux ; `<state>` vaut `~/Library/Application
Support/io.yerd.Yerd` sur macOS et `~/.local/state/yerd` sur Linux. La
passerelle n'écoute que sur `127.0.0.1` et ne sert ni interface web ni port
d'administration.

### Clés d'accès {#access-keys}

Yerd génère une clé d'accès (`yerd_` suivi de 10 lettres et chiffres) et une clé
secrète de 40 caractères la première fois qu'il démarre la passerelle, ou la
première fois que vous les demandez avec `yerd s3 creds`. Elles sont écrites
dans le fichier `credentials` ci-dessus, lisible uniquement par votre
utilisateur (mode `0600`), et transmises à la passerelle via son environnement -
elles n'apparaissent jamais dans `yerd.toml`, sur la ligne de commande d'un
processus ni dans un journal. La même paire est réutilisée à chaque démarrage,
redémarrage et changement de version.

`yerd s3 creds` affiche le point de terminaison et la clé d'accès ; ajoutez
`--show-secret` pour inclure la clé secrète. Si vous modifiez le fichier à la
main et le cassez, Yerd refuse de démarrer la passerelle et nomme le fichier
plutôt que de renouveler les clés en silence : supprimez-le et redémarrez
`versitygw` pour générer une nouvelle paire.

### Connecter une app Laravel {#connect-a-laravel-app}

Le pilote S3 de Laravel nécessite l'adaptateur Flysystem :

```sh
composer require league/flysystem-aws-s3-v3 "^3.0"
```

Faites ensuite pointer le disque `s3` vers Yerd :

```ini
FILESYSTEM_DISK=s3
AWS_ACCESS_KEY_ID=yerd_7Kq2XH9PmA
AWS_SECRET_ACCESS_KEY=your_secret_key
AWS_DEFAULT_REGION=us-east-1
AWS_BUCKET=user-uploads
AWS_ENDPOINT=http://127.0.0.1:7070
AWS_USE_PATH_STYLE_ENDPOINT=true
```

`AWS_USE_PATH_STYLE_ENDPOINT=true` est obligatoire : un hôte
`<bucket>.127.0.0.1` ne se résout pas. Yerd ne crée pas les buckets pour vous :
créez d'abord celui que vous indiquez dans `AWS_BUCKET`.

### Gérer les buckets {#managing-buckets}

Les commandes [`yerd s3`](../reference/cli/s3) listent, créent et suppriment
des buckets et affichent le nombre d'objets et la taille d'un bucket. Elles
communiquent avec la passerelle via l'API S3, donc versitygw doit être **en
cours d'exécution** ; une passerelle arrêtée renvoie
`start S3 (versitygw) first`. Supprimer un bucket supprime d'abord chaque objet
qu'il contient, un par un, donc un bucket contenant beaucoup d'objets prend un
certain temps.

Dans l'application de bureau, l'inspecteur S3 contient trois cartes :

- **Buckets** : **Nouveau bucket** (le nom est vérifié pendant la saisie), un
  filtre, et une ligne par bucket avec son nombre d'objets et sa taille, plus un
  total en pied de carte. Le menu `···` de chaque ligne propose **Utiliser pour
  la connexion** et **Supprimer le bucket**, qui se confirme dans la ligne
  elle-même. Quand la passerelle est arrêtée, la carte l'indique et propose
  **Démarrer S3** ; vos buckets restent sur le disque.
- **Connecter une app Laravel** : le bloc `.env` ci-dessus avec un sélecteur de
  bucket. La clé secrète est masquée à l'écran ; **Copier pour .env** la copie
  en entier.
- **Identifiants** : le point de terminaison, la clé d'accès et la clé secrète,
  chacun avec un bouton de copie. La clé secrète reste masquée jusqu'à ce que
  vous l'affichiez.

### Désinstallation {#uninstalling}

`yerd service uninstall versitygw <version>` (ou **Désinstaller** dans
l'inspecteur) supprime le binaire et conserve vos buckets et vos clés d'accès,
qu'une réinstallation retrouve donc. `--purge` (*Supprimer aussi les buckets
stockés* dans l'application) supprime aussi chaque bucket et le fichier
`credentials` ; l'installation suivante génère de nouvelles clés, donc mettez à
jour tout `.env` qui utilisait les anciennes. Si une autre version installée de
versitygw utilise encore les mêmes buckets, la purge est refusée et rien n'est
supprimé.

::: info Exigences du système de fichiers
Le backend POSIX stocke les métadonnées des objets dans des attributs étendus,
donc le répertoire de données doit se trouver sur un système de fichiers qui
prend en charge les xattrs utilisateur (APFS, ext4, btrfs et XFS les prennent
tous en charge ; certains tmpfs et montages réseau non). Sinon, la passerelle
ne démarre pas et `yerd service logs versitygw` indique pourquoi.
:::

## Commandes clientes dans votre PATH {#client-commands-on-your-path}

Quand un moteur est installé, Yerd place les clients en ligne de commande
fournis par son build dans `{data}/bin`, le même répertoire que les commandes
gérées `php` et `composer` :

| Service | Commandes |
|---|---|
| MySQL | `mysql`, `mysqldump` |
| MariaDB | `mariadb`, `mariadb-dump` |
| PostgreSQL | `psql`, `pg_dump`, `pg_dumpall`, `pg_restore`, `createdb` |
| Redis (Valkey) | `valkey-cli` |
| MongoDB | `mongosh` |
| ClickHouse | `clickhouse-client` |

Chaque commande exécute le client de la version que Yerd fait tourner : la
version configurée si elle est installée, sinon la version installée la plus
récente. Changer ou mettre à niveau la version d'un service ne nécessite aucune
nouvelle liaison, et désinstaller la dernière version d'un moteur supprime ses
commandes. Exécutez `yerd path install` une fois pour ajouter `{data}/bin` à
votre `PATH`.

Par défaut, les clients se connectent à l'instance de Yerd :

- **MySQL / MariaDB** se connectent via le socket Unix de Yerd (le shim définit
  `MYSQL_UNIX_PORT`), ils fonctionnent donc sur n'importe quel port.
- **PostgreSQL** reçoit `PGHOST=127.0.0.1`, `PGPORT` réglé sur le port du
  service, et `PGUSER=postgres` (le superutilisateur créé par Yerd), sauf si
  vous indiquez vous-même un hôte (`-h`, une chaîne de connexion `host=` ou
  `service=`, une URI avec un hôte, ou `PGHOST`/`PGHOSTADDR`/`PGSERVICE` dans
  votre environnement), auquel cas aucun d'eux n'est ajouté.
- **Valkey** reçoit `-p <port>` quand le service n'est pas sur le port par
  défaut 6379.
- **mongosh** reçoit `--port <port>` quand le service n'est pas sur le port par
  défaut 27017, sauf si vous indiquez vous-même un serveur (`--host`, `--port`,
  ou une URI `mongodb://`, une URI `mongodb+srv://` ou une adresse
  `host:port/db` comme premier argument qui n'est ni une option ni un script
  `.js`/`.mongodb`). La valeur qui suit une option comme `--eval`, `--file` ou
  `--password` n'est jamais lue comme une adresse, donc
  `mongosh --eval 'db.t.find({a: 1})'` atteint toujours le port de Yerd.
  `--nodb` désactive aussi le port. Il reçoit également les réglages du
  [proxy sortant](./corporate-networks) de Yerd, puisqu'il peut joindre des
  serveurs distants.
- **clickhouse-client** reçoit `--host 127.0.0.1 --port <port natif>` (9000 par
  défaut), sauf si vous indiquez vous-même un serveur avec `--host`, `-h`,
  `--port` ou `--connection`. Le texte qui suit `--query` ou `-q` n'est jamais lu
  comme une option, donc `clickhouse-client --query 'SELECT 1'` atteint toujours
  l'instance de Yerd.

Vos propres réglages l'emportent toujours : une option `-h`, `-S` ou
`--protocol` explicite, un `host` ou un `socket` dans la section `[client]` de
`~/.my.cnf`, un `-U`/`--username` Postgres ou un utilisateur dans une chaîne de
connexion ou une URI, ou vos propres `MYSQL_UNIX_PORT`, `PGHOST`, `PGPORT` ou
`PGUSER`. Notez que pointer un client MySQL/MariaDB vers TCP (avec `-h` ou
`MYSQL_HOST`) désactive le socket par défaut ; un port autre que celui par
défaut nécessite alors aussi `-P` ou `MYSQL_TCP_PORT`.

Les mots de passe ne sont jamais injectés. MySQL et MariaDB prennent
l'utilisateur comme d'habitude, tandis que Postgres se connecte à l'instance de
Yerd en tant que superutilisateur `postgres`, sauf si vous passez `-U` ou
définissez `PGUSER` :

```sh
mysql -u root my_app
mysqldump -u root my_app > my_app.sql
psql my_app
valkey-cli ping
mongosh --eval 'db.runCommand({ ping: 1 })'
clickhouse-client --query 'SELECT version()'
```

Si vous avez créé un rôle Postgres correspondant à votre nom d'utilisateur
système et comptiez sur une connexion par défaut avec ce rôle, exportez `PGUSER`
avec ce nom pour continuer ainsi.

::: warning Masquage d'autres clients
Une fois `{data}/bin` dans votre `PATH`, les `mysql`, `psql` et autres de Yerd
sont prioritaires sur les clients installés autrement (par exemple avec
Homebrew) partout où `{data}/bin` vient en premier.
:::

## Configuration {#configuration}

Les services installés sont enregistrés dans votre
[fichier de configuration](../reference/configuration) sous des tables
`[services.<id>]` par service, chacune portant la `version` épinglée, le `port`
et un indicateur `enabled` (si le démon le démarre au lancement ; voir
`yerd service set-autostart`) :

```toml
[services.redis]
version = "8"
port = 6379
enabled = true
```

Vous n'avez normalement pas à modifier ceci à la main - passez par la CLI (ou
l'[application de bureau](./desktop-app)), qui garde la configuration et les
processus en cours synchronisés. Vos propres directives de moteur se trouvent à
côté, dans une sous-table `[services.<id>.overrides]` ; voir
[Surcharges de configuration des services](#service-configuration-overrides)
ci-dessous.

### Démarrage automatique {#auto-start-on-boot}

Le démon démarre automatiquement **chaque service dont le démarrage automatique
(`enabled`) est activé** à son lancement (en arrière-plan, pour qu'un démarrage
à froid lent d'une base de données ne retarde jamais le proxy ni le DNS). Le
démarrage automatique d'un moteur est activé par défaut dès que Yerd enregistre
des réglages pour lui (ajout ou installation, premier démarrage, ou changement
de port ou de surcharges), sauf si vous l'avez ajouté avec
`yerd service add --autostart off`. Les serveurs d'application par site sont
désactivés par défaut à l'ajout, mais un premier démarrage (ou tout autre
réglage enregistré) sur l'un d'eux sans entrée enregistrée l'active. `stop` ne
modifie pas ce réglage : un service arrêté ne revient au prochain démarrage du
démon que si son démarrage automatique est activé. Pour en garder un arrêté,
lancez `yerd service set-autostart <id> off`.

::: tip MySQL et MariaDB partagent le port 3306
Un seul peut écouter sur `3306` à la fois. Si les deux sont installés, le
premier à se lier au port l'emporte et l'autre journalise une erreur non fatale
« port in use » et reste arrêté. Utilisez un seul moteur SQL, ou attribuez à
l'un d'eux un `port` différent.
:::

## Surcharges de configuration des services {#service-configuration-overrides}

Yerd possède le fichier de configuration de chaque moteur qui en utilise un et
**le régénère à chaque démarrage** - c'est ce qui garde le port, le répertoire
de données, le socket, le chemin du journal et l'écoute limitée au bouclage en
phase avec le reste de Yerd. L'inconvénient était que toute directive ajoutée à
la main dans ce fichier disparaissait au démarrage suivant du service.

Ce n'est plus le cas. Chaque moteur doté d'un fichier de configuration lit
désormais deux fichiers supplémentaires depuis un répertoire `conf.d/` voisin,
et tous deux sont lus **après** les réglages de Yerd :

```text
<state>/services/mysql/
├─ mysql.conf                # generated by Yerd on every start - don't edit
└─ conf.d/
   ├─ 10-yerd.cnf            # your `yerd service set` overrides - regenerated on every start
   └─ 50-local.cnf           # yours - created once, never rewritten
```

`<state>` vaut `~/Library/Application Support/io.yerd.Yerd` sur macOS et
`~/.local/state/yerd` sur Linux. L'extension est `.cnf` pour MySQL/MariaDB,
`.xml` pour ClickHouse, `.yml` pour Elasticsearch et `.conf` pour PostgreSQL et
Redis, car la directive d'inclusion de MySQL ne lit que les fichiers `*.cnf`.

La configuration générée se termine par l'inclusion native du moteur :
`!includedir` pour MySQL/MariaDB, `include_dir` pour PostgreSQL et - comme
Redis/Valkey n'a pas de forme répertoire - deux lignes `include` explicites
qui nomment les deux fichiers dans l'ordre. Chacune de ces inclusions lit ses
fichiers en dernier et dans l'ordre des noms, d'où vient la priorité.
ClickHouse n'a besoin d'aucune ligne d'inclusion : il fusionne de lui-même chaque
`conf.d/*.xml` situé à côté de sa configuration, dans l'ordre des noms.
Elasticsearch n'a aucune directive d'inclusion : Yerd copie donc les deux
fichiers dans l'`elasticsearch.yml` qu'il génère, après ses propres réglages
(voir [Elasticsearch](#elasticsearch-overrides)).

**Priorité :** `50-local` l'emporte sur `10-yerd`, qui l'emporte sur les valeurs
par défaut de Yerd.
Elasticsearch fait exception : il refuse de démarrer quand un réglage apparaît
deux fois, si bien qu'un réglage ne doit figurer que dans l'un des deux fichiers
(voir [Elasticsearch](#elasticsearch-overrides)).

::: info Moteurs pris en charge
`mysql`, `mariadb`, `postgres`, `redis`, `clickhouse` et `elasticsearch`
(ClickHouse n'accepte que des réglages serveur de premier niveau ; voir
[ClickHouse](#clickhouse-overrides) ; pour Elasticsearch, voir
[Elasticsearch](#elasticsearch-overrides)).
Meilisearch, MongoDB et S3 (versitygw) prennent leurs réglages dans des options de ligne de commande et des
variables d'environnement plutôt que dans un fichier de configuration, ils
refusent donc avec `does not support configuration overrides` (il en va de même
pour les serveurs d'application par site comme Reverb). Dans l'application de
bureau, la carte **Surcharges de configuration** n'apparaît tout simplement pas
pour eux.
:::

### Définir une surcharge {#setting-an-override}

Le cas courant - reproduire les réglages du serveur MySQL de production sur
lequel votre application tourne réellement :

```sh
yerd service set mysql max_allowed_packet 256M
yerd service set mysql max_connections 500
yerd service set mysql sql_mode STRICT_TRANS_TABLES,NO_ZERO_DATE

yerd service overrides mysql
#   max_allowed_packet = 256M
#   max_connections = 500
#   sql_mode = STRICT_TRANS_TABLES,NO_ZERO_DATE

yerd service restart mysql
```

`yerd service unset mysql sql_mode` en supprime une. Chaque surcharge est
stockée dans `yerd.toml` (elle survit donc à un redémarrage, à une mise à
niveau et à un `change-version`) et rendue dans `10-yerd.cnf` à chaque
démarrage. L'application de bureau offre la même chose dans la carte
**Surcharges de configuration** de l'inspecteur d'un service.

::: warning Redémarrez pour appliquer
Définir une surcharge ne redémarre jamais rien, exactement comme
`yerd service set-port`. Le moteur la prend en compte au prochain démarrage -
exécutez `yerd service restart <service>` quand vous êtes prêt.
:::

### Quel fichier modifier ? {#which-file-should-i-edit}

| Ce que vous voulez | Où le mettre |
|---|---|
| Une directive avec un nom et une valeur - `max_connections`, `maxmemory`, `work_mem` | `yerd service set`, qui la rend dans `10-yerd.<ext>` |
| Des commentaires, des blocs groupés, de longs blocs, ou tout ce que vous voulez garder formaté à votre façon | votre éditeur, dans `conf.d/50-local.<ext>` |
| Le port, le répertoire de données, le socket, le fichier pid, le chemin du journal ou l'écoute sur le bouclage | nulle part - Yerd les gère (utilisez `yerd service set-port` pour le port) |

`50-local.<ext>` est créé une seule fois, sous forme d'ébauche entièrement
commentée qui explique les règles, et **n'est jamais réécrit** - il vous
appartient, donc ce que vous y mettez survit à chaque redémarrage. Il est lu en
dernier, il l'emporte donc aussi sur tout ce qui est défini avec
`yerd service set`. Si vous le supprimez, Yerd recrée l'ébauche au démarrage
suivant.

Les directives que Yerd gère lui-même sont rejetées quand vous les définissez
via `yerd service set` ou l'application de bureau, avec une indication nommant
la commande qui les gère :

```sh
yerd service set mysql port 3307
# error: port is managed by Yerd: the port is managed with `yerd service set-port <service>`
```

La vérification ignore la casse pour tous les moteurs, et ne distingue pas `-`
de `_` pour MySQL/MariaDB, donc `Bind_Address` est intercepté tout comme
`bind-address` - les moteurs eux-mêmes sont aussi tolérants, et une surcharge
qui passerait au travers pourrait lever l'écoute limitée au bouclage.

`50-local.<ext>` est un autre cas. Yerd ne réécrit jamais ce fichier et le
moteur le lit directement, donc rien ne peut *refuser* ce que vous y mettez :
une directive réservée qui s'y trouve prend bel et bien effet. `yerd doctor`
sert de filet de sécurité, en signalant chacune avec le fichier, la ligne et la
même indication :

```sh
yerd doctor
# ⚠ Service override needs attention
#     …/services/mysql/conf.d/50-local.cnf line 20: bind-address - this directive
#     is managed by Yerd: Yerd pins this service to loopback
```

Exécutez-le après une modification à la main. C'est un avertissement, pas un
blocage : une directive qui lève l'écoute limitée au bouclage restera en
vigueur jusqu'à ce que vous la supprimiez et redémarriez.

::: tip Certaines directives s'accumulent au lieu de remplacer
La règle du dernier gagnant vaut pour les directives scalaires ordinaires.
Quelques-unes sont cumulatives : `plugin-load-add` de MySQL et `save` /
`client-output-buffer-limit` de Redis **s'ajoutent** à la valeur de Yerd au lieu
de la remplacer. Et dans PostgreSQL, tout ce qui est écrit par `ALTER SYSTEM`
atterrit dans `postgresql.auto.conf`, qui est lu après toutes les inclusions et
l'emporte donc sur les deux fichiers. Les commentaires de l'ébauche
`50-local.<ext>` rappellent cette mise en garde pour le moteur concerné.
:::

### Se tromper de directive {#getting-a-directive-wrong}

Yerd vérifie la **forme** d'un nom et d'une valeur - un nom commence par une
lettre ou `_` et n'utilise que des lettres, des chiffres, `.`, `_` et `-` ; une
valeur ne contient ni caractères de contrôle, ni `;`, ni `#`, et reste sous 512
octets. Il ne vérifie pas le sens : Yerd ne possède pas de table de toutes les
directives de tous les moteurs, donc une directive bien formée que le moteur ne
reconnaît pas est acceptée ici et rejetée là-bas.

La plupart des moteurs refusent purement et simplement de démarrer avec une
option inconnue, et le signalent lors de l'analyse du fichier. Si un redémarrage
échoue après une surcharge, l'erreur contient donc la fin du journal du moteur
et le chemin du fichier à modifier à la main :

```sh
yerd service restart mysql
# error: mysql crashed repeatedly (last exit: exit status 1)
# last lines of the service log:
# [ERROR] [MY-000067] unknown variable 'max_allowd_packet=256M'
# check ~/Library/Application Support/io.yerd.Yerd/services/mysql/conf.d/50-local.cnf and `yerd service logs mysql`
```

Le message nomme toujours le fichier à modifier à la main, puisque c'est celui
que Yerd ne peut pas inspecter pour vous. Si la ligne fautive vient plutôt de
`yerd service set`, `yerd service overrides mysql` liste ce qui est défini ;
supprimez-la avec `yerd service unset` et redémarrez de nouveau.

`yerd doctor` lit aussi `50-local.<ext>` pour chaque moteur qui prend en charge
les surcharges et émet un avertissement pour chaque ligne qui nomme une
directive gérée par Yerd ou qui n'est pas du tout une directive, avec le
fichier et le numéro de ligne. Il ne modifie jamais le fichier - celui-ci vous
appartient, et c'est tout l'intérêt.

## MongoDB {#mongodb}

Le service `mongodb` exécute **MongoDB Community Server** sur
`127.0.0.1:27017`, avec le shell `mongosh` dans votre PATH.

```sh
yerd service available               # MongoDB's current patch of each release line
yerd service install mongodb 8.0.38  # download, verify, install and start
mongosh                              # connects to Yerd's instance
```

::: info Licence : SSPL, téléchargé depuis MongoDB
MongoDB Community Server est distribué par MongoDB, Inc. sous la
[Server Side Public License (SSPL)](https://www.mongodb.com/legal/licensing/server-side-public-license).
Yerd n'héberge ni ne redistribue rien pour lui : chaque installation télécharge
les archives officielles et non modifiées de MongoDB directement depuis les
serveurs de MongoDB (`fastdl.mongodb.org` pour le serveur,
`downloads.mongodb.com` pour `mongosh`), en passant par les réglages du
[proxy sortant](./corporate-networks) de Yerd, et vérifie chacune avec le
SHA-256 publié par MongoDB avant de la décompresser. Si le `mongosh` le plus
récent échoue à cette vérification (le flux de MongoDB a déjà indiqué un
mauvais condensat pour une nouvelle version), Yerd essaie jusqu'à deux versions
plus anciennes de `mongosh` au lieu de sauter la vérification ; une archive de
serveur qui échoue arrête l'installation. Un avis d'une ligne le signale quand
vous installez MongoDB : la CLI l'affiche pour `install`, `change-version` et
`add`, l'application de bureau l'affiche dans la boîte de dialogue **Ajouter un
service**, et `yerd init` l'ajoute à la sortie de l'application.
:::

<ThemedImage light="/images/services-add-mongodb-light.webp" dark="/images/services-add-mongodb-dark.webp" alt="La boîte de dialogue Ajouter un service avec MongoDB choisi, la version 8.0.38, le port 27017, Démarrer avec Yerd activé et l'avis de licence SSPL en dessous" />

### Versions {#versions}

La liste des versions provient du flux de téléchargements de MongoDB, qui ne
liste que le **correctif actuel de chaque branche de versions** (par exemple
`8.0.38`, `7.0.48`). Dès que MongoDB publie `8.0.39`, `8.0.38` ne peut plus être
installé à neuf. Une copie que vous avez déjà continue de tourner, et satisfait
toujours un épinglage `.yerd.toml` qui lui correspond, car les versions
installées sont vérifiées avant le flux. En CLI, `install`, `change-version` et
`add` prennent une version exacte issue de `yerd service available` ; un
préfixe comme `8` n'y est pas résolu. Dans [`.yerd.toml`](./project-file),
épinglez plutôt un préfixe :

```toml
[services]
mongodb = "8"   # or "8.0"
```

Quand aucune version correspondante n'est installée, il se résout vers la
version correspondante la plus récente proposée par le flux. Les branches sans
build pour votre plateforme sont omises (par exemple, MongoDB 6.0 n'a pas de
build macOS dans le flux).

### Build choisi par Yerd {#which-build-yerd-picks}

- **macOS** : le build `arm64` ou `x86_64` adapté à votre Mac.
- **Linux** : Yerd lit `/etc/os-release` et utilise le build MongoDB de votre
  distribution et de sa version quand le flux en propose un : Ubuntu, Debian,
  RHEL et ses recompilations (CentOS, Rocky, AlmaLinux, Oracle Linux), Amazon
  Linux et SUSE. Pour les hôtes de la famille RHEL, il choisit le build `rhel`
  le plus proche qui ne soit pas plus récent que votre version mineure. Si tous
  les builds `rhel` de votre majeure sont plus récents que votre mineure (par
  exemple seulement `rhel93` sur un hôte RHEL 9.1), il prend le plus bas pour
  cette majeure, qui peut exiger des bibliothèques système plus récentes que
  les vôtres. Sur Ubuntu 22.04 ou plus récent et Debian 12 ou plus récent sans
  build dédié, sur les dérivées comme Linux Mint, et sur toute autre
  distribution (Arch, Fedora, ...), il se rabat sur le **build Ubuntu 22.04**,
  ou sur le plus ancien build Ubuntu plus récent proposé par la branche.
- **Pas de solution de repli** : RHEL et ses recompilations, Amazon Linux, SUSE,
  Ubuntu avant 22.04 et Debian avant 12 n'obtiennent jamais le build Ubuntu,
  car il exige une glibc plus récente et OpenSSL 3, qu'ils ne fournissent pas.
  Une branche que MongoDB ne compile pas pour votre version n'est tout
  simplement pas proposée.

::: warning Le repli Ubuntu nécessite OpenSSL 3 et libcurl
Les builds Linux de MongoDB sont liés à l'OpenSSL et au libcurl du système. Le
repli Ubuntu nécessite que **OpenSSL 3** (`libssl.so.3`) et **libcurl** soient
installés. S'ils manquent, l'installation réussit mais `mongod` ne démarre pas,
et `yerd service logs mongodb` affiche l'erreur du chargeur.
:::

Les exigences matérielles de MongoDB s'appliquent aussi : MongoDB 5.0 et
versions ultérieures nécessitent un processeur avec AVX sur x86_64, et ARMv8.2-A
sur aarch64 (un Raspberry Pi 4 ne peut pas le faire tourner).

Sur Linux, le shell est le build autonome de `mongosh`, il fonctionne donc avec
le build de serveur choisi, quel qu'il soit.

### Données et changements de version {#data-and-version-changes}

Les données se trouvent dans un répertoire par branche de versions (`data-8.0`,
`data-8.2`, `data-7.0`, ... sous `<data>/services/mongodb/`), car un répertoire
de données MongoDB est lié à sa branche. Passer à une autre branche, plus
récente ou plus ancienne, utilise le répertoire de données propre à cette
branche, qui est vide si vous ne l'avez jamais utilisée ; les données de
l'ancienne branche restent sur le disque et reviennent si vous y repassez, et la
CLI comme l'application de bureau le signalent lors du changement. Yerd ne
migre pas les données entre branches et ne touche pas à
`featureCompatibilityVersion` ; utilisez `mongodump` et `mongorestore` (MongoDB
Database Tools, à installer séparément) pour transférer les données. Un
correctif plus récent de la même branche conserve les données.

`yerd service uninstall mongodb <version>` conserve le répertoire de données ;
`--purge` supprime le répertoire de données de cette branche, sauf si une autre
version installée de la même branche l'utilise encore, auquel cas la purge est
refusée et rien n'est supprimé.

MongoDB n'a pas de bases de données SQL, donc les commandes `yerd db` et la
carte **Bases de données** de l'application de bureau ne s'y appliquent pas :
MongoDB crée une base de données la première fois que vous y écrivez. Il n'y a
pas d'authentification ; `mongod` n'écoute que sur `127.0.0.1`, comme tous les
autres moteurs.

### Connecter une app Laravel {#connect-a-laravel-app-1}

Laravel communique avec MongoDB via le paquet
[`mongodb/laravel-mongodb`](https://www.mongodb.com/docs/drivers/php/laravel-mongodb/),
qui nécessite l'extension PHP `mongodb`. Yerd ne fournit pas cette extension :
compilez ou installez `mongodb.so` (par exemple avec PECL) et chargez-la dans
une version de PHP avec [`yerd php ext add`](./php-versions#custom-extensions) :

```sh
yerd php ext add 8.4 /path/to/mongodb.so
composer require mongodb/laravel-mongodb
```

Le `config/database.php` par défaut de Laravel n'a pas de connexion `mongodb`,
ajoutez-en donc une qui lit les deux variables ci-dessous :

```php
'connections' => [
    // ...
    'mongodb' => [
        'driver' => 'mongodb',
        'dsn' => env('MONGODB_URI', 'mongodb://127.0.0.1:27017'),
        'database' => env('MONGODB_DATABASE', 'laravel'),
    ],
],
```

Faites ensuite pointer Laravel vers l'instance de Yerd (la carte **Connecter**
de l'application de bureau affiche ce bloc avec votre port) :

```ini
DB_CONNECTION=mongodb
MONGODB_URI=mongodb://127.0.0.1:27017
MONGODB_DATABASE=your_database
```

<ThemedImage light="/images/services-mongodb-light.webp" dark="/images/services-mongodb-dark.webp" alt="MongoDB 8.0.38 sélectionné sur la page Services, son inspecteur affichant l'adresse 127.0.0.1:27017 et la carte Connecter avec le bloc .env de laravel-mongodb" />

## ClickHouse {#clickhouse}

Le service `clickhouse` exécute le serveur **ClickHouse**, une base de données
orientée colonnes pour l'analytique, sur `127.0.0.1` : son interface HTTP sur le
port `8123` et son protocole natif sur le port `9000`. L'installation place
`clickhouse-client` dans votre PATH.

```sh
yerd service available                     # every LTS line plus the newest stable line
yerd service install clickhouse 26.8.78.4  # download, verify, install and start
clickhouse-client --query 'SELECT version()'
```

::: info Téléchargé depuis les versions publiées de ClickHouse sur GitHub
Yerd n'héberge rien pour ClickHouse. Chaque installation télécharge la build
officielle et non modifiée de ClickHouse directement depuis ses versions publiées
sur GitHub (`api.github.com` pour la liste des versions, `github.com` et
`release-assets.githubusercontent.com` pour le téléchargement), en passant par
les réglages du [proxy sortant](./corporate-networks) de Yerd, et la vérifie
avec l'empreinte SHA-256 que GitHub publie pour elle avant de l'installer. Une
build qui échoue à cette vérification interrompt l'installation.
:::

### Versions {#clickhouse-versions}

La liste des versions propose **chaque branche LTS ainsi que la branche stable
la plus récente**, chacune à son dernier correctif (par exemple `26.3` et `26.8`
LTS et `26.12` stable). Yerd la lit sur la première page des versions publiées
de ClickHouse sur GitHub et la met en cache pendant 15 minutes. GitHub autorise
60 requêtes non authentifiées par heure depuis un même réseau ; une fois cette
limite atteinte, Yerd continue d'afficher la dernière liste mise en cache, même
si elle a plus de 15 minutes, et ne signale la limite que s'il n'a aucune liste
en cache. La première page couvre à peu près les dernières semaines de
publications : une branche sans nouveau correctif pendant cette période
disparaît donc de la liste jusqu'à son prochain correctif. Une version que vous
avez déjà continue de tourner, et ses données ne sont pas touchées.

En CLI, `install`, `change-version` et `add` prennent une version exacte issue de
`yerd service available`. Dans [`.yerd.toml`](./project-file), épinglez plutôt
une branche :

```toml
[services]
clickhouse = "26.8"
```

Chaque version installée occupe environ **770 Mo** sur macOS et **550 Mo** sur
Linux. Sur macOS, le binaire téléchargé se décompresse lui-même à sa première
exécution : Yerd l'exécute donc une fois pendant l'installation, qui a besoin
brièvement d'environ **1,7 Go** pendant ce temps.

### Ports {#clickhouse-ports}

ClickHouse écoute sur deux ports de bouclage, chacun avec son propre réglage :

- **HTTP** (`8123`) : le port du service, modifié avec
  `yerd service set-port clickhouse <port>`. Les apps Laravel et la plupart des
  bibliothèques clientes HTTP utilisent celui-ci.
- **Natif** (`9000`) : le port qu'utilisent `clickhouse-client` et les commandes
  `yerd db`, modifié avec `yerd service set-port clickhouse <port> --native`. Il
  est stocké sous `secondary_port` dans le
  [fichier de configuration](../reference/configuration#services-id).

Quand vous ajoutez ClickHouse et que `9000` est déjà occupé, Yerd choisit à la
place le prochain port libre, comme pour le port HTTP. Dans l'application de
bureau, **Modifier le port** affiche les deux. Comme tout changement de port, un
nouveau port s'applique au prochain démarrage. `yerd services` affiche les deux
ports sous la forme `8123/9000`. Les ports des protocoles MySQL et PostgreSQL de
ClickHouse ne sont jamais ouverts.

### Données et changements de version {#clickhouse-data}

Les données se trouvent dans un répertoire par branche (`data-26.3`,
`data-26.8`, ... sous `<data>/services/clickhouse/`). Passer à une autre branche,
plus récente ou plus ancienne, utilise le répertoire de données propre à cette
branche, vide sauf si vous l'avez déjà utilisée ; les données de l'ancienne
branche restent sur le disque et reviennent si vous y repassez. Yerd ne migre pas
les données d'une branche à l'autre. Un correctif plus récent de la même branche
conserve les données.

`yerd service uninstall clickhouse <version>` conserve le répertoire de données ;
`--purge` supprime le répertoire de données de cette branche.

### Mémoire {#clickhouse-memory}

Par défaut, ClickHouse se dimensionne pour un serveur ; Yerd le plafonne donc pour
un ordinateur portable :

| Réglage | Valeur par défaut de Yerd |
|---|---|
| `max_server_memory_usage` | 2 Gio (`2147483648`) |
| `mark_cache_size` | 256 Mio (`268435456`) |
| `index_mark_cache_size` | 64 Mio (`67108864`) |
| `uncompressed_cache_size` | 16 Mio (`16777216`) |

Pour lui donner plus de marge, définissez une valeur en octets et redémarrez :

```sh
yerd service set clickhouse max_server_memory_usage 4294967296
yerd service restart clickhouse
```

### Surcharges de configuration {#clickhouse-overrides}

ClickHouse accepte les [surcharges de configuration](#service-configuration-overrides)
en XML : `yerd service set` les rend dans `conf.d/10-yerd.xml`, et vos propres
modifications manuelles vont dans `conf.d/50-local.xml`. ClickHouse fusionne
lui-même les deux, dans cet ordre, après la configuration de Yerd.

`yerd service set` n'accepte que des **réglages serveur de premier niveau**,
chacun rendu sous la forme d'un élément `<name>value</name>`. Un nom à points est
refusé : `logger.level` (et tout ce qui se trouve sous `logger`) parce que Yerd
gère le journal, et tout autre, comme `merge_tree.parts_to_throw_insert`, avec
une indication de le placer plutôt dans `50-local.xml` sous forme de XML
imbriqué :

```xml
<clickhouse>
    <merge_tree>
        <parts_to_throw_insert>500</parts_to_throw_insert>
    </merge_tree>
    <profiles>
        <default>
            <max_threads>2</max_threads>
        </default>
    </profiles>
</clickhouse>
```

Les réglages de requête et d'utilisateur (`max_memory_usage`, `max_threads`, ...)
vont sous `<profiles><default>` dans `50-local.xml`, comme ci-dessus : définis au
premier niveau, ils empêchent ClickHouse de démarrer.

Yerd gère ces noms de premier niveau : `yerd service set` les refuse donc, et
`yerd doctor` avertit quand `50-local.xml` en définit un : `http_port`,
`tcp_port`, `https_port`, `tcp_port_secure`, `mysql_port`, `postgresql_port`,
`interserver_http_port`, `interserver_https_port`, `grpc_port`, `prometheus`,
`keeper_server`, `listen_host`, `interserver_listen_host`, `path`, `tmp_path`,
`user_files_path`, `format_schema_path`, `logger`, `users`, `users_config`,
`user_directories`, `include_from` et `backups`. `yerd doctor` avertit aussi
quand l'imbrication de `50-local.xml` n'est pas équilibrée.

### Bases de données et sauvegardes {#clickhouse-databases}

ClickHouse n'a ni utilisateur ni mot de passe à configurer : l'instance de Yerd a
l'utilisateur `default` avec un mot de passe vide, joignable uniquement depuis
`127.0.0.1`.

::: warning Tout programme de cette machine peut l'interroger
Le port HTTP (`8123`) est lié à `127.0.0.1` et l'utilisateur `default` n'a pas
de mot de passe : n'importe quel processus local peut donc y exécuter des
requêtes. Une page web ouverte dans votre navigateur peut aussi lui envoyer des
requêtes, car ClickHouse accepte du SQL dans le corps d'un simple POST. Ne
chargez pas de données de production ni de secrets que vous ne pouvez pas vous
permettre de perdre, et laissez ClickHouse arrêté quand vous ne l'utilisez pas.
:::

Les commandes [`yerd db`](../reference/cli/db) et la carte **Bases de données**
de l'application de bureau listent, créent et suppriment les bases ClickHouse.
`system`, `information_schema` et `INFORMATION_SCHEMA` sont masquées. `default`
est listée, mais ne peut être ni supprimée ni écrasée par une restauration (vous
pouvez en prendre un instantané ou la sauvegarder). Les noms qui se terminent
par `__yerd_old` sont réservés aux restaurations et refusés à la création comme
à la restauration ; une `<name>__yerd_old` laissée par une restauration
interrompue est listée comme n'importe quelle autre base et peut être supprimée
normalement.

Les instantanés, les sauvegardes dans un fichier et les restaurations depuis un
fichier utilisent les commandes `BACKUP` et `RESTORE` propres à ClickHouse : ce
sont donc des archives `.zip` plutôt que des dumps SQL :

```sh
yerd db snapshot create clickhouse app before-upgrade
yerd db backup clickhouse app ./app.zip
yerd db restore clickhouse app2 ./app.zip   # any Yerd archive restores under any name
```

Une restauration remplace la base après avoir enregistré un instantané de son
état actuel, comme pour les moteurs SQL. Yerd renomme la base existante en
`<name>__yerd_old`, restaure l'archive sous le vrai nom, puis supprime
l'ancienne copie. Si ClickHouse refuse l'archive ou si la restauration échoue,
Yerd supprime la copie partielle et redonne son nom à l'ancienne base. Si ce
renommage échoue (par exemple parce qu'une base nommée `<name>` existe de
nouveau), l'ancienne base reste sous le nom `<name>__yerd_old` et l'erreur la
nomme. Une restauration refuse de réutiliser une base `<name>` existante : une
base qui existe déjà sous ce nom au moment où la restauration la crée n'est pas
touchée, mais une base créée par un autre client juste entre une restauration
échouée et le nettoyage de Yerd peut encore être supprimée ; ne créez donc pas
`<name>` pendant sa restauration. Une restauration d'instantané (depuis
l'application de bureau ou avec `yerd db snapshot restore`) s'exécute comme un
job, et si la suppression de `<name>__yerd_old` échoue, le journal du job
affiche un avertissement. Une restauration depuis un fichier
(**Restaurer depuis un fichier…** dans l'application de bureau ou
`yerd db restore`) n'a pas de journal de job : elle signale quand même un succès
et l'échec n'apparaît que dans le journal du daemon. Après une restauration
depuis un fichier, vérifiez donc dans la liste des bases (ou avec
`yerd db list`) qu'il ne reste pas de `<name>__yerd_old`. Si une
`<name>__yerd_old` existe déjà (une restauration annulée la nomme dans son
avertissement), la restauration suivante de `<name>` est refusée avant tout
instantané ; sauvegardez-la avec `yerd db backup` si vous avez besoin de ses
données, puis supprimez-la avec `yerd db drop` avant de réessayer. Une base dont
le moteur ne peut pas être renommé (comme `Memory`) ne peut pas être écrasée par
une restauration, et rien n'est modifié. Une restauration n'accepte que les
archives `.zip` produites par la sauvegarde ou l'instantané ClickHouse de Yerd :
toute autre archive zip, comme un `BACKUP` ClickHouse fait en dehors de Yerd,
est refusée avant que la base ne soit touchée. Il n'y a pas d'import `.sql`
(`yerd db import` refuse ClickHouse), et [Adminer](./tooling#adminer) n'ouvre
pas les bases ClickHouse.

### Connecter une app Laravel {#clickhouse-laravel}

Laravel n'a pas de pilote ClickHouse intégré : vous communiquez donc avec lui via
le paquet client ClickHouse de votre choix. La carte **Connecter** de
l'application de bureau affiche un bloc générique pour l'interface HTTP, avec la
base de données que vous choisissez :

```ini
CLICKHOUSE_HOST=127.0.0.1
CLICKHOUSE_PORT=8123
CLICKHOUSE_USERNAME=default
CLICKHOUSE_PASSWORD=
CLICKHOUSE_DATABASE=default
```

Consultez la documentation de votre paquet pour connaître les noms de variables
qu'il lit.

## Elasticsearch {#elasticsearch}

Le service `elasticsearch` exécute **Elasticsearch** sous forme de cluster à un
seul nœud sur `127.0.0.1:9200`. Connectez-vous avec n'importe quel client
Elasticsearch à `http://127.0.0.1:9200`. Yerd n'installe pour vous ni pilote
Laravel Scout ni client PHP, et Elasticsearch n'a pas de client en ligne de
commande à placer dans votre PATH.

```sh
yerd service available                        # the newest 9.x and the newest 8.19.x
yerd service install elasticsearch 9.6.0      # download, verify, install and start
curl -s http://127.0.0.1:9200/                # the node answers with its version
```

::: info Licence : Elastic License 2.0, téléchargé depuis Elastic
Elasticsearch est distribué par Elasticsearch B.V. sous la
[Elastic License 2.0](https://www.elastic.co/licensing/elastic-license).
Yerd n'héberge ni ne redistribue rien pour lui : chaque installation télécharge
l'archive officielle et non modifiée d'Elastic directement depuis les serveurs
d'Elastic (`artifacts-api.elastic.co` pour la liste des versions,
`artifacts.elastic.co` pour le téléchargement), en passant par les réglages du
[proxy sortant](./corporate-networks) de Yerd, et la vérifie avec le SHA-512
qu'Elastic publie à côté avant de la décompresser. Une archive qui échoue à
cette vérification arrête l'installation. Un avis d'une ligne le signale quand
vous installez Elasticsearch : la CLI l'affiche pour `install`,
`change-version`, `update` et `add`, l'application de bureau l'affiche dans la
boîte de dialogue **Ajouter un service**, et `yerd init` l'ajoute à la sortie
de l'application.
:::

### Versions {#elasticsearch-versions}

La liste des versions propose **la dernière 9.x publiée et la dernière 8.19.x
publiée**. Yerd lit la liste des versions d'Elastic et vérifie que le
téléchargement de chaque candidate est réellement publié pour votre plateforme
avant de la proposer : une version annoncée par Elastic mais pas encore mise en
ligne est donc ignorée au profit de la précédente. Elastic ne publie de builds
que pour **macOS sur Apple silicon** et **Linux sur x86_64 et arm64** ; il a
cessé de publier des builds pour les Mac Intel, si bien qu'Elasticsearch ne peut
pas y être installé.

En CLI, `install`, `change-version` et `add` prennent une version exacte issue de
`yerd service available`. Dans [`.yerd.toml`](./project-file), épinglez plutôt
une version majeure ou la branche 8.19 :

```toml
[services]
elasticsearch = "9"   # or "8.19"
```

Le téléchargement pèse environ **500-850 Mo** selon la version et la
plateforme, chaque version installée occupe environ **950 Mo**, et
l'installation a besoin brièvement d'environ **1,8 Go** libres tant que
l'archive et la copie décompressée coexistent.

### Sécurité {#elasticsearch-security}

::: danger La sécurité est désactivée
Yerd exécute Elasticsearch avec ses fonctions de sécurité désactivées : HTTP en
clair, sans mot de passe ni TLS, lié uniquement à `127.0.0.1`. N'importe quel
programme de cette machine peut lire et modifier chaque index. Ne transférez ni
n'exposez jamais le port `9200` (ni le port de transport) sur un réseau, et n'y
chargez pas de données de production ni de secrets.
:::

Réactiver la sécurité n'est pas pris en charge : `yerd service set` refuse tout
réglage `xpack.security.`, et `yerd doctor` avertit quand `50-local.yml` en
définit un.

### Mémoire {#elasticsearch-memory}

Par défaut, Elasticsearch dimensionne son tas JVM à la moitié de la mémoire de
la machine ; Yerd le plafonne donc à **1 Gio** (`-Xms1g` et `-Xmx1g`), soit
environ **1,5 Go** de mémoire utilisée. L'apprentissage automatique est
désactivé, si bien qu'aucun processus ML supplémentaire ne démarre, de même que
le téléchargeur de la base GeoIP : Elasticsearch n'établit donc aucune connexion
sortante de lui-même.

Pour lui donner plus de tas, ajoutez votre propre fichier à côté de celui de
Yerd dans le répertoire `jvm.options.d/` de la configuration Yerd
(`<state>/services/elasticsearch/config/jvm.options.d/`, avec `<state>` comme
dans [Surcharges de configuration des services](#service-configuration-overrides)),
par exemple `50-local.options` :

```text
-Xms2g
-Xmx2g
```

Elasticsearch lit les fichiers de ce répertoire dans l'ordre des noms et le
dernier l'emporte : `50-local.options` l'emporte donc sur le
`10-yerd-heap.options` de Yerd. Redémarrez pour appliquer :
`yerd service restart elasticsearch`. Yerd ne réécrit que son propre fichier à
chaque démarrage et ne touche jamais au vôtre. Les réglages de tas venant de
`ES_JAVA_OPTS` dans l'environnement sont ignorés.

### Données et changements de version {#elasticsearch-data}

Les données se trouvent dans un répertoire par version majeure (`data-8` et
`data-9` sous `<data>/services/elasticsearch/`). Un correctif ou une version
mineure 9.x plus récente, comme le passage de 9.5 à 9.6, conserve les données :
`yerd service update elasticsearch` la propose. Passer de 8.19 à 9.x ou
inversement utilise le répertoire de données propre à l'autre version majeure,
vide sauf si vous l'avez déjà utilisée ; les index de l'ancienne majeure
restent sur le disque et reviennent si vous y repassez, et l'application de
bureau le signale lors du changement. Elasticsearch refuse d'ouvrir des données
écrites par une version plus récente : Yerd refuse donc de passer à une version
plus ancienne de la même version majeure (par exemple de la 9.6.0 à la 9.5.9)
avant d'arrêter ou d'installer quoi que ce soit. Installez un correctif plus
récent de cette majeure, ou passez plutôt à l'autre version majeure.

Les journaux et fichiers temporaires du nœud se trouvent à côté de sa
configuration dans le répertoire d'état, jamais dans l'installation, et
`yerd service logs elasticsearch` affiche le journal du nœud.
`yerd service uninstall elasticsearch <version>` conserve le répertoire de
données ; `--purge` supprime le répertoire de données de cette version majeure,
et la purge de la dernière version installée supprime aussi le répertoire de
configuration (avec son trousseau de clés) et les journaux.

### Surcharges de configuration {#elasticsearch-overrides}

Elasticsearch accepte les [surcharges de configuration](#service-configuration-overrides)
sous forme de réglages `elasticsearch.yml`. Par exemple, pour empêcher
Elasticsearch de passer les index en lecture seule quand le disque de votre
ordinateur portable est presque plein :

```sh
yerd service set elasticsearch cluster.routing.allocation.disk.threshold_enabled false
yerd service restart elasticsearch
```

`yerd service set` les rend dans `conf.d/10-yerd.yml`, une ligne
`name: "value"` chacun, et vos propres modifications manuelles vont dans
`conf.d/50-local.yml`, où les blocs YAML imbriqués fonctionnent aussi.
Elasticsearch n'a aucune directive d'inclusion : à chaque démarrage, Yerd copie
donc les deux fichiers dans l'`elasticsearch.yml` qu'il génère, après ses
propres réglages. Chaque réglage ne peut apparaître qu'une seule fois parmi les
réglages de Yerd, `yerd service set` et `50-local.yml` : Elasticsearch refuse de
démarrer sur une clé en double, et le journal du service indique laquelle.
`50-local.yml` ne l'emporte donc pas sur une valeur de `yerd service set`
comme il le fait pour les autres moteurs : pour déplacer un réglage dans
`50-local.yml`, supprimez-le d'abord avec `yerd service unset elasticsearch <name>`
(ou dans la carte **Surcharges de configuration** de l'application de bureau).

Yerd gère ces réglages : `yerd service set` les refuse donc, et `yerd doctor`
avertit quand `50-local.yml` en définit un : `cluster.name`, `node.name`,
`path.data`, `path.logs`, `network.host`, `network.bind_host`,
`network.publish_host`, `http.host`, `http.bind_host`, `http.publish_host`,
`transport.host`, `transport.bind_host`, `transport.publish_host`,
`http.port`, `transport.port`, `discovery.type`, `discovery.seed_hosts`,
`cluster.initial_master_nodes`, `xpack.ml.enabled`,
`ingest.geoip.downloader.enabled`, tout réglage sous `xpack.security.` et
`transport.profiles.`, ainsi que les formes en éléments de liste de ces noms,
comme `http.bind_host.0`.
`yerd doctor` lit `50-local.yml` ligne par ligne et ne vérifie pas les réglages
écrits sous forme de blocs YAML imbriqués.

## PostgreSQL : builds de base et PostGIS (`full`) {#postgresql-base-and-postgis-full-builds}

PostgreSQL est livré en **deux variantes**, et vous choisissez celle que vous
installez par son libellé de version. `full` est la variante PostGIS, ajoutée à
la version sous la forme d'un libellé `<version>-full` :

| Libellé | Ce que vous obtenez | Taille compressée | Licence |
|---|---|---|---|
| `17` | Le build de base allégé. | ≈ 6,5 Mo | 100 % PostgreSQL License (permissive) |
| `17-full` | La base plus **PostGIS** et sa pile géospatiale. | ≈ 60-64 Mo | Soumis à la GPL (voir ci-dessous) |

```sh
yerd service install postgres 17        # lean base
yerd service install postgres 17-full   # PostGIS build
```

Les deux apparaissent comme des versions installables distinctes dans
`yerd service available` et dans le sélecteur de version de l'application de
bureau. Le build est téléchargé une fois par installation et mis en cache.

### Contenu de chaque build {#what-each-build-bundles}

Les deux builds fournissent les extensions contrib standard - `pg_stat_statements`,
`pg_trgm`, `citext`, `unaccent`, `hstore`, `ltree`, `btree_gin`, `btree_gist`,
`fuzzystrmatch`, `tablefunc`, `intarray`, `cube`, `earthdistance`,
`postgres_fdw`, `dblink`, `pageinspect`, `amcheck`, `pgstattuple`,
`pg_buffercache` - plus **`pgvector`** (Linux et macOS).

Le build **`full`** y ajoute la pile géospatiale et cryptographique :

- **PostGIS** avec raster et topologie : `postgis`, `postgis_raster`,
  `postgis_topology`, `postgis_tiger_geocoder`, `address_standardizer`.
- `pgcrypto`, `uuid-ossp`, `sslinfo` et `xml2`.

### La base et `full` partagent un même répertoire de données - passez librement de l'un à l'autre {#base-and-full-share-one-datadir-switch-between-them-freely}

`17` et `17-full` sont des *installations* distinctes mais **partagent un seul
répertoire de données** (les répertoires de données de Postgres sont liés à la
version majeure, et la variante `full` correspond à la même majeure). Vous
pouvez donc installer le build de base, créer des bases de données, puis
basculer avec `yerd service change-version postgres 17-full` (ou revenir)
**sans perdre vos données** - les bases de données sont conservées lors du
changement.

Une mise en garde : les objets PostGIS créés sous `full` nécessitent le `.so`
de PostGIS pour être *utilisés*. Le build de base démarre quand même sur le
répertoire de données partagé et vos tables ordinaires sont intactes, mais les
requêtes qui touchent aux types ou fonctions PostGIS ne fonctionnent que
lorsque `full` tourne - activez donc `full` avant de commencer à utiliser
PostGIS.

Comme les deux variantes partagent le répertoire de données,
`yerd service uninstall postgres <label> --purge` est refusé tant que l'autre
variante (ou une autre version de cette majeure) est encore installée, pour que
ses bases de données ne soient jamais supprimées sous ses pieds. Désinstallez
d'abord l'autre, ou désinstallez sans `--purge` pour conserver les données.

::: warning `full` est soumis à la GPL
Le build de base reste **100 % PostgreSQL License** (permissive). Le build
`full` inclut des composants GPL/LGPL - **PostGIS** est sous GPLv2 et **GEOS**
sous LGPL-2.1 (PROJ, GDAL, json-c et protobuf-c sont permissifs). N'installez
`full` que si cette licence convient à votre projet. L'avis de chaque composant
est inclus dans l'archive téléchargée (`LICENSE-postgis`, `LICENSE-geos`,
`LICENSE-proj`, `LICENSE-gdal`, etc.).
:::

La sauvegarde et la restauration sont inchangées - les deux builds fournissent
les mêmes outils `pg_dump` / `pg_restore` / `psql`, donc
[`yerd db backup` / `restore`](../reference/cli/db) fonctionnent de la même
façon. Un dump qui utilise des objets PostGIS ne se restaure que dans une cible
`full`, car ces objets nécessitent le `.so` de PostGIS.

## Windows et licence de Redis {#windows-and-redis-licensing}

[La prise en charge des services sur Windows est encore prévue](/developer/cross-platform),
avec le reste du travail sur la plateforme Windows. Sur macOS et Linux, chaque
moteur fonctionne dès aujourd'hui (sous réserve d'un build publié pour votre
architecture).

## Voir aussi {#see-also}

- [Référence CLI des services](../reference/cli/services), [référence CLI des bases de données](../reference/cli/db) et [référence CLI S3](../reference/cli/s3)
- [Versions de PHP](./php-versions) - le modèle de supervision que partagent les services
- [Référence de configuration](../reference/configuration) - les tables `[services.<id>]`
- [yerd-services](/developer/crates/yerd-services) et [yerd-supervise](/developer/crates/yerd-supervise) - les crates qui en sont à l'origine
