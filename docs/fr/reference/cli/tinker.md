# Tinker

`yerd tinker` exécute une fois du code PHP dans le contexte applicatif d'un site
Laravel, le même contexte que `php artisan tinker`, et affiche le résultat.
L'application de bureau propose le même outil : ouvrez le menu `···` d'un site
Laravel et choisissez **Tinker**.

<ThemedImage light="/images/site-tinker-light.webp" dark="/images/site-tinker-dark.webp" alt="La boîte de dialogue Tinker pour acme-shop : une requête Order groupée par statut dans l'éditeur, et son résultat en dessous, une collection avec paid 18, pending 4 et refunded 1" />

```sh
yerd tinker [SITE] -e <CODE>
```

| Argument / option | Description |
| --- | --- |
| `SITE` | Nom du site. Par défaut, le site dont le projet contient le dossier courant. |
| `-e`, `--execute <CODE>` | Le code à exécuter, sans `<?php`. Passez `-` pour le lire depuis stdin. |

```sh
cd ~/Sites/my-app
yerd tinker -e 'User::count()'
# 42

yerd tinker my-app -e 'config("app.env")'
# "local"

yerd tinker -e - < scripts/backfill.php
```

## Ce qui est affiché {#what-gets-printed}

- Tout ce que le code affiche lui-même (`echo`, `dump()`, `print_r`).
- La valeur de la **dernière expression**, comme dans la REPL Tinker, au format
  `dump()` de Laravel. `User::count()` affiche `42` sans `dump()`. Si la
  dernière instruction n'est pas une expression, comme un `foreach`, aucune
  valeur n'est affichée.

Une exception, une erreur de syntaxe, une erreur PHP ou un `exit(n)` avec un `n`
non nul termine l'exécution avec le code de sortie 1, et le message éventuel est
affiché. Ctrl-C annule l'exécution ; appuyez de nouveau pour ne plus attendre.

Avec [`--json`](./#json-output), rien n'est diffusé au fil de l'eau : `yerd`
attend la fin de l'exécution et affiche la réponse `job_progress` finale, avec
la sortie recueillie dans `log`. Le daemon conserve les 5 000 dernières lignes
d'une exécution : si elle en affiche davantage entre deux interrogations, les
premières sont perdues. Le code de sortie est le même que sans `--json`.

## Fonctionnement {#how-it-runs}

Le daemon lance `php artisan tinker` à la racine du projet du site, avec la
**version de PHP du site** et ses réglages CLI. Le code est transmis à PHP sur
stdin, donc le processus PHP ne l'a jamais dans ses arguments. Avec
`-e '<code>'`, le processus `yerd` lui-même l'a toutefois dans ses arguments
pendant l'exécution ; utilisez `-e -` et passez le code par un pipe s'il ne
doit pas apparaître dans la liste des processus. Une exécution est arrêtée au
bout de 5 minutes, et le code est limité à 256 Ko.

Le projet doit avoir `laravel/tinker`, inclus dans les nouvelles applications
Laravel. S'il manque, l'exécution est refusée avec l'indication
`composer require laravel/tinker`.

::: info Non disponible pour les agents IA
Tinker n'est pas proposé via [MCP](./mcp) : les agents ont déjà un shell, et
exécuter du code par Yerd ouvrirait un nouvel accès. La sortie peut aussi
contenir des valeurs de configuration ou des données utilisateur, c'est pourquoi
le daemon masque aussi les exécutions Tinker à l'outil `job_status` des agents.
:::

L'application de bureau garde les 20 derniers extraits de chaque site dans son
propre stockage, pour les relancer depuis **Historique**. Les extraits sont
stockés en clair : évitez d'y coller des secrets que vous ne voulez pas
conserver. La CLI ne garde pas
d'historique : celui de votre shell contient déjà vos commandes.

<ThemedImage light="/images/site-tinker-history-light.webp" dark="/images/site-tinker-history-dark.webp" alt="Le menu Historique de la boîte de dialogue Tinker ouvert, avec les six extraits les plus récents d'acme-shop, du plus récent au plus ancien" />
