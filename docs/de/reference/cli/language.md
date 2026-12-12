# Sprache {#language}

`yerd language` zeigt die Oberflächensprache an oder legt sie fest. Eine einzige
Einstellung, die der Daemon in [`yerd.toml`](../configuration#language)
speichert, steuert die `yerd`-CLI, die Desktop-App (Fenster, Tray und Menüs)
und die eigenen Meldungen des Daemons.

## Befehle {#commands}

| Befehl | Beschreibung |
| --- | --- |
| `yerd language` | Die aktuelle Sprache ausgeben. Funktioniert auch bei gestopptem Daemon. |
| `yerd language <en\|fr\|es\|nl\|de\|zh>` | Zu Englisch, Französisch, Spanisch, Niederländisch, Deutsch oder vereinfachtem Chinesisch wechseln. Erfordert einen laufenden Daemon. |

Beide akzeptieren `--json`, das `{"language":"fr"}` ausgibt.

## Beispiele {#examples}

```sh
yerd language          # Language: English (en)
yerd language fr       # Langue définie sur Français (fr).
yerd language es       # Idioma cambiado a Español (es).
yerd language nl       # Taal ingesteld op Nederlands (nl).
yerd language de       # Sprache auf Deutsch (de) gesetzt.
yerd language zh       # 已将语言设为简体中文（zh）。
```

Die Bestätigung wird in der neuen Sprache ausgegeben. Die Desktop-App folgt
innerhalb weniger Sekunden; der nächste `yerd`-Befehl nutzt die neue Sprache
sofort.

## Wie die Sprache gewählt wird {#how-the-language-is-chosen}

- **Gespeicherte Sprache.** Die Einstellung `language` in `yerd.toml` hat
  Vorrang.
- **Automatische Erkennung.** Beim ersten Start speichert der Daemon die
  Systemsprache, sofern Yerd sie unterstützt. Bei `fr_CA` wählt Yerd
  beispielsweise Französisch. Unter macOS verwendet Yerd die Systemsprache,
  wenn in deiner Shell `LANG=C` oder `LC_ALL=C` gesetzt ist.
- **Chinesische Locales.** Eine ausdrückliche Schriftangabe hat Vorrang vor
  der Region. `Hans` wählt vereinfachtes Chinesisch (selbst bei
  `zh-Hans-TW`), `Hant` kennzeichnet traditionelles Chinesisch (selbst bei
  `zh-Hant-CN`). Ohne Schriftangabe wählt Yerd nur bei `zh`, `zh-CN`
  (einschließlich `zh_CN.UTF-8`), `zh-SG` und `zh-MY` vereinfachtes
  Chinesisch. Bei traditionellem Chinesisch (einschließlich `zh-TW`, `zh-HK`
  und `zh-MO`) und anderen nicht unterstützten Locales verwendet Yerd
  Englisch und lässt `language` ungesetzt, damit bei einem späteren Start
  eine unterstützte Sprache übernommen werden kann.
- **Upgrade von einer Version ohne Sprachen:** Yerd bleibt auf Englisch.
  Ändere die Sprache mit `yerd language` oder in den Einstellungen.
- **Befehle mit Rechteerhöhung** (`sudo yerd …`, `pkexec yerd …`) lesen die
  Einstellung des aufrufenden Benutzers, nicht die von root.

Die Sprache lässt sich auch in der Desktop-App unter **Einstellungen › Darstellung › Sprache** ändern oder auf dem ersten Bildschirm des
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
