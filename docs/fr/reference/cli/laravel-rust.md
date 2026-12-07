# Laravel Rust {#laravel-rust}

`yerd laravel-rust` crée des sites [Laravel Rust](../../guide/laravel-rust) et
contrôle la façon dont Yerd les sert : si Yerd exécute le serveur de
développement de l'application pour vous, et quels sont le port et la
configuration du site. Yerd l'exécute par défaut pour chaque site détecté :
`off` ne sert donc que si vous voulez exécuter l'application vous-même.

## Synopsis {#synopsis}

```sh
yerd laravel-rust new <NAME> [--path DIR] [--database sqlite|postgres|mysql] [--secure]
yerd laravel-rust on <SITE>
yerd laravel-rust off <SITE>
yerd laravel-rust status <SITE>
```

| Commande | Description |
| --- | --- |
| `yerd laravel-rust new <NAME>` | Crée une nouvelle application Laravel Rust avec le Laravel CLI officiel et la sert. Voir [Créer un site](#create-a-site). |
| `yerd laravel-rust on <SITE>` | Rétablit le processus `laravel-rust` du site, qui exécute `npm install` quand `node_modules` manque, puis `SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev` dans le dossier du site à la première requête. Met aussi en cohérence un `APP_URL=` actif dans le `.env` du site. |
| `yerd laravel-rust off <SITE>` | Supprime le processus `laravel-rust` (en l'arrêtant) et le maintient désactivé malgré les nouvelles analyses et les redémarrages. Vous exécutez ensuite l'application vous-même. |
| `yerd laravel-rust status <SITE>` | Affiche le port du site, si Yerd exécute l'application, la commande manuelle, et un avertissement quand `src/app.rs` ne contient pas d'appel à `trust_proxies`. |

`on` remplace un processus `laravel-rust` existant avec le port actuel : le
relancer répare donc une définition dont le port a été modifié à la main. `off`
sur un site sans ce processus réussit sans rien changer.

```sh
$ yerd laravel-rust status my-app
my-app: Laravel Rust app on 127.0.0.1:8100
Yerd does not run it. Start it in the site folder with:
  SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev
or let Yerd run it: yerd laravel-rust on my-app

warning: src/app.rs has no trust_proxies call, so the app will not trust Yerd's X-Forwarded-* headers (HTTPS and host). Add:
  middleware.trust_proxies(["127.0.0.1", "::1"]);
```

`--json` affiche la réponse du démon : `on` et `off` répondent `{"type":"ok"}`, et
`status` répond

```json
{
  "type": "laravel_rust_status",
  "status": {
    "site": "my-app",
    "port": 8100,
    "managed": false,
    "manual_command": "SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev",
    "trust_proxies_hint": "middleware.trust_proxies([\"127.0.0.1\", \"::1\"]);"
  }
}
```

`trust_proxies_hint` est omis quand `src/app.rs` appelle `trust_proxies` ou ne
peut pas être lu.

## Créer un site {#create-a-site}

`yerd laravel-rust new <NAME>` exécute `laravel new <NAME> --rust` dans le dossier
cible, relie l'application à la base de données choisie, exécute
`laravel migrate` et enregistre le site. La commande affiche le journal de la
tâche au fur et à mesure. `<NAME>` est le nom de l'application et du site : une
lettre, puis des lettres, des chiffres ou `-` ; il est mis en minuscules, donc
`Blog` crée `blog`. Les étapes de compilation et de migration disposent chacune
d'une heure au plus.

| Option | Par défaut | Description |
| --- | --- | --- |
| `--path <DIR>` | le répertoire courant | Le dossier où créer le projet. Un dossier parqué le sert automatiquement ; tout autre dossier le lie. |
| `--database <DB>` | `sqlite` | `sqlite`, `postgres` ou `mysql`. `postgres` et `mysql` installent et démarrent le service de Yerd si nécessaire et créent une base de données nommée d'après le site. |
| `--secure` | désactivé | Sert le nouveau site en HTTPS. |

```sh
$ yerd laravel-rust new storefront --path ~/Sites --database postgres
Creating storefront in /Users/me/Sites
$ laravel new storefront --rust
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
site et définit `APP_URL`, garde le dossier et la base de données, et la commande
se termine avec `0`. Un second Ctrl-C arrête l'attente (sortie `130`) ; dans les
deux cas, la création continue en arrière-plan.

## Erreurs {#errors}

| Situation | Erreur |
| --- | --- |
| Le site n'existe pas ou n'est pas un site Laravel Rust | `not_found` - « `<site>` is not a Laravel Rust site ». |
| `on` alors qu'un autre processus du site attend déjà sur son port | `invalid_path` - « le processus `<name>` attend déjà sur le port `<port>` ; supprimez-le ou renommez-le en laravel-rust ». |
| Un nom de site invalide | Erreur d'utilisation (code de sortie `2`), avant de contacter le démon. |
| `new` avec un nom qui ne commence pas par une lettre, ou qui utilise d'autres caractères que des lettres, des chiffres et `-` | Erreur d'utilisation (code de sortie `2`), avant de contacter le démon : « Laravel Rust app names must start with a letter ... ». |
| `new` avec Rust absent ou antérieur à 1.99 | « Laravel Rust nécessite Rust 1.99 ou plus récent (trouvé `<version>`) : mettez-le à jour avec Mettre à jour sur la ligne rustup dans Outils, ou exécutez `yerd install tool rustup` ; si votre toolchain par défaut est épinglée, exécutez ensuite `rustup default stable` » (ou comment installer rustup). |
| `new` quand `rustc` est présent mais ne s'exécute pas (rustup sans toolchain par défaut, ou une toolchain épinglée non installée) | « rustc ne s'est pas exécuté (`<rustc's message>`) : configurez la toolchain stable avec la ligne rustup dans Outils ou `yerd install tool rustup`, ou installez la toolchain qu'il indique ». |
| `new` avec `postgres`/`mysql` quand une base de données portant le nom du site existe déjà | L'erreur de la base de données ; rien n'est créé. |
| `new` avec un nom déjà utilisé par un site, ou un dossier cible non vide | « un site nommé ... existe déjà » ou « ... existe déjà et n'est pas vide ». |

## Voir aussi {#see-also}

- [Guide Laravel Rust](../../guide/laravel-rust) - détection, port, recompilations et `APP_URL`.
- [Processus](./processes) - `yerd processes logs <SITE> laravel-rust` pour la sortie de compilation.
- [Référence de la configuration](../configuration#laravel-rust) - la table `[laravel_rust]`.
