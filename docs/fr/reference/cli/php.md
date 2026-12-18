# PHP {#php}

Yerd télécharge des builds PHP statiques précompilées et exécute un pool FPM par version installée. Le [guide des versions de PHP](../../guide/php-versions) traite ce sujet en détail.

## Choisir la version {#choosing-the-version}

Le comportement de la commande `use` dépend du nombre d'arguments :

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd use <VERSION>` | Définir la version par défaut **globale** : le shim `php` du terminal et la version de repli des sites. | `yerd use 8.5` |
| `yerd use <SITE> <VERSION>` | Définir la version de PHP d'un seul site, désigné par son nom. | `yerd use blog 8.3` |
| `yerd use <SITE> --default` | Retirer l'épinglage d'un site, pour qu'il suive la version globale par défaut. | `yerd use blog --default` |

```sh
yerd use 8.5          # global default for the `php` shim and new sites
yerd use blog 8.3     # pin one site to 8.3
```

Après un `yerd use <version>` global réussi (en sortie lisible uniquement), `yerd` affiche une indication sur le répertoire qui contient le shim `php` géré, et vous avertit si un autre `php` apparaît plus tôt dans votre `PATH` et le masquerait.

::: warning `yerd use` refuse une ancienne version comme version par défaut
`yerd use <VERSION>` est refusé pour une [ancienne version](../../guide/php-versions#legacy-php-versions) qui n'est plus prise en charge
(7.4 / 8.0 / 8.1) : une ancienne version ne peut pas être la version globale par défaut. `yerd use <SITE> <VERSION>`
en accepte toujours une, en l'épinglant à ce seul site.
:::

## Gérer les versions installées {#managing-installed-versions}

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd install php <VERSION> [--legacy]` | Installer une version de PHP (télécharge une build statique précompilée). | `yerd install php 8.5` |
| `yerd uninstall php <VERSION>` | Désinstaller une version de PHP (supprime ses fichiers ; bloqué si elle est utilisée). | `yerd uninstall php 8.3` |
| `yerd update php [VERSION]` | Mettre à jour une version de PHP vers la dernière version publiée. Omettez la version pour mettre à jour toutes les versions installées. | `yerd update php` |
| `yerd restart php [VERSION]` | Redémarrer un pool PHP FPM. Omettez la version pour redémarrer tous les pools en cours d'exécution. | `yerd restart php 8.5` |
| `yerd list php [--check] [--available]` | Lister les versions de PHP installées et la version globale par défaut. | `yerd list php` |

```sh
yerd install php 8.5      # download + run an 8.5 FPM pool
yerd update php           # update all installed versions to latest
yerd update php 8.5       # update just 8.5
yerd restart php          # restart every running pool
yerd uninstall php 8.3    # remove 8.3 (refused if a site still uses it)
```

### L'option `--legacy` {#the-legacy-flag}

`7.4`, `8.0` et `8.1` sont des [anciennes versions](../../guide/php-versions#legacy-php-versions) qui ne sont plus prises en charge,
servies depuis un manifeste distinct. En installer une exige l'option explicite `--legacy` :

```sh
yerd install php 7.4 --legacy
```

Sans `--legacy`, `yerd install php 7.4` affiche un avertissement de fin de prise en charge et
refuse l'installation. Pour une version prise en charge, `--legacy` n'a aucun effet (elle est acceptée mais inutile).

### Options de `yerd list php` {#yerd-list-php-flags}

| Option | Description |
| --- | --- |
| `--check` | Interroger la distribution maintenant pour actualiser l'état « mise à jour disponible ». Sans elle, l'état provient du cache du démon (aucun accès réseau). |
| `--available` | Lister plutôt les versions installables depuis la distribution, en signalant celles déjà installées. **A priorité sur `--check`.** |

```sh
yerd list php                 # installed versions, from cache (no network)
yerd list php --check         # installed versions, freshly checking for updates
yerd list php --available     # everything installable, tagging what you have
```

Les versions installées s'affichent une par ligne ; la version par défaut actuelle est marquée `(default)`, et toute version pour laquelle une version plus récente existe affiche `update available: <installed> -> <latest>`. Chaque version installée reçoit ensuite une section `PHP <version>:` qui liste ses surcharges par version, ses directives ini personnalisées et la [taille de son pool FPM](#fpm-pool-size) ; la ligne du pool s'affiche toujours, avec `(default)` pour une version que vous n'avez pas modifiée. Si rien n'est installé, `yerd list php` suggère `yerd install php <default>`.

`yerd list php --available` affiche aussi, en fin de liste, une section **Anciennes versions (plus prises en charge - sans couverture, sans dumps, ne peuvent pas être par défaut)** qui liste les
[anciennes versions](../../guide/php-versions#legacy-php-versions) installables, en signalant
celles déjà installées ; la section est omise s'il n'y en a aucune.

## Réglages ini globaux de PHP {#global-php-ini-settings}

`set` et `unset` gèrent les valeurs ini globales par défaut appliquées à **chaque** version installée. `set` écrit une valeur ; `unset` rétablit la valeur par défaut intégrée de PHP (par convention, le protocole utilise une valeur vide).

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd set php <SETTING> <VALUE> [--only <VERSION>]` | Définir une valeur ini par défaut. Avec `--only`, seule cette version installée est concernée (une surcharge par version). | `yerd set php memory_limit 512M` |
| `yerd unset php <SETTING> [--only <VERSION>]` | Rétablir la valeur intégrée de PHP. Avec `--only`, seule la surcharge de cette version est supprimé (la valeur globale par défaut s'applique de nouveau). | `yerd unset php memory_limit` |

```sh
yerd set php memory_limit 512M
yerd set php display_errors On
yerd unset php memory_limit
yerd set php memory_limit 1G --only 8.3    # only PHP 8.3 gets 1G
yerd unset php memory_limit --only 8.3     # 8.3 inherits the global value again
```

**Priorité :** la valeur effective d'une version est sa surcharge `--only` s'il est défini, sinon
la valeur globale, sinon la valeur par défaut intégrée de PHP. Modifier une valeur par version
ne redémarre **que** le pool de cette version ; une modification globale redémarre tous les pools
en cours d'exécution. Les valeurs par version survivent à la désinstallation puis à la réinstallation de la version.

Le nom du réglage (et, pour `set`, la valeur) est validé côté client avant la connexion : une faute de frappe ou une valeur de forme incorrecte donne donc une erreur d'utilisation nette plutôt qu'un aller-retour. Les réglages pris en charge sont :

| Réglage | Forme |
| --- | --- |
| `memory_limit` | taille en octets (par ex. `512M`), ou `-1` pour illimité |
| `max_execution_time` | entier |
| `max_input_time` | entier |
| `max_file_uploads` | entier |
| `upload_max_filesize` | taille en octets (par ex. `64M`) |
| `post_max_size` | taille en octets (par ex. `64M`) |
| `display_errors` | indicateur booléen (par ex. `On` / `Off`) |
| `error_reporting` | une expression `error_reporting` |
| `ffi.enable` | activé/désactivé (par ex. `on` / `off`) ; désactivé par défaut. Web (FPM) uniquement : `on` écrit `php_admin_value[ffi.enable] = true` pour que FFI fonctionne dans les requêtes web (nécessaire pour php-vips) ; `off` ou l'absence de valeur conserve la valeur par défaut `preload` de PHP. La CLI autorise déjà FFI. libvips s'installe séparément |

::: tip Astuce
Les réglages configurés sont réaffichés par `yerd list php` dans un bloc `settings:`, puis les surcharges, directives et taille de pool de chaque version suivent dans une section `PHP <version>:`, ce qui vous permet de confirmer ce qui est actuellement appliqué. Voir la [référence de configuration](../configuration) pour savoir comment ils sont stockés et rendus dans la configuration FPM.
:::

## Extensions personnalisées {#custom-extensions}

`yerd php ext` enregistre des extensions PHP supplémentaires (`.so`) que les builds de Yerd
n'incluent pas. Une extension enregistrée se charge à la fois dans l'environnement FPM (web) **et** dans la CLI
de sa version. Les extensions natives sont liées à l'ABI d'une version mineure de PHP : chacune est donc
enregistrée pour une seule version.

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd php ext add <VERSION> <PATH> [--zend] [--name <NAME>]` | Enregistrer une extension pour une version. | `yerd php ext add 8.5 /opt/php/pecl/scrypt.so` |
| `yerd php ext remove <VERSION> <NAME>` | Supprimer une extension enregistrée, par son nom. | `yerd php ext remove 8.5 scrypt` |
| `yerd php ext list` | Lister les extensions enregistrées, regroupées par version. | `yerd php ext list` |

```sh
yerd php ext add 8.5 /opt/homebrew/lib/php/pecl/20250925/scrypt.so
yerd php ext add 8.5 /opt/php/ioncube_loader.so --zend --name ioncube
yerd php ext list
yerd php ext remove 8.5 scrypt
```

- `VERSION` est de la forme `major.minor` (par ex. `8.5`) et doit être installée.
- `PATH` doit être un chemin absolu se terminant par `.so`, sans caractères de contrôle,
  NUL, `"` ni `$` (les espaces sont autorisés). Il est validé côté client avant la
  connexion : un chemin incorrect donne donc une erreur d'utilisation nette plutôt qu'un aller-retour.
- `--zend` la charge comme `zend_extension` (à la manière d'opcache) plutôt que comme
  simple `extension`.
- `--name` définit l'identifiant utilisé pour la suppression et l'affichage ; par défaut, c'est le nom de base du `.so`.

Lors d'un `add`, le démon **teste le chargement** du `.so` avec le PHP de cette version et
le rejette s'il ne se charge pas (build pour une autre version, dépendance manquante, ou extension
Zend enregistrée sans `--zend`) : une mauvaise extension donne ainsi une erreur claire plutôt
qu'un pool cassé. `add`/`remove` redémarrent le pool FPM de cette version s'il est en cours d'exécution.

::: tip Xdebug est intégré
Inutile d'enregistrer Xdebug vous-même : Yerd l'inclut pour PHP 8.2-8.5 et
l'active par version avec [`yerd xdebug on`](./xdebug). Tant que l'Xdebug géré
d'une version est activé, `add` refuse un `xdebug.so` pour cette version, et
`yerd xdebug on` refuse de s'exécuter tant qu'un Xdebug enregistré à la main est chargé : il n'est donc
jamais chargé deux fois. Voir [Déboguer avec Xdebug](../../guide/xdebug).
:::
`yerd php ext list` signale par `(missing!)` toute extension dont le `.so` est absent
du disque. Voir la [référence de configuration](../configuration#php) pour savoir comment le
registre est stocké.

## Directives ini personnalisées {#custom-ini-directives}

`yerd php ini` définit des directives ini libres pour **une seule** version installée : les
directives que la liste typée de Yerd ne couvre pas, généralement des réglages d'extension
comme `apc.shm_size` ou `opcache.jit_buffer_size`. Elles s'appliquent au pool FPM (web)
de cette version et à sa CLI.

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd php ini set <VERSION> <NAME> <VALUE>` | Définir une directive pour une version installée. | `yerd php ini set 8.3 apc.shm_size 128M` |
| `yerd php ini unset <VERSION> <NAME>` | Supprimer une directive. | `yerd php ini unset 8.3 apc.shm_size` |
| `yerd php ini list` | Lister les surcharges par version, les directives et les tailles de pool (même sortie que `yerd list php`). | `yerd php ini list` |

```sh
yerd php ext add 8.3 /opt/php/pecl/mongodb.so          # 1. load the extension
yerd php ini set 8.3 mongodb.debug stderr               # 2. configure it
yerd php ini list
yerd php ini unset 8.3 mongodb.debug
```

Les noms et les valeurs sont **validés dans leur forme** (aucun caractère de contrôle ni
métacaractère ini `[ ] = ; #`), mais pas dans leur sens : une directive bien formée que PHP
ne reconnaît pas est simplement ignorée par PHP. Les directives que Yerd gère par des
chemins typés sont refusées avec une indication de la bonne commande : les huit
[réglages autorisés](#global-php-ini-settings) (utilisez `yerd set php`,
éventuellement avec `--only`), `extension`/`zend_extension` (utilisez `yerd php ext`),
et `openssl.cafile`/`curl.cainfo` (Yerd gère le bundle d'autorités de certification).

Dans la configuration du pool FPM, une directive est rendue sous la forme `php_value[name] = value`
(FPM convertit les directives à valeur booléenne) ; dans l'ini CLI de la version, elle est rendue sous la forme
d'une simple ligne `name = value`. Définir ou supprimer une directive ne redémarre que le pool de cette
version, et les directives survivent à la désinstallation puis à la réinstallation de la
version.

Tant que l'[Xdebug géré](./xdebug) d'une version est activé, les directives
`xdebug.mode`, `xdebug.start_with_request` et `opcache.jit` définies ici ne sont pas
rendues dans le pool de cette version (Yerd les définit sur la ligne de commande de FPM).
Toute autre directive `xdebug.*`, comme `xdebug.client_port`, s'applique toujours et
remplace la valeur de Yerd.

Les réglages propres au bloc de pool de FPM (tout ce qui commence par `pm.`) ne sont **pas** des
directives ini et sont refusés ici, avec un renvoi vers
[`yerd php pool`](#fpm-pool-size).

## Taille du pool FPM {#fpm-pool-size}

`yerd php pool` définit combien de workers PHP une version installée peut exécuter à la
fois. Il s'agit du `pm.max_children` de FPM, qui s'applique uniquement au pool web
(FPM) de cette version, jamais à sa CLI.

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd php pool set <VERSION> max_children <N>` | Définir le plafond de workers d'une version installée. | `yerd php pool set 8.4 max_children 32` |
| `yerd php pool unset <VERSION> max_children` | Rétablir le plafond par défaut de 16. | `yerd php pool unset 8.4 max_children` |
| `yerd php pool list` | Lister les surcharges par version, les directives et les tailles de pool (même sortie que `yerd list php`). | `yerd php pool list` |

```sh
yerd php pool set 8.4 max_children 32
yerd php pool list
#   pm.max_children = 32  (overrides default 16)
yerd php pool unset 8.4 max_children
```

La valeur par défaut est **16** et la plage acceptée va de **1 à 1024**. Yerd exécute chaque
pool en mode `ondemand` de FPM : les workers sont lancés à l'arrivée des requêtes plutôt que
préalloués, et relever le plafond ne coûte donc rien tant que le pool est inactif.
Un worker inactif est conservé dix minutes avant de s'arrêter : les pages rechargées pendant
une session de travail réutilisent ainsi un worker déjà chaud.
Relevez-le quand les requêtes commencent à s'accumuler derrière des traitements longs : workers de file d'attente,
exécutions de tests en parallèle, ou nombreux onglets de navigateur ouverts sur le même site.

Définir ou réinitialiser le plafond ne redémarre que le pool de cette version, et la
valeur survit à la désinstallation puis à la réinstallation de la version. Dans l'application de bureau,
le même réglage se trouve dans la carte **Configuration par version**, sous **Taille du pool
FPM**.

## Journal FPM {#fpm-log}

`yerd php logs` affiche la fin du journal FPM d'une version. Il contient ce que
PHP écrit lui-même, et non ce que votre application journalise : erreurs
fatales et erreurs de syntaxe, « Allowed memory size exhausted », délais
`max_execution_time` dépassés, avertissements, workers plantés et messages du
pool FPM. C'est là qu'il faut regarder quand une page renvoie une erreur 500
vide et que rien n'apparaît dans le journal de votre application ni dans
[Insights](../../guide/laravel-dumps).

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd php logs <VERSION> [-n N]` | Afficher les `N` dernières lignes (100 par défaut). | `yerd php logs 8.4 -n 50` |

Le journal ne couvre que le processus du démon en cours : chaque nouveau
lancement du démon commence un nouveau fichier, donc les lignes d'une exécution
précédente n'apparaissent pas. `yerd restart daemon` redémarre sur place et
continue d'écrire dans le même fichier. Les lignes proviennent des 64 Kio de fin
du fichier, donc un `-n` élevé peut afficher moins de lignes que demandé. Pour une
version dont le pool n'a pas encore démarré, la commande affiche `aucune sortie de journal`.
Dans l'application de bureau, ouvrez le menu **···** d'un site PHP
et choisissez **Journal PHP** pour suivre en direct le journal de la version de
ce site (les sites Laravel Rust et Laravel Go n'en ont pas).
