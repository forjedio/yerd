# Sites teilen {#sharing-sites}

Yerd kann **eine lokale Site im öffentlichen Internet veröffentlichen**, über
eine sichere HTTPS-URL. So kannst du Zwischenstände teilen, einen Webhook testen
oder direkt von deinem Rechner aus eine Demo zeigen, ohne etwas zu deployen. Das
läuft über einen Tunnel-Anbieter:
[Cloudflare Tunnel](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/)
(`cloudflared`), [ngrok](https://ngrok.com) oder [zrok](https://zrok.io). Jede
Verbindung ist **nur ausgehend**: keine eingehenden Ports, keine
Router-Konfiguration, kein `sudo`. Das passt zum Modell von Yerd ohne Root.

Teilen ist optional und gilt pro Site. Eine Site ist nie aus dem Internet
erreichbar, bis du sie ausdrücklich teilst. Eine Site kann über **mehrere
Anbieter gleichzeitig** geteilt werden: Jede Freigabe bekommt ihre eigene
öffentliche URL, und das Beenden einer Freigabe lässt die anderen weiterlaufen.

Cloudflare hat zwei Stufen, und du kannst beide nutzen:

- **Schnelle Freigabe**: Ein Klick gibt dir eine zufällige URL
  `https://<name>.trycloudflare.com`. Kein Cloudflare-Konto, keine
  Konfiguration, nichts einzurichten. Ideal für eine schnelle Demo oder einen
  einmaligen Webhook-Test.
- **Benannte Tunnel**: ein fester Hostname auf **deiner eigenen**, von
  Cloudflare verwalteten Domain (z. B. `app.example.com`), getragen von einem
  Tunnel in deinem Konto. Ideal, wenn du eine URL willst, die sich nicht ändert.

::: warning Jeder mit der URL erreicht deine Site
Beim Teilen wird deine lokale Site so ausgeliefert, wie sie ist. Solange ein
Tunnel steht, kann jeder, der die URL hat, sie laden, es sei denn, du [setzt ein
Freigabepasswort](#password-protection). Beende den Tunnel, wenn du fertig bist.
URLs von Quick-Tunneln sind nicht zu erraten, aber öffentlich; benannte
Hostnamen sind, was immer du wählst.
:::

## Bevor du teilst {#before-you-share}

Jeder Anbieter betreibt sein eigenes Agent-Binary, und eine Freigabe braucht nur
das des Anbieters, über den sie läuft:

| Anbieter | Binary | Konto nötig |
| --- | --- | --- |
| Cloudflare | `cloudflared` (2023.3.0 oder neuer) | Keins für einen Quick-Link; ein Cloudflare-Konto für [deine eigene Domain](#named-tunnels) |
| ngrok | `ngrok` (3.16.0 oder neuer für eine statische Domain) | Ein ngrok-Authtoken |
| zrok | `zrok2` (zrok v2) | Ein zrok-Konto-Token, einmalig genutzt, um diesen Rechner zu aktivieren |

Alle drei sind verwaltete [Werkzeuge](./tooling): Yerd **lädt sie bei Bedarf
herunter** (offizielle Builds, per Prüfsumme verifiziert) nach `{data}/tools/`.
Keines ist mitgeliefert, und nichts verändert dein System. Eine Kopie, die
bereits in deinem `PATH` liegt, wird erkannt und stattdessen verwendet; sobald
du die eigene Kopie von Yerd installierst, hat diese Vorrang.

```sh
yerd install tool cloudflared
yerd install tool ngrok
yerd install tool zrok
```

Installierte Werkzeuge sind auch Befehle in `{data}/bin` und liegen daher nach
`yerd path install` in deinem `PATH`. Updates erscheinen unter **Werkzeuge** wie
bei jedem anderen Werkzeug (führe in der CLI `yerd install tool <name>` erneut
aus, um zu aktualisieren). Das Deinstallieren eines Werkzeugs wird verweigert,
solange eine Freigabe darüber läuft.

In der Desktop-App installierst, aktualisierst und deinstallierst du sie unter
**Werkzeuge**. Das Panel [Anbieter](#tunnel-providers) der Seite **Teilen**
zeigt, welches Binary jeder Anbieter nutzt (**Yerds Kopie** oder **Im PATH
gefunden**), mit **Werkzeuge öffnen**, wenn es fehlt, und **Aktualisieren**,
wenn ein Update verfügbar ist.

## Tunnel-Anbieter {#tunnel-providers}

Yerd teilt über drei Tunnel-Anbieter: Cloudflare,
[ngrok](https://ngrok.com) und [zrok](https://zrok.io). Jeder hat sein eigenes
Konto und seine eigenen URLs. Auf der Seite **Teilen** öffnet **Anbieter** das
Panel **Tunnel-Anbieter**: Links stehen die Anbieter mit ihrem Status, rechts
die Einstellungen des gewählten Anbieters, und unter der Liste sitzt **Standard
für neue Freigaben**.

| Status | Bedeutung |
| --- | --- |
| **Bereit** | Der Anbieter kann teilen. |
| **Einrichtung nötig** | Das Binary ist da, aber der Kontoschritt fehlt noch (ngrok: kein Authtoken gespeichert; zrok: dieser Rechner ist nicht aktiviert). |
| **Nicht installiert** | Es wurde kein Binary gefunden. Installiere es unter **Werkzeuge** (oder mit `yerd install tool ngrok` / `yerd install tool zrok`). |

Jeder Bereich beginnt mit dem verwendeten Binary (siehe [Bevor du
teilst](#before-you-share)) und einem **Erneut prüfen** für die Zeit nach einer
Installation.

In der CLI gibt `yerd tunnel providers` dieselbe Übersicht aus.

### Cloudflare {#cloudflare}

Der Cloudflare-Bereich zeigt das Binary `cloudflared`, verbindet dein
Cloudflare-Konto und erstellt, startet neu oder entfernt den Tunnel für deine
Domain (siehe [Benannte Tunnel](#named-tunnels)). Quick-Links brauchen kein
Konto, daher ist Cloudflare bereit, sobald `cloudflared` installiert ist.

Beim Deinstallieren von `cloudflared` bleiben dein Cloudflare-Login und deine
Tunnel erhalten.

<ThemedImage light="/images/share-setup-light.webp" dark="/images/share-setup-dark.webp" alt="Der Cloudflare-Bereich im Panel Anbieter: Yerds cloudflared installiert, das Cloudflare-Konto verbunden und der Domain-Tunnel live mit zwei Sites" />

### ngrok {#ngrok}

1. Installiere ngrok unter **Werkzeuge**.
2. Kopiere dein Authtoken von [dashboard.ngrok.com](https://dashboard.ngrok.com)
   und füge es in das Feld **Authtoken** ein, dann **Speichern**.
3. Trage optional deine **Statische Domain** ein (kostenlose Tarife enthalten
   eine), etwa `name.ngrok-free.app`. Ein mit eingefügtes `https://` und ein
   abschließendes `/` werden entfernt. Lass das Feld leer, um die Adresse zu
   nutzen, die ngrok deinem Konto zuweist (bei kostenlosen Tarifen eine feste
   Dev-Domain, die sich zwischen Freigaben nicht ändert).

Das Authtoken wird in der [Konfigurationsdatei](../reference/configuration#tunnel)
von Yerd gespeichert (die nur dein Benutzer lesen kann) und an ngrok als
`NGROK_AUTHTOKEN` übergeben. Es wird nie in dein Shell-Profil oder in die eigene
Konfiguration von ngrok geschrieben, und Yerd zeigt es immer nur maskiert an
(`2fXk••••••••Qa`). **Ersetzen** tauscht es aus, **Token entfernen** löscht es.
ngrok prüft das Token erst, wenn eine Freigabe startet, daher zeigt auch ein
vertipptes Token bis dahin **Bereit** an.

<ThemedImage light="/images/share-providers-ngrok-light.webp" dark="/images/share-providers-ngrok-dark.webp" alt="Der ngrok-Bereich im Panel Anbieter: Yerds ngrok 3.39.13, ein gespeichertes, maskiert angezeigtes Authtoken und die statische Domain acme-demo.ngrok-free.app" />

```sh
pbpaste | yerd tunnel ngrok token          # read the token from stdin
yerd tunnel ngrok domain name.ngrok-free.app
yerd tunnel ngrok token --clear
```

### zrok {#zrok}

zrok wird einmal pro Rechner mit einem zrok-Konto-Token aktiviert:

1. Installiere zrok unter **Werkzeuge**.
2. Kopiere dein Konto-Token von [zrok.io](https://zrok.io), füge es unter
   **Diesen Rechner aktivieren** ein und klicke auf **Aktivieren**.

Yerd führt `zrok2 enable` in **seiner eigenen zrok-Umgebung** im
Datenverzeichnis aus (`{data}/tunnel/zrok`), sodass dein eigenes `~/.zrok2` nie
angefasst wird und ein zrok, das du selbst aktiviert hast, Yerd nicht
beeinflusst. zrok bewahrt das Konto-Token in dieser Umgebung auf; Yerd speichert
keine zweite Kopie. Während `zrok2 enable` läuft (ein paar Sekunden), wird das
Token auf der Kommandozeile übergeben, sodass andere Benutzer auf demselben
Rechner es kurz in der Prozessliste sehen könnten.

**Deaktivieren** führt `zrok2 disable` aus und löst diesen Rechner von deinem
zrok-Konto, sodass du ihn mit einem beliebigen Konto-Token wieder aktivieren
kannst. Verweigert zrok das Deaktivieren (zum Beispiel, weil das Konto-Token
widerrufen wurde), bleibt die lokale Umgebung erhalten, und der Fehler wird
angezeigt.

<ThemedImage light="/images/share-providers-zrok-light.webp" dark="/images/share-providers-zrok-dark.webp" alt="Der zrok-Bereich im Panel Anbieter: Yerds zrok2 2.0.11 mit aktiviertem Rechner und einem Button Deaktivieren" />

```sh
pbpaste | yerd tunnel zrok enable
yerd tunnel zrok disable
```

### Standard-Anbieter {#default-provider}

**Standard für neue Freigaben** (oder
`yerd tunnel default <cloudflare|ngrok|zrok>`) wählt den Anbieter, den eine neue Freigabe nutzt,
sofern du keinen anderen wählst. Anfangs ist das Cloudflare.

## Schnelle Freigabe {#quick-share}

Der schnellste Weg, eine Site online zu bringen:

```sh
yerd tunnel share app        # -> https://calm-river-1234.trycloudflare.com
yerd tunnel status           # see live shares, their provider and URLs
yerd tunnel status --qr      # ... with a QR code under each URL, for a phone
yerd tunnel stop app         # take it back offline
```

`share` nutzt den [Standard-Anbieter](#default-provider) (Cloudflare, sofern du
ihn nicht geändert hast); `--provider cloudflare|ngrok|zrok` wählt einen
anderen. Ein Anbieter, der nicht bereit ist, führt zu einem Fehler, der sagt,
was einzurichten ist; Yerd weicht nie auf einen anderen Anbieter aus. `stop`
ohne `--provider` beendet jede Freigabe der Site (ihre Zuordnung zur eigenen
Domain bleibt unberührt); mit `--provider` nur diese eine.

`share` wartet, bis der Anbieter die Freigabe als online meldet, und gibt dann
die URL aus. Kommt sie nicht online (zum Beispiel ohne Netzwerk), wird die
Freigabe beendet und der Befehl schlägt mit dem Grund fehl, sodass eine als
fehlgeschlagen gemeldete Freigabe nie später doch noch live geht.

Quick-Tunnel sind **flüchtig**:

- Die URL ändert sich bei jedem Start, und sie werden abgebaut, wenn du sie
  beendest oder der Daemon endet. Beim Neustart des Daemons werden sie nie
  wieder aufgenommen.
- Ist ein Quick-Tunnel online und stürzt sein `cloudflared` ab, wird er
  automatisch neu gestartet, aber Cloudflare vergibt bei jedem Neustart eine
  **neue URL**. Die aktuelle findest du mit `yerd tunnel status` (oder auf der
  Seite Teilen).
- Für sie gelten die Grenzen der Cloudflare-Quick-Tunnel (etwa 200 gleichzeitige
  Anfragen und keine Server-Sent Events), sie sind also für die Entwicklung
  gedacht, nicht für Produktionsverkehr.

::: tip „Server IP address could not be found“?
Das liegt am DNS-Resolver deines Rechners, nicht an Yerd: Manche Resolver von
Internetanbietern lösen frische `*.trycloudflare.com`-Namen nicht auf. Stelle
das System-DNS auf `1.1.1.1` oder `8.8.8.8` um, und die URL wird sofort
aufgelöst.
:::

## Über ngrok teilen {#share-through-ngrok}

```sh
yerd tunnel share app --provider ngrok                 # your static domain, if saved
yerd tunnel share blog --provider ngrok --random-url   # your account's ngrok address
yerd tunnel stop app --provider ngrok
```

- Installiere ngrok unter **Werkzeuge** (oder mit `yerd install tool ngrok`).
  Eine Kopie in deinem `PATH` funktioniert auch, muss für eine statische Domain
  aber **ngrok 3.16.0 oder neuer** sein (ältere Agenten kennen das Flag `--url`
  nicht).
- Speichere dein Authtoken im Panel **Anbieter** (oder mit `yerd tunnel ngrok
  token`).
- Ist eine [statische Domain](#ngrok) gespeichert, nutzen Freigaben sie, sofern
  du nicht die **Konto-URL** (`--random-url`) wählst. Nur eine Freigabe kann die
  statische Domain gleichzeitig belegen; die Desktop-App deaktiviert sie, solange
  die Freigabe einer anderen Site sie nutzt, und in der CLI sagt es dir der
  Fehler von ngrok selbst. `--random-url` hilft nur, wenn sich die Adresse
  deines Kontos von der gespeicherten statischen Domain unterscheidet. **Ist**
  die gespeicherte Domain die Dev-Domain deines Kontos (der übliche Fall im
  kostenlosen Tarif), landet `--random-url` auf derselben Domain und schlägt
  genauso fehl; teile die zweite Site dann über einen anderen Anbieter oder eine
  andere ngrok-Domain.
- Ohne statische Domain oder mit `--random-url` nutzt die Freigabe die Adresse,
  die ngrok deinem Konto zuweist. In kostenlosen Tarifen ist das eine feste
  Dev-Domain, sie ändert sich also zwischen Freigaben nicht; `--random-url`
  heißt nur „nutze nicht die gespeicherte statische Domain von Yerd“, nicht „gib
  mir eine neue Adresse“.
- Kostenlose Tarife begrenzen, wie viele Agenten gleichzeitig laufen können,
  daher kann eine zweite ngrok-Freigabe mit einem Fehler von ngrok selbst
  scheitern (zum Beispiel `ERR_NGROK_108`). Yerd zeigt diesen Fehler
  unverändert an.
- Der kostenlose Tarif von ngrok zeigt Browsern vor deiner Site einmalig eine
  Warnseite; Webhooks und API-Clients sind davon nicht betroffen.
- Der lokale Web-Inspector von ngrok (Port 4040) ist für die Freigaben von Yerd
  abgeschaltet, damit mehrere Agenten nie darum konkurrieren.

## Über zrok teilen {#share-through-zrok}

```sh
yerd tunnel share app --provider zrok
yerd tunnel stop app --provider zrok
```

- Installiere zrok unter **Werkzeuge** und [aktiviere zuerst diesen
  Rechner](#zrok). Bis dahin wird eine zrok-Freigabe mit einem Hinweis auf
  `yerd tunnel zrok enable` verweigert.
- Jede zrok-Freigabe ist eine öffentliche Freigabe mit einer **neuen URL bei
  jedem Start**.
- Das Beenden einer Freigabe löscht sie aus deinem zrok-Konto. Eine Freigabe,
  die hart beendet werden musste (weil sie das Stoppsignal fünf Sekunden lang
  ignoriert hat), kann in der zrok-Konsole bleiben, bis zrok sie verfallen lässt.
- Das Deaktivieren von zrok wird verweigert, solange eine zrok-Freigabe läuft,
  und das Deinstallieren von ngrok oder zrok, solange eine Freigabe darüber
  läuft.

Freigaben über ngrok und zrok werden abgebaut, wenn der Daemon endet, und beim
nächsten Start nicht wieder aufgenommen. Ein geänderter [ausgehender
Proxy](./corporate-networks) gilt für Freigaben, die nach der Änderung starten;
starte eine Freigabe neu, damit sie ihn übernimmt.

## Benannte Cloudflare-Tunnel (deine eigene Domain) {#named-tunnels}

Benannte Tunnel veröffentlichen eine Site unter einem **festen Hostnamen auf
einer Domain, die du bereits in Cloudflare verwaltest**. Sie brauchen einmalig
einen Login per Browser in dein Cloudflare-Konto.

::: tip Nur Cloudflare
Benannte Tunnel gibt es nur bei Cloudflare. Am nächsten kommt bei ngrok eine
[statische Domain](#ngrok): Jede ngrok-Freigabe nutzt dieselbe Adresse, aber
sie liegt auf der Domain von ngrok (etwa `name.ngrok-free.app`), nicht auf
deiner, und nur eine Site kann sie gleichzeitig belegen. zrok-Freigaben bekommen
bei jedem Start eine neue URL.
:::

Yerd nutzt einen einzigen gebündelten Tunnel, der jede Site bedient, die du
freigibst (ein Prozess, eine Konfiguration). Du erstellst den Tunnel also einmal
und schaltest dann nur um, welche Sites live sind.

### 1. Dein Cloudflare-Konto verbinden {#_1-connect-your-cloudflare-account}

```sh
yerd tunnel login
```

Das öffnet deinen Browser, damit du Yerd für eine deiner Cloudflare-Zonen
autorisierst. Das Kontozertifikat wird im Datenverzeichnis des Daemons
gespeichert und verlässt nie deinen Rechner. Nach dem Login ermittelt und zeigt
Yerd die **autorisierte Domain** (z. B. `example.com`), damit du weißt, welche
Hostnamen du nutzen kannst.

### 2. Einen Tunnel erstellen {#_2-create-a-tunnel}

```sh
yerd tunnel create my-tunnel
```

Yerd unterstützt jeweils einen benannten Tunnel; entferne ihn, bevor du einen
weiteren erstellst.

### 3. Eine Site freigeben {#_3-expose-a-site}

Lege den DNS-Eintrag für einen öffentlichen Hostnamen auf deiner autorisierten
Domain an und ordne ihm dann eine Site zu:

```sh
yerd tunnel route my-tunnel app.example.com   # create the proxied DNS record
yerd tunnel set-host app app.example.com      # record the mapping, go live
yerd tunnel list                              # show the tunnel, exposed sites, and domain
```

Mehr als das Setzen eines Hostnamens braucht es nicht: Der Daemon startet den
benannten Tunnel, falls er noch nicht läuft. Das Hinzufügen oder Entfernen einer
Site startet den Tunnel nie neu, sodass bereits freigegebene Sites erreichbar
bleiben, während du die anderen änderst.

So beendest du die Freigabe einer Site:

```sh
yerd tunnel set-host app --clear           # remove the mapping
```

Wird der **letzte** Hostname entfernt, stoppt der benannte Tunnel.

### Online bleiben {#staying-online}

Der Daemon überwacht den benannten Tunnel, solange mindestens eine Site einen
Hostnamen hat:

- **Automatischer Neustart.** Beendet sich `cloudflared` oder verliert es die
  Verbindung zu Cloudflare, wird es mit einem Backoff von höchstens 30 Sekunden
  neu gestartet und versucht es so lange weiter wie nötig (auch über stundenlange
  Ausfälle). Einen Zustand des Aufgebens gibt es nicht.
- **Fortsetzen beim Start.** Wenn der Daemon startet, bringt er den benannten
  Tunnel wieder hoch, sofern eine Site einen Hostnamen hat (und du mit einem
  erstellten Tunnel angemeldet bist). Ein verwaistes `cloudflared` von einem
  abgestürzten Daemon wird zuerst gestoppt, damit kein alter Connector eine
  veraltete Konfiguration weiter ausliefert.
- **Stoppen.** `yerd tunnel unpublish` stoppt den Tunnel bis zur nächsten
  Hostnamenänderung oder zum nächsten Daemon-Start. Damit der benannte Tunnel
  über Neustarts hinweg offline bleibt, entferne seine Hostnamen
  (`set-host <site> --clear`). `yerd tunnel publish` startet ihn wieder (einen laufenden
  Tunnel startet es nie neu).

### Tunnel-Zustände {#tunnel-states}

`yerd tunnel status` und die Seite Teilen melden den tatsächlichen Zustand an
der Edge, nicht nur, ob ein Prozess existiert:

| Zustand | Bedeutung |
| --- | --- |
| `connecting` | `cloudflared` startet und hat die Edge von Cloudflare noch nicht erreicht. |
| `online` | Mit der Edge verbunden und bedient Anfragen. |
| `reconnecting` | Er war online, aber die Verbindung zur Edge ist abgerissen; `cloudflared` erholt sich. |
| `failed` | Der Prozess hat sich beendet oder nie verbunden. Wird als `failed, retrying` angezeigt, weil er nach dem Backoff neu gestartet wird. Eine schnelle Freigabe, die gar nicht erst hochkommt, wird stattdessen entfernt und als Fehler gemeldet. |

Ist etwas schiefgegangen, wird der letzte Fehler von `cloudflared` unter dem
Tunnel angezeigt (in der CLI als Zeile `error:`).

## In der Desktop-App {#in-the-desktop-app}

Die [Desktop-App](./desktop-app) hat eine Seite **Teilen** in der Seitenleiste
(auch über die Befehlspalette erreichbar). Sobald eine Site geteilt wird, zeigt
der Eintrag in der Seitenleiste eine Anzahl.

- Die Karten **Anbieter** oben zeigen den Status jedes Anbieters (Cloudflare
  **Verbunden**, ngrok **Token gespeichert**, zrok **Aktiviert** oder **Nicht
  installiert** / **Nicht eingerichtet**); **Verwalten** öffnet das Panel
  Anbieter.
- Darunter listet **Freigaben** jede Freigabe mit dem Symbol des Anbieters, der
  Site, dem Anbieter und der Art (Cloudflare **Quick-Link** oder **Deine
  Domain**, ngrok **Reservierte Domain** oder **Konto-URL**, zrok **Öffentliche
  Freigabe**), einem Statuspunkt und ihrer öffentlichen Adresse. Der Filter
  **Alle / Cloudflare / ngrok / zrok** grenzt die Liste ein. In einem
  schmaleren Fenster wird die Liste zur Tabelle (Site, Anbieter, öffentliche URL
  und Status), und die Details einer Freigabe öffnen sich in einer Seitenleiste.

  <ThemedImage light="/images/share-light.webp" dark="/images/share-dark.webp" alt="Die Seite Teilen mit den Anbieterkarten für Cloudflare, ngrok und zrok, dem Filter Alle / Cloudflare / ngrok / zrok und einem ausgewählten, passwortgeschützten Cloudflare-Quick-Link, dessen Site auch über ngrok geteilt wird" />

- Die Auswahl einer Freigabe zeigt ihre Details: das Anbieter-Badge, die
  **Öffentliche URL** mit **Kopieren**, **Öffnen** und einem QR-Button, der einen Code
  zum Scannen mit dem Handy zeigt (ausgeblendet, solange die Freigabe fehlgeschlagen ist), eine Leiste **Anbieter** /
  **Lokale Site** / **Status** mit dem Zustand der Freigabe (Verbindet, Läuft,
  Verbindet neu, Fehlgeschlagen, neuer Versuch), ihrem letzten Fehler und dem
  verwendeten Binary, die anderen Freigaben der Site unter **… wird auch
  geteilt** (jeweils mit **Öffnen**) sowie **Auch über … teilen** für die
  Anbieter, über die sie noch nicht geteilt wird, etwaige
  [Vorabwarnungen](#preflight-warnings) in Bernstein und Hinweise zu den Grenzen
  eines Cloudflare-Quick-Links oder zur Browser-Warnseite von ngrok. Eine
  Freigabe pro Site hat **Freigabe beenden**; eine Domain-Freigabe hat **Von
  Domain entfernen**, dazu **Tunnel starten**, wenn Sites freigegeben sind, aber
  gar kein Tunnel läuft (zum Beispiel nach `yerd tunnel unpublish`), oder
  **Tunnel neu starten**, wenn er fehlgeschlagen ist. Ein fehlgeschlagener
  Tunnel versucht es ohnehin von selbst erneut; ein Neustart übernimmt ein frisch
  installiertes `cloudflared`. Andere freigegebene Sites werden nie
  unterbrochen.
- Der Schlüssel-Button setzt oder entfernt das
  [Freigabepasswort](#password-protection) der Freigabe. Geschützte Freigaben
  zeigen in der Liste ein Schlüsselsymbol.
- **Site teilen** öffnet einen einzigen Dialog: Wähle eine Site, einen
  **Anbieter** (der Standard ist vorausgewählt; ein Anbieter, der nicht bereit
  ist, bietet **… einrichten** an, was das Panel Anbieter bei ihm öffnet), dann
  die URL. Bei ngrok mit gespeicherter statischer Domain wählst du **Statische
  Domain** oder **Konto-URL**. Wird die Site bereits über einen anderen Anbieter
  geteilt, weist ein Hinweis darauf hin, dass die neue Freigabe eine zweite
  öffentliche URL hinzufügt. Bei Cloudflare wählst du **Quick-Link** oder
  **Deine Domain**. Für deine Domain ist der **Öffentliche Hostname** mit
  `{site}.{your-domain}` vorausgefüllt und muss auf dieser Domain bleiben;
  solange Yerd deine autorisierte Domain nicht kennt, bleibt das Feld leer und
  **Teilen** deaktiviert. Das Teilen legt den DNS-Eintrag an, und der Daemon
  bringt den Tunnel hoch. Das Entfernen der letzten Site baut ihn wieder ab.

  <ThemedImage light="/images/share-new-light.webp" dark="/images/share-new-dark.webp" alt="Der Dialog Site teilen, der portal über ngrok teilt, mit den Anbieterkarten für Cloudflare, ngrok und zrok und der ausgewählten Option Statische Domain" />

- **Anbieter** öffnet das Panel [Tunnel-Anbieter](#tunnel-providers). Sein
  Cloudflare-Bereich enthält den Rest: welches `cloudflared` verwendet wird (mit
  einem Link zu Werkzeuge, um es zu installieren oder zu aktualisieren), das
  Verbinden deines Cloudflare-Kontos sowie das Erstellen, Starten oder Entfernen
  des Tunnels für deine Domain. Die Bereiche für ngrok und zrok richten diese
  Anbieter ein, und **Standard für neue Freigaben** wählt den Standard. Schließt
  du den Verbindungsdialog, bevor du im Browser autorisiert hast, wird der Login
  abgebrochen.
- Das Menü `⋯` jeder Site auf der [Seite Sites](./sites) hat außerdem eine
  Abkürzung **Öffentlich teilen…**, die direkt zum Teilen dieser Site springt,
  ohne erst die Seite Teilen aufzurufen:

  <ThemedImage light="/images/share-site-light.webp" dark="/images/share-site-dark.webp" alt="Das Menü ··· im Site-Inspektor auf der Seite Sites, mit hervorgehobenem Öffentlich teilen…" />

## Wie Anfragen deine Site erreichen {#how-requests-reach-your-site}

Jeder Tunnel, egal bei welchem Anbieter, verbindet sich mit einem eigenen
Listener im Daemon, der nur auf Loopback lauscht, statt mit den Ports, die den
`.test`-Verkehr bedienen. So bricht der Tunnel nicht ab, wenn du während des
Teilens Port-Weiterleitungen oder die [Rechteerhöhung](./elevation) änderst.
Dieser Listener schlägt den **öffentlichen** Hostnamen nach, findet die Site,
zu der er gehört, und liefert sie über dieselbe Pipeline aus wie lokale Anfragen
(Proxy-Regeln, statische Dateien, Routing-Regeln, PHP). Cloudflare, ngrok und
zrok reichen den öffentlichen Hostnamen alle unverändert weiter, daher gelten
dieselbe Site und ihr [Freigabepasswort](#password-protection) bei jedem
Anbieter. Ein öffentlicher Hostname, der keiner Site zugeordnet ist, bekommt
einen `404`.

Für deine Anwendung sieht eine getunnelte Anfrage so aus:

- `HTTP_HOST` und `SERVER_NAME` sind der **öffentliche** Hostname (zum Beispiel
  `app.example.com` oder `calm-river-1234.trycloudflare.com`), nie der
  `.test`-Name, sodass URLs, die deine App erzeugt, auf die öffentliche Adresse
  zeigen.
- `HTTPS=on` und `SERVER_PORT=443`, weil Besucher an der Edge des Anbieters
  HTTPS nutzen. Es gibt keine Weiterleitung von HTTP auf HTTPS, und Frameworks
  brauchen kein konfiguriertes `TrustProxies`, um Host und Schema richtig zu
  erkennen.
- `REMOTE_ADDR` ist für jeden Besucher `127.0.0.1`.

::: danger Nur-Localhost-Werkzeuge werden öffentlich
Weil jeder getunnelte Besucher scheinbar von `127.0.0.1` kommt, ist alles, was
deine App nur für lokale Anfragen aktiviert (Laravel Debugbar, Telescope,
Clockwork, der Profiler von Symfony, eine per IP geschützte Admin-Seite), für
jeden mit der Freigabe-URL sichtbar. Deaktiviere diese Werkzeuge (oder setze ein
[Freigabepasswort](#password-protection)), solange eine Site geteilt wird.
:::

### Laravel {#laravel}

Eine Laravel-Site funktioniert über eine Freigabe größtenteils unverändert: Yerd
übergibt ihr den öffentlichen Host, `HTTPS=on` und Port 443, sodass `url()`,
`route()`, Weiterleitungen und `asset()` ohne `TrustProxies`-Einrichtung auf die
öffentliche Adresse zeigen, und Livewire, Inertia und normale Formulare
funktionieren weiter. Ein paar Dinge brauchen vorher Aufmerksamkeit.

::: warning Baue deine Vite-Assets
Der Dev-Server von Vite (`npm run dev`) läuft auf deinem Rechner unter
`localhost:5173`, den Besucher über eine Freigabe nicht erreichen können, daher
laden Seiten ohne ihr CSS und JS. Stoppe den Dev-Server und führe vor dem Teilen
`npm run build` aus, und baue nach Änderungen am Frontend-Code erneut. Yerd
warnt beim Start einer Freigabe, wenn der Dev-Server läuft (das Web-Root hat
eine Datei `hot`) oder wenn eine Laravel-Site eine Vite-Konfiguration, aber
keinen Produktions-Build hat (`public/build/manifest.json` fehlt). Eine Site,
deren Seiten `@vite` nicht verwenden (etwa die Willkommensseite einer frischen
App), kann die zweite Warnung ignorieren.
:::

::: warning Lege SESSION_DOMAIN nicht auf .test fest
Setzt die `.env` `SESSION_DOMAIN` auf `.app.test`, lehnen Browser das
Session-Cookie auf dem öffentlichen Hostnamen ab, sodass Logins und
CSRF-geschützte Formulare scheitern. Entferne den Wert oder setze ihn auf
`null`, solange du teilst. Yerd warnt beim Start einer Freigabe davor.
:::

::: info Was APP_URL liest, zeigt weiter auf .test
Alles, was eine URL aus `APP_URL` statt aus der aktuellen Anfrage baut, nutzt
weiter die `.test`-Adresse: Links in E-Mails und Benachrichtigungen aus der
Queue, geplante Jobs und `artisan`-Befehle, `Storage::url()` auf der Disk
`public`, eine von dir gesetzte `ASSET_URL` und signierte URLs, die in einer
Queue erzeugt werden. Setze `APP_URL` (und `ASSET_URL`, falls verwendet) auf die
URL der Freigabe, solange du diese testest, und stelle sie danach zurück.
:::

::: info Websockets und SPA-Authentifizierung brauchen eigene Konfiguration
Laravel Reverb und andere Websocket-Server werden von der Freigabe nicht
mitgetragen: Echo verbindet sich mit dem Host, der in dein JS-Bundle eingebaut
ist (etwa `VITE_REVERB_HOST`), daher funktionieren Echtzeitfunktionen nur
lokal. Die cookiebasierte SPA-Authentifizierung von Sanctum braucht den
Hostnamen der Freigabe in `SANCTUM_STATEFUL_DOMAINS`.
:::

::: info Lokale Werkzeuge werden öffentlich
Debugbar, Telescope, das lokale Gate von Horizon, Clockwork und per IP
beschränkte Seiten behandeln jeden getunnelten Besucher als `127.0.0.1` (siehe
die Warnung oben). Schalte sie ab oder setze ein
[Freigabepasswort](#password-protection), solange die Site geteilt wird. Solange
eine Freigabe passwortgeschützt ist, bekommt die eigene Basic- oder
Bearer-Token-Authentifizierung deiner App ihren `Authorization`-Header nicht.
:::

### WordPress {#wordpress}

WordPress baut Links aus seinen gespeicherten Optionen `home` und `siteurl`,
daher würde eine als `https://app.test` installierte Site öffentliche Besucher
normalerweise zurück auf `.test` weiterleiten. Bei getunnelten Anfragen an eine
WordPress-Site injiziert Yerd ein kleines `auto_prepend_file`-Skript, das den
Host in `home` und `siteurl` nur für diese Anfrage durch den öffentlichen
ersetzt (der Pfad jeder URL bleibt erhalten). Lokale `.test`-Anfragen sind nicht
betroffen, und an den Dateien der Site wird nichts geändert.

Grenzen dieser Überschreibung:

- **Nichts wird in die Datenbank geschrieben.** Speicherst du **Settings >
  General** über den Tunnel, bleibt die gespeicherte lokale URL erhalten, sodass
  die Site danach weiter unter `.test` funktioniert. Absolute URLs, die bereits
  in Beitragsinhalten gespeichert sind (Bilder, Links), werden nicht
  umgeschrieben und zeigen weiter auf `.test`.
- **Wechselwirkungen mit `auto_prepend_file`.** Die Überschreibung wird PHP-FPM
  als `PHP_VALUE` pro Anfrage übergeben, das FPM auf dem Worker behält, der sie
  bedient hat. Bis dieser Worker recycelt wird, kann sie ein
  `auto_prepend_file` überdecken, das du in deiner eigenen `php.ini` gesetzt
  hast, und zwar für spätere Anfragen auf demselben Worker (das Skript selbst tut
  bei Anfragen ohne Tunnel nichts). Ein `auto_prepend_file` auf Site-Ebene in
  einer `.user.ini` (zum Beispiel von einem Sicherheits-Plugin) hat dagegen
  Vorrang; in dem Fall greift die Überschreibung der öffentlichen URL nicht. Der
  [WordPress-Login mit einem Klick](./sites#wordpress-one-click-admin-login)
  nutzt denselben Mechanismus und hat dieselbe Eigenschaft.

## Passwortschutz {#password-protection}

Jede geteilte Site kann ein Passwort verlangen. Besucher werden von ihrem
Browser danach gefragt (HTTP Basic Auth); mit dem richtigen Passwort funktioniert
**jeder Benutzername**.

```sh
yerd tunnel password app 's3cret'   # protect app on every tunnel
yerd tunnel password app --clear    # remove it
```

- Das Passwort gilt für die Site bei jeder Freigabe (schnell, benannt, ngrok und
  zrok) und greift ab der nächsten Anfrage, ohne dass etwas neu gestartet wird.
- Beim lokalen Zugriff über `.test` wird nie danach gefragt.
- Yerd prüft das Passwort selbst und entfernt den Header `Authorization`, bevor
  die Anfrage PHP erreicht. Solange eine Freigabe geschützt ist, bekommt deine
  App von getunnelten Anfragen nie einen `Authorization`-Header, daher
  funktioniert ihre eigene Basic- oder Bearer-Token-Authentifizierung (etwa
  einer API) über diese Freigabe nicht.
- Es wird im Klartext in der `0600`-[Konfigurationsdatei](../reference/configuration#tunnel)
  gespeichert und nie an die CLI oder die Desktop-App zurückgegeben. Betrachte
  es als leichtgewichtige Schranke für eine Entwicklungsfreigabe, nicht als
  Authentifizierung für die Produktion. Versuche werden nicht durch ein Rate
  Limit begrenzt.
- Antworten hinter dem Passwort bleiben aus dem gemeinsamen Cache von Cloudflare
  heraus: Yerd markiert sie mit `Cache-Control: private` (und entfernt `public`
  und `s-maxage`) und entfernt Header nach Art von `CDN-Cache-Control`, da der
  Edge-Cache das Passwort nicht als Schlüssel berücksichtigt. Browser cachen
  weiterhin so, wie es deine App oder die
  [Antwort-Header](../reference/cli/headers) vorgeben. Seiten, die die Edge
  zwischengespeichert hat, während die Freigabe offen war, können bis zu ihrem
  Ablauf weiter ausgeliefert werden, setze das Passwort also, bevor du etwas
  teilst, das deine App als öffentlich cachebar markiert.

## Vorabwarnungen {#preflight-warnings}

Wenn eine Freigabe startet (`share`, `set-host`, `publish` oder der Daemon den
benannten Tunnel fortsetzt), prüft Yerd die Site auf Konstellationen, die für
öffentliche Besucher nicht funktionieren, und zeigt eine Warnung: als
`warning:`-Zeilen in der Share- und Status-Ausgabe der CLI und in der
Desktop-App als Benachrichtigung beim Start der Freigabe sowie in Bernstein in
den Details der Freigabe. Warnungen blockieren die Freigabe nie.

- **Vite-Dev-Server läuft.** Das Web-Root hat eine Datei `hot`, daher versuchen
  die Browser der Besucher, Assets von `localhost` auf ihrem eigenen Rechner zu
  laden. Stoppe `npm run dev` und führe vor dem Teilen `npm run build` aus.
- **Kein Vite-Produktions-Build.** Eine Laravel-Site (sie hat eine Datei
  `artisan`) mit einer `vite.config.*`, aber ohne `public/build/manifest.json`.
  Seiten, die Assets mit `@vite` laden, hätten dann kein CSS und JS, also führe
  vor dem Teilen `npm run build` aus.
- **`SESSION_DOMAIN` auf die lokale TLD festgelegt.** Setzt die `.env`
  `SESSION_DOMAIN` auf `.app.test` (oder irgendetwas unter deiner TLD), werden
  Session-Cookies auf dem öffentlichen Hostnamen abgelehnt, und Logins scheitern.
  Entferne den Wert oder setze ihn auf `null`, solange du teilst.

Warnungen werden einmal ermittelt, wenn die Freigabe startet. Nachdem du die
Ursache behoben hast, verschwinden sie beim nächsten Start der Freigabe (beende
sie und teile erneut, oder setze den Hostnamen erneut).

## Einen benannten Tunnel entfernen {#removing-a-named-tunnel}

```sh
yerd tunnel delete my-tunnel
```

Das stoppt den Tunnel, löscht ihn aus deinem Cloudflare-Konto, entfernt seine
lokalen Zugangsdaten und löscht die Zuordnungen der freigegebenen Sites, sodass
du sauber neu anfangen kannst. Die **DNS-Einträge**, die du mit
`set-host`/`route` angelegt hast, werden *nicht* entfernt; lösche sie im
Cloudflare-Dashboard, wenn du sie nicht mehr brauchst.

## Wie es sicher bleibt {#how-it-stays-safe}

- Jeder Tunnel-Agent läuft **ohne Privilegien** als Daemon-Benutzer. Das Teilen
  ruft nie den privilegierten Helper auf und öffnet nie einen öffentlichen
  lauschenden Port: Der Tunnel wählt sich nach außen ein, und der
  Origin-Listener, mit dem er sich verbindet, ist nur an `127.0.0.1` gebunden.
- Das Kontozertifikat und die Zugangsdaten pro Tunnel liegen in einem
  `0700`-Verzeichnis, das dem Daemon gehört; die Desktop-App liest sie nie.
- Nichts wird geteilt, bevor du es verlangst, und Quick-Tunnel sowie ngrok- und
  zrok-Freigaben werden beim Herunterfahren des Daemons abgebaut.
- Das ngrok-Authtoken wird ngrok nur als `NGROK_AUTHTOKEN` übergeben, nie auf
  der Kommandozeile, und Yerd führt ngrok mit einer eigenen Konfigurationsdatei
  aus, sodass deine `ngrok.yml` nie gelesen wird. Gibt ngrok das Token in einem
  Fehler aus, ersetzt Yerd es im gemeldeten Fehler und im Log der Freigabe durch
  `***`, wenn die Freigabe fehlschlägt, abstürzt oder beendet wird. Eine
  Freigabe, die nach der Ausgabe weiterläuft (etwa nachdem das Token widerrufen
  wurde), behält es in ihrem Log, das nur dein Benutzer lesen kann, bis die
  Freigabe endet.

## Befehlsreferenz {#command-reference}

In der [CLI-Referenz zu `yerd tunnel`](../reference/cli/tunnel) findest du
jeden Befehl und jedes Flag. Die gespeicherten Zuordnungen stehen im Abschnitt
`[tunnel]` der [Konfigurationsdatei](../reference/configuration#tunnel).
