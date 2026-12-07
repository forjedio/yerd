# Laravel Go {#laravel-go}

`yerd laravel-go` crée des sites [Laravel Go](../../guide/laravel-go) et contrôle
la façon dont Yerd les sert : si Yerd exécute le serveur de développement de
l'application pour vous, et quels sont le port, la configuration et le Go du
site. Yerd l'exécute par défaut pour chaque site détecté : `off` ne sert donc que
si vous voulez exécuter l'application vous-même.

## Synopsis {#synopsis}

```sh
yerd laravel-go new <NAME> [--path DIR] [--database sqlite|postgres|mysql] [--secure]
yerd laravel-go on <SITE>
yerd laravel-go off <SITE>
yerd laravel-go status <SITE>
```

| Commande | Description |
| --- | --- |
| `yerd laravel-go new <NAME>` | Crée une nouvelle application Laravel Go avec le Laravel CLI officiel et la sert. Voir [Créer un site](#create-a-site). |
| `yerd laravel-go on <SITE>` | Rétablit le processus `laravel-go` du site, qui exécute `npm install` quand `node_modules` manque, puis `SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev` dans le dossier du site à la première requête. Met aussi en cohérence un `APP_URL=` actif dans le `.env` du site. |
| `yerd laravel-go off <SITE>` | Supprime le processus `laravel-go` (en l'arrêtant) et le maintient désactivé malgré les nouvelles analyses et les redémarrages. Vous exécutez ensuite l'application vous-même. |
| `yerd laravel-go status <SITE>` | Affiche le port du site, si Yerd exécute l'application, la commande manuelle, une ligne quand Go est absent, trop ancien ou impossible à vérifier, et un avertissement quand `bootstrap/app.go` ne contient pas de ligne `m.Proxies`. |

`on` remplace un processus `laravel-go` existant avec le port actuel. `off` sur un
site sans ce processus réussit sans rien changer.

```sh
$ yerd laravel-go status shop
shop: Laravel Go app on 127.0.0.1:8101
Go needs attention: Go 1.26.1 installed at /usr/local/go/bin/go, needs 1.27 or newer. Run `yerd install tool go`, or click Install Go on the Go card in Yerd's Tooling; Yerd's Go goes ahead of it on the PATH.

Yerd runs `npm run dev` on the first request (process laravel-go), after a one-time `npm install` when node_modules is missing. Run it yourself instead: yerd laravel-go off shop

warning: bootstrap/app.go doesn't set m.Proxies, so the app ignores Yerd's X-Forwarded-* headers and builds http:// URLs on HTTPS. Add inside the Middleware func:
  m.Proxies = []string{"127.0.0.1", "::1"}
```

`status` exécute la même vérification de Go que celle que Yerd effectue avant de
démarrer le processus ; voir [Go 1.27](../../guide/laravel-go#go-1-27) pour
chaque message.

`--json` affiche la réponse du démon : `on` et `off` répondent `{"type":"ok"}`, et
`status` répond

```json
{
  "type": "laravel_go_status",
  "status": {
    "site": "shop",
    "port": 8101,
    "managed": true,
    "manual_command": "SERVER_HOST=127.0.0.1 SERVER_PORT=8101 npm run dev",
    "trust_proxies_hint": "m.Proxies = []string{\"127.0.0.1\", \"::1\"}",
    "go_problem": "Go 1.26.1 installed at /usr/local/go/bin/go, needs 1.27 or newer. ..."
  }
}
```

`trust_proxies_hint` est omis quand `bootstrap/app.go` définit `m.Proxies` ou ne
peut pas être lu, et `go_problem` quand Go est en ordre.

## Créer un site {#create-a-site}

`yerd laravel-go new <NAME>` exécute `laravel new <NAME> --go` dans le dossier
cible, relie l'application à la base de données choisie, exécute
`laravel migrate` et enregistre le site. La commande affiche le journal de la
tâche au fur et à mesure. `<NAME>` est le nom de l'application et du site : une
lettre, puis des lettres, des chiffres ou `-` ; il est mis en minuscules, donc
`Shop` crée `shop`. Elle nécessite Go 1.27 ou plus récent et, une fois celui-ci
installé, le Laravel CLI 0.5.0 ou plus récent ; la dernière version du Laravel
CLI est téléchargée à la première utilisation.

| Option | Par défaut | Description |
| --- | --- | --- |
| `--path <DIR>` | le répertoire courant | Le dossier où créer le projet. Un dossier parqué le sert automatiquement ; tout autre dossier le lie. |
| `--database <DB>` | `sqlite` | `sqlite`, `postgres` ou `mysql`. `postgres` et `mysql` installent et démarrent le service de Yerd si nécessaire et créent une base de données nommée d'après le site. `sqlite` et `mysql` changent le pilote dans `bootstrap/app.go` et exécutent `go mod tidy`. |
| `--secure` | désactivé | Sert le nouveau site en HTTPS. |

```sh
$ yerd laravel-go new storefront --path ~/Sites --database mysql
Creating storefront in /Users/me/Sites
$ laravel new storefront --go
...
$ go mod tidy
...
$ laravel migrate --no-interaction
...
serving http://storefront.test
```

`--json` affiche un objet, `{"state", "log", "error"}`, à la fin de la tâche, et
la même forme quand le nom est invalide ou que le dossier ne peut pas être
résolu. La commande se termine avec `0` quand le site est créé, `1` quand la
tâche échoue ou est annulée, et `2` quand le nom est invalide ou que le dossier
ne peut pas être résolu.

Ctrl-C demande à Yerd d'annuler la création et continue de la suivre. Annulée
avant la fin de `laravel migrate`, la création s'arrête, et le nouveau dossier
ainsi que toute base de données créée sont supprimés (sortie `1`). Une fois la
migration terminée, l'annulation arrive trop tard : Yerd enregistre quand même le
site et définit `APP_URL`, et la commande se termine avec `0`. Un second Ctrl-C
arrête l'attente (sortie `130`) ; dans les deux cas, la création continue en
arrière-plan.

## Erreurs {#errors}

| Situation | Erreur |
| --- | --- |
| Le site n'existe pas ou n'est pas un site Laravel Go | `not_found` - « `<site>` is not a Laravel Go site ». |
| `on` alors qu'un autre processus du site attend déjà sur son port | `invalid_path` - « le processus `<name>` attend déjà sur le port `<port>` ; supprimez-le ou renommez-le en laravel-go ». |
| Un nom de site invalide | Erreur d'utilisation (code de sortie `2`), avant de contacter le démon. |
| `new` avec un nom qui ne commence pas par une lettre, ou qui utilise d'autres caractères que des lettres, des chiffres et `-` | Erreur d'utilisation (code de sortie `2`), avant de contacter le démon : « Laravel Go app names must start with a letter ... ». |
| `new` avec Go absent | « Go n'est pas installé. Laravel Go nécessite Go 1.27 ou une version plus récente : cliquez sur Installer Go dans Nouveau site ou dans la carte Go de l'onglet Outils, ou exécutez `yerd install tool go`. » |
| `new` avec Go antérieur à 1.27 | « Go `<version>` est installé, mais 1.27 ou une version plus récente est requis : ... », qui cite Mettre à jour Go (le Go de Yerd) ou Installer Go (votre propre Go) et `yerd install tool go`. Une version de Go inconnue ou un `PATH` de connexion illisible est refusé de la même façon. |
| `new` avec un Laravel CLI antérieur à 0.5.0 | « Laravel CLI `<version>` est installé, mais Laravel Go nécessite 0.5.0 ou une version plus récente : cliquez sur Mettre à jour Laravel CLI dans Nouveau site, ou exécutez `yerd install tool laravel-cli` (ou utilisez Mettre à jour sur la ligne Laravel CLI de l'onglet Outils de Yerd dès qu'une mise à jour y apparaît). » |
| `new` avec `postgres`/`mysql` quand une base de données portant le nom du site existe déjà | L'erreur de la base de données ; rien n'est créé. |
| `new` avec un nom déjà utilisé par un site, ou un dossier cible non vide | « un site nommé ... existe déjà » ou « ... existe déjà et n'est pas vide ». |

## Voir aussi {#see-also}

- [Guide Laravel Go](../../guide/laravel-go) - détection, port, Go 1.27 et `APP_URL`.
- [Processus](./processes) - `yerd processes logs <SITE> laravel-go` pour la sortie de compilation.
- [Outils](./tooling) - `yerd install tool go` et `yerd install tool laravel-cli`.
- [Référence de la configuration](../configuration#laravel-go) - la table `[laravel_go]`.
