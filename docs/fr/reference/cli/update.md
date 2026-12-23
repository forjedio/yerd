# Mise à jour automatique {#self-update}

La commande `yerd update` seule (sans sous-commande) recherche, et installe
éventuellement, une version plus récente de Yerd lui-même. `yerd update php`
est une commande différente qui met à jour une version de PHP installée : voir
[PHP](./php).

| Commande | Description |
| --- | --- |
| `yerd update` | Recherche une version plus récente de Yerd sur votre canal configuré et la signale. N'installe rien. |
| `yerd update --yes` | Recherche, puis télécharge, vérifie et installe la mise à jour, et redémarre le démon. |
| `yerd update --edge` / `--stable` | Recherche (ou, avec `--yes`, applique) sur le canal edge ou stable pour cette exécution. |
| `yerd update --edge --yes` / `--stable --yes` | Enregistre en plus le canal indiqué comme canal par défaut. |
| `yerd update --yes --force` | Autorise une rétrogradation (par exemple revenir d'une préversion plus récente à stable). |

```sh
yerd update                    # check only, using your saved channel
yerd update --edge              # check against edge, without changing your saved channel
yerd update --yes               # check and install on your saved channel
yerd update --edge --yes        # switch to (and install from) the edge channel
```

## Canaux {#channels}

Yerd propose deux canaux de publication, enregistrés sous `update_channel` dans
[`yerd.toml`](../configuration) (`"stable"` par défaut) :

- **`stable`** : la version publiée la plus élevée qui n'est pas une préversion.
- **`edge`** : la version publiée la plus élevée, préversions et versions
  candidates comprises.

`--edge`/`--stable` remplacent le canal enregistré **pour cette invocation
uniquement**. Ajoutez `--yes` et ce choix devient aussi le nouveau canal par
défaut enregistré ; une exécution de simple vérification (sans `--yes`) ne
touche jamais à votre préférence enregistrée, mais rappelle qu'elle affiche un
canal différent de celui qui sera utilisé la prochaine fois.

Le canal stable n'installe jamais de **rétrogradation** : si vous utilisez une
préversion déjà plus récente que la dernière version stable,
`yerd update --yes` (sans `--edge`) indique que vous êtes en avance sur stable
et ne change rien. `--force` (qui nécessite `--yes`) est l'échappatoire pour ce
cas, mais la rétrogradation automatique n'est pas encore implémentée :
actuellement, la commande se contente de le dire.

## Ce que fait `--yes` {#what-yes-does}

1. Enregistre le canal choisi, si `--edge`/`--stable` a été fourni.
2. Demande au démon de vérifier le canal (`yerd_ipc::Request::CheckUpdate`).
   Si rien n'est disponible, il le signale et sort avec `0` : aucun
   téléchargement n'a lieu.
   Si les données du serveur de mise à jour ne correspondent pas à leur
   signature (par exemple un nœud du CDN qui n'a pas encore reçu une version),
   il indique qu'il n'a pas pu vérifier les informations de mise à jour et sort
   avec `1` sans rien télécharger. Réessayez dans quelques minutes.
3. Sinon, demande au démon de télécharger et de vérifier l'artefact de la
   version cible (`Request::StageUpdate`) : le démon récupère le fichier propre
   à la plateforme (`.app.tar.gz` sous macOS, `.deb`/`.pkg.tar.zst`/`.rpm` sous
   Linux, ou le `.headless.tar.gz` pour une [installation sans
   interface](../../guide/headless)), compare son SHA-256 au manifeste
   `SHA256SUMS` de la version, et vérifie une signature minisign détachée (le
   fichier `<artifact>.minisig`, avec un ancien `<artifact>.sig` accepté en
   repli) avec une clé publique intégrée.
4. Revérifie la signature une seconde fois localement (pour fermer la fenêtre
   entre la vérification du démon et l'installation), puis installe l'artefact
   et redémarre le démon pour qu'il revienne sur la nouvelle version.

`--yes` n'est pas compatible avec `--json` : l'application de la mise à jour
produit une sortie de progression interactive, pas une réponse structurée
unique.

::: warning Où Yerd doit se trouver
Sous macOS, l'application de bureau ne se met à jour elle-même que lorsqu'elle
est installée dans `/Applications/Yerd.app` et que cet emplacement vous est
accessible en écriture. Les installations ailleurs (par exemple une version de
développement) sont rejetées avec une erreur claire plutôt que d'échouer en
silence. Une [installation sans interface](#headless-installs) n'a pas de
bundle d'application et met à jour ses binaires sur place, où que vous les ayez
installés.
:::

## Installations sans interface {#headless-installs}

Une [installation sans interface](../../guide/headless) se reconnaît au fichier
`yerd-install-receipt` placé à côté de ses binaires. Le démon le lit et prépare
l'archive sans interface pour votre plateforme
(`Yerd_<OS>_<Arch>_v<ver>.headless.tar.gz`) au lieu du paquet de l'application
de bureau, avec les mêmes vérifications SHA-256 et minisign. La CLI ensuite :

1. Prend le verrou de mise à jour du répertoire d'installation (une seconde
   mise à jour lancée en même temps s'arrête sans rien modifier), copie
   l'archive dans un répertoire de préparation à l'intérieur de votre
   répertoire d'installation, revérifie la signature de la copie, puis
   décompresse cette copie. Elle vérifie ensuite que le résultat contient les
   fichiers requis (`yerd`, `yerdd`, `yerd-helper`, `yerd-forward` sous macOS,
   et un reçu indiquant `headless`). Les fichiers supplémentaires ajoutés par
   une version plus récente sont acceptés et installés aussi, à condition que
   chacun soit un fichier ordinaire placé directement dans `yerd/`, nommé
   `yerd-` suivi d'au moins un autre caractère, n'utilisant que des lettres
   ASCII, des chiffres, `.`, `_` et `-`, et ne contenant pas `.yerd-old-`
   (réservé aux sauvegardes). Tout le reste (liens symboliques, répertoires,
   noms cachés ou imbriqués, autres caractères) fait rejeter l'archive entière.
2. Remplace chaque fichier par un renommage atomique, en gardant une sauvegarde
   jusqu'à ce que tous les fichiers soient en place ; si une étape échoue, les
   fichiers déjà remplacés sont restaurés et ceux nouvellement ajoutés
   supprimés. Si une restauration échoue elle-même, l'erreur le signale et
   nomme les fichiers de sauvegarde laissés sur le disque.
3. Redémarre le démon : sous Linux via le service utilisateur systemd `yerd`
   (ou un repli arrêt/démarrage), sous macOS par un redémarrage sur place,
   comme `yerd restart daemon`, puisque le LaunchDaemon système ne peut pas
   être redémarré sans root. Si le démon ne tourne pas, la nouvelle version
   démarre avec lui la prochaine fois. Si le redémarrage échoue, la commande
   sort avec `1` et indique que les nouveaux fichiers sont installés (rien
   n'est annulé) ; exécutez `yerd restart daemon` pour les charger.

Aucun `sudo` n'est nécessaire : le répertoire d'installation vous appartient.
Sous Linux, remplacer `yerdd` lui fait perdre sa capacité sur les ports. Si
vous utilisez les ports 80/443, exécutez ensuite
`sudo ~/.yerd/bin/yerd elevate ports` puis `~/.yerd/bin/yerd restart daemon` :
la capacité ne s'applique qu'au prochain démarrage de `yerdd`. Si vous avez
installé ailleurs avec `YERD_INSTALL_DIR`, utilisez le `yerd` de ce répertoire
dans les deux commandes. L'outil de mise à jour affiche les deux commandes avec
le chemin de votre installation lorsque `yerdd` avait la capacité, ou lorsque
`getcap` ne peut pas le déterminer.

La CLI refuse aussi, avant de modifier quoi que ce soit, lorsque le démon
appartient à une autre installation sans interface que le `yerd` que vous avez
lancé : soit le démon en cours signale un autre répertoire avec la mise à jour
préparée, soit le service du démon enregistré (le `ExecStart=` de l'unité
systemd, ou le programme du LaunchDaemon macOS) exécute un `yerdd` depuis un
autre répertoire. Mettre à jour les fichiers de cette installation laisserait
ce démon sur son ancienne version.

Sous Linux, une unité dans `~/.config/systemd/user` est le service enregistré,
puisqu'elle masque celle que fournit la configuration du système. Sans elle, la
vérification utilise `/etc/systemd/user/yerd.service` à travers la commande que
systemd a chargée (`systemctl --user show yerd`), si bien qu'un fichier drop-in
qui remplace `ExecStart=` est pris en compte. Un chemin enregistré qui est un
lien symbolique vers le `yerdd` de cette installation est accepté. L'unité du
système n'est pas vérifiée quand aucun gestionnaire utilisateur systemd ne
répond, ou quand sa commande n'est pas un simple chemin vers `yerdd` (un
lanceur comme `env`), car il n'y a rien à comparer.

La CLI refuse d'appliquer une mise à jour destinée à l'autre type
d'installation : un `yerd` de l'application de bureau qui dialogue avec un
démon sans interface est invité à exécuter le `yerd update --yes` de
l'installation sans interface, et un `yerd` sans interface qui dialogue avec le
démon de l'application de bureau est invité à utiliser l'outil de mise à jour
de l'application. Sous Linux, les chemins par paquet (`dpkg`/`pacman`/`rpm`)
refusent aussi de s'exécuter si `yerd` lui-même ne se trouve pas là où un
paquet le place : `/usr/bin/yerd`, ou le repli `/usr/lib/<dir>/yerd` du paquet
Debian. Une installation par archive ne fait jamais intervenir le paquet de
bureau. Un reçu que Yerd ne peut pas lire ou ne reconnaît pas est une erreur,
pas un repli : réinstallez avec le [script
d'installation](../../guide/headless#install).

## Plateformes prises en charge {#platform-support}

| Plateforme | Mécanisme d'installation |
| --- | --- |
| macOS (Apple Silicon) | Extrait le `.app.tar.gz`, le place dans `/Applications` et redémarre le démon via `launchctl kickstart -k`. |
| Linux (version `.deb`) | Réinstalle via `dpkg -i`, élevé avec `pkexec` si nécessaire ; redémarre le démon via `systemctl --user restart` (ou un repli arrêt/démarrage sans instance utilisateur systemd). |
| Linux (version Arch `.pkg.tar.zst`) | Réinstalle via `pacman -U`, avec la même élévation et le même redémarrage que la version `.deb`. |
| Linux (version Fedora `.rpm`) | Réinstalle via `rpm -U --oldpackage`, avec la même élévation et le même redémarrage que la version `.deb`. |
| Installation sans interface (Linux x86-64/arm64, macOS Apple Silicon) | Remplace sur place les binaires depuis le `.headless.tar.gz`, sans élévation ; redémarre le démon comme décrit [plus haut](#headless-installs). |
| macOS Intel, autres plateformes | Aucun artefact de mise à jour n'est publié ; `yerd update` indique que rien n'est disponible. |

## Voir aussi {#see-also}

- [PHP](./php) : la commande sans rapport `yerd update php [VERSION]`.
- [Référence de configuration](../configuration) : la clé enregistrée `update_channel`.
- [yerd-update](/developer/crates/yerd-update) : la logique de résolution des canaux et de sélection/vérification des artefacts.
- [yerd-service-ctl](/developer/crates/yerd-service-ctl) : l'étape de redémarrage du démon lors de l'application.
- [Contrôle du démon](./daemon) : la commande distincte `yerd restart daemon`.
