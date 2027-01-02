# Configuratiereferentie {#configuration-reference}

Yerd bewaart al zijn persistente status in één TOML-bestand: `yerd.toml`. Deze pagina beschrijft waar dat bestand staat, elk veld in het schema, de standaardwaarden, hoe schemaversies en migratie werken en hoe opslaan veilig blijft. Alles hier is gebaseerd op de crate [`yerd-config`](/developer/crates/yerd-config).

::: tip Je bewerkt dit zelden met de hand
De daemon (`yerdd`) is eigenaar van `yerd.toml`. Dagelijks wijzig je het via de [CLI](./cli/) of de [desktop-app](../guide/desktop-app), en de daemon herschrijft het bestand atomair. Met de hand bewerken werkt ook - Yerd parset en valideert het bestand opnieuw bij elke keer laden - maar de CLI is de veiligere weg.
:::

::: tip Op zoek naar `.yerd.toml`?
Deze pagina gaat over Yerds eigen `yerd.toml` per gebruiker. De `.yerd.toml` die je in een project commit (sitenaam, PHP, services en meer voor `yerd init`) staat beschreven in de [referentie van het projectbestand](./project-file).
:::

## Waar het configuratiebestand staat {#where-the-config-file-lives}

Het bestand heet altijd `yerd.toml` en staat in je configuratiemap per OS, die van jou als gebruiker is:

| OS    | Configuratiemap                           | Volledig pad                                           |
| ----- | ----------------------------------------- | ------------------------------------------------------ |
| macOS | `~/Library/Application Support/io.yerd.Yerd` | `~/Library/Application Support/io.yerd.Yerd/yerd.toml` |
| Linux | `$XDG_CONFIG_HOME/yerd` (standaard `~/.config/yerd`) | `~/.config/yerd/yerd.toml`                   |

Deze paden komen uit de mapresolver van [`yerd-platform`](/developer/crates/yerd-platform), die de crate `directories` gebruikt met de qualifier `io` / `yerd` / `Yerd`. De map wordt op verzoek aangemaakt zodra de daemon voor het eerst opslaat; vóór dat moment bestaat hij niet gegarandeerd.

De daemon bepaalt het pad eenmaal bij het opstarten en valt terug op `<config dir>/yerd.toml`, tenzij er een expliciet pad op de opdrachtregel van `yerdd serve` is meegegeven. Ontbreekt het bestand, dan start de daemon met de ingebouwde standaardwaarden en schrijft hij het bestand bij de eerste wijziging.

::: info Config vs. data vs. runtime
`yerd.toml` is het enige bestand in de *config*-map. Certificaten staan in de *data*-map, logs in de *cache*-map en de IPC-socket in de *runtime*-map. Zie [Architectuur](/developer/architecture) en [De daemon](../guide/daemon) voor de volledige indeling.
:::

## Schema op het hoogste niveau {#top-level-schema}

Elk veld hieronder komt één-op-één overeen met een veld in `schema.rs`. Het bestand op schijf begint altijd met de regel `version`, gevolgd door de scalaire sleutels en daarna de subtabellen.

| Sleutel     | TOML-type            | Betekenis                                                          | Standaard      |
| ----------- | -------------------- | ----------------------------------------------------------------- | -------------- |
| `version`   | integer              | Schemaversie op schijf. **Verplicht**; deze release schrijft `46`. | `n/a (required)` |
| `tld`       | string               | TLD die Yerds resolver bedient.                                   | `"test"`       |
| `dns_port`  | integer (u16)        | Loopback-poort voor de ingebouwde `.test`-DNS-responder.          | `1053`         |
| `update_channel` | string          | Kanaal voor zelfupdates: `"stable"` of `"edge"`.                  | `"stable"`     |
| `symlink_protection` | boolean     | Weiger assets/scripts te serveren die je bereikt via een symlink die buiten de document root van een site uitkomt. | `true` |
| `mcp_enabled` | boolean            | Yerds tools via MCP aan lokale AI-agents aanbieden (`yerd mcp`).   | `false`        |
| `lan_enabled` | boolean            | `.test`-sites zichtbaar maken voor andere apparaten op het LAN ([`yerd lan`](cli/lan)). | `false`   |
| `lan_setup_port` | integer (u16)   | Poort voor het bootstrap-endpoint van externe apparaten op het LAN. | `7073`         |
| `language`  | string               | Interfacetaal van de CLI en de desktop-app: `"en"`, `"fr"`, `"es"`, `"nl"`, `"de"` of `"zh"` ([`yerd language`](cli/language)). | afgeleid van de OS-locale (`"en"` bij een upgrade) |
| `db_snapshot_keep` | integer (u32) | Hoeveel naamloze databasesnapshots per database bewaard blijven ([`yerd db snapshot keep`](cli/db)). Moet 1 of hoger zijn. | `10` |
| `worktree_location` | string       | Waar Yerd git-worktrees aanmaakt: `"inside"` in het project of als `"sibling"` ernaast. | `"inside"` |
| `scanned_repos` | array of strings | Hoofdcheckouts waarvan Yerd de worktrees al heeft gescand. Beheerd door de daemon. | leeg |
| `ports`     | table                | HTTP-/HTTPS-luisterpoorten.                                       | `80` / `443`   |
| `php`       | table                | PHP-standaarden, globale ini-instellingen, overrides per versie en poolinstellingen. | zie hieronder |
| `parked`    | table                | Paden van geparkeerde mappen.                                     | leeg           |
| `linked`    | array of tables      | Expliciet gekoppelde sites.                                       | leeg           |
| `overrides` | array of tables      | Overrides per site voor **geparkeerde** sites.                    | leeg           |
| `services`  | table                | Tabellen `[services.<id>]` per service; alleen services waarvan `enabled` aan staat, starten bij het opstarten. | leeg           |
| `mail`      | table                | Ingebouwde SMTP-server die mail opvangt.                          | aan / `2525`   |
| `dumps`     | table                | Instellingen voor extensietelemetrie: de globale opnameschakelaar, poort en vastgelegde signalen. | aan / `2304`   |
| `tunnel`    | table                | Sites delen: benoemde Cloudflare-tunnels, deelwachtwoorden, tunnelproviders. | leeg           |
| `groups`    | table                | Zelf gedefinieerde sitegroepen en lidmaatschap per site.          | leeg           |
| `domains`   | table                | Domeinsets per site en per proxy (primair, aliassen, subdomeinen, wildcards). | leeg |
| `proxies`   | array of tables      | Hostproxy's (`reverb.test` → een upstream-URL). | leeg           |
| `proxy_rules` | table              | Reverse-proxyregels per site op padprefix.                        | leeg           |
| `route_rules` | table              | Routeringsregels per site op padprefix (prefix → een bestand binnen de site). | leeg       |
| `response_headers` | table         | Eigen response-headers per site en per proxy (naam + waarde), toegevoegd aan elke response. | leeg       |
| `network`   | table                | Uitgaande HTTP-proxy voor Yerds downloads en de tools die het draait. | systeemdetectie |
| `favourites` | table              | Sites met een ster in de desktop-app.                             | leeg           |
| `added`     | table                | Wanneer elke site is toegevoegd, voor de lijst Recent toegevoegd in de desktop-app. | leeg       |
| `insights`  | table                | Sites waarvoor Insights-opname aan staat, en de drempels voor probleemdetectie. | leeg / zie hieronder |
| `laravel_rust` | table             | Loopback-poorten van Laravel Rust-sites.                          | leeg           |
| `laravel_go` | table               | Loopback-poorten van Laravel Go-sites.                            | leeg           |
| `web_tools` | table                | Domeinen van de webtools die Yerd zelf serveert (Adminer).        | leeg           |
| `lan_ports` | table                | De eigen LAN-poort van elke site die geopend is met [`yerd lan open`](cli/lan). | leeg |
| `external_apps` | table                | Voorkeurseditor en -terminal voor de desktop-app en `yerd edit` / `yerd term`. | leeg |

::: warning Onbekende sleutels worden geweigerd
De parser gebruikt `deny_unknown_fields` op elk niveau. Een sleutel met een typfout of een losse sleutel (op het hoogste niveau, of binnen `[ports]`, `[php]`, `[parked]`, een item `[parked.claims."<docroot>"]`, `[mail]`, `[dumps]`, `[dumps.features]`, `[domains]`, een item `[domains.linked.<name>]` / `[domains.parked."<docroot>"]` / `[domains.proxy.<name>]`, `[proxy_rules]`, `[route_rules]`, `[response_headers]`, `[network]`, `[favourites]`, `[added]`, `[insights]`, `[insights.thresholds]`, `[laravel_rust]`, `[laravel_go]`, `[web_tools]`, `[web_tools.adminer]`, `[lan_ports]`, `[external_apps]`, `[external_apps.editor]`, `[external_apps.terminal]`, `[external_apps.site_editors.<name>]`, een item `[[proxies]]`, een tabel `[services.<id>]`, een item `[[linked]]`, een item `[[overrides]]` of een item `[[php.extensions.<version>]]`) is een harde parsefout - de daemon weigert het bestand te laden in plaats van de sleutel stilletjes te negeren.

De vrije maps zijn de uitzondering, omdat hun sleutels *zelf* de data zijn. `[services.<id>.overrides]` (net als `[php.directives."<version>"]`) accepteert willekeurige directivenamen, dus `deny_unknown_fields` geldt niet *binnen* die tabel - de sleutels worden in plaats daarvan op vorm gecontroleerd, en een foute sleutel wordt weggelaten in plaats van het laden te laten mislukken. Voor de omringende tabel `[services.<id>]` geldt het nog wel.
:::

### `version` {#version}

De schemaversie. Deze sleutel is **verplicht** - een ontbrekende `version` is een harde fout (`MissingVersion`), en een waarde die geen integer is of negatief is, wordt geweigerd (`NonIntegerVersion`). De huidige schemaversie is `46`, en Yerd schrijft altijd `version = 46`. Oudere bestanden met `version = 1` tot en met `version = 45` worden bij het laden automatisch gemigreerd. Zie [Schemaversies](#schema-versioning-and-migration) hieronder.

### `tld` {#tld}

Het topleveldomein waarvoor Yerds resolver antwoordt, zonder punt ervoor. De standaard is `test`, wat je `myapp.test` geeft. De waarde wordt gevalideerd door `yerd-core`: witruimte wordt geweigerd en een punt aan het eind wordt stilletjes verwijderd (`"test."` wordt `"test"`). Zie [DNS en .test-domeinen](../guide/dns).

Gebruik om hem te wijzigen `sudo yerd tld set <name>` (of de Instellingen van de desktop-app) in plaats van het bestand te bewerken: het commando zet ook de resolver van het OS over en herschrijft de namen die Yerd opslaat. Een nieuwe TLD moet één label zijn dat geen publieke TLD, `local`, `localhost`, `onion`, `invalid`, getal (`123`, `0x1f`) of `xn--`-label is. Zie [De TLD wijzigen](../guide/dns#changing-the-tld).

### `dns_port` {#dns-port}

De loopback-UDP/TCP-poort waaraan de ingebouwde `.test`-DNS-responder bindt. De standaard is `1053`. Een vaste (niet-efemere) poort houdt de resolverconfiguratie die `yerd elevate resolver` installeert geldig over herstarts van de daemon heen. Een waarde van `0` betekent "efemeer" en is alleen bedoeld voor ontwikkeling en tests - die blijft niet behouden na een herstart.

::: tip Poort al in gebruik?
Houdt een ander proces `dns_port` bezet, dan kan de daemon niet binden en vraagt hij je om `dns_port` in `yerd.toml` te wijzigen of de poort vrij te maken.
:::

### `symlink_protection` {#symlink-protection}

Standaard (`true`) weigert de proxy een statisch asset te serveren - of een script te resolven - dat je bereikt via een symlink waarvan het doel **buiten** de eigen document root van de gevraagde site uitkomt, en antwoordt hij met een expliciete `403`. Dit is een veiligheidsmaatregel: anders kan een symlink in een site de server naar willekeurige bestanden elders op de host laten wijzen.

Zet het op `false` om die symlinks toe te staan. Het typische geval is een gedeeld parent/child-thema voor WordPress dat in een eigen map naast je sites staat en via een symlink in `wp-content/themes/` hangt: met bescherming aan geven de assets een 403; met bescherming uit worden ze geserveerd. De instelling is globaal (alle sites) en schakel je in de desktop-app onder **Instellingen › Integraties en beveiliging › Symlinkbeveiliging**; de wijziging werkt direct, zonder de daemon te herstarten.

::: warning Uit vertrouwt elke symlink in de boom
Staat het uit, dan wordt een symlink gevolgd waar hij ook uitkomt, niet alleen binnen de geparkeerde map. In combinatie met een publieke tunnel (`yerd-tunnel`) kan dat bestanden buiten de root van een site blootstellen. Laat het aan, tenzij je specifiek een symlink tussen mappen nodig hebt, zoals de gedeelde-thema-opzet hierboven.
:::

### `mcp_enabled` {#mcp-enabled}

Of `yerd mcp` Yerds tools via het Model Context Protocol aan lokale AI-agents aanbiedt. Standaard `false`: Yerd openstellen voor agents is een expliciete opt-in, die je in de desktop-app schakelt onder **Instellingen › Integraties en beveiliging › AI-agents (MCP)**.

De daemon draait zelf geen MCP-server - hij bewaart deze vlag en meldt die in zijn status. Elke agentsessie draait een kortlevend `yerd mcp`-proces dat de vlag leest, dus **aanzetten** bereikt ook agentsessies die al draaien (bij hun volgende toolaanroep), terwijl **uitzetten** geldt voor sessies die daarna starten. Zie de [gids voor AI-agents](../guide/ai-agents).

::: warning Geen beveiligingsgrens
De vlag regelt het *ontdekken* van tools, niet de toegang. Elk proces dat als jouw gebruiker draait, kan al via de socket met Yerds daemon praten - zo werkt de `yerd`-CLI - dus dit uitzetten schermt Yerd niet af van lokale software.
:::

### `language` {#language}

De interfacetaal die de `yerd`-CLI, de desktop-app (vensters, tray en menu's) en de eigen meldingen van de daemon gebruiken: `"en"` (Engels), `"fr"` (Frans), `"es"` (Spaans), `"nl"` (Nederlands), `"de"` (Duits) of `"zh"` (vereenvoudigd Chinees). Wijzig hem met [`yerd language`](cli/language) of in de desktop-app onder **Instellingen › Weergave › Taal**; beide werken direct en de andere client volgt.

Bij de eerste start slaat de daemon de systeemtaal op als Yerd die ondersteunt. Een eerder opgeslagen waarde voor `language` heeft voorrang.

Bij Chinees heeft het schrift voorrang op de regio. `Hans` staat voor vereenvoudigd Chinees (`zh-Hans-TW`) en `Hant` voor traditioneel Chinees (`zh-Hant-CN`). Als het schrift ontbreekt, kiest Yerd alleen bij `zh`, `zh-CN`, `zh-SG` en `zh-MY` voor vereenvoudigd Chinees. Bij traditioneel Chinees (ook `zh-TW`, `zh-HK` en `zh-MO`) en andere niet-ondersteunde locales gebruikt Yerd Engels en blijft `language` leeg.

Bestaande gebruikers die upgraden vanaf een release zonder talen blijven in het Engels: een geüpgradede installatie wordt gelezen als `"en"`, dat bij de volgende configuratiewijziging in `yerd.toml` wordt opgeslagen (of bij de start als de oude installatie er nooit een schreef) en dat je kunt wijzigen met `yerd language` of in Instellingen. Zolang de sleutel niet is gezet, vallen de CLI en de desktop-app zelf terug op de OS-locale.

Vertaalde tekst is alleen voor weergave. Machineleesbare uitvoer (`--json`, fout-`code`s, MCP-toolnamen) en logregels blijven Engels, net als meldingen van andere tools die Yerd draait.

### `db_snapshot_keep` {#db-snapshot-keep}

Hoeveel naamloze [databasesnapshots](cli/db) per database bewaard blijven. Na elke geslaagde `yerd db snapshot create` worden de oudste naamloze snapshots van die database boven dit aantal verwijderd; snapshots met een naam worden nooit opgeruimd. Eén waarde geldt voor elke database. Je stelt hem in met `yerd db snapshot keep <count>` of in de desktop-app op de kaart **Databases**. De sleutel ontbreekt tot hij is gezet, wat `10` betekent; `0` wordt geweigerd.

### `worktree_location` {#worktree-location}

Waar Yerd een git-worktree aanmaakt als er geen pad is opgegeven. `"inside"` zet hem in de projectmap, op `<project>/<project>-<branch>`; `"sibling"` zet hem naast het project, op `<project>-<branch>`. Bestaande worktrees blijven waar ze zijn. De sleutel ontbreekt zolang hij de standaard heeft, `"inside"`.

### `scanned_repos` {#scanned-repos}

De hoofdcheckouts waarvan Yerd de worktrees minstens één keer met succes heeft gelezen. Worktrees die al bestaan bij de eerste scan van een repository, worden geserveerd maar niet ingericht; worktrees die later verschijnen, worden volledig ingericht. Beheerd door de daemon; je hoeft hem normaal niet te bewerken.

### `[ports]` {#ports}

De HTTP- en HTTPS-luisterpoorten van de proxy, plus de rootless poorten waarop de daemon terugvalt als hij de geprivilegieerde poorten niet kan binden.

| Sleutel          | TOML-type     | Betekenis                                                                         | Standaard |
| ---------------- | ------------- | --------------------------------------------------------------------------------- | ------- |
| `http`           | integer (u16) | HTTP-luisterpoort.                                                               | `80`    |
| `https`          | integer (u16) | HTTPS-luisterpoort.                                                              | `443`   |
| `fallback_http`  | integer (u16) | Rootless HTTP-poort waarop de daemon terugvalt als `http` niet zonder verhoogde rechten kan binden. | `8080`  |
| `fallback_https` | integer (u16) | Rootless HTTPS-poort waarop de daemon terugvalt als `https` niet zonder verhoogde rechten kan binden. | `8443`  |

De standaard is het bekende IANA-paar `80 / 443`. Voor het binden van deze geprivilegieerde poorten kan op macOS en Linux verhoogde rechten nodig zijn - zie [Verhoging en rechten](../guide/elevation). Wil je verhoging liever vermijden, schakel dan over naar het ongeprivilegieerde paar `8080 / 8443`:

```toml
[ports]
http = 8080
https = 8443
```

`fallback_http` en `fallback_https` zijn wat de daemon bindt in plaats van `http`/`https` als hij in verminderde toestand start - omdat hij de geprivilegieerde poorten niet zonder verhoogde rechten kan krijgen - zodat de proxy toch opkomt in plaats van niet te starten. Je kunt ze zowel in de groep Applicatiepoorten in de instellingen van de desktop-app als met de hand bewerken.

Validatieregels (afgedwongen door `Config::validate`): `http` en `https` mogen geen van beide `0` zijn en moeten verschillen (`HttpPortZero`, `HttpsPortZero`, `HttpHttpsPortsEqual`). Beide terugvalpoorten moeten `>= 1024` zijn - de terugval bestaat juist om verhoging te vermijden, dus een geprivilegieerde terugvalpoort wordt geweigerd (`FallbackPortPrivileged`) - en `fallback_http`/`fallback_https` moeten van elkaar verschillen (`FallbackPortsEqual`).

### `[php]` {#php}

PHP-standaarden die voor alle sites gelden.

| Sleutel            | TOML-type | Betekenis                                                    | Standaard |
| ------------------ | --------- | ------------------------------------------------------------ | ------- |
| `default`          | string    | Standaard-PHP-versie voor nieuwe sites (bijv. `"8.3"`).      | `"8.3"` |
| `settings`         | table     | Globale PHP-ini-directives die in de FPM-pool van elke geïnstalleerde versie komen. | leeg    |
| `version_settings` | table     | Spaarzame overrides per versie van `settings`, op PHP-versie.   | leeg    |
| `directives`       | table     | Vrije ini-directives per versie, op PHP-versie.              | leeg    |
| `pool`             | table     | FPM-poolinstellingen per versie, op PHP-versie.              | leeg    |
| `xdebug`           | table     | Instellingen van de meegeleverde Xdebug per versie, op PHP-versie. | leeg    |
| `extensions`       | table     | Eigen `.so`-extensies om te laden, op PHP-versie.            | leeg    |

`default` is een versiestring `MAJOR.MINOR`, gevalideerd door `PhpVersion` van `yerd-core`; een minor buiten het bereik of een niet-numerieke waarde wordt geweigerd. Zie [PHP-versies](../guide/php-versions).

`[php.settings]` is een string-naar-string-map van PHP-ini-directives die in de FPM-pool van **elke** geïnstalleerde versie worden geschreven. Een lege map betekent "gebruik de standaarden van PHP", en dan ontbreekt de tabel helemaal in het bestand. Alleen een vaste lijst toegestane directives wordt geaccepteerd, en elke waarde wordt als beveiligingsgrens gevalideerd (geen controletekens, geen van de FPM-/ini-metatekens `[ ] = ; #`, lengte ≤ 256 bytes). De ondersteunde directives zijn:

| Directive             | Vorm van de waarde                                            |
| --------------------- | ------------------------------------------------------------- |
| `memory_limit`        | bytegrootte (`512M`); accepteert ook `-1` voor onbeperkt      |
| `max_execution_time`  | niet-negatieve integer                                        |
| `max_input_time`      | niet-negatieve integer                                        |
| `max_file_uploads`    | niet-negatieve integer                                        |
| `upload_max_filesize` | bytegrootte (`64M`)                                           |
| `post_max_size`       | bytegrootte (`64M`)                                           |
| `display_errors`      | booleaanse vlag (`On` / `Off`, weergegeven als `php_flag`)    |
| `error_reporting`     | integer of constante-expressie (bijv. `E_ALL & ~E_DEPRECATED`) |
| `ffi.enable`          | aan/uit; standaard afwezig (PHP's `preload`). Aan schrijft `php_admin_value[ffi.enable] = true` alleen in FPM-pools, nooit in legacy-pools (< 8.2) |

```toml
[php.settings]
memory_limit = "512M"
max_execution_time = "300"
upload_max_filesize = "64M"
```

`ffi.enable` bevat een punt, dus de TOML-sleutel moet tussen aanhalingstekens: `"ffi.enable" = "On"`. Yerd schrijft hem zelf ook zo.

::: warning Een niet-ondersteunde directive laat het laden mislukken
Een onbekende directivenaam of een misvormde waarde maakt de hele configuratie ongeldig (`InvalidPhpSetting`). Houd je aan de tabel hierboven.
:::

`[php.version_settings."<version>"]` (schema v16) bevat **overrides per versie** van dezelfde toegestane instellingen, op PHP-versiestring. De effectieve waarde van een versie is zijn override als die er is, anders de globale waarde uit `[php.settings]`, anders de ingebouwde standaard van PHP. Ontbreekt helemaal als er geen overrides zijn ingesteld.

`[php.directives."<version>"]` (schema v18) bevat **vrije ini-directives** per versie - meestal extensie-instellingen die de toegestane lijst niet dekt (`xdebug.mode`, `opcache.*`, …). Namen moeten beginnen met een letter of `_` en mogen alleen letters, cijfers, `.`, `_`, `-` bevatten; waarden volgen dezelfde injectieregels als `[php.settings]` (geen controletekens of `[ ] = ; #`, ≤ 256 bytes). Directives die Yerd via getypeerde paden beheert, zijn gereserveerd: de acht toegestane instellingen, `extension` / `zend_extension` en `openssl.cafile` / `curl.cainfo`.

`[php.pool."<version>"]` (schema v20) bevat **FPM-poolinstellingen** voor de workerpool van die versie. De enige sleutel is `max_children`, het maximum aantal gelijktijdige PHP-workers, toegestaan tussen `1` en `1024` en standaard `16` als hij ontbreekt. Dit zijn instellingen van het poolblok en geen ini-directives, dus ze gelden alleen voor de FPM-pool en komen nooit in de CLI-`php.ini` van de versie. De pool draait `ondemand`, dus een hoger maximum kost niets zolang hij inactief is. Omdat `pm.*`-namen in `[php.directives]` gereserveerd zijn, is dit de enige plek waar je een poolinstelling kunt zetten.

```toml
[php.version_settings."8.3"]
memory_limit = "1G"

[php.directives."8.3"]
"xdebug.mode" = "debug"

[php.pool."8.3"]
max_children = "32"
```

::: tip Deze drie tabellen laden tolerant
Anders dan bij `[php.settings]` laat een met de hand bewerkt ongeldig of gereserveerd item in `version_settings` / `directives` / `pool` het laden nooit mislukken - het wordt stilletjes weggelaten terwijl geldige items ernaast blijven bestaan, zodat een foute bewerking de daemon niet kan tegenhouden. Waarden zetten via de CLI/GUI valideert nog steeds streng. Een misvormde *versiesleutel* (bijv. `"eight"`) blijft een harde fout.
:::

Beheer deze met [`yerd set php --only <version>`, `yerd php ini` en `yerd php pool`](cli/php#custom-ini-directives) of het raster **Instellingen** in de PHP-inspector van de desktop-app.

`[php.xdebug."<version>"]` (schema v29) bevat de instellingen van de schakelaar voor de [meegeleverde Xdebug](../guide/xdebug) voor één geïnstalleerde versie.

| Sleutel   | TOML-type       | Betekenis                                                               |
| --------- | --------------- | ----------------------------------------------------------------------- |
| `enabled` | bool            | Of de FPM-pool van die versie Xdebug laadt.                            |
| `modes`   | array of string | De lijst `xdebug.mode`: een of meer van `debug`, `develop`, `coverage`, `profile`, `trace`, `gcstats`. Mag niet leeg zijn; `off` is geen modus. |
| `start`   | string          | `always` (`xdebug.start_with_request = yes`) of `trigger` (`= trigger`). |

```toml
[php.xdebug."8.4"]
enabled = true
modes = ["debug"]
start = "always"
```

Een item wordt alleen geschreven als het afwijkt van de standaard (uit, `["debug"]`, `always`), dus Xdebug uitzetten met de standaardmodi verwijdert de tabel van die versie, en een onaangeroerde configuratie heeft helemaal geen `[php.xdebug]`. Modi worden gesorteerd en zonder dubbele opgeslagen. Net als de drie tabellen hierboven laadt deze tabel tolerant: een item met een onbekende of lege modilijst, een onbekende of ontbrekende `start`, een ontbrekende `modes` of een [legacy](../guide/php-versions#legacy-php-versions)-versiesleutel wordt stilletjes weggelaten (een ontbrekende `enabled` telt als `false`). Een misvormde versiesleutel, of een andere sleutel dan deze drie binnen een item, blijft een harde fout. Een versie verwijderen verwijdert ook zijn item.

Zolang Xdebug voor een versie aan staat, geeft Yerd `xdebug.mode`, `xdebug.start_with_request` en `opcache.jit` mee op de FPM-opdrachtregel, dus een vrij item in `[php.directives]` met een van die drie namen wordt **niet weergegeven** in de pool van die versie (het komt terug als Xdebug uit gaat). Andere `xdebug.*`-directives, zoals `xdebug.client_port` of `xdebug.idekey`, gelden nog steeds en overschrijven de beheerde waarden. Beheer deze tabel met [`yerd xdebug`](cli/xdebug) of het Xdebug-gedeelte van de PHP-inspector in de desktop-app.

`[php.extensions]` koppelt een **PHP-versiestring** aan een array van eigen extensies die in zowel de FPM-pool als de CLI van die versie worden geladen. Het wordt per versie als array of tables geschreven en ontbreekt helemaal als het leeg is. Omdat een native `.so` ABI-gebonden is aan een PHP-minor, geldt een item alleen voor de versie waaronder het staat.

| Veld   | TOML-type | Betekenis                                                               |
| ------ | --------- | ----------------------------------------------------------------------- |
| `name` | string    | Naam voor verwijderen/weergave (standaard de basisnaam van de `.so` bij toevoegen). |
| `path` | string    | Absoluut pad naar de `.so`. Gevalideerd als beveiligingsgrens: moet absoluut zijn, eindigen op `.so` en mag geen controletekens, NUL, `"` of `$` bevatten (spaties mogen - de weergegeven ini-waarde staat tussen dubbele aanhalingstekens, en `$` wordt geweigerd omdat PHP `${VAR}` erin zou interpoleren). |
| `zend` | bool      | Laden als `zend_extension` in plaats van als gewone `extension`.        |

```toml
[[php.extensions."8.5"]]
name = "scrypt"
path = "/opt/homebrew/lib/php/pecl/20250925/scrypt.so"
zend = false
```

Beheer dit met [`yerd php ext`](cli/php#custom-extensions) of het gedeelte **Extra extensies** van de PHP-inspector in de desktop-app in plaats van met de hand - de CLI/daemon **test elke `.so` door hem te laden** voordat hij opslaat. Namen moeten uniek zijn binnen een versie; een dubbele naam of een ongeldig pad maakt de hele configuratie ongeldig.

### `[parked]` {#parked}

Mappen die je hebt "geparkeerd" - elke directe submap wordt een site die wordt geserveerd onder `<dirname>.<tld>`. Zie [Sites](../guide/sites).

| Sleutel | TOML-type        | Betekenis                            | Standaard |
| ------- | ---------------- | ------------------------------------ | ------- |
| `paths` | array of strings | Paden van geparkeerde mappen.        | `[]`    |
| `claims` | table (`docroot → claim`) | Namen zonder achtervoegsel die geparkeerde mappen vasthouden. Beheerd door de daemon. | leeg |

Paden worden **letterlijk** als UTF-8-strings opgeslagen en worden door de configuratielaag **niet gecanonicaliseerd** - `"/srv/foo"` en `"/srv/foo/"` zijn aparte items. Ze worden gesorteerd en zonder dubbele bewaard. Een leeg pad wordt geweigerd (`ParkedPathEmpty`).

```toml
[parked]
paths = ["/Users/you/Sites", "/Users/you/work"]
```

`claims` wordt door de daemon geschreven, niet met de hand. Een map die naar een domein is genoemd (`laravel.com`) wordt geserveerd onder de ingekorte naam (`laravel`), en elke zo'n map krijgt een item `[parked.claims."<docroot>"]` op zijn byte-exacte document root, met de `name` die hij vasthoudt en `url_synced` (alleen `false` zolang een site die bij een upgrade is hernoemd nog wacht op zijn eenmalige URL-update voor `WordPress`/`CodeIgniter`). Een claim houdt de naam bij die map als een andere map hem later wil; de daemon voegt items toe en ruimt ze op na elke scan. Een item met een ongeldige `name` wordt bij het laden weggelaten. Zie [Sites](../guide/sites#parking-a-directory).

```toml
[parked.claims."/Users/you/Sites/laravel.com"]
name = "laravel"
url_synced = true
```

### `[[linked]]` {#linked}

Expliciet geregistreerde sites, elk als eigen item in een array of tables. De volgorde blijft behouden bij inlezen en wegschrijven.

| Sleutel         | TOML-type | Betekenis                                          |
| --------------- | --------- | -------------------------------------------------- |
| `name`          | string    | Sitenaam (het subdomein onder je TLD).             |
| `document_root` | string    | Pad naar de projectmap van de site.                |
| `web_subpath`   | string    | Geserveerde webroot, relatief aan `document_root`. Optioneel. |
| `php`           | string    | Vastgezette PHP-versie voor deze site (bijv. `"8.3"`). Optioneel: zonder volgt de site `[php] default`. |
| `secure`        | boolean   | Of HTTPS voor deze site aan staat.                 |
| `kind`          | string    | `"linked"` of `"parked"`.                          |

`name`, `document_root`, `secure` en `kind` zijn per item verplicht. `php` wordt alleen geschreven voor een vastgezette site (`yerd use <site> <version>`); `yerd link` laat het weg en `yerd use <site> --default` haalt het weg. `name`, `php` en `kind` worden gevalideerd door `yerd-core`; zo wordt een ongeldige sitenaam als `"FOO.BAR"` geweigerd. Namen van gekoppelde sites moeten uniek zijn - een dubbele naam geeft `DuplicateLinkedSite`.

`web_subpath` is de map die daadwerkelijk wordt geserveerd, relatief aan `document_root` (bijv. `"public"` voor Laravel; leeg/afwezig betekent "serveer de document root zelf"). Het is **optioneel en ontbreekt in het bestand als het leeg is**, dus een site die vanuit de projectroot wordt geserveerd, heeft geen regel `web_subpath`. Het moet een gewoon relatief pad zijn - een absoluut pad of een pad met `..` wordt geweigerd (`WebRootEscapes`), zodat een met de hand bewerkte waarde nooit buiten het project kan komen. Yerd zet dit normaal voor je via frameworkdetectie; zie [Webroot](../guide/sites#web-root-the-served-directory).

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

Overrides per site voor **geparkeerde** sites, elk als eigen item in een array of tables. Een geparkeerde site wordt verder puur afgeleid uit een maplijst, dus hij heeft geen plek om een eigen PHP-versie of HTTPS-vlag te bewaren. In plaats van hem te promoveren tot gekoppelde site (wat zijn soort zou veranderen), legt de daemon de override hier vast en past hij die opnieuw toe tijdens de mapscan, zodat de site geparkeerd blijft.

| Sleutel    | TOML-type | Betekenis                                                     |
| ---------- | --------- | ------------------------------------------------------------- |
| `path`     | string    | Het document-root-pad van de geparkeerde site. **Verplicht.** |
| `php`      | string    | Vastgezette PHP-versie. Weglaten om de globale standaard over te nemen. |
| `secure`   | boolean   | Vastgezette HTTPS-vlag. Weglaten om over te nemen (uit).      |
| `web_root` | string    | Vastgezette webroot, relatief aan `path`. Weglaten voor automatische detectie. |
| `front_controller` | boolean | Vastgezette front-controllermodus. Weglaten om af te leiden uit detectie. |

`php`, `secure`, `web_root` en `front_controller` zijn allemaal optioneel - een sleutel weglaten betekent "overnemen" (of, voor `web_root`/`front_controller`, "bij elke scan automatisch afleiden"). Een item kan er één, meerdere of (zinloos) geen vastzetten. De serializer slaat weggelaten sleutels over, dus een gedeeltelijke override blijft netjes op schijf. Net als `web_subpath` bij een gekoppelde site moet `web_root` een gewoon relatief pad binnen het project zijn (anders `WebRootEscapes`). `web_root` zetten is wat `yerd root <parked-site> <path>` doet; `front_controller` zetten is wat `yerd front-controller <parked-site> on|off` doet.

`front_controller = true` stuurt elk request via de `index.php` in de siteroot (het juiste gedrag voor een framework met één front controller, zoals Laravel of Symfony); `false` voert een genoemde `.php` onder de geserveerde root direct uit (klassieke PHP met meerdere pagina's). Ontbreekt de sleutel, dan wordt de modus automatisch afgeleid: een framework dat vanuit een submap wordt geserveerd (niet-lege `web_root`/`web_subpath`) krijgt standaard de front-controllermodus, terwijl WordPress (elke indeling) en gewone sites die vanuit de root worden geserveerd standaard direct uitvoeren. Dezelfde sleutel wordt geaccepteerd binnen een item `[[linked]]`.

::: warning Direct uitvoeren stelt elke `.php` in de geserveerde root bloot
Bij direct uitvoeren (de standaard voor een gewone site die vanuit de root wordt geserveerd) is elk echt `.php`-bestand onder de geserveerde root via een URL uit te voeren - ook een vergeten `phpinfo.php` of een achtergebleven beheertool. Staat de site via een tunnel open buiten loopback, dan zijn die bestanden van buitenaf bereikbaar. Zet `front_controller = true` (of laat `web_root` naar een schone publieke map wijzen) om alles via `index.php` te laten lopen.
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

::: warning `path` moet byte voor byte overeenkomen
De sleutel `path` is de document-root-string van de geparkeerde site, **byte-exact opgeslagen en nooit gecanonicaliseerd** - hij moet precies overeenkomen met het pad dat de mapscan van de daemon oplevert. Canonicaliseer of trim niet en voeg met de hand geen slash aan het eind toe, anders wordt de override niet toegepast. Een leeg `path` wordt geweigerd (`OverridePathEmpty`).
:::

### `[services.<id>]` {#services-id}

Geïnstalleerde services, één tabel per engine, op zijn `id` (`mysql`, `mariadb`, `postgres`, `mongodb`, `clickhouse`, `redis`, `meilisearch`, `elasticsearch` of `versitygw`). Een onbekende service-id laat de validatie mislukken (`UnknownService`). Zie [Services en databases](../guide/services).

| Sleutel     | TOML-type      | Betekenis                                          | Standaard |
| ----------- | -------------- | -------------------------------------------------- | ------- |
| `version`   | string         | Geïnstalleerde versie waaraan deze engine vastzit. | niet gezet |
| `port`      | integer (u16)  | Loopback-poort waarop de engine luistert.          | niet gezet |
| `secondary_port` | integer (u16) | Een tweede loopback-poort, voor een engine die er twee bindt. Alleen ClickHouse gebruikt hem nu: de native-protocolpoort (`yerd service set-port clickhouse <port> --native`). Schema v44. | de standaard van het type (`9000` voor ClickHouse), ontbreekt als hij niet gezet is |
| `enabled`   | boolean        | Of de daemon de service bij het opstarten start (`yerd service set-autostart`). | `true` (`false` voor `[services."reverb:<site>"]` per site) |
| `overrides` | table          | Vrije configuratiedirectives van de engine (zie hieronder). | leeg    |

`version`, `port` en `secondary_port` ontbreken op de wire als ze niet gezet zijn; `enabled` heeft altijd een waarde.

::: tip Tip
`enabled` bepaalt of de daemon de service bij het opstarten automatisch start. `stop` laat het ongewijzigd; `yerd service set-autostart <id> off` houdt een engine uit bij het opstarten, maar stopt hem niet als hij draait. Zie [Services en databases](../guide/services#auto-start-on-boot).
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

Normaal beheer je deze met de opdrachten [`yerd service`](../reference/cli/services) in plaats van met de hand.

`[services.<id>.overrides]` (schema v22) is een string-naar-string-map van **vrije directives voor het eigen configuratiebestand van de engine**. Bij elke start schrijft Yerd ze in het sidecarbestand `conf.d/10-yerd.<ext>` van die service, dat de configuratie van Yerd *na* zijn eigen instellingen insluit - dus een override wint van Yerds standaard voor dezelfde directive. Standaard leeg, en ontbreekt helemaal in het bestand als hij leeg is. Er een zetten herstart nooit iets: hij bereikt de engine bij de volgende start/herstart, precies zoals `port`.

Alleen de engines met een configuratiebestand accepteren overrides - `mysql`, `mariadb`, `postgres`, `redis`, `clickhouse` en `elasticsearch`. Elk heeft een eigen dialect: `my.cnf`-regels voor MySQL/MariaDB (`.cnf`), `postgresql.conf`-regels voor PostgreSQL en `redis.conf`-regels voor Redis (`.conf`), XML-elementen op het hoogste niveau van `<clickhouse>` voor ClickHouse (`.xml`), dat alleen serverinstellingen op het hoogste niveau accepteert, dus een naam met een punt wordt geweigerd (zie [ClickHouse](../guide/services#clickhouse-overrides)), en platte `elasticsearch.yml`-instellingen voor Elasticsearch (`.yml`), die Yerd kopieert naar de `elasticsearch.yml` die het genereert, omdat Elasticsearch geen include-directive heeft (zie [Elasticsearch](../guide/services#elasticsearch-overrides)). Meilisearch, MongoDB en Reverb worden via argv/env aangestuurd, dus ze hebben geen configuratiebestand om te overschrijven en bewaren geen overrides.

Namen moeten beginnen met een letter of `_` en mogen alleen letters, cijfers, `.`, `_`, `-` bevatten. Waarden zijn ≤ 512 bytes zonder controletekens, `;` of `#` (en, buiten PostgreSQL, ClickHouse en Elasticsearch, zonder aanhalingstekens - een ongepaard aanhalingsteken breekt het laden van de hele configuratie af). Validatie gaat **alleen over de vorm**: of de engine een directive accepteert, is de zaak van de engine. Directives die Yerd via getypeerde paden beheert, zijn gereserveerd - de poort, de datamap, de socket, het pid-bestand, logging, de bootstrap-`init-file` van MySQL/MariaDB, de loopback-binding en de eigen `include`-directives van de engines (voor ClickHouse ook de andere listeners, gebruikers en backup-instellingen; voor Elasticsearch ook de cluster- en nodenamen, discovery, machine learning, de GeoIP-downloader, elke `xpack.security.`- en `transport.profiles.`-instelling en lijstitemvormen zoals `http.bind_host.0`). Vergelijken is in elk dialect hoofdletterongevoelig, en de MySQL-familie behandelt ook `-` en `_` als gelijk, dus `Bind_Address` wordt net zo goed geweigerd als `bind-address`.

```toml
[services.mysql.overrides]
max_allowed_packet = "256M"
max_connections = "500"
sql_mode = "STRICT_TRANS_TABLES,NO_ZERO_IN_DATE,NO_ZERO_DATE"

[services.redis.overrides]
maxmemory = "256mb"
maxmemory-policy = "allkeys-lru"
```

::: tip Deze tabel laadt tolerant
Net als bij `[php.directives]` laat een met de hand bewerkt ongeldig of gereserveerd item hier het laden nooit mislukken - het wordt stilletjes weggelaten terwijl geldige items ernaast blijven bestaan, zodat een foute bewerking de daemon niet kan tegenhouden. Een tabel met overrides onder een service die er geen accepteert (`meilisearch`, `mongodb`, `versitygw`, `reverb:<site>`) doet niets in plaats van fataal te zijn. Een waarde zetten via de CLI of de desktop-app valideert nog steeds streng, en weigert een gereserveerde directive met een hint die de opdracht noemt die hem beheert.
:::

Beheer deze met [`yerd service set` / `unset` / `overrides`](cli/services#configuration) of het dialoogvenster **Config-overrides** in de desktop-app. Handmatige bewerkingen die onaangeroerd moeten blijven, horen in het eigen bestand `conf.d/50-local.<ext>` van de service in plaats van hier - zie [Configuratie-overrides voor services](../guide/services#service-configuration-overrides).

### `[mail]` {#mail}

De ingebouwde SMTP-server die mail opvangt - een sink in Herd-stijl die mail op een loopback-poort accepteert en bewaart, zodat je hem in de desktop-app kunt bekijken. **Opvangen staat standaard aan.**

| Sleutel   | TOML-type     | Betekenis                                              | Standaard |
| --------- | ------------- | ------------------------------------------------------ | ------- |
| `enabled` | boolean       | Of de daemon de opvangserver bij het opstarten start.  | `true`  |
| `port`    | integer (u16) | Loopback-poort waaraan de opvangserver bindt op `127.0.0.1`. | `2525`  |

Staat hij aan, dan bindt de daemon `port` op `127.0.0.1`; een bezette poort is niet fataal - de daemon logt het en draait verder zonder dat de opvang luistert. Validatie weigert `port = 0` (`MailPortZero`).

Omdat de standaard van deze sectie (aan, poort `2525`) het gangbare geval is, **laat de serializer `[mail]` helemaal weg als die overeenkomt met de standaard** - een standaardbestand heeft dus helemaal geen tabel `[mail]`. De tabel wordt pas geschreven zodra een waarde van de standaard afwijkt.

```toml
[mail]
enabled = true
port = 2525
```

### `[dumps]` {#dumps}

Instellingen voor extensietelemetrie die [Insights](../guide/laravel-dumps) en de bijbehorende Live feed delen. De dumpserver ontvangt per request telemetrieframes van de extensie `yerd-php-ext`; deze sectie is de duurzame bron van waarheid. **Standaard aan**: `enabled` is de globale opnameschakelaar, en welke sites daadwerkelijk worden opgenomen, kies je per site in [`[insights]`](#insights).

| Sleutel   | TOML-type     | Betekenis                                                           | Standaard |
| --------- | ------------- | ------------------------------------------------------------------- | ------- |
| `enabled` | boolean       | Globale opnameschakelaar van de extensie. Bij `false` stuurt geen enkele site de traceparameters van de extensie, dus wordt alleen de timing van requests vastgelegd. | `true`  |
| `port`    | integer (u16) | Loopback-poort waarop de dumpserver luistert / waarmee de extensie verbindt. | `2304`  |
| `persist` | boolean       | Bij `false` wordt de buffer bij elk nieuw request gewist (weergave van het laatste request); `true` verzamelt over requests heen. | `false` |
| `features`| table         | Opnameschakelaars per functie (zie hieronder).                    | leeg    |

Validatie weigert `port = 0` (`DumpsPortZero`).

`[dumps.features]` is een map van functienaam → bool. De sleutels zijn `dumps`, `queries`, `jobs`, `views`, `requests`, `logs`, `cache` en `http`. **Een ontbrekende sleutel betekent "aan"** (behalve `http`, dat standaard uit staat), dus de tabel heeft alleen items nodig voor functies die je hebt gewijzigd. Een lege map ontbreekt in het bestand, en dat geldt ook voor de hele tabel `[dumps]` als die overeenkomt met de standaard (aan, poort `2304`, geen overrides).

De daemon schrijft nog steeds een runtime-kopie `{state}/dumps/state.json` voor oudere extensies, maar de `enabled` daarin is altijd `false`: een actuele extensie krijgt haar instructies per request van de proxy, en een oudere blijft inactief in plaats van elke site op te nemen.

```toml
[dumps]
enabled = false   # only written when capture is switched off
port = 2304
persist = false

[dumps.features]
queries = false   # absent keys default to on; only the off ones need listing
```

### `[tunnel]` {#tunnel}

Bewaarde status voor het [delen van sites](../guide/sharing): benoemde Cloudflare-tunnels, deelwachtwoorden en de [tunnelproviders](../guide/sharing#tunnel-providers). Alles is **standaard leeg of standaard** - de hele tabel `[tunnel]` ontbreekt in het bestand tot je een benoemde tunnel aanmaakt, een site openstelt, een deelwachtwoord zet, een standaardprovider kiest of ngrok configureert. De status van snelle tunnels wordt nooit bewaard (die bestaat alleen in de draaiende daemon).

| Sleutel / subtabel | Vorm                    | Betekenis                                                     |
| ---------------- | ------------------------- | ------------------------------------------------------------- |
| `default_provider` | `cloudflare` \| `ngrok` \| `zrok` | De provider die nieuwe deelsessies gebruiken. Standaard `cloudflare` (ontbreekt in het bestand zolang dat zo is). |
| `[tunnel.named]` | map `name → uuid`         | De benoemde tunnels die op je Cloudflare-account zijn aangemaakt. |
| `[tunnel.sites]` | map `site → hostname`     | Publieke hostnamen per site, opengesteld via de benoemde tunnel. |
| `[tunnel.passwords]` | map `site → password` | Deelwachtwoorden per site (HTTP basic auth, elke gebruikersnaam) voor elk soort tunnel. |
| `[tunnel.ngrok]` | `authtoken`, `domain` (beide optionele strings) | De authtoken van de ngrok-agent en een optioneel statisch domein als kale hostnaam (`name.ngrok-free.app`). |

Validatie weigert lege sleutels/waarden (`TunnelEntryEmpty`), een hostnaam in `[tunnel.sites]` die geen aannemelijke DNS-naam is (`TunnelHostnameInvalid`), elke sleutel of UUID met tekens die onveilig zijn in paden of YAML (`TunnelKeyInvalid`), en een wachtwoord dat leeg is, langer dan 128 bytes is of een controleteken bevat (`TunnelPasswordInvalid`). Wachtwoorden worden als platte tekst opgeslagen in het configuratiebestand met `0600` en worden nooit via IPC teruggegeven; zet ze met `yerd tunnel password` in plaats van met de hand. Een authtoken in `[tunnel.ngrok]` moet uit 1-256 zichtbare ASCII-tekens bestaan, zonder witruimte en niet beginnend met `-` (`TunnelNgrokAuthtokenInvalid`), en het domein moet een aannemelijke DNS-naam zijn (`TunnelNgrokDomainInvalid`). De authtoken staat als platte tekst in het configuratiebestand met `0600` en wordt via IPC alleen gemaskeerd teruggegeven; zet hem met `yerd tunnel ngrok token` in plaats van met de hand. De accounttoken van zrok wordt hier niet opgeslagen: zrok bewaart die in zijn eigen omgeving onder de datamap. Het accountcertificaat en de credentials per tunnel worden hier **niet** opgeslagen - die staan in een map met `0700` die van de daemon is, nooit in het configuratiebestand.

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

Zolang er minstens één item in `[tunnel.sites]` bestaat (en je bent ingelogd met een aangemaakte tunnel), start de daemon de benoemde tunnel bij elke start. De laatste hostnaam wissen stopt hem en houdt hem ook na herstarts uit.

### `[groups]` {#groups}

Zelf gedefinieerde sitegroepen voor de weergave Sites in de desktop-app. Puur een organisatorische laag - groepen hebben geen invloed op routering. Beide velden zijn **standaard leeg**, dus de hele tabel `[groups]` ontbreekt in het bestand tot je een groep aanmaakt.

| Sleutel   | TOML-type         | Betekenis                                                       |
| --------- | ----------------- | --------------------------------------------------------------- |
| `order`   | array of strings  | Weergavenamen van groepen, in weergavevolgorde.               |
| `members` | table (`site → group`) | Groepslidmaatschap per site, op sitenaam.                 |

Lidmaatschap gaat op **sitenaam**, niet op document root, dus een groep geldt voor geparkeerde en gekoppelde sites zonder het eigen record van een van beide te raken. Een site die niet in `members` staat, hoort bij geen groep: de GUI toont hem in de sectie van zijn geparkeerde map, of onder Gekoppeld. `Unallocated` blijft gereserveerd als groepsnaam.

Validatieregels (afgedwongen door `Config::validate`): elke naam in `order` moet niet-leeg zijn (`GroupNameEmpty`) en uniek, ongeacht ASCII-hoofdletters (`GroupDuplicate`); de naam `Unallocated` is in elke schrijfwijze gereserveerd en wordt geweigerd (`GroupNameReserved`); en elke waarde in `members` moet verwijzen naar een groep in `order`, ook ongeacht hoofdletters (`GroupMemberDangling`). Of een site met een sleutel nog bestaat, wordt niet gecontroleerd - geparkeerde sites worden bij elke scan van schijf ontdekt en hebben geen configuratierecord om tegen te controleren.

```toml
[groups]
order = ["Blog", "Shop"]

[groups.members]
api = "Blog"
```

### `[favourites]` {#favourites}

Sites met een ster in de desktop-app. Puur een organisatorische laag - favorieten hebben geen invloed op routering. **Standaard leeg**, dus de hele tabel `[favourites]` ontbreekt in het bestand tot je een site een ster geeft.

| Sleutel | TOML-type        | Betekenis                                       |
| ------- | ---------------- | ----------------------------------------------- |
| `sites` | array of strings | Namen in kleine letters van de favoriete sites. |

Net als lidmaatschap van `[groups]` gaan items op **sitenaam** en worden ze niet gecontroleerd tegen live sites, dus een favoriet voor een site die inmiddels is ontkoppeld of niet meer geparkeerd is, wordt gewoon genegeerd.

```toml
[favourites]
sites = ["blog"]
```

### `[added]` {#added}

Wanneer elke site aan Yerd is toegevoegd, in Unix-seconden. Het Overzicht van de desktop-app gebruikt dit voor de lijst **Recent toegevoegd**; het heeft geen invloed op routering. De daemon houdt het bij, dus je hoeft het nooit te bewerken: een site koppelen of aanmaken legt de tijd vast (een geparkeerde map koppelen behoudt zijn parkeertijd), en een geparkeerde site wordt vastgelegd zodra een scan hem voor het eerst vindt. **Standaard leeg**, dus de hele tabel `[added]` ontbreekt in het bestand tot er iets is vastgelegd.

| Sleutel            | TOML-type                     | Betekenis                                                               |
| ------------------ | ----------------------------- | ----------------------------------------------------------------------- |
| `baseline_pending` | array of strings              | Geparkeerde roots waarvan de bestaande sites nog als ongedateerd moeten worden vastgelegd. Gezet door de migratie v33 → v34; een root verdwijnt zodra een scan er een site onder vindt. Ontbreekt als leeg. |
| `[added.linked]`   | table (`name → seconds`)      | Toevoegtijden voor **gekoppelde** sites, op sitenaam.                   |
| `[added.parked]`   | table (`docroot → seconds`)   | Tijden van eerste waarneming voor **geparkeerde** sites, op byte-exacte document root. |

Een waarde van `0` betekent dat de site al bestond voordat Yerd toevoegtijden vastlegde. Hij wordt als ongedateerd getoond, en door het item te bewaren krijgt de site later geen tijdstempel meer. Bij een upgrade naar v34 wordt elke geparkeerde site die al wordt geserveerd als `0` vastgelegd, zodat bestaande projecten de lijst Recent toegevoegd niet overspoelen; bestaande gekoppelde sites hebben gewoon geen item.

Net als bij `[domains]` gaan geparkeerde sites op document root, dus een map hernoemen geeft de site een nieuwe tijd. Een item wordt verwijderd als zijn site wordt ontkoppeld of niet meer wordt geserveerd, behalve zolang zijn geparkeerde map ontbreekt (een niet-gekoppelde schijf), zodat de tijd blijft bestaan tot de map terugkomt. Een site ontkoppelen die in een geparkeerde map staat, neemt zijn tijd mee naar het geparkeerde item.

```toml
[added.linked]
blog = 1764100000

[added.parked]
"/Users/you/Sites/api" = 0
```

### `[insights]` {#insights}

Instellingen van [Insights](../guide/laravel-dumps). **Standaard leeg**: de hele tabel ontbreekt tot een site begint met opnemen of een drempel wijzigt, en `[insights.thresholds]` ontbreekt zolang elke drempel op zijn standaard staat.

| Sleutel | TOML-type        | Betekenis                                                  |
| ------- | ---------------- | ---------------------------------------------------------- |
| `sites` | array of strings | Namen in kleine letters van de sites waarvoor Insights-opname aan staat. Net als bij `[favourites]` gaan items op sitenaam en worden ze niet gecontroleerd tegen live sites. Ontbreekt als leeg. |

`[insights.thresholds]` stelt de probleemdetectie af. Elke sleutel heeft een eigen standaard, en een wijziging geldt voor requests die daarna worden vastgelegd.

| Sleutel           | TOML-type     | Betekenis                                                           | Standaard |
| ----------------- | ------------- | ------------------------------------------------------------------- | ------- |
| `n_plus_one_min`  | integer (u32) | Herhalingen van één queryvorm vanaf één aanroeplocatie die als N+1 tellen. | `5`     |
| `duplicate_min`   | integer (u32) | Identieke query's (zelfde SQL en bindings) die als duplicaat tellen. | `2`     |
| `slow_query_ms`   | integer (u32) | Een query die trager is dan dit aantal milliseconden is traag.      | `100`   |
| `large_read_rows` | integer (u32) | Een read zonder `LIMIT` die minstens dit aantal rijen teruggeeft, is een grote read. | `1000` |
| `max_queries`     | integer (u32) | Een request dat meer dan dit aantal query's uitvoert, wordt gemarkeerd. | `50`    |

Validatie weigert een drempel van `0` en een `duplicate_min` onder `2` (`InsightsThresholdInvalid`).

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

Domeinaanpassing voor een site **of een hostproxy**: het primaire (canonieke) domein plus eventuele extra aliassen, subdomeinen en wildcards waarvoor hij antwoordt. **Standaard leeg** - de hele tabel `[domains]` ontbreekt tot je iets aanpast met [`yerd domain`](./cli/domains). Een niet-aangepaste site of proxy antwoordt alleen op zijn standaard-apex `<name>.<tld>`; subdomeinen resolven **niet** vanzelf.

De tabel is opgesplitst per soort claimant, waarbij de eerste twee `[[overrides]]` volgen:

| Sleutel            | TOML-type                 | Betekenis                                                       |
| ------------------ | ------------------------- | --------------------------------------------------------------- |
| `[domains.linked]` | table (`name → delta`)    | Delta's voor **gekoppelde** sites, op sitenaam.                 |
| `[domains.parked]` | table (`docroot → delta`) | Delta's voor **geparkeerde** sites, op byte-exacte document root. |
| `[domains.proxy]`  | table (`name → delta`)    | Delta's voor **hostproxy's**, op proxynaam.      |

Gekoppelde sites op naam en geparkeerde op document root komt overeen met `[[overrides]]`, zodat routering een maphernoeming overleeft en een geparkeerde site zijn domeinen houdt zonder een eigen configuratierecord.

Elk item is een **delta** ten opzichte van de standaard-apex, met drie optionele velden:

| Veld         | TOML-type        | Betekenis                                                            |
| ------------ | ---------------- | -------------------------------------------------------------------- |
| `added`      | array of strings | Extra domeinen waarvoor de site antwoordt (exact of wildcard met één label). |
| `suppressed` | array of strings | Standaarddomeinen die vervallen (alleen ooit de apex).               |
| `primary`    | string           | Het canonieke domein (moet exact zijn, nooit een wildcard).          |

Waarden worden opgeslagen als **subdelen** - het deel links van de TLD, precies zoals de router vergelijkt - en niet als volledige FQDN's. Onder TLD `test` wordt `corp.test` opgeslagen als `corp`, `*.blog.test` als `*.blog` en de apex `blog.test` als `blog`. Een `*` helemaal links is een wildcard voor één label (`*.blog` matcht `api.blog.test`, nooit `x.api.blog.test`).

`Config::validate` dwingt alleen structurele regels af (geen dubbele `added`; `added` en `suppressed` overlappen niet; `primary` is geen wildcard). Lidmaatschap van de TLD, uniciteit over sites heen en "houd minstens één exact domein" worden afgedwongen door de daemon, die als enige geparkeerde sites op schijf kan zien.

```toml
[domains.linked.blog]
added = ["corp", "*.blog"]
suppressed = ["blog"]
primary = "corp"

[domains.parked."/Users/me/Sites/shop"]
added = ["shop-staging"]
```

### `[[proxies]]` {#proxies}

Hostproxy's (reverse proxy's) - een host `<name>.<tld>` die in zijn geheel wordt doorgestuurd naar een draaiende service, zonder PHP of document root. **Standaard leeg** (de array ontbreekt in het bestand) tot je er een toevoegt met [`yerd proxy`](./cli/proxies). De volgorde blijft behouden bij inlezen en wegschrijven.

| Veld     | TOML-type | Betekenis                                                       |
| -------- | --------- | --------------------------------------------------------------- |
| `name`   | string    | Een of meer DNS-labels gescheiden door punten (`reverb`, `api.account`). `<name>.<tld>` is het **standaard**domein; [`[domains.proxy]`](#domains) kan er meer toevoegen en, zodra er een ander exact domein bestaat, de standaard vervangen of onderdrukken. |
| `target` | string    | De upstream-URL, `http://host:port` of `https://host:port`.     |
| `secure` | bool      | Of de proxy via HTTPS wordt geserveerd (geschakeld met `yerd secure`). |

```toml
[[proxies]]
name = "reverb"
target = "http://127.0.0.1:8080"
secure = true
```

### `[proxy_rules]` {#proxy-rules}

Proxyregels per site op padprefix - een pad op een bestaande site dat naar een service wordt doorgestuurd, terwijl PHP elk ander pad serveert. **Standaard leeg** (de hele tabel ontbreekt) tot je een regel toevoegt. Opgesplitst per soort site, precies zoals `[domains]`: regels van gekoppelde sites gaan op sitenaam, die van geparkeerde sites op byte-exacte document root, zodat routering een maphernoeming overleeft.

| Sleutel                | TOML-type                       | Betekenis                                     |
| ---------------------- | ------------------------------- | --------------------------------------------- |
| `[proxy_rules.linked]` | table (`name → array of rules`) | Regels voor **gekoppelde** sites, op naam.    |
| `[proxy_rules.parked]` | table (`docroot → array`)       | Regels voor **geparkeerde** sites, op docroot. |

Elke regel is een tabel `{ prefix, target }`. De laatste regel van een site verwijderen laat zijn sleutel helemaal vervallen, zodat het bestand byte-identiek terugkomt bij inlezen en wegschrijven.

```toml
[[proxy_rules.linked.myapp]]
prefix = "/app"
target = "http://127.0.0.1:8080"
```

`Config::validate` dwingt de structurele regels af die het kan zien (proxynamen uniek onder proxy's en ten opzichte van gekoppelde sites; de regelprefixen van een site uniek; geen target dat naar een `.<tld>`-host wijst). Botsingen met geparkeerde sites en de beveiliging tegen een loopback-lus op de eigen poort worden afgedwongen door de daemon, die als enige de daadwerkelijk gebonden poorten kent en geparkeerde sites op schijf ziet.

### `[route_rules]` {#route-rules}

**Routerings**regels per site op padprefix (schema v21) - URI's onder een prefix die met geen echt bestand overeenkomen, worden afgehandeld door een target *binnen de site*. **Standaard leeg** (de hele tabel ontbreekt) tot je een regel toevoegt. Opgesplitst per soort site, precies zoals `[proxy_rules]` en `[domains]`: regels van gekoppelde sites gaan op sitenaam, die van geparkeerde sites op byte-exacte document root, zodat routering een maphernoeming overleeft.

| Sleutel                | TOML-type                       | Betekenis                                     |
| ---------------------- | ------------------------------- | --------------------------------------------- |
| `[route_rules.linked]` | table (`name → array of rules`) | Regels voor **gekoppelde** sites, op naam.    |
| `[route_rules.parked]` | table (`docroot → array`)       | Regels voor **geparkeerde** sites, op docroot. |

Elke regel is een tabel `{ prefix, target }`, waarbij `target` een pad is **relatief aan de geserveerde root van de site**. De laatste regel van een site verwijderen laat zijn sleutel helemaal vervallen, zodat het bestand byte-identiek terugkomt bij inlezen en wegschrijven.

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

Een regel geldt alleen als het request met geen echt bestand overeenkwam - precies nginx' `try_files $uri $uri/ <target>`. Een `.php`-target draait als geneste front controller en accepteert elke HTTP-methode; al het andere wordt als statisch document geserveerd en beantwoordt alleen `GET`/`HEAD`. De `target` wordt bij het laden gevalideerd als **veilig relatief pad**, dus een met de hand bewerkt absoluut pad of een pad met `..` is een harde parsefout in plaats van een stil beveiligingslek.

::: warning Niet hetzelfde als `[proxy_rules]`
Een proxyregel stuurt door naar een aparte draaiende HTTP-service; een routeringsregel verwijst naar een bestand binnen de eigen boom van de site. Heeft een site beide op dezelfde prefix, dan wint de proxyregel - die onderschept het request voordat PHP-resolutie überhaupt draait.
:::

Beheer deze met [`yerd route`](cli/routes), of **Routeringsregels…** in de site-inspector van de desktop-app. Een site waarvan de webroot een `index.html` en geen `index.php` bevat, krijgt automatisch SPA-routering, zonder dat hier een regel wordt opgeslagen.

### `[response_headers]` {#response-headers}

Eigen **response-headers** per site (schema v25) en per proxy (schema v33) - elke header wordt toegevoegd aan elke response die Yerd voor de site of de hostproxy produceert, en vervangt een header met dezelfde naam. **Standaard leeg** (de hele tabel ontbreekt) tot je een header zet. Siteheaders zijn per soort site opgesplitst, precies zoals `[route_rules]`: headers van gekoppelde sites gaan op sitenaam, die van geparkeerde sites op byte-exacte document root. Proxyheaders gaan op proxynaam.

| Sleutel                     | TOML-type                         | Betekenis                                       |
| --------------------------- | --------------------------------- | ----------------------------------------------- |
| `[response_headers.linked]` | table (`name → array of headers`) | Headers voor **gekoppelde** sites, op naam.     |
| `[response_headers.parked]` | table (`docroot → array`)         | Headers voor **geparkeerde** sites, op docroot. |
| `[response_headers.proxy]`  | table (`name → array of headers`) | Headers voor **hostproxy's**, op proxynaam. |

Elke header is een tabel `{ name, value }`, bewaard in de volgorde waarin hij is gezet. De laatste header van een site verwijderen laat zijn sleutel helemaal vervallen, zodat het bestand byte-identiek terugkomt bij inlezen en wegschrijven.

```toml
# CORS for a frontend on app.test calling the api site
[[response_headers.linked.api]]
name = "Access-Control-Allow-Origin"
value = "https://app.test"
```

Elk item wordt bij het laden gevalideerd: de naam moet een geldige HTTP-headernaam zijn en geen header die Yerd beheert (`Connection`, `Keep-Alive`, `Transfer-Encoding`, `Upgrade`, `TE`, `Trailer`, `Content-Length`, `Host` of een `Proxy-*`), en de waarde moet niet-leeg zijn zonder controletekens. Een met de hand bewerkt item dat hier niet aan voldoet, is een harde parsefout, en twee items voor één site met dezelfde naam (ongeacht hoofdletters) laten de validatie mislukken. Een proxysleutel die naar geen geconfigureerde proxy verwijst, wordt genegeerd, en een proxy verwijderen laat zijn sleutel vervallen.

Beheer deze met [`yerd header`](cli/headers), of de kaart **Response-headers** in de site- en proxy-inspectors van de desktop-app.

### `[site_processes]` {#site-processes}

Definities en overrides van [processen](../guide/site-processes) per site (schema v36). **Ontbreekt** tot een site een proces of een override heeft. Opgesplitst per soort site, zoals `[route_rules]`: gekoppelde sites gaan op naam, geparkeerde sites op byte-exacte document root.

| Sleutel | TOML-type | Betekenis |
| --- | --- | --- |
| `idle_timeout` | integer | De inactiviteitstime-out van de site in minuten, die `[site_process_defaults].idle_minutes` overschrijft. Ontbreekt hij, dan geldt de standaard. |
| `wake_on_shared` | boolean | Of requests via delen en LAN de processen van de site mogen starten, wat de standaard overschrijft. Ontbreekt hij, dan geldt de standaard. |
| `project_trust` | string | `sha256:<hex>` van het blok `[[processes]]` in `.yerd.toml` dat je het laatst hebt goedgekeurd. Geschreven door Yerd. |
| `[[...processes]]` | array of tables | De definities, op volgorde. Dezelfde sleutels als [`[[processes]]` in het projectbestand](./project-file#processes): `name`, `command`, `cwd`, `kind`, `mode`, `ready`, `stop_signal`, `stop_grace`. Standaardwaarden worden weggelaten. |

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

Definities worden bij het laden gevalideerd (naam, opdracht, werkmap en gereedheid); een definitie die faalt, is een harde parsefout. Het laatste proces en de laatste override van een site verwijderen laat zijn sleutel vervallen. Beheer deze met [`yerd processes`](cli/processes) of de kaart **Processen** in de site-inspector van de desktop-app.

### `[site_process_defaults]` {#site-process-defaults}

De globale standaarden die de processen van elke site gebruiken, tenzij de site ze overschrijft (schema v36). **Ontbreekt** zolang elke waarde de ingebouwde waarde is, en elke sleutel wordt alleen geschreven als hij afwijkt van zijn ingebouwde waarde. Elk getal moet minstens 1 zijn.

| Sleutel | TOML-type | Betekenis | Ingebouwd |
| --- | --- | --- | --- |
| `idle_minutes` | integer | Minuten zonder request voordat `on_request`-processen stoppen. | `15` |
| `hold_secs` | integer | Seconden dat een request dat geen pagina is wordt vastgehouden terwijl processen starten, voordat er een `503` volgt. | `30` |
| `failure_cooldown_secs` | integer | Seconden dat een mislukte start zijn fout toont voordat het volgende request het opnieuw probeert. | `10` |
| `run_timeout_secs` | integer | Seconden die één `run`-proces mag duren. | `600` |
| `alive_secs` | integer | Seconden dat een daemon zonder gereedheidscontrole moet blijven draaien om als gereed te tellen. | `3` |
| `stop_grace_secs` | integer | Seconden tussen het stopsignaal en een geforceerde kill. | `10` |
| `wake_on_shared` | boolean | Of requests via delen en LAN processen mogen starten. | `true` |
| `log_max_mb` | integer | MiB die een proceslog mag bereiken voordat hij wordt geroteerd naar `<name>.log.1`. | `10` |

```toml
[site_process_defaults]
idle_minutes = 30
stop_grace_secs = 20
```

Beheer deze met [`yerd processes defaults`](cli/processes#defaults) of de kaart **Siteprocessen** in de instellingen van de desktop-app.

### `[laravel_rust]` {#laravel-rust}

De loopback-poort van elke [Laravel Rust](../guide/laravel-rust)-site (schema v37). **Ontbreekt** tot Yerd een Laravel Rust-site detecteert. Opgesplitst per soort site, zoals `[site_processes]`: gekoppelde sites gaan op naam, geparkeerde sites op byte-exacte document root. Yerd kent een poort uit `8100`-`8999` toe zodra het de site voor het eerst ziet en wijzigt die nooit; requests naar de domeinen van de site worden doorgestuurd naar `127.0.0.1:<port>`. Tegelijk voegt Yerd het beheerde proces `laravel-rust` van de site toe aan `[site_processes]`, zodat de app bij het eerste request start. Een poort die hier al staat, markeert een site die Yerd al heeft gezien, zodat het verwijderen van dat proces (`yerd laravel-rust off`) bij de volgende scan niet ongedaan wordt gemaakt.

```toml
# Laravel Rust app ports, assigned by Yerd.
[laravel_rust.linked]
my-app = 8100

[laravel_rust.parked]
"/Users/you/Sites/shop" = 8101
```

Poorten moeten niet-nul en uniek zijn over beide maps heen, en een gekoppelde sleutel moet een `[[linked]]`-site noemen; al het andere laat de validatie mislukken. Items blijven bewaard als een map wordt verwijderd, en koppelen, ontkoppelen en niet meer parkeren nemen ze mee, zoals bij `[site_processes]`. Of Yerd de app draait, wordt hier niet opgeslagen: dat is het proces `laravel-rust` van de site in `[site_processes]`, beheerd met [`yerd laravel-rust`](cli/laravel-rust).

### `[laravel_go]` {#laravel-go}

De loopback-poort van elke [Laravel Go](../guide/laravel-go)-site (schema v38), precies zo opgebouwd als `[laravel_rust]`. **Ontbreekt** tot Yerd een Laravel Go-site detecteert. Poorten komen uit dezelfde pool `8100`-`8999` en moeten uniek zijn over beide tabellen heen. Het bijbehorende beheerde proces in `[site_processes]` is `laravel-go`, beheerd met [`yerd laravel-go`](cli/laravel-go).

```toml
# Laravel Go app ports, assigned by Yerd.
[laravel_go.linked]
api = 8102

[laravel_go.parked]
"/Users/you/Sites/shop" = 8103
```

### `[web_tools]` {#web-tools}

De webtools die Yerd zelf serveert (schema v41). Op dit moment is dat alleen
[Adminer](../guide/tooling#adminer), na installatie geserveerd op
`adminer.<tld>`. **Weggelaten** zolang er geen domein is ingesteld (een expliciete `domain = "adminer"` blijft staan).

| Sleutel              | TOML-type | Betekenis                                                               | Standaard   |
| -------------------- | --------- | ----------------------------------------------------------------------- | ----------- |
| `adminer.domain`     | string    | Het domein waarop Adminer bereikbaar is, zonder de TLD (`"db"` serveert `db.test`). Nooit een wildcard. | `"adminer"` |

```toml
[web_tools.adminer]
domain = "db"
```

Een wildcarddomein is een harde laadfout (`WebToolWildcardDomain`). Een site of
proxy die hetzelfde domein claimt, gaat altijd voor; Adminer is weer bereikbaar
zodra die claim verdwijnt. Beheer dit met
[`yerd adminer domain`](cli/tooling#adminer) of **Wijzigen** op de rij van Adminer
in Tools van de desktop-app.

### `[lan_ports]` {#lan-ports}

De poort waarop elke [op het LAN geopende](cli/lan#opening-a-site-on-its-own-port) site wordt geserveerd (schema v42), opgebouwd zoals `[laravel_rust]`: gekoppelde sites op naam, geparkeerde sites op document root. **Ontbreekt** zolang er geen site open is. Yerd kiest de eerste vrije poort in `7400`-`7599` als je een site opent en houdt die vast tot je de site sluit, zodat een URL in je bladwijzers of een gescande QR-code geldig blijft.

```toml
# Sites served on their own LAN port, assigned by Yerd.
[lan_ports.linked]
shop = 7400

[lan_ports.parked]
"/Users/you/Sites/blog" = 7401
```

Poorten moeten 1024 of hoger zijn, uniek, en niet al in gebruik door een andere instelling (de web- en fallbackpoorten, `dns_port`, `lan_setup_port`, `mail.port`, `dumps.port`, de expliciete `port` van een service, `[laravel_rust]` en `[laravel_go]`). Een gekoppelde sleutel moet een `[[linked]]`-site noemen. Koppelen, ontkoppelen en niet meer parkeren nemen items mee. Een poort wordt alleen geserveerd zolang de LAN-modus (`lan_enabled`) aan staat.

### `[network]` {#network}

De uitgaande HTTP-proxy (schema v28) die Yerd gebruikt voor zijn eigen downloads, updatecontroles en de tools die het draait. **Ontbreekt** zolang hij de standaardwaarden heeft (systeemdetectie, geen handmatige URL's, geen uitzonderingen). Zie de [gids voor uitgaande proxy's](../guide/corporate-networks).

| Sleutel       | TOML-type        | Betekenis                                                               | Standaard  |
| ------------- | ---------------- | ----------------------------------------------------------------------- | ---------- |
| `mode`        | string           | `"system"` (detecteren), `"manual"` (de URL's hieronder gebruiken) of `"off"` (direct). | `"system"` |
| `http_proxy`  | string           | Handmatige proxy voor `http://`-requests, bijv. `"http://user:pass@proxy.corp:3128"`. | afwezig |
| `https_proxy` | string           | Handmatige proxy voor `https://`-requests. Valt terug op `http_proxy` als hij ontbreekt. | afwezig |
| `no_proxy`    | array of strings | Je uitzonderingen, genormaliseerd opgeslagen (`*.corp.com` wordt `.corp.com`, poorten vervallen). Loopback en `.<tld>` worden altijd uitgezonderd en staan hier niet. | `[]` |

```toml
[network]
mode = "manual"
http_proxy = "http://alice:s3cret@proxy.corp:3128"
no_proxy = [".corp.com", "10.0.0.0/8"]
```

URL's moeten `http://` of `https://` zijn, zonder pad; een foute URL is een harde laadfout die de URL nooit herhaalt. `mode = "manual"` zonder een van beide URL's laat de validatie mislukken (`ManualProxyMissingUrl`). URL's worden met hun credentials bewaard, wat een van de redenen is dat het bestand alleen voor de eigenaar wordt geschreven (zie [Atomair opslaan](#atomic-saves)). Beheer dit met [`yerd network proxy`](cli/network) of de kaart **Netwerk** in de instellingen van de desktop-app.

### `[external_apps]` {#external-apps}

De voorkeurseditor en -terminal (schema v45), ingesteld in de desktop-app onder Instellingen › Externe apps. De knoppen **Editor** en **Terminal**, het snelle paneel en [`yerd edit` / `yerd term`](cli/sites#yerd-edit-and-yerd-term) gebruiken ze allemaal. **Ontbreekt** zolang er niets is ingesteld.

| Sleutel | Betekenis |
| --- | --- |
| `editor` | De voorkeurseditor. Ontbreekt hij, dan wordt automatisch gedetecteerd. |
| `terminal` | De voorkeursterminal. Ontbreekt hij, dan wordt de standaardterminal van het systeem gebruikt. |
| `site_editors.<name>` | De editor voor één site, met de sitenaam in kleine letters als sleutel. |

Elk item is een tabel met een `kind`:

| `kind` | Andere sleutels | Betekenis |
| --- | --- | --- |
| `system` | geen | De systeemstandaard: de bestandsbeheerder voor een editor, de standaardterminal voor een terminal. |
| `known` | `id` | Een app die Yerd kent, zoals `phpstorm`, `zed`, `nova`, `iterm2` of `ghostty`. |
| `custom` | `target`, `name` | Een app die je zelf hebt gekozen. `target` is een absoluut pad naar een `.app`-bundel (macOS) of het id van een `.desktop`-bestand, zoals `org.gnome.Ptyxis.desktop` (Linux); `name`, hoogstens 128 tekens, is de naam die Yerd toont. |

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

Net als bij `[favourites]` worden sitesleutels niet gecontroleerd tegen bestaande sites; als je een geparkeerde site hernoemt, verhuist de editor mee. Een app die niet op deze machine geïnstalleerd is, is geen fout: Yerd toont hem als niet geïnstalleerd en valt terug op de volgende keuze. Een ongeldige `target` (een relatief pad, of een naam die geen `.app`-pad en geen `.desktop`-id is) faalt bij de validatie.

### `[worktrees]` {#worktrees}

De git-worktrees die Yerd serveert (schema v46), één tabel per worktree met het absolute pad van de map als sleutel. **Beheerd door de daemon**, en weggelaten zolang er geen zijn.

| Sleutel | Betekenis |
| --- | --- |
| `repo` | Het absolute pad van de hoofdcheckout. |
| `branch` | De branch die bij de laatste scan was uitgecheckt. |
| `domain` | Het domein van de worktree zonder de TLD, zoals `feature-a.shop`. |
| `created` | Of Yerd de worktree heeft aangemaakt. Yerd verwijdert alleen een worktree die het zelf heeft aangemaakt. |
| `added` | Wat Yerd heeft toegevoegd aan de site die hem serveert: `link`, `domain`, `primary`, `php`, `node`, `secure`, `web_root`, `processes`. Alleen deze worden ongedaan gemaakt als de worktree verdwijnt. |
| `state` | `adding`, `pending`, `provisioned`, `ready`, `failed`, `needs_setup` of `missing`. |
| `state_before_missing` | De status waarnaar wordt teruggekeerd als een `missing` map terug is. |
| `failure` | Waarom het laatste inrichten is mislukt. |
| `service`, `database` | De eigen database die hij gebruikt, samen ingesteld. Ontbreken als hij de database van zijn hoofdsite deelt of SQLite gebruikt. |
| `db`, `build`, `migrate`, `database_done`, `seed_done` | Wat er bij een onafgemaakte inrichting was gevraagd en hoe ver die is gekomen. |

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

De databases die Yerd voor worktrees heeft aangemaakt (schema v46): `service`, `name`, `repo`, `branch` en `complete`. Een item overleeft zijn worktree, zodat een bewaarde database opnieuw kan worden aangeboden als de branch terugkomt. Yerd dropt nooit een worktree-database die hier niet staat of niet `complete` is. **Beheerd door de daemon**, en weggelaten zolang er geen zijn.

## Schemaversies en migratie {#schema-versioning-and-migration}

Elk configuratiebestand **moet** een sleutel `version = N` op het hoogste niveau hebben - die is de enige trigger voor migratie naar een nieuwere versie. De huidige schemaversie is `46`.

Bij het laden van een bestand kiest de daemon de route op basis van de versie die hij aantreft:

```text
found  > CURRENT (46)   →  error (UnsupportedVersion) - a newer Yerd wrote this file
found == CURRENT (46)   →  parse directly
found  < CURRENT (46)   →  walk forward migration steps, then parse
```

Een bestand dat een *nieuwere* Yerd heeft geschreven dan de versie die je draait, wordt geweigerd in plaats van verkeerd gelezen. Oudere bestanden worden ter plekke gemigreerd, één versie tegelijk, voordat de normale wire-deserialisatie en validatie draaien:

- **`v1 → v2`** is een kale versieverhoging: v2 heeft alleen de optionele sleutels `web_subpath` (`[[linked]]`) en `web_root` (`[[overrides]]`) **toegevoegd**, die een standaard krijgen als ze ontbreken, dus een v1-bestand hoeft niet structureel te worden herschreven.
- **`v2 → v3`** is de eerste *structurele* migratie: die herschrijft de oude vorm van `[services]` (een platte array van id's `enabled = ["redis", ...]`) naar tabellen `[services.<id>]` per service, waarbij elke eerder ingeschakelde id als instantie met `enabled = true` wordt meegenomen.
- **`v3 → v4`** is een kale versieverhoging: v4 heeft alleen de optionele sectie `[mail]` **toegevoegd**, die een standaard krijgt als hij ontbreekt, dus een v3-bestand hoeft niet structureel te worden herschreven. De verhoging bestaat zodat een *oudere* binary een bestand met `[mail]` netjes weigert als `UnsupportedVersion` in plaats van te struikelen over de onbekende tabel.
- **`v4 → v5`** is eveneens een kale versieverhoging: v5 heeft alleen de optionele tabel `[dumps]` **toegevoegd**, die een standaard krijgt als hij ontbreekt. Dezelfde reden - door de verhoging weigert een oudere binary een bestand met `[dumps]` netjes in plaats van over `deny_unknown_fields` te struikelen.
- **`v5 → v6`** is een kale versieverhoging: v6 heeft alleen de scalaire `update_channel` op het hoogste niveau **toegevoegd** (standaard `"stable"` als hij ontbreekt).
- **`v6 → v7`** is een kale versieverhoging: v7 heeft alleen de sleutels `fallback_http` / `fallback_https` in `[ports]` **toegevoegd** (standaard `8080` / `8443`).
- **`v7 → v8`** is een kale versieverhoging: v8 heeft alleen de optionele tabel `[tunnel]` **toegevoegd**, die standaard leeg is als hij ontbreekt. Dezelfde reden - door de verhoging weigert een oudere binary een bestand met `[tunnel]` netjes in plaats van over `deny_unknown_fields` te struikelen.
- **`v8 → v9`** is een kale versieverhoging: v9 heeft alleen de optionele tabel `[groups]` **toegevoegd**, die standaard leeg is als hij ontbreekt. Dezelfde reden - door de verhoging weigert een oudere binary een bestand met `[groups]` netjes in plaats van over `deny_unknown_fields` te struikelen.
- **`v9 → v10`** is een kale versieverhoging: v10 heeft het optionele register `[php.extensions]` en de sleutels `wp_auto_login` / `wp_auto_login_user` **toegevoegd** (binnen `[[linked]]` en `[[overrides]]`, voor inloggen als `WordPress`-beheerder met één klik), die allemaal een standaard krijgen als ze ontbreken. Dezelfde reden - door de verhoging weigert een oudere binary een bestand dat ze gebruikt netjes in plaats van over `deny_unknown_fields` te struikelen.
- **`v10 → v11`** is een kale versieverhoging: v11 heeft alleen de optionele tabel `[domains]` (domeinsets per site) **toegevoegd**, die standaard leeg is als hij ontbreekt. Dezelfde reden - door de verhoging weigert een oudere binary een bestand met `[domains]` netjes in plaats van over `deny_unknown_fields` te struikelen. Er veranderen geen bestaande sleutels, dus een v10-bestand hoeft niet structureel te worden herschreven.
- **`v11 → v12`** is een kale versieverhoging: v12 heeft alleen de scalaire `symlink_protection` op het hoogste niveau **toegevoegd** (standaard `true` als hij ontbreekt).
- **`v12 → v13`** is een kale versieverhoging: v13 heeft alleen de optionele sleutel `front_controller` per site **toegevoegd** (binnen `[[linked]]` en `[[overrides]]`), die standaard automatisch is als hij ontbreekt.
- **`v13 → v14`** is een kale versieverhoging: v14 heeft alleen de optionele array `[[proxies]]` en tabel `[proxy_rules]` **toegevoegd** (reverse proxy's en padregels per site), die allebei standaard leeg zijn als ze ontbreken. Dezelfde reden - door de verhoging weigert een oudere binary een bestand met proxy's netjes in plaats van over `deny_unknown_fields` te struikelen.
- **`v14 → v15`** is de herziening naar services met meerdere instanties: v15 heeft het optionele veld `site` per instantie en de wire-id's `"{type}:{site}"` **toegevoegd** (allebei additief), en liet de vlag `enabled` echt het automatisch starten bij het opstarten bepalen. De migratie markeert elke bestaande engine met één instantie als `enabled = true`, zodat eerder geïnstalleerde engines na de upgrade met Yerd blijven starten.
- **`v15 → v16`** is een kale versieverhoging: v16 heeft alleen de optionele tabel `[php.version_settings]` (overrides per versie van de globale PHP-instellingen) **toegevoegd**, die standaard leeg is als hij ontbreekt.
- **`v16 → v17`** is een kale versieverhoging: v17 heeft alleen de scalaire `mcp_enabled` op het hoogste niveau **toegevoegd** (standaard `false` als hij ontbreekt).
- **`v17 → v18`** is een kale versieverhoging: v18 heeft alleen de optionele tabel `[php.directives]` (vrije ini-directives per versie) **toegevoegd**, die standaard leeg is als hij ontbreekt.
- **`v18 → v19`** is een kale versieverhoging: v19 heeft alleen de scalairen `lan_enabled` en `lan_setup_port` op het hoogste niveau **toegevoegd** (LAN-zichtbaarheid en de poort voor externe set-up), die standaard `false` / `7073` zijn als ze ontbreken.
- **`v19 → v20`** is een kale versieverhoging: v20 heeft alleen de optionele tabel `[php.pool]` (FPM-poolinstellingen per versie) **toegevoegd**, die standaard leeg is als hij ontbreekt.
- **`v20 → v21`** is een kale versieverhoging: v21 heeft alleen de optionele tabel `[route_rules]` (routeringsregels per site op padprefix) **toegevoegd**, die standaard leeg is als hij ontbreekt.
- **`v21 → v22`** is een kale versieverhoging: v22 heeft alleen de optionele subtabel `[services.<id>.overrides]` (vrije configuratiedirectives van de engine) **toegevoegd**, die standaard leeg is als hij ontbreekt.
- **`v22 → v23`** is een kale versieverhoging: v23 heeft alleen de optionele tabel `[domains.proxy]` (delta's van routeerbare domeinen voor hostproxy's) **toegevoegd**, die standaard leeg is als hij ontbreekt.
- **`v23 → v24`** is een kale versieverhoging: v24 heeft alleen de optionele tabel `[tunnel.passwords]` (deelwachtwoorden per site) **toegevoegd**, die standaard leeg is als hij ontbreekt.
- **`v24 → v25`** is een kale versieverhoging: v25 heeft alleen de optionele tabel `[response_headers]` (eigen response-headers per site) **toegevoegd**, die standaard leeg is als hij ontbreekt.
- **`v25 → v26`** is een kale versieverhoging: v26 heeft alleen de optionele sleutel `"ffi.enable"` in `[php.settings]` en `[php.version_settings."<version>"]` **toegevoegd** (de schakelaar om FFI in webrequests toe te staan), die afwezig is tenzij hij is gezet.
- **`v26 → v27`** is een kale versieverhoging: v27 heeft alleen de optionele tabel `[node]` (globale Node-standaard) en `[node.sites]` (Node-voorkeuren per project) **toegevoegd**, die standaard leeg zijn als ze ontbreken.
- **`v27 → v28`** is een kale versieverhoging: v28 heeft alleen de optionele tabel `[network]` (uitgaande proxy) **toegevoegd**, die standaard systeemdetectie gebruikt als hij ontbreekt.
- **`v28 → v29`** is een kale versieverhoging: v29 heeft alleen de optionele tabel `[php.xdebug]` (instellingen van de meegeleverde Xdebug per versie) **toegevoegd**, die standaard leeg is als hij ontbreekt.
- **`v29 → v30`** is een kale versieverhoging: v30 heeft alleen de optionele tabel `[favourites]` (sites met een ster) **toegevoegd**, die standaard leeg is als hij ontbreekt.
- **`v30 → v31`** is een kale versieverhoging: v31 heeft alleen de optionele map `[parked.claims]` (namen zonder achtervoegsel die geparkeerde mappen vasthouden) **toegevoegd**, die standaard leeg is als hij ontbreekt.
- **`v31 → v32`** is een kale versieverhoging: v32 heeft alleen `[tunnel] default_provider` en de optionele tabel `[tunnel.ngrok]` **toegevoegd**, die allebei een standaard krijgen als ze ontbreken.
- **`v32 → v33`** is een kale versieverhoging: v33 heeft alleen de optionele tabel `[response_headers.proxy]` (response-headers van hostproxy's) **toegevoegd**, die standaard leeg is als hij ontbreekt.
- **`v33 → v34`** is een kleine *structurele* migratie: v34 heeft de optionele tabel `[added]` (toevoegtijden per site) **toegevoegd**, en de migratie kopieert de geparkeerde roots naar `[added] baseline_pending`, zodat de daemon de geparkeerde sites die al bestaan als ongedateerd vastlegt in plaats van als recent toegevoegd.
- **`v34 → v35`** is een kleine *structurele* migratie: v35 heeft de optionele tabel `[insights]` (opnemende sites en drempels) **toegevoegd** en maakte van `[dumps] enabled` de globale opnameschakelaar van de extensie, standaard aan. De migratie zet eenmalig `[dumps] enabled = true` (en maakt `[dumps]` aan als die ontbreekt), omdat een oudere expliciete `false` "nergens dumps" betekende, wat v35 uitdrukt door elke Insights-site uit te laten.
- **`v35 → v36`** is een kale versieverhoging: v36 heeft de optionele tabel `[site_processes]` (definities per site van processen op verzoek) en de optionele tabel `[site_process_defaults]` (globale standaarden daarvoor) **toegevoegd**. Beide krijgen een standaard als ze ontbreken.
- **`v36 → v37`** is een kale versieverhoging: v37 heeft de optionele tabel `[laravel_rust]` (poorten van Laravel Rust-sites) **toegevoegd**, die standaard leeg is als hij ontbreekt.
- **`v37 → v38`** is een kale versieverhoging: v38 heeft de optionele tabel `[laravel_go]` (poorten van Laravel Go-sites) **toegevoegd**, die standaard leeg is als hij ontbreekt.
- **`v38 → v39`** voegt `language = "en"` toe als de sleutel ontbreekt: v39 heeft de optionele scalaire `language` op het hoogste niveau **toegevoegd**, die een nieuwe installatie bij de eerste start van de daemon afleidt van de OS-locale, terwijl een geüpgradede installatie in het Engels blijft.
- **`v39 → v40`** is een kale versieverhoging: v40 heeft de optionele scalaire `db_snapshot_keep` op het hoogste niveau **toegevoegd** (het aantal naamloze databasesnapshots dat bewaard blijft), die 10 betekent als hij ontbreekt.
- **`v40 → v41`** is een kale versieverhoging: v41 heeft de optionele tabel `[web_tools]` **toegevoegd** (het domein waarop Adminer wordt geserveerd), die leeg is als hij ontbreekt.
- **`v41 → v42`** is een kale versieverhoging: v42 heeft de optionele tabel `[lan_ports]` (de eigen LAN-poort van elke site die op het LAN open is) **toegevoegd**, die standaard leeg is als hij ontbreekt.
- **`v42 → v43`** is een kale versieverhoging: v43 heeft `php` in een `[[linked]]`-item **optioneel** gemaakt, zodat een site zonder die sleutel `[php] default` volgt. Bestaande items houden hun `php` en blijven vastgezet.
- **`v43 → v44`** is een kale versieverhoging: v44 heeft de optionele sleutel `secondary_port` in een `[services.<id>]`-item **toegevoegd** (de native poort van ClickHouse), die de standaard van het type betekent als hij ontbreekt.
- **`v44 → v45`** is een kale versieverhoging: v45 heeft de optionele tabel `[external_apps]` **toegevoegd** (de voorkeurseditor en -terminal, en editors per site), die leeg is als hij ontbreekt.
- **`v45 → v46`** is een kale versieverhoging: v46 heeft git-worktrees **toegevoegd**: de optionele sleutels `worktree_location` en `scanned_repos` op het hoogste niveau, de tabel `[worktrees]` en de array `[[worktree_databases]]`, die allemaal een standaard krijgen als ze ontbreken.

De schemaversie op schijf staat bewust los van de versie van het IPC-protocol; die twee ontwikkelen zich onafhankelijk.

::: warning Downgrades worden geweigerd, niet verkeerd gelezen
Omdat latere versies vormen hebben gewijzigd die de parser streng controleert (sleutels *binnen* `[[linked]]` / `[[overrides]]` in v2, en de hele vorm van `[services]` in v3), zou een oudere daemon die een nieuwer bestand leest, falen. De versieroutering maakt daar in plaats daarvan een nette fout `UnsupportedVersion` van - er is geen automatische migratie terug, maar het faalt luid in plaats van de status te beschadigen. Zie [Config Schema History](/developer/config-schema-history#downgrading-in-practice) voor de exacte handmatige bewerkingen om een bestand versie voor versie terug te zetten.
:::

::: tip Voorwaarts compatibel door ontwerp
De parser verdraagt oudere vormen: een v1-bestand dat is geschreven voordat `web_subpath`/`web_root` bestonden, migreert naar v2 en parset prima (de nieuwe velden krijgen hun standaard). Nieuwe optionele velden worden additief toegevoegd, dus upgrades breken je bestaande configuratie niet.
:::

## Node-voorkeuren {#node-preferences}

De optionele sectie `[node]` bewaart de globale standaard. `[node.sites]` bewaart voorkeuren voor gekoppelde en geparkeerde projecten, op hun canonieke absolute projectroot. De daemon slaat exacte geïnstalleerde releases op bij gebruik van `yerd node use`.

```toml
[node]
default = "24.2.0"

[node.sites]
"/srv/example" = "22.9.0"
```

Een `.nvmrc` of `.node-version` in een project overschrijft de opgeslagen voorkeur. Ontbrekende voorkeuren gebruiken de globale standaard; een oude Node-installatie met één versie blijft de standaard tot er een is opgeslagen. Opgeslagen selectors moeten numeriek zijn en projectsleutels absoluut. Een waarde mag een gedeeltelijke selector zijn (`"22"` of `"22.9"`), die bij gebruik wordt opgelost naar de hoogste passende geïnstalleerde release.

Een release verwijderen (de Node-pagina van de desktop-app of `yerd node uninstall`) wist elke voorkeur die alleen naar die release verwijst, en weigert, zolang er andere overblijven, een release te verwijderen als `default` daarna nergens meer naar zou verwijzen. `yerd node unset --site <name>` verwijdert de voorkeur van één site. `yerd uninstall tool node` verwijdert elke release en wist zowel `default` als heel `[node.sites]`. Een update vervangt de oudere patches van die major: `default` en voorkeuren die alleen naar een verwijderde patch zouden verwijzen, gaan naar de nieuwe patch, andere selectors blijven behouden. De eerste start na een upgrade houdt per major alleen de nieuwste geïnstalleerde patch over, verwijdert elke oudere patch die ernaast staat, en laat `default` en voorkeuren die een verwijderde patch noemden naar de bewaarde patch wijzen. Een gewone `yerd install tool node` zet `default` alleen als er nog geen is. Zie [Node-resolutie](./cli/exec#node-resolution).

## Atomair opslaan {#atomic-saves}

Opslaan gebeurt atomair. De daemon serialiseert de configuratie, schrijft die naar een tijdelijk bestand in dezelfde map en doet daarna een `rename` over `yerd.toml`. Omdat het tijdelijke bestand op hetzelfde bestandssysteem staat als het doel, is de rename op Unix atomair - een lezer ziet nooit een half geschreven bestand, en een crash halverwege het opslaan laat de vorige configuratie intact. Bij een fout wordt het tijdelijke bestand automatisch opgeruimd, zodat er geen verweesde bestanden achterblijven.

Op Unix wordt het bestand aangemaakt met modus `0600` (alleen lezen/schrijven voor de eigenaar): de daemon is de enige bedoelde schrijver. Tussenliggende bovenliggende mappen worden waar nodig aangemaakt.

::: info Afweging rond duurzaamheid
Yerd doet na het opslaan geen `fsync` op het bestand of de bovenliggende map. Voor een configuratiebestand dat alleen voor ontwikkelaars is, wegen de portabiliteitskosten zwaarder dan de winst in duurzaamheid, dus verlies bij een plotselinge stroomstoring wordt bewust geaccepteerd.
:::

## Een volledig toegelicht voorbeeld {#a-complete-annotated-example}

Dit is een geldige `yerd.toml` met de kernvelden (zie de secties hierboven voor de nieuwere optionele tabellen - `update_channel`, `[tunnel]`, `[groups]`, `[php.extensions]`, `[php.pool]`, `[domains]`, `[[proxies]]`, `[proxy_rules]`, `[route_rules]`, `[response_headers]`, `[services.<id>.overrides]`, `wp_auto_login` - die hier kortheidshalve zijn weggelaten):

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

## Gerelateerde pagina's {#related-pages}

- [Sites](../guide/sites) - parkeren en koppelen uitgelegd
- [PHP-versies](../guide/php-versions) - geïnstalleerde versies en PHP per site beheren
- [HTTPS en certificaten](../guide/https) - wat `secure` aanzet
- [DNS en .test-domeinen](../guide/dns) - hoe `tld` en `dns_port` worden gebruikt
- [CLI-referentie](./cli/) - de opdrachten die dit bestand voor je bewerken
- [Crate yerd-config](/developer/crates/yerd-config) - de implementatie achter dit schema
