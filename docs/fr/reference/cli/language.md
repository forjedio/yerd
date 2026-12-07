# Langue {#language}

`yerd language` affiche ou définit la langue de l'interface. Un seul réglage,
stocké par le démon dans [`yerd.toml`](../configuration#language), pilote la CLI
`yerd`, l'application de bureau (fenêtres, barre d'état et menus) et les
messages du démon lui-même.

## Commandes {#commands}

| Commande | Description |
| --- | --- |
| `yerd language` | Affiche la langue actuelle. Fonctionne démon arrêté. |
| `yerd language <en\|fr\|es\|nl\|de>` | Passe en anglais, en français, en espagnol, en néerlandais ou en allemand. Nécessite que le démon tourne. |

Les deux acceptent `--json`, qui affiche `{"language":"fr"}`.

## Exemples {#examples}

```sh
yerd language          # Language: English (en)
yerd language fr       # Langue définie sur Français (fr).
yerd language es       # Idioma cambiado a Español (es).
yerd language nl       # Taal ingesteld op Nederlands (nl).
yerd language de       # Sprache auf Deutsch (de) gesetzt.
```

La confirmation s'affiche dans la nouvelle langue. L'application de bureau suit
en quelques secondes ; la commande `yerd` suivante utilise directement la
nouvelle langue.

## Choix de la langue {#how-the-language-is-chosen}

- **Après le premier démarrage du démon :** la `language` enregistrée dans
  `yerd.toml`.
- **Avant cela :** la locale de l'OS. Une locale `fr*` choisit le français,
  `es*` l'espagnol, `nl*` le néerlandais, `de*` l'allemand, et toute autre
  l'anglais. Le démon initialise le réglage à partir de la même locale lors de
  son premier démarrage et l'enregistre, mais seulement si la locale est
  anglaise, française, espagnole, néerlandaise ou allemande : pour toute
  autre locale il reste non défini, afin que Yerd adopte la langue plus tard si
  vous passez l'OS dans une langue qu'il fournit. Sous macOS, un `LANG=C` ou
  `LC_ALL=C` neutre dans votre shell renvoie à la langue du système.
- **Mise à jour depuis une version sans ce réglage :** le premier démarrage
  après la mise à jour compte comme un premier démarrage, donc sur un OS en
  français, en espagnol, en néerlandais ou en allemand, Yerd passe dans cette
  langue. Il en va de même pour un OS en allemand dont la langue n'avait jamais
  été définie parce que l'allemand n'était pas encore disponible : le premier
  démarrage après la mise à jour vers une version qui le propose passe Yerd en
  allemand. Exécutez `yerd language en` pour revenir en arrière.
- **Commandes élevées** (`sudo yerd …`, `pkexec yerd …`) : elles lisent le
  réglage de l'utilisateur qui les lance, pas celui de root.

La langue peut aussi être changée dans l'application de bureau sous
**Réglages › Général › Apparence › Langue**, ou sur le premier écran de
l'accueil du premier lancement, avant que le démon tourne (le choix est
enregistré dès son démarrage).

## Ce qui reste en anglais {#what-stays-english}

Le texte traduit s'adresse aux personnes, donc tout ce qu'un script pourrait
analyser reste tel quel : la sortie `--json`, les `code` d'erreur, les noms
d'outils MCP, les fichiers journaux, les préfixes `warning:` / `failed:` /
`error:` de la sortie des tâches, ainsi que les en-têtes de colonnes et les
valeurs d'état des listes séparées par des tabulations comme `yerd sites` et
`yerd services` (les notes en texte libre de ces listes sont traduites). La
sortie des autres outils que Yerd exécute (Composer, npm, PHP, cloudflared, …)
n'est pas traduite, et les causes techniques citées dans un message (comme une
erreur de l'OS) restent en anglais. Les descriptions d'options de `--help`
propres à `clap`, les libellés `[possible values: …]` et les erreurs d'analyse
des arguments restent aussi en anglais.
