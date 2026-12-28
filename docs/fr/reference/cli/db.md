# Bases de données {#databases}

Les commandes `yerd db` gèrent les bases de données *à l'intérieur* d'un service SQL en cours d'exécution. Elles
s'appliquent aux moteurs SQL (`mysql`, `mariadb` et `postgres`) ainsi qu'à
`clickhouse`, qui prend en charge toutes les commandes sauf `import` (voir
[ClickHouse](#clickhouse)). (Redis est un
cache et n'a pas de bases de données SQL.) Pour installer, démarrer ou arrêter les moteurs
eux-mêmes, voir [Services](./services).

::: tip Le moteur doit être en cours d'exécution
Chaque commande `yerd db` se connecte à un serveur actif : le service cible doit donc être
installé et démarré au préalable (`yerd service start <svc>`). Les opérations sur les bases de données ne nécessitent
aucune élévation : elles se connectent par le socket local ou l'interface de bouclage en tant que superutilisateur
de développement local sans mot de passe.
:::

## Commandes {#commands}

| Commande | Description |
| --- | --- |
| `yerd db list <SVC>` | Lister les bases de données du service (les bases système sont filtrées). |
| `yerd db create <SVC> <NAME>` | Créer une nouvelle base de données. |
| `yerd db drop <SVC> <NAME> [--yes]` | Supprimer une base de données (irréversible). |
| `yerd db backup <SVC> <NAME> <FILE>` | Sauvegarder une base de données dans un fichier `.sql`, compressé en gzip quand `<FILE>` se termine par `.gz`. |
| `yerd db restore <SVC> <NAME> <FILE> [--yes] [--no-snapshot]` | Remplacer une base de données par un fichier `.sql` ou `.sql.gz` : enregistrer un instantané de son état actuel, la supprimer, la recréer, puis rejouer le fichier. |
| `yerd db import <SVC> <NAME> <FILE>` | Importer un fichier `.sql` ou `.sql.gz` dans une base de données, en la créant si elle n'existe pas. |
| `yerd db snapshot create <SVC> <NAME> [SNAPSHOT_NAME]` | Prendre un instantané gzip d'une base de données, nommé ou non. |
| `yerd db snapshot list <SVC> <NAME>` | Lister les instantanés d'une base de données, du plus récent au plus ancien. |
| `yerd db snapshot restore <SVC> <NAME> <ID> [--yes] [--no-snapshot]` | Remplacer une base de données par l'un de ses instantanés, en enregistrant d'abord un instantané de son état actuel. |
| `yerd db snapshot delete <SVC> <NAME> <ID> [--yes]` | Supprimer un instantané. |
| `yerd db snapshot keep <COUNT>` | Définir le nombre d'instantanés sans nom conservés par base de données. |

```sh
yerd db create mysql my_app
yerd db list mysql
yerd db backup mysql my_app ./my_app.sql.gz
yerd db restore mysql my_app ./my_app.sql.gz
yerd db snapshot create mysql my_app before-upgrade
yerd db drop mysql my_app
```

`drop` et `snapshot delete` sont irréversibles : comme `restore`, elles demandent d'abord une confirmation. Dans un terminal, elles posent la question sur stderr et ne continuent que si vous répondez `yes` ; sans terminal (scripts, CI), elles refusent sauf si vous passez `--yes` (`-y`).

## Noms des bases de données {#database-names}

`create` applique la règle de nommage portable de Yerd. Le démon valide le nom avant de
construire le SQL. Un nouveau nom doit :

- être non vide et compter au plus **63 caractères** (la limite la plus basse parmi les moteurs) ;
- commencer par une lettre ASCII ou un tiret bas (`_`) ;
- ne contenir que des lettres, des chiffres et des tirets bas.

Pour `drop`, `backup`, `restore`, `import` et `snapshot`, le nom désigne une base de données qui existe
généralement déjà. Ces opérations acceptent les noms valides pour le moteur exactement tels qu'ils sont listés, y compris
les espaces, la ponctuation, l'Unicode, les guillemets, les accents graves, les points et les tirets en tête.
Seuls les noms vides et ceux qui contiennent NUL sont rejetés. Les identifiants SQL sont mis entre guillemets
et échappés selon le moteur, et les noms utilisés par backup/restore sont passés directement comme un seul argument
de processus, sans shell. Quand `restore`, `import` ou `snapshot restore` doit créer une base de données
qui n'existe pas encore, le nouveau nom doit respecter les règles de création ci-dessus.

::: warning Les bases système sont protégées
Les bases de données internes aux moteurs (`mysql`, `information_schema`,
`performance_schema`, `sys`, `postgres`, `template0`, `template1`, ainsi que
`system` et `information_schema` / `INFORMATION_SCHEMA` de ClickHouse) sont
exclues de `db list` et ne peuvent être ni supprimées, ni écrasées par une
restauration, ni servir de cible à un import. La base `default` de ClickHouse
est listée, mais ne peut pas non plus être supprimée ni écrasée par une
restauration. Les noms ClickHouse qui se terminent par `__yerd_old` sont
réservés aux restaurations et refusés par `create` et `restore`.
:::

## Sauvegarde et restauration {#backup-restore}

`backup` exécute l'outil d'export du moteur (`mysqldump`, `mariadb-dump` ou `pg_dump`)
et écrit du SQL. La sortie est écrite au fil de l'eau dans un fichier temporaire à côté de la
destination, puis renommée de façon atomique : un export qui échoue ne tronque donc jamais un
fichier existant. Un `<FILE>` relatif est résolu à partir du répertoire courant.

Quand `<FILE>` se termine par `.gz`, l'export est compressé en gzip au fil de l'écriture ;
tout autre nom donne du SQL brut.

`restore` **remplace** la base de données : il la supprime, la recrée vide, puis
rejoue le fichier via le client interactif du moteur (`mysql`, `mariadb` ou `psql`).
Le résultat correspond exactement au contenu du fichier. Une base de données absente est
simplement créée. Une source qui se termine par `.gz` est décompressée à la volée ; le fichier
est vérifié par rapport à son extension, et son début doit être du texte SQL, avant toute
suppression : un fichier mal nommé, vide ou binaire est donc refusé sans toucher à la base.
Cette vérification est une heuristique sur le début du fichier : elle détecte ces erreurs
mais ne garantit pas que le SQL est valide. Du SQL invalide plus loin dans le fichier fait
tout de même échouer la restauration après la suppression de la base, et l'erreur indique
alors que la base est peut-être partiellement restaurée.

Comme la restauration est destructive, elle demande une confirmation :

- Dans un terminal, elle pose la question (sur stderr, pour que la sortie `--json` reste propre)
  et ne continue que si vous répondez `yes`.
- Sans terminal (scripts, CI), elle refuse sauf si vous passez `--yes` (`-y`).

```sh
# round-trip a database
yerd db backup postgres shop ./shop-$(date +%F).sql.gz
yerd db restore postgres shop ./shop-2026-12-09.sql.gz --yes
```

Avant de supprimer une base existante, `restore` enregistre son état actuel dans un
[instantané](#snapshots) sans nom : une restauration depuis le mauvais fichier peut donc être
annulée avec `yerd db snapshot restore` : c'est l'instantané sans nom le plus récent de
`yerd db snapshot list`, et une restauration qui échoue après l'avoir pris le nomme dans
l'erreur. Si l'instantané ne peut pas être pris, la restauration s'arrête avant toute
suppression et indique que rien n'a été modifié. Une base absente n'a rien à enregistrer :
aucun instantané n'est alors pris. Passez `--no-snapshot` pour l'ignorer, par exemple pour
une grosse base que vous avez déjà sauvegardée.

La suppression puis la recréation utilisent les valeurs par défaut du serveur pour la nouvelle base :
les réglages au niveau de la base qui en diffèrent (jeu de caractères ou collation par défaut
de MySQL, propriétaire ou encodage de Postgres) ne sont donc pas conservés. Les réglages au niveau
des tables présents dans l'export, si.

## Import {#import}

`import` charge un fichier `.sql` ou `.sql.gz` dans une base de données. Yerd ne supprime jamais
la base elle-même : une base absente est d'abord créée, et une base existante reçoit l'import
telle quelle. Les instructions du fichier s'exécutent tout de même : tout `DROP` ou `CREATE`
qu'il contient (comme le `DROP TABLE IF EXISTS` de mysqldump) remplace donc les tables concernées.

```sh
yerd db import mysql shop ./shop-from-production.sql.gz
```

L'import s'exécute comme une tâche : il affiche sa progression (octets lus sur la taille du
fichier) et peut être annulé avec Ctrl-C (un second Ctrl-C quitte sans attendre la fin de
l'annulation). Un import annulé ou en échec peut laisser la base partiellement importée.

## Instantanés {#snapshots}

Un instantané est un export compressé en gzip que Yerd stocke et suit pour vous : vous pouvez
ainsi enregistrer l'état d'une base avant une migration risquée et y revenir plus tard.

```sh
yerd db snapshot create mysql shop                  # unnamed
yerd db snapshot create mysql shop before-upgrade   # named
yerd db snapshot list mysql shop
yerd db snapshot restore mysql shop 20261209T143005123Z-before-upgrade
yerd db snapshot delete mysql shop 20261209T143005123Z
yerd db snapshot keep 20
```

- **Identifiants.** L'identifiant d'un instantané est son heure de création UTC avec les
  millisecondes, `YYYYMMDDTHHMMSSmmmZ`, suivie de `-<name>` quand il est nommé. `snapshot list`
  affiche l'identifiant, le nom, l'heure de création (UTC) et la taille compressée. Deux
  instantanés de la même base dans la même milliseconde sont refusés.
- **Noms.** Facultatifs ; de 1 à 64 caractères parmi les lettres, chiffres, `-` et `_`,
  commençant par une lettre ou un chiffre.
- **Stockage.** Les instantanés se trouvent dans le répertoire de données de Yerd, sous
  `<data>/snapshots/<service>/<database>/<id>.sql.gz` (`<data>` vaut
  `~/Library/Application Support/io.yerd.Yerd` sur macOS et
  `~/.local/share/yerd` sur Linux). Un nom de base composé uniquement de lettres minuscules,
  de chiffres et de `_` sert tel quel de nom de dossier ; tout autre nom est stocké sous la forme
  `x-` suivi de l'hexadécimal de ses octets UTF-8 (`App` devient `x-417070`), ou, si cela
  dépassait 255 octets, `h-` suivi du SHA-256 hexadécimal du nom. Ainsi, deux noms qui ne
  diffèrent que par la casse ne partagent jamais un dossier sur un disque insensible à la casse.
  Les dossiers ne sont accessibles qu'à votre utilisateur. Supprimer le dernier instantané d'une
  base supprime aussi son dossier une fois celui-ci vide. Tout dossier de base vide restant est
  supprimé au prochain démarrage du démon. Chaque fichier est un export SQL gzip ordinaire :
  vous pouvez aussi le restaurer à la main (`gunzip -c <file> | mysql <db>`).
- **Rétention.** Après chaque `snapshot create` réussi, et après l'instantané de sécurité pris
  par une restauration, les instantanés *sans nom* les plus anciens de cette base au-delà du
  nombre à conserver sont supprimés. Les instantanés de sécurité sont sans nom : ils comptent
  donc dans le nombre à conserver. Les instantanés nommés ne sont jamais élagués, pas plus que
  l'instantané en cours de restauration, même s'il est le plus ancien. Le nombre à conserver est un réglage global, `10` par défaut, défini avec
  `yerd db snapshot keep <COUNT>` (1 ou plus) ou depuis l'application de bureau, et enregistré
  sous `db_snapshot_keep` dans la [configuration](../configuration). Une nouvelle valeur
  s'applique au prochain instantané.
- **La restauration** fonctionne comme `yerd db restore` : l'état actuel est enregistré dans un
  instantané sans nom (ignorez-le avec `--no-snapshot`), puis la base est supprimée, recréée et
  rejouée, et les mêmes règles de confirmation et de `--yes` s'appliquent. Les bases système ne
  peuvent pas être écrasées. Vous pouvez en revanche prendre un instantané d'une base système.
- **Tâches.** `snapshot create` et `snapshot restore` s'exécutent comme des tâches avec
  progression et s'annulent avec Ctrl-C. Une création annulée ne laisse aucun fichier. Une
  restauration annulée pendant l'enregistrement de l'instantané de sécurité ne laisse aucun
  fichier et ne touche pas à la base ; une restauration annulée ou en échec plus tard peut
  laisser la base partiellement restaurée, mais l'instantané lui-même reste intact pour que
  vous puissiez relancer la restauration.

Dans l'application de bureau, ouvrez le menu `···` d'une base sur la carte Bases de données et
choisissez **Instantanés…** pour prendre, restaurer et supprimer des instantanés et modifier le
nombre à conserver.

## ClickHouse {#clickhouse}

ClickHouse n'a pas d'outil d'export : ses instantanés, sauvegardes et restaurations
utilisent donc les commandes `BACKUP` et `RESTORE` propres à ClickHouse, et chaque archive
est un fichier `.zip` plutôt que du SQL :

```sh
yerd db create clickhouse app
yerd db list clickhouse                     # app and default
yerd db snapshot create clickhouse app before-upgrade
yerd db backup clickhouse app ./app.zip
yerd db restore clickhouse app2 ./app.zip   # restores under a new name
```

- **Archives.** Les instantanés sont stockés sous
  `<data>/snapshots/clickhouse/<database>/<id>.zip`. `backup` écrit un fichier `.zip`
  et `restore` en lit un. Toute archive écrite par Yerd peut être restaurée sous
  n'importe quel nom de base : vous pouvez donc restaurer une sauvegarde comme copie
  sous un nouveau nom. Les archives créées en dehors de Yerd (avec votre propre
  instruction `BACKUP`, par exemple) ne sont pas prises en charge.
- **La restauration** enregistre un instantané de l'état actuel de la base, avec
  les mêmes règles de confirmation, de `--yes` et de `--no-snapshot` que pour
  les moteurs SQL, puis renomme la base en `<name>__yerd_old`, restaure
  l'archive sous le vrai nom et supprime l'ancienne copie. Si ClickHouse refuse
  l'archive ou si la restauration échoue, Yerd supprime la copie partielle et
  redonne son nom à l'ancienne base. Si ce renommage échoue (par exemple parce
  qu'une base nommée `<name>` existe de nouveau), l'ancienne base reste sous le
  nom `<name>__yerd_old` et l'erreur la nomme. Une restauration refuse de
  réutiliser une base `<name>` existante : une base qui existe déjà sous ce nom
  au moment où la restauration la crée n'est pas touchée, mais une base créée
  par un autre client juste entre une restauration échouée et le nettoyage de
  Yerd peut encore être supprimée ; ne créez donc pas `<name>` pendant sa
  restauration. Une restauration d'instantané (depuis l'application de bureau ou
  avec `yerd db snapshot restore`) s'exécute comme un job, et si la suppression
  de `<name>__yerd_old` échoue, le journal du job affiche un avertissement. Une
  restauration depuis un fichier (**Restaurer depuis un fichier…** dans
  l'application de bureau ou `yerd db restore`) n'a pas de journal de job : elle
  signale quand même un succès et l'échec n'apparaît que dans le journal du
  daemon. Après une restauration depuis un fichier, vérifiez donc dans la liste
  des bases (ou avec `yerd db list`) qu'il ne reste pas de `<name>__yerd_old`.
  Une `<name>__yerd_old` existante (une restauration annulée la nomme dans son
  avertissement) fait échouer la restauration suivante de `<name>` avant tout
  instantané ; passez-la à `backup` si vous avez besoin de ses données, puis à
  `drop` avant de réessayer. Une base dont le moteur ne peut pas être renommé
  (comme `Memory`) ne peut pas être écrasée ; rien n'est modifié.
- **`default`** est listée, et vous pouvez en prendre un instantané ou la
  sauvegarder, mais elle ne peut être ni supprimée ni écrasée par une
  restauration. `system`, `information_schema` et `INFORMATION_SCHEMA` sont
  masquées. Les noms qui se terminent par `__yerd_old` sont refusés par `create`
  et `restore` ; une base restante de ce type est listée et peut être supprimée.
- **Pas d'import.** `import` est refusé : il n'existe pas de dumps `.sql` pour ClickHouse.

Voir [ClickHouse](../../guide/services#clickhouse-databases) dans le guide Services.

## Voir aussi {#see-also}

- [Services](./services) : installer et superviser les moteurs
- [Guide Services et bases de données](../../guide/services) : le modèle complet
- [yerd-services](/developer/crates/yerd-services) : `database.rs`, la frontière pure de l'administration SQL
