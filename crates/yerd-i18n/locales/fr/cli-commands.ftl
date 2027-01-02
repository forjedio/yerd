### yerd CLI daemon, init and processes commands (keys: cli-commands-*).

## yerd daemon

cli-commands-daemon-unsupported-os = `yerd daemon` n'est pris en charge que sur macOS et Linux
cli-commands-daemon-install-unsupported-os = `yerd daemon install` n'est pris en charge que sur macOS et Linux
cli-commands-daemon-start-unsupported-os = `yerd daemon start` n'est pris en charge que sur macOS et Linux
cli-commands-daemon-package-install = ce yerd appartient à l'application de bureau, qui gère elle-même le démon ; `yerd daemon install` est réservé aux installations sans interface
cli-commands-daemon-linux-install-as-root = exécutez `yerd daemon install` avec votre propre utilisateur, pas avec sudo : la commande enregistre un service utilisateur systemd
cli-commands-daemon-systemd-unsafe-path = { $path } contient un espace ou l'un des caractères % $ " ' \, que ExecStart= de systemd réécrirait ; réinstallez dans un chemin simple (définissez YERD_INSTALL_DIR pour le script d'installation) puis réessayez
cli-commands-daemon-linux-desktop-installed = l'application de bureau est installée ({ $path }) et gère le démon ; désinstallez d'abord l'une des deux installations
cli-commands-daemon-unit-other-install = { $unit } exécute déjà { $exec }, issu d'une autre installation de Yerd (l'application de bureau ?) ; désinstallez d'abord cette installation
cli-commands-daemon-unit-foreign = { $unit } existe mais n'a pas été écrit par Yerd ; supprimez-le puis réessayez
cli-commands-daemon-no-user-manager = aucun gestionnaire systemd --user n'est joignable pour cet utilisateur, le démon ne peut donc pas être enregistré ; ouvrez une session complète (ou activez linger) puis réessayez. Le démon en cours d'exécution n'a pas été touché
cli-commands-daemon-unit-not-writable = { $error } ; le démon en cours d'exécution n'a pas été touché
cli-commands-daemon-install-needs-root =
    enregistrer le démon pour qu'il démarre au boot nécessite les droits root. Exécutez :
    {"  "}sudo { $yerd } daemon install
cli-commands-daemon-install-needs-sudo-uid = exécutez `yerd daemon install` via sudo depuis le compte sous lequel le démon doit tourner
cli-commands-daemon-macos-desktop-installed = l'application de bureau est installée (Yerd.app dans /Applications ou ~/Applications) et gère le démon ; désinstallez d'abord l'une des deux installations
cli-commands-daemon-macos-desktop-agent = le démon de l'application de bureau est enregistré auprès de launchd pour cet utilisateur ; désinstallez d'abord l'application de bureau
cli-commands-daemon-job-other-account = la tâche du démon est enregistrée pour un autre compte ({ $user }, qui exécute { $yerdd }) ; désinstallez d'abord cette installation
cli-commands-daemon-hand-started-running = un démon que vous avez lancé manuellement est en cours d'exécution ; exécutez d'abord `yerd daemon stop` (avec votre utilisateur, sans sudo)
cli-commands-daemon-job-other-install = la tâche du démon enregistrée exécute { $yerdd } en tant que { $user }, pas cette installation ; démarrez-la avec le yerd de cette installation, ou réenregistrez-la avec `sudo <this yerd> daemon install`
cli-commands-daemon-job-unreadable = le plist de la tâche du démon enregistrée ne peut pas être lu comme un plist écrit par Yerd ; réenregistrez-la avec `sudo <this yerd> daemon install`
cli-commands-daemon-job-not-registered = aucune tâche de démon sans interface n'est enregistrée ; exécutez d'abord `sudo { $yerd } daemon install`
cli-commands-daemon-start-needs-sudo-uid = exécutez `yerd daemon start` via sudo depuis le compte sous lequel tourne le démon
cli-commands-daemon-run-as-user = exécutez `yerd daemon { $verb }` avec votre utilisateur, sans sudo : le démon tourne sous votre utilisateur
cli-commands-daemon-start-needs-root =
    le démon est une tâche système launchd, son démarrage nécessite donc les droits root. Exécutez :
    {"  "}sudo { $yerd } daemon start
cli-commands-daemon-linger-hint =
    linger est désactivé, le démon ne tourne donc que lorsque vous êtes connecté. Pour le démarrer au boot sans session ouverte, exécutez :
    {"  "}sudo loginctl enable-linger { $user }
cli-commands-daemon-stopped = démon arrêté
cli-commands-daemon-still-running = le démon tourne toujours après la demande d'arrêt
cli-commands-daemon-no-unit-dir = impossible de déterminer le répertoire des unités utilisateur systemd ($HOME n'est pas défini)
cli-commands-daemon-cannot-read = impossible de lire { $path } : { $error }
cli-commands-daemon-yerdd-missing = { $path } est introuvable ; réinstallez avec le script d'installation
cli-commands-daemon-old-did-not-exit = l'ancien démon ne s'est pas arrêté ; arrêtez-le puis réessayez
cli-commands-daemon-register-failed = l'enregistrement du démon a échoué : { $error }
cli-commands-daemon-register-failed-not-restarted = l'enregistrement du démon a échoué : { $error } ; le démon n'a pas pu être redémarré : { $restart }
cli-commands-daemon-system-unit-other-yerdd = { $unit } exécute { $exec }, et non le { $yerdd } de cette installation : `yerd update` ici ne mettra donc pas à jour le démon en cours d'exécution
cli-commands-daemon-registered-systemd = service utilisateur systemd `yerd` enregistré ({ $unit }), qui exécute { $yerdd }
cli-commands-daemon-running = le démon est en cours d'exécution
cli-commands-daemon-linger-on = linger est activé, il démarre donc au boot sans connexion
cli-commands-daemon-start-failed = le démarrage du démon a échoué : { $error }
cli-commands-daemon-started = démon démarré
cli-commands-daemon-registered-launchd = tâche système launchd { $label } enregistrée ({ $plist }) ; le démon tourne en tant que { $user } et démarre au boot
cli-commands-daemon-already-running = le démon est déjà en cours d'exécution
cli-commands-daemon-no-parent-dir = { $path } n'a pas de répertoire parent
cli-commands-daemon-cannot-create = impossible de créer { $path } : { $error }
cli-commands-daemon-cannot-write = impossible d'écrire { $path } : { $error }
cli-commands-daemon-cannot-write-to = impossible d'écrire dans { $path } : { $error }
cli-commands-daemon-helper-failed = yerd-helper n'a pas pu enregistrer la tâche du démon (code de sortie { $code })
cli-commands-daemon-helper-signalled = yerd-helper a été tué par un signal

## yerd init

cli-commands-init-answer-yes-or-no = veuillez répondre o ou n
cli-commands-init-no-cwd = impossible de déterminer le répertoire courant : { $error }
cli-commands-init-aborted = interrompu ({ $error })
cli-commands-init-applying = Application de { $file }
cli-commands-init-no-file = aucun { $file } ici - exécutez `yerd init` dans un terminal pour en créer un
cli-commands-init-nothing-written = Rien n'a été écrit.
cli-commands-init-exported = Réglages de { $site } exportés dans { $file }
cli-commands-init-export-no-site = aucun site ne sert ce dossier, il n'y a donc rien à exporter - exécutez d'abord `yerd link` ou `yerd init` ici
cli-commands-init-unexpected-reading = réponse inattendue lors de la lecture de { $file }
cli-commands-init-processes-intro =
    { $count ->
        [one] { $file } définit { $count } commande que Yerd exécutera pour ce site sous votre utilisateur :
       *[other] { $file } définit { $count } commandes que Yerd exécutera pour ce site sous votre utilisateur :
    }
cli-commands-init-site-root = la racine du site
cli-commands-init-process-line = { $name } ({ $kind }, { $mode }, dans { $cwd })
cli-commands-init-allow-processes = Autoriser l'exécution de ces commandes pour ce site ?
cli-commands-init-node-pin-note = { $file } fixe Node { $selector } ; cette valeur l'emporte sur une version de Node définie ici.
cli-commands-init-ask-site-name = Nom du site
cli-commands-init-invalid-site-name = { $name } n'est pas un nom de site valide
cli-commands-init-ask-php = Version de PHP
cli-commands-init-ask-https = Servir en HTTPS ?
cli-commands-init-ask-node = Version de Node (vide = non gérée, `{ $clear }` efface)
cli-commands-init-ask-services = Services (liste séparée par des virgules de moteur[@version], par ex. mysql@8.4, redis)
cli-commands-init-ask-domains = Domaines supplémentaires sans le TLD (liste séparée par des virgules, par ex. admin.acme, *.acme)
cli-commands-init-ask-extensions = Extensions PHP requises (liste séparée par des virgules, par ex. redis, imagick)
cli-commands-init-confirm-write = Écrire { $file } et l'appliquer ?
cli-commands-init-domain-has-tld = { $domain } se termine déjà par .{ $tld } ; saisissez-le sans le TLD
cli-commands-init-service-listed-twice = { $engine } apparaît deux fois
cli-commands-init-unexpected-starting =
    { $what ->
        [apply] réponse inattendue au démarrage de l'application du fichier
       *[other] réponse inattendue au démarrage de la création
    }
cli-commands-init-unexpected-polling =
    { $what ->
        [apply] réponse inattendue lors du suivi de l'application du fichier
       *[other] réponse inattendue lors du suivi de la création
    }
cli-commands-init-job-cancelled =
    { $what ->
        [apply] application du fichier annulée
       *[other] création annulée
    }
cli-commands-init-cancelling =
    { $what ->
        [apply] annulation de l'application du fichier (Ctrl-C à nouveau pour cesser d'attendre)
       *[other] annulation de la création (Ctrl-C à nouveau pour cesser d'attendre)
    }
cli-commands-init-cancel-failed =
    { $what ->
        [apply] impossible d'annuler l'application du fichier : { $problem }
       *[other] impossible d'annuler la création : { $problem }
    }
cli-commands-init-unexpected-response = réponse inattendue

## yerd processes

cli-commands-processes-must-be-positive = doit être supérieur à zéro
cli-commands-processes-not-a-count = { $value } n'est ni un nombre entier ni `default`
cli-commands-processes-not-a-switch = { $value } n'est pas on, off ou default
cli-commands-processes-not-a-readiness = { $value } n'est pas tcp:<port>, file:<path>, delay:<secs> ou default
cli-commands-processes-tcp-port-zero = le port tcp doit être supérieur à zéro
cli-commands-processes-not-a-tcp-port = { $value } n'est pas un port TCP
cli-commands-processes-file-needs-path = file: nécessite un chemin
cli-commands-processes-delay-zero = le délai doit être supérieur à zéro
cli-commands-processes-not-seconds = { $value } n'est pas un nombre de secondes
cli-commands-processes-not-a-signal = { $value } n'est pas term, int ou quit
cli-commands-processes-not-a-field = { $value } ne fait pas partie de : { $fields }
cli-commands-processes-nothing-to-change = rien à modifier : passez au moins une option (voir yerd processes edit --help)
cli-commands-processes-invalid-name = nom de processus { $name } invalide : { $error }
cli-commands-processes-invalid-process = processus invalide : { $error }
cli-commands-processes-no-such-process = le site { $site } n'a aucun processus nommé { $name }
cli-commands-processes-none-for-site = aucun processus configuré pour { $site }
cli-commands-processes-none = aucun processus configuré
cli-commands-processes-origin-site = site
cli-commands-processes-origin-default = par défaut
cli-commands-processes-on = activé
cli-commands-processes-off = désactivé
cli-commands-processes-site-header = { $site } : { $phase }, délai d'inactivité { $minutes } min ({ $idle_origin }), réveil tunnel/LAN { $wake } ({ $wake_origin })
cli-commands-processes-error = erreur : { $error }
cli-commands-processes-none-defined = aucun processus défini
cli-commands-processes-col-name = NOM
cli-commands-processes-col-kind = TYPE
cli-commands-processes-col-mode = MODE
cli-commands-processes-col-state = ÉTAT
cli-commands-processes-col-pid = PID
cli-commands-processes-col-command = COMMANDE
cli-commands-processes-detail-ready = prêt : { $ready }
cli-commands-processes-detail-cwd = répertoire : { $cwd }
cli-commands-processes-detail-stop = arrêt : { $signal } puis kill après { $secs } s
cli-commands-processes-detail-restarts = redémarrages : { $count }
cli-commands-processes-detail-exit-code = code de sortie : { $code }
cli-commands-processes-phase-cold = à froid
cli-commands-processes-phase-warming-up = en préparation
cli-commands-processes-phase-ready = prêt
cli-commands-processes-phase-failed = en échec
cli-commands-processes-phase-stopping = en cours d'arrêt
cli-commands-processes-state-stopped = arrêté
cli-commands-processes-state-starting = en démarrage
cli-commands-processes-state-running = en cours
cli-commands-processes-state-exited = terminé
cli-commands-processes-state-failed = en échec
cli-commands-processes-state-stopping = en cours d'arrêt
cli-commands-processes-defaults-title = Valeurs par défaut des processus de site :
cli-commands-processes-built-in = (valeur intégrée)
cli-commands-processes-built-in-was = (valeur intégrée : { $value })
cli-commands-processes-no-log-output = aucune sortie de journal
cli-commands-processes-starting = démarrage des processus de { $site } ; attente jusqu'à ce qu'ils soient prêts...
cli-commands-processes-restarting = redémarrage de { $name } pour { $site } ; attente jusqu'à ce qu'il soit prêt...

cli-commands-adminer-open-failed = impossible d'ouvrir votre navigateur ({ $error }) ; ouvrez vous-même l'URL ci-dessus dans les 30 secondes
cli-commands-adminer-domain-in-use = utilisé par { $owner }, Adminer n'y est donc pas servi ; changez-le avec `yerd adminer domain <domaine>`
cli-commands-adminer-domain-set = Adminer répond désormais sur { $domain }
cli-commands-adminer-domain-saved = Domaine enregistré : Adminer répondra sur { $domain } une fois installé

## Importer les réglages d'autres outils
cli-commands-link-import-hint = { $path } contient des réglages de { $tools }. Exécutez `yerd init` dans ce dossier pour les importer.
cli-commands-park-import-hint = { $count } projets ici ont des réglages de { $tools }.
cli-commands-park-import-bulk = `yerd migrate { $tool }` importe tous les sites que { $name } connaît sur cette machine. Pour n'importer qu'un projet, exécutez `yerd init` dans son dossier.
cli-commands-park-import-each = Exécutez `yerd init` dans chaque dossier de projet pour l'importer.
cli-commands-init-no-file-detected = aucun { $file } ici, mais ce dossier contient des réglages de { $tools } - exécutez `yerd init` dans un terminal pour les importer, ou `yerd migrate <outil>` pour importer tous les sites que connaît un outil
cli-commands-init-import-found = Ce dossier contient des réglages de { $tools }.
cli-commands-init-import-pick = Importer depuis quel outil ?
cli-commands-init-import-pick-invalid = Saisissez un nombre entre 1 et { $count }.
cli-commands-init-import-preview = Ils seraient écrits dans { $file } ainsi :
cli-commands-init-import-confirm = Importer ces réglages ? (non lance l'assistant)
cli-commands-migrate-unexpected = réponse inattendue à la demande de plan d'import
cli-commands-migrate-not-found = Aucune installation de { $tool } trouvée sur cette machine.
cli-commands-migrate-unreadable = Une installation de { $tool } a été trouvée sur cette machine mais n'a pas pu être lue :
cli-commands-migrate-parked-heading = Dossiers parqués :
cli-commands-migrate-already-parked = déjà parqué
cli-commands-migrate-sites-heading = Sites :
cli-commands-migrate-proxies-heading = Proxys :
cli-commands-migrate-notes-heading = Non importé :
cli-commands-migrate-not-imported = non importé :
cli-commands-migrate-action-link = sera lié
cli-commands-migrate-action-already = déjà un site Yerd
cli-commands-migrate-action-parked = servi depuis son dossier parqué
cli-commands-migrate-writes = écrit { $file }
cli-commands-migrate-has-file = possède déjà { $file }, laissé tel quel
cli-commands-migrate-applies-file = possède un { $file }, il sera appliqué
cli-commands-migrate-skipped = ignoré : { $reason }
cli-commands-migrate-https = HTTPS
cli-commands-migrate-nothing = Rien à importer.
cli-commands-migrate-confirm = Importer { $sites } site(s), { $parked } dossier(s) parqué(s) et { $proxies } proxy(s) ?
cli-commands-migrate-processes-intro = { $count } site(s) déclarent des processus. Yerd exécute ces commandes pour vous :
cli-commands-migrate-allow-processes = Autoriser l'exécution de ces commandes ?
cli-commands-migrate-declined = Rien n'a été importé.
cli-commands-migrate-dry-run = Simulation : rien n'a été modifié. Exécutez `yerd migrate { $tool }` dans un terminal pour confirmer, ou ajoutez `--yes` pour importer sans confirmation.
cli-commands-worktree-needs-value = { $flag } needs a value
cli-commands-worktree-no-site = the current directory is not inside a site; name one with `--site`
cli-commands-worktree-isolate-share = `share` does not isolate the database; use `yerd worktree db share`
cli-commands-worktree-ready = { $path } is ready.
cli-commands-worktree-none = No worktrees.
cli-commands-worktree-col-parent = PARENT
cli-commands-worktree-col-branch = BRANCH
cli-commands-worktree-col-database = DATABASE
cli-commands-worktree-col-path = PATH
cli-commands-worktree-kept = Kept database { $database } (branch { $branch }); add the branch again with `--db reuse` to use it.
cli-commands-worktree-removed = Removed the worktree. Its branch was kept.
cli-commands-worktree-database-kept = Kept the database { $database }.
cli-commands-worktree-database-dropped = Dropped the database { $database }.
cli-commands-worktree-ask-database = Use the kept database (reuse), start it over and lose its data (reset), or use the main site's (share)?
cli-commands-worktree-ask-remove = Remove { $path }? Any SQLite database file in the folder is deleted too.
cli-commands-worktree-ask-drop = Also drop the database { $database }?
cli-commands-worktree-ask-discard = Discard the uncommitted changes and remove it anyway?
