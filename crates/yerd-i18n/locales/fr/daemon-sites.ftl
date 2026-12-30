### Daemon (yerdd) sites messages (keys: daemon-*).

## Site, proxy, rule, domain and group mutations (mutate.rs).

daemon-mutate-no-site = aucun site nommé { $name }
daemon-mutate-no-site-is-proxy = aucun site nommé { $name } ({ $name } est un proxy - cette commande ne s'applique qu'aux sites)
daemon-mutate-unsupported-request = requête non prise en charge
daemon-mutate-park-needs-path = parquer nécessite un chemin
daemon-mutate-parked = { $path } parqué
daemon-mutate-already-parked = { $path } est déjà parqué
daemon-mutate-link-needs-path = lier nécessite un chemin
daemon-mutate-invalid-site-name = nom de site invalide : { $error }
daemon-mutate-already-linked = site déjà lié : { $name }
daemon-mutate-linked = { $name } lié
daemon-mutate-unparked = { $path } n'est plus parqué
daemon-mutate-not-parked = { $path } n'était pas parqué
daemon-mutate-unlink-parked = { $name } est un site parqué, pas lié — retirez plutôt son dossier des dossiers parqués
daemon-mutate-unlinked = { $name } délié
daemon-mutate-lan-opened = { $name } ouvert sur le réseau local au port { $port }
daemon-mutate-lan-closed = { $name } fermé sur le réseau local
daemon-mutate-lan-no-free-port = aucun port réseau local libre (7400-7599) ; fermez d'abord un site sur le réseau local
daemon-mutate-uses-php = { $name } utilise désormais PHP { $version }
daemon-mutate-proxy-loop = la cible du proxy ne doit pas être un hôte .{ $tld } (boucle de routage)
daemon-mutate-invalid-proxy-target = cible de proxy invalide : { $error }
daemon-mutate-name-taken = un site ou un proxy nommé { $name } existe déjà
daemon-mutate-domain-routed = { $domain } est déjà routé vers { $owner }
daemon-mutate-proxy-added = proxy { $name } ajouté -> { $url }
daemon-mutate-no-proxy = aucun proxy nommé { $name }
daemon-mutate-proxy-removed = proxy { $name } supprimé
daemon-mutate-proxy-updated = proxy { $name } mis à jour -> { $url }
daemon-mutate-invalid-rule-prefix = préfixe de règle invalide : { $error }
daemon-mutate-proxy-rule-exists = le site { $name } a déjà une règle de proxy pour { $prefix }
daemon-mutate-proxy-rule-added = règle de proxy { $name }{ $prefix } ajoutée -> { $url }
daemon-mutate-no-proxy-rule = le site { $name } n'a pas de règle de proxy pour { $prefix }
daemon-mutate-rule-managed = { $name }{ $prefix } est géré par le service { $service } ; modifiez plutôt le port du service (yerd service set-port { $id } <port>)
daemon-mutate-proxy-rule-updated = règle de proxy { $name }{ $prefix } mise à jour -> { $url }
daemon-mutate-proxy-rule-removed = règle de proxy { $name }{ $prefix } supprimée
daemon-mutate-invalid-route-rule = règle de routage invalide : { $error }
daemon-mutate-route-rule-exists = le site { $name } a déjà une règle de routage pour { $prefix }
daemon-mutate-route-added = route { $name }{ $prefix } ajoutée -> { $target }
daemon-mutate-no-route-rule = le site { $name } n'a pas de règle de routage pour { $prefix }
daemon-mutate-route-removed = route { $name }{ $prefix } supprimée
daemon-mutate-invalid-process = processus invalide : { $error }
daemon-mutate-invalid-processes = processus invalides : { $error }
daemon-mutate-process-exists = le site { $name } a déjà un processus nommé { $process }
daemon-mutate-process-added = processus { $process } ajouté à { $name }
daemon-mutate-no-process = le site { $name } n'a pas de processus nommé { $process }
daemon-mutate-process-updated = processus { $process } mis à jour sur { $name }
daemon-mutate-process-removed = processus { $process } retiré de { $name }
daemon-mutate-not-framework-site = { $name } n'est pas un site { $framework }
daemon-mutate-port-taken-by-process = le processus { $process } attend déjà sur le port { $port } ; supprimez-le ou renommez-le en { $server }
daemon-mutate-app-server-on = Yerd sert désormais { $name } sur le port { $port }
daemon-mutate-app-server-off = Yerd ne sert plus { $name }
daemon-mutate-invalid-process-settings = réglages de processus invalides : { $error }
daemon-mutate-process-settings-updated = réglages des processus mis à jour pour { $name }
daemon-mutate-invalid-process-defaults = valeurs par défaut des processus de site invalides : { $error }
daemon-mutate-process-defaults-updated = valeurs par défaut des processus de site mises à jour
daemon-mutate-no-site-or-proxy = aucun site ni proxy nommé { $name }
daemon-mutate-invalid-header = en-tête de réponse invalide : { $error }
daemon-mutate-header-replaced = en-tête { $header } remplacé sur { $name }
daemon-mutate-header-set = en-tête { $header } défini sur { $name }
daemon-mutate-no-header = { $name } n'a pas d'en-tête { $header }
daemon-mutate-header-removed = en-tête { $header } retiré de { $name }
daemon-mutate-invalid-domain = domaine invalide : { $error }
daemon-mutate-domain-added = { $domain } ajouté à { $name }
daemon-mutate-not-a-domain = { $domain } n'est pas un domaine de { $name }
daemon-mutate-keep-one-domain = { $name } doit conserver au moins un domaine exact
daemon-mutate-domain-removed = { $domain } retiré de { $name }
daemon-mutate-primary-wildcard = un domaine principal doit être exact, pas un domaine générique
daemon-mutate-primary-set = le domaine principal de { $name } est { $domain }
daemon-mutate-domains-reset = domaines de { $name } réinitialisés aux valeurs par défaut
daemon-mutate-group-name-empty = le nom du groupe ne doit pas être vide
daemon-mutate-group-reserved = « { $name } » est un nom de groupe réservé
daemon-mutate-group-exists = le groupe existe déjà : { $name }
daemon-mutate-group-created = groupe { $name } créé
daemon-mutate-group-deleted = groupe { $name } supprimé
daemon-mutate-not-a-group = { $name } n'était pas un groupe
daemon-mutate-group-order-invalid = l'ordre des groupes doit être une permutation des groupes existants
daemon-mutate-groups-reordered = groupes réordonnés
daemon-mutate-no-group = aucun groupe nommé { $name }
daemon-mutate-site-grouped = { $site } ajouté à { $group }
daemon-mutate-site-ungrouped = { $site } retiré de son groupe
daemon-mutate-site-name-empty = le nom du site ne doit pas être vide
daemon-mutate-site-starred = { $site } ajouté aux favoris
daemon-mutate-site-unstarred = { $site } retiré des favoris
daemon-mutate-external-app-invalid = choix d'application invalide : { $error }
daemon-mutate-external-app-terminal-global = la préférence de terminal est globale et ne peut pas être définie par site
daemon-mutate-external-app-set = préférence { $kind } mise à jour pour { $slot }
daemon-mutate-group-renamed = groupe { $from } renommé en { $to }

## Project file (.yerd.toml) export and apply jobs (project_file.rs).

daemon-project-no-site-at = aucun site dans { $path }
daemon-project-belongs-to-site = { $path } appartient au site { $site } ; exportez plutôt ce site
daemon-project-no-site-named = aucun site nommé '{ $name }'
daemon-project-site-moved = le site { $site } ne sert plus { $path } ; exportez-le à nouveau
daemon-project-file-exists = { $path } existe déjà ; relancez `yerd init` pour l'appliquer
daemon-project-no-file = aucun { $file } dans { $path }
daemon-project-no-name = impossible de déduire un nom de site à partir de { $path } ; définissez `name` dans { $file }
daemon-project-name-busy = un site nommé « { $name } » est déjà en cours de création ou d'application
daemon-project-items-failed = { $count ->
    [one] { $count } élément n'a pas pu être appliqué
   *[other] { $count } éléments n'ont pas pu être appliqués
}
daemon-project-cancelled = annulé
daemon-project-done = terminé : { $applied } appliqué(s), { $unchanged } inchangé(s), { $warnings } avertissement(s), { $failed } en échec
daemon-project-verb-applied = appliqué
daemon-project-verb-installed = installé
daemon-project-verb-started = démarré
daemon-project-verb-unchanged = inchangé
daemon-project-skipped = { $label } : { $message } ; ignoré
daemon-project-linked = { $name } lié
daemon-project-linked-as = ce dossier est lié sous le nom { $site }, donc `name = "{ $declared }"` n'est pas appliqué
daemon-project-site = site { $name }
daemon-project-link-as-failed = lier sous le nom { $name } : { $message }
daemon-project-not-routed = { $path } a été lié mais n'est pas routé
daemon-project-kept-from-parked = { $what } (conservé depuis le site parqué)
daemon-project-web-root = racine web { $path }
daemon-project-domain = domaine { $domain }
daemon-project-header = en-tête { $name }
daemon-project-proxy-rule = règle de proxy { $prefix } -> { $target }
daemon-project-idle-timeout = délai d'inactivité { $minutes } min
daemon-project-process = processus { $name }
daemon-project-process-order = ordre des processus
daemon-project-processes-unconfirmed = { $count ->
    [one] { $count } processus de { $file } ignoré : non confirmé (exécutez yerd init dans un terminal ou appliquez depuis l'application Yerd pour vérifier les commandes)
   *[other] { $count } processus de { $file } ignorés : non confirmés (exécutez yerd init dans un terminal ou appliquez depuis l'application Yerd pour vérifier les commandes)
}
daemon-project-process-trust-failed = confiance des processus : { $message }
daemon-project-legacy-php = { $label } est une version ancienne et n'est pas installée ; exécutez `yerd install php { $version } --legacy`, puis à nouveau `yerd init`
daemon-project-install = installer { $what }
daemon-project-install-failed = installer { $what } : { $message }
daemon-project-unexpected-reply = { $what } : réponse inattendue { $reply }
daemon-project-unexpected = réponse inattendue { $reply }
daemon-project-node-pinned = { $file } fixe Node { $pinned }, qui l'emporte sur node = "{ $selector }"
daemon-project-start = démarrer { $engine }
daemon-project-start-failed = démarrer { $engine } : { $message }
daemon-project-service-mismatch = { $engine } { $current } est installé mais { $file } demande { $prefix } ; changez avec `yerd service change-version { $engine } <version>`
daemon-project-service-unavailable = aucune version de { $engine } correspondant à { $prefix } n'est disponible pour cette plateforme
daemon-project-ext-php-missing = impossible de vérifier les extensions : PHP { $php } n'est pas installé
daemon-project-ext-no-modules = impossible de vérifier les extensions : PHP { $php } n'a pas listé ses modules
daemon-project-ext = extension { $name }
daemon-project-ext-pcov = extension { $name } (CLI uniquement : lancez les tests avec `phpcover`)
daemon-project-ext-xdebug-off = l'extension xdebug est désactivée pour PHP { $php } ; activez-la avec `yerd xdebug on { $php }`
daemon-project-ext-missing = l'extension { $name } n'est pas disponible dans PHP { $php } ; ajoutez-la avec `yerd php ext add { $php } <path-to.so>`
daemon-project-https-on = HTTPS activé
daemon-project-https-off = HTTPS désactivé

## Site processes (site_processes/).

daemon-processes-stopped-early = { $name } s'est arrêté avant d'être prêt
daemon-processes-none = le site { $site } n'a aucun processus
daemon-processes-shutting-down = Yerd est en cours d'arrêt
daemon-processes-site-stopped-early = les processus de { $site } se sont arrêtés avant d'être prêts
daemon-processes-gone = les processus de { $site } ont disparu
daemon-processes-a-process = un processus
daemon-processes-still-starting = toujours en cours de démarrage après { $seconds } s ({ $running } est en cours d'exécution) ; consultez yerd processes list
daemon-processes-still-stopping = site { $site } : toujours en cours d'arrêt après { $seconds } s : { $names }
daemon-processes-runs-once = { $name } ne s'exécute qu'une fois, il n'y a donc rien à redémarrer
daemon-processes-manual-refused = { $process } est un processus manuel, les agents IA ne peuvent donc pas le démarrer ni le redémarrer. Démarrez-le vous-même depuis Yerd ou avec `yerd processes start`
daemon-processes-all-manual-refused = Tous les processus de { $site } sont manuels, les agents IA ne peuvent donc en démarrer aucun. Démarrez-les vous-même depuis Yerd ou avec `yerd processes start`
daemon-processes-busy = les processus de { $site } démarrent ou s'arrêtent ; redémarrez { $name } une fois qu'ils sont en cours d'exécution
daemon-processes-name-still-starting = { $name } est toujours en cours de démarrage après { $seconds } s ; consultez yerd processes list
daemon-processes-config-invalid = la validation de la configuration a échoué : { $error }
daemon-processes-config-save-failed = l'enregistrement de la configuration a échoué : { $error }
daemon-processes-pidfile-unreadable = { $name } n'a pas pu démarrer : son fichier PID d'une exécution précédente est illisible ({ $message }) ; rétablissez l'accès en lecture et démarrez { $name } à nouveau, et ne le supprimez qu'une fois certain que les processus de cette exécution ont disparu
daemon-processes-old-group-stuck = { $name } n'a pas pu démarrer : des processus d'une exécution précédente (groupe de processus { $pgid }) tournent encore après { $seconds } s ; arrêtez-les et démarrez { $name } à nouveau
daemon-processes-read-failed = impossible de lire { $path } : { $error }
daemon-processes-no-launch-env = aucun environnement de lancement n'est encore disponible
daemon-processes-build-failed = impossible de construire la commande : { $error }
daemon-processes-log-failed = impossible d'ouvrir le fichier journal : { $error }
daemon-processes-spawn-failed = impossible de démarrer : { $error }
daemon-processes-strays-survived = { $name } a laissé des processus qui ont survécu à SIGKILL
daemon-processes-failed = { $name } a échoué ({ $reason })
daemon-processes-run-timeout = { $name } ne s'est pas terminé en { $seconds } s
daemon-processes-not-ready = pas prêt en { $seconds } s
daemon-processes-kept-failing = { $name } échoue sans cesse
daemon-processes-restart-strays = { $name } n'a pas pu être redémarré : ses anciens processus ont survécu à SIGKILL
daemon-processes-exited = { $name } s'est terminé ({ $reason })
daemon-processes-failed-to-start = les processus du site n'ont pas pu démarrer

## Insights, dumps and Xdebug (insights.rs, dump_server.rs, xdebug.rs).

daemon-insights-site-empty = le nom du site est vide
daemon-insights-save-failed = échec de l'enregistrement de la configuration : { $error }
daemon-insights-thresholds-invalid = les seuils doivent valoir au moins 1, et le minimum de doublons au moins 2
daemon-insights-no-request = aucune requête enregistrée { $id }
daemon-insights-read-failed = échec de la lecture des Insights : { $error }
daemon-insights-read-task-failed = échec de la tâche de lecture des Insights : { $error }
daemon-insights-invalid-key = clé de problème invalide `{ $key }`
daemon-insights-clear-failed = échec de l'effacement des Insights : { $error }
daemon-insights-clear-task-failed = échec de la tâche d'effacement des Insights : { $error }
daemon-dumps-unknown-feature = fonctionnalité de dump inconnue : { $feature }
daemon-dumps-port-zero = le port du serveur de dumps doit être différent de zéro
daemon-dumps-port-bind-failed = impossible d'écouter sur le port { $port } du serveur de dumps : { $error }
daemon-xdebug-legacy = Xdebug n'est pas disponible pour l'ancienne version PHP { $version }
daemon-xdebug-not-built = Xdebug n'est pas compilé pour PHP { $version } sur { $os }/{ $arch }
daemon-xdebug-stage-timeout = délai dépassé lors du téléchargement ou du test d'Xdebug pour PHP { $version } après { $seconds } s ; rien n'a changé
daemon-xdebug-download-failed = impossible de télécharger Xdebug pour PHP { $version } : { $error }
daemon-xdebug-load-failed = Xdebug n'a pas pu être chargé dans PHP { $version } : { $error }
daemon-xdebug-shutting-down = le démon est en cours d'arrêt ; rien n'a changé
daemon-xdebug-php-missing = PHP { $version } n'est pas installé - exécutez `yerd install php { $version }`
daemon-xdebug-install-failed = impossible d'installer Xdebug pour PHP { $version } : { $error }
daemon-xdebug-library-missing = la bibliothèque Xdebug pour PHP { $version } est introuvable ; rien n'a changé, réessayez pour la télécharger à nouveau
daemon-xdebug-restart-failed = Réglages Xdebug enregistrés, mais PHP { $version } n'a pas pu redémarrer : { $error }. Recharger un site qui utilise PHP { $version } le démarre avec les nouveaux réglages, ou exécutez `yerd restart php { $version }` pour réessayer
daemon-xdebug-output-dir-failed = impossible de créer le dossier de sortie d'Xdebug { $path } : { $error }. Les fichiers de profilage, de trace et gcstats y sont écrits ; assurez-vous qu'il peut être créé en tant que dossier (par exemple en supprimant un fichier à cet emplacement), puis réessayez. Rien n'a changé
daemon-xdebug-hand-registered = un Xdebug enregistré manuellement (`{ $name }`) est chargé pour PHP { $version } ; supprimez-le d'abord avec `yerd php ext remove { $version } { $name }`

## WordPress and Laravel app sites (wordpress_*.rs, laravel_app.rs).

daemon-wp-no-site = aucun site nommé « { $site } »
daemon-wp-not-wordpress = « { $site } » n'est pas un site WordPress
daemon-wp-cli-missing = WP-CLI n'est pas installé
daemon-wp-php-missing = PHP { $version } n'est pas installé
daemon-tinker-no-site = aucun site nommé « { $site } »
daemon-tinker-empty = il n'y a aucun code à exécuter
daemon-tinker-too-large = le code dépasse { $max } Ko
daemon-tinker-not-laravel = « { $site } » n'est pas un site Laravel (aucun fichier artisan à la racine du projet)
daemon-tinker-not-installed = Tinker n'est pas installé dans « { $site } » ; exécutez `composer require laravel/tinker` dans le projet
daemon-wp-list-users-failed = impossible de lister les administrateurs WordPress : { $error }
daemon-wp-auto-login-off = la connexion automatique WordPress n'est pas activée pour « { $site } »
daemon-wp-login-unavailable = la connexion WordPress en un clic est indisponible pour cette session du démon
daemon-app-route-rules-unsupported = { $name } est un site { $framework } ; son propre serveur gère le routage, donc les règles de routage ne s'appliquent pas

## Importer les réglages d'autres outils
daemon-migrate-reason-not-in-project-file = .yerd.toml n'a pas de réglage pour cela
daemon-migrate-reason-whole-host-proxy = un proxy d'hôte complet ; l'import groupé le recrée en proxy Yerd
daemon-migrate-reason-database-not-created = Yerd déclare le service mais ne crée pas la base de données
daemon-migrate-reason-service-unsupported = Yerd ne fait pas tourner ce service
daemon-migrate-reason-runtime-unsupported = Yerd ne propose pas cet environnement d'exécution
daemon-migrate-reason-process-field-ignored = les processus Yerd n'ont pas d'équivalent pour ce champ
daemon-migrate-reason-unsafe-value = la valeur n'a pas passé un contrôle de sécurité
daemon-migrate-reason-invalid-value = la valeur n'est pas valide dans Yerd
daemon-migrate-reason-claimed = déjà utilisé par « { $by } »
daemon-migrate-reason-pin-file-wins = le fichier de version Node du projet indique une autre version, et Yerd suit ce fichier
daemon-migrate-reason-conflicting = en conflit avec un autre réglage
daemon-migrate-reason-parked-alias = un lien vers le dossier parqué « { $folder } », que Yerd sert uniquement sous son propre nom : ce nom n'est donc pas recréé
daemon-migrate-reason-unreadable = lecture impossible : { $message }
daemon-migrate-read-too-large = le fichier est trop volumineux
daemon-migrate-read-refused = le fichier est hors de son dossier ou n'est pas un fichier ordinaire
daemon-migrate-conflict-name-taken = le nom est déjà utilisé par « { $by } »
daemon-migrate-conflict-folder-missing = le dossier n'existe plus
daemon-migrate-conflict-invalid-name = le nom n'est pas un nom Yerd valide
daemon-migrate-conflict-invalid-upstream = la cible n'est pas une adresse http(s)://hôte[:port]
daemon-migrate-conflict-linked-elsewhere = un lien portant ce nom pointe vers un autre dossier
daemon-migrate-no-registry = { $tool } n'a pas de liste de sites à importer ; importez plutôt ses réglages projet par projet
daemon-migrate-source-missing = Aucune installation de { $tool } n'a été trouvée sur cette machine, ou elle n'a pas pu être lue
daemon-migrate-parked = { $path } parqué
daemon-migrate-linked = lié
daemon-migrate-skipped-conflict = ignoré : { $reason }
daemon-migrate-skipped-park-failed = ignoré : son dossier parqué n’a pas pu être enregistré
daemon-migrate-has-project-file = possède déjà un { $file }, laissé tel quel
daemon-migrate-proxy-added = proxy ajouté vers { $url }
daemon-migrate-done = terminé : { $sites } site(s) et { $proxies } proxy(s) importés, { $warnings } avertissement(s), { $failed } échec(s)
