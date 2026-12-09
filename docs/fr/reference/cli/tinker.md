# Tinker

`yerd tinker` exécute une fois du code PHP dans le contexte applicatif d'un site
Laravel, le même contexte que `php artisan tinker`, et affiche le résultat.
L'application de bureau propose le même outil : ouvrez le menu `···` d'un site
Laravel et choisissez **Tinker**.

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

## Ce qui est affiché

- Tout ce que le code affiche lui-même (`echo`, `dump()`, `print_r`).
- La valeur de la **dernière expression**, comme dans la REPL Tinker, au format
  `dump()` de Laravel. `User::count()` affiche `42` sans `dump()`. Si la
  dernière instruction n'est pas une expression, comme un `foreach`, aucune
  valeur n'est affichée.

Une exception, une erreur de syntaxe ou une erreur PHP termine l'exécution avec
le code de sortie 1, et son message est affiché. Ctrl-C annule l'exécution ;
appuyez de nouveau pour ne plus attendre.

## Fonctionnement

Le daemon lance `php artisan tinker` à la racine du projet du site, avec la
**version de PHP du site** et ses réglages CLI. Le code est transmis à PHP sur
stdin et n'apparaît donc jamais dans la liste des processus. Une exécution est
arrêtée au bout de 5 minutes, et le code est limité à 256 Ko.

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
propre stockage, pour les relancer depuis **Historique**. La CLI ne garde pas
d'historique : celui de votre shell contient déjà vos commandes.
