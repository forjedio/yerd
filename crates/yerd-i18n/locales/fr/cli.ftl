### yerd CLI output (keys: cli-*).

cli-language-current = Langue : { $name } ({ $code })
cli-language-set = Langue définie sur { $name } ({ $code }).

cli-prompt-hint-default-yes = O/n
cli-prompt-hint-default-no = o/N

## Client errors (error.rs)

cli-error-daemon-not-running = le démon n'est pas en cours d'exécution : démarrez `yerdd` ({ $cause })
cli-error-ipc = ipc : { $cause }
cli-error-platform = plateforme : { $cause }
cli-error-fingerprint = empreinte de l'AC invalide : 64 caractères hexadécimaux en minuscules attendus

## Top-level dispatch (lib.rs, main.rs)

cli-main-runtime-failed = impossible de créer le runtime tokio : { $cause }
cli-lib-unix-only = { $command } n'est disponible que sur macOS et Linux
cli-lib-service-saved = enregistré - redémarrez pour appliquer : yerd service restart { $service }
cli-lib-update-channel-preview = affichage du canal { $channel } ; votre préférence enregistrée est inchangée - ajoutez --yes pour changer
cli-lib-unexpected-response = réponse inattendue : { $response }
cli-lib-unexpected-status-response = réponse inattendue à Status : { $response }
cli-lib-unexpected-daemon-response = réponse inattendue du démon
cli-lib-restart-timeout = délai dépassé en attendant le redémarrage du démon
cli-lib-lan-enable-restart-unconfirmed = l'activation du LAN a été enregistrée, mais le redémarrage du démon n'a pas pu être confirmé : { $cause }
cli-lib-lan-disable-restart-unconfirmed = la désactivation du LAN a été enregistrée, mais le redémarrage du démon n'a pas pu être confirmé : { $cause }
cli-lib-lan-restart-manually = redémarrez-le manuellement pour que le changement prenne effet.
cli-lib-lan-enabled = Exposition LAN activée et démon redémarré.
cli-lib-lan-next-macos = Ensuite : installez la redirection LAN (une seule fois, nécessite root) :
cli-lib-lan-next-macos-ports = (cela nécessite aussi `sudo yerd elevate ports` — lancez-le d'abord si ce n'est pas déjà fait).
cli-lib-lan-next-linux =
    Assurez-vous que `sudo yerd elevate ports` a été exécuté pour que Yerd écoute sur 80/443, et ouvrez
    80/443/1053 à votre LAN dans le pare-feu de l'hôte (voir `yerd lan status`).
cli-lib-lan-provision = Puis configurez un appareil avec :  yerd remote-setup
cli-lib-lan-check = Vérifiez l'exposition à tout moment avec :  yerd lan status
cli-lib-lan-disabled = Exposition LAN désactivée et démon redémarré (les écouteurs sont revenus sur loopback).
cli-lib-lan-forwarder-remove = Le redirecteur de ports LAN de macOS est un état privilégié distinct — supprimez-le avec :
cli-lib-lan-forwarder-residual = Tant que ce n'est pas fait, `yerd lan status` le signalera comme résiduel.
cli-lib-lan-status-off = Exposition LAN : DÉSACTIVÉE (les sites sont servis uniquement sur loopback).
cli-lib-lan-status-enable-hint = Activez-la avec :  yerd lan enable
cli-lib-lan-status-residual-note = Remarque : si vous avez déjà lancé `sudo yerd elevate lan`, supprimez le redirecteur LAN résiduel avec `sudo yerd unelevate lan`.
cli-lib-lan-status-on = Exposition LAN : ACTIVÉE (configurée).
cli-lib-lan-status-address = {"  "}Adresse LAN :      { $ip }
cli-lib-lan-status-address-unknown = {"  "}Adresse LAN :      <échec de la détection — les réponses se replient sur loopback>
cli-lib-lan-status-bootstrap-listening = {"  "}Amorçage :         à l'écoute (exécutez `yerd remote-setup` pour configurer un appareil)
cli-lib-lan-status-bootstrap-unbound = {"  "}Amorçage :         PAS à l'écoute (port occupé ? vérifiez `lan_setup_port`)
cli-lib-lan-status-macos-redirect = {"  "}Redirection macOS : exécutez `sudo yerd elevate lan` (et `elevate ports`) si 80/443 ne sont pas encore joignables depuis le LAN.
cli-lib-lan-status-linux-firewall = {"  "}Linux :            assurez-vous que `sudo yerd elevate ports` est appliqué et que le pare-feu de l'hôte autorise depuis votre LAN les ports TCP 80/443, le port 1053 (UDP et TCP), le port de configuration à distance (`lan_setup_port`, TCP 7073 par défaut) et les ports des sites ouverts (TCP 7400-7599).

## Sites ouverts sur le réseau local (lan_cmd.rs)

cli-lan-open-url = { $site } est ouvert sur le réseau local à { $url }
cli-lan-open-scan = Scannez ce code avec un téléphone connecté au même réseau :
cli-lan-open-inactive = { $site } a le port LAN { $port }, mais il n'est pas encore servi : le mode LAN est désactivé, ou l'adresse locale de cet ordinateur est introuvable. Exécutez `yerd lan status` pour savoir lequel.
cli-lan-open-unbound = { $site } a le port LAN { $port }, mais ce port n'a pas pu être ouvert. Libérez-le, puis relancez `yerd lan open { $site }`.
cli-lan-closed = { $site } n'est plus servi sur le réseau local.
cli-lan-status-sites = {"  "}Sites ouverts :
cli-lan-status-sites-none = {"  "}Sites ouverts :    aucun (ouvrez-en un avec `yerd lan open <site>`)
cli-lan-status-site-idle = {"    "}{ $site }  port { $port } (pas servi pour le moment)
cli-lan-warning-env-url = Attention : { $key } dans .env pointe vers un hôte .{ $tld }, donc les liens ou les ressources construits à partir de cette valeur ne se chargeront pas sur l'appareil.
cli-lan-warning-vite = Remarque : le site utilise Vite, dont le serveur de développement reste sur cette machine ; le rechargement à chaud n'atteindra donc pas l'appareil. Arrêtez le serveur de développement (`npm run dev`) et lancez `npm run build` pour servir les ressources compilées.
cli-lib-update-json-unsupported = --json n'est pas pris en charge avec `update --yes` (application) ; utilisez-le avec la simple vérification `yerd update`
cli-lib-update-channel-set = canal de mise à jour défini sur { $channel }
cli-lib-unexpected-setting-channel = réponse inattendue lors du choix du canal de mise à jour
cli-lib-unexpected-checking-updates = réponse inattendue lors de la recherche de mises à jour
cli-lib-unexpected-staging-update = réponse inattendue lors de la préparation de la mise à jour
cli-lib-unexpected-starting-install = réponse inattendue au lancement de l'installation
cli-lib-unexpected-polling-install = réponse inattendue pendant le suivi de l'installation
cli-lib-unexpected-starting-login = réponse inattendue au lancement de la connexion
cli-lib-unexpected-polling-login = réponse inattendue pendant le suivi de la connexion
cli-lib-update-stable-unknown = inconnue
cli-lib-update-prerelease-force = vous utilisez la préversion { $current } (en avance sur la stable { $stable }) ; la rétrogradation automatique n'est pas encore prise en charge - réinstallez la version stable manuellement
cli-lib-update-prerelease = préversion { $current }, en avance sur la stable { $stable } - aucun changement (utilisez --force pour forcer une rétrogradation dès que ce sera pris en charge)
cli-lib-update-up-to-date = déjà à jour ({ $current })
cli-lib-update-unverified = impossible de vérifier les informations de mise à jour : les données du serveur de mise à jour ne correspondaient pas à leur signature. Réessayez dans quelques minutes.
cli-lib-update-the-update = la mise à jour
cli-lib-update-downloading = téléchargement et vérification de { $target }…
cli-lib-update-applier-failed = la tâche d'application a échoué : { $cause }
cli-lib-install-cancelled = installation annulée
cli-tinker-no-site-here = le dossier courant n'est dans aucun site Yerd ; indiquez le site, par ex. `yerd tinker my-app -e 'User::count()'`
cli-tinker-read-stdin-failed = impossible de lire le code depuis stdin : { $error }
cli-tinker-cancelling = annulation de l'exécution (appuyez de nouveau sur Ctrl-C pour ne plus attendre)
cli-tinker-cancelled = exécution annulée
cli-tinker-unexpected = réponse inattendue du daemon
cli-open-unknown-site = aucun site nommé « { $site } ». Exécutez `yerd sites` pour voir les sites enregistrés
cli-open-no-site-here = le dossier courant n'est dans aucun site Yerd ; indiquez le site, par ex. `yerd edit my-app`
cli-open-opened = { $site } ouvert dans { $app }
cli-open-opened-system-editor = { $site } ouvert avec l'application par défaut du système
cli-open-opened-system-terminal = { $site } ouvert dans le terminal par défaut
cli-open-system-default = l'application par défaut du système
cli-open-fell-back = { $missing } n'est pas installé, { $app } a donc été utilisé à la place ; choisissez une autre application dans les Réglages
cli-open-unexpected = réponse inattendue du daemon
cli-lib-login-cancelled = connexion annulée
cli-lib-backup-unreadable = impossible de lire le fichier de sauvegarde { $path } : { $cause }
cli-lib-backup-not-file = impossible de lire le fichier de sauvegarde { $path } : ce n'est pas un fichier
cli-lib-db-restore-needs-yes = remplacement de la base de données refusé sans confirmation ; relancez avec --yes pour continuer en mode non interactif
cli-lib-db-restore-confirm = Remplacer la base de données { $name } ? Si elle existe, son état actuel est d'abord enregistré dans un instantané, puis elle est supprimée et recréée avant la restauration. Tapez « oui » pour confirmer :
cli-lib-db-restore-confirm-no-snapshot = Remplacer la base de données { $name } ? Elle est supprimée puis recréée avant la restauration, sans instantané de son état actuel. Tapez « oui » pour confirmer :
cli-lib-db-drop-needs-yes = suppression de la base de données refusée sans confirmation ; relancez avec --yes pour continuer en mode non interactif
cli-lib-db-drop-confirm = Supprimer la base de données { $name } ? Cette action est irréversible. Tapez « oui » pour confirmer :
cli-lib-db-snapshot-delete-needs-yes = suppression de l'instantané refusée sans confirmation ; relancez avec --yes pour continuer en mode non interactif
cli-lib-db-snapshot-delete-confirm = Supprimer l'instantané { $id } de la base de données { $name } ? Cette action est irréversible. Tapez « oui » pour confirmer :
cli-lib-s3-drop-bucket-needs-yes = suppression du bucket refusée sans confirmation ; relancez avec --yes pour continuer en mode non interactif
cli-lib-s3-drop-bucket-confirm = Supprimer le bucket { $name } et tous les objets qu'il contient ? Cette action est irréversible. Tapez « oui » pour confirmer :
cli-lib-db-snapshot-keep-saved = enregistré - { $count } instantané(s) sans nom conservé(s) par base de données à partir du prochain instantané
cli-lib-path-unresolvable = impossible de résoudre { $path } : { $cause }
cli-lib-cwd-unresolvable = impossible de résoudre le répertoire courant : { $cause }
cli-lib-creating-app = Création de { $name } dans { $path }
cli-lib-link-no-name = impossible de déduire un nom de site à partir de '{ $path }' ; exécutez `yerd link <name> { $path }` pour en définir un explicitement
cli-lib-doctor-daemon-down-title = Le démon n'est pas en cours d'exécution
cli-lib-doctor-daemon-down-detail = Impossible de joindre le démon yerd via son socket IPC.
cli-lib-doctor-daemon-down-remedy = démarrez le démon : yerdd
cli-lib-php-path-hint = → assurez-vous que { $path } est dans votre PATH pour la commande `php`
cli-lib-php-path-provides = {"  "}(fournit aussi `php<ver>` et `phpcover`/`php<ver>cover` pour la couverture pcov)
cli-lib-php-path-shadowed = {"  "}remarque : `php` pointe actuellement vers { $existing } - placez { $path } plus tôt dans le PATH pour le remplacer

## Site scoping and secrets (site_scope.rs, secret.rs)

cli-scope-daemon-unavailable = impossible de joindre le démon yerd pour vérifier une version de PHP propre au site — utilisation de la version globale par défaut
cli-secret-stdin-unreadable = impossible de lire le jeton depuis l'entrée standard : { $cause }
cli-secret-missing = aucun jeton fourni - passez-le en argument ou sur l'entrée standard
