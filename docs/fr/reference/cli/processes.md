# Processus {#processes}

`yerd processes` gère les **processus à la demande** d'un site : des commandes
comme `npm run dev` ou `php artisan horizon` que Yerd démarre à la première
requête vers le site, en retenant la requête jusqu'à ce qu'ils soient prêts, et
qu'il arrête une fois le site inactif. Le [guide des processus des sites](../../guide/site-processes)
explique leur comportement ; cette page liste chaque commande et chaque option.

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd processes list [SITE]` | Liste les processus de chaque site avec leur état, ou ceux d'un seul site. | `yerd processes list acme-shop` |
| `yerd processes add <SITE> <NAME> <COMMAND>` | Ajoute un processus à un site. | `yerd processes add acme-shop vite "npm run dev" --ready file:public/hot` |
| `yerd processes edit <SITE> <NAME>` | Modifie un processus. Seules les options fournies changent. | `yerd processes edit acme-shop vite --ready tcp:5173` |
| `yerd processes remove <SITE> <NAME>` | Supprime un processus, en l'arrêtant d'abord. | `yerd processes remove acme-shop vite` |
| `yerd processes start <SITE> [NAME]` | Démarre les processus d'un site et attend qu'ils soient prêts (jusqu'à deux minutes). | `yerd processes start acme-shop` |
| `yerd processes stop <SITE> [NAME]` | Arrête les processus d'un site. | `yerd processes stop acme-shop` |
| `yerd processes restart <SITE> <NAME>` | Redémarre un seul processus en cours d'exécution. | `yerd processes restart acme-shop horizon` |
| `yerd processes logs <SITE> <NAME>` | Affiche la fin du journal d'un processus. | `yerd processes logs acme-shop vite -n 50` |
| `yerd processes settings <SITE>` | Affiche ou modifie le délai d'inactivité et le réglage de réveil d'un site. | `yerd processes settings acme-shop --idle-timeout 60` |
| `yerd processes defaults` | Affiche ou modifie les valeurs globales par défaut. | `yerd processes defaults --idle-minutes 30` |

Chaque commande accepte `--json` pour une sortie exploitable par une machine.

```sh
$ yerd processes list
acme-shop: ready, idle timeout 15 min (default), tunnel/LAN wake on (default)
  NAME     KIND    MODE        STATE    PID    COMMAND
  vite     daemon  on_request  running  48213  npm run dev
    ready: file:public/hot
  horizon  daemon  on_request  running  48231  php artisan horizon
```

## add et edit {#add-and-edit}

`add` prend le site, un nom de processus et la commande. Le nom est composé de
lettres minuscules, de chiffres, de `-` et de `_` (en commençant par une lettre
ou un chiffre), fait au plus 32 caractères et est unique dans le site. Mettez la
commande entre guillemets : elle s'exécute via votre shell de connexion, sous
votre utilisateur, avec les shims PHP, Node et Composer de Yerd en tête du
`PATH`.

`edit` prend le site et le nom actuel, et ne modifie que les options que vous
passez.

| Option | `add` | `edit` | Signification |
| --- | --- | --- | --- |
| `--kind <run\|daemon>` | oui | oui | `daemon` (par défaut) continue de tourner tant que le site est actif ; `run` doit se terminer avec 0 avant que le site ne serve. |
| `--mode <on-request\|always\|manual>` | oui | oui | `on-request` (par défaut) démarre à la première requête et s'arrête en cas d'inactivité ; `always` démarre avec Yerd ; `manual` ne démarre qu'avec `yerd processes start`. |
| `--cwd <DIR>` | oui | oui | Répertoire de travail, relatif au dossier racine du site. |
| `--no-cwd` | | oui | S'exécute de nouveau depuis le dossier racine du site. |
| `--ready <CHECK>` | oui | oui | Comment un démon prouve qu'il est prêt : `tcp:<port>`, `file:<path>`, `delay:<secs>`, ou `default` (toujours en cours d'exécution après le `alive_secs` global). |
| `--stop-signal <SIGNAL>` | oui | oui | Le signal d'arrêt propre : `term` (par défaut), `int` ou `quit`. Casse indifférente, préfixe `SIG` facultatif. |
| `--stop-grace <SECS\|default>` | oui | oui | Secondes entre le signal d'arrêt et un arrêt forcé, ou `default` pour le `stop_grace_secs` global. |
| `--name <NEW_NAME>` | | oui | Renomme le processus. |
| `--command <COMMAND>` | | oui | Remplace la ligne de commande. |

```sh
yerd processes add acme-shop migrate "php artisan migrate --force" --kind run
yerd processes add acme-shop horizon "php artisan horizon" --stop-grace 70
yerd processes add acme-shop vite "npm run dev" --cwd frontend --ready tcp:5173 --stop-signal int
yerd processes edit acme-shop vite --no-cwd --ready file:public/hot
```

Horizon et `queue:work` terminent leur job en cours quand ils reçoivent
`SIGTERM`, ce qui peut prendre jusqu'au `timeout` de la file (60 secondes par
défaut). Donnez-leur un `--stop-grace` plus long pour qu'un arrêt ne tue jamais
un job en plein milieu.

Ajouter, modifier ou supprimer un processus s'applique immédiatement. Si les
processus à la demande du site tournaient, tout l'ensemble s'arrête et redémarre
à la requête suivante. Un processus `always` modifié redémarre, et un processus
`manual` modifié s'arrête jusqu'à ce que vous le relanciez.

## start, stop et restart {#start-stop-and-restart}

- `start <SITE>` réveille le site comme le ferait sa première requête, et démarre
  aussi ses processus `always` et `manual`. `start <SITE> <NAME>` démarre un
  seul processus ; nommer un processus `on_request` démarre tout l'ensemble à la
  demande du site, car ils se réveillent ensemble. Les deux attendent que les
  processus soient prêts, jusqu'à deux minutes, et échouent avec l'erreur du
  processus si l'un d'eux échoue.
- `stop <SITE>` arrête tous les processus du site. Nommer un processus
  `on_request` arrête tout l'ensemble à la demande ; nommer un processus `always`
  ou `manual` n'arrête que celui-ci.
- `restart <SITE> <NAME>` redémarre un processus en cours d'exécution et laisse
  le reste du site tourner, par exemple Horizon après une modification du code.
  Un processus arrêté est démarré à la place. Un processus `run` ne peut pas être
  redémarré, car il s'exécute une fois par réveil. La commande attend que le
  nouveau processus soit prêt.

## logs {#logs}

```sh
yerd processes logs acme-shop vite        # last 100 lines
yerd processes logs acme-shop vite -n 500
```

`-n, --lines <LINES>` définit le nombre de dernières lignes à afficher (100 par
défaut). Les journaux se trouvent dans le répertoire d'état de Yerd sous
`site-processes/<site>/<name>.log`, et font l'objet d'une rotation vers
`<name>.log.1` au `log_max_mb` global.

## settings {#settings}

Sans option, `settings` affiche les processus du site et ses deux réglages.
Chaque option prend une valeur ou `default`, qui efface la valeur propre au site
pour que la valeur globale par défaut s'applique.

| Option | Signification |
| --- | --- |
| `--idle-timeout <MINUTES\|default>` | Minutes sans requête avant l'arrêt des processus `on_request`. Alias `--idle-minutes`. |
| `--wake-on-shared <on\|off\|default>` | Si les requêtes de partage et du LAN peuvent démarrer des processus arrêtés. Alias `--wake-on-share`. |

```sh
yerd processes settings acme-shop --idle-timeout 60 --wake-on-shared off
yerd processes settings acme-shop --idle-timeout default
```

## defaults {#defaults}

Sans option, `defaults` affiche les valeurs globales par défaut et indique pour
chacune s'il s'agit de la valeur intégrée. Chaque option prend un nombre (ou
`true`/`false`) ou `default` pour rétablir la valeur intégrée.

```sh
$ yerd processes defaults
Site process defaults:
  idle_minutes           15  (built-in)
  hold_secs              30  (built-in)
  failure_cooldown_secs  10  (built-in)
  run_timeout_secs       600  (built-in)
  alive_secs             3  (built-in)
  stop_grace_secs        10  (built-in)
  wake_on_shared         true  (built-in)
  log_max_mb             10  (built-in)
```

| Option | Intégrée | Signification |
| --- | --- | --- |
| `--idle-minutes <N\|default>` | 15 | Minutes d'inactivité avant l'arrêt des processus `on_request`. |
| `--hold-secs <N\|default>` | 30 | Secondes pendant lesquelles une requête hors navigateur est retenue pendant le démarrage des processus. |
| `--failure-cooldown-secs <N\|default>` | 10 | Secondes pendant lesquelles un démarrage en échec affiche son erreur avant que les requêtes ne le retentent. |
| `--run-timeout-secs <N\|default>` | 600 | Secondes que peut prendre un processus `run`. |
| `--alive-secs <N\|default>` | 3 | Secondes pendant lesquelles un démon sans contrôle de disponibilité doit rester en vie pour être considéré comme prêt. |
| `--stop-grace-secs <N\|default>` | 10 | Secondes entre le signal d'arrêt et un arrêt forcé. |
| `--log-max-mb <N\|default>` | 10 | Taille en Mio que peut atteindre le journal d'un processus avant sa rotation. |
| `--wake-on-shared <true\|false\|default>` | true | Si les requêtes de partage et du LAN peuvent démarrer des processus. |
| `--reset [<FIELD>]` | | Rétablit les valeurs intégrées : tous les champs sans valeur, ou un seul champ (`--reset idle-minutes`). Répétable. |

Le délai d'inactivité et le réglage de réveil propres à un site (voir
[settings](#settings)) remplacent la valeur par défaut correspondante. Les
modifications s'appliquent au prochain démarrage ou arrêt.

## Voir aussi {#see-also}

- [Guide des processus des sites](../../guide/site-processes)
- [`[[processes]]` du fichier de projet](../project-file#processes) pour commiter
  des processus avec un projet
- [`[site_processes]` du fichier de configuration](../configuration#site-processes)
  pour leur mode de stockage
