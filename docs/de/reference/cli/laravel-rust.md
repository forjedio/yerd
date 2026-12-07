# Laravel Rust {#laravel-rust}

`yerd laravel-rust` legt [Laravel-Rust](../../guide/laravel-rust)-Sites an und
steuert, wie Yerd sie ausliefert: ob Yerd den Entwicklungsserver der App für
dich ausführt und wie Port und Einrichtung der Site aussehen. Yerd führt ihn
standardmäßig für jede erkannte Site aus, `off` brauchst du also nur, wenn du
die App selbst ausführen willst.

## Übersicht {#synopsis}

```sh
yerd laravel-rust new <NAME> [--path DIR] [--database sqlite|postgres|mysql] [--secure]
yerd laravel-rust on <SITE>
yerd laravel-rust off <SITE>
yerd laravel-rust status <SITE>
```

| Befehl | Beschreibung |
| --- | --- |
| `yerd laravel-rust new <NAME>` | Eine neue Laravel-Rust-App mit der offiziellen Laravel-CLI anlegen und ausliefern. Siehe [Eine Site anlegen](#create-a-site). |
| `yerd laravel-rust on <SITE>` | Den `laravel-rust`-Prozess der Site wieder hinzufügen, der bei der ersten Anfrage im Site-Ordner `npm install` ausführt, wenn `node_modules` fehlt, und dann `SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev`. Gleicht außerdem ein aktives `APP_URL=` in der `.env` der Site an. |
| `yerd laravel-rust off <SITE>` | Den `laravel-rust`-Prozess entfernen (und stoppen) und ihn über erneute Scans und Neustarts hinweg aus lassen. Führe die App danach selbst aus. |
| `yerd laravel-rust status <SITE>` | Den Port der Site anzeigen, ob Yerd die App ausführt, den manuellen Befehl und eine Warnung, wenn `src/app.rs` keinen `trust_proxies`-Aufruf hat. |

`on` ersetzt einen vorhandenen `laravel-rust`-Prozess mit dem aktuellen Port,
sodass ein erneutes Ausführen eine Definition repariert, deren Port von Hand
geändert wurde. `off` auf einer Site ohne den Prozess ist erfolgreich und
ändert nichts.

```sh
$ yerd laravel-rust status my-app
my-app: Laravel Rust app on 127.0.0.1:8100
Yerd does not run it. Start it in the site folder with:
  SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev
or let Yerd run it: yerd laravel-rust on my-app

warning: src/app.rs has no trust_proxies call, so the app will not trust Yerd's X-Forwarded-* headers (HTTPS and host). Add:
  middleware.trust_proxies(["127.0.0.1", "::1"]);
```

`--json` gibt die Antwort des Daemons aus: `on` und `off` antworten mit
`{"type":"ok"}`, und `status` antwortet mit

```json
{
  "type": "laravel_rust_status",
  "status": {
    "site": "my-app",
    "port": 8100,
    "managed": false,
    "manual_command": "SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev",
    "trust_proxies_hint": "middleware.trust_proxies([\"127.0.0.1\", \"::1\"]);"
  }
}
```

`trust_proxies_hint` fehlt, wenn `src/app.rs` `trust_proxies` aufruft oder
nicht gelesen werden kann.

## Eine Site anlegen {#create-a-site}

`yerd laravel-rust new <NAME>` führt im Zielordner `laravel new <NAME> --rust`
aus, bindet die App an die gewählte Datenbank an, führt `laravel migrate` aus
und registriert die Site. Während des Laufs gibt der Befehl das Protokoll des
Jobs aus. `<NAME>` ist der Name von App und Site: ein Buchstabe, dann
Buchstaben, Ziffern oder `-`; er wird in Kleinbuchstaben umgewandelt, sodass
`Blog` zu `blog` wird. Build- und Migrationsschritt haben jeweils bis zu eine
Stunde Zeit.

| Option | Standard | Beschreibung |
| --- | --- | --- |
| `--path <DIR>` | das aktuelle Verzeichnis | Der Ordner, in dem das Projekt angelegt wird. Ein geparkter Ordner liefert es automatisch aus; jeder andere Ordner verknüpft es. |
| `--database <DB>` | `sqlite` | `sqlite`, `postgres` oder `mysql`. `postgres` und `mysql` installieren und starten bei Bedarf Yerds Dienst und legen eine Datenbank mit dem Namen der Site an. |
| `--secure` | aus | Die neue Site über HTTPS ausliefern. |

```sh
$ yerd laravel-rust new storefront --path ~/Sites --database postgres
Creating storefront in /Users/me/Sites
$ laravel new storefront --rust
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
Site trotzdem, setzt `APP_URL`, behält Ordner und Datenbank, und der Befehl
endet mit `0`. Ein zweites Ctrl-C beendet das Warten (Exit-Code `130`); das
Anlegen läuft in jedem Fall im Hintergrund weiter.

## Fehler {#errors}

| Situation | Fehler |
| --- | --- |
| Die Site existiert nicht oder ist keine Laravel-Rust-Site | `not_found` – „`<site>` is not a Laravel Rust site“. |
| `on`, während ein anderer Prozess der Site bereits auf ihrem Port wartet | `invalid_path` – „Prozess `<name>` wartet bereits auf Port `<port>`; entferne ihn oder benenne ihn zurück in laravel-rust“. |
| Ein ungültiger Site-Name | Bedienfehler (Exit-Code `2`), bevor der Daemon kontaktiert wird. |
| `new` mit einem Namen, der nicht mit einem Buchstaben beginnt oder andere Zeichen als Buchstaben, Ziffern und `-` enthält | Bedienfehler (Exit-Code `2`), bevor der Daemon kontaktiert wird: „Laravel Rust app names must start with a letter ...“. |
| `new` ohne Rust oder mit Rust älter als 1.99 | „Laravel Rust braucht Rust 1.99 oder neuer (gefunden: `<version>`): Aktualisiere es über „Aktualisieren“ in der rustup-Zeile in den Werkzeugen oder führe `yerd install tool rustup` aus; falls deine Standard-Toolchain festgelegt ist, führe danach `rustup default stable` aus“ (oder wie du rustup installierst). |
| `new`, wenn `rustc` vorhanden ist, aber nicht läuft (rustup ohne Standard-Toolchain oder eine festgelegte Toolchain, die nicht installiert ist) | „rustc ließ sich nicht ausführen (`<rustc's message>`): Richte die stabile Toolchain über die rustup-Zeile in den Werkzeugen oder mit `yerd install tool rustup` ein, oder installiere die genannte Toolchain“. |
| `new` mit `postgres`/`mysql`, wenn bereits eine Datenbank mit dem Namen der Site existiert | Der Datenbankfehler; nichts wird angelegt. |
| `new` mit einem Namen, den bereits eine Site nutzt, oder einem nicht leeren Zielordner | „eine Site namens ... existiert bereits“ oder „... existiert bereits und ist nicht leer“. |

## Siehe auch {#see-also}

- [Anleitung zu Laravel Rust](../../guide/laravel-rust) – Erkennung, der Port, Neubauten und `APP_URL`.
- [Prozesse](./processes) – `yerd processes logs <SITE> laravel-rust` für die Build-Ausgabe.
- [Konfigurationsreferenz](../configuration#laravel-rust) – die Tabelle `[laravel_rust]`.
