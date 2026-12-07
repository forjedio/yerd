# Routing-Regeln {#routing-rules}

Eine **Routing-Regel** besagt: URIs unter einem Pfadpräfix, die keiner echten
Datei entsprechen, werden von einem Ziel *innerhalb der Site* bearbeitet. Sie
ist das Gegenstück für lokale Dateien zu einer [Proxy-Pfadregel](./proxies),
die an einen separat laufenden Dienst weiterleitet.

Zwei Formen, ein Mechanismus:

- Ein **verschachtelter Front-Controller**: `/api` → `api/index.php`, für ein
  altes PHP-Portal, dem eine API gewachsen ist (eine Yii-, CodeIgniter- oder
  Slim-App in einem Unterverzeichnis). Anfragen wie `POST /api/user/login`
  erreichen die verschachtelte App mit unveränderter ursprünglicher URI, sodass
  ihr eigener Router sie bearbeiten kann.
- Eine **JavaScript-SPA**: `/` → `index.html`, sodass Deep Links der History-API
  wie `/dashboard/settings` die App-Shell ausliefern statt eines 404.

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd route add <SITE> <PREFIX> <TARGET>` | Eine Regel hinzufügen: URIs unter `<PREFIX>` ohne echte Datei werden von `<TARGET>` bearbeitet. | `yerd route add portal /api api/index.php` |
| `yerd route remove <SITE> <PREFIX>` | Eine Regel anhand ihres Pfadpräfixes entfernen. | `yerd route remove portal /api` |
| `yerd route list [SITE]` | Routing-Regeln auflisten, optional für eine einzelne Site. | `yerd route list portal` |

```sh
# A legacy portal with a Yii API mounted at /api
yerd route add portal /api api/index.php
curl -X POST http://portal.test/api/user/login   # → api/index.php

# A Vite/Vue/React build: deep links serve the app shell
yerd route add dashboard / index.html
curl http://dashboard.test/settings/profile      # → index.html

yerd route list
yerd route remove portal /api
```

## Wie eine Regel angewendet wird {#how-a-rule-is-applied}

Genau wie `try_files $uri $uri/ <target>` von nginx:

1. Eine **echte Datei** gewinnt. `portal.test/api/openapi.json` liefert diese
   Datei aus, wenn sie auf der Festplatte existiert, ob mit oder ohne Regel.
2. Ein **echtes Verzeichnis** bekommt weiterhin seine Weiterleitung mit
   abschließendem Schrägstrich und sein eigenes `index.php` oder `index.html`.
3. Erst dann greift die Regel, und das Ziel bearbeitet die Anfrage.

`<TARGET>` ist ein Pfad relativ zum Web-Root der Site, nie ein absoluter Pfad
und nie mit `..`. Er wird bei jeder Anfrage gegen das echte Dateisystem
geprüft, daher wird ein Symlink, der außerhalb des Document-Roots der Site
landet, abgelehnt statt ausgeliefert oder ausgeführt.

Präfixe werden an Pfadgrenzen verglichen, und das längste Präfix gewinnt:
`/api` passt auf `/api` und `/api/user`, aber nicht auf `/apix`, und eine Site
mit `/` und `/api` schickt `/api/user` an die Regel `/api`. Ein Präfix `/`
fängt alles ab.

Ein `.php`-Ziel läuft als Front-Controller über PHP-FPM und akzeptiert **jede**
HTTP-Methode; deshalb funktioniert `POST /api/user/login`. Jedes andere Ziel
wird als statische Datei ausgeliefert und beantwortet nur `GET` und `HEAD`;
alles andere bekommt `405 Method Not Allowed`.

::: warning Ein fehlendes Asset unter einer Regel `/` liefert 200, nicht 404
Mit einer Auffangregel `/` → `index.html` liefert eine Anfrage nach einem
tatsächlich fehlenden `/assets/app.js` `index.html` mit `200` aus, daher meldet
der Browser einen JavaScript-Syntaxfehler statt eines sauberen 404. Das ist
Absicht und entspricht dem Verhalten von `try_files` und dem eigenen
Vorschauserver von Vite: Die Regel kann „eine Route, die die SPA bearbeitet“
nicht von „einem Asset, das hätte gebaut werden sollen“ unterscheiden, ohne
anhand der Dateiendung zu raten. Lässt sich ein Skript nicht parsen, prüfe, ob
das Asset gebaut wurde.
:::

## Automatisches SPA-Routing {#automatic-spa-routing}

Eine Site, deren Web-Root eine `index.html` und **keine** `index.php` enthält,
bekommt automatisch Routing für die History-API, ohne konfigurierte Regel.
Verknüpfe eine gebaute Vue-, React- oder Svelte-App, und ihre Deep Links
funktionieren sofort.

Eine hinzugefügte `index.php` schaltet das ab, sodass eine PHP-App nie von einer
verirrten `index.html` verdeckt wird.

## Im Vergleich zu den anderen Routing-Befehlen {#compared-with-the-other-routing-commands}

| | Was er tut |
| --- | --- |
| `yerd route` | Nicht zugeordnete URIs unter einem Präfix → **eine Datei innerhalb der Site**. |
| [`yerd proxy`](./proxies) | Ein ganzer Host oder ein Pfadpräfix → **ein separat laufender Dienst** über HTTP. |
| `yerd front-controller <site> on\|off` | Ob Anfragen eine benannte `.php` direkt ausführen dürfen oder durch das einzige `index.php` der Site laufen müssen. |

Routing-Regeln funktionieren in beiden Front-Controller-Modi. Hat eine Site
eine Proxy-Pfadregel und eine Routing-Regel auf demselben Präfix, gewinnt die
Proxy-Regel: Sie greift ein, bevor die PHP-Auflösung überhaupt läuft.

## Wo Regeln gespeichert werden {#where-rules-are-stored}

In der Tabelle `[route_rules]` von `yerd.toml` (ab Schema v21), mit dem
Site-Namen als Schlüssel für verknüpfte Sites und dem Document-Root für
geparkte, genau wie bei [`[proxy_rules]`](./proxies) und `[domains]`. Regeln
bleiben erhalten, wenn eine Site verknüpft oder die Verknüpfung aufgehoben
wird, und fallen weg, wenn ihr geparktes Stammverzeichnis nicht mehr geparkt
ist. Änderungen gelten sofort; ein Neustart ist nicht nötig.
