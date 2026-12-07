### Daemon (yerdd) tools messages (keys: daemon-*).

daemon-tools-error-download = échec du téléchargement : { $detail }
daemon-tools-error-integrity = échec de la vérification d'intégrité : { $detail }
daemon-tools-error-unpack = échec de l'extraction : { $detail }
daemon-tools-error-unsupported-host = { $tool } n'est pas disponible pour cette plateforme
daemon-tools-error-needs-php = { $tool } (nécessite une version de PHP installée) n'est pas disponible pour cette plateforme
daemon-tools-error-needs-composer = { $tool } (installez d'abord Composer) n'est pas disponible pour cette plateforme
daemon-tools-error-unknown = outil inconnu { $id }

daemon-tools-installing = Installation de { $tool }…
daemon-tools-installed = { $tool } installé
daemon-tools-install-error = Erreur : { $error }
daemon-tools-fetching-release = Récupération des informations de version de { $tool }…
daemon-tools-downloading = Téléchargement de { $asset }…
daemon-tools-installed-version = { $tool } { $version } installé
daemon-tools-extracting = Extraction…

daemon-tools-node-resolving = Résolution de Node { $selector }
daemon-tools-node-downloading = Téléchargement de { $asset }
daemon-tools-node-verifying = Vérification du SHA-256
daemon-tools-node-unpacking = Extraction

daemon-tools-rustup-no-home = impossible de déterminer votre répertoire personnel
daemon-tools-rustup-updating = Mise à jour de la chaîne d'outils Rust stable avec { $rustup }…
daemon-tools-rustup-init-missing = rustup-init s'est terminé mais { $path } est introuvable
daemon-tools-rustup-downloading-init = Téléchargement de rustup-init…
daemon-tools-rustup-verifying = Vérification…
daemon-tools-rustup-running-init = Exécution de rustup-init (stable, profil par défaut)…

daemon-tools-go-missing = Go n'est pas installé. Laravel Go nécessite Go { $min } ou une version plus récente : exécutez `yerd install tool go`, ou cliquez sur Installer dans la carte Go de l'onglet Outils de Yerd.
daemon-tools-go-path-unknown = Yerd n'a pas pu lire le PATH de votre shell de connexion, il ne peut donc pas savoir quel Go le site utilisera. Laravel Go nécessite { $min } ou une version plus récente ; `yerd install tool go` en installe un qui passe toujours en premier.
daemon-tools-go-version-unknown = Yerd n'a pas pu lire la version du Go situé à { $path }. Laravel Go nécessite { $min } ou une version plus récente ; si le site ne démarre pas, exécutez `yerd install tool go`.
daemon-tools-go-managed-too-old = Le Go { $version } de Yerd est antérieur à { $min }, la version requise par Laravel Go. Exécutez `yerd install tool go` pour le mettre à jour (ou utilisez Mettre à jour sur la ligne Go de l'onglet Outils de Yerd dès qu'une mise à jour y apparaît).
daemon-tools-go-external-too-old = Go { $version } est installé à { $path }, mais { $min } ou une version plus récente est requis. Exécutez `yerd install tool go`, ou cliquez sur Installer Go dans la carte Go de l'onglet Outils de Yerd ; le Go de Yerd passe avant lui dans le PATH.
daemon-tools-go-create-fix = cliquez sur Installer Go dans Nouveau site ou dans Outils, ou exécutez `yerd install tool go`.
daemon-tools-go-create-missing = Go n'est pas installé. Laravel Go nécessite Go { $min } ou une version plus récente : cliquez sur Installer Go dans Nouveau site ou dans la carte Go de l'onglet Outils, ou exécutez `yerd install tool go`.
daemon-tools-go-create-path-unknown = Yerd n'a pas pu lire le PATH de votre shell de connexion pour trouver Go. Laravel Go nécessite { $min } ou une version plus récente : { $fix }
daemon-tools-go-create-version-unknown = Yerd n'a pas pu lire la version du Go situé à { $path }. Laravel Go nécessite { $min } ou une version plus récente : { $fix }
daemon-tools-go-create-managed-too-old = Go { $version } est installé, mais { $min } ou une version plus récente est requis : cliquez sur Mettre à jour Go dans Nouveau site, utilisez Mettre à jour sur la ligne Go de l'onglet Outils de Yerd, ou exécutez `yerd install tool go`.
daemon-tools-go-create-external-too-old = Go { $version } est installé à { $path }, mais { $min } ou une version plus récente est requis : cliquez sur Installer Go dans Nouveau site ou dans Outils (le Go de Yerd passe avant lui dans le PATH), ou exécutez `yerd install tool go`.

daemon-tools-laravel-cli-version-mismatch = le Laravel CLI téléchargé indique la version { $reported }, { $version } était attendue
daemon-tools-laravel-cli-install-failed = impossible d'installer le Laravel CLI : { $error }
daemon-tools-laravel-cli-go-fix = cliquez sur Mettre à jour Laravel CLI dans Nouveau site, ou exécutez `yerd install tool laravel-cli` (ou utilisez Mettre à jour sur la ligne Laravel CLI de l'onglet Outils de Yerd dès qu'une mise à jour y apparaît).
daemon-tools-laravel-cli-too-old = Laravel CLI { $version } est installé, mais Laravel Go nécessite { $min } ou une version plus récente : { $fix }
daemon-tools-laravel-cli-version-unknown = Yerd n'a pas pu lire la version du Laravel CLI. Laravel Go nécessite { $min } ou une version plus récente : { $fix }
