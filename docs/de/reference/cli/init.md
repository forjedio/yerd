# Init {#init}

`yerd init` wendet die [`.yerd.toml`](../project-file) des aktuellen
Verzeichnisses an oder erstellt eine mit einem kurzen Assistenten und wendet sie
dann an. Mit `--export` schreibt der Befehl stattdessen die aktuellen
Einstellungen der Site in diese Datei. Die [Anleitung zur Projektdatei](../../guide/project-file) beschreibt
den Ablauf; diese Seite ist die Befehlsreferenz.

## Befehle {#commands}

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd init` | `./.yerd.toml` anwenden oder, wenn es keine gibt, den Assistenten zum Erstellen ausführen. | `cd ~/code/shop && yerd init` |
| `yerd init --export` | Die aktuellen Einstellungen der Site in `./.yerd.toml` schreiben und `./.yerd.local.toml` löschen. | `yerd init --export` |

```sh
# A teammate's clone: the file is committed, so this just applies it
git clone git@github.com:acme/shop.git && cd shop
yerd init

# Run it again at any time; anything already in place is "unchanged"
yerd init

# In CI or a script: apply and get one JSON object back
yerd --json init

# Share this machine's settings: write them to .yerd.toml, then commit it
yerd init --export
```

## `yerd init` {#yerd-init}

Arbeitet immer im aktuellen Verzeichnis. Der Daemon
liest, schreibt und wendet die Datei an, sodass das Ergebnis dasselbe ist wie
beim Anwenden aus der Desktop-App.

### Mit einer `.yerd.toml` {#with-a-yerd-toml}

Wendet die Datei an und darüber die
[lokalen Einstellungen](../project-file#local-overrides) dieses Rechners aus
`.yerd.local.toml`; die lokale Datei hat Vorrang, wo sie sich überschneiden.

Gibt `<path> wird angewendet` aus und dann eine Zeile pro Element, während der
Daemon es anwendet:

| Präfix | Bedeutung |
| --- | --- |
| `angewendet:` | Das Element wurde an die Datei angepasst (einschließlich `<name> verknüpft`). |
| `installiert:` | Eine fehlende PHP-Version, ein fehlendes Node-Release oder eine fehlende Dienst-Engine wurde installiert. |
| `gestartet:` | Ein installierter Dienst wurde gestartet. |
| `unverändert:` | Das Element passte bereits. |
| `warning:` | Das Element wurde nicht angetastet, zum Beispiel eine Domain, die eine andere Site ausliefert (`...; übersprungen`), ein Dienst, der in einer anderen Version installiert ist, oder eine fehlende Erweiterung. Der Befehl ist trotzdem erfolgreich. |
| `failed:` | Das Element konnte nicht angewendet werden, zum Beispiel wegen eines fehlgeschlagenen Downloads. Andere Elemente laufen trotzdem. |

Die letzte Zeile ist eine Zusammenfassung wie
`fertig: 3 angewendet, 5 unverändert, 1 Warnung(en), 0 fehlgeschlagen`. Jedes
`failed:`-Element beendet den Lauf mit
`yerd: N Element(e) konnten nicht angewendet werden` und Exit-Code `1`. Viele
Zeilen enthalten den Befehl, der das Problem behebt, etwa
`yerd install php 8.1 --legacy`, `yerd service change-version mysql <version>`,
`yerd xdebug on 8.4` oder `yerd php ext add 8.4 <path-to.so>`.

Eine `.yerd.toml` oder `.yerd.local.toml`, die ungültig, ein Symlink oder größer
als 64 KiB ist, wird abgelehnt, bevor irgendetwas angewendet wird, mit Angabe des
Grundes (Exit-Code `1`).

### Ohne `.yerd.toml` {#without-a-yerd-toml}

Führt einen Assistenten im Terminal aus. Jede Frage zeigt ihren Standardwert in
Klammern; drücke Enter, um ihn zu übernehmen. Die Standardwerte stammen von der
Site, die den Ordner bereits ausliefert, oder bei einer neuen Site vom
Ordnernamen und deiner Standard-PHP-Version.

| Frage | Akzeptiert |
| --- | --- |
| `Site-Name` | Einen Site-Namen; er wird wie der Name eines geparkten Ordners normalisiert. |
| `PHP-Version` | `major.minor`, etwa `8.4`. |
| `Über HTTPS ausliefern?` | `j` oder `n`. |
| ``Node-Version (leer = nicht verwaltet, `none` entfernt sie)`` | Einen Node-Selektor wie `22` oder `lts/*`. Leer behält den Standard; `none` lässt Node unverwaltet. |
| `Dienste (kommagetrennte Liste von engine[@version], z. B. mysql@8.4, redis)` | Engines mit optionalem Versionspräfix; ohne Version gilt jede (`*`). |
| `Zusätzliche Domains ohne TLD (kommagetrennte Liste, z. B. admin.acme, *.acme)` | Domains, Subdomains und Wildcards ohne `.test`; eine Antwort, die auf deine TLD endet, wird erneut abgefragt. |
| `Benötigte PHP-Erweiterungen (kommagetrennte Liste, z. B. redis, imagick)` | Modulnamen. |

Bei jeder Liste entfernt `none` den vorausgefüllten Wert. Eine ungültige
Antwort gibt den Grund aus und fragt erneut. Hat der Ordner eine `.nvmrc` oder
`.node-version`, weist ein Hinweis vor der Node-Frage darauf hin, dass sie
Vorrang vor einer hier gesetzten Version hat. Die vorhandenen Antwort-Header
und Pfad-Proxy-Regeln sowie das Leerlauf-Timeout der Site werden ohne Nachfrage
übernommen.

Der Assistent gibt dann die Datei aus und fragt
`.yerd.toml schreiben und anwenden? [J/n]`. Bei Ja wird die Datei geschrieben
und wie oben angewendet. Bei Nein wird `Nichts geschrieben.` ausgegeben und der
Befehl endet mit `1`.

Eine `.yerd.local.toml`, die schon im Ordner liegt, bleibt erhalten, und ihre
Einstellungen haben nach dem Assistenten oder einem Import weiterhin Vorrang vor
der neuen Datei.

### Einstellungen eines anderen Tools importieren {#importing-another-tool-s-settings}

Hat der Ordner keine `.yerd.toml`, aber Herd, Valet, Lerd, Flock oder EnvKit hat Einstellungen dafür,
bietet `yerd init` vor dem Assistenten an, sie zu importieren. Passen mehrere Tools, fragt es
zuerst, welches. Dann gibt es die `.yerd.toml` aus, in die sich die Einstellungen übersetzen, sowie
die Einstellungen, die nicht importiert werden, und fragt
`Diese Einstellungen importieren? (Nein startet den Assistenten)`. Bei Ja wird die Datei
geschrieben und wie oben angewendet, nachdem nach den deklarierten Prozessen gefragt wurde; bei Nein
startet der Assistent. Siehe [Aus anderen Tools importieren](../../guide/importing-from-other-tools).

Ohne Terminal oder mit `--json` gibt es
``yerd: hier gibt es keine .yerd.toml, aber dieser Ordner hat Einstellungen von <tools> - führe `yerd init` in einem Terminal aus, um sie zu importieren, oder `yerd migrate <tool>`, um jede Site zu importieren, die ein Tool kennt``
aus und endet mit `2`.

### Ohne Terminal {#without-a-terminal}

Der Assistent braucht ein interaktives Terminal. Ist stdin kein Terminal oder
wird `--json` verwendet, gibt `yerd init` in einem Ordner ohne `.yerd.toml`
``yerd: hier gibt es keine .yerd.toml - führe `yerd init` in einem Terminal aus, um eine zu erstellen``
auf stderr aus und endet mit `2` (mit `--json` wird zusätzlich das unten
gezeigte Fehlerobjekt auf stdout ausgegeben). Ein vorzeitiges Ende der Eingabe
(Ctrl-D) bricht ab, ohne etwas zu schreiben.

### Eine Site exportieren {#exporting-a-site}

`yerd init --export` schreibt die aktuellen Einstellungen der Site, die das
aktuelle Verzeichnis ausliefert, in `.yerd.toml`: PHP-Version, HTTPS, Domains,
Header, Pfadregeln, Node-Präferenz und das Leerlauf-Timeout, das weggelassen
wird, wenn die Site kein eigenes hat. Der Befehl erstellt die Datei, wenn es
keine gibt, und behält `name`, `services`, `extensions` und `[[processes]]` einer
vorhandenen Datei bei. Danach löscht er `.yerd.local.toml`, fragt nichts und gibt
eine Zeile aus:

```text
$ yerd init --export
Exported the settings of shop to /Users/me/Code/shop/.yerd.toml
```

Er endet mit `1`, wenn keine Site den Ordner ausliefert oder eine der beiden
Dateien abgelehnt wird; in beiden Fällen wird nichts geändert. Wird `.yerd.toml`
geschrieben, aber `.yerd.local.toml` lässt sich nicht löschen, endet er ebenfalls
mit `1` und nennt die lokale Datei. Du kannst ihn gefahrlos erneut ausführen.

### JSON-Ausgabe {#json-output}

`yerd --json init` (nur mit vorhandener Datei) gibt während des Laufs nichts aus
und dann ein Objekt, wenn der Job endet:

```json
{
  "state": "succeeded",
  "log": [
    "unchanged: site shop",
    "unchanged: PHP 8.4",
    "done: 0 applied, 2 unchanged, 0 warning(s), 0 failed"
  ],
  "error": null
}
```

`state` ist `succeeded`, `failed` oder `cancelled`; `error` ist die
Fehlermeldung des Jobs oder `null`. Jeder andere Fehler gibt ebenfalls genau ein
Objekt aus, mit `state` `failed`, dem Grund in `error` und in `log` allen vor
dem Fehler empfangenen Zeilen (leer, wenn das Anwenden nie begonnen hat), und
endet dann mit dem unten genannten Code. Das betrifft das Lesen der Datei (eine
ungültige `.yerd.toml` oder einen Ordner, der nicht existiert), einen nicht
laufenden Daemon oder eine abgebrochene Verbindung, keine `.yerd.toml` im
Ordner sowie einen Daemon, der das Anwenden nicht starten oder verfolgen will.
Derselbe Grund wird außerdem als `yerd: <reason>` auf stderr ausgegeben.

```json
{ "state": "failed", "log": [], "error": "<reason>" }
```

`yerd --json init --export` gibt dasselbe Objekt aus, mit der einen Erfolgszeile
in `log`:

```json
{
  "state": "succeeded",
  "log": ["Exported the settings of shop to /Users/me/Code/shop/.yerd.toml"],
  "error": null
}
```

### Exit-Codes {#exit-codes}

| Code | Bedeutung |
| --- | --- |
| `0` | Die Datei wurde angewendet (Warnungen eingeschlossen) oder exportiert. |
| `1` | Ein Element ist fehlgeschlagen, der Job wurde abgebrochen, der Daemon hat eine Datei abgelehnt (einschließlich einer ungültigen `.yerd.toml` oder `.yerd.local.toml`), der Assistent wurde abgelehnt oder abgebrochen, oder ein Export ist fehlgeschlagen oder hat keine Site für den Ordner gefunden. |
| `2` | Keine `.yerd.toml` und kein Terminal für den Assistenten oder den Import (oder `--json`). |
| `69` | Der Daemon läuft nicht. |
| `74` | Ein anderer Transport- oder I/O-Fehler. |

## Siehe auch {#see-also}

- [Anleitung zur Projektdatei](../../guide/project-file) – Ablauf, lokale Änderungen und Einschränkungen.
- [`.yerd.toml`-Referenz](../project-file) – jeder Schlüssel und jede Regel.
- [Sites](./sites) – `yerd link` und Verwandte.
