# Élévation {#elevation}

`elevate` et `unelevate` effectuent une configuration ponctuelle des privilèges au niveau de l'OS et doivent être exécutées avec `sudo`. Contrairement à toutes les autres commandes, elles ne correspondent **pas** à une requête IPC unique : la CLI récupère des informations en lecture seule auprès de votre démon en cours d'exécution, puis lance le `yerd-helper` audité pour chaque opération privilégiée. (Tenter de les faire passer par l'IPC est une erreur d'utilisation explicite.)

| Commande | Description |
| --- | --- |
| `sudo yerd elevate [TARGET]` | Accorde à yerd des privilèges au niveau de l'OS. Sans cible, tout est accordé. |
| `sudo yerd unelevate [TARGET]` | Annule ce qu'`elevate` a configuré. Sans cible, tout est annulé. |

## Cibles {#targets}

| Cible | Description |
| --- | --- |
| `trust` | Fait approuver l'autorité de certification locale par le magasin système de l'OS. |
| `resolver` | Achemine les requêtes `*.<tld>` vers le répondeur DNS de yerd. |
| `ports` | Permet au démon de se lier aux ports privilégiés 80/443. |
| `lan` | Rend 80/443 accessibles depuis les **autres appareils** du réseau local (voir [Partage sur le réseau local](./lan)). |

```sh
sudo yerd elevate            # grant all three, in order: trust -> resolver -> ports
sudo yerd elevate trust      # just trust the local CA
sudo yerd elevate resolver   # just route *.test to the yerd DNS responder
sudo yerd elevate ports      # just allow binding 80/443
sudo yerd elevate lan        # allow LAN devices to reach 80/443 (after `yerd lan enable`)
sudo yerd unelevate          # revert everything
sudo yerd unelevate trust    # just untrust the CA
sudo yerd unelevate lan      # remove the LAN port forwarder (macOS)
```

Sans cible, `elevate`/`unelevate` n'appliquent **que** les trois cibles principales, dans l'ordre `trust -> resolver -> ports`. `lan` est séparée et optionnelle : elle ne fait **pas** partie du « tout » sans cible, et vous ne l'exécutez qu'après `yerd lan enable`, donc `unelevate` sans cible ne retire pas la redirection réseau local. Un [`yerd uninstall`](./uninstall) complet démonte en plus le redirecteur de ports réseau local, afin que rien ne reste après une désinstallation complète.

::: warning Différences entre plateformes
- **Linux :** `ports` est une autorisation `setcap cap_net_bind_service` unique sur `yerdd`. Après l'avoir accordée, redémarrez le démon pour que 80/443 prennent effet. Il n'existe pas d'opération inverse propre, donc `unelevate ports` se contente d'afficher la commande manuelle `setcap -r` au lieu de l'exécuter. Les mises à jour de paquet réinitialisent `setcap`, relancez donc `elevate ports` ensuite. `lan` réutilise la même autorisation `setcap` (une liaison sur une adresse générique nécessite la même capacité), donc sous Linux `elevate lan` équivaut à `elevate ports`. Quand le sysctl `net.ipv4.ip_unprivileged_port_start` vaut déjà `80` ou moins, `ports` n'exécute pas `setcap` et indique `déjà fourni par la configuration du système` ; `trust` et `resolver` font de même pour une AC présente dans le magasin de certificats racine du système et pour un fichier `systemd.dns-delegate(5)`. Consultez [Systèmes déclaratifs (NixOS)](../../guide/elevation#declarative-systems-nixos).
- **macOS :** `ports` installe deux LaunchDaemons appartenant à root (`dev.yerd.forward.http` / `dev.yerd.forward.https`) afin que launchd écoute sur `127.0.0.1:80`/`443` et lance le relais `yerd-forward` sous votre utilisateur, qui achemine le 80 vers le port HTTP sans root du démon et le 443 vers son port HTTPS. C'est actif immédiatement (sans redémarrage du démon), survit aux redémarrages, et `unelevate ports` le retire. Exécutez-la via `sudo` depuis votre propre compte, pas depuis une session root. Ensuite, elle vérifie que le port 80 atteint Yerd et, sinon, vous demande d'arrêter tout autre serveur web (Apache, nginx, Valet) et de relancer. `lan` installe une paire **distincte** (`dev.yerd.lan.forward.http` / `dev.yerd.lan.forward.https`) sur `0.0.0.0:80`/`443` pour que les autres appareils atteignent 80/443 ; elle nécessite `ports` comme prérequis pour l'accès depuis l'hôte, et `unelevate lan` ne retire que la paire réseau local.
- **Mise à jour sous macOS :** les anciennes versions utilisaient une redirection `pf`. Chaque `elevate`/`unelevate` de `ports` ou `lan` sous macOS retire aussi cet ancien état pf (pour les redirections en bouclage comme réseau local ; `elevate` ne le fait qu'une fois les nouveaux redirecteurs en marche, donc un `elevate` en échec le laisse en place), relancez donc `sudo yerd elevate ports` une fois après la mise à jour, plus `sudo yerd elevate lan` si vous utilisiez l'accès réseau local. Si une exécution retire une ancienne redirection qu'elle ne remplace pas (par exemple `elevate lan` qui retire l'ancienne redirection en bouclage), la CLI vous indique quelle commande la rétablit. Voir [Élévation et privilèges](../../guide/elevation#ports) pour les détails et les commandes de suppression manuelle.

Sur un hôte où une cible n'est pas prise en charge (par exemple `resolver` sans systemd-resolved ni NetworkManager), cette étape est **ignorée**, pas considérée comme un échec, et des indications sont affichées. La prise en charge de NetworkManager nécessite `dnsmasq` et `nmcli`.
:::

`sudo yerd uninstall` annule ces trois cibles (il exécute le même `unelevate`) dans le cadre de la suppression complète de yerd : voir [Désinstallation](./uninstall). Lors du retrait d'une autorité de certification du magasin de confiance, `yerd-helper` vérifie d'abord que le certificat trouvé est bien celui de Yerd (Subject CN `Yerd Local CA`) et refuse sinon, afin qu'une empreinte erronée ne puisse pas supprimer une racine de confiance sans rapport.

## Changer de TLD {#changing-the-tld}

`yerd tld` change le TLD sur lequel Yerd sert les sites. Comme `elevate`, il doit être lancé avec `sudo` : il installe le résolveur du nouveau TLD et retire l'ancien via `yerd-helper`, puis demande au démon d'enregistrer le nouveau TLD et de redémarrer dessus.

| Commande | Description |
| --- | --- |
| `sudo yerd tld set <NAME>` | Servir les sites sur `*.<NAME>` au lieu du TLD actuel. |
| `sudo yerd tld reset` | Revenir au TLD `.test` par défaut. |

```sh
sudo yerd tld set yerd    # serve sites on *.yerd
sudo yerd tld reset       # back to *.test
```

`<NAME>` doit être un seul label, et ni un TLD public (tout TLD de l'ICANN comme `com` ou `dev`), ni `local`, ni `localhost`, ni `onion`, ni `invalid`, ni un nombre comme `123` ou `0x1f` (les navigateurs liraient les noms comme des adresses IP), ni un label `xn--` (Punycode). Si une étape échoue, Yerd annule les précédentes pour garder l'ancien TLD. Si cette annulation, ou le redémarrage final, ne peut pas être confirmé, la commande se termine avec le code `74` : lancez `yerd doctor` pour voir ce qu'il faut corriger. Un seul changement s'exécute à la fois, et Ctrl-C ou la fermeture du terminal ne l'interrompt pas à mi-chemin. Les URL des projets et les autres appareils ne sont pas mis à jour ; voir [Changer de TLD](../../guide/dns#changing-the-tld).

| Code de sortie | Signification |
| --- | --- |
| `0` | Le TLD a changé et le démon a redémarré dessus, y compris quand une étape a échoué alors qu'une autre exécution avait déjà basculé le démon sur ce TLD. |
| `1` | Le changement a été refusé (y compris pendant qu'un autre changement de TLD est en cours), ou il a échoué et rien n'a changé ou il a été annulé. |
| `2` | Le nom n'est pas un TLD valide. |
| `69` | Le démon est injoignable, ou l'état de son DNS n'a pas pu être lu. Rien n'a été modifié. |
| `74` | Le binaire `yerd-helper` est introuvable ou le verrou de changement de TLD n'a pas pu être pris (rien n'a été modifié), ou le résultat doit être vérifié : le changement est enregistré mais le redémarrage n'a pas pu être confirmé, le résultat est inconnu, ou l'annulation n'a pas abouti entièrement. Lancez `yerd doctor`. |
| `77` | Non lancé en root. |

Le [guide Élévation et privilèges](../../guide/elevation) explique en détail le modèle de sécurité et la frontière que constitue `yerd-helper`.
