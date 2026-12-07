# Antwort-Header {#response-headers}

Ein **Antwort-Header** ist ein Name und ein Wert, die Yerd jeder Antwort
hinzufügt, die eine Site oder ein [Host-Proxy](./proxies)
ausliefert. Der übliche Grund ist CORS: Ein Frontend auf `app.test`, das eine
API auf `api.test` aufruft, braucht eine API, die mit
`Access-Control-Allow-Origin` antwortet.

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd header set <SITE> <NAME> <VALUE>` | Einen Header auf jeder Antwort der Site oder des Host-Proxys setzen. Einen bereits vorhandenen Namen zu setzen ersetzt ihn. | `yerd header set api Access-Control-Allow-Origin https://app.test` |
| `yerd header remove <SITE> <NAME>` | Einen Header anhand seines Namens entfernen (ohne Beachtung der Groß-/Kleinschreibung). | `yerd header remove api Access-Control-Allow-Origin` |
| `yerd header list [SITE]` | Eigene Antwort-Header auflisten, optional für eine Site oder einen Proxy. | `yerd header list api` |

`<SITE>` ist ein Site-Name oder der Name eines Host-Proxys (Namen mit Punkten wie
`api.account` funktionieren). Wird eine Site mit demselben Namen wie ein Proxy
verknüpft oder geparkt, übernimmt die Site den Namen: Befehle erreichen dann die
Site, und die gespeicherten Header des Proxys bleiben verborgen, bis die Site
wieder weg ist.

```sh
# A frontend on app.test calling a backend on api.test
yerd header set api Access-Control-Allow-Origin https://app.test
yerd header set api Access-Control-Allow-Credentials true
curl -sI http://api.test/ | grep -i access-control

yerd header list api
yerd header remove api access-control-allow-credentials
```

Werte mit Leerzeichen müssen in der Shell in Anführungszeichen stehen:
`yerd header set api Access-Control-Allow-Headers "Content-Type, Authorization"`.

## Wie Header angewendet werden {#how-headers-are-applied}

Ein konfigurierter Header **ersetzt** jeden gleichnamigen Header, der bereits in
der Antwort steht, sodass er genau einmal mit deinem Wert erscheint. Er wird auf
jede Antwort angewendet, die Yerd für die Site erzeugt, auf jeder Domain, auf
der die Site antwortet, und über einen öffentlichen Freigabe-Tunnel:

- PHP-Antworten, unabhängig von ihrem Status (einschließlich der eigenen
  `404`-Antworten der App und ihrer Antworten auf `OPTIONS`-Anfragen);
- statische Dateien und Verzeichnis-Indexseiten;
- Yerds eigene Fehlerseiten für die Site, etwa die `500`, die erscheint, wenn
  PHP nicht erreichbar ist;
- Yerds Weiterleitungen, einschließlich der Weiterleitung von HTTP auf HTTPS
  bei einer abgesicherten Site;
- WebSocket-Handshakes.

Die `401`-Passwortabfrage einer [passwortgeschützten Freigabe](../../guide/sharing#password-protection)
erhält nur deine `Access-Control-*`-Header, damit ein Aufrufer von einem anderen
Origin die `401` lesen kann; jeder andere Header bleibt hinter dem Passwort.
Ein CORS-Preflight (`OPTIONS`) wird ohne Zugangsdaten gesendet, erhält bei
einer geschützten Freigabe also weiterhin die `401`, und der Browser blockiert
die Anfrage.

Antworten, die eine [Proxy-Pfadregel](./proxies) an einen separaten Dienst
weiterleitet, bleiben unverändert. Bei einer passwortgeschützten Freigabe werden
bei jeder Antwort, auch bei Proxy-Pfadregeln, die Caching-Header so angepasst,
dass das CDN der Freigabe sie nie speichert. Yerd beantwortet außerdem nie
selbst eine CORS-Preflight-Anfrage (`OPTIONS`); deine App beantwortet sie, und
die konfigurierten Header werden dieser Antwort hinzugefügt.

::: warning CORS an einer Stelle konfigurieren
Da ein konfigurierter Header den eigenen Wert der App ersetzt, wird bei einer
App, die denselben Header bereits setzt (zum Beispiel setzt Laravels
`HandleCors`-Middleware `Access-Control-Allow-Origin`), deren Wert ersetzt.
Wähle entweder Yerd oder die App als Ort für die CORS-Konfiguration, nicht
beide.
:::

## Host-Proxys {#whole-host-proxies}

Ein [Host-Proxy](./proxies) nimmt Header auf dieselbe Weise an,
zum Beispiel ein Vite- oder Node-Entwicklungsserver auf `frontend.test`, den
eine andere lokale Site aufruft:

```sh
yerd proxy add frontend http://localhost:5173
yerd header set frontend Access-Control-Allow-Origin https://app.test
curl -sI http://frontend.test/ | grep -i access-control
```

Der Header wird jeder Antwort für den Proxy hinzugefügt, auf jeder Domain, jedem
Alias und jeder Wildcard, auf denen er antwortet: den eigenen Antworten des
Upstreams unabhängig von ihrem Status, der `502`, die Yerd liefert, wenn der
Upstream nicht läuft, der Weiterleitung von HTTP auf HTTPS bei einem
abgesicherten Proxy und WebSocket-Handshakes. Ein gleichnamiger Header vom
Upstream wird ersetzt. Die Validierungsregeln unten sind dieselben wie für eine
Site. Das Entfernen des Proxys entfernt auch seine Header.

## Validierung {#validation}

Der Name muss ein gültiger HTTP-Header-Name sein, und der Wert darf nicht leer
sein und keine Steuerzeichen enthalten (ein Tab ist erlaubt); umgebende
Leerzeichen werden entfernt. Header, die Yerd selbst verwaltet, werden
abgelehnt: `Connection`, `Keep-Alive`, `Transfer-Encoding`, `Upgrade`, `TE`,
`Trailer`, `Content-Length`, `Host` und jeder Name, der mit `Proxy-` beginnt.
Ebenso Header, deren Ersetzung die Antwort kaputt machen würde: `Set-Cookie`
(es würde jedes Cookie verwerfen, das die App setzt), `Content-Encoding` und
`Content-Range` (sie beschreiben die Bytes des Bodys) sowie `Location` (es würde
Weiterleitungen kapern).

## Wo Header gespeichert werden {#where-headers-are-stored}

In der Tabelle `[response_headers]` von `yerd.toml` (Schema v25+), nach
Site-Name für verknüpfte Sites und nach Document-Root für geparkte, dieselbe
Aufteilung, die [`yerd route`](./routes) verwendet. Header von Host-Proxys
(Schema v33+) liegen unter `[response_headers.proxy]`, nach Proxy-Name. Header
überstehen das Verknüpfen oder Lösen einer Site und werden verworfen, wenn ihr
geparkter Stamm nicht mehr geparkt ist. Änderungen gelten sofort; ein Neustart
ist nicht nötig.
