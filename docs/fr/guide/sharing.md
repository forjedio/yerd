# Partager des sites {#sharing-sites}

Yerd peut **publier un site local sur l'internet public** via une URL HTTPS sécurisée,
pour partager un travail en cours, tester un webhook ou faire une démo depuis votre propre machine
sans rien déployer. Cela passe par un fournisseur de tunnel :
[Cloudflare Tunnel](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/)
(`cloudflared`), [ngrok](https://ngrok.com) ou [zrok](https://zrok.io). Chaque
connexion est **sortante uniquement** (aucun port entrant, aucune configuration du routeur, aucun `sudo`),
ce qui correspond au modèle sans root de Yerd.

Le partage est facultatif et se fait site par site. Un site n'est jamais joignable depuis internet tant que
vous ne l'avez pas explicitement partagé. Un site peut être partagé via **plusieurs fournisseurs à
la fois** : chaque partage a sa propre URL publique, et en arrêter un laisse les autres
tourner.

Cloudflare propose deux formules, et vous pouvez utiliser l'une ou l'autre :

- **Partage rapide** : un clic vous donne une URL aléatoire `https://<name>.trycloudflare.com`.
  Pas de compte Cloudflare, pas de configuration, rien à mettre en place. Idéal pour une
  démo rapide ou un test de webhook ponctuel.
- **Tunnels nommés** : un nom d'hôte stable sur **votre propre** domaine géré par Cloudflare
  (par ex. `app.example.com`), adossé à un tunnel de votre compte. Idéal quand vous
  voulez une URL qui ne change pas.

::: warning Quiconque a l'URL peut atteindre votre site
Le partage sert votre site local tel quel. Tant qu'un tunnel est actif, toute personne qui a
l'URL peut le charger, sauf si vous [définissez un mot de passe de partage](#password-protection). Arrêtez
le tunnel quand vous avez terminé. Les URL des tunnels rapides sont impossibles à deviner mais publiques ; les noms
d'hôte des tunnels nommés sont ceux que vous choisissez.
:::

## Avant de partager {#before-you-share}

Chaque fournisseur exécute son propre binaire d'agent, et un partage n'a besoin que de celui du
fournisseur qu'il utilise :

| Fournisseur | Binaire | Compte nécessaire |
| --- | --- | --- |
| Cloudflare | `cloudflared` (2023.3.0 ou plus récent) | Aucun pour un lien rapide ; un compte Cloudflare pour [votre propre domaine](#named-tunnels) |
| ngrok | `ngrok` (3.16.0 ou plus récent pour un domaine statique) | Un authtoken ngrok |
| zrok | `zrok2` (zrok v2) | Un jeton de compte zrok, utilisé une fois pour activer cette machine |

Tous trois sont des [outils](./tooling) gérés : Yerd **les télécharge à la demande**
(builds officielles, vérifiées par somme de contrôle) dans `{data}/tools/`. Aucun n'est fourni avec Yerd,
et rien ne touche à votre système. Une copie déjà présente dans votre `PATH` est détectée et
utilisée à la place ; dès que vous installez la copie propre à Yerd, c'est celle-ci qui a la priorité.

```sh
yerd install tool cloudflared
yerd install tool ngrok
yerd install tool zrok
```

Les outils installés sont aussi des commandes dans `{data}/bin`, ils sont donc dans votre `PATH`
après `yerd path install`. Les mises à jour apparaissent dans **Outils** comme pour tout autre outil
(relancez `yerd install tool <name>` pour mettre à jour depuis la CLI). La désinstallation d'un outil
est refusée tant qu'un partage qui l'utilise est en cours.

Dans l'application de bureau, installez-les, mettez-les à jour et désinstallez-les depuis **Outils**. Le
panneau [Fournisseurs](#tunnel-providers) de la page **Partage** indique quel binaire utilise chaque
fournisseur (**Copie de Yerd** ou **Trouvé dans le PATH**), avec **Ouvrir Outils**
quand il manque et **Mettre à jour** quand une mise à jour est disponible.

## Fournisseurs de tunnel {#tunnel-providers}

Yerd partage via trois fournisseurs de tunnel : Cloudflare,
[ngrok](https://ngrok.com) et [zrok](https://zrok.io). Chacun conserve son propre
compte et ses propres URL. Sur la page **Partage**, **Fournisseurs** ouvre le
panneau **Fournisseurs de tunnel** : les fournisseurs sont listés à gauche avec un statut,
les réglages du fournisseur sélectionné sont à droite, et **Par défaut pour les
partages** se trouve sous la liste.

| Statut | Signification |
| --- | --- |
| **Prêt** | Le fournisseur peut partager. |
| **À configurer** | Le binaire est présent, mais l'étape du compte n'est pas encore faite (ngrok : aucun authtoken enregistré ; zrok : cette machine n'est pas activée). |
| **Non installé** | Aucun binaire n'a été trouvé. Installez-le depuis **Outils** (ou `yerd install tool ngrok` / `yerd install tool zrok`). |

Chaque volet commence par le binaire utilisé (voir [Avant de partager](#before-you-share))
et un bouton **Revérifier** à utiliser après en avoir installé un.

Depuis la CLI, `yerd tunnel providers` affiche le même aperçu.

### Cloudflare {#cloudflare}

Le volet Cloudflare affiche le binaire `cloudflared`, connecte votre compte
Cloudflare et crée, redémarre ou supprime le tunnel de votre domaine (voir
[Tunnels nommés](#named-tunnels)). Les liens rapides ne nécessitent
aucun compte : Cloudflare est donc prêt dès que `cloudflared` est installé.

Désinstaller `cloudflared` conserve votre connexion Cloudflare et vos tunnels.

<ThemedImage light="/images/share-setup-light.webp" dark="/images/share-setup-dark.webp" alt="Le volet Cloudflare du panneau Fournisseurs : le cloudflared de Yerd installé, le compte Cloudflare connecté et le tunnel du domaine en ligne avec deux sites" />

### ngrok {#ngrok}

1. Installez ngrok depuis **Outils**.
2. Copiez votre authtoken depuis [dashboard.ngrok.com](https://dashboard.ngrok.com)
   et collez-le dans le champ **Authtoken**, puis cliquez sur **Enregistrer**.
3. Saisissez éventuellement votre **Domaine statique** (les offres gratuites en incluent un), par exemple
   `name.ngrok-free.app`. Un `https://` collé et un `/` final sont retirés.
   Laissez-le vide pour utiliser l'adresse qu'ngrok attribue à votre compte (sur les offres
   gratuites, un domaine de développement fixe qui ne change pas d'un partage à l'autre).

L'authtoken est stocké dans le [fichier de configuration](../reference/configuration#tunnel) de Yerd
(que seul votre utilisateur peut lire) et transmis à ngrok sous la forme `NGROK_AUTHTOKEN`. Il
n'est jamais écrit dans votre profil de shell ni dans la configuration propre à ngrok, et Yerd ne
l'affiche jamais qu'en masqué (`2fXk••••••••Qa`). **Remplacer** le change, **Supprimer le jeton**
l'efface. ngrok vérifie le jeton au démarrage d'un partage, si bien qu'un jeton mal saisi
reste affiché **Prêt** jusque-là.

<ThemedImage light="/images/share-providers-ngrok-light.webp" dark="/images/share-providers-ngrok-dark.webp" alt="Le volet ngrok du panneau Fournisseurs : le ngrok 3.39.13 de Yerd, un authtoken enregistré affiché masqué et le domaine statique acme-demo.ngrok-free.app" />

```sh
pbpaste | yerd tunnel ngrok token          # read the token from stdin
yerd tunnel ngrok domain name.ngrok-free.app
yerd tunnel ngrok token --clear
```

### zrok {#zrok}

zrok s'active une fois par machine avec un jeton de compte zrok :

1. Installez zrok depuis **Outils**.
2. Copiez votre jeton de compte depuis [zrok.io](https://zrok.io), collez-le dans
   **Activer cette machine** et cliquez sur **Activer**.

Yerd exécute `zrok2 enable` dans **son propre environnement zrok** sous le répertoire de
données (`{data}/tunnel/zrok`), si bien que votre propre `~/.zrok2` n'est jamais touché, et
un zrok que vous avez activé vous-même n'affecte pas Yerd. zrok conserve le jeton de compte
dans cet environnement ; Yerd n'en stocke pas de seconde copie. Pendant l'exécution de `zrok2 enable`
(quelques secondes), le jeton est passé sur sa ligne de commande : les autres utilisateurs
de la même machine pourraient donc brièvement le voir dans la liste des processus.

**Désactiver** exécute `zrok2 disable`, ce qui détache cette machine de votre compte zrok,
pour que vous puissiez la réactiver avec n'importe quel jeton de compte. Si zrok refuse la désactivation
(par exemple parce que le jeton de compte a été révoqué), l'environnement local est
conservé et l'erreur est affichée.

<ThemedImage light="/images/share-providers-zrok-light.webp" dark="/images/share-providers-zrok-dark.webp" alt="Le volet zrok du panneau Fournisseurs : le zrok2 2.0.11 de Yerd avec cette machine activée et un bouton Désactiver" />

```sh
pbpaste | yerd tunnel zrok enable
yerd tunnel zrok disable
```

### Fournisseur par défaut {#default-provider}

**Par défaut pour les partages** (ou `yerd tunnel default <cloudflare|ngrok|zrok>`)
choisit le fournisseur qu'utilise un nouveau partage, sauf si vous en choisissez un autre. Au départ, c'est
Cloudflare.

## Partage rapide {#quick-share}

La façon la plus rapide de mettre un site en ligne :

```sh
yerd tunnel share app        # -> https://calm-river-1234.trycloudflare.com
yerd tunnel status           # see live shares, their provider and URLs
yerd tunnel status --qr      # ... with a QR code under each URL, for a phone
yerd tunnel stop app         # take it back offline
```

`share` utilise le [fournisseur par défaut](#default-provider) (Cloudflare sauf si vous
l'avez changé) ; `--provider cloudflare|ngrok|zrok` en choisit un autre. Un fournisseur
qui n'est pas prêt produit une erreur qui indique ce qu'il faut configurer ; Yerd ne se rabat jamais sur
un autre fournisseur. `stop` sans `--provider` arrête tous les partages du
site (sa correspondance sur votre propre domaine n'est pas touchée) ; avec `--provider`, il n'arrête que
celui-là.

`share` attend que le fournisseur signale le partage comme en ligne, puis affiche
l'URL. S'il ne peut pas passer en ligne (par exemple, pas de réseau), le partage est arrêté
et la commande échoue en donnant la raison : un partage signalé en échec ne se met donc jamais en ligne
plus tard.

Les tunnels rapides sont **éphémères** :

- L'URL change à chaque démarrage, et ils sont détruits quand vous les arrêtez
  ou que le démon s'arrête. Ils ne sont jamais repris au redémarrage du démon.
- Une fois en ligne, un tunnel rapide dont le `cloudflared` plante est redémarré
  automatiquement, mais Cloudflare attribue une **nouvelle URL** à chaque redémarrage. Consultez
  `yerd tunnel status` (ou la page Partage) pour l'URL actuelle.
- Ils sont soumis aux limites des tunnels rapides de Cloudflare (environ 200 requêtes simultanées,
  et pas de server-sent events) : ils sont faits pour le développement, pas pour du trafic
  de production.

::: tip « Server IP address could not be found » ?
C'est le résolveur DNS de votre machine, pas Yerd : certains résolveurs de FAI ne résolvent pas
les noms `*.trycloudflare.com` tout récents. Faites pointer le DNS de votre système vers `1.1.1.1` ou
`8.8.8.8` et l'URL se résout immédiatement.
:::

## Partager via ngrok {#share-through-ngrok}

```sh
yerd tunnel share app --provider ngrok                 # your static domain, if saved
yerd tunnel share blog --provider ngrok --random-url   # your account's ngrok address
yerd tunnel stop app --provider ngrok
```

- Installez ngrok depuis **Outils** (ou `yerd install tool ngrok`). Une copie dans votre
  `PATH` fonctionne aussi, mais elle doit être en **ngrok 3.16.0 ou plus récent** pour utiliser un domaine
  statique (les agents plus anciens ne connaissent pas l'option `--url`).
- Enregistrez votre authtoken dans le panneau **Fournisseurs** (ou `yerd tunnel ngrok token`).
- Avec un [domaine statique](#ngrok) enregistré, les partages l'utilisent sauf si vous choisissez
  l'**URL du compte** (`--random-url`). Un seul partage à la fois peut occuper le domaine statique ;
  l'application de bureau le désactive tant que le partage d'un autre site l'utilise,
  et depuis la CLI, c'est l'erreur d'ngrok qui vous le signale. `--random-url` n'aide que lorsque
  l'adresse de votre compte diffère du domaine statique enregistré. Si le domaine
  enregistré **est** le domaine de développement de votre compte (le cas habituel avec l'offre gratuite),
  `--random-url` aboutit au même domaine et échoue de la même façon : partagez alors le
  second site via un autre fournisseur ou un autre domaine ngrok.
- Sans domaine statique, ou avec `--random-url`, le partage utilise l'adresse
  qu'ngrok attribue à votre compte. Sur les offres gratuites, c'est un domaine de développement fixe, il
  ne change donc pas d'un partage à l'autre ; `--random-url` signifie seulement « ne pas utiliser
  le domaine statique enregistré dans Yerd », pas « donnez-moi une nouvelle adresse ».
- Les offres gratuites limitent le nombre d'agents simultanés : un second partage ngrok peut
  donc échouer avec l'erreur propre à ngrok (par exemple `ERR_NGROK_108`). Yerd affiche cette
  erreur telle quelle.
- L'offre gratuite d'ngrok affiche aux navigateurs une page d'avertissement unique avant votre site ;
  les webhooks et les clients d'API ne sont pas concernés.
- L'inspecteur web local d'ngrok (port 4040) est désactivé pour les partages de Yerd, afin que
  plusieurs agents ne se le disputent jamais.

## Partager via zrok {#share-through-zrok}

```sh
yerd tunnel share app --provider zrok
yerd tunnel stop app --provider zrok
```

- Installez zrok depuis **Outils** et [activez cette machine](#zrok) d'abord. Jusque-là,
  un partage zrok est refusé avec un renvoi vers `yerd tunnel zrok enable`.
- Chaque partage zrok est un partage public avec une **nouvelle URL à chaque démarrage**.
- Arrêter un partage le supprime de votre compte zrok. Un partage qui a dû être
  tué de force (il a ignoré le signal d'arrêt pendant cinq secondes) peut subsister dans la
  console zrok jusqu'à ce que zrok le fasse expirer.
- La désactivation de zrok est refusée tant qu'un partage zrok est en cours, et la désinstallation
  d'ngrok ou de zrok est refusée tant qu'un partage qui l'utilise est en cours.

Les partages via ngrok et zrok sont détruits quand le démon s'arrête et ne sont pas
repris à son redémarrage. Une modification du [proxy sortant](./corporate-networks)
s'applique aux partages démarrés après le changement ; redémarrez un partage pour qu'il la prenne en compte.

## Tunnels nommés Cloudflare (votre propre domaine) {#named-tunnels}

Les tunnels nommés publient un site sur un **nom d'hôte stable, sur un domaine que vous gérez déjà
dans Cloudflare**. Ils nécessitent une connexion unique à votre compte Cloudflare dans le navigateur.

::: tip Cloudflare uniquement
Les tunnels nommés n'existent que pour Cloudflare. L'équivalent le plus proche chez ngrok est un
[domaine statique](#ngrok) : chaque partage ngrok utilise cette même adresse, mais elle est sur
le domaine d'ngrok (comme `name.ngrok-free.app`), pas le vôtre, et un seul site peut
l'occuper à la fois. Les partages zrok reçoivent une nouvelle URL à chaque démarrage.
:::

Yerd utilise un tunnel unique et consolidé qui sert tous les sites que vous exposez (un seul
processus, une seule configuration) : vous créez le tunnel une fois, puis vous choisissez simplement quels
sites sont en ligne.

### 1. Connecter votre compte Cloudflare {#_1-connect-your-cloudflare-account}

```sh
yerd tunnel login
```

Cette commande ouvre votre navigateur pour autoriser Yerd sur l'une de vos zones Cloudflare. Le
certificat du compte est stocké dans le répertoire de données du démon et ne quitte jamais
votre machine. Après la connexion, Yerd résout et affiche le **domaine autorisé**
(par ex. `example.com`) pour que vous sachiez quels noms d'hôte vous pouvez utiliser.

### 2. Créer un tunnel {#_2-create-a-tunnel}

```sh
yerd tunnel create my-tunnel
```

Yerd prend en charge un seul tunnel nommé à la fois ; supprimez-le avant d'en créer un autre.

### 3. Exposer un site {#_3-expose-a-site}

Créez l'enregistrement DNS d'un nom d'hôte public sur votre domaine autorisé, puis associez-y
un site :

```sh
yerd tunnel route my-tunnel app.example.com   # create the proxied DNS record
yerd tunnel set-host app app.example.com      # record the mapping, go live
yerd tunnel list                              # show the tunnel, exposed sites, and domain
```

Définir un nom d'hôte suffit : le démon démarre le tunnel nommé s'il
ne tourne pas déjà. Ajouter ou retirer un site ne redémarre jamais le tunnel, si bien que
les sites déjà exposés restent en ligne pendant que vous modifiez les autres.

Pour cesser d'exposer un site :

```sh
yerd tunnel set-host app --clear           # remove the mapping
```

Effacer le **dernier** nom d'hôte arrête le tunnel nommé.

### Rester en ligne {#staying-online}

Le démon supervise le tunnel nommé tant qu'au moins un site a un
nom d'hôte :

- **Redémarrage automatique.** Si `cloudflared` s'arrête ou perd sa connexion à
  Cloudflare, il est redémarré avec un délai d'attente d'au plus 30 secondes, et il continue de
  réessayer aussi longtemps qu'il le faut (y compris des heures d'indisponibilité). Il n'y a pas
  d'état d'abandon.
- **Reprise au démarrage.** Au démarrage du démon, celui-ci remet le tunnel nommé
  en ligne si un site a un nom d'hôte (et que vous êtes connecté avec un tunnel créé).
  Tout `cloudflared` orphelin laissé par un démon qui a planté est d'abord arrêté,
  pour qu'un ancien connecteur ne puisse pas continuer à servir une configuration périmée.
- **Arrêt.** `yerd tunnel unpublish` arrête le tunnel jusqu'au prochain changement de nom d'hôte
  ou démarrage du démon. Pour garder le tunnel nommé
  hors ligne d'un redémarrage à l'autre, effacez ses noms d'hôte (`set-host <site> --clear`).
  `yerd tunnel publish` le redémarre (il ne redémarre jamais un tunnel en ligne).

### États du tunnel {#tunnel-states}

`yerd tunnel status` et la page Partage indiquent l'état réel côté edge, et pas seulement
si un processus existe :

| État | Signification |
| --- | --- |
| `connecting` | `cloudflared` démarre et n'a pas encore atteint l'edge de Cloudflare. |
| `online` | Connecté à l'edge et en train de servir les requêtes. |
| `reconnecting` | Il était en ligne, mais la connexion à l'edge a été perdue ; `cloudflared` est en train de se rétablir. |
| `failed` | Le processus s'est arrêté ou ne s'est jamais connecté. Affiché `failed, retrying` car il est redémarré après le délai d'attente. Un partage rapide qui ne parvient pas du tout à démarrer est supprimé et signalé comme une erreur. |

En cas de problème, l'erreur la plus récente de `cloudflared` est affichée
sous le tunnel (sous forme de ligne `error:` dans la CLI).

## Dans l'application de bureau {#in-the-desktop-app}

L'[application de bureau](./desktop-app) a une page **Partage** dans la barre latérale (également
accessible depuis la palette de commandes). Quand un site est partagé, l'élément de la barre latérale
affiche un compteur.

- Les cartes **Fournisseurs** en haut affichent le statut de chaque fournisseur (Cloudflare
  **Connecté**, ngrok **Jeton enregistré**, zrok **Activé**, ou **Non installé** /
  **Non configuré**) ; **Gérer** ouvre le panneau Fournisseurs.
- En dessous, **Partages** liste chaque partage avec l'icône du fournisseur, le site,
  le fournisseur et le type (Cloudflare **Lien rapide** ou **Votre domaine**, ngrok
  **Domaine réservé** ou **URL du compte**, zrok **Partage public**), un point de statut
  et son adresse publique. Le filtre **Tous / Cloudflare / ngrok / zrok** restreint
  la liste. Dans une fenêtre plus étroite, la liste devient un tableau (site, fournisseur,
  URL publique et statut) et les détails d'un partage s'ouvrent dans un panneau latéral.

  <ThemedImage light="/images/share-light.webp" dark="/images/share-dark.webp" alt="La page Partage avec les cartes des fournisseurs Cloudflare, ngrok et zrok, le filtre Tous / Cloudflare / ngrok / zrok, et un lien rapide Cloudflare protégé par mot de passe sélectionné, dont le site est aussi partagé via ngrok" />

- Sélectionner un partage affiche ses détails : le badge du fournisseur, l'**URL publique**
  avec **Copier**, **Ouvrir** et un bouton QR qui affiche un code à scanner avec un téléphone
  (masqué tant que le partage est en échec), une bande **Fournisseur** / **Site local** / **Statut**
  avec l'état du partage (Connexion, En cours, Reconnexion, Échec, nouvel essai),
  sa dernière erreur et le binaire utilisé, les autres partages du site sous **est aussi
  partagé** (chacun avec **Ouvrir**) plus **Partager aussi via** pour les fournisseurs par lesquels il
  n'est pas encore partagé, les éventuels [avertissements préalables](#preflight-warnings) en
  ambre, et des notes sur les limites d'un lien rapide Cloudflare ou sur la page d'avertissement
  d'ngrok pour les navigateurs. Un partage par site propose **Arrêter le partage** ; un partage sur domaine propose
  **Retirer du domaine**, plus **Démarrer le tunnel** quand des sites sont exposés mais qu'aucun
  tunnel ne tourne (par exemple après `yerd tunnel unpublish`) ou
  **Redémarrer le tunnel** quand il a échoué. Un tunnel en échec réessaie déjà de lui-même ;
  le redémarrer prend en compte un `cloudflared` fraîchement installé. Les autres sites exposés ne sont
  jamais interrompus.
- Le bouton clé définit ou supprime le [mot de passe de
  partage](#password-protection). Les partages protégés affichent une icône de clé dans la liste.
- **Partager un site** ouvre une seule boîte de dialogue : choisissez un site, un **Fournisseur** (celui par défaut est
  présélectionné ; un fournisseur qui n'est pas prêt propose **Configurer**, qui ouvre le
  panneau Fournisseurs sur lui), puis l'URL. Pour ngrok avec un domaine statique enregistré,
  choisissez **Domaine statique** ou **URL du compte**. Si le site est déjà partagé
  via un autre fournisseur, une note indique que le nouveau partage ajoute une seconde URL publique.
  Pour Cloudflare, choisissez **Lien rapide** ou **Votre domaine**. Pour votre domaine, le
  **Nom d'hôte public** est
  prérempli avec `{site}.{your-domain}` et doit rester sur ce domaine ; tant que
  Yerd ne connaît pas votre domaine autorisé, le champ reste vide et **Partager** reste
  désactivé. Le partage crée l'enregistrement DNS et le démon met le tunnel en ligne.
  Retirer le dernier site le remet hors ligne.

  <ThemedImage light="/images/share-new-light.webp" dark="/images/share-new-dark.webp" alt="La boîte de dialogue Partager un site partageant portal via ngrok, avec les cartes des fournisseurs Cloudflare, ngrok et zrok et l'option Domaine statique sélectionnée" />

- **Fournisseurs** ouvre le panneau [Fournisseurs de tunnel](#tunnel-providers). Son
  volet Cloudflare contient le reste : le `cloudflared` utilisé (avec un lien vers
  Outils pour l'installer ou le mettre à jour), la connexion de votre compte Cloudflare, et
  la création, le démarrage ou la suppression du tunnel de votre domaine. Les volets ngrok et zrok
  configurent ces fournisseurs, et **Par défaut pour les partages** choisit celui
  par défaut. Fermer la boîte de dialogue de connexion avant d'avoir autorisé dans le navigateur
  annule la connexion.
- Le menu `⋯` de chaque site sur la [page Sites](./sites) propose aussi un raccourci **Partager
  publiquement…** qui mène directement au partage de ce site, sans passer
  d'abord par la page Partage :

  <ThemedImage light="/images/share-site-light.webp" dark="/images/share-site-dark.webp" alt="Le menu ··· de l'inspecteur de site sur la page Sites, avec Partager publiquement… mis en évidence" />

## Comment les requêtes atteignent votre site {#how-requests-reach-your-site}

Chaque tunnel, quel que soit le fournisseur, se connecte à un écouteur dédié, limité à loopback,
à l'intérieur du démon plutôt qu'aux ports qui servent le trafic `.test`,
si bien que modifier les redirections
de ports ou l'[élévation](./elevation) pendant un partage ne casse pas le tunnel.
Cet écouteur consulte le nom d'hôte **public**, trouve le site auquel il appartient,
et le sert via le même pipeline que les requêtes locales (règles de proxy, fichiers
statiques, règles de routage, PHP). Cloudflare, ngrok et zrok transmettent tous le nom d'hôte public
sans modification : le même site et son [mot de passe de
partage](#password-protection) s'appliquent donc sur chaque fournisseur. Un nom d'hôte public qui
n'est associé à aucun site reçoit une `404`.

Pour votre application, une requête passée par un tunnel se présente ainsi :

- `HTTP_HOST` et `SERVER_NAME` sont le nom d'hôte **public** (par exemple
  `app.example.com` ou `calm-river-1234.trycloudflare.com`), jamais le nom
  `.test`, si bien que les URL générées par votre app pointent vers l'adresse publique.
- `HTTPS=on` et `SERVER_PORT=443`, car les visiteurs utilisent HTTPS sur l'edge du
  fournisseur. Il n'y a pas de redirection HTTP vers HTTPS, et les frameworks n'ont pas besoin
  de configurer `TrustProxies` pour obtenir le bon hôte et le bon schéma.
- `REMOTE_ADDR` vaut `127.0.0.1` pour chaque visiteur.

::: danger Les outils réservés à localhost deviennent publics
Comme chaque visiteur passant par un tunnel semble venir de `127.0.0.1`, tout ce que votre
app n'active que pour les requêtes locales (Laravel Debugbar, Telescope, Clockwork,
le profiler de Symfony, une page d'administration filtrée par IP) est visible par quiconque a
l'URL de partage. Désactivez ces outils (ou définissez un [mot de passe de
partage](#password-protection)) tant qu'un site est partagé.
:::

### Laravel {#laravel}

Un site Laravel fonctionne en grande partie tel quel via un partage : Yerd lui transmet l'hôte public,
`HTTPS=on` et le port 443, si bien que `url()`, `route()`, les redirections et `asset()` pointent vers
l'adresse publique sans configurer `TrustProxies`, et Livewire, Inertia et les
formulaires ordinaires continuent de fonctionner. Quelques points demandent d'abord votre attention.

::: warning Compilez vos assets Vite
Le serveur de développement de Vite (`npm run dev`) tourne sur votre machine à `localhost:5173`, que
les visiteurs ne peuvent pas atteindre via un partage : les pages se chargent sans leur CSS ni leur JS.
Arrêtez le serveur de développement et lancez `npm run build` avant de partager, et recompilez
après chaque modification du code front-end. Yerd vous avertit au démarrage d'un partage si le serveur de développement
tourne (la racine web contient un fichier `hot`), ou quand un site Laravel a une configuration
Vite mais pas de build de production (`public/build/manifest.json` est absent). Un
site dont les pages n'utilisent pas `@vite` (la page d'accueil d'une app toute neuve, par exemple) peut ignorer
ce second avertissement.
:::

::: warning Ne fixez pas SESSION_DOMAIN sur .test
Si `.env` définit `SESSION_DOMAIN` à `.app.test`, les navigateurs rejettent le cookie de
session sur le nom d'hôte public, et les connexions comme les formulaires protégés par CSRF échouent. Supprimez
cette valeur, ou mettez-la à `null`, pendant le partage. Yerd vous en avertit au démarrage
d'un partage.
:::

::: info Ce qui lit APP_URL pointe toujours vers .test
Tout ce qui construit une URL à partir de `APP_URL` plutôt que de la requête en cours continue
d'utiliser l'adresse `.test` : les liens dans les e-mails et notifications en file d'attente, les tâches
planifiées et les commandes `artisan`, `Storage::url()` sur le disque `public`, un
`ASSET_URL` que vous avez défini, et les URL signées générées dans une file. Définissez `APP_URL`
(et `ASSET_URL`, si vous l'utilisez) sur l'URL du partage le temps de tester ces cas, puis remettez
l'ancienne valeur.
:::

::: info Les websockets et l'authentification SPA ont besoin de leur propre configuration
Laravel Reverb et les autres serveurs websocket ne passent pas par le partage : Echo
se connecte à l'hôte intégré à votre bundle JS (comme `VITE_REVERB_HOST`), si bien que
les fonctionnalités temps réel ne fonctionnent qu'en local. L'authentification SPA de Sanctum
par cookies nécessite le nom d'hôte du partage dans `SANCTUM_STATEFUL_DOMAINS`.
:::

::: info Les outils réservés au local deviennent publics
Debugbar, Telescope, la gate locale d'Horizon, Clockwork et les pages restreintes par IP
traitent chaque visiteur passant par un tunnel comme `127.0.0.1` (voir l'avertissement ci-dessus). Désactivez-les
ou définissez un [mot de passe de partage](#password-protection) tant que le site est partagé.
Tant qu'un partage est protégé par mot de passe, l'authentification Basic ou par jeton bearer de votre app
ne reçoit pas son en-tête `Authorization`.
:::

### WordPress {#wordpress}

WordPress construit ses liens à partir de ses options enregistrées `home` et `siteurl` : un site
installé en `https://app.test` redirigerait donc normalement les visiteurs publics vers
`.test`. Pour les requêtes passant par un tunnel vers un site WordPress, Yerd injecte un petit
script `auto_prepend_file` qui remplace l'hôte de `home` et `siteurl` par
l'hôte public (en conservant le chemin de chaque URL), pour cette requête uniquement. Les requêtes `.test` locales ne sont pas affectées, et rien
n'est modifié dans les fichiers du site.

Limites de cette substitution :

- **Rien n'est écrit dans la base de données.** Enregistrer **Settings > General** via le
  tunnel conserve l'URL locale enregistrée : le site fonctionne donc toujours sur `.test`
  ensuite. Les URL absolues déjà stockées dans le contenu des articles (images, liens) ne sont
  pas réécrites et pointent toujours vers `.test`.
- **Interactions avec `auto_prepend_file`.** La substitution est transmise à PHP-FPM sous forme de
  `PHP_VALUE` par requête, que FPM conserve sur le worker qui l'a servie. Tant que
  ce worker n'est pas recyclé, elle peut masquer un `auto_prepend_file` que vous avez défini dans votre
  propre `php.ini` pour les requêtes suivantes sur le même worker (le script lui-même ne fait
  rien pour les requêtes hors tunnel). Un `auto_prepend_file` défini au niveau du site dans `.user.ini`
  (par exemple par une extension de sécurité) a au contraire la priorité, auquel cas
  la substitution de l'URL publique ne s'applique pas. La [connexion WordPress
  en un clic](./sites#wordpress-one-click-admin-login) utilise le même mécanisme et
  a la même propriété.

## Protection par mot de passe {#password-protection}

Tout site partagé peut exiger un mot de passe. Les visiteurs sont invités à le saisir par leur navigateur
(authentification HTTP basic) ; **n'importe quel nom d'utilisateur** fonctionne avec le bon mot de passe.

```sh
yerd tunnel password app 's3cret'   # protect app on every tunnel
yerd tunnel password app --clear    # remove it
```

- Le mot de passe s'applique au site sur tous les partages (rapide, nommé, ngrok et
  zrok), et prend effet à la requête suivante, sans rien redémarrer.
- L'accès local en `.test` ne demande jamais de mot de passe.
- Yerd vérifie lui-même le mot de passe et retire l'en-tête `Authorization` avant que
  la requête n'atteigne PHP. Tant qu'un partage est protégé, votre app ne reçoit jamais
  d'en-tête `Authorization` des requêtes passant par le tunnel : son authentification Basic ou par jeton
  bearer (une API, par exemple) ne fonctionnera pas via ce partage.
- Il est stocké en clair dans le [fichier de configuration](../reference/configuration#tunnel) en `0600`
  et n'est jamais renvoyé à la CLI ni à l'application de bureau. Considérez-le comme une barrière
  légère pour un partage de développement, pas comme une authentification de production. Le nombre
  de tentatives n'est pas limité.
- Les réponses servies derrière le mot de passe sont exclues du cache partagé de Cloudflare :
  Yerd les marque `Cache-Control: private` (en retirant `public` et
  `s-maxage`) et supprime les en-têtes de type `CDN-Cache-Control`, car le cache de l'edge
  ne tient pas compte du mot de passe. Les navigateurs continuent de mettre en cache selon votre app ou vos
  [en-têtes de réponse](../reference/cli/headers). Les pages que l'edge a mises en cache
  pendant que le partage était ouvert peuvent encore être servies jusqu'à leur expiration : définissez donc le
  mot de passe avant de partager tout ce que votre app marque comme pouvant être mis en cache publiquement.

## Avertissements préalables {#preflight-warnings}

Au démarrage d'un partage (`share`, `set-host`, `publish`, ou reprise du
tunnel nommé par le démon), Yerd vérifie si le site présente des configurations qui ne fonctionnent pas pour les visiteurs publics
et affiche un avertissement : sous forme de lignes `warning:` dans la sortie des commandes share et status de la CLI,
et dans l'application de bureau sous forme de notification au démarrage du partage et en ambre
dans les détails du partage. Les avertissements ne bloquent jamais le partage.

- **Serveur de développement Vite lancé.** La racine web contient un fichier `hot`, si bien que les navigateurs
  des visiteurs essaient de charger les assets depuis `localhost` sur leur propre machine. Arrêtez
  `npm run dev` et lancez `npm run build` avant de partager.
- **Pas de build de production Vite.** Un site Laravel (il a un fichier `artisan`) avec un
  `vite.config.*` mais pas de `public/build/manifest.json`. Les pages qui chargent leurs assets
  avec `@vite` n'auraient ni CSS ni JS : lancez donc `npm run build` avant de
  partager.
- **`SESSION_DOMAIN` fixé sur le TLD local.** Si `.env` définit `SESSION_DOMAIN`
  à `.app.test` (ou à n'importe quoi sous votre TLD), les cookies de session sont rejetés sur
  le nom d'hôte public et les connexions échouent. Supprimez cette valeur, ou mettez-la à `null`, pendant le
  partage.

Les avertissements sont calculés une seule fois, au démarrage du partage. Une fois la cause corrigée, ils
disparaissent au prochain démarrage du partage (arrêtez et partagez de nouveau, ou redéfinissez le nom
d'hôte).

## Supprimer un tunnel nommé {#removing-a-named-tunnel}

```sh
yerd tunnel delete my-tunnel
```

Cette commande arrête le tunnel, le supprime de votre compte Cloudflare, retire ses identifiants
locaux et efface les correspondances des sites exposés, pour repartir de zéro. Les
**enregistrements DNS** que vous avez créés avec `set-host`/`route` ne sont *pas* supprimés : supprimez-les
dans le tableau de bord Cloudflare si vous n'en voulez plus.

## Comment cela reste sûr {#how-it-stays-safe}

- Chaque agent de tunnel s'exécute **sans privilèges**, sous l'utilisateur du démon. Le partage n'invoque jamais
  l'assistant privilégié et n'ouvre jamais de port d'écoute public : le tunnel
  se connecte vers l'extérieur, et l'écouteur d'origine auquel il se connecte n'est lié qu'à `127.0.0.1`.
- Le certificat du compte et les identifiants de chaque tunnel se trouvent dans un répertoire `0700`
  appartenant au démon ; l'application de bureau ne les lit jamais.
- Rien n'est partagé tant que vous ne le demandez pas, et les tunnels rapides ainsi que les partages ngrok et zrok sont
  détruits à l'arrêt du démon.
- L'authtoken ngrok n'est transmis à ngrok que sous la forme `NGROK_AUTHTOKEN`, jamais sur sa
  ligne de commande, et Yerd exécute ngrok avec son propre fichier de configuration : votre
  `ngrok.yml` n'est donc jamais lu. Si ngrok répète le jeton dans une erreur, Yerd
  le remplace par `***` dans l'erreur signalée et dans le journal du partage quand le
  partage échoue, plante ou s'arrête. Un partage qui continue de tourner après l'avoir répété
  (par exemple après la révocation du jeton) le garde dans son journal, que seul votre utilisateur
  peut lire, jusqu'à l'arrêt du partage.

## Référence des commandes {#command-reference}

Voir la [référence CLI de `yerd tunnel`](../reference/cli/tunnel) pour chaque commande
et option. Les correspondances persistées se trouvent dans la section `[tunnel]` du [fichier
de configuration](../reference/configuration#tunnel).
