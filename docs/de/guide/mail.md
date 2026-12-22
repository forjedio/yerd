# E-Mail-Erfassung {#mail-capture}

Yerd bringt einen eingebauten **SMTP-Server zur E-Mail-Erfassung** mit: eine
lokale Senke, die jede E-Mail abfängt, die deine Apps „versenden“, und sie für
dich zur Ansicht aufbewahrt, ganz wie bei Herd. Richte den Mailer deiner App
darauf aus, und Passwort-Resets, Bestellbestätigungen und Benachrichtigungen aus
der Queue landen in Yerd statt in einem echten Postfach. Nichts wird je
weitergeleitet: **abgefangene E-Mails verlassen nie deinen Rechner**.

Es ist das Gegenstück zu Mailpit / MailHog / Mailtrap für die lokale
Entwicklung, nur dass du nichts installieren oder starten musst: Es ist Teil des
[Daemons `yerdd`](./daemon), der ohnehin schon deine Sites, PHP, HTTPS und DNS
betreibt.

## In der Desktop-App {#in-the-desktop-app}

<ThemedImage light="/images/mail-light.webp" dark="/images/mail-dark.webp" alt="Die Seite E-Mails: der Posteingang neben einer HTML-Bestellbestätigung im Tab Vorschau, mit ihrem PDF-Anhang und einem blockierten externen Bild" />

Die [Desktop-App](./desktop-app) zeigt die E-Mail-Erfassung auf einer eigenen
Seite **E-Mails** in der Seitenleiste. Dort steuerst
du die Erfassung am komfortabelsten und liest, was abgefangen wurde.

- Die Seite ist der **Posteingang**: links die abgefangenen Nachrichten
  (ungelesene mit einem Punkt markiert und neben **Posteingang** gezählt),
  rechts die geöffnete Nachricht. In einem schmalen Fenster wird die Liste zur
  Tabelle, und eine Nachricht öffnet sich in einer Seitenleiste.
- Die Werkzeugleiste zeigt den **Erfassungsstatus**: **Erfasst auf 2525**, wenn
  der Listener läuft, **Port 2525 belegt**, wenn die Erfassung an ist, der Port
  beim Start aber belegt war, oder **Erfassung aus**. Direkt nachdem du die
  Erfassung umgeschaltet hast, steht dort **Yerd neu starten zum Anwenden**, bis
  der Daemon neu startet.
- **Einrichtung** enthält den Schalter **Ausgehende E-Mails erfassen**, die
  SMTP-Adresse mit dem Link **Port ändern** zu Einstellungen ▸ Anwendungsports
  (beide Änderungen greifen beim nächsten Neustart des Daemons) und die
  Mail-Schlüssel für die Laravel-`.env` (`MAIL_HOST`, `MAIL_PORT`, …) zum
  Kopieren, mit bearbeitbarem Absendernamen und Absenderadresse.
- **Alle Apps** filtert den Posteingang auf eine sendende App (den
  Anzeigenamen des Absenders, sonst die Site, die sie gesendet hat, sonst die
  Adresse), und der Papierkorb-Button löscht alle abgefangenen Nachrichten.
- Der Abdocken-Button öffnet das separate Fenster **E-Mails** mit demselben
  Posteingang und Reader, damit du abgefangene E-Mails neben Editor und Browser
  behalten kannst.

<ThemedImage light="/images/mail-setup-light.webp" dark="/images/mail-setup-dark.webp" alt="Der Dialog zur E-Mail-Einrichtung: der Erfassungsschalter, die SMTP-Adresse mit Port ändern und die Laravel-.env-Schlüssel, ausgefüllt aus Absendername und -adresse" />

In einem schmalen Fenster wird der Posteingang zu einer Tabelle mit sendender
App, Empfänger und Uhrzeit, und eine Nachricht öffnet sich in einer Seitenleiste
darüber:

<ThemedImage light="/images/mail-compact-light.webp" dark="/images/mail-compact-dark.webp" alt="Die Seite E-Mails in einem schmalen Fenster, die abgefangene E-Mails als Tabelle auflistet" />

Abgefangene E-Mails werden als **gelesen oder ungelesen** geführt. Neue
Nachrichten zählen zu einem Ungelesen-Badge, das an drei Stellen erscheint: als
Pill am Eintrag **E-Mails** in der Seitenleiste (ein Klick darauf öffnet das
Fenster E-Mails), als orangefarbener Punkt am Tray-Symbol und als Eintrag
**E-Mails (N)** im Tray-Menü. Ein Klick auf eine Nachricht markiert sie als
gelesen, und ungelesene Nachrichten sind in der Liste hervorgehoben (die beim
Öffnen automatisch ausgewählte Nachricht bleibt ungelesen, bis du sie
anklickst). So zeigt das Badge immer, was du dir noch nicht angesehen hast.

## Über die Kommandozeile {#from-the-command-line}

```sh
# Mail capture is already on (loopback SMTP on 127.0.0.1:2525).
# Point your app's mailer at it, send a mail, then:

yerd mail list          # newest-first table of captured emails
yerd mail show 000003   # one email's headers + body
yerd mail clear         # delete everything captured so far
```

## Standardmäßig aktiviert {#on-by-default}

Die E-Mail-Erfassung ist **standardmäßig aktiviert**. Der Daemon bindet beim
Start einen kleinen SMTP-Listener auf `127.0.0.1:2525` (den `DEFAULT_MAIL_PORT`):
keine Einrichtung, keine Rechteerhöhung, keine `.test`-Auflösung nötig. Er
spricht gerade genug SMTP für einen Entwicklungs-Mailer (`EHLO`, `MAIL FROM`,
`RCPT TO`, `DATA`, `QUIT`); es gibt **weder AUTH noch TLS**, und jeder
Empfänger wird akzeptiert.

::: info Nur lokal, nie weitergeleitet
Der Server ist eine *Senke*, kein Relay. Eine abgefangene Nachricht wird auf die
Festplatte geschrieben und zur Ansicht bereitgestellt. Sie wird nie an einen
echten Mailserver weitergeleitet, daher kannst du die E-Mail-Abläufe deiner App
ohne jedes Risiko testen, dass eine verirrte Nachricht einen echten Menschen
erreicht.
:::

::: tip Ein Bind-Fehler ist nicht fatal
Ist Port `2525` schon belegt (etwa durch ein anderes Erfassungswerkzeug),
protokolliert der Daemon eine Warnung und läuft weiter, ohne dass die Erfassung
*lauscht*. Ein belegter Mail-Port legt deine Sites nie lahm. `yerd status`
zeigt, ob der Listener tatsächlich gebunden ist.
:::

## Eine App auf Yerd ausrichten {#pointing-an-app-at-yerd}

Konfiguriere den Mailer deiner App so, dass er einfaches SMTP an
`127.0.0.1:2525` spricht, ohne Authentifizierung und ohne Verschlüsselung. Bei
einer Laravel-App sind das vier Zeilen in der `.env`:

```ini
MAIL_MAILER=smtp
MAIL_HOST=127.0.0.1
MAIL_PORT=2525
MAIL_ENCRYPTION=null
# No MAIL_USERNAME / MAIL_PASSWORD - the capture server has no auth.
```

Sende eine E-Mail (einen Passwort-Reset, `php artisan tinker` +
`Mail::raw(...)`, einen Job aus der Queue), und sie wird sofort abgefangen. Jedes
Framework und jede Sprache funktioniert genauso: alles, was SMTP ohne Auth und
ohne TLS an einen Loopback-Port senden kann.

::: warning Richte keine Produktion darauf aus
Das ist eine Bequemlichkeit für die Entwicklung, ohne Authentifizierung und ohne
Transportverschlüsselung. Der Server bindet nur an Loopback und ist nicht dafür
gedacht, aus einem Netzwerk erreichbar zu sein. Belasse diese Einstellungen in
deiner lokalen `.env`.
:::

## Abgefangene E-Mails in der CLI lesen {#reading-captured-mail-from-the-cli}

Drei Unterbefehle decken den üblichen Ablauf ab. Die genauen Ausgabeformate
findest du in der [CLI-Referenz zu E-Mails](../reference/cli/mail).

```sh
yerd mail list
# ID      FROM                        SUBJECT
# 000003  Example <hi@example.com>    Password Reset
# 000002  shop@acme.test              Your order shipped
# 000001  no-reply@acme.test          Welcome
```

`yerd mail list` gibt eine Tabelle mit `ID`, `FROM` und `SUBJECT` aus, neueste
zuerst. Übergib eine ID an `yerd mail show`, um eine Nachricht zu lesen:

```sh
yerd mail show 000003
# From:    Example <hi@example.com>
# To:      you@app.test
# Subject: Password Reset
#
# Your OTP is 416063.
```

`show` gibt die Header und den **Textinhalt** aus. Hat eine Nachricht nur einen
HTML-Inhalt (keinen Klartextteil), zeigt sie einen kurzen Hinweis auf den
Viewer in der GUI, der sie darstellen kann. `yerd mail clear` löscht alle
abgefangenen E-Mails.

::: tip Maschinenlesbare Ausgabe
Wie jeder `yerd`-Befehl akzeptieren die Mail-Befehle das globale Flag `--json`
für Skripte: `yerd mail list --json` gibt die Metadaten der abgefangenen E-Mails
als JSON aus, und `yerd mail show <id> --json` die vollständig dekodierte
Nachricht (Header und beide Inhalte).
:::

## Der Viewer {#the-viewer}

Der Reader auf der Seite **E-Mails** der [Desktop-App](./desktop-app) und im
eigenständigen Fenster **E-Mails** (geöffnet über den Abdocken-Button der Seite
E-Mails, das Ungelesen-Badge in der Seitenleiste, den Tray-Eintrag **E-Mails**
oder ⇧⌘M) dekodiert jede Nachricht für dich: den gerenderten **HTML**-Inhalt im
Tab **Vorschau**, den rohen HTML-Quelltext als Text unter **HTML**, den
Klartextinhalt unter **Text** und alle Header unter **Header**. In der GUI kannst du Nachrichten lesen, einzeln löschen, alles
leeren, **Dateianhänge** öffnen und **http(s)-, mailto- und tel-Links** in
HTML- und Klartextinhalten folgen (sie öffnen sich im Browser bzw. Handler
deines Betriebssystems).

<ThemedImage light="/images/mails-light.webp" dark="/images/mails-dark.webp" alt="Das eigenständige Fenster E-Mails mit einer geöffneten Passwort-Reset-E-Mail" />

Der HTML-Inhalt wird mit **DOMPurify** bereinigt und im Reader in einem
**Shadow DOM** gerendert (damit Link-Klicks unter macOS WKWebView zuverlässig
funktionieren). Öffnungsfähige `http(s)`- / `mailto`- / `tel`-Links werden
markiert und über den Browser bzw. Handler des Betriebssystems geöffnet;
seiteninterne `#section`-Links scrollen in der Nachricht, und jeder andere Link
tut nichts, sodass eine Nachricht die App nie navigieren kann. Die Nachricht
bleibt in ihrem Bereich: Ihre Styles können nichts über den Rest des Fensters
legen. Inline-Bilder, auf die per `cid:` verwiesen wird, werden als
`data:`-URLs eingebettet. Externe Bilder, Stylesheets, CSS-Hintergründe
(einschließlich `image-set()`) und `background`-Attribute von Tabellen (etwa ein
über `https://` ausgeliefertes Logo) sind **standardmäßig blockiert**, damit
schon das Öffnen einer Nachricht nicht „nach Hause telefonieren“ kann. Lokale
Inhalte werden immer geladen: Alles auf deiner Yerd-TLD (ein Logo unter
`https://shop.test/logo.png`), `localhost` oder einer Loopback-Adresse liefert
dein eigener Rechner aus. Eine Leiste neben den Tabs sagt, was blockiert wurde
(zum Beispiel „1 externes Bild blockiert“); mit **Laden** holst du es, wenn du
es willst, und mit **Ausblenden** blockierst du es wieder. Der Tab **Header**
listet diese URLs unter **Externe Inhalte** auf.

Solange die **Vorschau** offen ist, ändert ein Umschalter **Auto / Hell / Dunkel**
neben den Tabs nur die Darstellung der Nachricht selbst, nie das Design der App,
und merkt sich deine Wahl. **Auto** folgt deinem System; **Hell** und **Dunkel**
wenden die eigenen hellen bzw. dunklen Styles der Nachricht an. Eine Nachricht
ohne dunkle Styles sieht in jedem Modus gleich aus.

<ThemedImage light="/images/mail-headers-light.webp" dark="/images/mail-headers-dark.webp" alt="Der Tab Header einer abgefangenen E-Mail mit allen Headern und dem blockierten Tracking-Bild unter Externe Inhalte" />

Nicht eingebettete Anhänge erscheinen in einem Band unter dem Nachrichtenkopf
und öffnen sich mit der Standard-App des Betriebssystems; **Löschen** entfernt
die geöffnete Nachricht nach einer Bestätigung. Eine Nachricht, deren Inhalt
nicht gelesen werden kann (zum Beispiel weil die `.eml`-Datei fehlt), bietet im
Reader trotzdem **Löschen** an.

## Konfiguration {#configuration}

Die Einstellungen der E-Mail-Erfassung stehen in deiner
[Konfigurationsdatei](../reference/configuration) in einer Tabelle `[mail]`:

```toml
[mail]
enabled = true
port = 2525
```

Beide Schlüssel haben Standardwerte (aktiviert, Port `2525`), daher
funktioniert auch eine Konfiguration, die vor der E-Mail-Erfassung geschrieben
wurde, und eine Standardinstallation schreibt gar keine Tabelle `[mail]`.
Normalerweise bearbeitest du das nicht von Hand, sondern steuerst es über die
[Desktop-App](./desktop-app), die die Konfiguration synchron hält.

::: warning Änderungen gelten ab dem nächsten Neustart des Daemons
Eine Portänderung oder das Ein- und Ausschalten der Erfassung wird sofort
gespeichert, greift aber erst beim **nächsten Start oder Neustart des Daemons**:
Es gibt kein Neubinden im laufenden Betrieb. Führe `yerd restart daemon` aus, um
eine Änderung sofort anzuwenden.
:::

Abgefangene E-Mails werden im Datenverzeichnis des Daemons unter `<data>/mail`
gespeichert, eine `.eml`-Datei pro Nachricht plus ein Metadaten-Cache
`index.json`. Der Speicher behält eine begrenzte Anzahl aktueller Nachrichten
(die ältesten werden oberhalb der Grenze verdrängt) und ist immer verfügbar:
Bereits abgefangene E-Mails lassen sich auch bei ausgeschalteter Erfassung
auflisten und löschen.

## Siehe auch {#see-also}

- [CLI-Referenz zu E-Mails](../reference/cli/mail) – `list`, `show`, `clear` im Detail
- [Die Desktop-App](./desktop-app) – wo die Ansicht E-Mails und der Viewer leben
- [Konfigurationsreferenz](../reference/configuration) – die Tabelle `[mail]`
- [Der Daemon](./daemon) – wie `yerdd` den Erfassungsserver bindet
- Technischer Tiefgang für Entwickler: [yerd-mail](/developer/crates/yerd-mail)
