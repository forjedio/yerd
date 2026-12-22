# Mail opvangen {#mail-capture}

Yerd heeft een ingebouwde **SMTP-server voor het opvangen van mail**: een lokale sink die
elke e-mail die je apps "versturen" opvangt en bewaart zodat je hem kunt bekijken, net als in Herd. Wijs
de mailer van je app ernaar, en wachtwoordresets, orderbevestigingen en notificaties uit de
queue komen in Yerd terecht in plaats van in een echte inbox. Er wordt nooit iets doorgestuurd:
**opgevangen mail verlaat nooit je machine**.

Het is het lokale alternatief voor Mailpit / MailHog / Mailtrap, alleen hoef je
niets te installeren of te draaien: het hoort bij de [`yerdd`-daemon](./daemon) die
al je sites, PHP, HTTPS en DNS draait.

## In de desktop-app {#in-the-desktop-app}

<ThemedImage light="/images/mail-light.webp" dark="/images/mail-dark.webp" alt="De pagina Mail: de inbox naast een HTML-orderbevestiging op het tabblad Voorbeeld, met de pdf-bijlage en één geblokkeerde externe afbeelding" />

De [desktop-app](./desktop-app) toont het opvangen van mail op een eigen pagina **Mail**
in de zijbalk. Dit is de handigste manier om het opvangen
te bedienen en te lezen wat er is opgevangen.

- De pagina is de **inbox**: de opgevangen berichten links (ongelezen berichten
  gemarkeerd met een stip en geteld naast **Inbox**) en het geopende bericht
  rechts. In een smal venster wordt de lijst een tabel en opent een bericht in een
  lade.
- De werkbalk toont de **opvangstatus**: **Vangt op via 2525** als de
  listener draait, **Poort 2525 in gebruik** als opvangen aan staat maar de poort bezet was
  bij het opstarten, of **Opvangen uit**. Direct nadat je opvangen aan- of uitzet, staat er
  **Herstart Yerd om toe te passen** tot de daemon herstart.
- **Instellen** bevat de schakelaar **Uitgaande mail opvangen**, het SMTP-adres met een
  link **Poort wijzigen** naar Instellingen ▸ Applicatiepoorten (beide wijzigingen gaan
  in bij de volgende herstart van de daemon), en de mailsleutels voor de Laravel-`.env`
  (`MAIL_HOST`, `MAIL_PORT`, …) klaar om te kopiëren, met een bewerkbare afzendernaam en
  -adres.
- **Alle apps** filtert de inbox op één verzendende app (de weergavenaam van de afzender,
  anders de site die het bericht verstuurde, anders het adres), en de prullenbakknop verwijdert
  alle opgevangen berichten.
- De pop-outknop opent het aparte venster **Mails** met dezelfde inbox en
  lezer, zodat je opgevangen mail naast je editor en browser kunt houden.

<ThemedImage light="/images/mail-setup-light.webp" dark="/images/mail-setup-dark.webp" alt="De dialoog Mail instellen: de opvangschakelaar, het SMTP-adres met Poort wijzigen, en de Laravel-.env-sleutels ingevuld met de afzendernaam en het afzenderadres" />

In een smal venster wordt de inbox een tabel met de verzendende app, ontvanger
en tijd, en opent een bericht in een lade eroverheen:

<ThemedImage light="/images/mail-compact-light.webp" dark="/images/mail-compact-dark.webp" alt="De pagina Mail in een smal venster, met opgevangen mail als tabel" />

Opgevangen mail wordt bijgehouden als **gelezen of ongelezen**. Nieuwe berichten tellen mee in een
badge voor ongelezen berichten die op drie plekken verschijnt: een pil op het item **Mail** in de zijbalk
(klik erop om het venster Mails te openen), een oranje stip op het tray-icoon, en een
label **Mail (N)** in het traymenu. Als je op een bericht klikt, wordt het als gelezen gemarkeerd, en ongelezen
berichten zijn gemarkeerd in de lijst. Het bericht dat bij het openen automatisch is geselecteerd, blijft
ongelezen tot je erop klikt, zodat de badge altijd laat zien wat je nog niet hebt
bekeken.

## Vanaf de opdrachtregel {#from-the-command-line}

```sh
# Mail capture is already on (loopback SMTP on 127.0.0.1:2525).
# Point your app's mailer at it, send a mail, then:

yerd mail list          # newest-first table of captured emails
yerd mail show 000003   # one email's headers + body
yerd mail clear         # delete everything captured so far
```

## Standaard aan {#on-by-default}

Mail opvangen staat **standaard aan**. De daemon bindt bij het opstarten een kleine SMTP-listener op
`127.0.0.1:2525` (de `DEFAULT_MAIL_PORT`): geen setup, geen verhoogde rechten, geen
`.test`-resolutie nodig. Hij spreekt net genoeg SMTP voor een mailer in ontwikkeling (`EHLO`,
`MAIL FROM`, `RCPT TO`, `DATA`, `QUIT`); er is **geen AUTH en geen TLS**, en elke
ontvanger wordt geaccepteerd.

::: info Alleen lokaal, nooit doorgestuurd
De server is een *sink*, geen relay. Een opgevangen bericht wordt naar schijf geschreven en
getoond zodat je het kunt bekijken. Het wordt nooit doorgestuurd naar een echte mailserver, dus je kunt
de mailflows van je app testen zonder enig risico dat een verdwaald bericht een echt
persoon bereikt.
:::

::: tip Een mislukte binding is niet fataal
Als poort `2525` al in gebruik is (door een andere opvangtool, bijvoorbeeld), logt de daemon een
waarschuwing en draait hij met een opvanglistener die *niet luistert*. Je sites gaan nooit plat door
een bezette mailpoort. `yerd status` meldt of de listener daadwerkelijk gebonden is.
:::

## Een app naar Yerd wijzen {#pointing-an-app-at-yerd}

Stel de mailer van je app in om gewone SMTP te praten met `127.0.0.1:2525`, zonder
authenticatie en zonder versleuteling. Voor een Laravel-app is dat een wijziging van vier regels in
`.env`:

```ini
MAIL_MAILER=smtp
MAIL_HOST=127.0.0.1
MAIL_PORT=2525
MAIL_ENCRYPTION=null
# No MAIL_USERNAME / MAIL_PASSWORD - the capture server has no auth.
```

Verstuur een mail (een wachtwoordreset, `php artisan tinker` + `Mail::raw(...)`, een job
in de queue) en hij wordt meteen opgevangen. Elk framework of elke taal werkt op dezelfde manier:
alles wat SMTP kan versturen naar een loopbackpoort zonder auth en zonder TLS.

::: warning Wijs productie er niet naar
Dit is een gemak voor ontwikkeling, zonder authenticatie en zonder beveiliging van het
transport. Het bindt alleen aan loopback en is niet bedoeld om vanaf een netwerk bereikbaar te zijn.
Houd deze instellingen in je lokale `.env`.
:::

## Opgevangen mail lezen via de CLI {#reading-captured-mail-from-the-cli}

Drie subopdrachten dekken de gebruikelijke werkwijze. Zie de
[CLI-referentie voor mail](../reference/cli/mail) voor de precieze uitvoer.

```sh
yerd mail list
# ID      FROM                        SUBJECT
# 000003  Example <hi@example.com>    Password Reset
# 000002  shop@acme.test              Your order shipped
# 000001  no-reply@acme.test          Welcome
```

`yerd mail list` toont een tabel van `ID`, `FROM` en `SUBJECT`, met het nieuwste bericht bovenaan. Geef
een id aan `yerd mail show` om één bericht te lezen:

```sh
yerd mail show 000003
# From:    Example <hi@example.com>
# To:      you@app.test
# Subject: Password Reset
#
# Your OTP is 416063.
```

`show` toont de headers en de **tekstbody**. Bij een bericht met alleen een
HTML-body (zonder platte-tekstdeel) verschijnt een korte melding die je naar de viewer in de GUI verwijst,
die het wel kan weergeven. `yerd mail clear` verwijdert alle opgevangen e-mails.

::: tip Machineleesbare uitvoer
Zoals elke `yerd`-opdracht accepteren de mailopdrachten de globale flag `--json` voor
scripts: `yerd mail list --json` geeft de metadata van de opgevangen e-mails als JSON, en
`yerd mail show <id> --json` geeft het volledige gedecodeerde bericht (headers en beide
bodies).
:::

## De viewer {#the-viewer}

De lezer op de pagina **Mail** van de [desktop-app](./desktop-app) en in het
losse venster **Mails** (te openen met de pop-outknop van de pagina Mail, de
badge voor ongelezen berichten in de zijbalk, het item **Mail** in de tray of ⇧⌘M) decodeert elk bericht voor
je: een weergegeven **HTML**-body op het tabblad **Voorbeeld**, de ruwe HTML-bron als tekst op
**HTML**, de platte-tekstbody op **Tekst** en alle headers op **Headers**. Vanuit de GUI kun je berichten lezen en afzonderlijk
verwijderen, alles leegmaken, **bijlagen** openen, en **http(s)- /
mailto- / tel**-links volgen in zowel HTML- als platte-tekstbodies (ze openen in de browser /
handler van je besturingssysteem).

<ThemedImage light="/images/mails-light.webp" dark="/images/mails-dark.webp" alt="Het losse venster Mails met een e-mail voor een wachtwoordreset geopend" />

De HTML-body wordt opgeschoond met **DOMPurify** en weergegeven in een **Shadow DOM**
in de lezer (zodat klikken op links betrouwbaar werkt in WKWebView op macOS). Te openen
`http(s)`- / `mailto`- / `tel`-links worden gemarkeerd en geopend via de browser /
handler van het besturingssysteem; `#section`-links binnen de pagina scrollen door het bericht, en elke andere link doet
niets, zodat een bericht nooit de app kan laten navigeren. Het bericht blijft binnen
zijn paneel: de stijlen ervan kunnen niets over de rest van het venster heen plaatsen.
Inline afbeeldingen waarnaar met `cid:` wordt verwezen, worden ingesloten als `data:`-URL's.
Externe afbeeldingen, stylesheets, CSS-achtergronden (inclusief `image-set()`) en
`background`-attributen van tabellen (bijvoorbeeld een logo via `https://`) worden **standaard
geblokkeerd**, zodat alleen het openen van een bericht nooit naar buiten kan bellen. Lokale laden altijd:
alles op je Yerd-TLD (een logo op `https://shop.test/logo.png`),
`localhost` of een loopbackadres wordt door je eigen machine geserveerd. Een balk naast de
tabbladen toont wat er is geblokkeerd (bijvoorbeeld "1 externe afbeelding geblokkeerd"); gebruik **Laden**
als je het wilt zien, en **Verbergen** om het weer te blokkeren. Het tabblad **Headers** toont die
URL's onder **Externe inhoud**.

Zolang **Voorbeeld** open is, verandert een keuze **Auto / Licht / Donker** naast de tabbladen
alleen hoe het bericht zelf wordt weergegeven, nooit het thema van de app, en je keuze wordt
onthouden. **Auto** volgt je systeem; **Licht** en **Donker** passen de eigen lichte of donkere
stijlen van het bericht toe. Een bericht zonder donkere stijlen ziet er in elke modus hetzelfde uit.

<ThemedImage light="/images/mail-headers-light.webp" dark="/images/mail-headers-dark.webp" alt="Het tabblad Headers van een opgevangen e-mail, met alle headers en de geblokkeerde trackingafbeelding onder Externe inhoud" />

Bijlagen die niet inline zijn, verschijnen in een balk onder de
berichtheader en openen met de standaard-app van je besturingssysteem; **Verwijderen** verwijdert het geopende
bericht na een bevestiging. Een bericht waarvan de body niet te lezen is (bijvoorbeeld door een
ontbrekend `.eml`-bestand) biedt nog steeds **Verwijderen** aan in de lezer.

## Configuratie {#configuration}

Instellingen voor mail opvangen staan in je [configbestand](../reference/configuration) in
een tabel `[mail]`:

```toml
[mail]
enabled = true
port = 2525
```

Beide sleutels hebben een standaardwaarde (aan, poort `2525`), dus een config die is geschreven voordat mail opvangen
bestond, werkt nog steeds, en een standaardinstallatie schrijft helemaal geen `[mail]`-tabel. Je
bewerkt dit normaal niet met de hand; gebruik de [desktop-app](./desktop-app),
die de config synchroon houdt.

::: warning Wijzigingen gaan in bij de volgende herstart van de daemon
Het wijzigen van de poort of het aan- of uitzetten van opvangen wordt meteen opgeslagen, maar gaat pas in
bij de **volgende start/herstart van de daemon**: er is geen hot rebind. Voer
`yerd restart daemon` uit om een wijziging meteen toe te passen.
:::

Opgevangen mail wordt opgeslagen in de datamap van de daemon onder `<data>/mail`, één
`.eml`-bestand per bericht plus een metadatacache `index.json`. De opslag bewaart een
beperkt aantal recente berichten (boven het maximum worden de oudste verwijderd) en is
altijd beschikbaar: al opgevangen mail blijft te tonen en te wissen, ook als
opvangen uit staat.

## Zie ook {#see-also}

- [CLI-referentie voor mail](../reference/cli/mail): `list`, `show`, `clear` in detail
- [De desktop-app](./desktop-app): waar de Mail-weergave en de Mails-viewer zitten
- [Configuratiereferentie](../reference/configuration): de tabel `[mail]`
- [De daemon](./daemon): hoe `yerdd` de opvangserver bindt
- Achtergrond voor ontwikkelaars: [yerd-mail](/developer/crates/yerd-mail)
