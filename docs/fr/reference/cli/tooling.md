# Outils {#tooling}

Yerd installe des outils de développement, **Composer**, **Node.js** (`node`/`npm`/`npx`),
**Bun** (`bun`/`bunx`), **pnpm** (`pnpm`/`pnpx`), l'**installateur Laravel** (`laravel`), **WP-CLI**
(`wp`), **cloudflared** (le connecteur Cloudflare Tunnel utilisé pour le
[partage](../../guide/sharing)), les agents de tunnel **ngrok** (`ngrok`) et **zrok**
(`zrok2`), et **Go** (`go`/`gofmt`), sous forme de binaires autonomes
dans votre `PATH`, ainsi que la **Laravel CLI** officielle, que Nouveau site utilise pour
Laravel Rust et Go et qui reste hors de votre `PATH`, et le gestionnaire de bases
de données **Adminer**, que Yerd sert sur `adminer.test`. Chacun est identifié par un
`id` court : `composer`, `node`, `bun`, `pnpm`, `laravel`, `wp-cli`,
`cloudflared`, `ngrok`, `zrok`, `go`, `laravel-cli` ou `adminer`. Le
[guide des outils](../../guide/tooling) détaille le modèle ; cette page est la
référence des commandes.

::: info Versions gérées
Les versions de Node sont conservées côte à côte. Les autres outils installent leur dernière version.
Installer votre premier outil depuis la CLI ajoute automatiquement le répertoire bin de Yerd
à votre `PATH` ; vous pouvez aussi exécuter [`yerd path install`](#path-setup).
:::

## Lister {#listing}

| Commande | Description |
| --- | --- |
| `yerd tools` | Lister tous les outils : état d'installation, version installée et commandes fournies. |

```sh
yerd tools
```

```text
TOOL         STATUS                               COMMANDS            LOCATION
composer     2.10.1                               composer            -
node         external                             node,npm,npx        /opt/homebrew/bin/node
bun          not installed                        bun,bunx            -
pnpm         not installed                        pnpm,pnpx           -
cloudflared  2025.11.1                            cloudflared         -
ngrok        not installed                        ngrok               -
zrok         not installed                        zrok2               -
rustup       1.29.0 (cargo 1.96.0, rustc 1.96.0)  rustup,cargo,rustc  -
go           external 1.27.4                      go,gofmt            /usr/local/go/bin/go
laravel-cli  0.5.0                                -                   -
adminer      v6.3.2                               -                   -
```

`laravel-cli` et `adminer` ne fournissent aucune commande : `COMMANDS` affiche donc `-`.

`LOCATION` est renseigné pour les outils `external`, ceux déjà présents dans votre
`PATH` en dehors de Yerd (Homebrew, `nvm`/`fnm`, un Composer
global, …), et pour un `go` trouvé mais trop ancien. Voir le [guide des outils](../../guide/tooling#external-tools) pour
savoir ce que cela signifie et pourquoi ils n'ont pas d'action d'installation ni de mise à jour.

Un `go` présent dans votre `PATH` ne compte comme `external` qu'à partir de Go 1.27, et son
état affiche la version qu'il indique (`external 1.27.4`). Un plus ancien apparaît comme
`not installed (found 1.26.1, needs 1.27+)`, avec son emplacement ; exécutez
`yerd install tool go` pour installer la copie de Yerd, qui passe devant lui dans votre
`PATH`. Exécutez de nouveau la même commande pour mettre à jour le Go de Yerd vers la dernière version.

Ajoutez `--json` pour une sortie lisible par une machine.

## Installer et mettre à jour {#installing-updating}

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd install tool <ID>` | Installer la dernière version de l'outil, puis exposer ses commandes dans le `PATH` : un **téléchargement de publication vérifié** pour `node` / `bun` / `pnpm` / `composer` / `cloudflared` / `ngrok` / `zrok` / `go`, ou une **build Composer** (`create-project`) pour `laravel` / `wp-cli`. **Idempotente** : relancez-la pour passer à la dernière version actuelle. Pour `node`, la nouvelle version est installée à côté de l'ancienne et une version par défaut existante est conservée : sélectionnez-la avec `yerd node use <version>` pour basculer les shims `node`/`npm`/`npx`. | `yerd install tool node` |
| `yerd uninstall tool <ID>` | Supprimer les fichiers de l'outil et ses commandes du `PATH`. Pour `cloudflared`, c'est refusé tant qu'un tunnel est en cours d'exécution, et votre connexion Cloudflare et vos tunnels sont conservés. | `yerd uninstall tool bun` |

```sh
yerd install tool composer    # PHP dependency manager (needs a PHP version)
yerd install tool node        # latest Node LTS - node, npm, npx
yerd install tool bun         # bun + bunx
yerd install tool pnpm        # pnpm + pnpx
yerd install tool laravel     # the laravel new installer (needs Composer)
yerd install tool wp-cli      # the wp command for WordPress (needs Composer)
yerd install tool cloudflared # the Cloudflare Tunnel connector for sharing
yerd install tool ngrok       # the ngrok agent
yerd install tool zrok        # the zrok agent (zrok2)
yerd install tool go          # go + gofmt (run again to update)
yerd install tool adminer     # Adminer, served on adminer.test
yerd install tool node        # run again to add the newest LTS beside the old one
yerd node use 24              # then select it; the default isn't moved for you
yerd uninstall tool bun       # remove bun and prune its shims
```

`<ID>` est l'un de `composer`, `node`, `bun`, `pnpm`, `laravel`, `wp-cli`, `cloudflared`, `ngrok`, `zrok`, `rustup`, `go`, `laravel-cli` ou `adminer`. Un id
inconnu renvoie une erreur `not_found`.

`yerd install tool laravel-cli` télécharge la dernière version officielle de la Laravel CLI
(vérifiée par rapport à son `digest` GitHub et à `sha256.sum`) dans le dossier de données de Yerd,
sans rien ajouter à votre `PATH` ; `laravel` reste
l'installateur Laravel. Laravel Go nécessite la version 0.5.0 ou plus récente.

Pour un rustup déjà présent sur votre machine, `yerd install tool rustup` exécute `rustup update stable --no-self-update` pour mettre à jour la chaîne d'outils Rust stable, et `yerd uninstall tool rustup` est refusé (utilisez `rustup self uninstall`).

::: warning Composer nécessite PHP
`composer` s'exécute avec le PHP géré par Yerd : installez donc d'abord au moins une
[version de PHP](./php). Node, Bun et pnpm sont autonomes. L'installateur Laravel
et WP-CLI sont des paquets Composer : ils nécessitent donc aussi que le Composer de Yerd
soit installé au préalable.
:::

::: tip WP-CLI n'a pas d'auto-mise à jour par phar
Le `wp-cli` de Yerd est une installation Composer : la sous-commande `wp cli update`
de WP-CLI ne s'applique donc pas et échouera. Exécutez plutôt de nouveau `yerd install tool wp-cli`
pour le mettre à jour.
:::

## Versions de Node {#node-versions}

```sh
yerd install tool node 24       # latest available 24.x release
yerd install tool node v22.9.0  # exact release
yerd install tool node lts/iron # newest release of the Iron LTS line
yerd node list                  # installed releases and global default
yerd node use 24                # select highest installed 24.x globally
yerd node use 22 --site blog    # save a preference for blog
yerd node unset --site blog     # clear blog's saved preference
yerd node uninstall 22.9.0      # remove one installed release
yerd exec npm install           # use the project's selected Node and npm
yerd which --json node          # show version, path, site, and source
```

| Commande | Description |
| --- | --- |
| `yerd node list` | Versions installées, en marquant de `(default)` celle vers laquelle se résout la version globale par défaut (une version par défaut partielle comme `22` marque sa 22.x installée la plus haute). |
| `yerd node use <SELECTOR> [--site <NAME>]` | Résoudre le sélecteur parmi les versions installées et enregistrer la version exacte comme version globale par défaut ou comme préférence du site. |
| `yerd node unset --site <NAME>` | Effacer la préférence enregistrée d'un site, pour qu'il suive son fichier de projet ou la version globale par défaut. Idempotente. |
| `yerd node uninstall <VERSION>` | Supprimer une version installée exacte et afficher les versions restantes. Refusé tant que la version globale par défaut ne se résout que vers elle ; les préférences de site qui deviendraient orphelines sont effacées. |

Les sélecteurs numériques acceptent une version majeure, major.minor ou exacte major.minor.patch, avec
un préfixe `v` facultatif. Les sélecteurs partiels choisissent la version correspondante la plus haute.
`node` sélectionne la version la plus récente, `lts/*` la version LTS la plus récente, et
`lts/<codename>` (par exemple `lts/iron`, casse indifférente) la version la plus récente de cette ligne
LTS. Mettez `'lts/*'` entre guillemets dans zsh. L'installation se résout à partir de l'index des versions
amont de Node ; `node use`, `exec` et `which` ne se résolvent qu'à partir des versions installées
complètes, en comparant `lts/<codename>` au nom de code enregistré à l'installation. Aucun
environnement d'exécution n'est téléchargé à l'exécution d'une commande.

`yerd install tool node [<SELECTOR>]` diffuse sa progression comme les autres installations
d'outils (avec `--json`, elle bloque puis affiche le résultat). Une installation versionnée
conserve une version globale par défaut existante. La première installation devient la version par défaut
s'il n'y en a aucune. `yerd install tool node` installe la LTS la plus récente, en conservant
les versions installées auparavant ; elle ne devient la version par défaut que s'il n'y en a aucune :
une version par défaut existante est donc conservée. Les versions antérieures à la majeure 9 ne sont pas installables, y compris
`yerd install tool node 8`. Dans l'application de bureau, la [page Node](../../guide/node)
permet de parcourir, installer, mettre à jour et désinstaller chaque version.

`yerd exec node`, `npm` et `npx` sélectionnent le `.nvmrc` ou le
`.node-version` du projet le plus proche, puis une préférence de site enregistrée, puis la version globale par défaut. Voir
[Résolution de Node](./exec#node-resolution). Les commandes `node`, `npm` et `npx` nues
dans le `PATH` de Yerd continuent d'utiliser la version globale par défaut. `yerd tools` affiche la version
de cette version par défaut ; la page Node de l'application de bureau la marque d'une étoile.

`yerd uninstall tool node` supprime toutes les versions de Node gérées et leurs commandes,
et efface la version globale par défaut ainsi que chaque préférence de site enregistrée. Les installations existantes
dans `{data}/tools/node` restent utilisables sans migration. Les nouvelles versions se trouvent dans
`{data}/tools/node-versions/<version>`.

## Adminer {#adminer}

`yerd install tool adminer` télécharge la dernière version d'Adminer (vérifiée
avec son `digest` GitHub), que Yerd sert ensuite sur `adminer.test`, depuis cette
machine uniquement, avec votre version de PHP par défaut. Voir le
[guide des outils](../../guide/tooling#adminer).

| Commande | Description |
| --- | --- |
| `yerd adminer open <SERVICE> [<DATABASE>]` | Ouvre Adminer dans votre navigateur, connecté à un service SQL en cours d'exécution (`mysql`, `mariadb` ou `postgres`) avec son superutilisateur sans mot de passe, dans `<DATABASE>` ou la vue d'ensemble du serveur. Affiche l'URL de connexion à usage unique, valable 30 secondes ; si le navigateur ne peut pas s'ouvrir, ouvrez cette URL vous-même. |
| `yerd adminer domain` | Affiche le domaine sur lequel Adminer répond, et le site ou proxy qui l'utilise, le cas échéant (un site ou un proxy passe toujours en premier). |
| `yerd adminer domain <DOMAIN>` | Déplace Adminer vers un autre domaine sous votre TLD, par ex. `db.test`. Les jokers et un domaine déjà utilisé par un site ou un proxy sont refusés. `adminer.test` rétablit le domaine par défaut. |

```sh
yerd adminer open mysql app     # sign in to MySQL and open the app database
yerd adminer open postgres      # the PostgreSQL server overview
yerd adminer domain db.test     # serve Adminer on db.test instead
yerd adminer domain             # show the current domain
```

`open` échoue avec un message clair quand Adminer n'est pas installé, quand un
site ou un proxy utilise son domaine, quand votre version de PHP par défaut n'est
pas installée, quand le proxy web de Yerd n'est pas démarré ou que les noms
`.test` ne sont pas résolus, ou quand le service n'est pas un moteur SQL en cours
d'exécution. Avec `--json`, `open` affiche la réponse `adminer_url`
sans ouvrir de navigateur, car le lien de connexion ne fonctionne qu'une fois, et
`domain` affiche `{"domain": …, "conflict": …}`.

## Configuration du PATH {#path-setup}

Les commandes des outils se trouvent dans le répertoire `{data}/bin` de Yerd. Gérez l'entrée
`PATH` correspondante de votre shell avec `yerd path` :

| Commande | Description |
| --- | --- |
| `yerd path install` | Ajouter `{data}/bin` au fichier de démarrage de votre shell (idempotente ; couvre zsh, bash et fish). |
| `yerd path uninstall` | Supprimer le bloc `PATH` de Yerd du fichier de démarrage de votre shell. |
| `yerd path print` | Afficher l'extrait de shell sans modifier aucun fichier (pour `eval` ou un usage manuel). |

```sh
yerd path install     # then open a new terminal
```

## Codes de sortie {#exit-codes}

Ces commandes suivent les [codes de sortie](./#exit-codes) standard de la CLI : `0` en cas de
succès, `1` en cas d'erreur du démon (par ex. un id d'outil inconnu, un téléchargement échoué ou une
somme de contrôle qui ne correspond pas), et `69` si le démon est injoignable.

## Voir aussi {#see-also}

- [Guide des outils](../../guide/tooling) : le modèle complet et l'emplacement des fichiers.
- [Référence PHP](./php) : le modèle de versions que suivent ces outils.
- [Référence des services](./services) : la même approche d'installation à la demande.
