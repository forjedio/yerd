# E-Mails {#mail}

Die Befehle `yerd mail` zeigen E-Mails an, die der eingebaute SMTP-Server zur
E-Mail-Erfassung von Yerd abgefangen hat. Der Server läuft im [Daemon
`yerdd`](../../guide/daemon) und ist standardmäßig auf `127.0.0.1:2525`
aktiviert. Richte den Mailer einer App darauf aus, und jede Nachricht, die sie
sendet, wird lokal zur Ansicht gespeichert. Die [Anleitung zur
E-Mail-Erfassung](../../guide/mail) erklärt das Modell und wie du eine App
anbindest; diese Seite ist die Befehlsreferenz.

::: info Abgefangene E-Mails bleiben lokal
Der Erfassungsserver ist eine Senke, kein Relay: Nichts wird je weitergeleitet.
Gespeicherte E-Mails lassen sich auch bei deaktivierter Erfassung auflisten und
löschen, daher funktionieren diese Befehle unabhängig davon, ob der Listener
gerade gebunden ist.
:::

## Befehle {#commands}

| Befehl | Beschreibung |
| --- | --- |
| `yerd mail list` | Abgefangene E-Mails auflisten (neueste zuerst). |
| `yerd mail show <ID>` | Header und Inhalt einer abgefangenen E-Mail anzeigen. |
| `yerd mail clear` | Alle abgefangenen E-Mails löschen. |

```sh
yerd mail list
yerd mail show 000003
yerd mail clear
```

## `yerd mail list` {#yerd-mail-list}

Gibt eine tabulatorgetrennte Tabelle aller abgefangenen E-Mails aus, **neueste
zuerst**, mit drei Spalten: `ID`, `FROM` und `SUBJECT`.

```sh
yerd mail list
# ID      FROM                        SUBJECT
# 000003  Example <hi@example.com>    Password Reset
# 000002  shop@acme.test              Your order shipped
# 000001  no-reply@acme.test          Welcome
```

- Die `ID` ist ein mit Nullen aufgefüllter, monoton steigender Zähler (der
  Dateiname `<id>.eml` auf der Festplatte ohne Endung). IDs werden nie
  wiederverwendet, auch nicht nach `clear`, daher verweist eine ID immer auf
  dieselbe Nachricht, solange sie aufbewahrt wird.
- Eine Nachricht ohne Betreff wird als `(kein Betreff)` angezeigt.
- Tabulatoren, Wagenrückläufe und Zeilenumbrüche in einem Header werden zu
  Leerzeichen zusammengefasst, damit ein gefalteter oder mehrzeiliger Header die
  Tabelle nicht zerstört.
- Wurde nichts abgefangen, gibt der Befehl `keine abgefangenen E-Mails` aus.

## `yerd mail show <ID>` {#yerd-mail-show-id}

Zeigt eine abgefangene E-Mail anhand ihrer ID. `<ID>` ist der Wert aus der
Spalte `ID` von `yerd mail list`.

```sh
yerd mail show 000003
# From:    Example <hi@example.com>
# To:      you@app.test
# Subject: Password Reset
#
# Your OTP is 416063.
```

Die Ausgabe besteht aus den Headern `From:`, `To:` und `Subject:`, einer
Leerzeile und dann dem dekodierten **Textinhalt** der Nachricht. Die Inhalte
sind bereits MIME-dekodiert (Zeichensatz und Transferkodierung sind
berücksichtigt).

| Inhalt der Nachricht | Was `show` ausgibt |
| --- | --- |
| Hat einen Klartext-Inhalt | Den dekodierten Textinhalt. |
| Nur HTML (kein Textteil) | `(reine HTML-Nachricht - öffne sie im GUI-Viewer)` |
| Kein Inhalt | `(leere Nachricht)` |

::: tip HTML-Inhalte werden in der Desktop-App dargestellt
Die CLI gibt absichtlich kein rohes HTML aus. Um eine reine HTML-Nachricht zu
lesen, samt eingebetteter Bilder, öffne sie in der Ansicht **E-Mails** der
[Desktop-App](../../guide/desktop-app), die sie in einem abgeschotteten Viewer
darstellt.
:::

## `yerd mail clear` {#yerd-mail-clear}

Löscht **alle** abgefangenen E-Mails und gibt `ok` aus.

```sh
yerd mail clear
```

Dabei werden alle gespeicherten `.eml`-Dateien entfernt. Der ID-Zähler wird
**nicht** zurückgesetzt, daher verwendet eine spätere Erfassung nie die ID einer
gelöschten Nachricht wieder.

::: warning Kein Löschen einzelner Nachrichten über die CLI
`yerd mail clear` löscht alles oder nichts. Um einzelne Nachrichten zu
entfernen, nutze die Ansicht **E-Mails** in der
[Desktop-App](../../guide/desktop-app).
:::

## JSON-Ausgabe {#json-output}

Jeder Befehl akzeptiert das globale Flag `--json` für maschinenlesbare Ausgabe:

```sh
yerd mail list --json          # {"type":"mails","mails":[ ... ]}
yerd mail show 000003 --json   # {"type":"mail","mail":{ ... }}
```

`yerd mail list --json` gibt den IPC-Antwortumschlag
`{"type":"mails","mails":[ ... ]}` aus. Jedes Element von `mails` enthält die
Metadaten einer abgefangenen E-Mail (`id`, `from`, `to`, `subject`,
`date_epoch`, `read`). `yerd mail show <id> --json` gibt
`{"type":"mail","mail":{ ... }}` aus. Dabei ist `mail` die vollständig
dekodierte Nachricht mit allen `headers`, `html_body` und `text_body` (je
nachdem, was die Nachricht enthält) sowie `attachments`, wenn die Nachricht
Dateiteile hat, die nicht eingebettet sind (weggelassen, wenn leer).
`date_epoch` ist das `Date:` der Nachricht in Unix-Epochensekunden, oder `0`,
wenn es fehlt oder nicht lesbar ist.

## Siehe auch {#see-also}

- [Anleitung zur E-Mail-Erfassung](../../guide/mail): was die Erfassung ist und wie du eine App darauf ausrichtest
- [Konfigurationsreferenz](../configuration): die Tabelle `[mail]` (`enabled`, `port`)
- [yerd-mail](/developer/crates/yerd-mail): das Crate hinter diesen Befehlen
