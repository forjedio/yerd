# Domaines {#domains}

Par défaut, chaque site répond sur son **apex** `{name}.test`. Les commandes
`yerd domain` permettent à un site de porter **plusieurs** domaines, d'utiliser
des **sous-domaines** et des **domaines génériques**, et de **changer** le
domaine principal, sans renommer le site.

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd domain list` | Liste les domaines effectifs de chaque site (principal marqué). | `yerd domain list` |
| `yerd domain list <SITE>` | Liste les domaines d'un site. | `yerd domain list blog` |
| `yerd domain add <SITE> <FQDN>` | Ajoute un hôte exact ou un domaine générique à un seul niveau. | `yerd domain add blog corp.test` |
| `yerd domain remove <SITE> <FQDN>` | Supprime un domaine (un site doit garder un domaine exact). | `yerd domain remove blog blog.test` |
| `yerd domain primary <SITE> <FQDN>` | Définit le domaine canonique (ajouté s'il est absent ; doit être exact). | `yerd domain primary blog corp.test` |
| `yerd domain reset <SITE>` | Ramène un site à son seul apex par défaut. | `yerd domain reset blog` |

Dans `add`, `remove`, `primary` et `reset`, `<SITE>` peut aussi désigner un
[proxy](./proxies) d'hôte entier : un proxy porte des domaines supplémentaires,
des sous-domaines et des domaines génériques exactement comme un site.
`yerd domain list` reste limité aux sites : les domaines d'un proxy sont affichés
par [`yerd proxy list`](./proxies).

```sh
# Give one app several apex domains (multi-tenant: all served from one project)
yerd domain add app acme.test
yerd domain add app globex.test

# A single-label wildcard: every foo.test subdomain (one level) routes to blog
yerd domain add blog '*.blog.test'

# Point a specific subdomain at a *different* site (exact beats wildcard)
yerd link api ~/code/api
yerd domain add api api.blog.test

# Move a site to a new primary domain and drop the old apex
yerd domain add blog corp.test
yerd domain primary blog corp.test
yerd domain remove blog blog.test

# A whole-host proxy takes domains too - pass its name where a site name goes
yerd proxy add account-dev http://127.0.0.1:48087
yerd domain add account-dev custom-domain.test
yerd domain add account-dev '*.account-dev.test'
```

`domain list` marque le domaine principal de chaque site et ajoute
`[apex masqué par <site>]` à un site dont le libellé d'apex est revendiqué par un
autre site, la même condition que doctor signale avec son contrôle
`DomainShadowed`. Avec `--json`, chaque site est
`{name, primary, domains, apex_shadowed_by}`.

## Fonctionnement de la résolution {#how-resolution-works}

Pour un hôte entrant, yerd cherche d'abord une correspondance de domaine
**exacte**, puis un **domaine générique à un seul niveau** (l'hôte dont le
libellé le plus à gauche est remplacé par `*`). La correspondance exacte gagne
toujours.

- `*.blog.test` correspond à exactement un libellé : `api.blog.test`, pas
  `x.api.blog.test`. Pour router un niveau plus profond, enregistrez aussi ce
  domaine générique : `yerd domain add deep '*.api.blog.test'`.
- `blog.test` et `*.blog.test` peuvent appartenir à des sites **différents**.
- Un domaine ne peut être revendiqué que par un seul site ou proxy ; ajouter un
  domaine qu'un autre détient déjà échoue avec une erreur « est déjà routé vers ».

::: warning Les sous-domaines sont désormais explicites
Les versions précédentes routaient automatiquement **tous** les sous-domaines
d'un site (`anything.blog.test`) vers ce site. Ce fourre-tout implicite a été
**supprimé** : un site ne répond que sur son apex tant que vous n'ajoutez pas de
domaines. Si vous dépendiez des sous-domaines (par exemple WordPress multisite en
mode sous-domaines), réactivez-les explicitement :

```sh
yerd domain add blog '*.blog.test'
```
:::

::: details Validation côté client
`domain add/remove/primary` valident le nom du site et la forme du domaine côté
client (ASCII `[a-z0-9.*-]`, `*` uniquement comme libellé le plus à gauche)
avant de se connecter : un domaine mal formé échoue avec une erreur d'utilisation
et le code de sortie `2`. Le démon vérifie que le domaine se trouve sous le TLD
configuré.
:::
