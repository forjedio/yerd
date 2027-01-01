# Référence du fichier de projet (.yerd.toml) {#project-file-reference-yerd-toml}

`.yerd.toml` est le fichier par projet, commité, que lisent [`yerd init`](./cli/init)
et l'application de bureau. Il se trouve dans le répertoire racine du projet (le
dossier que vous liez, pas sa racine web `public/`). Cette page liste chaque clé
et chaque règle ; le [guide du fichier de projet](../guide/project-file) explique
le fonctionnement.

::: tip Différent de `yerd.toml`
[`yerd.toml`](./configuration) est l'état propre à Yerd, par utilisateur, géré
par le démon. `.yerd.toml` est un petit fichier de projet que vous commitez.
L'appliquer écrit dans l'état du site au sein de `yerd.toml` ; les requêtes sont
toujours servies d'après `yerd.toml`, jamais d'après le fichier de projet.
:::

## Exemple {#example}

```toml
# Yerd project file. Commit it, then teammates run `yerd init`.
# Reference: https://yerd.app/reference/project-file

name = "acme"
php = "8.4"
secure = true
node = "22"
domains = ["*.acme", "admin.acme"]
extensions = ["imagick", "redis"]

[headers]
Access-Control-Allow-Origin = "*"

[proxy_rules]
"/app" = "http://127.0.0.1:3000"

[services]
mysql = "8.4"
redis = "*"

[[processes]]
name = "vite"
command = "npm run dev"
ready = { file = "public/hot" }
```

## Champs {#fields}

Toutes les clés sont facultatives. Un fichier vide est valide et lie le dossier
sous son nom de dossier.

| Clé | Type | Validation | À l'application | Enregistrée dans le fichier local par |
| --- | --- | --- | --- | --- |
| `name` | chaîne | Un [nom de site](../guide/sites#site-name-rules). Il est normalisé comme le nom d'un dossier parqué (en minuscules, les autres caractères changés en tirets), et un nom dont il ne reste rien de valide est refusé. | Lie un nouveau dossier sous ce nom ; absent, c'est le nom du dossier. Un dossier parqué portant un autre nom est lié sous celui-ci. Un dossier déjà lié sous un autre nom est laissé tel quel, avec un avertissement. | Jamais. Elle ne peut pas être définie localement ; l'export ne la remplit que si elle est absente. |
| `php` | chaîne | Une version de PHP, `"major.minor"` (par exemple `"8.3"`). | Installe la version si elle manque (sauf les anciennes versions), puis la définit sur le site. Absente, la version de PHP du site n'est pas touchée. | `yerd use` |
| `secure` | booléen | | Active ou désactive le HTTPS. Absente, il reste tel quel. | `yerd secure` / `yerd unsecure` |
| `node` | chaîne | Un sélecteur Node : une version majeure (`"22"`), une version mineure ou complète (`"22.12.0"`), `"node"` (la plus récente), `"lts/*"` ou `"lts/<codename>"`. | Installe une version correspondante s'il n'y en a aucune, puis l'enregistre comme préférence Node du site. Absente, Yerd ne gère pas Node pour le projet. | `yerd node use <v> --site` la définit ; `yerd node unset --site` la supprime. |
| `domains` | tableau de chaînes | Des domaines **sans le TLD** : `"admin.acme"`, `"*.acme"`, `"acme-api"`. Les doublons sont ignorés. Un domaine qui se termine par votre TLD (`"admin.acme.test"`) est refusé avant que quoi que ce soit ne soit appliqué. | Chacun est ajouté au site avec votre TLD en suffixe. Un domaine déjà servi par un autre site donne un avertissement. | `yerd domain add` / `remove` / `reset` ; `yerd domain primary` ajoute un nouveau domaine (le domaine principal n'est pas enregistré) |
| `extensions` | tableau de chaînes | Des noms de modules PHP en lettres minuscules, chiffres et `_`. Les doublons sont ignorés. | Seulement vérifiées, par rapport à la version de PHP du site. Une extension manquante donne un avertissement. | Pas enregistrée. |
| `[headers]` | table, nom = valeur | Chacun doit être un [en-tête de réponse](./cli/headers#validation) valide ; deux noms qui ne diffèrent que par la casse sont refusés. | Chacun est défini sur le site et remplace un en-tête du même nom. | `yerd header set` / `remove` |
| `[proxy_rules]` | table, préfixe de chemin = URL | Un préfixe de chemin commençant par `/` et une cible `http://` ou `https://`, comme pour [`yerd proxy add`](./cli/proxies). Deux règles ne peuvent pas partager un préfixe. | Chacune est ajoutée ; un préfixe que le site possède déjà avec une autre cible est redirigé vers la nouvelle. | `yerd proxy add` / `edit` / `remove` sur une règle de chemin |
| `[services]` | table, moteur = version | Le moteur est l'un de `mysql`, `mariadb`, `postgres`, `mongodb`, `clickhouse`, `redis`, `meilisearch`, `elasticsearch`. La version est `"*"` ou un préfixe à points comme `"8.4"`. | Voir [Versions des services](#service-versions). | Pas enregistrée. |
| `idle_timeout` | entier | En minutes, au moins 1. | Définit le délai d'inactivité des [processus](../guide/site-processes) du site. Absente, il n'est pas touché. | `yerd processes settings --idle-timeout <MINUTES>` la définit ; `--idle-timeout default` la supprime. |
| `[[processes]]` | tableau de tables | Voir [Processus](#processes). | Ajoute ou met à jour chaque processus après que vous avez confirmé les commandes, puis les range dans l'ordre du fichier, puisque les processus `run` s'exécutent dans cet ordre. Les processus du site absents du fichier ne sont pas touchés et passent après. | Pas enregistrée. L'export garde ceux que le fichier déclare déjà et n'ajoute pas ceux propres au site. |
| `[worktrees]` | table | Voir [Worktrees](#worktrees). | Pas appliquée. Yerd la lit dans le checkout principal quand il configure un worktree git du projet. | Pas enregistrée. |

La dernière colonne indique les commandes (ou la même modification dans
l'application de bureau) qui enregistrent la clé dans
[`.yerd.local.toml`](#local-overrides). Elles ne modifient jamais `.yerd.toml`
lui-même.

Toute autre clé est une erreur qui nomme cette clé, si bien qu'une faute de
frappe comme `phpp` échoue bruyamment au lieu d'être ignorée. Il n'y a pas de
clé de version de schéma.

### Versions des services {#service-versions}

Une version est comparée **partie par partie** aux libellés publiés exacts
(`8.4.9`, `17.10`) :

| Valeur | Correspond à | Ne correspond pas à |
| --- | --- | --- |
| `"8.4"` | `8.4.0`, `8.4.9` | `8.40.1`, `8.3.2` |
| `"8"` | `8.0.2`, `8.4.9` | `9.0.0` |
| `"*"` | tout | |

À l'application, pour chaque service :

- une version correspondante est installée : elle est démarrée si elle ne tourne
  pas ;
- rien n'est installé : la version disponible la plus récente correspondant à la
  valeur est installée et démarrée ;
- seules des versions non correspondantes sont installées : un avertissement
  avec la commande `yerd service change-version <engine> <version>`, et rien ne
  change ;
- le service est configuré pour exécuter une version qui ne correspond pas : le
  même avertissement, même quand une version correspondante est aussi présente
  sur le disque (seule compte la version qu'il exécute) ;
- rien n'est installé et aucune version disponible ne correspond : l'élément
  échoue.

Les versions disponibles de MongoDB se limitent au correctif courant de chaque
branche (voir [MongoDB](../guide/services#mongodb)) : épinglez donc une version
majeure ou mineure (`"8"`, `"8.0"`), qui se résout en la version correspondante
la plus récente, plutôt qu'un correctif complet, qui ne peut plus être installé
une fois que MongoDB publie le suivant. Une version correspondante déjà installée
satisfait toujours l'épinglage, car les versions installées sont vérifiées avant
le flux. L'installation de MongoDB ajoute son avis de licence SSPL à la sortie de l'application.

De même, ClickHouse ne propose que le dernier correctif de chaque branche qu'il
liste (voir [ClickHouse](../guide/services#clickhouse-versions)) : épinglez donc
une branche comme `clickhouse = "26.8"`.

Elasticsearch ne propose que la dernière 9.x et la dernière 8.19.x publiées (voir
[Elasticsearch](../guide/services#elasticsearch-versions)) : épinglez donc une
version majeure ou la branche 8.19 : `elasticsearch = "9"` ou
`elasticsearch = "8.19"`. L'installation d'Elasticsearch ajoute son avis
Elastic License 2.0 à la sortie de l'application.

### Processus {#processes}

Chaque table `[[processes]]` est un [processus de site](../guide/site-processes),
avec les mêmes champs que [`yerd processes add`](./cli/processes#add-and-edit) :

| Clé | Type | Requise | Signification |
| --- | --- | --- | --- |
| `name` | chaîne | oui | `[a-z0-9][a-z0-9_-]*`, 32 caractères au plus, unique dans le fichier. |
| `command` | chaîne | oui | La ligne de commande, exécutée via le shell de connexion de l'utilisateur. |
| `cwd` | chaîne | | Répertoire de travail relatif à la racine du projet. Doit rester à l'intérieur. |
| `kind` | chaîne | | `"daemon"` (par défaut) ou `"run"`. |
| `mode` | chaîne | | `"on_request"` (par défaut), `"always"` ou `"manual"`. |
| `ready` | table en ligne | | `{ tcp = 5173 }`, `{ file = "public/hot" }` ou `{ delay = 5 }`. Absente, cela signifie toujours en cours d'exécution après le contrôle de vie global. |
| `stop_signal` | chaîne | | `"term"` (par défaut), `"int"` ou `"quit"`. |
| `stop_grace` | entier | | Secondes entre le signal d'arrêt et un arrêt forcé. Absente, la valeur globale par défaut s'applique. |

```toml
idle_timeout = 30

[[processes]]
name = "migrate"
command = "php artisan migrate --force"
kind = "run"

[[processes]]
name = "horizon"
command = "php artisan horizon"
stop_grace = 70
```

Toute autre clé dans une table de processus est une erreur.

**Confirmation.** Les processus d'un fichier de projet sont des commandes qui
s'exécutent sur la machine de quiconque l'applique ; ils ne sont donc jamais
importés en silence. `yerd init` affiche chaque processus en entier (nom, type,
mode, répertoire de travail et la commande complète) et demande d'abord ;
l'application de bureau affiche la même liste. Yerd enregistre une empreinte du
bloc que vous avez approuvé : une application ultérieure des mêmes processus ne
redemande pas, et toute modification (une commande, une option, l'ordre)
redemande. Refuser, ou lancer `yerd init` sans terminal, applique le reste du
fichier et ignore les processus avec un avertissement.

### Worktrees {#worktrees}

`[worktrees]` indique ce qu'un nouveau worktree git du projet reçoit en plus de
son propre checkout. Yerd ne la lit que dans le `.yerd.toml` du checkout
principal.

```toml
[worktrees]
include = ["auth.json", "storage/keys"]

[worktrees.env]
SESSION_DOMAIN = ".{{domain}}"
```

| Clé | Type | Validation | Signification |
| --- | --- | --- | --- |
| `include` | tableau de chaînes | Des chemins relatifs à la racine du projet qui restent à l'intérieur, et pas `.git`, `vendor` ni `node_modules`. | Fichiers et dossiers ignorés par git à copier depuis le checkout principal. |
| `[worktrees.env]` | table, variable = valeur | Un nom de variable valide, et une valeur sur une seule ligne sans autre espace réservé que ceux ci-dessous. | Valeurs à écrire dans le `.env` du worktree. |

Les valeurs peuvent utiliser ces espaces réservés, illustrés pour la branche
`feature/a` de `shop.test` :

| Espace réservé | Devient | Exemple |
| --- | --- | --- |
| <code v-pre>{{domain}}</code> | Le domaine du worktree. | `feature-a.shop.test` |
| <code v-pre>{{scheme}}</code> | `http` ou `https`. | `https` |
| <code v-pre>{{branch}}</code> | La branche telle qu'elle apparaît dans le domaine. | `feature-a` |
| <code v-pre>{{parent}}</code> | Le nom du site principal. | `shop` |
| <code v-pre>{{site}}</code> | Le domaine du worktree avec `_` entre ses parties, utilisable dans un nom de base de données. | `feature_a_shop_test` |

Un `.yerd.toml` présent dans un worktree s'y applique aussi, sauf pour `name`,
`domains` et `processes`, qui appartiennent au site principal.

### Extensions {#extensions}

Les noms de modules sont comparés sans tenir compte de la casse, les espaces
valant `_` et un préfixe `zend_` étant retiré, si bien que `opcache` correspond au
`Zend OPcache` de PHP. Une extension compte comme disponible quand elle est
compilée dans le build PHP du site, est une [extension personnalisée](./cli/php)
enregistrée pour cette version, est `xdebug` avec Xdebug activé pour cette
version, ou est `pcov` avec le pcov fourni par Yerd présent pour cette version.
pcov est réservé à la CLI : il se charge via les commandes `phpcover` /
`php<version>cover`, pas dans `php` ni dans PHP-FPM, et l'application le signale.
Les extensions chargées autrement (une ligne `extension=` que vous avez ajoutée
vous-même à un `php.ini`) ne sont pas détectées, car la vérification exécute PHP
sans fichiers ini. Sinon, l'application avertit en donnant le correctif :
`yerd xdebug on <version>` pour `xdebug`, ou `yerd php ext add <version> <path-to.so>`.

## Réglages locaux {#local-overrides}

`.yerd.local.toml`, dans le même dossier, contient ce qui diffère de
`.yerd.toml` sur cette machine. Yerd le crée quand vous modifiez le site alors
que le projet a déjà un `.yerd.toml`, et vous pouvez l'éditer à la main. Gardez-le
hors du contrôle de version : ajoutez `.yerd.local.toml` à votre `.gitignore`.

Cet exemple montre toutes les clés. Un vrai fichier ne contient que ce qui
diffère, et jamais `php` et `removed.php` à la fois :

```toml
# Yerd local overrides for this machine. Add .yerd.local.toml to .gitignore; do not commit it.
# These win over .yerd.toml. Reference: https://yerd.app/reference/project-file#local-overrides

db_isolated = true

php = "8.3"
secure = false
node = "20"
domains = ["api.acme"]
idle_timeout = 60

[headers]
X-Debug = "1"

[proxy_rules]
"/app" = "http://127.0.0.1:4000"

[removed]
php = true
node = true
domains = ["admin.acme"]
idle_timeout = true
headers = ["X-Frame-Options"]
proxy_rules = ["/ws"]
```

Les valeurs suivent la même syntaxe et la même validation que dans `.yerd.toml`.
L'application du projet fusionne les deux fichiers en partant de `.yerd.toml` :

| Clé | Définie dans le fichier local | Seulement listée sous `[removed]` |
| --- | --- | --- |
| `php`, `node`, `idle_timeout` | La valeur locale est utilisée. | Ignorée : l'application ne touche pas à la valeur du site. |
| `secure` | La valeur locale est utilisée. | Ne peut pas être supprimée. |
| `domains` | Ajoutés aux domaines commités. | Laissés de côté. |
| `db_isolated` | Le checkout est un worktree git avec sa propre base de données. Yerd l'écrit ; ne la définissez pas à la main. | Ne peut pas être supprimée. |
| `[headers]` | Ajoutés, ou remplacent l'en-tête commité du même nom (sans tenir compte de la casse). | Laissés de côté. |
| `[proxy_rules]` | Ajoutées, ou remplacent la règle commitée pour ce préfixe. | Laissées de côté. |

- Un élément à la fois défini et listé sous `[removed]` compte comme défini.
- Une suppression qui ne correspond à rien dans `.yerd.toml` n'a aucun effet et
  est conservée : elle s'applique donc encore si l'élément revient, par exemple
  quand vous changez de branche.
- Une suppression empêche l'application d'ajouter l'élément. Elle ne le retire
  pas d'un site qui l'a déjà.

Toute autre clé est une erreur qui nomme cette clé, au premier niveau comme sous
`[removed]`. Cela comprend `name`, `extensions`, `services`, `processes` et
`worktrees`, que seul `.yerd.toml` peut définir. Le fichier local ne peut donc ni ajouter ni
modifier un [processus](#processes), et il n'a aucun effet sur la confirmation.

Un `.yerd.local.toml` sans `.yerd.toml` ne fait rien : `yerd init` considère que
le dossier n'a pas de fichier de projet.

## Comment Yerd écrit les fichiers {#how-yerd-writes-the-files}

Yerd n'écrit `.yerd.toml` que lorsque vous le demandez : quand l'assistant
`yerd init` ou un [import](../guide/importing-from-other-tools) le crée, et quand
vous exportez un site avec [`yerd init --export`](./cli/init#exporting-a-site) ou
depuis l'application de bureau. Chaque écriture produit le fichier entier de la
même manière :

- le commentaire d'en-tête de deux lignes ;
- `name`, `php`, `secure`, `node`, `domains`, `extensions`, `idle_timeout`, dans
  cet ordre ;
- puis les tables `[headers]`, `[proxy_rules]`, `[services]` et `[worktrees]`,
  et les tables `[[processes]]` en dernier, dans leur ordre déclaré ;
- les tableaux et les clés de table triés, les clés et tables vides omises.

`.yerd.local.toml` est produit de la même manière, avec son propre commentaire
d'en-tête et `[removed]` en dernier. Yerd l'écrit quand une modification d'un
site change son contenu analysé, et seulement si un `.yerd.toml` existe. Une
modification qui ramène tout aux valeurs commitées laisse un fichier local
existant avec son seul en-tête. L'export supprime le fichier local une fois
`.yerd.toml` écrit.

Vos propres commentaires et mise en forme ne sont conservés dans aucun des deux
fichiers. Les fichiers sont écrits de façon atomique (un fichier temporaire dans
le même dossier, puis un renommage) avec le mode `0644`.

## Fichiers refusés {#refused-files}

Yerd ne lit ni n'écrit un `.yerd.toml` ou un `.yerd.local.toml` qui :

- est un lien symbolique ou autre chose qu'un fichier ordinaire ;
- dépasse 64 Kio ;
- échoue à l'analyse ou à la validation.

`yerd init` et l'application de bureau signalent un tel fichier comme invalide,
avec la raison. Un `.yerd.local.toml` refusé bloque l'application et l'export
avant tout changement, et tant que l'un des deux fichiers est refusé, les
modifications du site ne sont pas enregistrées dans le fichier local.

## Voir aussi {#see-also}

- [Guide du fichier de projet](../guide/project-file) - fonctionnement, modifications locales et limites.
- [`yerd init`](./cli/init) - la commande.
- [Référence de la configuration](./configuration) - le `yerd.toml` propre à Yerd.
