# Référence de la CLI {#cli-reference}

La commande `yerd` est un client léger qui dialogue avec le démon `yerdd` via un socket IPC local. Presque chaque sous-commande correspond à exactement une requête au démon : `yerd` valide vos arguments localement, envoie la requête et affiche la réponse du démon soit sous forme de bloc lisible, soit en JSON exploitable par une machine.

Cette référence documente chaque commande, sous-commande, argument positionnel et option exactement comme la CLI les définit. Si une option n'est pas listée ici, elle n'existe pas.

::: tip Astuce
`yerd --help` et `yerd <command> --help` affichent toujours l'usage de référence, adapté à la version installée. Cette référence reprend cette surface et explique ce que fait chaque commande en coulisses.
:::

## Synopsis {#synopsis}

```sh
yerd [--json] <COMMAND> [ARGS...]
```

### Options globales {#global-flags}

| Option | Description |
| --- | --- |
| `--json` | Produit du JSON exploitable par une machine au lieu de texte lisible. Disponible sur toutes les commandes sauf [`coverage`](./coverage) et [`exec`](./exec), qui transmettent tout ce qui les suit (y compris `--json`) à l'outil qu'elles exécutent. |
| `--help`, `-h` | Affiche l'aide de la commande. |
| `--version`, `-V` | Affiche la version de `yerd`. |

`--json` est une option globale, vous pouvez donc la placer avant ou après la sous-commande : `yerd --json status` et `yerd status --json` sont équivalents. En mode JSON, la réponse complète du démon est affichée en JSON indenté ; le code de sortie du processus reflète toujours la réussite ou l'échec (voir [Codes de sortie](#exit-codes)).

Les exceptions sont les deux commandes de transmission. Tout ce qui suit [`coverage`](./coverage), `--json` compris, va à PHP, et tout ce qui suit l'outil de [`exec`](./exec) va à cet outil : `yerd exec composer show --json` produit donc le JSON de Composer et non une réponse du démon. `yerd which --json` n'est *pas* une exception : `which` n'exécute rien, donc `--json` y appartient à `yerd`.

::: info Info
`yerd` est l'interface en ligne de commande. Le démon (`yerdd`) fait le vrai travail : il exécute le proxy, le répondeur DNS, les pools PHP-FPM et l'autorité de certification. Voir [Le démon](../../guide/daemon) pour son fonctionnement, et le [protocole IPC](/developer/ipc-protocol) pour le format des requêtes et réponses.
:::

## Commandes {#commands}

| Groupe | Commandes |
| --- | --- |
| [Sites](./sites) | `sites`, `park`, `unpark`, `link`, `unlink`, `root`, `edit`, `term` |
| [Init](./init) | `init` (applique, crée ou exporte le `.yerd.toml` d'un projet) |
| [Domaines](./domains) | `domain list`, `domain add`, `domain remove`, `domain primary`, `domain reset` |
| [Proxys](./proxies) | `proxy add`, `proxy edit`, `proxy remove`, `proxy list` |
| [Règles de routage](./routes) | `route add`, `route remove`, `route list` |
| [En-têtes de réponse](./headers) | `header set`, `header remove`, `header list` |
| [Processus](./processes) | `processes list`, `add`, `edit`, `remove`, `start`, `stop`, `restart`, `logs`, `settings`, `defaults` |
| [Worktrees](./worktree) | `worktree add`, `worktree list`, `worktree remove`, `worktree wait`, `worktree setup`, `worktree db isolate`, `worktree db share`, `worktree location` |
| [Laravel Rust](./laravel-rust) | `laravel-rust new`, `laravel-rust on`, `laravel-rust off`, `laravel-rust status` |
| [Laravel Go](./laravel-go) | `laravel-go new`, `laravel-go on`, `laravel-go off`, `laravel-go status` |
| [HTTPS](./https) | `secure`, `unsecure` |
| [PHP](./php) | `use`, `install php`, `uninstall php`, `update php`, `restart php`, `list php`, `list parked`, `set php`, `unset php`, `php ext add`/`remove`/`list`, `php ini set`/`unset`/`list`, `php pool set`/`unset`/`list`, [`coverage`](./coverage) |
| [Xdebug](./xdebug) | `xdebug on`, `xdebug off`, `xdebug status`, plus les shims `phpdebug` / `php<version>debug` |
| [Exec et Which](./exec) | `exec php`, `exec composer`, `which php` |
| [Tinker](./tinker) | `tinker -e` |
| [Outils](./tooling) | `tools`, `install tool`, `uninstall tool`, `adminer open`, `adminer domain`, `path install`, `path uninstall`, `path print` |
| [Services](./services) | `services`, `service available`, `service install`, `service change-version`, `service uninstall`, `service start`, `service stop`, `service restart`, `service set-port`, `service set`, `service unset`, `service overrides`, `service logs`, `service add`, `service remove`, `service set-autostart`, `service set-site` |
| [Bases de données](./db) | `db list`, `db create`, `db drop`, `db backup`, `db restore` |
| [Stockage S3](./s3) | `s3 buckets`, `s3 create-bucket`, `s3 drop-bucket`, `s3 bucket-stats`, `s3 creds` |
| [E-mails](./mail) | `mail list`, `mail show`, `mail clear` |
| [Partage sur le LAN](./lan) | `lan enable`, `lan disable`, `lan status`, `lan open`, `lan close`, `remote-setup` |
| [Réseau](./network) | `network proxy status`, `network proxy set`, `network proxy system`, `network proxy off`, `network proxy test` |
| [Langue](./language) | `language` (affiche ou définit la langue de l'interface) |
| [Tunnel](./tunnel) | `tunnel share`, `tunnel stop`, `tunnel status`, `tunnel login`, `tunnel create`, `tunnel delete`, `tunnel list`, `tunnel route`, `tunnel set-host`, `tunnel password`, `tunnel publish`, `tunnel unpublish` |
| [Diagnostics](./diagnostics) | `ping`, `status`, `doctor`, `doctor fix` |
| [Élévation](./elevation) | `elevate`, `unelevate`, `tld set`, `tld reset` |
| [Contrôle du démon](./daemon) | `restart daemon`, `daemon install`, `daemon start`, `daemon stop` |
| [Mise à jour automatique](./update) | `update` (vérifie/applique une mise à jour de Yerd) |
| [Désinstallation](./uninstall) | `uninstall` (désinstallation complète), `uninstall php`, `uninstall tool` |

## Codes de sortie {#exit-codes}

`yerd` renvoie un code de sortie significatif, ce qui permet de l'utiliser proprement dans des scripts et en CI :

| Code | Signification |
| --- | --- |
| `0` | Réussite. |
| `1` | Le démon a renvoyé une réponse d'erreur, ou une exécution de `doctor` a produit un constat de gravité `Fail`. |
| `2` | Erreur d'utilisation côté client (nom de site incorrect, domaine invalide, version de PHP invalide, réglage PHP inconnu ou invalide). |
| `69` | Le démon était injoignable (pour les commandes autres que `doctor`). |
| `74` | Autre échec de transport ou d'E/S. |

`yerd worktree wait` en ajoute trois : `3` quand le dossier n'est pas un worktree géré par Yerd, `4` quand sa configuration a échoué ou n'a pas été lancée, et `5` quand le délai est écoulé ; voir [`worktree wait`](./worktree#wait).

Pour `elevate`/`unelevate`, d'autres codes peuvent apparaître : `77` si la commande n'est pas lancée en root, `69` si les informations du démon ne peuvent pas être récupérées, `74` si les binaires voisins (helper/démon) sont introuvables, et `1` si une étape privilégiée a échoué. `yerd tld` utilise les mêmes codes, plus `2` pour un TLD invalide et `74` quand le résultat du changement doit être vérifié ; voir [Changer de TLD](./elevation#changing-the-tld).

```sh
# Use the exit code in a script
if yerd doctor; then
  echo "yerd is healthy"
else
  echo "yerd reported problems (exit $?)"
fi
```

## Sortie JSON {#json-output}

Passez `--json` pour obtenir la réponse brute du démon en JSON indenté, idéal pour les scripts ou pour l'[application de bureau](../../guide/desktop-app) et d'autres outils :

```sh
yerd --json status
yerd --json list php --available
yerd --json sites
```

En mode JSON, le code de sortie est exactement le même qu'en mode texte, y compris le comportement de doctor vis-à-vis de `Fail` : vous pouvez donc vous fier au code et analyser le contenu indépendamment.

## Voir aussi {#see-also}

- [Sites](../../guide/sites) : parquer ou lier
- [Versions de PHP](../../guide/php-versions) : installer, changer et ajuster PHP
- [Services et bases de données](../../guide/services) : MySQL · MariaDB · Postgres · Redis natifs
- [HTTPS et certificats](../../guide/https) : sécuriser les sites
- [Partager des sites](../../guide/sharing) : publier un site sur une URL publique via Cloudflare Tunnel
- [Élévation et privilèges](../../guide/elevation) : ce que fait `sudo yerd elevate`
- [Référence de la configuration](../configuration) : clés et emplacements du fichier de configuration
- [Protocole IPC](/developer/ipc-protocol) : la surface de requêtes et réponses à laquelle correspond chaque commande
- Source : [`forjedio/yerd`](https://github.com/forjedio/yerd)
