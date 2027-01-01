# Référence de configuration {#configuration-reference}

Yerd stocke tout son état persistant dans un seul fichier TOML : `yerd.toml`. Cette page indique où se trouve ce fichier, décrit chaque champ du schéma, les valeurs par défaut, le fonctionnement du versionnage et de la migration du schéma, et la façon dont les enregistrements restent sûrs. Tout ce qui figure ici s'appuie sur la crate [`yerd-config`](/developer/crates/yerd-config).

::: tip Vous l'éditez rarement à la main
Le démon (`yerdd`) possède `yerd.toml`. Au quotidien, vous le modifiez via la [CLI](./cli/) ou l'[application de bureau](../guide/desktop-app), et le démon réécrit le fichier de façon atomique. L'édition à la main fonctionne aussi (Yerd analyse et revalide le fichier à chaque chargement), mais la CLI reste la voie la plus sûre.
:::

::: tip Vous cherchez `.yerd.toml` ?
Cette page porte sur le `yerd.toml` propre à Yerd, par utilisateur. Le `.yerd.toml` que vous committez dans un projet (nom du site, PHP, services et plus encore pour `yerd init`) est documenté dans la [référence du fichier de projet](./project-file).
:::

## Où se trouve le fichier de configuration {#where-the-config-file-lives}

Le fichier s'appelle toujours `yerd.toml` et se trouve dans le répertoire de configuration de l'utilisateur, propre à chaque OS :

| OS    | Répertoire de configuration               | Chemin complet                                         |
| ----- | ----------------------------------------- | ------------------------------------------------------ |
| macOS | `~/Library/Application Support/io.yerd.Yerd` | `~/Library/Application Support/io.yerd.Yerd/yerd.toml` |
| Linux | `$XDG_CONFIG_HOME/yerd` (par défaut `~/.config/yerd`) | `~/.config/yerd/yerd.toml`                       |

Ces chemins viennent du résolveur de répertoires de [`yerd-platform`](/developer/crates/yerd-platform), qui utilise la crate `directories` avec le qualificatif `io` / `yerd` / `Yerd`. Le répertoire est créé à la demande lors du premier enregistrement du démon ; son existence n'est pas garantie avant cela.

Le démon résout le chemin une seule fois au démarrage et se replie sur `<config dir>/yerd.toml`, sauf si un chemin explicite a été passé sur la ligne de commande `yerdd serve`. Si le fichier est absent, le démon démarre avec les valeurs par défaut intégrées et écrit le fichier au premier changement.

::: info Config, données et exécution
`yerd.toml` est le seul fichier du répertoire de *configuration*. Les certificats se trouvent dans le répertoire de *données*, les journaux dans le répertoire de *cache*, et le socket IPC dans le répertoire d'*exécution*. Consultez [Architecture](/developer/architecture) et [Le démon](../guide/daemon) pour l'organisation complète.
:::

## Schéma de premier niveau {#top-level-schema}

Chaque champ ci-dessous correspond un pour un à un champ de `schema.rs`. Sur disque, le fichier commence toujours par la ligne `version`, suivie des clés scalaires, puis des sous-tables.

| Clé         | Type TOML            | Signification                                                     | Défaut         |
| ----------- | -------------------- | ----------------------------------------------------------------- | -------------- |
| `version`   | entier               | Version du schéma sur disque. **Obligatoire** ; écrite `46` par cette version. | `n/a (required)` |
| `tld`       | chaîne               | TLD servi par le résolveur de Yerd.                               | `"test"`       |
| `dns_port`  | entier (u16)         | Port loopback du répondeur DNS `.test` intégré.                   | `1053`         |
| `update_channel` | chaîne          | Canal de mise à jour automatique : `"stable"` ou `"edge"`.        | `"stable"`     |
| `symlink_protection` | booléen     | Refuser de servir les ressources et scripts atteints par un lien symbolique qui pointe hors de la racine de documents d'un site. | `true` |
| `mcp_enabled` | booléen            | Exposer les outils de Yerd aux agents IA locaux via MCP (`yerd mcp`). | `false`     |
| `lan_enabled` | booléen            | Exposer les sites `.test` aux autres appareils du réseau local ([`yerd lan`](cli/lan)). | `false` |
| `lan_setup_port` | entier (u16)    | Port du point d'accès de configuration des appareils distants du réseau local. | `7073` |
| `language`  | chaîne               | Langue d'interface de la CLI et de l'application de bureau : `"en"`, `"fr"`, `"es"`, `"nl"`, `"de"` ou `"zh"` ([`yerd language`](cli/language)). | initialisée depuis la locale de l'OS (`"en"` lors d'une mise à jour) |
| `db_snapshot_keep` | entier (u32) | Nombre d'instantanés de base de données sans nom à conserver par base ([`yerd db snapshot keep`](cli/db)). Doit valoir 1 ou plus. | `10` |
| `worktree_location` | chaîne       | Où Yerd crée les worktrees git : à l'intérieur du projet (`"inside"`) ou à côté de lui (`"sibling"`). | `"inside"` |
| `scanned_repos` | tableau de chaînes | Checkouts principaux dont Yerd a déjà analysé les worktrees. Géré par le démon. | vide |
| `ports`     | table                | Ports d'écoute HTTP / HTTPS.                                      | `80` / `443`   |
| `php`       | table                | Valeurs PHP par défaut, réglages ini globaux, surcharges par version et réglages de pool. | voir ci-dessous |
| `parked`    | table                | Chemins des répertoires parqués.                                  | vide           |
| `linked`    | tableau de tables    | Sites liés explicitement.                                         | vide           |
| `overrides` | tableau de tables    | Surcharges par site pour les sites **parqués**.                   | vide           |
| `services`  | table                | Tables `[services.<id>]` par service ; seuls les services dont `enabled` est activé démarrent au lancement. | vide |
| `mail`      | table                | Serveur SMTP intégré de capture des e-mails.                      | activé / `2525` |
| `dumps`     | table                | Réglages de télémétrie de l'extension : interrupteur global de capture, port et signaux capturés. | activé / `2304` |
| `tunnel`    | table                | Partage de sites : tunnels nommés Cloudflare, mots de passe de partage, fournisseurs de tunnel. | vide |
| `groups`    | table                | Groupes de sites définis par l'utilisateur et appartenance par site. | vide        |
| `domains`   | table                | Ensembles de domaines par site et par proxy (principal, alias, sous-domaines, jokers). | vide |
| `proxies`   | tableau de tables    | Proxys inverses d'hôte complet (`reverb.test` → une URL cible).   | vide           |
| `proxy_rules` | table              | Règles de proxy inverse par préfixe de chemin, par site.          | vide           |
| `route_rules` | table              | Règles de routage par préfixe de chemin, par site (préfixe → un fichier du site). | vide |
| `response_headers` | table         | En-têtes de réponse personnalisés par site et par proxy (nom + valeur) ajoutés à chaque réponse. | vide |
| `network`   | table                | Proxy HTTP sortant pour les téléchargements de Yerd et les outils qu'il exécute. | détection système |
| `favourites` | table               | Sites marqués d'une étoile dans l'application de bureau.          | vide           |
| `added`     | table                | Date d'ajout de chaque site, pour la liste Ajoutés récemment de l'application de bureau. | vide |
| `insights`  | table                | Sites dont l'enregistrement Insights est activé, et seuils de détection des problèmes. | vide / voir ci-dessous |
| `laravel_rust` | table             | Ports loopback des sites Laravel Rust.                            | vide           |
| `laravel_go` | table               | Ports loopback des sites Laravel Go.                              | vide           |
| `web_tools` | table                | Domaines des outils web que Yerd sert lui-même (Adminer).        | vide           |
| `lan_ports` | table                | Le port réseau local propre à chaque site ouvert avec [`yerd lan open`](cli/lan). | vide |
| `external_apps` | table              | Éditeur et terminal préférés pour l'application de bureau et `yerd edit` / `yerd term`. | vide |

::: warning Les clés inconnues sont rejetées
L'analyseur utilise `deny_unknown_fields` à tous les niveaux. Une clé mal orthographiée ou superflue (au premier niveau, ou dans `[ports]`, `[php]`, `[parked]`, une entrée `[parked.claims."<docroot>"]`, `[mail]`, `[dumps]`, `[dumps.features]`, `[domains]`, une entrée `[domains.linked.<name>]` / `[domains.parked."<docroot>"]` / `[domains.proxy.<name>]`, `[proxy_rules]`, `[route_rules]`, `[response_headers]`, `[network]`, `[favourites]`, `[added]`, `[insights]`, `[insights.thresholds]`, `[laravel_rust]`, `[laravel_go]`, `[web_tools]`, `[web_tools.adminer]`, `[lan_ports]`, `[external_apps]`, `[external_apps.editor]`, `[external_apps.terminal]`, `[external_apps.site_editors.<name>]`, une entrée `[[proxies]]`, une table `[services.<id>]`, une entrée `[[linked]]`, une entrée `[[overrides]]` ou une entrée `[[php.extensions.<version>]]`) est une erreur d'analyse bloquante : le démon refuse de charger le fichier au lieu de l'ignorer en silence.

Les tables de forme libre font exception, car leurs clés *sont* les données. `[services.<id>.overrides]` (comme `[php.directives."<version>"]`) accepte des noms de directives arbitraires, donc `deny_unknown_fields` ne s'applique pas *à l'intérieur* : la forme des clés est vérifiée à la place, et une clé invalide est écartée au lieu de faire échouer le chargement. La règle s'applique toujours à la table `[services.<id>]` qui l'englobe.
:::

### `version` {#version}

La version du schéma. Cette clé est **obligatoire** : une `version` absente est une erreur bloquante (`MissingVersion`), et une valeur non entière ou négative est rejetée (`NonIntegerVersion`). La version actuelle du schéma est `46`, et Yerd écrit toujours `version = 46`. Les anciens fichiers de `version = 1` à `version = 45` sont migrés automatiquement au chargement. Voir [Versionnage du schéma](#schema-versioning-and-migration) ci-dessous.

### `tld` {#tld}

Le domaine de premier niveau auquel répond le résolveur de Yerd, sans point initial. La valeur par défaut est `test`, ce qui donne `myapp.test`. La valeur est validée par `yerd-core` : les espaces sont rejetés, et un point final est retiré en silence (`"test."` devient `"test"`). Voir [DNS et domaines .test](../guide/dns).

Pour le changer, utilisez `sudo yerd tld set <name>` (ou les Réglages de l'application de bureau) plutôt que de modifier le fichier : la commande bascule aussi le résolveur du système et réécrit les noms que Yerd enregistre. Un nouveau TLD doit être un seul label qui n'est ni un TLD public, ni `local`, ni `localhost`, ni `onion`, ni `invalid`, ni un nombre (`123`, `0x1f`), ni un label `xn--`. Voir [Changer de TLD](../guide/dns#changing-the-tld).

### `dns_port` {#dns-port}

Le port UDP/TCP loopback sur lequel écoute le répondeur DNS `.test` intégré. La valeur par défaut est `1053`. Un port fixe (non éphémère) garde valide la configuration du résolveur installée par `yerd elevate resolver` d'un redémarrage du démon à l'autre. La valeur `0` signifie « éphémère » et n'est destinée qu'au développement et aux tests : elle ne survit pas aux redémarrages.

::: tip Port déjà utilisé ?
Si un autre processus occupe `dns_port`, le démon ne parvient pas à écouter dessus et vous invite à modifier `dns_port` dans `yerd.toml` ou à libérer le port.
:::

### `symlink_protection` {#symlink-protection}

Par défaut (`true`), le proxy refuse de servir une ressource statique, ou de résoudre un script, atteint via un lien symbolique dont la cible se trouve **hors** de la racine de documents du site demandé, et répond par un `403` explicite. C'est une protection : sans elle, un lien symbolique dans un site pourrait faire servir des fichiers arbitraires situés ailleurs sur la machine.

Réglez-la sur `false` pour autoriser ces liens symboliques. Le cas typique est un thème WordPress parent/enfant partagé, conservé dans son propre répertoire à côté de vos sites et lié symboliquement dans `wp-content/themes/` : protection activée, ses ressources renvoient 403 ; protection désactivée, elles sont servies. Le réglage est global (tous les sites) et peut être basculé depuis l'application de bureau sous **Réglages › Sécurité** ; le changement prend effet immédiatement, sans redémarrer le démon.

::: warning Désactivée, elle fait confiance à tous les liens symboliques
Tant qu'elle est désactivée, un lien symbolique est suivi où qu'il mène, pas seulement à l'intérieur du dossier parqué. Combiné à un tunnel public (`yerd-tunnel`), cela peut exposer des fichiers au-delà de la racine d'un site. Laissez-la activée, sauf si vous avez précisément besoin d'un lien symbolique entre répertoires, comme dans l'organisation à thème partagé ci-dessus.
:::

### `mcp_enabled` {#mcp-enabled}

Indique si `yerd mcp` expose les outils de Yerd aux agents IA locaux via le Model Context Protocol. Vaut `false` par défaut : exposer Yerd aux agents est un choix explicite, activé depuis l'application de bureau sous **Réglages › Intégrations et sécurité › Agents IA (MCP)**.

Le démon n'exécute aucun serveur MCP lui-même : il stocke ce drapeau et l'indique dans son statut. Chaque session d'agent lance un processus `yerd mcp` de courte durée qui le lit ; l'**activer** atteint donc les sessions d'agent déjà en cours (à leur prochain appel d'outil), tandis que le **désactiver** s'applique aux sessions démarrées ensuite. Voir le [guide des agents IA](../guide/ai-agents).

::: warning Pas une frontière de sécurité
Le drapeau contrôle la *découverte* des outils, pas l'accès. Tout processus exécuté sous votre utilisateur peut déjà parler au démon de Yerd via son socket (c'est ainsi que fonctionne la CLI `yerd`) ; le désactiver n'isole donc pas Yerd des logiciels locaux.
:::

### `language` {#language}

La langue d'interface utilisée par la CLI `yerd`, l'application de bureau (fenêtres, icône de la barre d'état et menus) et les messages propres au démon : `"en"` (anglais), `"fr"` (français), `"es"` (espagnol), `"nl"` (néerlandais), `"de"` (allemand) ou `"zh"` (chinois simplifié). Changez-la avec [`yerd language`](cli/language) ou depuis l'application de bureau sous **Réglages › Apparence › Langue** ; les deux prennent effet immédiatement et l'autre client suit.

Au premier démarrage, le démon enregistre la langue du système si Yerd la prend en charge. Une valeur déjà enregistrée dans `language` est prioritaire.

Pour le chinois, l'écriture prime sur la région. `Hans` indique le chinois simplifié (`zh-Hans-TW`), `Hant` le chinois traditionnel (`zh-Hant-CN`). Sans indication d'écriture, seuls `zh`, `zh-CN`, `zh-SG` et `zh-MY` sélectionnent le chinois simplifié. Pour le chinois traditionnel (y compris `zh-TW`, `zh-HK` et `zh-MO`) et les autres locales non prises en charge, Yerd utilise l'anglais et laisse `language` non défini.

Les utilisateurs existants qui mettent à jour depuis une version sans les langues restent en anglais : une installation mise à jour est lue comme `"en"`, valeur enregistrée dans `yerd.toml` à la prochaine modification de la configuration (ou au démarrage si l'ancienne installation n'en avait jamais écrit) et que vous pouvez changer avec `yerd language` ou dans les Réglages. Tant qu'elle n'est pas initialisée, la CLI et l'application de bureau se replient elles-mêmes sur la locale de l'OS.

Le texte traduit sert uniquement à l'affichage. Les sorties lisibles par une machine (`--json`, les `code`s d'erreur, les noms d'outils MCP) et les lignes de journal restent en anglais, tout comme les messages qui viennent d'autres outils exécutés par Yerd.

### `db_snapshot_keep` {#db-snapshot-keep}

Le nombre d'[instantanés de base de données](cli/db) sans nom à conserver par base. Après chaque `yerd db snapshot create` réussi, les instantanés sans nom les plus anciens de cette base au-delà de ce nombre sont supprimés ; les instantanés pris avec un nom ne sont jamais élagués. Une seule valeur s'applique à toutes les bases. Définissez-la avec `yerd db snapshot keep <count>` ou depuis la carte **Bases de données** de l'application de bureau. La clé est absente tant qu'elle n'est pas définie, ce qui vaut `10` ; `0` est refusé.

### `worktree_location` {#worktree-location}

Où Yerd crée un worktree git quand aucun chemin n'est indiqué. `"inside"` le place dans le dossier du projet, dans `<project>/<project>-<branch>` ; `"sibling"` le place à côté du projet, dans `<project>-<branch>`. Les worktrees existants restent où ils sont. La clé est absente tant qu'elle vaut la valeur par défaut, `"inside"`.

### `scanned_repos` {#scanned-repos}

Les checkouts principaux dont Yerd a lu les worktrees avec succès au moins une fois. Les worktrees qui existent déjà lors de la première analyse d'un dépôt sont servis mais pas configurés ; ceux qui apparaissent ensuite sont entièrement configurés. Géré par le démon ; vous ne devriez pas avoir à le modifier.

### `[ports]` {#ports}

Les ports d'écoute HTTP et HTTPS du proxy, ainsi que les ports sans privilèges sur lesquels le démon se replie lorsqu'il ne peut pas écouter sur les ports privilégiés.

| Clé              | Type TOML     | Signification                                                                    | Défaut  |
| ---------------- | ------------- | --------------------------------------------------------------------------------- | ------- |
| `http`           | entier (u16)  | Port d'écoute HTTP.                                                              | `80`    |
| `https`          | entier (u16)  | Port d'écoute HTTPS.                                                             | `443`   |
| `fallback_http`  | entier (u16)  | Port HTTP sans privilèges utilisé par le démon quand `http` ne peut pas être ouvert sans élévation. | `8080`  |
| `fallback_https` | entier (u16)  | Port HTTPS sans privilèges utilisé par le démon quand `https` ne peut pas être ouvert sans élévation. | `8443`  |

La valeur par défaut est la paire standard IANA `80 / 443`. Écouter sur ces ports privilégiés peut nécessiter une élévation sur macOS et Linux ; voir [Élévation et privilèges](../guide/elevation). Si vous préférez éviter l'élévation, passez à la paire de repli sans privilèges `8080 / 8443` :

```toml
[ports]
http = 8080
https = 8443
```

`fallback_http` et `fallback_https` sont les ports que le démon ouvre à la place de `http`/`https` lorsqu'il démarre en mode dégradé (incapable d'obtenir les ports privilégiés sans élévation), afin que le proxy démarre quand même au lieu d'échouer. Ils se modifient depuis la carte des ports web dans les Réglages de l'application de bureau, ou à la main.

Règles de validation (appliquées par `Config::validate`) : ni `http` ni `https` ne peuvent valoir `0`, et ils doivent être différents (`HttpPortZero`, `HttpsPortZero`, `HttpHttpsPortsEqual`). Les deux ports de repli doivent être `>= 1024` (le repli existe précisément pour éviter l'élévation, donc un port de repli privilégié est rejeté : `FallbackPortPrivileged`), et `fallback_http`/`fallback_https` doivent être différents l'un de l'autre (`FallbackPortsEqual`).

### `[php]` {#php}

Valeurs PHP par défaut appliquées à tous les sites.

| Clé                | Type TOML | Signification                                                | Défaut  |
| ------------------ | --------- | ------------------------------------------------------------ | ------- |
| `default`          | chaîne    | Version PHP par défaut des nouveaux sites (par ex. `"8.3"`).  | `"8.3"` |
| `settings`         | table     | Directives ini PHP globales appliquées au pool FPM de chaque version installée. | vide |
| `version_settings` | table     | Surcharges partielles de `settings` par version, indexées par version de PHP. | vide |
| `directives`       | table     | Directives ini libres par version, indexées par version de PHP. | vide |
| `pool`             | table     | Réglages du pool FPM par version, indexés par version de PHP. | vide    |
| `xdebug`           | table     | Réglages de Xdebug intégré par version, indexés par version de PHP. | vide |
| `extensions`       | table     | Extensions `.so` personnalisées à charger, indexées par version de PHP. | vide |

`default` est une chaîne de version `MAJOR.MINOR` validée par le `PhpVersion` de `yerd-core` ; une version mineure hors plage ou une valeur non numérique est rejetée. Voir [Versions de PHP](../guide/php-versions).

`[php.settings]` est une table chaîne-vers-chaîne de directives ini PHP écrites dans le pool FPM de **chaque** version installée. Une table vide signifie « utiliser les valeurs par défaut de PHP », et la table est alors entièrement omise du fichier. Seul un ensemble de directives autorisées est accepté, et chaque valeur est validée comme frontière de sécurité (aucun caractère de contrôle, aucun des métacaractères FPM/ini `[ ] = ; #`, longueur ≤ 256 octets). Les directives prises en charge sont :

| Directive             | Forme de la valeur                                            |
| --------------------- | ------------------------------------------------------------- |
| `memory_limit`        | taille en octets (`512M`) ; accepte aussi `-1` pour illimité  |
| `max_execution_time`  | entier positif ou nul                                         |
| `max_input_time`      | entier positif ou nul                                         |
| `max_file_uploads`    | entier positif ou nul                                         |
| `upload_max_filesize` | taille en octets (`64M`)                                      |
| `post_max_size`       | taille en octets (`64M`)                                      |
| `display_errors`      | drapeau booléen (`On` / `Off`, rendu en `php_flag`)           |
| `error_reporting`     | entier ou expression de constantes (par ex. `E_ALL & ~E_DEPRECATED`) |
| `ffi.enable`          | on/off ; absent par défaut (le `preload` de PHP). Activé, il rend `php_admin_value[ffi.enable] = true` dans les pools FPM uniquement, jamais dans les pools anciens (< 8.2) |

```toml
[php.settings]
memory_limit = "512M"
max_execution_time = "300"
upload_max_filesize = "64M"
```

`ffi.enable` contient un point, sa clé TOML doit donc être entre guillemets : `"ffi.enable" = "On"`. Yerd l'écrit lui-même ainsi.

::: warning Une directive non prise en charge fait échouer le chargement
Un nom de directive inconnu ou une valeur mal formée rend toute la configuration invalide (`InvalidPhpSetting`). Tenez-vous-en au tableau ci-dessus.
:::

`[php.version_settings."<version>"]` (schéma v16) contient des **surcharges par
version** des mêmes réglages autorisés, indexées par chaîne de version de PHP. La
valeur effective d'une version est sa surcharge si elle existe, sinon la valeur
globale de `[php.settings]`, sinon la valeur par défaut intégrée de PHP. Entièrement
omise quand aucune surcharge n'est définie.

`[php.directives."<version>"]` (schéma v18) contient des **directives ini libres**
par version, généralement des réglages d'extensions que la liste autorisée ne couvre
pas (`xdebug.mode`, `opcache.*`, …). Les noms doivent commencer par une lettre ou `_`
et n'utiliser que des lettres, chiffres, `.`, `_`, `-` ; les valeurs suivent les mêmes
règles anti-injection que `[php.settings]` (aucun caractère de contrôle ni `[ ] = ; #`, ≤ 256 octets).
Les directives que Yerd gère via des chemins typés sont réservées : les huit réglages
autorisés, `extension` / `zend_extension`, et `openssl.cafile` / `curl.cainfo`.

`[php.pool."<version>"]` (schéma v20) contient les **réglages du pool FPM** de
cette version. La seule clé est `max_children`, le plafond de workers PHP
simultanés, acceptée entre `1` et `1024` et valant `16` par défaut en son absence.
Ce sont des réglages du bloc de pool et non des directives ini : ils s'appliquent
donc uniquement au pool FPM et n'atteignent jamais le `php.ini` CLI de la version. Le
pool fonctionne en `ondemand`, un plafond plus élevé ne coûte donc rien au repos.
Comme les noms `pm.*` sont réservés et exclus de `[php.directives]`, c'est le seul
endroit où un réglage de pool peut être défini.

```toml
[php.version_settings."8.3"]
memory_limit = "1G"

[php.directives."8.3"]
"xdebug.mode" = "debug"

[php.pool."8.3"]
max_children = "32"
```

::: tip Ces trois tables se chargent avec tolérance
Contrairement à `[php.settings]`, une entrée invalide ou réservée éditée à la main dans
`version_settings` / `directives` / `pool` ne fait jamais échouer le chargement : elle
est écartée en silence tandis que les entrées valides voisines sont conservées, si bien
qu'une mauvaise modification ne peut pas arrêter le démon. Définir des valeurs via la
CLI ou la GUI reste strictement validé. Une *clé de version* mal formée (par ex.
`"eight"`) reste une erreur bloquante.
:::

Gérez-les avec [`yerd set php --only <version>`, `yerd php ini` et `yerd php pool`](cli/php#custom-ini-directives) ou la carte **Configuration par version** de l'application de bureau.

`[php.xdebug."<version>"]` (schéma v29) contient les réglages de
l'interrupteur [Xdebug intégré](../guide/xdebug) pour une version installée.

| Clé       | Type TOML          | Signification                                                           |
| --------- | ------------------ | ----------------------------------------------------------------------- |
| `enabled` | bool               | Indique si le pool FPM de cette version charge Xdebug.                  |
| `modes`   | tableau de chaînes | La liste `xdebug.mode` : parmi `debug`, `develop`, `coverage`, `profile`, `trace`, `gcstats`. Ne doit pas être vide ; `off` n'est pas un mode. |
| `start`   | chaîne             | `always` (`xdebug.start_with_request = yes`) ou `trigger` (`= trigger`). |

```toml
[php.xdebug."8.4"]
enabled = true
modes = ["debug"]
start = "always"
```

Une entrée n'est écrite que lorsqu'elle diffère de la valeur par défaut (désactivé,
`["debug"]`, `always`) : désactiver Xdebug avec les modes par défaut supprime donc la
table de la version, et une configuration jamais modifiée n'a aucune `[php.xdebug]`.
Les modes sont stockés triés et dédoublonnés. Comme les trois tables ci-dessus, cette
table se charge avec tolérance : une entrée avec une liste de modes inconnue ou vide,
un `start` inconnu ou absent, un `modes` absent, ou une clé de version
[ancienne](../guide/php-versions#legacy-php-versions) est écartée en silence (un
`enabled` absent est lu comme `false`). Une clé de version mal formée, ou une clé autre
que ces trois-là dans une entrée, reste une erreur bloquante. Désinstaller une version
supprime son entrée.

Tant que Xdebug est activé pour une version, Yerd passe `xdebug.mode`,
`xdebug.start_with_request` et `opcache.jit` sur la ligne de commande de FPM ; toute
entrée libre de `[php.directives]` portant l'un de ces trois noms n'est donc **pas
rendue** dans le pool de cette version (elle revient quand Xdebug est désactivé).
Les autres directives `xdebug.*`, comme `xdebug.client_port` ou `xdebug.idekey`,
s'appliquent toujours et remplacent les valeurs gérées. Gérez cette table avec
[`yerd xdebug`](cli/xdebug) ou la section Xdebug de la carte
**Configuration par version** de l'application de bureau.

`[php.extensions]` associe une **chaîne de version de PHP** à un tableau d'extensions personnalisées à charger à la fois dans le pool FPM et dans la CLI de cette version. Elle est écrite sous forme de tableau de tables par version et entièrement omise quand elle est vide. Comme un `.so` natif est lié par son ABI à une version mineure de PHP, une entrée ne s'applique qu'à la version sous laquelle elle est indexée.

| Champ  | Type TOML | Signification                                                           |
| ------ | --------- | ----------------------------------------------------------------------- |
| `name` | chaîne    | Identifiant de suppression et d'affichage (par défaut, le nom de base du `.so` lors de l'ajout). |
| `path` | chaîne    | Chemin absolu vers le `.so`. Validé comme frontière de sécurité : doit être absolu, se terminer par `.so` et ne contenir aucun caractère de contrôle, NUL, `"` ni `$` (les espaces sont autorisés, car la valeur ini rendue est entre guillemets doubles, et `$` est rejeté parce que PHP y interpolerait `${VAR}`). |
| `zend` | bool      | Charger en tant que `zend_extension` plutôt que comme simple `extension`. |

```toml
[[php.extensions."8.5"]]
name = "scrypt"
path = "/opt/homebrew/lib/php/pecl/20250925/scrypt.so"
zend = false
```

Gérez-la avec [`yerd php ext`](cli/php#custom-extensions) ou la section Extensions de la carte **Configuration par version** de l'application de bureau plutôt qu'à la main : la CLI et le démon **testent le chargement** de chaque `.so` avant d'enregistrer. Les noms doivent être uniques au sein d'une version ; un doublon ou un chemin invalide rend toute la configuration invalide.

### `[parked]` {#parked}

Les répertoires que vous avez « parqués » : chaque sous-répertoire immédiat devient un site servi sous `<dirname>.<tld>`. Voir [Sites](../guide/sites).

| Clé     | Type TOML          | Signification                        | Défaut  |
| ------- | ------------------ | ------------------------------------ | ------- |
| `paths` | tableau de chaînes | Chemins des répertoires parqués.     | `[]`    |
| `claims` | table (`docroot → claim`) | Noms sans suffixe détenus par les dossiers parqués. Maintenue par le démon. | vide |

Les chemins sont stockés **tels quels** sous forme de chaînes UTF-8 et ne sont **pas canonicalisés** par la couche de configuration : `"/srv/foo"` et `"/srv/foo/"` sont des entrées distinctes. Ils sont conservés triés et sans doublons. Un chemin vide est rejeté (`ParkedPathEmpty`).

```toml
[parked]
paths = ["/Users/you/Sites", "/Users/you/work"]
```

`claims` est écrite par le démon, pas à la main. Un dossier nommé d'après un domaine (`laravel.com`) est servi sous son nom sans suffixe (`laravel`), et chaque dossier de ce type reçoit une entrée `[parked.claims."<docroot>"]` indexée par sa racine de documents exacte à l'octet près, avec le `name` qu'il détient et `url_synced` (`false` uniquement tant qu'un site renommé lors d'une mise à jour attend encore sa mise à jour unique d'URL `WordPress`/`CodeIgniter`). Une réservation garde le nom attaché à ce dossier quand un autre dossier le réclame plus tard ; le démon ajoute et élague les entrées après chaque analyse. Une entrée avec un `name` invalide est écartée au chargement. Voir [Sites](../guide/sites#parking-a-directory).

```toml
[parked.claims."/Users/you/Sites/laravel.com"]
name = "laravel"
url_synced = true
```

### `[[linked]]` {#linked}

Sites enregistrés explicitement, chacun sous forme d'entrée de tableau de tables. L'ordre est préservé à l'aller-retour.

| Clé             | Type TOML | Signification                                      |
| --------------- | --------- | -------------------------------------------------- |
| `name`          | chaîne    | Nom du site (le sous-domaine sous votre TLD).      |
| `document_root` | chaîne    | Chemin du répertoire du projet du site.            |
| `web_subpath`   | chaîne    | Racine web servie, relative à `document_root`. Facultatif. |
| `php`           | chaîne    | Version PHP épinglée pour ce site (par ex. `"8.3"`). Facultative : en son absence, le site suit `[php] default`. |
| `secure`        | booléen   | Indique si HTTPS est activé pour ce site.          |
| `kind`          | chaîne    | `"linked"` ou `"parked"`.                          |

`name`, `document_root`, `secure` et `kind` sont obligatoires dans chaque entrée. `php` n'est écrit que pour un site épinglé (`yerd use <site> <version>`) ; `yerd link` l'omet et `yerd use <site> --default` le retire. `name`, `php` et `kind` sont validés par `yerd-core` ; par exemple, un nom de site invalide comme `"FOO.BAR"` est rejeté. Les noms des sites liés doivent être uniques : un doublon produit `DuplicateLinkedSite`.

`web_subpath` est le répertoire réellement servi, relatif à `document_root` (par ex. `"public"` pour Laravel ; vide ou absent signifie « servir la racine de documents elle-même »). Il est **facultatif et omis du fichier quand il est vide** : un site servi depuis la racine de son projet n'a donc pas de ligne `web_subpath`. Ce doit être un simple chemin relatif : un chemin absolu ou contenant `..` est rejeté (`WebRootEscapes`), afin qu'une valeur éditée à la main ne puisse jamais sortir du projet. Yerd le définit normalement pour vous via la détection du framework ; voir [Racine web](../guide/sites#web-root-the-served-directory).

```toml
[[linked]]
name = "api"
document_root = "/Users/you/projects/api"
web_subpath = "public"
php = "8.3"
secure = true
kind = "linked"
```

### `[[overrides]]` {#overrides}

Surcharges par site pour les sites **parqués**, chacune sous forme d'entrée de tableau de tables. Un site parqué est sinon entièrement dérivé d'un listage de répertoire et n'a donc aucun endroit où conserver une version PHP personnalisée ou un drapeau HTTPS. Plutôt que de le promouvoir en site lié (ce qui changerait son type), le démon enregistre la surcharge ici et la réapplique lors de l'analyse du répertoire, en laissant le site parqué.

| Clé        | Type TOML | Signification                                                 |
| ---------- | --------- | ------------------------------------------------------------- |
| `path`     | chaîne    | Chemin de la racine de documents du site parqué. **Obligatoire.** |
| `php`      | chaîne    | Version PHP fixée. Omettez-la pour hériter de la valeur globale par défaut. |
| `secure`   | booléen   | Drapeau HTTPS fixé. Omettez-le pour hériter (désactivé).      |
| `web_root` | chaîne    | Racine web fixée, relative à `path`. Omettez-la pour la détection automatique. |
| `front_controller` | booléen | Mode contrôleur frontal fixé. Omettez-le pour le dériver automatiquement de la détection. |

`php`, `secure`, `web_root` et `front_controller` sont tous facultatifs : omettre une clé signifie « hériter » (ou, pour `web_root`/`front_controller`, « dériver automatiquement à chaque analyse »). Une entrée peut en fixer une, plusieurs ou (inutilement) aucune. Le sérialiseur ignore les clés omises, si bien qu'une surcharge partielle reste propre sur disque. Comme `web_subpath` pour un site lié, `web_root` doit être un simple chemin relatif à l'intérieur du projet (sinon `WebRootEscapes`). Définir `web_root` est ce que fait `yerd root <parked-site> <path>` ; définir `front_controller` est ce que fait `yerd front-controller <parked-site> on|off`.

`front_controller = true` fait passer chaque requête par l'`index.php` à la racine du site (le bon comportement pour un framework à contrôleur frontal unique comme Laravel ou Symfony) ; `false` exécute directement un `.php` nommé sous la racine servie (PHP multipage classique). En son absence, le mode est dérivé automatiquement : un framework servi depuis un sous-répertoire (`web_root`/`web_subpath` non vide) passe par défaut en mode contrôleur frontal, tandis que WordPress (quelle que soit l'organisation) et les sites simples servis depuis la racine passent par défaut en exécution directe. La même clé est acceptée dans une entrée `[[linked]]`.

::: warning L'exécution directe expose chaque `.php` de la racine servie
En exécution directe (le défaut pour un site simple servi depuis la racine), tout fichier `.php` réel sous la racine servie est exécutable par URL, y compris un `phpinfo.php` oublié ou un vieil outil d'administration. Si le site est exposé au-delà du loopback via un tunnel, ces fichiers sont accessibles à distance. Définissez `front_controller = true` (ou faites pointer `web_root` vers un répertoire public propre) pour faire tout passer par `index.php`.
:::

```toml
# Pin PHP, HTTPS, and the served web root for one parked site...
[[overrides]]
path = "/Users/you/Sites/blog"
php = "8.4"
secure = true
web_root = "public"

# ...and only HTTPS for another (PHP and web root inherit / auto-detect).
[[overrides]]
path = "/Users/you/Sites/wiki"
secure = false
```

::: warning `path` doit correspondre à l'octet près
La clé `path` est la chaîne de la racine de documents du site parqué, stockée **à l'octet près et jamais canonicalisée** : elle doit correspondre exactement au chemin produit par l'analyse des répertoires du démon. Ne la canonicalisez pas, ne la tronquez pas et n'ajoutez pas de barre oblique finale à la main, sinon la surcharge ne sera pas appliquée. Un `path` vide est rejeté (`OverridePathEmpty`).
:::

### `[services.<id>]` {#services-id}

Services installés, une table par moteur, indexée par son `id`
(`mysql`, `mariadb`, `postgres`, `mongodb`, `clickhouse`, `redis`, `meilisearch`, `elasticsearch` ou `versitygw`). Un id de service inconnu fait échouer
la validation (`UnknownService`). Voir [Services et bases de données](../guide/services).

| Clé         | Type TOML      | Signification                                      | Défaut  |
| ----------- | -------------- | -------------------------------------------------- | ------- |
| `version`   | chaîne         | Version installée à laquelle ce moteur est fixé.   | non défini |
| `port`      | entier (u16)   | Port loopback sur lequel écoute le moteur.         | non défini |
| `secondary_port` | entier (u16) | Un second port loopback, pour un moteur qui en ouvre deux. Seul ClickHouse l'utilise aujourd'hui : son port de protocole natif (`yerd service set-port clickhouse <port> --native`). Schéma v44. | la valeur par défaut du type (`9000` pour ClickHouse), omis quand non défini |
| `enabled`   | booléen        | Si le démon démarre le service au lancement (`yerd service set-autostart`). | `true` (`false` pour `[services."reverb:<site>"]` par site) |
| `overrides` | table          | Directives de configuration libres du moteur (voir ci-dessous). | vide |

`version`, `port` et `secondary_port` sont omis du format filaire quand ils ne sont pas définis ; `enabled` porte toujours une valeur.

::: tip Astuce
`enabled` détermine si le démon démarre automatiquement le service au lancement. `stop` ne le modifie pas ; `yerd service set-autostart <id> off` garde un moteur arrêté au lancement, sans l'arrêter s'il tourne. Voir [Services et bases de données](../guide/services#auto-start-on-boot).
:::

```toml
[services.mysql]
version = "8.4"
port = 3306
enabled = true

[services.redis]
version = "8"
port = 6379
enabled = true

[services.clickhouse]
version = "26.8.78.4"
port = 8123
secondary_port = 9000
enabled = true
```

Vous les gérez normalement via les commandes [`yerd service`](../reference/cli/services) plutôt qu'à la main.

`[services.<id>.overrides]` (schéma v22) est une table chaîne-vers-chaîne de **directives
libres pour le propre fichier de configuration du moteur**. À chaque démarrage, Yerd les
rend dans le fichier annexe `conf.d/10-yerd.<ext>` de ce service, que la configuration
gérée par Yerd inclut *après* ses propres réglages : une surcharge l'emporte donc sur la
valeur par défaut de Yerd pour la même directive. Vide par défaut, et entièrement omise
du fichier quand elle est vide. En définir une ne redémarre jamais rien : elle atteint le
moteur au prochain démarrage ou redémarrage, exactement comme `port`.

Seuls les moteurs dotés d'un fichier de configuration acceptent des surcharges : `mysql`, `mariadb`,
`postgres`, `redis`, `clickhouse` et `elasticsearch`. Chacun a son propre dialecte : des lignes `my.cnf`
pour MySQL/MariaDB (`.cnf`), des lignes `postgresql.conf` pour PostgreSQL et des lignes
`redis.conf` pour Redis (`.conf`), des éléments XML de premier niveau de
`<clickhouse>` pour ClickHouse (`.xml`), qui n'accepte que des réglages serveur de premier
niveau : un nom à points est donc refusé (voir
[ClickHouse](../guide/services#clickhouse-overrides)), et des réglages
`elasticsearch.yml` à plat pour Elasticsearch (`.yml`), que Yerd copie dans
l'`elasticsearch.yml` qu'il génère car Elasticsearch n'a aucune directive
d'inclusion (voir [Elasticsearch](../guide/services#elasticsearch-overrides)). Meilisearch, MongoDB et Reverb sont
pilotés par argv/env ; ils n'ont donc aucun fichier de configuration à surcharger et n'en
conservent aucune.

Les noms doivent commencer par une lettre ou `_` et n'utiliser que des lettres, chiffres, `.`, `_`,
`-`. Les valeurs font ≤ 512 octets, sans caractère de contrôle, `;` ni `#` (et, hors
PostgreSQL, ClickHouse et Elasticsearch, sans guillemets : un guillemet non apparié fait échouer tout le chargement de
la configuration). La validation porte **uniquement sur la forme** : que le moteur accepte
une directive relève du moteur. Les directives que Yerd gère via des chemins typés sont
réservées : le port, le répertoire de données, le socket, le fichier pid, la journalisation,
l'`init-file` d'amorçage de MySQL/MariaDB, l'écoute sur le loopback, et les directives
`include` propres aux moteurs (pour ClickHouse, également ses autres écouteurs, ses
utilisateurs et ses réglages de sauvegarde ; pour Elasticsearch, également les noms du
cluster et du nœud, la découverte, l'apprentissage automatique, le téléchargeur GeoIP, tout
réglage `xpack.security.` et `transport.profiles.`, et les formes en éléments de liste
comme `http.bind_host.0`). La correspondance est insensible à la casse dans tous les
dialectes, et la famille MySQL confond aussi `-` et `_` : `Bind_Address` est donc refusé
tout comme `bind-address`.

```toml
[services.mysql.overrides]
max_allowed_packet = "256M"
max_connections = "500"
sql_mode = "STRICT_TRANS_TABLES,NO_ZERO_IN_DATE,NO_ZERO_DATE"

[services.redis.overrides]
maxmemory = "256mb"
maxmemory-policy = "allkeys-lru"
```

::: tip Cette table se charge avec tolérance
Comme pour `[php.directives]`, une entrée invalide ou réservée éditée à la main ici ne fait
jamais échouer le chargement : elle est écartée en silence tandis que ses voisines valides
sont conservées, si bien qu'une mauvaise modification ne peut pas arrêter le démon. Une
table de surcharges sous un service qui n'en accepte aucune
(`meilisearch`, `mongodb`, `versitygw`, `reverb:<site>`) est inerte plutôt que fatale. Définir une valeur
via la CLI ou l'application de bureau reste strictement validé, et refuse une directive
réservée avec une indication nommant la commande qui la gère.
:::

Gérez-les avec [`yerd service set` / `unset` / `overrides`](cli/services#configuration)
ou la boîte de dialogue **Surcharges de configuration** de l'application de bureau. Les
modifications manuelles qui doivent rester intactes ont leur place dans le propre fichier
`conf.d/50-local.<ext>` du service plutôt qu'ici ; voir
[Surcharges de configuration des services](../guide/services#service-configuration-overrides).

### `[mail]` {#mail}

Le serveur SMTP intégré de capture des e-mails : un collecteur à la manière de Herd qui accepte les e-mails sur un port loopback et les stocke pour les consulter dans l'application de bureau. **La capture est activée par défaut.**

| Clé       | Type TOML     | Signification                                          | Défaut  |
| --------- | ------------- | ------------------------------------------------------ | ------- |
| `enabled` | booléen       | Indique si le démon démarre le serveur de capture au lancement. | `true`  |
| `port`    | entier (u16)  | Port loopback sur lequel le serveur de capture écoute, sur `127.0.0.1`. | `2525`  |

Lorsqu'il est activé, le démon écoute sur `port` à l'adresse `127.0.0.1` ; un port occupé n'est pas bloquant : le démon le journalise et fonctionne sans que la capture écoute. La validation rejette `port = 0` (`MailPortZero`).

Comme la valeur par défaut de la section (activée, port `2525`) est le cas courant, le sérialiseur **omet entièrement `[mail]` lorsqu'elle correspond à la valeur par défaut** : un fichier par défaut n'a donc aucune table `[mail]`. La table n'est écrite qu'une fois qu'une valeur diffère de la valeur par défaut.

```toml
[mail]
enabled = true
port = 2525
```

### `[dumps]` {#dumps}

Réglages de télémétrie de l'extension partagés par [Insights](../guide/laravel-dumps) et son Flux en direct. Le serveur de dumps reçoit les trames de télémétrie par requête de l'extension `yerd-php-ext` ; cette section en est la source de vérité durable. **Activé par défaut** : `enabled` est l'interrupteur global de capture, et les sites réellement enregistrés se choisissent site par site dans [`[insights]`](#insights).

| Clé       | Type TOML     | Signification                                                       | Défaut  |
| --------- | ------------- | ------------------------------------------------------------------- | ------- |
| `enabled` | booléen       | Interrupteur global de capture de l'extension. À `false`, aucun site n'envoie les paramètres de trace de l'extension, seul le temps des requêtes est donc enregistré. | `true`  |
| `port`    | entier (u16)  | Port loopback sur lequel écoute le serveur de dumps et auquel l'extension se connecte. | `2304`  |
| `persist` | booléen       | À `false`, le tampon est vidé à chaque nouvelle requête (vue de la dernière requête) ; `true` accumule d'une requête à l'autre. | `false` |
| `features`| table         | Interrupteurs de capture par fonctionnalité (voir ci-dessous).      | vide    |

La validation rejette `port = 0` (`DumpsPortZero`).

`[dumps.features]` est une table nom de fonctionnalité → booléen. Les clés sont `dumps`, `queries`, `jobs`, `views`, `requests`, `logs`, `cache` et `http`. **Une clé absente signifie « activé »** (sauf `http`, désactivé par défaut) ; la table n'a donc besoin d'entrées que pour les fonctionnalités que vous avez modifiées. Une table vide est omise du fichier, tout comme l'ensemble de la table `[dumps]` lorsqu'elle correspond à la valeur par défaut (activée, port `2304`, aucune modification).

Le démon écrit toujours un miroir d'exécution `{state}/dumps/state.json` pour les anciennes extensions, mais son `enabled` vaut toujours `false` : une extension actuelle reçoit ses instructions du proxy à chaque requête, et une ancienne reste inerte au lieu de capturer tous les sites.

```toml
[dumps]
enabled = false   # only written when capture is switched off
port = 2304
persist = false

[dumps.features]
queries = false   # absent keys default to on; only the off ones need listing
```

### `[tunnel]` {#tunnel}

État persistant du [partage de sites](../guide/sharing) : tunnels nommés Cloudflare, mots de passe de partage et [fournisseurs de tunnel](../guide/sharing#tunnel-providers). Tout est **vide ou à sa valeur par défaut au départ** : l'ensemble de la table `[tunnel]` est omis du fichier jusqu'à ce que vous créiez un tunnel nommé, exposiez un site, définissiez un mot de passe de partage, choisissiez un fournisseur par défaut ou configuriez ngrok. L'état des tunnels rapides n'est jamais conservé (il ne vit que dans le démon en cours d'exécution).

| Clé / sous-table | Forme                     | Signification                                                 |
| ---------------- | ------------------------- | ------------------------------------------------------------- |
| `default_provider` | `cloudflare` \| `ngrok` \| `zrok` | Le fournisseur utilisé par les nouveaux partages. Par défaut `cloudflare` (omis du fichier tant que c'est le cas). |
| `[tunnel.named]` | table `name → uuid`       | Les tunnels nommés créés sur votre compte Cloudflare.         |
| `[tunnel.sites]` | table `site → hostname`   | Noms d'hôte publics par site exposés via le tunnel nommé.     |
| `[tunnel.passwords]` | table `site → password` | Mots de passe de partage par site (authentification HTTP basic, nom d'utilisateur quelconque) pour tous les types de tunnel. |
| `[tunnel.ngrok]` | `authtoken`, `domain` (deux chaînes facultatives) | L'authtoken de l'agent ngrok et un domaine statique facultatif, sous forme de nom d'hôte nu (`name.ngrok-free.app`). |

La validation rejette les clés ou valeurs vides (`TunnelEntryEmpty`), un nom d'hôte `[tunnel.sites]` qui n'est pas un nom DNS plausible (`TunnelHostnameInvalid`), toute clé ou UUID contenant des caractères dangereux pour un chemin ou du YAML (`TunnelKeyInvalid`), et un mot de passe vide, de plus de 128 octets ou contenant un caractère de contrôle (`TunnelPasswordInvalid`). Les mots de passe sont stockés en clair dans le fichier de configuration `0600` et ne sont jamais renvoyés via l'IPC ; définissez-les avec `yerd tunnel password` plutôt qu'à la main. Un authtoken `[tunnel.ngrok]` doit compter de 1 à 256 caractères ASCII visibles, sans espace et sans commencer par `-` (`TunnelNgrokAuthtokenInvalid`), et son domaine doit être un nom DNS plausible (`TunnelNgrokDomainInvalid`). L'authtoken est en clair dans le fichier de configuration `0600` et n'est jamais renvoyé que masqué via l'IPC ; définissez-le avec `yerd tunnel ngrok token` plutôt qu'à la main. Le jeton de compte zrok n'est pas stocké ici : zrok le conserve dans son propre environnement sous le répertoire de données. Le certificat du compte et les identifiants de chaque tunnel ne sont **pas** stockés ici : ils se trouvent dans un répertoire `0700` appartenant au démon, jamais dans le fichier de configuration.

```toml
[tunnel]
default_provider = "ngrok"

[tunnel.named]
my-tunnel = "6ff42ae2-765d-4adf-8112-31c55c1551ef"

[tunnel.sites]
app = "app.example.com"

[tunnel.passwords]
app = "let-me-in"

[tunnel.ngrok]
authtoken = "2fXk..."
domain = "demo.ngrok-free.app"
```

Tant qu'au moins une entrée `[tunnel.sites]` existe (et que vous êtes connecté avec un tunnel créé), le démon démarre le tunnel nommé à chaque lancement. Supprimer le dernier nom d'hôte l'arrête et le maintient arrêté d'un redémarrage à l'autre.

### `[groups]` {#groups}

Groupes de sites définis par l'utilisateur pour la vue Sites de l'application de bureau. Il s'agit uniquement d'une couche d'organisation : les groupes n'affectent pas le routage. Les deux champs sont **vides par défaut** ; l'ensemble de la table `[groups]` est donc omis du fichier jusqu'à ce que vous créiez un groupe.

| Clé       | Type TOML          | Signification                                                 |
| --------- | ------------------ | ------------------------------------------------------------- |
| `order`   | tableau de chaînes | Noms d'affichage des groupes, dans l'ordre d'affichage.       |
| `members` | table (`site → group`) | Appartenance de chaque site à un groupe, indexée par nom de site. |

L'appartenance est indexée par **nom de site**, pas par racine de documents : un groupe s'applique donc aussi bien aux sites parqués qu'aux sites liés, sans toucher à leur propre enregistrement. Un site absent de `members` n'appartient à aucun groupe : la GUI l'affiche dans la section de son dossier parqué, ou sous Liés. `Unallocated` reste réservé comme nom de groupe.

Règles de validation (appliquées par `Config::validate`) : chaque nom de `order` doit être non vide (`GroupNameEmpty`) et unique, sans tenir compte de la casse ASCII (`GroupDuplicate`) ; le nom `Unallocated` est réservé quelle que soit sa casse et rejeté (`GroupNameReserved`) ; et chaque valeur de `members` doit désigner un groupe présent dans `order`, là aussi sans tenir compte de la casse (`GroupMemberDangling`). L'existence d'un site indexé n'est pas vérifiée : les sites parqués sont découverts sur le disque à chaque analyse et n'ont aucun enregistrement de configuration à comparer.

```toml
[groups]
order = ["Blog", "Shop"]

[groups.members]
api = "Blog"
```

### `[favourites]` {#favourites}

Sites marqués d'une étoile dans l'application de bureau. Il s'agit uniquement d'une couche d'organisation : les favoris n'affectent pas le routage. **Vide par défaut** ; l'ensemble de la table `[favourites]` est donc omis du fichier jusqu'à ce que vous marquiez un site d'une étoile.

| Clé     | Type TOML          | Signification                                   |
| ------- | ------------------ | ----------------------------------------------- |
| `sites` | tableau de chaînes | Noms en minuscules des sites favoris.           |

Comme pour l'appartenance aux `[groups]`, les entrées sont indexées par **nom de site** et ne sont pas comparées aux sites existants : un favori pour un site délié ou déparqué depuis est simplement ignoré.

```toml
[favourites]
sites = ["blog"]
```

### `[added]` {#added}

Date d'ajout de chaque site à Yerd, en secondes Unix. L'Aperçu de l'application de bureau l'utilise pour la liste **Ajoutés récemment** ; elle n'affecte pas le routage. Le démon la maintient, vous n'avez donc jamais besoin de la modifier : lier ou créer un site enregistre l'heure (lier un dossier parqué conserve son heure de parcage), et un site parqué est enregistré la première fois qu'une analyse le trouve. **Vide par défaut** ; l'ensemble de la table `[added]` est donc omis du fichier jusqu'à ce que quelque chose soit enregistré.

| Clé                | Type TOML                     | Signification                                                           |
| ------------------ | ----------------------------- | ----------------------------------------------------------------------- |
| `baseline_pending` | tableau de chaînes            | Racines parquées dont les sites existants doivent encore être enregistrés comme non datés. Définie par la migration v33 → v34 ; une racine en sort dès qu'une analyse trouve un site en dessous. Omise quand elle est vide. |
| `[added.linked]`   | table (`name → seconds`)      | Dates d'ajout des sites **liés**, indexées par nom de site.             |
| `[added.parked]`   | table (`docroot → seconds`)   | Dates de première détection des sites **parqués**, indexées par racine de documents exacte à l'octet près. |

Une valeur de `0` signifie que le site existait avant que Yerd n'enregistre les dates d'ajout. Il est affiché comme non daté, et conserver l'entrée empêche que le site soit horodaté plus tard. La mise à jour vers v34 enregistre à `0` chaque site parqué déjà servi, afin que les projets existants n'inondent pas la liste Ajoutés récemment ; les sites liés existants n'ont simplement pas d'entrée.

Comme pour `[domains]`, les sites parqués sont indexés par racine de documents : renommer un dossier donne donc une nouvelle date au site. Une entrée est supprimée quand son site est délié ou n'est plus servi, sauf tant que son dossier parqué est absent (un disque démonté), afin que la date survive jusqu'à son retour. Délier un site situé dans un dossier parqué reporte sa date sur l'entrée parquée.

```toml
[added.linked]
blog = 1764100000

[added.parked]
"/Users/you/Sites/api" = 0
```

### `[insights]` {#insights}

Réglages d'[Insights](../guide/laravel-dumps). **Vide par défaut** : l'ensemble de la table est omis jusqu'à ce qu'un site commence à enregistrer ou qu'un seuil change, et `[insights.thresholds]` est omise tant que chaque seuil est à sa valeur par défaut.

| Clé     | Type TOML          | Signification                                              |
| ------- | ------------------ | ---------------------------------------------------------- |
| `sites` | tableau de chaînes | Noms en minuscules des sites dont l'enregistrement Insights est activé. Comme pour `[favourites]`, les entrées sont indexées par nom de site et ne sont pas comparées aux sites existants. Omise quand elle est vide. |

`[insights.thresholds]` règle la détection des problèmes. Chaque clé a sa propre valeur par défaut, et un changement s'applique aux requêtes enregistrées ensuite.

| Clé               | Type TOML     | Signification                                                       | Défaut  |
| ----------------- | ------------- | ------------------------------------------------------------------- | ------- |
| `n_plus_one_min`  | entier (u32)  | Nombre de répétitions d'une même forme de requête depuis un même point d'appel comptant comme un N+1. | `5` |
| `duplicate_min`   | entier (u32)  | Nombre de requêtes identiques (même SQL et mêmes liaisons) comptant comme un doublon. | `2` |
| `slow_query_ms`   | entier (u32)  | Une requête plus lente que ce nombre de millisecondes est lente.     | `100`   |
| `large_read_rows` | entier (u32)  | Une lecture sans `LIMIT` renvoyant au moins ce nombre de lignes est une lecture volumineuse. | `1000` |
| `max_queries`     | entier (u32)  | Une requête HTTP exécutant plus de ce nombre de requêtes SQL est signalée. | `50` |

La validation rejette un seuil de `0`, ainsi qu'un `duplicate_min` inférieur à `2` (`InsightsThresholdInvalid`).

```toml
[insights]
sites = ["blog"]

[insights.thresholds]
n_plus_one_min = 5
duplicate_min = 2
slow_query_ms = 250
large_read_rows = 1000
max_queries = 50
```

### `[domains]` {#domains}

Personnalisation des domaines d'un site **ou d'un proxy d'hôte complet** : le domaine principal (canonique) et les éventuels alias, sous-domaines et jokers supplémentaires auxquels il répond. **Vide par défaut** : l'ensemble de la table `[domains]` est omis jusqu'à ce que vous personnalisiez quelque chose avec [`yerd domain`](./cli/domains). Un site ou un proxy non personnalisé ne répond qu'à son apex par défaut `<name>.<tld>` ; les sous-domaines ne se résolvent **pas** implicitement.

La table est répartie par catégorie de demandeur, les deux premières reflétant `[[overrides]]` :

| Clé                | Type TOML                 | Signification                                                   |
| ------------------ | ------------------------- | --------------------------------------------------------------- |
| `[domains.linked]` | table (`name → delta`)    | Deltas des sites **liés**, indexés par nom de site.             |
| `[domains.parked]` | table (`docroot → delta`) | Deltas des sites **parqués**, indexés par racine de documents exacte à l'octet près. |
| `[domains.proxy]`  | table (`name → delta`)    | Deltas des **proxys d'hôte complet**, indexés par nom de proxy. |

Indexer les sites liés par nom et les sites parqués par racine de documents correspond à `[[overrides]]` : le routage survit ainsi au renommage d'un répertoire, et un site parqué conserve ses domaines sans enregistrement de configuration propre.

Chaque entrée est un **delta** par rapport à l'apex par défaut, avec trois champs facultatifs :

| Champ        | Type TOML          | Signification                                                        |
| ------------ | ------------------ | -------------------------------------------------------------------- |
| `added`      | tableau de chaînes | Domaines supplémentaires auxquels le site répond (exacts ou joker à un seul label). |
| `suppressed` | tableau de chaînes | Domaines par défaut à retirer (uniquement l'apex).                   |
| `primary`    | chaîne             | Le domaine canonique (doit être exact, jamais un joker).             |

Les valeurs sont stockées sous forme de **sous-parties** (la partie à gauche du TLD, exactement comme le routeur les compare), pas de FQDN complets. Avec le TLD `test`, `corp.test` est stocké comme `corp`, `*.blog.test` comme `*.blog`, et l'apex `blog.test` comme `blog`. Un `*` le plus à gauche est un joker à un seul label (`*.blog` correspond à `api.blog.test`, jamais à `x.api.blog.test`).

`Config::validate` n'applique que des règles structurelles (aucun doublon dans `added` ; `added` et `suppressed` disjoints ; `primary` n'est pas un joker). L'appartenance au TLD, l'unicité entre sites et la règle « garder au moins un domaine exact » sont appliquées par le démon, seul à voir les sites parqués sur le disque.

```toml
[domains.linked.blog]
added = ["corp", "*.blog"]
suppressed = ["blog"]
primary = "corp"

[domains.parked."/Users/me/Sites/shop"]
added = ["shop-staging"]
```

### `[[proxies]]` {#proxies}

Proxys inverses d'hôte complet : un hôte `<name>.<tld>` transféré en totalité vers un
service en cours d'exécution, sans PHP ni racine de documents. **Vide par défaut** (le
tableau est omis du fichier) jusqu'à ce que vous en ajoutiez un avec [`yerd proxy`](./cli/proxies).
L'ordre est préservé à l'aller-retour.

| Champ    | Type TOML | Signification                                                   |
| -------- | --------- | --------------------------------------------------------------- |
| `name`   | chaîne    | Un ou plusieurs labels DNS séparés par des points (`reverb`, `api.account`). `<name>.<tld>` est son domaine **par défaut** ; [`[domains.proxy]`](#domains) peut en ajouter d'autres et, dès qu'un autre domaine exact existe, remplacer ou supprimer le domaine par défaut. |
| `target` | chaîne    | L'URL cible, `http://host:port` ou `https://host:port`.         |
| `secure` | bool      | Indique si le proxy est servi en HTTPS (basculé par `yerd secure`). |

```toml
[[proxies]]
name = "reverb"
target = "http://127.0.0.1:8080"
secure = true
```

### `[proxy_rules]` {#proxy-rules}

Règles de proxy par préfixe de chemin, par site : un chemin d'un site existant est
transféré vers un service tandis que tous les autres chemins sont servis par PHP.
**Vide par défaut** (l'ensemble de la table est omis) jusqu'à ce que vous ajoutiez une
règle. Répartie par catégorie de site exactement comme `[domains]` : les règles des
sites liés sont indexées par nom de site, celles des sites parqués par racine de
documents exacte à l'octet près, afin que le routage survive au renommage d'un répertoire.

| Clé                    | Type TOML                       | Signification                                 |
| ---------------------- | ------------------------------- | --------------------------------------------- |
| `[proxy_rules.linked]` | table (`name → array of rules`) | Règles des sites **liés**, indexées par nom.  |
| `[proxy_rules.parked]` | table (`docroot → array`)       | Règles des sites **parqués**, indexées par racine de documents. |

Chaque règle est une table `{ prefix, target }`. Supprimer la dernière règle d'un site
retire entièrement sa clé, si bien que le fichier fait l'aller-retour à l'identique, octet pour octet.

```toml
[[proxy_rules.linked.myapp]]
prefix = "/app"
target = "http://127.0.0.1:8080"
```

`Config::validate` applique les règles structurelles qu'il peut voir (noms de proxy
uniques entre proxys et par rapport aux sites liés ; préfixes de règles d'un site
uniques ; aucune cible pointant vers un hôte `.<tld>`). Les collisions avec les sites
parqués et la protection contre les boucles vers ses propres ports en loopback sont
appliquées par le démon, seul à connaître les ports effectivement ouverts et à voir
les sites parqués sur le disque.

### `[route_rules]` {#route-rules}

Règles de **routage** par préfixe de chemin, par site (schéma v21) : les URI sous un
préfixe qui ne correspondent à aucun fichier réel sont traitées par une cible *à
l'intérieur du site*. **Vide par défaut** (l'ensemble de la table est omis) jusqu'à ce
que vous ajoutiez une règle. Répartie par catégorie de site exactement comme
`[proxy_rules]` et `[domains]` : les règles des sites liés sont indexées par nom de site,
celles des sites parqués par racine de documents exacte à l'octet près, afin que le
routage survive au renommage d'un répertoire.

| Clé                    | Type TOML                       | Signification                                 |
| ---------------------- | ------------------------------- | --------------------------------------------- |
| `[route_rules.linked]` | table (`name → array of rules`) | Règles des sites **liés**, indexées par nom.  |
| `[route_rules.parked]` | table (`docroot → array`)       | Règles des sites **parqués**, indexées par racine de documents. |

Chaque règle est une table `{ prefix, target }`, où `target` est un chemin **relatif à
la racine servie du site**. Supprimer la dernière règle d'un site retire entièrement sa
clé, si bien que le fichier fait l'aller-retour à l'identique, octet pour octet.

```toml
# A legacy portal with a nested Yii/CodeIgniter API at /api
[[route_rules.linked.portal]]
prefix = "/api"
target = "api/index.php"

# A JavaScript SPA: history-API deep links serve the app shell
[[route_rules.linked.dashboard]]
prefix = "/"
target = "index.html"
```

Une règle ne s'applique que lorsque la requête ne correspond à aucun fichier réel,
exactement comme le `try_files $uri $uri/ <target>` de nginx. Une cible `.php` s'exécute
comme contrôleur frontal imbriqué et accepte toutes les méthodes HTTP ; toute autre cible
est servie comme document statique et ne répond qu'à `GET`/`HEAD`. La `target` est
validée comme **chemin relatif sûr** au chargement : un chemin absolu ou contenant `..`
édité à la main est donc une erreur d'analyse bloquante plutôt qu'une faille de sécurité silencieuse.

::: warning Différent de `[proxy_rules]`
Une règle de proxy transfère vers un service HTTP distinct en cours d'exécution ; une
règle de routage se résout vers un fichier dans l'arborescence propre du site. Quand un
site a les deux sur le même préfixe, la règle de proxy l'emporte : elle intercepte la
requête avant même que la résolution PHP ne s'exécute.
:::

Gérez-les avec [`yerd route`](cli/routes), ou **Règles de routage…** dans l'inspecteur
de site de l'application de bureau. Un site dont la racine web contient un `index.html`
et aucun `index.php` obtient automatiquement le routage SPA, sans qu'aucune règle ne soit stockée ici.

### `[response_headers]` {#response-headers}

**En-têtes de réponse** personnalisés par site (schéma v25) et par proxy (schéma
v33) : chacun est ajouté à chaque réponse que Yerd produit pour le site ou le proxy
d'hôte complet, en remplaçant tout en-tête de même nom. **Vide par défaut** (l'ensemble
de la table est omis) jusqu'à ce que vous définissiez un en-tête. Les en-têtes des sites
sont répartis par catégorie de site exactement comme `[route_rules]` : ceux des sites liés
sont indexés par nom de site, ceux des sites parqués par racine de documents exacte à
l'octet près. Les en-têtes des proxys sont indexés par nom de proxy.

| Clé                         | Type TOML                         | Signification                                   |
| --------------------------- | --------------------------------- | ----------------------------------------------- |
| `[response_headers.linked]` | table (`name → array of headers`) | En-têtes des sites **liés**, indexés par nom.   |
| `[response_headers.parked]` | table (`docroot → array`)         | En-têtes des sites **parqués**, indexés par racine de documents. |
| `[response_headers.proxy]`  | table (`name → array of headers`) | En-têtes des **proxys d'hôte complet**, indexés par nom de proxy. |

Chaque en-tête est une table `{ name, value }`, conservée dans l'ordre de définition.
Supprimer le dernier en-tête d'un site retire entièrement sa clé, si bien que le fichier
fait l'aller-retour à l'identique, octet pour octet.

```toml
# CORS for a frontend on app.test calling the api site
[[response_headers.linked.api]]
name = "Access-Control-Allow-Origin"
value = "https://app.test"
```

Chaque entrée est validée au chargement : le nom doit être un nom d'en-tête HTTP valide
et ne pas être l'un de ceux que Yerd gère (`Connection`, `Keep-Alive`, `Transfer-Encoding`,
`Upgrade`, `TE`, `Trailer`, `Content-Length`, `Host` ou tout `Proxy-*`), et la valeur
doit être non vide, sans caractère de contrôle. Une entrée éditée à la main qui échoue
est une erreur d'analyse bloquante, et deux entrées d'un même site partageant un nom
(sans tenir compte de la casse) font échouer la validation. Une clé de proxy ne
désignant aucun proxy configuré est ignorée, et supprimer un proxy retire sa clé.

Gérez-les avec [`yerd header`](cli/headers), ou la carte **En-têtes de réponse** dans
les inspecteurs de site et de proxy de l'application de bureau.

### `[site_processes]` {#site-processes}

Définitions et surcharges des [processus](../guide/site-processes) par site (schéma
v36). **Omise** tant qu'aucun site n'a de processus ou de surcharge. Répartie par
catégorie de site comme `[route_rules]` : les sites liés sont indexés par nom, les sites
parqués par racine de documents exacte à l'octet près.

| Clé | Type TOML | Signification |
| --- | --- | --- |
| `idle_timeout` | entier | Délai d'inactivité du site en minutes, qui remplace `[site_process_defaults].idle_minutes`. Absent, il suit la valeur par défaut. |
| `wake_on_shared` | booléen | Indique si les requêtes de partage et du réseau local peuvent démarrer les processus du site, en remplaçant la valeur par défaut. Absent, il suit la valeur par défaut. |
| `project_trust` | chaîne | `sha256:<hex>` du bloc `[[processes]]` du `.yerd.toml` que vous avez approuvé en dernier. Écrit par Yerd. |
| `[[...processes]]` | tableau de tables | Les définitions, dans l'ordre. Mêmes clés que le [`[[processes]]` du fichier de projet](./project-file#processes) : `name`, `command`, `cwd`, `kind`, `mode`, `ready`, `stop_signal`, `stop_grace`. Les valeurs par défaut sont omises. |

```toml
[site_processes.linked.acme-shop]
idle_timeout = 60

[[site_processes.linked.acme-shop.processes]]
name = "vite"
command = "npm run dev"
ready = { file = "public/hot" }

[[site_processes.linked.acme-shop.processes]]
name = "horizon"
command = "php artisan horizon"
stop_grace = 70
```

Les définitions sont validées au chargement (nom, commande, répertoire de travail et
disponibilité) ; une définition qui échoue est une erreur d'analyse bloquante. Supprimer
le dernier processus et la dernière surcharge d'un site retire sa clé. Gérez-les avec
[`yerd processes`](cli/processes) ou la carte **Processus** de l'inspecteur de site de
l'application de bureau.

### `[site_process_defaults]` {#site-process-defaults}

Les valeurs par défaut globales qu'utilisent les processus de chaque site, sauf si le
site les remplace (schéma v36). **Omise** tant que chaque valeur est celle intégrée, et
chaque clé n'est écrite que lorsqu'elle diffère de sa valeur intégrée. Chaque nombre doit valoir au moins 1.

| Clé | Type TOML | Signification | Intégré |
| --- | --- | --- | --- |
| `idle_minutes` | entier | Minutes sans requête avant l'arrêt des processus `on_request`. | `15` |
| `hold_secs` | entier | Secondes pendant lesquelles une requête autre qu'une page est retenue pendant le démarrage des processus, avant un `503`. | `30` |
| `failure_cooldown_secs` | entier | Secondes pendant lesquelles un démarrage échoué affiche son erreur avant que la requête suivante ne réessaie. | `10` |
| `run_timeout_secs` | entier | Secondes que peut durer un processus `run`. | `600` |
| `alive_secs` | entier | Secondes pendant lesquelles un démon sans vérification de disponibilité doit rester actif pour être considéré comme prêt. | `3` |
| `stop_grace_secs` | entier | Secondes entre le signal d'arrêt et l'arrêt forcé. | `10` |
| `wake_on_shared` | booléen | Indique si les requêtes de partage et du réseau local peuvent démarrer des processus. | `true` |
| `log_max_mb` | entier | Taille en Mio qu'un journal de processus peut atteindre avant d'être tourné vers `<name>.log.1`. | `10` |

```toml
[site_process_defaults]
idle_minutes = 30
stop_grace_secs = 20
```

Gérez-les avec [`yerd processes defaults`](cli/processes#defaults) ou la carte
**Processus des sites** dans les réglages de l'application de bureau.

### `[laravel_rust]` {#laravel-rust}

Le port loopback de chaque site [Laravel Rust](../guide/laravel-rust) (schéma
v37). **Omise** jusqu'à ce que Yerd détecte un site Laravel Rust. Répartie par catégorie
de site comme `[site_processes]` : les sites liés sont indexés par nom, les sites parqués
par racine de documents exacte à l'octet près. Yerd attribue un port dans la plage
`8100`-`8999` la première fois qu'il voit le site et ne le change jamais ; les requêtes
vers les domaines du site sont transférées vers `127.0.0.1:<port>`. En même temps, Yerd
ajoute le processus géré `laravel-rust` du site à `[site_processes]`, afin que
l'application démarre à la première requête. Un port déjà présent ici marque un site
que Yerd a déjà vu : supprimer ce processus (`yerd laravel-rust off`) n'est donc pas
annulé à l'analyse suivante.

```toml
# Laravel Rust app ports, assigned by Yerd.
[laravel_rust.linked]
my-app = 8100

[laravel_rust.parked]
"/Users/you/Sites/shop" = 8101
```

Les ports doivent être non nuls et uniques entre les deux tables, et une clé liée doit
désigner un site `[[linked]]` ; tout le reste fait échouer la validation. Les entrées
sont conservées quand un dossier est supprimé, et lier, délier et déparquer les
reportent comme pour `[site_processes]`. Le fait que Yerd exécute l'application n'est pas
stocké ici : c'est le processus `laravel-rust` du site dans `[site_processes]`, géré avec
[`yerd laravel-rust`](cli/laravel-rust).

### `[laravel_go]` {#laravel-go}

Le port loopback de chaque site [Laravel Go](../guide/laravel-go) (schéma v38),
de forme identique à `[laravel_rust]`. **Omise** jusqu'à ce que Yerd détecte un site
Laravel Go. Les ports proviennent de la même plage `8100`-`8999` et doivent être uniques
entre les deux tables. Le processus géré correspondant dans `[site_processes]` est
`laravel-go`, géré avec [`yerd laravel-go`](cli/laravel-go).

```toml
# Laravel Go app ports, assigned by Yerd.
[laravel_go.linked]
api = 8102

[laravel_go.parked]
"/Users/you/Sites/shop" = 8103
```

### `[web_tools]` {#web-tools}

Les outils web que Yerd sert lui-même (schéma v41). Aujourd'hui, il s'agit
uniquement d'[Adminer](../guide/tooling#adminer), servi sur `adminer.<tld>` une
fois installé. **Omise** tant qu'aucun domaine n'est défini (un `domain = "adminer"` explicite est conservé).

| Clé                  | Type TOML | Signification                                                           | Défaut      |
| -------------------- | --------- | ----------------------------------------------------------------------- | ----------- |
| `adminer.domain`     | chaîne    | Le domaine sur lequel Adminer répond, sans le TLD (`"db"` sert `db.test`). Jamais un joker. | `"adminer"` |

```toml
[web_tools.adminer]
domain = "db"
```

Un domaine joker est une erreur de chargement bloquante (`WebToolWildcardDomain`).
Un site ou un proxy qui revendique le même domaine passe toujours en premier ;
Adminer redevient accessible dès que cette revendication disparaît. Gérez ce
réglage avec [`yerd adminer domain`](cli/tooling#adminer) ou **Modifier** sur la
ligne d'Adminer dans Outils de l'application de bureau.

### `[lan_ports]` {#lan-ports}

Le port sur lequel chaque site [ouvert sur le réseau local](cli/lan#opening-a-site-on-its-own-port)
est servi (schéma v42), de forme identique à `[laravel_rust]` : les sites liés par
nom, les sites parqués par racine de documents. **Omise** tant qu'aucun site n'est
ouvert. Yerd choisit le premier port libre dans `7400`-`7599` quand vous ouvrez un
site et le conserve jusqu'à ce que vous fermiez le site, si bien qu'une URL en
favori ou un QR code scanné reste valide.

```toml
# Sites served on their own LAN port, assigned by Yerd.
[lan_ports.linked]
shop = 7400

[lan_ports.parked]
"/Users/you/Sites/blog" = 7401
```

Les ports doivent être supérieurs ou égaux à 1024, uniques, et non réservés par
un autre réglage (les ports web et de repli, `dns_port`, `lan_setup_port`, `mail.port`, `dumps.port`, le `port` explicite d'un service,
`[laravel_rust]` et `[laravel_go]`). Une clé liée doit désigner un site
`[[linked]]`. Lier, délier et déparquer reportent les entrées. Un port n'est
servi que tant que le mode réseau local (`lan_enabled`) est actif.

### `[network]` {#network}

Le proxy HTTP sortant (schéma v28) que Yerd utilise pour ses propres téléchargements,
ses vérifications de mise à jour et les outils qu'il exécute. **Omise** tant qu'elle
contient les valeurs par défaut (détection système, aucune URL manuelle, aucune
exception). Voir le [guide du proxy sortant](../guide/corporate-networks).

| Clé           | Type TOML          | Signification                                                           | Défaut     |
| ------------- | ------------------ | ----------------------------------------------------------------------- | ---------- |
| `mode`        | chaîne             | `"system"` (détection), `"manual"` (utiliser les URL ci-dessous) ou `"off"` (direct). | `"system"` |
| `http_proxy`  | chaîne             | Proxy manuel pour les requêtes `http://`, par ex. `"http://user:pass@proxy.corp:3128"`. | absent |
| `https_proxy` | chaîne             | Proxy manuel pour les requêtes `https://`. Se replie sur `http_proxy` en son absence. | absent |
| `no_proxy`    | tableau de chaînes | Vos exceptions, stockées normalisées (`*.corp.com` devient `.corp.com`, les ports sont retirés). Le loopback et `.<tld>` sont toujours exemptés et ne sont pas stockés ici. | `[]` |

```toml
[network]
mode = "manual"
http_proxy = "http://alice:s3cret@proxy.corp:3128"
no_proxy = [".corp.com", "10.0.0.0/8"]
```

Les URL doivent être en `http://` ou `https://`, sans chemin ; une URL invalide est une
erreur de chargement bloquante qui ne réaffiche jamais l'URL. `mode = "manual"` sans
aucune URL définie fait échouer la validation (`ManualProxyMissingUrl`). Les URL sont
conservées avec leurs identifiants, ce qui est l'une des raisons pour lesquelles le
fichier n'est accessible qu'à son propriétaire (voir [Enregistrements atomiques](#atomic-saves)).
Gérez-la avec [`yerd network proxy`](cli/network) ou la carte **Réseau** dans les
réglages de l'application de bureau.

### `[external_apps]` {#external-apps}

L'éditeur et le terminal préférés (schéma v45), définis dans l'application de bureau sous Réglages › Applications externes. Les boutons **Éditeur** et **Terminal**, le panneau rapide et [`yerd edit` / `yerd term`](cli/sites#yerd-edit-and-yerd-term) les utilisent tous. **Omise** tant que rien n'est défini.

| Clé | Signification |
| --- | --- |
| `editor` | L'éditeur préféré. Absent signifie détection automatique. |
| `terminal` | Le terminal préféré. Absent signifie le terminal par défaut du système. |
| `site_editors.<name>` | Un éditeur propre à un site, indexé par le nom du site en minuscules. |

Chaque entrée est une table avec un `kind` :

| `kind` | Autres clés | Signification |
| --- | --- | --- |
| `system` | aucune | Celui par défaut du système : le gestionnaire de fichiers pour un éditeur, le terminal par défaut pour un terminal. |
| `known` | `id` | Une application connue de Yerd, comme `phpstorm`, `zed`, `nova`, `iterm2` ou `ghostty`. |
| `custom` | `target`, `name` | Une application que vous avez choisie. `target` est le chemin absolu d'un paquet `.app` (macOS) ou l'id d'un fichier `.desktop` comme `org.gnome.Ptyxis.desktop` (Linux) ; `name`, 128 caractères au plus, est le nom affiché par Yerd. |

```toml
[external_apps.editor]
kind = "known"
id = "phpstorm"

[external_apps.terminal]
kind = "custom"
target = "/Applications/Ghostty.app"
name = "Ghostty"

[external_apps.site_editors.blog]
kind = "system"
```

Comme pour `[favourites]`, les clés de site ne sont pas vérifiées par rapport aux sites existants ; renommer un site parqué emporte son éditeur. Une application qui n'est pas installée sur cette machine n'est pas une erreur : Yerd l'affiche comme non installée et passe au choix suivant. Un `target` mal formé (un chemin relatif, ou un nom qui n'est ni un chemin `.app` ni un id `.desktop`) échoue à la validation.

### `[worktrees]` {#worktrees}

Les worktrees git que Yerd sert (schéma v46), une table par worktree, indexée par le chemin absolu de son dossier. **Gérée par le démon**, et omise tant qu'il n'y en a aucun.

| Clé | Signification |
| --- | --- |
| `repo` | Le chemin absolu du checkout principal. |
| `branch` | La branche extraite lors de la dernière analyse. |
| `domain` | Le domaine du worktree sans le TLD, comme `feature-a.shop`. |
| `created` | Indique si Yerd a créé le worktree. Yerd ne supprime jamais qu'un worktree qu'il a créé. |
| `added` | Ce que Yerd a ajouté au site qui le sert : `link`, `domain`, `primary`, `php`, `node`, `secure`, `web_root`, `processes`. Seuls ces éléments sont annulés quand le worktree disparaît. |
| `state` | `adding`, `pending`, `provisioned`, `ready`, `failed`, `needs_setup` ou `missing`. |
| `state_before_missing` | L'état auquel revenir quand un dossier `missing` est de retour. |
| `failure` | La raison de l'échec de la dernière configuration. |
| `service`, `database` | La base de données isolée qu'il utilise, définies ensemble. Absentes quand il partage la base de son parent ou utilise SQLite. |
| `db`, `build`, `migrate`, `database_done`, `seed_done` | Ce qu'une configuration inachevée devait faire et jusqu'où elle est allée. |

```toml
[worktrees."/Users/you/code/shop/shop-feature-a"]
repo = "/Users/you/code/shop"
branch = "feature/a"
domain = "feature-a.shop"
created = true
added = ["link", "domain", "primary"]
state = "ready"
```

### `[[worktree_databases]]` {#worktree-databases}

Les bases de données que Yerd a créées pour des worktrees (schéma v46) : `service`, `name`, `repo`, `branch` et `complete`. Une entrée survit à son worktree, si bien qu'une base conservée peut être proposée de nouveau quand la branche revient. Yerd ne supprime jamais une base de worktree qui n'est pas listée ici ou qui n'est pas `complete`. **Géré par le démon**, et omis tant qu'il n'y en a aucune.

## Versionnage du schéma et migration {#schema-versioning-and-migration}

Chaque fichier de configuration **doit** comporter une clé de premier niveau `version = N` : c'est le seul déclencheur de la migration ascendante. La version actuelle du schéma est `46`.

Quand le démon charge un fichier, il agit selon la version trouvée :

```text
found  > CURRENT (46)   →  error (UnsupportedVersion) - a newer Yerd wrote this file
found == CURRENT (46)   →  parse directly
found  < CURRENT (46)   →  walk forward migration steps, then parse
```

Un fichier écrit par une version de Yerd *plus récente* que celle que vous exécutez est refusé plutôt que mal interprété. Les fichiers plus anciens sont migrés sur place, une version à la fois, avant la désérialisation et la validation habituelles :

- **`v1 → v2`** est un simple changement de version : v2 a seulement **ajouté** les clés facultatives `web_subpath` (`[[linked]]`) et `web_root` (`[[overrides]]`), qui prennent leur valeur par défaut en leur absence ; un fichier v1 n'a donc besoin d'aucune réécriture structurelle.
- **`v2 → v3`** est la première migration *structurelle* : elle réécrit l'ancienne forme de `[services]` (un tableau plat `enabled = ["redis", ...]` d'identifiants) en tables `[services.<id>]` par service, en reportant chaque id précédemment activé comme une instance `enabled = true`.
- **`v3 → v4`** est un simple changement de version : v4 a seulement **ajouté** la section facultative `[mail]`, qui prend sa valeur par défaut en son absence ; un fichier v3 n'a donc besoin d'aucune réécriture structurelle. Le changement existe pour qu'un binaire *plus ancien* rejette proprement un fichier utilisant `[mail]` avec `UnsupportedVersion` au lieu d'échouer sur la table inconnue.
- **`v4 → v5`** est lui aussi un simple changement de version : v5 a seulement **ajouté** la table facultative `[dumps]`, qui prend sa valeur par défaut en son absence. Même logique : le changement permet à un binaire plus ancien de refuser proprement un fichier contenant `[dumps]` au lieu de buter sur `deny_unknown_fields`.
- **`v5 → v6`** est un simple changement de version : v6 a seulement **ajouté** le scalaire de premier niveau `update_channel` (vaut `"stable"` par défaut en son absence).
- **`v6 → v7`** est un simple changement de version : v7 a seulement **ajouté** les clés `fallback_http` / `fallback_https` de `[ports]` (valant `8080` / `8443` par défaut).
- **`v7 → v8`** est un simple changement de version : v8 a seulement **ajouté** la table facultative `[tunnel]`, vide par défaut en son absence. Même logique : le changement permet à un binaire plus ancien de refuser proprement un fichier contenant `[tunnel]` au lieu de buter sur `deny_unknown_fields`.
- **`v8 → v9`** est un simple changement de version : v9 a seulement **ajouté** la table facultative `[groups]`, vide par défaut en son absence. Même logique : le changement permet à un binaire plus ancien de refuser proprement un fichier contenant `[groups]` au lieu de buter sur `deny_unknown_fields`.
- **`v9 → v10`** est un simple changement de version : v10 a **ajouté** le registre facultatif `[php.extensions]` et les clés `wp_auto_login` / `wp_auto_login_user` (dans `[[linked]]` et `[[overrides]]`, pour la connexion en un clic à l'administration `WordPress`), qui prennent toutes leur valeur par défaut en leur absence. Même logique : le changement permet à un binaire plus ancien de refuser proprement un fichier qui les utilise au lieu de buter sur `deny_unknown_fields`.
- **`v10 → v11`** est un simple changement de version : v11 a seulement **ajouté** la table facultative `[domains]` (ensembles de domaines par site), vide par défaut en son absence. Même logique : le changement permet à un binaire plus ancien de refuser proprement un fichier contenant `[domains]` au lieu de buter sur `deny_unknown_fields`. Aucune clé existante ne change, donc un fichier v10 n'a besoin d'aucune réécriture structurelle.
- **`v11 → v12`** est un simple changement de version : v12 a seulement **ajouté** le scalaire de premier niveau `symlink_protection` (vaut `true` par défaut en son absence).
- **`v12 → v13`** est un simple changement de version : v13 a seulement **ajouté** la clé facultative par site `front_controller` (dans `[[linked]]` et `[[overrides]]`), qui vaut automatique par défaut en son absence.
- **`v13 → v14`** est un simple changement de version : v14 a seulement **ajouté** le tableau facultatif `[[proxies]]` et la table `[proxy_rules]` (proxys inverses et règles de chemin par site), tous deux vides par défaut en leur absence. Même logique : le changement permet à un binaire plus ancien de refuser proprement un fichier contenant des proxys au lieu de buter sur `deny_unknown_fields`.
- **`v14 → v15`** est la refonte des services multi-instances : v15 a **ajouté** le champ facultatif `site` par instance et les ids filaires `"{type}:{site}"` (tous deux additifs), et a fait du drapeau `enabled` un vrai contrôle du démarrage automatique au lancement. La migration marque chaque moteur à instance unique existant `enabled = true`, afin que les moteurs déjà installés continuent de démarrer avec Yerd après la mise à jour.
- **`v15 → v16`** est un simple changement de version : v16 a seulement **ajouté** la table facultative `[php.version_settings]` (surcharges par version des réglages PHP globaux), vide par défaut en son absence.
- **`v16 → v17`** est un simple changement de version : v17 a seulement **ajouté** le scalaire de premier niveau `mcp_enabled` (vaut `false` par défaut en son absence).
- **`v17 → v18`** est un simple changement de version : v18 a seulement **ajouté** la table facultative `[php.directives]` (directives ini libres par version), vide par défaut en son absence.
- **`v18 → v19`** est un simple changement de version : v19 a seulement **ajouté** les scalaires de premier niveau `lan_enabled` et `lan_setup_port` (exposition sur le réseau local et son port de configuration à distance), qui valent `false` / `7073` par défaut en leur absence.
- **`v19 → v20`** est un simple changement de version : v20 a seulement **ajouté** la table facultative `[php.pool]` (réglages du pool FPM par version), vide par défaut en son absence.
- **`v20 → v21`** est un simple changement de version : v21 a seulement **ajouté** la table facultative `[route_rules]` (règles de routage par préfixe de chemin, par site), vide par défaut en son absence.
- **`v21 → v22`** est un simple changement de version : v22 a seulement **ajouté** la sous-table facultative `[services.<id>.overrides]` (directives de configuration libres du moteur), vide par défaut en son absence.
- **`v22 → v23`** est un simple changement de version : v23 a seulement **ajouté** la table facultative `[domains.proxy]` (deltas de domaines routables pour les proxys d'hôte complet), vide par défaut en son absence.
- **`v23 → v24`** est un simple changement de version : v24 a seulement **ajouté** la table facultative `[tunnel.passwords]` (mots de passe de partage par site), vide par défaut en son absence.
- **`v24 → v25`** est un simple changement de version : v25 a seulement **ajouté** la table facultative `[response_headers]` (en-têtes de réponse personnalisés par site), vide par défaut en son absence.
- **`v25 → v26`** est un simple changement de version : v26 a seulement **ajouté** la clé facultative `"ffi.enable"` dans `[php.settings]` et `[php.version_settings."<version>"]` (l'interrupteur Autoriser FFI dans les requêtes web), absente sauf si elle est définie.
- **`v26 → v27`** est un simple changement de version : v27 a seulement **ajouté** la table facultative `[node]` (Node global par défaut) et `[node.sites]` (préférences Node par projet), vides par défaut en leur absence.
- **`v27 → v28`** est un simple changement de version : v28 a seulement **ajouté** la table facultative `[network]` (proxy sortant), qui vaut la détection système par défaut en son absence.
- **`v28 → v29`** est un simple changement de version : v29 a seulement **ajouté** la table facultative `[php.xdebug]` (réglages de Xdebug intégré par version), vide par défaut en son absence.
- **`v29 → v30`** est un simple changement de version : v30 a seulement **ajouté** la table facultative `[favourites]` (sites marqués d'une étoile), vide par défaut en son absence.
- **`v30 → v31`** est un simple changement de version : v31 a seulement **ajouté** la table facultative `[parked.claims]` (noms sans suffixe détenus par les dossiers parqués), vide par défaut en son absence.
- **`v31 → v32`** est un simple changement de version : v32 a seulement **ajouté** `[tunnel] default_provider` et la table facultative `[tunnel.ngrok]`, qui prennent toutes deux leur valeur par défaut en leur absence.
- **`v32 → v33`** est un simple changement de version : v33 a seulement **ajouté** la table facultative `[response_headers.proxy]` (en-têtes de réponse des proxys d'hôte complet), vide par défaut en son absence.
- **`v33 → v34`** est une petite migration *structurelle* : v34 a **ajouté** la table facultative `[added]` (dates d'ajout par site), et la migration copie les racines parquées dans `[added] baseline_pending`, afin que le démon enregistre les sites parqués déjà existants comme non datés plutôt que comme ajoutés récemment.
- **`v34 → v35`** est une petite migration *structurelle* : v35 a **ajouté** la table facultative `[insights]` (sites enregistrés et seuils) et a fait de `[dumps] enabled` l'interrupteur global de capture de l'extension, activé par défaut. La migration définit `[dumps] enabled = true` une seule fois (en créant `[dumps]` en son absence), car un ancien `false` explicite signifiait « aucun dump nulle part », ce que v35 exprime en laissant tous les sites Insights désactivés.
- **`v35 → v36`** est un simple changement de version : v36 a **ajouté** la table facultative `[site_processes]` (définitions des processus à la demande par site) et la table facultative `[site_process_defaults]` (leurs valeurs par défaut globales). Les deux prennent leur valeur par défaut en leur absence.
- **`v36 → v37`** est un simple changement de version : v37 a **ajouté** la table facultative `[laravel_rust]` (ports des sites Laravel Rust), vide par défaut en son absence.
- **`v37 → v38`** est un simple changement de version : v38 a **ajouté** la table facultative `[laravel_go]` (ports des sites Laravel Go), vide par défaut en son absence.
- **`v38 → v39`** ajoute `language = "en"` en son absence : v39 a **ajouté** le scalaire facultatif de premier niveau `language`, qu'une nouvelle installation initialise depuis la locale de l'OS au premier démarrage du démon, tandis qu'une installation mise à jour reste en anglais.
- **`v39 → v40`** est une simple montée de version : v40 a **ajouté** le scalaire facultatif de premier niveau `db_snapshot_keep` (le nombre d'instantanés de base de données sans nom à conserver), qui vaut 10 en son absence.
- **`v40 → v41`** est une simple montée de version : v41 a **ajouté** la table facultative `[web_tools]` (le domaine sur lequel Adminer est servi), vide en son absence.
- **`v41 → v42`** est un simple changement de version : v42 a **ajouté** la table facultative `[lan_ports]` (le port réseau local propre à chaque site ouvert sur le réseau local), vide par défaut en son absence.
- **`v42 → v43`** est un simple changement de version : v43 a rendu `php` **facultatif** dans une entrée `[[linked]]`, si bien qu'un site sans cette clé suit `[php] default`. Les entrées existantes gardent leur `php` et restent épinglées.
- **`v43 → v44`** est un simple changement de version : v44 a **ajouté** la clé facultative `secondary_port` dans une entrée `[services.<id>]` (le port natif de ClickHouse), qui vaut la valeur par défaut du type en son absence.
- **`v44 → v45`** est un simple changement de version : v45 a **ajouté** la table facultative `[external_apps]` (l'éditeur et le terminal préférés, et les éditeurs par site), vide en son absence.
- **`v45 → v46`** est un simple changement de version : v46 a **ajouté** les worktrees git : les clés facultatives de premier niveau `worktree_location` et `scanned_repos`, la table `[worktrees]` et le tableau `[[worktree_databases]]`, qui prennent tous leur valeur par défaut en leur absence.

La version du schéma sur disque est volontairement découplée de la version du protocole IPC ; les deux évoluent indépendamment.

::: warning Les retours en arrière sont refusés, pas mal interprétés
Comme des versions ultérieures ont changé des formes que l'analyseur vérifie strictement (des clés *à l'intérieur* de `[[linked]]` / `[[overrides]]` en v2, et toute la forme de `[services]` en v3), un démon plus ancien lisant un fichier plus récent échouerait. Le routage par version transforme cela en une erreur `UnsupportedVersion` nette : il n'y a pas de migration descendante automatique, mais l'échec est bruyant plutôt que de corrompre l'état. Consultez [Config Schema History](/developer/config-schema-history#downgrading-in-practice) pour les modifications manuelles exactes permettant de rétrograder un fichier version par version.
:::

::: tip Compatible vers l'avant par conception
L'analyseur tolère les formes anciennes : un fichier v1 écrit avant l'existence de `web_subpath`/`web_root` migre vers v2 et s'analyse sans problème (les nouveaux champs prennent leur valeur par défaut). Les nouveaux champs facultatifs sont ajoutés de façon additive, donc les mises à jour ne cassent pas votre configuration existante.
:::

## Préférences Node {#node-preferences}

La section facultative `[node]` stocke la valeur globale par défaut. `[node.sites]` stocke
les préférences des projets liés et parqués, indexées par leur racine de projet absolue
canonique. Le démon enregistre des versions installées exactes lors de l'utilisation de `yerd node use`.

```toml
[node]
default = "24.2.0"

[node.sites]
"/srv/example" = "22.9.0"
```

Un `.nvmrc` ou `.node-version` de projet remplace sa préférence enregistrée. Sans
préférence, la valeur globale par défaut s'applique ; une ancienne installation Node à
version unique reste la valeur par défaut jusqu'à ce qu'une préférence soit enregistrée.
Les sélecteurs stockés doivent être numériques et les clés de projet absolues. Une valeur
peut être un sélecteur partiel (`"22"` ou `"22.9"`), résolu à l'utilisation vers la
version installée correspondante la plus élevée.

Désinstaller une version (la page Node de l'application de bureau ou `yerd node uninstall`)
efface toute préférence qui ne se résout que vers cette version et, tant qu'il en reste
d'autres, refuse de supprimer une version si `default` ne se résolvait alors plus vers rien.
`yerd node unset --site <name>` supprime la préférence d'un site. `yerd uninstall tool
node` supprime toutes les versions et efface à la fois `default` et l'intégralité de `[node.sites]`.
Une mise à jour remplace les anciens correctifs de cette version majeure : `default` et
les préférences qui ne se résoudraient que vers un correctif supprimé passent au nouveau
correctif, les autres sélecteurs sont conservés. Le premier démarrage après une mise à
jour ne conserve que le correctif installé le plus récent de chaque version majeure, en
supprimant tous les anciens correctifs installés côte à côte, et redirige vers celui
conservé `default` et les préférences qui désignaient un correctif supprimé. Un simple
`yerd install tool node` ne définit `default` que s'il n'en existe aucun. Voir
[Résolution de Node](./cli/exec#node-resolution).

## Enregistrements atomiques {#atomic-saves}

Les enregistrements sont atomiques. Le démon sérialise la configuration, l'écrit dans un fichier temporaire du même répertoire, puis le renomme (`rename`) par-dessus `yerd.toml`. Comme le fichier temporaire se trouve sur le même système de fichiers que la destination, le renommage est atomique sous Unix : un lecteur ne voit jamais un fichier à moitié écrit, et un plantage en cours d'enregistrement laisse la configuration précédente intacte. En cas d'échec, le fichier temporaire est nettoyé automatiquement, sans laisser de fichiers orphelins.

Sous Unix, le fichier est créé avec le mode `0600` (lecture/écriture pour le propriétaire uniquement) : le démon est le seul écrivain prévu. Les répertoires parents intermédiaires sont créés au besoin.

::: info Compromis sur la durabilité
Yerd n'appelle pas `fsync` sur le fichier ni sur son répertoire parent après un enregistrement. Pour un fichier de configuration réservé au développement, le coût en portabilité l'emporte sur le gain en durabilité ; une perte en cas de coupure de courant brutale est donc acceptée par conception.
:::

## Un exemple complet annoté {#a-complete-annotated-example}

Voici un `yerd.toml` valide couvrant les champs principaux (consultez les sections ci-dessus pour les tables facultatives plus récentes, omises ici par souci de concision : `update_channel`, `[tunnel]`, `[groups]`, `[php.extensions]`, `[php.pool]`, `[domains]`, `[[proxies]]`, `[proxy_rules]`, `[route_rules]`, `[response_headers]`, `[services.<id>.overrides]`, `wp_auto_login`) :

```toml
# Schema version - mandatory, always written as 24 by this release.
version = 24

# TLD served by the resolver; sites resolve as <name>.test
tld = "test"

# Loopback port for the embedded .test DNS responder (default 1053).
dns_port = 1053

# Proxy listen ports. Defaults are 80 / 443 (may need elevation).
# Swap for the rootless 8080 / 8443 pair to avoid privileged binds.
[ports]
http = 80
https = 443

[php]
# Default PHP version applied to new sites.
default = "8.3"

# Global ini directives written into every installed version's FPM pool.
# Allowlisted directives only; values are validated as a security boundary.
[php.settings]
memory_limit = "512M"
upload_max_filesize = "64M"
post_max_size = "64M"

# Parked directories: each immediate subdirectory becomes a site.
# Paths are stored verbatim and are NOT canonicalised.
[parked]
paths = ["/Users/you/Sites"]

# Explicitly linked sites (order preserved). web_subpath is optional (the
# served web root relative to document_root; omitted when the root is served).
[[linked]]
name = "api"
document_root = "/Users/you/projects/api"
web_subpath = "public"
php = "8.3"
secure = true
kind = "linked"

# Per-site overrides for PARKED sites, keyed by exact document-root path.
# Omit php / secure / web_root to inherit / auto-detect. `path` must match the
# scan byte-for-byte.
[[overrides]]
path = "/Users/you/Sites/blog"
php = "8.4"
secure = true
web_root = "public"

# Installed services, one table per engine.
# Known ids: mysql, mariadb, postgres, mongodb, clickhouse, redis, meilisearch, elasticsearch, versitygw. Usually managed via `yerd service`.
[services.redis]
version = "8"
port = 6379
enabled = true

# Built-in mail-capture SMTP server. ON by default - this table is written only
# when a value differs from the default (enabled, port 2525); a default config
# omits [mail] entirely. Shown here for completeness.
[mail]
enabled = true
port = 2525

# Extension telemetry. Capture is ON by default - omitted from a default file.
# When present, absent [dumps.features] keys take their defaults, so only
# changed features need listing.
[dumps]
enabled = true
port = 2304
persist = false

[dumps.features]
queries = false

# Insights. Omitted until a site records or a threshold changes.
[insights]
sites = ["blog"]

[insights.thresholds]
n_plus_one_min = 5
duplicate_min = 2
slow_query_ms = 250
large_read_rows = 1000
max_queries = 50
```

## Pages associées {#related-pages}

- [Sites](../guide/sites) : le parcage et la liaison expliqués
- [Versions de PHP](../guide/php-versions) : gérer les versions installées et le PHP par site
- [HTTPS et certificats](../guide/https) : ce qu'active `secure`
- [DNS et domaines .test](../guide/dns) : comment `tld` et `dns_port` sont utilisés
- [Référence de la CLI](./cli/) : les commandes qui modifient ce fichier pour vous
- [Crate yerd-config](/developer/crates/yerd-config) : l'implémentation derrière ce schéma
