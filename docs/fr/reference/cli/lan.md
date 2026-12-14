# Partage sur le réseau local <Badge type="warning" text="Bêta" /> {#lan-sharing}

::: info Fonctionnalité bêta
Le partage sur le réseau local est récent et encore en cours de stabilisation.
Si vous rencontrez un problème, merci de [le signaler sur
GitHub](https://github.com/forjedio/yerd/issues/new) en indiquant votre OS, la
sortie de `yerd lan status` et ce que vous attendiez.
:::

Par défaut, Yerd ne sert vos sites `.test` qu'à la machine sur laquelle ils
tournent : chaque écouteur se lie à `127.0.0.1`. `yerd lan` permet de les
exposer **aux autres appareils de votre réseau local** (un téléphone, une
tablette, un autre portable) sur les mêmes ports 80/443, et `yerd remote-setup`
prépare un appareil pour qu'il fasse confiance à l'autorité de certification de
Yerd et résolve `.test`.

::: warning Cela expose vos sites de développement au réseau
Le partage sur le réseau local lie le proxy web et le répondeur DNS à `0.0.0.0`,
donc tout ce qui peut atteindre votre machine peut atteindre vos sites (sous
réserve du filtre de pairs et du pare-feu de votre hôte). Il est optionnel et
désactivé par défaut. Désactivez-le avec `yerd lan disable` quand vous avez
terminé. Ne l'activez pas sur un réseau non fiable.
:::

## Commandes {#commands}

| Commande | Description |
| --- | --- |
| `yerd lan enable` | Expose les sites `.test` au réseau local, puis redémarre le démon pour refaire les liaisons. |
| `yerd lan disable` | Revient au bouclage local uniquement, puis redémarre le démon. |
| `yerd lan status` | Affiche l'état configuré et l'état effectif, l'IP locale, les sites ouverts avec un QR code chacun, et l'étape suivante. |
| `yerd lan open <site>` | Sert un site sur son propre port à `http://<lan-ip>:<port>` et affiche un QR code. |
| `yerd lan close <site>` | Arrête de servir le site sur son propre port et oublie le port. |
| `yerd remote-setup` | Génère une commande à usage unique pour préparer un autre appareil. |

Dans l'application de bureau, la page **Réseau local** fait la même chose : elle active
et désactive le mode réseau local, affiche l'adresse locale, crée des codes
remote-setup et liste les sites ouverts avec leurs QR codes. Le menu `···` d'un
site propose **Ouvrir sur le réseau local…**.

## Ouvrir un site sur son propre port {#opening-a-site-on-its-own-port}

Un téléphone ne sait pas résoudre les noms `.test` ni faire confiance à
l'autorité de certification de Yerd sans
[préparation](#provisioning-a-device-—-yerd-remote-setup), ce qui est souvent
plus que nécessaire pour un coup d'œil rapide. `yerd lan open` sert plutôt un
seul site sur son propre port à votre IP locale, si bien que n'importe quel
appareil du réseau peut l'ouvrir par son adresse :

```sh
$ yerd lan open shop
shop is open on the LAN at http://192.168.1.42:7400

Scan this on a phone on the same network:
  █▀▀▀▀▀█ ▄▀ ▄ █▀▀▀▀▀█
  …
```

- **Chaque site garde son port.** Yerd choisit le premier port libre dans
  `7400`-`7599` et l'enregistre dans [`[lan_ports]`](../configuration#lan-ports),
  si bien qu'un favori ou un code scanné continue de fonctionner après un
  redémarrage. `yerd lan open` sur un site déjà ouvert affiche à nouveau la même
  URL.
- **Seuls les sites que vous ouvrez sont exposés** sur ces ports, et seulement
  tant que le mode réseau local est actif. Ouvrir un site alors que le mode
  réseau local est désactivé enregistre le port ; il est servi après
  `yerd lan enable`. Le filtre de pairs sur les plages privées s'applique comme
  sur 80/443.
- **HTTP simple, sans élévation.** Le démon lie lui-même le port sous macOS
  comme sous Linux, il n'y a donc ni redirecteur ni étape `sudo`, et PHP voit la
  vraie adresse de l'appareil dans `REMOTE_ADDR`. La requête conserve le `Host`
  envoyé par l'appareil (`192.168.1.42:7400`) ; les serveurs d'application
  reçoivent `X-Forwarded-Host` et `X-Forwarded-Proto: http`, et WordPress reçoit
  l'URL locale comme URL publique.
- **Attention aux URL `.test` dans l'application.** Si `APP_URL` ou `ASSET_URL`
  dans le `.env` du site pointe vers un hôte `.test`, les liens et les ressources
  construits à partir de ces valeurs ne se chargeront pas sur l'appareil. Yerd
  affiche un avertissement ; réglez-les sur l'URL locale pendant vos tests, ou
  construisez les URL à partir de la requête.
- **Le serveur de développement de Vite reste local.** Le rechargement à chaud
  et les ressources de développement `@vite` pointent vers le serveur Vite de
  votre machine, que l'appareil ne peut pas atteindre. Arrêtez d'abord le
  serveur de développement (`npm run dev`) : tant qu'il tourne, son fichier `hot`
  fait pointer `@vite` vers lui. Lancez ensuite `npm run build` pour servir des
  ressources compilées. Yerd le signale lorsqu'il trouve un fichier
  `vite.config.*`.
- **Joint par adresse IP.** Le port répond à un `Host` qui est une adresse IP
  (ou le nom `.test` du site lui-même) et refuse tout autre nom avec
  `421 Misdirected Request`, pour qu'une page web ne puisse pas lire le site par
  DNS rebinding. Fermer un site coupe aussi les connexions ouvertes des
  appareils vers lui.

`--json` affiche le port du site, son URL, s'il est à l'écoute et ses
avertissements.

## Fonctionnement {#how-it-works}

- **Le proxy web, le répondeur DNS et les ports des sites ouverts avec
  `yerd lan open` se lient à `0.0.0.0`** tant que le mode réseau local est
  actif. Un filtre de pairs rejette toute connexion dont
  l'adresse source n'est pas privée (RFC 1918 / lien local / bouclage) : c'est
  un réducteur de surface d'exposition, **pas** une authentification, donc un
  pare-feu sur l'hôte reste recommandé.
- **Le DNS répond en horizon partagé (split-horizon).** Votre propre machine
  continue de résoudre `.test` vers `127.0.0.1` ; les autres appareils du réseau
  local obtiennent l'IP locale de votre machine. L'IPv6 (`AAAA`) n'est pas
  servie en mode réseau local.
- **Les bases de données, la capture d'e-mails, les dumps et le socket IPC
  restent limités au bouclage.** Seuls le web, le DNS, le point d'accès
  d'amorçage et les ports des sites ouverts avec `yerd lan open` sortent du
  bouclage.
- Activer ou désactiver **redémarre le démon** (l'adresse de liaison d'un socket
  d'écoute est fixée à son ouverture), si bien que le changement est appliqué,
  pas seulement enregistré.

## Configuration privilégiée pour les ports 80/443 {#privileged-setup-for-ports-80-443}

Les appareils du réseau local attendent les ports standard. Les lier nécessite
une étape privilégiée unique par machine, le même mécanisme que pour l'usage
ordinaire de Yerd :

- **macOS :** exécutez `sudo yerd elevate ports` (si ce n'est pas déjà fait)
  **et** `sudo yerd elevate lan`. La première installe le redirecteur de ports
  en bouclage pour l'accès depuis l'hôte ; la seconde installe un redirecteur de
  ports réseau local qui achemine le trafic entrant 80/443 du réseau local vers
  Yerd sur votre IP locale. Retirez-le plus tard avec
  `sudo yerd unelevate lan`.

  Le redirecteur réseau local écoute sur `0.0.0.0:80`/`443` (une adresse
  générique, pour qu'il se charge au démarrage avant que le réseau soit prêt et
  survive à un changement de votre IP locale). Il rejette les connexions visant
  le bouclage et celles venant d'adresses hors des plages privées ou locales
  (`10/8`, `172.16/12`, `192.168/16`, `169.254/16`). Il transfère vers Yerd sur
  votre IP locale, donc après `yerd lan disable` les connexions du réseau local
  sont refusées. Si vous utilisiez l'accès réseau local avec une ancienne
  version de Yerd basée sur `pf`, relancez `sudo yerd elevate ports` puis
  `sudo yerd elevate lan` après la mise à jour (l'une ou l'autre supprime les
  deux anciennes redirections pf).
- **Linux :** exécutez `sudo yerd elevate ports` une fois (cela accorde
  `cap_net_bind_service`, qui couvre la liaison sur `0.0.0.0`). Pas d'étape
  réseau local séparée.

`yerd lan status` vous indique si tout cela est en place.

::: info `REMOTE_ADDR` sur macOS
Le redirecteur macOS est un relais TCP : pour les requêtes venant d'un autre
appareil, le `REMOTE_ADDR` de PHP affiche l'adresse locale de votre Mac plutôt
que celle de l'appareil client. Les requêtes depuis l'hôte ne sont pas
concernées.
:::

## Pare-feu {#firewall}

Yerd ne configure pas votre pare-feu. Autorisez ces ports depuis votre
sous-réseau local uniquement :

| Port | Protocole | Rôle |
| --- | --- | --- |
| 80, 443 | TCP | proxy web |
| 1053 | UDP + TCP | répondeur DNS `.test` (ou votre `dns_port` configuré) |
| 7073 | TCP | amorçage de remote-setup (ou votre `lan_setup_port` configuré) |
| 7400-7599 | TCP | sites ouverts avec `yerd lan open` |

Exemple (`ufw`, remplacez le sous-réseau) :

```sh
sudo ufw allow from 192.168.1.0/24 to any port 80,443,7073 proto tcp
sudo ufw allow from 192.168.1.0/24 to any port 7400:7599 proto tcp
sudo ufw allow from 192.168.1.0/24 to any port 1053
```

Sous macOS, le pare-feu applicatif demande une fois s'il faut autoriser `yerdd`
à accepter les connexions entrantes ; autorisez-le.

::: info IPv6
Yerd ne lie que des écouteurs IPv4 (`0.0.0.0`), il n'y a donc rien à atteindre
en IPv6 aujourd'hui. Notez simplement que, de manière générale, les règles de
pare-feu IPv4 ne couvrent pas l'IPv6.
:::

## Préparer un appareil — `yerd remote-setup` {#provisioning-a-device-—-yerd-remote-setup}

Un appareil distant a besoin de deux choses pour utiliser vos sites `.test` : il
doit **faire confiance à l'autorité de certification de Yerd** (pour HTTPS) et
**résoudre `.test`** vers votre machine. `yerd remote-setup` affiche une
commande qui fait les deux. Elle ne fonctionne que lorsque le mode réseau local
est actif.

```sh
$ yerd remote-setup
Run this on the OTHER device (needs sudo, curl, and openssl):

  curl -fsS --retry 3 -o yerd-setup.sh 'http://192.168.1.42:7073/remote-setup?code=…' && [ "$(openssl dgst -sha256 -r yerd-setup.sh | cut -d' ' -f1)" = "<sha256>" ] && sudo bash yerd-setup.sh
```

C'est une seule ligne : télécharger l'installateur autonome, vérifier que son
SHA-256 correspond, puis l'exécuter. L'installateur embarque l'autorité de
certification de Yerd, il n'y a donc rien d'autre à récupérer.

::: danger L'empreinte est l'ancre de confiance : vérifiez-la
L'installateur est servi en HTTP simple, son intégrité repose donc entièrement
sur le **SHA-256 affiché sur votre écran**. La commande collée vérifie le
téléchargement par rapport à cette empreinte et, en cas de différence, la chaîne
`&&` s'arrête avant l'exécution de `sudo`. L'empreinte transite par vos yeux,
pas par le réseau : c'est ce qui rend l'opération sûre. Ne la retirez pas. Le
code est à usage unique et expire au bout de 15 minutes.
:::

Appareils pris en charge : **macOS** et **Linux avec dnsmasq ou
NetworkManager**. Une machine Linux utilisant **systemd-resolved seul** n'est pas
prise en charge (il ne sait pas transférer un seul domaine vers un port
personnalisé) : installez dnsmasq ou utilisez NetworkManager. Sous Linux,
l'autorité de certification est installée dans le répertoire d'ancres de
confiance fourni par la distribution (Debian/Ubuntu, RHEL/Fedora ou Arch)
**et** dans les bases NSS de l'utilisateur du bureau, afin que Firefox, Chromium
et Brave lui fassent aussi confiance (au mieux, lorsque `certutil` de `nss` /
`libnss3-tools` est présent).

**Les appareils Windows ne sont pas pris en charge.** Windows n'a aucun moyen
intégré de transférer un seul domaine vers un serveur de noms sur un port non
standard : ses règles NRPT (`Add-DnsClientNrptRule`) acceptent une adresse de
serveur mais pas de port, et le fichier `hosts` ne peut pas exprimer de
générique. Faire pointer une machine Windows vers Yerd nécessite un proxy DNS
local (comme Acrylic) configuré à la main, il n'y a donc pas de script
d'amorçage pour elle.

### Annuler la préparation sur un appareil {#undoing-it-on-a-device}

Yerd ne peut pas revenir en arrière sur un appareil qu'il ne contrôle pas. Sur
chaque appareil préparé, lancez le mode de désinstallation de l'installateur
pour retirer l'autorité de certification (magasin système et bases NSS des
navigateurs) et l'entrée du résolveur :

```sh
sudo bash yerd-setup.sh uninstall
```

## Hôtes sans interface / toujours allumés {#headless-always-on-hosts}

Si vous partagez depuis une machine sur laquelle vous ne restez pas connecté,
activez une session utilisateur persistante pour que `yerdd` continue de tourner
(Linux) :

```sh
sudo loginctl enable-linger "$(whoami)"
```

Voir le [guide du démon](./daemon) pour les détails.

## Désactiver le partage {#turning-it-off}

```sh
yerd lan disable
```

Cela ramène le démon sur le bouclage. Sous macOS, le redirecteur de ports
réseau local est un état privilégié distinct : `yerd lan status` le signale
comme résiduel jusqu'à ce que vous exécutiez `sudo yerd unelevate lan`. Un
`yerd uninstall` complet le retire aussi.
