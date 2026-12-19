# Insights {#insights}

**Insights** montre les performances des requêtes d'un site et où son travail en base de données
déraille. Ajoutez un site, et Yerd chronomètre chaque requête PHP qu'il sert,
les regroupe par route et signale les problèmes de requêtes SQL comme les N+1, les requêtes en double,
les requêtes lentes et les lectures surdimensionnées. À côté des chiffres, vous disposez du **Flux en direct** :
la sortie de `dump()` / `dd()`, les requêtes SQL, jobs, vues, logs, événements de cache et appels
HTTP sortants, diffusés pendant que votre app s'exécute.

Tout se trouve sur la page **Insights** de la
navigation latérale de l'[application de bureau](./desktop-app). **Votre application ne nécessite aucune
modification** : pas de `composer require`, pas de service provider, pas de `auto_prepend_file`.

::: info L'enregistrement se fait par site
Insights n'enregistre rien tant que vous ne lancez pas l'enregistrement d'un site, et lancer un site
laisse tous les autres intacts. Les sites qui ne sont pas enregistrés ne coûtent presque
rien : aucun temps n'est conservé pour eux et l'extension PHP ne fait aucun travail pour leurs
requêtes.
:::

::: tip Fonctionne au mieux avec Laravel
Les temps, les routes et les codes de statut fonctionnent pour tout site PHP que Yerd sert via
PHP-FPM. Les requêtes SQL et les dumps sont indépendants du framework (les requêtes SQL sont observées au
niveau de `PDO`). Les modèles de route comme `/orders/{order}`, ainsi que les catégories jobs, vues, logs
et cache, viennent de Laravel ; les autres apps sont regroupées par leur chemin d'URL
normalisé, ou par script pour les sites qui exécutent directement des fichiers `.php`.
:::

## Lancer l'enregistrement {#start-recording}

1. Ouvrez **Insights**. Tant qu'aucun site n'est enregistré, la page indique **Aucun site
   n'est enregistré** ; cliquez sur **Ajouter un site** (ou sur l'onglet **+ Ajouter un site** dans
   la barre sous l'en-tête de la page).
2. Choisissez un site dans la liste avec recherche (favoris en premier). Yerd lance son enregistrement
   immédiatement et lui attribue un onglet.
3. Chargez n'importe quelle page du site. Les fichiers statiques (CSS, JS, images) sont ignorés et
   comptés à part ; la première requête PHP apparaît en quelques secondes.

<ThemedImage light="/images/insights-empty-light.webp" dark="/images/insights-empty-dark.webp" alt="La page Insights sans aucun site enregistré : la barre des sites n'affiche que + Ajouter un site, et la page présente Insights avec un bouton Ajouter un site" />

### Onglets de site {#site-tabs}

Chaque site que vous enregistrez, ou que vous avez mis en pause, obtient un onglet dans la barre sous
l'en-tête de la page, favoris en premier. Cliquez sur un onglet pour changer de site ; la barre défile quand
il y en a beaucoup. Un point vert signifie que le site est en cours d'enregistrement, un point gris qu'il
est en pause.

- **+** ouvre le sélecteur de site pour en ajouter un autre. Les sites qui ont déjà un onglet
  sont grisés.
- **×** sur un onglet arrête l'enregistrement de ce site et ferme l'onglet. Ses données restent
  sur le disque jusqu'à leur expiration (voir [Stockage](#storage)).

Si vous ouvrez un site qui n'a pas d'onglet (par exemple depuis le menu **⋯ ▸ Insights**
d'un site), vous voyez ce qui a été enregistré pour lui ces dernières 24 heures ou, s'il n'y a
rien, un bouton **Lancer l'enregistrement**. Si ses données sont plus anciennes que la période
sélectionnée, la page propose aussi **Afficher les dernières 24 heures**. Un site en pause sans encore rien d'enregistré
propose **Reprendre l'enregistrement**.

### Commandes de la page {#page-controls}

La droite de l'en-tête de la page contient :

- **5m / 1h / 24h** choisit la période affichée par tous les onglets.
- **Suspendre l'enregistrement** arrête l'enregistrement du site ouvert mais conserve son onglet et tout ce qui a été
  enregistré, pour que vous puissiez continuer à le consulter sans que de nouvelles requêtes arrivent. Appuyez de
  nouveau pour reprendre. Utilisez plutôt **×** sur l'onglet quand vous en avez fini avec un site.
- Le bouton **corbeille** efface tout ce qui a été enregistré pour le site (requêtes, points du
  graphique et problèmes ignorés). L'enregistrement reste actif, en pause ou désactivé, comme avant.
- Le bouton **curseurs** ouvre les [Réglages d'Insights](#thresholds-and-capture-settings).

La liste des sites enregistrés est sauvegardée dans la configuration de Yerd, elle survit donc aux redémarrages.
La liste des sites en pause est mémorisée par l'application de bureau sur cette machine.

La page a quatre onglets : **Vue d'ensemble**, **Requêtes**, **Problèmes** et **Flux en direct**.

## Vue d'ensemble {#overview}

La Vue d'ensemble résume la période sélectionnée :

- **Tuiles d'indicateurs :** **P50 · à chaud** et **P95 · à chaud** (temps de réponse médian et au
  95e centile des requêtes à chaud), **Requêtes** (avec un débit par minute et le
  nombre de fichiers statiques ignorés), **En échec** (la part des requêtes qui ont renvoyé une
  5xx ou n'ont jamais atteint PHP, avec le nombre de 5xx et de 4xx) et **Requêtes SQL / requête** (la moyenne, plus le
  nombre maximal de requêtes SQL exécutées par une seule requête et sur quelle route). En 5m et 1h, la tuile P50
  se compare à la fenêtre précédente de même durée, et la tuile P95 signale
  un pic quand un point de la période a été beaucoup plus lent que les autres.
- **Ligne d'état :** combien de [requêtes à froid](#cold-starts) ont été mises de côté, et
  si quelque chose a été perdu (« Toutes les requêtes enregistrées, 0 échantillon perdu », ou
  combien de requêtes et de trames de l'extension ont été perdues).
- **Latence dans le temps :** la ligne p50, la bande p95 et les points d'erreur sur
  la période. Les minutes sans requête à chaud sont reliées par une ligne pointillée et une bande
  atténuée, et un point ambre marque le pic p95 (survolez-le pour l'heure et la valeur).
- **Répartition du temps :** une requête à chaud moyenne découpée en **PHP /
  application**, **Base de données**, **HTTP sortant** et **Attente d'un worker**.
- **Problèmes détectés :** les principaux problèmes de la période (voir [Problèmes](#issues)).
- **Routes / Requêtes / Requêtes SQL :** les routes avec leur méthode, les types de problèmes,
  le nombre de requêtes, la latence (p50, avec le p95 en dessous), les requêtes SQL par requête et la part
  du temps total ; les 10 requêtes les plus lentes de la période ; et les formes de requêtes SQL les plus
  coûteuses avec leur nombre d'exécutions, leur temps total et leur temps moyen. Cliquez sur un
  en-tête de colonne pour trier selon celle-ci, et de nouveau pour inverser l'ordre. Les routes sont d'abord triées par
  route, de A à Z ; triez par **Part du temps** pour placer les plus lourdes en premier. Les routes et
  les requêtes SQL sont limitées aux 50 premières par temps total, et la légende le précise quand un site en a
  davantage.

<ThemedImage light="/images/insights-overview-light.webp" dark="/images/insights-overview-dark.webp" alt="La Vue d'ensemble d'Insights pour acme.test sur la dernière heure, avec des onglets de site pour acme, crm, acme-api, invoicing en pause et portal : tuiles P50, P95, requêtes, en échec et requêtes SQL par requête, la ligne d'état des requêtes à froid, le graphique de latence avec quelques minutes vides reliées et un point ambre de pic p95, la répartition du temps et la liste des problèmes détectés" />

Le temps est celui du proxy : ce que le navigateur a réellement attendu. Le travail que votre app effectue
après l'envoi de la réponse (par exemple le middleware terminate de Laravel) n'est
pas compté.

## Requêtes {#requests}

L'onglet **Requêtes** liste les requêtes enregistrées avec leur méthode, leur chemin, leur statut,
leur durée et leurs nombres de requêtes SQL et de dumps. Filtrez par chemin, statut ou route, et basculez entre
**Lentes d'abord** et **Récentes**.

Choisissez une requête pour voir où son temps est passé :

- **En-tête et répartition :** la route, le statut et la durée, et une barre qui découpe la
  requête en temps d'application, de base de données, HTTP et d'attente en file.
- **Problèmes :** chaque problème déclenché par la requête, avec des boutons-icônes pour **ouvrir le
  code dans votre éditeur**, **copier un prompt IA** qui demande à un agent de code
  d'analyser et de corriger le problème, et l'**ignorer**. Deux problèmes ou plus partagent une seule
  boîte d'avertissement, d'abord repliée sur un compteur (« 3 problèmes détectés ») ; cliquez dessus
  pour la déplier. Un problème ignoré se réduit à une note d'une ligne avec **Restaurer**.
- **Chronologie des événements :** les requêtes SQL, dumps, événements de cache, logs, HTTP, jobs et
  vues de la requête, chacun avec une courte étiquette de type (survolez-la pour le nom), un bouton de copie
  et une piste montrant où il a commencé et fini dans la requête. Des puces filtrent
  la chronologie par type, et les requêtes SQL répétées d'un N+1 sont regroupées sur une
  ligne que vous pouvez déplier pour voir chaque binding.
- **Phases Laravel :** pour les apps Laravel, la chronologie est regroupée en **Boot**,
  **Middleware**, **Contrôleur** et **Terminate**, dans cet ordre, chacune avec son
  début, sa durée et son nombre d'événements. Cliquez sur une phase pour la replier ou la déplier.
  Les phases nécessitent l'[extension PHP à jour](#the-php-extension) ; les autres apps ont une
  chronologie à plat.

Dans une fenêtre étroite, la liste devient un tableau et la requête s'ouvre dans un panneau latéral.

<ThemedImage light="/images/insights-requests-light.webp" dark="/images/insights-requests-dark.webp" alt="L'onglet Requêtes avec GET /orders/1042 sélectionnée : sa barre de répartition du temps, une boîte repliée indiquant 3 problèmes détectés, et la chronologie des événements regroupée en phases Boot, Middleware et Contrôleur avec les 48 requêtes SQL répétées sur une ligne" />

## Problèmes {#issues}

Insights confronte les requêtes SQL de chaque requête à cinq règles :

| Problème | Signalé quand |
|---|---|
| **N+1** | La même forme de requête SQL est exécutée depuis la même ligne de code au moins 5 fois dans une requête, avec des valeurs différentes (liées ou en ligne). |
| **Doublon** | Exactement le même SQL avec les mêmes bindings est exécuté au moins deux fois dans une requête. |
| **Requête SQL lente** | Une seule requête SQL prend plus de 100 ms. |
| **Lecture volumineuse** | Une lecture sans `LIMIT` renvoie au moins 1 000 lignes. |
| **Trop de requêtes SQL** | Une requête exécute plus de 50 requêtes SQL. |

Ces nombres sont les valeurs par défaut ; modifiez-les dans
[les réglages](#thresholds-and-capture-settings). L'onglet **Problèmes** liste chaque
problème de la période avec sa fréquence, le nombre de requêtes concernées et
le temps qu'il a coûté, et des puces restreignent la liste à un type. Chaque problème peut copier un
prompt IA pour un agent de code, et **Copier le prompt IA** au-dessus de la liste copie un seul
prompt couvrant tous les problèmes affichés. **Ignorez** un problème que vous
ne comptez pas corriger ; il passe sous la puce **Ignorés** et cesse d'être compté
dans le badge à côté d'**Insights** dans la barre latérale, qui affiche les problèmes
ouverts de tous vos sites enregistrés.

<ThemedImage light="/images/insights-issues-light.webp" dark="/images/insights-issues-dark.webp" alt="L'onglet Problèmes listant cinq problèmes ouverts pour acme.test : deux N+1, une requête SQL en double, une requête SQL lente et une lecture volumineuse, chacun avec sa route et son coût en temps, plus des puces de type et une puce Ignorés" />

## Flux en direct {#live-feed}

L'onglet **Flux en direct** est le flux brut d'événements du site sélectionné, regroupés par
requête : dumps, requêtes SQL, jobs, vues, résumés de requête, écritures de logs, événements de cache
et appels HTTP sortants. Le détail d'une requête comporte des puces de catégorie avec leurs nombres par requête,
un filtre d'événements et un badge d'appelant sur chaque événement : survolez-le pour voir le
chemin relatif au projet, cliquez dessus pour ouvrir le fichier dans votre éditeur.

Par défaut, le flux conserve les **25 requêtes les plus récentes**. Activez **Conserver
l'historique** pour garder plutôt toutes les requêtes, dans la limite d'un tampon de 2 000 événements. Le
bouton corbeille au-dessus de la liste la vide.

**Détacher** ouvre le flux dans sa propre fenêtre **Flux en direct**, pour que vous puissiez la garder
à côté de votre éditeur et de votre navigateur. Elle suit le site sélectionné dans Insights, l'affiche
dans sa barre de titre et dispose d'un bouton **épingler au premier plan**. L'élément **Dumps** de la barre système
et `⇧⌘D` (`Ctrl+Shift+D`) ouvrent la même fenêtre.

<ThemedImage light="/images/insights-live-feed-light.webp" dark="/images/insights-live-feed-dark.webp" alt="La fenêtre détachée Flux en direct pour acme avec le serveur de dumps actif sur le port 2304 : les requêtes récentes à gauche et GET /orders/1042 sélectionnée, montrant son succès de cache, ses requêtes SQL, un dump de modèle Order, un job mis en file et une vue Blade" />

Le Flux en direct n'affiche que les sites en cours d'enregistrement, puisque ce sont les seules
requêtes que l'extension rapporte.

| Catégorie | Ce qu'elle capture |
|---|---|
| **Dumps** | Les appels `dump()`, `dd()`, `ddd()` (HTML rendu plus une version texte brut de repli) |
| **Requêtes SQL** | Les requêtes de base de données Eloquent / PDO, avec le SQL, les bindings et les temps |
| **Jobs** | Les jobs de file dispatchés et leur issue (processing / processed / failed) |
| **Vues** | Les vues Blade rendues et les clés de données qui leur sont liées |
| **Requêtes** | Un résumé de chaque requête HTTP entrante (méthode, URI, statut, durée) |
| **Logs** | Les écritures de logs, avec niveau et contexte |
| **Cache** | Les succès, échecs, écritures et suppressions du cache |
| **HTTP** | Les appels HTTP client sortants (curl / Guzzle / PSR-18) |

Le tableau de contexte d'une entrée de log est affiché en JSON indenté sous son message, et
les entrées sans contexte n'affichent que le niveau et le message. Toutes les valeurs de contexte sont
affichées, y compris celles qui ne sont pas des chaînes : les nombres, booléens et `null` apparaissent sous forme de
texte (`"1"`, `"true"`, `"null"`), et les tableaux et objets avec leur rendu
façon dump.

## Démarrages à froid {#cold-starts}

PHP-FPM lance des workers à la demande et les arrête quand ils sont inactifs, si bien que la première requête
après une période calme paie le coût d'un nouveau worker. Insights repère ces **démarrages
à froid** (la première requête servie par un nouveau worker), les exclut des chiffres
de latence pour qu'ils ne faussent pas p50 et p95, et les compte dans la ligne d'état.
Ils apparaissent toujours dans la liste des requêtes, marqués **démarrage à froid, hors statistiques**.

La détection des démarrages à froid nécessite l'[extension PHP à jour](#the-php-extension).

## Seuils et réglages de capture {#thresholds-and-capture-settings}

Le bouton **curseurs** de la barre d'outils ouvre les **Réglages d'Insights** :

- **Seuils de détection :** **Requêtes SQL N+1** (au moins 5 fois), **Requêtes SQL en double**
  (au moins 2 fois ; une requête SQL seule n'est jamais un doublon), **Requête SQL lente** (plus lente
  que 100 ms), **Lecture volumineuse** (au moins 1 000 lignes) et **Trop de requêtes SQL**
  (plus de 50). Chaque valeur doit être d'au moins 1. Les changements s'appliquent aux requêtes
  enregistrées à partir de ce moment.
- **Capture depuis l'extension PHP :** l'interrupteur global des données de l'extension pour
  tous les sites enregistrés. Désactivé, seuls les temps sont gardés : les requêtes sont toujours chronométrées et
  regroupées, mais aucune requête SQL, aucun dump ni autre événement n'est collecté, et le Flux en direct
  reste vide.
- **Serveur de dumps :** l'adresse loopback à laquelle l'extension rapporte
  (`127.0.0.1:2304` par défaut) et s'il est en marche. **Changer de port** ouvre
  **Réglages ▸ Ports de l'application**.
- **Signaux capturés :** un interrupteur par catégorie du Flux en direct. **HTTP sortant** est
  désactivé par défaut car il ajoute un léger surcoût ; les autres sont activés. Les changements
  prennent effet à la requête suivante, sans redémarrer PHP.
- **Extension PHP :** chaque version de PHP installée avec **INSTALLÉE**, **NON
  INSTALLÉE**, ou **TROP ANCIENNE : TEMPS SEULEMENT** pour les versions legacy.

<ThemedImage light="/images/insights-settings-light.webp" dark="/images/insights-settings-dark.webp" alt="La boîte de dialogue Réglages d'Insights : les cinq seuils de détection, l'interrupteur Capture depuis l'extension PHP, le serveur de dumps sur 127.0.0.1:2304 avec Changer de port, les interrupteurs des signaux capturés avec HTTP sortant désactivé, et l'état de l'extension pour PHP 7.4, 8.3, 8.4 et 8.5" />

## L'extension PHP {#the-php-extension}

Les temps viennent du proxy de Yerd et fonctionnent avec toutes les versions de PHP. Tout le reste
(requêtes SQL, dumps, démarrages à froid, noms de routes Laravel) vient d'une extension PHP
native, `yerd-dump`, qui observe votre app au niveau du moteur.

Yerd la télécharge automatiquement tant que la capture est activée (par défaut) : au démarrage, il récupère la build correspondante pour
**chaque version de PHP installée** depuis les releases de
[`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext),
la vérifie par SHA-256 et la stocke à côté de vos installations PHP dans
`{data}/php-ext/php-<version>/yerd-dump.so`. Quand une build plus récente remplace celle
présente sur le disque, Yerd redémarre uniquement le pool PHP-FPM en cours de cette version pour qu'il la charge. La
même vérification a lieu chaque fois que vous lancez l'enregistrement d'un site, si bien qu'une build plus récente est
prise en compte sans redémarrer Yerd.

::: info Temps seulement sans l'extension à jour
Insights a besoin d'une release de l'extension qui parle le protocole actuel de Yerd. Une
build plus ancienne est chargée mais reste inerte, pour ne jamais capturer tous les sites à la fois.
Tant que la mise à jour n'est pas en place, les sites enregistrés n'affichent que les temps, avec l'indication
**« Temps seulement : installez ou mettez à jour l'extension PHP Yerd pour voir les requêtes SQL, les dumps
et les démarrages à froid. »**
:::

::: info Nécessite une build publiée correspondante
L'extension dépend de l'ABI : il y a une build par version mineure de PHP, par OS et par
architecture. Si aucune build n'a encore été publiée pour votre version exacte de PHP et votre plateforme,
Yerd ignore discrètement cette version, et ses sites n'ont que les temps
jusqu'à la sortie d'une build correspondante. La boîte de dialogue des réglages indique, pour chaque version de PHP
installée, si l'extension est présente.

Le téléchargement se fait **au mieux** : un échec réseau ou de vérification est journalisé et
laisse vos sites fonctionner normalement, simplement sans les données de l'extension.
:::

::: warning PHP legacy : temps seulement
Les [versions de PHP legacy](./php-versions#legacy-php-versions) (7.4 / 8.0 / 8.1) n'ont
pas de build `yerd-dump`. Leurs sites ont toujours les temps de requête, les routes par chemin et les
codes de statut, mais ni requêtes SQL, ni dumps, ni détection des démarrages à froid. La boîte de dialogue des réglages
les marque **TROP ANCIENNE : TEMPS SEULEMENT**.
:::

## Stockage {#storage}

Insights conserve une fenêtre glissante de **24 heures** par site :

- Les dernières minutes restent en mémoire ; les données plus anciennes sont écrites sur le disque par lots
  (toutes les 5 minutes, ou plus tôt sur un site très actif), si bien que l'enregistrement n'attend jamais le
  disque.
- Les données sont conservées dans le répertoire d'état de Yerd, dans un dossier `insights/`, avec un dossier
  par site, et **survivent aux redémarrages du démon et de la machine**.
- Les données de plus de 24 heures sont supprimées automatiquement, et l'ensemble des sites est
  plafonné à **2 Gio**. Si un site très actif dépasse le plafond, les heures les plus anciennes
  de tous les sites partent en premier.
- Arrêter l'enregistrement d'un site écrit ce qu'il contient ; les données restent consultables
  jusqu'à leur expiration. Utilisez le bouton corbeille pour les supprimer tout de suite.

Un plantage du démon peut faire perdre le dernier lot non écrit (jusqu'à environ 5 minutes).

## Fonctionnement {#how-it-works}

**Le proxy est l'horloge, l'extension est le narrateur.** Pour un site enregistré,
le proxy intégré de Yerd chronomètre chaque requête qu'il transmet à PHP-FPM, de son arrivée au
dernier octet de la réponse, et lui attribue un identifiant de trace unique. Il passe
cet identifiant à PHP avec la requête, et l'extension `yerd-dump` marque avec lui tout ce qu'elle
observe pendant la requête, puis envoie un court résumé à la fin
(y compris le worker qui l'a servie et la route Laravel correspondante). Le
[démon](./daemon) de Yerd associe les deux par identifiant, déduit la route, la répartition du temps
et les éventuels problèmes, et ajoute la requête aux résumés par minute des graphiques.

Pour les sites qui ne sont pas enregistrés, le proxy n'envoie pas d'identifiant de trace et l'extension
ne fait rien pour la requête : aucune lecture de fichier, aucun socket, aucun événement.

Les requêtes vers les routes propres à Laravel Boost (tout ce qui se trouve sous `/_boost/`) ne sont jamais
enregistrées, afin que ses remontées de logs du navigateur n'encombrent pas vos requêtes.

L'extension envoie ses événements à un petit serveur TCP que le démon fait tourner **uniquement sur
loopback** (`127.0.0.1`, port **2304** par défaut). Tout reste sur votre
machine : rien n'est envoyé ailleurs, et si le port est déjà utilisé, le
démon le journalise et réessaie plutôt que d'échouer. L'enregistrement n'a jamais le droit de
faire tomber vos sites ni de les ralentir de façon notable.

::: info Pas de commandes CLI
Insights se pilote depuis l'application de bureau ; il n'existe pas de sous-commandes CLI `yerd` pour
lui. Ses réglages sont stockés dans votre [fichier de configuration](../reference/configuration) :
les sites enregistrés et les seuils sous `[insights]`, et l'interrupteur de capture, le
port et les signaux capturés sous `[dumps]`. L'application garde les deux synchronisés.
:::

## Voir aussi {#see-also}

- [Versions de PHP](./php-versions) : les pools FPM dans lesquels l'extension est chargée.
- [L'application de bureau](./desktop-app) : où se trouvent la page Insights et la fenêtre Flux en direct.
- [Référence de configuration](../reference/configuration) : les tables `[insights]` et `[dumps]` sur le disque.
