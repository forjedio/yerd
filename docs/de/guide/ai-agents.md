# KI-Agenten {#ai-agents}

Yerd bringt einen [MCP](https://modelcontextprotocol.io)-Server mit, sodass
KI-Coding-Agenten (Claude Code, Cursor, VS Code Copilot und alles andere, was
das Protokoll spricht) deine lokale Umgebung direkt steuern können: Sites
auflisten und anlegen, PHP-Versionen setzen, Proxys einrichten, Datenbanken
anlegen und die E-Mails und Dumps lesen, die deine Apps erzeugen.

Er ist **standardmäßig aus**. Nichts wird freigegeben, bis du ihn einschaltest.

## Aktivieren {#enable-it}

Öffne Yerd → **Einstellungen** → **Integrationen und Sicherheit** → **KI-Agenten
(MCP)** und schalte den Schalter ein.

Der Schalter schreibt `mcp_enabled` in deine Konfiguration; der Daemon von Yerd
betreibt dafür keinen Server. Jede Agentensitzung startet einen kurzlebigen
Prozess `yerd mcp`, der die Einstellung liest und Werkzeuge über sein eigenes
stdin/stdout bereitstellt.

Das bedeutet:

- **Einschalten** erreicht auch Agentensitzungen, die schon laufen: Ihr nächster
  Werkzeugaufruf geht durch. Kein Neustart nötig.
- **Ausschalten** gilt für Sitzungen, die danach starten. Eine Sitzung, die Yerd
  bereits nutzt, arbeitet weiter, bis sie neu startet.

::: warning Keine Sicherheitsgrenze
Der Schalter ist eine Komfortfunktion, keine Sandbox. Jedes Programm, das unter
deinem Benutzer läuft, kann ohnehin über den Socket mit dem Daemon von Yerd
sprechen; genau so funktioniert die `yerd`-CLI. Das Ausschalten hindert Agenten
daran, die Werkzeuge von Yerd zu *entdecken*; es schottet Yerd nicht von lokaler
Software ab.
:::

## Yerd bei deinem Agenten registrieren {#register-yerd-with-your-agent}

Das machst du nur einmal. Das Binary `yerd` muss in deinem `PATH` liegen; unter
macOS legst du es über Einstellungen → Integrationen und Sicherheit →
**Terminal-CLI** → Installieren dorthin. Solange der MCP-Server an ist, zeigt
**Agent verbinden** in derselben Zeile die folgenden Befehle mit
Kopier-Buttons.

Für Claude Code:

```sh
claude mcp add --scope user yerd -- yerd mcp
```

Für Agenten mit einer JSON-Konfigurationsdatei (Cursor, VS Code und die meisten
anderen):

```json
{
  "mcpServers": {
    "yerd": {
      "command": "yerd",
      "args": ["mcp"]
    }
  }
}
```

Die Karte in der GUI zeigt beides mit einem Kopier-Button, sobald der Server
aktiviert ist.

Um in Claude Code zu prüfen, ob es geklappt hat, führe `/mcp` aus: `yerd` sollte
als verbunden aufgeführt sein, mit verfügbaren Werkzeugen.

## Was Agenten können {#what-agents-can-do}

| Bereich | Werkzeuge |
| --- | --- |
| Sites | `list_sites`, `create_site`, `link_site`, `park_directory`, `list_parked`, `set_site_php`, `set_site_secure` |
| Domains | `add_domain`, `remove_domain` |
| Proxys | `add_proxy`, `remove_proxy`, `add_proxy_rule`, `remove_proxy_rule`, `list_proxies` (Upstreams müssen lokal sein) |
| PHP | `list_php`, `list_available_php`, `install_php`, `set_default_php`, `set_php_setting`, `set_xdebug` (Xdebug für eine Version ein- oder ausschalten, optional mit Modi und Start always/trigger; lass `enabled` weg, um nur Modi oder Start zu ändern und den aktuellen An/Aus-Zustand zu behalten; mindestens eines von `enabled`, `modes` oder `start` ist erforderlich) |
| Dienste | `list_services`, `list_databases`, `create_database`, `snapshot_database` (einen [Snapshot](../reference/cli/db#snapshots) in Yerds eigenem Snapshot-Ordner speichern), `start_service`, `restart_service` |
| Site-Prozesse | `list_site_processes`, `start_site_processes`, `restart_site_process` |
| Worktrees | `list_worktrees`, `add_worktree`, `wait_worktree`, `isolate_worktree_database`, `share_worktree_database`, `remove_worktree` (siehe [Git-Worktrees](./worktrees)) |
| Protokolle | `read_logs` (das Ende des Protokolls eines Dienstes, eines Site-Prozesses oder des [FPM-Protokolls](../reference/cli/php#fpm-log) einer PHP-Version; bis zu 500 Zeilen) |
| E-Mails | `set_mail_enabled`, `list_mails`, `get_mail` |
| Dumps | `set_dumps_enabled` (schaltet die Erfassung der Erweiterung global ein oder aus; die Aufzeichnung pro Site wird in [Insights](./laravel-dumps) aktiviert), `dumps_status`, `list_dumps` |
| Insights | `insights_requests` (aufgezeichnete Anfragen einer Site, neueste oder langsamste zuerst), `get_insights_request` (Abfragen, Dumps und Logs einer Anfrage) |
| Zustand | `status`, `diagnose`, `job_status` |

### Was Agenten nicht können {#what-agents-cannot-do}

Es gibt **ein destruktives Werkzeug**, `remove_worktree`, das unten beschrieben
ist. Davon abgesehen kann ein Agent anlegen und konfigurieren, aber er kann keine Datenbank löschen, weder PHP noch einen Dienst
deinstallieren, keine Site entknüpfen oder entparken, keine abgefangenen E-Mails,
Dumps oder Insights-Daten löschen und keine Site öffentlich über einen Tunnel
teilen. Er kann Dienste und Site-Prozesse starten und neu starten, aber nicht
stoppen, und die `manual`-Prozesse einer Site kann er weder starten noch neu
starten: Die laufen nur, wenn du sie startest.

`remove_worktree` gibt es, damit ein Agent die Checkouts aufräumen kann, in denen
er arbeitet. Es entfernt nur einen [Git-Worktree](./worktrees), den Yerd angelegt
hat, nie deinen Haupt-Checkout oder einen Worktree, den du mit Git angelegt hast.
Es löscht den Ordner des Worktrees samt einer SQLite-Datenbankdatei darin und
behält den Branch. Nicht committete Änderungen halten es auf, sofern der Agent
nicht verlangt, sie zu verwerfen, und die eigene Datenbank des Worktrees bleibt
erhalten, sofern der Agent nicht verlangt, sie zu löschen. Ein Agent kann die
vorhandene Datenbank eines Worktrees weder zurücksetzen noch neu mit Seed-Daten
füllen. Das Werkzeug ist als verändernd gekennzeichnet, sodass dein Client dich
vorher fragen kann.

Ein Agent kann einen Snapshot einer Datenbank anlegen, aber keinen
wiederherstellen, löschen oder benennen und keine Datenbank in einen Pfad seiner
Wahl sichern. Seine Snapshots sind immer unbenannt, zählen also zur
Behalten-Anzahl pro Datenbank, und sobald die erreicht ist, wird der älteste
unbenannte Snapshot gelöscht; deine benannten Snapshots werden nie entfernt.

Jedes Werkzeug trägt MCP-Annotationen (ob es nur liest, ob es destruktiv ist und
ob es ins Internet geht), sodass ein Client Lesezugriffe ohne Rückfrage ausführen und vor einer
Änderung trotzdem nachfragen kann.

**Mit einer Ausnahme schickt nichts, was ein Agent tun kann, deine Daten von deinem Rechner weg.**
Die Ausnahme ist `add_worktree`: Es führt ohne Rückfrage die Composer- und
npm-Skripte des Branches aus, wie es das [Einrichten eines Worktrees](./worktrees)
immer tut, und ein Skript kann jeden Server kontaktieren.
Proxy-Upstreams sind auf diesen Rechner beschränkt (`localhost`,
`127.0.0.0/8`, `::1`), obwohl `yerd proxy add` selbst jeden Host akzeptiert.
Eine Proxy-Regel, die eine `.test`-Site auf einen entfernten Server zeigen
lässt, würde deinen Browser dazu bringen, diesem Server die Cookies und Tokens
der Site zu übergeben, über einen Origin, dem dein System bereits vertraut.
Deshalb darf ein Agent keine solche Regel anlegen, aus demselben Grund, aus dem
er keinen Tunnel öffnen darf.

Beide Grenzen gibt es, weil ein Agent nach dem handelt, was er liest, und was er
liest, kann falsch oder bösartig sein. Nutze für alles auf diesen Listen `yerd`
oder die App: als Mensch, mit Absicht.

## Lang laufende Arbeit {#long-running-work}

`create_site`, `install_php`, `snapshot_database` und die beiden Datenbank-Werkzeuge für Worktrees dauern weit länger als ein einzelner Aufruf,
daher starten sie einen Hintergrund-Job und geben sofort eine `job_id` zurück.
Der Agent fragt dann `job_status` mit dieser ID ab (und übergibt dabei den
`next_cursor` jeder Abfrage, um nur neue Log-Zeilen zu bekommen), bis `state`
`succeeded`, `failed` oder `cancelled` lautet. Yerd teilt das dem Agenten in der
eigenen Beschreibung des Werkzeugs mit, sodass er den Ablauf selbst handhabt.

`set_xdebug` antwortet in einem einzigen Aufruf:
Das Einschalten von Xdebug lädt eventuell erst ein paar MB herunter, daher darf
dieser Aufruf bis zu zwei Minuten dauern statt der üblichen zehn Sekunden.
Auch das Starten oder Neustarten eines Dienstes oder Site-Prozesses antwortet in
einem Aufruf und darf bis zu zweieinhalb Minuten dauern, weil der erste Start
einer Datenbank langsam sein kann; Insights-Abfragen haben dreißig Sekunden.

`add_worktree` wartet selbst auf die Einrichtung, bis zu fünf Minuten, sofern der
Agent kein anderes Limit verlangt. Reicht das nicht, läuft die Einrichtung weiter,
und der Agent ruft `wait_worktree` auf.

Jobs werden im Speicher gehalten. Startet der Daemon mitten in einem Job neu,
ist die ID weg: Der Agent erfährt das und wird gebeten, das Ergebnis direkt zu
prüfen (mit `list_sites` oder `list_php`), statt einen Fehlschlag anzunehmen.

## Fehlerbehebung {#troubleshooting}

**Der Server wird als verbunden angezeigt, aber jedes Werkzeug meldet, es sei
deaktiviert.** Der Schalter ist aus. Schalte ihn unter Einstellungen →
Integrationen und Sicherheit ein; die laufende Sitzung übernimmt das beim
nächsten Aufruf.

**Der Server startet nicht / wird rot angezeigt.** Der Agent konnte `yerd mcp`
nicht ausführen, fast immer, weil `yerd` nicht in dem `PATH` liegt, den der
Agent erbt. Installiere die Terminal-CLI (Einstellungen → Integrationen und
Sicherheit) und starte den Agenten dann neu, damit er den neuen `PATH`
übernimmt.

**Werkzeuge melden, dass der Daemon nicht läuft.** Yerd selbst ist gestoppt.
Öffne die Yerd-App (oder führe `yerdd` aus) und versuche es erneut.

## Siehe auch {#see-also}

- [`yerd mcp`](../reference/cli/mcp) – die Befehlsreferenz und ihr stdio-Vertrag.
- [Git-Worktrees](./worktrees) – was die Worktree-Werkzeuge einrichten.
- [E-Mail-Erfassung](./mail) und [Insights](./laravel-dumps) – die Funktionen
  hinter den Mail- und Dump-Werkzeugen.
- [Der Daemon](./daemon) – womit Agenten tatsächlich sprechen.
