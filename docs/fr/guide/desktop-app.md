---
description: Une visite de l'application de bureau Yerd, écran par écran - la manière recommandée d'installer et d'utiliser Yerd, un environnement PHP local rapide, sans root et open source pour macOS et Linux.
---

# Fonctionnalités {#features}

Yerd est un environnement PHP local rapide, sans root et open source pour macOS et Linux. Il sert vos projets sur des domaines `.test` en HTTP et HTTPS, exécute une version de PHP différente pour chaque site et gère le tout depuis un petit démon. Pas de Docker, pas de `sudo` au quotidien, pas d'abonnement.

L'**application de bureau** est la manière recommandée de tout piloter : une petite fenêtre centrée sur la barre d'état qui donne accès à tout ce que fait la CLI. Construite avec Tauri v2, Vue 3, TypeScript et Tailwind, c'est un client léger du [démon](./daemon), tout comme la CLI `yerd` - chaque bouton correspond à une requête IPC vers `yerdd`, si bien que l'interface graphique et la CLI ne peuvent pas se désynchroniser. Cette page présente tout ce qu'elle sait faire, écran par écran ; chaque section renvoie vers le guide complet de la fonctionnalité.

Si vous vivez dans le terminal, la [CLI](../reference/cli/) est une alternative à part entière. Pas encore installé ? Consultez [Premiers pas](./getting-started).

## La fenêtre en un coup d'œil {#the-window-at-a-glance}

Les boutons de la fenêtre se trouvent en haut à gauche de la barre latérale, au-dessus du logo Yerd, de la version du démon et d'une ligne d'état qui indique si le démon tourne. La fenêtre s'ouvre en 1312×860, ou se réduit pour tenir dans l'écran (avec une petite marge) lorsque l'affichage est plus petit. La barre latérale s'ouvre sur **Aperçu** et présente les pages en une seule liste :

- **Aperçu** - un tableau de bord en direct de ce qui tourne
- **Sites** · **Proxys** · **PHP** · **Node** · **Outils** · **Services** · **E-mails** · **Insights**
- **Réseau local** - servir vos sites aux téléphones et aux autres ordinateurs de votre réseau ([référence](../reference/cli/lan))
- **Partage** - publier un site sur une URL publique ([guide](./sharing))
- Épinglés en bas : **Diagnostic** · **Réglages**

Certaines lignes portent un badge : Sites affiche le nombre de sites, PHP et Node leurs mises à jour disponibles, E-mails le nombre de messages non lus (cliquez dessus pour ouvrir la visionneuse d'e-mails), Partage le nombre de sites partagés, Réseau local un marqueur « activé » tant que le mode réseau local est actif, Insights ses problèmes ouverts sur les sites que vous enregistrez, Diagnostic un point orange lorsqu'un privilège système doit être élevé, et Réglages un badge lorsqu'une mise à jour de Yerd est disponible.

Chaque page s'ouvre sur une barre d'outils : le titre de la page, un champ de recherche qui ouvre la [palette de commandes](#keyboard-shortcuts), un lien **Docs** et les actions propres à la page. Faites glisser la fenêtre par la barre d'outils ou par le haut de la barre latérale ; double-cliquez sur l'une ou l'autre pour l'agrandir.

### Aperçu {#overview}

<ThemedImage light="/images/overview-light.webp" dark="/images/overview-dark.webp" alt="Tableau de bord Aperçu" />

Le tableau de bord d'accueil. En haut, des actions rapides : **Nouveau site** et **Lier un dossier** ouvrent la page Sites avec la boîte de dialogue correspondante prête, **Ajouter un service** fait de même sur la page Services, et à droite **Rechercher des mises à jour** et un lien **GitHub** (sous forme d'icônes seulement dans une fenêtre plus étroite). Quand une vérification trouve une nouvelle version, sa notification propose un bouton **Voir la mise à jour** qui ouvre **Réglages › À propos**, où vous l'appliquez. Les actions sont désactivées tant que le démon est arrêté, sauf GitHub.

En dessous, un bandeau d'état indique si Yerd est **En service**, combien de sites `.test` il sert, la version du démon, sa durée de fonctionnement, son pid et les services en cours, ainsi que des lignes de santé pour l'autorité de certification locale, le résolveur `.test`, le port DNS et les ports web (une ligne en erreur renvoie vers Diagnostic, ou vers Réglages lorsque les ports web ou DNS ne peuvent pas être ouverts), avec des boutons **Redémarrer** et **Arrêter** qui demandent confirmation avant d'agir. Une courte liste de configuration (approuver l'autorité de certification, installer PHP, parquer un dossier) suit tant que PHP n'est pas installé et qu'aucun dossier n'est parqué ni aucun site lié. Si le démon répond mais que son état ne peut pas être lu (par exemple après avoir mis à jour seulement l'application ou seulement le démon), le bandeau affiche l'erreur avec **Réessayer** et **Redémarrer le démon**.

Ensuite, sur deux colonnes (elles s'empilent dans une fenêtre plus étroite), votre carte des sites à gauche et **Environnements et services** et **Contributeurs** à droite. La carte des sites a deux onglets. **Épinglés** liste vos sites favoris, regroupés sous leurs [groupes de sites](./sites#site-groups) avec le nombre de sites étoilés de chaque groupe, et les favoris sans groupe en dessous. **Ajoutés récemment** liste les derniers sites que vous avez liés, créés ou parqués, du plus récent au plus ancien ; les sites déjà présents avant votre mise à jour de Yerd n'y apparaissent pas. Chaque ligne affiche le domaine du site (cliquez dessus pour ouvrir le site dans votre navigateur) et son chemin (avec un bouton de copie), les badges **Partagé** et **WordPress** le cas échéant (cliquez sur **WordPress** pour ouvrir WP Admin, connecté automatiquement si l'auto-login est activé), s'il est sécurisé, et sa version de PHP (cliquez dessus pour passer le site à une autre version installée), ainsi qu'une étoile pour l'ajouter ou le retirer des favoris et un crayon qui l'ouvre sur la page Sites. **Tous les sites** mène à la page Sites. **Environnements et services** liste chaque version de PHP installée avec sa version de correctif, si c'est la version par défaut, le nombre de sites qui l'utilisent, une indication quand une mise à jour est disponible et un bouton **Redémarrer** ; Node, Bun, Go et Rust lorsque Yerd les gère ou qu'ils sont dans votre PATH ; vos services avec leur version et leur port (survolez le **?** après une instance Reverb par site pour voir le domaine de son site) et **Démarrer** ou **Redémarrer** ; et la capture des e-mails tant qu'elle est activée. La flèche de chaque ligne ouvre sa page. Contributeurs présente les personnes qui contribuent à Yerd, par nombre de commits, et se replie avec sa flèche ; Yerd retient si vous l'avez laissé, ainsi que **Nouveautés**, déplié ou replié.

En bas, **Nouveautés** affiche un résumé d'une ligne de la version que vous utilisez. Dépliez-le pour voir les nouvelles fonctionnalités et les correctifs de cette version à gauche (les longues listes sont tronquées, et **Notes de version complètes** ouvre le reste sur GitHub) et les versions récentes à droite ; cliquez sur une version pour la lire, ou cliquez à nouveau sur celle sélectionnée pour masquer ses détails.

<ThemedImage light="/images/overview-whats-new-light.webp" dark="/images/overview-whats-new-dark.webp" alt="L'Aperçu défilé vers le bas avec Nouveautés déplié : nouvelles fonctionnalités et correctifs à gauche, versions récentes à droite" />

Les notes de version et les contributeurs passent par le démon (et nécessitent une connexion réseau la première fois) ; lorsque le démon est arrêté, ils affichent ce qui avait déjà été chargé. Quand le démon est arrêté, un encart **Démarrer Yerd** remplace le bandeau d'état, la carte des sites et Environnements et services. Tant que le démon tourne, cette page l'interroge toutes les 5 secondes, si bien qu'un changement fait depuis la CLI ou une autre fenêtre apparaît sans actualisation manuelle. Les lignes Node, Bun, Go et Rust font exception : elles se rechargent à l'ouverture de la page, quand le démon se reconnecte ou quand vous actualisez.

<ThemedImage light="/images/overview-daemon-down-light.webp" dark="/images/overview-daemon-down-dark.webp" alt="L'Aperçu lorsque le démon est arrêté : l'encart Démarrer Yerd" />

<ThemedImage light="/images/overview-restart-light.webp" dark="/images/overview-restart-dark.webp" alt="La confirmation Redémarrer le démon ? sur l'Aperçu" />

### Réglages {#settings}

<ThemedImage light="/images/settings-light.webp" dark="/images/settings-dark.webp" alt="Page Réglages" />

Les réglages de l'application et du démon, regroupés dans une seule colonne défilante. Dans une fenêtre large, les informations À propos occupent une colonne à droite ; dans une fenêtre plus étroite, elles deviennent une carte en haut. La page reste utilisable lorsque le démon est arrêté : les groupes Ports de l'application et Réseau sont masqués jusqu'à son retour. Le démarrage, l'arrêt et le redémarrage du démon se font depuis la page Aperçu et le menu de la barre d'état.

Des avertissements apparaissent en haut de la colonne : sur macOS, un rappel d'autoriser le démon ou l'application dans Réglages Système › Ouverture (avec un bouton **Ouvrir les réglages Ouverture**) et, lorsque le démon tourne, un bandeau rouge s'il n'a pas pu ouvrir ses ports web ou DNS.

- **Démarrage.** Cinq interrupteurs : lancer le démon Yerd à la connexion, ouvrir l'application Yerd à la connexion, démarrer réduit (masqué dans la barre d'état ; disponible uniquement lorsque l'application s'ouvre à la connexion), **Démarrer le démon au lancement de l'app Yerd** (activé par défaut) et **Arrêter le démon en quittant l'app Yerd** (désactivé par défaut). L'interrupteur du démon à la connexion est désactivé lorsqu'aucun gestionnaire de services par utilisateur n'est disponible. Si le démarrage avec l'app est désactivé, ouvrir l'application laisse un démon arrêté à l'arrêt et affiche son bouton **Démarrer Yerd** ; un démon déjà en cours d'exécution est toujours réutilisé. Sur macOS, le premier lancement après une mise à jour peut tout de même démarrer le démon une fois, car Yerd actualise son enregistrement en arrière-plan. Si l'arrêt en quittant est activé, quitter l'application arrête aussi le démon, et avec lui vos sites locaux, vos services et la plupart des commandes de la CLI `yerd`, jusqu'à ce qu'il soit redémarré. Ces deux interrupteurs sont indépendants l'un de l'autre et des interrupteurs de connexion.
- **Apparence.** Un sélecteur de **Thème** Système / Clair / Sombre ; un sélecteur d'**Icône de la barre d'état** (Automatique, Y clair, Y sombre, Icône complète) pour l'icône de la barre des menus ou de la zone de notification ; un sélecteur de **Barre de titre** (Automatique, macOS, Linux, Windows) qui impose un style de boutons de fenêtre quelle que soit la plateforme (les boutons sont toujours à gauche) ; et un sélecteur d'**Éditeur préféré** (macOS et Linux) qui choisit l'éditeur utilisé par le bouton Ouvrir dans l'éditeur - Détection auto, n'importe quel éditeur détecté (VS Code, VSCodium, Cursor, Zed, Sublime Text, PhpStorm, Windsurf) ou l'éditeur par défaut du système (ouvre le dossier). Détection auto choisit l'éditeur le mieux classé parmi ceux installés, en privilégiant un IDE PHP dédié à un éditeur généraliste. **Réanalyser** relance la détection si vous installez un éditeur pendant que Yerd est ouvert. Tous ces réglages s'appliquent immédiatement et sont mémorisés d'un lancement à l'autre.
- **Ports de l'application** (lorsque le démon tourne). Ports HTTP/HTTPS modifiables (les ports de repli sans root utilisés lorsque 80/443 nécessitent une élévation), DNS, capture des e-mails et dumps. Modifiez une valeur et **Enregistrer et redémarrer** demande confirmation, valide, enregistre, redémarre le démon et revérifie. HTTP/HTTPS sont verrouillés tant que les ports sont élevés, avec un lien **Ouvrir le diagnostic** pour annuler d'abord l'élévation.
- **Suffixe de domaine** (lorsque le démon tourne). Le **TLD** sur lequel vos sites sont servis. Saisissez-en un nouveau et **Changer** le fait vérifier par le démon, demande confirmation, puis applique le changement derrière une demande de mot de passe du système ; **Revenir à .test** rétablit la valeur par défaut. Quitter `.test` nécessite d'abord que le résolveur soit installé. Voir [Changer de TLD](./dns#changing-the-tld).
- **Intégrations et sécurité.** **Agents IA (MCP)** active le [serveur MCP](./ai-agents) de Yerd ; lorsqu'il est actif, **Connecter un agent** affiche la commande d'enregistrement et la configuration à copier. **CLI du terminal** (macOS et Linux) installe ou retire `yerd` - et vos outils installés (`php`, `composer`, ...) - dans le `PATH` de votre shell ; sur une installation Linux par paquet, `yerd` est déjà dans le `PATH`, c'est donc surtout ainsi que les utilisateurs Linux y ajoutent aussi les shims PHP et des outils. **Protection des liens symboliques** bloque les fichiers atteints via des liens symboliques qui pointent hors du dossier d'un site ; la désactiver demande d'abord une confirmation.
- **Réseau** (lorsque le démon tourne). Le proxy sortant que Yerd utilise pour les téléchargements, les mises à jour, Composer, npm, pnpm, Bun, ngrok, zrok, l'installateur Laravel et WP-CLI : détection automatique, proxy HTTP/HTTPS manuel ou aucun, plus une liste d'exclusions. **Tester la connexion** vérifie les réglages enregistrés.
- **Processus des sites** (lorsque le démon tourne). Les valeurs globales par défaut des [processus de site](./site-processes#global-defaults) : délai d'inactivité, mise en attente des requêtes, délai après échec, délai d'exécution, vérification de vie, délai d'arrêt, taille de rotation des journaux, et si les partages et les requêtes LAN peuvent démarrer des processus. Chacun affiche sa valeur intégrée tant qu'il n'est pas modifié et a son propre bouton de réinitialisation.
- **À propos.** Les versions de l'application, du démon et du protocole IPC négocié. **Mises à jour** indique si vous êtes à jour et quand Yerd a vérifié pour la dernière fois (survolez l'état pour voir la version actuelle, la dernière stable et la dernière edge), un interrupteur de canal Stable / Edge et **Vérifier** ; lorsqu'une mise à jour est disponible, **Mettre à jour** prend sa place et la télécharge, la vérifie et l'installe, puis redémarre l'application. **Liens** ouvre yerd.app, le dépôt GitHub, la licence MIT et mdbin.app (l'outil de partage Markdown de Forjed). **Dépannage** : **Journaux** ouvre une boîte de dialogue qui suit le journal de session de l'interface (`yerd-gui.log`) ainsi que le journal du démon, avec bascule entre les deux et des boutons d'actualisation et de copie ; **Diagnostics système** rassemble un instantané texte partageable de l'état de l'application et du démon, avec son propre bouton de copie - utile pour signaler un problème.

<ThemedImage light="/images/settings-network-light.webp" dark="/images/settings-network-dark.webp" alt="Réglages défilés jusqu'à Ports de l'application, Intégrations et sécurité, et le groupe de proxy Réseau" />

<ThemedImage light="/images/yerd-logs-light.webp" dark="/images/yerd-logs-dark.webp" alt="La boîte de dialogue Journaux, qui suit le journal de session de l'interface" />

<ThemedImage light="/images/yerd-diagnostics-light.webp" dark="/images/yerd-diagnostics-dark.webp" alt="La boîte de dialogue Diagnostics système, un instantané JSON copiable de l'état de l'application et du démon" />

### PHP {#php}

<ThemedImage light="/images/php-light.webp" dark="/images/php-dark.webp" alt="La page PHP : la liste des versions avec un bandeau de mise à jour à côté de l'inspecteur de PHP 8.4 (grille de réglages, extensions supplémentaires, directives ini et Xdebug)" />

Gère vos [versions de PHP](./php-versions) installées :

- Une liste de vos versions, de la plus récente à la plus ancienne, après une ligne **Valeurs partagées** : chacune affiche une pastille Par défaut ou Ancienne, son correctif et l'état en direct de son pool FPM, **Xdebug activé** lorsque son pool charge Xdebug, et une pastille de mise à jour ou une étiquette **personnalisée**. Dans une fenêtre plus étroite, elle devient un tableau (colonnes correctif, FPM, mémoire (RSS), Xdebug et mise à jour) et les détails d'une version s'ouvrent dans un tiroir.
- **Rechercher des mises à jour** revérifie les mises à jour de correctif ; un bandeau sous la liste propose alors **Mettre à jour** ou **Tout mettre à jour**. Les mises à jour sont uniquement signalées.
- **Installer PHP** (ou **Installer une autre version** en fin de liste) ouvre une liste unique des versions installables, les versions prises en charge d'abord et les anciennes en dessous, celles déjà installées étant marquées. Choisir une ancienne version vous demande de confirmer que vous comprenez qu'elle n'est plus prise en charge. Les installations téléchargent un build statique précompilé ; la boîte de dialogue de progression peut être fermée et l'installation se poursuit en arrière-plan.
- L'inspecteur d'une version affiche son état, **Redémarrer le pool** (uniquement lorsque le pool tourne ou a échoué) et un menu `···` avec Définir par défaut (pas pour les anciennes versions), Mettre à jour (uniquement si disponible) et Désinstaller.
- Sa grille **Réglages** remplace les valeurs partagées pour cette version (les champs vides héritent ; les lignes modifiées reçoivent un point bleu et **Rétablir les réglages communs** les vide), plus **Workers FPM** (`pm.max_children`, 1-1024, 16 par défaut, pool web uniquement ; le pool est à la demande, donc un plafond plus élevé ne coûte rien au repos) et **FFI dans les requêtes web** lorsque le build inclut FFI. **Enregistrer**, dans une barre fixée en bas de l'inspecteur, redémarre le pool de cette version. Consultez [Configuration par version](./php-versions#per-version-configuration) et [Taille du pool](./php-versions#pool-size).
- **Extensions supplémentaires** enregistre des extensions `.so` supplémentaires pour la version (chargées à la fois dans FPM et dans la CLI) : **Ajouter une extension** choisit le fichier, permet de le nommer et d'indiquer s'il s'agit d'une extension Zend. Chacune est testée au chargement avant l'enregistrement, et celles dont le fichier a disparu sont signalées. **Autres directives ini** modifie des directives libres. Consultez [Extensions personnalisées](./php-versions#custom-extensions).
- La section **Xdebug** active ou désactive le [Xdebug inclus](./xdebug) pour la version (l'interrupteur s'applique immédiatement), et choisit ses modes et s'il démarre à chaque requête ou seulement sur déclencheur (appliqué avec **Appliquer**, qui ne touche pas à l'interrupteur). Activer l'interrupteur alors que vous avez des modifications de mode ou de démarrage non appliquées les enregistre en même temps, sans appuyer sur **Appliquer** ; le désactiver les garde en attente. La première activation peut prendre un moment, le temps que Yerd télécharge et vérifie Xdebug ; le démon abandonne au bout de 90 secondes sans rien changer. Tant que Xdebug est actif, la carte **Autres directives ini** indique que la section Xdebug gère `xdebug.mode` et `xdebug.start_with_request` pour le pool web et que `opcache.jit` est désactivé. Les versions sans build publié l'affichent comme indisponible.
- Le volet **Valeurs partagées** modifie les valeurs ini globales appliquées à toutes les versions : `memory_limit`, `upload_max_filesize`, `post_max_size`, `max_execution_time`, `max_file_uploads`, `max_input_time`, `display_errors` et `error_reporting`. Laissez un champ vide pour utiliser la valeur intégrée de PHP. Son interrupteur **FFI dans les requêtes web** définit `ffi.enable` pour les requêtes web (désactivé par défaut ; une indication apparaît lorsque libvips n'est pas installé), et chaque version peut le remplacer lorsque son build inclut FFI. L'enregistrement redémarre les pools en cours pour appliquer les changements ; **Redémarrer tous les pools** redémarre chaque pool en cours.

### Node {#node}

Gère vos [versions de Node.js](./node) installées :

<ThemedImage light="/images/node-versions-light.webp" dark="/images/node-versions-dark.webp" alt="La page Node : Node 24.11.1 (par défaut) et Node 22.21.0 avec leurs noms de code LTS et leur nombre de sites, à côté de Comment un site choisit son Node et Sites hors de la version par défaut" />

- **Actualiser** et **Installer** se trouvent dans la barre d'outils de la page. Le tableau des versions installées affiche chaque version avec des pastilles (une étoile sur la version globale par défaut, son nom de code LTS, et Current ou EOL une fois l'index des versions chargé par Installer ou Actualiser), le nombre de sites qui l'utilisent et toute mise à jour en attente. Le menu `⋯` de chaque ligne propose Mettre à jour, Définir par défaut et Désinstaller. Les mises à jour en attente apparaissent sous forme de compteur sur l'élément Node de la barre latérale et d'un élément **Mettre à jour Node** dans le menu de la barre d'état. Désinstaller est désactivé tant que d'autres versions existent si la version globale par défaut ne correspondrait alors plus à rien (par exemple une valeur par défaut exacte qui désigne cette version) ; sa confirmation liste les préférences de site qu'elle effacerait.
- À côté du tableau (en dessous dans les fenêtres étroites), **Comment un site choisit son Node** présente l'ordre de résolution et **Sites hors de la version par défaut** liste les sites qui se résolvent vers une autre version, avec la source (`.nvmrc`, `.node-version` ou enregistrée) et une pastille rouge pour ceux dont la version n'est pas installée.
- Installer ouvre une boîte de dialogue avec une liste déroulante des branches de versions non encore installées, de la plus récente à la plus ancienne, avec les noms de code LTS et les badges EOL (les versions majeures en fin de vie uniquement lorsque **Afficher les versions en fin de vie** est coché) ; elle installe le dernier correctif de la branche choisie, ou vous pouvez saisir une version exacte. Les installations affichent un journal en direct ; **Masquer** le ferme pendant qu'elles se poursuivent.
- Mettre à jour installe le dernier correctif et remplace l'ancien, en reportant sur le nouveau correctif la version globale par défaut et les préférences de site qui le désignaient.
- Un bandeau rappelle que `node`, `npm` et `npx` seuls utilisent toujours la version globale par défaut ; exécutez `yerd exec npm …` dans un projet pour utiliser sa version.

### Sites {#sites}

<ThemedImage light="/images/sites-light.webp" dark="/images/sites-dark.webp" alt="La page Sites : des sites dans un groupe Client work, un dossier ~/Sites et Liés, à côté de l'inspecteur de acme-shop.test" />

Le point central de la [gestion des sites](./sites). La page interroge le démon toutes les 5 secondes lorsqu'il tourne, si bien que les sites ajoutés ou modifiés ailleurs apparaissent sans actualisation manuelle.

La barre d'outils comporte **Parquer un dossier** (un sélecteur de répertoire natif), **Nouveau groupe** et **Nouveau site**, qui ouvre une boîte de dialogue en deux étapes, **Projet** puis **Options**, pour Laravel (PHP, Rust ou Go), WordPress, Slim, CodeIgniter ou CakePHP, ou qui lie un **Dossier existant**. Elle effectue une création à la fois : fermer la boîte de dialogue ou quitter la page la laisse se poursuivre (elle apparaît dans le pied de la barre latérale et une notification annonce le résultat), et rouvrir **Nouveau site** affiche sa progression. Un nom déjà utilisé par un site existant est refusé. Consultez [Créer un nouveau site](./sites#create-a-new-site).

<ThemedImage light="/images/create-laravel-1-light.webp" dark="/images/create-laravel-1-dark.webp" alt="L'étape Projet de la boîte de dialogue Nouveau site avec la tuile Laravel sélectionnée et PHP choisi sous Langage, le nom de projet bookings, l'emplacement ~/Sites, PHP 8.4 et HTTPS activé" />

Un bandeau orange sous la barre d'outils signale des ports web occupés ou non redirigés et une autorité de certification locale non approuvée ; son action ouvre la page **Diagnostic**, où un clic lance la correction. Consultez [HTTPS et certificats](./https).

La liste est regroupée : vos [groupes](./sites#site-groups), puis chaque dossier parqué (l'en-tête d'un dossier permet de l'afficher ou de le déparquer), puis **Liés**. Chaque ligne affiche le domaine `name.test`, son chemin, un compteur `+N alias` lorsqu'il répond à des domaines supplémentaires, un cadenas pour le HTTPS et sa version de PHP (en orange lorsque ce n'est pas celle par défaut ; cliquez dessus pour choisir une autre version installée, la version par défaut étant signalée). Des **pastilles de filtre** restreignent la liste par HTTPS, sites liés, framework ou « hors de la version de PHP par défaut », et le champ de filtre porte sur les noms, les chemins et **n'importe quel** domaine auquel un site répond - taper `admin.` trouve `codestash.test` lorsque sa seule correspondance est un `admin.codestash.test` ajouté. Lorsque la liste a le focus, ↑/↓ sélectionnent, Entrée ouvre le site, ⌘E / Ctrl+E ouvre votre éditeur, ⌘T / Ctrl+T un terminal, et ⌘C / Ctrl+C copie l'URL ; dans le tableau étroit, Espace ou → ouvre l'inspecteur du site sélectionné. Ces touches ignorent un site sélectionné masqué par un filtre.

#### L'inspecteur de site {#the-site-inspector}

Les détails du site sélectionné s'affichent à côté de la liste à la taille de fenêtre par défaut, ou glissent depuis la droite dans un tiroir lorsque vous cliquez sur une ligne dans une [fenêtre plus petite](#smaller-windows) :

- **Actions.** **Ouvrir le site**, une étoile qui l'ajoute aux favoris de l'Aperçu, le bouton **Éditeur** (macOS et Linux), **Terminal** (ouvre votre terminal dans le répertoire du projet) et **Finder** / **Fichiers**, ainsi que l'URL du site avec un bouton de copie.
- **Environnement.** Version de PHP ; **Node** (**Par défaut** ou une version, un avertissement lorsqu'un fichier du projet remplace la préférence enregistrée, un bouton **Installer Node X** lorsque la version demandée n'est pas installée, et une infobulle qui rappelle d'exécuter `yerd exec node …` / `yerd exec npm …` dans le projet pour utiliser la version du site) ; l'interrupteur **HTTPS** ; **Connexion auto WordPress** avec un choix d'administrateur sur les sites WordPress ; le framework détecté et la façon dont les requêtes atteignent PHP ; et si le site est parqué ou lié.
- **Domaines.** Chaque domaine auquel le site répond, chacun avec **Définir comme principal**, **Modifier** et **Retirer**. **Ajouter un domaine** ouvre une boîte de dialogue pour de nouveaux alias, sous-domaines et jokers, et **Rétablir par défaut** revient à l'apex seul. Consultez [Domaines](../reference/cli/domains).
- **En-têtes de réponse.** Des [en-têtes de réponse](../reference/cli/headers) personnalisés comme `Access-Control-Allow-Origin`, chacun avec **Modifier** et **Retirer** ; **Ajouter un en-tête** ouvre une boîte de dialogue.
- **Processus.** Les [processus à la demande](./site-processes) du site (`npm run dev`, Horizon, un worker de file d'attente) avec leur état, plus **Réglages** (délai d'inactivité et réveil depuis les partages et le LAN), **Tout démarrer** et **Tout arrêter**. Chaque ligne a **Redémarrer** pour un démon en cours, **Démarrer** / **Arrêter** pour les processus permanents et manuels, **Journaux**, **Modifier** et **Retirer** ; **Ajouter un processus** ouvre une boîte de dialogue avec des préréglages pour les commandes courantes.
- **Déparquer le dossier…** (qui arrête de servir tous les sites de ce dossier parqué) ou, pour un site lié, **Supprimer le site…**, dans une barre fixée en bas de l'inspecteur, chacun avec une confirmation. Vos fichiers ne sont jamais supprimés.

Le menu **⋯** contient le reste : **Copier l'URL** ; **Partager publiquement…** (un [Cloudflare Quick Tunnel](#share)) ; **Ouvrir sur le réseau local…**, qui donne au site son propre [port sur le réseau local](#lan) et affiche son adresse avec un QR code ; **Modifier la racine web…** (vide signifie détection automatique) ; **Déplacer vers un groupe**, y compris **Nouveau groupe…** ; **Règles de routage…**, avec l'interrupteur **Router via le contrôleur frontal** (activé : tout passe par `index.php`, comme le veulent Laravel et Symfony ; désactivé : les fichiers `.php` nommés s'exécutent directement) au-dessus des [règles de routage](../reference/cli/routes) par préfixe qui créent des exceptions à ce comportement par défaut ; **Journal PHP**, un suivi en direct du journal FPM de la version de PHP du site (erreurs fatales, limites de mémoire et délais dépassés qui n'arrivent jamais dans Insights ; voir [`yerd php logs`](../reference/cli/php#fpm-log)) ; **Éditeur**, l'éditeur utilisé pour ce site ; **WP Admin** ou **Insights** (ouvre la page Insights sur ce site) ; et **Déparquer** ou **Supprimer le site…**.

<ThemedImage light="/images/site-actions-menu-light.webp" dark="/images/site-actions-menu-dark.webp" alt="Le menu ⋯ de l'inspecteur de site ouvert, avec le sous-menu Déplacer vers un groupe affichant Aucun groupe, Client work et Nouveau groupe…" />

Le sous-menu **Éditeur** utilise par défaut l'Éditeur préféré défini dans [Réglages](#settings), affiché sous la forme `Use default (…)` ; choisissez un éditeur précis pour le remplacer sur ce seul site, et le choix est mémorisé.

### Outils {#tooling}

<ThemedImage light="/images/tooling-light.webp" dark="/images/tooling-dark.webp" alt="La page Outils : Composer (mise à jour disponible), l'installateur Laravel, WP-CLI, cloudflared, ngrok, zrok et Adminer installés, avec Bun (externe) et pnpm disponibles" />

Installe des outils de développement autonomes - Composer, Bun, pnpm, l'installateur Laravel, WP-CLI, cloudflared (utilisé par [Partage](#share)) et les agents de tunnel ngrok et zrok - dans votre PATH à côté de PHP, chacun géré par Yerd (installation / mise à jour / désinstallation) pour ne pas entrer en conflit avec les installations du système. Node.js n'est pas listé ici : il a sa propre page [Node](#node). Consultez [Outils](./tooling).

### Proxys {#proxies}

<ThemedImage light="/images/proxies-light.webp" dark="/images/proxies-dark.webp" alt="Page Proxys" />

Place une adresse `.test` devant un service que Yerd n'exécute pas lui-même. La liste comporte deux sections, correspondant aux deux formes de [proxy inverse](./proxies), et des pastilles **Tous / Domaines / Chemins** pour les filtrer :

- **Domaines** - des proxys de domaine entier, `grafana.test` → une URL amont. En sélectionner un ouvre son inspecteur : **Ouvrir** et **Copier l'URL**, une carte **Route** avec l'amont (son bouton **Modifier** change la destination du proxy en conservant ses domaines et son HTTPS) et un interrupteur **HTTPS**, et une carte **Domaines** qui liste les domaines principal, joker et alias du proxy. Ses lignes et **Ajouter un domaine** gèrent les domaines, sous-domaines et jokers supplémentaires du proxy exactement comme pour un site. Une carte **En-têtes de réponse** ajoute des [en-têtes de réponse](../reference/cli/headers) personnalisés comme `Access-Control-Allow-Origin` à tout ce que sert le proxy, chacun avec **Modifier** et **Retirer**. **Supprimer le proxy…**, dans une barre fixée en bas de l'inspecteur, demande confirmation avant la suppression. Les noms de proxy peuvent **contenir des points**, si bien que l'adresse propre d'un proxy peut être un sous-domaine (`api.account.test`).
- **Chemins de sites** - un chemin d'un site existant transmis à un service (`myapp.test/app` → Reverb), en gardant tout sur la même origine. Son inspecteur affiche l'amont avec un bouton **Modifier** et, fixé en bas, **Supprimer le chemin…**. Un chemin géré par un service (comme `/app` de Reverb) affiche « Géré par » au lieu de **Modifier**, puisqu'il suit le port du service. Le HTTPS d'un chemin suit celui de son site.

**Nouveau proxy** ouvre une boîte de dialogue à deux modes. **Un domaine entier** prend le nom (le suffixe `.test` est ajouté pour vous), l'amont (`http://` est supposé si vous omettez le schéma) et s'il doit être servi en HTTPS. **Un chemin d'un site** prend le site, le préfixe de chemin (commençant par `/`) et l'amont. Un amont ne peut pas être modifié sur place : supprimez le proxy et ajoutez-le de nouveau.

Dans une fenêtre étroite, la liste devient un tableau (redirige vers, domaines supplémentaires, TLS) et l'inspecteur glisse dans un tiroir lorsque vous cliquez sur une ligne. Consultez [Proxys inverses](./proxies).

### Services {#services}

<ThemedImage light="/images/services-light.webp" dark="/images/services-dark.webp" alt="Page Services" />

Les moteurs que Yerd supervise - MySQL, PostgreSQL, MariaDB, MongoDB, Redis (Valkey), Meilisearch et une instance Reverb par site Laravel - regroupés en Bases de données, Cache et recherche, et Par site. **Ajouter un service** ouvre une boîte de dialogue en une étape (choisissez une tuile, puis la version ou le site, le port, et Démarrer avec Yerd). Sélectionner un service ouvre son inspecteur : **Journaux** (un suivi en direct avec Copier), Démarrer / Redémarrer / Arrêter selon le cas, et un menu `···` avec **Désinstaller** (en supprimant éventuellement les données stockées) ou **Supprimer cette instance** ; un bandeau d'informations avec l'adresse et **Modifier le port**, la version et **Changer** (ou le site de Reverb et **Ouvrir** ; Changer ne fait passer les moteurs SQL qu'à des versions plus récentes, une nouvelle version majeure de PostgreSQL démarre avec un cluster vide, et une nouvelle branche de MongoDB démarre avec un répertoire de données vide), et l'interrupteur **Démarrer avec Yerd**. Les moteurs SQL ont une carte **Bases de données** (créer, importer, filtrer, masquer les copies de test Laravel, et par ligne sauvegarder / restaurer / instantanés / utiliser dans Connecter / supprimer, la suppression et la restauration étant confirmées sur place ; les imports et les instantanés affichent leur progression avec Annuler). Chaque moteur a une carte **Connecter une app Laravel** avec le bloc `.env` et **Copier pour .env**. Dans une fenêtre étroite, la liste devient un tableau et l'inspecteur un tiroir. Consultez [Services et bases de données](./services).

La carte **Surcharges de configuration** liste les [surcharges de configuration](./services#service-configuration-overrides) enregistrées pour le moteur - des directives libres pour son propre fichier de configuration, comme `max_allowed_packet` ou `maxmemory-policy` - avec **Ajouter une surcharge** et un bouton de suppression par entrée. Comme Modifier le port, une surcharge prend effet au **prochain démarrage ou redémarrage**, pas immédiatement. La carte n'apparaît que pour les moteurs qui ont un fichier de configuration à surcharger ; Meilisearch et Reverb sont pilotés par leurs arguments, ils n'en ont donc pas.

### E-mails {#mail}

<ThemedImage light="/images/mail-light.webp" dark="/images/mail-dark.webp" alt="La page E-mails : les e-mails capturés à côté d'une confirmation de commande HTML" />

Le serveur SMTP intégré de **capture des e-mails** - dirigez le mailer de votre application vers `127.0.0.1` sur le port affiché et chaque e-mail sortant est capturé pour prévisualisation au lieu d'être envoyé. La page est une boîte de réception : les messages à côté d'un lecteur avec les onglets **Aperçu**, **Texte** et **En-têtes**, les images distantes bloquées jusqu'à ce que vous cliquiez sur **Charger** (les images de vos sites `.test` se chargent toujours), les pièces jointes et **Supprimer** (un tableau et un tiroir dans une fenêtre étroite). Un menu **Toutes les apps** filtre par application expéditrice et le bouton corbeille vide la boîte. La barre d'outils indique si la capture est active ; **Configuration** active ou désactive la capture, renvoie vers le port dans Réglages ▸ Ports de l'application et fournit les clés mail du `.env` Laravel (`MAIL_HOST`, `MAIL_PORT`, …) avec un nom et une adresse d'expéditeur modifiables ; le bouton de détachement ouvre la même boîte de réception dans la fenêtre séparée **E-mails**. Les e-mails capturés sont marqués lus ou non lus : l'élément **E-mails** de la barre latérale affiche une pastille avec le nombre de non lus (cliquez dessus pour ouvrir la fenêtre E-mails), et ouvrir un message le marque comme lu. Consultez [Capture des e-mails](./mail).

### Insights {#insights}

Les performances des requêtes et les problèmes de requêtes SQL, par site. Chaque site que vous enregistrez ou avez mis en pause a un onglet sous l'en-tête de la page (les favoris d'abord ; la barre défile lorsqu'il y en a beaucoup). **+** ajoute un site et lance son enregistrement, le **×** d'un onglet arrête son enregistrement et ferme l'onglet, et sans rien d'enregistré la page vous invite à **Ajouter un site**. L'en-tête de la page contient la période **5m / 1h / 24h**, **Pause** (arrête l'enregistrement du site ouvert mais conserve son onglet et ses données ; appuyez de nouveau pour reprendre), un bouton corbeille qui efface les données enregistrées du site, et un bouton de curseurs pour les **Réglages d'Insights** : les cinq seuils de problèmes, l'interrupteur **Capture depuis l'extension PHP**, l'adresse du serveur de dumps avec **Changer de port** (Réglages ▸ Ports de l'application), les signaux capturés et l'état de l'extension par version. Quatre onglets :

- **Vue d'ensemble** - des tuiles d'indicateurs (p50 et p95 des requêtes à chaud, requêtes, % d'échecs, requêtes SQL par requête), les requêtes à froid mises de côté et les échantillons abandonnés, un graphique de latence, la répartition du temps, les problèmes détectés et des tableaux Routes / Requêtes / Requêtes SQL.
- **Requêtes** - une liste filtrable (les plus lentes d'abord ou les plus récentes) avec une vue détaillée : répartition du temps, signalements de problèmes avec **Ouvrir dans l'éditeur**, et une chronologie des événements avec des lignes N+1 regroupées (un tableau et un tiroir dans une fenêtre étroite).
- **Problèmes** - N+1, doublons, requêtes lentes, lectures volumineuses et excès de requêtes, filtrables par type, avec **Ignorer**.
- **Flux en direct** - la sortie `dump()`/`dd()` du site, les requêtes SQL, les jobs, les vues, les journaux, le cache et le HTTP sortant au fil de leur arrivée, avec des pastilles de catégorie, un filtre d'événements, des appelants cliquables et **Conserver l'historique**. **Détacher** l'ouvre dans la fenêtre séparée **Flux en direct** (avec épinglage au premier plan), qui suit le site sélectionné dans Insights.

Consultez [Insights](./laravel-dumps).

### Partage {#share}

<ThemedImage light="/images/share-light.webp" dark="/images/share-dark.webp" alt="La page Partage avec les cartes des fournisseurs Cloudflare, ngrok et zrok, le filtre par fournisseur, et acme-shop partagé à la fois via Cloudflare et ngrok" />

Publie un site local sur l'internet public via un fournisseur de tunnel : Cloudflare Tunnel, ngrok ou zrok. Les cartes des fournisseurs en haut indiquent si chacun est configuré (**Gérer** ouvre le panneau Fournisseurs). Vos partages sont listés en dessous, chacun avec l'icône de son fournisseur, le fournisseur et le type, un point d'état et son adresse publique, ainsi qu'un filtre **Tous / Cloudflare / ngrok / zrok** ; un site peut être partagé via plusieurs fournisseurs à la fois. En sélectionner un affiche son URL publique (**Copier**, **Ouvrir** et un bouton QR qui affiche un code à scanner avec un téléphone), son fournisseur, le site local et son état (Connexion, En cours, Reconnexion, Échec) avec la dernière erreur et les éventuels avertissements préalables, les autres partages du site avec **Partager aussi via** pour les fournisseurs restants, et **Arrêter le partage** ou **Retirer du domaine**. Dans une fenêtre plus étroite, la liste devient un tableau et les détails s'ouvrent dans un tiroir. **Partager un site** choisit un site et un fournisseur (avec **Configurer** pour un fournisseur qui n'est pas prêt) et, pour Cloudflare, un lien Quick temporaire ou votre propre domaine, ou pour ngrok son domaine statique ou l'URL que ngrok attribue à votre compte ; **Fournisseurs** ouvre le panneau des fournisseurs de tunnel : le volet Cloudflare indique quel `cloudflared` est utilisé (installez-le ou mettez-le à jour depuis [Outils](#tooling)), connecte votre compte Cloudflare et gère le tunnel de votre domaine ; le volet ngrok enregistre un authtoken et un domaine statique facultatif ; le volet zrok active cette machine avec un jeton de compte zrok ; et **Par défaut pour les partages** choisit le fournisseur utilisé par les nouveaux partages. Un bouton clé sur chaque partage définit un mot de passe de partage facultatif. Consultez [Partager des sites](./sharing).

### Réseau local {#lan}

<ThemedImage light="/images/lan-light.webp" dark="/images/lan-dark.webp" alt="La page Réseau local avec le mode réseau local activé, l'adresse locale et la configuration à distance à l'écoute, un code de configuration avec sa commande, et deux sites ouverts sur le réseau local avec leurs QR codes" />

Sert vos sites aux téléphones et aux autres ordinateurs du même réseau. Consultez [`yerd lan`](../reference/cli/lan) et [Ouvrir un site sur son propre port](../reference/cli/lan#opening-a-site-on-its-own-port).

- **Mode réseau local.** Un interrupteur qui active ou désactive le mode réseau local. Le changer redémarre le démon. Tant qu'il est activé, la carte affiche l'adresse locale de cet ordinateur, indique si le point de configuration à distance est à l'écoute et donne des conseils de pare-feu ; sur macOS, elle affiche aussi la commande `sudo yerd elevate lan` (avec un bouton de copie) qui achemine les ports 80 et 443 du réseau vers Yerd. Si un redémarrage échoue, la carte signale que le réglage enregistré et le démon en cours d'exécution ne concordent pas, pour que vous puissiez réessayer.
- **Configurer un autre ordinateur.** **Créer un code de configuration** produit un code à usage unique et affiche la commande à lancer dans un terminal sur l'autre ordinateur, qui fait alors confiance au certificat de Yerd et résout les noms `.test`. Le code expire au bout de quelques minutes ; la carte affiche un compte à rebours et demande un nouveau code une fois qu'il a expiré.
- **Sites sur le réseau local.** Choisissez un site puis **Ouvrir sur le réseau local** pour lui donner son propre port (parmi `7400`-`7599`), afin qu'un téléphone puisse le joindre à `http://<lan-ip>:<port>` sans noms `.test` ni confiance dans le certificat. Chaque site ouvert affiche son adresse avec un QR code, des boutons **Copier** et **Ouvrir**, les éventuels avertissements (une URL du `.env` sur un hôte `.test`, ou un serveur de développement Vite que l'appareil ne peut pas joindre) et **Arrêter de servir**. Un site garde son port jusqu'à ce que vous arrêtiez de le servir.

### Diagnostic {#doctor}

<ThemedImage light="/images/doctor-light.webp" dark="/images/doctor-dark.webp" alt="Page Diagnostic" />

Reflète [`yerd doctor`](./diagnostics) :

- **Constats.** La liste regroupe chaque constat sous **Problèmes**, **Avertissements** et **Infos**, chacun avec un compteur. Le premier problème ou avertissement est sélectionné ; le panneau à côté de la liste affiche sa gravité, le détail complet et, le cas échéant, une commande **Corrigez vous-même** avec un bouton de copie. **Appliquer les corrections sûres** dans la barre d'outils applique les réparations sûres en un clic, et le bouton **Revérifier** relance le diagnostic et actualise les autorisations ci-dessous. Lorsqu'il n'y a rien à corriger, le panneau affiche **Aucun problème détecté** ; si le démon ne peut pas lancer le diagnostic, il affiche **Diagnostic indisponible** avec un bouton **Revérifier**.
- **Autorisations système.** Sous les constats : autorité de certification locale approuvée, résolveur `.test` installé et ports privilégiés 80/443. Sélectionnez-en une pour voir son état et, si elle n'est pas accordée, un bouton **Corriger** qui lance l'action privilégiée. Une fois qu'une autorisation *est* accordée par Yerd, **Révoquer** l'annule, après une boîte de confirmation dans l'application et la demande du système. Lorsque deux autorisations ou plus doivent être corrigées, **Tout corriger** sur le libellé Autorisations système les corrige ensemble (sur macOS avec une seule demande de mot de passe pour le résolveur et les ports). Révoquer le résolveur `.test` restaure votre résolveur précédent sur macOS ; la révocation des ports privilégiés n'existe que sur macOS (le `setcap` de Linux n'a pas d'inverse propre, aucun bouton n'y est donc affiché).

<ThemedImage light="/images/doctor-permissions-light.webp" dark="/images/doctor-permissions-dark.webp" alt="Diagnostic avec l'autorisation Autorité de certification locale sélectionnée, montrant son bouton Corriger et Tout corriger" />

::: info Les actions « Corriger » n'exécutent jamais l'interface en root
Les boutons Corriger lancent l'assistant audité `yerd elevate` via une demande du système ; l'interface ne s'exécute jamais avec des privilèges élevés. Sur Linux, cela passe par `pkexec`, sur macOS par une demande `osascript … with administrator privileges`. Votre mot de passe peut vous être demandé. Consultez [Élévation et privilèges](./elevation).

Sur macOS, corriger les ports privilégiés depuis l'application supprime aussi, sans message, toute redirection LAN `pf` laissée par une ancienne version de Yerd. Si vous utilisez l'[accès LAN](../reference/cli/lan), exécutez ensuite `sudo yerd elevate lan` depuis un terminal.
:::

## Fenêtres plus petites {#smaller-windows}

Les pages sont conçues pour la taille de fenêtre par défaut. En dessous d'environ 1280 pixels de large, sur un petit écran d'ordinateur portable ou avec une fenêtre rétrécie, les pages de liste passent à une disposition compacte : la liste devient un tableau pleine largeur avec plus de colonnes, et l'inspecteur qui se trouve normalement à côté devient un tiroir qui glisse depuis la droite lorsque vous cliquez sur une ligne. Échap, le bouton de fermeture du tiroir ou un clic sur l'arrière-plan le referme. Élargissez la fenêtre au-delà du seuil et la disposition côte à côte revient.

Sur la page Sites, le tableau affiche les colonnes **PHP**, **Node**, **Framework** et **TLS** de chaque site, toujours dans les mêmes sections, et lorsqu'une ligne est sélectionnée, **Espace** ou **→** ouvre son tiroir :

<ThemedImage light="/images/sites-compact-light.webp" dark="/images/sites-compact-dark.webp" alt="La page Sites dans une fenêtre plus étroite : des pastilles de filtre au-dessus d'un tableau pleine largeur de sites avec les colonnes PHP, Node, Framework et TLS" />

<ThemedImage light="/images/sites-compact-drawer-light.webp" dark="/images/sites-compact-drawer-dark.webp" alt="La même page Sites étroite avec l'inspecteur de acme-shop.test sorti en tiroir depuis la droite au-dessus d'un tableau assombri" />

Il en va de même pour les autres pages de liste : **PHP**, **Services**, **Proxys**, **E-mails**, **Insights** et **Partage**.

## Raccourcis clavier {#keyboard-shortcuts}

La fenêtre se pilote entièrement au clavier. Les raccourcis suivent la convention de chaque plateforme : là où macOS utilise **Cmd** (`⌘`), Linux utilise **Ctrl** avec la même lettre. Deux d'entre eux suffisent à retenir - la **palette de commandes** (`⌘K` / `Ctrl+K`) mène à n'importe quelle page ou lance n'importe quelle action par la saisie, et la fenêtre des **raccourcis** (`⌘/` / `Ctrl+/`) liste tout ce qui suit dans l'application elle-même.

<ThemedImage light="/images/command-search-light.webp" dark="/images/command-search-dark.webp" alt="La palette de commandes, listant les actions Aller à une page" />

La palette de commandes liste aussi vos sites en bas (regroupés par domaine) : **Ouvrir** un site dans le navigateur, ou **Activer / Désactiver HTTPS**, sans quitter le clavier.

<ThemedImage light="/images/keyboard-shortcuts-light.webp" dark="/images/keyboard-shortcuts-dark.webp" alt="La fenêtre des raccourcis clavier" />

| Action | macOS | Linux | Effet |
|---|---|---|---|
| Palette de commandes | `⌘K` | `Ctrl+K` | Fenêtre de recherche et d'exécution pour chaque page et action |
| Raccourcis | `⌘/` | `Ctrl+/` | Affiche cette liste dans l'application |
| Aller à une page | `⌘1` … `⌘9` | `Ctrl+1` … `Ctrl+9` | Va directement à une page de la barre latérale (voir l'ordre ci-dessous) |
| Réglages | `⌘,` | `Ctrl+,` | Ouvre la page Réglages |
| Rechercher | `⌘F` | `Ctrl+F` | Place le focus sur le champ de filtre de la page (Sites, le filtre d'événements de la fenêtre Flux en direct) |
| Nouveau | `⌘N` | `Ctrl+N` | Lance l'action principale de la page (ajouter un site, installer PHP) |
| Actualiser | `⌘R` | `Ctrl+R` | Recharge les données de la page en cours |
| Redémarrer le démon | `⇧⌘R` | `Ctrl+Shift+R` | Redémarre `yerdd` |
| Changer de thème | `⇧⌘L` | `Ctrl+Shift+L` | Bascule entre clair et sombre (s'applique à toutes les fenêtres) |
| Ouvrir la visionneuse d'e-mails | `⇧⌘M` | `Ctrl+Shift+M` | Ouvre la fenêtre autonome de capture des e-mails |
| Ouvrir la visionneuse de dumps | `⇧⌘D` | `Ctrl+Shift+D` | Ouvre la fenêtre autonome Flux en direct pour le site sélectionné dans Insights |
| Lier un site | `⇧⌘N` | `Ctrl+Shift+N` | Ouvre la boîte de dialogue de liaison de site sur la page Sites |
| Parquer un dossier | `⇧⌘P` | `Ctrl+Shift+P` | Ouvre le sélecteur de dossier à parquer sur la page Sites |
| Parcourir les catégories de dumps | `⌃⇥` / `⌃⇧⇥` | `Ctrl+Tab` / `Ctrl+Shift+Tab` | Passe d'une pastille de catégorie à l'autre dans la fenêtre Flux en direct |
| Fermer la fenêtre | `⌘W` | `Ctrl+W` | Masque la fenêtre dans la barre d'état |
| Fermer la boîte de dialogue | `Esc` | `Esc` | Ferme la fenêtre modale ouverte |

`⌘1`…`⌘9` correspondent à : **1** Aperçu, **2** PHP, **3** Sites, **4** Outils, **5** Services, **6** E-mails, **7** Insights, **8** Réglages, **9** Diagnostic. Node, Proxys, Partage et Réseau local n'ont pas de chiffre - accédez-y depuis la barre latérale ou la palette de commandes.

::: info Quitter l'application
Il n'y a pas de raccourci pour quitter : fermer la fenêtre (`⌘W` / `Ctrl+W`) la masque dans la barre d'état et laisse toujours le démon tourner. Quittez depuis le menu de la barre d'état, ou sur macOS avec le `⌘Q` habituel. Quitter laisse aussi le démon tourner, sauf si **Arrêter le démon en quittant l'app Yerd** est activé dans Réglages › Démarrage ; il arrête alors aussi le démon, vos sites locaux et la plupart des commandes de la CLI `yerd` jusqu'à ce qu'il soit redémarré.
:::

Sur macOS, un clic gauche sur l'icône de la barre des menus ouvre un panneau rapide où vous pouvez filtrer vos sites et en ouvrir un dans le navigateur, un éditeur ou un terminal ; un clic droit ouvre le menu de la barre d'état. Sur Linux, l'élément **Aller à un site…** du menu de la barre d'état ouvre l'application avec la palette de commandes prête.

<ThemedImage light="/images/tray-panel-light.webp" dark="/images/tray-panel-dark.webp" alt="Le panneau rapide macOS : un champ de filtre, puis Favoris, Récents et Sites avec les actions ouvrir, éditeur, terminal, dossier et étoile, et une ligne d'état avec Ouvrir le tableau de bord" width="360" />

## Voir aussi {#related}

- [Premiers pas](./getting-started) - installer Yerd et suivre le parcours d'accueil du premier lancement
- [Le démon](./daemon) - ce qu'est `yerdd` et comment il fonctionne
- [Sites](./sites) · [Versions de PHP](./php-versions) · [HTTPS et certificats](./https) - les fonctionnalités que présente l'interface
- [Élévation et privilèges](./elevation) - comment les actions « Corriger » restent sans root
- [Référence CLI](../reference/cli/) - la ligne de commande `yerd`, une alternative à part entière
- [Desktop App Internals](/developer/gui) - l'architecture Tauri/Vue pour les contributeurs
- [Code source sur GitHub](https://github.com/forjedio/yerd) - `apps/yerd-gui`
