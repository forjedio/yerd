# Mail {#mail}

De `yerd mail`-commando's tonen e-mails die zijn opgevangen door de ingebouwde SMTP-server
van Yerd die mail opvangt. De server draait in de [`yerdd`-daemon](../../guide/daemon)
en staat standaard aan op `127.0.0.1:2525`; laat de mailer van een app ernaar wijzen en elk
bericht dat de app verstuurt wordt lokaal opgeslagen, zodat je het kunt bekijken. De [gids Mail
opvangen](../../guide/mail) behandelt het model en hoe je een app aansluit; deze pagina is
de commandoreferentie.

::: info Opgevangen mail blijft lokaal
De opvangserver is een eindpunt, geen relay: er wordt nooit iets doorgestuurd. Opgeslagen mail
kun je blijven weergeven en wissen, ook als opvangen is uitgeschakeld, dus deze commando's werken
ongeacht of de listener op dit moment gebonden is.
:::

## Commando's {#commands}

| Commando | Beschrijving |
| --- | --- |
| `yerd mail list` | Toon de opgevangen e-mails (nieuwste eerst). |
| `yerd mail show <ID>` | Toon de headers en body van één opgevangen e-mail. |
| `yerd mail clear` | Verwijder elke opgevangen e-mail. |

```sh
yerd mail list
yerd mail show 000003
yerd mail clear
```

## `yerd mail list` {#yerd-mail-list}

Toont een tabel met tabs als scheidingsteken van elke opgevangen e-mail, **nieuwste eerst**, met drie
kolommen: `ID`, `FROM` en `SUBJECT`.

```sh
yerd mail list
# ID      FROM                        SUBJECT
# 000003  Example <hi@example.com>    Password Reset
# 000002  shop@acme.test              Your order shipped
# 000001  no-reply@acme.test          Welcome
```

- De `ID` is een oplopende teller, aangevuld met nullen (de stam van het `<id>.eml`-bestand op schijf). Id's
  worden nooit hergebruikt, zelfs niet na `clear`, dus een id verwijst altijd naar hetzelfde
  bericht zolang het bewaard blijft.
- Een bericht zonder onderwerp wordt getoond als `(no subject)`.
- Tabs, carriage returns en regeleinden in een header worden afgevlakt tot spaties, zodat een
  gevouwen header of een header over meerdere regels de tabel niet kan breken.
- Als er niets is opgevangen, toont het commando `no captured emails`.

## `yerd mail show <ID>` {#yerd-mail-show-id}

Toont één opgevangen e-mail op id. De `<ID>` is de waarde uit de kolom `ID` van
`yerd mail list`.

```sh
yerd mail show 000003
# From:    Example <hi@example.com>
# To:      you@app.test
# Subject: Password Reset
#
# Your OTP is 416063.
```

De uitvoer bestaat uit de headers `From:`, `To:` en `Subject:`, een lege regel, en daarna de
gedecodeerde **tekstbody** van het bericht. De bodies zijn al MIME-gedecodeerd (charset en
transfer-encoding zijn afgehandeld).

| Inhoud van het bericht | Wat `show` toont |
| --- | --- |
| Heeft een body met platte tekst | De gedecodeerde tekstbody. |
| Alleen HTML (geen tekstdeel) | `(HTML-only message - open it in the GUI viewer)` |
| Geen van beide bodies | `(empty message)` |

::: tip HTML-bodies worden weergegeven in de desktop-app
De CLI dumpt bewust geen ruwe HTML. Om een bericht met alleen HTML te lezen, inclusief
inline afbeeldingen, open je het in de weergave **Mail** van de [desktop-app](../../guide/desktop-app),
die het in een afgeschermde viewer weergeeft.
:::

## `yerd mail clear` {#yerd-mail-clear}

Verwijdert **elke** opgevangen e-mail en toont `ok`.

```sh
yerd mail clear
```

Dit verwijdert alle opgeslagen `.eml`-bestanden. De id-teller wordt **niet** gereset, dus een latere
opgevangen mail hergebruikt nooit de id van een gewist bericht.

::: warning Geen verwijderen per bericht vanuit de CLI
`yerd mail clear` is alles of niets. Om afzonderlijke berichten te verwijderen, gebruik je de
weergave **Mail** in de [desktop-app](../../guide/desktop-app).
:::

## JSON-uitvoer {#json-output}

Elk commando accepteert de globale optie `--json` voor machineleesbare uitvoer:

```sh
yerd mail list --json          # {"type":"mails","mails":[ ... ]}
yerd mail show 000003 --json   # {"type":"mail","mail":{ ... }}
```

`yerd mail list --json` toont de IPC-antwoordenvelop
`{"type":"mails","mails":[ ... ]}`, waarin elk element van `mails` de metadata van één opgevangen
e-mail is (`id`, `from`, `to`, `subject`, `date_epoch`, `read`). `yerd mail
show <id> --json` toont `{"type":"mail","mail":{ ... }}`, waarin `mail` het volledige
gedecodeerde bericht is, met alle `headers`, zowel de `html_body` als de `text_body`
(welke het bericht ook bevat), en `attachments` als het bericht
bestandsdelen heeft die niet inline zijn (weggelaten als die er niet zijn). `date_epoch` is de `Date:` van het bericht
als Unix-epochseconden, of `0` als die ontbreekt of niet te parsen is.

## Zie ook {#see-also}

- [Gids Mail opvangen](../../guide/mail) - wat mail opvangen is en hoe je een app ernaar laat wijzen
- [Configuratiereferentie](../configuration) - de tabel `[mail]` (`enabled`, `port`)
- [yerd-mail](/developer/crates/yerd-mail) - de crate achter deze commando's
