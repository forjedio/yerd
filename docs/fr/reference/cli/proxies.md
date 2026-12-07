# Proxys {#proxies}

Un **proxy inverse** place une adresse `.test` de Yerd devant un service déjà en
cours d'exécution, qui bénéficie ainsi du même DNS, du même HTTPS et de la même
expérience dans le navigateur qu'un site PHP, sans que Yerd exécute le service
lui-même. Deux formes :

- Un **proxy d'hôte entier** associe un nouvel hôte à un service : `reverb.test` →
  un service Reverb, Node, Vite ou Docker sur un port donné.
- Une **règle de chemin** associe un chemin *d'un site existant* à un service :
  `myapp.test/app` → un service, tandis que tous les autres chemins de
  `myapp.test` restent servis par PHP. C'est la configuration de même origine
  que Laravel Reverb attend (`wss://myapp.test/app`), si bien que les cookies et
  CORS fonctionnent sans effort.

Les deux formes de `yerd proxy add` se distinguent par le nombre d'arguments :
deux arguments créent un proxy d'hôte entier, trois attachent une règle de chemin
à un site. `yerd proxy edit` suit la même convention pour changer la cible d'un
proxy existant.

::: tip Vous cherchez plutôt un chemin associé à un *fichier* ?
Une règle de chemin de proxy transmet à un service séparé en cours d'exécution.
Pour envoyer les URI sans correspondance sous un préfixe vers un fichier **à
l'intérieur du site** (un `api/index.php` imbriqué, ou `index.html` pour une SPA
JavaScript), utilisez plutôt [`yerd route`](./routes). Quand un site a les deux
sur le même préfixe, la règle de proxy gagne.
:::

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd proxy add <NAME> <URL>` | Crée un proxy d'hôte entier (`<NAME>.test` → `<URL>`). | `yerd proxy add reverb http://localhost:8080` |
| `yerd proxy add <SITE> <PREFIX> <URL>` | Ajoute une règle de chemin : les requêtes sous `<PREFIX>` sur `<SITE>.test` sont transmises à `<URL>`. | `yerd proxy add myapp /app http://127.0.0.1:8080` |
| `yerd proxy edit <NAME> <URL>` | Change la cible d'un proxy d'hôte entier ; ses domaines, domaines génériques et son HTTPS sont conservés. | `yerd proxy edit reverb http://localhost:8081` |
| `yerd proxy edit <SITE> <PREFIX> <URL>` | Change la cible d'une règle de chemin. | `yerd proxy edit myapp /app http://127.0.0.1:8081` |
| `yerd proxy remove <NAME>` | Supprime un proxy d'hôte entier. | `yerd proxy remove reverb` |
| `yerd proxy remove <SITE> <PREFIX>` | Supprime une règle de chemin d'un site. | `yerd proxy remove myapp /app` |
| `yerd proxy list` | Liste tous les proxys d'hôte entier et les règles de chemin par site. | `yerd proxy list` |

```sh
# Whole-host: front a Reverb server on its own .test domain
yerd proxy add reverb http://localhost:8080
curl http://reverb.test/          # → the Reverb service

# Serve it over HTTPS - a proxy secures exactly like a site
yerd secure reverb
curl https://reverb.test/

# Path rule (the Reverb same-origin case): /app on an existing Laravel site
yerd proxy add myapp /app http://127.0.0.1:8080
# https://myapp.test/        → PHP (Laravel)
# https://myapp.test/app     → Reverb (websockets included)

# Point the path rule at a different port, keeping everything else
yerd proxy edit myapp /app http://127.0.0.1:8081

# List, then remove
yerd proxy list
yerd proxy remove myapp /app
yerd proxy remove reverb
```

Une règle de chemin hérite du TLS de son site parent : sécuriser `myapp`
(`yerd secure myapp`) sécurise aussi sa règle `/app`. Un proxy d'hôte entier se
sécurise sous son propre nom (`yerd secure reverb` / `yerd unsecure reverb`),
exactement comme un site.

## Noms et domaines {#names-and-domains}

Le nom d'un proxy d'hôte entier peut contenir des **points**, de sorte que
l'adresse propre du proxy peut être un sous-domaine. Au-delà de cette adresse, un
proxy porte des domaines supplémentaires, des sous-domaines et des domaines
génériques exactement comme un site, via les mêmes commandes
[`yerd domain`](./domains) : passez le nom du proxy là où irait un nom de site.

```sh
# A dotted name gives the proxy a subdomain address of its own
yerd proxy add api.account http://127.0.0.1:9011
curl http://api.account.test/

# Extra domains and wildcards, exactly as for a site
yerd proxy add account-dev http://127.0.0.1:48087
yerd domain add account-dev custom-domain.test
yerd domain add account-dev '*.account-dev.test'
yerd domain primary account-dev custom-domain.test
```

`yerd proxy list` affiche les domaines d'un proxy personnalisé sur une ligne en
retrait sous celui-ci, en marquant le principal quand vous en avez défini un
autre que `<name>.<tld>` par défaut. `yerd domain list` reste limité aux sites.

## Cibles {#upstreams}

La cible `<URL>` est `http://host:port` ou `https://host:port`. Le port est
obligatoire sauf pour la valeur par défaut (`80`/`443`). Pour une cible
`https://`, Yerd vérifie le certificat d'un véritable hôte public, mais **ignore
la vérification pour un hôte local** (`localhost`, une IP de boucle locale ou
privée, ou un nom `.test`) : les backends de développement auto-signés y sont la
norme.

Le chemin de la requête est transmis à la cible **sans modification** (un
`proxy_pass` nginx sans chemin final), si bien que le préfixe d'une règle de
chemin atteint aussi la cible : `myapp.test/app/foo` → `<URL>/app/foo`. Yerd
conserve l'en-tête `Host` d'origine et ajoute les en-têtes habituels
`X-Forwarded-For`, `X-Forwarded-Proto`, `X-Forwarded-Host` et `X-Real-IP`. Le
trafic websocket (`Connection: Upgrade`) passe par le tunnel, donc Reverb et le
HMR de Vite fonctionnent.

Si la cible est arrêtée, une requête passant par le proxy renvoie
**`502 Bad Gateway`** au lieu de rester bloquée.

## Routage d'une requête {#how-a-request-routes}

Pour un hôte entrant, Yerd le résout en un site ou un proxy d'hôte entier, puis :

- un **proxy d'hôte entier** transmet chaque requête à sa cible (sans PHP) ;
- un **site** avec une **règle de chemin** correspondante transmet cette requête
  à la cible de la règle ; tous les autres chemins sont servis par PHP comme
  d'habitude. La correspondance retient le préfixe le plus long en respectant les
  limites de chemin, donc `/app` correspond à `/app` et `/app/x` mais **pas** à
  `/apple`.

Si le nom d'un proxy d'hôte entier entre en conflit avec l'apex d'un vrai site, le
site gagne et le proxy est écarté. Tout **autre** domaine disputé est tranché
domaine par domaine : un domaine ajouté explicitement l'emporte sur la
revendication d'un apex par défaut, et entre revendications égales, le premier
revendicateur gagne ; tous les sites sont examinés avant les proxys, et les
proxys entre eux dans l'ordre de la configuration. Un proxy qui perd un domaine
garde les autres. [`yerd doctor`](./diagnostics) signale chaque domaine disputé
avec son gagnant et les revendicateurs qui l'ont perdu.

::: details Validation côté client et garde-fous
`proxy add` valide l'URL de la cible et, pour une règle de chemin, que le préfixe
commence par `/`, avant de se connecter : une valeur mal formée échoue avec une
erreur d'utilisation (code de sortie `2`). Le démon refuse une cible qui
**bouclerait vers Yerd** : un hôte `.test`, ou un hôte de boucle locale sur l'un
des ports de proxy que Yerd écoute lui-même. Un nom de proxy qui entre en conflit
avec un site ou un proxy existant est refusé avec « existe déjà ».

`proxy edit` valide exactement comme `add`. Un proxy ou une règle de chemin
inconnu est signalé comme introuvable, et une modification refusée laisse la
cible existante en place. Les règles gérées par un service (comme le `/app` de
Reverb) suivent le port du service et ne peuvent pas être modifiées directement ;
utilisez plutôt `yerd service set-port <service> <port>`. `proxy list` les marque
`(géré par <service>)`.
:::

## Voir aussi {#see-also}

- [HTTPS et certificats](../../guide/https) - comment `secure` émet un certificat approuvé.
- [Proxys inverses](../../guide/proxies) - la présentation sous forme de guide.
- [Domaines](./domains) - donner davantage de noms `.test` à un proxy ou un site.
- [En-têtes de réponse](./headers) - ajouter des en-têtes comme `Access-Control-Allow-Origin` à un proxy d'hôte entier.
