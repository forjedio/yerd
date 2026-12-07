# Couverture {#coverage}

`yerd coverage` exécute votre version de PHP **par défaut** avec le pilote de couverture de lignes
[pcov](../../guide/code-coverage) inclus activé, puis transmet
tel quel à PHP tout ce qui suit la sous-commande `coverage`. C'est la porte d'entrée visible
du shim `phpcover` : le même mécanisme de couverture, mais accessible
depuis `yerd --help` sans que le répertoire des shims soit dans votre `PATH`.

Comme `elevate`/`path`, elle ne correspond **pas** à une requête IPC : elle lance PHP par `exec`
directement dans votre terminal (en héritant de vos stdin/stdout/stderr, de vos arguments et du
code de sortie) au lieu de demander quoi que ce soit au démon. (Tenter de la faire passer
par l'IPC est une erreur d'utilisation explicite.)

```sh
yerd coverage [ARGS...]
```

| Commande | Description |
| --- | --- |
| `yerd coverage [ARGS...]` | Exécuter la version de PHP par défaut avec pcov activé, en passant `ARGS` à PHP. |

```sh
yerd coverage artisan test --coverage         # Laravel / Pest / PHPUnit
yerd coverage vendor/bin/phpunit --coverage-text
yerd coverage -r 'var_dump(extension_loaded("pcov"));'   # prints bool(true)
```

Le code de sortie du processus est celui de PHP : `yerd coverage` s'intègre donc en CI exactement
comme l'interpréteur qu'il enveloppe.

::: tip Besoin plutôt du pilote de couverture d'Xdebug ?
pcov ne fait que de la couverture de lignes. Pour la couverture des chemins et des branches, exécutez votre suite avec le
shim de débogage Xdebug : `XDEBUG_MODE=coverage phpdebug vendor/bin/phpunit
--path-coverage`. C'est plus lent que pcov ; voir
[Déboguer avec Xdebug](../../guide/xdebug#code-coverage-with-xdebug) et
[`yerd xdebug`](./xdebug).
:::

## Épingler une version {#pinning-a-version}

`yerd coverage` suit toujours votre [version globale par défaut](../../guide/php-versions#the-global-default).
Pour épingler la couverture à une version précise, utilisez plutôt directement le shim cover
de cette version :

```sh
php8.4cover vendor/bin/pest --coverage
php8.5cover artisan test --coverage
```

## Comportement de transmission {#passthrough-behaviour}

Tout ce qui suit la sous-commande `coverage` est transmis tel quel à PHP : les options
appartiennent donc à votre script ou à votre lanceur de tests, pas à `yerd` :

- Un `yerd coverage --help` (ou `-h`) **en tête** affiche l'aide de `yerd` pour la
  commande, car `--help` est une option intégrée de `yerd`. Pour transmettre `--help` à votre
  script, placez-la après le nom du script : `yerd coverage artisan --help`.
- Toutes les autres options, y compris `--version` et le `--json` global, sont transmises
  à PHP. `yerd coverage` produit donc la sortie de PHP, jamais une réponse JSON du
  démon, et `--json` n'a aucun effet. C'est la seule commande où la remarque
  « `--json` sur chaque commande » de la [vue d'ensemble](./) ne s'applique pas.

## Environnement {#environment}

Les trois portes d'entrée de la couverture, `yerd coverage`, `phpcover` et
`php<version>cover`, définissent `YERD_COVER=1` dans l'environnement du processus PHP
qu'elles lancent par `exec`, et chaque processus qu'il lance en hérite.

| Variable | Valeur | Effet |
| --- | --- | --- |
| `YERD_COVER` | `1` | Les shims simples `php` / `php<version>` chargent pcov pour la version qu'**ils** résolvent, au lieu de l'ini propre à chaque version. |
| `YERD_COVER` | non définie, vide, `0`, toute autre valeur | Aucun effet : les shims simples se comportent normalement. |

Seule la valeur littérale `1` active la couverture ; la lecture est volontairement stricte
pour qu'une valeur parasite ne puisse pas instrumenter silencieusement chaque exécution de PHP. Définissez-la vous-même pour
les lanceurs de tests qui lancent leurs propres processus PHP au lieu de s'exécuter via un
shim cover :

```sh
YERD_COVER=1 vendor/bin/phpunit-watcher watch
```

Si pcov n'est pas disponible pour la version que résout un shim simple (une ancienne version,
ou une build pas encore récupérée), le shim affiche un avis d'une ligne sur stderr et
**exécute la commande normalement, sans couverture**. Il n'échoue pas. Seuls les shims
`php` / `php<version>` tiennent compte de la variable : les shims `wp`, `composer` et
`laravel` ainsi que `yerd exec` définissent leur propre `PHPRC` dans tous les cas. Voir
[Couverture de code · Activer la couverture avec `YERD_COVER`](../../guide/code-coverage#enabling-coverage-with-yerd-cover).

## Modes d'échec {#failure-modes}

Ces cas concernent les portes d'entrée de la couverture, `yerd coverage` et les shims `phpcover` /
`php<version>cover`, qui échouent plutôt que de s'exécuter sans couverture. Ils ne
décrivent **pas** le chemin `YERD_COVER` ci-dessus, où un shim simple se rabat plutôt sur une
exécution normale.

- Si la version par défaut résolue n'a pas encore de build pcov publiée pour votre système et votre
  architecture, `yerd coverage` signale que pcov n'est pas installé pour cette
  version au lieu de s'exécuter sans couverture. La récupération en arrière-plan est
  faite au mieux et ne bloque jamais l'installation de PHP.
- **Pas de prise en charge des anciennes versions.** pcov n'est pas compilé pour les [anciennes versions de PHP](../../guide/php-versions#legacy-php-versions)
  (7.4 / 8.0 / 8.1, PHP < 8.2). `yerd coverage`, `phpcover` et les shims versionnés
  `php7.4cover` / `php8.0cover` / `php8.1cover` échouent tous sur une ancienne
  version au lieu de s'exécuter.
- **Unix uniquement.** La couverture est disponible sur macOS et Linux ; elle n'est pas générée sur
  les autres plateformes.

## Voir aussi {#see-also}

- [Guide de la couverture de code](../../guide/code-coverage) : comment pcov est inclus et comment fonctionnent les shims cover.
- [PHP](./php) : installer des versions et définir la version globale par défaut que suit `yerd coverage`.
- [Xdebug](./xdebug) : le shim `phpdebug`, pour une couverture basée sur Xdebug.
