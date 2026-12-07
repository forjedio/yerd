# Couverture de code {#code-coverage}

Yerd intègre [**pcov**](https://github.com/krakjoe/pcov), un pilote rapide de
couverture de lignes, à chaque version de PHP qu'il installe : vous pouvez donc
lancer votre suite de tests avec couverture (PHPUnit, Pest,
`artisan test --coverage`) sans installer ni configurer d'extension vous-même.

Le plus simple est la sous-commande **`yerd coverage`** : elle exécute votre
version de PHP **par défaut** avec pcov activé et transmet tout ce qui suit la
sous-commande `coverage` directement à PHP. C'est le même mécanisme de
couverture que le shim `phpcover`, mais il apparaît dans `yerd --help` sans que
le répertoire des shims soit dans votre `PATH`.

En coulisses, la couverture passe par des **shims de couverture** dédiés :
`phpcover` pour votre version de PHP par défaut, et `php<version>cover` (par
exemple `php8.4cover`) pour une version précise. Ils se trouvent dans le même
répertoire `{data}/bin` que le shim `php` habituel. `yerd coverage` utilise le
même mécanisme que `phpcover` (PHP par défaut + pcov) ; utilisez un shim
`php<version>cover` quand vous devez fixer la couverture sur une version
précise.

::: info Aucun surcoût sauf si vous le demandez
Les shims `php` et `php<version>` simples ne chargent pas pcov d'eux-mêmes : les
scripts CLI ordinaires et vos sites `.test` s'exécutent donc sans
instrumentation de couverture. pcov est chargé quand vous invoquez un shim
`…cover`, ou quand l'environnement contient
[`YERD_COVER=1`](#enabling-coverage-with-yerd-cover), que ces shims exportent
pour que les exécutions PHP imbriquées gardent la couverture, et que vous pouvez
définir vous-même. Dans tous les cas, la couverture est opt-in : rien ne charge
pcov sans que quelque chose l'ait demandé.
:::

## Lancer les tests avec couverture {#running-tests-with-coverage}

Utilisez `yerd coverage` (ou un shim de couverture) partout où vous utiliseriez
normalement `php` :

```sh
# Default PHP version, via the subcommand - args pass straight through to PHP
yerd coverage artisan test --coverage
yerd coverage vendor/bin/phpunit --coverage-text

# The same coverage mechanism, via the shim
phpcover artisan test --coverage

# Pin coverage to a specific PHP version with a versioned shim
php8.4cover vendor/bin/pest --coverage
```

::: tip `yerd coverage` transmet tout tel quel
Tout ce qui suit la sous-commande `coverage` est passé tel quel à PHP : des
options comme `--coverage` appartiennent donc à votre lanceur de tests, pas à
`yerd`. Deux petites exceptions : un `yerd coverage --help` en tête affiche
l'aide de `yerd` pour la commande (placez `--help` après votre script pour le
transmettre, par ex. `yerd coverage artisan --help`), et l'option globale
`--json` n'a aucun effet ici : comme toute autre option, elle est transmise à
PHP au lieu de produire une réponse JSON.
:::

Chaque shim de couverture fait pointer `PHPRC` vers une copie de l'ini CLI de
Yerd où pcov est activé, puis passe la main à votre script. Comme `PHPRC` est
une variable d'environnement et non une option CLI, elle est héritée par tout
processus PHP que votre script lance **par le chemin absolu de l'interpréteur**
(le style `PHP_BINARY` utilisé par le `Process` de Symfony, paratest et
l'exécution PHPUnit/Pest enfant de `artisan test`) : ces processus voient donc
eux aussi le pilote de couverture, pas seulement le processus `artisan` de
premier niveau.

Un processus enfant qui résout `php` depuis votre `PATH` (un shebang
`#!/usr/bin/env php`, phpunit-watcher, un `Process` à qui l'on passe un simple
`php`) repasse au contraire par le shim `php` de Yerd, qui définit son propre
`PHPRC` et perdrait sinon le pilote de couverture au passage. Pour ces cas, les
shims de couverture exportent aussi `YERD_COVER=1`, décrit ci-dessous.

::: tip Ajoutez le répertoire des shims à votre PATH
Les shims de couverture se trouvent dans le même répertoire `{data}/bin` que
`php` (Yerd affiche le chemin exact). Une fois celui-ci dans votre `PATH`,
`phpcover` et `php<version>cover` sont disponibles partout, juste à côté des
shims de version décrits dans [Versions de PHP](./php-versions).
:::

## Activer la couverture avec `YERD_COVER` {#enabling-coverage-with-yerd-cover}

`yerd coverage` et les shims `phpcover` / `php<version>cover` définissent
`YERD_COVER=1` dans l'environnement du processus PHP qu'ils lancent, et chaque
processus que celui-ci lance en hérite. Les shims `php` et `php<version>` simples
la lisent : quand l'environnement contient exactement `1`, le shim charge pcov
pour la version de PHP qu'**il** résout, au lieu de l'ini propre par version
qu'il utiliserait normalement. La couverture survit donc à un passage par le
`PATH`, et un processus enfant qui tourne sur une autre version de PHP obtient la
build pcov de cette version.

Vous pouvez aussi la définir vous-même : c'est la solution pour les lanceurs de
tests qui démarrent leurs propres processus PHP au lieu d'être lancés sous un
shim de couverture :

```sh
# Pest / PHPUnit watch mode - the watcher spawns the php runs itself
YERD_COVER=1 vendor/bin/phpunit-watcher watch

# Or turn it on for a whole shell session
export YERD_COVER=1
```

::: warning Exactement `1`, rien d'autre
Seule la valeur littérale `1` active la couverture. Non définie, vide, `0`,
`true` ou toute autre valeur signifie désactivée : une variable `YERD_COVER`
oubliée ne peut donc pas instrumenter discrètement tout ce que vous exécutez.
:::

Deux limites à connaître :

- **Elle s'applique aux shims `php` et `php<version>`.** Les shims `wp`,
  `composer` et `laravel` ainsi que `yerd exec` font de toute façon pointer
  `PHPRC` vers l'ini propre par version : ils ne tiennent donc pas compte de
  `YERD_COVER`. Une exécution de `composer` imbriquée dans un shim de couverture
  tourne donc sans couverture, mais tout `php` qu'elle lance depuis votre `PATH`
  respecte toujours la variable `YERD_COVER` héritée.
- **Elle ne fait jamais échouer votre commande.** Si pcov n'est pas disponible
  pour la version que le shim résout (une
  [ancienne version](./php-versions#legacy-php-versions), ou une build pas encore
  récupérée), le shim affiche un avis d'une ligne sur stderr et exécute votre
  commande normalement, sans couverture.

## Automatique, par version {#automatic-per-version}

Vous n'avez rien à installer ni à activer. Chaque fois que vous installez une
version de PHP, Yerd récupère en arrière-plan la build pcov correspondante et
(re)crée son shim de couverture. L'extension est téléchargée depuis les releases
de [`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext), vérifiée
par SHA-256 et stockée à côté de vos installations de PHP, dans
`{data}/php-ext/php-<version>/pcov.so` : à côté de l'installation, si bien
qu'une mise à jour **corrective** de PHP ne la supprime jamais.

- **`phpcover`** suit toujours votre version
  [par défaut globale](./php-versions#the-global-default), résolue à
  l'exécution : changez la version par défaut avec `yerd use` et `phpcover`
  suit.
- **`php<version>cover`** est créé pour chaque version installée et supprimé
  quand vous désinstallez cette version.

::: info Nécessite une build publiée correspondante
Comme l'[extension `yerd-dump`](./laravel-dumps#the-php-extension), pcov dépend
de l'ABI : une build par version mineure de PHP, par OS et par architecture. Si
aucune build n'a encore été publiée pour votre version exacte de PHP et votre
plateforme, le shim de couverture indique que pcov n'est pas installé pour cette
version au lieu de s'exécuter sans couverture. La récupération se fait au mieux
et ne bloque jamais l'installation de PHP.
:::

::: warning Pas de couverture sur les anciennes versions de PHP
pcov n'est pas compilé pour les [anciennes versions](./php-versions#legacy-php-versions)
(7.4 / 8.0 / 8.1, PHP < 8.2). `phpcover`, `php7.4cover` / `php8.0cover` /
`php8.1cover` et `yerd coverage` renvoient tous une **erreur** sur une ancienne
version au lieu de s'exécuter.
:::

::: warning Unix uniquement
Les shims de couverture ne sont créés que sur macOS et Linux. Ils ne sont pas
générés sur les autres plateformes.
:::

## Fonctionnement {#how-it-works}

Le binaire `yerd` est un binaire **multi-appel** : avant d'analyser le moindre
argument CLI, il vérifie le nom sous lequel il a été invoqué. Les entrées
`phpcover` et `php<version>cover` de `{data}/bin` sont des liens symboliques
vers `yerd` lui-même ; quand `yerd` reconnaît l'un de ces noms, il résout le bon
binaire PHP CLI ainsi que le `pcov.so` de cette version, écrit une copie de l'ini
CLI de Yerd en y ajoutant les directives `extension`/`pcov.enabled` de pcov, puis
lance PHP via `exec` avec `PHPRC` pointant vers cette copie. Invoqué sous tout
autre nom, il revient à la CLI normale : les shims propres `php`/`php<version>`
ne sont donc pas touchés.

`yerd coverage` atteint ce **même** chemin de code par l'autre côté : au lieu de
se baser sur le nom d'invocation, la sous-commande passe ses arguments transmis
à la même logique de shim de couverture, pour la version par défaut. Les deux
points d'entrée, sous-commande et shim, partagent donc une seule
implémentation.

## Voir aussi {#see-also}

- [Versions de PHP](./php-versions) - installer des versions et les shims `php`/`php<version>`.
- [Insights](./laravel-dumps) - utilise l'autre extension servie depuis `yerd-php-ext`.
- [Déboguer avec Xdebug](./xdebug#code-coverage-with-xdebug) - couverture des branches et des chemins avec `XDEBUG_MODE=coverage phpdebug`.
