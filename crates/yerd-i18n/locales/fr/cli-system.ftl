### yerd CLI update, uninstall and elevate output (keys: cli-system-*).

## Shared step outcomes

cli-system-step-ok = ok
cli-system-step-failed = échec
cli-system-step-skipped = ignoré (non configuré)
cli-system-step-failed-exit = échec (code de sortie { $code })
cli-system-step-failed-signal = échec (interrompu par un signal)
cli-system-helper-exited = yerd-helper s'est terminé avec le code { $code }
cli-system-helper-killed = yerd-helper a été interrompu par un signal
cli-system-helper-exit-short = code de sortie de yerd-helper : { $code }
cli-system-helper-killed-short = yerd-helper a été interrompu

## yerd update --yes

cli-system-update-verification-failed = la vérification de la mise à jour a échoué : { $error }
cli-system-update-unknown-kind = type d'artefact préparé inconnu reçu du démon
cli-system-update-applied-restarting = mise à jour appliquée ; Yerd redémarre
cli-system-update-failed = la mise à jour a échoué : { $error }
cli-system-update-kind-headless-daemon = ce yerd appartient à une autre installation que le démon (une installation sans interface) ; exécutez plutôt `yerd update --yes` depuis l'installation sans interface
cli-system-update-kind-desktop-daemon = ce yerd est une installation sans interface, mais le démon appartient à l'application de bureau ; utilisez plutôt le système de mise à jour de l'application de bureau
cli-system-update-daemon-restart-reported = le redémarrage du démon a signalé : { $error } (il peut redémarrer automatiquement)
cli-system-update-applied-daemon-restarted = mise à jour appliquée ; le démon a redémarré sur la nouvelle version
cli-system-update-applied-daemon-stopped = mise à jour appliquée ; le démon n'est pas en cours d'exécution et utilisera la nouvelle version à son prochain démarrage
cli-system-update-installed-restart-failed = la mise à jour est installée, mais le redémarrage du démon a échoué : { $error }. Exécutez `yerd restart daemon` pour charger la nouvelle version
cli-system-update-daemon-dir-mismatch = le démon en cours d'exécution provient de { $daemon_dir }, une autre installation que ce yerd ({ $own_dir }) ; exécutez plutôt `yerd update --yes` depuis cette installation. Rien n'a été modifié
cli-system-update-service-dir-mismatch = le service du démon exécute { $yerdd }, issu d'une autre installation que ce yerd ({ $dir }) ; exécutez plutôt `yerd update --yes` depuis cette installation. Rien n'a été modifié
cli-system-update-port-capability-reset = la mise à jour a réinitialisé la capacité de port de yerdd ; pour écouter à nouveau sur 80/443, exécutez `sudo { $dir }/yerd elevate ports`, puis `{ $dir }/yerd restart daemon`
cli-system-update-no-boot-id = le démon n'a pas indiqué d'identifiant de démarrage, le redémarrage ne peut donc pas être confirmé
cli-system-update-not-in-applications = Yerd doit se trouver dans /Applications pour se mettre à jour (il est actuellement dans { $path }) ; déplacez-le d'abord
cli-system-update-dir-not-writable = { $path } n'est pas accessible en écriture pour vous ; la mise à jour avec élévation n'est pas encore prise en charge, réinstallez depuis le .dmg
cli-system-update-not-package-install = { $path } n'est pas une installation par paquet (attendue sous /usr/bin) ; refus d'installer un paquet système depuis cet emplacement. S'il s'agit d'une installation sans interface, réinstallez-la avec le script d'installation
cli-system-update-in-progress = une autre mise à jour de { $path } est en cours ; rien n'a été modifié
cli-system-update-pkexec-failed = l'installation privilégiée (pkexec) a échoué ou a été annulée

## yerd uninstall

cli-system-uninstall-unix-only = `yerd uninstall` (complet) n'est pris en charge que sous Unix (macOS/Linux)
cli-system-uninstall-aborted = annulé — rien n'a été modifié.
cli-system-uninstall-daemon-job-failed = impossible de supprimer la tâche du démon sans interface : { $error }. Rien d'autre n'a été supprimé ; corrigez ce problème puis relancez `yerd uninstall`
cli-system-uninstall-residue-system-changes = modifications système de `yerd elevate` (confiance de l'AC, résolveur DNS, ports) — voir les étapes manuelles affichées plus haut
cli-system-uninstall-removed-path-entry = entrée PATH supprimée de { $path }
cli-system-uninstall-removed = supprimé : { $path }
cli-system-uninstall-removed-symlink = lien symbolique supprimé : { $path }
cli-system-uninstall-no-passwd-entry = impossible de déterminer l'utilisateur appelant (uid { $uid }) — aucune entrée passwd
cli-system-uninstall-no-home = impossible de déterminer votre répertoire personnel ($HOME n'est pas défini)
cli-system-uninstall-no-helper = impossible de trouver yerd-helper pour annuler les modifications système : { $error }
cli-system-uninstall-step-remove-ca = retrait de l'AC du magasin de confiance système
cli-system-uninstall-step-remove-resolver = suppression de l'entrée du résolveur DNS *.{ $tld }
cli-system-uninstall-resolver-scan-failed = impossible de lister les fichiers de résolveur de Yerd, seul le résolveur du TLD configuré a donc été supprimé : { $error }
cli-system-uninstall-step-remove-forwarder = suppression du redirecteur de ports
cli-system-uninstall-step-remove-lan-forwarder = suppression du redirecteur de ports LAN
cli-system-uninstall-step-remove-daemon-job = suppression de la tâche du démon sans interface
cli-system-uninstall-residue-ca-unknown = une AC yerd peut subsister dans le magasin de confiance système (son certificat n'était pas sur le disque pour l'identifier) — supprimez-la manuellement : { $hint }
cli-system-uninstall-system-job-refusal = le démon est enregistré comme tâche launchd système ; exécutez `sudo { $yerd } uninstall`
cli-system-uninstall-linger-note = remarque : le linger est resté activé pour { $user } ; désactivez-le avec `sudo loginctl disable-linger { $user }` si rien d'autre n'en a besoin
cli-system-uninstall-residue-user-service = arrêt et désactivation du service utilisateur yerd ({ $error })
cli-system-uninstall-residue-deb = binaires installés au niveau système (installation .deb) — supprimez-les avec : sudo apt purge yerd
cli-system-uninstall-residue-system-binaries = binaires dans un chemin système — supprimez-les avec votre gestionnaire de paquets
cli-system-uninstall-needs-confirmation = désinstallation refusée sans confirmation — relancez avec --yes pour continuer en mode non interactif.
cli-system-uninstall-confirm-prompt = Désinstaller yerd ? Tapez « oui » pour confirmer :
cli-system-uninstall-header = Ceci va désinstaller yerd pour l'utilisateur '{ $user }'. Seront supprimés :
cli-system-uninstall-item-config = configuration : { $path }
cli-system-uninstall-item-data = données :       { $path }  (certificats, versions de PHP installées, outils, téléchargements)
cli-system-uninstall-item-cache = cache :         { $path }
cli-system-uninstall-item-path-entry = l'entrée PATH de yerd dans les fichiers de démarrage de votre shell
cli-system-uninstall-item-service = le service du démon yerd et les binaires yerd / yerdd / yerd-helper / yerd-forward
cli-system-uninstall-item-system = les modifications système de `yerd elevate` (confiance de l'AC, résolveur DNS, ports)
cli-system-uninstall-ca-hint-macos = ouvrez Trousseau d'accès → Système et supprimez le certificat 'Yerd Local CA'
cli-system-uninstall-ca-hint-linux = retirez l'AC de yerd de vos ancres de confiance, puis exécutez `sudo update-ca-certificates --fresh` (ou `update-ca-trust`)
cli-system-uninstall-warning-not-root = ATTENTION : exécution sans les droits root (sudo).
cli-system-uninstall-warning-body =
    Les modifications système de `yerd elevate` nécessitent root pour être annulées, et elles
    NE POURRONT PAS être annulées une fois yerd désinstallé (le binaire aura disparu).
    Elles resteront en place. Annulez et relancez avec `sudo yerd uninstall`,
    ou supprimez-les manuellement ensuite :
cli-system-uninstall-manual-ca = confiance de l'AC : { $hint }
cli-system-uninstall-ca-fingerprint = empreinte SHA-256 de l'AC yerd : { $fingerprint }
cli-system-uninstall-manual-ports-linux = ports : l'autorisation setcap disparaît automatiquement à la suppression de yerdd
cli-system-uninstall-done = yerd a été désinstallé.
cli-system-uninstall-done-with-leftovers = yerd a été désinstallé, avec quelques restes à traiter manuellement :
cli-system-uninstall-open-new-terminal = Ouvrez un nouveau terminal pour que la modification du PATH prenne effet.

## yerd elevate

cli-system-elevate-unix-only = elevate n'est pris en charge que sous Unix (macOS/Linux)
cli-system-elevate-needs-root = elevate doit être exécuté en root — essayez : sudo yerd elevate
cli-system-elevate-failed = échec : { $error }
cli-system-elevate-browser-trust = Confiance des navigateurs (Brave / Chrome / Firefox)
cli-system-elevate-certutil-missing = certutil introuvable - les navigateurs n'ont pas été mis à jour.
cli-system-elevate-certutil-install = installez-le, puis relancez `sudo yerd elevate trust` :
cli-system-elevate-browser-removed = retiré de { $succeeded }/{ $attempted } { $attempted ->
        [one] magasin
       *[other] magasins
    } de navigateur.
cli-system-elevate-browser-none = aucun magasin de certificats de navigateur trouvé pour l'instant - lancez votre navigateur une fois, puis relancez `sudo yerd elevate trust`.
cli-system-elevate-browser-trusted = approuvé dans { $succeeded }/{ $attempted } { $attempted ->
        [one] magasin
       *[other] magasins
    } de navigateur.
cli-system-elevate-browser-unexpected = réponse inattendue lors de la mise à jour de la confiance des navigateurs : { $response }
cli-system-elevate-browser-unreachable = impossible de joindre le démon pour mettre à jour la confiance des navigateurs (est-il en cours d'exécution ?).
cli-system-elevate-caps-not-dropped = les capacités ne peuvent pas être retirées automatiquement.
cli-system-elevate-caps-manual = lancez manuellement si vous le souhaitez : sudo setcap -r { $yerdd }
cli-system-elevate-restart-for-ports = redémarrez le démon yerd (avec votre utilisateur) pour que 80/443 prennent effet.
cli-system-elevate-setcap-reset-note = remarque : les mises à jour de paquets réinitialisent setcap — relancez alors `elevate ports`.
cli-system-elevate-forwarder-live = le redirecteur de ports est actif ; aucun redémarrage du démon n'est nécessaire.
cli-system-elevate-redirects-drop-port = les redirections HTTP→HTTPS des sites sécurisés n'incluront plus le port :{ $port } d'ici quelques secondes.
cli-system-elevate-forwarder-not-reaching = installé, mais les ports 80/443 n'atteignent pas encore Yerd ; si un autre serveur web (Apache, nginx, Valet) occupe 80/443, arrêtez-le et relancez `sudo yerd elevate ports` ; voir `yerd doctor`
cli-system-elevate-lan-forwarder-live = le redirecteur de ports LAN est actif ; les autres appareils peuvent joindre 80/443 sur { $ip }.
cli-system-elevate-your-lan-ip = votre IP LAN
cli-system-elevate-provided = already provided by the system configuration
cli-system-elevate-skipped-unsupported = ignoré (non pris en charge sur cet hôte)
cli-system-elevate-linux-resolver-needs = La configuration du résolveur sous Linux nécessite systemd-resolved, ou NetworkManager avec dnsmasq et nmcli installés.
cli-system-elevate-helper-exited = yerd-helper s'est terminé avec le statut { $code }
cli-system-elevate-helper-signal = yerd-helper a été interrompu par un signal
cli-system-elevate-dns-health-unknown = impossible de vérifier l'état DNS de Yerd avant l'élévation du résolveur : { $error }
cli-system-elevate-dns-unbound = Yerd ne sert pas le DNS car il n'a pas pu écouter sur le port { $port } — libérez ce port ou modifiez dns_port, puis redémarrez Yerd avant d'élever le résolveur
cli-system-elevate-ports-no-revert = les ports ne peuvent pas être rétablis
cli-system-elevate-no-web-ports-fallback = Yerd ne sert encore aucun port web (il n'a pas pu les ouvrir) — définissez des ports de repli fonctionnels et redémarrez avant l'élévation
cli-system-elevate-lan-no-revert = lan ne nécessite aucun retour arrière sous Linux (setcap reste ; exécutez `yerd lan disable`)
cli-system-elevate-no-web-ports = Yerd ne sert encore aucun port web — définissez des ports fonctionnels et redémarrez avant l'élévation
cli-system-elevate-lan-ip-unknown = IP LAN inconnue — exécutez d'abord `yerd lan enable` (et vérifiez `yerd lan status`)
cli-system-elevate-ports-remedy = redémarrez-le (`yerd restart daemon`) pour qu'il écoute sur ses ports sans privilèges, puis relancez `sudo yerd elevate ports` ; si le mode LAN est actif, relancez aussi `sudo yerd elevate lan`
cli-system-elevate-lan-remedy = redémarrez-le (`yerd restart daemon`) pour qu'il écoute sur ses ports sans privilèges, puis relancez `sudo yerd elevate lan` (et `sudo yerd elevate ports` si la redirection de l'hôte n'a pas été actualisée depuis le redémarrage)
cli-system-elevate-needs-user-account = exécutez elevate via sudo (ou l'application) depuis votre compte utilisateur
cli-system-elevate-declined-trust = yerd-helper a refusé : il n'a pas voulu supprimer un certificat dont il ne pouvait pas confirmer qu'il appartient à yerd (ou la saisie n'a pas passé la validation)
cli-system-elevate-declined = yerd-helper a refusé : la requête n'a pas passé la validation (voir son message ci-dessus)
cli-system-elevate-legacy-ports-removed = l'ancienne redirection de ports pf a été supprimée ; exécutez `sudo yerd elevate ports` pour rétablir 80/443 sur ce Mac
cli-system-elevate-legacy-lan-removed = l'ancienne redirection LAN pf a été supprimée ; exécutez `sudo yerd elevate lan` pour rétablir l'accès LAN sur 80/443
cli-system-elevate-privileged-port-held = le démon occupe directement un port privilégié (http { $http }, https { $https }) ; { $remedy }
cli-system-elevate-describe-trust = approbation de l'AC locale dans le magasin système
cli-system-elevate-describe-untrust = retrait de l'AC locale du magasin système
cli-system-elevate-describe-resolver = routage de *.{ $tld } → { $addr }
cli-system-elevate-describe-resolver-restore = restauration de votre précédent résolveur *.{ $tld } (ou suppression de la route de yerd si aucune sauvegarde n'existe)
cli-system-elevate-describe-resolver-remove = suppression de la route *.{ $tld }
cli-system-elevate-describe-setcap = attribution de cap_net_bind_service à yerdd
cli-system-elevate-describe-noop = (aucune action)
cli-system-elevate-describe-forwarder = installation du redirecteur de ports launchd 80→{ $http }, 443→{ $https }
cli-system-elevate-describe-forwarder-remove = suppression du redirecteur de ports
cli-system-elevate-describe-lan-setcap = attribution de cap_net_bind_service à yerdd (comme pour ports)
cli-system-elevate-describe-lan-forwarder = installation du redirecteur de ports LAN launchd 80→{ $http }, 443→{ $https }
cli-system-elevate-describe-lan-forwarder-remove = suppression du redirecteur de ports LAN
cli-system-elevate-start-daemon-first = démarrez d'abord le démon yerd, puis relancez
cli-system-elevate-no-current-exe = impossible de déterminer l'exécutable courant : { $error }
cli-system-elevate-exe-no-parent = l'exécutable courant n'a pas de dossier parent
cli-system-elevate-stat-failed = impossible de lire les métadonnées de { $path } : { $error }
cli-system-elevate-run-failed = impossible d'exécuter { $path } : { $error }
cli-system-elevate-not-owned = { $path } n'appartient pas à l'uid { $uid } ; confiance refusée
cli-system-elevate-world-writable = { $path } est modifiable par le groupe ou par tous ; confiance refusée

cli-system-tld-needs-root = changer le TLD modifie les réglages DNS du système et doit être exécuté en root, essayez : sudo yerd tld set <nom>
cli-system-tld-reset-needs-root = changer le TLD modifie les réglages DNS du système et doit être exécuté en root, essayez : sudo yerd tld reset
cli-system-tld-invalid = « { $tld } » n'est pas un TLD valide : utilisez un seul libellé composé de lettres, de chiffres et de tirets
cli-system-tld-public = .{ $tld } est un domaine de premier niveau public ; choisissez un nom privé comme yerd
cli-system-tld-reserved = .{ $tld } est un nom à usage spécial que les navigateurs et les résolveurs ne traitent pas comme un TLD normal ; choisissez un autre nom
cli-system-tld-numeric = .{ $tld } ressemble à un nombre : les navigateurs liraient les noms de sites comme des adresses IP ; choisissez un nom avec des lettres
cli-system-tld-punycode = .{ $tld } est un nom IDNA (xn--), que Yerd ne prend pas en charge ; choisissez un nom simple comme yerd
cli-system-tld-checking = vérification que Yerd peut passer à .{ $tld }
cli-system-tld-install = acheminement de *.{ $tld } vers le serveur DNS de Yerd ({ $addr })
cli-system-tld-uninstall = suppression du résolveur pour *.{ $tld }
cli-system-tld-commit = passage de Yerd à .{ $tld } et redémarrage
cli-system-tld-done = Yerd sert désormais les sites sur *.{ $tld }. Lancez `yerd doctor` pour vérifier la résolution des noms.
cli-system-tld-restart-unconfirmed = Yerd est passé à .{ $tld } mais son redémarrage n'a pas été confirmé ({ $cause }) ; lancez `yerd doctor`
cli-system-tld-outcome-unknown = le démon a cessé de répondre après le changement, on ne sait donc pas si le TLD a changé ; lancez `yerd doctor`
cli-system-tld-rolling-back = retour à .{ $tld }
cli-system-tld-rolled-back = rien n'a changé : Yerd sert toujours .{ $tld }
cli-system-tld-rollback-incomplete = le retour en arrière n'a pas abouti entièrement ; lancez `yerd doctor`, puis `sudo yerd elevate resolver`
cli-system-tld-busy = un autre changement de TLD est déjà en cours ; attendez qu'il se termine, puis réessayez
cli-system-tld-lock-failed = impossible de prendre le verrou de changement de TLD { $path } : { $error }
cli-system-tld-lock-unsafe = refus d'utiliser le verrou de changement de TLD { $path } : ce n'est pas un fichier ordinaire appartenant à root
cli-system-tld-interrupted = interruption : finalisation ou annulation du changement de TLD en cours, veuillez patienter
cli-system-tld-stage-timeout = le démon n'a pas répondu dans les { $seconds } secondes
cli-system-tld-already-switched = le démon sert déjà .{ $tld }, rien n'est donc annulé
