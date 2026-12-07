# Proxys {#proxies}

Ein **Reverse-Proxy** stellt einen bereits laufenden Dienst unter einer
`.test`-Adresse von Yerd bereit. So bekommt er dieselbe DNS-Auflösung, dasselbe
HTTPS und dasselbe Browser-Erlebnis wie eine PHP-Site, ohne dass Yerd den Dienst
selbst betreibt. Es gibt zwei Formen:

- Ein **Host-Proxy** ordnet einen neuen Host einem Dienst zu: `reverb.test` →
  ein Reverb-, Node-, Vite- oder Docker-Dienst auf einem Port.
- Eine **Pfadregel** ordnet einen Pfad *auf einer bestehenden Site* einem Dienst
  zu: `myapp.test/app` → ein Dienst, während jeder andere Pfad auf `myapp.test`
  weiter von PHP ausgeliefert wird. Das ist die Same-Origin-Konfiguration, die
  Laravel Reverb erwartet (`wss://myapp.test/app`), sodass Cookies und CORS
  einfach funktionieren.

Die beiden Formen von `yerd proxy add` unterscheiden sich durch die Anzahl der
Argumente: Zwei Argumente legen einen Host-Proxy an, drei hängen eine Pfadregel
an eine Site. `yerd proxy edit` folgt derselben Konvention, um den Upstream
eines bestehenden Proxys zu ändern.

::: tip Suchst du einen Pfad, der stattdessen auf eine *Datei* zeigt?
Eine Proxy-Pfadregel leitet an einen separat laufenden Dienst weiter. Um nicht
zugeordnete URIs unter einem Präfix an eine Datei **innerhalb der Site** zu
schicken, etwa ein verschachteltes `api/index.php` oder `index.html` für eine
JavaScript-SPA, nutze stattdessen [`yerd route`](./routes). Hat eine Site beides
auf demselben Präfix, gewinnt die Proxy-Regel.
:::

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd proxy add <NAME> <URL>` | Einen Host-Proxy anlegen (`<NAME>.test` → `<URL>`). | `yerd proxy add reverb http://localhost:8080` |
| `yerd proxy add <SITE> <PREFIX> <URL>` | Eine Pfadregel hinzufügen: Anfragen unter `<PREFIX>` auf `<SITE>.test` werden an `<URL>` weitergeleitet. | `yerd proxy add myapp /app http://127.0.0.1:8080` |
| `yerd proxy edit <NAME> <URL>` | Den Upstream eines Host-Proxys ändern; Domains, Wildcards und HTTPS bleiben erhalten. | `yerd proxy edit reverb http://localhost:8081` |
| `yerd proxy edit <SITE> <PREFIX> <URL>` | Den Upstream einer Pfadregel ändern. | `yerd proxy edit myapp /app http://127.0.0.1:8081` |
| `yerd proxy remove <NAME>` | Einen Host-Proxy entfernen. | `yerd proxy remove reverb` |
| `yerd proxy remove <SITE> <PREFIX>` | Eine Pfadregel von einer Site entfernen. | `yerd proxy remove myapp /app` |
| `yerd proxy list` | Alle Host-Proxys und Pfadregeln pro Site auflisten. | `yerd proxy list` |

```sh
# Whole-host: front a Reverb server on its own .test domain
yerd proxy add reverb http://localhost:8080
curl http://reverb.test/          # → the Reverb service

# Serve it over HTTPS - a proxy secures exactly like a site
yerd secure reverb
curl https://reverb.test/

# Path rule (the Reverb same-origin case): /app on an existing Laravel site
yerd proxy add myapp /app http://127.0.0.1:8080
# https://myapp.test/        → PHP (Laravel)
# https://myapp.test/app     → Reverb (websockets included)

# Point the path rule at a different port, keeping everything else
yerd proxy edit myapp /app http://127.0.0.1:8081

# List, then remove
yerd proxy list
yerd proxy remove myapp /app
yerd proxy remove reverb
```

Eine Pfadregel übernimmt das TLS ihrer übergeordneten Site: Sicherst du `myapp`
ab (`yerd secure myapp`), ist auch ihre Regel `/app` abgesichert. Ein Host-Proxy
wird unter seinem eigenen Namen abgesichert (`yerd secure reverb` / `yerd
unsecure reverb`), genau wie eine Site.

## Namen und Domains {#names-and-domains}

Der Name eines Host-Proxys darf **Punkte enthalten**, sodass die eigene Adresse
des Proxys eine Subdomain sein kann. Über diese Adresse hinaus trägt ein Proxy
zusätzliche Domains, Subdomains und Wildcards genau wie eine Site, über dieselben
[`yerd domain`](./domains)-Befehle: Gib den Proxy-Namen an, wo sonst ein
Site-Name stünde.

```sh
# A dotted name gives the proxy a subdomain address of its own
yerd proxy add api.account http://127.0.0.1:9011
curl http://api.account.test/

# Extra domains and wildcards, exactly as for a site
yerd proxy add account-dev http://127.0.0.1:48087
yerd domain add account-dev custom-domain.test
yerd domain add account-dev '*.account-dev.test'
yerd domain primary account-dev custom-domain.test
```

`yerd proxy list` zeigt die Domains eines angepassten Proxys in einer
eingerückten Zeile darunter und markiert die primäre, wenn du sie vom Standard
`<name>.<tld>` weg geändert hast. `yerd domain list` bleibt auf Sites
beschränkt.

## Upstreams {#upstreams}

Der Upstream `<URL>` ist `http://host:port` oder `https://host:port`. Der Port
ist nötig, außer beim Standard (`80`/`443`). Bei einem `https://`-Upstream
prüft Yerd das Zertifikat für einen echten öffentlichen Host, **überspringt die
Prüfung aber für einen lokalen Host** (`localhost`, eine Loopback- oder private
IP oder ein `.test`-Name), denn dort sind selbstsignierte Entwicklungs-Backends
die Regel.

Der Anfragepfad wird **unverändert** an den Upstream weitergegeben (ein
nginx-`proxy_pass` ohne angehängten Pfad), daher erreicht auch das Präfix einer
Pfadregel den Upstream: `myapp.test/app/foo` → `<URL>/app/foo`. Yerd behält den
ursprünglichen `Host`-Header bei und fügt die üblichen Header
`X-Forwarded-For`, `X-Forwarded-Proto`, `X-Forwarded-Host` und `X-Real-IP`
hinzu. WebSocket-Verkehr (`Connection: Upgrade`) wird durchgereicht, sodass
Reverb und Vite-HMR funktionieren.

Ist der Upstream nicht erreichbar, liefert eine weitergeleitete Anfrage
**`502 Bad Gateway`**, statt zu hängen.

## Wie eine Anfrage geroutet wird {#how-a-request-routes}

Für einen eingehenden Host ermittelt Yerd eine Site oder einen Host-Proxy und
dann:

- ein **Host-Proxy** leitet jede Anfrage an seinen Upstream weiter (kein PHP);
- eine **Site** mit einer passenden **Pfadregel** leitet diese Anfrage an den
  Upstream der Regel weiter; jeder andere Pfad wird wie gewohnt von PHP
  ausgeliefert. Es gewinnt das längste Präfix, gemessen an Pfadgrenzen, daher
  passt `/app` auf `/app` und `/app/x`, aber **nicht** auf `/apple`.

Kollidiert der Name eines Host-Proxys mit der Apex-Domain einer echten Site,
gewinnt die Site, und der Proxy fällt weg. Jede **andere** umstrittene Domain
wird einzeln entschieden: Eine ausdrücklich hinzugefügte Domain schlägt einen
Anspruch auf eine Standard-Apex-Domain, und bei gleichrangigen Ansprüchen
gewinnt der frühere: Alle Sites werden vor jedem Proxy berücksichtigt, und
Proxys untereinander in der Reihenfolge der Konfiguration. Ein Proxy, der eine
Domain verliert, behält seine anderen. [`yerd doctor`](./diagnostics) meldet
jede umstrittene Domain mit ihrem Gewinner und den unterlegenen Anwärtern.

::: details Prüfungen und Schutzmechanismen im Client
`proxy add` prüft vor dem Verbindungsaufbau die Upstream-URL und bei einer
Pfadregel, ob das Präfix mit `/` beginnt. Ein fehlerhafter Wert scheitert mit
einem Bedienungsfehler (Exit-Code `2`). Der Daemon lehnt ein Ziel ab, das **in
Yerd zurückführen** würde: einen `.test`-Host oder einen Loopback-Host auf einem
der von Yerd gebundenen Proxy-Ports. Ein Proxy-Name, der mit einer bestehenden
Site oder einem Proxy kollidiert, wird mit „existiert bereits“ abgelehnt.

`proxy edit` prüft genau wie `add`. Ein unbekannter Proxy oder eine unbekannte
Pfadregel wird als nicht gefunden gemeldet, und eine abgelehnte Änderung lässt
den bestehenden Upstream unverändert. Regeln, die ein Dienst verwaltet (etwa
`/app` von Reverb), folgen dem Port des Dienstes und lassen sich nicht direkt
ändern; nutze stattdessen `yerd service set-port <service> <port>`.
`proxy list` markiert sie mit `(verwaltet von <service>)`.
:::

## Siehe auch {#see-also}

- [HTTPS und Zertifikate](../../guide/https): wie `secure` ein vertrauenswürdiges Zertifikat ausstellt.
- [Reverse-Proxys](../../guide/proxies): die Schritt-für-Schritt-Anleitung.
- [Domains](./domains): einem Proxy oder einer Site weitere `.test`-Namen geben.
- [Antwort-Header](./headers): Header wie `Access-Control-Allow-Origin` zu einem Host-Proxy hinzufügen.
