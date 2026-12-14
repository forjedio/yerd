# Tunnel {#tunnel}

Les commandes `yerd tunnel` publient un site local sur l'internet public via un
fournisseur de tunnel :
[Cloudflare Tunnel](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/)
(`cloudflared`), ngrok ou zrok. La connexion est uniquement sortante : aucun
port entrant, aucun `sudo`. Le [guide Partager des sites](../../guide/sharing)
présente le modèle, les deux niveaux de Cloudflare (tunnels rapides et tunnels
nommés) et les autres fournisseurs ; cette page est la référence des commandes.

::: info Chaque fournisseur a besoin de son binaire
Un partage nécessite l'agent de son fournisseur : `cloudflared` (2023.3.0 ou
plus récent), `ngrok` ou `zrok2`. Yerd utilise celui déjà présent dans votre
`PATH`, ou bien `yerd install tool cloudflared|ngrok|zrok` (voir
[Outils](./tooling)) récupère la version officielle (somme de contrôle vérifiée)
dans le répertoire de données du démon ; aucun n'est fourni avec Yerd. Une fois
installée, la copie de Yerd est prioritaire sur celle du `PATH`. Un partage
rapide Cloudflare ne nécessite aucun compte ; les tunnels nommés nécessitent un
`yerd tunnel login` unique, ngrok nécessite un authtoken
(`yerd tunnel ngrok token`) et zrok nécessite que cette machine soit activée
(`yerd tunnel zrok enable`).
:::

## Commandes {#commands}

| Commande | Description |
| --- | --- |
| `yerd tunnel share <SITE> [--provider P] [--random-url]` | Partage un site via le fournisseur par défaut, ou `P` (`cloudflare`, `ngrok`, `zrok`). |
| `yerd tunnel stop <SITE> [--provider P]` | Arrête le partage d'un site (tous ses partages, ou seulement celui via `P`). |
| `yerd tunnel status [--qr]` | Affiche les partages actifs avec leur fournisseur, et l'état d'installation de `cloudflared`. `--qr` ajoute un QR code par URL de partage. |
| `yerd tunnel login` | Se connecte à un compte Cloudflare (ouvre un navigateur) pour les tunnels nommés. |
| `yerd tunnel create <NAME>` | Crée un tunnel nommé sur le compte connecté. |
| `yerd tunnel delete <NAME>` | Supprime un tunnel nommé et l'oublie localement. |
| `yerd tunnel list` | Liste le tunnel nommé, les sites exposés et le domaine autorisé. |
| `yerd tunnel route <TUNNEL> <HOSTNAME>` | Crée l'enregistrement DNS proxifié pour un nom d'hôte. |
| `yerd tunnel set-host <SITE> [HOSTNAME] [--clear]` | Définit ou efface le nom d'hôte public d'un site (démarre le tunnel nommé si nécessaire). |
| `yerd tunnel password <SITE> [PASSWORD] [--clear]` | Définit ou efface le mot de passe de partage d'un site. |
| `yerd tunnel publish` | Démarre le tunnel nommé s'il ne tourne pas. Ne redémarre jamais un tunnel actif. |
| `yerd tunnel unpublish` | Arrête le tunnel nommé jusqu'au prochain changement de nom d'hôte ou démarrage du démon. |
| `yerd tunnel providers` | Affiche les fournisseurs de tunnel, leur disponibilité et leurs réglages. |
| `yerd tunnel ngrok token [TOKEN] [--clear]` | Enregistre ou efface l'authtoken ngrok (lu sur stdin s'il est omis). |
| `yerd tunnel ngrok domain <DOMAIN> \| --clear` | Enregistre ou efface le domaine statique ngrok. |
| `yerd tunnel zrok enable [TOKEN]` | Active cette machine pour zrok (jeton lu sur stdin s'il est omis). |
| `yerd tunnel zrok disable` | Désactive l'environnement zrok de Yerd. |
| `yerd tunnel default <cloudflare\|ngrok\|zrok>` | Définit le fournisseur utilisé par défaut pour les nouveaux partages. |

```sh
yerd install tool cloudflared
yerd tunnel share app
yerd tunnel status
yerd tunnel stop app
```

## Tunnels rapides {#quick-tunnels}

### `yerd tunnel share <SITE> [--provider P] [--random-url]` {#yerd-tunnel-share-site-provider-p-random-url}

Publie `<SITE>` (un nom de site comme `app`, ou son hôte `app.test`) via le
[fournisseur par défaut](#yerd-tunnel-default-cloudflare-ngrok-zrok), ou celui
que nomme `--provider`, et affiche l'URL ainsi que les éventuels
[avertissements préalables](../../guide/sharing#preflight-warnings). Un site peut
avoir un partage par fournisseur en même temps.

| Option | Description |
| --- | --- |
| `--provider <cloudflare\|ngrok\|zrok>` | Partage via ce fournisseur au lieu de celui par défaut. |
| `--random-url` | ngrok uniquement : n'utilise pas le domaine statique enregistré ; le partage reçoit à la place l'adresse que ngrok attribue à votre compte. Lorsque le domaine statique enregistré est le domaine de développement de votre compte, cela aboutit au même domaine, il ne peut donc pas fonctionner à côté d'un partage qui l'utilise déjà ; utilisez un autre fournisseur ou un autre domaine ngrok pour un second partage. |

Via Cloudflare, le site reçoit une URL aléatoire
`https://<name>.trycloudflare.com`. La commande attend que la périphérie de
Cloudflare signale le tunnel en ligne ; s'il ne passe pas en ligne, le partage
est arrêté et la commande échoue avec `impossible de démarrer le tunnel pour <site> : <reason>`.
Nécessite `cloudflared` (`yerd install tool cloudflared`,
sauf si une version compatible est dans le `PATH`).

Via ngrok, le partage utilise le domaine statique enregistré sauf si
`--random-url` est fourni, et attend que ngrok journalise son URL publique. Il
nécessite ngrok installé et un authtoken enregistré
(`yerd tunnel ngrok token`) ; un échec s'affiche comme `impossible de démarrer
le partage ngrok pour <site> : <reason>`. Via zrok, la machine doit d'abord être
activée (`yerd tunnel zrok enable`). Un fournisseur qui n'est pas prêt produit
une erreur indiquant ce qu'il faut configurer ; il n'y a pas de repli vers un
autre fournisseur.

Chaque partage est démonté sur `stop` ou à l'arrêt du démon. Une URL temporaire
(un lien rapide Cloudflare ou zrok) change au partage suivant, et un partage
planté est redémarré automatiquement, mais avec une **nouvelle** URL. Un partage
ngrok sur le domaine statique enregistré conserve ce domaine d'un partage et
d'un redémarrage à l'autre. Un partage ngrok sans domaine statique enregistré,
ou avec `--random-url`, utilise l'adresse que ngrok attribue à votre compte :
avec l'offre gratuite, c'est un domaine de développement fixe qui ne change pas
d'un partage à l'autre, et avec les offres payantes, cela dépend des réglages du
compte. Les partages ne sont jamais repris après un redémarrage du démon.
Partager un site déjà partagé (même un partage en cours de nouvelle tentative)
conserve le tunnel existant.

### `yerd tunnel stop <SITE> [--provider P]` {#yerd-tunnel-stop-site-provider-p}

Sans `--provider`, démonte tous les partages du site (lien rapide Cloudflare,
ngrok, zrok) ; l'association du site à son propre domaine sur le tunnel nommé
n'est pas touchée (utilisez `set-host --clear` pour cela). Avec `--provider`,
seul le partage via ce fournisseur s'arrête et les autres continuent. Sans effet
si le site n'est pas partagé.

### `yerd tunnel status` {#yerd-tunnel-status}

Liste les partages actifs (site, fournisseur, état, URL/nom d'hôte) et la
version de `cloudflared` installée (ou le fait qu'il n'est pas installé). Un
partage ngrok sur le domaine statique enregistré s'affiche comme
`ngrok (static domain)` ; la ligne du tunnel nommé indique `Cloudflare`. La
sortie `--json` indique aussi si vous êtes connecté et d'où vient
`cloudflared` : `managed` (le téléchargement propre à Yerd) ou `system` (trouvé
dans votre `PATH`).

`STATE` vaut l'une des valeurs suivantes :

| État | Signification |
| --- | --- |
| `connecting` | Démarrage en cours ; pas encore connecté à la périphérie du fournisseur. |
| `online` | Connecté et en service. (`running` dans la sortie `--json`.) |
| `reconnecting` | Était en ligne ; la connexion à la périphérie a été coupée et se rétablit. |
| `failed` | Le processus s'est terminé ou ne s'est jamais connecté. Affiché comme `failed, retrying`, car il est redémarré après un délai d'au plus 30 secondes. Un partage rapide qui ne parvient pas du tout à démarrer est retiré et signalé comme une erreur à la place. |

Un partage protégé par mot de passe est marqué `(password)`. Sous chaque ligne,
une ligne `error: …` affiche l'erreur la plus récente de l'agent du
fournisseur, et des lignes `warning: …` affichent les avertissements préalables
du partage (sur le tunnel nommé, chacun est précédé du site auquel il
s'applique).

`--qr` affiche, après le tableau, l'URL publique de chaque partage avec un QR
code à scanner sur un téléphone. Un partage qui attend encore son URL n'en a
pas. Les détails de partage de l'application de bureau ont le même code derrière
le bouton QR.

```text
cloudflared: 2026.6.1

SITE	PROVIDER	STATE	URL
app	Cloudflare	online	https://calm-river-1234.trycloudflare.com	(password)
  warning: Vite dev server is running (the web root has a `hot` file), ...
app	ngrok (static domain)	online	https://name.ngrok-free.app	(password)
blog	zrok	connecting	-
```

## Tunnels nommés {#named-tunnels}

Les tunnels nommés servent un nom d'hôte stable sur un domaine que vous gérez
dans Cloudflare. Ils utilisent un seul tunnel consolidé pour tous les sites
exposés.

### `yerd tunnel login` {#yerd-tunnel-login}

Ouvre un navigateur pour autoriser Yerd sur une zone Cloudflare. Le certificat
du compte est stocké dans le répertoire de données du démon. À exécuter une fois
par machine.

### `yerd tunnel create <NAME>` {#yerd-tunnel-create-name}

Crée un tunnel nommé sur le compte connecté et l'enregistre localement. Yerd
prend en charge un seul tunnel nommé à la fois ; supprimez l'existant avec
`delete` avant d'en créer un sous un autre nom.

### `yerd tunnel set-host <SITE> [HOSTNAME] [--clear]` {#yerd-tunnel-set-host-site-hostname-clear}

Associe `<SITE>` à un `HOSTNAME` public sur votre domaine autorisé et enregistre
l'association pour que le tunnel consolidé le serve. Créez l'enregistrement DNS
du nom d'hôte avec [`route`](#yerd-tunnel-route-tunnel-hostname) (l'application
de bureau fait les deux en une étape). `HOSTNAME` est **obligatoire sauf si**
`--clear` est fourni : `--clear` retire l'association du site (et les deux
s'excluent mutuellement, donc oublier le nom d'hôte ne peut pas l'effacer en
silence).

Définir un nom d'hôte démarre le tunnel nommé en arrière-plan s'il ne tourne pas
(lorsque vous êtes connecté et avez un tunnel) ; cela ne redémarre jamais un
tunnel actif, donc les autres sites exposés restent en ligne. Effacer le
**dernier** nom d'hôte arrête le tunnel nommé, qui reste éteint d'un redémarrage
du démon à l'autre jusqu'à ce qu'un nom d'hôte soit de nouveau défini.

```sh
yerd tunnel set-host app app.example.com
yerd tunnel set-host app --clear
```

### `yerd tunnel publish` / `yerd tunnel unpublish` {#yerd-tunnel-publish-yerd-tunnel-unpublish}

`publish` démarre le tunnel nommé consolidé s'il ne tourne pas, en servant
chaque site doté d'un nom d'hôte, et attend qu'il passe en ligne. La commande
est idempotente : un tunnel actif (ou en cours de nouvelle tentative) est laissé
tel quel. Si le tunnel ne parvient pas à se connecter, `publish` réussit quand
même et l'état affiche `failed, retrying` avec l'erreur, car le démon continue
de réessayer. Elle n'échoue d'emblée que s'il manque quelque chose :
`cloudflared` n'est pas installé, vous n'êtes pas connecté, aucun tunnel n'a
été créé, aucun site n'a de nom d'hôte, ou l'écouteur d'origine du tunnel ne
tourne pas.

`unpublish` arrête le tunnel nommé, ce qui met hors ligne tous les sites nommés,
**jusqu'au prochain changement de nom d'hôte ou démarrage du démon**. Tant qu'un
site a un nom d'hôte, définir un autre nom d'hôte ou redémarrer le démon le
relance ; effacez les noms d'hôte pour le garder hors ligne.

### `yerd tunnel password <SITE> [PASSWORD] [--clear]` {#yerd-tunnel-password-site-password-clear}

Protège `<SITE>` par un mot de passe de partage. Les visiteurs passant par le
tunnel (rapide ou nommé) doivent le saisir via l'authentification HTTP basic ;
n'importe quel nom d'utilisateur convient. L'accès local en `.test` n'est pas
concerné. `PASSWORD` est **obligatoire sauf si** `--clear` est fourni, et
`--clear` retire le mot de passe (les deux s'excluent mutuellement). Les mots de
passe font de 1 à 128 octets sans caractères de contrôle, prennent effet à la
requête suivante et sont stockés dans le fichier de configuration en `0600`.
Les sites protégés sont marqués `(password)` dans `status` et `list`.

```sh
yerd tunnel password app 's3cret'
yerd tunnel password app --clear
```

::: tip Gardez-le hors de l'historique du shell
Le mot de passe est un argument positionnel, il finit donc dans l'historique de
votre shell. Faites précéder la commande d'une espace (avec
`HISTCONTROL=ignorespace` dans bash, ou `setopt HIST_IGNORE_SPACE` dans zsh), ou
définissez-le plutôt depuis l'application de bureau.
:::

### `yerd tunnel route <TUNNEL> <HOSTNAME>` {#yerd-tunnel-route-tunnel-hostname}

Crée le CNAME proxifié qui achemine `HOSTNAME` vers `TUNNEL` sur votre zone
Cloudflare. À exécuter une fois par nom d'hôte, avant (ou après) `set-host`.

### `yerd tunnel list` {#yerd-tunnel-list}

Affiche le tunnel nommé enregistré, les associations nom d'hôte par site qui
sont exposées (les sites protégés sont marqués `(password)`) et le **domaine
autorisé** déterminé à partir de votre compte.

### `yerd tunnel delete <NAME>` {#yerd-tunnel-delete-name}

Supprime le tunnel nommé de votre compte Cloudflare et l'oublie localement :
arrête le processus, retire les identifiants et efface les associations des
sites exposés. Seul le tunnel configuré peut être supprimé. Les enregistrements
DNS créés par `set-host`/`route` restent sur votre compte : supprimez-les dans
le tableau de bord Cloudflare si vous n'en voulez plus.

## Fournisseurs {#providers}

Ces commandes configurent les [fournisseurs de
tunnel](../../guide/sharing#tunnel-providers). Les jetons ne sont jamais
réaffichés : les réponses montrent l'authtoken ngrok masqué.

### `yerd tunnel providers` {#yerd-tunnel-providers}

Affiche l'état de chaque fournisseur (`ready`, `needs setup`, `not installed`),
le binaire utilisé (`(Yerd)` pour la copie de Yerd, `(PATH <path>)` pour un
binaire trouvé dans votre `PATH`, plus toute mise à jour en attente dans Outils)
et ses réglages, puis le fournisseur par défaut pour les nouveaux partages.
`--json` affiche la réponse du démon telle quelle.

```text
PROVIDER    STATUS       BINARY                                  SETTINGS
Cloudflare  ready        cloudflared 2026.6.1 (Yerd)             account connected
ngrok       ready        ngrok 3.18.4 (PATH /opt/homebrew/bin/ngrok)  token 2fXk••••••••Qa, domain demo.ngrok-free.app
zrok        needs setup  zrok2 2.0.11 (Yerd)                     not enabled

default for new shares: Cloudflare
```

### `yerd tunnel ngrok token [TOKEN] [--clear]` {#yerd-tunnel-ngrok-token-token-clear}

Enregistre l'authtoken ngrok dans la configuration de Yerd, d'où il est
transmis à ngrok sous la forme `NGROK_AUTHTOKEN`. Omettez le jeton pour le lire
sur stdin, ce qui le garde hors de l'historique du shell (dans un terminal, Yerd
le demande sans afficher ce que vous tapez) :

```sh
pbpaste | yerd tunnel ngrok token
yerd tunnel ngrok token 2fXk...
yerd tunnel ngrok token --clear
```

Le jeton doit comporter de 1 à 256 caractères ASCII visibles, sans espace.

### `yerd tunnel ngrok domain <DOMAIN> | --clear` {#yerd-tunnel-ngrok-domain-domain-clear}

Enregistre le domaine statique facultatif sous forme de nom d'hôte nu : un
`https://` collé et un `/` final sont retirés, et une valeur vide l'efface.
`--clear` le retire.

```sh
yerd tunnel ngrok domain name.ngrok-free.app
yerd tunnel ngrok domain --clear
```

### `yerd tunnel zrok enable [TOKEN]` {#yerd-tunnel-zrok-enable-token}

Exécute `zrok2 enable` avec le jeton de votre compte zrok dans l'environnement
zrok propre à Yerd (`{data}/tunnel/zrok`), sans toucher à `~/.zrok2`. Omettez le
jeton pour le lire sur stdin. Échoue si cette machine est déjà activée
(désactivez-la d'abord) ou si zrok n'est pas installé.

```sh
pbpaste | yerd tunnel zrok enable
```

### `yerd tunnel zrok disable` {#yerd-tunnel-zrok-disable}

Exécute `zrok2 disable`, ce qui détache cette machine du compte zrok. Si zrok
refuse (par exemple à cause d'un jeton révoqué), l'environnement local est
conservé et la raison est affichée. La commande est refusée tant qu'un partage
zrok tourne ; arrêtez-le d'abord
(`yerd tunnel stop <SITE> --provider zrok`).

### `yerd tunnel default <cloudflare|ngrok|zrok>` {#yerd-tunnel-default-cloudflare-ngrok-zrok}

Définit le fournisseur utilisé par les nouveaux partages lorsqu'aucun autre
n'est choisi.

::: tip Application de bureau
La page **Partage** de l'application de bureau (sous **Intégrations**) pilote
tout cela avec un sélecteur de site avec recherche, un interrupteur d'exposition
par site, l'état de santé des tunnels en direct et des mots de passe de partage
par site. Voir le [guide Partager des sites](../../guide/sharing).
:::
