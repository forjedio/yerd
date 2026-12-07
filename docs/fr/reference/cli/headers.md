# En-têtes de réponse {#response-headers}

Un **en-tête de réponse** est un nom et une valeur que Yerd ajoute à chaque
réponse servie par un site ou un [proxy d'hôte entier](./proxies). La raison
habituelle est CORS : un frontend sur `app.test` qui appelle une API sur
`api.test` a besoin que l'API réponde avec `Access-Control-Allow-Origin`.

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd header set <SITE> <NAME> <VALUE>` | Définit un en-tête sur chaque réponse du site ou du proxy d'hôte entier. Définir un nom déjà présent le remplace. | `yerd header set api Access-Control-Allow-Origin https://app.test` |
| `yerd header remove <SITE> <NAME>` | Supprime un en-tête par son nom (sans tenir compte de la casse). | `yerd header remove api Access-Control-Allow-Origin` |
| `yerd header list [SITE]` | Liste les en-têtes de réponse personnalisés, éventuellement pour un seul site ou proxy. | `yerd header list api` |

`<SITE>` est un nom de site ou un nom de proxy d'hôte entier (les noms avec des
points comme `api.account` fonctionnent). Si un site est lié ou parqué sous le
même nom qu'un proxy, le site prend le nom : les commandes atteignent alors le
site, et les en-têtes enregistrés du proxy restent masqués jusqu'à la disparition
du site.

```sh
# A frontend on app.test calling a backend on api.test
yerd header set api Access-Control-Allow-Origin https://app.test
yerd header set api Access-Control-Allow-Credentials true
curl -sI http://api.test/ | grep -i access-control

yerd header list api
yerd header remove api access-control-allow-credentials
```

Les valeurs contenant des espaces doivent être entre guillemets dans le shell :
`yerd header set api Access-Control-Allow-Headers "Content-Type, Authorization"`.

## Application des en-têtes {#how-headers-are-applied}

Un en-tête configuré **remplace** tout en-tête du même nom déjà présent dans la
réponse, si bien qu'il apparaît exactement une fois avec votre valeur. Il est
appliqué à chaque réponse que Yerd produit pour le site, sur chaque domaine
auquel le site répond et via un tunnel de partage public :

- les réponses PHP, quel que soit leur statut (y compris les `404` de
  l'application et ses réponses aux requêtes `OPTIONS`) ;
- les fichiers statiques et les pages d'index de répertoire ;
- les pages d'erreur propres à Yerd pour le site, comme le `500` affiché quand
  PHP est injoignable ;
- les redirections de Yerd, y compris la redirection HTTP vers HTTPS d'un site
  sécurisé ;
- les poignées de main WebSocket.

L'invite de mot de passe `401` d'un [partage protégé par mot de passe](../../guide/sharing#password-protection)
ne reçoit que vos en-têtes `Access-Control-*`, pour qu'un appelant d'une autre
origine puisse lire le `401` ; tous les autres en-têtes restent derrière le mot de
passe. Une requête de pré-vérification CORS (`OPTIONS`) est envoyée sans
identifiants : sur un partage protégé, elle reçoit donc quand même le `401` et le
navigateur bloque la requête.

Les réponses transmises par une [règle de chemin de proxy](./proxies) à un service
séparé ne sont pas modifiées. Sur un partage protégé par mot de passe, chaque
réponse, règles de chemin de proxy comprises, voit ses en-têtes de cache ajustés
pour que le CDN du partage ne la stocke jamais. Yerd ne répond jamais lui-même à
une requête de pré-vérification CORS (`OPTIONS`) ; votre application y répond, et
les en-têtes configurés sont ajoutés à cette réponse.

::: warning Configurez CORS à un seul endroit
Comme un en-tête configuré remplace la valeur propre à l'application, une
application qui définit déjà le même en-tête (par exemple le middleware
`HandleCors` de Laravel qui définit `Access-Control-Allow-Origin`) voit sa valeur
remplacée. Choisissez Yerd ou l'application comme endroit où configurer CORS,
pas les deux.
:::

## Proxys d'hôte entier {#whole-host-proxies}

Un [proxy d'hôte entier](./proxies) accepte des en-têtes de la même façon, par
exemple un serveur de développement Vite ou Node sur `frontend.test` qu'un autre
site local appelle :

```sh
yerd proxy add frontend http://localhost:5173
yerd header set frontend Access-Control-Allow-Origin https://app.test
curl -sI http://frontend.test/ | grep -i access-control
```

L'en-tête est ajouté à chaque réponse du proxy, sur chaque domaine, alias et
domaine générique auquel il répond : les réponses propres de la cible quel que
soit leur statut, le `502` que Yerd renvoie quand la cible est arrêtée, la
redirection HTTP vers HTTPS d'un proxy sécurisé, et les poignées de main
WebSocket. Un en-tête du même nom envoyé par la cible est remplacé. Les règles de
validation ci-dessous sont les mêmes que pour un site. Supprimer le proxy
supprime ses en-têtes.

## Validation {#validation}

Le nom doit être un nom d'en-tête HTTP valide, et la valeur doit être non vide et
sans caractères de contrôle (une tabulation est autorisée) ; les espaces autour
sont supprimés. Les en-têtes que Yerd gère lui-même sont refusés : `Connection`,
`Keep-Alive`, `Transfer-Encoding`, `Upgrade`, `TE`, `Trailer`, `Content-Length`,
`Host`, et tout nom commençant par `Proxy-`. De même pour les en-têtes dont le
remplacement casserait la réponse : `Set-Cookie` (il supprimerait tous les
cookies que l'application définit), `Content-Encoding` et `Content-Range` (ils
décrivent les octets du corps), et `Location` (il détournerait les redirections).

## Où les en-têtes sont stockés {#where-headers-are-stored}

Dans la table `[response_headers]` de `yerd.toml` (schéma v25+), indexée par nom
de site pour les sites liés et par racine de document pour les sites parqués, la
même répartition que [`yerd route`](./routes). Les en-têtes des proxys d'hôte
entier (schéma v33+) se trouvent sous `[response_headers.proxy]`, indexés par nom
de proxy. Les en-têtes survivent à la liaison ou à la suppression d'un site, et
sont supprimés quand sa racine parquée est déparquée. Les modifications
s'appliquent immédiatement ; aucun redémarrage n'est nécessaire.
