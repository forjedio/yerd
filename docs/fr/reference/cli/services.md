# Services {#services}

Yerd installe et supervise des moteurs locaux de base de données, de cache, de recherche et de stockage S3
sous forme de processus natifs propres à l'utilisateur, sans Docker. Chaque service est identifié par un `id` court :
`redis`, `mysql`, `mariadb`, `postgres`, `mongodb`, `clickhouse`, `meilisearch`, `elasticsearch`, `versitygw` ou, par site,
`reverb:<site>` (voir [Instances](#instances)). Le [guide Services et bases de
données](../../guide/services) détaille le modèle ; cette page est la référence
des commandes. Pour créer et gérer les bases de données *à l'intérieur* d'un moteur SQL, voir
[Bases de données](./db) ; pour les buckets à l'intérieur du stockage S3, voir [Stockage S3](./s3).

::: info Redis, c'est Valkey
L'emplacement `redis` est servi par **Valkey** (le fork sous licence BSD, compatible au niveau du protocole).
Il est affiché comme `Redis (Valkey)` et vos clients ne sont pas affectés.
:::

## Lister {#listing}

| Commande | Description |
| --- | --- |
| `yerd services` | Lister tous les services connus : version installée, état d'exécution (`running` / `stopped` / `failed`), port (ClickHouse affiche ses ports HTTP et natif sous la forme `8123/9000`), et s'il héberge des bases de données. La colonne `UPDATE` indique un correctif plus récent de la ligne de versions installée lorsqu'il est publié, sinon `-`. |
| `yerd service available` | Lister les versions installables depuis la distribution hébergée par Yerd pour votre plateforme (celles de MongoDB proviennent du flux de téléchargement de MongoDB lui-même, celles de ClickHouse de ses versions publiées sur GitHub, celles d'Elasticsearch des téléchargements d'Elastic), en signalant celles déjà installées. |

```sh
yerd services             # what's installed and running
yerd service available    # what you could install
```

## Installer et changer de version {#installing-versioning}

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd service install <SVC> <VERSION>` | Télécharger et installer une build du service, puis le démarrer et l'activer. | `yerd service install redis 8` |
| `yerd service change-version <SVC> <VERSION>` | Faire passer un service installé à une autre version. Le répertoire de données est conservé, sauf entre versions majeures de PostgreSQL et d'Elasticsearch et lignes de versions de MongoDB et de ClickHouse : chaque version majeure de PostgreSQL ou d'Elasticsearch et chaque ligne de versions de MongoDB ou de ClickHouse (`8.0`, `26.8`) a le sien, si bien qu'une nouvelle démarre à vide et que l'ancienne reste sur le disque pour pouvoir y revenir (la CLI affiche une note quand un changement de MongoDB franchit une ligne de versions). Les moteurs ne peuvent pas ouvrir des données écrites par une version plus récente : ne rétrogradez donc pas MySQL, MariaDB ni PostgreSQL ; Yerd refuse de faire passer Elasticsearch à une version plus ancienne de la même version majeure. | `yerd service change-version postgres 16.2` |
| `yerd service update <SVC>` | Faire passer un service installé au dernier correctif de sa ligne de versions, en conservant ses données. Il ne redémarre que s'il était en cours d'exécution, et si le nouveau correctif ne démarre pas, la version précédente est rétablie. Il ne change jamais de ligne de versions, et Meilisearch n'est jamais mis à jour de cette façon. Les mises à jour sont vérifiées toutes les 12 heures et jamais installées automatiquement. Voir [Mettre à jour un service](../../guide/services#updating-a-service). | `yerd service update redis` |
| `yerd service uninstall <SVC> <VERSION> [--purge]` | Supprimer une version installée. Ajoutez `--purge` pour supprimer aussi les données stockées du moteur (destructif) ; la purge est refusée, sans rien modifier, tant qu'une autre version installée utilise encore le même répertoire de données. | `yerd service uninstall mysql 8.4 --purge` |

```sh
yerd service install redis 8           # install + start + enable
yerd service change-version redis 8.1  # upgrade in place, keep data
yerd service update redis              # newest patch of the same line, keep data
yerd service uninstall redis 8         # remove binaries, keep data
yerd service uninstall redis 8 --purge # remove binaries AND data
```

::: warning `--purge` supprime les données
Sans `--purge`, la désinstallation conserve le répertoire de données, pour qu'une réinstallation ultérieure
reprenne là où vous en étiez. Avec `--purge`, les données stockées du moteur sont supprimées,
sans retour possible. Pour `versitygw`, `--purge` supprime aussi les clés d'accès
générées : une réinstallation en obtient donc de nouvelles. Une purge est refusée, sans rien modifier,
tant qu'une autre version installée du service utilise encore le même répertoire
de données ; désinstallez d'abord cette version, ou désinstallez sans `--purge`.
Désinstaller la dernière version installée d'un moteur supprime aussi ses réglages
(port, démarrage automatique, surcharges de configuration), et avec `--purge` ses journaux
et fichiers de configuration également.
:::

::: info MongoDB provient de MongoDB, sous SSPL
`mongodb` installe MongoDB Community Server directement depuis les serveurs de MongoDB ;
Yerd n'héberge rien pour lui. `install`, `change-version`, `update` et `add --type mongodb`
affichent un avis de licence SSPL d'une ligne sur stderr avant le téléchargement (sur stderr, pour que
la sortie `--json` reste propre). Seule la version corrective actuelle de chaque ligne de versions
existe, et `install`, `change-version` et `add` prennent une version exacte issue de
`yerd service available` (un préfixe comme `8` n'est pas résolu par la CLI). Pour
épingler une ligne de versions dans un projet, utilisez une table `[services]` de `.yerd.toml` avec
`mongodb = "8"`, qui se résout vers la version correspondante la plus récente. L'installation
place aussi `mongosh` dans votre PATH. Voir
[MongoDB](../../guide/services#mongodb) pour le choix de la build sous Linux et les
bibliothèques système nécessaires.
:::

::: info ClickHouse provient des versions publiées de ClickHouse sur GitHub
`clickhouse` installe la build officielle et non modifiée de ClickHouse directement depuis
ses versions publiées sur GitHub, et la vérifie avec l'empreinte SHA-256 publiée par GitHub ;
Yerd n'héberge rien pour lui. `yerd service available` propose chaque ligne LTS ainsi que
la ligne stable la plus récente, au dernier correctif de chacune, à partir d'une liste mise en
cache pendant 15 minutes (GitHub autorise 60 requêtes non authentifiées par heure). `install`,
`change-version` et `add` prennent une version exacte issue de `yerd service available` ;
dans un projet, épinglez une ligne avec `clickhouse = "26.8"` dans `.yerd.toml`. Il écoute
sur le port HTTP `8123` et le port natif `9000` (modifiez le port natif avec
`set-port --native`), et l'installation place `clickhouse-client` dans votre PATH. Voir
[ClickHouse](../../guide/services#clickhouse) pour les valeurs par défaut de mémoire, les
surcharges et les sauvegardes.
:::

::: info Elasticsearch provient d'Elastic, sous Elastic License 2.0
`elasticsearch` installe l'archive officielle et non modifiée d'Elastic directement depuis
les serveurs d'Elastic, et la vérifie avec le SHA-512 qu'Elastic publie à côté ; Yerd
n'héberge rien pour lui. `install`, `change-version`, `update` et
`add --type elasticsearch` affichent sur stderr un avis d'une ligne sur l'Elastic License 2.0
avant le téléchargement. `yerd service available` propose la dernière 9.x et la dernière
8.19.x publiées, uniquement pour macOS sur Apple silicon et Linux sur x86_64 et arm64
(Elastic ne publie plus de builds pour Mac Intel pour les versions actuelles). `install`, `change-version` et `add`
prennent une version exacte ; dans un projet, épinglez `elasticsearch = "9"` ou `"8.19"`
dans `.yerd.toml`. Il écoute sur le port `9200` avec la sécurité désactivée (HTTP en clair,
sans mot de passe) : n'exposez donc jamais ce port. Voir
[Elasticsearch](../../guide/services#elasticsearch) pour le tas, les répertoires de données
et les surcharges.
:::

::: info PostgreSQL a une variante `full` (PostGIS)
`postgres` publie deux builds par version majeure : la base allégée (`17`) et une build
PostGIS (`17-full`). Installez l'une ou l'autre par son libellé, par ex.
`yerd service install postgres 17-full`. Ce sont deux installations distinctes qui
**partagent un même répertoire de données** (épinglé à la version majeure numérique) : un `change-version`
de l'une à l'autre préserve donc vos bases de données ; voir
[PostgreSQL : builds de base et PostGIS](../../guide/services#postgresql-base-and-postgis-full-builds)
pour les listes d'extensions, le comportement du répertoire de données partagé et la position GPL de
`full`.
:::

## Cycle de vie {#lifecycle}

| Commande | Description |
| --- | --- |
| `yerd service start <SVC>` | Démarrer le service maintenant. |
| `yerd service stop <SVC>` | Arrêter le service maintenant. Le démarrage automatique n'est pas modifié, donc un moteur configuré pour démarrer avec Yerd revient au prochain démarrage du démon ; `yerd service set-autostart <SVC> off` le garde arrêté. |
| `yerd service restart <SVC>` | Redémarrer le service en cours d'exécution. |

```sh
yerd service start postgres
yerd service stop postgres
yerd service restart postgres
```

## Configuration {#configuration}

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd service set-port <SVC> <PORT> [--native]` | Définir le port de bouclage sur lequel le service écoute. S'applique au prochain démarrage ou redémarrage. `--native` définit le port du protocole natif de ClickHouse au lieu de son port HTTP ; tout autre service le refuse. | `yerd service set-port clickhouse 9100 --native` |
| `yerd service set <SVC> <KEY> <VALUE>` | Définir une directive de configuration libre pour le moteur. S'applique au prochain démarrage ou redémarrage. | `yerd service set mysql max_allowed_packet 256M` |
| `yerd service unset <SVC> <KEY>` | Supprimer une directive que Yerd surcharge, pour que la valeur par défaut du moteur s'applique de nouveau. | `yerd service unset mysql max_allowed_packet` |
| `yerd service overrides <SVC>` | Lister les directives actuellement définies pour un service (`no overrides` s'il n'y en a aucune). | `yerd service overrides mysql` |
| `yerd service logs <SVC> [--lines <N>]` | Afficher la fin du journal du service. `--lines` vaut 100 par défaut. | `yerd service logs mysql --lines 200` |

`set-port`, `set` / `unset` et `set-autostart` nécessitent que le moteur soit installé : sur un moteur sans version installée, ils sont refusés avec la commande `yerd service install` à exécuter.

```sh
yerd service set-port redis 6380
yerd service set-port clickhouse 9100 --native  # ClickHouse's native port
yerd service logs mysql              # last 100 lines
yerd service logs mysql --lines 50
```

Ports par défaut : Redis `6379`, MySQL / MariaDB `3306` (ils partagent le port, donc un seul
peut y être activé à la fois), PostgreSQL `5432`, MongoDB `27017`, ClickHouse
`8123` (HTTP) et `9000` (natif), Meilisearch `7700`, Elasticsearch `9200`. Quand vous ajoutez ClickHouse
et que `9000` est occupé, Yerd choisit le prochain port libre pour le port natif.

### Surcharges de configuration {#configuration-overrides}

`set` / `unset` / `overrides` gèrent des directives libres pour le fichier de configuration *propre* au
moteur, comme le fait `yerd php ini` pour une version de PHP. Yerd les rend
dans un fichier annexe que le moteur lit après les réglages de Yerd : une surcharge l'emporte donc :

```sh
yerd service set mysql max_allowed_packet 256M
yerd service set mysql sql_mode STRICT_TRANS_TABLES,NO_ZERO_DATE
yerd service overrides mysql
#   max_allowed_packet = 256M
#   sql_mode = STRICT_TRANS_TABLES,NO_ZERO_DATE
yerd service unset mysql sql_mode
yerd service restart mysql           # overrides apply on the next start
```

Seuls les moteurs configurés par fichier la prennent en charge : `mysql`, `mariadb`, `postgres`,
`redis`, `clickhouse` et `elasticsearch`. ClickHouse n'accepte que des réglages serveur de premier niveau : un
nom à points comme `merge_tree.parts_to_throw_insert` est donc refusé avec un renvoi
vers `conf.d/50-local.xml` (voir
[ClickHouse](../../guide/services#clickhouse-overrides)). Elasticsearch accepte des
réglages `elasticsearch.yml`, que Yerd copie dans la configuration qu'il génère
(voir [Elasticsearch](../../guide/services#elasticsearch-overrides)). Meilisearch, MongoDB et Reverb sont pilotés par arguments et variables d'environnement : ils répondent donc
`does not support configuration overrides`.

Les noms et les valeurs sont **validés dans leur forme** côté client avant la connexion (puis de nouveau
par le démon), mais pas dans leur sens : accepter ou non une directive est
l'affaire du moteur, et une mauvaise directive se manifeste au prochain démarrage du service.
Les directives que Yerd gère par des chemins typés sont refusées avec une indication de la
bonne commande : le port (utilisez `yerd service set-port`), le répertoire de données, le
socket, le fichier pid, la journalisation (lisez-la avec `yerd service logs`), le
`init-file` d'amorçage de MySQL/MariaDB, la liaison à l'interface de bouclage, et les directives `include`
propres aux moteurs. La vérification ignore la casse dans chaque dialecte, et la différence entre `-` et `_` pour
MySQL/MariaDB : `Bind_Address` est donc refusé tout comme `bind-address`.

::: warning Redémarrer pour appliquer
Comme `set-port`, définir une surcharge ne redémarre jamais rien. Exécutez
`yerd service restart <SVC>` quand vous êtes prêt à ce qu'elle prenne effet. Si le
moteur refuse ensuite de démarrer, l'erreur contient la fin de son propre journal ainsi que le
chemin du fichier à modifier à la main ; voir le
[guide Services et bases de données](../../guide/services#getting-a-directive-wrong).
:::

Les modifications manuelles auxquelles Yerd ne doit jamais toucher vont plutôt dans le fichier
`conf.d/50-local.<ext>` du service, créé une seule fois et jamais réécrit. `yerd doctor` l'analyse
et signale les lignes réservées ou mal formées. Voir
[Surcharges de configuration des services](../../guide/services#service-configuration-overrides)
pour le modèle à deux fichiers, et la [référence de
configuration](../configuration#services-id) pour savoir comment les surcharges sont stockées.

## Instances {#instances}

Les commandes ci-dessus désignent un service par son **identifiant de protocole**. Pour un moteur qui n'a jamais
qu'une seule instance, l'identifiant est simplement le type (`mysql`, `redis`). Les types par site,
aujourd'hui Laravel Reverb, peuvent avoir une instance par site, et leur identifiant contient le
site : `reverb:blog`.

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd service add --type <TYPE> [--site <SITE>] [--port <PORT>] [--version <VERSION>] [--autostart on\|off]` | Ajouter une nouvelle instance d'un type de service. | `yerd service add --type reverb --site blog` |
| `yerd service remove <SVC> [--purge]` | Supprimer une instance par site. Ajoutez `--purge` pour supprimer aussi son état stocké. | `yerd service remove reverb:blog` |
| `yerd service set-autostart <SVC> on\|off` | Définir si l'instance démarre avec Yerd. | `yerd service set-autostart redis off` |
| `yerd service set-site <SVC> <SITE>` | Rattacher une instance par site à un autre site. | `yerd service set-site reverb:blog shop` |

```sh
yerd service add --type reverb --site blog     # reverb:blog, on the next free port
yerd service add --type postgres --version 17  # an engine instance, explicit version
yerd service set-autostart reverb:blog on
yerd service set-site reverb:blog shop         # becomes reverb:shop
yerd service remove reverb:blog --purge
```

- `--type` est un identifiant de type (`redis`, `mysql`, `mariadb`, `postgres`, `mongodb`,
  `clickhouse`, `meilisearch`, `elasticsearch`, `versitygw`, `reverb`), pas un identifiant de protocole.
- `--site` est **obligatoire** pour un type par site, et doit désigner un site **Laravel
  lié** (qui possède un fichier `artisan`). L'instance s'exécute avec le PHP et la
  racine de documents de ce site, c'est pourquoi `--version` ne s'y applique pas.
- `--version` est obligatoire pour un type versionné : `add` installe cette version
  dans le même appel.
- `--port` vaut par défaut le prochain port de bouclage libre égal ou supérieur au port par défaut du type.
  Un port explicite déjà réservé par une autre instance est refusé.
- `--autostart` a une valeur par défaut propre à chaque type : les moteurs démarrent avec Yerd, les serveurs
  d'application par site non.
- `remove` concerne les instances par site. Supprimer la *version installée* d'un moteur se fait avec
  [`yerd service uninstall`](#installing-versioning).

## Voir aussi {#see-also}

- [Guide Services et bases de données](../../guide/services) : le modèle de supervision et la posture
- [Bases de données](./db) : créer, supprimer et sauvegarder des bases de données dans un moteur SQL
- [Stockage S3](./s3) : gérer les buckets dans `versitygw`
- [Référence de configuration](../configuration) : les tables de configuration `[services.<id>]`
- [yerd-services](/developer/crates/yerd-services) : la crate derrière ces commandes
