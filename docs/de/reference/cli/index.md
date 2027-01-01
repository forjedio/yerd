# CLI-Referenz {#cli-reference}

Der Befehl `yerd` ist ein schlanker Client, der über einen lokalen IPC-Socket mit dem Daemon `yerdd` spricht. Fast jeder Unterbefehl entspricht genau einer Daemon-Anfrage: `yerd` prüft deine Argumente lokal, sendet die Anfrage und gibt die Antwort des Daemons entweder als lesbaren Block oder als maschinenlesbares JSON aus.

Diese Referenz dokumentiert jeden Befehl, Unterbefehl, jedes Positionsargument und jede Option genau so, wie die CLI sie definiert. Steht eine Option hier nicht, gibt es sie nicht.

::: tip Tipp
`yerd --help` und `yerd <command> --help` geben immer die maßgebliche, zur installierten Version passende Verwendung aus. Diese Referenz spiegelt diese Oberfläche und erklärt, was jeder Befehl im Hintergrund tut.
:::

## Übersicht {#synopsis}

```sh
yerd [--json] <COMMAND> [ARGS...]
```

### Globale Optionen {#global-flags}

| Option | Beschreibung |
| --- | --- |
| `--json` | Gibt maschinenlesbares JSON statt lesbarem Text aus. Verfügbar bei jedem Befehl außer [`coverage`](./coverage) und [`exec`](./exec), die alles danach (einschließlich `--json`) an das Werkzeug weiterreichen, das sie ausführen. |
| `--help`, `-h` | Gibt die Hilfe zum Befehl aus. |
| `--version`, `-V` | Gibt die Version von `yerd` aus. |

`--json` ist eine globale Option, du kannst sie also vor oder nach den Unterbefehl setzen: `yerd --json status` und `yerd status --json` sind gleichwertig. Im JSON-Modus wird die gesamte Daemon-Antwort als formatiertes JSON ausgegeben; der Exit-Code des Prozesses spiegelt weiterhin Erfolg oder Fehlschlag wider (siehe [Exit-Codes](#exit-codes)).

Die Ausnahmen sind die beiden Durchreich-Befehle. Alles nach [`coverage`](./coverage), `--json` eingeschlossen, geht an PHP, und alles nach dem Werkzeug von [`exec`](./exec) geht an dieses Werkzeug, sodass `yerd exec composer show --json` das JSON von Composer liefert und keine Daemon-Antwort. `yerd which --json` ist *keine* Ausnahme: `which` führt nichts aus, also gehört `--json` dort zu `yerd`.

::: info Info
`yerd` ist die Kommandozeilen-Oberfläche. Der Daemon (`yerdd`) erledigt die eigentliche Arbeit: Er betreibt den Proxy, den DNS-Responder, die PHP-FPM-Pools und die Zertifizierungsstelle. Unter [Der Daemon](../../guide/daemon) steht, wie er läuft, und im [IPC-Protokoll](/developer/ipc-protocol) das Format von Anfragen und Antworten.
:::

## Befehle {#commands}

| Gruppe | Befehle |
| --- | --- |
| [Sites](./sites) | `sites`, `park`, `unpark`, `link`, `unlink`, `root`, `edit`, `term` |
| [Init](./init) | `init` (die `.yerd.toml` eines Projekts anwenden, erstellen oder exportieren) |
| [Domains](./domains) | `domain list`, `domain add`, `domain remove`, `domain primary`, `domain reset` |
| [Proxys](./proxies) | `proxy add`, `proxy edit`, `proxy remove`, `proxy list` |
| [Routing-Regeln](./routes) | `route add`, `route remove`, `route list` |
| [Antwort-Header](./headers) | `header set`, `header remove`, `header list` |
| [Prozesse](./processes) | `processes list`, `add`, `edit`, `remove`, `start`, `stop`, `restart`, `logs`, `settings`, `defaults` |
| [Worktrees](./worktree) | `worktree add`, `worktree list`, `worktree remove`, `worktree wait`, `worktree setup`, `worktree db isolate`, `worktree db share`, `worktree location` |
| [Laravel Rust](./laravel-rust) | `laravel-rust new`, `laravel-rust on`, `laravel-rust off`, `laravel-rust status` |
| [Laravel Go](./laravel-go) | `laravel-go new`, `laravel-go on`, `laravel-go off`, `laravel-go status` |
| [HTTPS](./https) | `secure`, `unsecure` |
| [PHP](./php) | `use`, `install php`, `uninstall php`, `update php`, `restart php`, `list php`, `list parked`, `set php`, `unset php`, `php ext add`/`remove`/`list`, `php ini set`/`unset`/`list`, `php pool set`/`unset`/`list`, [`coverage`](./coverage) |
| [Xdebug](./xdebug) | `xdebug on`, `xdebug off`, `xdebug status`, dazu die Shims `phpdebug` / `php<version>debug` |
| [Exec und Which](./exec) | `exec php`, `exec composer`, `which php` |
| [Tinker](./tinker) | `tinker -e` |
| [Werkzeuge](./tooling) | `tools`, `install tool`, `uninstall tool`, `adminer open`, `adminer domain`, `path install`, `path uninstall`, `path print` |
| [Dienste](./services) | `services`, `service available`, `service install`, `service change-version`, `service uninstall`, `service start`, `service stop`, `service restart`, `service set-port`, `service set`, `service unset`, `service overrides`, `service logs`, `service add`, `service remove`, `service set-autostart`, `service set-site` |
| [Datenbanken](./db) | `db list`, `db create`, `db drop`, `db backup`, `db restore` |
| [S3-Speicher](./s3) | `s3 buckets`, `s3 create-bucket`, `s3 drop-bucket`, `s3 bucket-stats`, `s3 creds` |
| [E-Mails](./mail) | `mail list`, `mail show`, `mail clear` |
| [LAN-Freigabe](./lan) | `lan enable`, `lan disable`, `lan status`, `lan open`, `lan close`, `remote-setup` |
| [Netzwerk](./network) | `network proxy status`, `network proxy set`, `network proxy system`, `network proxy off`, `network proxy test` |
| [Sprache](./language) | `language` (die Oberflächensprache anzeigen oder festlegen) |
| [Tunnel](./tunnel) | `tunnel share`, `tunnel stop`, `tunnel status`, `tunnel login`, `tunnel create`, `tunnel delete`, `tunnel list`, `tunnel route`, `tunnel set-host`, `tunnel password`, `tunnel publish`, `tunnel unpublish` |
| [Diagnose](./diagnostics) | `ping`, `status`, `doctor`, `doctor fix` |
| [Rechteerhöhung](./elevation) | `elevate`, `unelevate`, `tld set`, `tld reset` |
| [Daemon-Steuerung](./daemon) | `restart daemon`, `daemon install`, `daemon start`, `daemon stop` |
| [Selbstaktualisierung](./update) | `update` (eine Selbstaktualisierung von Yerd prüfen/anwenden) |
| [Deinstallation](./uninstall) | `uninstall` (vollständige Selbstdeinstallation), `uninstall php`, `uninstall tool` |

## Exit-Codes {#exit-codes}

`yerd` gibt einen aussagekräftigen Exit-Code zurück und lässt sich so sauber in Skripten und CI einsetzen:

| Code | Bedeutung |
| --- | --- |
| `0` | Erfolg. |
| `1` | Der Daemon hat eine Fehlerantwort geliefert, oder ein `doctor`-Lauf hatte einen Befund mit Schweregrad `Fail`. |
| `2` | Bedienfehler auf Client-Seite (ungültiger Site-Name, ungültige Domain, ungültige PHP-Version, unbekannte/ungültige PHP-Einstellung). |
| `69` | Der Daemon war nicht erreichbar (bei Befehlen außer `doctor`). |
| `74` | Anderer Transport- oder I/O-Fehler. |

`yerd worktree wait` fügt drei hinzu: `3`, wenn der Ordner kein Worktree ist, den Yerd verwaltet, `4`, wenn seine Einrichtung fehlgeschlagen ist oder nicht ausgeführt wurde, und `5`, wenn die Zeit abgelaufen ist; siehe [`worktree wait`](./worktree#wait).

Bei `elevate`/`unelevate` können weitere Codes auftreten: `77`, wenn nicht als root ausgeführt, `69`, wenn die Daten des Daemons nicht abgerufen werden können, `74`, wenn die benachbarten Binärdateien von Helper/Daemon nicht gefunden werden, und `1`, wenn ein privilegierter Schritt fehlgeschlagen ist. `yerd tld` verwendet dieselben Codes, dazu `2` für eine ungültige TLD und `74`, wenn das Ergebnis der Änderung geprüft werden muss; siehe [Die TLD ändern](./elevation#changing-the-tld).

```sh
# Use the exit code in a script
if yerd doctor; then
  echo "yerd is healthy"
else
  echo "yerd reported problems (exit $?)"
fi
```

## JSON-Ausgabe {#json-output}

Übergib `--json`, um die rohe Daemon-Antwort als formatiertes JSON zu erhalten, ideal für Skripte oder für die [Desktop-App](../../guide/desktop-app) und andere Werkzeuge:

```sh
yerd --json status
yerd --json list php --available
yerd --json sites
```

Der Exit-Code im JSON-Modus entspricht genau dem im Textmodus, einschließlich des `Fail`-abhängigen Verhaltens von doctor, sodass du unabhängig voneinander nach dem Code verzweigen und den Inhalt parsen kannst.

## Siehe auch {#see-also}

- [Sites](../../guide/sites): parken oder verknüpfen
- [PHP-Versionen](../../guide/php-versions): PHP installieren, wechseln und anpassen
- [Dienste und Datenbanken](../../guide/services): natives MySQL · MariaDB · Postgres · Redis
- [HTTPS und Zertifikate](../../guide/https): Sites absichern
- [Sites teilen](../../guide/sharing): eine Site über Cloudflare Tunnel unter einer öffentlichen URL veröffentlichen
- [Rechteerhöhung und Berechtigungen](../../guide/elevation): was `sudo yerd elevate` tut
- [Konfigurationsreferenz](../configuration): Schlüssel und Speicherorte der Konfigurationsdatei
- [IPC-Protokoll](/developer/ipc-protocol): die Anfrage-/Antwort-Oberfläche, der jeder Befehl entspricht
- Quellcode: [`forjedio/yerd`](https://github.com/forjedio/yerd)
