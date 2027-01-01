# Worktrees {#worktrees}

`yerd worktree` crée, configure et supprime les worktrees git d'un site Laravel.
Chacun est servi sur `<branch>.<site>.test`. Le [guide des worktrees
Git](../../guide/worktrees) explique leur comportement ; cette page liste chaque
commande et chaque option.

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd worktree add <BRANCH> [BASE]` | Crée un worktree et le configure. | `yerd worktree add feature/a` |
| `yerd worktree list` | Liste les worktrees que Yerd sert, et les bases de données conservées de ceux qui ont été supprimés. | `yerd worktree list` |
| `yerd worktree remove [PATH]` | Supprime un worktree créé par Yerd, avec son site. | `yerd worktree remove --drop-database` |
| `yerd worktree wait [PATH]` | Attend qu'un worktree soit configuré. | `yerd worktree wait --timeout 600` |
| `yerd worktree setup [PATH]` | Configure un worktree, ou reprend une configuration inachevée. | `yerd worktree setup --build skip` |
| `yerd worktree db isolate [PATH]` | Donne à un worktree sa propre base de données. | `yerd worktree db isolate --db clone-main` |
| `yerd worktree db share [PATH]` | Utilise de nouveau la base de données du site principal. | `yerd worktree db share` |
| `yerd worktree location [LOCATION]` | Affiche ou définit l'emplacement des nouveaux worktrees. | `yerd worktree location sibling` |

`PATH` est le dossier du worktree ; par défaut, c'est celui qui contient le
répertoire courant. Chaque commande accepte `--json`.

## add {#add}

```sh
yerd worktree add feature/a                  # check out the branch, or create it
yerd worktree add feature/a develop          # create it from develop
yerd worktree add --site shop feature/a      # from outside the project
yerd worktree add -b feature/a ../shop-a     # arguments for git worktree add
```

Avec seulement une branche, et éventuellement une base à partir de laquelle la
créer, le dossier est choisi selon l'[emplacement](#location). Tout autre
argument est transmis à `git worktree add`, et le chemin peut quand même être
omis.

Les options propres à Yerd peuvent se placer n'importe où avant `--` :

| Option | Signification |
| --- | --- |
| `--site <NAME>` | Le site Laravel. Par défaut, celui qui contient le répertoire courant, ou le site principal quand il s'agit d'un worktree. |
| `--db <MODE>` | La [base de données](#database-modes). |
| `--build <BUILD>` | Le [build du front](#builds). `auto` par défaut. |
| `--no-migrate` | N'exécute pas les migrations. |
| `--json` | Affiche le résultat en JSON. |

`add` affiche le journal de configuration au fil de l'exécution. Ctrl-C annule
la configuration. Un worktree déjà extrait reste en place, et `setup` reprend
à partir de là.

Si une base de données a été conservée d'un précédent worktree de la branche et
que le mode la remplacerait, `add` demande s'il faut la réutiliser, la
réinitialiser ou partager celle du site principal. Sans terminal, la commande
échoue et nomme les modes à la place.

### Modes de base de données {#database-modes}

| `--db` | Résultat |
| --- | --- |
| omis | La base de données du site principal. Avec SQLite, une copie de son fichier. |
| `share` | La base de données du site principal. |
| `auto` | Partagée, une copie ou vide, en comparant les migrations. Avec SQLite, une copie. |
| `empty` | Une nouvelle base, migrée. |
| `clone-main` | Une copie de la base du site principal, migrée. |
| `clone-<branch>` | Une copie de la base de ce worktree, migrée. |
| `reuse` | La base conservée pour cette branche. |
| `reset` | Supprime et recrée la base du worktree, puis migre. |
| `reseed` | Une base neuve, migrée puis remplie par les seeders. Remplace une base existante. |

Les copies d'un fichier SQLite ne sont pas migrées. Voir
[Bases de données](../../guide/worktrees#databases) dans le guide.

### Builds {#builds}

| `--build` | Résultat |
| --- | --- |
| `auto` | Rien quand le worktree a un processus Vite qui démarre tout seul, sinon le script `build` quand il y en a un. |
| `skip` | Pas de build. |
| `script:<name>` | Exécute `build`, `prod`, `build:prod`, `build-prod` ou `production` depuis `package.json`. |
| `worker:<name>` | Démarre à la place ce processus du worktree. |

## list {#list}

Affiche chaque worktree avec son site principal, sa branche, son état, sa base
de données et son dossier.

| État | Signification |
| --- | --- |
| `adding` | Git est en train de le créer. |
| `pending` | Servi, et en cours de configuration ou en attente de l'être. |
| `provisioned` | Les dépendances sont installées ; les migrations et le build restent à faire. |
| `ready` | Configuré. |
| `failed` | La configuration a échoué ou a été annulée. Lancez `setup`. |
| `needs_setup` | Il existait déjà quand Yerd a analysé le projet pour la première fois. Lancez `setup`. |
| `missing` | Son dossier a disparu. Il n'est pas servi, et ses réglages sont conservés. |

## remove {#remove}

| Option | Signification |
| --- | --- |
| `--force` | Abandonne les modifications non commitées. |
| `--drop-database` | Supprime aussi la base propre au worktree, si Yerd l'a créée. |

Dans un terminal, `remove` demande confirmation, et pose la question de la base
de données et des modifications non commitées quand il y en a. Chaque option ne
répond qu'à sa propre question.

Sans terminal, ou avec `--json`, rien n'est demandé : un worktree qui a des
modifications non commitées est refusé sauf si `--force` est fourni, et la base
de données est conservée sauf si `--drop-database` est fourni.

La branche est toujours conservée. Tout fichier de base de données SQLite du
dossier est **supprimé avec lui**.

Un worktree que Yerd n'a pas créé est refusé, quelles que soient les options.
L'erreur indique la commande `git worktree remove` à lancer à la place.

## wait {#wait}

Attend une configuration en cours ou sur le point de démarrer, par exemple juste
après un simple `git worktree add` dans un script.

| Option | Signification |
| --- | --- |
| `--timeout <SECONDS>` | La durée maximale d'attente, de 1 à 1800. 300 par défaut. |

| Code de sortie | Signification |
| --- | --- |
| `0` | Le worktree est prêt. |
| `3` | Le dossier n'est pas un worktree géré par Yerd. |
| `4` | La configuration a échoué ou n'a pas été lancée, ou le dossier est manquant. |
| `5` | Le délai est écoulé. La configuration se poursuit. |

Les autres échecs utilisent les [codes de sortie habituels](./#exit-codes).

```sh
git worktree add ../shop-a feature/a
yerd worktree wait ../shop-a && open https://feature-a.shop.test
```

## setup {#setup}

| Option | Signification |
| --- | --- |
| `--db <MODE>` | Un [mode de base de données](#database-modes). |
| `--build <BUILD>` | Un [build](#builds). |
| `--migrate` | Exécute les migrations, même si elles avaient été désactivées auparavant. |
| `--no-migrate` | N'exécute pas les migrations. |

Une option que vous omettez garde ce qui avait été demandé auparavant. Une base
de données déjà copiée ou remplie n'est pas préparée de nouveau, sauf si vous
passez `--db`.

## db {#db}

`db isolate` accepte `--db <MODE>`, n'importe quel mode sauf `share` (`empty`
par défaut), et `--no-migrate`. `db share` conserve la base propre au worktree,
si bien que `db isolate --db reuse` la rétablit.

Sur un worktree qui n'est pas encore prêt, les deux enregistrent le choix et
lancent toute la configuration.

## location {#location}

`inside` (la valeur par défaut) place les nouveaux worktrees dans le projet,
dans `<project>/<project>-<branch>`. `sibling` les place à côté, dans
`<project>-<branch>`. Sans argument, la commande affiche l'emplacement actuel.
Les worktrees existants ne bougent pas.

## Voir aussi {#see-also}

- [Worktrees Git](../../guide/worktrees)
- [Processus](./processes) : démarrer les workers d'un worktree.
- [Fichier de projet](../project-file#worktrees) : fichiers et valeurs `.env`
  pour les nouveaux worktrees.
