# Worktrees Git {#git-worktrees}

Un [worktree git](https://git-scm.com/docs/git-worktree) est un second checkout
du même dépôt, dans son propre dossier et sur sa propre branche. Yerd sert chaque
worktree d'un site **Laravel** comme un site à part entière, ce qui vous permet
d'avoir plusieurs branches ouvertes en même temps dans le navigateur, et il met
en place ce qui manque à un checkout tout neuf : le `.env`, les dépendances, la
base de données et le build du front.

```sh
cd ~/code/shop
yerd worktree add feature/a
# → https://feature-a.shop.test
```

Cela fonctionne aussi avec les worktrees créés autrement. Lancez
`git worktree add` à la main, ou laissez un éditeur ou un agent IA le faire :
Yerd remarque le nouveau dossier, le sert et le configure.

::: info Ce qui n'est pas couvert
Yerd ne touche pas à votre travail git. Il n'a ni diff, ni index, ni commit, ni
push, ni changement de branche : un worktree est un checkout ordinaire, utilisez
donc les outils dont vous vous servez déjà.
:::

## Prérequis {#requirements}

- Le site est une application Laravel, et son dossier racine est le **checkout
  principal** du dépôt. Une application Laravel située dans un sous-dossier de
  son dépôt, ou un dépôt bare avec des worktrees à côté, ne sont pas détectés.
- `git` est installé.

## Adresses {#addresses}

Un worktree est servi sur `<branch>.<site>.test`. La branche devient un seul
label en minuscules, où tout ce qui n'est ni une lettre ni un chiffre est
remplacé par `-` :

| Branche | Adresse |
| --- | --- |
| `feature/a` | `feature-a.shop.test` |
| `JIRA-123_Fix` | `jira-123-fix.shop.test` |

Si le nom est déjà pris, un numéro est ajouté (`feature-a-2`). Un nom de branche
trop long pour un seul label est coupé et reçoit une courte empreinte. L'adresse
est fixée quand Yerd sert le worktree pour la première fois : elle ne change pas
quand vous changez de branche ou renommez la branche à l'intérieur.

Le worktree démarre avec la version de PHP, la version de Node.js, le réglage
HTTPS et le dossier web du site principal. Ensuite, c'est un site comme un autre,
et vous pouvez les modifier.

Un dossier de worktree qui était **déjà un site à part entière** (vous l'avez
lié, ou il se trouve dans un dossier parqué et vous avez modifié ses réglages)
garde son nom, ses réglages et ses processus. Il gagne seulement l'adresse
supplémentaire.

## Ajouter un worktree {#add-a-worktree}

::: code-group

```text [App]
Sites → the site's menu → Add worktree…
```

```sh [Terminal]
yerd worktree add feature/a                # check out the branch, or create it
yerd worktree add feature/a develop        # create it from develop
yerd worktree add feature/a --db clone-main
```

:::

<ThemedImage light="/images/worktrees-add-light.webp" dark="/images/worktrees-add-dark.webp" alt="La boîte de dialogue Ajouter un worktree à acme-shop avec la branche feature/reports, la base develop, la base de données réglée sur une copie de celle du site principal et le build sur Automatique" />

Yerd extrait la branche, ou la crée si elle n'existe pas, puis :

1. sert le dossier sur son adresse,
2. copie le `.env` du site principal et modifie ce qui doit différer,
3. prépare la [base de données](#databases),
4. installe les dépendances Composer et JavaScript (ces dernières seulement
   quand le projet a un fichier de verrouillage),
5. exécute les migrations, quand le worktree a sa propre base de données,
6. construit le front.

<ThemedImage light="/images/worktrees-add-progress-light.webp" dark="/images/worktrees-add-progress-dark.webp" alt="La vue de progression Configuration de feature/reports : la création du worktree, l'enregistrement, la copie des fichiers, la configuration et la préparation de la base de données sont terminés, l'installation des dépendances est en cours, les migrations et le build restent à faire, avec le journal en dessous" />

Dans l'application, les worktrees sont listés sous leur site principal, avec
leur branche et leur état.

<ThemedImage light="/images/worktrees-sites-light.webp" dark="/images/worktrees-sites-dark.webp" alt="La page Sites avec trois worktrees en retrait sous acme-shop.test, chacun affichant sa branche et son état : À configurer, Prêt et Échec de la configuration" />

Le build est **Automatique** sauf si vous en décidez autrement : rien quand le
worktree a un processus Vite qui démarre tout seul, sinon le script `build` quand
il y en a un. Vous pouvez aussi l'ignorer, choisir l'un des scripts `build`,
`prod`, `build:prod`, `build-prod` ou `production`, ou démarrer à la place l'un
des processus du worktree.

::: warning La configuration exécute les scripts de la branche
L'installation des dépendances exécute les scripts Composer et npm de la branche
extraite, comme si vous y lanciez `composer install`. C'est aussi le cas pour un
worktree que Yerd remarque de lui-même : n'extrayez donc que des branches en
lesquelles vous avez confiance.
:::

### Où vont les worktrees {#where-worktrees-go}

Par défaut, un nouveau worktree va **à l'intérieur** du projet, dans
`shop/shop-feature-a`. Yerd ajoute le dossier à `.git/info/exclude`, il
n'apparaît donc jamais dans `git status`. Pour les placer plutôt **à côté** du
projet, dans `shop-feature-a` au même niveau que `shop`, modifiez
**Réglages → Worktrees Git**, ou lancez :

```sh
yerd worktree location sibling
```

<ThemedImage light="/images/worktrees-location-light.webp" dark="/images/worktrees-location-dark.webp" alt="Le groupe Worktrees Git des Réglages, avec Emplacement des nouveaux worktrees réglé sur Dans le projet" />

Les worktrees que vous avez déjà restent où ils sont.

### Le fichier `.env` {#the-env-file}

Quand le worktree n'a pas de `.env`, Yerd copie celui du site principal. Il
règle ensuite `APP_URL` sur l'adresse du worktree, et donne à `REDIS_PREFIX` et
`HORIZON_PREFIX` des valeurs qui lui sont propres, pour que les deux sites ne
partagent ni entrées de cache ni files d'attente dans Redis.

Un `.env` déjà présent garde son contenu. Seuls `APP_URL`, s'il contient encore
l'adresse du site principal, les deux préfixes et, quand vous choisissez une
base de données, `DB_DATABASE` sont modifiés.

Un `.env` **suivi par git** n'est jamais modifié. Le worktree utilise alors la
base de données que ce fichier désigne, et ne peut pas recevoir la sienne.

## Bases de données {#databases}

Avec MySQL, MariaDB et PostgreSQL, un worktree **partage** la base de données du
site principal, sauf si vous demandez autre chose. Une migration lancée dans le
worktree modifie alors aussi la base du site principal : donnez donc la sienne à
une branche qui apporte de nouvelles migrations.

| Choix | CLI | Ce que vous obtenez |
| --- | --- | --- |
| Partagée | `share` | La base de données du site principal. |
| Automatique | `auto` | Yerd compare les migrations des deux checkouts et choisit une base partagée, une copie ou une base vide. |
| Vide | `empty` | Une nouvelle base, migrée. |
| Avec données de seed | `reseed` | Une nouvelle base, migrée puis remplie par les seeders. Remplace celle que le worktree a déjà. |
| Copie de celle du site principal | `clone-main` | Une copie avec toutes ses données, puis migrée. |
| Copie de celle d'un autre worktree | `clone-<branch>` | La même chose, depuis ce worktree. |
| Conservée | `reuse` | La base conservée d'un précédent worktree de cette branche. |
| Repartir de zéro | `reset` | La base du worktree, ou celle conservée, supprimée et recréée, puis migrée. Ses données sont perdues. |

Changez d'avis plus tard avec :

```sh
yerd worktree db isolate --db clone-main   # its own database
yerd worktree db share                     # back to the main site's
```

<ThemedImage light="/images/worktrees-inspector-light.webp" dark="/images/worktrees-inspector-dark.webp" alt="L'inspecteur de feature-checkout.acme-shop.test affichant sa branche feature/checkout, Worktree de acme-shop, sa base de données propre acme_shop_feature_checkout et l'état Prêt" />

Revenir au partage conserve la base propre au worktree. Seuls `reset` et
`reseed` remplacent une base que le worktree ou sa branche a déjà. Avec tout
autre choix qui le ferait, Yerd s'arrête et vous laisse choisir entre
l'utiliser, la réinitialiser et partager.

<ThemedImage light="/images/worktrees-add-kept-light.webp" dark="/images/worktrees-add-kept-dark.webp" alt="La boîte de dialogue d'ajout de worktree pour la branche feature/search, indiquant que la base de données acme_shop_feature_search a été conservée d'un précédent worktree, avec Utiliser la base de données conservée sélectionné" />

Cela fonctionne pour les bases de données des [services](./services) de Yerd.
Juste avant de migrer, Yerd relit le `.env` du worktree et s'arrête s'il ne
pointe pas vers la base propre au worktree.

### SQLite {#sqlite}

La base de données est un fichier du checkout, il n'y a donc rien à partager par
défaut :

- Sans choix, et avec `auto`, `clone-main`, `clone-<branch>` ou `reuse`, le
  worktree reçoit une **copie** du fichier, sauf s'il en a déjà un. Les
  migrations ne sont **pas** exécutées sur une copie. Lancez
  `php artisan migrate` vous-même quand la branche en a besoin.
- `share` fait pointer le worktree vers le fichier du site principal.
- `empty`, `reseed` et `reset` partent d'un nouveau fichier et exécutent les
  migrations.

Un fichier de base de données situé **hors** du dossier du projet reste partagé,
et `empty`, `reseed` et `reset` sont refusés.

Si le site principal écrivait pendant la copie du fichier, la copie peut être
endommagée. Supprimez-la et copiez de nouveau :

```sh
rm database/database.sqlite
yerd worktree setup --db clone-main
```

## Vite, files d'attente et autres processus {#vite-queues-and-other-processes}

Un worktree reçoit des copies des [processus](./site-processes) du site
principal, à partir des définitions que vous y avez déjà approuvées. Les
processus que seul le `.yerd.toml` de la branche définit ne sont jamais démarrés.

- **Vite** reçoit son propre port, de 5200 à 5999, si bien que le site principal
  et autant de worktrees que vous voulez peuvent l'exécuter en même temps.
- **Les workers de file d'attente, Horizon, le planificateur** et tout le reste
  sont copiés en `manual` : rien ne démarre tant que vous ne le démarrez pas.
  Cela comprend `composer run dev` et Vite enveloppé dans un autre outil, car
  Yerd ne peut pas leur attribuer de port. Le journal de configuration le signale
  quand cela arrive.
- **Reverb** n'est pas copié. Le worktree utilise celui qui tourne pour le site
  principal.

Démarrez-en un quand vous en avez besoin, ou faites-le démarrer avec le site :

```sh
yerd processes start shop-feature-a horizon
yerd processes edit shop-feature-a horizon --mode on-request
```

::: warning Files d'attente sur une base partagée
Avec le pilote de file d'attente `database` et une base partagée, un worker du
worktree prend aussi les jobs du site principal. Donnez au worktree sa propre
base de données avant d'en démarrer un.
:::

## Partage {#sharing}

Un worktree est un site : les [tunnels](./sharing) et le
[partage LAN](../reference/cli/lan) fonctionnent donc comme pour n'importe quel
autre.

## Réglages du projet {#project-settings}

Deux clés du [`.yerd.toml`](../reference/project-file#worktrees) du projet
indiquent ce dont un nouveau worktree a encore besoin : des fichiers ignorés par
git à copier, et des valeurs pour son `.env`.

```toml
[worktrees]
include = ["auth.json", "storage/keys"]

[worktrees.env]
SESSION_DOMAIN = ".{{domain}}"
```

Les valeurs peuvent utiliser <code v-pre>{{domain}}</code>,
<code v-pre>{{scheme}}</code>, <code v-pre>{{branch}}</code>,
<code v-pre>{{parent}}</code> et <code v-pre>{{site}}</code>. Yerd ne lit ces
clés que dans le checkout principal, une branche ne peut donc pas les modifier.
Tant que le worktree a sa propre base de données, un `DB_DATABASE` placé ici est
ignoré.

Le reste du `.yerd.toml` propre au worktree s'y applique comme d'habitude, sauf
`name`, `domains` et `processes`. Les règles de proxy sont appliquées telles
qu'elles sont écrites, elles pointent donc vers la même cible que celles du site
principal.

## Quand la configuration ne se termine pas {#when-setup-doesn-t-finish}

Une configuration qui échoue ou qui est annulée laisse le worktree en place et
servi, marqué comme en échec. Corrigez la cause, puis reprenez avec
**Configurer** dans l'application, ou :

```sh
yerd worktree setup
```

La commande se souvient de ce que vous aviez demandé et ne copie ni ne remplit
de nouveau une base de données terminée. Utilisez la même commande pour un
worktree marqué **À configurer**.

::: warning Les worktrees déjà présents
Les worktrees qui existent quand Yerd **analyse un projet pour la première
fois** sont servis, mais pas configurés : Yerd ne touche ni à leurs fichiers, ni
à leurs dépendances, ni à leur base de données. Ils sont marqués comme devant
être configurés jusqu'à ce que vous lanciez `setup` dessus. Cela s'applique après
la mise à jour vers la première version de Yerd qui gère les worktrees, et quand
vous liez ou parquez un projet qui en a déjà.
:::

<ThemedImage light="/images/worktrees-needs-setup-light.webp" dark="/images/worktrees-needs-setup-dark.webp" alt="L'inspecteur d'un worktree que Yerd n'a pas créé, marqué À configurer avec un bouton Configurer, et une note donnant la commande git worktree remove à exécuter à la place" />

Causes fréquentes :

- **La configuration est en cache.** Laravel ignore `.env` tant que
  `bootstrap/cache/config.php` existe, Yerd refuse donc de changer la base de
  données. Lancez `php artisan config:clear` dans le worktree.
- **L'utilisateur de base de données n'a pas accès.** Quand `.env` utilise un
  utilisateur de base de données autre que celui par défaut du service, cet
  utilisateur n'a peut-être pas le droit d'ouvrir la nouvelle base, et les
  migrations échouent avec le message du moteur. Accordez-lui l'accès, puis
  relancez `setup`.

Si un `add` en échec ou annulé ne laisse aucun worktree, une nouvelle branche a
peut-être quand même été créée. Relancer `add` l'extrait.

## Supprimer un worktree {#remove-a-worktree}

Dans l'application, choisissez **Supprimer le worktree…**. Dans un terminal :

```sh
yerd worktree remove
```

Cela supprime le dossier et retire le site avec ses réglages. La **branche est
conservée**, tout comme une base de données créée par Yerd, qui vous est de
nouveau proposée la prochaine fois que vous ajoutez un worktree de cette branche.
Deux choix, tous deux désactivés sauf si vous les activez :

- **Abandonner les modifications non commitées.** Sans cela, un worktree qui a
  des modifications n'est pas supprimé.
- **Supprimer aussi la base de données.** Proposé seulement pour une base créée
  par Yerd.

<ThemedImage light="/images/worktrees-remove-light.webp" dark="/images/worktrees-remove-dark.webp" alt="La boîte de dialogue Supprimer feature-checkout.acme-shop.test ?, avec les interrupteurs Abandonner les modifications non commitées et Supprimer aussi la base de données acme_shop_feature_checkout, tous deux désactivés" />

::: danger Les fichiers SQLite partent avec le dossier
Une base de données SQLite du worktree est un fichier de son dossier : supprimer
le worktree la supprime donc. Elle ne peut pas être conservée.
:::

Yerd ne supprime que les worktrees **qu'il a créés**. Pour un worktree créé avec
git, lancez dans le projet la commande que Yerd vous indique :

```sh
git worktree remove /path/to/shop-feature-a
```

Yerd le remarque et retire le site.

Si le dossier d'un worktree est seulement absent, parce que vous l'avez supprimé
à la main ou qu'un disque n'est pas connecté, Yerd cesse de le servir mais garde
ses réglages. Il est de nouveau servi quand le dossier revient.
`yerd worktree list` l'affiche comme manquant.

## Limites {#limits}

- **Une base de données que vous recréez vous-même n'est pas remarquée.** Si
  vous supprimez la base d'un worktree dans un client externe et en créez une
  autre du même nom, Yerd peut encore la prendre pour la sienne. `reset`, ou le
  choix de supprimer la base de données, supprimerait alors la vôtre.
  L'application et la CLI nomment la base quand elles demandent : vérifiez donc
  que c'est bien celle que vous visez.
- **`git worktree move` n'est pas suivi.** Le dossier déplacé est traité comme
  un nouveau worktree que Yerd n'a pas créé.
- **Les nouveaux worktrees d'un projet que vous venez de lier** peuvent mettre
  jusqu'à une minute à apparaître.

## Voir aussi {#see-also}

- [`yerd worktree`](../reference/cli/worktree) : chaque commande et chaque
  option.
- [Agents IA](./ai-agents) : les outils de worktree pour les agents.
- [Processus des sites](./site-processes)
- [Fichier de projet](../reference/project-file#worktrees)
