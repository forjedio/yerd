# DNS et domaines .test {#dns-test-domains}

Ouvrez `http://blog.test` : quelque chose doit transformer ce nom en une adresse sur laquelle votre machine écoute. Yerd s'en charge avec un petit résolveur DNS intégré qui répond pour un seul TLD (`.test` par défaut), plus une modification unique qui y dirige votre système.

## En bref {#the-short-version}

- Le démon `yerdd` exécute un serveur DNS intégré. Il répond à `*.test` avec `127.0.0.1` (`A`) et `::1` (`AAAA`).
- Vous indiquez à votre système, une seule fois, d'y envoyer les requêtes `.test` : `sudo yerd elevate resolver`.
- Ensuite, tout est automatique. Parquez ou liez un projet et `<name>.test` se résout vers la boucle locale, où le proxy inverse de Yerd attend.

```mermaid
flowchart TD
    B1["navigateur"] -->|"blog.test?"| OS["résolveur du système<br/>(.test dirigé vers Yerd)"]
    OS --> DNS["DNS intégré de yerdd"]
    DNS -->|répond| IP["A 127.0.0.1 / AAAA ::1"]
    B2["navigateur"] -->|HTTP/HTTPS| Proxy["proxy inverse de yerdd sur 127.0.0.1"]
```

::: tip Pourquoi `.test` ?
`.test` est réservé (RFC 6761) et ne peut jamais exister sur l'internet public : le diriger vers votre machine ne peut donc masquer aucun site réel. Le TLD est configurable ; consultez la [Référence de configuration](../reference/configuration).
:::

## Le résolveur intégré {#the-embedded-resolver}

Le résolveur se trouve dans la crate `yerd-dns`, construite sur `hickory-dns`. Il fait autorité pour exactement une zone (votre TLD) et rien d'autre : il ne transfère jamais, ne met rien en cache et ne touche jamais au réseau.

| Requête | Réponse transmise |
|---|---|
| `app.test`, `A` | `NOERROR`, `A 127.0.0.1` |
| `app.test`, `AAAA` | `NOERROR`, `AAAA ::1` |
| `app.test`, tout autre type (MX, TXT, …) | `NOERROR`, réponse vide |
| `test` (apex du TLD seul) | `NOERROR`, réponse vide |
| libellé mal formé dans la zone (`.test`, `app..test`) | `NXDOMAIN` faisant autorité |
| hors de la zone (`app.com`, `testify`) | `REFUSED`, bit `AA` à zéro |

Bon à savoir :

- Toute profondeur de sous-domaine se résout. `a.b.c.app.test` pointe vers la boucle locale comme `app.test`, et la correspondance ne tient pas compte de la casse. Résoudre un nom vers la boucle locale ne signifie pas qu'un site y répond : le routage est le travail du proxy inverse, et depuis la v2 un site ne répond qu'aux domaines enregistrés pour lui, si bien qu'un nom résolu par le DNS peut encore renvoyer une 404 au niveau du proxy tant que vous ne l'avez pas rattaché avec `yerd domain add`.
- Les enregistrements ont un TTL de 60 secondes (`ANSWER_TTL_SECS`), pour que les résolveurs ne s'accrochent pas à des réponses obsolètes quand votre configuration change.
- Les requêtes hors zone renvoient `REFUSED` avec le bit `AA` à zéro. Si votre système envoie un jour ici par erreur une requête autre que `.test`, ce bit à zéro lui indique de demander ailleurs au lieu de se fier à une fausse réponse.
- Aucun `SOA` n'est émis dans la section d'autorité des réponses `NXDOMAIN`/`NODATA`.

::: info En lecture seule par conception
Le serveur DNS ne contient aucune logique liée à vos sites. Il répond « c'est la boucle locale » pour toute la zone ; l'acheminement vers le bon projet et la bonne version de PHP se fait plus tard, dans le proxy inverse. Consultez [Sites](./sites) et [Le démon](./daemon).
:::

### Comment le démon l'attache {#how-the-daemon-binds-it}

Le démon attache le résolveur sur `127.0.0.1` au port [`dns_port`](../reference/configuration) défini dans `yerd.toml`. La valeur par défaut est **1053** (`DEFAULT_DNS_PORT`) : ni le `5353` disputé par mDNS, ni le `53` privilégié, afin que le démon non privilégié puisse l'utiliser.

UDP et TCP s'attachent tous deux à la même adresse. Avec `dns_port = 0`, le noyau choisit un port éphémère, en réessayant jusqu'à ce qu'UDP et TCP correspondent. Un port fixe reste préférable, car la configuration du résolveur stockée par votre système contient `127.0.0.1:<port>` en dur, et un port stable garde ce fichier valide d'un redémarrage à l'autre.

::: warning Gardez le port stable
Si `dns_port` change (ou si vous avez utilisé `0`), la configuration écrite par `yerd elevate resolver` peut pointer vers un port sur lequel rien n'écoute. `yerd doctor` le détecte en comparant cette configuration à l'adresse DNS actuelle du démon. Redémarrez Yerd pour qu'il s'attache au port configuré, puis relancez `sudo yerd elevate resolver`.
:::

::: warning Un échec d'attachement n'est pas fatal
Si un autre processus occupe déjà `dns_port`, le démon ne s'arrête **pas** : il démarre en mode dégradé, sans résolution de `*.test`, tandis que le proxy inverse, les pools PHP et le serveur IPC fonctionnent normalement. `yerd status` affiche `dns       not resolving - couldn't bind port <port> (run yerd doctor)` à la place de l'adresse attachée, et `yerd doctor` lève un avertissement `DnsPortUnbound`. Libérez le port ou modifiez `dns_port` dans Réglages ▸ Ports de l'application, puis redémarrez le démon. Consultez [Diagnostic](./diagnostics).
:::

## Diriger le système vers Yerd {#pointing-the-os-at-yerd}

La configuration du résolveur du système nécessite les droits root ; c'est donc le binaire auditable `yerd-helper` qui s'en charge, une seule fois :

```sh
sudo yerd elevate resolver
```

C'est une partie de la configuration unique. La commande complète s'occupe aussi de l'approbation de l'AC et des ports :

```sh
sudo yerd elevate            # trust + resolver + ports, in one go
```

L'utilisation quotidienne ne nécessite plus jamais les droits root. Pour annuler :

```sh
sudo yerd unelevate resolver
```

Sur macOS, l'annulation est une **restauration** : si un résolveur précédent a été sauvegardé quand Yerd a pris le relais (voir ci-dessous), `unelevate resolver` le remet en place et supprime les sauvegardes ; sans sauvegarde, il supprime le fichier de Yerd. Sur Linux, elle supprime les fragments du TLD dans les deux backends (le drop-in systemd-resolved et la règle dnsmasq de NetworkManager), ainsi que le commutateur NetworkManager partagé `yerd-dnsmasq.conf`, sauf si un autre TLD de Yerd a encore une règle dans `dnsmasq.d`.

L'installation et la désinstallation sont idempotentes : réinstaller une configuration déjà correcte ne change rien (et n'écrit aucune sauvegarde), et désinstaller quelque chose d'absent réussit sans bruit.

Consultez [Élévation et privilèges](./elevation) pour le modèle de privilèges et la [Référence CLI](../reference/cli/) pour toutes les options.

### Mécanisme par plateforme {#per-platform-mechanism}

| Plateforme | Mécanisme | Fichier écrit | Rechargement |
|---|---|---|---|
| **macOS** | fichier `resolver(5)` par TLD | `/etc/resolver/<tld>` | Aucun (lu à la requête suivante) |
| **Linux** (systemd-resolved) | configuration drop-in | `/etc/systemd/resolved.conf.d/yerd-<tld>.conf` | `systemctl reload-or-restart systemd-resolved` |
| **Linux** (NetworkManager) | plugin dnsmasq et route par domaine | `/etc/NetworkManager/conf.d/yerd-dnsmasq.conf`, `/etc/NetworkManager/dnsmasq.d/yerd-<tld>.conf` | `nmcli general reload conf,dns-full` |
| **Linux** (autre résolveur) | refusé | - | - |
| **Windows** | règle NRPT | - | *prévu* |

#### macOS {#macos}

Yerd écrit un fichier portant le nom du TLD (par ex. `/etc/resolver/test`) avec un commentaire marqueur et deux directives :

```text
# Managed by Yerd.
nameserver 127.0.0.1
port 1053
```

Yerd considère un fichier à cet endroit comme le sien s'il porte ce marqueur ou, pour les fichiers écrits avant l'existence du marqueur, s'il pointe vers l'adresse DNS de Yerd.

macOS le lit à la requête suivante, il n'y a donc rien à recharger.

Si un fichier existe déjà à cet endroit (un reste de Valet ou de Herd) et ne pointe pas vers Yerd, l'assistant le sauvegarde avant de l'écraser. Un fichier d'une ancienne version de Yerd (portant le marqueur) est simplement écrasé, il n'est donc jamais restauré par la suite. Les sauvegardes sont placées dans `/Library/Application Support/io.yerd.Yerd/resolver-backups/` sous la forme `<tld>-<unix-seconds>.conf`, et `yerd doctor` signale la plus récente. Un fichier déjà correct est laissé tel quel.

`sudo yerd unelevate resolver` inverse l'opération : il restaure la sauvegarde la plus récente à la place de `/etc/resolver/<tld>`, puis supprime les sauvegardes. La restauration est protégée : l'assistant ne réécrit qu'une sauvegarde appartenant à root, qui n'est pas un lien symbolique et qui s'analyse comme un fichier de résolveur valide. Une sauvegarde altérée ou inutilisable est donc ignorée au profit d'une simple suppression.

::: tip La ligne `port` est indispensable
Un simple `nameserver 127.0.0.1` (ce que laissent Valet et Herd) utilise par défaut le port `53`, sur lequel Yerd n'écoute pas. La vérification `is_installed` exige que le serveur de noms et le port correspondent tous deux au démon en cours d'exécution ; un fichier obsolète est donc considéré comme « non installé » et réécrit à la prochaine élévation.
:::

#### Linux : drop-in systemd-resolved {#linux-systemd-resolved-drop-in}

Sur les systèmes utilisant systemd-resolved, Yerd écrit `/etc/systemd/resolved.conf.d/yerd-<tld>.conf` :

```ini
[Resolve]
DNS=127.0.0.1:1053
Domains=~test
```

Le préfixe `~` est le marqueur de routage seul de systemd : utiliser ce serveur uniquement pour les noms sous `test`, sans faire de Yerd le résolveur global. L'assistant exécute ensuite :

```sh
systemctl reload-or-restart systemd-resolved
```

La détection est prudente. Yerd considère que systemd-resolved est aux commandes seulement si `/run/systemd/resolve` existe, ou si `/etc/resolv.conf` porte le marqueur `systemd-resolved` dans ses premières lignes.

Une route ne compte comme installée que si le backend actif envoie le TLD vers l'adresse et le port DNS de Yerd. Tant que le commutateur NetworkManager de Yerd est activé, c'est sa règle dnsmasq qui décide ; sinon, c'est le drop-in systemd-resolved, de sorte qu'un fichier restant du backend inactif ne compte jamais. Sans drop-in, Yerd accepte aussi un fichier `/etc/systemd/dns-delegate.d/yerd-<tld>.dns-delegate` fourni par la configuration du système (voir [Systèmes déclaratifs](./elevation#declarative-systems-nixos)). Yerd n'écrit ni ne supprime jamais ce fichier.

#### Linux : NetworkManager avec dnsmasq {#linux-networkmanager-with-dnsmasq}

Lorsque resolved est absent et que NetworkManager est détecté, Yerd écrit une surcharge `[main] dns=dnsmasq` et une règle ciblée telle que `server=/test/127.0.0.1#1053`. Les exécutables `dnsmasq` et `nmcli` doivent déjà être installés ; Yerd n'installe pas de paquets système. Après le rechargement limité au DNS, Yerd interroge pendant cinq secondes au maximum, jusqu'à ce que le résolveur local de NetworkManager réponde à une requête de test sur `.test`, tandis que le DNS amont ordinaire et celui du VPN continuent de passer par NetworkManager.

Si le rechargement échoue, l'assistant restaure les deux fragments précédents et tente de recharger la configuration antérieure. L'annulation de l'élévation supprime la règle du TLD dans `dnsmasq.d`. Le commutateur partagé `[main] dns=dnsmasq` reste en place tant qu'un autre TLD de Yerd y a encore une règle, et disparaît avec la dernière, ce qui rétablit le mode DNS antérieur de NetworkManager. Les autres gestionnaires de résolveur restent non pris en charge ; Yerd ne modifie jamais directement `/etc/resolv.conf`, car ce fichier est souvent régénéré.

#### Windows : NRPT (prévu) {#windows-nrpt-planned}

Windows figure sur la [feuille de route](./services). Le plan consiste à diriger `.test` via la Name Resolution Policy Table (NRPT), le mécanisme natif de Windows par suffixe, avec un IPC par canaux nommés et le magasin de certificats du système. Ce n'est pas encore implémenté ; sur les plateformes non prises en charge, les opérations sur le résolveur renvoient une erreur `Unsupported`.

## Changer de TLD {#changing-the-tld}

Yerd sert `.test` par défaut. Vous pouvez passer à un autre TLD à un seul label, comme `.yerd`, depuis **Réglages ▸ Suffixe de domaine** dans l'application de bureau, ou depuis un terminal :

```sh
sudo yerd tld set yerd    # serve sites on *.yerd
sudo yerd tld reset       # back to *.test
```

Un changement nécessite les droits root, car il remplace le résolveur du système. Yerd installe le résolveur du nouveau TLD, retire celui de l'ancien, puis enregistre le nouveau TLD et redémarre le démon dessus. Si une étape échoue, ou si vous annulez la demande de mot de passe, Yerd annule les étapes précédentes et reste sur l'ancien TLD. Si l'annulation ou le redémarrage ne peut pas être confirmé, `yerd tld set` se termine avec le code `74` ; lancez `yerd doctor` pour voir ce qu'il faut corriger. Un seul changement s'exécute à la fois : un second `yerd tld set` lancé entre-temps, depuis l'application ou un terminal, est refusé. Appuyer sur Ctrl-C ou fermer le terminal n'interrompt pas un changement à mi-chemin ; Yerd le termine ou l'annule d'abord. Quitter `.test` exige que son résolveur soit déjà en place (`sudo yerd elevate resolver`) ; revenir à `.test` fonctionne toujours.

Yerd refuse :

- les TLD publics, c'est-à-dire tout TLD de l'ICANN comme `com`, `dev` ou `app`, car en router un vers votre machine masquerait de vrais sites ;
- `local`, `localhost`, `onion` et `invalid`, que les réseaux, Tor et les navigateurs traitent à part ;
- les noms qui ressemblent à un nombre, comme `123` ou `0x1f`, car les navigateurs lisent un hôte qui se termine par l'un d'eux comme une adresse IP ;
- les labels `xn--` (Punycode), que les navigateurs refusent sauf s'ils se décodent en noms internationalisés valides ;
- les noms à plusieurs labels (`dev.test`) ou contenant des caractères non valides dans un label DNS.

::: warning Changer de TLD peut provoquer des problèmes inattendus
Yerd déplace ses propres noms : les sites, les proxys et les tunnels répondent sur le nouveau TLD, et les certificats HTTPS sont émis à la demande pour les nouveaux noms. Rien en dehors de Yerd n'est mis à jour. Les URL des projets comme `APP_URL` dans `.env` ou le `siteurl` de WordPress, les favoris du navigateur et les autres appareils configurés pour joindre Yerd gardent l'ancien TLD jusqu'à ce que vous les modifiiez.
:::

Après un changement, `yerd doctor` vérifie qu'un nom sous le nouveau TLD se résout vers Yerd, et signale tout résolveur Yerd laissé pour un ancien TLD, quelle que soit l'adresse vers laquelle il pointe, avec la commande qui le supprime. `sudo yerd uninstall` les supprime aussi.

## Vérifier que cela fonctionne {#verifying-it-works}

`yerd status` affiche l'adresse DNS attachée par le démon et indique si le système pointe vers elle :

```sh
yerd status
# …
# dns       127.0.0.1:1053
```

Quand la résolution ne fonctionne plus, `yerd doctor` le signale et indique la correction (généralement `sudo yerd elevate resolver`) :

```sh
yerd doctor
yerd doctor fix     # auto-repairs the safe ones
```

Vous pouvez interroger le résolveur directement. Il fait autorité pour toute la zone, donc n'importe quel nom `.test` renvoie la boucle locale :

```sh
# Ask Yerd's resolver on its port:
dig @127.0.0.1 -p 1053 anything.test A
#   anything.test.   60   IN   A   127.0.0.1

dig @127.0.0.1 -p 1053 anything.test AAAA
#   anything.test.   60   IN   AAAA   ::1
```

Pour confirmer que le système dirige bien `.test` (et pas seulement le port de Yerd) : sur macOS, `dscacheutil -q host -a name app.test` renvoie `127.0.0.1` ; sur Linux avec systemd-resolved, `resolvectl query app.test` affiche la réponse provenant de `127.0.0.1:1053`.

## Voir aussi {#related}

- [HTTPS et certificats](./https) : approuver l'AC locale pour que les sites `.test` affichent le cadenas
- [Sites](./sites) : parquer et lier des projets sur des noms `.test`
- [Accès localhost](./localhost-access) : atteindre les sites quand `.test` ne peut pas être routé
- [Élévation et privilèges](./elevation) : le `sudo` unique et ce qu'il modifie
- [Le démon](./daemon) : comment `yerdd` attache et supervise le résolveur
- [Référence de configuration](../reference/configuration) : `dns_port` et le TLD
- Plongée pour les développeurs : [yerd-dns](/developer/crates/yerd-dns) et [yerd-platform](/developer/crates/yerd-platform)

Source : [github.com/forjedio/yerd](https://github.com/forjedio/yerd).
