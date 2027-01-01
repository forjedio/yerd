# Konfigurationsreferenz {#configuration-reference}

Yerd speichert seinen gesamten dauerhaften Zustand in einer einzigen TOML-Datei: `yerd.toml`. Diese Seite beschreibt, wo die Datei liegt, jedes Feld des Schemas, die Standardwerte, wie Schema-Versionierung und Migration funktionieren und wie das Speichern sicher bleibt. Alles hier beruht auf der Crate [`yerd-config`](/developer/crates/yerd-config).

::: tip Von Hand bearbeitest du sie selten
Die Datei `yerd.toml` gehört dem Daemon (`yerdd`). Im Alltag änderst du sie über die [CLI](./cli/) oder die [Desktop-App](../guide/desktop-app), und der Daemon schreibt die Datei atomar neu. Von Hand bearbeiten geht auch (Yerd liest und prüft die Datei bei jedem Laden neu), aber die CLI ist der sicherere Weg.
:::

::: tip Suchst du `.yerd.toml`?
Diese Seite behandelt Yerds eigene, benutzerbezogene `yerd.toml`. Die `.yerd.toml`, die du in einem Projekt committest (Site-Name, PHP, Dienste und mehr für `yerd init`), ist in der [Referenz zur Projektdatei](./project-file) beschrieben.
:::

## Wo die Konfigurationsdatei liegt {#where-the-config-file-lives}

Die Datei heißt immer `yerd.toml` und liegt im benutzereigenen Konfigurationsverzeichnis deines Betriebssystems:

| OS    | Konfigurationsverzeichnis                 | Vollständiger Pfad                                     |
| ----- | ----------------------------------------- | ------------------------------------------------------ |
| macOS | `~/Library/Application Support/io.yerd.Yerd` | `~/Library/Application Support/io.yerd.Yerd/yerd.toml` |
| Linux | `$XDG_CONFIG_HOME/yerd` (Standard `~/.config/yerd`) | `~/.config/yerd/yerd.toml`                       |

Diese Pfade liefert der Verzeichnis-Resolver von [`yerd-platform`](/developer/crates/yerd-platform), der die Crate `directories` mit dem Qualifier `io` / `yerd` / `Yerd` nutzt. Das Verzeichnis wird bei Bedarf angelegt, wenn der Daemon zum ersten Mal speichert; vorher muss es nicht existieren.

Der Daemon ermittelt den Pfad einmal beim Start und nimmt `<config dir>/yerd.toml`, sofern auf der Befehlszeile von `yerdd serve` kein expliziter Pfad übergeben wurde. Fehlt die Datei, startet der Daemon mit den eingebauten Standardwerten und schreibt die Datei bei der ersten Änderung.

::: info Konfiguration, Daten und Laufzeit
`yerd.toml` ist die einzige Datei im *Konfigurations*verzeichnis. Zertifikate liegen im *Daten*verzeichnis, Protokolle im *Cache*-Verzeichnis und der IPC-Socket im *Laufzeit*verzeichnis. Die vollständige Aufteilung findest du unter [Architecture](/developer/architecture) und [Der Daemon](../guide/daemon).
:::

## Schema der obersten Ebene {#top-level-schema}

Jedes Feld unten entspricht genau einem Feld in `schema.rs`. Auf der Festplatte beginnt die Datei immer mit der Zeile `version`, gefolgt von den skalaren Schlüsseln und dann den Untertabellen.

| Schlüssel   | TOML-Typ             | Bedeutung                                                         | Standard       |
| ----------- | -------------------- | ----------------------------------------------------------------- | -------------- |
| `version`   | Integer              | Schema-Version auf der Festplatte. **Pflicht**; dieses Release schreibt `46`. | `n/a (required)` |
| `tld`       | String               | TLD, die Yerds Resolver bedient.                                  | `"test"`       |
| `dns_port`  | Integer (u16)        | Loopback-Port für den eingebetteten `.test`-DNS-Responder.        | `1053`         |
| `update_channel` | String          | Kanal für die Selbstaktualisierung: `"stable"` oder `"edge"`.     | `"stable"`     |
| `symlink_protection` | Boolean     | Keine Assets/Skripte ausliefern, die über einen Symlink außerhalb des Document-Roots einer Site erreicht werden. | `true` |
| `mcp_enabled` | Boolean            | Yerds Werkzeuge über MCP (`yerd mcp`) für lokale KI-Agenten bereitstellen. | `false`        |
| `lan_enabled` | Boolean            | `.test`-Sites für andere Geräte im LAN freigeben ([`yerd lan`](cli/lan)). | `false`   |
| `lan_setup_port` | Integer (u16)   | Port für den Bootstrap-Endpunkt entfernter LAN-Geräte.             | `7073`         |
| `language`  | String               | Sprache der Oberfläche von CLI und Desktop-App: `"en"`, `"fr"`, `"es"`, `"nl"`, `"de"` oder `"zh"` ([`yerd language`](cli/language)). | aus der Locale des OS übernommen (`"en"` beim Update) |
| `db_snapshot_keep` | Ganzzahl (u32) | Wie viele unbenannte Datenbank-Snapshots pro Datenbank behalten werden ([`yerd db snapshot keep`](cli/db)). Muss 1 oder größer sein. | `10` |
| `worktree_location` | String       | Wo Yerd Git-Worktrees anlegt: `"inside"` im Projekt oder als `"sibling"` daneben. | `"inside"` |
| `scanned_repos` | Array von Strings | Haupt-Checkouts, deren Worktrees Yerd bereits gescannt hat. Vom Daemon verwaltet. | leer |
| `ports`     | Tabelle              | HTTP-/HTTPS-Ports zum Lauschen.                                   | `80` / `443`   |
| `php`       | Tabelle              | PHP-Standards, globale ini-Einstellungen, Überschreibungen pro Version und Pool-Einstellungen. | siehe unten |
| `parked`    | Tabelle              | Pfade geparkter Verzeichnisse.                                    | leer           |
| `linked`    | Array von Tabellen   | Explizit verknüpfte Sites.                                        | leer           |
| `overrides` | Array von Tabellen   | Überschreibungen pro Site für **geparkte** Sites.                 | leer           |
| `services`  | Tabelle              | Tabellen `[services.<id>]` pro Dienst; nur Dienste, deren `enabled` an ist, starten beim Booten. | leer           |
| `mail`      | Tabelle              | Eingebauter SMTP-Server zur E-Mail-Erfassung.                     | an / `2525`    |
| `dumps`     | Tabelle              | Telemetrie-Einstellungen der Erweiterung: globaler Erfassungsschalter, Port und erfasste Signale. | an / `2304`    |
| `tunnel`    | Tabelle              | Sites teilen: benannte Cloudflare-Tunnel, Freigabepasswörter, Tunnel-Anbieter. | leer           |
| `groups`    | Tabelle              | Eigene Site-Gruppen und Gruppenzugehörigkeit pro Site.            | leer           |
| `domains`   | Tabelle              | Domain-Sets pro Site und pro Proxy (primär, Aliase, Subdomains, Wildcards). | leer |
| `proxies`   | Array von Tabellen   | Host-Reverse-Proxys (`reverb.test` → eine Upstream-URL).          | leer           |
| `proxy_rules` | Tabelle            | Reverse-Proxy-Regeln pro Site nach Pfadpräfix.                    | leer           |
| `route_rules` | Tabelle            | Routing-Regeln pro Site nach Pfadpräfix (Präfix → eine Datei in der Site). | leer       |
| `response_headers` | Tabelle       | Eigene Antwort-Header (Name + Wert) pro Site und pro Proxy, die jeder Antwort hinzugefügt werden. | leer       |
| `network`   | Tabelle              | Ausgehender HTTP-Proxy für Yerds Downloads und die Werkzeuge, die Yerd ausführt. | Systemerkennung |
| `favourites` | Tabelle             | In der Desktop-App mit Stern markierte Sites.                     | leer           |
| `added`     | Tabelle              | Wann jede Site hinzugefügt wurde, für die Liste „Zuletzt hinzugefügt“ der Desktop-App. | leer       |
| `insights`  | Tabelle              | Sites mit aktiver Insights-Aufzeichnung und die Schwellenwerte der Problemerkennung. | leer / siehe unten |
| `laravel_rust` | Tabelle           | Loopback-Ports von Laravel-Rust-Sites.                            | leer           |
| `laravel_go` | Tabelle             | Loopback-Ports von Laravel-Go-Sites.                              | leer           |
| `web_tools` | Tabelle              | Domains der Web-Tools, die Yerd selbst ausliefert (Adminer).      | leer           |
| `lan_ports` | Tabelle              | Der eigene LAN-Port jeder mit [`yerd lan open`](cli/lan) geöffneten Site. | leer |
| `external_apps` | Tabelle              | Bevorzugter Editor und bevorzugtes Terminal für die Desktop-App und `yerd edit` / `yerd term`. | leer |

::: warning Unbekannte Schlüssel werden abgelehnt
Der Parser nutzt auf jeder Ebene `deny_unknown_fields`. Ein vertippter oder überzähliger Schlüssel (auf oberster Ebene oder in `[ports]`, `[php]`, `[parked]`, einem Eintrag `[parked.claims."<docroot>"]`, `[mail]`, `[dumps]`, `[dumps.features]`, `[domains]`, einem Eintrag `[domains.linked.<name>]` / `[domains.parked."<docroot>"]` / `[domains.proxy.<name>]`, `[proxy_rules]`, `[route_rules]`, `[response_headers]`, `[network]`, `[favourites]`, `[added]`, `[insights]`, `[insights.thresholds]`, `[laravel_rust]`, `[laravel_go]`, `[web_tools]`, `[web_tools.adminer]`, `[lan_ports]`, `[external_apps]`, `[external_apps.editor]`, `[external_apps.terminal]`, `[external_apps.site_editors.<name>]`, einem Eintrag `[[proxies]]`, einer Tabelle `[services.<id>]`, einem Eintrag `[[linked]]`, einem Eintrag `[[overrides]]` oder einem Eintrag `[[php.extensions.<version>]]`) ist ein harter Parse-Fehler: Der Daemon lädt die Datei dann gar nicht, statt den Schlüssel stillschweigend zu ignorieren.

Die Ausnahme sind die freien Maps, denn dort *sind* die Schlüssel die Daten. `[services.<id>.overrides]` nimmt (wie `[php.directives."<version>"]`) beliebige Direktivennamen an, daher gilt `deny_unknown_fields` *innerhalb* davon nicht: Die Schlüssel werden stattdessen nur auf ihre Form geprüft, und ein ungültiger wird verworfen, statt das Laden scheitern zu lassen. Für die umschließende Tabelle `[services.<id>]` gilt es weiterhin.
:::

### `version` {#version}

Die Schema-Version. Dieser Schlüssel ist **Pflicht**: Ein fehlendes `version` ist ein harter Fehler (`MissingVersion`), und ein nicht ganzzahliger oder negativer Wert wird abgelehnt (`NonIntegerVersion`). Die aktuelle Schema-Version ist `46`, und Yerd schreibt immer `version = 46`. Ältere Dateien von `version = 1` bis `version = 45` werden beim Laden automatisch vorwärts migriert. Siehe [Schema-Versionierung](#schema-versioning-and-migration) weiter unten.

### `tld` {#tld}

Die Top-Level-Domain, für die Yerds Resolver antwortet, ohne führenden Punkt. Standard ist `test`, damit bekommst du `myapp.test`. Der Wert wird von `yerd-core` geprüft: Leerzeichen werden abgelehnt, und ein abschließender Punkt wird stillschweigend entfernt (`"test."` wird zu `"test"`). Siehe [DNS und .test-Domains](../guide/dns).

Um sie zu ändern, nutze `sudo yerd tld set <name>` (oder die Einstellungen der Desktop-App), statt die Datei zu bearbeiten: Der Befehl zieht auch den Resolver des Betriebssystems um und schreibt die von Yerd gespeicherten Namen neu. Eine neue TLD muss ein einzelnes Label sein und darf weder eine öffentliche TLD noch `local`, `localhost`, `onion`, `invalid`, eine Zahl (`123`, `0x1f`) oder ein `xn--`-Label sein. Siehe [Die TLD ändern](../guide/dns#changing-the-tld).

### `dns_port` {#dns-port}

Der Loopback-UDP/TCP-Port, an den sich der eingebettete `.test`-DNS-Responder bindet. Standard ist `1053`. Ein fester (nicht ephemerer) Port hält die von `yerd elevate resolver` installierte Resolver-Konfiguration über Neustarts des Daemons hinweg gültig. Der Wert `0` bedeutet „ephemer“ und ist nur für Entwicklung und Tests gedacht; er bleibt über Neustarts nicht stabil.

::: tip Port schon belegt?
Hält ein anderer Prozess `dns_port`, kann sich der Daemon nicht binden und fordert dich auf, `dns_port` in `yerd.toml` zu ändern oder den Port freizugeben.
:::

### `symlink_protection` {#symlink-protection}

Standardmäßig (`true`) weigert sich der Proxy, ein statisches Asset auszuliefern (oder ein Skript aufzulösen), das über einen Symlink erreicht wird, dessen Ziel **außerhalb** des Document-Roots der angefragten Site liegt, und antwortet ausdrücklich mit `403`. Das ist eine Schutzmaßnahme: Sonst könnte ein Symlink in einer Site den Server auf beliebige Dateien anderswo auf dem Rechner zeigen lassen.

Setze den Wert auf `false`, um solche Symlinks zu erlauben. Der typische Fall ist ein gemeinsames WordPress-Parent/Child-Theme, das in einem eigenen Verzeichnis neben deinen Sites liegt und per Symlink in `wp-content/themes/` eingebunden ist: Mit Schutz liefern seine Assets 403, ohne Schutz werden sie ausgeliefert. Die Einstellung gilt global (für alle Sites) und lässt sich in der Desktop-App unter **Einstellungen › Sicherheit** umschalten; die Änderung wirkt sofort, ohne Neustart des Daemons.

::: warning Ausgeschaltet vertraut er jedem Symlink im Baum
Solange der Schutz aus ist, wird ein Symlink überallhin verfolgt, wohin er zeigt, nicht nur innerhalb des geparkten Ordners. Zusammen mit einem öffentlichen Tunnel (`yerd-tunnel`) kann das Dateien außerhalb des Site-Roots freigeben. Lass ihn an, außer du brauchst gezielt einen verzeichnisübergreifenden Symlink wie beim gemeinsamen Theme oben.
:::

### `mcp_enabled` {#mcp-enabled}

Ob `yerd mcp` Yerds Werkzeuge über das Model Context Protocol für lokale KI-Agenten bereitstellt. Standard ist `false`: Yerd für Agenten zu öffnen ist eine bewusste Entscheidung, die du in der Desktop-App unter **Einstellungen › Integrationen und Sicherheit › KI-Agenten (MCP)** umschaltest.

Der Daemon betreibt keinen eigenen MCP-Server: Er speichert dieses Flag und meldet es in seinem Status. Jede Agent-Sitzung startet einen kurzlebigen `yerd mcp`-Prozess, der es liest. Das **Einschalten** erreicht also auch bereits laufende Agent-Sitzungen (bei ihrem nächsten Werkzeugaufruf), das **Ausschalten** gilt für danach gestartete Sitzungen. Siehe die [Anleitung zu KI-Agenten](../guide/ai-agents).

::: warning Keine Sicherheitsgrenze
Das Flag steuert, ob Werkzeuge *gefunden* werden, nicht den Zugriff. Jeder Prozess, der unter deinem Benutzer läuft, kann ohnehin über den Socket mit Yerds Daemon sprechen (so funktioniert die `yerd`-CLI), daher schottet das Ausschalten Yerd nicht von lokaler Software ab.
:::

### `language` {#language}

Die Sprache der Oberfläche, die die `yerd`-CLI, die Desktop-App (Fenster, Tray und Menüs) und die eigenen Meldungen des Daemons nutzen: `"en"` (Englisch), `"fr"` (Französisch), `"es"` (Spanisch), `"nl"` (Niederländisch), `"de"` (Deutsch) oder `"zh"` (vereinfachtes Chinesisch). Du änderst sie mit [`yerd language`](cli/language) oder in der Desktop-App unter **Einstellungen › Darstellung › Sprache**; beides wirkt sofort, und der andere Client zieht nach.

Beim ersten Start speichert der Daemon die Systemsprache, sofern Yerd sie unterstützt. Ein bereits gespeicherter Wert für `language` hat Vorrang.

Bei Chinesisch hat die Schrift Vorrang vor der Region. `Hans` steht für vereinfachtes Chinesisch (`zh-Hans-TW`), `Hant` für traditionelles Chinesisch (`zh-Hant-CN`). Ohne Schriftangabe wählt Yerd nur bei `zh`, `zh-CN`, `zh-SG` und `zh-MY` vereinfachtes Chinesisch. Bei traditionellem Chinesisch (einschließlich `zh-TW`, `zh-HK` und `zh-MO`) und anderen nicht unterstützten Locales verwendet Yerd Englisch und lässt `language` ungesetzt.

Bestehende Nutzer, die von einem Release ohne Sprachen aktualisieren, bleiben auf Englisch: Eine aktualisierte Installation wird als `"en"` gelesen. Der Wert wird bei der nächsten Konfigurationsänderung in `yerd.toml` gespeichert (oder beim Start, falls die alte Installation nie eine geschrieben hat), und du kannst ihn mit `yerd language` oder in den Einstellungen ändern. Bis er gesetzt ist, greifen CLI und Desktop-App selbst auf die Locale des OS zurück.

Übersetzter Text dient nur der Anzeige. Maschinenlesbare Ausgaben (`--json`, Fehler-`code`s, MCP-Werkzeugnamen) und Protokollzeilen bleiben Englisch, ebenso Meldungen anderer Werkzeuge, die Yerd ausführt.

### `db_snapshot_keep` {#db-snapshot-keep}

Wie viele unbenannte [Datenbank-Snapshots](cli/db) pro Datenbank behalten werden. Nach jedem erfolgreichen `yerd db snapshot create` werden die ältesten unbenannten Snapshots dieser Datenbank über dieser Anzahl gelöscht; Snapshots mit Namen werden nie entfernt. Ein Wert gilt für alle Datenbanken. Du setzt ihn mit `yerd db snapshot keep <count>` oder in der Desktop-App auf der Karte **Datenbanken**. Der Schlüssel fehlt, bis er gesetzt wird, und steht dann für `10`; `0` wird abgelehnt.

### `worktree_location` {#worktree-location}

Wo Yerd einen Git-Worktree anlegt, wenn kein Pfad angegeben ist. `"inside"` legt ihn in den Projektordner, unter `<project>/<project>-<branch>`; `"sibling"` legt ihn neben das Projekt, unter `<project>-<branch>`. Vorhandene Worktrees bleiben, wo sie sind. Der Schlüssel fehlt, solange er den Standard `"inside"` hat.

### `scanned_repos` {#scanned-repos}

Die Haupt-Checkouts, deren Worktrees Yerd mindestens einmal erfolgreich gelesen hat. Worktrees, die beim ersten Scan eines Repositorys schon existieren, werden ausgeliefert, aber nicht eingerichtet; solche, die später auftauchen, werden vollständig eingerichtet. Vom Daemon verwaltet; du solltest den Schlüssel nicht bearbeiten müssen.

### `[ports]` {#ports}

Die HTTP- und HTTPS-Ports, auf denen der Proxy lauscht, sowie die Ports ohne Root-Rechte, auf die der Daemon ausweicht, wenn er die privilegierten nicht binden kann.

| Schlüssel        | TOML-Typ      | Bedeutung                                                                         | Standard |
| ---------------- | ------------- | --------------------------------------------------------------------------------- | ------- |
| `http`           | Integer (u16) | HTTP-Port zum Lauschen.                                                           | `80`    |
| `https`          | Integer (u16) | HTTPS-Port zum Lauschen.                                                          | `443`   |
| `fallback_http`  | Integer (u16) | HTTP-Port ohne Root-Rechte, auf den der Daemon ausweicht, wenn sich `http` ohne Rechteerhöhung nicht binden lässt. | `8080`  |
| `fallback_https` | Integer (u16) | HTTPS-Port ohne Root-Rechte, auf den der Daemon ausweicht, wenn sich `https` ohne Rechteerhöhung nicht binden lässt. | `8443`  |

Standard ist das IANA-Paar bekannter Ports `80 / 443`. Diese privilegierten Ports zu binden kann unter macOS und Linux eine Rechteerhöhung erfordern, siehe [Rechteerhöhung und Berechtigungen](../guide/elevation). Willst du die Rechteerhöhung vermeiden, wechsle zum unprivilegierten Ausweichpaar `8080 / 8443`:

```toml
[ports]
http = 8080
https = 8443
```

`fallback_http` und `fallback_https` bindet der Daemon statt `http`/`https`, wenn er im eingeschränkten Modus startet (er bekommt die privilegierten Ports ohne Rechteerhöhung nicht), damit der Proxy trotzdem hochkommt, statt nicht zu starten. Du kannst sie in der Desktop-App auf der Karte **Anwendungsports** in den Einstellungen bearbeiten oder von Hand.

Prüfregeln (durchgesetzt von `Config::validate`): Weder `http` noch `https` darf `0` sein, und beide müssen sich unterscheiden (`HttpPortZero`, `HttpsPortZero`, `HttpHttpsPortsEqual`). Beide Ausweichports müssen `>= 1024` sein: Der Ausweichmodus soll gerade ohne Rechteerhöhung auskommen, daher wird ein privilegierter Ausweichport abgelehnt (`FallbackPortPrivileged`). Außerdem müssen sich `fallback_http` und `fallback_https` voneinander unterscheiden (`FallbackPortsEqual`).

### `[php]` {#php}

PHP-Standards, die für alle Sites gelten.

| Schlüssel          | TOML-Typ  | Bedeutung                                                    | Standard |
| ------------------ | --------- | ------------------------------------------------------------ | ------- |
| `default`          | String    | Standard-PHP-Version für neue Sites (z. B. `"8.3"`).         | `"8.3"` |
| `settings`         | Tabelle   | Globale PHP-ini-Direktiven für den FPM-Pool jeder installierten Version. | leer    |
| `version_settings` | Tabelle   | Sparsame Überschreibungen von `settings` pro Version, nach PHP-Version geschlüsselt. | leer    |
| `directives`       | Tabelle   | Freie ini-Direktiven pro Version, nach PHP-Version geschlüsselt. | leer    |
| `pool`             | Tabelle   | FPM-Pool-Einstellungen pro Version, nach PHP-Version geschlüsselt. | leer    |
| `xdebug`           | Tabelle   | Einstellungen des mitgelieferten Xdebug pro Version, nach PHP-Version geschlüsselt. | leer    |
| `extensions`       | Tabelle   | Zu ladende eigene `.so`-Erweiterungen, nach PHP-Version geschlüsselt. | leer    |

`default` ist ein Versionsstring `MAJOR.MINOR`, den `PhpVersion` aus `yerd-core` prüft; eine Minor-Version außerhalb des Bereichs oder ein nicht numerischer Wert wird abgelehnt. Siehe [PHP-Versionen](../guide/php-versions).

`[php.settings]` ist eine String-zu-String-Map von PHP-ini-Direktiven, die in den FPM-Pool **jeder** installierten Version geschrieben werden. Eine leere Map bedeutet „PHP-Standards verwenden“, und die Tabelle fehlt dann ganz in der Datei. Nur eine Allowlist von Direktiven wird akzeptiert, und jeder Wert wird als Sicherheitsgrenze geprüft (keine Steuerzeichen, keines der FPM/ini-Metazeichen `[ ] = ; #`, Länge ≤ 256 Byte). Unterstützt werden diese Direktiven:

| Direktive             | Form des Werts                                                |
| --------------------- | ------------------------------------------------------------- |
| `memory_limit`        | Byte-Größe (`512M`); akzeptiert auch `-1` für unbegrenzt      |
| `max_execution_time`  | nicht negativer Integer                                       |
| `max_input_time`      | nicht negativer Integer                                       |
| `max_file_uploads`    | nicht negativer Integer                                       |
| `upload_max_filesize` | Byte-Größe (`64M`)                                            |
| `post_max_size`       | Byte-Größe (`64M`)                                            |
| `display_errors`      | Boolean-Flag (`On` / `Off`, als `php_flag` geschrieben)       |
| `error_reporting`     | Integer oder Konstantenausdruck (z. B. `E_ALL & ~E_DEPRECATED`) |
| `ffi.enable`          | an/aus; standardmäßig nicht gesetzt (PHPs `preload`). „An“ schreibt `php_admin_value[ffi.enable] = true` nur in FPM-Pools, nie in Legacy-Pools (< 8.2) |

```toml
[php.settings]
memory_limit = "512M"
max_execution_time = "300"
upload_max_filesize = "64M"
```

`ffi.enable` enthält einen Punkt, daher muss der TOML-Schlüssel in Anführungszeichen stehen: `"ffi.enable" = "On"`. Yerd schreibt ihn selbst so.

::: warning Eine nicht unterstützte Direktive lässt das Laden scheitern
Ein unbekannter Direktivenname oder ein fehlerhafter Wert macht die ganze Konfiguration ungültig (`InvalidPhpSetting`). Halte dich an die Tabelle oben.
:::

`[php.version_settings."<version>"]` (Schema v16) enthält **Überschreibungen pro
Version** derselben erlaubten Einstellungen, geschlüsselt nach PHP-Versionsstring.
Der wirksame Wert einer Version ist ihre Überschreibung, falls vorhanden, sonst der
globale Wert aus `[php.settings]`, sonst PHPs eingebauter Standard. Ohne
Überschreibungen fehlt die Tabelle ganz.

`[php.directives."<version>"]` (Schema v18) enthält **freie ini-Direktiven**
pro Version, typischerweise Einstellungen von Erweiterungen, die die Allowlist nicht
abdeckt (`xdebug.mode`, `opcache.*`, …). Namen müssen mit einem Buchstaben oder `_`
beginnen und dürfen nur Buchstaben, Ziffern, `.`, `_` und `-` enthalten; für Werte
gelten dieselben Injektionsregeln wie für `[php.settings]` (keine Steuerzeichen und
kein `[ ] = ; #`, ≤ 256 Byte). Direktiven, die Yerd über typisierte Pfade verwaltet,
sind reserviert: die acht erlaubten Einstellungen, `extension` / `zend_extension`
sowie `openssl.cafile` / `curl.cainfo`.

`[php.pool."<version>"]` (Schema v20) enthält **FPM-Pool-Einstellungen** für den
Worker-Pool dieser Version. Der einzige Schlüssel ist `max_children`, die Obergrenze
gleichzeitiger PHP-Worker, erlaubt zwischen `1` und `1024`, ohne Angabe `16`. Das
sind Einstellungen des Pool-Blocks, keine ini-Direktiven, daher gelten sie nur für
den FPM-Pool und landen nie in der CLI-`php.ini` der Version. Der Pool läuft im Modus
`ondemand`, eine höhere Obergrenze kostet im Leerlauf also nichts. Da `pm.*`-Namen
in `[php.directives]` reserviert sind, lässt sich eine Pool-Einstellung nur hier
setzen.

```toml
[php.version_settings."8.3"]
memory_limit = "1G"

[php.directives."8.3"]
"xdebug.mode" = "debug"

[php.pool."8.3"]
max_children = "32"
```

::: tip Diese drei Tabellen werden nachsichtig geladen
Anders als bei `[php.settings]` lässt ein von Hand eingetragener ungültiger oder
reservierter Eintrag in `version_settings` / `directives` / `pool` das Laden nie
scheitern: Er wird stillschweigend verworfen, gültige Nachbarn bleiben erhalten, und
eine fehlerhafte Änderung kann den Daemon nicht aufhalten. Werte über CLI/GUI zu
setzen prüft weiterhin streng. Ein fehlerhafter *Versionsschlüssel* (z. B.
`"eight"`) bleibt ein harter Fehler.
:::

Du verwaltest sie mit [`yerd set php --only <version>`, `yerd php ini` und `yerd php pool`](cli/php#custom-ini-directives) oder auf der Karte **Konfiguration pro Version** der Desktop-App.

`[php.xdebug."<version>"]` (Schema v29) enthält die Einstellungen des Schalters für
das [mitgelieferte Xdebug](../guide/xdebug) einer installierten Version.

| Schlüssel | TOML-Typ        | Bedeutung                                                               |
| --------- | --------------- | ----------------------------------------------------------------------- |
| `enabled` | Bool            | Ob der FPM-Pool dieser Version Xdebug lädt.                             |
| `modes`   | Array von Strings | Die Liste für `xdebug.mode`: beliebige von `debug`, `develop`, `coverage`, `profile`, `trace`, `gcstats`. Darf nicht leer sein; `off` ist kein Modus. |
| `start`   | String          | `always` (`xdebug.start_with_request = yes`) oder `trigger` (`= trigger`). |

```toml
[php.xdebug."8.4"]
enabled = true
modes = ["debug"]
start = "always"
```

Ein Eintrag wird nur geschrieben, wenn er vom Standard (aus, `["debug"]`,
`always`) abweicht. Schaltest du Xdebug mit den Standardmodi aus, verschwindet die
Tabelle der Version, und eine unberührte Konfiguration hat gar kein `[php.xdebug]`.
Modi werden sortiert und ohne Duplikate gespeichert. Wie die drei Tabellen oben wird
die Tabelle nachsichtig geladen: Ein Eintrag mit unbekannter oder leerer Modusliste,
unbekanntem oder fehlendem `start`, fehlendem `modes` oder einem
[Legacy](../guide/php-versions#legacy-php-versions)-Versionsschlüssel wird
stillschweigend verworfen (ein fehlendes `enabled` gilt als `false`). Ein
fehlerhafter Versionsschlüssel oder ein anderer Schlüssel als diese drei in einem
Eintrag bleibt ein harter Fehler. Wenn du eine Version deinstallierst, wird ihr
Eintrag entfernt.

Solange Xdebug für eine Version an ist, übergibt Yerd `xdebug.mode`,
`xdebug.start_with_request` und `opcache.jit` auf der FPM-Befehlszeile. Ein freier
Eintrag in `[php.directives]` mit einem dieser drei Namen wird daher **nicht** in den
Pool dieser Version geschrieben (er kehrt zurück, sobald Xdebug aus ist). Andere
`xdebug.*`-Direktiven wie `xdebug.client_port` oder `xdebug.idekey` gelten weiterhin
und überschreiben die verwalteten Werte. Du verwaltest diese Tabelle mit
[`yerd xdebug`](cli/xdebug) oder im Xdebug-Bereich der Karte
**Konfiguration pro Version** der Desktop-App.

`[php.extensions]` ordnet einem **PHP-Versionsstring** ein Array eigener Erweiterungen zu, die sowohl in den FPM-Pool als auch in die CLI dieser Version geladen werden. Sie wird pro Version als Array von Tabellen geschrieben und fehlt ganz, wenn sie leer ist. Da eine native `.so` per ABI an eine PHP-Minor-Version gebunden ist, gilt ein Eintrag nur für die Version, unter der er steht.

| Feld   | TOML-Typ  | Bedeutung                                                               |
| ------ | --------- | ----------------------------------------------------------------------- |
| `name` | String    | Name zum Entfernen und Anzeigen (beim Hinzufügen standardmäßig der Basisname der `.so`). |
| `path` | String    | Absoluter Pfad zur `.so`. Wird als Sicherheitsgrenze geprüft: muss absolut sein, auf `.so` enden und darf keine Steuerzeichen, kein NUL, kein `"` und kein `$` enthalten (Leerzeichen sind erlaubt, da der geschriebene ini-Wert in doppelten Anführungszeichen steht; `$` wird abgelehnt, weil PHP darin `${VAR}` interpolieren würde). |
| `zend` | Bool      | Als `zend_extension` statt als normale `extension` laden.               |

```toml
[[php.extensions."8.5"]]
name = "scrypt"
path = "/opt/homebrew/lib/php/pecl/20250925/scrypt.so"
zend = false
```

Verwalte sie mit [`yerd php ext`](cli/php#custom-extensions) oder im Erweiterungsbereich der Karte **Konfiguration pro Version** der Desktop-App, statt sie von Hand zu bearbeiten: CLI und Daemon **testen das Laden** jeder `.so` vor dem Speichern. Namen müssen innerhalb einer Version eindeutig sein; ein Duplikat oder ein ungültiger Pfad macht die ganze Konfiguration ungültig.

### `[parked]` {#parked}

Verzeichnisse, die du „geparkt“ hast: Jedes direkte Unterverzeichnis wird zu einer Site unter `<dirname>.<tld>`. Siehe [Sites](../guide/sites).

| Schlüssel | TOML-Typ       | Bedeutung                            | Standard |
| ------- | ---------------- | ------------------------------------ | ------- |
| `paths` | Array von Strings | Pfade geparkter Verzeichnisse.      | `[]`    |
| `claims` | Tabelle (`docroot → claim`) | Namen ohne Suffix, die geparkte Ordner belegen. Vom Daemon gepflegt. | leer |

Pfade werden **unverändert** als UTF-8-Strings gespeichert und von der Konfigurationsschicht **nicht kanonisiert**: `"/srv/foo"` und `"/srv/foo/"` sind verschiedene Einträge. Sie bleiben sortiert und ohne Duplikate. Ein leerer Pfad wird abgelehnt (`ParkedPathEmpty`).

```toml
[parked]
paths = ["/Users/you/Sites", "/Users/you/work"]
```

`claims` schreibt der Daemon, nicht du. Ein Ordner, der nach einer Domain benannt ist (`laravel.com`), wird unter seinem gekürzten Namen (`laravel`) ausgeliefert, und jeder solche Ordner bekommt einen Eintrag `[parked.claims."<docroot>"]`, geschlüsselt nach seinem byte-genauen Document-Root, mit dem belegten `name` und `url_synced` (nur `false`, solange eine beim Upgrade umbenannte Site noch auf ihre einmalige URL-Aktualisierung für `WordPress`/`CodeIgniter` wartet). Ein Claim hält den Namen bei diesem Ordner, wenn später ein anderer Ordner ihn haben will; der Daemon fügt Einträge nach jedem Scan hinzu und räumt sie auf. Ein Eintrag mit ungültigem `name` wird beim Laden verworfen. Siehe [Sites](../guide/sites#parking-a-directory).

```toml
[parked.claims."/Users/you/Sites/laravel.com"]
name = "laravel"
url_synced = true
```

### `[[linked]]` {#linked}

Explizit registrierte Sites, jede als eigener Eintrag eines Arrays von Tabellen. Die Reihenfolge bleibt beim Lesen und Schreiben erhalten.

| Schlüssel       | TOML-Typ  | Bedeutung                                          |
| --------------- | --------- | -------------------------------------------------- |
| `name`          | String    | Site-Name (die Subdomain unter deiner TLD).        |
| `document_root` | String    | Pfad zum Projektverzeichnis der Site.              |
| `web_subpath`   | String    | Ausgelieferter Web-Root, relativ zu `document_root`. Optional. |
| `php`           | String    | Festgelegte PHP-Version für diese Site (z. B. `"8.3"`). Optional: ohne Angabe folgt die Site `[php] default`. |
| `secure`        | Boolean   | Ob HTTPS für diese Site aktiviert ist.             |
| `kind`          | String    | `"linked"` oder `"parked"`.                        |

`name`, `document_root`, `secure` und `kind` sind pro Eintrag Pflicht. `php` wird nur für eine festgelegte Site geschrieben (`yerd use <site> <version>`); `yerd link` lässt es weg, und `yerd use <site> --default` entfernt es. `name`, `php` und `kind` prüft `yerd-core`; ein ungültiger Site-Name wie `"FOO.BAR"` wird zum Beispiel abgelehnt. Namen verknüpfter Sites müssen eindeutig sein, ein Duplikat ergibt `DuplicateLinkedSite`.

`web_subpath` ist das tatsächlich ausgelieferte Verzeichnis, relativ zu `document_root` (z. B. `"public"` bei Laravel; leer oder fehlend heißt „den Document-Root selbst ausliefern“). Er ist **optional und fehlt in der Datei, wenn er leer ist**, eine Site, die aus ihrem Projekt-Root ausgeliefert wird, hat also keine Zeile `web_subpath`. Er muss ein einfacher relativer Pfad sein: Ein absoluter Pfad oder einer mit `..` wird abgelehnt (`WebRootEscapes`), damit ein von Hand bearbeiteter Wert nie aus dem Projekt ausbrechen kann. Normalerweise setzt Yerd ihn per Framework-Erkennung für dich; siehe [Web-Root](../guide/sites#web-root-the-served-directory).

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

Überschreibungen pro Site für **geparkte** Sites, jede als eigener Eintrag eines Arrays von Tabellen. Eine geparkte Site ergibt sich sonst allein aus einem Verzeichnis-Listing und hat daher keinen Ort, um eine eigene PHP-Version oder ein HTTPS-Flag zu speichern. Statt sie zu einer verknüpften Site zu machen (was ihre Art ändern würde), legt der Daemon die Überschreibung hier ab und wendet sie beim Verzeichnis-Scan erneut an; die Site bleibt geparkt.

| Schlüssel  | TOML-Typ  | Bedeutung                                                     |
| ---------- | --------- | ------------------------------------------------------------- |
| `path`     | String    | Document-Root-Pfad der geparkten Site. **Pflicht.**          |
| `php`      | String    | Festgelegte PHP-Version. Weglassen, um den globalen Standard zu erben. |
| `secure`   | Boolean   | Festgelegtes HTTPS-Flag. Weglassen, um zu erben (aus).        |
| `web_root` | String    | Festgelegter Web-Root, relativ zu `path`. Weglassen für automatische Erkennung. |
| `front_controller` | Boolean | Festgelegter Front-Controller-Modus. Weglassen, um ihn aus der Erkennung abzuleiten. |

`php`, `secure`, `web_root` und `front_controller` sind alle optional: Fehlt ein Schlüssel, heißt das „erben“ (bzw. bei `web_root`/`front_controller` „bei jedem Scan automatisch ableiten“). Ein Eintrag kann einen, mehrere oder (sinnlos) keinen Wert festlegen. Der Serialisierer lässt weggelassene Schlüssel aus, sodass eine teilweise Überschreibung auf der Festplatte aufgeräumt bleibt. Wie `web_subpath` bei einer verknüpften Site muss `web_root` ein einfacher relativer Pfad innerhalb des Projekts sein (sonst `WebRootEscapes`). `web_root` setzt `yerd root <parked-site> <path>`; `front_controller` setzt `yerd front-controller <parked-site> on|off`.

`front_controller = true` leitet jede Anfrage durch die `index.php` im Site-Root (das richtige Verhalten für Frameworks mit einem einzigen Front-Controller wie Laravel oder Symfony); `false` führt eine angefragte `.php` unter dem ausgelieferten Root direkt aus (klassisches mehrseitiges PHP). Ohne Angabe wird der Modus automatisch abgeleitet: Ein Framework, das aus einem Unterverzeichnis ausgeliefert wird (nicht leeres `web_root`/`web_subpath`), nutzt standardmäßig den Front-Controller-Modus, während WordPress (jedes Layout) und einfache, aus dem Root ausgelieferte Sites standardmäßig direkt ausführen. Derselbe Schlüssel ist auch in einem Eintrag `[[linked]]` erlaubt.

::: warning Direkte Ausführung macht jede `.php` im ausgelieferten Root erreichbar
Bei direkter Ausführung (Standard für eine einfache, aus dem Root ausgelieferte Site) lässt sich jede echte `.php`-Datei unter dem ausgelieferten Root per URL ausführen, auch eine vergessene `phpinfo.php` oder ein liegengebliebenes Admin-Werkzeug. Ist die Site über einen Tunnel über Loopback hinaus erreichbar, sind diese Dateien aus der Ferne erreichbar. Setze `front_controller = true` (oder lass `web_root` auf ein sauberes öffentliches Verzeichnis zeigen), um stattdessen alles durch `index.php` zu leiten.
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

::: warning `path` muss byte-genau passen
Der Schlüssel `path` ist der Document-Root-String der geparkten Site, gespeichert **byte-genau und nie kanonisiert**: Er muss exakt dem Pfad entsprechen, den der Verzeichnis-Scan des Daemons liefert. Kanonisiere ihn nicht, kürze ihn nicht und hänge keinen Schrägstrich von Hand an, sonst wird die Überschreibung nicht angewendet. Ein leeres `path` wird abgelehnt (`OverridePathEmpty`).
:::

### `[services.<id>]` {#services-id}

Installierte Dienste, eine Tabelle pro Engine, geschlüsselt nach ihrer `id`
(`mysql`, `mariadb`, `postgres`, `mongodb`, `clickhouse`, `redis`, `meilisearch`, `elasticsearch` oder `versitygw`). Eine unbekannte Dienst-ID besteht
die Prüfung nicht (`UnknownService`). Siehe [Dienste und Datenbanken](../guide/services).

| Schlüssel   | TOML-Typ       | Bedeutung                                          | Standard |
| ----------- | -------------- | -------------------------------------------------- | ------- |
| `version`   | String         | Installierte Version, auf die diese Engine festgelegt ist. | nicht gesetzt |
| `port`      | Integer (u16)  | Loopback-Port, auf dem die Engine lauscht.         | nicht gesetzt |
| `secondary_port` | Integer (u16) | Ein zweiter Loopback-Port für eine Engine, die zwei bindet. Derzeit nutzt ihn nur ClickHouse: sein Port für das native Protokoll (`yerd service set-port clickhouse <port> --native`). Schema v44. | der Standard des Typs (`9000` für ClickHouse), weggelassen, wenn nicht gesetzt |
| `enabled`   | Boolean        | Ob der Daemon den Dienst beim Booten startet (`yerd service set-autostart`). | `true` (`false` für `[services."reverb:<site>"]` pro Site) |
| `overrides` | Tabelle        | Freie Konfigurationsdirektiven der Engine (siehe unten). | leer    |

`version`, `port` und `secondary_port` fehlen im Wire-Format, wenn sie nicht gesetzt sind; `enabled` hat immer einen Wert.

::: tip Tipp
`enabled` legt fest, ob der Daemon den Dienst beim Booten automatisch startet. `stop` ändert es nicht; mit `yerd service set-autostart <id> off` bleibt eine Engine beim Booten aus, wird aber nicht gestoppt, wenn sie läuft. Siehe [Dienste und Datenbanken](../guide/services#auto-start-on-boot).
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

Normalerweise verwaltest du sie mit den Befehlen [`yerd service`](../reference/cli/services), nicht von Hand.

`[services.<id>.overrides]` (Schema v22) ist eine String-zu-String-Map **freier
Direktiven für die eigene Konfigurationsdatei der Engine**. Bei jedem Start schreibt
Yerd sie in die Datei `conf.d/10-yerd.<ext>` dieses Dienstes, die die Yerd-eigene
Konfiguration *nach* ihren eigenen Einstellungen einbindet: Eine Überschreibung
gewinnt also gegen Yerds Standard für dieselbe Direktive. Standardmäßig leer und
dann ganz aus der Datei weggelassen. Das Setzen startet nichts neu: Es erreicht die
Engine beim nächsten Start oder Neustart, genau wie `port`.

Nur Engines mit Konfigurationsdatei akzeptieren Überschreibungen: `mysql`, `mariadb`,
`postgres`, `redis`, `clickhouse` und `elasticsearch`. Jede hat ihren eigenen Dialekt: `my.cnf`-Zeilen
für MySQL/MariaDB (`.cnf`), `postgresql.conf`-Zeilen für PostgreSQL und
`redis.conf`-Zeilen für Redis (`.conf`), XML-Elemente auf oberster Ebene von
`<clickhouse>` für ClickHouse (`.xml`), das nur Servereinstellungen der obersten
Ebene nimmt, sodass ein Name mit Punkt abgelehnt wird (siehe
[ClickHouse](../guide/services#clickhouse-overrides)), sowie flache
`elasticsearch.yml`-Einstellungen für Elasticsearch (`.yml`), die Yerd in die
`elasticsearch.yml` kopiert, die es erzeugt, weil Elasticsearch keine
Include-Direktive hat (siehe [Elasticsearch](../guide/services#elasticsearch-overrides)). Meilisearch, MongoDB und
Reverb werden über argv/env gesteuert, haben also keine Konfigurationsdatei zum
Überschreiben und speichern keine.

Namen müssen mit einem Buchstaben oder `_` beginnen und dürfen nur Buchstaben,
Ziffern, `.`, `_` und `-` enthalten. Werte sind ≤ 512 Byte ohne Steuerzeichen, `;`
oder `#` (und außerhalb von PostgreSQL, ClickHouse und Elasticsearch ohne Anführungszeichen: Ein unausgeglichenes
Anführungszeichen bricht das Laden der ganzen Konfiguration ab). Die Prüfung gilt
**nur der Form**: Ob die Engine eine Direktive akzeptiert, ist ihre Sache.
Direktiven, die Yerd über typisierte Pfade verwaltet, sind reserviert: der Port, das
Datenverzeichnis, der Socket, die PID-Datei, das Logging, die Bootstrap-`init-file`
von MySQL/MariaDB, die Loopback-Bindung und die eigenen `include`-Direktiven der
Engines (bei ClickHouse außerdem seine übrigen Listener sowie die Einstellungen für
Benutzer und Sicherungen; bei Elasticsearch außerdem die Cluster- und Knotennamen, Discovery,
maschinelles Lernen, der GeoIP-Downloader, jede `xpack.security.`- und `transport.profiles.`-Einstellung sowie Listenelement-Formen wie `http.bind_host.0`). Der Abgleich ignoriert in jedem Dialekt die Groß-/Kleinschreibung, und die
MySQL-Familie behandelt zudem `-` und `_` gleich, sodass `Bind_Address` genauso
abgelehnt wird wie `bind-address`.

```toml
[services.mysql.overrides]
max_allowed_packet = "256M"
max_connections = "500"
sql_mode = "STRICT_TRANS_TABLES,NO_ZERO_IN_DATE,NO_ZERO_DATE"

[services.redis.overrides]
maxmemory = "256mb"
maxmemory-policy = "allkeys-lru"
```

::: tip Diese Tabelle wird nachsichtig geladen
Wie bei `[php.directives]` lässt ein von Hand eingetragener ungültiger oder
reservierter Eintrag hier das Laden nie scheitern: Er wird stillschweigend
verworfen, gültige Nachbarn bleiben erhalten, und eine fehlerhafte Änderung kann den
Daemon nicht aufhalten. Eine Überschreibungstabelle unter einem Dienst, der keine
akzeptiert (`meilisearch`, `mongodb`, `versitygw`, `reverb:<site>`), ist wirkungslos
statt fatal. Werte über CLI oder Desktop-App zu setzen prüft weiterhin streng und
lehnt eine reservierte Direktive mit einem Hinweis auf den zuständigen Befehl ab.
:::

Du verwaltest sie mit [`yerd service set` / `unset` / `overrides`](cli/services#configuration)
oder im Dialog **Konfig-Überschreibungen** der Desktop-App. Änderungen von Hand, die
unangetastet bleiben sollen, gehören in die eigene Datei `conf.d/50-local.<ext>` des
Dienstes statt hierher; siehe [Konfigurationsüberschreibungen für Dienste](../guide/services#service-configuration-overrides).

### `[mail]` {#mail}

Der eingebaute SMTP-Server zur E-Mail-Erfassung: eine Senke im Stil von Herd, die E-Mails auf einem Loopback-Port annimmt und zur Ansicht in der Desktop-App speichert. **Die Erfassung ist standardmäßig an.**

| Schlüssel | TOML-Typ      | Bedeutung                                              | Standard |
| --------- | ------------- | ------------------------------------------------------ | ------- |
| `enabled` | Boolean       | Ob der Daemon den Erfassungsserver beim Booten startet. | `true`  |
| `port`    | Integer (u16) | Loopback-Port, den der Erfassungsserver auf `127.0.0.1` bindet. | `2525`  |

Ist sie aktiviert, bindet der Daemon `port` auf `127.0.0.1`; ein belegter Port ist nicht fatal: Der Daemon protokolliert es und läuft ohne lauschende Erfassung weiter. Die Prüfung lehnt `port = 0` ab (`MailPortZero`).

Da der Standard des Abschnitts (aktiviert, Port `2525`) der Normalfall ist, **lässt der Serialisierer `[mail]` ganz weg, wenn es dem Standard entspricht**: Eine Standarddatei hat also gar keine Tabelle `[mail]`. Die Tabelle wird erst geschrieben, wenn ein Wert vom Standard abweicht.

```toml
[mail]
enabled = true
port = 2525
```

### `[dumps]` {#dumps}

Telemetrie-Einstellungen der Erweiterung, die sich [Insights](../guide/laravel-dumps) und sein Live-Feed teilen. Der Dump-Server empfängt pro Anfrage Telemetrie-Frames von der Erweiterung `yerd-php-ext`; dieser Abschnitt ist die dauerhafte Quelle der Wahrheit. **Standardmäßig aktiviert**: `enabled` ist der globale Erfassungsschalter, und welche Sites tatsächlich aufgezeichnet werden, legst du pro Site in [`[insights]`](#insights) fest.

| Schlüssel | TOML-Typ      | Bedeutung                                                           | Standard |
| --------- | ------------- | ------------------------------------------------------------------- | ------- |
| `enabled` | Boolean       | Globaler Erfassungsschalter der Erweiterung. Bei `false` sendet keine Site die Trace-Parameter der Erweiterung, es wird also nur das Anfrage-Timing aufgezeichnet. | `true`  |
| `port`    | Integer (u16) | Loopback-Port, auf dem der Dump-Server lauscht bzw. mit dem sich die Erweiterung verbindet. | `2304`  |
| `persist` | Boolean       | Bei `false` wird der Puffer bei jeder neuen Anfrage geleert (Ansicht der letzten Anfrage); `true` sammelt über Anfragen hinweg. | `false` |
| `features`| Tabelle       | Erfassungsschalter pro Funktion (siehe unten).                      | leer    |

Die Prüfung lehnt `port = 0` ab (`DumpsPortZero`).

`[dumps.features]` ist eine Map von Funktionsname → Bool. Die Schlüssel sind `dumps`, `queries`, `jobs`, `views`, `requests`, `logs`, `cache` und `http`. **Ein fehlender Schlüssel bedeutet „an“** (außer `http`, das standardmäßig aus ist), die Tabelle braucht also nur Einträge für Funktionen, die du geändert hast. Eine leere Map fehlt in der Datei, ebenso die ganze Tabelle `[dumps]`, wenn sie dem Standard entspricht (aktiviert, Port `2304`, keine Überschreibungen).

Der Daemon schreibt für ältere Erweiterungen weiterhin einen Laufzeit-Spiegel `{state}/dumps/state.json`, dessen `enabled` aber immer `false` ist: Eine aktuelle Erweiterung bekommt ihre Anweisungen pro Anfrage vom Proxy, und eine ältere bleibt untätig, statt jede Site zu erfassen.

```toml
[dumps]
enabled = false   # only written when capture is switched off
port = 2304
persist = false

[dumps.features]
queries = false   # absent keys default to on; only the off ones need listing
```

### `[tunnel]` {#tunnel}

Gespeicherter Zustand zum [Teilen von Sites](../guide/sharing): benannte Cloudflare-Tunnel, Freigabepasswörter und die [Tunnel-Anbieter](../guide/sharing#tunnel-providers). Alles ist **anfangs leer oder auf Standard**: Die ganze Tabelle `[tunnel]` fehlt in der Datei, bis du einen benannten Tunnel anlegst, eine Site freigibst, ein Freigabepasswort setzt, einen Standardanbieter wählst oder ngrok einrichtest. Der Zustand von Quick-Tunneln wird nie gespeichert (er lebt nur im laufenden Daemon).

| Schlüssel / Untertabelle | Form              | Bedeutung                                                     |
| ---------------- | ------------------------- | ------------------------------------------------------------- |
| `default_provider` | `cloudflare` \| `ngrok` \| `zrok` | Der Anbieter für neue Freigaben. Standard `cloudflare` (fehlt in der Datei, solange er gilt). |
| `[tunnel.named]` | Map `name → uuid`         | Die in deinem Cloudflare-Konto angelegten benannten Tunnel.   |
| `[tunnel.sites]` | Map `site → hostname`     | Öffentliche Hostnamen pro Site, die über den benannten Tunnel erreichbar sind. |
| `[tunnel.passwords]` | Map `site → password` | Freigabepasswörter pro Site (HTTP-Basic-Auth, beliebiger Benutzername) für jede Tunnelart. |
| `[tunnel.ngrok]` | `authtoken`, `domain` (beide optionale Strings) | Der Authtoken des ngrok-Agenten und eine optionale statische Domain als reiner Hostname (`name.ngrok-free.app`). |

Die Prüfung lehnt leere Schlüssel/Werte ab (`TunnelEntryEmpty`), einen Hostnamen in `[tunnel.sites]`, der kein plausibler DNS-Name ist (`TunnelHostnameInvalid`), jeden Schlüssel und jede UUID mit Zeichen, die in Pfaden oder YAML unsicher sind (`TunnelKeyInvalid`), sowie ein Passwort, das leer ist, länger als 128 Byte ist oder ein Steuerzeichen enthält (`TunnelPasswordInvalid`). Passwörter stehen im Klartext in der Konfigurationsdatei mit Modus `0600` und werden nie über IPC zurückgegeben; setze sie mit `yerd tunnel password` statt von Hand. Ein Authtoken in `[tunnel.ngrok]` muss aus 1-256 sichtbaren ASCII-Zeichen ohne Leerraum bestehen und darf nicht mit `-` beginnen (`TunnelNgrokAuthtokenInvalid`), und seine Domain muss ein plausibler DNS-Name sein (`TunnelNgrokDomainInvalid`). Der Authtoken steht im Klartext in der Konfigurationsdatei mit Modus `0600` und wird über IPC nur maskiert zurückgegeben; setze ihn mit `yerd tunnel ngrok token` statt von Hand. Das zrok-Kontotoken wird nicht hier gespeichert: zrok hält es in seiner eigenen Umgebung im Datenverzeichnis. Das Kontozertifikat und die Zugangsdaten pro Tunnel werden **nicht** hier gespeichert: Sie liegen in einem Verzeichnis des Daemons mit Modus `0700`, nie in der Konfigurationsdatei.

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

Solange mindestens ein Eintrag in `[tunnel.sites]` existiert (und du angemeldet bist und ein Tunnel angelegt ist), startet der Daemon den benannten Tunnel bei jedem Start. Entfernst du den letzten Hostnamen, stoppt er ihn und lässt ihn auch über Neustarts hinweg aus.

### `[groups]` {#groups}

Eigene Site-Gruppen für die Sites-Ansicht der Desktop-App. Rein organisatorisch: Gruppen beeinflussen das Routing nicht. Beide Felder sind **standardmäßig leer**, daher fehlt die ganze Tabelle `[groups]` in der Datei, bis du eine Gruppe anlegst.

| Schlüssel | TOML-Typ         | Bedeutung                                                       |
| --------- | ----------------- | --------------------------------------------------------------- |
| `order`   | Array von Strings | Anzeigenamen der Gruppen in Anzeigereihenfolge.               |
| `members` | Tabelle (`site → group`) | Gruppenzugehörigkeit pro Site, geschlüsselt nach Site-Name. |

Die Zugehörigkeit ist nach **Site-Name** geschlüsselt, nicht nach Document-Root, daher gilt eine Gruppe für geparkte und verknüpfte Sites gleichermaßen, ohne deren eigene Einträge anzufassen. Eine Site, die in `members` fehlt, ist ungruppiert: Die GUI listet sie im Abschnitt ihres geparkten Ordners oder unter „Verknüpft“. `Unallocated` bleibt als Gruppenname reserviert.

Prüfregeln (durchgesetzt von `Config::validate`): Jeder Name in `order` muss nicht leer (`GroupNameEmpty`) und ohne Beachtung der ASCII-Groß-/Kleinschreibung eindeutig sein (`GroupDuplicate`); der Name `Unallocated` ist in jeder Schreibweise reserviert und wird abgelehnt (`GroupNameReserved`); und jeder Wert in `members` muss auf eine Gruppe in `order` verweisen, ebenfalls ohne Beachtung der Groß-/Kleinschreibung (`GroupMemberDangling`). Ob eine geschlüsselte Site noch existiert, wird nicht geprüft: Geparkte Sites werden bei jedem Scan von der Festplatte erkannt und haben keinen Konfigurationseintrag, gegen den man prüfen könnte.

```toml
[groups]
order = ["Blog", "Shop"]

[groups.members]
api = "Blog"
```

### `[favourites]` {#favourites}

In der Desktop-App mit Stern markierte Sites. Rein organisatorisch: Favoriten beeinflussen das Routing nicht. **Standardmäßig leer**, daher fehlt die ganze Tabelle `[favourites]` in der Datei, bis du eine Site markierst.

| Schlüssel | TOML-Typ       | Bedeutung                                       |
| ------- | ---------------- | ----------------------------------------------- |
| `sites` | Array von Strings | Namen der Favoriten-Sites in Kleinbuchstaben.  |

Wie die Zugehörigkeit in `[groups]` sind Einträge nach **Site-Name** geschlüsselt und werden nicht mit den laufenden Sites abgeglichen. Ein Favorit für eine Site, die inzwischen nicht mehr verknüpft oder geparkt ist, wird einfach ignoriert.

```toml
[favourites]
sites = ["blog"]
```

### `[added]` {#added}

Wann jede Site zu Yerd hinzugefügt wurde, in Unix-Sekunden. Die Übersicht der Desktop-App nutzt das für die Liste **Zuletzt hinzugefügt**; auf das Routing hat es keinen Einfluss. Der Daemon pflegt die Tabelle, du musst sie also nie bearbeiten: Das Verknüpfen oder Anlegen einer Site speichert die Zeit (beim Verknüpfen eines geparkten Ordners bleibt seine Park-Zeit erhalten), und eine geparkte Site wird erfasst, wenn ein Scan sie zum ersten Mal findet. **Standardmäßig leer**, daher fehlt die ganze Tabelle `[added]` in der Datei, bis etwas erfasst wurde.

| Schlüssel          | TOML-Typ                      | Bedeutung                                                               |
| ------------------ | ----------------------------- | ----------------------------------------------------------------------- |
| `baseline_pending` | Array von Strings             | Park-Roots, deren bestehende Sites noch als undatiert zu erfassen sind. Wird von der Migration v33 → v34 gesetzt; ein Root verschwindet, sobald ein Scan eine Site darunter findet. Fehlt, wenn leer. |
| `[added.linked]`   | Tabelle (`name → seconds`)    | Zeitpunkte für **verknüpfte** Sites, geschlüsselt nach Site-Name.       |
| `[added.parked]`   | Tabelle (`docroot → seconds`) | Zeitpunkt des ersten Funds für **geparkte** Sites, geschlüsselt nach byte-genauem Document-Root. |

Der Wert `0` bedeutet, dass die Site schon existierte, bevor Yerd Zeitpunkte erfasst hat. Sie wird als undatiert angezeigt, und der Eintrag verhindert, dass die Site später einen Zeitstempel bekommt. Das Upgrade auf v34 erfasst jede bereits ausgelieferte geparkte Site mit `0`, damit bestehende Projekte die Liste „Zuletzt hinzugefügt“ nicht überfluten; bestehende verknüpfte Sites haben einfach keinen Eintrag.

Wie bei `[domains]` sind geparkte Sites nach Document-Root geschlüsselt, ein umbenannter Ordner gibt der Site also einen neuen Zeitpunkt. Ein Eintrag wird entfernt, wenn seine Site nicht mehr verknüpft ist oder nicht mehr ausgeliefert wird, außer solange ihr geparkter Ordner fehlt (ein nicht eingehängtes Laufwerk); dann bleibt die Zeit erhalten, bis er zurückkommt. Hebst du die Verknüpfung einer Site auf, die in einem geparkten Ordner liegt, geht ihr Zeitpunkt auf den geparkten Eintrag über.

```toml
[added.linked]
blog = 1764100000

[added.parked]
"/Users/you/Sites/api" = 0
```

### `[insights]` {#insights}

Einstellungen für [Insights](../guide/laravel-dumps). **Standardmäßig leer**: Die ganze Tabelle fehlt, bis eine Site aufzeichnet oder sich ein Schwellenwert ändert, und `[insights.thresholds]` fehlt, solange alle Schwellenwerte auf Standard stehen.

| Schlüssel | TOML-Typ       | Bedeutung                                                  |
| ------- | ---------------- | ---------------------------------------------------------- |
| `sites` | Array von Strings | Namen der Sites mit aktiver Insights-Aufzeichnung, in Kleinbuchstaben. Wie bei `[favourites]` sind Einträge nach Site-Name geschlüsselt und werden nicht mit den laufenden Sites abgeglichen. Fehlt, wenn leer. |

`[insights.thresholds]` stimmt die Problemerkennung ab. Jeder Schlüssel hat seinen eigenen Standard, und eine Änderung gilt für danach aufgezeichnete Anfragen.

| Schlüssel         | TOML-Typ      | Bedeutung                                                           | Standard |
| ----------------- | ------------- | ------------------------------------------------------------------- | ------- |
| `n_plus_one_min`  | Integer (u32) | Wiederholungen einer Abfrageform von einer Aufrufstelle, die als N+1 gelten. | `5`     |
| `duplicate_min`   | Integer (u32) | Identische Abfragen (gleiches SQL und gleiche Bindings), die als Duplikat gelten. | `2`     |
| `slow_query_ms`   | Integer (u32) | Eine Abfrage, die länger als so viele Millisekunden dauert, ist langsam. | `100`   |
| `large_read_rows` | Integer (u32) | Ein Lesezugriff ohne `LIMIT`, der mindestens so viele Zeilen liefert, ist ein großer Lesezugriff. | `1000` |
| `max_queries`     | Integer (u32) | Eine Anfrage mit mehr als so vielen Abfragen wird markiert.         | `50`    |

Die Prüfung lehnt einen Schwellenwert von `0` und ein `duplicate_min` unter `2` ab (`InsightsThresholdInvalid`).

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

Domain-Anpassungen für eine Site **oder einen Host-Proxy**: die primäre (kanonische) Domain plus weitere Aliase, Subdomains und Wildcards, für die sie antwortet. **Standardmäßig leer**: Die ganze Tabelle `[domains]` fehlt, bis du etwas mit [`yerd domain`](./cli/domains) anpasst. Eine nicht angepasste Site oder ein nicht angepasster Proxy antwortet nur auf seine Standard-Apex-Domain `<name>.<tld>`; Subdomains werden **nicht** implizit aufgelöst.

Die Tabelle ist nach Art des Anspruchsinhabers aufgeteilt, die ersten beiden wie bei `[[overrides]]`:

| Schlüssel          | TOML-Typ                  | Bedeutung                                                       |
| ------------------ | ------------------------- | --------------------------------------------------------------- |
| `[domains.linked]` | Tabelle (`name → delta`)  | Deltas für **verknüpfte** Sites, geschlüsselt nach Site-Name.   |
| `[domains.parked]` | Tabelle (`docroot → delta`) | Deltas für **geparkte** Sites, geschlüsselt nach byte-genauem Document-Root. |
| `[domains.proxy]`  | Tabelle (`name → delta`)  | Deltas für **Host-Proxys**, geschlüsselt nach Proxy-Name.       |

Verknüpfte Sites nach Name und geparkte nach Document-Root zu schlüsseln entspricht `[[overrides]]`: So übersteht das Routing ein Umbenennen des Verzeichnisses, und eine geparkte Site behält ihre Domains ohne eigenen Konfigurationseintrag.

Jeder Eintrag ist ein **Delta** zur Standard-Apex-Domain, mit drei optionalen Feldern:

| Feld         | TOML-Typ         | Bedeutung                                                            |
| ------------ | ---------------- | -------------------------------------------------------------------- |
| `added`      | Array von Strings | Zusätzliche Domains, auf die die Site antwortet (exakt oder Wildcard für eine Ebene). |
| `suppressed` | Array von Strings | Zu entfernende Standard-Domains (immer nur die Apex-Domain).        |
| `primary`    | String           | Die kanonische Domain (muss exakt sein, nie eine Wildcard).          |

Werte werden als **Teilstücke** gespeichert (der Teil links der TLD, genau so, wie der Router vergleicht), nicht als vollständige FQDNs. Unter der TLD `test` wird `corp.test` als `corp` gespeichert, `*.blog.test` als `*.blog` und die Apex-Domain `blog.test` als `blog`. Ein `*` ganz links ist eine Wildcard für eine Ebene (`*.blog` passt auf `api.blog.test`, nie auf `x.api.blog.test`).

`Config::validate` setzt nur strukturelle Regeln durch (keine Duplikate in `added`; `added` und `suppressed` disjunkt; `primary` keine Wildcard). Zugehörigkeit zur TLD, Eindeutigkeit über Sites hinweg und „mindestens eine exakte Domain behalten“ setzt der Daemon durch, denn nur er sieht die geparkten Sites auf der Festplatte.

```toml
[domains.linked.blog]
added = ["corp", "*.blog"]
suppressed = ["blog"]
primary = "corp"

[domains.parked."/Users/me/Sites/shop"]
added = ["shop-staging"]
```

### `[[proxies]]` {#proxies}

Host-Reverse-Proxys: ein Host `<name>.<tld>`, der vollständig an einen laufenden
Dienst weitergeleitet wird, ohne PHP oder Document-Root. **Standardmäßig leer** (das
Array fehlt in der Datei), bis du mit [`yerd proxy`](./cli/proxies) einen hinzufügst.
Die Reihenfolge bleibt beim Lesen und Schreiben erhalten.

| Feld     | TOML-Typ  | Bedeutung                                                       |
| -------- | --------- | --------------------------------------------------------------- |
| `name`   | String    | Ein oder mehrere durch Punkte getrennte DNS-Labels (`reverb`, `api.account`). `<name>.<tld>` ist seine **Standard**-Domain; [`[domains.proxy]`](#domains) kann weitere hinzufügen und, sobald eine andere exakte Domain existiert, die Standard-Domain ersetzen oder unterdrücken. |
| `target` | String    | Die Upstream-URL, `http://host:port` oder `https://host:port`.  |
| `secure` | Bool      | Ob der Proxy über HTTPS ausgeliefert wird (umgeschaltet mit `yerd secure`). |

```toml
[[proxies]]
name = "reverb"
target = "http://127.0.0.1:8080"
secure = true
```

### `[proxy_rules]` {#proxy-rules}

Proxy-Regeln pro Site nach Pfadpräfix: Ein Pfad auf einer bestehenden Site wird an
einen Dienst weitergeleitet, während PHP alle anderen Pfade ausliefert.
**Standardmäßig leer** (die ganze Tabelle fehlt), bis du eine Regel hinzufügst.
Aufgeteilt nach Site-Art genau wie `[domains]`: Regeln verknüpfter Sites sind nach
Site-Name geschlüsselt, Regeln geparkter Sites nach byte-genauem Document-Root,
sodass das Routing ein Umbenennen des Verzeichnisses übersteht.

| Schlüssel              | TOML-Typ                        | Bedeutung                                     |
| ---------------------- | ------------------------------- | --------------------------------------------- |
| `[proxy_rules.linked]` | Tabelle (`name → array of rules`) | Regeln für **verknüpfte** Sites, nach Name geschlüsselt. |
| `[proxy_rules.parked]` | Tabelle (`docroot → array`)     | Regeln für **geparkte** Sites, nach Docroot geschlüsselt. |

Jede Regel ist eine Tabelle `{ prefix, target }`. Entfernst du die letzte Regel
einer Site, fällt ihr Schlüssel ganz weg, sodass die Datei byte-identisch hin und
zurück übersetzt wird.

```toml
[[proxy_rules.linked.myapp]]
prefix = "/app"
target = "http://127.0.0.1:8080"
```

`Config::validate` setzt die strukturellen Regeln durch, die es sehen kann
(Proxy-Namen eindeutig unter den Proxys und gegenüber verknüpften Sites; die
Regelpräfixe einer Site eindeutig; kein Ziel, das auf einen `.<tld>`-Host zeigt).
Kollisionen mit geparkten Sites und den Schutz gegen Schleifen über Loopback auf den
eigenen Port setzt der Daemon durch, denn nur er kennt die tatsächlich gebundenen
Ports und sieht die geparkten Sites auf der Festplatte.

### `[route_rules]` {#route-rules}

**Routing**-Regeln pro Site nach Pfadpräfix (Schema v21): URIs unter einem Präfix,
die auf keine echte Datei passen, übernimmt ein Ziel *innerhalb der Site*.
**Standardmäßig leer** (die ganze Tabelle fehlt), bis du eine Regel hinzufügst.
Aufgeteilt nach Site-Art genau wie `[proxy_rules]` und `[domains]`: Regeln
verknüpfter Sites sind nach Site-Name geschlüsselt, Regeln geparkter Sites nach
byte-genauem Document-Root, sodass das Routing ein Umbenennen des Verzeichnisses
übersteht.

| Schlüssel              | TOML-Typ                        | Bedeutung                                     |
| ---------------------- | ------------------------------- | --------------------------------------------- |
| `[route_rules.linked]` | Tabelle (`name → array of rules`) | Regeln für **verknüpfte** Sites, nach Name geschlüsselt. |
| `[route_rules.parked]` | Tabelle (`docroot → array`)     | Regeln für **geparkte** Sites, nach Docroot geschlüsselt. |

Jede Regel ist eine Tabelle `{ prefix, target }`, wobei `target` ein Pfad **relativ
zum ausgelieferten Root der Site** ist. Entfernst du die letzte Regel einer Site,
fällt ihr Schlüssel ganz weg, sodass die Datei byte-identisch hin und zurück
übersetzt wird.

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

Eine Regel greift nur, wenn die Anfrage auf keine echte Datei passt, genau wie
nginx' `try_files $uri $uri/ <target>`. Ein `.php`-Ziel läuft als verschachtelter
Front-Controller und akzeptiert jede HTTP-Methode; alles andere wird als statisches
Dokument ausgeliefert und beantwortet nur `GET`/`HEAD`. Das `target` wird beim Laden
als **sicherer relativer Pfad** geprüft, daher ist ein von Hand eingetragener
absoluter Pfad oder einer mit `..` ein harter Parse-Fehler statt einer stillen
Sicherheitslücke.

::: warning Nicht dasselbe wie `[proxy_rules]`
Eine Proxy-Regel leitet an einen separaten, laufenden HTTP-Dienst weiter; eine
Routing-Regel führt zu einer Datei im eigenen Baum der Site. Hat eine Site beide auf
demselben Präfix, gewinnt die Proxy-Regel: Sie greift ein, bevor die PHP-Auflösung
überhaupt läuft.
:::

Du verwaltest sie mit [`yerd route`](cli/routes) oder über **Routing-Regeln…** im
Site-Inspektor der Desktop-App. Eine Site, deren Web-Root eine `index.html` und keine
`index.php` enthält, bekommt automatisch SPA-Routing, ohne dass hier eine Regel
gespeichert wird.

### `[response_headers]` {#response-headers}

Eigene **Antwort-Header** pro Site (Schema v25) und pro Proxy (Schema v33): Jeder
wird jeder Antwort hinzugefügt, die Yerd für die Site oder den Host-Proxy erzeugt,
und ersetzt einen gleichnamigen Header. **Standardmäßig leer** (die ganze Tabelle
fehlt), bis du einen Header setzt. Site-Header sind nach Site-Art aufgeteilt genau
wie `[route_rules]`: Header verknüpfter Sites sind nach Site-Name geschlüsselt,
Header geparkter Sites nach byte-genauem Document-Root. Proxy-Header sind nach
Proxy-Name geschlüsselt.

| Schlüssel                   | TOML-Typ                          | Bedeutung                                       |
| --------------------------- | --------------------------------- | ----------------------------------------------- |
| `[response_headers.linked]` | Tabelle (`name → array of headers`) | Header für **verknüpfte** Sites, nach Name geschlüsselt. |
| `[response_headers.parked]` | Tabelle (`docroot → array`)       | Header für **geparkte** Sites, nach Docroot geschlüsselt. |
| `[response_headers.proxy]`  | Tabelle (`name → array of headers`) | Header für **Host-Proxys**, nach Proxy-Name geschlüsselt. |

Jeder Header ist eine Tabelle `{ name, value }` und bleibt in der Reihenfolge, in der
er gesetzt wurde. Entfernst du den letzten Header einer Site, fällt ihr Schlüssel
ganz weg, sodass die Datei byte-identisch hin und zurück übersetzt wird.

```toml
# CORS for a frontend on app.test calling the api site
[[response_headers.linked.api]]
name = "Access-Control-Allow-Origin"
value = "https://app.test"
```

Jeder Eintrag wird beim Laden geprüft: Der Name muss ein gültiger HTTP-Header-Name
sein und keiner, den Yerd verwaltet (`Connection`, `Keep-Alive`, `Transfer-Encoding`,
`Upgrade`, `TE`, `Trailer`, `Content-Length`, `Host` oder ein beliebiges `Proxy-*`),
und der Wert darf nicht leer sein und keine Steuerzeichen enthalten. Ein von Hand
eingetragener Eintrag, der durchfällt, ist ein harter Parse-Fehler, und zwei
Einträge einer Site mit demselben Namen (ohne Beachtung der Groß-/Kleinschreibung)
bestehen die Prüfung nicht. Ein Proxy-Schlüssel, der keinen eingerichteten Proxy
nennt, wird ignoriert, und das Entfernen eines Proxys entfernt seinen Schlüssel.

Du verwaltest sie mit [`yerd header`](cli/headers) oder auf der Karte
**Antwort-Header** in den Site- und Proxy-Inspektoren der Desktop-App.

### `[site_processes]` {#site-processes}

Definitionen und Überschreibungen von [Prozessen](../guide/site-processes) pro Site
(Schema v36). **Fehlt**, bis eine Site einen Prozess oder eine Überschreibung hat.
Aufgeteilt nach Site-Art wie `[route_rules]`: Verknüpfte Sites sind nach Name
geschlüsselt, geparkte Sites nach byte-genauem Document-Root.

| Schlüssel | TOML-Typ | Bedeutung |
| --- | --- | --- |
| `idle_timeout` | Integer | Leerlauf-Timeout der Site in Minuten, überschreibt `[site_process_defaults].idle_minutes`. Ohne Angabe gilt der Standard. |
| `wake_on_shared` | Boolean | Ob Freigabe- und LAN-Anfragen die Prozesse der Site starten dürfen, überschreibt den Standard. Ohne Angabe gilt der Standard. |
| `project_trust` | String | `sha256:<hex>` des zuletzt von dir bestätigten `[[processes]]`-Blocks aus `.yerd.toml`. Wird von Yerd geschrieben. |
| `[[...processes]]` | Array von Tabellen | Die Definitionen in Reihenfolge. Dieselben Schlüssel wie [`[[processes]]` in der Projektdatei](./project-file#processes): `name`, `command`, `cwd`, `kind`, `mode`, `ready`, `stop_signal`, `stop_grace`. Standardwerte werden weggelassen. |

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

Definitionen werden beim Laden geprüft (Name, Befehl, Arbeitsverzeichnis und
Bereitschaft); eine, die durchfällt, ist ein harter Parse-Fehler. Entfernst du den
letzten Prozess und die letzte Überschreibung einer Site, fällt ihr Schlüssel weg. Du
verwaltest sie mit [`yerd processes`](cli/processes) oder auf der Karte **Prozesse**
im Site-Inspektor der Desktop-App.

### `[site_process_defaults]` {#site-process-defaults}

Die globalen Standards, die die Prozesse jeder Site nutzen, sofern die Site sie nicht
überschreibt (Schema v36). **Fehlt**, solange alle Werte eingebaut sind, und jeder
Schlüssel wird nur geschrieben, wenn er von seinem eingebauten Wert abweicht. Jede
Zahl muss mindestens 1 sein.

| Schlüssel | TOML-Typ | Bedeutung | Eingebaut |
| --- | --- | --- | --- |
| `idle_minutes` | Integer | Minuten ohne Anfrage, bevor `on_request`-Prozesse stoppen. | `15` |
| `hold_secs` | Integer | Sekunden, die eine Nicht-Seiten-Anfrage gehalten wird, während Prozesse starten, bevor ein `503` kommt. | `30` |
| `failure_cooldown_secs` | Integer | Sekunden, die ein fehlgeschlagener Start seinen Fehler zeigt, bevor die nächste Anfrage es erneut versucht. | `10` |
| `run_timeout_secs` | Integer | Sekunden, die ein `run`-Prozess dauern darf. | `600` |
| `alive_secs` | Integer | Sekunden, die ein Daemon ohne Bereitschaftsprüfung laufen muss, um als bereit zu gelten. | `3` |
| `stop_grace_secs` | Integer | Sekunden zwischen dem Stoppsignal und dem erzwungenen Beenden. | `10` |
| `wake_on_shared` | Boolean | Ob Freigabe- und LAN-Anfragen Prozesse starten dürfen. | `true` |
| `log_max_mb` | Integer | MiB, die ein Prozessprotokoll erreichen darf, bevor es nach `<name>.log.1` rotiert wird. | `10` |

```toml
[site_process_defaults]
idle_minutes = 30
stop_grace_secs = 20
```

Du verwaltest sie mit [`yerd processes defaults`](cli/processes#defaults) oder auf der
Karte **Site-Prozesse** in den Einstellungen der Desktop-App.

### `[laravel_rust]` {#laravel-rust}

Der Loopback-Port jeder [Laravel-Rust](../guide/laravel-rust)-Site (Schema v37).
**Fehlt**, bis Yerd eine Laravel-Rust-Site erkennt. Aufgeteilt nach Site-Art wie
`[site_processes]`: Verknüpfte Sites sind nach Name geschlüsselt, geparkte Sites nach
byte-genauem Document-Root. Yerd vergibt einen Port aus `8100`-`8999`, wenn es die
Site zum ersten Mal sieht, und ändert ihn danach nie; Anfragen an die Domains der Site
werden an `127.0.0.1:<port>` weitergeleitet. Gleichzeitig fügt Yerd den verwalteten
Prozess `laravel-rust` der Site zu `[site_processes]` hinzu, sodass die App bei der
ersten Anfrage startet. Ein Port, der hier bereits steht, kennzeichnet eine Site, die
Yerd schon gesehen hat; entfernst du diesen Prozess (`yerd laravel-rust off`), wird
das beim nächsten Scan also nicht rückgängig gemacht.

```toml
# Laravel Rust app ports, assigned by Yerd.
[laravel_rust.linked]
my-app = 8100

[laravel_rust.parked]
"/Users/you/Sites/shop" = 8101
```

Ports dürfen nicht null sein und müssen über beide Maps hinweg eindeutig sein, und
ein verknüpfter Schlüssel muss eine `[[linked]]`-Site nennen; alles andere besteht die
Prüfung nicht. Einträge bleiben erhalten, wenn ein Ordner gelöscht wird, und
Verknüpfen, Verknüpfung aufheben und Parken aufheben nehmen sie mit wie bei
`[site_processes]`. Ob Yerd die App ausführt, steht nicht hier: Das ist der Prozess
`laravel-rust` der Site in `[site_processes]`, verwaltet mit
[`yerd laravel-rust`](cli/laravel-rust).

### `[laravel_go]` {#laravel-go}

Der Loopback-Port jeder [Laravel-Go](../guide/laravel-go)-Site (Schema v38), genau
wie `[laravel_rust]` aufgebaut. **Fehlt**, bis Yerd eine Laravel-Go-Site erkennt.
Ports kommen aus demselben Bereich `8100`-`8999` und müssen über beide Tabellen
hinweg eindeutig sein. Der zugehörige verwaltete Prozess in `[site_processes]` ist
`laravel-go`, verwaltet mit [`yerd laravel-go`](cli/laravel-go).

```toml
# Laravel Go app ports, assigned by Yerd.
[laravel_go.linked]
api = 8102

[laravel_go.parked]
"/Users/you/Sites/shop" = 8103
```

### `[web_tools]` {#web-tools}

Die Web-Tools, die Yerd selbst ausliefert (Schema v41). Derzeit ist das nur
[Adminer](../guide/tooling#adminer), nach der Installation unter `adminer.<tld>`
erreichbar. **Entfällt**, solange keine Domain gesetzt ist (ein explizites `domain = "adminer"` bleibt erhalten).

| Schlüssel            | TOML-Typ | Bedeutung                                                               | Standard    |
| -------------------- | -------- | ----------------------------------------------------------------------- | ----------- |
| `adminer.domain`     | String   | Die Domain, unter der Adminer erreichbar ist, ohne die TLD (`"db"` liefert `db.test`). Nie eine Wildcard. | `"adminer"` |

```toml
[web_tools.adminer]
domain = "db"
```

Eine Wildcard-Domain ist ein harter Ladefehler (`WebToolWildcardDomain`). Eine
Site oder ein Proxy mit derselben Domain hat immer Vorrang; Adminer ist wieder
erreichbar, sobald dieser Anspruch wegfällt. Verwalte das mit
[`yerd adminer domain`](cli/tooling#adminer) oder **Ändern** in der Zeile von
Adminer unter Werkzeuge in der Desktop-App.

### `[lan_ports]` {#lan-ports}

Der Port, auf dem jede [im LAN geöffnete](cli/lan#opening-a-site-on-its-own-port)
Site ausgeliefert wird (Schema v42), wie `[laravel_rust]` aufgebaut: Verknüpfte
Sites nach Name, geparkte Sites nach Document-Root. **Fehlt**, solange keine Site
geöffnet ist. Yerd wählt beim Öffnen einer Site den ersten freien Port in
`7400`-`7599` und behält ihn, bis du die Site schließt, sodass eine URL im
Lesezeichen oder ein gescannter QR-Code gültig bleibt.

```toml
# Sites served on their own LAN port, assigned by Yerd.
[lan_ports.linked]
shop = 7400

[lan_ports.parked]
"/Users/you/Sites/blog" = 7401
```

Ports müssen 1024 oder höher sein, eindeutig und nicht von einer anderen
Einstellung belegt (den Web- und Ausweichports, `dns_port`, `lan_setup_port`, `mail.port`, `dumps.port`, der explizite `port` eines Dienstes,
`[laravel_rust]` und `[laravel_go]`). Ein verknüpfter Schlüssel muss eine
`[[linked]]`-Site nennen. Verknüpfen, Verknüpfung aufheben und Parken aufheben
nehmen Einträge mit. Ein Port wird nur ausgeliefert, solange der LAN-Modus
(`lan_enabled`) an ist.

### `[network]` {#network}

Der ausgehende HTTP-Proxy (Schema v28), den Yerd für seine eigenen Downloads,
Update-Prüfungen und die Werkzeuge nutzt, die es ausführt. **Fehlt**, solange er die
Standardwerte hat (Systemerkennung, keine manuellen URLs, keine Ausnahmen). Siehe die
[Anleitung zum ausgehenden Proxy](../guide/corporate-networks).

| Schlüssel     | TOML-Typ         | Bedeutung                                                               | Standard   |
| ------------- | ---------------- | ----------------------------------------------------------------------- | ---------- |
| `mode`        | String           | `"system"` (erkennen), `"manual"` (die URLs unten nutzen) oder `"off"` (direkt). | `"system"` |
| `http_proxy`  | String           | Manueller Proxy für `http://`-Anfragen, z. B. `"http://user:pass@proxy.corp:3128"`. | fehlt |
| `https_proxy` | String           | Manueller Proxy für `https://`-Anfragen. Fällt ohne Angabe auf `http_proxy` zurück. | fehlt |
| `no_proxy`    | Array von Strings | Deine Ausnahmen, normalisiert gespeichert (`*.corp.com` wird zu `.corp.com`, Ports werden entfernt). Loopback und `.<tld>` werden immer umgangen und hier nicht gespeichert. | `[]` |

```toml
[network]
mode = "manual"
http_proxy = "http://alice:s3cret@proxy.corp:3128"
no_proxy = [".corp.com", "10.0.0.0/8"]
```

URLs müssen `http://` oder `https://` ohne Pfad sein; eine ungültige URL ist ein
harter Ladefehler, der die URL nie ausgibt. `mode = "manual"` ohne gesetzte URL
besteht die Prüfung nicht (`ManualProxyMissingUrl`). URLs werden mit ihren
Zugangsdaten gespeichert, auch deshalb wird die Datei nur für den Eigentümer lesbar
geschrieben (siehe [Atomares Speichern](#atomic-saves)). Du verwaltest das mit
[`yerd network proxy`](cli/network) oder auf der Karte **Netzwerk** in den
Einstellungen der Desktop-App.

### `[external_apps]` {#external-apps}

Der bevorzugte Editor und das bevorzugte Terminal (Schema v45), festgelegt in der Desktop-App unter Einstellungen › Externe Anwendungen. Die Buttons **Editor** und **Terminal**, das Schnellpanel und [`yerd edit` / `yerd term`](cli/sites#yerd-edit-and-yerd-term) nutzen sie alle. **Weggelassen**, solange nichts gesetzt ist.

| Schlüssel | Bedeutung |
| --- | --- |
| `editor` | Der bevorzugte Editor. Fehlt er, wird automatisch erkannt. |
| `terminal` | Das bevorzugte Terminal. Fehlt es, gilt das Standard-Terminal des Systems. |
| `site_editors.<name>` | Der Editor für eine einzelne Site, mit dem kleingeschriebenen Site-Namen als Schlüssel. |

Jeder Eintrag ist eine Tabelle mit einem `kind`:

| `kind` | Weitere Schlüssel | Bedeutung |
| --- | --- | --- |
| `system` | keine | Der Systemstandard: der Dateimanager für einen Editor, das Standard-Terminal für ein Terminal. |
| `known` | `id` | Eine App, die Yerd kennt, etwa `phpstorm`, `zed`, `nova`, `iterm2` oder `ghostty`. |
| `custom` | `target`, `name` | Eine App, die du ausgewählt hast. `target` ist ein absoluter Pfad zu einem `.app`-Bundle (macOS) oder die ID einer `.desktop`-Datei wie `org.gnome.Ptyxis.desktop` (Linux); `name`, höchstens 128 Zeichen, ist der Name, den Yerd anzeigt. |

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

Wie bei `[favourites]` werden Site-Schlüssel nicht gegen bestehende Sites geprüft; benennst du eine geparkte Site um, zieht ihr Editor mit. Eine App, die auf diesem Rechner nicht installiert ist, ist kein Fehler: Yerd zeigt sie als nicht installiert an und greift auf die nächste Wahl zurück. Ein fehlerhaftes `target` (ein relativer Pfad oder ein Name, der weder ein `.app`-Pfad noch eine `.desktop`-ID ist) besteht die Validierung nicht.

### `[worktrees]` {#worktrees}

Die Git-Worktrees, die Yerd ausliefert (Schema v46), eine Tabelle pro Worktree, mit seinem absoluten Ordnerpfad als Schlüssel. **Vom Daemon verwaltet** und weggelassen, solange es keine gibt.

| Schlüssel | Bedeutung |
| --- | --- |
| `repo` | Der absolute Pfad des Haupt-Checkouts. |
| `branch` | Der Branch, der beim letzten Scan ausgecheckt war. |
| `domain` | Die Domain des Worktrees ohne die TLD, zum Beispiel `feature-a.shop`. |
| `created` | Ob Yerd den Worktree angelegt hat. Yerd entfernt immer nur einen, den es selbst angelegt hat. |
| `added` | Was Yerd der Site hinzugefügt hat, die ihn ausliefert: `link`, `domain`, `primary`, `php`, `node`, `secure`, `web_root`, `processes`. Nur das wird rückgängig gemacht, wenn der Worktree verschwindet. |
| `state` | `adding`, `pending`, `provisioned`, `ready`, `failed`, `needs_setup` oder `missing`. |
| `state_before_missing` | Der Zustand, zu dem zurückgekehrt wird, wenn ein als `missing` markierter Ordner wieder da ist. |
| `failure` | Warum die letzte Einrichtung fehlgeschlagen ist. |
| `service`, `database` | Die isolierte Datenbank, die er nutzt, beide zusammen gesetzt. Fehlen, wenn er die Datenbank seiner Hauptsite teilt oder SQLite nutzt. |
| `db`, `build`, `migrate`, `database_done`, `seed_done` | Was für eine unfertige Einrichtung verlangt wurde und wie weit sie gekommen ist. |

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

Die Datenbanken, die Yerd für Worktrees angelegt hat (Schema v46): `service`, `name`, `repo`, `branch` und `complete`. Ein Eintrag überlebt seinen Worktree, sodass eine behaltene Datenbank wieder angeboten werden kann, wenn der Branch zurückkommt. Yerd löscht nie eine Worktree-Datenbank, die hier nicht aufgeführt oder nicht `complete` ist. **Vom Daemon verwaltet** und weggelassen, solange es keine gibt.

## Schema-Versionierung und Migration {#schema-versioning-and-migration}

Jede Konfigurationsdatei **muss** einen Schlüssel `version = N` auf oberster Ebene haben: Er ist der einzige Auslöser für die Vorwärtsmigration. Die aktuelle Schema-Version ist `46`.

Beim Laden einer Datei entscheidet der Daemon anhand der gefundenen Version:

```text
found  > CURRENT (46)   →  error (UnsupportedVersion) - a newer Yerd wrote this file
found == CURRENT (46)   →  parse directly
found  < CURRENT (46)   →  walk forward migration steps, then parse
```

Eine Datei, die ein *neueres* Yerd geschrieben hat als das, das du gerade ausführst, wird abgelehnt statt falsch gelesen. Ältere Dateien werden Version für Version an Ort und Stelle vorwärts migriert, bevor die normale Wire-Deserialisierung und Prüfung laufen:

- **`v1 → v2`** ist eine reine Versionserhöhung: v2 hat nur die optionalen Schlüssel `web_subpath` (`[[linked]]`) und `web_root` (`[[overrides]]`) **hinzugefügt**, die ohne Angabe ihren Standard bekommen; eine v1-Datei braucht also keine strukturelle Umschreibung.
- **`v2 → v3`** ist die erste *strukturelle* Migration: Sie schreibt die alte Form von `[services]` (ein flaches Array `enabled = ["redis", ...]` von Bezeichnern) in Tabellen `[services.<id>]` pro Dienst um und übernimmt jede zuvor aktivierte ID als Instanz mit `enabled = true`.
- **`v3 → v4`** ist eine reine Versionserhöhung: v4 hat nur den optionalen Abschnitt `[mail]` **hinzugefügt**, der ohne Angabe seinen Standard bekommt; eine v3-Datei braucht also keine strukturelle Umschreibung. Die Erhöhung sorgt dafür, dass ein *älteres* Binary eine Datei mit `[mail]` sauber mit `UnsupportedVersion` ablehnt, statt an der unbekannten Tabelle zu scheitern.
- **`v4 → v5`** ist ebenfalls eine reine Versionserhöhung: v5 hat nur die optionale Tabelle `[dumps]` **hinzugefügt**, die ohne Angabe ihren Standard bekommt. Gleiche Begründung: Durch die Erhöhung lehnt ein älteres Binary eine Datei mit `[dumps]` sauber ab, statt über `deny_unknown_fields` zu stolpern.
- **`v5 → v6`** ist eine reine Versionserhöhung: v6 hat nur den Skalar `update_channel` auf oberster Ebene **hinzugefügt** (ohne Angabe `"stable"`).
- **`v6 → v7`** ist eine reine Versionserhöhung: v7 hat nur die Schlüssel `fallback_http` / `fallback_https` in `[ports]` **hinzugefügt** (Standard `8080` / `8443`).
- **`v7 → v8`** ist eine reine Versionserhöhung: v8 hat nur die optionale Tabelle `[tunnel]` **hinzugefügt**, die ohne Angabe leer ist. Gleiche Begründung: Durch die Erhöhung lehnt ein älteres Binary eine Datei mit `[tunnel]` sauber ab, statt über `deny_unknown_fields` zu stolpern.
- **`v8 → v9`** ist eine reine Versionserhöhung: v9 hat nur die optionale Tabelle `[groups]` **hinzugefügt**, die ohne Angabe leer ist. Gleiche Begründung: Durch die Erhöhung lehnt ein älteres Binary eine Datei mit `[groups]` sauber ab, statt über `deny_unknown_fields` zu stolpern.
- **`v9 → v10`** ist eine reine Versionserhöhung: v10 hat die optionale Registry `[php.extensions]` und die Schlüssel `wp_auto_login` / `wp_auto_login_user` (in `[[linked]]` und `[[overrides]]`, für die `WordPress`-Admin-Anmeldung per Klick) **hinzugefügt**, die alle ohne Angabe ihren Standard bekommen. Gleiche Begründung: Durch die Erhöhung lehnt ein älteres Binary eine Datei, die sie nutzt, sauber ab, statt über `deny_unknown_fields` zu stolpern.
- **`v10 → v11`** ist eine reine Versionserhöhung: v11 hat nur die optionale Tabelle `[domains]` (Domain-Sets pro Site) **hinzugefügt**, die ohne Angabe leer ist. Gleiche Begründung: Durch die Erhöhung lehnt ein älteres Binary eine Datei mit `[domains]` sauber ab, statt über `deny_unknown_fields` zu stolpern. Kein bestehender Schlüssel ändert sich, eine v10-Datei braucht also keine strukturelle Umschreibung.
- **`v11 → v12`** ist eine reine Versionserhöhung: v12 hat nur den Skalar `symlink_protection` auf oberster Ebene **hinzugefügt** (ohne Angabe `true`).
- **`v12 → v13`** ist eine reine Versionserhöhung: v13 hat nur den optionalen Schlüssel `front_controller` pro Site (in `[[linked]]` und `[[overrides]]`) **hinzugefügt**, der ohne Angabe automatisch bestimmt wird.
- **`v13 → v14`** ist eine reine Versionserhöhung: v14 hat nur das optionale Array `[[proxies]]` und die Tabelle `[proxy_rules]` (Reverse-Proxys und Pfadregeln pro Site) **hinzugefügt**, die beide ohne Angabe leer sind. Gleiche Begründung: Durch die Erhöhung lehnt ein älteres Binary eine Datei mit Proxys sauber ab, statt über `deny_unknown_fields` zu stolpern.
- **`v14 → v15`** ist die Überarbeitung der Dienste mit mehreren Instanzen: v15 hat das optionale Feld `site` pro Instanz und die Wire-IDs `"{type}:{site}"` (beides additiv) **hinzugefügt** und das Flag `enabled` tatsächlich über den automatischen Start beim Booten entscheiden lassen. Die Migration markiert jede bestehende Engine mit einer Instanz als `enabled = true`, damit bereits installierte Engines nach dem Upgrade weiter mit Yerd starten.
- **`v15 → v16`** ist eine reine Versionserhöhung: v16 hat nur die optionale Tabelle `[php.version_settings]` (Überschreibungen der globalen PHP-Einstellungen pro Version) **hinzugefügt**, die ohne Angabe leer ist.
- **`v16 → v17`** ist eine reine Versionserhöhung: v17 hat nur den Skalar `mcp_enabled` auf oberster Ebene **hinzugefügt** (ohne Angabe `false`).
- **`v17 → v18`** ist eine reine Versionserhöhung: v18 hat nur die optionale Tabelle `[php.directives]` (freie ini-Direktiven pro Version) **hinzugefügt**, die ohne Angabe leer ist.
- **`v18 → v19`** ist eine reine Versionserhöhung: v19 hat nur die Skalare `lan_enabled` und `lan_setup_port` auf oberster Ebene (LAN-Freigabe und ihr Port für die Einrichtung entfernter Geräte) **hinzugefügt**, ohne Angabe `false` / `7073`.
- **`v19 → v20`** ist eine reine Versionserhöhung: v20 hat nur die optionale Tabelle `[php.pool]` (FPM-Pool-Einstellungen pro Version) **hinzugefügt**, die ohne Angabe leer ist.
- **`v20 → v21`** ist eine reine Versionserhöhung: v21 hat nur die optionale Tabelle `[route_rules]` (Routing-Regeln pro Site nach Pfadpräfix) **hinzugefügt**, die ohne Angabe leer ist.
- **`v21 → v22`** ist eine reine Versionserhöhung: v22 hat nur die optionale Untertabelle `[services.<id>.overrides]` (freie Konfigurationsdirektiven der Engine) **hinzugefügt**, die ohne Angabe leer ist.
- **`v22 → v23`** ist eine reine Versionserhöhung: v23 hat nur die optionale Tabelle `[domains.proxy]` (Domain-Deltas für Host-Proxys) **hinzugefügt**, die ohne Angabe leer ist.
- **`v23 → v24`** ist eine reine Versionserhöhung: v24 hat nur die optionale Tabelle `[tunnel.passwords]` (Freigabepasswörter pro Site) **hinzugefügt**, die ohne Angabe leer ist.
- **`v24 → v25`** ist eine reine Versionserhöhung: v25 hat nur die optionale Tabelle `[response_headers]` (eigene Antwort-Header pro Site) **hinzugefügt**, die ohne Angabe leer ist.
- **`v25 → v26`** ist eine reine Versionserhöhung: v26 hat nur den optionalen Schlüssel `"ffi.enable"` in `[php.settings]` und `[php.version_settings."<version>"]` (den Schalter „FFI in Web-Anfragen erlauben“) **hinzugefügt**, der fehlt, solange er nicht gesetzt ist.
- **`v26 → v27`** ist eine reine Versionserhöhung: v27 hat nur die optionale Tabelle `[node]` (globaler Node-Standard) und `[node.sites]` (Node-Vorgaben pro Projekt) **hinzugefügt**, die ohne Angabe leer sind.
- **`v27 → v28`** ist eine reine Versionserhöhung: v28 hat nur die optionale Tabelle `[network]` (ausgehender Proxy) **hinzugefügt**, die ohne Angabe Systemerkennung nutzt.
- **`v28 → v29`** ist eine reine Versionserhöhung: v29 hat nur die optionale Tabelle `[php.xdebug]` (Einstellungen des mitgelieferten Xdebug pro Version) **hinzugefügt**, die ohne Angabe leer ist.
- **`v29 → v30`** ist eine reine Versionserhöhung: v30 hat nur die optionale Tabelle `[favourites]` (markierte Sites) **hinzugefügt**, die ohne Angabe leer ist.
- **`v30 → v31`** ist eine reine Versionserhöhung: v31 hat nur die optionale Map `[parked.claims]` (Namen ohne Suffix, die geparkte Ordner belegen) **hinzugefügt**, die ohne Angabe leer ist.
- **`v31 → v32`** ist eine reine Versionserhöhung: v32 hat nur `[tunnel] default_provider` und die optionale Tabelle `[tunnel.ngrok]` **hinzugefügt**, die beide ohne Angabe ihren Standard bekommen.
- **`v32 → v33`** ist eine reine Versionserhöhung: v33 hat nur die optionale Tabelle `[response_headers.proxy]` (Antwort-Header für Host-Proxys) **hinzugefügt**, die ohne Angabe leer ist.
- **`v33 → v34`** ist eine kleine *strukturelle* Migration: v34 hat die optionale Tabelle `[added]` (Zeitpunkte des Hinzufügens pro Site) **hinzugefügt**, und die Migration kopiert die Park-Roots nach `[added] baseline_pending`, damit der Daemon die bereits vorhandenen geparkten Sites als undatiert statt als kürzlich hinzugefügt erfasst.
- **`v34 → v35`** ist eine kleine *strukturelle* Migration: v35 hat die optionale Tabelle `[insights]` (aufzeichnende Sites und Schwellenwerte) **hinzugefügt** und `[dumps] enabled` zum globalen, standardmäßig aktiven Erfassungsschalter der Erweiterung gemacht. Die Migration setzt einmalig `[dumps] enabled = true` (und legt `[dumps]` an, falls es fehlt), denn ein älteres explizites `false` bedeutete „nirgends Dumps“, was v35 ausdrückt, indem alle Sites ohne Insights-Aufzeichnung bleiben.
- **`v35 → v36`** ist eine reine Versionserhöhung: v36 hat die optionale Tabelle `[site_processes]` (Definitionen bedarfsgesteuerter Prozesse pro Site) und die optionale Tabelle `[site_process_defaults]` (globale Standards dafür) **hinzugefügt**. Beide bekommen ohne Angabe ihren Standard.
- **`v36 → v37`** ist eine reine Versionserhöhung: v37 hat die optionale Tabelle `[laravel_rust]` (Ports von Laravel-Rust-Sites) **hinzugefügt**, die ohne Angabe leer ist.
- **`v37 → v38`** ist eine reine Versionserhöhung: v38 hat die optionale Tabelle `[laravel_go]` (Ports von Laravel-Go-Sites) **hinzugefügt**, die ohne Angabe leer ist.
- **`v38 → v39`** fügt `language = "en"` hinzu, wenn der Schlüssel fehlt: v39 hat den optionalen Skalar `language` auf oberster Ebene **hinzugefügt**, den eine neue Installation beim ersten Start des Daemons aus der Locale des OS übernimmt, während eine aktualisierte Installation auf Englisch bleibt.
- **`v39 → v40`** ist ein reiner Versionssprung: v40 hat den optionalen Skalar `db_snapshot_keep` auf oberster Ebene **hinzugefügt** (die Anzahl unbenannter Datenbank-Snapshots, die behalten werden), der ohne Wert 10 bedeutet.
- **`v40 → v41`** ist ein reiner Versionssprung: v41 hat die optionale Tabelle `[web_tools]` **hinzugefügt** (die Domain, unter der Adminer ausgeliefert wird), die ohne Wert leer ist.
- **`v41 → v42`** ist eine reine Versionserhöhung: v42 hat die optionale Tabelle `[lan_ports]` (der eigene LAN-Port jeder im LAN geöffneten Site) **hinzugefügt**, die ohne Angabe leer ist.
- **`v42 → v43`** ist eine reine Versionserhöhung: v43 hat `php` in einem `[[linked]]`-Eintrag **optional** gemacht, sodass eine Site ohne diesen Schlüssel `[php] default` folgt. Bestehende Einträge behalten ihr `php` und bleiben festgelegt.
- **`v43 → v44`** ist eine reine Versionserhöhung: v44 hat den optionalen Schlüssel `secondary_port` in einem `[services.<id>]`-Eintrag **hinzugefügt** (ClickHouses nativer Port), der ohne Angabe den Standard des Typs bedeutet.
- **`v44 → v45`** ist eine reine Versionserhöhung: v45 hat die optionale Tabelle `[external_apps]` **hinzugefügt** (bevorzugter Editor und bevorzugtes Terminal sowie Editoren pro Site), die ohne Angabe leer ist.
- **`v45 → v46`** ist eine reine Versionserhöhung: v46 hat Git-Worktrees **hinzugefügt**: die optionalen Schlüssel `worktree_location` und `scanned_repos` auf oberster Ebene, die Tabelle `[worktrees]` und das Array `[[worktree_databases]]`, die ohne Angabe alle ihren Standard haben.

Die Schema-Version auf der Festplatte ist bewusst von der Version des IPC-Protokolls entkoppelt; beide entwickeln sich unabhängig voneinander.

::: warning Downgrades werden abgelehnt, nicht falsch gelesen
Da spätere Versionen Formen geändert haben, die der Parser streng prüft (Schlüssel *in* `[[linked]]` / `[[overrides]]` in v2 und die ganze Form von `[services]` in v3), würde ein älterer Daemon beim Lesen einer neueren Datei scheitern. Das Versions-Routing macht daraus einen sauberen Fehler `UnsupportedVersion`: Es gibt keine automatische Rückwärtsmigration, aber der Fehler ist laut, statt den Zustand zu beschädigen. Unter [Config Schema History](/developer/config-schema-history#downgrading-in-practice) findest du die genauen manuellen Änderungen, um eine Datei Version für Version von Hand herabzustufen.
:::

::: tip Von Grund auf vorwärtskompatibel
Der Parser verträgt ältere Formen: Eine v1-Datei aus der Zeit vor `web_subpath`/`web_root` wird nach v2 migriert und lässt sich problemlos lesen (die neuen Felder bekommen ihren Standard). Neue optionale Felder kommen additiv hinzu, Upgrades machen deine bestehende Konfiguration also nicht kaputt.
:::

## Node-Vorgaben {#node-preferences}

Der optionale Abschnitt `[node]` speichert den globalen Standard. `[node.sites]`
speichert Vorgaben für verknüpfte und geparkte Projekte, geschlüsselt nach ihrem
kanonischen absoluten Projekt-Root. Mit `yerd node use` speichert der Daemon exakte
installierte Releases.

```toml
[node]
default = "24.2.0"

[node.sites]
"/srv/example" = "22.9.0"
```

Eine `.nvmrc` oder `.node-version` im Projekt hat Vorrang vor seiner gespeicherten
Vorgabe. Ohne Vorgabe gilt der globale Standard; eine alte Node-Installation mit nur
einer Version bleibt Standard, bis eine gespeichert wird. Gespeicherte Selektoren
müssen numerisch und Projektschlüssel absolut sein. Ein Wert darf ein unvollständiger
Selektor sein (`"22"` oder `"22.9"`), der bei der Nutzung zum höchsten passenden
installierten Release aufgelöst wird.

Das Deinstallieren eines Releases (Node-Seite der Desktop-App oder `yerd node uninstall`)
entfernt jede Vorgabe, die nur zu diesem Release aufgelöst wird, und verweigert,
solange andere übrig bleiben, das Entfernen eines Releases, wenn `default` danach zu
nichts mehr aufgelöst würde. `yerd node unset --site <name>` entfernt die Vorgabe
einer Site. `yerd uninstall tool node` entfernt alle Releases und leert sowohl
`default` als auch ganz `[node.sites]`. Ein Update ersetzt die älteren Patches dieser
Major-Version: `default` und Vorgaben, die nur zu einem entfernten Patch aufgelöst
würden, wandern zum neuen Patch, andere Selektoren bleiben. Der erste Start nach einem
Upgrade behält von jeder Major-Version nur den neuesten installierten Patch, entfernt
alle älteren parallel installierten Patches und lässt `default` und Vorgaben, die einen
entfernten Patch nannten, auf den behaltenen zeigen. Ein einfaches
`yerd install tool node` setzt `default` nur, wenn noch keiner existiert. Siehe
[Node-Auflösung](./cli/exec#node-resolution).

## Atomares Speichern {#atomic-saves}

Speichern ist atomar. Der Daemon serialisiert die Konfiguration, schreibt sie in eine temporäre Datei im selben Verzeichnis und benennt sie dann per `rename` über `yerd.toml` um. Da die temporäre Datei auf demselben Dateisystem wie das Ziel liegt, ist das Umbenennen unter Unix atomar: Ein Leser sieht nie eine halb geschriebene Datei, und ein Absturz mitten im Speichern lässt die vorherige Konfiguration unberührt. Bei einem Fehler wird die temporäre Datei automatisch aufgeräumt, es bleiben also keine verwaisten Dateien zurück.

Unter Unix wird die Datei mit Modus `0600` angelegt (Lesen/Schreiben nur für den Eigentümer): Der Daemon ist der einzige vorgesehene Schreiber. Fehlende übergeordnete Verzeichnisse werden bei Bedarf angelegt.

::: info Abwägung bei der Dauerhaftigkeit
Yerd führt nach dem Speichern kein `fsync` für die Datei oder ihr übergeordnetes Verzeichnis aus. Bei einer reinen Entwickler-Konfigurationsdatei wiegen die Kosten für die Portabilität schwerer als der Gewinn an Dauerhaftigkeit, daher wird ein Verlust bei plötzlichem Stromausfall bewusst in Kauf genommen.
:::

## Ein vollständiges kommentiertes Beispiel {#a-complete-annotated-example}

Dies ist eine gültige `yerd.toml` mit den Kernfeldern (die neueren optionalen Tabellen findest du in den Abschnitten oben: `update_channel`, `[tunnel]`, `[groups]`, `[php.extensions]`, `[php.pool]`, `[domains]`, `[[proxies]]`, `[proxy_rules]`, `[route_rules]`, `[response_headers]`, `[services.<id>.overrides]`, `wp_auto_login`; sie sind hier der Kürze halber weggelassen):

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

## Verwandte Seiten {#related-pages}

- [Sites](../guide/sites): Parken und Verknüpfen erklärt
- [PHP-Versionen](../guide/php-versions): installierte Versionen und PHP pro Site verwalten
- [HTTPS und Zertifikate](../guide/https): was `secure` einschaltet
- [DNS und .test-Domains](../guide/dns): wie `tld` und `dns_port` genutzt werden
- [CLI-Referenz](./cli/): die Befehle, die diese Datei für dich bearbeiten
- [Crate yerd-config](/developer/crates/yerd-config): die Implementierung hinter diesem Schema
