# Tunnel {#tunnel}

Die Befehle `yerd tunnel` veröffentlichen eine lokale Site über einen
Tunnel-Anbieter im öffentlichen Internet:
[Cloudflare Tunnel](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/)
(`cloudflared`), ngrok oder zrok. Die Verbindung geht nur nach außen: keine
eingehenden Ports, kein `sudo`. Die Anleitung [Sites teilen](../../guide/sharing)
erklärt das Modell, die beiden Stufen von Cloudflare (Schnelltunnel und benannte
Tunnel) und die anderen Anbieter; diese Seite ist die Befehlsreferenz.

::: info Jeder Anbieter braucht seine Binärdatei
Eine Freigabe braucht den Agenten ihres Anbieters: `cloudflared` (2023.3.0 oder
neuer), `ngrok` oder `zrok2`. Yerd nutzt einen, der schon in deinem `PATH` liegt,
oder `yerd install tool cloudflared|ngrok|zrok` (siehe
[Werkzeuge](./tooling)) lädt den offiziellen Build (mit geprüfter Prüfsumme) in
das Datenverzeichnis des Daemons; mitgeliefert wird keiner. Ist die Kopie von
Yerd installiert, hat sie Vorrang vor einer im `PATH`. Eine schnelle
Cloudflare-Freigabe braucht kein Konto; benannte Tunnel brauchen einmalig
`yerd tunnel login`, ngrok braucht ein Authtoken (`yerd tunnel ngrok token`),
und für zrok muss dieser Rechner aktiviert sein (`yerd tunnel zrok enable`).
:::

## Befehle {#commands}

| Befehl | Beschreibung |
| --- | --- |
| `yerd tunnel share <SITE> [--provider P] [--random-url]` | Eine Site über den Standardanbieter oder über `P` (`cloudflare`, `ngrok`, `zrok`) teilen. |
| `yerd tunnel stop <SITE> [--provider P]` | Das Teilen einer Site beenden (alle ihre Freigaben oder nur die über `P`). |
| `yerd tunnel status [--qr]` | Aktive Freigaben mit ihrem Anbieter und den Installationsstatus von `cloudflared` anzeigen. `--qr` fügt pro Freigabe-URL einen QR-Code hinzu. |
| `yerd tunnel login` | Bei einem Cloudflare-Konto anmelden (öffnet einen Browser), um benannte Tunnel zu nutzen. |
| `yerd tunnel create <NAME>` | Einen benannten Tunnel im angemeldeten Konto anlegen. |
| `yerd tunnel delete <NAME>` | Einen benannten Tunnel löschen und lokal vergessen. |
| `yerd tunnel list` | Den benannten Tunnel, die freigegebenen Sites und die autorisierte Domain auflisten. |
| `yerd tunnel route <TUNNEL> <HOSTNAME>` | Den weitergeleiteten DNS-Eintrag für einen Hostnamen anlegen. |
| `yerd tunnel set-host <SITE> [HOSTNAME] [--clear]` | Den öffentlichen Hostnamen einer Site setzen oder löschen (startet bei Bedarf den benannten Tunnel). |
| `yerd tunnel password <SITE> [PASSWORD] [--clear]` | Das Freigabepasswort einer Site setzen oder löschen. |
| `yerd tunnel publish` | Den benannten Tunnel starten, falls er nicht läuft. Startet einen laufenden Tunnel nie neu. |
| `yerd tunnel unpublish` | Den benannten Tunnel bis zur nächsten Änderung eines Hostnamens oder zum nächsten Start des Daemons stoppen. |
| `yerd tunnel providers` | Tunnel-Anbieter, ihre Bereitschaft und ihre Einstellungen anzeigen. |
| `yerd tunnel ngrok token [TOKEN] [--clear]` | Das ngrok-Authtoken speichern oder löschen (fehlt es, wird es von stdin gelesen). |
| `yerd tunnel ngrok domain <DOMAIN> \| --clear` | Die statische ngrok-Domain speichern oder löschen. |
| `yerd tunnel zrok enable [TOKEN]` | Diesen Rechner für zrok aktivieren (fehlt das Token, wird es von stdin gelesen). |
| `yerd tunnel zrok disable` | Die zrok-Umgebung von Yerd deaktivieren. |
| `yerd tunnel default <cloudflare\|ngrok\|zrok>` | Den Anbieter festlegen, den neue Freigaben standardmäßig verwenden. |

```sh
yerd install tool cloudflared
yerd tunnel share app
yerd tunnel status
yerd tunnel stop app
```

## Schnelltunnel {#quick-tunnels}

### `yerd tunnel share <SITE> [--provider P] [--random-url]` {#yerd-tunnel-share-site-provider-p-random-url}

Veröffentlicht `<SITE>` (einen Site-Namen wie `app` oder ihren Host `app.test`)
über den [Standardanbieter](#yerd-tunnel-default-cloudflare-ngrok-zrok) oder den,
den `--provider` nennt, und gibt die URL zusammen mit etwaigen
[Vorabwarnungen](../../guide/sharing#preflight-warnings) aus. Eine Site kann
gleichzeitig eine Freigabe pro Anbieter haben.

| Option | Beschreibung |
| --- | --- |
| `--provider <cloudflare\|ngrok\|zrok>` | Über diesen Anbieter statt über den Standard teilen. |
| `--random-url` | Nur ngrok: die gespeicherte statische Domain nicht nutzen; die Freigabe bekommt stattdessen die Adresse, die ngrok deinem Konto zuweist. Ist die gespeicherte statische Domain die Dev-Domain deines Kontos, landet das auf derselben Domain und kann daher nicht neben einer Freigabe laufen, die sie schon nutzt; nimm für eine zweite Freigabe einen anderen Anbieter oder eine andere ngrok-Domain. |

Über Cloudflare bekommt die Site eine zufällige URL
`https://<name>.trycloudflare.com`. Der Befehl wartet, bis der Edge von
Cloudflare den Tunnel als online meldet; geht er nicht online, wird die Freigabe
gestoppt, und der Befehl scheitert mit `Tunnel für <site> konnte nicht gestartet werden: <reason>`. Erfordert `cloudflared` (`yerd install tool cloudflared`,
außer ein kompatibles liegt im `PATH`).

Über ngrok nutzt die Freigabe die gespeicherte statische Domain, außer
`--random-url` ist angegeben, und wartet, bis ngrok seine öffentliche URL
protokolliert. Dafür müssen ngrok installiert und ein Authtoken gespeichert sein
(`yerd tunnel ngrok token`); ein Fehler lautet `ngrok-Freigabe für <site> konnte nicht gestartet werden: <reason>`. Über zrok muss der Rechner zuerst aktiviert
sein (`yerd tunnel zrok enable`). Ein Anbieter, der nicht bereit ist, führt zu
einem Fehler, der sagt, was einzurichten ist; auf einen anderen Anbieter wird
nicht ausgewichen.

Jede Freigabe wird bei `stop` oder beim Beenden des Daemons abgebaut. Eine
temporäre URL (ein schneller Cloudflare-Link oder zrok) ändert sich bei der
nächsten Freigabe, und eine abgestürzte Freigabe wird automatisch neu gestartet,
aber mit einer **neuen** URL. Eine ngrok-Freigabe auf der gespeicherten
statischen Domain behält diese Domain über Freigaben und Neustarts hinweg. Eine
ngrok-Freigabe ohne gespeicherte statische Domain oder mit `--random-url` nutzt
die Adresse, die ngrok deinem Konto zuweist: Im kostenlosen Tarif ist das eine
feste Dev-Domain, die sich zwischen Freigaben nicht ändert, in bezahlten
Tarifen hängt es von den Einstellungen des Kontos ab. Nach einem Neustart des
Daemons werden Freigaben nie fortgesetzt. Teilst du eine Site, die schon geteilt
ist (auch eine, die gerade neu versucht wird), bleibt der bestehende Tunnel
erhalten.

### `yerd tunnel stop <SITE> [--provider P]` {#yerd-tunnel-stop-site-provider-p}

Ohne `--provider` werden alle Freigaben der Site abgebaut (schneller
Cloudflare-Link, ngrok, zrok); die Zuordnung der eigenen Domain der Site im
benannten Tunnel bleibt unberührt (dafür gibt es `set-host --clear`). Mit
`--provider` stoppt nur die Freigabe über diesen Anbieter, und die anderen
laufen weiter. Ist die Site nicht geteilt, passiert nichts.

### `yerd tunnel status` {#yerd-tunnel-status}

Listet aktive Freigaben (Site, Anbieter, Zustand, URL/Hostname) und die
installierte Version von `cloudflared` auf (oder dass es nicht installiert ist).
Eine ngrok-Freigabe auf der gespeicherten statischen Domain erscheint als
`ngrok (statische Domain)`; die Zeile des benannten Tunnels als `Cloudflare`.
Die `--json`-Ausgabe sagt außerdem, ob du angemeldet bist und woher
`cloudflared` stammt: `managed` (der eigene Download von Yerd) oder `system`
(in deinem `PATH` gefunden).

`STATE` ist einer dieser Werte:

| Zustand | Bedeutung |
| --- | --- |
| `verbindet` | Startet; noch nicht mit dem Edge des Anbieters verbunden. |
| `online` | Verbunden und liefert aus. (`running` in der `--json`-Ausgabe.) |
| `verbindet neu` | War online; die Verbindung zum Edge ist abgebrochen und wird wiederhergestellt. |
| `fehlgeschlagen` | Der Prozess wurde beendet oder hat sich nie verbunden. Wird als `fehlgeschlagen, neuer Versuch` ausgegeben, da er nach einer Wartezeit von höchstens 30 Sekunden neu gestartet wird. Eine schnelle Freigabe, die gar nicht erst hochkommt, wird stattdessen entfernt und als Fehler gemeldet. |

Eine passwortgeschützte Freigabe ist mit `(Passwort)` markiert. Unter jeder
Zeile zeigt eine Zeile `error: …` den letzten Fehler des Agenten des Anbieters,
und Zeilen `warning: …` zeigen die Vorabwarnungen der Freigabe (beim benannten
Tunnel jeweils mit der Site davor, auf die sie sich beziehen).

`--qr` gibt nach der Tabelle die öffentliche URL jeder Freigabe mit einem QR-Code
zum Scannen mit dem Smartphone aus. Eine Freigabe, die noch auf ihre URL wartet,
bekommt keinen. Die Freigabedetails der Desktop-App haben denselben Code hinter
der QR-Schaltfläche.

```text
cloudflared: 2026.6.1

SITE	PROVIDER	STATE	URL
app	Cloudflare	online	https://calm-river-1234.trycloudflare.com	(password)
  warning: Vite dev server is running (the web root has a `hot` file), ...
app	ngrok (static domain)	online	https://name.ngrok-free.app	(password)
blog	zrok	connecting	-
```

## Benannte Tunnel {#named-tunnels}

Benannte Tunnel liefern einen festen Hostnamen auf einer Domain aus, die du in
Cloudflare verwaltest. Sie nutzen einen gemeinsamen Tunnel für alle
freigegebenen Sites.

### `yerd tunnel login` {#yerd-tunnel-login}

Öffnet einen Browser, um Yerd für eine Cloudflare-Zone zu autorisieren. Das
Kontozertifikat wird im Datenverzeichnis des Daemons gespeichert. Einmal pro
Rechner ausführen.

### `yerd tunnel create <NAME>` {#yerd-tunnel-create-name}

Legt einen benannten Tunnel im angemeldeten Konto an und erfasst ihn lokal. Yerd
unterstützt jeweils einen benannten Tunnel; lösche den bestehenden mit
`delete`, bevor du einen Tunnel mit anderem Namen anlegst.

### `yerd tunnel set-host <SITE> [HOSTNAME] [--clear]` {#yerd-tunnel-set-host-site-hostname-clear}

Ordnet `<SITE>` einem öffentlichen `HOSTNAME` auf deiner autorisierten Domain zu
und speichert die Zuordnung, damit der gemeinsame Tunnel ihn ausliefert. Lege
den DNS-Eintrag für den Hostnamen mit [`route`](#yerd-tunnel-route-tunnel-hostname)
an (die Desktop-App erledigt beides in einem Schritt). `HOSTNAME` ist
**erforderlich, außer** `--clear` ist angegeben. `--clear` entfernt die
Zuordnung der Site (beide schließen sich gegenseitig aus, damit ein vergessener
Hostname sie nicht unbemerkt löscht).

Das Setzen eines Hostnamens startet den benannten Tunnel im Hintergrund, falls
er nicht läuft (wenn du angemeldet bist und einen Tunnel hast); einen laufenden
Tunnel startet es nie neu, sodass andere freigegebene Sites erreichbar bleiben.
Das Löschen des **letzten** Hostnamens stoppt den benannten Tunnel, und er
bleibt auch über Neustarts des Daemons aus, bis wieder ein Hostname gesetzt
wird.

```sh
yerd tunnel set-host app app.example.com
yerd tunnel set-host app --clear
```

### `yerd tunnel publish` / `yerd tunnel unpublish` {#yerd-tunnel-publish-yerd-tunnel-unpublish}

`publish` startet den gemeinsamen benannten Tunnel, falls er nicht läuft, liefert
jede Site mit gesetztem Hostnamen aus und wartet, bis er online ist. Der Befehl
ist idempotent: Ein laufender (oder gerade neu versuchender) Tunnel bleibt
unberührt. Kann sich der Tunnel nicht verbinden, gelingt `publish` trotzdem, und
der Status zeigt `fehlgeschlagen, neuer Versuch` mit dem Fehler, weil der Daemon
es weiter versucht. Sofort scheitert er nur, wenn etwas fehlt: `cloudflared` ist
nicht installiert, du bist nicht angemeldet, es wurde kein Tunnel angelegt,
keine Site hat einen Hostnamen, oder der Origin-Listener des Tunnels läuft
nicht.

`unpublish` stoppt den benannten Tunnel und nimmt alle benannten Sites offline,
**bis zur nächsten Änderung eines Hostnamens oder zum nächsten Start des
Daemons**. Solange eine Site einen Hostnamen hat, startet ihn das Setzen eines
weiteren Hostnamens oder ein Neustart des Daemons wieder; lösche die Hostnamen,
damit er offline bleibt.

### `yerd tunnel password <SITE> [PASSWORD] [--clear]` {#yerd-tunnel-password-site-password-clear}

Schützt `<SITE>` mit einem Freigabepasswort. Besucher über den Tunnel (schnell
oder benannt) werden per HTTP-Basic-Auth danach gefragt; jeder Benutzername
funktioniert. Der lokale Zugriff über `.test` ist nicht betroffen. `PASSWORD` ist
**erforderlich, außer** `--clear` ist angegeben, und `--clear` entfernt das
Passwort (beide schließen sich gegenseitig aus). Passwörter sind 1 bis 128 Byte
lang ohne Steuerzeichen, gelten ab der nächsten Anfrage und werden in der
Konfigurationsdatei mit `0600` gespeichert. Geschützte Sites sind in `status`
und `list` mit `(Passwort)` markiert.

```sh
yerd tunnel password app 's3cret'
yerd tunnel password app --clear
```

::: tip Halte es aus deiner Shell-History heraus
Das Passwort ist ein Positionsargument und landet daher in deiner Shell-History.
Stelle dem Befehl ein Leerzeichen voran (mit `HISTCONTROL=ignorespace` in bash
oder `setopt HIST_IGNORE_SPACE` in zsh), oder setze es stattdessen in der
Desktop-App.
:::

### `yerd tunnel route <TUNNEL> <HOSTNAME>` {#yerd-tunnel-route-tunnel-hostname}

Legt in deiner Cloudflare-Zone den weitergeleiteten CNAME an, der `HOSTNAME` an
`TUNNEL` leitet. Führe ihn einmal pro Hostnamen vor (oder nach) `set-host` aus.

### `yerd tunnel list` {#yerd-tunnel-list}

Zeigt den erfassten benannten Tunnel, die freigegebenen Hostnamen-Zuordnungen
pro Site (geschützte Sites sind mit `(Passwort)` markiert) und die aus deinem
Konto ermittelte **autorisierte Domain**.

### `yerd tunnel delete <NAME>` {#yerd-tunnel-delete-name}

Löscht den benannten Tunnel aus deinem Cloudflare-Konto und vergisst ihn lokal:
Der Prozess wird gestoppt, die Zugangsdaten werden entfernt und die Zuordnungen
der freigegebenen Sites gelöscht. Nur der eine konfigurierte Tunnel kann
gelöscht werden. Die von `set-host`/`route` angelegten DNS-Einträge bleiben in
deinem Konto; entferne sie im Cloudflare-Dashboard, wenn du sie nicht mehr
brauchst.

## Anbieter {#providers}

Diese Befehle konfigurieren die [Tunnel-Anbieter](../../guide/sharing#tunnel-providers).
Tokens werden nie zurückgegeben: Antworten zeigen das ngrok-Authtoken maskiert.

### `yerd tunnel providers` {#yerd-tunnel-providers}

Zeigt den Status jedes Anbieters (`bereit`, `Einrichtung nötig`,
`nicht installiert`), die verwendete Binärdatei (`(Yerd)` für die Kopie von
Yerd, `(PATH <path>)` für eine in deinem `PATH` gefundene, plus ein in den
Werkzeugen wartendes Update) und seine Einstellungen, danach den Standard für
neue Freigaben. `--json` gibt die Antwort des Daemons unverändert aus.

```text
PROVIDER    STATUS       BINARY                                  SETTINGS
Cloudflare  ready        cloudflared 2026.6.1 (Yerd)             account connected
ngrok       ready        ngrok 3.18.4 (PATH /opt/homebrew/bin/ngrok)  token 2fXk••••••••Qa, domain demo.ngrok-free.app
zrok        needs setup  zrok2 2.0.11 (Yerd)                     not enabled

default for new shares: Cloudflare
```

### `yerd tunnel ngrok token [TOKEN] [--clear]` {#yerd-tunnel-ngrok-token-token-clear}

Speichert das ngrok-Authtoken in der Konfiguration von Yerd, von wo es als
`NGROK_AUTHTOKEN` an ngrok übergeben wird. Lass das Token weg, um es von stdin
zu lesen; so bleibt es aus deiner Shell-History heraus (in einem Terminal fragt
Yerd danach, ohne deine Eingabe anzuzeigen):

```sh
pbpaste | yerd tunnel ngrok token
yerd tunnel ngrok token 2fXk...
yerd tunnel ngrok token --clear
```

Das Token muss aus 1 bis 256 sichtbaren ASCII-Zeichen ohne Leerzeichen bestehen.

### `yerd tunnel ngrok domain <DOMAIN> | --clear` {#yerd-tunnel-ngrok-domain-domain-clear}

Speichert die optionale statische Domain als reinen Hostnamen: Ein eingefügtes
`https://` und ein abschließender `/` werden entfernt, und ein leerer Wert löscht
sie. `--clear` entfernt sie.

```sh
yerd tunnel ngrok domain name.ngrok-free.app
yerd tunnel ngrok domain --clear
```

### `yerd tunnel zrok enable [TOKEN]` {#yerd-tunnel-zrok-enable-token}

Führt `zrok2 enable` mit deinem zrok-Konto-Token in der eigenen zrok-Umgebung von
Yerd aus (`{data}/tunnel/zrok`), sodass `~/.zrok2` unberührt bleibt. Lass das
Token weg, um es von stdin zu lesen. Scheitert, wenn dieser Rechner schon
aktiviert ist (deaktiviere ihn zuerst) oder zrok nicht installiert ist.

```sh
pbpaste | yerd tunnel zrok enable
```

### `yerd tunnel zrok disable` {#yerd-tunnel-zrok-disable}

Führt `zrok2 disable` aus und löst diesen Rechner vom zrok-Konto. Lehnt zrok das
ab (etwa bei einem widerrufenen Token), bleibt die lokale Umgebung erhalten, und
der Grund wird ausgegeben. Solange eine zrok-Freigabe läuft, wird der Befehl
verweigert; stoppe sie zuerst (`yerd tunnel stop <SITE> --provider zrok`).

### `yerd tunnel default <cloudflare|ngrok|zrok>` {#yerd-tunnel-default-cloudflare-ngrok-zrok}

Legt den Anbieter fest, den neue Freigaben verwenden, sofern kein anderer
gewählt wird.

::: tip Desktop-App
Die Seite **Teilen** der Desktop-App (unter **Integrationen**) steuert all das
mit einer durchsuchbaren Site-Auswahl, einem Freigabeschalter pro Site, dem
Live-Zustand der Tunnel und Freigabepasswörtern pro Site. Siehe die Anleitung
[Sites teilen](../../guide/sharing).
:::
