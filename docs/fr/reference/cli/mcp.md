# MCP {#mcp}

`yerd mcp` met les outils de Yerd à disposition des agents IA via le [Model
Context Protocol](https://modelcontextprotocol.io). Le [guide Agents
IA](../../guide/ai-agents) explique comment l'activer et l'enregistrer auprès de
votre agent ; cette page est la référence de la commande.

::: info Vous ne l'exécutez pas à la main
Un agent lance `yerd mcp` et dialogue avec lui via le tube. Exécutée dans un
terminal, la commande se contente d'attendre du JSON-RPC sur stdin : ce n'est
utile que pour le débogage.
:::

## Commandes {#commands}

| Commande | Description |
| --- | --- |
| `yerd mcp` | Sert une session MCP sur stdin/stdout jusqu'à ce que le client se déconnecte. |

Enregistrez-la une fois, plutôt que de l'exécuter :

```sh
claude mcp add --scope user yerd -- yerd mcp
```

## `yerd mcp` {#yerd-mcp}

Ne prend aucun argument.

Parle MCP via **stdio** : du JSON-RPC 2.0 délimité par des sauts de ligne en
entrée sur stdin, un message par ligne en sortie sur stdout. Chaque appel
d'outil est transmis au [démon `yerdd`](../../guide/daemon) via le même socket
IPC que le reste de la CLI, donc un agent voit exactement l'état que voient
`yerd` et l'application.

- **stdout ne transporte que le protocole.** Chaque ligne de journal et chaque
  diagnostic vont sur stderr, afin de ne jamais corrompre le flux.
- **Le code de sortie est `0`** lors d'une déconnexion propre (EOF sur stdin),
  ce qui est la façon normale dont une session se termine quand l'agent
  s'arrête.
- **Le démon n'a pas besoin de tourner** au démarrage de la session. Les appels
  d'outils effectués pendant qu'il est arrêté reviennent sous forme de résultats
  en échec expliquant que Yerd doit être démarré, au lieu de mettre fin à la
  session.

### Contrôle d'accès {#gating}

Les outils ne sont servis que lorsque **Agents IA (MCP)** est activé dans les
**Réglages › Intégrations et sécurité** de Yerd (la clé de configuration `mcp_enabled`). Ce verrou est lu
depuis le démon, pas directement depuis le fichier de configuration :

- **Activé** : les outils s'exécutent.
- **Désactivé** : la session se connecte quand même et liste ses outils, et
  chaque appel renvoie un résultat en échec demandant à l'agent de vous
  demander de l'activer. La poignée de main réussit volontairement : un serveur
  qui n'aurait pas démarré semblerait en panne plutôt que désactivé.
- **Inconnu** (le démon était injoignable au démarrage) : la session indique
  qu'elle n'a pas pu vérifier, au lieu d'affirmer que la fonctionnalité est
  désactivée.

Tant qu'une session n'est pas activée, elle revérifie le réglage à chaque appel
d'outil, donc activer l'interrupteur atteint immédiatement un agent en cours.
Une fois qu'une session sert les outils, elle arrête de vérifier : désactiver
l'interrupteur n'interrompt pas le travail en cours et s'applique aux sessions
démarrées ensuite.

### Outils de worktree {#worktree-tools}

| Outil | Ce qu'il fait |
| --- | --- |
| `list_worktrees` | Les worktrees avec leur site, leur adresse, leur branche, leur état et leur base de données, et les bases conservées de ceux qui ont été supprimés. |
| `add_worktree` | Crée un worktree et le configure. Attend la configuration par défaut, jusqu'à `timeout_seconds` (300 si rien n'est indiqué, 1800 au plus). |
| `wait_worktree` | Attend une configuration en cours. |
| `isolate_worktree_database` | Donne à un worktree sa propre base de données, `empty` par défaut. Renvoie un `job_id` à interroger. |
| `share_worktree_database` | Utilise de nouveau la base de données du site principal. Celle du worktree est conservée. Renvoie un `job_id` à interroger. |
| `remove_worktree` | Supprime un worktree créé par Yerd. |

Dépasser le délai est un résultat normal, pas une erreur : `provisioned` ou
`ready` vaut encore false, et l'agent peut appeler `wait_worktree`.

`remove_worktree` est le **seul outil destructeur** : il supprime le dossier du
worktree. Il refuse un worktree que Yerd n'a pas créé, ainsi que des
modifications non commitées sauf si l'agent passe `force`. Il conserve la
branche, et conserve la base de données sauf si l'agent passe `drop_database`.
Un fichier SQLite présent dans le dossier est supprimé avec lui.

Les modes de base de données `reset` et `reseed`, qui remplacent une base
existante, sont refusés via MCP. Quand une base a été conservée pour la branche,
l'agent se voit proposer `reuse` ou `share`.

### Protocole pris en charge {#protocol-support}

| Élément | Valeur |
| --- | --- |
| Transport | stdio (JSON-RPC 2.0 délimité par des sauts de ligne) |
| Révisions du protocole | `2025-11-25` (proposée), `2025-06-18`, `2025-03-26`, `2024-11-05` |
| Capacités | `tools` |
| Méthodes | `initialize`, `ping`, `tools/list`, `tools/call` |

La révision demandée par le client lui est renvoyée lorsque Yerd la prend en
charge ; sinon Yerd propose sa plus récente et le client décide s'il continue.
Les requêtes groupées (tableau JSON) sont rejetées : le regroupement a été
retiré de MCP dans `2025-06-18`, et aucun client stdio n'en envoie.

## Voir aussi {#see-also}

- [Agents IA](../../guide/ai-agents) : activer le serveur, la liste des outils et le dépannage.
- [Worktrees](./worktree) : les mêmes actions depuis un terminal.
- [Contrôle du démon](./daemon) : le démon auquel chaque appel d'outil est transmis.
