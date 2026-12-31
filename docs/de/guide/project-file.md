# Projektdatei (.yerd.toml) {#project-file-yerd-toml}

Eine `.yerd.toml` im Stammverzeichnis eines Projekts beschreibt, wie Yerd das
Projekt bereitstellen soll: Site-Name, PHP-Version, HTTPS, eine optionale
Node-Version, zusätzliche Domains, Antwort-Header, Pfad-Proxy-Regeln, die
benötigten Dienste und die erwarteten PHP-Erweiterungen. Committe sie, und
deine Teamkollegen bekommen mit zwei Befehlen eine funktionierende Site:

```sh
git clone git@github.com:acme/shop.git && cd shop
yerd init
```

`yerd init` liest die Datei, verknüpft den Ordner, installiert die angeforderten
PHP- und Node-Versionen, falls sie fehlen, installiert und startet die Dienste
und meldet dabei jeden einzelnen Punkt. Ein erneuter Aufruf ändert nichts, was
bereits passt.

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
```

Jeder Schlüssel ist optional. In der [`.yerd.toml`-Referenz](../reference/project-file)
findest du jedes Feld, seine Validierung und wie es geschrieben wird.

::: tip `.yerd.toml` ist nicht `yerd.toml`
[`yerd.toml`](../reference/configuration) ist Yerds eigene Zustandsdatei pro
Benutzer, die dem Daemon gehört. `.yerd.toml` (mit dem führenden Punkt) ist eine
kleine Datei, die du in einem Projekt committest. Yerd liest sie nur, wenn du
sie anwendest; beim Beantworten von Anfragen wird sie nie herangezogen.
:::

## Eine Datei erstellen {#creating-one}

Führe `yerd init` in einem Projektordner ohne `.yerd.toml` aus. Ein kurzer
Assistent fragt nach Site-Name, PHP-Version, HTTPS, Node-Version, Diensten,
zusätzlichen Domains und benötigten PHP-Erweiterungen, jeweils vorbelegt mit
den Werten der Site, die den Ordner bereits bereitstellt (oder bei einer neuen
Site mit dem Ordnernamen und deiner Standard-PHP-Version). Danach zeigt er die
Datei, die er schreiben wird, und fragt vor dem Schreiben nach:

```text
$ yerd init
Site name [shop]:
PHP version [8.4]:
Serve over HTTPS? [y/N]: y
Node version (blank = not managed, `none` clears): 22
Services (comma list of engine[@version], e.g. mysql@8.4, redis): mysql@8.4, redis
Extra domains without the TLD (comma list, e.g. admin.acme, *.acme): admin.shop
Required PHP extensions (comma list, e.g. redis, imagick): redis

# Yerd project file. Commit it, then teammates run `yerd init`.
...
Write .yerd.toml and apply it? [Y/n]:
```

Vorhandene Antwort-Header und Pfad-Proxy-Regeln sowie das Leerlauf-Timeout der
Site werden ohne Nachfrage in die Datei übernommen. Der Daemon schreibt die
Datei und wendet sie sofort an. Der Assistent braucht ein Terminal: Ohne
Terminal (oder mit `--json`) endet `yerd init` in einem Ordner ohne Datei mit
einem Bedienungsfehler.

Um die Datei ohne Rückfragen aus den aktuellen Einstellungen einer Site zu
schreiben, führe `yerd init --export` aus oder nutze **Nach .yerd.toml
exportieren** in der Desktop-App (siehe [unten](#sharing-your-changes)).

## Eine Datei anwenden {#applying-one}

Liegt eine `.yerd.toml` vor, wendet `yerd init` sie zusammen mit deinen
[lokalen Änderungen](#local-changes) an, falls es welche gibt, und gibt pro Punkt
eine Zeile aus. Die einzige Frage betrifft die
[`[[processes]]`](./site-processes#sharing-processes-with-your-team) der Datei,
und auch nur dann, wenn sie Befehle enthalten, die du noch nicht freigegeben
hast:

```text
$ yerd init
Applying /Users/me/Code/shop/.yerd.toml
applied: linked shop
installed: PHP 8.4
applied: PHP 8.4
applied: HTTPS on
applied: domain admin.shop.test
installed: Node 22
applied: Node 22
installed: mysql 8.4.9
unchanged: redis *
unchanged: extension redis
done: 8 applied, 2 unchanged, 0 warning(s), 0 failed
```

Jede Zeile beginnt mit dem, was passiert ist: `applied:`, `installed:`,
`started:`, `unchanged:`, `warning:` oder `failed:`. Der Job läuft im Daemon,
daher wenden Desktop-App und CLI eine Datei identisch an.

Was beim Anwenden passiert, in dieser Reihenfolge:

1. **Site.** Ein Ordner, der noch keine Site ist, wird unter `name` verknüpft
   (oder unter dem Ordnernamen, wenn `name` fehlt, dieselbe Regel wie bei
   `yerd link`). Ein bereits verknüpfter Ordner behält seinen Namen. Ein
   geparkter Ordner, dessen Name von `name` abweicht, wird unter `name`
   verknüpft; seine PHP-Version und HTTPS-Einstellung aus dem Parken werden
   übernommen, sofern die Datei sie nicht setzt, ebenso ein von Hand gesetzter
   Web-Root (sonst erkennt die verknüpfte Site ihn automatisch).
2. **PHP, HTTPS, Domains, Header und Pfadregeln.** Jeder angegebene Wert wird
   für die Site gesetzt. An Domains wird deine TLD angehängt, aus `admin.acme`
   wird also `admin.acme.test`. Eine Pfadregel, deren Präfix die Site bereits
   mit einem anderen Upstream hat, wird umgestellt.
3. **Node.** Der `node`-Selektor wird zur gespeicherten Node-Präferenz der Site.
4. **Prozesse.** Jeder `[[processes]]`-Eintrag wird der Site hinzugefügt oder
   ersetzt den gleichnamigen Prozess; danach werden die Prozesse der Site in die
   Reihenfolge der Datei gebracht (lokal hinzugefügte kommen danach), und
   `idle_timeout` wird gesetzt. Da es sich um Befehle handelt, die auf deinem
   Rechner laufen, zeigt das Anwenden zuerst jeden vollständig an und fragt
   nach; siehe [Site-Prozesse](./site-processes#sharing-processes-with-your-team).
5. **Dienste.** Jeder Dienst wird bei Bedarf installiert und gestartet.
6. **Erweiterungen.** Jede Erweiterung wird gegen die PHP-Version der Site
   geprüft.

Das Anwenden **ergänzt und aktualisiert** nur. Was in der Datei fehlt, wird
nicht entfernt: Eine lokal hinzugefügte Domain, ein Header oder eine Pfadregel
bleibt erhalten.

### Installationen {#installs}

Das Anwenden installiert, was die Datei braucht und dir noch fehlt: eine
PHP-Version, ein zu `node` passendes Node-Release und Dienst-Engines. Jede
Installation erhält eine eigene `installed:`-Zeile und findet nur statt, wenn
du `yerd init` ausführst oder die Datei aus der App anwendest. Ältere
PHP-Versionen (vor 8.2) werden so nie installiert: Dieser Punkt schlägt fehl und
nennt den Befehl `yerd install php <version> --legacy`, den du zuerst ausführen
musst.

### Warnungen und Fehler {#warnings-and-failures}

Das Anwenden überschreibt nie etwas, das woanders hingehört. Solche Fälle werden
als `warning:`-Zeilen gemeldet, und der Job ist trotzdem erfolgreich:

- eine Domain, die bereits eine andere Site bedient (`...; skipped`);
- ein Ordner, der unter einem anderen Namen als `name` verknüpft ist;
- ein Dienst, der nur in einer Version außerhalb der angegebenen installiert ist
  (mit dem Befehl `yerd service change-version` zum Wechseln);
- eine benötigte Erweiterung, die nicht verfügbar ist (mit dem Befehl
  `yerd xdebug on` oder `yerd php ext add` zur Behebung);
- eine `.nvmrc` oder `.node-version`, die eine andere Node-Version festlegt.

Eine `failed:`-Zeile ist ein Punkt, der nicht angewendet werden konnte, etwa ein
Download, der offline fehlgeschlagen ist, oder eine nicht installierte ältere
PHP-Version. Die übrigen Punkte laufen trotzdem, die Site bleibt verknüpft, und
der Job endet als fehlgeschlagen mit „N Element(e) konnten nicht angewendet
werden“. `yerd init` endet dann mit `1`. Behebe die Ursache und führe
`yerd init` erneut aus.

## Dienste und Versionspräfixe {#services-and-version-prefixes}

Der Wert eines Dienstes ist ein Versions-**Präfix**, das Teil für Teil
verglichen wird: `"8.4"` passt zu `8.4.9`, aber nicht zu `8.40.1`, `"8"` passt
zu jedem `8.x` und `"*"` zu jeder Version.

- Eine passende Version ist installiert: Sie wird gestartet, falls sie nicht
  läuft.
- Nichts ist installiert: Die neueste verfügbare Version, die zum Präfix passt,
  wird installiert und gestartet.
- Nur andere Versionen sind installiert, oder der Dienst ist auf eine
  nicht passende Version eingestellt: eine Warnung, und es wird nichts
  umgestellt.

Die Engines sind `mysql`, `mariadb`, `postgres`, `mongodb`, `clickhouse`,
`redis`, `meilisearch` und `elasticsearch`. Lege `mongodb` auf eine Haupt- oder Nebenversion fest
(`mongodb = "8"`): MongoDB bietet nur den aktuellen Patch jeder Release-Linie
an, daher lässt sich ein vollständiger Patch nicht mehr neu installieren, sobald
der nächste erscheint. Eine bereits installierte passende Version erfüllt die
Vorgabe weiterhin, da installierte Versionen zuerst geprüft werden. Lege
`clickhouse` auf eine Release-Linie fest (`clickhouse = "26.8"`): ClickHouse
bietet nur den neuesten Patch jeder Linie an, die es listet. Lege
`elasticsearch` auf eine Hauptversion oder die Linie 8.19 fest
(`elasticsearch = "9"` oder `"8.19"`): Elasticsearch bietet nur das neueste
veröffentlichte 9.x und 8.19.x an. Das Anwenden
legt keine Datenbanken an; nutze dafür [`yerd db create`](../reference/cli/db).

## Lokale Änderungen {#local-changes}

`.yerd.toml` enthält, was das Team gemeinsam nutzt. Sobald ein Projekt eine hat,
lassen Änderungen an der Site über die üblichen Befehle oder in der Desktop-App
diese Datei unberührt und werden daneben in `.yerd.local.toml` gespeichert:

| Änderung | In `.yerd.local.toml` gespeichert als |
| --- | --- |
| `yerd use`, die PHP-Auswahl | `php` |
| `yerd secure` / `unsecure`, der HTTPS-Schalter | `secure` |
| `yerd domain add` / `remove` / `primary` / `reset` | `domains` |
| `yerd header set` / `remove` | `[headers]` |
| `yerd proxy add` / `edit` / `remove` für eine Pfadregel | `[proxy_rules]` |
| `yerd node use <v> --site`, `yerd node unset --site` | `node` |
| `yerd processes settings <SITE> --idle-timeout`, **Bei Leerlauf stoppen nach** in der App | `idle_timeout` |

Die lokale Datei gehört nur zu deinem Rechner. Yerd ändert deine `.gitignore`
nicht, trag die Datei dort also einmal ein:

```txt
.yerd.local.toml
```

Sie enthält nur, was von `.yerd.toml` abweicht, alles andere folgt also weiter
der committeten Datei. Setzt du einen Wert auf den committeten zurück,
verschwindet er aus der lokalen Datei. Beim Anwenden des Projekts (`yerd init`
oder **.yerd.toml anwenden** in der App) werden beide Dateien gelesen, und die
lokale hat Vorrang, wo sie sich überschneiden.

Yerd legt die lokale Datei nur in einem Ordner an, der eine `.yerd.toml` hat.
Wird eine neue Domain zur primären gemacht, wird sie zu `domains` hinzugefügt
(welche Domain primär ist, wird nicht gespeichert). Änderungen an Diensten,
Erweiterungen und Prozessen werden in keiner der beiden Dateien gespeichert.

### Entfernte Einträge {#removals}

Entfernst du etwas, das `.yerd.toml` angibt, etwa eine Domain oder einen Header,
führt die lokale Datei es unter `[removed]` auf, sodass ein erneutes Anwenden des
Projekts es nicht zurückbringt. Fügst du es wieder hinzu, verschwindet der
Eintrag.

Ein Eintrag unter `[removed]` verhindert nur, dass das Anwenden ihn hinzufügt.
Das Anwenden nimmt einer Site nie etwas weg: Was du von Hand unter `[removed]`
einträgst, bleibt auf einer Site, die es bereits hat, bis du es auch dort
entfernst.

### Deine Änderungen teilen {#sharing-your-changes}

Um die aktuellen Einstellungen der Site zu denen des Teams zu machen, exportiere
sie: Wähle **Nach .yerd.toml exportieren** in der Desktop-App oder führe dies im
Projektordner aus:

```sh
yerd init --export
```

Der Export schreibt die Einstellungen in `.yerd.toml` und löscht danach
`.yerd.local.toml`. Lässt sich die lokale Datei nicht löschen, meldet der Export
einen Fehler, aber `.yerd.toml` ist bereits geschrieben; du kannst gefahrlos
erneut exportieren.

Nur der Export löscht die lokale Datei. Liegt schon eine im Ordner, wenn der
Assistent von `yerd init` oder ein [Import](./importing-from-other-tools) die
`.yerd.toml` erstellt, bleibt sie erhalten und hat weiterhin Vorrang vor der
neuen Datei.

::: warning Kommentare bleiben nicht erhalten
Wenn Yerd eine der beiden Dateien schreibt, erzeugt es sie von Grund auf:
Schlüssel in fester Reihenfolge, Arrays und Tabellen sortiert und ein zweizeiliger
Kopfkommentar oben. Beim Export gehen eigene Kommentare und Formatierungen in
`.yerd.toml` verloren; eine spätere lokale Änderung verwirft sie in
`.yerd.local.toml`.
:::

Ist eine der beiden Dateien ein Symlink, größer als 64 KiB oder ungültig,
verweigert `yerd init` das Anwenden des Projekts, und spätere Änderungen an der
Site werden nicht gespeichert, bis du das behoben hast. Alle Schlüssel findest du
in der [Referenz der lokalen Einstellungen](../reference/project-file#local-overrides).

## Node-Vorrang {#node-precedence}

Der Schlüssel `node` setzt die **gespeicherte Node-Präferenz** der Site, dieselbe,
die auch `yerd node use <version> --site` setzt. Die übliche Reihenfolge von
Node gilt weiterhin:

1. die nächstgelegene `.nvmrc` oder `.node-version`, gesucht im aktuellen
   Verzeichnis und dann in jedem übergeordneten bis zum Projektverzeichnis (in
   einem Verzeichnis mit beiden gewinnt `.nvmrc`; eine Datei näher am aktuellen
   Verzeichnis gewinnt gegen eine weiter oben, egal welcher Art),
2. dann die gespeicherte Präferenz (die `node` setzt),
3. dann der globale Standard.

Eine `.nvmrc` mit einer anderen Version gewinnt also gegen `node`; das Anwenden
warnt davor, und der Assistent erwähnt es vor der Frage nach Node. Lass `node`
weg, wenn Yerd Node für das Projekt gar nicht verwalten soll. Siehe
[Node.js](./node#per-site-versions).

## In der Desktop-App {#in-the-desktop-app}

- **Bestehenden Ordner verknüpfen** sucht nach einer `.yerd.toml`, sobald du
  einen Ordner auswählst oder seinen Pfad eingibst. Gibt es eine, zeigt der
  Dialog **Dieser Ordner enthält eine .yerd.toml.** mit dem standardmäßig
  aktivierten Schalter **Nach dem Verknüpfen anwenden**. Der Site-Name kommt
  dann aus der Datei, und die Felder für PHP und HTTPS sind ausgeblendet;
  **Site verknüpfen** wendet die Datei an, und eine Benachrichtigung meldet das
  Ergebnis samt Anzahl der Warnungen. Schalte den Schalter aus, um den Ordner
  unter einem selbst gewählten Namen zu verknüpfen, mit der Standard-PHP-Version
  und ohne HTTPS; die Felder für PHP und HTTPS bleiben ausgeblendet, und
  spätere Änderungen daran werden in `.yerd.local.toml` gespeichert. Eine
  ungültige Datei wird im Dialog gemeldet, und du kannst trotzdem normal
  verknüpfen. Klickst du auf **Site verknüpfen**, bevor die Suche fertig ist,
  und sie findet eine Datei, wird noch nichts verknüpft: Der Dialog zeigt die
  Datei und wartet auf einen zweiten Klick.
- Das **···**-Menü einer Site enthält **.yerd.toml anwenden**, das die Datei im
  Ordner der Site anwendet (nützlich für geparkte Sites, die nie durch den
  Verknüpfen-Dialog gehen), und **Nach .yerd.toml exportieren**, das die
  aktuelle PHP-Version, HTTPS, Domains, Header, Pfadregeln, Node-Präferenz und
  das Leerlauf-Timeout der Site in die Datei schreibt und danach
  `.yerd.local.toml` löscht. Das Leerlauf-Timeout wird weggelassen, wenn die Site
  dem globalen Standard folgt. Der Export behält `name`, `[services]`,
  `extensions` und `[[processes]]` der Datei bei, ebenso einen `node`-Selektor,
  der zur gespeicherten Präferenz passt (`node = "22"` bleibt also stehen,
  nachdem eine neuere 22.x installiert wurde). Prozesse, die die Datei nicht
  schon angibt, fügt er nicht hinzu. Wurde ein geparkter Ordner zusätzlich unter
  einem anderen Namen verknüpft, gehört die Datei der verknüpften Site: Der
  Export der geparkten wird mit einem Fehler abgelehnt, der die verknüpfte Site
  nennt, die du stattdessen exportieren sollst.

## Einschränkungen {#limitations}

- **Geparkte Ordner behalten auch ihren geparkten Namen.** Wendest du eine Datei
  an, deren `name` vom Namen eines geparkten Ordners abweicht, wird der Ordner
  unter `name` verknüpft, aber der geparkte Hostname leitet ebenfalls weiter
  dorthin, bis du das übergeordnete Verzeichnis nicht mehr parkst oder den
  Ordner umbenennst.
- **Host-Proxys werden nicht unterstützt.** `[proxy_rules]` deckt
  Pfadregeln der Site ab, einschließlich des Reverb-Falls; Host-Proxys sind globale Namen ohne Bindung an ein Projekt, also füge sie mit
  [`yerd proxy add`](../reference/cli/proxies) hinzu.
- **Erweiterungen werden nur geprüft.** Xdebug, FFI und eigene Erweiterungen
  gelten für jede Site einer PHP-Version, und eine eigene Erweiterung ist ein
  Pfad auf einem einzelnen Rechner, daher meldet das Anwenden nur, was fehlt,
  und ändert nie etwas daran. Erkannt werden in PHP einkompilierte
  Erweiterungen, registrierte eigene Erweiterungen, Xdebug, wenn es aktiv ist,
  und das mitgelieferte pcov, das nur in der CLI verfügbar ist (nutze
  `phpcover`).
- **Nur Node.** Bun ist in Yerd ein einzelnes, globales Werkzeug ohne
  Version pro Site und lässt sich daher nicht angeben.
- **Keine Dienste pro Site.** Der Reverb-Dienst einer Site (`reverb:<site>`) und
  andere Dienste pro Site sind nicht Teil der Datei.
- **Primäre Domains** und unterdrückte Standard-Domains werden nicht abgebildet.
- **Symlinks werden abgelehnt.** Eine `.yerd.toml` oder `.yerd.local.toml`, die
  ein Symlink ist, wird weder gelesen noch angewendet oder neu geschrieben.
- **Kommentare gehen verloren**, wenn Yerd eine der beiden Dateien neu
  schreibt (siehe oben).

## Siehe auch {#see-also}

- [`.yerd.toml`-Referenz](../reference/project-file) – jedes Feld und jede Regel.
- [`yerd init`](../reference/cli/init) – der Befehl, seine Ausgabe und Exit-Codes.
- [Sites](./sites) – Parken, Verknüpfen und Domains.
- [Dienste und Datenbanken](./services) – Engines installieren und betreiben.
