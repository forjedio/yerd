# Xdebug {#xdebug}

`yerd xdebug` active et désactive l'**Xdebug intégré** pour une version de PHP
installée. Yerd télécharge un `xdebug.so` précompilé et vérifié par SHA-256 la première fois
que vous activez une version, et ne le charge dans le pool FPM (web) de cette version que tant que
l'interrupteur est activé. Quand il est désactivé, Xdebug n'est pas chargé du tout. Les shims `phpdebug` /
`php<version>debug` le chargent pour une seule commande CLI.

Pour le pas-à-pas (configuration de l'IDE, mode déclencheur, profilage, dépannage), voir le
guide [Déboguer avec Xdebug](../../guide/xdebug).

## Synopsis {#synopsis}

```sh
yerd xdebug on [VERSION] [--mode <MODE>[,<MODE>...]] [--trigger | --always]
yerd xdebug off [VERSION]
yerd xdebug status
```

| Commande | Description |
| --- | --- |
| `yerd xdebug on [VERSION]` | Activer Xdebug pour le pool web d'une version, en le téléchargeant d'abord si nécessaire. |
| `yerd xdebug off [VERSION]` | Le désactiver. Le pool redémarre sans Xdebug ; le téléchargement est conservé. |
| `yerd xdebug status` | Afficher chaque version installée comme `on`, `off` ou `not available`, avec ses modes et son déclencheur de démarrage. |

`VERSION` est de la forme `major.minor` (par ex. `8.4`) et doit être installée. Si elle est omise, c'est
votre [version globale par défaut](../../guide/php-versions#the-global-default)
qui est utilisée.

## Options de `on` {#flags-for-on}

| Option | Description |
| --- | --- |
| `--mode <MODES>` | Liste `xdebug.mode` séparée par des virgules, parmi `debug`, `develop`, `coverage`, `profile`, `trace`, `gcstats`. `off` est rejeté (utilisez `yerd xdebug off`), tout comme une liste vide. Xdebug ne collecte automatiquement les statistiques du GC que lorsque chaque requête démarre une session : activer Xdebug avec `gcstats` et `--trigger` est donc rejeté (un appel explicite à `xdebug_start_gcstats()` dans votre code est une autre voie). `yerd xdebug off` fonctionne toujours, même si cette combinaison est enregistrée. |
| `--trigger` | Ne démarrer une session qu'en présence d'un déclencheur (`xdebug.start_with_request = trigger`), sous forme de cookie, de paramètre de requête ou de paramètre POST. `XDEBUG_TRIGGER` démarre tous les modes ; `XDEBUG_SESSION` ne démarre que le débogage pas à pas (`debug`), pas le profilage ni le traçage. |
| `--always` | Démarrer une session à chaque requête (`xdebug.start_with_request = yes`). Incompatible avec `--trigger`. |

Une option que vous omettez conserve la valeur actuelle de la version : `yerd xdebug on`
après `yerd xdebug off` rétablit donc les modes et le démarrage choisis la dernière fois. Une
version qui n'a jamais été configurée part des valeurs par défaut : `--mode debug`
et `--always`.

```sh
yerd xdebug on                              # default PHP, step debugging on every request
yerd xdebug on 8.4 --trigger                # only when the browser sends a trigger
yerd xdebug on 8.4 --mode debug,develop     # debugging plus Xdebug's dev helpers
yerd xdebug on 8.3 --mode profile --trigger # profile the requests you trigger
yerd xdebug off 8.4
yerd xdebug status
```

## Ce que définit `on` {#what-on-sets}

Tant qu'une version est activée, son pool FPM démarre avec `zend_extension=<xdebug.so>`
et ces directives sur la ligne de commande :

| Directive | Valeur |
| --- | --- |
| `xdebug.mode` | les modes choisis, séparés par des virgules (par défaut `debug`) |
| `xdebug.start_with_request` | `yes` (`--always`) ou `trigger` (`--trigger`) |
| `xdebug.client_host` | `127.0.0.1` |
| `xdebug.client_port` | `9003` (la valeur par défaut ; votre IDE doit suivre toute modification) |
| `xdebug.log_level` | `0` (pas de bruit « Could not connect to debugging client » quand aucun IDE n'écoute) |
| `opcache.jit` | `disable` (Xdebug et le JIT ne peuvent pas fonctionner ensemble) |
| `xdebug.output_dir` | `{data}/xdebug`, uniquement quand `profile`, `trace` ou `gcstats` est choisi |

`client_host`, `client_port`, `log_level` et `output_dir` peuvent être surchargés par
version avec [`yerd php ini set`](./php#custom-ini-directives), par exemple
`yerd php ini set 8.4 xdebug.client_port 9000`. `xdebug.mode`,
`xdebug.start_with_request` et `opcache.jit` appartiennent à l'interrupteur : une directive
libre portant l'un de ces noms n'est pas rendue dans le pool tant qu'Xdebug est
activé.

## Comportement {#behaviour}

- **Seul le pool de cette version redémarre.** Activer ou désactiver une version, ou modifier
  ses modes ou son démarrage pendant qu'elle est activée, redémarre le pool de cette version s'il est en cours d'exécution, et aucun
  autre. Une requête qui ne change rien n'enregistre ni ne redémarre rien.
  (Dans l'application de bureau, vous pouvez modifier les modes d'une version désactivée ; cela
  les enregistre simplement pour la prochaine fois. Le bouton **Appliquer** de l'application n'envoie que les champs que vous avez
  modifiés et ne change jamais l'activation d'Xdebug.)
- **Attente bornée.** Le téléchargement et le test de chargement disposent de 90 secondes. Au-delà, le
  démon abandonne avec `xdebug_unavailable` (« délai dépassé … ») et rien n'est
  enregistré, redémarré ni remplacé.
- **Téléchargement et test de chargement à la première utilisation.** Le premier `on` pour une version
  télécharge son `xdebug.so` depuis la publication
  [`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext),
  vérifie son SHA-256, le stocke dans `{data}/php-ext/php-<version>/xdebug.so`,
  et teste son chargement avec le PHP de cette version avant d'enregistrer quoi que ce soit. Tant qu'une
  version est activée, Yerd revérifie le fichier par rapport à la publication à chaque démarrage du
  démon. Désinstaller la version de PHP supprime le fichier et ses réglages.
- **Jamais chargé deux fois.** `on` refuse de s'exécuter tant qu'un Xdebug est enregistré avec
  [`yerd php ext`](./php#custom-extensions) pour cette version (nommé `xdebug`, ou
  n'importe quel `xdebug.so`), et `yerd php ext add` refuse un Xdebug tant que celui qui est géré
  est activé.
- **La CLI simple n'est pas touchée.** `php`, `php<version>`, `composer`, `laravel`,
  `wp` et `yerd exec` ne chargent jamais Xdebug. Utilisez les shims de débogage ci-dessous.

`--json` affiche la réponse `PhpVersions` du démon, dont la table `xdebug` contient le
`{enabled, modes, start}` de chaque version configurée et dont la liste `xdebug_versions`
contient les versions installées pour lesquelles Xdebug est disponible. Les trois sous-commandes
renvoient cette réponse.

## Disponibilité {#availability}

Xdebug est publié pour **PHP 8.2, 8.3, 8.4 et 8.5** sur **macOS (Apple
Silicon)** et **Linux (x86_64 et aarch64)**. Il n'est pas disponible pour les
[anciennes versions de PHP](../../guide/php-versions#legacy-php-versions) (7.4 / 8.0 / 8.1) ni
sur les Mac Intel. `yerd xdebug status` affiche ces versions comme `not available`.

## Erreurs {#errors}

| Situation | Erreur |
| --- | --- |
| La version n'est pas installée | `not_found` : installez-la d'abord avec `yerd install php <version>`. |
| Activation d'une ancienne version | `legacy_restricted` : « Xdebug n'est pas disponible pour l'ancienne version PHP … ». La *désactiver* réussit et ne change rien. |
| Aucune build pour cette version ou cette plateforme | `xdebug_unavailable` : « Xdebug n'est pas compilé pour PHP … sur … ». |
| Le téléchargement a échoué (hors ligne, proxy, fichier absent de la publication) | `xdebug_unavailable` : « impossible de télécharger Xdebug pour PHP … ». Rien n'est enregistré. |
| Un Xdebug enregistré à la main est chargé pour cette version | `already_exists` : supprimez-le avec `yerd php ext remove <version> <name>`. |
| Le téléchargement ou le test de chargement dure plus de 90 secondes | `xdebug_unavailable`, indiquant que le délai est dépassé. Rien n'est enregistré. |
| Le `.so` téléchargé ne se charge pas | `extension_load_failed`. Rien n'est enregistré. |
| Un réglage rejeté par le démon, comme une liste de modes vide | `invalid_setting`. Rien n'est enregistré. |
| `{data}/xdebug` ne peut pas être créé alors que `profile`, `trace` ou `gcstats` est activé (par exemple parce qu'un fichier occupe ce chemin) | Une erreur qui nomme le dossier et indique quoi corriger. Rien n'est enregistré ; répéter la requête après avoir corrigé le chemin crée le dossier. |
| `--mode off`, un mode inconnu, ou `--trigger` avec `--always` | Erreur d'utilisation (code de sortie `2`), avant tout contact avec le démon. |

## Shims de débogage : `phpdebug` et `php<version>debug` {#debug-shims-phpdebug-and-php-version-debug}

Les shims de débogage exécutent une commande CLI avec Xdebug chargé, quel que soit l'état de
l'interrupteur web. Ils se trouvent dans `{data}/bin`, à côté des shims `php` et `phpcover` :

- **`phpdebug`** suit votre version globale par défaut.
- **`php<version>debug`** (par ex. `php8.4debug`) existe pour chaque version installée
  pour laquelle Xdebug est publié sur cette plateforme (pas pour les anciennes
  versions ni sur les Mac Intel).

Yerd ne gère qu'un alias de débogage qui est un lien pointant vers un binaire enveloppe `yerd`,
qu'il s'agisse de l'actuel ou d'une copie plus ancienne (par exemple après le déplacement
de l'application). Si `{data}/bin/phpdebug` (ou un alias versionné) est autre chose,
y compris un lien vers un autre programme ou un lien cassé vers une autre cible
manquante, Yerd le laisse en place et journalise un avertissement au lieu de l'écraser.
Un lien vers un binaire `yerd` est redirigé vers l'actuel si nécessaire.

```sh
phpdebug artisan migrate                         # step-debug an artisan command
php8.4debug vendor/bin/phpunit --filter MyTest   # step-debug a single test
XDEBUG_MODE=coverage phpdebug vendor/bin/phpunit --coverage-text
phpdebug -m | grep -i xdebug                     # prints Xdebug
```

Ils utilisent les mêmes valeurs par défaut que l'interrupteur (mode `debug`, démarrage à chaque exécution,
`127.0.0.1:9003`, journalisation silencieuse, JIT désactivé), puis appliquent par-dessus vos directives CLI
par version : les surcharges faites avec `yerd php ini set` s'appliquent donc ici aussi. La variable
d'environnement `XDEBUG_MODE` propre à Xdebug remplace le mode pour une exécution.

Un shim de débogage a besoin du `xdebug.so` de cette version sur le disque. S'il n'a pas encore été
téléchargé, le shim vous indique d'exécuter `yerd xdebug on <version>` une fois ; vous
pouvez le repasser à `off` juste après si vous ne voulez que le débogage en CLI, et
le téléchargement est conservé. Les shims échouent plutôt que de s'exécuter sans Xdebug, et refusent
de s'exécuter quand un Xdebug enregistré à la main est déjà chargé pour cette version. Ils n'existent que sur
macOS et Linux.

Voir [Couverture de code](../../guide/code-coverage) pour `phpcover`, le shim de couverture
basé sur pcov, plus rapide.

## Voir aussi {#see-also}

- [Déboguer avec Xdebug](../../guide/xdebug) : configuration de l'IDE, mode déclencheur, profilage et dépannage.
- [PHP](./php) : extensions personnalisées et directives ini par version.
- [Référence de configuration](../configuration#php) : la table `[php.xdebug]`.
