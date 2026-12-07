# Règles de routage {#routing-rules}

Une **règle de routage** indique que les URI sous un préfixe de chemin qui ne
correspondent à aucun fichier réel sont traitées par une cible *à l'intérieur du
site*. C'est l'équivalent, pour les fichiers locaux, d'une
[règle de chemin de proxy](./proxies), qui transmet à un service séparé en cours
d'exécution.

Deux formes, un seul mécanisme :

- Un **contrôleur frontal imbriqué** : `/api` → `api/index.php`, pour un ancien
  portail PHP auquel s'est greffée une API (une application Yii, CodeIgniter ou
  Slim montée dans un sous-répertoire). Des requêtes comme `POST /api/user/login`
  atteignent l'application imbriquée avec leur URI d'origine intacte, pour que
  son propre routeur puisse les traiter.
- Une **SPA JavaScript** : `/` → `index.html`, pour que les liens profonds de
  l'API History comme `/dashboard/settings` servent la coquille de l'application
  au lieu d'une 404.

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd route add <SITE> <PREFIX> <TARGET>` | Ajoute une règle : les URI sous `<PREFIX>` sans fichier réel sont traitées par `<TARGET>`. | `yerd route add portal /api api/index.php` |
| `yerd route remove <SITE> <PREFIX>` | Supprime une règle par son préfixe de chemin. | `yerd route remove portal /api` |
| `yerd route list [SITE]` | Liste les règles de routage, éventuellement pour un seul site. | `yerd route list portal` |

```sh
# A legacy portal with a Yii API mounted at /api
yerd route add portal /api api/index.php
curl -X POST http://portal.test/api/user/login   # → api/index.php

# A Vite/Vue/React build: deep links serve the app shell
yerd route add dashboard / index.html
curl http://dashboard.test/settings/profile      # → index.html

yerd route list
yerd route remove portal /api
```

## Application d'une règle {#how-a-rule-is-applied}

Exactement comme `try_files $uri $uri/ <target>` de nginx :

1. Un **fichier réel** gagne. `portal.test/api/openapi.json` sert ce fichier s'il
   existe sur le disque, avec ou sans règle.
2. Un **répertoire réel** obtient toujours sa redirection avec barre oblique
   finale et son propre `index.php` ou `index.html`.
3. Ce n'est qu'ensuite que la règle s'applique, et la cible traite la requête.

La `<TARGET>` est un chemin relatif à la racine web du site, jamais un chemin
absolu et ne contenant jamais `..`. Elle est vérifiée sur le système de fichiers
réel à chaque requête, si bien qu'un lien symbolique qui pointe hors de la racine
de document du site est refusé plutôt que servi ou exécuté.

La correspondance de préfixe respecte les limites de chemin et le préfixe le plus
long gagne : `/api` correspond à `/api` et `/api/user` mais pas à `/apix`, et un
site qui a à la fois `/` et `/api` envoie `/api/user` à la règle `/api`. Un
préfixe `/` attrape tout.

Une cible `.php` s'exécute via PHP-FPM comme contrôleur frontal et accepte
**toutes** les méthodes HTTP : c'est ce qui fait fonctionner
`POST /api/user/login`. Toute autre cible est servie comme fichier statique et ne
répond qu'à `GET` et `HEAD` ; tout le reste reçoit `405 Method Not Allowed`.

::: warning Une ressource manquante sous une règle `/` renvoie 200, pas 404
Avec une règle fourre-tout `/` → `index.html`, une requête pour un
`/assets/app.js` réellement absent sert `index.html` avec un `200`, si bien que le
navigateur signale une erreur de syntaxe JavaScript plutôt qu'une 404 propre.
C'est voulu, et c'est ce que font `try_files` et le serveur de prévisualisation de
Vite : la règle ne peut pas distinguer « une route que la SPA gère » d'« une
ressource qui aurait dû être compilée » sans deviner d'après l'extension du
fichier. Si un script ne s'analyse pas, vérifiez que la ressource a bien été
compilée.
:::

## Routage SPA automatique {#automatic-spa-routing}

Un site dont la racine web contient un `index.html` et **aucun** `index.php`
bénéficie automatiquement du routage de l'API History, sans aucune règle
configurée. Liez une application Vue/React/Svelte compilée et ses liens profonds
fonctionnent immédiatement.

Ajouter un `index.php` désactive ce comportement, pour qu'une application PHP ne
soit jamais masquée par un `index.html` égaré.

## Comparaison avec les autres commandes de routage {#compared-with-the-other-routing-commands}

| | Ce que fait la commande |
| --- | --- |
| `yerd route` | URI sans correspondance sous un préfixe → **un fichier à l'intérieur du site**. |
| [`yerd proxy`](./proxies) | Un hôte entier ou un préfixe de chemin → **un service séparé en cours d'exécution**, via HTTP. |
| `yerd front-controller <site> on\|off` | Si les requêtes peuvent exécuter directement un `.php` nommé, ou doivent passer par l'unique `index.php` du site. |

Les règles de routage fonctionnent dans les deux modes du contrôleur frontal.
Quand un site a à la fois une règle de chemin de proxy et une règle de routage sur
le même préfixe, la règle de proxy gagne : elle intercepte la requête avant même
que la résolution PHP ne s'exécute.

## Où les règles sont stockées {#where-rules-are-stored}

Dans la table `[route_rules]` de `yerd.toml` (schéma v21+), indexée par nom de
site pour les sites liés et par racine de document pour les sites parqués, la
même répartition que [`[proxy_rules]`](./proxies) et `[domains]`. Les règles
survivent à la liaison ou à la suppression d'un site, et sont supprimées quand sa
racine parquée est déparquée. Les modifications s'appliquent immédiatement ;
aucun redémarrage n'est nécessaire.
