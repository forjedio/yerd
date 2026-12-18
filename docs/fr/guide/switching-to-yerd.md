---
description: Un guide pas à pas pour passer à Yerd depuis Laravel Herd, Valet ou Lerd - arrêter d'abord les services de l'autre outil, élever Yerd, vérifier, et revenir proprement en arrière.
---

# Passer à Yerd {#switching-to-yerd}

Yerd, [Laravel Herd](https://herd.laravel.com), [Valet](https://laravel.com/docs/valet) et [Lerd](https://github.com/lerd-env/lerd) font tous le même travail au niveau du système pour le développement local, ce qui signifie qu'ils sollicitent tous les **trois mêmes ressources système** :

- **Les ports 80 et 443** - un seul processus peut écouter sur chacun à la fois.
- **Le résolveur `*.test`** - une seule route de résolution du système par TLD (`/etc/resolver/test` sur macOS, ou des fragments systemd-resolved/NetworkManager sur Linux).
- **Une autorité de certification locale approuvée** - chaque outil installe la sienne dans le magasin de confiance du système.

Comme ces ressources n'ont qu'un seul propriétaire, **deux outils ne peuvent pas tourner en même temps** sans se disputer les ports et le DNS. Changer d'outil consiste donc surtout à transmettre proprement ces trois éléments : arrêter l'ancien outil, laisser Yerd prendre les ports et le résolveur, et (si vous revenez un jour en arrière) les lui rendre.

::: tip La seule règle
**Arrêtez les services de l'autre outil avant de lancer `sudo yerd elevate`.** Tout le reste n'est que détail.
:::

Vous hésitez encore ? Découvrez comment Yerd [se compare à Herd, Lerd, Flock et EnvKit](/fr/vs/).

Ce guide concerne le changement d'outil sur des *machines que vous utilisez déjà* pour le développement PHP. Sur une machine vierge, il n'y a rien à migrer - suivez simplement [Premiers pas](./getting-started).

## Avant de commencer {#before-you-start}

- **Le code de vos projets ne risque rien.** Aucun de ces outils ne possède vos sources - ils servent simplement des dossiers. Changer d'outil modifie *ce qui sert* `*.test`, pas vos fichiers. Vous n'avez besoin de déplacer ni de copier aucun projet.
- **Les versions de PHP ne sont pas reprises.** Yerd installe ses propres [builds PHP précompilés](./php-versions) ; il ne réutilise pas le PHP de Herd, de Valet ou de Homebrew. [Premiers pas](./getting-started) explique comment installer la ou les versions dont vous avez besoin.
- **Vous pouvez garder l'ancien outil installé.** Inutile de désinstaller Herd, Valet ou Lerd pour essayer Yerd - vous ne pouvez simplement pas avoir les deux qui *servent* en même temps. Le garder installé rend le retour en arrière trivial.
- **Vos réglages par site peuvent vous suivre.** Yerd [importe](./importing-from-other-tools) la version de PHP, le HTTPS, les domaines et les services de chaque projet depuis Herd, Valet, Lerd, Flock et EnvKit dans un `.yerd.toml`. Il se contente de lire les fichiers de l'autre outil : lancez donc l'import avant de désinstaller cet outil.

::: warning Les sous-domaines se limitent à l'apex par défaut
Si vous comptiez sur Valet ou Herd pour résoudre implicitement *n'importe quel* sous-domaine d'un site (`api.my-app.test`, `admin.my-app.test`, ...), notez que dans Yerd, un site ne répond par défaut qu'à son apex exact `my-app.test`. Enregistrez explicitement ceux dont vous avez besoin, ou rétablissez l'ancien comportement attrape-tout avec `yerd domain add my-app '*.my-app.test'`. Consultez la [référence des domaines](../reference/cli/domains).
:::

## Étape 1 - Arrêter l'autre outil {#step-1-stop-the-other-tool}

Arrêtez ce qui sert actuellement `*.test` pour qu'il libère les ports 80/443 et cesse de répondre au DNS `.test`. Choisissez votre outil :

### Depuis Laravel Herd {#from-laravel-herd}

Herd exécute `nginx` + `dnsmasq` comme services en arrière-plan.

- **Quittez Herd** (ou, dans l'application, mettez en pause ou arrêtez ses services), **ou** depuis le terminal :
  ```sh
  herd stop          # stop Herd's nginx/php/dnsmasq services
  ```
- Herd peut relancer ses services à la connexion. Si vous changez d'outil définitivement, quittez complètement Herd (et envisagez de le retirer des éléments d'Ouverture) pour qu'il ne reprenne pas le port 80 au prochain redémarrage.

### Depuis Laravel Valet {#from-laravel-valet}

Valet exécute `nginx` + `dnsmasq` via Homebrew.

```sh
valet stop         # stop nginx + dnsmasq (releases 80/443 and *.test DNS)
```

Pour aller plus loin et faire aussi supprimer par Valet ses propres points d'accroche DNS et loopback :

```sh
valet uninstall    # removes Valet's nginx/dnsmasq config (keeps your sites list)
```

`valet stop` suffit pour changer d'outil ; `valet uninstall` est destiné à un départ définitif. Lancez
`yerd migrate valet` avant `valet uninstall --force`, qui supprime `~/.config/valet` et, avec lui,
la liste des sites que Yerd importe.

### Depuis Lerd {#from-lerd}

Lerd exécute votre stack dans des **conteneurs Podman sans root**.

```sh
lerd stop          # stop Lerd's containers (frees 80/443)
```

Si un conteneur égaré occupe encore un port, arrêtez-le directement avec `podman stop <name>` (ou `podman ps` pour le trouver).

### Tout autre outil {#any-other-tool}

Le principe est le même : **arrêtez ce qui écoute sur 80/443 et répond à `*.test`.** Pour trouver ce qui occupe les ports :

```sh
# macOS / Linux - who holds 80 and 443?
sudo lsof -nP -iTCP:80 -sTCP:LISTEN
sudo lsof -nP -iTCP:443 -sTCP:LISTEN
```

## Étape 2 - Installer Yerd {#step-2-install-yerd}

Une fois l'autre outil arrêté, suivez **[Premiers pas](./getting-started)** pour installer Yerd et parcourir son accueil du premier lancement - il installe et démarre le démon, installe une version de PHP et parque un dossier de projets, le tout depuis l'application.

Ramenez ensuite vos sites : **Importer depuis…** sur la page **Sites**, ou `yerd migrate herd` (ou `valet`, `lerd`, `flock`), parque les mêmes dossiers, lie les mêmes sites et écrit les réglages de chaque projet. Consultez [Importer depuis d'autres outils](./importing-from-other-tools).

Vous pouvez faire tout cela **avant** l'élévation : sans élévation, Yerd sert sur les [ports de repli sans root](./elevation#the-rootless-fallback) `8080`/`8443`, ce qui vous permet de vérifier que tout fonctionne (`http://my-app.test:8080`) pendant que l'ancien outil est arrêté.

## Étape 3 - Élever Yerd {#step-3-elevate-yerd}

Confiez les trois points d'accroche système à Yerd. Dans l'application de bureau, c'est le bouton **Diagnostic → Tout corriger** ; depuis le terminal :

```sh
sudo yerd elevate          # trust the CA · route *.test · allow 80/443
```

Cela approuve l'autorité de certification locale de Yerd, dirige le résolveur `*.test` vers le DNS de Yerd et permet au démon de servir sur 80/443 (un redirecteur de ports launchd sur macOS, `setcap` sur Linux). Consultez [Élévation et privilèges](./elevation) pour savoir exactement ce que fait chaque étape.

::: tip macOS sauvegarde votre ancien résolveur
Sur macOS, si un `/etc/resolver/test` existe déjà (un reste de Valet ou de Herd), `yerd elevate resolver` **en enregistre une sauvegarde** avant de le remplacer - ce qui permet au [retour en arrière](#switching-back) de restaurer exactement votre DNS précédent. Linux n'a pas de mécanisme de sauvegarde ; le fichier de configuration est simplement ajouté ou supprimé.
:::

## Étape 4 - Vérifier {#step-4-verify}

```sh
yerd doctor        # checks CA trust, the *.test resolver, ports, PHP, and sites
```

`doctor` est la référence pour un changement réussi. Surveillez :

- **`ForeignWebListener`** - quelque chose *d'autre que Yerd* occupe encore le port 80 ou 443. C'est l'ancien outil qui n'est pas complètement arrêté (revenez à l'[étape 1](#step-1-stop-the-other-tool)). Yerd le détecte en recherchant son propre marqueur `Server: yerd` sur le port.
- **Les ports sont revenus à 8080/8443** - l'élévation n'a pas obtenu les ports privilégiés (souvent pour la même raison). Arrêtez à nouveau l'autre outil et relancez `sudo yerd elevate ports`.
- **Résolveur ou autorité de certification non configurés** - relancez la commande `sudo yerd elevate <target>` correspondante.

Ouvrez ensuite `https://my-app.test` - cadenas compris.

::: warning Videz le cache DNS / redémarrez le navigateur
Après les modifications du résolveur, votre système ou votre navigateur peut encore garder en cache l'ancienne réponse (ou une redirection HSTS de l'outil précédent). Si un site `.test` ne se résout pas ou affiche un avertissement de certificat :

```sh
# macOS - flush the DNS cache
sudo dscacheutil -flushcache; sudo killall -HUP mDNSResponder
```

Sur Linux, Yerd recharge pour vous le gestionnaire de résolution pris en charge qu'il a détecté. Redémarrez le navigateur si un site reste bloqué sur l'ancienne autorité de certification ou sur une redirection HTTPS.
:::

## Utilisation côte à côte (sans changer d'outil) {#running-side-by-side-without-switching}

Si vous voulez seulement *essayer* Yerd sans abandonner votre outil actuel, **n'effectuez pas l'élévation**. Laissez l'autre outil propriétaire de 80/443 et de `*.test`, et accédez aux sites de Yerd sur ses ports sans root :

- `http://my-app.test:8080` / `https://my-app.test:8443`

Cela évite tout conflit - mais c'est un mode d'essai, pas l'expérience « il suffit de taper l'URL ». Pour faire de Yerd l'outil par défaut, arrêtez l'autre outil et effectuez l'élévation.

## Revenir en arrière {#switching-back}

Revenir en arrière est l'opération inverse : rendez les trois points d'accroche à l'autre outil.

1. **Annulez l'élévation de Yerd** pour qu'il libère le résolveur, l'approbation de l'autorité de certification et les ports :
   ```sh
   sudo yerd unelevate        # revert all three
   ```
   - Sur **macOS**, `unelevate resolver` **restaure la sauvegarde du résolveur** effectuée à l'étape 3 (ramenant le DNS à son état d'avant Yerd), et `unelevate ports` supprime le redirecteur de ports. Si vous avez utilisé l'[accès LAN](../reference/cli/lan), exécutez aussi `sudo yerd unelevate lan`, sinon le redirecteur LAN continue d'occuper 80/443 et l'autre outil ne peut pas s'y lier.
   - Sur **Linux**, la commande supprime les fragments de résolveur systemd-resolved et NetworkManager du TLD, en conservant le commutateur NetworkManager partagé tant qu'un autre TLD de Yerd l'utilise encore. `setcap` n'a pas d'inverse propre : `unelevate ports` se contente donc d'afficher la commande manuelle (`sudo setcap -r <path-to-yerdd>`) - la laisser est sans danger, mais exécutez-la si vous voulez la faire disparaître.

2. **Arrêtez le démon de Yerd** pour qu'il n'occupe pas les ports quand l'autre outil démarre :
   ```sh
   yerd stop          # or quit the desktop app (which stops the daemon)
   ```

3. **Redémarrez les services de l'autre outil** et laissez-le reprendre les ports, le DNS et sa propre autorité de certification :
   ```sh
   valet start        # Valet  (or `valet install` if you uninstalled it)
   # herd start / launch Herd
   # lerd start
   ```

4. **Videz le cache DNS** (voir l'avertissement ci-dessus) et redémarrez votre navigateur.

::: tip Deux autorités approuvées, ce n'est pas un problème
Revenir en arrière n'*exige* pas de supprimer l'autorité de certification de Yerd - avoir plusieurs autorités locales approuvées dans le magasin du système est sans danger (le navigateur accepte les certificats de n'importe laquelle). `sudo yerd unelevate trust` supprime celle de Yerd si vous voulez un magasin bien rangé ; l'assistant ne supprime jamais que le certificat dont le sujet est `Yerd Local CA`, jamais la racine de quelqu'un d'autre.
:::

## Supprimer complètement Yerd {#removing-yerd-entirely}

Si vous ne comptez pas revenir, faites une désinstallation complète - elle exécute le même `unelevate` (les trois cibles) **avant** de supprimer les binaires, afin que les modifications système soient annulées tant que `yerd-helper` existe encore pour le faire :

```sh
sudo yerd uninstall        # un-elevates, then removes daemon, config, data, binaries
```

Exécutez-la **avec `sudo`** - les modifications de confiance, de résolveur et de ports ne peuvent plus être annulées une fois l'assistant supprimé. Consultez la [référence de désinstallation](../reference/cli/uninstall).

## Voir aussi {#see-also}

- [Premiers pas](./getting-started) - installation et premier site
- [Importer depuis d'autres outils](./importing-from-other-tools) - reprendre les réglages de chaque site
- [Élévation et privilèges](./elevation) - exactement ce que modifient `elevate`/`unelevate`
- [DNS et domaines .test](./dns) - comment fonctionne la résolution de `*.test`
- [HTTPS et certificats](./https) - l'autorité de certification locale et les certificats par site
- [Diagnostic](./diagnostics) - `yerd doctor` et ce qu'il vérifie
