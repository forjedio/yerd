# Déboguer avec Xdebug {#debugging-with-xdebug}

Yerd fournit [**Xdebug**](https://xdebug.org) 3.5 pour PHP 8.2-8.5, pour que vous
puissiez déboguer pas à pas vos sites `.test`, profiler les requêtes lentes ou
déboguer une commande CLI sans compiler ni enregistrer d'extension vous-même.
C'est un **interrupteur par version** : activez-le pour la version de PHP que
vous déboguez, et toutes les autres versions continuent de tourner à pleine
vitesse.

::: info Aucun surcoût quand il est désactivé
Quand Xdebug est désactivé pour une version, Yerd ne le charge pas du tout : le
pool PHP-FPM de cette version démarre exactement comme sans prise en charge de
Xdebug. Les commandes `php`, `composer` et `laravel` habituelles ne le chargent
jamais non plus. Xdebug n'est chargé que là où vous l'avez demandé.
:::

## L'activer {#turning-it-on}

### Dans l'application de bureau {#in-the-desktop-app}

Ouvrez la page **PHP**, choisissez une version dans la liste et basculez
l'interrupteur dans la section **Xdebug** de son inspecteur. L'interrupteur
s'applique immédiatement : la première fois, Yerd télécharge Xdebug pour cette
version, vérifie qu'il se charge et redémarre le pool de cette version avec lui.
La liste affiche ensuite **Xdebug activé** pour la version.

<ThemedImage light="/images/xdebug-settings-light.webp" dark="/images/xdebug-settings-dark.webp" alt="La page PHP avec PHP 8.4 sélectionné et défilée jusqu'à sa section Xdebug : l'interrupteur activé, les modes Débogage pas à pas et Aides au développement sélectionnés, l'option de démarrage Uniquement avec un déclencheur avec un bouton Appliquer, et l'indication du port de l'IDE ; la liste affiche Xdebug activé pour 8.4" />

La même section permet de choisir les [modes](#modes) et de décider si Xdebug
démarre à **chaque requête** ou seulement **avec un déclencheur**. Ces choix
sont mis en attente : modifiez-les, puis appuyez sur **Appliquer**. Appliquer
n'enregistre que ce que vous avez modifié et laisse l'interrupteur tel quel, ce
qui permet de configurer les modes d'une version pendant que Xdebug est
désactivé. Si vous avez des modifications non appliquées au moment
d'**activer** l'interrupteur, elles sont enregistrées avec lui, sans passer par
**Appliquer**. Le **désactiver** les laisse en attente.

La première fois que vous activez une version, le téléchargement et la
vérification du chargement peuvent prendre un moment. S'ils ne sont pas terminés
en 90 secondes, Yerd abandonne, vous signale le dépassement du délai et ne
change rien ; vérifiez votre connexion et réessayez.

### Depuis la ligne de commande {#from-the-command-line}

```sh
yerd xdebug on          # your default PHP version
yerd xdebug on 8.4      # a specific version
yerd xdebug status      # which versions have it on
yerd xdebug off 8.4     # back to full speed
```

Seul le pool de cette version redémarre. Les sites sur d'autres versions ne sont
pas touchés. Consultez la [référence de `yerd xdebug`](../reference/cli/xdebug)
pour toutes les options.

Les agents IA connectés via [`yerd mcp`](./ai-agents) peuvent faire de même avec
l'outil `set_xdebug`. Son argument `enabled` est facultatif : omettez-le pour ne
changer que les modes ou le démarrage et laisser Xdebug activé ou désactivé tel
quel.

## Ce que Yerd configure {#what-yerd-sets-up}

D'emblée, activer Xdebug vous donne :

| Réglage | Valeur | Pourquoi |
| --- | --- | --- |
| Mode | `debug` | Débogage pas à pas. |
| Démarrage | à chaque requête (`xdebug.start_with_request = yes`) | Votre IDE reçoit une connexion dès que vous chargez une page. |
| Adresse de l'IDE | `127.0.0.1:9003` | Le port par défaut de Xdebug 3, sur votre propre machine. |
| Journalisation | silencieuse (`xdebug.log_level = 0`) | Pas de message « Could not connect to debugging client » à chaque requête quand votre IDE n'écoute pas. |
| JIT | désactivé (`opcache.jit = disable`) | Xdebug et le JIT d'OPcache ne peuvent pas fonctionner ensemble. OPcache lui-même reste actif. |

Il ne vous reste donc qu'à demander à votre IDE d'écouter sur le port 9003 (ou
sur votre propre `xdebug.client_port`, si vous le
[surchargez](#changing-the-port-and-other-settings)).

::: tip Désactivez-le quand vous avez terminé
Même quand personne n'écoute, Xdebug ralentit chaque requête dans laquelle il
est chargé. Désactivez-le quand vous avez fini de déboguer, ou passez en
[mode déclencheur](#trigger-mode) pour qu'il ne démarre que sur demande.
:::

## Configurer votre IDE {#setting-up-your-ide}

Vos sites sont servis directement depuis vos dossiers de projet : les chemins
de fichiers sont donc identiques pour Xdebug et votre éditeur, et **aucun
mappage de chemins n'est nécessaire**.

### VS Code {#vs-code}

Installez l'extension [PHP Debug](https://marketplace.visualstudio.com/items?itemName=xdebug.php-debug),
puis ajoutez un `.vscode/launch.json` à votre projet :

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "name": "Listen for Xdebug",
      "type": "php",
      "request": "launch",
      "port": 9003
    }
  ]
}
```

Lancez **Listen for Xdebug** depuis le panneau Exécuter et déboguer, placez un
point d'arrêt et chargez la page dans votre navigateur.

### PhpStorm {#phpstorm}

1. Dans **Settings → PHP → Debug**, vérifiez que le **Debug port** de Xdebug
   inclut `9003` (la valeur par défaut est `9000,9003`).
2. Cliquez sur **Start Listening for PHP Debug Connections** dans la barre
   d'outils.
3. Placez un point d'arrêt et chargez la page. La première fois, PhpStorm vous
   demande d'accepter la connexion entrante de votre site ; acceptez-la et il
   crée une entrée de serveur pour cet hôte `.test`.

::: info Projet ouvert via un lien symbolique ?
Si vous avez ouvert le projet dans votre éditeur via un autre chemin que celui
que Yerd sert (par exemple via un lien symbolique), Xdebug signale le chemin
réel et les points d'arrêt ne correspondront pas. Ouvrez le dossier réel, ou
ajoutez un mappage de chemins.
:::

## Mode déclencheur {#trigger-mode}

Démarrer à chaque requête est le plus simple pour commencer, mais cela signifie
que chaque chargement de page (y compris les ressources servies par PHP et les
appels `fetch` en arrière-plan) tente d'ouvrir une session. Le **mode
déclencheur** n'en ouvre une que lorsque la requête le demande :

```sh
yerd xdebug on 8.4 --trigger
```

ou choisissez l'option de déclencheur dans la section Xdebug de l'application de
bureau et appuyez sur **Appliquer**.

Le déclencheur est un cookie, un paramètre de requête ou un paramètre POST, et
celui qui fonctionne dépend du mode :

- **`XDEBUG_TRIGGER`** démarre tous les modes : débogage, profilage et traçage.
  Ajoutez `?XDEBUG_TRIGGER=1` à une URL, ou définissez-le comme cookie.
- **`XDEBUG_SESSION`** ne démarre que le **débogage pas à pas**. Il ne produit
  ni profil ni trace.

Le moyen le plus simple de définir un déclencheur est une extension d'aide
Xdebug pour votre navigateur (cherchez « Xdebug helper » dans la boutique
d'extensions de votre navigateur) : cliquez sur son icône, choisissez **Debug**
(ou **Profile** / **Trace**) et rechargez. Revenez au mode « à chaque requête »
avec `yerd xdebug on 8.4 --always`.

## Modes {#modes}

Xdebug ne fait pas que du débogage pas à pas. Choisissez n'importe quelle
combinaison avec `--mode` (ou les cases à cocher de l'application de bureau) :

| Mode | Ce qu'il fait |
| --- | --- |
| `debug` | Débogage pas à pas avec votre IDE (par défaut). |
| `develop` | Aides au développement : sortie de `var_dump()` plus riche et traces de pile en cas d'erreur. |
| `coverage` | Couverture de code, y compris la couverture des branches et des chemins. |
| `profile` | Écrit un profil cachegrind par requête. |
| `trace` | Écrit une trace des fonctions par requête. |
| `gcstats` | Statistiques du ramasse-miettes, collectées automatiquement dès le début de chaque requête. Cette collecte automatique n'a lieu que lorsque chaque requête ouvre une session, jamais via un déclencheur ; Yerd refuse donc d'activer Xdebug avec `gcstats` et le mode déclencheur en même temps. (Appeler `xdebug_start_gcstats()` depuis votre propre code démarre explicitement la collecte, quel que soit le réglage de démarrage.) Désactiver Xdebug est toujours permis, même avec cette paire enregistrée. |

```sh
yerd xdebug on 8.4 --mode debug,develop
```

Au moins un mode est nécessaire. Pour désactiver Xdebug, utilisez
`yerd xdebug off` (`off` n'est pas un mode). Votre choix est mémorisé, donc
`yerd xdebug off` suivi de `yerd xdebug on` rétablit les mêmes modes et le même
démarrage.

::: warning Le profilage et le traçage sont lourds
`profile` et `trace` écrivent un fichier pour **chaque** requête sur laquelle
ils s'exécutent, et ralentissent fortement ces requêtes. Associez-les à
`--trigger` pour ne profiler que les requêtes que vous choisissez.
:::

### Sortie des profils et des traces {#profile-and-trace-output}

Quand `profile`, `trace` ou `gcstats` est sélectionné, Yerd fait pointer
`xdebug.output_dir` vers un dossier `xdebug` de son répertoire de données et le
crée pour vous :

| OS | Dossier de sortie |
| --- | --- |
| macOS | `~/Library/Application Support/io.yerd.Yerd/xdebug` |
| Linux | `~/.local/share/yerd/xdebug` (ou `$XDG_DATA_HOME/yerd/xdebug`) |

Les profils sont nommés `cachegrind.out.<pid>` et s'ouvrent dans KCachegrind,
QCachegrind ou le visualiseur de profils de PhpStorm. Le dossier n'est pas
nettoyé pour vous : supprimez les anciens fichiers quand vous avez terminé. Pour
écrire ailleurs, surchargez le répertoire (voir la section suivante).

Si Yerd ne peut pas créer ce dossier alors que Xdebug est activé avec l'un de
ces modes (par exemple parce qu'un fichier occupe déjà ce chemin), la requête
échoue avec une erreur qui nomme le dossier et indique quoi corriger, et rien
n'est enregistré. Corrigez le chemin et renvoyez la même requête : Yerd crée
alors le dossier, même si les réglages eux-mêmes n'ont pas changé.

## Changer le port et d'autres réglages {#changing-the-port-and-other-settings}

Les valeurs par défaut conviennent à un IDE local, mais vous pouvez les
surcharger par version avec
[`yerd php ini`](../reference/cli/php#custom-ini-directives). Par exemple, pour
conserver une ancienne configuration d'IDE qui écoute sur le port de Xdebug 2 :

```sh
yerd php ini set 8.4 xdebug.client_port 9000
```

Vos propres directives `xdebug.client_host`, `xdebug.client_port`,
`xdebug.log_level`, `xdebug.output_dir`, `xdebug.idekey` et autres `xdebug.*`
l'emportent sur les valeurs de Yerd. Trois réglages appartiennent à
l'interrupteur et ne peuvent être modifiés que par lui : `xdebug.mode` et
`xdebug.start_with_request` (utilisez `--mode` et `--trigger` / `--always`), et
`opcache.jit`, qui reste désactivé tant que Xdebug est activé. Une directive
que vous définissez avec l'un de ces noms est ignorée pour le pool de cette
version jusqu'à ce que vous désactiviez Xdebug.

Quand Xdebug est activé, le pool d'une version ignore aussi `XDEBUG_MODE`,
`XDEBUG_CONFIG` et les variables de déclenchement (comme `XDEBUG_SESSION`)
présentes dans l'environnement du démon, pour qu'une variable du shell ne puisse
pas modifier discrètement les réglages de l'interrupteur. Utilisez
`yerd php ini` pour tout ce que vous auriez mis dans `XDEBUG_CONFIG`.

## Déboguer des commandes CLI avec `phpdebug` {#debugging-cli-commands-with-phpdebug}

L'interrupteur web n'affecte que vos sites. Pour déboguer une commande artisan,
un job de file d'attente lancé à la main ou un test isolé, exécutez-le via un
**shim de débogage** :

```sh
phpdebug artisan migrate:fresh --seed
php8.4debug vendor/bin/phpunit --filter InvoiceTest
```

- **`phpdebug`** exécute votre version de PHP [par défaut](./php-versions#the-global-default)
  avec Xdebug chargé.
- **`php<version>debug`** (par exemple `php8.4debug`) épingle une version. Il en
  existe un pour chaque version installée pour laquelle Xdebug est publié sur
  votre plateforme ; les versions anciennes et les Mac Intel n'en ont donc pas.

Yerd ne gère qu'un alias de débogage qui est un lien pointant vers un binaire
d'enveloppe `yerd`, y compris une ancienne copie laissée lors d'un déplacement
de l'application. Si quoi que ce soit d'autre se trouve déjà à
`{data}/bin/phpdebug` (ou à un alias de débogage versionné), y compris un lien
vers un autre programme ou un lien cassé vers une autre cible manquante, Yerd
n'y touche pas et journalise un avertissement au lieu de le remplacer.
Renommez ou supprimez ce fichier et redémarrez Yerd pour obtenir le shim de
débogage.

Ils se trouvent dans `{data}/bin` à côté des shims `php` et `phpcover` : une
fois ce dossier dans votre `PATH`, ils fonctionnent partout. Ils utilisent les
mêmes valeurs par défaut que l'interrupteur web et reprennent vos directives
`yerd php ini` par version, que l'interrupteur web de la version soit activé ou
non. Vos directives `xdebug.*` surchargent les valeurs par défaut du shim, mais
le JIT d'OPcache reste toujours désactivé sous un shim de débogage.

Un shim de débogage a besoin du téléchargement de Xdebug pour cette version.
S'il n'est pas encore là, le shim vous invite à exécuter une fois
`yerd xdebug on <version>`. Cela active aussi le débogage pour vos sites ; si
vous ne voulez que la CLI, exécutez `yerd xdebug off <version>` juste après. Le
téléchargement est conservé.

::: info Les mises à jour suivent l'interrupteur web
Tant que l'interrupteur web d'une version est activé, Yerd compare son
`xdebug.so` à la dernière version publiée à chaque démarrage du démon et le met
à jour si nécessaire. Une version que vous n'utilisez que via `phpdebug` garde
la copie déjà téléchargée ; activez son interrupteur une fois pour la rafraîchir.
:::

Seul le processus du shim lui-même (et les processus PHP qu'il lance par chemin
absolu, comme les processus enfants de PHPUnit) charge Xdebug. Un processus
enfant qui exécute `php` depuis votre `PATH` obtient le shim `php` habituel,
sans Xdebug.

### Couverture de code avec Xdebug {#code-coverage-with-xdebug}

Yerd fournit aussi pcov, qui est le moyen le plus rapide d'obtenir la couverture
des lignes : voir [Couverture de code](./code-coverage) et `phpcover`. Utilisez
la couverture de Xdebug quand vous avez besoin de la **couverture des branches
ou des chemins**, que pcov ne fournit pas. La variable `XDEBUG_MODE` propre à
Xdebug fait passer le shim de débogage du débogage à la couverture le temps
d'une exécution :

```sh
XDEBUG_MODE=coverage phpdebug vendor/bin/phpunit --coverage-text
XDEBUG_MODE=coverage phpdebug vendor/bin/phpunit --path-coverage --coverage-html coverage
```

| | `phpcover` (pcov) | `XDEBUG_MODE=coverage phpdebug` |
| --- | --- | --- |
| Couverture des lignes | oui | oui |
| Couverture des branches / chemins | non | oui |
| Vitesse | rapide | nettement plus lent |
| Téléchargement | automatique avec chaque installation de PHP | au premier `yerd xdebug on <version>` |

## Disponibilité {#where-it-s-available}

Xdebug est compilé pour **PHP 8.2, 8.3, 8.4 et 8.5** sur :

- **macOS** sur Apple Silicon
- **Linux** sur x86_64 et aarch64

Il n'est pas disponible pour les [versions anciennes de PHP](./php-versions#legacy-php-versions)
(7.4, 8.0, 8.1) ni sur les Mac Intel. Ces versions apparaissent comme
**indisponible** dans `yerd xdebug status` et l'application de bureau, et
`yerd xdebug on` explique pourquoi. Le `.so` est téléchargé depuis les versions
publiées de [`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext),
vérifié par SHA-256 et stocké dans `{data}/php-ext/php-<version>/xdebug.so`.
Désinstaller une version de PHP supprime sa copie et ses réglages Xdebug.

## Dépannage {#troubleshooting}

**Le point d'arrêt n'est jamais atteint.**

- Vérifiez que votre IDE écoute réellement sur le port de Xdebug : **9003** par
  défaut, ou le `xdebug.client_port` que vous avez défini pour cette version.
  `lsof -nP -iTCP:9003 -sTCP:LISTEN` (avec votre port à la place de 9003) doit
  afficher votre éditeur. Si un autre programme occupe le port, arrêtez-le ou
  [déplacez Xdebug sur un autre port](#changing-the-port-and-other-settings).
- Vérifiez que Xdebug est activé pour la version qu'utilise ce site :
  `yerd xdebug status`, et `yerd sites` pour la version de PHP du site.
- En [mode déclencheur](#trigger-mode), assurez-vous que l'extension d'aide est
  réglée sur **Debug** et rechargez la page.
- Xdebug se connecte de PHP à votre IDE via `127.0.0.1`, donc un pare-feu gêne
  rarement. Si votre IDE tourne ailleurs (une VM, un conteneur, une machine
  distante), définissez `xdebug.client_host` sur son adresse avec
  `yerd php ini set` et autorisez les connexions entrantes sur ce port (9003,
  sauf si vous avez modifié `xdebug.client_port`) dans le pare-feu de cette
  machine.
- Pour voir ce que fait Xdebug, dirigez son journal vers un fichier accessible
  en écriture et augmentez temporairement le niveau de journalisation, puis
  lisez ce fichier après avoir chargé la page :
  `yerd php ini set 8.4 xdebug.log /tmp/xdebug.log` et
  `yerd php ini set 8.4 xdebug.log_level 7`. Définir seulement le niveau
  n'écrit rien, car Xdebug n'a pas de fichier journal par défaut. Faites `unset`
  sur les deux ensuite.

**Composer ou un outil abandonne Xdebug quand il est lancé via `phpdebug`.**
Composer, PHPStan, Psalm et d'autres outils utilisent
[`composer/xdebug-handler`](https://github.com/composer/xdebug-handler), qui
relance le processus sans Xdebug pour rester rapide. Pour déboguer l'un d'eux,
définissez la variable de désactivation de l'outil, par exemple
`COMPOSER_ALLOW_XDEBUG=1 phpdebug path/to/composer.phar install` pour Composer
(les autres outils documentent leur propre variable ou option
`<TOOL>_ALLOW_XDEBUG`). Le shim `composer` habituel ne charge jamais Xdebug, donc
les exécutions normales de Composer ne sont pas affectées.

**« a hand-registered Xdebug … is loaded ».** Vous avez enregistré votre propre
`xdebug.so` avec `yerd php ext add` avant que Xdebug soit intégré. Charger deux
copies casse PHP, donc Yerd refuse. Supprimez la vôtre et utilisez celle
fournie :

```sh
yerd php ext list                  # find the name, e.g. xdebug
yerd php ext remove 8.4 xdebug
yerd xdebug on 8.4
```

Si vous aviez aussi défini `xdebug.mode` avec `yerd php ini`, vous pouvez le
supprimer également (`yerd php ini unset 8.4 xdebug.mode`) : l'interrupteur le
définit désormais.

**« Xdebug is not built for PHP … on … ».** Cette version ou votre plateforme
n'est pas [prise en charge](#where-it-s-available). Utilisez une version prise
en charge pour le site que vous déboguez.

**« couldn't download Xdebug for PHP … ».** Le premier `on` doit télécharger
l'extension. Vérifiez votre connexion, ou votre
[proxy sortant](./corporate-networks) si vous êtes derrière un proxy, et
réessayez. Rien n'est enregistré quand le téléchargement échoue.

**L'activation de Xdebug expire.** Le téléchargement et la vérification du
chargement disposent de 90 secondes. Au-delà, Yerd s'arrête avec une erreur
`xdebug_unavailable` indiquant le dépassement du délai, et rien ne change :
Xdebug reste dans son état précédent. Une connexion lente ou bloquée en est la
cause habituelle ; réessayez.

**La page est lente même sans IDE ouvert.** C'est Xdebug qui ouvre une session à
chaque requête. Désactivez-le, ou passez en [mode déclencheur](#trigger-mode).

## Voir aussi {#related}

- [Référence de `yerd xdebug`](../reference/cli/xdebug) - chaque commande, option et erreur.
- [Versions de PHP](./php-versions) - réglages par version, extensions personnalisées et directives ini.
- [Couverture de code](./code-coverage) - pcov et les shims `phpcover`.
- [Référence de configuration](../reference/configuration#php) - comment `[php.xdebug]` est stocké.
