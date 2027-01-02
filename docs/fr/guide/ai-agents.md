# Agents IA {#ai-agents}

Yerd intègre un serveur [MCP](https://modelcontextprotocol.io), afin que les agents de code IA
(Claude Code, Cursor, VS Code Copilot et tout autre outil qui parle le
protocole) puissent piloter directement votre environnement local : lister et créer des sites, définir
les versions de PHP, configurer des proxys, créer des bases de données et lire les e-mails et les dumps que vos
apps produisent.

Il est **désactivé par défaut**. Rien n'est exposé tant que vous ne l'activez pas.

## L'activer {#enable-it}

Ouvrez Yerd → **Réglages** → **Intégrations et sécurité** → **Agents IA (MCP)** et activez
l'interrupteur.

L'interrupteur écrit `mcp_enabled` dans votre configuration ; le démon de Yerd ne fait tourner aucun
serveur pour cela. Chaque session d'agent lance un processus `yerd mcp` éphémère qui
lit le réglage et sert les outils sur ses propres stdin/stdout.

Cela signifie que :

- **L'activer** atteint les sessions d'agent déjà en cours : leur prochain
  appel d'outil passe. Aucun redémarrage nécessaire.
- **Le désactiver** s'applique aux sessions démarrées ensuite. Une session qui utilise déjà
  Yerd continue de fonctionner jusqu'à son redémarrage.

::: warning Pas une frontière de sécurité
L'interrupteur est une commodité, pas un bac à sable. Tout programme qui s'exécute sous votre
utilisateur peut déjà parler au démon de Yerd via son socket : c'est ainsi que fonctionne la
CLI `yerd`. Le désactiver empêche les agents de *découvrir* les outils de Yerd ;
cela n'isole pas Yerd des logiciels locaux.
:::

## Enregistrer Yerd auprès de votre agent {#register-yerd-with-your-agent}

Vous ne le faites qu'une fois. Le binaire `yerd` doit être dans votre `PATH` : sous macOS, utilisez
Réglages → Intégrations et sécurité → **CLI du terminal** → Installer pour l'y placer.
Tant que le serveur MCP est activé, **Connecter un agent** sur la même ligne affiche les
commandes ci-dessous avec des boutons de copie.

Pour Claude Code :

```sh
claude mcp add --scope user yerd -- yerd mcp
```

Pour les agents qui utilisent un fichier de configuration JSON (Cursor, VS Code et la plupart des autres) :

```json
{
  "mcpServers": {
    "yerd": {
      "command": "yerd",
      "args": ["mcp"]
    }
  }
}
```

La carte de l'interface graphique affiche les deux, avec un bouton de copie, une fois le serveur activé.

Pour vérifier que cela fonctionne dans Claude Code, lancez `/mcp` : `yerd` doit apparaître comme
connecté, avec ses outils disponibles.

## Ce que les agents peuvent faire {#what-agents-can-do}

| Domaine | Outils |
| --- | --- |
| Sites | `list_sites`, `create_site`, `link_site`, `park_directory`, `list_parked`, `set_site_php`, `set_site_secure` |
| Domaines | `add_domain`, `remove_domain` |
| Proxys | `add_proxy`, `remove_proxy`, `add_proxy_rule`, `remove_proxy_rule`, `list_proxies` (les cibles doivent être locales) |
| PHP | `list_php`, `list_available_php`, `install_php`, `set_default_php`, `set_php_setting`, `set_xdebug` (active ou désactive Xdebug pour une version, avec des modes et un démarrage always/trigger facultatifs ; omettez `enabled` pour ne changer que les modes ou le démarrage et conserver l'état actuel ; au moins l'un de `enabled`, `modes` ou `start` est requis) |
| Services | `list_services`, `list_databases`, `create_database`, `snapshot_database` (enregistre un [instantané](../reference/cli/db#snapshots) dans le dossier d'instantanés propre à Yerd), `start_service`, `restart_service` |
| Processus de site | `list_site_processes`, `start_site_processes`, `restart_site_process` |
| Worktrees | `list_worktrees`, `add_worktree`, `wait_worktree`, `isolate_worktree_database`, `share_worktree_database`, `remove_worktree` (voir [Worktrees Git](./worktrees)) |
| Journaux | `read_logs` (la fin du journal d'un service, d'un processus de site ou du [journal FPM](../reference/cli/php#fpm-log) d'une version de PHP ; jusqu'à 500 lignes) |
| E-mails | `set_mail_enabled`, `list_mails`, `get_mail` |
| Dumps | `set_dumps_enabled` (active ou désactive globalement la capture par l'extension ; l'enregistrement par site s'active dans [Insights](./laravel-dumps)), `dumps_status`, `list_dumps` |
| Insights | `insights_requests` (requêtes enregistrées d'un site, les plus récentes ou les plus lentes d'abord), `get_insights_request` (requêtes SQL, dumps et logs d'une requête) |
| Santé | `status`, `diagnose`, `job_status` |

### Ce que les agents ne peuvent pas faire {#what-agents-cannot-do}

Il y a **un seul outil destructeur**, `remove_worktree`, décrit ci-dessous. En
dehors de cela, un agent peut créer et configurer, mais il ne peut pas supprimer une base de données, désinstaller PHP ou un service, délier ou déparquer un site,
effacer vos e-mails, dumps ou données Insights capturés, ni partager publiquement un site via un tunnel.
Il peut démarrer et redémarrer les services et les processus de site, mais pas
les arrêter, ni démarrer ou redémarrer les processus `manual` d'un site : ceux-ci
ne s'exécutent que lorsque vous les lancez.

`remove_worktree` existe pour qu'un agent puisse nettoyer les checkouts dans
lesquels il travaille. Il ne supprime qu'un [worktree git](./worktrees) créé par
Yerd, jamais votre checkout principal ni un worktree que vous avez créé avec
git. Il supprime le dossier du worktree, y compris tout fichier de base de
données SQLite qui s'y trouve, et conserve la branche. Des modifications non
commitées l'arrêtent, sauf si l'agent demande à les abandonner, et la base
propre au worktree est conservée, sauf si l'agent demande à la supprimer. Un
agent ne peut ni réinitialiser ni remplir de nouveau la base de données
existante d'un worktree. L'outil est signalé comme effectuant des modifications,
votre client peut donc vous demander d'abord.

Un agent peut prendre un instantané d'une base de données, mais pas le
restaurer, le supprimer ni le nommer, ni sauvegarder une base vers un chemin de
son choix. Ses instantanés ne sont jamais nommés : ils comptent donc dans le
nombre à conserver par base, et une fois ce nombre atteint, l'instantané sans
nom le plus ancien est supprimé ; vos instantanés nommés ne sont jamais
supprimés.

Chaque outil porte des annotations MCP (lecture seule ou non, destructeur ou non,
accès à Internet ou non), ce qui permet à un client d'exécuter les lectures sans demander tout en
demandant avant une modification.

**À une exception près, rien de ce qu'un agent peut faire n'envoie vos données hors de la machine.**
L'exception est `add_worktree` : il exécute sans demander les scripts Composer et
npm de la branche, comme le fait toujours la [configuration d'un worktree](./worktrees),
et un script peut contacter n'importe quel serveur. Les cibles de proxy sont
limitées à cette machine (`localhost`, `127.0.0.0/8`, `::1`), même si
`yerd proxy add` accepte lui-même n'importe quel hôte. Une règle de proxy faisant pointer un site `.test` vers
un serveur distant amènerait votre navigateur à remettre à ce serveur les cookies et les
jetons du site, via une origine à laquelle votre système fait déjà confiance : un agent ne peut donc pas en créer
une, pour la même raison qu'il ne peut pas ouvrir de tunnel.

Ces deux limites existent parce qu'un agent agit sur ce qu'il lit, et ce qu'il lit peut
être erroné ou malveillant. Utilisez `yerd` ou l'application pour tout ce qui figure dans ces listes, en tant
qu'humain, de façon délibérée.

## Travaux de longue durée {#long-running-work}

`create_site`, `install_php`, `snapshot_database` et les deux outils de base de données des worktrees prennent bien plus de temps qu'un seul appel ; ils lancent donc
une tâche en arrière-plan et renvoient immédiatement un `job_id`. L'agent interroge ensuite
`job_status` avec cet identifiant (en passant le `next_cursor` de chaque interrogation pour n'obtenir que
les nouvelles lignes de journal) jusqu'à ce que `state` indique `succeeded`, `failed` ou `cancelled`. Yerd
l'indique à l'agent dans la description même de l'outil, si bien qu'il gère ce déroulement
lui-même.

`set_xdebug` répond en un seul appel : activer Xdebug
peut d'abord nécessiter de télécharger quelques Mo, c'est pourquoi cet appel peut durer jusqu'à deux minutes
au lieu des dix secondes habituelles. Démarrer ou redémarrer un service ou un
processus de site répond aussi en un seul appel et peut prendre jusqu'à deux
minutes et demie, car le premier démarrage d'une base de données peut être lent ;
les lectures Insights disposent de trente secondes.

`add_worktree` attend la configuration elle-même, jusqu'à cinq minutes sauf si
l'agent demande une autre limite. Si cela ne suffit pas, la configuration se
poursuit et l'agent appelle `wait_worktree`.

Les tâches sont gardées en mémoire. Si le démon redémarre en cours de tâche, l'identifiant disparaît :
l'agent en est informé et invité à vérifier le résultat directement (avec
`list_sites` ou `list_php`) plutôt que de supposer un échec.

## Dépannage {#troubleshooting}

**Le serveur apparaît comme connecté mais chaque outil indique qu'il est désactivé.** L'interrupteur
est désactivé. Activez-le dans Réglages → Intégrations et sécurité ; la session en cours le prend en compte à son
prochain appel.

**Le serveur ne démarre pas / s'affiche en rouge.** L'agent n'a pas pu lancer `yerd mcp`,
presque toujours parce que `yerd` n'est pas dans le `PATH` dont hérite l'agent. Installez la
CLI du terminal (Réglages → Intégrations et sécurité), puis redémarrez l'agent pour qu'il prenne en compte le nouveau
`PATH`.

**Les outils indiquent que le démon ne tourne pas.** Yerd lui-même est arrêté. Ouvrez
l'application Yerd (ou lancez `yerdd`) et réessayez.

## Voir aussi {#see-also}

- [`yerd mcp`](../reference/cli/mcp) : la référence de la commande et son contrat stdio.
- [Worktrees Git](./worktrees) : ce que les outils de worktree mettent en place.
- [Capture des e-mails](./mail) et [Insights](./laravel-dumps) : les fonctionnalités
  derrière les outils mail et dumps.
- [Le démon](./daemon) : ce à quoi les agents parlent réellement.
