# Bases de données {#databases}

Les commandes `yerd db` gèrent les bases de données *à l'intérieur* d'un service SQL en cours d'exécution. Elles
ne s'appliquent qu'aux moteurs SQL : `mysql`, `mariadb` et `postgres`. (Redis est un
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
| `yerd db list <SVC>` | Lister les bases de données du service (les bases système sont exclues). |
| `yerd db create <SVC> <NAME>` | Créer une nouvelle base de données. |
| `yerd db drop <SVC> <NAME>` | Supprimer une base de données (irréversible). |
| `yerd db backup <SVC> <NAME> <FILE>` | Exporter une base de données dans un fichier SQL brut. |
| `yerd db restore <SVC> <NAME> <FILE>` | Restaurer une base de données à partir d'un fichier SQL brut. |

```sh
yerd db create mysql my_app
yerd db list mysql
yerd db backup mysql my_app ./my_app.sql
yerd db restore mysql my_app ./my_app.sql
yerd db drop mysql my_app
```

## Noms des bases de données {#database-names}

`create` applique la règle de nommage portable de Yerd. Le démon valide le nom avant de
construire le SQL. Un nouveau nom doit :

- être non vide et compter au plus **63 caractères** (la limite la plus basse parmi les moteurs) ;
- commencer par une lettre ASCII ou un tiret bas (`_`) ;
- ne contenir que des lettres, des chiffres et des tirets bas.

Pour `drop`, `backup` et `restore`, le nom désigne une base de données qui existe déjà.
Ces opérations acceptent les noms valides pour le moteur exactement tels qu'ils sont listés, y compris
les espaces, la ponctuation, l'Unicode, les guillemets, les accents graves, les points et les tirets en tête.
Seuls les noms vides et ceux qui contiennent NUL sont rejetés. Les identifiants SQL sont mis entre guillemets
et échappés selon le moteur, et les noms utilisés par backup/restore sont passés directement comme un seul argument
de processus, sans shell.

::: warning Les bases système sont protégées
Les bases de données internes aux moteurs (`mysql`, `information_schema`, `performance_schema`,
`sys`, `postgres`, `template0`, `template1`) sont exclues de `db list` et
ne peuvent être ni supprimées ni écrasées par une restauration.
:::

## Sauvegarde et restauration {#backup-restore}

`backup` exécute l'outil d'export du moteur (`mysqldump`, `mariadb-dump` ou `pg_dump`)
et écrit du SQL brut. La sortie est écrite au fil de l'eau dans un fichier temporaire à côté de la
destination, puis renommée de façon atomique : un export qui échoue ne tronque donc jamais un
fichier existant. Un `<FILE>` relatif est résolu à partir du répertoire courant.

`restore` rejoue un fichier SQL brut dans une base de données existante via le
client interactif du moteur (`mysql`, `mariadb` ou `psql`) : la base de données cible
doit donc déjà exister (créez-la d'abord avec `yerd db create` si nécessaire).

```sh
# round-trip a database
yerd db create postgres shop
yerd db restore postgres shop ./shop.sql
yerd db backup postgres shop ./shop-$(date +%F).sql
```

## Voir aussi {#see-also}

- [Services](./services) : installer et superviser les moteurs
- [Guide Services et bases de données](../../guide/services) : le modèle complet
- [yerd-services](/developer/crates/yerd-services) : `database.rs`, la frontière pure de l'administration SQL
