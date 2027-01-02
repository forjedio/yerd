# Projektdatei-Referenz (.yerd.toml) {#project-file-reference-yerd-toml}

`.yerd.toml` ist die committete Datei pro Projekt, die [`yerd init`](./cli/init)
und die Desktop-App lesen. Sie liegt im Stammverzeichnis des Projekts (dem
Ordner, den du verknüpfst, nicht in seinem Web-Root `public/`). Diese Seite
listet jeden Schlüssel und jede Regel auf; die
[Anleitung zur Projektdatei](../guide/project-file) erklärt den Ablauf.

::: tip Nicht dasselbe wie `yerd.toml`
[`yerd.toml`](./configuration) ist Yerds eigener Zustand pro Benutzer und gehört
dem Daemon. `.yerd.toml` ist eine kleine Projektdatei, die du committest. Beim
Anwenden wird in den Zustand der Site in `yerd.toml` geschrieben; Anfragen
werden immer aus `yerd.toml` bedient, nie aus der Projektdatei.
:::

## Beispiel {#example}

```toml
# Yerd project file. Commit it, then teammates run `yerd init`.
# Reference: https://yerd.app/reference/project-file

name = "acme"
php = "8.4"
secure = true
node = "22"
domains = ["*.acme", "admin.acme"]
extensions = ["imagick", "redis"]

[headers]
Access-Control-Allow-Origin = "*"

[proxy_rules]
"/app" = "http://127.0.0.1:3000"

[services]
mysql = "8.4"
redis = "*"

[[processes]]
name = "vite"
command = "npm run dev"
ready = { file = "public/hot" }
```

## Felder {#fields}

Jeder Schlüssel ist optional. Eine leere Datei ist gültig und verknüpft den
Ordner unter seinem Ordnernamen.

| Schlüssel | Typ | Validierung | Beim Anwenden | In der lokalen Datei gespeichert von |
| --- | --- | --- | --- | --- |
| `name` | String | Ein [Site-Name](../guide/sites#site-name-rules). Er wird wie der Name eines geparkten Ordners normalisiert (Kleinbuchstaben, andere Zeichen werden zu Bindestrichen), und ein Name, von dem nichts Gültiges übrig bleibt, wird abgelehnt. | Verknüpft einen neuen Ordner unter diesem Namen; fehlt er, gilt der Ordnername. Ein geparkter Ordner mit anderem Namen wird unter diesem verknüpft. Ein bereits unter anderem Namen verknüpfter Ordner bleibt, wie er ist, mit einer Warnung. | Nie. Er lässt sich nicht lokal setzen; der Export füllt ihn nur, wenn er fehlt. |
| `php` | String | Eine PHP-Version, `"major.minor"` (zum Beispiel `"8.3"`). | Installiert die Version, falls sie fehlt (keine Legacy-Versionen), und setzt sie dann für die Site. Fehlt der Schlüssel, bleibt die PHP-Version der Site unverändert. | `yerd use` |
| `secure` | Boolean | | Schaltet HTTPS ein oder aus. Fehlt der Schlüssel, bleibt es, wie es ist. | `yerd secure` / `yerd unsecure` |
| `node` | String | Ein Node-Selektor: eine Major-Version (`"22"`), eine Minor- oder vollständige Version (`"22.12.0"`), `"node"` (neueste), `"lts/*"` oder `"lts/<codename>"`. | Installiert ein passendes Release, falls keines installiert ist, und speichert es dann als Node-Vorgabe der Site. Fehlt der Schlüssel, verwaltet Yerd Node für das Projekt nicht. | `yerd node use <v> --site` setzt ihn; `yerd node unset --site` entfernt ihn. |
| `domains` | Array von Strings | Domains **ohne die TLD**: `"admin.acme"`, `"*.acme"`, `"acme-api"`. Duplikate werden verworfen. Eine Domain, die auf deine TLD endet (`"admin.acme.test"`), wird abgelehnt, bevor irgendetwas angewendet wird. | Jede wird der Site mit angehängter TLD hinzugefügt. Eine Domain, die eine andere Site ausliefert, ergibt eine Warnung. | `yerd domain add` / `remove` / `reset`; `yerd domain primary` fügt eine neue Domain hinzu (welche primär ist, wird nicht gespeichert) |
| `extensions` | Array von Strings | PHP-Modulnamen aus Kleinbuchstaben, Ziffern und `_`. Duplikate werden verworfen. | Nur geprüft, gegen die PHP-Version der Site. Eine fehlende Erweiterung ergibt eine Warnung. | Wird nicht gespeichert. |
| `[headers]` | Tabelle, Name = Wert | Jeder muss ein gültiger [Antwort-Header](./cli/headers#validation) sein; zwei Namen, die sich nur in der Groß-/Kleinschreibung unterscheiden, werden abgelehnt. | Jeder wird für die Site gesetzt und ersetzt einen gleichnamigen Header. | `yerd header set` / `remove` |
| `[proxy_rules]` | Tabelle, Pfadpräfix = URL | Ein Pfadpräfix, das mit `/` beginnt, und ein `http://`- oder `https://`-Upstream, wie bei [`yerd proxy add`](./cli/proxies). Zwei Regeln können kein Präfix teilen. | Jede wird hinzugefügt; ein Präfix, das die Site bereits mit einem anderen Upstream hat, wird umgeleitet. | `yerd proxy add` / `edit` / `remove` auf einer Pfadregel |
| `[services]` | Tabelle, Engine = Version | Die Engine ist eine von `mysql`, `mariadb`, `postgres`, `mongodb`, `clickhouse`, `redis`, `meilisearch`, `elasticsearch`. Die Version ist `"*"` oder ein Präfix mit Punkten wie `"8.4"`. | Siehe [Dienstversionen](#service-versions). | Wird nicht gespeichert. |
| `idle_timeout` | Integer | Minuten, mindestens 1. | Setzt das Leerlauf-Timeout der [Prozesse](../guide/site-processes) der Site. Fehlt der Schlüssel, bleibt es unverändert. | `yerd processes settings --idle-timeout <MINUTES>` setzt ihn; `--idle-timeout default` entfernt ihn. |
| `[[processes]]` | Array von Tabellen | Siehe [Prozesse](#processes). | Fügt jeden Prozess hinzu oder aktualisiert ihn, nachdem du die Befehle bestätigt hast, und ordnet sie dann in der Reihenfolge der Datei, da `run`-Prozesse in dieser Reihenfolge laufen. Prozesse der Site, die nicht in der Datei stehen, bleiben unverändert und kommen danach. | Werden nicht gespeichert. Der Export behält die Prozesse, die die Datei bereits angibt, und fügt die der Site nicht hinzu. |
| `[worktrees]` | Tabelle | Siehe [Worktrees](#worktrees). | Wird nicht angewendet. Yerd liest sie aus dem Haupt-Checkout, wenn es einen Git-Worktree des Projekts einrichtet. | Wird nicht gespeichert. |

Die letzte Spalte nennt die Befehle (oder dieselbe Änderung in der Desktop-App),
die den Schlüssel in [`.yerd.local.toml`](#local-overrides) speichern. Die
`.yerd.toml` selbst ändern sie nie.

Jeder andere Schlüssel ist ein Fehler, der diesen Schlüssel nennt, sodass ein
Tippfehler wie `phpp` laut fehlschlägt, statt ignoriert zu werden. Es gibt
keinen Schlüssel für eine Schema-Version.

### Dienstversionen {#service-versions}

Eine Version wird **Teil für Teil** mit den exakten veröffentlichten
Bezeichnungen (`8.4.9`, `17.10`) abgeglichen:

| Wert | Passt auf | Passt nicht auf |
| --- | --- | --- |
| `"8.4"` | `8.4.0`, `8.4.9` | `8.40.1`, `8.3.2` |
| `"8"` | `8.0.2`, `8.4.9` | `9.0.0` |
| `"*"` | alles | |

Beim Anwenden gilt für jeden Dienst:

- eine passende Version ist installiert: Sie wird gestartet, wenn sie nicht
  läuft;
- nichts ist installiert: Die neueste verfügbare Version, die auf den Wert
  passt, wird installiert und gestartet;
- nur nicht passende Versionen sind installiert: eine Warnung mit dem Befehl
  `yerd service change-version <engine> <version>`, und nichts ändert sich;
- der Dienst ist auf eine Version eingestellt, die nicht passt: dieselbe
  Warnung, auch wenn eine passende Version ebenfalls auf der Festplatte liegt
  (es zählt nur die Version, die er ausführt);
- nichts ist installiert und keine verfügbare Version passt: Der Eintrag
  schlägt fehl.

Bei MongoDB sind nur die aktuellen Patches jeder Release-Linie verfügbar (siehe
[MongoDB](../guide/services#mongodb)). Pinne daher eine Major- oder
Minor-Version (`"8"`, `"8.0"`), die zur neuesten passenden Version aufgelöst
wird, statt eines vollständigen Patches, der sich nicht mehr neu installieren
lässt, sobald MongoDB den nächsten veröffentlicht. Eine bereits installierte
passende Version erfüllt den Pin weiterhin, weil installierte Versionen vor dem
Feed geprüft werden. Die Installation von MongoDB fügt der Ausgabe des Anwendens seinen SSPL-Lizenzhinweis hinzu.

Auch ClickHouse bietet nur den neuesten Patch jeder Release-Linie an, die es
listet (siehe [ClickHouse](../guide/services#clickhouse-versions)), daher pinne
eine Release-Linie wie `clickhouse = "26.8"`.

Elasticsearch bietet nur das neueste veröffentlichte 9.x und 8.19.x an (siehe
[Elasticsearch](../guide/services#elasticsearch-versions)), daher pinne eine
Hauptversion oder die Linie 8.19: `elasticsearch = "9"` oder
`elasticsearch = "8.19"`. Die Installation von Elasticsearch fügt der Ausgabe
des Anwendens ihren Hinweis zur Elastic License 2.0 hinzu.

### Prozesse {#processes}

Jede `[[processes]]`-Tabelle ist ein [Site-Prozess](../guide/site-processes),
mit denselben Feldern wie [`yerd processes add`](./cli/processes#add-and-edit):

| Schlüssel | Typ | Pflicht | Bedeutung |
| --- | --- | --- | --- |
| `name` | String | ja | `[a-z0-9][a-z0-9_-]*`, höchstens 32 Zeichen, eindeutig in der Datei. |
| `command` | String | ja | Die Befehlszeile, ausgeführt über die Login-Shell des Benutzers. |
| `cwd` | String | | Arbeitsverzeichnis relativ zum Projektstamm. Muss darin bleiben. |
| `kind` | String | | `"daemon"` (Standard) oder `"run"`. |
| `mode` | String | | `"on_request"` (Standard), `"always"` oder `"manual"`. |
| `ready` | Inline-Tabelle | | `{ tcp = 5173 }`, `{ file = "public/hot" }` oder `{ delay = 5 }`. Fehlt er, heißt das: läuft nach der globalen Lebendprüfung noch. |
| `stop_signal` | String | | `"term"` (Standard), `"int"` oder `"quit"`. |
| `stop_grace` | Integer | | Sekunden zwischen dem Stoppsignal und einem erzwungenen Beenden. Fehlt er, gilt der globale Standard. |

```toml
idle_timeout = 30

[[processes]]
name = "migrate"
command = "php artisan migrate --force"
kind = "run"

[[processes]]
name = "horizon"
command = "php artisan horizon"
stop_grace = 70
```

Jeder andere Schlüssel in einer Prozesstabelle ist ein Fehler.

**Bestätigung.** Die Prozesse einer Projektdatei sind Befehle, die auf dem
Rechner dessen laufen, der sie anwendet, daher werden sie nie stillschweigend
importiert. `yerd init` gibt jeden Prozess vollständig aus (Name, Art, Modus,
Arbeitsverzeichnis und den ganzen Befehl) und fragt zuerst; die Desktop-App
zeigt dieselbe Liste. Yerd speichert einen Digest des Blocks, den du bestätigt
hast, sodass ein späteres Anwenden derselben Prozesse nicht erneut fragt, und
jede Änderung daran (ein Befehl, eine Option, die Reihenfolge) fragt erneut.
Lehnst du ab oder führst `yerd init` ohne Terminal aus, wird der Rest der Datei
angewendet und die Prozesse werden mit einer Warnung übersprungen.

### Worktrees {#worktrees}

`[worktrees]` legt fest, was ein neuer Git-Worktree des Projekts außer seinem
eigenen Checkout bekommt. Yerd liest die Tabelle nur aus der `.yerd.toml` des
Haupt-Checkouts.

```toml
[worktrees]
include = ["auth.json", "storage/keys"]

[worktrees.env]
SESSION_DOMAIN = ".{{domain}}"
```

| Schlüssel | Typ | Validierung | Bedeutung |
| --- | --- | --- | --- |
| `include` | Array von Strings | Pfade relativ zum Projektstamm, die darin bleiben, und nicht `.git`, `vendor` oder `node_modules`. | Von Git ignorierte Dateien und Ordner, die aus dem Haupt-Checkout kopiert werden. |
| `[worktrees.env]` | Tabelle, Variable = Wert | Ein gültiger Variablenname und ein einzeiliger Wert ohne andere Platzhalter als die unten. | Werte, die in die `.env` des Worktrees geschrieben werden. |

Werte können diese Platzhalter verwenden, hier für den Branch `feature/a` von
`shop.test`:

| Platzhalter | Wird zu | Beispiel |
| --- | --- | --- |
| <code v-pre>{{domain}}</code> | Die Domain des Worktrees. | `feature-a.shop.test` |
| <code v-pre>{{scheme}}</code> | `http` oder `https`. | `https` |
| <code v-pre>{{branch}}</code> | Der Branch, wie er in der Domain steht. | `feature-a` |
| <code v-pre>{{parent}}</code> | Der Name der Hauptsite. | `shop` |
| <code v-pre>{{site}}</code> | Die Domain des Worktrees mit `_` zwischen ihren Teilen, sicher in einem Datenbanknamen. | `feature_a_shop_test` |

Eine `.yerd.toml` in einem Worktree gilt dort ebenfalls, außer für `name`,
`domains` und `processes`, die zur Hauptsite gehören.

### Erweiterungen {#extensions}

Modulnamen werden ohne Beachtung der Groß-/Kleinschreibung verglichen, mit
Leerzeichen als `_` und ohne ein führendes `zend_`, sodass `opcache` auf PHPs
`Zend OPcache` passt. Eine Erweiterung gilt als verfügbar, wenn sie in den
PHP-Build der Site einkompiliert ist, eine für diese Version registrierte
[eigene Erweiterung](./cli/php) ist, `xdebug` mit für diese Version
eingeschaltetem Xdebug ist oder `pcov` mit Yerds mitgeliefertem pcov für diese
Version ist. pcov gibt es nur für die CLI: Es wird über die Befehle `phpcover` /
`php<version>cover` geladen, nicht in `php` oder PHP-FPM, und das Anwenden
weist darauf hin. Auf anderem Weg geladene Erweiterungen (eine `extension=`-Zeile,
die du selbst in eine `php.ini` eingetragen hast) werden nicht erkannt, weil
die Prüfung PHP ohne ini-Dateien ausführt. Ansonsten warnt das Anwenden mit der
Lösung: `yerd xdebug on <version>` für `xdebug` oder `yerd php ext add <version> <path-to.so>`.

## Lokale Einstellungen {#local-overrides}

`.yerd.local.toml` im selben Ordner enthält, was auf diesem Rechner von
`.yerd.toml` abweicht. Yerd legt sie an, wenn du die Site änderst und das Projekt
bereits eine `.yerd.toml` hat, und du kannst sie von Hand bearbeiten. Halte sie
aus der Versionsverwaltung heraus: Trag `.yerd.local.toml` in deine `.gitignore`
ein.

Dieses Beispiel zeigt jeden Schlüssel. Eine echte Datei enthält nur, was abweicht,
und nie `php` und `removed.php` zugleich:

```toml
# Yerd local overrides for this machine. Add .yerd.local.toml to .gitignore; do not commit it.
# These win over .yerd.toml. Reference: https://yerd.app/reference/project-file#local-overrides

db_isolated = true

php = "8.3"
secure = false
node = "20"
domains = ["api.acme"]
idle_timeout = 60

[headers]
X-Debug = "1"

[proxy_rules]
"/app" = "http://127.0.0.1:4000"

[removed]
php = true
node = true
domains = ["admin.acme"]
idle_timeout = true
headers = ["X-Frame-Options"]
proxy_rules = ["/ws"]
```

Für die Werte gelten dieselbe Syntax und Validierung wie in `.yerd.toml`. Beim
Anwenden des Projekts werden beide Dateien zusammengeführt, ausgehend von
`.yerd.toml`:

| Schlüssel | In der lokalen Datei gesetzt | Nur unter `[removed]` aufgeführt |
| --- | --- | --- |
| `php`, `node`, `idle_timeout` | Der lokale Wert gilt. | Wird ignoriert, das Anwenden lässt den Wert der Site also unverändert. |
| `secure` | Der lokale Wert gilt. | Kann nicht entfernt werden. |
| `domains` | Werden zu den committeten Domains hinzugefügt. | Werden ausgelassen. |
| `db_isolated` | Der Checkout ist ein Git-Worktree mit eigener Datenbank. Yerd schreibt das; setze es nicht von Hand. | Kann nicht entfernt werden. |
| `[headers]` | Werden hinzugefügt oder ersetzen den committeten Header dieses Namens (ohne Beachtung der Groß-/Kleinschreibung). | Werden ausgelassen. |
| `[proxy_rules]` | Werden hinzugefügt oder ersetzen die committete Regel für dieses Präfix. | Werden ausgelassen. |

- Ein Eintrag, der sowohl gesetzt als auch unter `[removed]` aufgeführt ist, gilt
  als gesetzt.
- Ein Eintrag unter `[removed]`, der zu nichts in `.yerd.toml` passt, hat keine
  Wirkung und bleibt stehen. Er gilt also weiterhin, wenn das Entfernte
  zurückkommt, zum Beispiel beim Wechsel des Branches.
- Ein Eintrag unter `[removed]` verhindert, dass das Anwenden ihn hinzufügt. Von
  einer Site, die ihn bereits hat, entfernt er ihn nicht.

Jeder andere Schlüssel ist ein Fehler, der diesen Schlüssel nennt, sowohl auf der
obersten Ebene als auch unter `[removed]`. Das gilt auch für `name`, `extensions`,
`services`, `processes` und `worktrees`, die nur `.yerd.toml` setzen kann. Die
lokale Datei kann daher keinen [Prozess](#processes) hinzufügen oder ändern, und
sie wirkt sich nicht auf die Bestätigung aus.

Eine `.yerd.local.toml` ohne `.yerd.toml` bewirkt nichts: `yerd init` behandelt
den Ordner, als hätte er keine Projektdatei.

## Wie Yerd die Dateien schreibt {#how-yerd-writes-the-files}

Yerd schreibt `.yerd.toml` nur, wenn du es verlangst: wenn der Assistent von
`yerd init` oder ein [Import](../guide/importing-from-other-tools) sie erstellt,
und wenn du eine Site mit [`yerd init --export`](./cli/init#exporting-a-site) oder
aus der Desktop-App exportierst. Jeder Schreibvorgang erzeugt die ganze Datei auf
dieselbe Weise:

- der zweizeilige Kopfkommentar;
- `name`, `php`, `secure`, `node`, `domains`, `extensions`, `idle_timeout`, in
  dieser Reihenfolge;
- dann die Tabellen `[headers]`, `[proxy_rules]`, `[services]` und `[worktrees]`
  und zuletzt die `[[processes]]`-Tabellen in ihrer angegebenen Reihenfolge;
- Arrays und Tabellenschlüssel sortiert, leere Schlüssel und Tabellen
  weggelassen.

`.yerd.local.toml` wird genauso erzeugt, mit einem eigenen Kopfkommentar und
`[removed]` am Ende. Yerd schreibt sie, wenn eine Änderung an einer Site ihren
geparsten Inhalt ändert, und nur, wenn eine `.yerd.toml` existiert. Eine Änderung,
die alles auf die committeten Werte zurücksetzt, lässt eine vorhandene lokale
Datei nur mit ihrem Kopfkommentar zurück. Der Export löscht die lokale Datei,
sobald `.yerd.toml` geschrieben ist.

Eigene Kommentare und Formatierung bleiben in keiner der beiden Dateien erhalten.
Die Dateien werden atomar geschrieben (eine temporäre Datei im selben Ordner, dann
ein Umbenennen) mit Modus `0644`.

## Abgelehnte Dateien {#refused-files}

Yerd liest und schreibt keine `.yerd.toml` oder `.yerd.local.toml`, die:

- ein Symlink oder etwas anderes als eine reguläre Datei ist;
- größer als 64 KiB ist;
- sich nicht parsen oder validieren lässt.

`yerd init` und die Desktop-App melden eine solche Datei mit dem Grund als
ungültig. Eine abgelehnte `.yerd.local.toml` stoppt sowohl das Anwenden als auch
den Export, bevor irgendetwas geändert wird, und solange eine der beiden Dateien
abgelehnt wird, werden Änderungen an der Site nicht in der lokalen Datei
gespeichert.

## Siehe auch {#see-also}

- [Anleitung zur Projektdatei](../guide/project-file) – Ablauf, lokale Änderungen und Einschränkungen.
- [`yerd init`](./cli/init) – der Befehl.
- [Konfigurationsreferenz](./configuration) – Yerds eigene `yerd.toml`.
