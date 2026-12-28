# Fichier de projet (.yerd.toml) {#project-file-yerd-toml}

Un `.yerd.toml` à la racine d'un projet décrit comment Yerd doit servir ce
projet : son nom de site, sa version de PHP, le HTTPS, une version de Node
facultative, des domaines supplémentaires, des en-têtes de réponse, des règles
de proxy par chemin, les services dont il a besoin et les extensions PHP qu'il
attend. Commitez-le, et un collègue obtient un site fonctionnel en deux
commandes :

```sh
git clone git@github.com:acme/shop.git && cd shop
yerd init
```

`yerd init` lit le fichier, lie le dossier, installe les versions de PHP et de
Node demandées si elles manquent, installe et démarre ses services, et rend
compte de chaque élément au fur et à mesure. Le relancer ne change rien à ce qui
correspond déjà.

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
```

Toutes les clés sont facultatives. Consultez la [référence de `.yerd.toml`](../reference/project-file)
pour chaque champ, sa validation et la façon dont il est écrit.

::: tip `.yerd.toml` n'est pas `yerd.toml`
[`yerd.toml`](../reference/configuration) est le fichier d'état propre à Yerd,
par utilisateur, géré par le démon. `.yerd.toml` (avec le point initial) est un
petit fichier que vous commitez dans un projet. Yerd ne le lit que lorsque vous
l'appliquez ; il n'est jamais consulté pendant le traitement des requêtes.
:::

## En créer un {#creating-one}

Lancez `yerd init` dans un dossier de projet qui n'a pas de `.yerd.toml`. Un
court assistant demande le nom du site, la version de PHP, le HTTPS, la version
de Node, les services, les domaines supplémentaires et les extensions PHP
requises, chacun prérempli d'après le site qui sert déjà le dossier (ou d'après
le nom du dossier et votre PHP par défaut pour un nouveau site). Il affiche
ensuite le fichier qu'il va écrire et demande confirmation avant de l'écrire :

```text
$ yerd init
Site name [shop]:
PHP version [8.4]:
Serve over HTTPS? [y/N]: y
Node version (blank = not managed, `none` clears): 22
Services (comma list of engine[@version], e.g. mysql@8.4, redis): mysql@8.4, redis
Extra domains without the TLD (comma list, e.g. admin.acme, *.acme): admin.shop
Required PHP extensions (comma list, e.g. redis, imagick): redis

# Yerd project file. Commit it, then teammates run `yerd init`.
...
Write .yerd.toml and apply it? [Y/n]:
```

Les en-têtes de réponse et les règles de proxy par chemin existants du site sont
repris dans le fichier sans question. Le démon écrit le fichier et l'applique
aussitôt. L'assistant a besoin d'un terminal : sans terminal (ou avec `--json`),
`yerd init` dans un dossier sans fichier se termine sur une erreur d'utilisation.

Pour écrire le fichier d'après les réglages actuels d'un site sans aucune
question, utilisez **Exporter vers .yerd.toml** dans l'application de bureau
(voir [plus bas](#in-the-desktop-app)).

## En appliquer un {#applying-one}

Quand un `.yerd.toml` est présent, `yerd init` l'applique et affiche une ligne
par élément. La seule question qu'il pose est de savoir s'il faut exécuter les
[`[[processes]]`](./site-processes#sharing-processes-with-your-team) du fichier,
et seulement lorsqu'ils déclarent des commandes que vous n'avez pas encore
approuvées :

```text
$ yerd init
Applying /Users/me/Code/shop/.yerd.toml
applied: linked shop
installed: PHP 8.4
applied: PHP 8.4
applied: HTTPS on
applied: domain admin.shop.test
installed: Node 22
applied: Node 22
installed: mysql 8.4.9
unchanged: redis *
unchanged: extension redis
done: 8 applied, 2 unchanged, 0 warning(s), 0 failed
```

Chaque ligne commence par ce qui s'est passé : `applied:`, `installed:`,
`started:`, `unchanged:`, `warning:` ou `failed:`. La tâche s'exécute dans le
démon, si bien que l'application de bureau et la CLI appliquent un fichier de
manière identique.

Ce que fait l'application, dans l'ordre :

1. **Site.** Un dossier qui n'est pas encore un site est lié sous `name` (ou sous
   le nom du dossier quand `name` est absent, la même règle que `yerd link`). Un
   dossier déjà lié garde son nom. Un dossier parqué dont le nom diffère de
   `name` est lié sous `name` ; sa version de PHP et son réglage HTTPS de dossier
   parqué sont conservés sauf si le fichier les définit, de même qu'une racine
   web définie à la main (sinon le site lié la détecte automatiquement).
2. **PHP, HTTPS, domaines, en-têtes et règles de chemin.** Chaque valeur déclarée
   est appliquée au site. Votre TLD est ajouté aux domaines, donc `admin.acme`
   devient `admin.acme.test`. Une règle de chemin dont le site possède déjà le
   préfixe avec une autre cible est redirigée vers la nouvelle.
3. **Node.** Le sélecteur `node` devient la préférence Node enregistrée du site.
4. **Processus.** Chaque entrée `[[processes]]` est ajoutée au site, ou remplace
   le processus du même nom, puis les processus du site sont rangés dans l'ordre
   du fichier (ceux que vous avez ajoutés localement passent après), et
   `idle_timeout` est défini. Comme ce sont des commandes qui s'exécuteront sur
   votre machine, l'application les affiche d'abord toutes en entier et demande
   confirmation ; voir [Processus des sites](./site-processes#sharing-processes-with-your-team).
5. **Services.** Chaque service est installé et démarré si nécessaire.
6. **Extensions.** Chaque extension est vérifiée par rapport à la version de PHP
   du site.

L'application ne fait qu'**ajouter et mettre à jour**. Rien de ce qui manque dans
le fichier n'est supprimé : un domaine, un en-tête ou une règle de chemin ajouté
localement reste en place.

### Installations {#installs}

L'application installe ce dont le fichier a besoin et que vous n'avez pas
encore : une version de PHP, une version de Node correspondant à `node`, et des
moteurs de services. Chaque installation fait l'objet de sa propre ligne
`installed:`, et n'a lieu que lorsque vous lancez `yerd init` ou appliquez le
fichier depuis l'application. Les anciennes versions de PHP (antérieures à 8.2)
ne sont jamais installées ainsi : l'élément échoue en indiquant la commande
`yerd install php <version> --legacy` à lancer au préalable.

### Avertissements et échecs {#warnings-and-failures}

L'application ne remplace jamais ce qui relève d'ailleurs. Ces cas sont signalés
par des lignes `warning:` et la tâche réussit malgré tout :

- un domaine déjà servi par un autre site (`...; skipped`) ;
- un dossier lié sous un autre nom que `name` ;
- un service installé uniquement dans une version hors de celle déclarée (avec
  la commande `yerd service change-version` pour en changer) ;
- une extension requise indisponible (avec la commande `yerd xdebug on` ou
  `yerd php ext add` pour y remédier) ;
- un `.nvmrc` ou `.node-version` qui fixe une autre version de Node.

Une ligne `failed:` désigne un élément qui n'a pas pu être appliqué, comme un
téléchargement échoué hors ligne ou une ancienne version de PHP non installée.
Les autres éléments s'exécutent quand même, le site reste lié, et la tâche se
termine en échec avec « N éléments n'ont pas pu être appliqués ». `yerd init`
se termine alors avec le code `1`. Corrigez la cause et relancez `yerd init`.

## Services et préfixes de version {#services-and-version-prefixes}

La valeur d'un service est un **préfixe** de version, comparé segment par
segment : `"8.4"` correspond à `8.4.9` mais pas à `8.40.1`, `"8"` correspond à
n'importe quel `8.x`, et `"*"` à n'importe quelle version.

- Une version correspondante est installée : elle est démarrée si elle ne tourne
  pas.
- Rien n'est installé : la version disponible la plus récente correspondant au
  préfixe est installée et démarrée.
- Seules d'autres versions sont installées, ou le service est réglé pour en
  exécuter une qui ne correspond pas : un avertissement, et rien n'est changé.

Les moteurs sont `mysql`, `mariadb`, `postgres`, `mongodb`, `clickhouse`,
`redis`, `meilisearch` et `elasticsearch`. Pour `mongodb`, fixez une version majeure ou mineure
(`mongodb = "8"`) : MongoDB ne propose que le dernier correctif de chaque
branche, si bien qu'un correctif précis ne peut plus être installé une fois le
suivant publié. Une version correspondante déjà installée satisfait toujours la
contrainte, car les versions installées sont vérifiées en premier.
Pour `clickhouse`, fixez une branche de versions (`clickhouse = "26.8"`) :
ClickHouse ne propose que le dernier correctif de chaque branche qu'il liste.
Pour `elasticsearch`, fixez une version majeure ou la branche 8.19
(`elasticsearch = "9"` ou `"8.19"`) : Elasticsearch ne propose que la dernière
9.x et la dernière 8.19.x publiées.
L'application ne crée pas de bases de données ; utilisez [`yerd db create`](../reference/cli/db).

## Garder le fichier synchronisé {#keeping-the-file-in-sync}

Dès qu'un projet a un `.yerd.toml`, modifier le site avec les commandes
habituelles ou dans l'application de bureau réécrit la modification dans le
fichier :

| Modification | Met à jour |
| --- | --- |
| `yerd use`, le sélecteur de PHP | `php` |
| `yerd secure` / `unsecure`, l'interrupteur HTTPS | `secure` |
| `yerd domain add` / `remove` / `primary` / `reset` | `domains` |
| `yerd header set` / `remove` | `[headers]` |
| `yerd proxy add` / `edit` / `remove` pour une règle de chemin | `[proxy_rules]` |
| `yerd node use <v> --site`, `yerd node unset --site` | `node` |

Seule la clé modifiée est touchée. Le fichier n'est mis à jour que s'il existe
déjà (Yerd n'en crée jamais un de lui-même), et il n'est réécrit que si son
contenu change réellement. Définir un nouveau domaine comme principal l'ajoute à
`domains` (le fichier n'enregistre pas quel domaine est principal). Les
services, les extensions, les processus et le délai d'inactivité ne sont pas
réécrits ; exporter le site depuis l'application de bureau inclut ses
processus.

::: warning Les commentaires ne sont pas conservés
Quand Yerd réécrit le fichier, il le régénère entièrement : clés dans un ordre
fixe, tableaux et tables triés, et le commentaire d'en-tête de deux lignes en
haut. Vos propres commentaires et votre mise en forme sont perdus dès la
première réécriture.
:::

Un `.yerd.toml` qui est un lien symbolique, qui dépasse 64 Kio ou qui est
invalide n'est jamais réécrit, et `yerd init` refuse de l'appliquer.

## Priorité de Node {#node-precedence}

La clé `node` définit la **préférence Node enregistrée** du site, la même que
celle définie par `yerd node use <version> --site`. L'ordre habituel de Node
s'applique toujours :

1. le `.nvmrc` ou `.node-version` le plus proche, en cherchant dans le
   répertoire courant puis dans chaque parent jusqu'au répertoire du projet
   (dans un répertoire qui contient les deux, `.nvmrc` l'emporte ; un fichier
   plus proche du répertoire courant l'emporte sur un fichier plus haut, quel
   que soit son type),
2. puis la préférence enregistrée (ce que définit `node`),
3. puis la valeur globale par défaut.

Un `.nvmrc` qui indique une autre version l'emporte donc sur `node` ;
l'application le signale par un avertissement et l'assistant le mentionne avant
la question sur Node. Omettez `node` pour que Yerd ne gère pas du tout Node pour
le projet. Voir [Node.js](./node#per-site-versions).

## Dans l'application de bureau {#in-the-desktop-app}

- **Lier un dossier existant** cherche un `.yerd.toml` dès que vous choisissez
  un dossier ou saisissez son chemin. S'il en trouve un, il affiche **Ce dossier
  contient un .yerd.toml.** avec un interrupteur **L'appliquer après la
  liaison**, activé par défaut. Le nom du site vient alors du fichier et les
  champs PHP et HTTPS sont masqués ; **Lier le site** applique le fichier, et une
  notification indique le résultat avec son nombre d'avertissements. Désactivez
  l'interrupteur pour lier le dossier sous un nom de votre choix, avec la version
  de PHP par défaut et le HTTPS désactivé ; les champs PHP et HTTPS restent
  masqués car modifier l'un ou l'autre ensuite met aussi à jour le `.yerd.toml`
  commité. Un fichier invalide est signalé dans la boîte de dialogue et vous
  pouvez quand même lier normalement. Si vous cliquez sur **Lier le site** avant
  la fin de la recherche et qu'elle trouve un fichier, rien n'est encore lié : la
  boîte de dialogue affiche le fichier et attend un second clic.
- Le menu **···** d'un site propose **Appliquer .yerd.toml**, qui applique le
  fichier présent dans le dossier du site (utile pour les sites parqués, qui ne
  passent jamais par la boîte de dialogue de liaison), et **Exporter vers
  .yerd.toml**, qui écrit dans le fichier le PHP, le HTTPS, les domaines, les
  en-têtes, les règles de chemin et la préférence Node actuels du site. L'export
  conserve le `name`, les `[services]` et les `extensions` du fichier, ainsi
  qu'un sélecteur `node` correspondant à la préférence enregistrée (donc
  `node = "22"` reste après l'installation d'une 22.x plus récente). Quand un
  dossier parqué a aussi été lié sous un autre nom, le fichier appartient au site
  lié : l'export du site parqué est refusé avec une erreur qui nomme le site lié
  à exporter à la place.

## Limites {#limitations}

- **Les dossiers parqués gardent aussi leur nom de dossier parqué.** Appliquer
  un fichier dont le `name` diffère du nom d'un dossier parqué lie le dossier
  sous `name`, mais le nom d'hôte parqué continue aussi de pointer vers lui
  jusqu'à ce que vous déparquiez le répertoire parent ou renommiez le dossier.
- **Les proxys d'hôte entier ne sont pas pris en charge.** `[proxy_rules]`
  couvre les règles de chemin du site, y compris le cas Reverb ; les proxys
  d'hôte entier sont des noms globaux non rattachés à un projet, ajoutez-les
  donc avec [`yerd proxy add`](../reference/cli/proxies).
- **Les extensions sont seulement vérifiées.** Xdebug, FFI et les extensions
  personnalisées s'appliquent à tous les sites d'une version de PHP, et une
  extension personnalisée est un chemin propre à une machine : l'application
  signale donc ce qui manque sans jamais les modifier. Elle reconnaît les
  extensions compilées dans PHP, les extensions personnalisées enregistrées,
  Xdebug quand il est activé, et pcov fourni avec Yerd, réservé à la CLI
  (utilisez `phpcover`).
- **Node uniquement.** Bun est un outil unique et global dans Yerd, sans version
  par site : il ne peut donc pas être déclaré.
- **Pas de services par site.** Le service Reverb d'un site (`reverb:<site>`) et
  les autres services par site ne font pas partie du fichier.
- **Les domaines principaux** et les domaines par défaut supprimés ne sont pas
  représentés.
- **Les liens symboliques sont refusés.** Un `.yerd.toml` qui est un lien
  symbolique n'est ni lu, ni appliqué, ni réécrit.
- **Les commentaires sont perdus** quand Yerd réécrit le fichier (voir
  ci-dessus).

## Voir aussi {#see-also}

- [Référence de `.yerd.toml`](../reference/project-file) : chaque champ et chaque règle.
- [`yerd init`](../reference/cli/init) : la commande, sa sortie et ses codes de sortie.
- [Sites](./sites) : parcage, liaison et domaines.
- [Services et bases de données](./services) : installer et exécuter les moteurs.
