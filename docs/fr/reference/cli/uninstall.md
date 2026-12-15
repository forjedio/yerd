# Désinstallation {#uninstall}

`uninstall` a deux formes : retirer un seul **composant**, ou retirer **yerd lui-même**.

| Commande | Description |
| --- | --- |
| `yerd uninstall php <VERSION>` | Désinstalle une version de PHP (supprime ses fichiers ; bloqué si un site l'utilise). Voir [PHP](./php). |
| `yerd uninstall tool <ID>` | Désinstalle un outil de développement (`composer`, `node`, `bun`, `pnpm`, `laravel`, `wp-cli`, `cloudflared`, `ngrok`, `zrok`). `cloudflared` est refusé tant qu'un tunnel tourne et conserve votre connexion Cloudflare et vos tunnels. Voir [Outils](./tooling). |
| `yerd uninstall` | **Désinstallation complète** : retire entièrement yerd de cette machine. |
| `yerd uninstall --yes`, `-y` | Désinstallation complète sans demande de confirmation (pour les scripts / l'application de bureau). |

Les formes par composant (`php` / `tool`) passent par le démon et sont documentées sur leurs propres pages. Le reste de cette page traite du **`yerd uninstall` seul**, la désinstallation complète.

## Désinstallation complète {#full-uninstall}

`yerd uninstall` sans sous-commande retire tout ce que yerd a installé sur la machine. Elle est **locale** (elle ne passe pas par le démon, qu'elle arrête dans le cadre du démontage) et elle **demande une confirmation** avant de toucher à quoi que ce soit.

```sh
sudo yerd uninstall          # recommended: also reverts the elevate system changes
yerd uninstall               # without root: removes everything except the elevate changes
yerd uninstall --yes         # skip the prompt (non-interactive)
```

Elle retire, dans l'ordre :

1. **Les modifications système d'[`elevate`](./elevation)** : l'autorité de certification dans le magasin de confiance système, chaque entrée de résolveur DNS de Yerd (celle du TLD configuré, plus toute entrée laissée pour un TLD antérieur) et (macOS) les redirecteurs de ports launchd, ainsi que toute ancienne redirection `pf` laissée par une version antérieure de Yerd. **Root uniquement** : voir [L'exécuter avec `sudo`](#run-it-with-sudo).
2. **Le démon** : arrête et désactive le service utilisateur (systemd `--user` / launchd) et termine le `yerdd` en cours (qui arrête à son tour ses pools PHP-FPM et les services gérés).
3. **L'entrée PATH** : retire le bloc yerd de vos fichiers de démarrage du shell (le même bloc que gère [`yerd path`](./tooling)).
4. **Configuration, données et cache** : la configuration `yerd.toml`, les versions de PHP installées, les outils de développement, les téléchargements, l'autorité de certification locale et le répertoire du socket d'exécution.
5. **Les binaires** : `yerd`, `yerdd`, `yerd-helper` et (macOS) `yerd-forward`. Une installation par paquet est laissée à votre gestionnaire de paquets (`sudo apt purge yerd` sous Debian/Ubuntu, `sudo pacman -R yerd` sous Arch, `sudo dnf remove yerd` sous Fedora) : yerd ne supprime jamais avec `rm` des fichiers gérés par un paquet.

Ce qui ne peut pas être retiré automatiquement est listé à la fin comme reste à traiter manuellement.

## Installations sans interface {#headless-installs}

Pour une [installation sans interface](../../guide/headless), exécutez-la avec le chemin absolu, car `sudo` ne trouvera pas `~/.yerd/bin` dans son `PATH` :

```sh
sudo ~/.yerd/bin/yerd uninstall
```

En plus des étapes ci-dessus :

- **macOS :** sous `sudo`, le helper retire d'abord le LaunchDaemon de démarrage que `yerd daemon install` a enregistré (`system/dev.yerd.daemon`, `/Library/LaunchDaemons/dev.yerd.daemon.plist`). Si cela échoue, la désinstallation s'arrête là (sortie `1`) sans rien retirer d'autre, afin que le helper reste disponible pour réessayer. Sans root, elle ne peut pas retirer la tâche, et launchd relancerait un démon tué, donc `yerd uninstall` refuse d'emblée (sortie `77`, rien de modifié) et vous demande d'exécuter `sudo <path>/yerd uninstall`.
- **Linux :** l'unité utilisateur systemd `yerd` est arrêtée, désactivée et supprimée comme celle de l'application de bureau, depuis l'emplacement d'où systemd l'a chargée (demandé avant de la désactiver, afin qu'un `$XDG_CONFIG_HOME` personnalisé soit trouvé même sous `sudo`), `$XDG_CONFIG_HOME/systemd/user` (s'il est défini) et `~/.config/systemd/user`. Un fichier d'unité qui ne peut pas être supprimé est listé dans le récapitulatif. Le lingering reste activé, car d'autres services utilisateur peuvent en dépendre ; la commande vous le rappelle, et `sudo loginctl disable-linger <user>` le désactive.
- Le `yerd-install-receipt` est supprimé avec les binaires, ainsi que tout autre fichier `yerd-*` ajouté là par une mise à jour ultérieure, de même que le répertoire d'installation (`~/.yerd/bin`) une fois vide. Les fichiers sans le préfixe `yerd-` sont laissés tels quels, donc un `YERD_INSTALL_DIR` partagé conserve vos propres fichiers.

## L'exécuter avec `sudo` {#run-it-with-sudo}

Les modifications d'`elevate` (magasin de confiance, résolveur, ports) nécessitent root pour être annulées, et elles **ne peuvent plus l'être une fois yerd désinstallé**, car le binaire `yerd-helper` a disparu. Donc :

- **`sudo yerd uninstall`** annule ces modifications système, puis retire tout le reste (résolu pour votre utilisateur réel, même sous `sudo`).
- **`yerd uninstall`** (sans root) affiche un avertissement clair, liste les commandes manuelles exactes pour annuler plus tard les modifications système, puis retire tout le reste.

::: tip Annulez d'abord l'élévation, ou utilisez simplement sudo
Si vous avez commencé sans root, le plus simple est d'exécuter `sudo yerd uninstall` pour que les modifications de confiance, de résolveur et de ports soient nettoyées automatiquement. Sinon, suivez les étapes manuelles affichées (elles incluent votre TLD et l'empreinte de l'autorité de certification, pour que l'autorité restante reste identifiable). Voir [Élévation et privilèges](../../guide/elevation).
:::

## Confirmation et usage non interactif {#confirmation-non-interactive-use}

Une confirmation vous est demandée avant toute suppression. Passez `--yes` (`-y`) pour ignorer la demande dans les scripts. Sans TTY et sans `--yes`, la commande refuse plutôt que de tout détruire en silence.

## Plateformes prises en charge {#platform-support}

La désinstallation complète est prise en charge sous **macOS** et **Linux**. L'application de bureau elle-même (le `.app` / `.deb` / `.pkg.tar.zst` / `.rpm`) se retire de la manière habituelle pour votre plateforme : glisser dans la Corbeille sous macOS, ou `sudo apt purge yerd` (Debian/Ubuntu) / `sudo pacman -R yerd` (Arch) / `sudo dnf remove yerd` (Fedora) sous Linux.

## Voir aussi {#see-also}

- [Élévation](./elevation) : les modifications `elevate` / `unelevate` que la désinstallation complète annule sous `sudo`.
- [PHP](./php) et [Outils](./tooling) : les formes par composant `uninstall php` / `uninstall tool`.
- [Premiers pas → Désinstallation](../../guide/getting-started#uninstall).
