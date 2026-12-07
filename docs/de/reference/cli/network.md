# Netzwerk {#network}

`yerd network proxy` steuert den ausgehenden HTTP-Proxy, den Yerd für seine
eigenen Downloads, Update-Prüfungen und die Werkzeuge nutzt, die es ausführt.
Wie die Erkennung, die Ausnahmeliste und Zugangsdaten funktionieren, erklärt die
[Anleitung zum ausgehenden Proxy](/de/guide/corporate-networks).

## Befehle {#commands}

| Befehl | Beschreibung |
| --- | --- |
| `yerd network proxy status` | Den Modus, den verwendeten Proxy (Passwort geschwärzt) und seine Herkunft sowie die Ausnahmeliste anzeigen. |
| `yerd network proxy set <URL> [--https <URL>] [--no-proxy <HOSTS>]` | Einen manuellen Proxy verwenden. HTTPS nutzt denselben Proxy, außer `--https` ist angegeben. `--no-proxy` nimmt eine durch Kommas getrennte Liste und ersetzt deine Ausnahmeeinträge. |
| `yerd network proxy system` | Den Proxy automatisch erkennen (der Standard). Gespeicherte manuelle URLs bleiben erhalten. |
| `yerd network proxy off` | Direkt verbinden und Proxy-Umgebungsvariablen ignorieren. Gespeicherte manuelle URLs bleiben erhalten. |
| `yerd network proxy test` | Den Proxy neu erkennen (einschließlich deiner Login-Shell) und `https://files.yerd.app/latest.json` über ihn abrufen. Endet bei einem Fehler mit `1`. |

Alle Befehle akzeptieren `--json`, das die Antwort des Daemons als JSON ausgibt.

## Beispiele {#examples}

```sh
yerd network proxy set http://proxy.corp:3128 --no-proxy corp.com,10.0.0.0/8
yerd network proxy set http://alice:s3cret@proxy.corp:3128
yerd network proxy set http://127.0.0.1:3128      # a local px or cntlm
yerd network proxy status
yerd network proxy test
```

`URL` ist `http://` oder `https://`, mit optionalem `user:password@` und Port.
Das Schema ist standardmäßig `http`, der Port 80 bzw. 443. Pfade, Query-Strings
und SOCKS-URLs werden abgelehnt.
