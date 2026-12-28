# Laravel Rust {#laravel-rust}

Les applications Laravel Rust ne sont pas en PHP : chacune exécute son propre
serveur HTTP. Yerd leur donne quand même un domaine `.test`, HTTPS, des domaines
supplémentaires, des en-têtes de réponse, le partage et l'accès LAN. Il transmet
les requêtes du site à l'application sur un port local au lieu de PHP-FPM, et
peut démarrer l'application pour vous quand vous ouvrez le site.

## Créer un nouveau site Laravel Rust {#create-a-new-laravel-rust-site}

Yerd peut créer pour vous une nouvelle application Laravel Rust avec la CLI
Laravel officielle (`laravel new <name> --rust`), configurer sa base de données,
l'enregistrer et la servir immédiatement. Il n'y a rien à lancer ensuite : la
première visite compile et démarre l'application (voir
[Exécuter l'application](#running-the-app)).

### Ce qu'il vous faut {#what-you-need}

- **Rust 1.99 ou plus récent, via rustup.** Yerd vérifie avant de créer quoi que
  ce soit et s'arrête avec un message quand Rust est absent, trop ancien, ou que
  rustup n'a pas de toolchain utilisable. Installez-le ou mettez-le à jour depuis
  la ligne rustup de la page [Outils](./tooling), ou exécutez
  `yerd install tool rustup`, qui lance `rustup update stable` quand rustup est
  déjà présent. Si votre toolchain par défaut est épinglée ou en nightly,
  exécutez d'abord `rustup default stable`. Yerd utilise le `rustc` de rustup dans `~/.cargo/bin`, même quand
  un Rust de Homebrew ou de la distribution apparaît plus tôt dans votre `PATH`.
- **Une toolchain C** pour compiler l'application : sur macOS, les Xcode Command
  Line Tools (`xcode-select --install`) ; sur Linux, un éditeur de liens C (`cc`,
  par exemple fourni par `build-essential`) ainsi que `curl` et `tar`.
- **Node.** Yerd l'installe s'il est absent.
- **La CLI Laravel.** Yerd la télécharge dans son propre dossier de données à la
  première utilisation. Elle n'est pas ajoutée à votre `PATH`, et un `laravel`
  installé via Composer n'est pas touché.

### Dans l'application de bureau {#in-the-desktop-app}

1. Sur la page **Sites**, cliquez sur **Nouveau site** et choisissez la tuile
   **Laravel**. Saisissez le **Nom du projet** : il doit commencer par une lettre
   et ne contenir que des lettres, des chiffres et `-`. Choisissez ensuite
   **Rust** sous **Langage**. Il n'y a pas de sélecteur de PHP, puisque
   l'application exécute son propre serveur. Choisissez l'**Emplacement** et s'il
   faut servir le site en **HTTPS**, puis **Suivant : options**.

   <ThemedImage light="/images/create-laravel-rust-1-light.webp" dark="/images/create-laravel-rust-1-dark.webp" alt="L'étape Projet de la boîte de dialogue Nouveau site, avec la tuile Laravel sélectionnée et Rust choisi sous Langage, le nom de projet orders, l'emplacement ~/Sites et HTTPS activé, sans sélecteur de version de PHP" />

   Si rustup est absent, une étape **Outils manquants** propose de l'installer
   d'abord. Quand rustup est présent mais que Rust est antérieur à 1.99, la ligne
   indique la version que vous avez et propose **Mettre à jour Rust**, qui lance
   `rustup update stable` (**Installer les outils manquants** fait de même).
   L'équivalent en CLI est `yerd install tool rustup`. Si votre toolchain par
   défaut est épinglée ou une nightly, mettre à jour stable ne la change pas : la
   ligne vous indique alors d'exécuter `rustup default stable`.

2. **Options** ne demande que la **Base de données**. Le bandeau
   **Ce que Yerd va faire** montre les commandes que la tâche exécute. Cliquez
   sur **Créer le site**.

   <ThemedImage light="/images/create-laravel-rust-2-light.webp" dark="/images/create-laravel-rust-2-dark.webp" alt="L'étape Options du nouveau site Laravel Rust : le choix de base de données avec SQLite sélectionné (PostgreSQL et MySQL à côté), et le bandeau Ce que Yerd va faire listant laravel new orders --rust et laravel migrate" />

3. La vue de progression coche chaque phase et affiche la dernière sortie sous
   celle en cours. **Génération du projet** télécharge l'application de départ,
   lance `npm install` et la compile : la première création peut donc prendre
   plusieurs minutes. Vous pouvez fermer la boîte de dialogue : la création
   continue en arrière-plan.

   <ThemedImage light="/images/create-laravel-rust-3-light.webp" dark="/images/create-laravel-rust-3-dark.webp" alt="La boîte de dialogue Nouveau site en train de créer orders.test après 1 minute 35 secondes : Vérifications terminées, Génération du projet en cours avec la sortie de cargo build dans le journal en dessous, puis Configuration, Migrations, Enregistrement dans Yerd et Prêt encore à venir" />

4. Une fois terminé, la boîte de dialogue affiche l'adresse du site avec
   **Ouvrir dans l'éditeur**, **Finder** et **Ouvrir le site**.

   <ThemedImage light="/images/create-laravel-rust-4-light.webp" dark="/images/create-laravel-rust-4-dark.webp" alt="La boîte de dialogue du nouveau site Laravel Rust terminée : orders.test est prêt sur https://orders.test, Laravel Rust avec SQLite, en 4 min 12 s, avec Ouvrir dans l'éditeur, Finder et Ouvrir le site" />

### Depuis la CLI {#from-the-cli}

```sh
yerd laravel-rust new orders
yerd laravel-rust new storefront --path ~/Sites --database postgres --secure
```

L'application est créée dans le répertoire courant, sauf si `--path` désigne un
autre dossier ; `--database` choisit la base de données et `--secure` la sert en
HTTPS. La commande suit la sortie de la tâche jusqu'à la fin. Voir
[`yerd laravel-rust new`](../reference/cli/laravel-rust#create-a-site).

### La base de données {#the-database}

La **base de données** est **SQLite** par défaut : un fichier dans le projet,
rien à lancer. **PostgreSQL** et **MySQL** utilisent le service de Yerd, qu'il
installe et démarre si nécessaire, et créent une base de données nommée d'après
le site (les tirets deviennent des underscores). Yerd ajuste en conséquence la
feature Cargo `laravel-rust` de l'application ainsi que les lignes
`DB_CONNECTION` et `DATABASE_URL` du `.env`, puis lance `laravel migrate` pour
que la première page fonctionne.

### Ce qui se passe {#what-happens}

| Phase | Ce que fait Yerd |
| --- | --- |
| Vérifications | Vérifie le nom et le dossier, vérifie Rust, installe Node si nécessaire et récupère la CLI Laravel. Rien n'est encore créé. |
| Création de la base de données | PostgreSQL et MySQL uniquement : démarre le service et crée la base de données. |
| Génération du projet | Lance `laravel new <name> --rust` : télécharge l'application de départ, lance `npm install`, la compile et génère `APP_KEY`. |
| Configuration | Bascule la feature Cargo et le `.env` sur la base de données choisie. |
| Migrations | Lance `laravel migrate`. |
| Enregistrement dans Yerd | Sert le dossier comme site. Il est détecté comme Laravel Rust, reçoit son port et le processus `laravel-rust`, et `APP_URL` est réglé sur son adresse. |

La compilation et les migrations disposent de jusqu'à une heure, pour les
premières compilations lentes. Si une étape jusqu'aux migrations incluses échoue
ou est annulée, Yerd supprime le nouveau dossier et supprime la base de données
qu'il a créée. Une fois les migrations terminées, il est trop tard pour annuler :
Yerd enregistre quand même le site et règle `APP_URL`, et conserve le dossier et
la base de données. Yerd refuse de créer dans un dossier qui contient déjà des
fichiers. Un dossier vide existant est remplacé : il est supprimé avant que la
CLI Laravel le recrée, et n'est pas restauré si la création échoue. La CLI
Laravel peut conserver un petit cache de vérification des mises à jour dans
`~/.laravel/`.

Avec la CLI, Ctrl-C annule la création de la même manière : avant la fin des
migrations, Yerd arrête la compilation, supprime le nouveau dossier et supprime
la base de données qu'il a créée ; après, la création se termine normalement.
Appuyez de nouveau sur Ctrl-C pour arrêter d'attendre.

## Détection {#detection}

Un dossier parqué ou lié est un site Laravel Rust quand son `Cargo.toml` liste
`laravel-rust` sous `[dependencies]`. Yerd étiquette le site **Laravel Rust**
dans l'application de bureau et `laravel-rust` dans la colonne PHP de
`yerd sites`, et ne le sert jamais avec PHP. Un nouveau dossier dans un
répertoire parqué est pris en compte dès qu'il apparaît ; un site lié, ou un site
parqué que Yerd connaît déjà, est redétecté au prochain changement de site, au
prochain rescan ou au prochain redémarrage du démon.

Une dépendance renommée (`framework = { package = "laravel-rust", ... }`) compte
aussi. Une dépendance déclarée uniquement via `[workspace.dependencies]` n'est
pas détectée.

Dans l'application de bureau, sélectionnez le site sur la page **Sites**.
L'inspecteur affiche le framework **Laravel Rust** et masque les réglages
propres à PHP. Sa carte **Laravel Rust** affiche l'adresse vers laquelle Yerd
transmet, l'interrupteur **Exécuter avec Yerd**, et un avertissement quand
l'application ne fait pas encore confiance au proxy de Yerd (voir
[Faire confiance aux en-têtes de proxy de Yerd](#trusting-yerd-s-proxy-headers)).

<ThemedImage light="/images/laravel-rust-site-light.webp" dark="/images/laravel-rust-site-dark.webp" alt="La page Sites avec storefront.test sélectionné : la liste l'étiquette Laravel Rust sans version de PHP, et l'inspecteur affiche le framework « Laravel Rust, servi par son propre serveur », puis une carte Laravel Rust avec l'adresse 127.0.0.1:8100, l'interrupteur Exécuter avec Yerd activé et un avertissement « Proxy non approuvé » avec la ligne trust_proxies à copier" />

## Le port {#the-port}

Chaque site Laravel Rust reçoit son propre port de loopback dans la plage
`8100`-`8999`. Yerd choisit un port libre qu'aucun autre réglage de Yerd
n'utilise (services, e-mails, web, DNS, ports de configuration du LAN, ou cible
d'un proxy local), l'enregistre dans sa configuration et le conserve : le site
retrouve le même port après un redémarrage. Chaque requête vers les domaines du
site, en HTTP ou en HTTPS, est transmise à `127.0.0.1:<port>` (ou à
`[::1]:<port>` quand l'application n'écoute qu'en IPv6) avec son en-tête `Host`
intact, les en-têtes `X-Forwarded-For`, `X-Forwarded-Host` et
`X-Forwarded-Proto` ajoutés, et les upgrades WebSocket transmis.

Consultez le port avec :

```sh
yerd laravel-rust status my-app
```

## Exécuter l'application {#running-the-app}

### Yerd l'exécute pour vous {#yerd-runs-it-for-you}

Il n'y a rien à configurer. Quand Yerd détecte un site Laravel Rust pour la
première fois, il ajoute un [processus de site](./site-processes) nommé
`laravel-rust` qui exécute

```sh
[ -d node_modules ] || npm install && SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev
```

dans le dossier du site à la première requête : un clone tout neuf passe donc
une fois par `npm install`, et un projet déjà installé démarre immédiatement.
Yerd affiche la page d'attente pendant que l'application se compile et démarre,
la laisse tourner pendant que vous utilisez le site, et l'arrête après
30 minutes d'inactivité (ou après le délai d'inactivité global s'il est plus
long), car un redémarrage à froid peut impliquer un `cargo build` lent. Un délai
d'inactivité propre au site, réglé dans la carte **Processus** du site, l'emporte
sur les deux.

Pour exécuter l'application vous-même, désactivez-le :

```sh
yerd laravel-rust off my-app
```

ou désactivez **Exécuter avec Yerd** dans la carte **Laravel Rust** du site dans
l'application de bureau. Yerd retient ce choix : le processus n'est pas rajouté
lors d'un rescan ou d'un redémarrage. Supprimer le site (le délier, ou retirer
son dossier du parcage) l'oublie, si bien que rajouter le site réactive le
serveur. `yerd laravel-rust on my-app` le réactive.

### L'exécuter vous-même {#run-it-yourself}

Tant que Yerd ne l'exécute pas, `yerd laravel-rust status` et l'application de
bureau affichent la commande à lancer dans le dossier du site, avec le port du
site déjà renseigné :

```sh
SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev
```

## La première compilation et les recompilations {#the-first-build-and-rebuilds}

Un `cargo build` à froid peut prendre plusieurs minutes : le processus géré
`laravel-rust` dispose donc de jusqu'à 20 minutes pour commencer à écouter sur
son port, au lieu de la minute habituelle. Ouvrez **Show output** sur la page
d'attente pour suivre la compilation en direct. Pendant que l'application se
compile, ou redémarre après l'enregistrement d'un fichier, rien n'écoute sur le
port. Pendant ce temps, Yerd affiche à un navigateur la page d'attente qui se
rafraîchit d'elle-même, et renvoie un `503` avec `Retry-After` à tout autre
client, au lieu d'une erreur, puis enchaîne sur votre page dès que l'application
est revenue.

<ThemedImage light="/images/laravel-rust-loading-light.png" dark="/images/laravel-rust-loading-dark.png" alt="La page d'attente de storefront.test : « Starting processes 1:05 », avec Show output déplié en un panneau montrant la sortie de l'exécution en cours : le cargo build du serveur qui compile des crates, étiqueté [server], et les lignes de démarrage du serveur de développement Vite, étiquetées [vite]" />

Le panneau de sortie suit la ligne la plus récente à mesure qu'elle arrive, sauf
si vous remontez pour lire quelque chose. Il n'apparaît que pour les requêtes
venant de cette machine : un téléphone sur votre LAN ou un visiteur d'un lien
partagé voit la page d'attente sans le panneau.

La page d'attente apparaît aussi quand vous exécutez l'application vous-même et
qu'elle ne tourne pas. Si elle ne disparaît jamais, consultez la sortie de
compilation :

```sh
yerd processes logs my-app laravel-rust
```

ou **Journaux** sur la ligne `laravel-rust` de la carte **Processus** du site.

## cargo et node {#cargo-and-node}

Le processus s'exécute via votre shell de connexion, comme tout processus de
site. Les `node` et `npm` gérés par Yerd viennent en premier dans le `PATH`,
puis `~/.cargo/bin` (où rustup installe `cargo`) s'il existe, puis le `PATH` de
votre shell de connexion. L'application est donc compilée avec la toolchain de
rustup, celle que Yerd vérifie lors de la création d'une application, même quand
un Rust de Homebrew ou de la distribution apparaît plus tôt dans le `PATH` de
votre shell de connexion. Les autres processus de site gardent `~/.cargo/bin` à
la fin. Vous pouvez installer rustup depuis la page [Outils](./tooling) de
l'application de bureau.

## Faire confiance aux en-têtes de proxy de Yerd {#trusting-yerd-s-proxy-headers}

L'application ne tient compte des en-têtes `X-Forwarded-*` que si on lui dit de
faire confiance au proxy. Sans cela, elle génère des liens `http://` sur un site
HTTPS. Quand `src/app.rs` ne contient aucun appel à `trust_proxies`,
`yerd laravel-rust status` et l'application de bureau affichent un avertissement
avec la ligne à ajouter à la configuration de votre middleware :

```rust
middleware.trust_proxies(["127.0.0.1", "::1"]);
```

Yerd ne modifie jamais votre code source.

## APP_URL {#app-url}

Quand le `.env` du site contient une ligne `APP_URL=` active, Yerd la maintient
en phase avec l'adresse du site : la première détection du site par Yerd,
l'activation ou la désactivation de HTTPS, le changement du domaine principal ou
l'activation de **Exécuter avec Yerd** la réécrivent en `https://my-app.test`
(ou avec le schéma et le domaine actuels). Une `APP_URL` commentée ou absente
n'est pas touchée.

## Bon à savoir {#good-to-know}

- Renommer le processus `laravel-rust` avec `yerd processes edit` en fait un
  processus ordinaire : il perd le délai de démarrage de 20 minutes et
  l'interrupteur apparaît désactivé. `yerd laravel-rust on` refuse alors tant
  que ce processus attend sur le port du site ; supprimez-le ou redonnez-lui le
  nom `laravel-rust`.
- Un processus que vous avez vous-même nommé `laravel-rust` est remplacé par
  `on` et supprimé par `off`. Seule la commande exacte écrite par Yerd bénéficie
  du délai de démarrage de 20 minutes.
- Les règles de routage (`yerd route add`) sont refusées sur un site Laravel
  Rust : son propre serveur gère tout le routage.
- Le processus `laravel-rust` n'est jamais écrit lors d'un export vers un
  [fichier de projet](./project-file), car sa commande contient le port de cette
  machine.
- Les réglages PHP, Xdebug et Insights ne s'appliquent pas aux sites Laravel
  Rust.

## Voir aussi {#see-also}

- [`yerd laravel-rust`](../reference/cli/laravel-rust) - la référence de la commande.
- [Créer un nouveau site](./sites#create-a-new-site) - la boîte de dialogue Nouveau site.
- [Processus des sites](./site-processes) - comment les processus à la demande démarrent, attendent et s'arrêtent.
- [Référence de configuration](../reference/configuration#laravel-rust) - la table `[laravel_rust]`.
