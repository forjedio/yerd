### Daemon (yerdd) services messages (keys: daemon-*).

## Services (services.rs)

daemon-services-listing-unreachable = impossible de joindre la distribution des services : { $error }
daemon-services-mongodb-feed-unreachable = impossible de joindre le flux de téléchargements de MongoDB : { $error }
daemon-services-mongodb-feed-timeout = impossible de joindre le flux de téléchargements de MongoDB : aucune réponse en { $seconds } s
daemon-services-not-versioned = le service { $id } ne s'installe pas par version
daemon-services-no-versions = le service { $id } n'a pas de version à changer
daemon-services-not-per-site = le service { $id } n'est pas un service par site
daemon-services-requires-site = ce service nécessite un site lié
daemon-services-unknown-site = site inconnu { $site }
daemon-services-site-not-laravel-artisan = le site { $site } n'est pas une application Laravel (aucun fichier artisan)
daemon-services-site-not-laravel = le site { $site } n'est pas une application Laravel
daemon-services-instance-exists = { $id } existe déjà
daemon-services-port-reserved = le port { $port } est déjà réservé
daemon-services-no-free-port = aucun port libre disponible
daemon-services-relink-persist-failed = échec de l'enregistrement de la configuration après la nouvelle liaison
daemon-services-no-linked-site = l'instance par site n'a pas de site lié
daemon-services-port-in-use = le port { $port } est déjà utilisé
daemon-services-managed-directive = { $key } est géré par Yerd : { $hint }
daemon-services-read-log-failed = lecture du journal de { $id } : { $error }
daemon-services-exited-unexpectedly = le service s'est arrêté de manière inattendue ; consultez ses journaux pour plus de détails
daemon-services-version-not-installed = aucune version de { $name } installée - exécutez d'abord `yerd service install { $id }`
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
daemon-db-finalise-failed = finalisation de { $path } : { $error }
daemon-db-feed-failed = envoi de { $path } : { $error }
daemon-db-await-failed = attente de { $tool } : { $error }
daemon-db-await-restore-failed = attente de la restauration : { $error }
daemon-db-dump-no-pipes = l'outil de dump n'a fourni aucun flux d'entrée/sortie
daemon-db-restore-no-pipes = le client de restauration n'a fourni aucun flux d'entrée/sortie
daemon-db-client-failed = le client de base de données s'est terminé avec une erreur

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
