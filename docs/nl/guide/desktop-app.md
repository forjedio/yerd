---
description: Een rondleiding langs de Yerd-desktop-app, scherm voor scherm - de aanbevolen manier om Yerd te installeren en te gebruiken, een snelle, open-source lokale PHP-omgeving zonder root voor macOS en Linux.
---

# Functies {#features}

Yerd is een snelle, open-source lokale PHP-omgeving voor macOS en Linux die zonder root draait. Het serveert projecten op `.test`-domeinen via HTTP en HTTPS, draait per site een andere PHP-versie en beheert dat allemaal vanuit één kleine daemon. Geen Docker, geen `sudo` voor dagelijks werk, geen abonnement.

De **desktop-app** is de aanbevolen manier om dat allemaal te bedienen: een klein venster vanuit de tray, bovenop alles wat de CLI doet. Hij is gebouwd met Tauri v2, Vue 3, TypeScript en Tailwind en is een dunne client van de [daemon](./daemon), net als de `yerd`-CLI - elke knop komt overeen met één IPC-verzoek aan `yerdd`, dus de GUI en de CLI kunnen niet uit de pas gaan lopen. Deze pagina is een rondleiding langs alles wat de app kan, scherm voor scherm; elke sectie linkt naar de volledige gids voor die functie.

Leef je in de terminal, dan is de [CLI](../reference/cli/) een volwaardig alternatief. Nog niet geïnstalleerd? Zie [Aan de slag](./getting-started).

## Het venster in één oogopslag {#the-window-at-a-glance}

De vensterknoppen zitten linksboven in de zijbalk, boven het Yerd-logo, de versie van de daemon en een statusregel die laat zien of de daemon draait. Het venster opent op 1312×860, of krimpt (met een kleine marge) tot het binnen het scherm past als het beeldscherm kleiner is. De zijbalk opent op **Overzicht** en toont de pagina's in één platte lijst:

- **Overzicht** - een live dashboard van wat er draait
- **Sites** · **Proxy's** · **PHP** · **Node** · **Tools** · **Services** · **Mail** · **Insights**
- **LAN** - je sites serveren aan telefoons en andere computers op je netwerk ([referentie](../reference/cli/lan))
- **Delen** - een site publiceren via een openbare URL ([gids](./sharing))
- Onderaan vastgezet: **Diagnose** · **Instellingen**

Sommige rijen hebben een badge: Sites toont je aantal sites, PHP en Node hun beschikbare updates, Mail het aantal ongelezen berichten (klik erop om de mailviewer te openen), Delen hoeveel sites er worden gedeeld, LAN een markering "aan" zolang de LAN-modus aan staat, Insights de openstaande problemen van de sites die je opneemt, Diagnose een oranje stip als een systeemrecht verhoogd moet worden, en Instellingen een badge als er een Yerd-update beschikbaar is.

Elke pagina begint met een werkbalk: de paginatitel, een zoekveld dat het [opdrachtpalet](#keyboard-shortcuts) opent, een link **Docs** en de eigen acties van de pagina. Sleep het venster aan de werkbalk of de bovenkant van de zijbalk; dubbelklik op een van beide om te zoomen.

### Overzicht {#overview}

<ThemedImage light="/images/overview-light.webp" dark="/images/overview-dark.webp" alt="Het Overzicht-dashboard" />

Het dashboard waarop je binnenkomt. Bovenaan staan snelle acties: **Nieuwe site** en **Map koppelen** openen de Sites-pagina met dat dialoogvenster klaar, **Service toevoegen** doet hetzelfde op de Services-pagina, en rechts staan **Op updates controleren** en een link naar **GitHub** (alleen iconen in een smaller venster). Vindt een controle een nieuwe versie, dan heeft de melding een knop **Update bekijken** die **Instellingen › Over** opent, waar je hem toepast. De acties zijn uitgeschakeld zolang de daemon niet draait, behalve GitHub.

Daaronder laat een statusstrook zien of Yerd **Actief** is, hoeveel `.test`-sites hij serveert, de versie, uptime, pid en draaiende services van de daemon, en gezondheidsregels voor de lokale CA, de `.test`-resolver, de DNS-poort en de webpoorten (een regel met een probleem linkt naar Diagnose, of naar Instellingen als de web- of DNS-poorten niet gebonden kunnen worden), met de knoppen **Herstarten** en **Stoppen** die eerst om bevestiging vragen. Een korte checklist voor de setup (de CA vertrouwen, PHP installeren, een map parkeren) volgt tot PHP is geïnstalleerd en er een map is geparkeerd of een site gekoppeld. Antwoordt de daemon wel maar kan zijn status niet worden gelezen (bijvoorbeeld nadat je maar één van de app en de daemon hebt bijgewerkt), dan toont de strook de fout met **Opnieuw** en **Daemon herstarten**.

Daarna volgen twee kolommen (in een smaller venster onder elkaar): je sitekaart links en **Runtimes & services** en **Bijdragers** rechts. De sitekaart heeft twee tabbladen. **Vastgezet** toont je favoriete sites, gegroepeerd onder hun [sitegroepen](./sites#site-groups) met een telling van hoeveel sites van elke groep een ster hebben, en de favorieten zonder groep daaronder. **Recent toegevoegd** toont de laatste paar sites die je hebt gekoppeld, aangemaakt of geparkeerd, nieuwste eerst; sites die er al waren voordat je Yerd bijwerkte, verschijnen hier niet. Elke rij toont het domein van de site (klik erop om de site in je browser te openen) en het pad (met een kopieerknop), de badges **Gedeeld** en **WordPress** als ze van toepassing zijn (klik op **WordPress** om WP Admin te openen, al ingelogd als auto-login aan staat), of de site beveiligd is en de PHP-versie (klik erop om de site naar een andere geïnstalleerde versie te zetten), plus een ster om hem als favoriet te markeren of niet en een potlood dat hem op de Sites-pagina opent. **Alle sites** springt naar de Sites-pagina. **Runtimes & services** toont elke geïnstalleerde PHP-versie met de patchversie, of het de standaard is, hoeveel sites hem gebruiken, een update-hint als er een beschikbaar is en een knop **Herstarten**; Node, Bun, Go en Rust als Yerd ze beheert of ze in je PATH staan; je services met versie en poort (beweeg bij een Reverb-instantie per site over het **?** om het domein van die site te zien) en **Starten** of **Herstarten**; en mail opvangen zolang dat aan staat. De pijl op elke rij opent de bijbehorende pagina. Bijdragers toont de mensen die aan Yerd bijdragen, op basis van commits, en klapt in met zijn pijl; Yerd onthoudt of je hem en **Wat is er nieuw** open of dicht hebt gelaten.

Onderaan toont **Wat is er nieuw** een samenvatting van één regel van de versie die je draait. Klap hem uit om links de nieuwe functies en fixes van die release te zien (lange lijsten worden ingekort, en **Volledige release notes** opent de rest op GitHub) en rechts de recente releases; klik op een release om hem te lezen, of klik nog eens op de geselecteerde om de details te verbergen.

<ThemedImage light="/images/overview-whats-new-light.webp" dark="/images/overview-whats-new-dark.webp" alt="Het Overzicht naar beneden gescrold met Wat is er nieuw uitgeklapt: nieuwe functies en fixes links, recente releases rechts" />

Release notes en bijdragers komen via de daemon binnen (en hebben de eerste keer een netwerkverbinding nodig); zolang de daemon niet draait, tonen ze wat er al geladen was. Draait de daemon niet, dan vervangt een hero **Yerd starten** de statusstrook, de sitekaart en Runtimes & services. Zolang de daemon draait, pollt deze pagina hem elke 5 seconden, zodat een wijziging vanuit de CLI of een ander venster verschijnt zonder handmatig te verversen. De rijen voor Node, Bun, Go en Rust zijn de uitzondering: die laden opnieuw als je de pagina opent, als de daemon opnieuw verbinding maakt of als je ververst.

<ThemedImage light="/images/overview-daemon-down-light.webp" dark="/images/overview-daemon-down-dark.webp" alt="Het Overzicht terwijl de daemon niet draait: de hero Yerd starten" />

<ThemedImage light="/images/overview-restart-light.webp" dark="/images/overview-restart-dark.webp" alt="De bevestiging Daemon herstarten? op het Overzicht" />

### Instellingen {#settings}

<ThemedImage light="/images/settings-light.webp" dark="/images/settings-dark.webp" alt="De pagina Instellingen" />

Instellingen voor de app en de daemon, in groepen onder elkaar in één scrollende kolom. In een breed venster staat de informatie over Yerd in een kolom rechts; in een smaller venster wordt dat een kaart bovenaan. De pagina blijft bruikbaar als de daemon niet draait: de groepen Applicatiepoorten en Netwerk verdwijnen tot hij terug is. Het starten, stoppen en herstarten van de daemon doe je op de pagina Overzicht en in het traymenu.

Waarschuwingen verschijnen bovenaan de kolom: op macOS een herinnering om de daemon of de app goed te keuren onder Systeeminstellingen › Inlogonderdelen (met een knop **Inlogonderdelen openen**), en, zolang de daemon draait, een rode banner als hij zijn web- of DNS-poorten niet kon binden.

- **Opstarten.** Vijf schakelaars: de Yerd-daemon starten bij inloggen, de Yerd-app openen bij inloggen, geminimaliseerd starten (verborgen in de tray; alleen beschikbaar als de app bij inloggen opent), **Daemon starten wanneer de Yerd-app start** (standaard aan) en **Daemon stoppen wanneer je de Yerd-app afsluit** (standaard uit). De schakelaar voor de daemon bij inloggen is uitgeschakeld waar geen servicemanager per gebruiker beschikbaar is. Staat starten met de app uit, dan laat het openen van de app een gestopte daemon gestopt en toont het de knop **Yerd starten**; een daemon die al draait wordt altijd hergebruikt. Op macOS kan de eerste start na een update de daemon toch één keer starten, omdat Yerd zijn achtergrondregistratie vernieuwt. Staat stoppen bij afsluiten aan, dan stopt het afsluiten van de app ook de daemon, en daarmee je lokale sites, services en de meeste `yerd`-CLI-commando's, tot hij opnieuw is gestart. Deze twee schakelaars staan los van elkaar en van de inlogschakelaars.
- **Weergave.** Een schakelaar Systeem / Licht / Donker voor het **Thema**; een keuze voor het **Tray-icoon** (Automatisch, Lichte Y, Donkere Y, Volledig icoon) voor het icoon in de menubalk of het systeemvak; en een keuze voor de **Titelbalk** (Automatisch, macOS, Linux, Windows) die een stijl voor de vensterknoppen afdwingt, ongeacht het platform (de knoppen staan altijd links). Alles wordt direct toegepast en onthouden tussen starts.
- **Externe apps** (macOS en Linux). De **Voorkeurseditor** is wat de knop **Editor** van een site opent: Automatisch detecteren, een gedetecteerde editor (VS Code, VSCodium, Cursor, Zed, Sublime Text, PhpStorm, Windsurf, en Nova op macOS) of **Map openen** (opent de map in je bestandsbeheerder). Automatisch detecteren kiest de hoogst gerangschikte editor die je hebt geïnstalleerd, en geeft de voorkeur aan een PHP-IDE boven een algemene editor. De **Voorkeursterminal** is wat de knoppen **Terminal** en het snelle paneel openen: **Systeemstandaard** (Terminal op macOS, de standaardterminal van je desktop op Linux) of een gedetecteerde terminal (Terminal, iTerm2, Ghostty, Warp, Kitty en WezTerm op macOS; GNOME Terminal, Konsole, Xfce Terminal, Kitty, Alacritty, WezTerm en Ghostty op Linux). Alleen apps die op deze machine geïnstalleerd zijn, staan in de lijst. Met **App kiezen…** kies je elke andere app: elke `.app`-bundel op macOS, of een geïnstalleerde app uit een doorzoekbare lijst op Linux. Een eigen terminal wordt in de sitemap geopend: een terminal die Yerd kent (zoals GNOME Terminal, Kitty of WezTerm) krijgt de map ook expliciet mee als de starter geen extra opties heeft, en op Linux houden de meeste andere terminals zich aan de startmap, maar niet allemaal. **Opnieuw zoeken** zoekt opnieuw als je een app installeert terwijl Yerd open is. Als een gekozen app later verwijderd wordt, blijft hij geselecteerd en staat er **(niet geïnstalleerd)** bij; openen valt dan terug (een editor op de automatisch gedetecteerde editor en daarna je bestandsbeheerder, een terminal op de systeemstandaard) en een melding noemt de ontbrekende app. De daemon bewaart deze keuzes (de tabel [`[external_apps]`](../reference/configuration#external-apps)), dus de groep is uitgeschakeld zolang hij gestopt is, en [`yerd edit` en `yerd term`](../reference/cli/sites#yerd-edit-and-yerd-term) gebruiken ze ook. Een voorkeurseditor uit een eerdere versie wordt overgenomen.
- **Applicatiepoorten** (zolang de daemon draait). Bewerkbare HTTP/HTTPS-poorten (de rootless terugvalpoorten die worden gebruikt als 80/443 verhoging nodig hebben), DNS-, mail- en dumppoorten. Wijzig een waarde en **Opslaan en herstarten** vraagt om bevestiging, valideert, slaat op, herstart de daemon en controleert opnieuw. HTTP/HTTPS zijn vergrendeld zolang de poorten verhoogd zijn, met een link **Diagnose openen** om de verhoging eerst in te trekken.
- **Domeinextensie** (zolang de daemon draait). De **TLD** waarop je sites worden geserveerd. Typ een nieuwe TLD en **Wijzigen** laat die door de daemon controleren, vraagt om bevestiging en voert de wijziging uit na een wachtwoordprompt van het systeem; **Terug naar .test** zet de standaard terug. Om van `.test` af te stappen moet eerst de resolver geïnstalleerd zijn. Zie [De TLD wijzigen](./dns#changing-the-tld).
- **Integraties en beveiliging.** **AI-agents (MCP)** zet de [MCP-server](./ai-agents) van Yerd aan; zolang die aan staat, toont **Agent koppelen** de registratieopdracht en de configuratie om te kopiëren. **Terminal-CLI** (macOS en Linux) installeert of verwijdert `yerd` - en je geïnstalleerde tools (`php`, `composer`, ...) - in het `PATH` van je shell; bij een Linux-installatie via een pakket staat `yerd` zelf al in `PATH`, dus dit is vooral hoe Linux-gebruikers ook de PHP- en toolshims in `PATH` krijgen. **Symlinkbeveiliging** blokkeert bestanden die bereikt worden via symlinks die buiten de map van een site wijzen; uitzetten vraagt eerst om bevestiging.
- **Netwerk** (zolang de daemon draait). De uitgaande proxy die Yerd gebruikt voor downloads, updates, Composer, npm, pnpm, Bun, ngrok, zrok, de Laravel-installer en WP-CLI: automatisch detecteren, een handmatige HTTP/HTTPS-proxy of geen, plus een lijst met uitzonderingen. **Verbinding testen** controleert de opgeslagen instellingen.
- **Siteprocessen** (zolang de daemon draait). De globale standaarden voor [siteprocessen](./site-processes#global-defaults): idle-timeout, request vasthouden, cooldown na een fout, run-timeout, alive-check, stop-respijt, grootte voor logrotatie, en of delingen en LAN-requests processen mogen starten. Elk toont zijn ingebouwde waarde tot je hem wijzigt en heeft een eigen resetknop.
- **Over.** De versies van de app, de daemon en het onderhandelde IPC-protocol. **Updates** toont of je up-to-date bent en wanneer Yerd voor het laatst heeft gecontroleerd (beweeg over de status voor de huidige, nieuwste Stable- en nieuwste Edge-versie), een schakelaar voor het releasekanaal Stable / Edge en **Nu controleren**; is er een update beschikbaar, dan neemt **Bijwerken** die plek in en downloadt, verifieert en installeert hij de update, waarna de app herstart. **Links** openen yerd.app, de GitHub-repository, de MIT-licentie en mdbin.app (de Markdown-deeltool van Forjed). **Probleemoplossing**: **Logs** opent een dialoogvenster dat het eigen sessielog van de GUI (`yerd-gui.log`) naast het daemonlog volgt, met een schakelaar tussen de twee en knoppen om te verversen en te kopiëren; **Diagnostiek** verzamelt een deelbare tekstsnapshot van de staat van app en daemon met een eigen kopieerknop - handig als je een probleem meldt.

<ThemedImage light="/images/settings-network-light.webp" dark="/images/settings-network-dark.webp" alt="Instellingen gescrold naar Applicatiepoorten, Integraties en beveiliging en de groep Netwerk met de proxy" />

<ThemedImage light="/images/yerd-logs-light.webp" dark="/images/yerd-logs-dark.webp" alt="Het dialoogvenster Logs, dat het sessielog van de GUI volgt" />

<ThemedImage light="/images/yerd-diagnostics-light.webp" dark="/images/yerd-diagnostics-dark.webp" alt="Het dialoogvenster Diagnostiek, een kopieerbare JSON-snapshot van de staat van app en daemon" />

### PHP {#php}

<ThemedImage light="/images/php-light.webp" dark="/images/php-dark.webp" alt="De PHP-pagina: de lijst met versies met een updatebanner naast de inspector van PHP 8.4 (instellingenraster, extra extensies, ini-directives en Xdebug)" />

Beheert je geïnstalleerde [PHP-versies](./php-versions):

- Een lijst met je versies, nieuwste eerst, na een rij **Gedeelde standaarden**: elke versie toont een chip Standaard of Legacy, de patchversie en de live status van de FPM-pool, **Xdebug aan** als de pool Xdebug laadt, en een updatechip of een label **aangepast**. In een smaller venster wordt het een tabel (kolommen voor patch, FPM, geheugen (RSS), Xdebug en update) en openen de details van een versie in een drawer.
- **Controleren op updates** controleert opnieuw op patchupdates; een banner onder de lijst biedt dan **Bijwerken** of **Alles bijwerken** aan. Updates worden alleen gemeld.
- **PHP installeren** (of **Andere versie installeren** onderaan de lijst) opent één lijst met installeerbare versies, ondersteunde eerst en legacy daaronder, met geïnstalleerde versies gemarkeerd. Kies je een legacy-versie, dan moet je bevestigen dat je begrijpt dat die niet meer wordt ondersteund. Installaties downloaden een vooraf gebouwde statische build; het voortgangsvenster kun je sluiten terwijl de installatie op de achtergrond doorgaat.
- De inspector van een versie toont de status, **Pool herstarten** (alleen als de pool draait of is mislukt) en een menu `···` met Standaard maken (niet voor legacy-versies), Bijwerken (alleen als er een update is) en Verwijderen.
- Het raster **Instellingen** overschrijft de gedeelde standaarden voor die versie (lege velden erven; gewijzigde rijen krijgen een blauwe stip en **Gedeelde waarde herstellen** maakt ze weer leeg), plus **FPM-workers** (`pm.max_children`, 1-1024, standaard 16, alleen de webpool; de pool draait op aanvraag, dus een hoger plafond kost niets zolang hij idle is) en **FFI in webrequests** als de build FFI bevat. **Wijzigingen opslaan**, in een balk onderaan de inspector, herstart de pool van die versie. Zie [Configuratie per versie](./php-versions#per-version-configuration) en [Poolgrootte](./php-versions#pool-size).
- **Extra extensies** registreert extra `.so`-extensies voor de versie (geladen in zowel FPM als de CLI): **Extensie toevoegen** kiest het bestand, geeft het optioneel een naam en zet Zend-extensie aan of uit. Elke extensie wordt vóór het opslaan proefgeladen, en extensies waarvan het bestand verdwenen is, worden gemarkeerd. **Overige ini-directives** bewerkt vrije directives. Zie [Eigen extensies](./php-versions#custom-extensions).
- De sectie **Xdebug** zet de [meegeleverde Xdebug](./xdebug) aan of uit voor de versie (de schakelaar werkt direct), en kiest de modi en of Xdebug bij elk request start of alleen bij een trigger (toegepast met **Toepassen**, wat de schakelaar laat zoals hij is). Zet je de schakelaar aan terwijl je nog niet toegepaste wijzigingen in modus of start hebt, dan worden die meteen mee opgeslagen, zonder op **Toepassen** te drukken; zet je hem uit, dan blijven ze klaarstaan. De eerste keer aanzetten kan even duren, omdat Yerd Xdebug downloadt en controleert; de daemon geeft het na 90 seconden op en verandert dan niets. Zolang Xdebug aan staat, vermeldt de kaart **Overige ini-directives** dat de Xdebug-sectie `xdebug.mode` en `xdebug.start_with_request` voor de webpool beheert en dat `opcache.jit` is uitgeschakeld. Versies zonder gepubliceerde build tonen Xdebug als niet beschikbaar.
- Het paneel **Gedeelde standaarden** bewerkt de globale ini-standaarden die voor elke versie gelden: `memory_limit`, `upload_max_filesize`, `post_max_size`, `max_execution_time`, `max_file_uploads`, `max_input_time`, `display_errors` en `error_reporting`. Laat een veld leeg om de ingebouwde standaard van PHP te gebruiken. De schakelaar **FFI in webrequests** stelt `ffi.enable` in voor webrequests (standaard uit; er verschijnt een hint als libvips niet is geïnstalleerd), en elke versie kan dat overschrijven als de build FFI bevat. Opslaan herstart draaiende pools om de wijziging toe te passen; **Alle pools herstarten** herstart elke draaiende pool.

### Node {#node}

Beheert je geïnstalleerde [Node.js-versies](./node):

<ThemedImage light="/images/node-versions-light.webp" dark="/images/node-versions-dark.webp" alt="De Node-pagina: Node 24.11.1 (de standaard) en Node 22.21.0 met hun LTS-codenamen en aantallen sites, naast Hoe een site zijn Node kiest en Sites die de standaard niet gebruiken" />

- **Vernieuwen** en **Installeren** staan in de werkbalk van de pagina. De tabel met geïnstalleerde versies toont elke release met chips (een ster bij de globale standaard, de LTS-codenaam, en Current of EOL zodra Installeren of Vernieuwen de release-index heeft geladen), hoeveel sites hem gebruiken en een eventuele openstaande update. Het menu `⋯` van elke rij biedt Bijwerken, Standaard maken en Verwijderen. Openstaande updates verschijnen als telling bij Node in de zijbalk en als item **Node bijwerken** in het traymenu. Verwijderen is uitgeschakeld zolang er andere releases zijn als de globale standaard daarna nergens meer naar zou verwijzen (bijvoorbeeld een exacte standaard die precies die release noemt); de bevestiging toont welke sitevoorkeuren worden gewist.
- Naast de tabel (eronder in smalle vensters) toont **Hoe een site zijn Node kiest** de volgorde waarin wordt bepaald welke versie geldt, en **Sites die de standaard niet gebruiken** toont de sites die naar een andere release verwijzen, met de bron (`.nvmrc`, `.node-version` of opgeslagen) en een rode chip voor sites waarvan de release niet is geïnstalleerd.
- Installeren opent een dialoogvenster met een keuzelijst van de releaselijnen die nog niet zijn geïnstalleerd, nieuwste eerst, met LTS-codenamen en EOL-badges (end-of-life-majors alleen als **End-of-life-versies tonen** aan staat); het installeert de nieuwste patch van de gekozen lijn, of je schakelt over naar het intypen van een exacte versie. Installaties tonen een live log; **Verbergen** sluit dat terwijl ze doorlopen.
- Bijwerken installeert de nieuwste patch en vervangt de oude, waarbij de globale standaard en de sitevoorkeuren die ernaar verwezen naar de nieuwe patch worden verplaatst.
- Een banner meldt dat kale `node`, `npm` en `npx` altijd de globale standaard gebruiken; draai `yerd exec npm …` in een project om de versie van dat project te gebruiken.

### Sites {#sites}

<ThemedImage light="/images/sites-light.webp" dark="/images/sites-dark.webp" alt="De Sites-pagina: sites in een groep Client work, een map ~/Sites en Gekoppeld, naast de inspector van acme-shop.test" />

De thuisbasis voor het [beheren van sites](./sites). Pollt de daemon elke 5 seconden zolang hij draait, zodat sites die elders worden toegevoegd of gewijzigd verschijnen zonder handmatig te verversen.

De werkbalk heeft **Map parkeren** (een native mapkiezer), **Nieuwe groep** en **Nieuwe site**, die één dialoogvenster in twee stappen opent, **Project** en daarna **Opties**, voor Laravel (PHP, Rust of Go), WordPress, Slim, CodeIgniter of CakePHP, of een **Bestaande map** koppelt. Er draait telkens één aanmaakactie: sluit je het dialoogvenster of verlaat je de pagina, dan loopt die door (hij verschijnt onderaan de zijbalk en een melding kondigt het resultaat aan), en open je **Nieuwe site** opnieuw, dan zie je de voortgang. Een naam die een bestaande site al gebruikt, wordt geweigerd. Zie [Een nieuwe site maken](./sites#create-a-new-site).

<ThemedImage light="/images/create-laravel-1-light.webp" dark="/images/create-laravel-1-dark.webp" alt="De stap Project van het dialoogvenster Nieuwe site met de tegel Laravel geselecteerd en PHP gekozen onder Taal, de projectnaam bookings, de locatie ~/Sites, PHP 8.4 en HTTPS aan" />

Een oranje strook onder de werkbalk signaleert bezette of niet-doorgestuurde webpoorten en een niet-vertrouwde lokale CA; de actie ervan opent de pagina **Diagnose**, waar één klik de oplossing uitvoert. Zie [HTTPS en certificaten](./https).

De lijst is gegroepeerd: je [groepen](./sites#site-groups), dan elke geparkeerde map (de kop van een map kan hem tonen of het parkeren opheffen), en dan **Gekoppeld**. Elke rij toont het domein `name.test`, het pad, een telling `+N alias` als de site op extra domeinen antwoordt, een slotje voor HTTPS en de PHP-versie (oranje als het niet de standaard is; klik erop om een andere geïnstalleerde versie te kiezen, met de standaard gemarkeerd). **Filterchips** beperken de lijst op HTTPS, gekoppeld, framework of "niet op de standaard-PHP", en het filterveld zoekt in namen, paden en **elk** domein waarop een site antwoordt - typ je `admin.`, dan vind je `codestash.test` als de enige overeenkomst een toegevoegd `admin.codestash.test` is. Met de focus op de lijst selecteren ↑/↓, opent Return de site, opent ⌘E / Ctrl+E je editor, ⌘T / Ctrl+T een terminal, en kopieert ⌘C / Ctrl+C de URL; in de smalle tabel opent Space of → de inspector van de geselecteerde site. Deze toetsen negeren een geselecteerde site die door een filter verborgen is.

#### De site-inspector {#the-site-inspector}

De details van de geselecteerde site staan bij de standaard venstergrootte naast de lijst, of schuiven als drawer van rechts in als je in een [kleiner venster](#smaller-windows) op een rij klikt:

- **Acties.** **Site openen**, een ster die de site aan de favorieten op het Overzicht toevoegt, de knop **Editor** (macOS en Linux), **Terminal** (opent je voorkeursterminal in de projectmap) en **Finder** / **Bestanden**, plus de URL van de site met een kopieerknop.
- **Omgeving.** PHP-versie; **Node** (**Standaard** of een release, een waarschuwing als een projectbestand de opgeslagen voorkeur overschrijft, een knop **Node X installeren** als de gevraagde versie niet is geïnstalleerd, en een tooltip die je eraan herinnert `yerd exec node …` / `yerd exec npm …` in het project te draaien voor de versie van de site); de schakelaar **HTTPS**; **WordPress automatisch inloggen** met een keuze voor de beheerder op WordPress-sites; het gedetecteerde framework en hoe requests PHP bereiken; en of de site geparkeerd of gekoppeld is.
- **Domeinen.** Elk domein waarop de site antwoordt, elk met **Primair maken**, **Bewerken** en **Verwijderen**. **Domein toevoegen** opent een dialoogvenster voor nieuwe aliassen, subdomeinen en wildcards, en **Standaard herstellen** gaat terug naar alleen de apex. Zie [Domeinen](../reference/cli/domains).
- **Response-headers.** Eigen [response-headers](../reference/cli/headers) zoals `Access-Control-Allow-Origin`, elk met **Bewerken** en **Verwijderen**; **Header toevoegen** opent een dialoogvenster.
- **Processen.** De [processen op verzoek](./site-processes) van de site (`npm run dev`, Horizon, een queue worker) met hun status, plus **Instellingen** (idle-timeout en wekken vanuit delingen en LAN), **Alles starten** en **Alles stoppen**. Elke rij heeft **Herstarten** voor een draaiende daemon, **Starten** / **Stoppen** voor altijd-aan- en handmatige processen, **Logs**, **Bewerken** en **Verwijderen**; **Proces toevoegen** opent een dialoogvenster met presets voor veelgebruikte opdrachten.
- **Parkeren opheffen…** (waarmee elke site in die geparkeerde map niet meer wordt geserveerd) of, voor een gekoppelde site, **Site verwijderen…**, in een balk onderaan de inspector, elk met een bevestiging. Je bestanden worden nooit verwijderd.

Het menu **⋯** bevat de rest: **URL kopiëren**; **Openbaar delen…** (een [Cloudflare Quick Tunnel](#share)); **Openen op het LAN…**, dat de site een eigen [LAN-poort](#lan) geeft en het adres met een QR-code toont; **Webroot wijzigen…** (leeg betekent automatisch detecteren); **Naar groep verplaatsen**, inclusief **Nieuwe groep…**; **Routeringsregels…**, met de schakelaar **Via front controller routeren** (aan: alles loopt via `index.php`, zoals Laravel en Symfony willen; uit: `.php`-bestanden met een naam worden direct uitgevoerd) boven de [routeringsregels](../reference/cli/routes) per prefix die uitzonderingen op die standaard maken; **PHP-logboek**, een live tail van het FPM-log van de PHP-versie van de site (fatale fouten, geheugenlimieten en time-outs die nooit in Insights terechtkomen; zie [`yerd php logs`](../reference/cli/php#fpm-log)); **Editor**, de editor voor deze site; **WP Admin** of **Insights** (opent de Insights-pagina op die site); en **Parkeren opheffen** of **Site verwijderen…**.

<ThemedImage light="/images/site-actions-menu-light.webp" dark="/images/site-actions-menu-dark.webp" alt="Het menu ⋯ van de site-inspector open, met het submenu Naar groep verplaatsen met Geen groep, Client work en Nieuwe groep…" />

Het submenu **Editor** staat standaard op de voorkeurseditor uit [Instellingen](#settings), weergegeven als `Standaard gebruiken (…)`; kies een specifieke editor om die voor deze ene site te overschrijven, en de keuze wordt onthouden. Met **Andere app kiezen…** kies je elke andere app voor die site, net als met **App kiezen…** in Instellingen.

### Tools {#tooling}

<ThemedImage light="/images/tooling-light.webp" dark="/images/tooling-dark.webp" alt="De Tools-pagina: geïnstalleerde Composer (update beschikbaar), Laravel-installer, WP-CLI, cloudflared, ngrok, zrok en Adminer, met Bun (extern) en pnpm beschikbaar" />

Installeert op zichzelf staande ontwikkeltools - Composer, Bun, pnpm, de Laravel-installer, WP-CLI, cloudflared (gebruikt door [Delen](#share)) en de tunnelagents ngrok en zrok - in je PATH naast PHP, elk beheerd door Yerd (installeren / bijwerken / verwijderen), zodat ze niet botsen met installaties op systeemniveau. Node.js staat hier niet: dat heeft een eigen [Node](#node)-pagina. Zie [Tools](./tooling).

### Proxy's {#proxies}

<ThemedImage light="/images/proxies-light.webp" dark="/images/proxies-dark.webp" alt="De pagina Proxy's" />

Zet een `.test`-adres voor een service die Yerd niet zelf draait. De lijst heeft twee secties, die overeenkomen met de twee vormen van [reverse proxy](./proxies), en chips **Alle / Domeinen / Paden** om ze te filteren:

- **Domeinen** - proxy's voor een heel domein, `grafana.test` → een upstream-URL. Selecteer er een om de inspector te openen: **Openen** en **URL kopiëren**, een kaart **Route** met de upstream (de knop **Bewerken** wijzigt waar de proxy naar wijst, met behoud van domeinen en HTTPS) en een schakelaar **HTTPS**, en een kaart **Domeinen** met het primaire domein, de wildcard en de aliassen van de proxy. De rijen ervan en **Domein toevoegen** beheren de extra domeinen, subdomeinen en wildcards van de proxy, precies zoals bij een site. Een kaart **Response-headers** voegt eigen [response-headers](../reference/cli/headers) zoals `Access-Control-Allow-Origin` toe aan alles wat de proxy serveert, elk met **Bewerken** en **Verwijderen**. **Proxy verwijderen…**, in een balk onderaan de inspector, vraagt eerst om bevestiging. Proxynamen mogen **punten** bevatten, zodat het eigen adres van een proxy een subdomein kan zijn (`api.account.test`).
- **Paden op sites** - één pad op een bestaande site dat wordt doorgestuurd naar een service (`myapp.test/app` → Reverb), zodat alles same-origin blijft. De inspector toont de upstream met een knop **Bewerken** en, onderaan vastgezet, **Pad verwijderen…**. Een pad dat bij een service hoort (zoals `/app` van Reverb) toont "Beheerd door" in plaats van **Bewerken**, omdat het de poort van de service volgt. De HTTPS van een pad volgt de site.

**Nieuwe proxy** opent één dialoogvenster met twee modi. **Een heel domein** vraagt om de naam (het achtervoegsel `.test` wordt voor je toegevoegd), de upstream (`http://` wordt aangenomen als je het schema weglaat) en of het via HTTPS geserveerd moet worden. **Een pad op een site** vraagt om de site, het padprefix (beginnend met `/`) en de upstream. Een upstream kun je niet ter plekke bewerken: verwijder de proxy en voeg hem opnieuw toe.

In een smal venster wordt de lijst een tabel (doorsturen naar, extra domeinen, TLS) en schuift de inspector als drawer in als je op een rij klikt. Zie [Reverse proxy's](./proxies).

### Services {#services}

<ThemedImage light="/images/services-light.webp" dark="/images/services-dark.webp" alt="De pagina Services" />

De engines die Yerd bewaakt - MySQL, PostgreSQL, MariaDB, MongoDB, Redis (Valkey), Meilisearch en een Reverb-instantie per Laravel-site - gegroepeerd als Databases, Cache en zoeken en Per site. **Service toevoegen** opent een dialoogvenster in één stap (kies een tegel, dan de versie of site, de poort en Starten met Yerd). Selecteer een service om de inspector te openen: **Logs** (een live tail met Kopiëren), Starten / Herstarten / Stoppen waar van toepassing, en een menu `···` met **Verwijderen** (optioneel inclusief de opgeslagen data) of **Deze instantie verwijderen**; een strook met feiten, met het adres en **Poort bewerken**, de versie en **Wijzigen** (of de site van Reverb en **Openen**; Wijzigen zet SQL-engines alleen over naar nieuwere versies, een nieuwe PostgreSQL-major begint met een leeg cluster en een nieuwe MongoDB-releaselijn begint met een lege datamap), en de schakelaar **Starten met Yerd**. SQL-engines krijgen een kaart **Databases** (nieuw, importeren, filteren, Laravel-testkopieën verbergen, en per rij back-up maken / herstellen / snapshots / gebruiken in Verbinden / verwijderen, waarbij verwijderen en herstellen ter plekke worden bevestigd; imports en snapshots tonen hun voortgang met Annuleren). Elke engine krijgt een kaart **Laravel-app verbinden** met het `.env`-blok en **Kopiëren voor .env**. In een smal venster wordt de lijst een tabel en de inspector een drawer. Zie [Services en databases](./services).

De kaart **Config-overrides** toont de opgeslagen [configuratie-overrides](./services#service-configuration-overrides) van de engine - vrije directives voor zijn eigen configuratiebestand, zoals `max_allowed_packet` of `maxmemory-policy` - met **Override toevoegen** en een verwijderknop per regel. Net als Poort bewerken wordt een override pas actief bij de **volgende start of herstart**, niet direct. De kaart verschijnt alleen voor engines met een configuratiebestand om te overschrijven; Meilisearch en Reverb worden via argv aangestuurd en krijgen hem dus niet.

### Mail {#mail}

<ThemedImage light="/images/mail-light.webp" dark="/images/mail-dark.webp" alt="De Mail-pagina: opgevangen mail naast een HTML-orderbevestiging" />

De ingebouwde SMTP-server voor **mail opvangen** - laat de mailer van je app naar `127.0.0.1` op de getoonde poort wijzen en elke uitgaande e-mail wordt opgevangen om te bekijken in plaats van verstuurd. De pagina is een inbox: de berichten naast een lezer met de tabbladen **Voorbeeld**, **Tekst** en **Headers**, externe afbeeldingen geblokkeerd tot je ze **Laden** (afbeeldingen van je `.test`-sites laden altijd), bijlagen en **Verwijderen** (een tabel en een drawer in een smal venster). Een menu **Alle apps** filtert op verzendende app en de prullenbakknop leegt de mailbox. De werkbalk toont of opvangen actief is; **Instellen** zet opvangen aan of uit, linkt naar de poort in Instellingen ▸ Applicatiepoorten en geeft de mailsleutels voor de Laravel-`.env` (`MAIL_HOST`, `MAIL_PORT`, …) met een bewerkbare afzendernaam en -adres, en de pop-outknop opent dezelfde inbox in het aparte venster **Mails**. Opgevangen mail wordt bijgehouden als gelezen/ongelezen: het item **Mail** in de zijbalk toont een badge met het aantal ongelezen berichten (klik erop om het venster Mails te openen), en een bericht openen markeert het als gelezen. Zie [Mail opvangen](./mail).

### Insights {#insights}

Requestprestaties en queryproblemen per site. Elke site die je opneemt of hebt gepauzeerd, krijgt een tabblad onder de paginakop (favorieten eerst; de balk scrolt als het er veel zijn). **+** voegt een site toe en begint die op te nemen, de **×** van een tabblad stopt de opname en sluit het tabblad, en als er niets wordt opgenomen, wijst de pagina je naar **Site toevoegen**. De paginakop bevat het bereik **5m / 1h / 24h**, **Opname pauzeren** (stopt het opnemen van de open site maar houdt het tabblad en de data; druk opnieuw om te hervatten), een prullenbakknop die de opgenomen data van de site wist, en een schuifregelaarknop voor **Insights-instellingen**: de vijf drempels voor problemen, de schakelaar **Opnemen via de PHP-extensie**, het adres van de dumpserver met **Poort wijzigen** (Instellingen ▸ Applicatiepoorten), de opgevangen signalen en de status van de extensie per versie. Vier tabbladen:

- **Overzicht** - KPI-tegels (p50 en p95 van warme requests, requests, percentage mislukt, query's per request), apart gehouden koude requests en weggevallen samples, een latencygrafiek, waar de tijd naartoe gaat, gevonden problemen, en tabellen met routes, requests en query's.
- **Requests** - een filterbare lijst (traagste of nieuwste eerst) met een detailweergave: tijdsverdeling, meldingen over problemen met **Openen in editor**, en een tijdlijn van events met gegroepeerde N+1-rijen (een tabel en een drawer in een smal venster).
- **Problemen** - N+1, dubbele query's, trage query's, grote reads en te veel query's, filterbaar op type, met **Negeren**.
- **Live feed** - de `dump()`/`dd()`-uitvoer, query's, jobs, views, logs, cache en uitgaande HTTP van de site terwijl ze binnenkomen, met categoriechips, een eventfilter, klikbare aanroepers en **Geschiedenis bewaren**. **Losmaken** opent hem in het aparte venster **Live feed** (met altijd-bovenop), dat de in Insights geselecteerde site volgt.

Zie [Insights](./laravel-dumps).

### Delen {#share}

<ThemedImage light="/images/share-light.webp" dark="/images/share-dark.webp" alt="De pagina Delen met providerkaarten voor Cloudflare, ngrok en zrok, het providerfilter en acme-shop gedeeld via zowel Cloudflare als ngrok" />

Publiceert een lokale site op het openbare internet via een tunnelprovider: Cloudflare Tunnel, ngrok of zrok. Providerkaarten bovenaan tonen of elke provider is ingesteld (**Beheren** opent het paneel Providers). Je delingen staan daaronder, elk met het providericoon, provider en soort, een statusstip en het openbare adres, en een filter **Alle / Cloudflare / ngrok / zrok**; een site kan via meerdere providers tegelijk worden gedeeld. Selecteer er een om de openbare URL (**Kopiëren**, **Openen** en een QR-knop die een code toont om met een telefoon te scannen) te zien, de provider, de lokale site en de gezondheid (Verbinden, Actief, Opnieuw verbinden, Mislukt) met de laatste fout en eventuele waarschuwingen vooraf, de andere delingen van de site met **Ook delen via** voor de overige providers, en **Delen stoppen** of **Van domein verwijderen**. In een smaller venster wordt de lijst een tabel en openen de details in een drawer. **Site delen** kiest een site en een provider (met **Instellen** voor een provider die nog niet klaar is) en, voor Cloudflare, een tijdelijke snelle link of je eigen domein, of voor ngrok het statische domein of de URL die ngrok aan je account toewijst; **Providers** opent het paneel met tunnelproviders: het Cloudflare-paneel toont welke `cloudflared` in gebruik is (installeer of werk hem bij via [Tools](#tooling)), koppelt je Cloudflare-account en beheert de tunnel voor je domein; het ngrok-paneel slaat een authtoken en een optioneel statisch domein op; het zrok-paneel activeert deze machine met een zrok-accounttoken; en **Standaard voor nieuwe delingen** kiest de provider voor nieuwe delingen. Een sleutelknop bij elke deling stelt een optioneel wachtwoord in. Zie [Sites delen](./sharing).

### LAN {#lan}

<ThemedImage light="/images/lan-light.webp" dark="/images/lan-dark.webp" alt="De pagina LAN met de LAN-modus aan, het LAN-adres en instellen op afstand luisterend, een instelcode met de bijbehorende opdracht, en twee sites geopend op het LAN met hun QR-codes" />

Serveert je sites aan telefoons en andere computers op hetzelfde netwerk. Zie [`yerd lan`](../reference/cli/lan) en [Een site op een eigen poort openen](../reference/cli/lan#opening-a-site-on-its-own-port).

- **LAN-modus.** Een schakelaar die de LAN-modus aan- of uitzet. Wijzigen herstart de daemon. Zolang hij aan staat, toont de kaart het LAN-adres van deze computer, of de listener voor instellen op afstand draait, en firewalladvies; op macOS toont hij ook de opdracht `sudo yerd elevate lan` (met een kopieerknop) die poort 80 en 443 van het netwerk naar Yerd doorstuurt. Als een herstart mislukt, meldt de kaart dat de opgeslagen instelling en de draaiende daemon niet overeenkomen, zodat je het opnieuw kunt proberen.
- **Een andere computer instellen.** **Instelcode maken** maakt een eenmalige code en toont de opdracht die je in een terminal op de andere computer uitvoert, waarna die het certificaat van Yerd vertrouwt en `.test`-namen resolvet. De code verloopt na een paar minuten; de kaart telt af en vraagt om een nieuwe code zodra hij verlopen is.
- **Sites op het LAN.** Kies een site en klik op **Openen op het LAN** om hem een eigen poort te geven (uit `7400`-`7599`), zodat een telefoon hem bereikt op `http://<lan-ip>:<port>` zonder `.test`-namen en zonder het certificaat te vertrouwen. Elke geopende site toont het adres met een QR-code, de knoppen **Kopiëren** en **Openen**, eventuele waarschuwingen (een `.env`-URL op een `.test`-host, of een Vite-dev-server die het apparaat niet kan bereiken) en **Stoppen met serveren**. Een site houdt zijn poort tot je stopt met serveren.

### Diagnose {#doctor}

<ThemedImage light="/images/doctor-light.webp" dark="/images/doctor-dark.webp" alt="De pagina Diagnose" />

Spiegelt [`yerd doctor`](./diagnostics):

- **Bevindingen.** De lijst groepeert elke bevinding onder **Problemen**, **Waarschuwingen** en **Info**, elk met een telling. Het eerste probleem of de eerste waarschuwing is geselecteerd; het paneel naast de lijst toont de ernst, het volledige detail en, waar beschikbaar, een opdracht **Zelf oplossen** met een kopieerknop. **Veilige oplossingen uitvoeren** in de werkbalk voert de veilige reparaties met één klik uit, en de knop **Opnieuw controleren** draait de diagnose opnieuw en ververst de rechten hieronder. Is er niets te repareren, dan toont het paneel **Geen problemen gevonden**; kan de daemon de diagnose niet draaien, dan toont het **Gezondheidscontrole niet beschikbaar** met een knop **Opnieuw controleren**.
- **Systeemrechten.** Onder de bevindingen: Lokale CA vertrouwd, .test-resolver geïnstalleerd en Geprivilegieerde poorten 80/443. Selecteer er een om de status te zien en, als het recht niet is toegekend, een knop **Oplossen** die de actie met verhoogde rechten uitvoert. Is een recht eenmaal *wel* door Yerd toegekend, dan maakt **Terugdraaien** het ongedaan, na een bevestigingsvenster in de app en de vraag van het besturingssysteem. Moeten er twee of meer worden opgelost, dan lost **Alles oplossen** bij het label Systeemrechten ze samen op (op macOS met één wachtwoordvraag voor de resolver en de poorten). Het terugdraaien van de `.test`-resolver herstelt op macOS je vorige resolver; het terugdraaien van geprivilegieerde poorten kan alleen op macOS (Linux `setcap` heeft geen nette omkering, dus daar is geen knop).

<ThemedImage light="/images/doctor-permissions-light.webp" dark="/images/doctor-permissions-dark.webp" alt="Diagnose met het recht Lokale CA geselecteerd, met de knop Oplossen en Alles oplossen" />

::: info "Oplossen"-acties draaien de GUI nooit als root
De knoppen Oplossen draaien de geauditeerde helper `yerd elevate` na een vraag van het besturingssysteem; de GUI draait nooit met verhoogde rechten. Op Linux gebruikt dit `pkexec`, op macOS een vraag via `osascript … with administrator privileges`. Mogelijk wordt om je wachtwoord gevraagd. Zie [Verhoging en rechten](./elevation).

Op macOS verwijdert het oplossen van geprivilegieerde poorten vanuit de app ook zonder melding een `pf`-LAN-omleiding die een oudere Yerd heeft achtergelaten. Gebruik je [LAN-toegang](../reference/cli/lan), draai daarna dan `sudo yerd elevate lan` vanuit een terminal.
:::

## Kleinere vensters {#smaller-windows}

De pagina's zijn ingedeeld voor de standaard venstergrootte. Onder ongeveer 1280 pixels breed, op een klein laptopscherm of met een smaller gemaakt venster, schakelen de lijstpagina's over op een compacte indeling: de lijst wordt een tabel over de volle breedte met meer kolommen, en de inspector die er normaal naast staat, wordt een drawer die van rechts inschuift als je op een rij klikt. Escape, de sluitknop van de drawer of een klik op de achtergrond sluit hem weer. Maak het venster breder dan het breekpunt en de indeling naast elkaar komt terug.

Op de Sites-pagina toont de tabel de kolommen **PHP**, **Node**, **Framework** en **TLS** van elke site, nog steeds in dezelfde secties, en met een geselecteerde rij opent **Space** of **→** de drawer:

<ThemedImage light="/images/sites-compact-light.webp" dark="/images/sites-compact-dark.webp" alt="De Sites-pagina in een smaller venster: filterchips boven een tabel over de volle breedte met sites en de kolommen PHP, Node, Framework en TLS" />

<ThemedImage light="/images/sites-compact-drawer-light.webp" dark="/images/sites-compact-drawer-dark.webp" alt="Dezelfde smalle Sites-pagina met de inspector van acme-shop.test als drawer van rechts uitgeschoven over een gedimde tabel" />

Hetzelfde geldt voor de andere lijstpagina's: **PHP**, **Services**, **Proxy's**, **Mail**, **Insights** en **Delen**.

## Sneltoetsen {#keyboard-shortcuts}

Het venster is volledig met het toetsenbord te bedienen. Sneltoetsen volgen de conventie van elk platform: waar macOS **Cmd** (`⌘`) gebruikt, gebruikt Linux **Ctrl** met dezelfde letter. Twee ervan hoef je maar te onthouden - het **opdrachtpalet** (`⌘K` / `Ctrl+K`) springt naar elke pagina of voert elke actie uit door te typen, en het overzicht **Sneltoetsen** (`⌘/` / `Ctrl+/`) toont alles hieronder in de app zelf.

<ThemedImage light="/images/command-search-light.webp" dark="/images/command-search-dark.webp" alt="Het opdrachtpalet, met acties om naar pagina's te gaan" />

Het opdrachtpalet toont onderaan ook je sites (gegroepeerd per domein): **Openen** om een site in de browser te openen, of **Beveiligen / Beveiliging opheffen** (HTTPS aan of uit), zonder het toetsenbord los te laten.

<ThemedImage light="/images/keyboard-shortcuts-light.webp" dark="/images/keyboard-shortcuts-dark.webp" alt="Het overzicht met sneltoetsen" />

| Actie | macOS | Linux | Wat het doet |
|---|---|---|---|
| Opdrachtpalet | `⌘K` | `Ctrl+K` | Venster om elke pagina en actie te zoeken en uit te voeren |
| Sneltoetsen | `⌘/` | `Ctrl+/` | Deze lijst in de app tonen |
| Naar een pagina gaan | `⌘1` … `⌘9` | `Ctrl+1` … `Ctrl+9` | Direct naar een pagina in de zijbalk springen (zie de volgorde hieronder) |
| Instellingen | `⌘,` | `Ctrl+,` | De pagina Instellingen openen |
| Zoeken | `⌘F` | `Ctrl+F` | Focus op het filterveld van de pagina (Sites, het eventfilter van het venster Live feed) |
| Nieuw | `⌘N` | `Ctrl+N` | De hoofdactie van de pagina starten (site toevoegen, PHP installeren) |
| Vernieuwen | `⌘R` | `Ctrl+R` | De gegevens van de huidige pagina opnieuw ophalen |
| Daemon herstarten | `⇧⌘R` | `Ctrl+Shift+R` | `yerdd` herstarten |
| Thema wisselen | `⇧⌘L` | `Ctrl+Shift+L` | Wisselen tussen licht en donker (geldt voor elk venster) |
| Mailviewer openen | `⇧⌘M` | `Ctrl+Shift+M` | Het losse venster voor mail opvangen openen |
| Dumpsviewer openen | `⇧⌘D` | `Ctrl+Shift+D` | Het losse venster Live feed openen voor de in Insights geselecteerde site |
| Site koppelen | `⇧⌘N` | `Ctrl+Shift+N` | Het dialoogvenster Site koppelen op de Sites-pagina openen |
| Map parkeren | `⇧⌘P` | `Ctrl+Shift+P` | De mapkiezer om te parkeren op de Sites-pagina openen |
| Door dumpcategorieën bladeren | `⌃⇥` / `⌃⇧⇥` | `Ctrl+Tab` / `Ctrl+Shift+Tab` | Tussen de categoriechips in het venster Live feed wisselen |
| Venster sluiten | `⌘W` | `Ctrl+W` | Het venster naar de tray verbergen |
| Dialoogvenster sluiten | `Esc` | `Esc` | Het open modale venster sluiten |

`⌘1`…`⌘9` zijn: **1** Overzicht, **2** PHP, **3** Sites, **4** Tools, **5** Services, **6** Mail, **7** Insights, **8** Instellingen, **9** Diagnose. Node, Proxy's, Delen en LAN hebben geen cijfer - die bereik je via de zijbalk of het opdrachtpalet.

::: info De app afsluiten
Er is geen sneltoets om af te sluiten: het venster sluiten (`⌘W` / `Ctrl+W`) verbergt het naar de tray en laat de daemon altijd draaien. Sluit af via het traymenu, of op macOS met de standaard `⌘Q`. Afsluiten laat de daemon ook draaien, tenzij **Daemon stoppen wanneer je de Yerd-app afsluit** aan staat in Instellingen › Opstarten; dan stopt het ook de daemon, je lokale sites en de meeste `yerd`-CLI-commando's tot hij opnieuw is gestart.
:::

Op macOS opent een linkerklik op het menubalkicoon een snel paneel waarin je je sites filtert en er een opent in de browser, je voorkeurseditor of je voorkeursterminal (ingesteld in [Instellingen](#settings)); een rechterklik opent het traymenu. Op Linux opent het item **Naar site springen…** in het traymenu de app met het opdrachtpalet klaar.

<ThemedImage light="/images/tray-panel-light.webp" dark="/images/tray-panel-dark.webp" alt="Het snelle paneel op macOS: een filterveld, dan Favorieten, Recent en Sites met acties voor openen, editor, terminal, map en ster, en een statusregel met Dashboard openen" width="360" />

## Gerelateerd {#related}

- [Aan de slag](./getting-started) - Yerd installeren en de onboarding bij de eerste start doorlopen
- [De daemon](./daemon) - wat `yerdd` is en hoe hij draait
- [Sites](./sites) · [PHP-versies](./php-versions) · [HTTPS en certificaten](./https) - de functies die de GUI toont
- [Verhoging en rechten](./elevation) - hoe "Oplossen"-acties zonder root blijven
- [CLI-referentie](../reference/cli/) - de `yerd`-opdrachtregel, een volwaardig alternatief
- [Desktop App Internals](/developer/gui) - de Tauri/Vue-architectuur voor bijdragers
- [Broncode op GitHub](https://github.com/forjedio/yerd) - `apps/yerd-gui`
