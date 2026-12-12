# Langue {#language}

`yerd language` affiche ou définit la langue de l'interface. Un seul réglage,
stocké par le démon dans [`yerd.toml`](../configuration#language), pilote la CLI
`yerd`, l'application de bureau (fenêtres, barre d'état et menus) et les
messages du démon lui-même.

## Commandes {#commands}

| Commande | Description |
| --- | --- |
| `yerd language` | Affiche la langue actuelle. Fonctionne démon arrêté. |
| `yerd language <en\|fr\|es\|nl\|de\|zh>` | Passe en anglais, en français, en espagnol, en néerlandais, en allemand ou en chinois simplifié. Nécessite que le démon tourne. |

Les deux acceptent `--json`, qui affiche `{"language":"fr"}`.

## Exemples {#examples}

```sh
yerd language          # Language: English (en)
yerd language fr       # Langue définie sur Français (fr).
yerd language es       # Idioma cambiado a Español (es).
yerd language nl       # Taal ingesteld op Nederlands (nl).
yerd language de       # Sprache auf Deutsch (de) gesetzt.
yerd language zh       # 已将语言设为简体中文（zh）。
```

La confirmation s'affiche dans la nouvelle langue. L'application de bureau suit
en quelques secondes ; la commande `yerd` suivante utilise directement la
nouvelle langue.

## Choix de la langue {#how-the-language-is-chosen}

- **Langue enregistrée.** Le réglage `language` de `yerd.toml` est
  prioritaire.
- **Détection automatique.** Au premier démarrage, le démon enregistre la
  langue du système si Yerd la prend en charge. Par exemple, `fr_CA`
  sélectionne le français. Sous macOS, un `LANG=C` ou `LC_ALL=C` neutre dans
  votre shell renvoie à la langue du système.
- **Locales chinoises.** Une écriture explicite prime sur la région.
  `Hans` sélectionne le chinois simplifié (même `zh-Hans-TW`) et `Hant`
  identifie le chinois traditionnel (même `zh-Hant-CN`). Sans indication
  d'écriture, seuls `zh`, `zh-CN` (y compris `zh_CN.UTF-8`), `zh-SG` et
  `zh-MY` sélectionnent le chinois simplifié. Pour le chinois traditionnel (y
  compris `zh-TW`, `zh-HK` et `zh-MO`) et les autres locales non prises en
  charge, Yerd utilise l'anglais et laisse `language` non défini, afin de
  pouvoir adopter une langue prise en charge lors d'un démarrage ultérieur.
- **Mise à jour depuis une version sans les langues :** Yerd reste en
  anglais. Changez la langue avec `yerd language` ou dans les Réglages.
- **Commandes élevées** (`sudo yerd …`, `pkexec yerd …`) : elles lisent le
  réglage de l'utilisateur qui les lance, pas celui de root.

La langue peut aussi être changée dans l'application de bureau sous
**Réglages › Apparence › Langue**, ou sur le premier écran de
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
