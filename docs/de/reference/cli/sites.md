# Sites {#sites}

Ein Verzeichnisbaum wird auf eine von zwei Arten ausgeliefert: **Parke** ein übergeordnetes Verzeichnis, sodass jeder Unterordner automatisch zu einer `<child>.test`-Site wird, oder **verknüpfe** ein einzelnes Verzeichnis unter einem ausdrücklichen Namen. Das vollständige Modell beschreibt die Anleitung [Sites](../../guide/sites).

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd sites` | Alle geparkten und verknüpften Sites auflisten. | `yerd sites` |
| `yerd park <PATH>` | Ein Verzeichnis parken: Jedes seiner Unterverzeichnisse wird zu einer `.test`-Site. | `yerd park ~/Sites` |
| `yerd unpark <PATH>` | Ein Verzeichnis nicht mehr parken, sodass seine Unterverzeichnisse nicht mehr ausgeliefert werden. Verknüpfte Sites bleiben unberührt. | `yerd unpark ~/Sites` |
| `yerd link` | Das aktuelle Verzeichnis unter seinem Ordnernamen verknüpfen. | `yerd link` |
| `yerd link <NAME>` | Das aktuelle Verzeichnis unter einem ausdrücklichen Namen verknüpfen. | `yerd link blog` |
| `yerd link <PATH>` | Ein Verzeichnis unter seinem Ordnernamen verknüpfen. | `yerd link ~/code/blog` |
| `yerd link <NAME> <PATH>` | Ein Verzeichnis unter einem ausdrücklichen Namen verknüpfen. | `yerd link blog ~/code/blog` |
| `yerd unlink <NAME>` | Eine verknüpfte Site anhand ihres Namens entfernen. | `yerd unlink blog` |
| `yerd root <NAME> <PATH>` | Das ausgelieferte Verzeichnis (Web-Root) einer Site festlegen, relativ zu ihrem Ordner. | `yerd root blog public` |
| `yerd root <NAME> --auto` | Eine Site auf automatische Web-Root-Erkennung zurücksetzen. | `yerd root blog --auto` |
| `yerd migrate <TOOL>` | Jede Site importieren, die Herd, Valet, Lerd oder Flock auf diesem Rechner kennt. | `yerd migrate lerd` |
| `yerd edit [NAME]` | Den Ordner einer Site in deinem bevorzugten Editor öffnen. Ohne Namen die Site, die das aktuelle Verzeichnis enthält. | `yerd edit blog` |
| `yerd term [NAME]` | Ein Terminal im Ordner einer Site in deinem bevorzugten Terminal öffnen. | `yerd term` |

```sh
# Park a folder of projects: every subdirectory is reachable at <name>.test
yerd park ~/Sites

# Link one project under a specific name (serves https://blog.test once secured)
yerd link blog ~/code/blog

# Link the current project, named after its folder
cd ~/code/blog && yerd link

# See everything yerd is serving
yerd sites
```

`yerd sites` gibt eine Tabelle mit den Spalten `NAME`, `KIND` (`parked` oder `linked`), `PHP` (die Version, gefolgt von ` (default)`, wenn die Site dem globalen Standard statt einer festgelegten Version folgt), `SECURE`, `SERVED` und `DOCROOT` aus. `SERVED` ist der Web-Root relativ zum Document-Root (`/` bedeutet, dass das Projektverzeichnis selbst ausgeliefert wird). Gibt es keine Sites, gibt der Befehl `keine Sites` aus. Eine Spalte `DOMAIN` erscheint nur, wenn mindestens eine Site eine angepasste primäre Domain oder eine verdeckte Apex-Domain hat. Jede Zelle enthält den primären FQDN der Site, oder `Apex verdeckt durch <site>`, wenn eine andere Site ihre Apex-Domain beansprucht, oder `-`. Mit [`yerd domain list`](./domains) siehst du alle Domains einer Site (einschließlich Subdomains und Wildcards).

Hat der Ordner, den du verknüpfst, oder ein Projekt im Ordner, den du parkst, Einstellungen von
Herd, Valet, Lerd, Flock oder EnvKit, geben `link` und `park` nach erfolgreichem Abschluss einen Hinweis
aus. `link` verweist auf [`yerd init`](./init#importing-another-tool-s-settings) in diesem Ordner;
`park` zählt die Projekte und nennt außerdem `yerd migrate <tool>`, wenn die Installation dieses
Tools auf diesem Rechner gefunden wurde. Mit `--json` wird der Hinweis nie ausgegeben.

::: details Wie Site-Namen geprüft werden
`link`, `unlink`, `secure`, `unsecure` und `root` prüfen den Namen im Client, bevor eine Verbindung aufgebaut wird: Ein Name muss ein einzelnes gültiges DNS-Label sein. Ein ungültiger Name (z. B. `bad name` oder `bad/name`) scheitert sofort mit einem Bedienungsfehler und dem Exit-Code `2`, bevor eine Anfrage den Daemon erreicht.

`link` akzeptiert ein einzelnes Positionsargument als Namen oder als Pfad: Ein Argument mit einem Pfadtrenner (oder `.`/`..`) wird als Verzeichnis behandelt, und der Site-Name wird aus seinem Ordnernamen abgeleitet (ein abschließendes öffentliches Suffix wie `.com` oder `.co.uk` wird entfernt, dann wird alles kleingeschrieben, und Folgen ungültiger Zeichen werden zu einem einzigen `-` zusammengefasst, daher wird `laravel.com` als `laravel` verknüpft). Ein einfaches Wort gilt immer als Name, auch wenn zufällig ein gleichnamiges Unterverzeichnis existiert. Ganz ohne Argumente wird das aktuelle Verzeichnis unter seinem eigenen Ordnernamen verknüpft.
:::

::: tip Web-Root-Erkennung
Yerd erkennt automatisch, aus welchem Verzeichnis jede Site ausgeliefert wird (z. B. `public/` für Laravel, das Projektverzeichnis für WordPress). Bei einer **geparkten** Site wird laufend neu erkannt, wenn sich das Projekt ändert. Bei einer **verknüpften** Site läuft die Erkennung einmal, wenn die Site zum ersten Mal verknüpft wird; danach läuft sie nicht automatisch erneut. `yerd root <name> <path>` legt den Web-Root für beide Arten ausdrücklich fest. `yerd root <name> --auto` (oder ohne Pfad) kehrt zur automatischen Erkennung zurück: Bei einer verknüpften Site läuft die einmalige Erkennung sofort erneut und legt das neue Ergebnis fest; bei einer geparkten Site wird die Festlegung gelöscht und die Site wieder der laufenden Erkennung übergeben. Der Pfad muss auf ein Verzeichnis innerhalb des Ordners der Site zeigen. Siehe die Anleitung [Sites](../../guide/sites#web-root-the-served-directory).
:::

::: warning Zu `unpark`
Der Daemon speichert geparkte Stammverzeichnisse unter ihrem kanonischen Pfad und vergleicht `unpark` **exakt** mit diesem gespeicherten String. `yerd` versucht, den eingegebenen Pfad zu kanonisieren (Symlinks und relative Pfade werden aufgelöst), damit er passt. Wurde das Verzeichnis von der Festplatte gelöscht, lässt es sich nicht kanonisieren; gib dann den exakt gespeicherten Pfad an. Führe `yerd list parked` aus, um die kanonischen Pfade zu sehen, die der Daemon kennt, einschließlich leerer Stammverzeichnisse, die keine Sites ergeben und deshalb nicht in `yerd sites` erscheinen.
:::

## `yerd edit` und `yerd term` {#yerd-edit-and-yerd-term}

```sh
yerd edit            # the site containing the current directory
yerd edit blog       # a named site
yerd term
yerd term blog
```

`yerd edit` öffnet den Ordner einer Site in deinem bevorzugten Editor, und `yerd term` öffnet dort ein Terminal in deinem bevorzugten Terminal. Beide nutzen deine Auswahl in den [Einstellungen › Externe Anwendungen](../../guide/desktop-app#settings) der Desktop-App, die der Daemon speichert (siehe [`[external_apps]`](../configuration#external-apps)); es gibt keine CLI-Befehle, um sie zu ändern.

| Argument | Bedeutung |
| --- | --- |
| `NAME` | Die zu öffnende Site, ohne Rücksicht auf Groß- und Kleinschreibung. Ohne Namen die Site, deren Ordner das aktuelle Verzeichnis enthält (bei verschachtelten Sites die tiefste). |

Der Editor wird so gewählt wie beim Button **Editor** der Desktop-App: der Editor der Site, dann der bevorzugte Editor, dann der beste Editor, den Yerd erkennt, und zuletzt der Dateimanager deines Systems. Das Terminal ist das bevorzugte Terminal oder, wenn keines gewählt ist, das Standard-Terminal des Systems. Die CLI startet die App auf deinem Rechner, losgelöst von deiner Shell; wenn du die Shell schließt oder Strg-C drückst, bleibt sie offen.

Ist eine gewählte App nicht mehr installiert, öffnet sich die nächste in dieser Reihenfolge, und ein Hinweis auf stderr nennt die fehlende App, zum Beispiel `yerd: Nova ist nicht installiert, daher wurde stattdessen Zed verwendet; wähle in den Einstellungen eine andere App`.

Mit `--json` gibt der Befehl die Site, ihren Ordner, die geöffnete App (`null` für den Systemstandard) und gegebenenfalls die fehlende App aus:

```json
{
  "site": "blog",
  "path": "/Users/you/code/blog",
  "app": "Zed",
  "missing": null
}
```

| Code | Bedeutung |
| --- | --- |
| `0` | Geöffnet. |
| `1` | Keine Site mit diesem Namen, der Daemon hat einen Fehler gemeldet, oder die App konnte nicht starten. |
| `2` | Kein Name angegeben, und das aktuelle Verzeichnis liegt in keiner Site. |
| `69` | Der Daemon läuft nicht. |
| `74` | Ein anderer Transport- oder E/A-Fehler. |

## `yerd migrate` {#yerd-migrate}

```sh
yerd migrate herd          # macOS only
yerd migrate valet         # macOS only
yerd migrate lerd
yerd migrate flock --yes   # import without asking
```

Importiert jede Site, die das Tool auf diesem Rechner kennt: parkt seine geparkten Ordner, verknüpft
seine verknüpften Sites, schreibt die Einstellungen jedes Projekts in eine neue `.yerd.toml` und
wendet sie an und legt seine Proxys für ganze Hosts neu an (mit HTTPS, wenn das Tool sie per HTTPS
ausgeliefert hat). Die Dateien des anderen Tools werden nur gelesen. Was der Import der einzelnen
Tools liest, steht in [Aus anderen Tools importieren](../../guide/importing-from-other-tools).

Zuerst gibt es den Plan aus: die geparkten Ordner, jede Site mit dem, was mit ihr passiert
(verknüpft, bereits eine Yerd-Site oder aus ihrem geparkten Ordner ausgeliefert; und ob eine
`.yerd.toml` geschrieben oder die bereits im Ordner vorhandene angewendet wird), die Proxys, jeden
Konflikt, durch den ein Element übersprungen wird, und die Einstellungen, die nicht importiert
werden. Dann fragt es
`N Site(s), N geparkte(n) Ordner und N Proxy(s) importieren?`. Deklarieren Sites Prozesse, listet
es deren Befehle auf und fragt `Diese Befehle ausführen lassen?` (Standard: Nein); lehnst du ab,
wird der Rest trotzdem ohne sie importiert.

| Option | Beschreibung |
| --- | --- |
| `--yes` | Ohne Nachfrage importieren. Prozesse werden auf diesem Weg nie erlaubt. |

Ohne Terminal und ohne `--yes` gibt es den Plan aus und endet mit
``Probelauf: Es wurde nichts geändert.``. Mit `--json` wird der Plan als ein einzelnes JSON-Objekt
ausgegeben oder, mit `--yes`, das Ergebnis des Jobs wie bei [`yerd init`](./init#json-output).
Während der Import läuft, wird jede Zeile sofort ausgegeben, mit `warning:` für ein übersprungenes
Element wie einen Namen, den schon eine andere Site verwendet.

| Code | Bedeutung |
| --- | --- |
| `0` | Importiert (Warnungen eingeschlossen) oder ein Probelauf. |
| `1` | Ein Element ist fehlgeschlagen, der Plan wurde abgelehnt oder der Daemon hat den Import abgelehnt. |
| `69` | Der Daemon läuft nicht. |
| `74` | Ein anderer Transport- oder I/O-Fehler. |
