# Ausgehender Proxy {#outbound-proxy}

In Firmennetzen muss der Datenverkehr ins Internet oft über einen HTTP-Proxy
laufen. Yerd stellt eigene ausgehende Anfragen (PHP, Node, pnpm, Bun, Composer,
Dienst-Engines, cloudflared, ngrok und zrok herunterladen, nach Updates suchen,
Sites anlegen)
und kann sie alle über einen Proxy schicken.

## Modi {#modes}

| Modus | Was Yerd tut |
| --- | --- |
| **System** (Standard) | Erkennt den Proxy automatisch (siehe unten). |
| **Manuell** | Nutzt die Proxy-URLs, die du eingibst. |
| **Aus** | Verbindet sich direkt und ignoriert alle Proxy-Umgebungsvariablen. |

Den Modus wechselst du in der Desktop-App unter **Einstellungen ▸ Netzwerk** oder
mit der CLI:

```sh
yerd network proxy status                          # mode, proxy in use, where it came from
yerd network proxy set http://proxy.corp:3128      # manual proxy for HTTP and HTTPS
yerd network proxy set http://a:3128 --https http://b:3129 --no-proxy corp.com,10.0.0.0/8
yerd network proxy system                          # back to automatic detection
yerd network proxy off                             # direct connections only
yerd network proxy test                            # fetch Yerd's release manifest through the proxy
```

## Wie der Modus System den Proxy erkennt {#how-system-mode-detects-the-proxy}

Yerd prüft diese Quellen der Reihe nach und nutzt die erste, die einen Proxy nennt:

1. **Die eigene Umgebung des Daemons**: `http_proxy`, `https_proxy`, `all_proxy`
   und `no_proxy`, klein oder groß geschrieben (Kleinschreibung gewinnt).
   `all_proxy` füllt nur ein Schema aus, das sonst nicht gesetzt ist.
2. **Die Einstellungen des Betriebssystems**: unter macOS **Systemeinstellungen ▸
   Netzwerk ▸ Proxys** (Webproxy und Sicherer Webproxy plus die Ausnahmeliste),
   unter Linux die GNOME-Proxy-Einstellungen (`gsettings org.gnome.system.proxy`).
3. **Deine Login-Shell**: die `*_proxy`-Variablen, die die Startdateien deiner
   Shell exportieren (`~/.zshrc`, `~/.bashrc`, `~/.config/fish/config.fish`, ...).

Die gewählte Quelle zeigen `yerd network proxy status` und die Karte Netzwerk an,
zum Beispiel `http://proxy.corp:8080 (macOS-Systemeinstellungen)`.

Umgebung und Betriebssystem-Einstellungen werden höchstens einmal pro Minute neu
gelesen, sodass ein VPN, das den System-Proxy umschaltet, innerhalb von etwa einer
Minute übernommen wird. Deine Login-Shell wird nur gelesen, wenn Yerd startet,
wenn du die Netzwerkeinstellungen speicherst und wenn du einen Verbindungstest
ausführst.

::: tip Proxy-Exporte deiner Shell geändert?
Nachdem du die Proxy-Variablen in den Startdateien deiner Shell bearbeitet hast,
klicke in der Karte Netzwerk auf **Verbindung testen** (oder führe
`yerd network proxy test` aus) oder starte Yerd neu, damit es sie erneut liest.
:::

KDE-Proxy-Einstellungen werden nicht gelesen; lege den Proxy dort stattdessen manuell fest.

## Was über den Proxy läuft {#what-goes-through-the-proxy}

- Jeder Download und jede Update-Prüfung des Daemons: PHP (einschließlich
  Legacy-Builds und Erweiterungen), Node, pnpm, Bun, Composer, Dienst-Engines
  (einschließlich MongoDB und `mongosh` von MongoDBs eigenen Servern und Feeds
  sowie ClickHouse aus seinen GitHub-Releases: `api.github.com`, `github.com` und
  `release-assets.githubusercontent.com`, und Elasticsearch von Elastic:
  `artifacts-api.elastic.co` und `artifacts.elastic.co`),
  cloudflared, ngrok, zrok, die WordPress-Versionsliste, Yerds eigene
  Selbstaktualisierung und die Cloudflare-API-Aufrufe hinter benannten Tunneln.
- Die Werkzeuge, die der Daemon beim Anlegen von Sites oder Installieren von
  Werkzeugen ausführt: Composer, der Laravel-Installer, WP-CLI, npm, pnpm, Bun
  und git erhalten `HTTP_PROXY`, `HTTPS_PROXY`, `NO_PROXY` (in beiden
  Schreibweisen) und `NODE_USE_ENV_PROXY=1`.
- Die Befehle in Yerds bin-Verzeichnis (`php`, `composer`, `laravel`, `wp`,
  `node`, `npm`, `npx`, `pnpm`, `pnpx`, `bun`, `bunx`, `ngrok`, `zrok2` und
  `mongosh`),
  wenn du sie selbst ausführst. Yerd schreibt den ermittelten Proxy nach
  `network.env` in seinem Datenverzeichnis, und diese Befehle setzen ihn ein,
  **aber nur, wenn deine Shell keinen eigenen Proxy nennt**. Ist eine der
  Variablen `http_proxy`, `https_proxy` oder `all_proxy` (in beliebiger
  Schreibweise) in deiner Umgebung gesetzt, fügt Yerd nichts hinzu, und deine
  Einstellungen gewinnen. Setzt du nur `no_proxy`, fügt Yerd trotzdem seinen
  Proxy hinzu und setzt `no_proxy` und `NO_PROXY` auf deine Einträge, gefolgt von
  seinen eigenen (Loopback und `.test`), sodass deine Ausnahmeliste erhalten
  bleibt.

Den ngrok-Agenten über einen Proxy zu betreiben ist eine kostenpflichtige
ngrok-Funktion: Im kostenlosen Tarif verweigert `ngrok` den Start
(`ERR_NGROK_9009`), sobald Yerd einen Proxy einsetzt. Der kostenlose Tarif
braucht eine direkte Verbindung zu ngrok: Setze den Proxy-Modus auf Aus, in einem
Netz, das ngrok ohne Proxy nach draußen lässt. Eigene Proxy-Variablen in der
Shell zu setzen hilft nicht, da ngrok dann trotzdem über einen Proxy läuft.

Der eigene PHP-Code deiner Sites (Anfragen der App, die du entwickelst) wird
nicht verändert.

## Ausnahmeliste {#bypass-list}

Einige Hosts werden immer direkt erreicht: `localhost`, `127.0.0.1`,
`127.0.0.0/8`, `::1` und jede Site unter deiner Yerd-TLD (`.test`). Deine eigenen
Ausnahmen kommen hinzu, zusammen mit den Einträgen aus der erkannten Quelle (zum
Beispiel der macOS-Liste „Proxy-Einstellungen für diese Hosts & Domains
ignorieren“).

Einträge werden in eine Form gebracht, die curl, Node und Composer gleichermaßen
verstehen:

| Deine Eingabe | Yerd nutzt |
| --- | --- |
| `corp.com` | `corp.com` (die Domain und jede Subdomain) |
| `*.corp.com` | `.corp.com` (die Domain und jede Subdomain) |
| `.corp.com` | `.corp.com` (wie angegeben) |
| `intranet` | `intranet` |
| `169.254/16` | `169.254.0.0/16` |
| `host.corp:8080` | `host.corp` (Ports werden entfernt) |

Das macOS-Kontrollkästchen **Einfache Hostnamen ausschließen** wird nicht
angewendet; trage diese Namen bei Bedarf in die Ausnahmeliste ein.

## Zugangsdaten {#credentials}

Proxys mit **Basic**-Authentifizierung funktionieren, indem du Benutzername und
Passwort in die URL schreibst:

```sh
yerd network proxy set http://alice:s3cret@proxy.corp:3128
```

Kodiere Sonderzeichen im Passwort mit Prozentzeichen (`@` als `%40`, `:` als
`%3A`, `/` als `%2F`). Die URL wird in `yerd.toml` gespeichert, das Yerd nur für
deinen Benutzer lesbar schreibt. Überall sonst (`status`, Desktop-App,
Protokolle, Fehlermeldungen) wird das Passwort als `***` angezeigt.

Bearbeitest du die Einstellungen in der App, zeigt das Passwortfeld weiterhin
`***`; speicherst du, ohne den Host zu ändern, bleibt das gespeicherte Passwort
erhalten. Änderst du Schema, Benutzer, Host oder Port, gib das Passwort erneut
ein.

Zugangsdaten aus den macOS-Systemeinstellungen (im Schlüsselbund abgelegt) und
aus GNOME werden nicht gelesen. Braucht dein Proxy ein Passwort, nutze den Modus
Manuell.

## PAC-Dateien, NTLM und Kerberos {#pac-files-ntlm-and-kerberos}

Yerd wertet keine Proxy-Auto-Config-Skripte (PAC) oder WPAD aus und unterstützt
keine NTLM-, Kerberos- oder Negotiate-Authentifizierung. Betreibe in solchen
Umgebungen einen kleinen lokalen Proxy, der das kann, und verweise Yerd darauf:

- [px](https://github.com/genotrance/px) beherrscht PAC und NTLM/Kerberos und
  lauscht standardmäßig auf `127.0.0.1:3128`.
- [cntlm](https://cntlm.sourceforge.net/) beherrscht NTLM.

```sh
yerd network proxy set http://127.0.0.1:3128
```

Findet der Modus System ein PAC-Skript oder WPAD, aber keinen festen Proxy,
meldet `yerd doctor` `OutboundProxyPacUnsupported`.

SOCKS-Proxys werden nicht unterstützt.

## Firmenzertifikate {#corporate-certificates}

Viele Firmen-Proxys untersuchen HTTPS mit einem eigenen Root-Zertifikat. Yerd
vertraut den Zertifikaten, denen dein Betriebssystem vertraut. Hat die IT diese
Root also im Systemspeicher installiert, funktionieren Downloads über den Proxy
ohne weitere Einrichtung.

## Cloudflare-Tunnel {#cloudflare-tunnels}

Das Teilen einer Site mit `yerd tunnel` nutzt cloudflared, dessen Verbindung zum
Edge von Cloudflare nie über einen HTTP-Proxy läuft, daher brauchen Tunnel
direkten ausgehenden Zugang. Auch die Verwaltungsbefehle von cloudflared
(`tunnel login`, `tunnel
create`, `tunnel route`) erhalten die Proxy-Einstellungen noch nicht. Das
Herunterladen von cloudflared und die Cloudflare-API-Abfragen, die Yerd selbst
ausführt, nutzen den Proxy dagegen schon.

## Fehlerbehebung {#troubleshooting}

- `yerd network proxy test` erkennt den Proxy erneut und lädt darüber Yerds
  Release-Manifest herunter; es gibt den HTTP-Status und den genommenen Weg aus.
  Bei einem Fehler endet es mit Status 1.
- `yerd doctor` warnt mit `OutboundProxyUnreachable`, wenn der verwendete Proxy
  keine Verbindungen annimmt.
- `yerd network proxy off` schaltet die Funktion sofort ab, wenn ein erkannter
  Proxy falsch ist.
