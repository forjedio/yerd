# Versions de PHP {#php-versions}

Yerd exécute **autant de versions de PHP que vous le souhaitez côte à côte** et vous laisse choisir celle qu'utilise chaque site. PHP n'est pas inclus, l'installation reste donc légère. La première fois que vous demandez une version, Yerd télécharge une build PHP précompilée et liée statiquement, que Yerd publie lui-même (signée et vérifiée par somme de contrôle), et supervise un pool PHP-FPM par version derrière le [proxy inverse](./sites).

## Dans l'application de bureau {#in-the-desktop-app}

Le moyen le plus rapide de gérer PHP est la page **PHP** (dans le groupe **Environnement**) de l'[application de bureau](./desktop-app#php). C'est une vue en direct de chaque version installée et des commandes pour les modifier, sans aucune commande à retenir.

<ThemedImage light="/images/php-light.png" dark="/images/php-dark.png" alt="La page PHP : Valeurs partagées et PHP 8.4, 8.3 et 7.4 dans la liste, un bandeau de mise à jour pour 8.3, et l'inspecteur de PHP 8.4 avec sa grille de réglages, ses extensions supplémentaires, ses directives ini et son interrupteur Xdebug" />

- La liste commence par une ligne **Valeurs partagées**, puis vos versions installées, de la plus récente à la plus ancienne. Chaque version affiche une puce **Par défaut** ou **Ancienne**, sa version corrective et l'état en direct de son pool FPM (en cours, inactif ou en échec), **Xdebug activé** quand son pool charge [Xdebug](./xdebug), et soit une puce de mise à jour (par ex. `↑ 8.4.15`), soit une discrète étiquette **personnalisée** quand elle a sa propre configuration. **Installer une autre version** se trouve à la fin. Sur une fenêtre plus étroite, la liste devient un tableau (colonnes version corrective, FPM, mémoire (RSS), Xdebug et mise à jour), et choisir une ligne ouvre ses détails dans un tiroir.

  <ThemedImage light="/images/php-compact-light.png" dark="/images/php-compact-dark.png" alt="La page PHP dans une fenêtre plus étroite : un tableau avec les colonnes version corrective, FPM, mémoire, Xdebug et mise à jour pour chaque version" />

- **Rechercher des mises à jour** revérifie les mises à jour correctives. Quand il y en a en attente, un bandeau sous la liste propose **Mettre à jour** (une version) ou **Tout mettre à jour** : [les mises à jour ne font que vous avertir](#updates-are-notify-only).
- **Installer PHP** ouvre une liste unique des versions installables : d'abord celles prises en charge, puis les [anciennes versions mineures](#legacy-php-versions) (7.4 / 8.0 / 8.1), les versions installées étant signalées. Choisir une ancienne version affiche un avertissement de fin de prise en charge et une case **Je comprends — l'installer quand même** qui doit être cochée avant que **Installer** soit activé. Une boîte de dialogue de progression affiche le téléchargement ; vous pouvez la fermer et Yerd poursuit l'installation en arrière-plan (la barre latérale affiche l'installation, et une notification vous prévient quand elle est terminée).

  <ThemedImage light="/images/php-install-light.png" dark="/images/php-install-dark.png" alt="La boîte de dialogue Installer PHP : les versions prises en charge, de 8.5 à 8.2, au-dessus des anciennes 8.1, 8.0 et 7.4, avec l'ancienne 8.1 choisie, son avertissement de fin de prise en charge et sa case de confirmation" />

- Choisir une version affiche son inspecteur : son état, **Redémarrer le pool** (quand le pool est en cours d'exécution ou en échec), et un menu `···` avec **Définir par défaut** (désactivé pour la version par défaut et pour les anciennes versions), **Mettre à jour vers …** (quand c'est possible) et **Désinstaller PHP …**.
- La grille **Réglages** de l'inspecteur remplace les [valeurs partagées](#tuning-php-settings) pour cette version (les champs vides en héritent ; voir [Configuration par version](#per-version-configuration)). Les lignes modifiées reçoivent un point bleu, et **Rétablir les réglages communs** les vide toutes. La grille contient aussi **Workers FPM** (combien de workers PHP cette version peut exécuter à la fois) et, quand la build inclut FFI, **FFI dans les requêtes web**. **Enregistrer**, dans une barre épinglée en bas de l'inspecteur, applique les champs que vous avez modifiés (tout ce qui a été réglé entre-temps depuis la CLI est conservé) et ne redémarre que le pool de cette version.

  <ThemedImage light="/images/php-version-settings-light.png" dark="/images/php-version-settings-dark.png" alt="L'inspecteur de PHP 8.3 avec deux modifications non enregistrées : Limite de mémoire à 1G et Workers FPM à 24, marqués de points bleus, les autres champs affichant les valeurs partagées héritées, et la barre Enregistrer épinglée" />

- Sous la grille, **Extensions supplémentaires** enregistre des [extensions personnalisées](#custom-extensions) et **Autres directives ini** modifie des directives libres (par ex. `apc.shm_size = 128M`) ; les deux s'appliquent dès que vous ajoutez, modifiez ou supprimez une entrée. La section **Xdebug** contient l'interrupteur de l'[Xdebug intégré](./xdebug), ses modes et son déclencheur de démarrage.
- Le volet **Valeurs partagées** modifie les [valeurs ini globales par défaut](#tuning-php-settings) appliquées à chaque version, ainsi que l'interrupteur FFI et **Redémarrer tous les pools**. Laissez un champ vide pour utiliser la valeur par défaut intégrée de PHP ; **Enregistrer** (épinglé en bas) n'applique que les champs que vous avez modifiés et redémarre chaque pool en cours d'exécution.

  <ThemedImage light="/images/php-shared-defaults-light.png" dark="/images/php-shared-defaults-dark.png" alt="Le volet Valeurs partagées : réglages de mémoire, d'envoi, d'exécution et d'erreurs appliqués à chaque version, l'interrupteur FFI dans les requêtes web et Redémarrer tous les pools" />

- Les modifications non enregistrées sont signalées dans la liste et survivent au passage d'une version à l'autre ; fermer le tiroir avec des modifications non enregistrées demande d'abord confirmation.

## Depuis la ligne de commande {#from-the-command-line}

### Installer une version {#installing-a-version}

```sh
yerd install php 8.5
```

Yerd détecte votre plateforme (`linux`/`macos`, `x86_64`/`aarch64`), récupère le manifeste signé `php.json` de Yerd, résout la build unique publiée pour votre plateforme et votre version mineure, télécharge les archives CLI et FPM, vérifie chacune par rapport à son SHA-256 publié, puis les met en place de façon atomique. Le manifeste fait foi pour ce qui est installable : une nouvelle version corrective de PHP devient donc disponible dès que le pipeline de build de Yerd la publie.

Les installations sont **idempotentes** : relancer la commande remplace le répertoire par un téléchargement frais de la build actuelle. Si la version n'est pas publiée pour votre plateforme, l'installation échoue proprement et n'écrit rien. Le démon en cours d'exécution prend en compte une nouvelle version automatiquement, sans redémarrage.

::: info Une version est toujours un major.minor
Une « version de PHP » désigne une paire `major.minor` comme `8.5`, jamais une version corrective complète comme `8.3.12`. Yerd installe et suit la dernière version corrective de la version mineure que vous demandez, et les mises à jour vous font passer à une version corrective plus récente de cette même version mineure. La saisie est `8.5` (ou `php8.5`) ; la version majeure doit être comprise dans `5..=9`, la mineure dans `0..=99`.
:::

::: info Téléchargements signés et vérifiés par empreinte
Le manifeste `php.json` est signé avec une clé minisign dédiée dont la moitié publique est intégrée à Yerd ; le démon vérifie cette signature avant de faire confiance au manifeste, puis vérifie chaque archive téléchargée par rapport au SHA-256 indiqué dans le manifeste. Comme PHP s'exécute sous votre compte, cette vérification fait partie du chemin critique de l'installation, pas seulement des mises à jour.
:::

### Anciennes versions de PHP {#legacy-php-versions}

Yerd propose aussi trois versions mineures **qui ne sont plus prises en charge**
(**7.4**, **8.0** et **8.1**) depuis un manifeste `php-legacy.json` distinct et
signé séparément. C'est la même clé minisign et la même vérification SHA-256 par
archive que pour `php.json`, seule la liste diffère.

Ces versions ont dépassé leur fin de vie en amont et peuvent contenir des
**failles de sécurité non corrigées** : en installer une demande donc un
consentement explicite :

```sh
yerd install php 7.4 --legacy
```

Lancer `yerd install php 7.4` sans `--legacy` refuse et affiche un avertissement
de fin de prise en charge au lieu d'installer. Dans l'application de bureau, la
boîte de dialogue **Installer PHP** liste les anciennes versions mineures sous
leur propre titre **Ancienne** ; en choisir une affiche un avertissement de fin
de prise en charge et une case de confirmation obligatoire (« Je comprends —
l'installer quand même ») avant que le bouton Installer soit activé.

Une fois installée, une ancienne version est soumise à des restrictions strictes :

- **Elle ne peut pas être la version par défaut globale.** `yerd use 7.4` est
  refusé ; l'application de bureau désactive **Définir par défaut** pour les
  anciennes versions.
- **Pas de couverture de code.** `phpcover`, `php7.4cover` / `php8.0cover` /
  `php8.1cover` et `yerd coverage` renvoient tous une erreur au lieu de
  s'exécuter : voir [Couverture de code](./code-coverage).
- **Insights se limite aux temps.** Les requêtes sont toujours chronométrées,
  mais il n'y a ni requêtes SQL, ni dumps, ni démarrages à froid ; les réglages
  d'Insights marquent les anciennes versions **TROP ANCIENNE : TEMPS SEULEMENT** :
  voir [Insights](./laravel-dumps).
- **Pas de builds `.so` de `pcov` ni de `yerd-dump`.** Aucune de ces extensions
  n'est compilée pour les versions de PHP en fin de vie, ce qui explique pourquoi
  la couverture et les données de l'extension d'Insights ne fonctionnent pas sur
  les anciennes versions.

Une ancienne version **peut** quand même être attribuée à un site précis
(`yerd use my-app 7.4`), mais pas comme version par défaut globale. Voir
[Versions par site](#per-site-versions).

### Extensions intégrées {#bundled-extensions}

Les builds de Yerd incluent le jeu d'extensions **bulk** : une application
Laravel réelle a donc tout ce qu'il lui faut d'emblée. Parmi les points forts :
**`intl`** (ICU, requis par le helper `Number` de Laravel), **`sodium`**,
**`mysqli`**, **`gd`**, **`imagick`**, **`redis`**, **`opcache`** et
**`swoole`**. L'accès aux bases de données est assuré par les pilotes PDO
**`pdo_mysql`**, **`pdo_pgsql`** et **`pdo_sqlite`** (si bien que
`PDO::getAvailableDrivers()` renvoie les trois), à côté des extensions natives
`mysqli`, `pgsql` et `sqlite3`. La couverture est fournie séparément par `pcov` :
voir [Couverture de code](./code-coverage).

La liste qui fait foi pour une installation donnée est `php -m` (via le
[shim `php`](#the-global-default)) ; le jeu complet des builds actuelles figure
ci-dessous. Il change rarement d'une mise à jour corrective à l'autre.

<details>
<summary><b>Liste complète des extensions intégrées</b> (PHP 8.5 ; 8.4 est identique, sans <code>lexbor</code> ni <code>uri</code>)</summary>

Les entrées marquées *(core)* font partie de toute build PHP standard ; les
autres sont les extensions supplémentaires ajoutées par la build « bulk » de
Yerd. Deux extensions sont **nouvelles dans PHP 8.5** et absentes de 8.4, comme
indiqué.

| Extension | Rôle |
| --- | --- |
| `apcu` | Cache en mémoire partagée au sein du processus (APCu) pour stocker des données utilisateur d'une requête à l'autre d'un pool. |
| `bcmath` | Arithmétique décimale en précision arbitraire, pour l'argent et les autres calculs exacts. |
| `bz2` | Compression et décompression de flux bzip2. |
| `calendar` | Conversions entre systèmes calendaires (jour julien, grégorien, juif, républicain). |
| `Core` | *(core)* Le moteur PHP lui-même : constructions du langage et fonctions intégrées. |
| `ctype` | *(core)* Vérifications rapides de classes de caractères comme `ctype_digit()` et `ctype_alpha()`. |
| `curl` | Transferts réseau via libcurl (HTTP/S, FTP et plus) ; le backend par défaut de Guzzle. |
| `date` | *(core)* Gestion des dates et heures, y compris `DateTime` et les données de fuseaux horaires. |
| `dba` | Abstraction de base de données clé/valeur au-dessus de moteurs de type dbm (GDBM et consorts). |
| `dom` | *(core)* API DOM arborescente pour lire et manipuler des documents XML et HTML. |
| `event` | Bindings libevent pour des boucles d'E/S événementielles et non bloquantes. |
| `exif` | Lit les métadonnées EXIF (appareil, orientation, GPS) intégrées aux fichiers image. |
| `ffi` | Foreign Function Interface : appeler des bibliothèques C natives depuis PHP, comme le fait php-vips avec libvips. Voir [FFI et php-vips](#ffi-and-php-vips). |
| `fileinfo` | *(core)* Détecte le type MIME d'un fichier à partir de son contenu plutôt que de son nom. |
| `filter` | *(core)* Valide et nettoie des données avec `filter_var()` (e-mails, URL, entiers, …). |
| `ftp` | Prise en charge du protocole FTP côté client. |
| `gd` | Création et manipulation d'images : redimensionner, recadrer, dessiner et convertir les formats courants. |
| `gmp` | Arithmétique entière en précision arbitraire via GNU MP, plus rapide que `bcmath` pour les grands entiers. |
| `hash` | *(core)* Framework de hachage général (`hash()`, HMAC) couvrant de nombreux algorithmes. |
| `iconv` | *(core)* Conversion de jeux de caractères entre encodages de texte. |
| `imagick` | Bindings ImageMagick pour le traitement d'images avancé et un large éventail de formats. |
| `imap` | Accès aux boîtes IMAP, POP3 et NNTP. |
| `intl` | Internationalisation Unicode/ICU : formatage des nombres et des dates, collation, translittération ; requis par le helper `Number` de Laravel. |
| `json` | *(core)* Encodage et décodage JSON. |
| `ldap` | Client d'annuaire LDAP (OpenLDAP), y compris les contrôles de résultats paginés pour Active Directory et les serveurs similaires. |
| `lexbor` | **Nouveau dans PHP 8.5.** Le moteur HTML5 Lexbor qui alimente le nouveau parseur `\Dom\HTMLDocument`. |
| `libxml` | *(core)* La base libxml2 partagée sur laquelle reposent les autres extensions XML. |
| `mbstring` | Fonctions de chaînes sûres pour le multioctet, pour UTF-8 et les autres encodages. |
| `mysqli` | Le pilote MySQL/MariaDB amélioré et complet. |
| `mysqlnd` | Le backend de pilote natif sur lequel reposent `mysqli` et le pilote MySQL de PDO. |
| `openssl` | TLS, chiffrement symétrique/asymétrique, signatures et gestion des certificats X.509. |
| `opentelemetry` | Points d'accroche du moteur permettant à OpenTelemetry d'instrumenter automatiquement le code pour les traces et les métriques. |
| `pcntl` | Contrôle des processus Unix (fork, signaux, `waitpid`) pour les processus workers en CLI. |
| `pcre` | *(core)* Expressions régulières compatibles Perl, c'est-à-dire les fonctions `preg_*`. |
| `PDO` | *(core)* La couche d'abstraction d'accès aux bases de données ; les pilotes intégrés couvrent MySQL, PostgreSQL et SQLite. |
| `pdo_mysql` | Pilote PDO pour MySQL/MariaDB. |
| `pdo_pgsql` | Pilote PDO pour PostgreSQL. |
| `pdo_sqlite` | Pilote PDO pour SQLite. |
| `pgsql` | Bibliothèque cliente PostgreSQL native (fonctions `pg_*` reposant sur libpq). |
| `Phar` | *(core)* Prise en charge des archives PHP : regrouper toute une application dans un seul fichier distribuable. |
| `posix` | Bindings des appels système POSIX (utilisateurs, groupes, infos sur les processus) sous Unix. |
| `protobuf` | Runtime Google Protocol Buffers pour une (dé)sérialisation binaire compacte et rapide. |
| `random` | *(core)* L'API moderne d'aléatoire (moteurs `Randomizer`, `random_int()`). |
| `readline` | Édition de ligne interactive et historique pour les programmes CLI et REPL. |
| `redis` | Client pour le magasin de données en mémoire Redis / Valkey (phpredis). |
| `Reflection` | *(core)* Introspection à l'exécution des classes, fonctions et attributs. |
| `session` | *(core)* Gestion de l'état de session côté serveur. |
| `shmop` | Accès direct en lecture/écriture aux segments de mémoire partagée. |
| `SimpleXML` | *(core)* Accès simple et orienté objet aux documents XML. |
| `soap` | Client et serveur SOAP pour les services web XML. |
| `sockets` | API de sockets BSD de bas niveau pour construire des protocoles réseau personnalisés. |
| `sodium` | *(core)* Cryptographie moderne libsodium : chiffrement authentifié, signature et hachage. |
| `SPL` | *(core)* Standard PHP Library : classes de structures de données, itérateurs et interfaces. |
| `sqlite3` | Le moteur de base de données SQLite, embarqué et autonome. |
| `standard` | *(core)* La bibliothèque de fonctions standard de PHP (chaînes, tableaux, maths, fichiers, URL, …). |
| `swoole` | Runtime asynchrone à base de coroutines et framework de serveur haute performance. |
| `sysvmsg` | Communication inter-processus par files de messages System V. |
| `sysvsem` | Sémaphores System V pour coordonner des processus. |
| `sysvshm` | Communication inter-processus par mémoire partagée System V. |
| `tokenizer` | *(core)* Découpe le code source PHP en tokens ; utilisé par les linters et les outils d'analyse statique. |
| `uri` | **Nouveau dans PHP 8.5.** Un parseur d'URI intégré et conforme aux spécifications (RFC 3986 et WHATWG). |
| `xml` | *(core)* Analyse XML événementielle (SAX/Expat). |
| `xmlreader` | *(core)* Lecteur en flux, en mode pull, pour les gros documents XML. |
| `xmlwriter` | *(core)* Écrivain en flux pour générer du XML. |
| `xsl` | Transformations par feuilles de style XSLT 1.0 sur le DOM. |
| `Zend OPcache` | Met en cache le bytecode PHP compilé en mémoire partagée pour que les scripts ne soient pas réanalysés à chaque requête (une extension Zend). Le JIT fonctionne avec `swoole`. |
| `zip` | Lecture et écriture d'archives ZIP. |
| `zlib` | Compression de flux gzip / deflate. |

</details>

Besoin d'une extension absente de ce jeu ? Enregistrez la vôtre avec
[`yerd php ext`](#custom-extensions).

Les [anciennes versions](#legacy-php-versions) (7.4 / 8.0 / 8.1) incluent un jeu
d'extensions plus réduit et uniforme, compilé une fois pour les trois versions
mineures en fin de vie : il abandonne `ffi` et quelques extensions qui
nécessitent PHP 8.0+ ou un `swoole` plus récent que ce que 7.4 peut exécuter.

<details>
<summary><b>Liste des extensions des anciennes builds</b> (7.4 / 8.0 / 8.1 - identique pour les trois)</summary>

| Extension | Rôle |
| --- | --- |
| `apcu` | Cache en mémoire partagée au sein du processus (APCu) pour stocker des données utilisateur d'une requête à l'autre d'un pool. |
| `bcmath` | Arithmétique décimale en précision arbitraire, pour l'argent et les autres calculs exacts. |
| `bz2` | Compression et décompression de flux bzip2. |
| `calendar` | Conversions entre systèmes calendaires (jour julien, grégorien, juif, républicain). |
| `ctype` | Vérifications rapides de classes de caractères comme `ctype_digit()` et `ctype_alpha()`. |
| `curl` | Transferts réseau via libcurl (HTTP/S, FTP et plus) ; le backend par défaut de Guzzle. |
| `dba` | Abstraction de base de données clé/valeur au-dessus de moteurs de type dbm (GDBM et consorts). |
| `dom` | API DOM arborescente pour lire et manipuler des documents XML et HTML. |
| `event` | Bindings libevent pour des boucles d'E/S événementielles et non bloquantes. |
| `exif` | Lit les métadonnées EXIF (appareil, orientation, GPS) intégrées aux fichiers image. |
| `fileinfo` | Détecte le type MIME d'un fichier à partir de son contenu plutôt que de son nom. |
| `filter` | Valide et nettoie des données avec `filter_var()` (e-mails, URL, entiers, …). |
| `ftp` | Prise en charge du protocole FTP côté client. |
| `gd` | Création et manipulation d'images : redimensionner, recadrer, dessiner et convertir les formats courants. |
| `gmp` | Arithmétique entière en précision arbitraire via GNU MP, plus rapide que `bcmath` pour les grands entiers. |
| `iconv` | Conversion de jeux de caractères entre encodages de texte. |
| `imagick` | Bindings ImageMagick pour le traitement d'images avancé et un large éventail de formats. |
| `imap` | Accès aux boîtes IMAP, POP3 et NNTP. |
| `intl` | Internationalisation Unicode/ICU : formatage des nombres et des dates, collation, translittération. |
| `ldap` | Client d'annuaire LDAP (OpenLDAP), y compris les contrôles de résultats paginés pour Active Directory et les serveurs similaires. |
| `mbregex` | Expressions régulières compatibles multioctet (les fonctions `mb_ereg*`). |
| `mbstring` | Fonctions de chaînes sûres pour le multioctet, pour UTF-8 et les autres encodages. |
| `mysqli` | Le pilote MySQL/MariaDB amélioré et complet. |
| `mysqlnd` | Le backend de pilote natif sur lequel reposent `mysqli` et le pilote MySQL de PDO. |
| `opcache` | Met en cache le bytecode PHP compilé en mémoire partagée pour que les scripts ne soient pas réanalysés à chaque requête. |
| `openssl` | TLS, chiffrement symétrique/asymétrique, signatures et gestion des certificats X.509. |
| `pcntl` | Contrôle des processus Unix (fork, signaux, `waitpid`) pour les processus workers en CLI. |
| `pdo` | La couche d'abstraction d'accès aux bases de données. |
| `pdo_mysql` | Pilote PDO pour MySQL/MariaDB. |
| `pdo_pgsql` | Pilote PDO pour PostgreSQL. |
| `pdo_sqlite` | Pilote PDO pour SQLite. |
| `pgsql` | Bibliothèque cliente PostgreSQL native (fonctions `pg_*` reposant sur libpq). |
| `phar` | Prise en charge des archives PHP : regrouper toute une application dans un seul fichier distribuable. |
| `posix` | Bindings des appels système POSIX (utilisateurs, groupes, infos sur les processus) sous Unix. |
| `protobuf` | Runtime Google Protocol Buffers pour une (dé)sérialisation binaire compacte et rapide. |
| `readline` | Édition de ligne interactive et historique pour les programmes CLI et REPL. |
| `redis` | Client pour le magasin de données en mémoire Redis / Valkey (phpredis). |
| `session` | Gestion de l'état de session côté serveur. |
| `shmop` | Accès direct en lecture/écriture aux segments de mémoire partagée. |
| `simplexml` | Accès simple et orienté objet aux documents XML. |
| `soap` | Client et serveur SOAP pour les services web XML. |
| `sockets` | API de sockets BSD de bas niveau pour construire des protocoles réseau personnalisés. |
| `sodium` | Cryptographie moderne libsodium : chiffrement authentifié, signature et hachage. |
| `sqlite3` | Le moteur de base de données SQLite, embarqué et autonome. |
| `sysvmsg` | Communication inter-processus par files de messages System V. |
| `sysvsem` | Sémaphores System V pour coordonner des processus. |
| `sysvshm` | Communication inter-processus par mémoire partagée System V. |
| `tokenizer` | Découpe le code source PHP en tokens ; utilisé par les linters et les outils d'analyse statique. |
| `xml` | Analyse XML événementielle (SAX/Expat). |
| `xmlreader` | Lecteur en flux, en mode pull, pour les gros documents XML. |
| `xmlwriter` | Écrivain en flux pour générer du XML. |
| `xsl` | Transformations par feuilles de style XSLT 1.0 sur le DOM. |
| `zip` | Lecture et écriture d'archives ZIP. |
| `zlib` | Compression de flux gzip / deflate. |

Abandonnées par rapport aux builds stables :

- **`opentelemetry`** : nécessite PHP 8.0+, ce qui casse purement et simplement
  la build 7.4.
- **`swoole`** : la build épinglée de `swoole` nécessite une version de PHP plus
  récente que 7.4 et se fragmenterait entre les trois versions mineures en fin de
  vie ; elle est donc abandonnée pour garder un jeu d'anciennes versions
  uniforme.
- **`swoole-hook-mysql`** : dépend de `swoole`.
- **`ffi`** : seules les builds stables l'incluent, ce qui explique pourquoi le
  réglage [Autoriser FFI dans les requêtes web](#ffi-and-php-vips) ne s'applique
  pas aux anciennes versions.
- **`pcov` et `yerd-dump`** : les `.so` externes associés, issus de
  [`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext), ne sont
  pas compilés pour les versions de PHP en fin de vie, ce qui explique pourquoi
  la [couverture](./code-coverage) ainsi que les requêtes SQL et les dumps
  d'[Insights](./laravel-dumps) ne fonctionnent pas sur les anciennes versions.

</details>

### Extensions personnalisées {#custom-extensions}

Quand vous avez besoin d'une extension que les builds de Yerd n'incluent pas (un
module PECL comme `scrypt`, ou votre propre `.so` compilé), enregistrez-la avec
`yerd php ext`. Yerd la charge à la fois dans le runtime web (FPM) **et** dans la
CLI de cette version : `extension_loaded()` renvoie donc `true` sur une route
`.test` et `php -m` la liste (les deux divergeaient auparavant). Composer et
l'installateur Laravel s'exécutent avec le même ini CLI par version, si bien que
la vérification de plateforme de Composer voit aussi l'extension.

```sh
yerd php ext add 8.5 /opt/homebrew/lib/php/pecl/20250925/scrypt.so
yerd php ext list
yerd php ext remove 8.5 scrypt
```

Dans l'application de bureau, **Ajouter une extension** dans l'inspecteur d'une version fait la même chose : choisissez le `.so`, donnez-lui éventuellement un nom, et activez **Charger comme extension Zend** pour les extensions Zend.

<ThemedImage light="/images/php-add-extension-light.png" dark="/images/php-add-extension-dark.png" alt="La boîte de dialogue d'ajout d'une extension à PHP 8.4, avec un chemin swoole.so choisi, le nom swoole et l'interrupteur d'extension Zend désactivé" />

- **Les extensions sont liées à une version de PHP.** Un `.so` natif est compilé
  pour une version *mineure* de PHP : vous l'enregistrez donc sous la version pour
  laquelle il a été compilé (`8.5` ci-dessus) ; il n'est chargé que pour cette
  version.
- **Chaque ajout est testé au chargement.** Avant d'enregistrer, Yerd charge
  réellement le `.so` dans le PHP de cette version et le rejette s'il ne se
  charge pas : une build pour la mauvaise version, une dépendance manquante ou
  une extension Zend enregistrée sans `--zend` échoue avec un message clair au
  lieu de casser vos pools en silence.
- **Les extensions Zend** (du type opcache) utilisent `--zend` :
  `yerd php ext add 8.5 /path/ioncube_loader.so --zend`.
- **Xdebug est intégré.** N'enregistrez pas votre propre `xdebug.so` : activez
  celui qui est intégré avec `yerd xdebug on` (voir
  [Déboguer avec Xdebug](./xdebug)). Yerd refuse de charger Xdebug deux fois pour
  la même version.
- **Nommage.** L'identifiant de suppression est par défaut le nom du fichier
  `.so` (`scrypt` ci-dessus) ; remplacez-le avec `--name`.
- **Les fichiers manquants** sont gérés proprement : si un `.so` enregistré
  disparaît plus tard (par ex. Homebrew change son répertoire PECL lors d'une
  mise à niveau), Yerd l'ignore avec un avertissement au lieu d'empêcher le pool
  de démarrer, et `yerd php ext list` le marque `(missing!)`.
- **Désormais intégrée ?** Si vous avez enregistré votre propre build d'une
  extension que Yerd inclut désormais (comme `ldap` ou `ffi`), supprimez-la avec
  `yerd php ext remove`. La charger deux fois fait afficher à PHP l'avertissement
  `Module "ldap" is already loaded`.

Ajouter ou supprimer une extension redémarre le pool FPM en cours d'exécution de
cette version pour l'appliquer. Dans l'application de bureau, le même registre
se trouve dans la carte **Extensions supplémentaires** de l'inspecteur d'une
version, sur la page **PHP** : choisissez la version dans la liste, puis
**Ajouter une extension** et **Choisir** pour rechercher un `.so`. Une extension
dont le fichier a disparu est signalée, et son menu `⋯` peut préremplir une
directive ini correspondante. Les extensions enregistrées sont stockées par
version dans le fichier de configuration : voir la
[Référence de configuration](../reference/configuration#php).

### Stockage des versions {#how-versions-are-stored}

Chaque installation se place dans le répertoire de données de l'utilisateur :

```text
{data}/php/php-8.5/bin/php          # the CLI interpreter
{data}/php/php-8.5/sbin/php-fpm     # the FastCGI process manager
{data}/php/php-8.5/.yerd-version    # the exact patch installed, e.g. "8.5.6"
{data}/bin/php                      # the default-version CLI shim
{data}/bin/php8.5                   # a per-version CLI shim
```

Le répertoire porte le nom de la version **major.minor** (`php-8.5`) ; `.yerd-version` enregistre la version corrective exacte (`8.5.6`). Les vérifications de mises à jour lisent ce marqueur pour savoir si une version corrective plus récente existe. Au démarrage, le démon découvre les versions installées en parcourant ce répertoire et en y trouvant chaque `sbin/php-fpm`.

### La version par défaut globale {#the-global-default}

Yerd a une seule version **par défaut globale**, utilisée pour le shim `php` dans `{data}/bin/php` et comme repli pour tout site qui n'a pas épinglé la sienne. Définissez-la avec un seul argument :

```sh
yerd install php 8.5
yerd use 8.5
```

Une configuration neuve utilise **PHP 8.3** par défaut, mais vous définirez généralement la vôtre juste après l'installation.

::: warning Les anciennes versions ne peuvent pas être par défaut
Une [ancienne version](#legacy-php-versions) (7.4 / 8.0 / 8.1) ne peut pas être
la version par défaut globale : `yerd use 7.4` est refusé côté client, et
l'application de bureau désactive **Définir par défaut** pour les anciennes
versions. Elle peut toujours être épinglée à un site précis.
:::

::: tip Ajoutez le répertoire des shims à votre PATH
Placez `{data}/bin` (Yerd affiche le chemin exact) dans votre `PATH` pour qu'un simple `php` corresponde à la version qu'exécutent vos sites. Le shim `php` simple résout la version par défaut actuelle à l'exécution : `yerd use` prend donc effet immédiatement, sans rien à rediriger.
:::

À côté du shim `php` par défaut, Yerd maintient un shim `php<version>` pour chaque version installée (`php8.4`, `php8.3`, ...) afin que vous puissiez atteindre directement une version précise, ainsi que des shims `phpcover` / `php<version>cover` qui exécutent PHP avec le pilote de couverture pcov activé. Voir [Couverture de code](./code-coverage). Chaque shim exécute le bon PHP avec l'ini de cette version et toutes les [extensions personnalisées](#custom-extensions) que vous avez enregistrées.

### Versions par site {#per-site-versions}

N'importe quel site peut épingler sa propre version. Passez deux arguments à `yerd use`, un nom de site et une version :

```sh
yerd use my-app 8.3
```

Désormais, `my-app.test` tourne sur 8.3 tandis que tous les autres sites suivent la version par défaut globale.

| Réglage du site | Version effective |
|---|---|
| Épinglé (`yerd use <site> 8.3`) | `8.3` |
| Non épinglé | la version par défaut globale |

Retirer un épinglage ramène le site à la version par défaut globale du moment.

Vérifiez ce que chaque site résout avec `yerd sites`, qui liste chaque site avec son type, sa version de PHP, son état HTTPS et sa racine de documents. Voir [Sites](./sites) pour le parcage et la liaison.

::: warning Épinglez une version installée
Épingler un site (ou la version par défaut) sur une version non installée signifie qu'il n'y a aucun binaire FPM à démarrer quand une requête arrive. Installez-la d'abord (`yerd install php 8.3`), puis épinglez-la. `yerd doctor` signale un pool qui ne peut pas démarrer.
:::

### CLI adaptée au site : `yerd exec` et `yerd which` {#site-aware-cli-yerd-exec-and-yerd-which}

La version d'un site détermine la façon dont il est **servi**, mais les shims `php` et `composer` simples utilisent toujours la **version par défaut globale**. Ainsi, dans un site sur 8.3 alors que votre version par défaut est 8.5, `php artisan` et `composer install` s'exécutent sur 8.5 : une version différente de celle des requêtes web du site.

`yerd exec` comble cet écart. Il exécute un outil avec la version du site qui contient votre répertoire courant :

```sh
cd ~/Sites/my-app     # served on 8.3
yerd exec php -v      # PHP 8.3.x
yerd exec php artisan migrate
yerd exec composer install
```

Tout ce qui suit l'outil est transmis tel quel, aucun séparateur `--` n'est donc nécessaire. Cela signifie aussi que les options propres à yerd (`--site`, `--json`) doivent venir **avant** l'outil :

```sh
yerd exec --site my-app php -v      # from anywhere
yerd exec composer show --json      # --json here belongs to Composer
```

`yerd which php` affiche le chemin absolu du binaire que `yerd exec` utiliserait, résolu de la même manière :

```sh
$ cd ~/Sites/my-app && yerd which php
/Users/you/Library/Application Support/io.yerd.Yerd/php/php-8.3/bin/php

$ yerd --json which php
{"path":"…/php-8.3/bin/php","version":"8.3","site":"my-app","source":"site"}
```

`source` vaut `site` quand la version vient d'un site et `default` sinon (avec alors `site` à `null`), pour que les scripts puissent distinguer les deux cas.

Comment la résolution se fait :

| Où vous l'exécutez | Quel PHP |
|---|---|
| Dans un site enregistré | la version enregistrée de ce site |
| En dehors de tout site | la version par défaut globale |
| Avec `--site <name>` | la version enregistrée de ce site, depuis n'importe où |

::: warning La version d'un site lié ne suit pas la version par défaut
Chaque site enregistré se résout en une version concrète : `source` vaut donc `site` même pour un site sur lequel vous n'avez jamais lancé `yerd use <site> <version>`. Il n'existe pas d'état « non épinglé » à signaler.

Les deux types de sites obtiennent cette version différemment, ce qui compte quand vous changez la version par défaut globale :

- Les sites **liés** **figent** la version par défaut au moment de la liaison. Changer la version par défaut ensuite ne les déplace pas.
- Les sites **parqués** suivent la version par défaut actuelle, sauf si vous en avez épinglé un explicitement.

```sh
yerd link my-app      # default is 8.4 → my-app stores 8.4
yerd use 8.5          # global default moves to 8.5
php -v                # 8.5 - the bare shim follows the default
yerd exec php -v      # 8.4 - my-app is still *served* on 8.4
```

`yerd exec` a raison ici : il correspond à la façon dont le site s'exécute réellement. Mais ce n'est délibérément pas la même chose qu'« hérite de la version par défaut ». Pour déplacer aussi un site lié, épinglez-le explicitement avec `yerd use my-app 8.5`. `yerd sites` montre ce que chaque site résout actuellement.
:::

Deux règles d'échec délibérées :

- **Une version enregistrée mais non installée est une erreur**, pas un repli silencieux : s'exécuter sous un PHP par défaut sans rapport, sans aucune indication du pourquoi, est pire que s'arrêter. Installez-la (`yerd install php 8.3`) et réessayez.
- **`--site` ne se replie jamais.** Vous avez nommé un site : un nom inconnu, ou un démon qui ne tourne pas pour le résoudre, est donc une erreur plutôt qu'un basculement discret vers la version par défaut. Sans `--site`, un démon injoignable signifie simplement « pas dans un site », et la version par défaut globale est utilisée, avec un avertissement sur stderr, puisque dans un site cela exécuterait sinon la mauvaise version sans rien dire.

`yerd exec composer` exécute le même phar intégré que le shim `composer`, mais sous le PHP du site (et l'ini CLI de cette version).

::: tip Les shims ne changent pas
`php`, `php<version>` et `composer` se comportent exactement comme avant : `php` désigne toujours la version par défaut globale partout. `yerd exec` est un ajout, pas un changement de ce que font vos commandes existantes.
:::

Comme tout ce qui suit l'outil est transmis, `-h`/`--help` atteignent aussi l'outil : `yerd exec composer --help` affiche l'aide de Composer. Utilisez `yerd help exec` pour l'aide de la commande elle-même. Voir la [référence Exec et Which](../reference/cli/exec) pour l'ensemble des options et des codes de sortie.

### Lister les versions {#listing-versions}

```sh
yerd list php
```

Cette commande affiche chaque version installée, marque la version par défaut et signale celles pour lesquelles une version corrective plus récente est disponible. Par défaut, les indicateurs de mise à jour proviennent du **cache du démon** : aucun appel réseau n'est fait et la commande est instantanée.

| Commande | Ce que vous obtenez |
|---|---|
| `yerd list php` | Versions installées, version par défaut, indicateurs de mise à jour en cache (sans réseau) |
| `yerd list php --check` | Idem, mais interroge la distribution maintenant pour rafraîchir les indicateurs de mise à jour |
| `yerd list php --available` | Versions installables depuis la distribution, en signalant celles déjà installées |

`--available` l'emporte sur `--check`. Ajoutez `--json` (une option globale) pour une sortie lisible par une machine.

### Les mises à jour ne font que vous avertir {#updates-are-notify-only}

Yerd vérifie s'il existe des **versions correctives** plus récentes des versions mineures que vous avez et vous en informe, mais n'installe jamais rien de lui-même. Le démon interroge périodiquement la distribution, compare la dernière version corrective de chaque version mineure installée à son marqueur `.yerd-version` et, s'il en trouve une plus récente, journalise :

```text
a newer PHP patch is available (run `yerd update php`)
```

Il l'enregistre dans le cache que lit `yerd list php`. L'interrogation tolère les échecs : une panne réseau ou de plateforme est journalisée discrètement et votre état en cache n'est pas touché.

Mettez à jour quand vous le décidez :

```sh
yerd update php 8.5     # update just 8.5 to its latest patch
yerd update php         # update every installed version
```

Une mise à jour suit le même flux d'installation atomique : elle passe de `8.5.4` à `8.5.6` et ne saute jamais vers une autre version mineure. Pour changer de version mineure, lancez explicitement `yerd install php 8.6` puis `yerd use 8.6`.

::: tip Rien ne se met à jour dans votre dos
Les mises à jour se limitent strictement à vous avertir. Le seul appel réseau automatique est la vérification légère des mises à jour, qui ne télécharge rien d'autre qu'une liste. Yerd ne télécharge ou ne remplace une version de PHP que lorsque vous lancez `yerd update php`.
:::

### Régler PHP {#tuning-php-settings}

Yerd conserve un petit ensemble de **valeurs ini PHP globales par défaut**,
appliquées au pool FPM de *chaque* version installée. Définissez-les et
effacez-les avec `set` / `unset` :

```sh
yerd set php memory_limit 512M
yerd set php upload_max_filesize 64M
yerd unset php memory_limit          # reset to PHP's built-in default
```

Seul un ensemble de directives autorisées est accepté (par ex. `memory_limit`,
`max_execution_time`, `upload_max_filesize`, `post_max_size`, `display_errors`,
`error_reporting`), et la valeur est validée côté client avant d'être envoyée :
une faute de frappe donne une erreur claire plutôt qu'un pool cassé. Les valeurs
configurées sont réaffichées par `yerd list php` dans un bloc `settings:`. Voir
la [référence CLI de PHP](../reference/cli/php#global-php-ini-settings) pour la
liste complète et la
[Référence de configuration](../reference/configuration#php) pour savoir comment
elles sont stockées et rendues dans la configuration FPM.

#### FFI et php-vips {#ffi-and-php-vips}

Les builds stables (8.2+) incluent l'extension `ffi` : les bibliothèques FFI
comme [php-vips](https://github.com/libvips/php-vips) fonctionnent donc. Le
réglage par défaut de PHP, `ffi.enable=preload`, autorise déjà FFI depuis la CLI
(artisan, workers de file, tests), mais php-vips ne prend pas en charge le
préchargement : les requêtes web échouent donc tant que vous n'activez pas
**Autoriser FFI dans les requêtes web** :

```sh
yerd set php ffi.enable on               # every version whose build has FFI
yerd set php ffi.enable on --only 8.5    # just one version
yerd unset php ffi.enable                # back to PHP's preload default
```

Il est désactivé par défaut. Une fois activé, Yerd écrit
`php_admin_value[ffi.enable] = true` dans les pools FPM des versions 8.2+ qui
incluent FFI, et jamais dans les pools des [anciennes versions](#legacy-php-versions).
L'activer permet au code des sites d'appeler des bibliothèques C natives : laissez-le
donc désactivé sauf si vous en avez besoin. Le même interrupteur se trouve sur la
page **PHP** de l'application de bureau, et les agents peuvent le régler
globalement via l'outil MCP `set_php_setting`.

Les bibliothèques natives ne sont pas incluses. Installez libvips vous-même :
`brew install vips` sur macOS, `libvips42` (ou `libvips42t64`) sur
Debian/Ubuntu, `vips` sur Fedora, ou `libvips` sur Arch. L'application de bureau
affiche une indication quand FFI est activé mais que libvips est introuvable.

### Configuration par version {#per-version-configuration}

Chaque réglage peut aussi être fixé pour une **seule** version installée avec
l'option `--only` : la surcharge l'emporte sur la valeur globale par défaut pour
cette version uniquement, et s'applique à la fois à son pool FPM et à sa CLI :

```sh
yerd set php memory_limit 1G --only 8.3   # only PHP 8.3 gets 1G
yerd unset php memory_limit --only 8.3    # 8.3 inherits the global value again
```

Au-delà des directives autorisées, `yerd php ini` définit des **directives ini
libres** par version, typiquement les réglages d'une extension personnalisée.
Charger et configurer une extension tient en deux commandes :

```sh
yerd php ext add 8.3 /opt/php/pecl/mongodb.so   # load the extension
yerd php ini set 8.3 mongodb.debug stderr       # configure it
```

Pour Xdebug, utilisez plutôt l'interrupteur intégré : `yerd xdebug on 8.3` le
télécharge et le charge avec des valeurs par défaut raisonnables, et
`yerd php ini` ne sert qu'à surcharger celles-ci (voir
[Déboguer avec Xdebug](./xdebug#changing-the-port-and-other-settings)).

Les noms et valeurs des directives sont contrôlés dans leur forme pour ne jamais
corrompre la configuration générée, mais Yerd ne remet pas en cause leur sens :
une directive que PHP ne reconnaît pas est simplement ignorée par PHP. Une
modification par version ne redémarre que le pool de cette version, et la
configuration par version survit à la désinstallation puis à la réinstallation
de la version.

#### Taille du pool {#pool-size}

`yerd php pool` définit combien de workers PHP une version peut exécuter à la
fois : le `pm.max_children` de FPM, appliqué uniquement au pool web de cette
version :

```sh
yerd php pool set 8.4 max_children 32   # raise the ceiling for PHP 8.4
yerd php pool unset 8.4 max_children    # back to the default of 16
```

La valeur par défaut est 16 et la plage va de 1 à 1024. Yerd exécute les pools à
la demande : les workers démarrent à mesure que les requêtes arrivent au lieu
d'être maintenus ouverts, et un plafond plus élevé ne coûte donc rien tant que
le pool est inactif. Augmentez-le quand les requêtes commencent à attendre
derrière des tâches longues : workers de file, tests en parallèle, ou de
nombreux onglets ouverts sur le même site. Notez que les noms `pm.*` sont des
réglages de pool et non des directives ini : `yerd php ini` les refuse donc et
renvoie ici.

Dans l'application de bureau, tout cela se trouve dans l'inspecteur d'une
version, sur la page PHP : choisissez une version dans la liste pour accéder à
sa grille **Réglages** (les champs vides héritent des valeurs partagées, et
**Workers FPM** correspond à la taille du pool), à ses
**Extensions supplémentaires** et à ses **Autres directives ini**. Une version
qui a encore des extensions enregistrées après avoir été désinstallée reste dans
la liste, pour que ces enregistrements puissent être supprimés. Voir la
[référence CLI de PHP](../reference/cli/php#custom-ini-directives) pour les
règles et la liste des directives interdites que Yerd gère ailleurs.

### Récapitulatif des commandes {#command-summary}

| Commande | Rôle |
|---|---|
| `yerd install php <version>` | Télécharger et installer la dernière version corrective d'une version mineure. |
| `yerd use <version>` | Définir la version par défaut globale (et le shim `php`). |
| `yerd use <site> <version>` | Épingler un site sur une version. |
| `yerd exec [--site <name>] <php\|composer> [args…]` | Exécuter un outil avec la version propre au site au lieu de la version par défaut globale. |
| `yerd which [--site <name>] php` | Afficher le binaire PHP que `yerd exec` utiliserait. |
| `yerd list php [--check]` | Lister les versions installées ; `--check` rafraîchit les indicateurs de mise à jour. |
| `yerd list php --available` | Lister les versions installables depuis la distribution. |
| `yerd update php [<version>]` | Mettre à jour une version (ou toutes) vers la dernière version corrective. |
| `yerd uninstall php <version>` | Supprimer les fichiers d'une version (bloqué si un site l'utilise). |
| `yerd restart php [<version>]` | Redémarrer un pool FPM en cours d'exécution (ou tous). |
| `yerd set php <setting> <value> [--only <version>]` | Définir une valeur ini PHP globale par défaut, ou une surcharge par version avec `--only`. |
| `yerd unset php <setting> [--only <version>]` | Rétablir un réglage global à la valeur intégrée de PHP. Avec `--only`, supprimer la surcharge d'une version pour que la valeur globale s'applique de nouveau. |
| `yerd php ini set <version> <name> <value>` | Définir une directive ini libre (par ex. `apc.shm_size`) pour une version. |
| `yerd php ini unset <version> <name>` | Supprimer une directive ini libre. |
| `yerd php ini list` | Afficher les surcharges, directives et tailles de pool par version. |
| `yerd php pool set <version> max_children <n>` | Définir combien de workers PHP cette version peut exécuter à la fois (1-1024, 16 par défaut). |
| `yerd php pool unset <version> max_children` | Rétablir le plafond de workers à sa valeur par défaut. |
| `yerd php pool list` | Afficher les surcharges, directives et tailles de pool par version. |
| `yerd php ext add <version> <path> [--zend] [--name <name>]` | Enregistrer une extension personnalisée (testée au chargement) pour une version. |
| `yerd php ext remove <version> <name>` | Supprimer une extension enregistrée. |
| `yerd php ext list` | Lister les extensions personnalisées enregistrées, groupées par version. |
| `yerd xdebug on [<version>] [--mode …] [--trigger\|--always]` | Activer l'[Xdebug intégré](./xdebug) pour une version (PHP par défaut si omise). |
| `yerd xdebug off [<version>]` | Le désactiver. |
| `yerd xdebug status` | Afficher l'état de Xdebug pour chaque version installée. |

Ajoutez `--json` à n'importe quelle commande pour une sortie lisible par une machine.

## Voir aussi {#related}

- [Sites](./sites) - parcage, liaison, et comment une requête atteint un pool FPM.
- [HTTPS et certificats](./https) - HTTPS de confiance pour chaque site.
- [Diagnostic](./diagnostics) - `yerd status` et `yerd doctor` quand un pool ne démarre pas.
- [Référence CLI](../reference/cli/) - chaque commande et option.
- [Référence de configuration](../reference/configuration) - où la version par défaut et les épinglages par site sont stockés sur le disque.
- [Crate yerd-php](/developer/crates/yerd-php) - le superviseur, la résolution des versions et les détails internes du téléchargement.
