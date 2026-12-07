# Sprache {#language}

`yerd language` zeigt die Oberflächensprache an oder legt sie fest. Eine einzige
Einstellung, die der Daemon in [`yerd.toml`](../configuration#language)
speichert, steuert die `yerd`-CLI, die Desktop-App (Fenster, Tray und Menüs)
und die eigenen Meldungen des Daemons.

## Befehle {#commands}

| Befehl | Beschreibung |
| --- | --- |
| `yerd language` | Die aktuelle Sprache ausgeben. Funktioniert auch bei gestopptem Daemon. |
| `yerd language <en\|fr\|es\|nl\|de>` | Zu Englisch, Französisch, Spanisch, Niederländisch oder Deutsch wechseln. Erfordert einen laufenden Daemon. |

Beide akzeptieren `--json`, das `{"language":"fr"}` ausgibt.

## Beispiele {#examples}

```sh
yerd language          # Language: English (en)
yerd language fr       # Langue définie sur Français (fr).
yerd language es       # Idioma cambiado a Español (es).
yerd language nl       # Taal ingesteld op Nederlands (nl).
yerd language de       # Sprache auf Deutsch (de) gesetzt.
```

Die Bestätigung wird in der neuen Sprache ausgegeben. Die Desktop-App folgt
innerhalb weniger Sekunden; der nächste `yerd`-Befehl nutzt die neue Sprache
sofort.

## Wie die Sprache gewählt wird {#how-the-language-is-chosen}

- **Nach dem ersten Start des Daemons:** die in `yerd.toml` gespeicherte
  `language`.
- **Davor:** die Locale des Betriebssystems. Eine `fr*`-Locale wählt
  Französisch, `es*` Spanisch, `nl*` Niederländisch, `de*` Deutsch, alles
  andere Englisch. Der Daemon belegt die Einstellung bei seinem ersten Start aus
  derselben Locale vor und speichert sie, aber nur, wenn die Locale Englisch,
  Französisch, Spanisch, Niederländisch oder Deutsch ist: Bei jeder anderen Locale bleibt sie ungesetzt, sodass Yerd die
  Sprache später übernimmt, wenn du das Betriebssystem auf eine Sprache
  umstellst, die Yerd mitbringt. Unter macOS fällt ein neutrales `LANG=C` oder
  `LC_ALL=C` in deiner Shell auf die Systemsprache zurück.
- **Upgrade von einer Version ohne diese Einstellung:** Der erste Start nach dem
  Upgrade zählt als erster Start, sodass Yerd auf einem französischen,
  spanischen, niederländischen oder deutschen Betriebssystem zu dieser Sprache wechselt. Dasselbe
  gilt für ein deutsches Betriebssystem, dessen Sprache nie gesetzt wurde, weil
  es Deutsch noch nicht gab: Der erste Start nach dem Upgrade auf eine Version
  mit Deutsch schaltet Yerd auf Deutsch. Mit `yerd language en` wechselst du
  zurück.
- **Befehle mit Rechteerhöhung** (`sudo yerd …`, `pkexec yerd …`) lesen die
  Einstellung des aufrufenden Benutzers, nicht die von root.

Die Sprache lässt sich auch in der Desktop-App unter **Einstellungen › Allgemein
› Darstellung › Sprache** ändern oder auf dem ersten Bildschirm des
Einrichtungsassistenten beim ersten Start, bevor der Daemon läuft (die Auswahl
wird gespeichert, sobald er startet).

## Was Englisch bleibt {#what-stays-english}

Übersetzter Text ist für Menschen gedacht, daher bleibt alles, was ein Skript
auswerten könnte, wie es ist: `--json`-Ausgabe, Fehler-`code`s, Namen von
MCP-Tools, Protokolldateien, die Präfixe `warning:` / `failed:` / `error:` in
der Job-Ausgabe sowie die Spaltenüberschriften und Statuswerte
tabulatorgetrennter Listen wie `yerd sites` und `yerd services` (Freitext-Notizen
in diesen Listen werden übersetzt). Die Ausgabe anderer Werkzeuge, die Yerd
ausführt (Composer, npm, PHP, cloudflared, …), wird nicht übersetzt, und
technische Ursachen, die in einer Meldung zitiert werden (etwa ein Fehler des
Betriebssystems), bleiben Englisch. Die Optionsbeschreibungen von `clap`s
eigenem `--help`, die Bezeichnungen `[possible values: …]` und Fehler beim
Parsen der Argumente bleiben ebenfalls Englisch.
