# Accès localhost {#localhost-access}

Le confort de Yerd, où il suffit de « taper `app.test` », nécessite que le résolveur du système soit dirigé vers son DNS (`sudo yerd elevate resolver`). Sur une machine verrouillée où vous **ne pouvez pas** le faire, les noms `*.test` ne se résolvent pas du tout : normalement, vous seriez bloqué.

Cette page présente l'issue de secours. Yerd sert **chaque** site via un simple `http://localhost` et vous laisse choisir lequel, pour que vous puissiez continuer à travailler sans aucun droit d'administration.

## En bref {#the-short-version}

- `*.test` ne se résout pas ? Ouvrez **`http://localhost:8080/~app.test`** : Yerd associe cette origine à `app.test` et le tour est joué.
- Pas d'URL en tête ? Ouvrez **`http://localhost:8080/`** et choisissez un site dans la liste.
- Associé au mauvais site ? Ouvrez **`http://localhost:8080/~`** pour supprimer l'association et revoir la liste de choix.
- Vous scriptez des appels ? Envoyez **`X-Yerd-Site: app.test`** et évitez la gestion des cookies.
- C'est **en HTTP uniquement** et **un site par navigateur à la fois** (voir [les limites](#the-caveats)).

::: tip C'est la solution de repli, pas celle par défaut
Si vous pouvez installer le résolveur, faites-le : l'expérience `.test` est plus agréable. Cette page s'adresse aux cas où c'est vraiment impossible. (`8080` est le *port HTTP sans root* ; c'est la valeur par défaut, mais elle est [configurable](../reference/configuration), remplacez-la donc partout par votre port réel.)
:::

## Pourquoi vous en auriez besoin {#why-you-d-need-it}

Atteindre `app.test` demande deux modifications au niveau du système, chacune nécessitant `sudo` une fois : diriger `.test` vers le DNS de Yerd et (facultativement) écouter sur les ports 80/443. Consultez [Élévation et privilèges](./elevation). Si vous ne pouvez pas lancer `sudo yerd elevate resolver` (un portable géré, une machine de CI, un conteneur), alors :

- Le navigateur ne peut pas résoudre `app.test`, la barre d'adresse est donc une impasse.
- Mais le proxy du démon **écoute bien** sur `127.0.0.1:8080` (le [port sans root](./elevation#the-rootless-fallback)).
- Une requête vers `http://localhost:8080` arrive avec `Host: localhost`, qui ne correspond à aucun site : Yerd a donc besoin d'un autre moyen de savoir *quel* site vous visez.

Cet « autre moyen », ce sont les trois mécanismes ci-dessous.

## Trois façons d'atteindre un site {#three-ways-to-reach-a-site}

### 1. L'URL de bascule `/~` (recommandée) {#_1-the-switch-url-recommended}

Ouvrez :

```
http://localhost:8080/~app.test
```

Yerd reconnaît le préfixe `/~<domain>`, **associe** l'origine `localhost:8080` à `app.test` (avec un cookie) et vous redirige vers `/`. Dès lors, chaque requête `http://localhost:8080/...` est servie par `app.test`, y compris les liens absolus et les ressources de l'application elle-même (`/css/app.css`, `redirect('/dashboard')`), car l'origine du navigateur *est* réellement `localhost:8080`.

Pour **basculer** vers un autre site, ouvrez simplement son URL `/~` (`http://localhost:8080/~blog.test`) ; l'association se déplace. Un chemin placé après le domaine est conservé lors de la redirection : `…/~app.test/orders/42` vous amène donc sur `/orders/42` de `app.test`.

```mermaid
sequenceDiagram
    participant B as Navigateur
    participant P as proxy yerdd (127.0.0.1:8080)
    B->>P: GET /~app.test/orders/42
    P-->>B: 303 → /orders/42  (Set-Cookie: yerd-site=app)
    B->>P: GET /orders/42  (Cookie: yerd-site=app)
    P-->>B: 200  (servi par app.test)
```

Un **libellé seul** fonctionne aussi : `http://localhost:8080/~app` associe `app` exactement comme `/~app.test`.

**Retour à la liste de choix :** ouvrez `http://localhost:8080/~` (sans domaine) pour supprimer l'association et être redirigé vers `/`, qui affiche de nouveau la liste de choix.

### 2. La liste de choix des sites {#_2-the-site-picker}

Vous ne vous souvenez plus du nom ? Ouvrez l'origine seule (ou n'importe quel chemin) dans un navigateur :

```
http://localhost:8080/
```

Tant qu'aucun site n'est associé, Yerd renvoie une petite **page de choix** qui liste vos sites. Cliquez sur l'un d'eux : Yerd l'associe et vous renvoie vers le chemin initialement demandé. La page de choix est une page de navigateur ordinaire : elle n'apparaît que lors des navigations (requêtes HTML) et n'interfère donc jamais avec les ressources ni les appels d'API.

### 3. L'en-tête `X-Yerd-Site` (pour les clients d'API) {#_3-the-x-yerd-site-header-for-api-clients}

Les scripts et les clients d'API ne devraient pas avoir à suivre des redirections ni à transporter des cookies. Envoyez plutôt un en-tête :

```sh
curl -H 'X-Yerd-Site: app.test' http://localhost:8080/api/orders
```

Cette requête, et elle seule, est servie par `app.test`. Pas de redirection, pas de cookie, pas d'état. Un libellé seul (`X-Yerd-Site: app`) et l'alias sans tiret `X-Yerdsite` fonctionnent tous deux.

## Dans l'application de bureau et la CLI {#in-the-desktop-app-cli}

Vous tapez rarement ces URL à la main. Lorsque le résolveur n'est pas installé, Yerd affiche automatiquement les bons liens :

- Les boutons « Ouvrir » de l'**application de bureau** (Sites, Aperçu et l'assistant de création de site) pointent vers `http://localhost:8080/~<name>.test` au lieu de `https://<name>.test`, et leurs infobulles mentionnent la limite au HTTP seul.
- **`yerd status`** affiche une ligne d'indication : `reach sites at http://localhost:8080/~<name>.test`.

Les boutons fonctionnent donc directement ; les mécanismes ci-dessus servent lorsque vous pilotez les choses à la main ou depuis un script.

## Les limites {#the-caveats}

::: warning HTTP uniquement
Il n'existe pas de certificat TLS pour `localhost` (les certificats de Yerd sont propres à chaque site `.test`) : ce chemin est donc limité au `http://` simple. Le proxy ne redirigera pas ici un site sécurisé vers HTTPS.

Les applications qui **imposent leur propre schéma ou hôte** peuvent tout de même mal se comporter :

- `URL::forceScheme('https')` ou un middleware qui force HTTPS vous renverra vers un `https://localhost` sur lequel rien n'écoute.
- Un `APP_URL=http://app.test` fixe (utilisé pour générer des URL, des e-mails, etc.) ou des URL absolues stockées en base de données (WordPress) pointeront ailleurs que vers `localhost`.

La solution consiste à les faire pointer temporairement vers l'origine localhost (par ex. `APP_URL=http://localhost:8080`), ou à installer le résolveur.
:::

::: warning Un site par navigateur à la fois
L'association est un cookie sur l'origine `localhost` : un navigateur ne sert donc **qu'un** site associé à la fois. Basculer prend un clic (un autre lien `/~` ou la page de choix) ; `http://localhost:8080/~` supprime directement l'association et vous renvoie à la page de choix. Pour plusieurs sites simultanément, il faut plusieurs navigateurs ou profils, ou installer le résolveur. Les clients d'API qui utilisent `X-Yerd-Site` ne sont pas concernés ; chaque requête est indépendante.
:::

::: info Rien n'est servi ?
Si `yerd doctor` signale que le démon n'a pu s'attacher à aucun de ses ports web (un autre processus les occupe), il n'y a aucune origine à atteindre et ces liens n'aideront pas : libérez le port ou modifiez d'abord le [port configuré](../reference/configuration) de Yerd. Consultez [Diagnostic](./diagnostics).
:::

## Voir aussi {#see-also}

- [DNS et domaines .test](./dns) : le fonctionnement de la résolution `.test` quand vous *pouvez* élever
- [Élévation et privilèges](./elevation) : la configuration `sudo` unique et le repli sur le port sans root
- [HTTPS et certificats](./https) : pourquoi il n'y a pas de certificat `localhost`
- [Diagnostic](./diagnostics) : `yerd doctor` et l'état des ports
