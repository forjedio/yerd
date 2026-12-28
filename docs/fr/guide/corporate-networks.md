# Proxy sortant {#outbound-proxy}

Sur un réseau d'entreprise, le trafic vers internet doit souvent passer par un
proxy HTTP. Yerd effectue ses propres requêtes sortantes (téléchargement de PHP,
Node, pnpm, Bun, Composer, des moteurs de services, de cloudflared, ngrok et
zrok, vérification des mises à jour, création de sites) et peut toutes les
faire passer par un proxy.

## Modes {#modes}

| Mode | Ce que fait Yerd |
| --- | --- |
| **Système** (par défaut) | Détecte automatiquement le proxy (voir ci-dessous). |
| **Manuel** | Utilise les URL de proxy que vous saisissez. |
| **Désactivé** | Se connecte directement et ignore toute variable d'environnement de proxy. |

Changez de mode depuis **Réglages ▸ Réseau** dans l'application de bureau, ou
avec la CLI :

```sh
yerd network proxy status                          # mode, proxy in use, where it came from
yerd network proxy set http://proxy.corp:3128      # manual proxy for HTTP and HTTPS
yerd network proxy set http://a:3128 --https http://b:3129 --no-proxy corp.com,10.0.0.0/8
yerd network proxy system                          # back to automatic detection
yerd network proxy off                             # direct connections only
yerd network proxy test                            # fetch Yerd's release manifest through the proxy
```

## Comment le mode Système détecte le proxy {#how-system-mode-detects-the-proxy}

Yerd consulte ces sources dans l'ordre et utilise la première qui désigne un
proxy :

1. **L'environnement propre du démon** : `http_proxy`, `https_proxy`,
   `all_proxy` et `no_proxy`, en minuscules ou en majuscules (les minuscules
   l'emportent). `all_proxy` ne complète qu'un schéma qui n'est pas défini
   autrement.
2. **Les réglages du système d'exploitation** : sur macOS, **Réglages Système ▸
   Réseau ▸ Proxys** (Proxy web et Proxy web sécurisé, ainsi que la liste
   d'exclusions), ou les réglages de proxy de GNOME sur Linux
   (`gsettings org.gnome.system.proxy`).
3. **Votre shell de connexion** : les variables `*_proxy` exportées par les
   fichiers de démarrage de votre shell (`~/.zshrc`, `~/.bashrc`,
   `~/.config/fish/config.fish`, ...).

La source retenue est affichée dans `yerd network proxy status` et dans la carte
Réseau, par exemple `http://proxy.corp:8080 (Réglages Système macOS)`.

L'environnement et les réglages du système sont relus au plus une fois par
minute : un VPN qui change le proxy système est donc pris en compte en une
minute environ. Votre shell de connexion n'est lu qu'au démarrage de Yerd,
lorsque vous enregistrez les réglages réseau et lorsque vous lancez un test de
connexion.

::: tip Vous avez modifié les exports de proxy de votre shell ?
Après avoir modifié les variables de proxy dans les fichiers de démarrage de
votre shell, appuyez sur **Tester la connexion** dans la carte Réseau (ou lancez
`yerd network proxy test`), ou redémarrez Yerd, pour qu'il les relise.
:::

Les réglages de proxy de KDE ne sont pas lus ; définissez plutôt le proxy
manuellement.

## Ce qui passe par le proxy {#what-goes-through-the-proxy}

- Chaque téléchargement et chaque vérification de mise à jour effectués par le
  démon : PHP (y compris les versions anciennes et les extensions), Node, pnpm,
  Bun, Composer, les moteurs de services (y compris MongoDB et `mongosh`
  depuis les serveurs et flux propres à MongoDB, et ClickHouse depuis ses
  versions publiées sur GitHub : `api.github.com`, `github.com` et
  `release-assets.githubusercontent.com`, et Elasticsearch depuis Elastic :
  `artifacts-api.elastic.co` et `artifacts.elastic.co`), cloudflared, ngrok,
  zrok, la
  liste des versions de WordPress, la mise à jour automatique de Yerd lui-même
  et les appels à l'API Cloudflare derrière les tunnels nommés.
- Les outils que le démon exécute lors de la création de sites ou de
  l'installation d'outils : Composer, l'installateur Laravel, WP-CLI, npm,
  pnpm, Bun et git reçoivent `HTTP_PROXY`, `HTTPS_PROXY`, `NO_PROXY` (dans les
  deux casses) et `NODE_USE_ENV_PROXY=1`.
- Les commandes du répertoire bin de Yerd (`php`, `composer`, `laravel`, `wp`,
  `node`, `npm`, `npx`, `pnpm`, `pnpx`, `bun`, `bunx`, `ngrok`, `zrok2` et
  `mongosh`) lorsque vous les lancez vous-même. Yerd écrit le proxy résolu dans
  `network.env`, dans son répertoire de données, et ces commandes le
  renseignent, **mais seulement si votre shell ne désigne pas déjà son propre
  proxy**. Si l'une des variables `http_proxy`, `https_proxy` ou `all_proxy`
  (dans l'une ou l'autre casse) est définie dans votre environnement, Yerd
  n'ajoute rien et vos réglages l'emportent. Si vous ne définissez que
  `no_proxy`, Yerd ajoute tout de même son proxy et définit `no_proxy` et
  `NO_PROXY` avec vos entrées suivies des siennes (boucle locale et `.test`),
  si bien que votre liste d'exclusions est conservée.

Faire passer l'agent ngrok par un proxy est une fonctionnalité payante de
ngrok : avec une offre gratuite, `ngrok` refuse de démarrer (`ERR_NGROK_9009`)
dès que Yerd renseigne un proxy. L'offre gratuite nécessite une connexion
directe à ngrok : réglez le mode proxy sur Désactivé, sur un réseau qui laisse
sortir ngrok sans proxy. Définir vos propres variables de proxy dans le shell
n'aide pas, puisque ngrok passe quand même par un proxy.

Le code PHP de vos sites (les requêtes faites par l'application que vous
développez) n'est pas modifié.

## Liste d'exclusions {#bypass-list}

Certains hôtes sont toujours joints directement : `localhost`, `127.0.0.1`,
`127.0.0.0/8`, `::1` et chaque site de votre TLD Yerd (`.test`). Vos propres
entrées d'exclusion s'y ajoutent, avec celles de la source détectée (par
exemple la liste macOS « Ignorer les réglages proxy pour ces hôtes et
domaines »).

Les entrées sont normalisées sous une forme que curl, Node et Composer
comprennent tous :

| Vous saisissez | Yerd utilise |
| --- | --- |
| `corp.com` | `corp.com` (le domaine et tous ses sous-domaines) |
| `*.corp.com` | `.corp.com` (le domaine et tous ses sous-domaines) |
| `.corp.com` | `.corp.com` (conservé tel quel) |
| `intranet` | `intranet` |
| `169.254/16` | `169.254.0.0/16` |
| `host.corp:8080` | `host.corp` (les ports sont supprimés) |

La case **Exclure les noms d'hôtes simples** de macOS n'est pas prise en compte ;
ajoutez ces noms à la liste d'exclusions si vous en avez besoin.

## Identifiants {#credentials}

Les proxys qui utilisent l'authentification **Basic** fonctionnent en plaçant le
nom d'utilisateur et le mot de passe dans l'URL :

```sh
yerd network proxy set http://alice:s3cret@proxy.corp:3128
```

Encodez en pourcentage les caractères spéciaux du mot de passe (`@` en `%40`,
`:` en `%3A`, `/` en `%2F`). L'URL est enregistrée dans `yerd.toml`, que Yerd
écrit lisible par votre seul utilisateur. Partout ailleurs (`status`,
l'application de bureau, les journaux, les messages d'erreur), le mot de passe
est affiché sous la forme `***`.

Lorsque vous modifiez les réglages dans l'application, le champ du mot de passe
continue d'afficher `***` ; enregistrer sans changer l'hôte conserve le mot de
passe enregistré. Si vous changez le schéma, l'utilisateur, l'hôte ou le port,
saisissez de nouveau le mot de passe.

Les identifiants des Réglages Système de macOS (conservés dans le trousseau) et
de GNOME ne sont pas lus. Si votre proxy demande un mot de passe, utilisez le
mode Manuel.

## Fichiers PAC, NTLM et Kerberos {#pac-files-ntlm-and-kerberos}

Yerd n'évalue pas les scripts de configuration automatique de proxy (PAC) ni
WPAD, et ne prend pas en charge l'authentification NTLM, Kerberos ou Negotiate.
Dans ces configurations, lancez un petit proxy local qui le fait et dirigez
Yerd vers lui :

- [px](https://github.com/genotrance/px) gère PAC et NTLM/Kerberos et écoute
  sur `127.0.0.1:3128` par défaut.
- [cntlm](https://cntlm.sourceforge.net/) gère NTLM.

```sh
yerd network proxy set http://127.0.0.1:3128
```

Lorsque le mode Système trouve un script PAC ou WPAD mais aucun proxy fixe,
`yerd doctor` signale `OutboundProxyPacUnsupported`.

Les proxys SOCKS ne sont pas pris en charge.

## Certificats d'entreprise {#corporate-certificates}

De nombreux proxys d'entreprise inspectent le HTTPS avec leur propre certificat
racine. Yerd fait confiance aux certificats auxquels votre système
d'exploitation fait confiance : une fois que le service informatique a installé
cette racine dans le magasin système, les téléchargements via le proxy
fonctionnent sans configuration supplémentaire.

## Tunnels Cloudflare {#cloudflare-tunnels}

Partager un site avec `yerd tunnel` utilise cloudflared, dont la connexion à la
périphérie de Cloudflare ne passe jamais par un proxy HTTP : les tunnels ont
donc besoin d'un accès sortant direct. Les commandes de gestion de cloudflared
(`tunnel login`, `tunnel
create`, `tunnel route`) ne reçoivent pas encore non plus les réglages de proxy.
Le téléchargement de cloudflared et les requêtes à l'API Cloudflare que Yerd
effectue lui-même passent, eux, par le proxy.

## Dépannage {#troubleshooting}

- `yerd network proxy test` détecte de nouveau le proxy et récupère par son
  intermédiaire le manifeste des versions de Yerd, en affichant le statut HTTP
  et le chemin emprunté. Il se termine avec le statut 1 en cas d'échec.
- `yerd doctor` émet l'avertissement `OutboundProxyUnreachable` lorsque le proxy
  utilisé n'accepte pas les connexions.
- `yerd network proxy off` désactive immédiatement la fonctionnalité si un proxy
  détecté est incorrect.
