### Daemon (yerdd) services messages (keys: daemon-*).

## Services (services.rs)

daemon-services-listing-unreachable = impossible de joindre la distribution des services : { $error }
daemon-services-mongodb-feed-unreachable = impossible de joindre le flux de téléchargements de MongoDB : { $error }
daemon-services-mongodb-feed-timeout = impossible de joindre le flux de téléchargements de MongoDB : aucune réponse en { $seconds } s
daemon-services-clickhouse-feed-rate-limited = impossible de lister les versions de ClickHouse : GitHub a refusé la requête, car ce réseau a épuisé ses 60 requêtes non authentifiées par heure ; réessayez plus tard
daemon-services-clickhouse-feed-unreachable = impossible de joindre les versions de ClickHouse sur GitHub : { $error }
daemon-services-clickhouse-feed-timeout = impossible de joindre les versions de ClickHouse sur GitHub : aucune réponse en { $seconds } s
daemon-services-elasticsearch-feed-unreachable = impossible de joindre les téléchargements Elasticsearch d'Elastic : { $error }
daemon-services-elasticsearch-feed-timeout = impossible de joindre les téléchargements Elasticsearch d'Elastic : aucune réponse en { $seconds } s
daemon-services-downgrade-refused = { $name } ne peut pas revenir de la { $current } à la { $target } : son dossier de données a été écrit par la version plus récente. Installez un correctif { $major }.x plus récent ou passez plutôt à une autre version majeure.
daemon-services-not-versioned = le service { $id } ne s'installe pas par version
daemon-services-no-versions = le service { $id } n'a pas de version à changer
daemon-services-not-per-site = le service { $id } n'est pas un service par site
daemon-services-requires-site = ce service nécessite un site lié
daemon-services-unknown-site = site inconnu { $site }
daemon-services-site-not-laravel-artisan = le site { $site } n'est pas une application Laravel (aucun fichier artisan)
daemon-services-site-not-laravel = le site { $site } n'est pas une application Laravel
daemon-services-instance-exists = { $id } existe déjà
daemon-services-instance-stale = { $name } a encore des paramètres d'une installation précédente. Ouvrez Diagnostic et choisissez Appliquer les corrections sûres (ou exécutez `yerd doctor fix`) pour les supprimer, puis ajoutez de nouveau { $name }.
daemon-services-port-reserved = le port { $port } est déjà réservé
daemon-services-no-free-port = aucun port libre disponible
daemon-services-relink-persist-failed = échec de l'enregistrement de la configuration après la nouvelle liaison
daemon-services-no-linked-site = l'instance par site n'a pas de site lié
daemon-services-port-in-use = le port { $port } est déjà utilisé
daemon-services-no-secondary-port = le service { $id } n'a pas de port natif à définir
daemon-services-native-port-zero = le port natif ne peut pas être 0
daemon-services-managed-directive = { $key } est géré par Yerd : { $hint }
daemon-services-read-log-failed = lecture du journal de { $id } : { $error }
daemon-services-exited-unexpectedly = le service s'est arrêté de manière inattendue ; consultez ses journaux pour plus de détails
daemon-services-version-not-installed = aucune version de { $name } installée - exécutez `yerd service install { $id } <version>` (voir `yerd service available`)
daemon-services-update-none = { $id } est déjà sur le dernier correctif de sa branche de version
daemon-services-update-rollback-failed = La version précédente { $version } n'a pas pu être redémarrée non plus
daemon-services-update-config-changed = La version configurée de { $id } a changé pendant la mise à jour, rien n'a donc été basculé ; relancez la mise à jour
daemon-services-update-restore-failed = La version configurée n'a pas pu être remise à { $previous } ; elle indique toujours { $version }
daemon-services-config-invalid = la validation de la configuration a échoué : { $error }
daemon-services-config-persist-failed = enregistrement de la configuration : { $error }
daemon-services-unknown-service = service inconnu { $id }
daemon-services-unknown-type = type de service inconnu { $id }
daemon-services-no-overrides = { $name } ne prend pas en charge les surcharges de configuration
daemon-services-log-tail = dernières lignes du journal du service :
daemon-services-check-override = vérifiez { $path } et `yerd service logs { $id }`

## Databases (db_admin.rs)

daemon-db-unknown-service = service inconnu { $id }
daemon-db-not-sql = { $service } n'héberge pas de bases de données SQL
daemon-db-start-first = démarrez d'abord { $id } - la gestion des bases de données nécessite un serveur en cours d'exécution
daemon-db-missing-tool = cette version de { $service } n'inclut pas { $tool }
daemon-db-refuse-drop-system = refus de supprimer la base de données système { $name }
daemon-db-refuse-restore-system = refus de restaurer par-dessus la base de données système { $name }
daemon-db-create-file-failed = création de { $path } : { $error }
daemon-db-open-failed = ouverture de { $path } : { $error }
daemon-db-run-failed = exécution de { $path } : { $error }
daemon-db-write-failed = écriture de { $path } : { $error }
daemon-db-dump-read-failed = lecture de la sortie de { $tool } : { $error }
daemon-db-finalise-failed = finalisation de { $path } : { $error }
daemon-db-feed-failed = envoi de { $path } : { $error }
daemon-db-await-failed = attente de { $tool } : { $error }
daemon-db-await-restore-failed = attente de la restauration : { $error }
daemon-db-dump-no-pipes = l'outil de dump n'a fourni aucun flux d'entrée/sortie
daemon-db-restore-no-pipes = le client de restauration n'a fourni aucun flux d'entrée/sortie
daemon-db-client-failed = le client de base de données s'est terminé avec une erreur
daemon-db-refuse-import-system = refus d'importer dans la base de données système { $name }
daemon-db-source-not-file = { $path } n'est pas un fichier
daemon-db-source-not-gzip = { $path } se termine par .gz mais n'est pas un fichier gzip
daemon-db-source-not-sql = { $path } ne contient pas de texte SQL (il est vide ou binaire)
daemon-db-busy = une autre opération sur { $name } est déjà en cours
daemon-db-part-cleanup-failed = l'instantané a été enregistré, mais son fichier temporaire { $path } n'a pas pu être supprimé : { $error }
daemon-db-source-sniff-budget = { $path } a été refusé avant toute exécution : son premier Mio se décompresse en moins de 8 Kio, son contenu n'a donc pas pu être vérifié
daemon-db-not-found = la base de données { $name } n'existe pas
daemon-db-source-unexpected-gzip = { $path } est compressé en gzip ; renommez-le pour qu'il se termine par .gz
daemon-db-decompress-failed = décompression de { $path } : { $error }
daemon-db-progress-read = { $done } lus sur { $total }
daemon-db-progress-written = { $done } écrits
daemon-db-partial-restore = { $name } est peut-être partiellement restaurée
daemon-db-snapshot-name-empty = le nom de l'instantané ne doit pas être vide
daemon-db-snapshot-name-too-long = le nom de l'instantané doit faire 64 caractères au maximum
daemon-db-snapshot-name-bad-start = le nom de l'instantané doit commencer par une lettre ou un chiffre
daemon-db-snapshot-name-bad-char = le nom de l'instantané contient un caractère non valide { $char } ; utilisez uniquement des lettres, des chiffres, - et _
daemon-db-snapshot-db-unsafe = le nom de base de données { $name } ne peut pas servir de dossier d'instantanés
daemon-db-snapshot-invalid-id = identifiant d'instantané non valide
daemon-db-snapshot-exists = l'instantané { $id } existe déjà
daemon-db-snapshot-not-found = aucun instantané { $id }
daemon-db-snapshot-saved = Instantané { $id } enregistré ({ $size })
daemon-db-snapshot-pruned = { $count } ancien(s) instantané(s) supprimé(s)
daemon-db-snapshot-prune-failed = impossible de supprimer les anciens instantanés : { $error }
daemon-db-safety-snapshot-saved = État actuel de { $name } enregistré dans l'instantané { $id }
daemon-db-safety-snapshot-failed = impossible d'enregistrer un instantané de { $name } avant la restauration, rien n'a donc été modifié : { $error }. Avec la CLI yerd, ajoutez `--no-snapshot` pour restaurer sans lui
daemon-db-safety-snapshot-kept = l'état précédent est enregistré dans l'instantané { $id }
daemon-db-snapshot-dir-failed = création de { $path } : { $error }
daemon-db-snapshot-list-failed = lecture de { $path } : { $error }
daemon-db-snapshot-delete-failed = suppression de { $path } : { $error }
daemon-db-snapshot-keep-invalid = le nombre d'instantanés à conserver doit être d'au moins 1
daemon-db-no-import = les sauvegardes de { $service } sont des archives .zip natives : impossible d'importer ou d'écrire des dumps SQL pour ce service
daemon-db-native-restore-replaces = une archive { $service } remplace toute la base de données ; restaurez-la avec le remplacement
daemon-db-refuse-default = refus de supprimer ou d'écraser { $name }, la base de données par défaut de { $service }
daemon-db-reserved-name = { $name } se termine par « __yerd_old », que les restaurations { $service } réservent à la base qu'elles remplacent ; choisissez un autre nom
daemon-db-restore-old-exists = une base de données nommée { $name } existe déjà, laissée par une restauration précédente ; vérifiez son contenu et supprimez-la, puis relancez la restauration
daemon-db-restore-rollback-failed = les données précédentes n'ont pas pu être remises en place et se trouvent dans la base de données { $name }
daemon-db-restore-move-aside-failed = impossible de mettre { $name } de côté avant la restauration ; rien n'a été modifié
daemon-db-restore-moved-despite-error = le serveur a signalé une erreur, mais les données ont été déplacées et se trouvent dans la base de données { $name }
daemon-db-restore-move-aside-unknown = impossible de savoir si { $db } a été déplacée vers { $name } ; vérifiez les deux bases de données
daemon-db-restore-partial-drop-failed = la base de données partiellement restaurée { $name } n'a pas pu être supprimée
daemon-db-restore-old-kept = les données précédentes sont peut-être dans la base de données { $name }
daemon-db-restore-old-drop-failed = la restauration est terminée, mais la copie précédente { $name } n'a pas pu être supprimée ; supprimez-la après l'avoir vérifiée
daemon-db-source-not-archive = { $path } n'est pas une archive de sauvegarde { $service } (.zip)
daemon-db-path-not-utf8 = { $path } n'est pas un chemin UTF-8 valide

## S3 buckets (s3_admin.rs)

daemon-s3-unknown-service = service inconnu { $id }
daemon-s3-start-first = démarrez d'abord { $service } - la gestion des buckets nécessite que la passerelle soit en cours d'exécution : yerd service start { $id }
daemon-s3-credentials-missing = fichier d'identifiants manquant ; redémarrez { $id }
daemon-s3-build-client-failed = création du client S3 : { $error }
daemon-s3-request-failed = la requête à la passerelle S3 a échoué : { $error }
daemon-s3-reply-failed = la réponse de la passerelle S3 a échoué : { $error }
daemon-s3-no-error-body = la passerelle S3 a répondu HTTP { $status } sans corps d'erreur S3
daemon-s3-objects-undeletable = les objets du bucket { $name } n'ont pas pu être supprimés
daemon-s3-bucket-exists = un bucket nommé { $name } existe déjà
daemon-s3-no-bucket = aucun bucket nommé { $name }

## PHP install progress (php_install.rs)

daemon-php-install-resolving = Recherche de PHP { $version }…
daemon-php-install-found = PHP { $version } trouvé — téléchargement…
daemon-php-install-finalising = Finalisation de l'installation…

## Yerd self-update (self_update.rs)

daemon-update-install-mode-unknown = impossible de déterminer le mode d'installation : { $error }
daemon-update-fetch-failed = impossible de récupérer les versions (hors ligne ou limite de requêtes atteinte)
daemon-update-unverified = impossible de vérifier les informations de mise à jour : les données du serveur de mise à jour ne correspondaient pas à leur signature. Réessayez dans quelques minutes.
daemon-update-up-to-date = déjà à jour — rien à préparer
daemon-update-target-vanished = erreur interne : la version cible résolue a disparu
daemon-update-no-artifact = aucun artefact installable : { $error }
daemon-update-artifact-download-failed = le téléchargement de l'artefact a échoué : { $error }
daemon-update-signature-download-failed = le téléchargement de la signature a échoué : { $error }
daemon-update-checksums-download-failed = le téléchargement des sommes de contrôle a échoué : { $error }
daemon-update-checksum-failed = la vérification de la somme de contrôle a échoué : { $error }
daemon-update-signature-failed = la vérification de la signature a échoué : { $error }
daemon-update-unsafe-filename = nom de fichier d'artefact dangereux : { $name }
daemon-update-staging-dir-failed = impossible de créer le dossier de préparation : { $error }
daemon-update-write-artifact-failed = impossible d'écrire l'artefact préparé : { $error }
daemon-update-write-signature-failed = impossible d'écrire la signature préparée : { $error }
daemon-update-config-invalid = la validation de la configuration a échoué : { $error }
daemon-update-config-save-failed = l'enregistrement de la configuration a échoué : { $error }
