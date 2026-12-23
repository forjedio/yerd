### yerd CLI response rendering in map.rs (keys: cli-map-*).

## Usage errors

cli-map-php-legacy-not-default = PHP { $version } est une ancienne version qui n'est plus prise en charge et ne peut pas devenir la version globale par défaut (`yerd use`). Elle peut toujours servir des sites individuels (`yerd use <site> { $version }`) et s'exécuter via `php{ $version }`.
cli-map-use-default-needs-site = `--default` retire l'épinglage PHP d'un site : `yerd use <site> --default`. Pour définir PHP { $version } comme version globale par défaut, exécutez `yerd use { $version }`.
cli-map-php-legacy-needs-flag = PHP { $version } est une ancienne version qui n'est plus prise en charge. Elle peut contenir des failles de sécurité non corrigées, n'a ni couverture de code (phpcover) ni yerd-dumps, et ne peut pas être définie par défaut. Relancez avec `--legacy` pour l'installer quand même : `yerd install php { $version } --legacy`.
cli-map-tool-version-node-only = seul Node accepte un sélecteur de version d'outil
cli-map-node-exact-version = une version exacte de Node installée était attendue (par ex. 22.12.0), valeur reçue : { $version }
cli-map-update-php-no-flags = --yes/--edge/--stable/--force s'appliquent à `yerd update` (sans sous-commande) ; `yerd update php` n'en accepte aucun
cli-map-service-no-overrides = { $service } ne prend pas en charge les surcharges de configuration
cli-map-managed-by-yerd = { $key } est géré par Yerd : { $hint }
cli-map-proxy-edit-missing-url = URL cible manquante pour la règle { $site }{ $prefix } : utilisation : yerd proxy edit <site> <prefix> <url>
cli-map-invalid-prefix = préfixe de chemin { $prefix } invalide : il doit commencer par '/'
cli-map-invalid-domain = domaine { $domain } invalide : { $reason }
cli-map-domain-empty = il ne doit pas être vide
cli-map-domain-needs-tld = il doit s'agir d'un domaine complet, TLD compris
cli-map-domain-empty-label = il contient un libellé vide
cli-map-domain-wildcard-leftmost = '*' n'est autorisé que comme libellé le plus à gauche
cli-map-domain-bad-chars = les libellés ne peuvent contenir que [a-z0-9-] (ou un '*' initial)
cli-map-token-required = jeton requis
cli-map-no-token-action = cette action de tunnel ne prend pas de jeton
cli-map-invalid-php-version = version PHP { $input } invalide : { $error }
cli-map-ext-path-utf8 = le chemin de l'extension doit être en UTF-8 valide
cli-map-unknown-php-setting = réglage PHP { $setting } inconnu ; réglages pris en charge : { $supported }
cli-map-invalid-site-name = nom de site { $name } invalide : { $error }
cli-map-invalid-target-name = nom de site ou de proxy { $name } invalide : { $error }

## Tunnels and secrets

cli-map-cleanup-unknown = un lien rapide Cloudflare a peut-être été démarré et être encore public - vérifiez `yerd tunnel status` et arrêtez-le avec `yerd tunnel stop <site> --provider cloudflare`
cli-map-unsupported-provider = Le démon Yerd en cours d'exécution ne prend pas encore en charge le partage via { $provider } - redémarrez Yerd et réessayez
cli-map-cleanup-failed = { $site } est peut-être encore public via son lien rapide Cloudflare - arrêtez-le avec `yerd tunnel stop { $site } --provider cloudflare`
cli-map-prompt-ngrok-token = Collez votre authtoken ngrok :{ " " }
cli-map-prompt-zrok-token = Collez le jeton de votre compte zrok :{ " " }

## Service notes

cli-map-meilisearch-note = les index Meilisearch ne sont pas transférés d'une version à l'autre ; reconstruisez-les avec Laravel Scout (scout:sync-index-settings et scout:import). Les données de la version précédente sont conservées jusqu'à uninstall --purge.
cli-map-release-line-note = { $name } { $new } utilise son propre répertoire de données (vide sauf si vous avez déjà exécuté { $new }) ; vos données { $old } restent dans data-{ $old } et reviennent si vous repassez à { $old }.
cli-map-service-updated = { $service } a été mis à jour vers le dernier correctif de sa branche de version

## Shared words

cli-map-unknown = inconnu
cli-map-yes = oui
cli-map-no = non
cli-map-not-installed = non installé
cli-map-default-tag = (par défaut)
cli-map-default-suffix = { $value } (par défaut)
cli-map-installed-suffix = { $value } (installé)
cli-map-primary-suffix = { $domain } (principal)
cli-map-apex-shadowed-by = apex masqué par { $by }
cli-map-managed-by = (géré par { $service })
cli-map-state-running = en cours
cli-map-state-stopped = arrêté
cli-map-state-failed = en échec

## Table column headings

cli-map-col-name = NOM
cli-map-col-kind = TYPE
cli-map-col-php = PHP
cli-map-col-secure = SÉCURISÉ
cli-map-col-served = SERVI
cli-map-col-docroot = RACINE
cli-map-col-front-ctrl = CONTRÔLEUR
cli-map-col-domain = DOMAINE
cli-map-col-wordpress = WORDPRESS
cli-map-col-id = ID
cli-map-col-from = DE
cli-map-col-subject = OBJET
cli-map-col-service = SERVICE
cli-map-col-state = ÉTAT
cli-map-col-port = PORT
cli-map-col-version = VERSION
cli-map-col-enabled = ACTIVÉ
cli-map-col-installed = INSTALLÉ
cli-map-col-update = MISE À JOUR
cli-map-col-available = DISPONIBLE
cli-map-col-tool = OUTIL
cli-map-col-status = STATUT
cli-map-col-commands = COMMANDES
cli-map-col-location = EMPLACEMENT
cli-map-col-site = SITE
cli-map-col-provider = FOURNISSEUR
cli-map-col-url = URL
cli-map-col-binary = BINAIRE
cli-map-col-settings = RÉGLAGES
cli-map-col-exposed-site = SITE EXPOSÉ
cli-map-col-hostname = NOM D'HÔTE
cli-map-col-created = CRÉÉ
cli-map-col-size = TAILLE

## Network

cli-map-network-mode = mode : { $mode }
cli-map-network-manual = manuel : http { $http } / https { $https }
cli-map-network-same-as-http = identique à http
cli-map-network-in-use = utilisé : http { $http } / https { $https } (source : { $source })
cli-map-network-direct = direct
cli-map-network-bypass = contournement : { $list }
cli-map-network-in-use-direct = utilisé : direct (aucun proxy)
cli-map-network-your-bypass = vos entrées de contournement : { $list }
cli-map-network-via = via { $via } ({ $source })
cli-map-network-request-failed = la requête a échoué

## Sites and domains

cli-map-domains-no-site = aucun site nommé { $name } (les domaines d'un proxy sont listés par `yerd proxy list`)
cli-map-domains-none = Aucun site pour l'instant.
cli-map-sites-none = aucun site
cli-map-site-parked = parqué
cli-map-site-linked = lié
cli-map-site-direct = direct
cli-map-parked-none = aucun dossier parqué

## Self-update

cli-map-update-current = Actuelle :
cli-map-update-latest-stable = Dernière stable :
cli-map-update-latest-edge = Dernière edge :
cli-map-update-channel = Canal :
cli-map-update-status = Statut :
cli-map-update-source = Source :
cli-map-update-available = mise à jour disponible : { $version }
cli-map-update-up-to-date-prerelease = à jour (sur une préversion en avance sur stable)
cli-map-update-up-to-date = à jour
cli-map-update-source-cached = en cache (hors ligne - dernières valeurs connues)
cli-map-update-source-live = en direct
cli-map-update-source-unverified = en cache (signature du manifeste de mise à jour invalide - dernières valeurs connues)

## Node

cli-map-node-none = aucune version de Node installée
cli-map-node-installed = versions de Node installées :

## Generic replies

cli-map-no-log-output = aucune sortie de journal
cli-map-no-overrides = aucune surcharge
cli-map-no-databases = aucune base de données
cli-map-no-snapshots = aucun instantané
cli-map-snapshot-keep = conservation des { $count } instantané(s) sans nom les plus récents par base de données ; les instantanés nommés ne sont jamais supprimés
cli-map-db-job-snapshot = instantané
cli-map-db-job-restore = restauration
cli-map-db-job-import = importation
cli-map-no-buckets = aucun bucket
cli-map-bucket-stats = { $objects } { $objects ->
        [one] objet
       *[other] objets
    }, { $size } ({ $bytes } { $bytes ->
        [one] octet
       *[other] octets
    })
cli-map-bucket-dropped = bucket supprimé - { $objects } { $objects ->
        [one] objet supprimé
       *[other] objets supprimés
    }
cli-map-s3-endpoint = point de terminaison : { $endpoint }
cli-map-s3-access-key = clé d'accès : { $key }
cli-map-s3-secret-key = clé secrète : { $key }
cli-map-s3-secret-hidden = (masquée - passez --show-secret)
cli-map-unexpected-response = réponse inattendue du démon

## PHP and Xdebug

cli-map-php-none-installed = aucune version de PHP installée (par défaut : { $default }) - `yerd install php { $default }`
cli-map-xdebug-on-modes = activé   modes : { $modes }  démarrage : { $start }
cli-map-xdebug-on-not-loaded = activé (indisponible sur cette plateforme, non chargé)
cli-map-xdebug-off = désactivé
cli-map-xdebug-not-available = indisponible
cli-map-xdebug-ide-port = Votre IDE doit écouter sur le port { $port } par défaut (ou sur la valeur de toute surcharge de `xdebug.client_port`).
cli-map-php-update-available = mise à jour disponible : { $installed } → { $latest }
cli-map-php-settings = réglages :
cli-map-php-overrides = (remplace { $value })
cli-map-php-overrides-default = (remplace la valeur par défaut { $default })
cli-map-php-default = valeur par défaut de PHP
cli-map-php-global = global { $value }
cli-map-php-none-available = aucune version de PHP installable trouvée pour cette plateforme
cli-map-php-legacy-heading = Anciennes versions (plus prises en charge - sans couverture, sans dumps, ne peuvent pas être par défaut) :
cli-map-php-ext-none = aucune extension PHP personnalisée enregistrée
cli-map-php-ext-missing = (manquante !)

## Proxies, headers and routes

cli-map-proxies-none = aucun proxy configuré
cli-map-proxies-whole-host = Proxys d'hôte complet :
cli-map-proxies-domains = domaines : { $list }
cli-map-proxies-path-rules = Règles de chemin :
cli-map-headers-none-for = aucun en-tête de réponse configuré pour { $site }
cli-map-headers-none = aucun en-tête de réponse configuré
cli-map-headers-title = En-têtes de réponse :
cli-map-routes-none-for = aucune règle de routage configurée pour { $site }
cli-map-routes-none = aucune règle de routage configurée
cli-map-routes-title = Règles de routage :

## Laravel Rust and Go

cli-map-laravel-rust-app-on = { $site } : application Laravel Rust sur 127.0.0.1:{ $port }
cli-map-laravel-go-app-on = { $site } : application Laravel Go sur 127.0.0.1:{ $port }
cli-map-laravel-go-problem = Go nécessite votre attention : { $problem }
cli-map-app-managed = Yerd lance `npm run dev` à la première requête (processus { $process }), après un `npm install` unique si node_modules est absent. Pour le lancer vous-même : { $command }
cli-map-app-unmanaged-start = Yerd ne la lance pas. Démarrez-la dans le dossier du site avec :
cli-map-app-unmanaged-let = ou laissez Yerd la lancer : { $command }
cli-map-laravel-rust-trust-proxies = src/app.rs n'appelle pas trust_proxies, donc l'application ne fera pas confiance aux en-têtes X-Forwarded-* de Yerd (HTTPS et hôte). Ajoutez :
cli-map-laravel-go-trust-proxies = bootstrap/app.go ne définit pas m.Proxies, donc l'application ignore les en-têtes X-Forwarded-* de Yerd et génère des URL http:// en HTTPS. Ajoutez dans la fonction Middleware :

## Remote setup

cli-map-remote-setup-intro = Exécutez ceci sur l'AUTRE appareil (nécessite sudo, curl et openssl) :
cli-map-remote-setup-how =
    Fonctionnement : la commande télécharge l'installateur autonome de Yerd via HTTP,
    vérifie que son SHA-256 correspond à celui affiché SUR CET ÉCRAN (l'ancre de
    confiance), puis l'exécute - ce qui installe l'AC intégrée (magasin système, plus
    Firefox/Chromium/Brave sous Linux) et dirige les domaines des sites Yerd vers cet hôte. Si l'empreinte ne
    correspond pas, la chaîne '&&' s'arrête avant sudo. Le code expire dans { $minutes } { $minutes ->
        [one] minute
       *[other] minutes
    } et n'est utilisable qu'une fois.
    C'est l'empreinte qui garantit la sécurité - ne l'ignorez pas. Pour annuler plus tard
    sur l'appareil :  sudo bash yerd-setup.sh uninstall

## Mail

cli-map-mails-none = aucun e-mail capturé
cli-map-mail-no-subject = (sans objet)
cli-map-mail-from = De :
cli-map-mail-to = À :
cli-map-mail-subject = Objet :
cli-map-mail-html-only = (message uniquement HTML - ouvrez-le dans la visionneuse de l'interface graphique)
cli-map-mail-empty = (message vide)

## Services and tools

cli-map-services-none = aucun service
cli-map-services-none-available = aucun service disponible
cli-map-tools-none = aucun outil
cli-map-tool-installed = installé
cli-map-tool-external = externe
cli-map-tool-external-version = externe { $version }
cli-map-tool-found = trouvé
cli-map-tool-found-version = trouvé { $version }
cli-map-tool-not-installed-found-needs = non installé ({ $found }, { $min }+ requis)
cli-map-tool-not-installed-found = non installé ({ $found })

## Tunnels

cli-map-tunnels-cloudflared-missing = non installé (exécutez `yerd install tool cloudflared`)
cli-map-tunnels-none = aucun tunnel actif
cli-map-tunnel-password = (mot de passe)
cli-map-tunnel-static-domain = (domaine statique)
cli-map-tunnel-online = en ligne
cli-map-tunnel-retrying = en échec, nouvelle tentative
cli-map-tunnel-connecting = connexion
cli-map-tunnel-reconnecting = reconnexion
cli-map-provider-ready = prêt
cli-map-provider-needs-setup = à configurer
cli-map-provider-update = mise à jour { $version } dans Outils
cli-map-provider-account-connected = compte connecté
cli-map-provider-no-account = aucun compte
cli-map-provider-no-token = aucun jeton
cli-map-provider-token = jeton { $hint }
cli-map-provider-token-domain = { $token }, domaine { $domain }
cli-map-provider-enabled = activé
cli-map-provider-not-enabled = non activé
cli-map-provider-default = par défaut pour les nouveaux partages : { $provider }
cli-map-named-tunnels-none = aucun tunnel nommé
cli-map-named-tunnels-zone = domaine autorisé : { $zone }

## Status

cli-map-status-label-daemon = démon
cli-map-status-label-version = version
cli-map-status-label-tld = tld
cli-map-status-label-http = http
cli-map-status-label-https = https
cli-map-status-label-ports = ports
cli-map-status-label-dns = dns
cli-map-status-label-ca = ac
cli-map-status-label-resolver = résolveur
cli-map-status-label-load = charge
cli-map-status-label-sites = sites
cli-map-status-label-php = php
cli-map-status-daemon-running = en cours (pid { $pid }, actif depuis { $uptime }{ $rss })
cli-map-status-http-unbound = ne sert pas - impossible d'écouter sur le port { $port } (exécutez `yerd doctor`)
cli-map-status-https-unbound = ne sert pas - impossible d'écouter sur le port { $port }
cli-map-status-ports-conflict = conflit : un autre processus utilise 80/443 (exécutez `yerd doctor`)
cli-map-status-stale-redirect = redirection obsolète : le redirecteur cible un port mort (exécutez `sudo yerd elevate ports`, puis `sudo yerd elevate lan` si le LAN est activé ; voir `yerd doctor`)
cli-map-status-stale-lan-redirect = redirection LAN obsolète : les autres appareils atteignent un port mort (exécutez `sudo yerd elevate lan` ; voir `yerd doctor`)
cli-map-status-dns-unbound = ne résout pas - impossible d'écouter sur le port { $port } (exécutez `yerd doctor`)
cli-map-status-ca-trusted = approuvée : { $trusted }  ({ $path })
cli-map-status-resolver-installed = installé : { $installed }
cli-map-status-resolver-hint = non installé : accédez aux sites via http://localhost{ $port }/~<name>.{ $tld }
cli-map-status-sites = { $parked } { $parked ->
        [one] parqué
       *[other] parqués
    }, { $linked } { $linked ->
        [one] lié
       *[other] liés
    }, { $secured } { $secured ->
        [one] sécurisé
       *[other] sécurisés
    }
cli-map-status-php-none = aucune version installée
cli-map-port-redirected = redirigé
cli-map-port-fallback = repli

## Doctor

cli-map-doctor-no-findings = aucun constat
cli-map-doctor-no-fixes = aucune correction automatique n'était applicable
cli-map-doctor-applied-fixes = corrections appliquées :
cli-map-doctor-needs-attention = nécessite encore votre attention :
