# Tinker

`yerd tinker` führt PHP-Code einmal im Anwendungskontext einer Laravel-Site aus,
im selben Kontext, den dir `php artisan tinker` gibt, und gibt das Ergebnis aus.
Die Desktop-App hat denselben Runner: Öffne das `···`-Menü einer Laravel-Site und
wähle **Tinker**.

<ThemedImage light="/images/site-tinker-light.webp" dark="/images/site-tinker-dark.webp" alt="Der Tinker-Dialog für acme-shop: eine nach Status gruppierte Order-Abfrage im Editor und darunter ihr Ergebnis, eine Collection mit paid 18, pending 4 und refunded 1" />

```sh
yerd tinker [SITE] -e <CODE>
```

| Argument / Option | Beschreibung |
| --- | --- |
| `SITE` | Site-Name. Standardmäßig die Site, deren Projekt das aktuelle Verzeichnis enthält. |
| `-e`, `--execute <CODE>` | Der auszuführende Code, ohne `<?php`. Mit `-` wird er von stdin gelesen. |

```sh
cd ~/Sites/my-app
yerd tinker -e 'User::count()'
# 42

yerd tinker my-app -e 'config("app.env")'
# "local"

yerd tinker -e - < scripts/backfill.php
```

## Was ausgegeben wird {#what-gets-printed}

- Alles, was der Code selbst ausgibt (`echo`, `dump()`, `print_r`).
- Der Wert des **letzten Ausdrucks**, so wie die Tinker-REPL ihn zeigt, im
  `dump()`-Format von Laravel. `User::count()` gibt `42` aus, ganz ohne
  `dump()`. Ist die letzte Anweisung kein Ausdruck, etwa ein `foreach`, wird
  kein Wert ausgegeben.

Eine Exception, ein Parse-Fehler, ein PHP-Fehler oder ein `exit(n)` mit einem
`n` ungleich null beendet die Ausführung mit Exit-Code 1, und eine etwaige
Meldung wird ausgegeben. Strg-C bricht die Ausführung ab; ein zweites Strg-C
wartet nicht länger.

Mit [`--json`](./#json-output) wird nichts gestreamt: `yerd` wartet, bis die
Ausführung fertig ist, und gibt die abschließende `job_progress`-Antwort aus,
mit der gesammelten Ausgabe in `log`. Der Daemon behält die letzten 5.000 Zeilen
einer Ausführung; gibt sie zwischen zwei Abfragen mehr aus, fehlen die ersten
Zeilen. Der Exit-Code ist derselbe wie ohne `--json`.

## Wie es ausgeführt wird {#how-it-runs}

Der Daemon führt `php artisan tinker` im Projektverzeichnis der Site aus, mit
der **PHP-Version der Site** und ihren CLI-Einstellungen. Der Code geht über
stdin an PHP, der PHP-Prozess hat ihn also nie in seinen Argumenten. Mit
`-e '<code>'` steht er aber während der Ausführung in den Argumenten des
`yerd`-Prozesses selbst; nutze `-e -` und leite den Code per Pipe ein, wenn er
nicht in der Prozessliste erscheinen darf. Eine Ausführung wird nach 5 Minuten
beendet, und der Code ist auf 256 KB begrenzt.

Das Projekt braucht `laravel/tinker`, das neue Laravel-Apps mitbringen. Fehlt es,
wird die Ausführung mit dem Hinweis auf `composer require laravel/tinker`
abgelehnt.

::: info Nicht für KI-Agenten verfügbar
Tinker wird nicht über [MCP](./mcp) angeboten: Agenten haben bereits eine Shell,
und Code über Yerd auszuführen wäre ein neuer Zugang. Die Ausgabe kann zudem
Konfigurationswerte oder Nutzerdaten enthalten, deshalb verbirgt der Daemon
Tinker-Läufe auch vor dem `job_status`-Werkzeug der Agenten.
:::

Die Desktop-App behält für jede Site die letzten 20 Snippets in ihrem eigenen
Speicher, sodass du eines unter **Verlauf** erneut ausführen kannst. Snippets
werden als Klartext gespeichert, füge also keine Geheimnisse ein, die nicht
aufbewahrt werden sollen. Die CLI
führt keinen Verlauf; dafür hat deine Shell schon ihren eigenen.

<ThemedImage light="/images/site-tinker-history-light.webp" dark="/images/site-tinker-history-dark.webp" alt="Das geöffnete Verlauf-Menü des Tinker-Dialogs mit den sechs letzten Snippets für acme-shop, das neueste zuerst" />
