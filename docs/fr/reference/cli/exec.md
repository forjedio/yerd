# Exec et Which {#exec-and-which}

`yerd exec` exécute des outils PHP avec la version de PHP qu'utilise un **site**, plutôt
qu'avec la [version globale par défaut](../../guide/php-versions#the-global-default), et des outils Node
(`node`, `npm`, `npx`) avec la version de Node choisie pour le projet (voir
[Résolution de Node](#node-resolution)). `yerd which` indique quel binaire
serait utilisé, sans rien exécuter.

La version d'un site détermine la façon dont il est **servi**, mais les shims `php` et `composer`
nus pointent toujours vers la version globale par défaut. Dans un site en 8.3 alors que votre
version par défaut est la 8.5, `php artisan` et `composer install` s'exécutent donc avec un autre
PHP que les requêtes web du site. Ces deux commandes comblent cet écart ; les
shims eux-mêmes ne changent pas.

Comme `coverage`, `path` et `elevate`, aucune de ces deux commandes ne correspond à une requête IPC :
`exec` se remplace directement par PHP (en héritant de vos stdin/stdout/stderr,
de vos arguments et du code de sortie), et `which` se contente d'afficher un chemin. (Tenter de faire passer
l'une ou l'autre par l'IPC est une erreur d'utilisation explicite.) Le seul aller-retour avec le démon est la
recherche du site en coulisses.

```sh
yerd exec [--site <NAME>] <php|composer|node|npm|npx> [ARGS...]
yerd which [--json] [--site <NAME>] <php|node|npm|npx>
```

| Commande | Description |
| --- | --- |
| `yerd exec php [ARGS...]` | Exécuter la CLI PHP du site, en passant `ARGS` à PHP. |
| `yerd exec composer [ARGS...]` | Exécuter le phar Composer inclus avec le PHP du site. |
| `yerd exec --site <NAME> …` | Utiliser la version du site nommé au lieu de celle du répertoire courant. |
| `yerd which php` | Afficher le chemin absolu du binaire PHP qu'utiliserait `yerd exec`. |
| `yerd which --json php` | Afficher `{path, version, site, source}` pour ce binaire. |

| Option | Description |
| --- | --- |
| `--site <NAME>` | Résoudre à partir de ce site au lieu du répertoire courant. N'a jamais de repli : un nom inconnu est une erreur. |
| `--json` | `which` uniquement. Produire en JSON le chemin résolu, avec sa version et son origine. |

```sh
cd ~/Sites/my-app                # served on 8.3
yerd exec php -v                 # PHP 8.3.x
yerd exec php artisan migrate
yerd exec composer install       # the bundled phar, under 8.3
yerd exec --site blog php -v     # blog's version, from anywhere

yerd which php                   # /…/php/php-8.3/bin/php
yerd --json which php            # {"path":"…","version":"8.3","site":"my-app","source":"site"}
```

`which` suit exactement le même chemin de résolution que `exec` : il ne peut donc jamais afficher un chemin
que `exec` n'exécuterait pas réellement.

## Résolution {#resolution}

| Où vous l'exécutez | Quel PHP |
| --- | --- |
| Dans un site enregistré | la version enregistrée de ce site |
| En dehors de tout site | la version globale par défaut |
| Avec `--site <NAME>` | la version enregistrée de ce site, depuis n'importe où |

Les sites imbriqués se résolvent vers la correspondance **la plus spécifique**, et la correspondance se fait sur la
racine du projet du site, pas sur sa racine servie : un site Laravel servi depuis
`public/` se résout donc toujours depuis la racine du projet, où se trouvent `artisan` et
`composer.json`.

Chaque site enregistré se résout vers une version concrète : `source` vaut donc `site` même
pour un site que vous n'avez jamais épinglé explicitement, car il n'existe pas d'état « non épinglé ». Un site
**lié** enregistre la version globale par défaut au moment où il est lié et **ne** change **pas**
si vous modifiez ensuite la version par défaut ; un site **parqué** suit la version par défaut actuelle
sauf s'il est épinglé. Voir
[CLI tenant compte du site](../../guide/php-versions#site-aware-cli-yerd-exec-and-yerd-which)
pour savoir pourquoi, et comment changer délibérément la version d'un site.

En mode `--json`, `source` vaut `site` quand la version provient d'un site et
`default` sinon, `site` valant alors `null`.

## Résolution de Node {#node-resolution}

Pour `node`, `npm` et `npx`, les deux commandes appliquent cet ordre de priorité :

1. Le `.nvmrc` ou `.node-version` le plus proche dans le répertoire courant ou ses
   parents, en s'arrêtant à la racine du projet enregistré. Dans un même répertoire,
   `.nvmrc` l'emporte ; sinon, c'est le répertoire le plus proche qui l'emporte.
2. La préférence enregistrée par `yerd node use <version> --site <name>`.
3. La version globale par défaut définie par `yerd node use <version>`.

En dehors des sites enregistrés, c'est le fichier de projet le plus proche dans n'importe quel parent qui s'applique. Avec
`--site`, la recherche commence à la racine du projet du site nommé : le fichier de projet à sa racine
s'applique donc quel que soit le répertoire d'appel. Les sites enregistrés imbriqués utilisent la
racine la plus spécifique. Un fichier de projet dans un sous-répertoire remplace celui de la racine au sein de son
projet : un `.node-version` plus proche l'emporte donc sur un `.nvmrc` plus éloigné.

`.nvmrc` et `.node-version` acceptent une seule version majeure, mineure ou exacte, numérique, avec un préfixe
`v` facultatif, ainsi que `node` (la version installée la plus récente), `lts/*` (la version installée
la plus récente enregistrée comme LTS) et `lts/<codename>`, comme `lts/iron` (la version installée la plus récente
de cette ligne LTS, nom de code insensible à la casse). Les espaces en début et en fin
sont ignorés. `default`, les commentaires et le reste de la syntaxe nvm ne sont pas pris en charge et échouent
clairement. Une ancienne installation à version unique (`{data}/tools/node`) compte comme LTS, puisque
cet installateur ne récupérait que la dernière LTS : `lts/*` peut donc aussi la sélectionner ; elle n'a
aucun nom de code enregistré, donc `lts/<codename>` ne le peut pas. Ces alias fonctionnent aussi avec
`yerd install tool node <alias>` et `yerd node use <alias>`.

Un fichier de projet vide, illisible, non pris en charge ou sans correspondance est une erreur (code de sortie `2`) ;
il ne se rabat jamais sur une préférence de site ni sur la version par défaut. Les versions
manquantes échouent aussi, avec une indication d'installation. Un `yerd.toml` absent compte comme une
configuration vide ; les autres échecs d'E/S de configuration sortent avec le code `74`.
La résolution de Node pour un projet nécessite la liste des sites en direct du démon : un démon
injoignable donne le code de sortie `69`, y compris en dehors des sites. L'avertissement existant de PHP et son repli
sur la version par défaut restent inchangés.

npm et npx exécutent leur point d'entrée inclus avec l'interpréteur Node sélectionné.
Le répertoire bin de la version sélectionnée est ajouté au début de `PATH` : les processus `node`,
`npm` et `npx` lancés utilisent donc la même version. `which` indique le binaire node
ou le point d'entrée npm/npx et, avec `--json`, une version exacte et une `source` valant
`nvmrc`, `node-version`, `site` ou `default`.

L'inspecteur de site de l'application de bureau définit la même préférence enregistrée et avertit
quand un fichier de projet la remplace.

## Comportement de transmission {#passthrough-behaviour}

Tout ce qui suit l'outil lui est transmis tel quel : aucun séparateur `--` n'est donc
nécessaire, et les options propres à yerd doivent venir **avant** lui :

```sh
yerd exec --site blog php -v     # --site is yerd's
yerd exec composer show --json   # --json is Composer's
yerd exec php -r 'echo PHP_VERSION;'
```

- **`-h` / `--help` vont à l'outil** : `yerd exec composer --help` affiche donc
  l'aide de Composer, pas celle de yerd. Utilisez `yerd help exec` pour l'aide de cette commande.
  C'est différent de [`coverage`](./coverage), où un `--help` en tête appartient à yerd.
- Le `--json` global n'est **pas** interprété par `yerd exec` : il parvient à
  l'outil, puisque `yerd exec composer show --json` doit produire le JSON de Composer.
  Avec `coverage`, c'est une exception à la remarque « `--json` sur chaque commande »
  de la [vue d'ensemble](./). `yerd which --json` n'est pas concerné : `which` n'exécute
  rien, donc `--json` y appartient à yerd.
- `yerd exec` sort avec le code de sortie de l'outil : il s'intègre donc en CI exactement
  comme l'interpréteur qu'il enveloppe.

`yerd exec composer` exécute le même phar inclus que le shim `composer`, simplement
avec le PHP du site, et fait en plus pointer `PHPRC` vers l'ini CLI généré
de cette version.

## Modes d'échec {#failure-modes}

Les deux commandes échouent plutôt que d'exécuter silencieusement le mauvais PHP :

- **Une version enregistrée mais non installée est une erreur** (code de sortie `2`), et non un repli
  silencieux sur la version par défaut : c'est précisément ce décalage silencieux que ces commandes existent pour
  éviter. Installez-la (`yerd install php 8.3`) et réessayez.
- **`--site` n'a jamais de repli.** Un nom inconnu est une erreur d'utilisation (code de sortie `2`) ;
  si le démon ne tourne pas pour le résoudre, la sortie se fait avec le code `69`. Nommer un site est une
  instruction, pas une indication.
- **Sans `--site`, un démon injoignable signifie simplement « pas dans un site »** pour
  PHP (`php`, `composer`) : la version globale par défaut est utilisée, avec un avertissement sur stderr,
  puisque dans un site cela se résoudrait sinon silencieusement vers la mauvaise version.
  Les commandes Node (`yerd exec node|npm|npx`, `yerd which node|npm|npx`) ont besoin de la
  liste des sites du démon et sortent plutôt avec le code `69`, même en dehors d'un site.
- **Unix uniquement.** Les deux commandes sont disponibles sur macOS et Linux.

Voir [Codes de sortie](./#exit-codes) pour le tableau complet.

## Voir aussi {#see-also}

- [Guide des versions de PHP](../../guide/php-versions#site-aware-cli-yerd-exec-and-yerd-which) : la version narrative de cette page.
- [PHP](./php) : installer des versions, la version globale par défaut et l'épinglage d'un site.
- [Outils](./tooling) : le shim `composer` et le reste du répertoire des shims.
- [Couverture](./coverage) : l'autre commande de transmission.
