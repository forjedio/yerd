# Diagnostic {#diagnostics}

Deux commandes couvrent presque tout :

- **`yerd status`** : un instantané en direct du démon : ports, DNS, AC, pools PHP (PID et mémoire) et charge.
- **`yerd doctor`** : exécute toutes les vérifications d'état, trie les constats par gravité et affiche la commande exacte de correction pour chacun. **`yerd doctor fix`** répare ensuite automatiquement ceux qui sont sûrs et ne nécessitent pas de privilèges.

Les deux lisent les données du démon, qui détient tout l'état d'exécution. La CLI est un client léger : `status`, `doctor` et l'application de bureau ne sont donc jamais en désaccord sur ce qui tourne.

## Dans l'application de bureau {#in-the-desktop-app}

La page **Diagnostic** (épinglée en bas de la barre latérale) reprend le diagnostic de la CLI sous forme de liste, avec un panneau de détails à côté. La liste regroupe chaque constat sous **Problèmes**, **Avertissements** et **Infos** ; sélectionnez-en un pour voir tous ses détails et une commande de correction à copier. **Appliquer les corrections sûres**, dans la barre d'outils, applique les réparations sûres en un clic (redémarrage d'un pool PHP-FPM en échec, ou suppression des paramètres résiduels d'un service), et **Revérifier** relance le diagnostic. Sur une machine en bonne santé, le panneau affiche **Aucun problème détecté** ; si le démon ne peut pas exécuter le diagnostic, il affiche **Diagnostic indisponible** avec un bouton **Revérifier**.

<ThemedImage light="/images/doctor-light.webp" dark="/images/doctor-dark.webp" alt="La page Diagnostic de l'application de bureau Yerd, avec un avertissement de mise à jour de PHP sélectionné et sa commande de correction" />

Sous les constats, **Autorisations système** liste l'état au niveau du système, chacun avec une action en un clic derrière une invite du système (l'interface graphique ne s'exécute jamais en root) :

- **AC locale approuvée** : si les sites HTTPS sont approuvés dans le magasin système.
- **Résolveur `.<tld>` installé** : si le système dirige `*.<tld>` vers le DNS de Yerd, où `<tld>` est le TLD sur lequel vous servez vos sites (`.test` par défaut).
- **Ports privilégiés 80/443** : si le démon peut écouter sur les ports standard.

Sélectionnez une autorisation non accordée et **Corriger** lance l'action privilégiée ; une fois qu'elle a été accordée par Yerd, **Révoquer** l'annule après une confirmation dans l'application et l'invite du système. **Tout corriger**, sur le libellé Autorisations système, apparaît lorsqu'au moins deux autorisations doivent être corrigées. Révoquer le résolveur restaure votre résolveur précédent sur macOS ; la révocation des ports n'existe que sur macOS.

<ThemedImage light="/images/doctor-permissions-light.webp" dark="/images/doctor-permissions-dark.webp" alt="Diagnostic avec deux problèmes et deux avertissements, l'autorisation AC locale sélectionnée avec son bouton Corriger" />

Consultez [Fonctionnalités](./desktop-app#doctor) pour le reste de l'interface graphique.

### Quand le démon ne démarre pas {#when-the-daemon-won-t-start}

Si l'application ne parvient pas à démarrer le démon, elle affiche un panneau de diagnostic avec des indications tirées des journaux du démon lui-même, ainsi que les dernières lignes de la trace de réparation automatique macOS (`yerd-gui-repair.log`, voir [Le démon](./daemon#autostart)). Un cas qu'elle reconnaît : un démon en cours d'exécution dont le schéma de configuration est plus récent que ce que comprend la version du démon (une mise à jour qui n'a pas entièrement pris effet). Le panneau le nomme explicitement et suggère de désactiver puis réactiver l'élément de connexion du démon dans Réglages pour forcer un nouvel enregistrement, ou de supprimer toute ancienne copie restante de `Yerd.app`.

<ThemedImage light="/images/overview-start-failed-light.webp" dark="/images/overview-start-failed-dark.webp" alt="L'Aperçu après un échec de démarrage du démon : l'indication, l'extrait du journal de lancement et Copier le diagnostic" />

« Copier le diagnostic », dans ce panneau, regroupe la fin du journal du démon, la fin du journal de réparation et les indications détectées, pour qu'un rapport de bogue contienne tout en un seul collage.

## Depuis la ligne de commande {#from-the-command-line}

::: tip Astuce
Ajoutez `--json` à l'une ou l'autre commande pour une sortie lisible par une machine. Les codes de sortie comptent aussi : `yerd doctor` se termine avec `1` en cas d'échec bloquant, sinon avec `0`.
:::

### `yerd status` {#yerd-status}

Un instantané en lecture seule, affiché en un seul bloc. Aucune option en dehors de l'option globale `--json`.

```sh
yerd status
```

Une machine en bonne santé ressemble à peu près à ceci :

```text
daemon    running (pid 4821, up 2h 13m, rss 6.2 MB)
version   2.0.2
tld       .test
http      80
https     443
dns       127.0.0.1:1053
ca        trusted: yes  (/Users/you/Library/Application Support/io.yerd.Yerd/ca/ca.cert.pem)
resolver  installed: yes
load      0.42 0.51 0.48
sites     3 parked, 1 linked, 2 secured

php
  8.5 (default)  running  pid 4830  /run/user/501/yerd/fpm-8.5.sock  rss 18.4 MB
  8.3            running  pid 4844  /run/user/501/yerd/fpm-8.3.sock  rss 17.1 MB
```

### Signification de chaque ligne {#what-each-line-means}

| Ligne | Remarques |
|---|---|
| `daemon` | PID, durée de fonctionnement, RSS. Le proxy inverse et le répondeur DNS s'exécutent dans le démon : un seul chiffre RSS couvre donc les trois. Omise si elle ne peut pas être lue (hors Linux ou échec passager). |
| `version` | La version du démon en cours d'exécution. Affiche `unknown` pour les démons antérieurs au signalement de version. |
| `tld` | Le TLD servi, par ex. `.test`. |
| `http` / `https` | Le port attaché. Un repli depuis un port privilégié affiche `80 → 8080 (fallback)` ; une redirection macOS active affiche `80 → 8080 (redirected)`. Dans les deux cas, le site est accessible sur le port demandé. Quand ni le port privilégié ni son repli n'ont pu être attachés, la ligne indique à la place `not serving - couldn't bind 8080 (run yerd doctor)` : le démon fonctionne mais ne sert aucun site. Voir `WebPortsUnbound` dans `doctor`. |
| `ports` (conflit) | Affichée uniquement lorsqu'un processus **autre que Yerd** occupe 80/443. Yerd confirme que la redirection atteint bien *son* proxy (via un marqueur `Server: yerd`) : un serveur web étranger est donc signalé comme conflit au lieu d'être pris pour une redirection active. Lancez `yerd doctor`. |
| `dns` | L'adresse sur laquelle le répondeur DNS intégré est attaché, ou `not resolving - couldn't bind port 1053 (run yerd doctor)` lorsque quelque chose d'autre occupe déjà ce port. C'est un échec non bloquant : le démon fonctionne toujours (proxy, pools PHP, IPC), simplement sans résolution des noms `.test`. Voir `DnsPortUnbound` dans `doctor`. |
| `ca` | `trusted: yes / no / unknown`, plus le chemin du certificat de l'AC. `unknown` signifie que la vérification n'a pas pu conclure, et n'est pas traité comme non approuvé. |
| `resolver` | Indique si le résolveur du système dirige `*.<tld>` vers Yerd. Trois états (`yes` / `no` / `unknown`). |
| `load` | Charges moyennes sur 1/5/15 minutes. Omise si indisponible. |
| `sites` | Nombre de sites parqués, liés et sécurisés (HTTPS). |
| `php` | Une ligne par version installée : état (`running` / `stopped` / `failed`), `pid` du maître FPM, socket d'écoute, RSS et `update→<patch>` lorsqu'une version corrective plus récente existe. La version par défaut est marquée `(default)`. |

::: info Pourquoi les ports indiquent « fallback »
Écouter sur 80 et 443 nécessite une élévation. Sans elle, le démon se replie sur les ports sans root `8080`/`8443`. Sur macOS, `sudo yerd elevate ports` installe un relais de ports launchd pour que 80/443 atteignent quand même l'écouteur sans root ; `status` affiche `(redirected)` et `doctor` considère la situation comme satisfaisante. Consultez [Élévation et privilèges](./elevation) et [HTTPS et certificats](./https).
:::

### `yerd doctor` {#yerd-doctor}

Exécute l'ensemble des vérifications et affiche chaque constat avec un symbole de gravité, une explication et, le cas échéant, la commande de correction.

```sh
yerd doctor
```

```text
⚠ Local CA not trusted
    HTTPS sites will show certificate warnings until the CA is trusted.
    → sudo yerd elevate trust
✗ PHP-FPM pool failed
    The PHP 8.5 FPM pool is not running.
    → fixed automatically by `yerd doctor fix`, or restart with `yerd use 8.5`
```

Quand tout va bien :

```text
✓ All checks passed
    Daemon, ports, DNS, CA, and PHP look healthy.
```

#### Gravités {#severities}

| Symbole | Gravité | Signification |
|---|---|---|
| `✓` | `Ok` | Information ou état sain. N'affecte jamais le code de sortie. |
| `⚠` | `Warn` | Un problème non bloquant qui mérite d'être traité (par ex. AC non approuvée). |
| `✗` | `Fail` | Empêche le comportement attendu (par ex. pas de PHP, un pool arrêté). Tout `Fail` entraîne une sortie avec `1`. |

#### Ce que vérifie doctor {#what-doctor-checks}

| Code | Gravité | Signification | Solution |
|---|---|---|---|
| `DaemonDown` | `Fail` | La CLI n'a pas pu joindre le démon via l'IPC. | `yerdd` |
| `WebPortsUnbound` | `Fail` | Ni les ports web privilégiés ni leur repli sans root n'ont pu être attachés (quelque chose d'autre occupe les deux) : le démon fonctionne mais ne sert aucun site. Remplace `PortFallback`. | Libérez les ports, ou modifiez les ports de repli dans Réglages ▸ Ports de l'application, puis redémarrez le démon |
| `PortFallback` | `Warn` | Un port privilégié (inférieur à 1024) s'est replié sur un port sans root et n'est pas accessible sur le port demandé. Sur macOS, cela couvre aussi un relais de ports Yerd (ou une ancienne redirection pf d'une version précédente de Yerd) installé mais qui n'atteint pas Yerd, ce qui signifie généralement qu'un autre serveur web occupe 80/443. | `sudo yerd elevate ports` |
| `ForeignWebListener` | `Warn` | Un processus **autre que Yerd** écoute sur 80/443 (confirmé via le marqueur `Server` du proxy, pour que Yerd ne soit jamais pris pour l'occupant). Multiplateforme. Remplace `PortFallback` (sauf si un relais de ports Yerd est installé) : l'élévation ne peut pas attacher un port détenu par quelqu'un d'autre. | Arrêtez l'autre serveur web, puis `sudo yerd elevate ports` |
| `PortRedirectStale` | `Warn` | macOS : le relais de ports installé envoie 80/443 vers des ports sur lesquels Yerd n'écoute plus ; les sites `.test` de ce Mac échouent donc alors que le démon tourne. | Redémarrez le démon s'il a récemment changé de ports, puis `sudo yerd elevate ports` (et `sudo yerd elevate lan` si le mode LAN est activé) |
| `LanRedirectStale` | `Warn` | macOS, mode LAN activé : le relais de ports LAN envoie 80/443 vers des ports sur lesquels Yerd n'écoute plus ; les autres appareils atteignent donc un port mort. | `sudo yerd elevate lan` |
| `LegacyPortRedirect` | `Warn` | macOS : les ports 80/443 passent encore par la redirection pf installée par une ancienne version de Yerd. Elle peut encore fonctionner, mais OrbStack, Docker ou le Partage Internet peuvent la casser, et elle empêche le Relais privé iCloud de fonctionner. | `sudo yerd elevate ports` (puis `sudo yerd elevate lan` si le mode LAN est activé) |
| `DnsPortUnbound` | `Warn` | Le port DNS (`dns_port`) est occupé par un autre processus. Le démon fonctionne toujours, simplement sans résolution de `*.test`. Cette vérification est indépendante des vérifications des ports web ci-dessus, et apparaît donc même en même temps que `WebPortsUnbound`. | Libérez ce port ou modifiez-le dans Réglages ▸ Ports de l'application, puis redémarrez. Relancez `sudo yerd elevate resolver` si le port a changé |
| `CaNotTrusted` | `Warn` | L'AC locale n'est pas dans le magasin de confiance du système : HTTPS affiche donc des avertissements. | `sudo yerd elevate trust` |
| `PhpCaNotTrusted` | `Warn` | Le bundle d'AC du PHP fourni (`cacert.pem`) est manquant ou obsolète : les appels HTTPS de PHP vers `.test` échouent donc avec l'erreur cURL 60. **Corrigeable automatiquement.** | `yerd doctor fix` (reconstruit le bundle ; redémarrez Yerd si le problème persiste) |
| `ResolverNotInstalled` | `Warn` | Le résolveur du système ne dirige pas `*.<tld>` vers le DNS de Yerd. | `sudo yerd elevate resolver` |
| `ResolverPointsElsewhere` | `Warn` | Un résolveur pour `*.<tld>` est installé mais envoie les requêtes ailleurs que vers l'adresse DNS de Yerd (par exemple un reste de Valet ou Herd sur le port 53). Signalé à la place de `ResolverNotInstalled`. | `sudo yerd elevate resolver` |
| `StaleResolver` | `Warn` | Un résolveur Yerd pour un TLD que vous n'utilisez plus est encore installé, en général laissé par un changement de TLD qui n'a pas pu le supprimer. Un constat par fichier, avec son chemin. | Le constat affiche la commande exacte : `sudo rm <chemin>`, plus un rechargement de systemd-resolved ou de NetworkManager si le fichier en a besoin. Avec NetworkManager, elle supprime aussi le réglage dnsmasq de Yerd lorsqu'aucun TLD de Yerd n'en a plus besoin |
| `TldNotResolving` | `Warn` | Le résolveur de votre TLD pointe vers Yerd, mais un nom de test sous ce TLD ne se résout toujours pas vers cette machine. Réinstaller le résolveur n'y changera rien : sur macOS, la cause est en général une réponse en cache ou un VPN ou un profil DNS ; sur Linux, un résolveur système qui contourne systemd-resolved (`/etc/resolv.conf` doit indiquer `127.0.0.53`) ou le dnsmasq de NetworkManager, ou un VPN ou un réglage DNS personnalisé. | macOS : `sudo dscacheutil -flushcache; sudo killall -HUP mDNSResponder`. Linux : vérifiez `cat /etc/resolv.conf` |
| `NoPhpInstalled` | `Fail` | Aucune version de PHP installée. | `yerd install php <default>` |
| `DefaultPhpNotInstalled` | `Fail` | La version de PHP par défaut n'est pas installée (d'autres le sont). | `yerd install php <default>` |
| `FpmPoolFailed` | `Fail` | Un maître FPM supervisé s'est arrêté. **Corrigeable automatiquement.** | `yerd doctor fix`, ou `yerd use <version>` |
| `PhpUpdateAvailable` | `Ok` | Une version corrective plus récente existe (notification uniquement ; Yerd ne met jamais à jour en silence). | `yerd update php <version>` |
| `ResolverBackupSaved` | `Ok` | L'installation du résolveur a remplacé un `/etc/resolver/<tld>` existant (par ex. un reste de Valet ou de Herd) ; une sauvegarde horodatée a été enregistrée. `sudo yerd unelevate resolver` la restaure automatiquement. | _(aucune)_ |
| `NoSites` | `Ok` | Aucun site n'est encore configuré. | `yerd park <dir>` ou `yerd link <name> <dir>` |
| `DomainShadowed` | `Warn` | Deux sites revendiquent le même domaine, l'un a donc été retiré du routage. Le site qui l'emporte peut dépendre de l'ordre d'analyse des répertoires et donc changer au redémarrage (c'est généralement le résultat d'une configuration modifiée à la main). | Rendez les domaines de chaque site uniques avec `yerd domain remove` ou `yerd domain primary` |
| `ServiceOverrideInvalid` | `Warn` | Une ligne du fichier `conf.d/50-local.<ext>` d'un service, modifié à la main, désigne une directive que Yerd gère lui-même, ou ne ressemble à aucune directive. Un constat par ligne incorrecte, avec le nom du fichier et le numéro de ligne. | Modifiez le fichier (Yerd ne le réécrit jamais), puis `yerd service restart <SVC>` |
| `StaleServiceEntry` | `Warn` | Un service n'a aucune version installée, mais Yerd conserve encore ses paramètres, généralement laissés par une désinstallation dans une ancienne version de Yerd : Ajouter un service le refuse donc. **Corrigeable automatiquement** ; les données sont conservées. | `yerd doctor fix` |
| `OutboundProxyUnreachable` | `Warn` | Le proxy sortant utilisé par Yerd (manuel ou détecté) n'a pas accepté de connexion TCP : les téléchargements et les vérifications de mises à jour échoueront. Le message nomme le proxy (mot de passe masqué) et sa provenance. | `yerd network proxy test`, puis corrigez le proxy ou lancez `yerd network proxy off` |
| `OutboundProxyPacUnsupported` | `Warn` | Le mode Système a trouvé un script PAC ou WPAD et aucun proxy fixe. Yerd ne peut pas évaluer PAC, il se connecte donc directement. Consultez [Proxy sortant](./corporate-networks). | Définissez le proxy manuellement, ou lancez un proxy local compatible PAC comme px : `yerd network proxy set http://127.0.0.1:3128` |
| `AllGood` | `Ok` | Rien d'autre ne pose problème. | _(aucune)_ |

::: tip Pas de fausses alertes
Plusieurs vérifications ont trois états. L'approbation de l'AC et l'installation du résolveur ne sont signalées que lorsque le démon est certain de leur absence ; un résultat `unknown` reste silencieux. De même, `NoPhpInstalled` masque `DefaultPhpNotInstalled`, une redirection de ports macOS active masque `PortFallback`, et un conflit `ForeignWebListener` masque aussi `PortFallback` (l'avertissement sur le processus étranger est le constat exact et exploitable : élever n'aidera pas tant qu'un autre processus détient le port).
:::

### `yerd doctor fix` {#yerd-doctor-fix}

Effectue les réparations sûres et sans privilèges, puis refait le diagnostic et liste ce qui demande encore votre intervention.

```sh
yerd doctor fix
```

```text
applied fixes:
  ✓ restarted PHP 8.5 FPM pool

still needs attention:
  ⚠ Local CA not trusted
      → sudo yerd elevate trust
```

Si rien n'était corrigeable automatiquement :

```text
no automatic fixes were applicable
```

#### Les corrections automatiques sont uniquement sûres {#auto-fixes-are-safe-only}

`doctor fix` n'applique de lui-même que des réparations rapides, idempotentes et sans privilèges : **redémarrer un pool PHP-FPM en échec**, **reconstruire le bundle d'AC du PHP fourni** (`cacert.pem`) lorsqu'il est manquant ou obsolète, et **supprimer les paramètres résiduels d'un service** (ses données sont conservées). Tout ce qui est privilégié ou lourd de conséquences vous est laissé, affiché sous « still needs attention » avec la commande exacte :

- Approuver l'AC (`sudo yerd elevate trust`)
- Installer le résolveur DNS (`sudo yerd elevate resolver`)
- Accorder la capacité sur les ports ou la redirection (`sudo yerd elevate ports`)
- Installer ou mettre à jour PHP (`yerd install php …`, `yerd update php …`)

::: warning Attention
`yerd doctor fix` ne lancera pas `sudo` à votre place. Les corrections privilégiées exigent toujours que vous lanciez vous-même la commande `sudo yerd elevate …` suggérée. Consultez [Élévation et privilèges](./elevation).
:::

#### Fonctionnement de fix {#how-fix-works}

```text
1. daemon builds a StatusReport
2. plan_auto_fixes(report)  ->  failed FPM pools become RestartFpm; a stale PHP CA bundle becomes RebuildPhpCaBundle; a stale service entry becomes ClearStaleServiceEntry
3. daemon performs each restart, recording success/failure  ->  "applied fixes"
4. daemon re-builds a fresh StatusReport and re-diagnoses
5. remaining Warn/Fail findings  ->  "still needs attention"
```

L'étape 4 refait le diagnostic sur l'état obtenu après correction : un pool redémarré avec succès ne réapparaît donc pas ; un redémarrage échoué affiche `✗` sous « applied fixes » et le constat persiste. Le code de sortie dépend de ce qui reste : `1` uniquement si un `Fail` subsiste.

### Tout mettre bout à bout {#putting-it-together}

Une boucle de dépannage typique :

```sh
yerd status          # what's the daemon doing now?
yerd doctor          # what's wrong and how do I fix it?
yerd doctor fix      # repair the safe stuff
sudo yerd elevate trust   # run any privileged command doctor surfaced
yerd doctor          # confirm everything is green
```

## Voir aussi {#related}

- [Le démon](./daemon) : ce que supervise `yerdd` et comment `status` est construit.
- [Élévation et privilèges](./elevation) : les corrections privilégiées que doctor signale.
- [Versions de PHP](./php-versions) : l'installation, la version par défaut et les pools FPM.
- [HTTPS et certificats](./https) et [DNS et domaines .test](./dns) : les vérifications d'approbation de l'AC et du résolveur.
- [Référence CLI](../reference/cli/) : toutes les commandes et options.
- Pour la logique de diagnostic, consultez la [crate yerd-doctor](/developer/crates/yerd-doctor) et son [code source sur GitHub](https://github.com/forjedio/yerd).
