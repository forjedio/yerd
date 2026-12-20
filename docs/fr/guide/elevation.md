# Élévation et privilèges {#elevation-privileges}

Yerd fonctionne sans root par conception. Le démon (`yerdd`), la CLI (`yerd`) et l'application de bureau s'exécutent tous sous votre utilisateur habituel. Une seule étape nécessite des droits d'administrateur : une configuration unique qui relie Yerd à trois sous-systèmes du système d'exploitation auxquels votre compte ne peut pas toucher seul. Tout le reste (parquer des sites, changer de version de PHP, sécuriser un site, redémarrer un pool) s'exécute sans privilèges.

## Pourquoi l'élévation est nécessaire {#why-elevation-is-needed}

Trois opérations sont impossibles pour un utilisateur non privilégié, quel que soit le système :

1. **Approuver l'AC locale.** Yerd émet des certificats par site à partir d'une AC locale. Pour que le navigateur affiche un cadenas, cette AC doit entrer dans le magasin de confiance du système, qui appartient à root.
2. **Configurer le résolveur du système.** Diriger `*.test` vers le répondeur DNS de Yerd implique de modifier la configuration du résolveur sous `/etc` (`/etc/resolver/<tld>` sur macOS, ou des fragments systemd-resolved/NetworkManager appartenant à Yerd sur Linux).
3. **Écouter sur les ports 80 et 443.** Ce sont des ports privilégiés ; un processus non privilégié ne peut pas s'y attacher sans aide.

Herd et Valet exigent les mêmes étapes d'administration pour les mêmes raisons.

::: tip Vous n'êtes pas obligé d'élever
Sautez la configuration et Yerd fonctionne quand même : il se replie sur les [ports sans root `8080`/`8443`](#the-rootless-fallback) et sert via `http://...:8080` (ou vous approuvez l'AC vous-même). L'élévation vous offre le confort de « taper simplement l'URL », pas les fonctionnalités de base.
:::

## La commande unique {#the-one-command}

Exécutez-la une fois pour profiter de l'expérience complète. C'est la seule commande Yerd qui nécessite root (une [installation sans interface](./headless) sur macOS exécute aussi `yerd daemon install` avec `sudo`, une seule fois) :

```sh
sudo yerd elevate
```

Sans sous-commande, `elevate` effectue les trois étapes dans l'ordre (confiance, résolveur, ports). Chacune s'exécute indépendamment : un échec ou un saut dans l'une n'interrompt pas les autres.

Vous pouvez aussi lancer une étape à la fois :

```sh
sudo yerd elevate trust       # add the local CA to the system trust store
sudo yerd elevate resolver    # route *.test to yerd's DNS responder
sudo yerd elevate ports       # allow the daemon to serve on 80/443
```

::: tip Installations sans interface : utilisez le chemin absolu
`sudo` remplace `PATH` par un `secure_path` fixe, qui n'inclut pas le `~/.yerd/bin` d'une [installation sans interface](./headless) ; `sudo yerd ...` signale donc `command not found`. Donnez plutôt le chemin complet, pour chaque commande `sudo` de cette page :

```sh
sudo ~/.yerd/bin/yerd elevate
```
:::

L'élévation du résolveur vérifie d'abord l'état DNS du démon. Si Yerd n'a pas
pu s'attacher à son port DNS configuré, la commande s'arrête avant de modifier
les fichiers du résolveur du système et indique le port à libérer (ou à
changer) ; redémarrez Yerd après correction, puis réessayez.

| Cible | Ce qu'elle configure |
|---|---|
| `trust` | Ajoute l'AC locale de Yerd au magasin de confiance du système. |
| `resolver` | Dirige les requêtes `*.<tld>` (par ex. `*.test`) vers le répondeur DNS de Yerd. |
| `ports` | Permet au démon de servir sur les ports privilégiés 80/443. |

::: tip Ou utilisez l'interface graphique
La page **Diagnostic** de l'application de bureau fait exactement la même chose :
un bouton **Corriger** par ligne (approbation de l'AC, résolveur `.test`, ports
privilégiés) lance le même assistant `yerd elevate` derrière une invite du
système, et une fois une ligne configurée, un bouton **Révoquer** l'annule.
:::

<ThemedImage light="/images/doctor-permissions-light.webp" dark="/images/doctor-permissions-dark.webp" alt="Les Autorisations système de la page Diagnostic : l'AC locale et le résolveur .test pas encore accordés, avec Corriger et Tout corriger" />

Annulez n'importe quelle partie avec `unelevate`, avec les mêmes cibles :

```sh
sudo yerd unelevate           # revert everything elevate configured
sudo yerd unelevate trust     # remove the CA from the system trust store
sudo yerd unelevate resolver  # restore the prior resolver (macOS) / remove the route
```

::: tip Unelevate restaure votre résolveur précédent
Sur macOS, si `elevate resolver` a remplacé un `/etc/resolver/<tld>` existant (un reste de Valet ou de Herd), il en a fait une sauvegarde. `unelevate resolver` **restaure cette sauvegarde**, ce qui remet le DNS dans son état d'avant Yerd, puis supprime les sauvegardes ; sans sauvegarde, il supprime simplement le fichier de Yerd. Sur Linux, il supprime les fragments systemd-resolved et NetworkManager du TLD, en conservant le commutateur NetworkManager partagé tant qu'un autre TLD de Yerd l'utilise encore. `unelevate ports` n'est réversible que sur macOS (voir [Ports](#ports)).
:::

::: tip Supprimer complètement yerd
`sudo yerd uninstall` exécute ce même `unelevate` (les trois cibles) dans le cadre d'une suppression complète, puis supprime le démon, la configuration, les données et les binaires. Lancez-le **avec `sudo`** pour que les modifications de confiance, de résolveur et de ports soient annulées : elles ne peuvent plus l'être une fois le binaire `yerd-helper` disparu. Consultez la [référence de désinstallation](../reference/cli/uninstall).
:::

::: info L'assistant ne retire que sa propre AC
`unelevate trust` (et la désinstallation complète) demandent à `yerd-helper` de retirer une AC du magasin de confiance du système **par empreinte**. Avant de supprimer, l'assistant confirme que le certificat correspondant est bien celui de Yerd (son CN de sujet est `Yerd Local CA`) : une empreinte erronée ou égarée ne peut donc jamais amener l'assistant privilégié à supprimer une racine de confiance sans rapport. S'il ne peut pas confirmer qu'il en est propriétaire, il refuse et laisse le certificat en place.
:::

::: warning Démarrez d'abord le démon
`elevate` lit des informations auprès de votre démon en cours d'exécution, via le socket propre à l'utilisateur (chemin et empreinte de l'AC, TLD, adresse DNS, ports sans root). S'il ne tourne pas, vous verrez `start the yerd daemon first, then re-run`. Démarrez `yerdd` sous votre utilisateur, puis relancez `sudo yerd elevate`.
:::

## Ce que fait chaque cible, selon le système {#what-each-target-does-per-os}

Les mécanismes diffèrent selon la plateforme ; l'intention est identique.

### Confiance {#trust}

Le certificat de l'AC est ajouté au magasin du système, puis le magasin est actualisé :

- **macOS :** ajouté à `/Library/Keychains/System.keychain` comme racine de confiance (`security add-trusted-cert ... -r trustRoot`).
- **Linux :** copié dans le répertoire d'ancres de la distribution, puis le magasin est reconstruit :
  - `/usr/local/share/ca-certificates` puis `update-ca-certificates` (Debian/Ubuntu)
  - `/etc/pki/ca-trust/source/anchors` puis `update-ca-trust extract` (RHEL/Fedora)
  - `/etc/ca-certificates/trust-source/anchors` puis `trust extract-compat` (Arch)

`elevate trust` met ensuite aussi à jour vos **navigateurs**. Sur Linux (et pour
Firefox sur macOS), les navigateurs de la famille Chromium (Brave, Chrome,
Chromium, Edge) et Firefox conservent leur **propre** magasin de certificats par
utilisateur (NSS) et ignorent le magasin système ci-dessus : l'étape du magasin
système ne leur suffit donc pas. Yerd ajoute l'AC à `~/.pki/nssdb` (partagé par
la famille Chromium) et à chaque profil Firefox, y compris les copies Snap et
Flatpak. Cette étape s'exécute sans privilèges, sous votre utilisateur, afin que
les magasins des navigateurs restent votre propriété.

::: warning Les navigateurs ont besoin de `certutil`
La mise à jour des magasins des navigateurs nécessite `certutil`, qui **n'est
pas installé par défaut** sur de nombreuses distributions. Si Yerd le signale
comme manquant (et que `yerd doctor` avertit `CaNotTrustedByBrowsers`),
installez-le et relancez `sudo yerd elevate trust` :

- Debian/Ubuntu/Zorin : `sudo apt install libnss3-tools`
- Fedora : `sudo dnf install nss-tools`
- Arch : `sudo pacman -S nss`
- macOS (nécessaire seulement pour Firefox ; Safari/Chrome/Brave utilisent le trousseau) : `brew install nss`

Un navigateur fraîchement installé et jamais lancé n'a pas encore de magasin ;
lancez-le une fois, puis relancez `sudo yerd elevate trust`.
:::

Consultez [HTTPS et certificats](./https) pour la façon dont l'AC et les certificats feuilles sont générés.

### Résolveur {#resolver}

- **macOS :** écrit `/etc/resolver/<tld>` pointant vers l'adresse DNS de Yerd, pris en compte à la requête suivante (sans redémarrage). Un fichier existant est d'abord sauvegardé, et `unelevate resolver` restaure cette sauvegarde.
- **Linux :** privilégie un drop-in `systemd-resolved`. Lorsque `/etc/resolv.conf` identifie avec certitude NetworkManager comme son générateur, Yerd peut à la place activer le plugin dnsmasq de NetworkManager et ajouter une règle de transfert par TLD ; cela nécessite `dnsmasq` et `nmcli`. Les autres configurations de résolveur sont ignorées, et Yerd ne modifie jamais directement `/etc/resolv.conf`.

Consultez [DNS et domaines .test](./dns) pour le modèle de résolution.

### Ports {#ports}

C'est ici que les plateformes divergent le plus.

- **Linux :** accorde `cap_net_bind_service=+ep` au binaire `yerdd` (`setcap`). Le démon non privilégié peut alors écouter directement sur 80/443. Redémarrez le démon (sous votre utilisateur) pour que cela prenne effet.

  ::: warning setcap est réinitialisé par les mises à jour
  La capacité est attachée au fichier binaire ; remplacer ce fichier (lors d'une mise à jour de paquet) l'efface donc. Les paquets Linux la réappliquent à chaque mise à jour (le post-install du `.deb` et le scriptlet `.install` du paquet Arch) ; les autres méthodes d'installation nécessitent de relancer `sudo yerd elevate ports` après la mise à jour. Cela inclut une [installation sans interface](./headless) : `yerd update --yes` met en place un nouveau `yerdd` sans root, si bien que le démon revient à `8080`/`8443` jusqu'à ce que vous relanciez `sudo ~/.yerd/bin/yerd elevate ports` (l'outil de mise à jour affiche la commande). Si `/home` est monté avec `nosuid`, le noyau ignore complètement la capacité ; consultez la page sur l'installation sans interface. Il n'existe pas d'annulation propre : `sudo yerd unelevate ports` se contente donc d'afficher la commande manuelle (`sudo setcap -r <path-to-yerdd>`).
  :::

- **macOS :** pas de `setcap`. L'assistant installe deux LaunchDaemons appartenant à root dans `/Library/LaunchDaemons`, `dev.yerd.forward.http` et `dev.yerd.forward.https`, dont les sockets font écouter **launchd** sur `127.0.0.1:80` et `127.0.0.1:443`. À la première connexion, launchd démarre `yerd-forward` (un minuscule relais livré dans `Yerd.app/Contents/MacOS/` à côté de `yerd-helper`) **sous votre utilisateur, jamais en root**, et lui transmet le socket d'écoute. Le relais transmet chaque connexion aux ports sans root sur lesquels le démon écoute déjà (`8080`/`8443` par défaut). Le démon garde ses ports hauts ; le relais prend en charge les ports privilégiés. launchd charge les tâches au démarrage, la configuration survit donc à un redémarrage. Elle est active immédiatement (sans redémarrage) et entièrement réversible via `sudo yerd unelevate ports`. Le démon vérifie aussi la redirection toutes les quelques secondes : la redirection `http://` → `https://` d'un site sécurisé abandonne donc le port de type `:8443` dans l'URL peu après l'élévation (et le rétablit si vous lancez `unelevate`), là encore sans redémarrage.

  Après l'installation, `elevate ports` vérifie que le port 80 atteint bien Yerd. Si ce n'est pas le cas, il affiche `installed, but port 80 isn't reaching Yerd yet` : un autre serveur web (Apache, nginx, Valet) occupe probablement 80/443. Arrêtez-le, relancez `sudo yerd elevate ports` et consultez `yerd doctor`.

  ::: warning Ce qui empêche le relais macOS de fonctionner
  - Lancez `sudo yerd elevate ports` avec `sudo` depuis votre propre compte, et non depuis une session root : le relais s'exécute sous l'utilisateur qui a invoqué `sudo`.
  - Les tâches du redirecteur apparaissent sous « Yerd » dans Réglages Système ▸ Général ▸ Ouverture ▸ Autoriser en arrière-plan. Si vous le désactivez, les tâches risquent de ne pas se charger. (Les redirecteurs installés par Yerd 2.1.1 ou antérieur peuvent apparaître sous le nom d'un développeur jusqu'à ce que vous relanciez `sudo yerd elevate ports`, ainsi que `sudo yerd elevate lan` si vous utilisez l'accès réseau local.)
  - Si vous déplacez ou supprimez `Yerd.app`, les tâches pointent vers un relais absent : les requêtes vers 80/443 restent bloquées au lieu d'échouer, et `yerd doctor` signale que la redirection est installée mais n'atteint pas Yerd. Relancez `sudo yerd elevate ports` depuis le nouvel emplacement de l'application.
  :::

  ::: info Mise à jour depuis un Yerd basé sur pf
  Les anciennes versions de Yerd utilisaient une redirection `pf` (ancres `dev.yerd` et `dev.yerd.lan`, plus les tâches de démarrage `dev.yerd.pf.plist` / `dev.yerd.lan.pf.plist`). Elle pouvait se casser quand OrbStack, Docker ou le Partage Internet rechargeaient pf, et activer pf cassait le Relais privé iCloud. Yerd n'utilise plus pf. Après la mise à jour, relancez une fois `sudo yerd elevate ports` (et `sudo yerd elevate lan` si vous utilisiez l'[accès LAN](../reference/cli/lan)). Tant que ce n'est pas fait, `yerd doctor` (et le diagnostic de l'application) affiche un avertissement `LegacyPortRedirect`.

  Chaque `elevate` / `unelevate` sur macOS (ports ou lan) et `sudo yerd uninstall` suppriment aussi tout l'ancien état pf en une fois (`elevate` ne le fait qu'une fois les nouveaux redirecteurs en marche : un `elevate` en échec le laisse en place jusqu'à une exécution réussie) : les anciennes tâches de démarrage, les lignes de Yerd dans `/etc/pf.conf`, les ancres chargées (ce qui rétablit le Relais privé sans redémarrage) et les fichiers d'ancres. Yerd ne désactive jamais pf avec `pfctl -d` ; il libère seulement les références d'activation prises via `pfctl`, et uniquement lorsque l'état pf restant se limite aux valeurs par défaut d'Apple (pour que rien d'autre, comme le coupe-circuit d'un VPN ou le Partage Internet, ne dépende de pf). Sinon, il affiche `pf may stay enabled until the next reboot`. `sudo pfctl -s info` peut encore montrer pf comme activé ensuite, car macOS l'active pour son propre usage (une référence détenue par `pfd`) ; c'est normal et sans effet sur Yerd.

  Comme ce nettoyage supprime les deux anciennes redirections, lancer une seule des deux commandes affiche un rappel de lancer l'autre : `elevate ports` vous rappelle de lancer `sudo yerd elevate lan`, et `elevate lan` vous rappelle de lancer `sudo yerd elevate ports`. Le bouton **Corriger** de l'application de bureau n'affiche pas ce message : si vous utilisiez l'accès LAN, lancez `sudo yerd elevate lan` depuis un terminal après avoir corrigé les ports dans l'application.
  :::

  Pour supprimer le relais à la main (par exemple avant de revenir à un Yerd basé sur pf) :

  ```sh
  sudo launchctl bootout system/dev.yerd.forward.http
  sudo launchctl bootout system/dev.yerd.forward.https
  sudo launchctl bootout system/dev.yerd.lan.forward.http
  sudo launchctl bootout system/dev.yerd.lan.forward.https
  sudo rm -f /Library/LaunchDaemons/dev.yerd.forward.http.plist /Library/LaunchDaemons/dev.yerd.forward.https.plist \
    /Library/LaunchDaemons/dev.yerd.lan.forward.http.plist /Library/LaunchDaemons/dev.yerd.lan.forward.https.plist
  sudo launchctl bootout system/dev.yerd.ports.http
  sudo launchctl bootout system/dev.yerd.ports.https
  sudo launchctl bootout system/dev.yerd.lan.ports.http
  sudo launchctl bootout system/dev.yerd.lan.ports.https
  sudo rm -f /Library/LaunchDaemons/dev.yerd.ports.http.plist /Library/LaunchDaemons/dev.yerd.ports.https.plist \
    /Library/LaunchDaemons/dev.yerd.lan.ports.http.plist /Library/LaunchDaemons/dev.yerd.lan.ports.https.plist
  ```

## Systèmes déclaratifs (NixOS) {#declarative-systems-nixos}

Certains systèmes Linux génèrent `/etc` à partir d'une configuration et placent les programmes dans un store en lecture seule : `yerd-helper` n'a alors nulle part où écrire. Sur un tel système, laissez la configuration fournir les trois mêmes éléments :

| Cible | Ce que fournit le système |
|---|---|
| `trust` | Le certificat de l'AC de Yerd (`ca.cert.pem` dans le [répertoire de données](./daemon#where-the-daemon-keeps-its-files)) dans le magasin de certificats racine du système. Ne compte que si aucun des [répertoires d'ancres](#trust) n'existe. |
| `resolver` | Un fichier [`systemd.dns-delegate`](https://www.freedesktop.org/software/systemd/man/latest/systemd.dns-delegate.html), `/etc/systemd/dns-delegate.d/yerd-<tld>.dns-delegate`, qui envoie `~<tld>` vers l'adresse DNS de Yerd. |
| `ports` | Le sysctl `net.ipv4.ip_unprivileged_port_start` réglé sur `80` ou moins. |

Yerd détecte chacun d'eux. `yerd status` et `yerd doctor` le signalent alors comme configuré, et `sudo yerd elevate` affiche `déjà fourni par la configuration du système` pour cette cible au lieu de lancer le helper. `elevate trust` met tout de même à jour vos navigateurs.

Sur NixOS, les réglages sont les suivants :

```nix
{
  security.pki.certificateFiles = [ ./yerd-ca.cert.pem ];
  services.resolved = {
    enable = true;
    dnsDelegates.yerd-test.Delegate = {
      DNS = "127.0.0.1:1053";
      Domains = [ "~test" ];
    };
  };
  boot.kernel.sysctl."net.ipv4.ip_unprivileged_port_start" = 80;
}
```

`unelevate` ne peut pas annuler des réglages issus de la configuration du système. Retirez-les de celle-ci. Consultez [Le démon](./daemon#a-unit-from-the-system-configuration) pour l'unité systemd correspondante.

## Le repli sans root {#the-rootless-fallback}

Si vous ne lancez jamais `elevate ports` (ou s'il ne peut pas s'appliquer), le démon se replie sur des ports hauts. Lorsque l'attachement à la paire souhaitée échoue avec une erreur récupérable (`PermissionDenied`, `AddrInUse` ou `AddrNotAvailable`), il abandonne tout écouteur partiel et réessaie sur les ports de repli :

| Service | Privilégié | Repli sans root |
|---|---|---|
| HTTP | 80 | 8080 |
| HTTPS | 443 | 8443 |

Sans élévation, vous pouvez donc atteindre vos sites à l'adresse `http://my-app.test:8080`, **à condition** que le résolveur soit installé.

::: tip Impossible d'installer le résolveur ?
Si vous n'avez pas les droits d'administration pour router `.test`, ces noms ne se résoudront nulle part. Yerd sert tout de même chaque site via un simple `localhost` : ouvrez `http://localhost:8080/~my-app.test`, ou simplement `http://localhost:8080/` et choisissez dans la liste. Consultez [Accès localhost](./localhost-access) pour tous les détails (le sélecteur `/~`, la page de choix, l'en-tête d'API `X-Yerd-Site` et les limites).
:::

Lancez [`yerd doctor`](./diagnostics) pour voir quels ports sont actifs et que faire.

::: warning Si même le repli ne peut pas s'attacher
C'est rare, mais possible si quelque chose occupe aussi déjà les ports sans root : le démon démarre alors sans aucun écouteur web. `yerd status` indique « not serving » pour les deux ports, et `yerd doctor` lève un échec bloquant `WebPortsUnbound`. Dans cet état, `sudo yerd elevate ports` **refuse** de s'exécuter sur macOS : le relais de ports a besoin d'un port attaché actif vers lequel pointer, et il n'y en a pas. Libérez un port ou modifiez la paire de repli dans Réglages ▸ Ports de l'application, puis redémarrez le démon avant d'élever. Consultez [Diagnostic](./diagnostics).
:::

::: info État des ports sur macOS
Le démon macOS s'attache toujours à ses ports hauts (le relais de ports launchd s'occupe du transfert de 80/443) ; Yerd teste donc l'accessibilité au lieu de se fier à l'existence d'un fichier de configuration. Le test **confirme aussi qu'il atteint le proxy de Yerd** : il parle HTTP à `127.0.0.1:80` et vérifie la présence du marqueur `Server: yerd` du proxy. Une redirection que vous avez supprimée (ou un serveur web étranger qui squatte le port) est ainsi correctement signalée comme *non* redirigée. Si autre chose que Yerd occupe 80/443, `doctor` lève un avertissement [`ForeignWebListener`](./diagnostics) ; si un relais Yerd est installé mais que le port 80 n'atteint toujours pas Yerd, il signale `PortFallback` à la place.
:::

## Le modèle de sécurité {#the-security-model}

L'élévation est minime et strictement encadrée. Yerd se compose de trois binaires aux privilèges différents (plus, sur macOS, un minuscule relais de ports) :

```mermaid
flowchart LR
    CLI["yerd (CLI, votre utilisateur)"] -->|socket IPC| D["yerdd (démon, votre utilisateur)"]
    Elev["sudo yerd elevate"] -->|"lance, une fois par cible"| H["yerd-helper (root, ponctuel)"]
```

- **`yerdd`** détient tout l'état d'exécution, le proxy, le DNS et les pools PHP-FPM. Il ne s'exécute jamais en root.
- **`yerd`** est un client léger. Sous `sudo yerd elevate`, il s'exécute en root uniquement pour orchestrer ; il n'effectue jamais lui-même l'opération privilégiée.
- **`yerd-helper`** est un binaire strictement ponctuel. Chaque invocation effectue exactement une opération validée et se termine avec un code de style `sysexits.h`.
- **`yerd-forward`** (macOS uniquement) est le petit relais TCP que launchd démarre pour le [relais de ports](#ports). Il s'exécute sous votre utilisateur, refuse de s'exécuter en root et se contente de copier des octets entre 80/443 et les ports sans root du démon.

L'application de bureau n'est elle aussi qu'un client du démon et ne s'exécute jamais en root ; ses actions « Corriger » appellent `sudo yerd elevate ...` comme vous le feriez, et les boutons **Révoquer** correspondants appellent `sudo yerd unelevate ...` (après une confirmation dans l'application et l'invite du système). Consultez [Fonctionnalités](./desktop-app).

### Ce qui rend `yerd-helper` sûr {#what-makes-yerd-helper-safe}

L'assistant ne fait confiance à aucun appelant, pas même au démon :

- **Contrôle de l'UID effectif.** Il refuse de s'exécuter si son UID effectif n'est pas 0 (Linux lit `/proc/self/status` ; macOS appelle `/usr/bin/id` par son chemin absolu). Si `/proc` est absent, il signale « not root » au lieu de supposer des privilèges.
- **Contrat argv figé et typé.** La CLI lui transmet une opération typée (`install-ca`, `uninstall-ca`, `install-resolver`, `uninstall-resolver`, `setcap`, `install-port-redirect`, `uninstall-port-redirect`, `install-lan-port-redirect`, `uninstall-lan-port-redirect` et, pour une installation sans interface sur macOS, `install-daemon-job`, `uninstall-daemon-job`), rien d'autre.
- **Revalidation.** Chaque argument est réanalysé avant tout effet de bord : les chemins doivent être absolus et exister, le TLD passe par le type `Tld` de `yerd-core`, `setcap` est refusé sur tout binaire dont le nom de base n'est pas `yerdd`, et les opérations du relais de ports et de la tâche du démon reçoivent l'uid de l'utilisateur appelant (jamais `0`), de sorte que ni `yerd-forward` ni `yerdd` ne s'exécutent jamais en root.
- **Installation de l'AC liée à son empreinte.** L'assistant lit le PEM, exige exactement un bloc `CERTIFICATE` et vérifie que son SHA-256 correspond à l'empreinte transmise dans argv. Cela empêche de substituer un autre PEM.
- **Sous-processus durcis.** Tout outil qu'il lance (`security`, `launchctl`, `update-ca-certificates`, `systemctl`, ...) est démarré avec `env_clear()` et un `PATH` fixé (`/usr/sbin:/usr/bin:/sbin:/bin`), avec `/` comme répertoire de travail. Il ne touche jamais au réseau.
- **Écritures atomiques.** Les fichiers sont écrits dans un fichier temporaire voisin, synchronisés par `fsync`, puis mis en place par `rename(2)` avec les droits définis dès la création : aucune course entre création et chmod.

Côté orchestration, `sudo yerd elevate` ajoute deux protections :

- Il déduit les chemins de `yerd-helper` et de `yerdd` de ses propres voisins `current_exe` de confiance, jamais de ce que dit le démon ; un démon falsifié ne peut donc pas diriger le `setcap` de root vers un binaire arbitraire.
- Avant de se fier au chemin de l'AC fourni par le démon, il vérifie que ce chemin appartient à l'utilisateur appelant (via `SUDO_UID`) et n'est pas modifiable par le groupe ou par tous.

::: tip Lire le code source
Consultez [`bin/yerd/src/elevate.rs`](https://github.com/forjedio/yerd/blob/main/bin/yerd/src/elevate.rs) et l'assistant dans [`bin/yerd-helper/src`](https://github.com/forjedio/yerd/tree/main/bin/yerd-helper/src). Pour l'analyse destinée aux développeurs, consultez [yerd-helper (privilégié)](/developer/binaries/yerd-helper) et le [modèle multiplateforme](/developer/cross-platform).
:::

## Lire la sortie {#reading-the-output}

`elevate` commente chaque étape. Une exécution complète ressemble à ceci :

```
==> trust: trusting the local CA in the system store
    ok
==> resolver: routing *.test → 127.0.0.1:1053
    ok
==> ports: granting cap_net_bind_service to yerdd
    ok
    restart the yerd daemon (as your user) for 80/443 to take effect.
```

Résultats possibles :

- **`ok`** : réussi (les opérations sont idempotentes, les relancer est donc sans risque).
- **`déjà fourni par la configuration du système`** : il n'y avait rien à installer (voir [Systèmes déclaratifs](#declarative-systems-nixos)).
- **`skipped (unsupported on this host)`** : la cible ne s'applique pas ici (par ex. `resolver` sur Linux sans gestionnaire pris en charge détecté avec certitude). L'exécution continue.
- **`failed: ...`** : une véritable erreur ; le statut de sortie de cette cible est signalé et la commande se termine avec un code non nul, mais les autres cibles s'exécutent quand même.

## Voir aussi {#see-also}

- [HTTPS et certificats](./https) : l'AC locale et les certificats par site
- [DNS et domaines .test](./dns) : le fonctionnement de la résolution de `*.test`
- [Diagnostic](./diagnostics) : `yerd doctor` et ce qu'il vérifie
- [Référence CLI](../reference/cli/) : la grammaire complète de `elevate` / `unelevate`
- [yerd-helper (privilégié)](/developer/binaries/yerd-helper) : le fonctionnement interne de l'assistant
