### Desktop app tray, native menus and window titles (keys: desktop-*).

desktop-tray-open = Ouvrir Yerd
desktop-tray-update-yerd = Mettre à jour Yerd
desktop-tray-update-php = Mettre à jour PHP
desktop-tray-update-node = Mettre à jour Node
desktop-tray-daemon-running = ● Démon actif
desktop-tray-daemon-stopped = ○ Démon arrêté
desktop-tray-check-updates = Rechercher des mises à jour
desktop-tray-start-daemon = Démarrer le démon
desktop-tray-restart-daemon = Redémarrer le démon
desktop-tray-stop-daemon = Arrêter le démon
desktop-tray-default-php = PHP par défaut :
desktop-tray-new-laravel-site = Nouveau site Laravel…
desktop-tray-link-site = Lier un site
desktop-tray-park-directory = Parquer un dossier
desktop-tray-jump-to-site = Aller à un site…
desktop-tray-mail = E-mails
desktop-tray-mail-unread = E-mails ({ $count })
desktop-tray-mail-unread-many = E-mails (99+)
desktop-tray-dumps = Dumps
desktop-tray-sites = Sites
desktop-tray-services = Services
desktop-tray-about = À propos
desktop-tray-quit = Quitter Yerd
desktop-tray-starting = Démarrage…
desktop-tray-restarting = Redémarrage…
desktop-tray-stopping = Arrêt…

desktop-menu-file = Fichier
desktop-menu-edit = Édition
desktop-menu-view = Présentation
desktop-menu-window = Fenêtre
desktop-menu-close = Fermer
desktop-menu-minimize = Placer dans le Dock
desktop-menu-zoom = Réduire/agrandir
desktop-menu-about = À propos de { $app }
desktop-menu-services = Services
desktop-menu-hide = Masquer { $app }
desktop-menu-hide-others = Masquer les autres
desktop-menu-quit = Quitter { $app }
desktop-menu-undo = Annuler
desktop-menu-redo = Rétablir
desktop-menu-cut = Couper
desktop-menu-copy = Copier
desktop-menu-paste = Coller
desktop-menu-select-all = Tout sélectionner
desktop-menu-fullscreen = Activer/désactiver le mode plein écran

desktop-window-dumps = Dumps Yerd
desktop-window-mails = E-mails

## Daemon start diagnostics hints (one actionable line each).

desktop-hint-pending-approval = Autorisez Yerd dans Réglages Système → Ouverture ; la connexion se fera automatiquement.
desktop-hint-translocated = Yerd s'exécute depuis un emplacement temporaire. Déplacez Yerd.app dans votre dossier Applications, puis réessayez.
desktop-hint-yerdd-missing = Le démon intégré (yerdd) est introuvable. Réinstallez Yerd.
desktop-hint-dns-port = Un autre service occupe le port DNS. Modifiez `dns_port` dans yerd.toml ou arrêtez le résolveur en conflit.
desktop-hint-already-running = Un autre démon Yerd est déjà en cours d'exécution.
desktop-hint-older-daemon = Le démon en arrière-plan exécute une ancienne version de Yerd et ne peut pas lire la configuration actuelle ; sa mise à jour n'est peut-être pas terminée. Réenregistrez-le (désactivez puis réactivez l'élément d'ouverture du démon dans Réglages) ou supprimez les anciennes copies de Yerd.app.
desktop-hint-detached-spawn = systemd --user n'a pas été détecté dans cette session : le démon a été lancé en mode détaché et ne démarrera pas à l'ouverture de session.
desktop-hint-start-error = Erreur de démarrage : { $error }
