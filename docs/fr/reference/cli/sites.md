# Sites {#sites}

Une arborescence de répertoires est servie de deux façons : **parquez** un répertoire parent pour que chaque dossier enfant devienne automatiquement un site `<child>.test`, ou **liez** un seul répertoire sous un nom explicite. Voir le [guide des sites](../../guide/sites) pour le modèle complet.

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd sites` | Liste tous les sites parqués ou liés. | `yerd sites` |
| `yerd park <PATH>` | Parque un répertoire : chacun de ses sous-répertoires devient un site `.test`. | `yerd park ~/Sites` |
| `yerd unpark <PATH>` | Déparque un répertoire pour que ses enfants ne soient plus servis. Les sites liés ne sont pas touchés. | `yerd unpark ~/Sites` |
| `yerd link` | Lie le répertoire courant, nommé d'après son dossier. | `yerd link` |
| `yerd link <NAME>` | Lie le répertoire courant sous un nom explicite. | `yerd link blog` |
| `yerd link <PATH>` | Lie un répertoire, nommé d'après son dossier. | `yerd link ~/code/blog` |
| `yerd link <NAME> <PATH>` | Lie un répertoire sous un nom explicite. | `yerd link blog ~/code/blog` |
| `yerd unlink <NAME>` | Supprime un site lié par son nom. | `yerd unlink blog` |
| `yerd root <NAME> <PATH>` | Définit le répertoire servi (racine web) d'un site, relatif à son dossier. | `yerd root blog public` |
| `yerd root <NAME> --auto` | Rétablit la détection automatique de la racine web pour un site. | `yerd root blog --auto` |
| `yerd migrate <TOOL>` | Importe tous les sites que Herd, Valet, Lerd ou Flock connaît sur cette machine. | `yerd migrate lerd` |
| `yerd edit [NAME]` | Ouvre le dossier d'un site dans votre éditeur préféré. Sans nom, le site qui contient le dossier courant. | `yerd edit blog` |
| `yerd term [NAME]` | Ouvre un terminal dans le dossier d'un site avec votre terminal préféré. | `yerd term` |

```sh
# Park a folder of projects: every subdirectory is reachable at <name>.test
yerd park ~/Sites

# Link one project under a specific name (serves https://blog.test once secured)
yerd link blog ~/code/blog

# Link the current project, named after its folder
cd ~/code/blog && yerd link

# See everything yerd is serving
yerd sites
```

`yerd sites` affiche un tableau avec les colonnes `NAME`, `KIND` (`parked` ou `linked`), `PHP` (la version, suivie de ` (default)` quand le site suit la version globale par défaut au lieu d'une version épinglée), `SECURE`, `SERVED` et `DOCROOT`. `SERVED` est la racine web relative à la racine de document (`/` signifie que la racine du projet elle-même est servie). Quand il n'y a aucun site, la commande affiche `aucun site`. Une colonne `DOMAIN` n'apparaît que lorsqu'au moins un site a un domaine principal personnalisé ou un apex masqué ; chaque cellule contient le FQDN principal du site, ou `apex masqué par <site>` quand un autre site revendique son apex, ou `-`. Utilisez [`yerd domain list`](./domains) pour voir l'ensemble complet des domaines de chaque site (sous-domaines et domaines génériques compris).

Quand le dossier que vous liez, ou un projet du dossier que vous parquez, contient des réglages de
Herd, Valet, Lerd, Flock ou EnvKit, `link` et `park` affichent une indication après leur réussite. `link`
renvoie vers [`yerd init`](./init#importing-another-tool-s-settings) dans ce dossier ; `park`
compte les projets et cite aussi `yerd migrate <tool>` quand la configuration de cet outil a été
trouvée sur cette machine. L'indication n'est jamais affichée avec `--json`.

::: details Validation des noms de sites
`link`, `unlink`, `secure`, `unsecure` et `root` valident le nom côté client avant de se connecter : un nom doit être un seul libellé DNS valide. Un nom incorrect (par exemple `bad name` ou `bad/name`) échoue immédiatement avec une erreur d'utilisation et le code de sortie `2`, avant qu'aucune requête n'atteigne le démon.

`link` accepte un seul argument positionnel, nom ou chemin : un argument contenant un séparateur de chemin (ou `.`/`..`) est traité comme un répertoire, et le nom du site est déduit du nom de son dossier (un suffixe public final comme `.com` ou `.co.uk` est retiré, puis le nom passe en minuscules et les suites de caractères invalides sont réduites à un seul `-`, si bien que `laravel.com` est lié sous `laravel`) ; un mot seul est toujours traité comme un nom, même si un sous-répertoire du même nom existe. Sans aucun argument, le répertoire courant est lié et nommé d'après son propre dossier.
:::

::: tip Détection de la racine web
Yerd détecte automatiquement le répertoire depuis lequel chaque site est servi (par exemple `public/` pour Laravel, la racine du projet pour WordPress). Pour un site **parqué**, la détection se refait en continu à mesure que le projet évolue. Pour un site **lié**, la détection s'exécute une seule fois, lors de la première liaison ; elle n'est pas relancée automatiquement ensuite. `yerd root <name> <path>` la fixe explicitement pour les deux types. `yerd root <name> --auto` (ou sans chemin) revient à la détection automatique : pour un site lié, la détection ponctuelle est relancée immédiatement et le nouveau résultat est fixé ; pour un site parqué, la valeur fixée est effacée et le site revient à la détection continue surveillée. Le chemin doit désigner un répertoire à l'intérieur du dossier du site. Voir le [guide des sites](../../guide/sites#web-root-the-served-directory).
:::

::: warning À propos de `unpark`
Le démon enregistre les racines parquées par leur chemin canonique et compare `unpark` à cette chaîne enregistrée **exactement**. `yerd` canonicalise au mieux le chemin que vous saisissez (en résolvant les liens symboliques et les chemins relatifs) pour qu'il corresponde. Si le répertoire a été supprimé du disque, il ne peut pas être canonicalisé : passez alors le chemin enregistré exact. Lancez `yerd list parked` pour voir les chemins canoniques que détient le démon, y compris les racines vides qui ne produisent aucun site et n'apparaissent donc pas dans `yerd sites`.
:::

## `yerd edit` et `yerd term` {#yerd-edit-and-yerd-term}

```sh
yerd edit            # the site containing the current directory
yerd edit blog       # a named site
yerd term
yerd term blog
```

`yerd edit` ouvre le dossier d'un site dans votre éditeur préféré, et `yerd term` y ouvre un terminal avec votre terminal préféré. Les deux utilisent les choix faits dans les [Réglages › Applications externes](../../guide/desktop-app#settings) de l'application de bureau, que le daemon conserve (voir [`[external_apps]`](../configuration#external-apps)) ; aucune commande CLI ne permet de les modifier.

| Argument | Signification |
| --- | --- |
| `NAME` | Le site à ouvrir, sans tenir compte de la casse. Sans lui, le site dont le dossier contient le dossier courant (le plus profond quand des sites sont imbriqués). |

L'éditeur est choisi comme pour le bouton **Éditeur** de l'application de bureau : l'éditeur propre au site, puis l'éditeur préféré, puis le meilleur éditeur détecté par Yerd, puis le gestionnaire de fichiers du système. Le terminal est le terminal préféré, ou le terminal par défaut du système s'il n'y en a pas. L'application est lancée sur votre machine par la CLI, détachée de votre shell : fermer le shell ou appuyer sur Ctrl-C la laisse ouverte.

Si une application choisie n'est plus installée, la suivante dans cet ordre s'ouvre et une note sur stderr nomme l'application manquante, par exemple `yerd: Nova n'est pas installé, Zed a donc été utilisé à la place ; choisissez une autre application dans les Réglages`.

Avec `--json`, la commande affiche le site, son dossier, l'application ouverte (`null` pour celle par défaut du système) et l'application manquante, le cas échéant :

```json
{
  "site": "blog",
  "path": "/Users/you/code/blog",
  "app": "Zed",
  "missing": null
}
```

| Code | Signification |
| --- | --- |
| `0` | Ouvert. |
| `1` | Aucun site ne porte ce nom, le daemon a renvoyé une erreur, ou l'application n'a pas pu démarrer. |
| `2` | Aucun nom n'a été donné et le dossier courant n'est dans aucun site. |
| `69` | Le daemon ne tourne pas. |
| `74` | Autre échec de transport ou d'E/S. |

## `yerd migrate` {#yerd-migrate}

```sh
yerd migrate herd          # macOS only
yerd migrate valet         # macOS only
yerd migrate lerd
yerd migrate flock --yes   # import without asking
```

Importe tous les sites que l'outil connaît sur cette machine : parque ses dossiers parqués, lie ses
sites liés, écrit les réglages de chaque projet dans un nouveau `.yerd.toml` et l'applique, et
recrée ses proxys sur hôte entier (avec HTTPS quand l'outil les servait en HTTPS). Les fichiers de
l'autre outil sont seulement lus. Voir [Importer depuis d'autres outils](../../guide/importing-from-other-tools)
pour ce que lit l'import de chaque outil.

Il affiche d'abord le plan : les dossiers parqués, chaque site avec ce qui lui arrive (lié, déjà un
site Yerd, ou servi depuis son dossier parqué ; et si un `.yerd.toml` est écrit ou si celui déjà
présent dans le dossier est appliqué), les proxys, tout conflit qui fait ignorer un élément, et les réglages non importés.
Il demande ensuite `Importer N site(s), N dossier(s) parqué(s) et N proxy(s) ?`. Quand des sites
déclarent des processus, il liste leurs commandes et demande
`Autoriser l'exécution de ces commandes ?` (non par défaut) ; refuser importe quand même le reste,
sans eux.

| Option | Description |
| --- | --- |
| `--yes` | Importe sans confirmation. Les processus ne sont jamais autorisés de cette façon. |

Sans terminal et sans `--yes`, il affiche le plan et se termine par
``Simulation : rien n'a été modifié.``. Avec `--json`, le plan est affiché sous la forme d'un objet
JSON unique, ou, avec `--yes`, le résultat de la tâche comme pour [`yerd init`](./init#json-output).
Pendant l'import, chaque ligne est affichée au fur et à mesure, avec `warning:` pour un élément
ignoré, comme un nom déjà utilisé par un autre site.

| Code | Signification |
| --- | --- |
| `0` | Importé (avertissements compris), ou simulation. |
| `1` | Un élément a échoué, le plan a été refusé, ou le démon a refusé l'import. |
| `69` | Le démon ne tourne pas. |
| `74` | Autre échec de transport ou d'E/S. |
