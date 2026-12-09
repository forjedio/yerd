# Qu'est-ce que Yerd ? {#what-is-yerd}

Yerd est un environnement de développement PHP local rapide, sans privilèges root et open source. Il sert vos projets sur des domaines `.test` en HTTP et HTTPS, exécute une version de PHP différente pour chaque site et gère le tout depuis un petit démon en arrière-plan. Pas de Docker, pas de `sudo` au quotidien, pas d'abonnement.

Si vous avez utilisé [Laravel Herd](https://herd.laravel.com), vous en connaissez l'intérêt : vous ouvrez `https://my-app.test` et tout fonctionne - la bonne version de PHP, un certificat de confiance, sans complication. Yerd fait de même, sur macOS et Linux, et il est entièrement open source.

<ThemedImage light="/images/overview-light.webp" dark="/images/overview-dark.webp" alt="Le tableau de bord Aperçu de l'application de bureau Yerd" />

## Pourquoi Yerd ? {#why-yerd}

Mettre en place PHP en local de manière traditionnelle, c'est assembler un serveur web, un outil DNS, une procédure de certificats et un moyen de jongler entre les versions de PHP. Docker masque ce câblage, mais l'échange contre des téléchargements d'images et une VM dont vous ne vouliez pas. Yerd vous donne le même résultat avec de simples processus natifs :

- **Des sites sans configuration.** Déposez un projet dans un dossier parqué et il est immédiatement disponible sur `<name>.test` - pas de fichiers de configuration, pas d'hôtes virtuels. [Sites →](./sites)
- **Un HTTPS qui fonctionne tout simplement.** Yerd émet à la demande un certificat de confiance pour chaque site : un cadenas vert, aucun avertissement du navigateur, pas de manipulations avec `mkcert`. [HTTPS →](./https)
- **N'importe quelle version de PHP, par site.** Installez autant de versions que nécessaire et associez à chaque projet celle qu'il lui faut. [Versions de PHP →](./php-versions)
- **Sans root par conception.** Après une unique configuration initiale, rien ne s'exécute en tant qu'administrateur - le démon, la CLI et l'application tournent tous sous votre compte. [Élévation →](./elevation)
- **Léger et natif.** Un petit démon (moins de 32 Mo), pas de conteneurs, pas de VM, pas d'Electron. Les builds PHP ne sont téléchargés que lorsque vous les demandez.
- **Tout est inclus.** Bases de données, caches et recherche (MySQL, MariaDB, PostgreSQL, MongoDB, Redis via Valkey, Meilisearch), capture des e-mails, diffusion en direct des dumps Laravel et [partage](./sharing) public en un clic via Cloudflare Tunnel sont intégrés - pas ajoutés après coup.
- **Les applications Laravel Rust aussi.** Un projet [Laravel Rust](./laravel-rust) obtient le même domaine `.test` et le même HTTPS. Yerd compile et lance le serveur propre à l'application lorsque vous ouvrez le site, sans aucune configuration. [Laravel Rust →](./laravel-rust) Les applications [Laravel Go](./laravel-go) sont servies de la même manière.
- **Autodiagnostic.** Des vérifications de santé intégrées montrent ce qui ne va pas et réparent pour vous les problèmes sans risque. [Diagnostic →](./diagnostics)

## Un seul outil, deux façons de le piloter {#one-tool-two-ways-to-drive-it}

Sous le capot, Yerd est un unique démon en arrière-plan qui gère tout - vos sites, PHP, HTTPS et le DNS. Vous le pilotez comme vous le souhaitez :

- l'**[application de bureau](./desktop-app)** - une application native dans la barre d'état (illustrée ci-dessus), ou
- la **[ligne de commande `yerd`](../reference/cli/)** - à part entière et entièrement scriptable.

Les deux ne sont que des clients du même démon : une modification faite dans l'un apparaît immédiatement dans l'autre - ils ne peuvent jamais être en désaccord sur ce qui tourne.

## Comment ça marche {#how-it-works}

Lorsque vous ouvrez `https://my-app.test` :

1. Le DNS intégré de Yerd répond à `*.test` avec votre propre machine (`127.0.0.1`).
2. Son proxy inverse associe l'adresse à un site et transmet la requête à la bonne version de PHP.
3. Pour les sites sécurisés, il sert le HTTPS avec un certificat issu de l'autorité de certification locale de Yerd - approuvée une fois, valable partout.

C'est tout le chemin, et il se trouve entièrement dans ce seul démon. Curieux de connaître les rouages internes ? Consultez la présentation de l'[architecture](/developer/architecture).

## Un rapide aperçu {#a-quick-taste}

```sh
yerd install php 8.5          # grab a PHP version
yerd park ~/Sites             # serve every project in a folder
yerd secure my-app            # turn on trusted HTTPS
# open https://my-app.test - done
```

Le guide [Premiers pas](./getting-started) détaille la démarche à partir d'une machine vierge.

## À qui s'adresse Yerd {#who-yerd-is-for}

- **Aux développeurs PHP et Laravel** qui veulent des sites `.test` à la Herd et un HTTPS de confiance sur macOS ou Linux.
- **À tous ceux qui jonglent entre plusieurs versions de PHP** et ont besoin d'une version précise par projet.
- **À ceux qui préfèrent ne pas utiliser Docker** pour le développement local et privilégient des processus natifs et légers.
- **Aux développeurs attachés à l'open source** qui veulent un outil qu'ils peuvent lire, auditer et auquel ils peuvent contribuer.

## Étapes suivantes {#next-steps}

- [Premiers pas](./getting-started) - installez Yerd et servez votre premier site.
- [Fonctionnalités](./desktop-app) - un tour de tout ce que Yerd sait faire, écran par écran.
- [Comparer](/fr/vs/) - comment Yerd se positionne face à [Laravel Herd](/fr/vs/laravel-herd), [Lerd](/fr/vs/lerd), [Flock](/fr/vs/flock) et [EnvKit](/fr/vs/envkit).
