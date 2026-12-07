# Laravel Go {#laravel-go}

`yerd laravel-go` legt [Laravel-Go](../../guide/laravel-go)-Sites an und steuert,
wie Yerd sie ausliefert: ob Yerd den Entwicklungsserver der App für dich
ausführt und wie Port, Einrichtung und Go der Site aussehen. Yerd führt ihn
standardmäßig für jede erkannte Site aus, `off` brauchst du also nur, wenn du
die App selbst ausführen willst.

## Übersicht {#synopsis}

```sh
yerd laravel-go new <NAME> [--path DIR] [--database sqlite|postgres|mysql] [--secure]
yerd laravel-go on <SITE>
yerd laravel-go off <SITE>
yerd laravel-go status <SITE>
```

| Befehl | Beschreibung |
| --- | --- |
| `yerd laravel-go new <NAME>` | Eine neue Laravel-Go-App mit der offiziellen Laravel-CLI anlegen und ausliefern. Siehe [Eine Site anlegen](#create-a-site). |
| `yerd laravel-go on <SITE>` | Den `laravel-go`-Prozess der Site wieder hinzufügen, der bei der ersten Anfrage im Site-Ordner `npm install` ausführt, wenn `node_modules` fehlt, und dann `SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev`. Gleicht außerdem ein aktives `APP_URL=` in der `.env` der Site an. |
| `yerd laravel-go off <SITE>` | Den `laravel-go`-Prozess entfernen (und stoppen) und ihn über erneute Scans und Neustarts hinweg aus lassen. Führe die App danach selbst aus. |
| `yerd laravel-go status <SITE>` | Den Port der Site anzeigen, ob Yerd die App ausführt, den manuellen Befehl, eine Zeile, wenn Go fehlt, zu alt ist oder nicht geprüft werden kann, und eine Warnung, wenn `bootstrap/app.go` keine `m.Proxies`-Zeile hat. |

`on` ersetzt einen vorhandenen `laravel-go`-Prozess mit dem aktuellen Port.
`off` auf einer Site ohne den Prozess ist erfolgreich und ändert nichts.

```sh
$ yerd laravel-go status shop
shop: Laravel Go app on 127.0.0.1:8101
Go needs attention: Go 1.26.1 installed at /usr/local/go/bin/go, needs 1.27 or newer. Run `yerd install tool go`, or click Install Go on the Go card in Yerd's Tooling; Yerd's Go goes ahead of it on the PATH.

Yerd runs `npm run dev` on the first request (process laravel-go), after a one-time `npm install` when node_modules is missing. Run it yourself instead: yerd laravel-go off shop

warning: bootstrap/app.go doesn't set m.Proxies, so the app ignores Yerd's X-Forwarded-* headers and builds http:// URLs on HTTPS. Add inside the Middleware func:
  m.Proxies = []string{"127.0.0.1", "::1"}
```

`status` führt dieselbe Go-Prüfung aus, die Yerd vor dem Start des Prozesses
ausführt; alle Meldungen stehen unter [Go 1.27](../../guide/laravel-go#go-1-27).

`--json` gibt die Antwort des Daemons aus: `on` und `off` antworten mit
`{"type":"ok"}`, und `status` antwortet mit

```json
{
  "type": "laravel_go_status",
  "status": {
    "site": "shop",
    "port": 8101,
    "managed": true,
    "manual_command": "SERVER_HOST=127.0.0.1 SERVER_PORT=8101 npm run dev",
    "trust_proxies_hint": "m.Proxies = []string{\"127.0.0.1\", \"::1\"}",
    "go_problem": "Go 1.26.1 installed at /usr/local/go/bin/go, needs 1.27 or newer. ..."
  }
}
```

`trust_proxies_hint` fehlt, wenn `bootstrap/app.go` `m.Proxies` setzt oder
nicht gelesen werden kann, und `go_problem`, wenn mit Go alles in Ordnung ist.

## Eine Site anlegen {#create-a-site}

`yerd laravel-go new <NAME>` führt im Zielordner `laravel new <NAME> --go` aus,
bindet die App an die gewählte Datenbank an, führt `laravel migrate` aus und
registriert die Site. Während des Laufs gibt der Befehl das Protokoll des Jobs
aus. `<NAME>` ist der Name von App und Site: ein Buchstabe, dann Buchstaben,
Ziffern oder `-`; er wird in Kleinbuchstaben umgewandelt, sodass `Shop` zu
`shop` wird. Er erfordert Go 1.27 oder neuer und, sobald eine installiert ist,
Laravel CLI 0.5.0 oder neuer; die neueste Laravel CLI wird bei der ersten
Nutzung heruntergeladen.

| Option | Standard | Beschreibung |
| --- | --- | --- |
| `--path <DIR>` | das aktuelle Verzeichnis | Der Ordner, in dem das Projekt angelegt wird. Ein geparkter Ordner liefert es automatisch aus; jeder andere Ordner verknüpft es. |
| `--database <DB>` | `sqlite` | `sqlite`, `postgres` oder `mysql`. `postgres` und `mysql` installieren und starten bei Bedarf Yerds Dienst und legen eine Datenbank mit dem Namen der Site an. `sqlite` und `mysql` stellen den Treiber in `bootstrap/app.go` um und führen `go mod tidy` aus. |
| `--secure` | aus | Die neue Site über HTTPS ausliefern. |

```sh
$ yerd laravel-go new storefront --path ~/Sites --database mysql
Creating storefront in /Users/me/Sites
$ laravel new storefront --go
...
$ go mod tidy
...
$ laravel migrate --no-interaction
...
serving http://storefront.test
```

`--json` gibt ein Objekt `{"state", "log", "error"}` aus, wenn der Job endet,
und dieselbe Form, wenn der Name ungültig ist oder der Ordner nicht aufgelöst
werden kann. Der Befehl endet mit `0`, wenn die Site angelegt wurde, mit `1`,
wenn der Job fehlschlägt oder abgebrochen wird, und mit `2`, wenn der Name
ungültig ist oder der Ordner nicht aufgelöst werden kann.

Ctrl-C bittet Yerd, das Anlegen abzubrechen, und verfolgt es weiter. Wird vor
dem Ende von `laravel migrate` abgebrochen, stoppt das Anlegen, und der neue
Ordner sowie jede dabei angelegte Datenbank werden entfernt (Exit-Code `1`). Ist
die Migration abgeschlossen, kommt der Abbruch zu spät: Yerd registriert die
Site trotzdem und setzt `APP_URL`, und der Befehl endet mit `0`. Ein zweites
Ctrl-C beendet das Warten (Exit-Code `130`); das Anlegen läuft in jedem Fall im
Hintergrund weiter.

## Fehler {#errors}

| Situation | Fehler |
| --- | --- |
| Die Site existiert nicht oder ist keine Laravel-Go-Site | `not_found` – „`<site>` is not a Laravel Go site“. |
| `on`, während ein anderer Prozess der Site bereits auf ihrem Port wartet | `invalid_path` – „Prozess `<name>` wartet bereits auf Port `<port>`; entferne ihn oder benenne ihn zurück in laravel-go“. |
| Ein ungültiger Site-Name | Bedienfehler (Exit-Code `2`), bevor der Daemon kontaktiert wird. |
| `new` mit einem Namen, der nicht mit einem Buchstaben beginnt oder andere Zeichen als Buchstaben, Ziffern und `-` enthält | Bedienfehler (Exit-Code `2`), bevor der Daemon kontaktiert wird: „Laravel Go app names must start with a letter ...“. |
| `new` ohne Go | „Go ist nicht installiert. Laravel Go braucht Go 1.27 oder neuer: Klicke unter „Neue Site“ oder auf der Go-Karte in den Werkzeugen auf „Go installieren“, oder führe `yerd install tool go` aus.“ |
| `new` mit Go älter als 1.27 | „Go `<version>` installiert, benötigt wird 1.27 oder neuer: ...“, mit Verweis auf „Go aktualisieren“ (Yerds Go) oder „Go installieren“ (dein eigenes Go) und `yerd install tool go`. Eine unbekannte Go-Version oder ein nicht lesbarer Login-`PATH` wird auf dieselbe Weise abgelehnt. |
| `new` mit einer Laravel CLI älter als 0.5.0 | „Laravel CLI `<version>` installiert, für Laravel Go wird 0.5.0 oder neuer benötigt: klicke unter „Neue Site“ auf „Laravel CLI aktualisieren“, oder führe `yerd install tool laravel-cli` aus (oder nutze „Aktualisieren“ in der Laravel-CLI-Zeile in Yerds Werkzeugen, sobald dort ein Update angezeigt wird).“ |
| `new` mit `postgres`/`mysql`, wenn bereits eine Datenbank mit dem Namen der Site existiert | Der Datenbankfehler; nichts wird angelegt. |
| `new` mit einem Namen, den bereits eine Site nutzt, oder einem nicht leeren Zielordner | „eine Site namens ... existiert bereits“ oder „... existiert bereits und ist nicht leer“. |

## Siehe auch {#see-also}

- [Anleitung zu Laravel Go](../../guide/laravel-go) – Erkennung, der Port, Go 1.27 und `APP_URL`.
- [Prozesse](./processes) – `yerd processes logs <SITE> laravel-go` für die Build-Ausgabe.
- [Werkzeuge](./tooling) – `yerd install tool go` und `yerd install tool laravel-cli`.
- [Konfigurationsreferenz](../configuration#laravel-go) – die Tabelle `[laravel_go]`.
