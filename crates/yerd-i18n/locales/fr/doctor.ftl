### yerd doctor diagnoses (keys: doctor-*).

doctor-bin-not-on-path-title = Le dossier bin de Yerd n'est pas dans votre PATH
doctor-bin-not-on-path-detail = Un outil de développement est installé, mais ses commandes ne seront pas trouvées par votre shell tant que le dossier bin de Yerd n'est pas dans le PATH.
doctor-all-good-title = Toutes les vérifications ont réussi
doctor-all-good-detail = Le démon, les ports, le DNS, l'autorité de certification et PHP semblent en bon état.

doctor-proxy-unreachable-title = Proxy sortant injoignable
doctor-proxy-unreachable-default = le proxy configuré
doctor-proxy-unreachable-detail = Les téléchargements et les vérifications de mise à jour de Yerd passent par { $proxy }, qui n'a pas accepté la connexion.
doctor-proxy-pac-title = La configuration automatique du proxy ne peut pas être utilisée
doctor-proxy-pac-detail = Votre système utilise un script PAC ou WPAD pour choisir un proxy, ce que Yerd ne sait pas évaluer : il se connecte donc directement. Définissez le proxy manuellement, ou lancez un proxy local compatible PAC comme px et indiquez-le à Yerd.

doctor-ca-not-trusted-title = Autorité de certification locale non approuvée
doctor-ca-not-trusted-detail = Les sites HTTPS afficheront des avertissements de certificat tant que l'autorité de certification n'est pas approuvée.
doctor-browser-untrusted-title = Les navigateurs n'approuvent pas l'autorité de certification locale
doctor-browser-untrusted-detail-macos = Firefox possède son propre magasin de certificats, distinct du trousseau du système : il affiche donc des avertissements HTTPS sur les sites .{ $tld } tant que l'autorité de certification n'y est pas ajoutée.
doctor-browser-untrusted-detail-other = Brave, Chrome et Firefox possèdent leur propre magasin de certificats, distinct de celui du système : ils affichent donc des avertissements HTTPS sur les sites .{ $tld } tant que l'autorité de certification n'y est pas ajoutée.
doctor-certutil-missing-title = Impossible d'établir la confiance des navigateurs (certutil manquant)
doctor-certutil-missing-detail-macos = Les navigateurs n'approuveront pas l'autorité de certification locale tant que certutil n'est pas installé : `brew install nss` (Homebrew) ou `sudo port install nss` (MacPorts). Installez-le, puis relancez trust.
doctor-certutil-missing-detail-other = Les navigateurs n'approuveront pas l'autorité de certification locale tant que certutil n'est pas installé : libnss3-tools (Debian/Ubuntu/Zorin), nss-tools (Fedora), nss (Arch) ou `brew install nss` (macOS). Installez-le, puis relancez trust.
doctor-php-ca-title = PHP n'approuve pas l'autorité de certification locale
doctor-php-ca-detail = Les appels HTTPS de PHP vers les sites .{ $tld } échouent avec l'erreur cURL 60 tant que le bundle de certificats n'est pas reconstruit. Si l'échec persiste, redémarrez Yerd.
doctor-resolver-missing-title = Résolveur non installé
doctor-resolver-missing-detail = *.{ $tld } n'est pas routé vers le serveur DNS de Yerd ({ $addr }).
doctor-resolver-elsewhere-title = Le résolveur pointe ailleurs
doctor-resolver-elsewhere-detail = *.{ $tld } est routé vers { $actual }, et non vers le serveur DNS de Yerd ({ $addr }).
doctor-stale-resolver-title = Résolveur obsolète pour .{ $tld }
doctor-stale-resolver-detail = Un résolveur Yerd pour *.{ $tld } est toujours installé dans { $path }, mais Yerd sert désormais .{ $current }.
doctor-tld-not-resolving-title = Le TLD ne se résout pas vers Yerd
doctor-tld-not-resolving-detail-macos = { $host } ne se résout pas vers cette machine, bien que le résolveur *.{ $tld } pointe vers Yerd. macOS sert peut-être encore une réponse en cache, ou un VPN ou un profil DNS remplace peut-être le résolveur.
doctor-tld-not-resolving-detail-other = { $host } ne se résout pas vers cette machine, bien que le résolveur *.{ $tld } pointe vers Yerd. Le résolveur du système le contourne peut-être : /etc/resolv.conf doit désigner le stub de systemd-resolved (127.0.0.53) ou le dnsmasq de NetworkManager, et un VPN ou un réglage DNS personnalisé peut le remplacer.

doctor-no-php-title = Aucune version de PHP installée
doctor-no-php-detail = Aucun site ne peut être servi tant qu'une version de PHP n'est pas installée.
doctor-default-php-missing-title = PHP par défaut non installé
doctor-default-php-missing-detail = Le PHP par défaut configuré ({ $version }) n'est pas installé.
doctor-fpm-failed-title = Échec du pool PHP-FPM
doctor-fpm-failed-detail = Le pool FPM de PHP { $version } n'est pas en cours d'exécution.
doctor-fpm-failed-remedy = corrigé automatiquement par `yerd doctor fix`, ou redémarrez avec `yerd use { $version }`
doctor-service-failed-title = Échec du service
doctor-service-failed-detail = Le service { $service } n'est pas en cours d'exécution.
doctor-service-failed-remedy = redémarrez avec `yerd service restart { $id }`
doctor-stale-service-title = Paramètres de service résiduels
doctor-stale-service-detail = { $service } n'est pas installé, mais Yerd conserve ses paramètres d'une installation précédente, ce qui empêche de l'ajouter de nouveau depuis Ajouter un service. Appliquer les corrections sûres les supprime ; ses données sont conservées.

doctor-override-title = Un fichier de surcharge de service demande votre attention
doctor-override-detail-key = { $path } ligne { $line } : { $key } - { $problem }
doctor-override-detail = { $path } ligne { $line } : { $problem }
doctor-override-remedy = modifiez { $path } (Yerd ne le réécrit jamais), puis exécutez `yerd service restart { $id }`

doctor-php-update-title = Mise à jour de PHP disponible
doctor-php-update-detail = PHP { $version } peut être mis à jour vers { $latest }.
doctor-symlink-off-title = La protection des liens symboliques est désactivée
doctor-symlink-off-detail = Le proxy servira, pour tous les sites, les fichiers atteints via des liens symboliques qui pointent hors du dossier du site. Combiné à un tunnel public, cela peut exposer des fichiers au-delà de la racine du site. Réactivez-la dans Réglages > Sécurité de l'application de bureau.
doctor-no-sites-title = Aucun site configuré
doctor-no-sites-detail = Rien n'est encore servi.
doctor-no-sites-remedy = yerd park <dossier>  (ou  yerd link <nom> <dossier>)
doctor-resolver-backup-title = Fichier de résolveur remplacé
doctor-resolver-backup-detail = L'installation du résolveur .{ $tld } a remplacé un fichier /etc/resolver existant ; l'ancien a été sauvegardé dans { $path }. Retirer l'élévation du résolveur le restaure automatiquement, ou vous pouvez supprimer la sauvegarde.

doctor-dns-busy-title = Le port DNS de Yerd est occupé
doctor-dns-busy-detail = Yerd n'a pas pu utiliser son port DNS ({ $port }), car un autre processus l'occupe : les noms *.{ $tld } ne seront pas résolus par Yerd tant qu'il n'est pas libéré ou modifié.
doctor-dns-busy-remedy = Libérez ce port, ou changez le port DNS de Yerd dans Réglages ▸ Ports de l'application, puis redémarrez. Si vous avez changé le port, relancez Trust pour que le résolveur du système pointe vers le nouveau.
doctor-foreign-listener-title = Un autre processus utilise le port 80/443
doctor-foreign-listener-detail = Un programme autre que Yerd écoute sur un port web privilégié (80/443). Yerd ne peut pas y servir vos sites .{ $tld } tant qu'il n'est pas arrêté.
doctor-foreign-listener-remedy = Arrêtez l'autre serveur web (par ex. Apache, nginx, Valet), puis exécutez `sudo yerd elevate ports`
doctor-web-unbound-title = Aucun site n'est servi
doctor-web-unbound-detail = Yerd n'a pas pu utiliser ses ports web (HTTP { $http }, HTTPS { $https }), probablement parce qu'un autre processus les occupe : aucun site .{ $tld } n'est donc servi.
doctor-web-unbound-remedy = Libérez ces ports, ou changez les ports de repli de Yerd dans Réglages ▸ Ports de l'application, puis redémarrez le démon.
doctor-fallback-title = Ports privilégiés non utilisés par Yerd
doctor-fallback-detail = HTTP { $http_requested }→{ $http_bound }, HTTPS { $https_requested }→{ $https_bound } : 80/443 nécessitent une élévation, les sites sont servis sur les ports sans privilèges.
doctor-fallback-detail-redirect = { " " }Une redirection de ports Yerd est installée (le redirecteur de ports launchd, ou une ancienne redirection pf d'une version précédente de Yerd), mais le port 80 n'atteint pas Yerd.
doctor-fallback-detail-foreign = { " " }Quelque chose sur ce Mac répond sur le port 80/443 mais ce n'est pas Yerd : soit le redirecteur LAN de Yerd (qui refuse les connexions depuis ce Mac), soit un autre serveur web.
doctor-other-server-remedy = sudo yerd elevate ports ; si un autre serveur web (Apache, nginx, Valet) occupe 80/443, arrêtez-le, puis relancez sudo yerd elevate ports
doctor-fallback-remedy-lan = sudo yerd elevate ports  (puis, pour les appareils du réseau local : sudo yerd elevate lan)
doctor-redirect-stale-title = La redirection de ports est obsolète
doctor-redirect-stale-detail = Le redirecteur de ports envoie 80→{ $http_target } et 443→{ $https_target }, mais Yerd écoute sur { $http } et { $https } : http/https échouent donc sur ce Mac alors que le démon tourne.
doctor-redirect-stale-remedy = redémarrez le démon s'il a récemment changé de ports, puis exécutez sudo yerd elevate ports ; si le mode LAN est activé, exécutez aussi sudo yerd elevate lan
doctor-lan-stale-title = La redirection LAN est obsolète
doctor-lan-stale-detail = Le redirecteur de ports LAN envoie 80→{ $http_target } et 443→{ $https_target }, mais Yerd écoute sur { $http } et { $https } : les autres appareils de votre réseau atteignent donc un port mort.
doctor-lan-stale-remedy = sudo yerd elevate lan (et sudo yerd elevate ports si les ports 80/443 de l'hôte sont aussi obsolètes) ; si le démon occupe encore un port privilégié, redémarrez-le d'abord
doctor-legacy-redirect-title = Ancienne redirection de ports pf toujours installée
doctor-legacy-redirect-detail = Les ports 80/443 passent encore par la redirection pf installée par une ancienne version de Yerd. OrbStack, Docker ou le Partage Internet peuvent la casser, et elle empêche le Relais privé iCloud de fonctionner. Relancez elevate pour passer au redirecteur de ports launchd.
doctor-shadowed-title = Domaine revendiqué par un autre site
doctor-shadowed-detail = Le domaine de { $site } est aussi revendiqué par { $other }, il a donc été retiré du routage. Le site qui l'emporte peut dépendre de l'ordre de parcours des dossiers, et peut donc changer au redémarrage de Yerd.
doctor-shadowed-remedy = rendez les domaines de chaque site uniques avec `yerd domain remove` ou `yerd domain primary`
