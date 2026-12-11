### yerd CLI path, node, exec and multi-call shims (keys: cli-shims-*).

cli-shims-dirs-unresolved = impossible de déterminer les répertoires de yerd : { $error }
cli-shims-path-bin-dir-fallback = le répertoire bin de yerd
cli-shims-path-unsupported-platform = `yerd path` n'est pas encore pris en charge sur cette plateforme. Ajoutez { $hint } au PATH manuellement
cli-shims-path-shell-undetected = impossible de détecter votre shell depuis $SHELL. Ajoutez ceci au fichier de démarrage de votre shell :
cli-shims-path-home-unset = $HOME n'est pas défini
cli-shims-path-added-after-tool = { $dir } a été ajouté à votre PATH. Ouvrez un nouveau terminal pour utiliser les outils installés.
cli-shims-path-file-changed = le fichier a changé sur le disque depuis sa lecture
cli-shims-path-already-configured = PATH déjà configuré, rien à faire.
cli-shims-path-no-block = aucun bloc PATH de yerd trouvé, rien à supprimer.
cli-shims-path-added-to = Ajouté à { $file }
cli-shims-path-removed-from = Supprimé de { $file }
cli-shims-path-dirs-joiner = {" "}et{" "}
cli-shims-path-now-on-path = { $count ->
    [one] { $dirs } est désormais dans le PATH des nouveaux shells. Ouvrez un nouveau terminal ou exécutez :
   *[other] { $dirs } sont désormais dans le PATH des nouveaux shells. Ouvrez un nouveau terminal ou exécutez :
}
cli-shims-path-open-new-terminal = Ouvrez un nouveau terminal pour que la modification prenne effet.
cli-shims-node-daemon-unreachable = impossible de joindre le démon yerd pour déterminer le projet Node. Est-il en cours d'exécution ?
cli-shims-node-no-site = aucun site nommé « { $name } ». Exécutez `yerd sites`
cli-shims-node-missing-tool = { $tool } géré introuvable à { $path }. Réinstallez Node { $version }
cli-shims-node-exec-failed = échec de l'exécution de { $tool } géré : { $error }
cli-shims-node-list-default = { $version } (par défaut)
cli-shims-composer-missing = Composer n'est pas installé. Installez-le depuis la page Outils (ou exécutez `yerd install tool composer`)
cli-shims-no-supported-default-php = Aucune version PHP par défaut prise en charge. Les anciennes versions (7.4 / 8.0 / 8.1) ne peuvent pas être la version par défaut : installez une version prise en charge (par exemple `yerd install php 8.4`) ou appelez explicitement une ancienne version, par exemple `php7.4`.
cli-shims-no-php-installed = aucun PHP installé. Exécutez `yerd install php <version>`
cli-shims-exec-no-site = aucun site nommé « { $name } ». Exécutez `yerd sites` pour voir les sites enregistrés
cli-shims-exec-daemon-unreachable = impossible de joindre le démon yerd pour rechercher ce site. Est-il en cours d'exécution ?
cli-shims-exec-pinned-php-missing = ce site est fixé sur PHP { $version }, qui n'est pas installé. Exécutez `yerd install php { $version }`
cli-shims-exec-resolution-failed = la tâche de résolution de PHP a échoué : { $error }
cli-shims-php-binary-missing = binaire PHP introuvable à { $path } ({ $error }). Réinstallez avec `yerd install php`
cli-shims-exec-failed = échec de l'exécution de { $path } : { $error }
cli-shims-debug-missing-cli-ini = Le php.ini CLI de Yerd est manquant. Si Yerd est en cours d'exécution, redémarrez-le (`yerd restart daemon`, ou quittez et rouvrez l'application) ; sinon, démarrez Yerd (ouvrez l'application ou démarrez son service en arrière-plan). Attendez la fin du démarrage, puis réessayez
cli-shims-debug-php-binary-missing = binaire PHP introuvable à { $path } ({ $error }). Réinstallez avec `yerd install php { $version }`
cli-shims-debug-not-downloaded = Xdebug n'est pas encore téléchargé pour PHP { $version }. Exécutez `yerd xdebug on { $version }` une fois. Cela active aussi le débogage web et redémarre le pool de cette version ; exécutez ensuite `yerd xdebug off { $version }` si vous ne voulez que la CLI (le téléchargement est conservé)
cli-shims-debug-not-built = Xdebug n'est pas compilé pour PHP { $version } sur cette plateforme
cli-shims-debug-read-cli-ini-failed = impossible de lire le php.ini CLI de Yerd { $path } : { $error }
cli-shims-debug-already-loaded-named = Xdebug est déjà chargé pour PHP { $version } par une extension enregistrée manuellement. Supprimez-la avec `yerd php ext remove { $version } { $name }` ou utilisez `php` tout court
cli-shims-debug-already-loaded = Xdebug est déjà chargé pour PHP { $version } par une extension enregistrée manuellement. Supprimez-la avec `yerd php ext remove { $version } <name>` (voir `yerd php ext list`) ou utilisez `php` tout court
cli-shims-debug-unsafe-ini-path = impossible de charger Xdebug : { $path } ne peut pas servir de valeur ini en toute sécurité (le chemin doit être en UTF-8 valide, sans caractères de contrôle). Déplacez le répertoire de données de Yerd vers un chemin qui n'en contient pas
cli-shims-write-failed = impossible d'écrire { $path } : { $error }
cli-shims-debug-legacy = Xdebug n'est pas compilé pour l'ancienne version PHP { $version } (< 8.2). Utilisez une version PHP prise en charge.
cli-shims-debug-php-not-installed = PHP { $version } n'est pas installé. Exécutez `yerd install php { $version }`
cli-shims-php-binary-missing-version = binaire PHP introuvable à { $path } ({ $error }). Réinstallez avec `yerd install php { $version }`
cli-shims-cover-pcov-legacy = pcov n'est pas compilé pour l'ancienne version PHP { $version } (< 8.2), qui n'est plus prise en charge : la couverture de code n'y est donc jamais disponible
cli-shims-cover-pcov-missing = pcov n'est pas installé pour PHP { $version }. Réinstallez PHP ou attendez la fin du téléchargement en arrière-plan
cli-shims-cover-read-cli-ini-failed = impossible de lire le php.ini CLI de Yerd : { $error }
cli-shims-cover-unsafe-ini-path = impossible d'activer pcov : { $path } ne peut pas servir de valeur ini en toute sécurité (pas de caractères de contrôle, de `;` ni de `#`, et le chemin doit être en UTF-8 valide). Déplacez le répertoire de données de Yerd vers un chemin qui n'en contient pas
cli-shims-cover-legacy = la couverture de code n'est pas disponible pour PHP { $version } : pcov n'est pas compilé pour les anciennes versions qui ne sont plus prises en charge (< 8.2). Utilisez une version PHP prise en charge.
cli-shims-php-not-installed = PHP { $version } n'est pas installé. Exécutez `yerd install php { $version }`
cli-shims-cli-cover-ignored = YERD_COVER=1 ignoré ({ $reason }) ; exécution sans couverture de code
cli-shims-laravel-missing = l'installateur Laravel n'est pas installé. Installez-le depuis la page Outils (ou exécutez `yerd install tool laravel`)
cli-shims-wp-cli-missing = WP-CLI n'est pas installé. Installez-le depuis la page Outils (ou exécutez `yerd install tool wp-cli`)
cli-shims-wp-prepend-unavailable = impossible d'écrire l'assistant de lancement de WP-CLI ({ $error }) ; les sous-commandes qui relancent WP-CLI peuvent échouer. Mettez WP-CLI à jour vers la 3.0 ou ultérieure pour l'éviter
cli-shims-tool-not-installed = { $tool } n'est pas installé
cli-shims-tool-no-node-default = aucune version de Node par défaut n'est définie
cli-shims-tool-config-too-new = yerd.toml a été écrit par une version plus récente de Yerd (schéma de configuration v{ $found }, ce yerd lit la v{ $current }) ; mettez à jour Yerd pour que sa CLI corresponde au démon
cli-shims-tool-config-unreadable = impossible de lire yerd.toml : { $error }
cli-shims-tool-unavailable = { $name } n'est pas disponible ({ $error }). Réinstallez-le depuis la page Outils
cli-shims-tool-exec-failed = échec de l'exécution de { $path } ({ $error }). Réinstallez { $name } depuis la page Outils
cli-shims-service-not-installed = { $service } n'est pas installé. Exécutez `yerd service install { $id } <version>` (voir `yerd service available`)
cli-shims-service-client-missing = `{ $name }` n'est pas inclus dans la version { $service } { $version } installée
