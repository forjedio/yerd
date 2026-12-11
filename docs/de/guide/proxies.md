# Reverse-Proxys {#reverse-proxies}

Yerd kann eine `.test`-Adresse vor einen Dienst setzen, den es nicht selbst
betreibt: einen Reverb-Server, einen Node- oder Vite-Dev-Server, einen
Docker-Container, alles, was bereits auf einem Port lauscht. Der Dienst bekommt
Yerds DNS, sein vertrauenswürdiges HTTPS und einen sauberen `.test`-Hostnamen,
ohne zusätzliche Konfiguration auf Seiten des Dienstes.

Es gibt zwei Formen, und für Laravel-Arbeit willst du meist die zweite:

- Ein **Host-Proxy** gibt einem Dienst einen eigenen
  Hostnamen: `reverb.test` → ein Dienst auf `localhost:8080`.
- Eine **Pfadregel** leitet einen Pfad *einer bestehenden Site* an einen Dienst
  weiter: `myapp.test/app` → ein Dienst, während alle anderen Pfade von
  `myapp.test` weiterhin von PHP bedient werden. So bleibt alles
  **same-origin**, genau das, was Laravel Reverb braucht
  (`wss://myapp.test/app`), damit Cookies und CORS ohne zweite Domain
  funktionieren.

Anders als [Herd](https://herd.laravel.com), das einen nginx-vhost schreibt, ist
der Proxy von Yerd in den eigenen Anfragepfad eingebaut: Es gibt nichts zu
konfigurieren und keinen Webserver neu zu laden.

## Host-Proxys {#whole-host-proxies}

Richte einen neuen `.test`-Host auf einen laufenden Dienst:

```sh
yerd proxy add reverb http://localhost:8080
```

Jetzt erreicht `http://reverb.test/` den Dienst. Stelle ihn genauso über HTTPS
bereit wie eine Site, denn ein Proxy wird über seinen eigenen Namen gesichert:

```sh
yerd secure reverb
# https://reverb.test/  (trusted cert, HTTP redirects to HTTPS)
```

Mit `yerd proxy edit reverb http://localhost:8081` richtest du ihn auf ein
anderes Ziel. Zusätzliche Domains, Wildcards und die HTTPS-Einstellung bleiben
dabei erhalten. Entferne ihn mit `yerd proxy remove reverb`.

### Namen und zusätzliche Domains {#names-and-extra-domains}

Der Name eines Proxys darf **Punkte** enthalten, damit seine eigene Adresse eine
Subdomain sein kann:

```sh
yerd proxy add api.account http://127.0.0.1:9011
# http://api.account.test/
```

Über diese Adresse hinaus kann ein Host-Proxy zusätzliche
Domains, Subdomains und Wildcards haben, genau wie eine Site: über dieselben
[`yerd domain`](../reference/cli/domains)-Befehle, mit dem Proxy-Namen an der
Stelle des Site-Namens:

```sh
yerd proxy add account-dev http://127.0.0.1:48087
yerd domain add account-dev custom-domain.test
yerd domain add account-dev '*.account-dev.test'
yerd domain primary account-dev custom-domain.test
```

`yerd proxy list` zeigt die Domains eines angepassten Proxys darunter an und
markiert die primäre; `yerd domain list` bleibt auf Sites beschränkt. In der
Desktop-App findest du dieselben Steuerelemente in der Karte **Domains** im
Inspektor eines Proxys auf der Seite Proxys.

<ThemedImage light="/images/proxies-light.webp" dark="/images/proxies-dark.webp" alt="Die Seite Proxys: Proxys für ganze Domains und Pfade auf Sites, mit der Route eines Proxys (Weiterleiten an samt Bearbeiten-Schaltfläche), HTTPS-Schalter und Domains im Inspektor" />

Eine Domain kann nur von einer Site oder einem Proxy beansprucht werden.
Beanspruchen zwei dieselbe, werden alle **Sites** vor jedem Proxy berücksichtigt,
und eine explizit hinzugefügte Domain schlägt einen Anspruch auf eine
Standard-Apex-Domain. Ein Proxy, der eine Domain verliert, behält seine übrigen,
und [`yerd doctor`](../reference/cli/diagnostics) meldet jede umstrittene Domain
samt Gewinner.

## Pfadregeln (der Reverb-Fall) {#path-rules-the-reverb-case}

Hänge einen Pfad an eine bestehende Site. Angenommen, `myapp` ist eine
Laravel-App und Reverb läuft auf `:8080`:

```sh
yerd proxy add myapp /app http://127.0.0.1:8080
```

- `https://myapp.test/` und alles andere → **PHP** (Laravel), unverändert.
- `https://myapp.test/app` (und `/app/...`) → **Reverb**, inklusive WebSockets.

Die Regel erbt das TLS der Site: Sobald `myapp` gesichert ist, gilt das auch für
den Pfad `/app`, und dein JS-Client verbindet sich mit `wss://myapp.test/app`
auf demselben Origin. Der vollständige Pfad wird unverändert an den Upstream
weitergereicht (`/app/...` kommt bei Reverb als `/app/...` an), genau wie Reverb
es erwartet.

Mit `yerd proxy edit myapp /app http://127.0.0.1:8081` richtest du eine Regel
auf einen anderen Upstream; Site und Pfad bleiben gleich. Regeln, die ein Dienst
verwaltet (etwa die `/app`-Regel, die der Reverb-Dienst einer Site anlegt),
folgen dem Port des Dienstes und lassen sich nicht direkt bearbeiten: Ändere ihn
stattdessen mit `yerd service set-port reverb:myapp <port>`. Entferne eine Regel
mit `yerd proxy remove myapp /app`.

In der Desktop-App legt **Neuer Proxy** auf der Seite Proxys beide Formen an:
Wähle **Eine ganze Domain** oder **Ein Pfad einer Site**, dann den Namen bzw.
die Site und den Pfad, und den Upstream.

<ThemedImage light="/images/proxies-new-light.webp" dark="/images/proxies-new-dark.webp" alt="Der Dialog Neuer Proxy im Modus Ein Pfad einer Site, der invoicing.test/app an 127.0.0.1:8081 weiterleitet" />

Um den Upstream eines bestehenden Proxys oder Pfads zu ändern, wähle ihn aus und
nutze die Schaltfläche **Bearbeiten** in seiner Zeile „Weiterleiten an“ im
Inspektor. Der Dialog nimmt dieselbe `http://`-Adresse wie Neuer Proxy, und
**Speichern** bleibt deaktiviert, bis sich die Adresse tatsächlich ändert. Ein
Pfad, den ein Dienst verwaltet, zeigt statt der Schaltfläche „Verwaltet von“.

<ThemedImage light="/images/proxies-edit-light.webp" dark="/images/proxies-edit-dark.webp" alt="Der Dialog Upstream bearbeiten für account.test, der die Adresse unter Weiterleiten an von 127.0.0.1:48087 auf 127.0.0.1:48088 ändert" />

## Upstreams und Header {#upstreams-and-headers}

Der Upstream ist `http://host:port` oder `https://host:port`. In der Desktop-App
bedeutet ein fehlendes Schema `http://`, und ein reiner Port (`3000`) bedeutet
diesen Port auf `127.0.0.1`. Bei einem `https://`-Upstream prüft Yerd das
Zertifikat für einen echten öffentlichen Host, **überspringt die Prüfung aber
für einen lokalen Host** (`localhost`, eine Loopback- bzw. private IP oder ein
`.test`-Name), denn dort sind selbstsignierte Dev-Backends die Regel.

Yerd behält den ursprünglichen `Host`-Header bei (viele Upstreams wählen ihre
vhosts danach) und fügt `X-Forwarded-For`, `X-Forwarded-Proto`,
`X-Forwarded-Host` und `X-Real-IP` hinzu. WebSocket-Upgrades werden
durchgereicht. Ist der Upstream nicht erreichbar, antwortet eine Anfrage mit
**`502 Bad Gateway`**, statt zu hängen.

::: warning Du kannst nicht auf Yerd selbst weiterleiten
Ein Ziel, das zurück in Yerd zeigt (ein `.test`-Host oder `localhost` auf dem
Port, auf dem Yerds eigener Proxy lauscht), wird abgelehnt, weil es endlos im
Kreis laufen würde. Richte das Ziel stattdessen auf den echten Port des
Dienstes. Im rootlosen Modus bindet Yerd `8080`/`8443`, ein Dev-Server auf einem
dieser Ports muss also umziehen.
:::

## Antwort-Header {#response-headers}

Ein Host-Proxy kann eigene Antwort-Header hinzufügen, genau wie
[eine Site](./sites#response-headers). Der übliche Fall ist CORS für einen
Frontend-Dev-Server oder eine Node-App, die eine andere lokale Site aufruft. Der
Name einer Site hat Vorrang vor dem eines Proxys: Heißt auch eine Site
`frontend`, ändert der folgende Befehl die Header dieser Site, und der Proxy
ist unter diesem Namen nicht erreichbar, bis die Site entfernt oder umbenannt
wird.

```sh
yerd header set frontend Access-Control-Allow-Origin https://app.test
```

Der Header kommt auf jede Antwort des Proxys, auf all seinen Domains: die
Antworten des Upstreams, Yerds `502`, wenn der Upstream nicht erreichbar ist,
die HTTPS-Weiterleitung und WebSocket-Handshakes. Ein gleichnamiger Header vom
Upstream wird ersetzt. In der Desktop-App hat der Inspektor eines Proxys für
eine ganze Domain eine Karte **Antwort-Header** mit **Header hinzufügen**,
**Bearbeiten** und **Entfernen**. Pfadregeln nehmen keine Header. Die
Validierungsregeln findest du unter [Antwort-Header](../reference/cli/headers).

<ThemedImage light="/images/proxies-header-dialog-light.webp" dark="/images/proxies-header-dialog-dark.webp" alt="Der Dialog Antwort-Header hinzufügen für den Proxy frontend.test, mit dem Namen Access-Control-Allow-Origin und dem Wert https://app.test" />

## Konfiguration auflisten {#listing-what-s-configured}

```sh
yerd proxy list
```

zeigt jeden Host-Proxy und jede Pfadregel pro Site.
`yerd --json proxy list` liefert dieselben Daten als JSON für Skripte oder die
Desktop-App.

Alle Befehle, Flags und Validierungsregeln findest du in der
[CLI-Referenz zu Proxys](../reference/cli/proxies).
