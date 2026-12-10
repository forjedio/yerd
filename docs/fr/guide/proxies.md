# Proxys inverses {#reverse-proxies}

Yerd peut placer une adresse `.test` devant un service qu'il n'exécute pas
lui-même : un serveur Reverb, un serveur de développement Node ou Vite, un
conteneur Docker, tout ce qui écoute déjà sur un port. Le service bénéficie du
DNS de Yerd, de son HTTPS approuvé et d'un nom d'hôte `.test` propre, sans
aucune configuration de son côté.

Il existe deux formes, et pour du Laravel c'est généralement la seconde qu'il
vous faut :

- Un **proxy d'hôte entier** donne à un service son propre nom d'hôte :
  `reverb.test` → un service sur `localhost:8080`.
- Une **règle de chemin** envoie un chemin *d'un site existant* vers un service :
  `myapp.test/app` → un service, tandis que tous les autres chemins de
  `myapp.test` restent servis par PHP. Tout reste ainsi **same-origin**, ce dont
  Laravel Reverb a justement besoin (`wss://myapp.test/app`) pour que les cookies
  et le CORS fonctionnent sans second domaine.

Contrairement à [Herd](https://herd.laravel.com), qui écrit un vhost nginx, le
proxy de Yerd est intégré à son propre chemin de requête : il n'y a rien à
configurer et aucun serveur web à recharger.

## Proxys d'hôte entier {#whole-host-proxies}

Faites pointer un nouvel hôte `.test` vers un service en cours d'exécution :

```sh
yerd proxy add reverb http://localhost:8080
```

`http://reverb.test/` atteint maintenant le service. Servez-le en HTTPS comme
vous le feriez pour un site : un proxy se sécurise sous son propre nom :

```sh
yerd secure reverb
# https://reverb.test/  (trusted cert, HTTP redirects to HTTPS)
```

Faites-le pointer ailleurs avec `yerd proxy edit reverb http://localhost:8081`.
Ses domaines supplémentaires, ses domaines génériques et son réglage HTTPS
restent inchangés. Supprimez-le avec `yerd proxy remove reverb`.

### Noms et domaines supplémentaires {#names-and-extra-domains}

Le nom d'un proxy peut contenir des **points**, de sorte que sa propre adresse
peut être un sous-domaine :

```sh
yerd proxy add api.account http://127.0.0.1:9011
# http://api.account.test/
```

Au-delà de cette adresse, un proxy d'hôte entier accepte des domaines, des
sous-domaines et des domaines génériques supplémentaires exactement comme un
site, via les mêmes commandes [`yerd domain`](../reference/cli/domains), avec le
nom du proxy à la place du nom de site :

```sh
yerd proxy add account-dev http://127.0.0.1:48087
yerd domain add account-dev custom-domain.test
yerd domain add account-dev '*.account-dev.test'
yerd domain primary account-dev custom-domain.test
```

`yerd proxy list` affiche les domaines d'un proxy personnalisé sous celui-ci et
signale le domaine principal ; `yerd domain list` reste réservé aux sites. Dans
l'application de bureau, les mêmes commandes se trouvent dans la carte
**Domaines** de l'inspecteur d'un proxy, sur la page Proxys.

<ThemedImage light="/images/proxies-light.webp" dark="/images/proxies-dark.webp" alt="La page Proxys : proxys de domaine entier et chemins de sites, avec dans l'inspecteur la route d'un proxy (Transférer vers et son bouton Modifier), l'interrupteur HTTPS et les domaines" />

Un domaine ne peut être revendiqué que par un seul site ou proxy. Si deux le
revendiquent, tous les **sites** passent avant les proxys, et un domaine ajouté
explicitement l'emporte sur une revendication de l'apex par défaut. Un proxy qui
perd un domaine garde les autres, et [`yerd doctor`](../reference/cli/diagnostics)
signale chaque domaine disputé avec son gagnant.

## Règles de chemin (le cas Reverb) {#path-rules-the-reverb-case}

Rattachez un chemin à un site existant. Supposons que `myapp` soit une
application Laravel et que Reverb tourne sur `:8080` :

```sh
yerd proxy add myapp /app http://127.0.0.1:8080
```

- `https://myapp.test/` et tout le reste → **PHP** (Laravel), sans changement.
- `https://myapp.test/app` (et `/app/...`) → **Reverb**, websockets compris.

La règle hérite du TLS du site : dès que `myapp` est sécurisé, le chemin `/app`
l'est aussi, et votre client JS se connecte à `wss://myapp.test/app` sur la même
origine. Le chemin complet est transmis tel quel à la cible (`/app/...` arrive
chez Reverb sous la forme `/app/...`), ce qu'attend Reverb.

Faites pointer une règle vers une autre cible avec
`yerd proxy edit myapp /app http://127.0.0.1:8081` ; le site et le chemin restent
inchangés. Les règles gérées par un service (comme la règle `/app` qu'ajoute le
service Reverb d'un site) suivent le port du service et ne peuvent pas être
modifiées directement : changez-le plutôt avec
`yerd service set-port reverb:myapp <port>`. Supprimez une règle avec
`yerd proxy remove myapp /app`.

Dans l'application de bureau, **Nouveau proxy** sur la page Proxys ajoute l'une
ou l'autre forme : choisissez **Un domaine entier** ou **Un chemin d'un site**,
puis le nom ou le site et le chemin, et enfin la cible.

<ThemedImage light="/images/proxies-new-light.webp" dark="/images/proxies-new-dark.webp" alt="La boîte de dialogue Nouveau proxy en mode Un chemin d'un site, transférant invoicing.test/app vers 127.0.0.1:8081" />

Pour changer la cible d'un proxy ou d'un chemin existant, sélectionnez-le et
utilisez le bouton **Modifier** de sa ligne « Transférer vers » dans
l'inspecteur. La boîte de dialogue accepte la même adresse `http://` que Nouveau
proxy, et **Enregistrer** reste désactivé tant que l'adresse n'a pas réellement
changé. Un chemin géré par un service affiche « Géré par » à la place du bouton.

<ThemedImage light="/images/proxies-edit-light.webp" dark="/images/proxies-edit-dark.webp" alt="La boîte de dialogue Modifier la cible pour account.test, qui fait passer son adresse Transférer vers de 127.0.0.1:48087 à 127.0.0.1:48088" />

## Cibles et en-têtes {#upstreams-and-headers}

La cible est `http://host:port` ou `https://host:port`. Dans l'application de
bureau, l'absence de schéma signifie `http://`, et un port seul (`3000`) désigne
ce port sur `127.0.0.1`. Pour une cible `https://`, Yerd vérifie le certificat
d'un véritable hôte public mais **ignore la vérification pour un hôte local**
(`localhost`, une IP de loopback ou privée, ou un nom `.test`) : les backends de
développement autosignés y sont la norme.

Yerd conserve l'en-tête `Host` d'origine (de nombreuses cibles s'en servent pour
choisir leur vhost) et ajoute `X-Forwarded-For`, `X-Forwarded-Proto`,
`X-Forwarded-Host` et `X-Real-IP`. Les upgrades websocket sont relayés. Si la
cible est arrêtée, une requête renvoie **`502 Bad Gateway`** au lieu de rester
bloquée.

::: warning Impossible de proxyfier vers Yerd lui-même
Une cible qui renvoie vers Yerd (un hôte `.test`, ou `localhost` sur le port où
écoute le proxy de Yerd) est refusée, car elle bouclerait indéfiniment. Faites
plutôt pointer la cible vers le vrai port du service. En mode sans root, Yerd
écoute sur `8080`/`8443` : un serveur de développement sur l'un de ces ports
devra changer de port.
:::

## En-têtes de réponse {#response-headers}

Un proxy d'hôte entier peut ajouter ses propres en-têtes de réponse, comme le
[ferait un site](./sites#response-headers). Le cas courant est le CORS pour un
serveur de développement frontend ou une application Node appelés par un autre
site local. Le nom d'un site est prioritaire sur celui d'un proxy : si un site
s'appelle aussi `frontend`, la commande ci-dessous modifie les en-têtes de ce
site, et le proxy reste inaccessible sous ce nom tant que le site n'est pas
supprimé ou renommé.

```sh
yerd header set frontend Access-Control-Allow-Origin https://app.test
```

L'en-tête est ajouté à chaque réponse du proxy, sur tous ses domaines : les
réponses de la cible, le `502` de Yerd quand la cible est arrêtée, la
redirection HTTPS et les handshakes WebSocket. Un en-tête de même nom envoyé par
la cible est remplacé. Dans l'application de bureau, l'inspecteur d'un proxy de
domaine entier comporte une carte **En-têtes de réponse** avec **Ajouter un
en-tête**, **Modifier** et **Supprimer**. Les règles de chemin n'acceptent pas
d'en-têtes. Consultez [En-têtes de réponse](../reference/cli/headers) pour les
règles de validation.

<ThemedImage light="/images/proxies-header-dialog-light.webp" dark="/images/proxies-header-dialog-dark.webp" alt="La boîte de dialogue Ajouter un en-tête de réponse pour le proxy frontend.test, avec le nom Access-Control-Allow-Origin et la valeur https://app.test" />

## Lister la configuration {#listing-what-s-configured}

```sh
yerd proxy list
```

affiche chaque proxy d'hôte entier et chaque règle de chemin par site.
`yerd --json proxy list` renvoie les mêmes données en JSON, pour vos scripts ou
pour l'application de bureau.

Pour l'ensemble des commandes, des options et des règles de validation,
consultez la [référence CLI des proxys](../reference/cli/proxies).
