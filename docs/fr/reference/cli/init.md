# Init {#init}

`yerd init` applique le [`.yerd.toml`](../project-file) du répertoire courant,
ou en crée un avec un court assistant puis l'applique. Avec `--export`, elle
écrit plutôt les réglages actuels du site dans ce fichier. Le
[guide du fichier de projet](../../guide/project-file) couvre le fonctionnement ;
cette page est la référence de la commande.

## Commandes {#commands}

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd init` | Applique `./.yerd.toml`, ou lance l'assistant pour le créer s'il n'existe pas. | `cd ~/code/shop && yerd init` |
| `yerd init --export` | Écrit les réglages actuels du site dans `./.yerd.toml` et supprime `./.yerd.local.toml`. | `yerd init --export` |

```sh
# A teammate's clone: the file is committed, so this just applies it
git clone git@github.com:acme/shop.git && cd shop
yerd init

# Run it again at any time; anything already in place is "unchanged"
yerd init

# In CI or a script: apply and get one JSON object back
yerd --json init

# Share this machine's settings: write them to .yerd.toml, then commit it
yerd init --export
```

## `yerd init` {#yerd-init}

Agit toujours sur le répertoire courant. Le démon lit,
écrit et applique le fichier, si bien que le résultat est le même que si vous
l'appliquiez depuis l'application de bureau.

### Avec un `.yerd.toml` {#with-a-yerd-toml}

Applique le fichier, avec par-dessus les
[réglages locaux](../project-file#local-overrides) de cette machine, tirés de
`.yerd.local.toml` ; le fichier local l'emporte partout où ils se recoupent.

Affiche `Application de <path>`, puis une ligne par élément à mesure que le démon
l'applique :

| Préfixe | Signification |
| --- | --- |
| `appliqué:` | L'élément a été modifié pour correspondre au fichier (y compris `<name> lié`). |
| `installé:` | Une version de PHP, une version de Node ou un moteur de service manquant a été installé. |
| `démarré:` | Un service installé a été démarré. |
| `inchangé:` | L'élément correspondait déjà. |
| `warning:` | L'élément a été laissé tel quel, par exemple un domaine servi par un autre site (`... ; ignoré`), un service installé dans une autre version, ou une extension manquante. La commande réussit quand même. |
| `failed:` | L'élément n'a pas pu être appliqué, par exemple à cause d'un téléchargement en échec. Les autres éléments s'exécutent quand même. |

La dernière ligne est un résumé comme
`terminé : 3 appliqué(s), 5 inchangé(s), 1 avertissement(s), 0 en échec`. Tout
élément `failed:` termine l'exécution avec `yerd: N éléments n'ont pas pu être appliqués`
et le code de sortie `1`. Beaucoup de lignes indiquent la commande qui corrige le
problème, comme `yerd install php 8.1 --legacy`,
`yerd service change-version mysql <version>`, `yerd xdebug on 8.4` ou
`yerd php ext add 8.4 <path-to.so>`.

Un `.yerd.toml` ou un `.yerd.local.toml` invalide, qui est un lien symbolique ou
qui dépasse 64 Kio est refusé avant que quoi que ce soit ne soit appliqué, avec
la raison (code de sortie `1`).

### Sans `.yerd.toml` {#without-a-yerd-toml}

Lance un assistant dans le terminal. Chaque question affiche sa valeur par défaut
entre crochets ; appuyez sur Entrée pour la garder. Les valeurs par défaut
viennent du site qui sert déjà le dossier, ou du nom du dossier et de votre
version de PHP par défaut pour un nouveau site.

| Question | Accepte |
| --- | --- |
| `Nom du site` | Un nom de site ; il est normalisé comme le nom d'un dossier parqué. |
| `Version de PHP` | `major.minor`, comme `8.4`. |
| `Servir en HTTPS ?` | `o` ou `n`. |
| ``Version de Node (vide = non gérée, `none` efface)`` | Un sélecteur Node comme `22` ou `lts/*`. Vide garde la valeur par défaut ; `none` laisse Node non géré. |
| `Services (liste séparée par des virgules de moteur[@version], par ex. mysql@8.4, redis)` | Des moteurs avec un préfixe de version facultatif ; sans version, n'importe laquelle (`*`). |
| `Domaines supplémentaires sans le TLD (liste séparée par des virgules, par ex. admin.acme, *.acme)` | Des domaines, sous-domaines et domaines génériques sans `.test` ; une réponse qui se termine par votre TLD est redemandée. |
| `Extensions PHP requises (liste séparée par des virgules, par ex. redis, imagick)` | Des noms de modules. |

Pour chaque liste, `none` efface la valeur préremplie. Une réponse invalide
affiche la raison et la question est reposée. Quand le dossier contient un
`.nvmrc` ou un `.node-version`, une note avant la question sur Node indique
qu'il l'emporte sur une version définie ici. Les en-têtes de réponse, les
règles de proxy par chemin et le délai d'inactivité existants du site sont inclus
sans question.

L'assistant affiche ensuite le fichier et demande
`Écrire .yerd.toml et l'appliquer ? [O/n]`. Répondre oui écrit le fichier et
l'applique comme ci-dessus. Répondre non affiche `Rien n'a été écrit.` et se
termine avec `1`.

Un `.yerd.local.toml` déjà présent dans le dossier est conservé, et ses réglages
l'emportent toujours sur le nouveau fichier après l'assistant ou un import.

### Importer les réglages d'un autre outil {#importing-another-tool-s-settings}

Quand le dossier n'a pas de `.yerd.toml` mais que Herd, Valet, Lerd, Flock ou EnvKit a des réglages pour
lui, `yerd init` propose de les importer avant l'assistant. Quand plusieurs outils correspondent,
il demande d'abord lequel utiliser. Il affiche ensuite le `.yerd.toml` auquel correspondent ces
réglages et les réglages non importés, puis demande
`Importer ces réglages ? (non lance l'assistant)`. Oui écrit le fichier et l'applique comme
ci-dessus, après avoir posé la question pour les processus qu'il déclare ; non lance l'assistant.
Voir [Importer depuis d'autres outils](../../guide/importing-from-other-tools).

Sans terminal, ou avec `--json`, il affiche
``yerd: aucun .yerd.toml ici, mais ce dossier contient des réglages de <tools> - exécutez `yerd init` dans un terminal pour les importer, ou `yerd migrate <outil>` pour importer tous les sites que connaît un outil``
et se termine avec `2`.

### Sans terminal {#without-a-terminal}

L'assistant a besoin d'un terminal interactif. Quand stdin n'est pas un terminal,
ou avec `--json`, `yerd init` dans un dossier sans `.yerd.toml` affiche
``yerd: aucun .yerd.toml ici - exécutez `yerd init` dans un terminal pour en créer un``
sur stderr et se termine avec `2` (avec `--json`, l'objet d'échec ci-dessous est
aussi affiché sur stdout). Interrompre la saisie (Ctrl-D) annule sans rien
écrire.

### Exporter un site {#exporting-a-site}

`yerd init --export` écrit dans `.yerd.toml` les réglages actuels du site qui sert
le répertoire courant : sa version de PHP, le HTTPS, les domaines, les en-têtes,
les règles de chemin, la préférence Node et le délai d'inactivité, omis quand le
site n'en a pas qui lui soit propre. Elle crée le fichier s'il n'existe pas, et
conserve le `name`, les `services`, les `extensions` et les `[[processes]]` d'un
fichier existant. Elle supprime ensuite
`.yerd.local.toml`, ne pose aucune question et affiche une ligne :

```text
$ yerd init --export
Exported the settings of shop to /Users/me/Code/shop/.yerd.toml
```

Elle se termine avec le code `1` si aucun site ne sert le dossier ou si l'un des
deux fichiers est refusé ; dans les deux cas, rien n'est modifié. Si `.yerd.toml`
est écrit mais que `.yerd.local.toml` ne peut pas être supprimé, elle se termine
aussi avec le code `1` et nomme le fichier local. Vous pouvez la relancer sans
risque.

### Sortie JSON {#json-output}

`yerd --json init` (seulement avec un fichier existant) n'affiche rien pendant
l'exécution, puis un objet unique à la fin de la tâche :

```json
{
  "state": "succeeded",
  "log": [
    "unchanged: site shop",
    "unchanged: PHP 8.4",
    "done: 0 applied, 2 unchanged, 0 warning(s), 0 failed"
  ],
  "error": null
}
```

`state` vaut `succeeded`, `failed` ou `cancelled` ; `error` est le message
d'erreur de la tâche ou `null`. Tout autre échec affiche aussi exactement un
objet, avec `state` à `failed`, la raison dans `error` et dans `log` les lignes
reçues avant l'échec (vide quand l'application n'a jamais commencé), puis se
termine avec le code ci-dessous. Cela couvre la lecture du fichier (un
`.yerd.toml` invalide, ou un dossier qui n'existe pas), le démon arrêté ou la
connexion perdue, l'absence de `.yerd.toml` dans le dossier, et le refus du démon
de lancer ou de suivre l'application. La même raison est aussi affichée sur
stderr sous la forme `yerd: <reason>`.

```json
{ "state": "failed", "log": [], "error": "<reason>" }
```

`yerd --json init --export` affiche le même objet, avec son unique ligne de
réussite dans `log` :

```json
{
  "state": "succeeded",
  "log": ["Exported the settings of shop to /Users/me/Code/shop/.yerd.toml"],
  "error": null
}
```

### Codes de sortie {#exit-codes}

| Code | Signification |
| --- | --- |
| `0` | Le fichier a été appliqué (avertissements compris) ou exporté. |
| `1` | Un élément a échoué, la tâche a été annulée, le démon a refusé un fichier (y compris un `.yerd.toml` ou un `.yerd.local.toml` invalide), l'assistant a été refusé ou interrompu, ou un export a échoué ou n'a trouvé aucun site pour le dossier. |
| `2` | Pas de `.yerd.toml` et pas de terminal pour lancer l'assistant ou l'import (ou `--json`). |
| `69` | Le démon ne tourne pas. |
| `74` | Autre échec de transport ou d'E/S. |

## Voir aussi {#see-also}

- [Guide du fichier de projet](../../guide/project-file) - fonctionnement, modifications locales et limites.
- [Référence de `.yerd.toml`](../project-file) - chaque clé et chaque règle.
- [Sites](./sites) - `yerd link` et compagnie.
