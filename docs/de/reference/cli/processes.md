# Prozesse {#processes}

`yerd processes` verwaltet die **Prozesse einer Site bei Bedarf**: Befehle wie
`npm run dev` oder `php artisan horizon`, die Yerd bei der ersten Anfrage an die
Site startet, wobei die Anfrage wartet, bis sie bereit sind, und die Yerd
wieder stoppt, wenn die Site im Leerlauf ist. Die Anleitung
[Site-Prozesse](../../guide/site-processes) erklärt ihr Verhalten; diese Seite
listet jeden Befehl und jedes Flag auf.

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd processes list [SITE]` | Die Prozesse aller Sites mit ihrem Zustand auflisten, oder die einer einzelnen Site. | `yerd processes list acme-shop` |
| `yerd processes add <SITE> <NAME> <COMMAND>` | Einer Site einen Prozess hinzufügen. | `yerd processes add acme-shop vite "npm run dev" --ready file:public/hot` |
| `yerd processes edit <SITE> <NAME>` | Einen Prozess ändern. Nur die angegebenen Flags werden geändert. | `yerd processes edit acme-shop vite --ready tcp:5173` |
| `yerd processes remove <SITE> <NAME>` | Einen Prozess entfernen und ihn vorher stoppen. | `yerd processes remove acme-shop vite` |
| `yerd processes start <SITE> [NAME]` | Die Prozesse einer Site starten und warten, bis sie bereit sind (bis zu zwei Minuten). | `yerd processes start acme-shop` |
| `yerd processes stop <SITE> [NAME]` | Die Prozesse einer Site stoppen. | `yerd processes stop acme-shop` |
| `yerd processes restart <SITE> <NAME>` | Einen einzelnen laufenden Prozess für sich neu starten. | `yerd processes restart acme-shop horizon` |
| `yerd processes logs <SITE> <NAME>` | Das Ende des Protokolls eines Prozesses ausgeben. | `yerd processes logs acme-shop vite -n 50` |
| `yerd processes settings <SITE>` | Leerlauf-Timeout und Aufweck-Einstellung einer Site anzeigen oder ändern. | `yerd processes settings acme-shop --idle-timeout 60` |
| `yerd processes defaults` | Die globalen Standards anzeigen oder ändern. | `yerd processes defaults --idle-minutes 30` |

Jeder Befehl akzeptiert `--json` für maschinenlesbare Ausgabe.

```sh
$ yerd processes list
acme-shop: ready, idle timeout 15 min (default), tunnel/LAN wake on (default)
  NAME     KIND    MODE        STATE    PID    COMMAND
  vite     daemon  on_request  running  48213  npm run dev
    ready: file:public/hot
  horizon  daemon  on_request  running  48231  php artisan horizon
```

## add und edit {#add-and-edit}

`add` nimmt die Site, einen Prozessnamen und den Befehl. Der Name besteht aus
Kleinbuchstaben, Ziffern, `-` und `_` (beginnt mit einem Buchstaben oder einer
Ziffer), hat höchstens 32 Zeichen und ist innerhalb der Site eindeutig. Setze
den Befehl in Anführungszeichen: Er läuft über deine Login-Shell unter deinem
Benutzer, mit den PHP-, Node- und Composer-Shims von Yerd vorn im `PATH`.

`edit` nimmt die Site und den aktuellen Namen und ändert nur die Flags, die du
angibst.

| Flag | `add` | `edit` | Bedeutung |
| --- | --- | --- | --- |
| `--kind <run\|daemon>` | ja | ja | `daemon` (Standard) läuft weiter, solange die Site aktiv ist; `run` muss mit 0 beendet sein, bevor die Site ausliefert. |
| `--mode <on-request\|always\|manual>` | ja | ja | `on-request` (Standard) startet mit der ersten Anfrage und stoppt im Leerlauf; `always` startet mit Yerd; `manual` startet nur mit `yerd processes start`. |
| `--cwd <DIR>` | ja | ja | Arbeitsverzeichnis, relativ zum Stammordner der Site. |
| `--no-cwd` | | ja | Wieder aus dem Stammordner der Site ausführen. |
| `--ready <CHECK>` | ja | ja | Wie ein Daemon zeigt, dass er bereit ist: `tcp:<port>`, `file:<path>`, `delay:<secs>` oder `default` (läuft nach dem globalen `alive_secs` noch). |
| `--stop-signal <SIGNAL>` | ja | ja | Das Signal zum sauberen Beenden: `term` (Standard), `int` oder `quit`. Groß-/Kleinschreibung egal, `SIG`-Präfix optional. |
| `--stop-grace <SECS\|default>` | ja | ja | Sekunden zwischen dem Stoppsignal und einem erzwungenen Beenden, oder `default` für das globale `stop_grace_secs`. |
| `--name <NEW_NAME>` | | ja | Den Prozess umbenennen. |
| `--command <COMMAND>` | | ja | Die Befehlszeile ersetzen. |

```sh
yerd processes add acme-shop migrate "php artisan migrate --force" --kind run
yerd processes add acme-shop horizon "php artisan horizon" --stop-grace 70
yerd processes add acme-shop vite "npm run dev" --cwd frontend --ready tcp:5173 --stop-signal int
yerd processes edit acme-shop vite --no-cwd --ready file:public/hot
```

Horizon und `queue:work` beenden bei `SIGTERM` zuerst ihren aktuellen Job, was
bis zum `timeout` der Queue dauern kann (standardmäßig 60 Sekunden). Gib ihnen
ein längeres `--stop-grace`, damit ein Stopp nie einen Job mittendrin abbricht.

Hinzufügen, Ändern oder Entfernen eines Prozesses gilt sofort. Liefen die
`on_request`-Prozesse der Site, stoppt die ganze Gruppe und startet mit der
nächsten Anfrage neu. Ein geänderter `always`-Prozess startet neu, und ein
geänderter `manual`-Prozess bleibt gestoppt, bis du ihn wieder startest.

## start, stop und restart {#start-stop-and-restart}

- `start <SITE>` wärmt die Site auf wie ihre erste Anfrage und startet auch ihre
  `always`- und `manual`-Prozesse. `start <SITE> <NAME>` startet einen einzelnen
  Prozess; nennst du einen `on_request`-Prozess, startet die ganze
  `on_request`-Gruppe der Site, weil sie gemeinsam aufwärmen. Beide warten bis
  zu zwei Minuten, bis die Prozesse bereit sind, und schlagen mit dem Fehler des
  Prozesses fehl, wenn einer fehlschlägt.
- `stop <SITE>` stoppt jeden Prozess der Site. Nennst du einen
  `on_request`-Prozess, stoppt die ganze `on_request`-Gruppe; nennst du einen
  `always`- oder `manual`-Prozess, stoppt nur dieser.
- `restart <SITE> <NAME>` startet einen einzelnen laufenden Prozess neu und
  lässt den Rest der Site weiterlaufen, zum Beispiel Horizon nach einer
  Codeänderung. Ein gestoppter Prozess wird stattdessen gestartet. Ein
  `run`-Prozess lässt sich nicht neu starten, weil er einmal pro Aufwärmen
  läuft. Der Befehl wartet, bis der neue Prozess bereit ist.

## logs {#logs}

```sh
yerd processes logs acme-shop vite        # last 100 lines
yerd processes logs acme-shop vite -n 500
```

`-n, --lines <LINES>` legt fest, wie viele der letzten Zeilen ausgegeben werden
(Standard 100). Die Protokolle liegen im Zustandsverzeichnis von Yerd unter
`site-processes/<site>/<name>.log` und werden beim globalen `log_max_mb` nach
`<name>.log.1` rotiert.

## settings {#settings}

Ohne Flags zeigt `settings` die Prozesse der Site und ihre beiden
Einstellungen. Jedes Flag nimmt einen Wert oder `default`, das die
Überschreibung der Site löscht, sodass der globale Standard gilt.

| Flag | Bedeutung |
| --- | --- |
| `--idle-timeout <MINUTES\|default>` | Minuten ohne Anfragen, bevor `on_request`-Prozesse stoppen. Alias `--idle-minutes`. |
| `--wake-on-shared <on\|off\|default>` | Ob Anfragen über Freigaben und LAN gestoppte Prozesse starten dürfen. Alias `--wake-on-share`. |

```sh
yerd processes settings acme-shop --idle-timeout 60 --wake-on-shared off
yerd processes settings acme-shop --idle-timeout default
```

## defaults {#defaults}

Ohne Flags zeigt `defaults` die globalen Standards und ob jeder davon dem
eingebauten Wert entspricht. Jedes Flag nimmt eine Zahl (oder `true`/`false`)
oder `default`, um den eingebauten Wert wiederherzustellen.

```sh
$ yerd processes defaults
Site process defaults:
  idle_minutes           15  (built-in)
  hold_secs              30  (built-in)
  failure_cooldown_secs  10  (built-in)
  run_timeout_secs       600  (built-in)
  alive_secs             3  (built-in)
  stop_grace_secs        10  (built-in)
  wake_on_shared         true  (built-in)
  log_max_mb             10  (built-in)
```

| Flag | Eingebaut | Bedeutung |
| --- | --- | --- |
| `--idle-minutes <N\|default>` | 15 | Minuten im Leerlauf, bevor `on_request`-Prozesse stoppen. |
| `--hold-secs <N\|default>` | 30 | Sekunden, die eine Anfrage, die nicht vom Browser kommt, gehalten wird, während Prozesse starten. |
| `--failure-cooldown-secs <N\|default>` | 10 | Sekunden, die ein fehlgeschlagener Start seinen Fehler anzeigt, bevor Anfragen ihn erneut versuchen. |
| `--run-timeout-secs <N\|default>` | 600 | Sekunden, die ein `run`-Prozess dauern darf. |
| `--alive-secs <N\|default>` | 3 | Sekunden, die ein Daemon ohne Bereitschaftsprüfung laufen muss, um als bereit zu gelten. |
| `--stop-grace-secs <N\|default>` | 10 | Sekunden zwischen dem Stoppsignal und einem erzwungenen Beenden. |
| `--log-max-mb <N\|default>` | 10 | MiB, die ein Prozessprotokoll erreichen darf, bevor es rotiert wird. |
| `--wake-on-shared <true\|false\|default>` | true | Ob Anfragen über Freigaben und LAN Prozesse starten dürfen. |
| `--reset [<FIELD>]` | | Eingebaute Werte wiederherstellen: alle Felder ohne Wert oder ein einzelnes Feld (`--reset idle-minutes`). Wiederholbar. |

Die eigene Leerlauf- und Aufweck-Einstellung einer Site (siehe
[settings](#settings)) überschreibt den passenden Standard. Änderungen gelten ab
dem nächsten Start oder Stopp.

## Siehe auch {#see-also}

- [Anleitung zu Site-Prozessen](../../guide/site-processes)
- [Projektdatei `[[processes]]`](../project-file#processes), um Prozesse mit
  einem Projekt einzuchecken
- [Konfigurationsdatei `[site_processes]`](../configuration#site-processes) für
  ihre Speicherung
