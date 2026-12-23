# Le démon {#the-daemon}

`yerdd` est un processus d'arrière-plan non privilégié, propre à chaque utilisateur, qui détient tout ce que fait Yerd à l'exécution : le proxy inverse qui répond aux requêtes `.test`, le répondeur DNS intégré pour `*.test` et les pools PHP-FPM supervisés. La CLI `yerd` et l'application de bureau sont des clients légers qui lui parlent via un socket local ; ils ne réimplémentent jamais sa logique.

::: info Une seule source de vérité
Le démon détient la configuration et la table de routage active. Quand vous lancez `yerd link` ou `yerd secure`, la CLI envoie une requête, le démon la valide, l'enregistre dans `yerd.toml` et remplace son routeur en mémoire. La CLI et l'interface graphique ne peuvent donc pas être en désaccord. Consultez [Sites](./sites) et le [protocole IPC](/developer/ipc-protocol).
:::

Pour l'architecture interne (câblage des tâches, canal d'arrêt, ordre des verrous), consultez [le fonctionnement interne de yerdd](/developer/binaries/yerdd).

## Ce que détient le démon {#what-the-daemon-owns}

`yerdd serve` démarre et supervise :

| Sous-système | Rôle |
|---|---|
| Proxy inverse | Un proxy `hyper` + `tokio-rustls` sur les ports HTTP/HTTPS, qui achemine chaque hôte `.test` vers son site et son pool PHP. Consultez [HTTPS et certificats](./https). |
| Répondeur DNS | Un résolveur limité à la boucle locale qui répond à `*.test`. Consultez [DNS et domaines .test](./dns). |
| Pools PHP-FPM | Un pool supervisé par version de PHP installée, démarré à la demande. Consultez [Versions de PHP](./php-versions). |
| Serveur IPC | Un écouteur sur socket Unix pour la CLI et l'application de bureau. Consultez [l'application de bureau](./desktop-app). |
| Vérificateur de mises à jour | Recherche de nouvelles versions correctives de PHP toutes les 12 heures (et de nouvelles versions correctives de Node avec le même minuteur, tant qu'une version de Node est installée), et de nouvelles versions de Yerd environ toutes les 4 heures (vérifiées immédiatement si l'information est périmée au lancement de l'application de bureau). Notification uniquement : il n'installe jamais rien. |
| AC locale | Charge (ou, au premier lancement, génère) l'autorité de certification locale utilisée pour émettre les certificats de chaque site. |

Tout cela s'exécute sous votre utilisateur, jamais en root. Les seules opérations nécessitant des privilèges (approuver l'AC, configurer le résolveur du système, accorder la capacité sur les ports) sont réalisées une fois par un assistant séparé et audité. Consultez [Élévation et privilèges](./elevation).

## Lancer le démon {#running-the-daemon}

Il n'y a qu'une commande : `serve`, qui s'exécute au premier plan.

```sh
yerdd serve
```

Deux options :

| Option | Effet |
|---|---|
| `-v`, `--verbose` | Augmente la verbosité. `-v` correspond à debug, `-vv` à trace. Répétable. |
| `-c`, `--config <PATH>` | Utilise un fichier de configuration à un chemin personnalisé au lieu du `yerd.toml` par défaut. |

```sh
# Debug logging and a custom config
yerdd serve -v --config ~/my-yerd.toml
```

Lancer `yerdd` sans sous-commande équivaut à `yerdd serve` avec les valeurs par défaut.

::: tip En général, vous ne lancez pas yerdd à la main
Sur une installation classique, laissez l'application (ou le gestionnaire de services de votre système) le maintenir en marche (voir ci-dessous). La forme `yerdd serve &` est pratique pour une exécution depuis les sources et pour le débogage ; elle écoute alors sur `8080`/`8443`.
:::

### La CLI ne le démarre pas automatiquement {#the-cli-does-not-auto-start-it}

La CLI `yerd` est un simple client. Si le démon ne tourne pas, les commandes échouent immédiatement au lieu de le lancer en silence :

```text
daemon not running - start `yerdd`
```

Démarrez `yerdd` (via votre gestionnaire de services ou `yerdd serve &`) avant d'utiliser la CLI. `yerd doctor` signale aussi un démon arrêté. Consultez [Diagnostic](./diagnostics).

## Démarrage automatique {#autostart}

La mise en place du démarrage automatique dépend de votre plateforme et du fait que vous ayez installé l'application de bureau ou l'[installation sans interface](./headless). Les sections ci-dessous décrivent l'application de bureau ; une installation sans interface enregistre elle-même le démon avec `yerd daemon install` (voir [Installations sans interface](#headless-installs)).

::: tip Le démarrage du démon depuis l'application est limité dans le temps
Quand l'application de bureau démarre le démon (à la connexion ou via le bouton Démarrer de la barre d'état), elle limite l'appel au service sous-jacent à 15 secondes. Un appel `launchctl` ou `systemctl` bloqué ne peut pas figer l'application indéfiniment ; au-delà, l'application signale un dépassement de délai au lieu de tourner sans fin.
:::

### Linux : service utilisateur systemd {#linux-systemd-user-service}

Yerd utilise une unité systemd `--user` nommée `yerd`. L'application l'écrit dans `~/.config/systemd/user/yerd.service` quand vous démarrez le démon ou activez « Lancer le démon Yerd à la connexion » : vous ne l'installez pas à la main. Elle ressemble à ceci :

```ini
[Unit]
Description=Yerd local PHP development daemon

[Service]
Type=simple
ExecStart=/usr/bin/yerdd serve
Restart=on-failure

[Install]
WantedBy=default.target
```

Activez-la et démarrez-la sous votre utilisateur (jamais avec `sudo`) :

```sh
systemctl --user daemon-reload      # only for a freshly-dropped unit
systemctl --user enable --now yerd
```

`Restart=on-failure` relance le démon après un plantage, mais pas après un arrêt propre (par ex. un arrêt volontaire).

::: tip Le garder en marche après la déconnexion
Un service utilisateur s'arrête à la fin de votre dernière session, sauf si le maintien en vie (lingering) est activé :

```sh
loginctl enable-linger "$USER"
```
:::

::: info Écouter sur 80/443 sans privilèges
Lors d'une installation par paquet Linux (le post-install du `.deb` ou le scriptlet `.install` du paquet Arch), cette étape accorde à `yerdd` la capacité `cap_net_bind_service` pour que le démon non privilégié puisse écouter sur 80/443, et la réapplique à chaque mise à jour (le gestionnaire de paquets remplace le binaire, ce qui efface les capacités du fichier). Sans cette capacité, le démon se replie sur `8080`/`8443` et `yerd doctor` vous le signale. Consultez [Élévation et privilèges](./elevation).
:::

#### Une unité fournie par la configuration du système {#a-unit-from-the-system-configuration}

Si `/etc/systemd/user/yerd.service` existe (fourni par un administrateur ou par un système déclaratif comme NixOS), Yerd utilise cette unité. L'application n'écrit pas la sienne, car une unité dans `~/.config/systemd/user` la masquerait. Quand vous démarrez le démon depuis l'application ou lancez `yerd daemon install`, Yerd supprime aussi une unité qu'il y avait écrite auparavant, mais conserve celle que vous avez modifiée.

Une unité que vous avez modifiée masque toujours l'unité système : systemd n'exécute donc pas `/etc/systemd/user/yerd.service`. L'application ne gère pas votre unité : son réglage **Lancer le démon Yerd à la connexion** reste en lecture seule, et vous activez ou désactivez l'unité avec `systemctl --user`. Pour utiliser l'unité système, supprimez ou déplacez `~/.config/systemd/user/yerd.service`, puis rechargez systemd et redémarrez le démon :

```sh
systemctl --user daemon-reload
systemctl --user restart yerd
```

Tant que systemd exécute l'unité système, c'est la configuration du système qui décide si le démon démarre à la connexion (sur NixOS, via `wantedBy`) ; le réglage **Lancer le démon Yerd à la connexion** de l'application est donc en lecture seule. `yerd daemon install` se comporte différemment : il exécute `systemctl --user enable --now yerd`. Si la section `[Install]` de l'unité la rattache à une cible de connexion (par exemple `WantedBy=default.target`, ou `RequiredBy=` avec une telle cible), le démon démarre alors à la connexion de votre utilisateur. Si l'unité n'a pas de telle ligne (les unités NixOS n'ont pas de section `[Install]`), la commande se contente de démarrer le démon.

Quand chaque version de Yerd est installée dans un nouveau répertoire, définissez aussi dans l'unité `YERD_CLI` sur un chemin qui ne change pas, comme `/run/current-system/sw/bin/yerd`. Les commandes gérées `php`, `node` et `composer` pointent alors vers ce chemin et continuent de fonctionner après la suppression d'une ancienne version. Il doit s'agir d'un chemin absolu vers un fichier existant nommé `yerd`. Sinon, le démon consigne un avertissement et les fait pointer vers le `yerd` situé à côté de `yerdd`.

### macOS {#macos}

L'application **embarque le démon** et l'enregistre comme agent d'arrière-plan **`SMAppService`** : il apparaît donc sous le nom **Yerd** dans Réglages Système → Général → Ouverture → Autoriser en arrière-plan (attribué à l'application, avec son icône, et non à l'équipe de signature). Gérez-le depuis **Réglages → « Lancer le démon Yerd à la connexion »** dans l'application ; les options Démarrer/Arrêter/Redémarrer du menu de la barre d'état contrôlent le processus en cours pour la session actuelle.

::: tip Première autorisation
La première fois que le démon s'enregistre, macOS peut vous demander d'activer Yerd dans Ouverture. L'application affiche un bandeau avec un bouton qui vous y emmène directement. Un LaunchAgent s'exécute sous votre utilisateur, conformément au modèle sans root de Yerd.
:::

::: info Réparation automatique après une mise à jour
Une mise à jour de l'application, sur place ou automatisée, remplace tout le paquet sans pour autant déplacer l'enregistrement de launchd : livré à lui-même, celui-ci continuerait d'exécuter le `yerdd` d'avant la mise à jour. À chaque lancement, l'application compare donc sa propre version à celle qui a enregistré le démon en dernier :

- Si la version de l'application a avancé, elle force un nouvel enregistrement `SMAppService` pointant vers le nouveau paquet (désenregistrement, puis réenregistrement), pour que launchd prenne en compte le binaire mis à jour.
- Si l'enregistrement est déjà à jour mais que launchd a malgré tout perdu la tâche (`SMAppService` la signale toujours `.enabled`, mais un plantage ou un `bootout` manuel n'a laissé aucune tâche active), l'application force le même réenregistrement bien que la version n'ait pas changé, car un simple kickstart ne peut pas recréer une tâche perdue par launchd.
- Si l'application en cours d'exécution est *plus ancienne* que la version qui a enregistré le démon, elle refuse de le reconfigurer ou de le désenregistrer : une version périmée ou rétrogradée de l'application ne peut ainsi jamais faire régresser un démon plus récent.

Les tentatives de réparation automatique et leurs résultats sont ajoutés à `{cache}/yerd-gui-repair.log`, que le panneau de diagnostic de l'application de bureau affiche en continu et inclut dans « Copier le diagnostic » avec les journaux du démon lui-même. Consultez [Diagnostic](./diagnostics).
:::

Pour une exécution depuis les sources ou depuis un terminal sans l'application, démarrez directement le démon :

```sh
yerdd serve &
```

### Installations sans interface {#headless-installs}

Une [installation sans interface](./headless) n'a pas d'application pour enregistrer le démon ; c'est donc la CLI qui s'en charge :

```sh
yerd daemon install                      # Linux, as your user
sudo ~/.yerd/bin/yerd daemon install     # macOS
```

- **Linux** écrit la même unité `~/.config/systemd/user/yerd.service` que ci-dessus (pointant vers le `yerdd` de l'installation sans interface), lance `systemctl --user enable --now yerd` et active le maintien en vie pour qu'il démarre au boot sans que personne ne soit connecté. Si votre distribution ne permet qu'à un administrateur d'activer le maintien en vie, la commande affiche la ligne `sudo loginctl enable-linger <user>` à exécuter.
- **macOS** ne peut pas utiliser de LaunchAgent, qui ne s'exécute qu'une fois quelqu'un connecté au Mac. À la place, `yerd-helper` écrit un LaunchDaemon appartenant à root, `/Library/LaunchDaemons/dev.yerd.daemon.plist`, avec `UserName` défini sur vous : launchd le démarre au boot, mais `yerdd` s'exécute toujours sous votre utilisateur.

`yerd daemon start` et `yerd daemon stop` le contrôlent ensuite (sur macOS, `start` nécessite `sudo`, car la tâche se trouve dans le domaine système de launchd). Consultez [Contrôle du démon](../reference/cli/daemon).

## Cycle de vie : démarrer, arrêter, redémarrer {#lifecycle-start-stop-restart}

Sous systemd (Linux) :

```sh
systemctl --user start yerd        # start
systemctl --user stop yerd         # stop
systemctl --user restart yerd      # restart
systemctl --user status yerd       # is it running?
```

Lancé à la main, le démon s'arrête proprement sur `Ctrl-C` (`SIGINT`) ou `SIGTERM` : il diffuse un arrêt à chaque sous-système, laisse à chacun un bref délai pour se terminer, arrête les pools PHP-FPM, libère son verrou et se termine.

```sh
# Foreground: press Ctrl-C
# Backgrounded with `yerdd serve &`:
kill "$(pgrep -x yerdd)"           # sends SIGTERM
```

### Redémarrer via la CLI {#restarting-via-the-cli}

Pour relancer le démon sans votre gestionnaire de services :

```sh
yerd restart daemon
```

Cela interrompt brièvement tous les sites (ainsi que la connexion de la commande elle-même). Le démon effectue un arrêt propre puis se réexécute sur place (même PID, mêmes arguments) : cela fonctionne donc de la même façon, qu'il soit supervisé ou non.

::: tip Recharger la configuration ou redémarrer
Les modifications courantes nécessitent rarement un redémarrage complet. Les changements de site, de version de PHP et de HTTPS passent par l'IPC et prennent effet immédiatement, car le démon réanalyse les racines parquées et remplace son routeur à chaud. Utilisez `yerd restart daemon` quand vous modifiez un élément lu uniquement au démarrage, comme `dns_port` (qui doit rester fixe pour qu'une configuration de résolveur installée continue de pointer vers lui). Consultez la [Référence de configuration](../reference/configuration).
:::

## Protection contre les instances multiples {#single-instance-protection}

Un seul `yerdd` s'exécute par utilisateur. Au démarrage, il durcit son répertoire d'exécution en `0o700` et prend un verrou consultatif exclusif sur `<runtime>/yerd.lock` (de type `flock` sur Linux/macOS). Le verrou est conservé pendant toute la vie du démon et libéré à sa sortie.

Une seconde instance échoue immédiatement au lieu de se disputer le socket :

```text
another yerdd is already running (lock held at …/yerd.lock)
```

C'est le code de sortie 75 (`EX_TEMPFAIL`). Les autres échecs au démarrage utilisent des codes de style sysexits :

| Code | Signification | Cause |
|---|---|---|
| `0` | Succès | Arrêt propre |
| `70` | `EX_SOFTWARE` | Échec générique (DNS/proxy/PHP/IPC) |
| `71` | `EX_OSERR` | Erreur de plateforme ou TLS |
| `74` | `EX_IOERR` | Erreur d'E/S du système de fichiers |
| `75` | `EX_TEMPFAIL` | Un autre `yerdd` est déjà en cours d'exécution |
| `78` | `EX_CONFIG` | Erreur de configuration ou de validation |

::: tip « Déjà en cours d'exécution » mais rien n'est servi ?
Un ancien processus détient encore le verrou. Vérifiez `pgrep -x yerdd`, arrêtez-le, puis redémarrez proprement. Le répertoire d'exécution contient aussi le socket IPC (`yerd.sock`), réservé à votre utilisateur, qui sert de frontière d'accès.
:::

## Journalisation {#logging}

`yerdd` utilise `tracing` et écrit simultanément vers deux destinations : un flux compact sur stderr et un fichier durable à rotation quotidienne dans `{cache}/yerdd.<date>.log` (voir [Où le démon conserve ses fichiers](#where-the-daemon-keeps-its-files)). Le fichier est écrit sans condition, à chaque exécution, quelle que soit la manière dont le démon a été démarré et que stderr soit capturé ou non. La rotation conserve au plus 3 jours de fichiers ; les plus anciens sont supprimés automatiquement. La verbosité dépend des options `-v` et s'applique aux deux destinations :

| Option | Niveau |
|---|---|
| (aucune) | `INFO` |
| `-v` | `DEBUG` |
| `-vv` | `TRACE` |

Au niveau par défaut, la journalisation par requête du serveur DNS est plafonnée à `WARN`. Sinon, il consignerait chaque recherche entrante (y compris les résultats `NXDomain` habituels pour les noms autres que `.test` que votre système transmet) et inonderait le journal. Augmenter la verbosité lève ce plafond pour que vous puissiez observer le trafic DNS.

La destination de stderr dépend de la façon dont le démon a été démarré :

- Sous systemd (Linux), stderr va dans le journal système :

  ```sh
  journalctl --user -u yerd -f
  ```

- Lancé à la main, stderr s'affiche dans votre terminal. Redirigez-le pour le conserver :

  ```sh
  yerdd serve > ~/yerd.log 2>&1 &
  ```

::: tip Le fichier journal subsiste même quand stderr est perdu
Sous launchd ou systemd, un échec de démarrage peut ne rien laisser d'utile sur stderr. `yerdd.<date>.log` est écrit dans tous les cas : c'est donc le premier endroit à consulter. Un plantage ou une erreur de démarrage (une configuration invalide, un runtime qui ne parvient pas à se construire) y est consigné même si rien ne capturait le stderr du processus. Si le répertoire de cache ne peut être ni résolu ni créé, le démon se rabat sur stderr seul au lieu d'échouer à démarrer.
:::

::: info Le diagnostic plutôt que les journaux bruts
Pour un aperçu rapide de l'état, préférez `yerd status` (démon, ports, DNS, approbation de l'AC, pools PHP avec PID/RAM, charge) ou `yerd doctor` à la lecture des journaux. Les deux interrogent le démon en cours d'exécution via l'IPC. Consultez [Diagnostic](./diagnostics).
:::

## Où le démon conserve ses fichiers {#where-the-daemon-keeps-its-files}

`yerdd` résout au démarrage un petit ensemble de répertoires propres à l'utilisateur (selon XDG sur Linux, leurs équivalents sur macOS) :

| Répertoire | Contenu |
|---|---|
| config | `yerd.toml` (la configuration de référence) |
| data | L'AC locale (`ca.cert.pem`, `ca.key.pem`) et les certificats feuilles émis |
| state | L'état durable |
| cache | Les téléchargements, d'autres fichiers régénérables et le journal à rotation `yerdd.<date>.log` |
| runtime | Le socket IPC (`yerd.sock`) et le verrou d'instance unique (`yerd.lock`) |

Le répertoire d'exécution est sensible pour la sécurité : il est forcé en `0o700` et le socket IPC est réservé à votre utilisateur, car les droits du répertoire et du socket constituent le seul contrôle d'accès au socket. La clé privée de l'AC est réservée à son propriétaire ; le certificat de l'AC est lisible par tous, mais jamais modifiable par le groupe ou les autres, afin que l'assistant d'approbation l'accepte.

::: warning Ne lancez jamais yerdd en root
Yerd fonctionne sans root par conception. L'exécuter en root crée des fichiers appartenant à root dans vos répertoires config/data/runtime et brise la frontière de privilèges. Quand une commande a besoin de privilèges, Yerd élève un minuscule assistant audité pour cette seule étape. Consultez [Élévation et privilèges](./elevation).
:::

## Voir aussi {#see-also}

- [Premiers pas](./getting-started) : installation et premier lancement
- [Diagnostic](./diagnostics) : `status` et `doctor`
- [Référence de configuration](../reference/configuration) : toutes les clés de `yerd.toml`
- [Référence CLI](../reference/cli/) : l'ensemble des commandes `yerd`
- [Fonctionnement interne de yerdd](/developer/binaries/yerdd) : câblage du démarrage, canal d'arrêt, ordre des verrous
- [Protocole IPC](/developer/ipc-protocol) : comment les clients communiquent avec le démon
- Source : [`bin/yerdd` sur GitHub](https://github.com/forjedio/yerd/tree/main/bin/yerdd)
