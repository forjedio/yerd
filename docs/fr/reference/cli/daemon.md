# Contrôle du démon {#daemon-control}

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd restart daemon` | Redémarre le démon lui-même. | `yerd restart daemon` |
| `yerd daemon install` | Enregistre le démon pour qu'il démarre au boot et le démarre maintenant ([installations sans interface](../../guide/headless) uniquement). | `yerd daemon install` |
| `yerd daemon start` | Démarre le démon enregistré. | `yerd daemon start` |
| `yerd daemon stop` | Arrête le démon en cours d'exécution. | `yerd daemon stop` |

## `restart daemon` {#restart-daemon}

```sh
yerd restart daemon
```

::: warning Attention
`yerd restart daemon` interrompt brièvement tous les sites, ainsi que cette commande elle-même, puisqu'elle est un client du démon qu'elle redémarre.
:::

`yerd update --yes` (voir [Mise à jour automatique](./update)) redémarre aussi le démon, en dernière étape de l'installation d'une nouvelle version de Yerd. Ce redémarrage passe par les mêmes mécanismes de service de l'OS que `restart daemon`, et non par un nouveau processus `yerdd` lancé de zéro.

## `daemon install|start|stop` {#daemon-install-start-stop}

Avec l'application de bureau, c'est l'application qui enregistre et contrôle le démon (voir [Le démon](../../guide/daemon) pour la façon dont `yerdd` est lancé et supervisé, et la [page du binaire yerdd](/developer/binaries/yerdd) pour les détails internes). Une [installation sans interface](../../guide/headless) n'a pas d'application, ces trois commandes locales font donc le même travail. Elles ne dialoguent pas avec le démon et fonctionnent donc pendant qu'il est arrêté.

```sh
# Linux: as your user, never with sudo
yerd daemon install
yerd daemon stop
yerd daemon start

# macOS: install and start need root (the job is a system LaunchDaemon)
sudo ~/.yerd/bin/yerd daemon install
yerd daemon stop
sudo ~/.yerd/bin/yerd daemon start
```

| Verbe | Linux | macOS |
| --- | --- | --- |
| `install` | Écrit l'unité utilisateur systemd `yerd.service` (sous `$XDG_CONFIG_HOME/systemd/user`, ou `~/.config/systemd/user`), exécute `systemctl --user enable --now yerd` et active le lingering pour qu'il démarre au boot sans session ouverte. Arrête d'abord un `yerdd` lancé à la main, et le relance si l'enregistrement de l'unité échoue. Refuse sous `sudo`. Quand la configuration du système fournit `/etc/systemd/user/yerd.service`, n'écrit aucune unité utilisateur : supprime celle que Yerd avait écrite auparavant, puis active et démarre l'unité système. Une unité que vous avez modifiée est conservée et, comme elle masque l'unité système, c'est elle qui est activée et démarrée (voir [Une unité fournie par la configuration du système](../../guide/daemon#a-unit-from-the-system-configuration)). | À exécuter avec `sudo`. Fait écrire par `yerd-helper` `/Library/LaunchDaemons/dev.yerd.daemon.plist` (appartenant à root, `UserName` = vous) et le charge, pour qu'il démarre maintenant et au boot sous votre utilisateur. Refuse tant qu'un `yerdd` lancé à la main tourne. |
| `start` | Démarre le service utilisateur `yerd`. | À exécuter avec `sudo` : recharge le LaunchDaemon, ce qui le démarre. Refuse si la tâche enregistrée exécute un autre `yerdd` ou un autre compte, plutôt que d'en prendre le contrôle. Sans `sudo` et avant `install`, refuse et vous renvoie vers `sudo <path>/yerd daemon install`. |
| `stop` | Arrête le démon. Il reste arrêté jusqu'à ce qu'il soit démarré ou jusqu'au prochain boot. | Idem. À exécuter sans `sudo`. |

Utilisez le chemin absolu avec `sudo` : son `secure_path` n'inclut pas `~/.yerd/bin`.

`yerd daemon install` ne s'exécute que depuis une installation sans interface (une installation avec un `yerd-install-receipt` à côté des binaires). Elle refuse, sans rien modifier, lorsque :

- le `yerd` que vous avez lancé appartient à l'application de bureau, qui gère elle-même le démon ;
- l'application de bureau (dans `/Applications` ou `~/Applications`), ou l'enregistrement de son démon (un agent launchd chargé ou son plist), est présent ;
- sous macOS, le LaunchDaemon est déjà enregistré pour un autre compte ;
- sous Linux, `yerd.service` existe déjà dans votre répertoire d'unités et exécute un autre `yerdd`, ou n'a pas été écrit par Yerd (une unité écrite par Yerd est plutôt supprimée quand la configuration du système fournit l'unité) ;
- sous Linux, le chemin d'installation contient des espaces, `%`, `$`, des guillemets ou des barres obliques inverses (le `ExecStart=` de systemd le réécrirait) : réinstallez alors avec `YERD_INSTALL_DIR` défini sur un chemin simple ;
- sous Linux, aucun gestionnaire utilisateur systemd n'est joignable ou le répertoire des unités n'est pas accessible en écriture. Ces points sont vérifiés avant l'arrêt d'un démon en cours, qui continue donc de tourner.

Il n'y a pas de `daemon uninstall` : [`yerd uninstall`](./uninstall) retire l'enregistrement avec tout le reste.

| Code de sortie | Signification |
| --- | --- |
| `0` | Terminé. |
| `1` | Le gestionnaire de services a échoué. Un échec de `yerd-helper` (macOS) sort avec le code propre au helper. |
| `64` | `stop` (ou `start` sous Linux) a été exécuté sous `sudo`. |
| `75` | Le démon ne s'est pas arrêté à temps (`stop`, ou le démon lancé à la main qu'`install` arrête sous Linux). |
| `77` | Nécessite root (`install`/`start` sous macOS sans `sudo`), ou ne doit pas être root (`install` sous Linux avec `sudo`). |
| `78` | Ce n'est pas une installation sans interface, une installation ou un enregistrement de l'application de bureau gêne, la tâche macOS appartient à une autre installation ou à un autre compte, aucune tâche n'est encore enregistrée (`start` sous macOS), ou l'enregistrement Linux ne peut pas se faire (un caractère non pris en charge dans le chemin, aucun gestionnaire utilisateur systemd, répertoire des unités non accessible en écriture). |
