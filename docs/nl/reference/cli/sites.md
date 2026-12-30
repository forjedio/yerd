# Sites {#sites}

Een mappenstructuur wordt op een van twee manieren geserveerd: **parkeer** een bovenliggende map, zodat elke submap automatisch een `<child>.test`-site wordt, of **koppel** één map onder een expliciete naam. Zie de [gids over sites](../../guide/sites) voor het volledige model.

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd sites` | Alle geparkeerde en gekoppelde sites tonen. | `yerd sites` |
| `yerd park <PATH>` | Een map parkeren: elk van de submappen wordt een `.test`-site. | `yerd park ~/Sites` |
| `yerd unpark <PATH>` | Het parkeren van een map opheffen, zodat de submappen niet meer worden geserveerd. Gekoppelde sites blijven ongemoeid. | `yerd unpark ~/Sites` |
| `yerd link` | De huidige map koppelen, met de naam van de map. | `yerd link` |
| `yerd link <NAME>` | De huidige map koppelen onder een expliciete naam. | `yerd link blog` |
| `yerd link <PATH>` | Een map koppelen, met de naam van de map. | `yerd link ~/code/blog` |
| `yerd link <NAME> <PATH>` | Een map koppelen onder een expliciete naam. | `yerd link blog ~/code/blog` |
| `yerd unlink <NAME>` | Een gekoppelde site op naam verwijderen. | `yerd unlink blog` |
| `yerd root <NAME> <PATH>` | De geserveerde map (webroot) van een site instellen, relatief aan de projectmap. | `yerd root blog public` |
| `yerd root <NAME> --auto` | Een site terugzetten op automatische webrootdetectie. | `yerd root blog --auto` |
| `yerd migrate <TOOL>` | Elke site importeren die Herd, Valet, Lerd of Flock op deze machine kent. | `yerd migrate lerd` |
| `yerd edit [NAME]` | De map van een site openen in je voorkeurseditor. Zonder naam de site die de huidige map bevat. | `yerd edit blog` |
| `yerd term [NAME]` | Een terminal openen in de map van een site met je voorkeursterminal. | `yerd term` |

```sh
# Park a folder of projects: every subdirectory is reachable at <name>.test
yerd park ~/Sites

# Link one project under a specific name (serves https://blog.test once secured)
yerd link blog ~/code/blog

# Link the current project, named after its folder
cd ~/code/blog && yerd link

# See everything yerd is serving
yerd sites
```

`yerd sites` toont een tabel met de kolommen `NAME`, `KIND` (`parked` of `linked`), `PHP` (de versie, gevolgd door ` (default)` als de site de globale standaard volgt in plaats van een vastgezette versie), `SECURE`, `SERVED` en `DOCROOT`. `SERVED` is de webroot relatief aan de document root (`/` betekent dat de projectroot zelf wordt geserveerd). Zijn er geen sites, dan toont het `geen sites`. Een kolom `DOMAIN` verschijnt alleen als minstens één site een aangepast primair domein of een overschaduwd apex-domein heeft; elke cel bevat de primaire FQDN van de site, `apex overschaduwd door <site>` als een andere site het apex-domein claimt, of `-`. Gebruik [`yerd domain list`](./domains) om alle domeinen per site te zien (inclusief subdomeinen en wildcards).

Heeft de map die je koppelt, of een project in de map die je parkeert, instellingen van Herd, Valet,
Lerd, Flock of EnvKit, dan tonen `link` en `park` na afloop een hint. `link` verwijst naar
[`yerd init`](./init#importing-another-tool-s-settings) in die map; `park` telt de projecten en
noemt ook `yerd migrate <tool>` als de installatie van die tool op deze machine is gevonden. Met
`--json` wordt de hint nooit getoond.

::: details Hoe sitenamen worden gevalideerd
`link`, `unlink`, `secure`, `unsecure` en `root` valideren de naam aan de clientkant voordat ze verbinding maken: een naam moet één geldig DNS-label zijn. Een ongeldige naam (bijvoorbeeld `bad name` of `bad/name`) faalt direct met een gebruiksfout en exitcode `2`, voordat er een verzoek bij de daemon aankomt.

`link` accepteert één positioneel argument, als naam of als pad: een argument met een padscheidingsteken (of `.`/`..`) wordt als map behandeld, en de sitenaam wordt afgeleid van de mapnaam (een afsluitend publiek suffix zoals `.com` of `.co.uk` valt weg, daarna wordt alles in kleine letters gezet en worden reeksen ongeldige tekens samengevoegd tot één `-`, dus `laravel.com` wordt gekoppeld als `laravel`); een los woord wordt altijd als naam behandeld, ook als er toevallig een submap met dezelfde naam bestaat. Zonder argumenten wordt de huidige map gekoppeld en vernoemd naar de eigen mapnaam.
:::

::: tip Webrootdetectie
Yerd detecteert automatisch vanuit welke map elke site wordt geserveerd (bijvoorbeeld `public/` voor Laravel, de projectroot voor WordPress). Bij een **geparkeerde** site gebeurt die detectie doorlopend terwijl het project verandert. Bij een **gekoppelde** site draait de detectie één keer, bij het eerste koppelen; daarna wordt ze niet automatisch opnieuw uitgevoerd. `yerd root <name> <path>` legt de webroot voor beide soorten expliciet vast. `yerd root <name> --auto` (of zonder pad) gaat terug naar automatische detectie: voor een gekoppelde site wordt de eenmalige detectie direct opnieuw uitgevoerd en het nieuwe resultaat vastgelegd; voor een geparkeerde site wordt de vastgelegde waarde gewist en valt de site terug op de doorlopende, bewaakte detectie. Het pad moet verwijzen naar een map binnen de projectmap van de site. Zie de [gids over sites](../../guide/sites#web-root-the-served-directory).
:::

::: warning Over `unpark`
De daemon slaat geparkeerde roots op onder hun canonieke pad en vergelijkt `unpark` **exact** met die opgeslagen string. `yerd` probeert het pad dat je typt zo goed mogelijk te canonicaliseren (symlinks en relatieve paden worden opgelost), zodat het overeenkomt. Als de map van de schijf is verwijderd, kan het pad niet worden gecanonicaliseerd; geef dan het exacte opgeslagen pad op. Voer `yerd list parked` uit om de canonieke paden te zien die de daemon bewaart, inclusief lege roots die geen sites opleveren en daarom niet in `yerd sites` verschijnen.
:::

## `yerd edit` en `yerd term` {#yerd-edit-and-yerd-term}

```sh
yerd edit            # the site containing the current directory
yerd edit blog       # a named site
yerd term
yerd term blog
```

`yerd edit` opent de map van een site in je voorkeurseditor, en `yerd term` opent er een terminal met je voorkeursterminal. Beide gebruiken de keuzes die je in de desktop-app hebt gemaakt onder [Instellingen › Externe apps](../../guide/desktop-app#settings), die de daemon bewaart (zie [`[external_apps]`](../configuration#external-apps)); er zijn geen CLI-opdrachten om ze te wijzigen.

| Argument | Betekenis |
| --- | --- |
| `NAME` | De site die je opent, ongeacht hoofdletters. Zonder naam de site waarvan de map de huidige map bevat (de diepste als sites genest zijn). |

De editor wordt gekozen zoals de knop **Editor** in de desktop-app dat doet: de eigen editor van de site, dan de voorkeurseditor, dan de beste editor die Yerd vindt, en ten slotte de bestandsbeheerder van je systeem. De terminal is de voorkeursterminal, of de standaardterminal van het systeem als er geen is ingesteld. De CLI start de app op je eigen machine, los van je shell, dus de shell sluiten of op Ctrl-C drukken laat de app open.

Als een gekozen app niet meer geïnstalleerd is, opent de volgende in die volgorde en noemt een melding op stderr de ontbrekende app, bijvoorbeeld `yerd: Nova is niet geïnstalleerd, dus is Zed gebruikt; kies een andere app in Instellingen`.

Met `--json` toont hij de site, de map, de app die geopend is (`null` voor de systeemstandaard) en de ontbrekende app, als die er is:

```json
{
  "site": "blog",
  "path": "/Users/you/code/blog",
  "app": "Zed",
  "missing": null
}
```

| Code | Betekenis |
| --- | --- |
| `0` | Geopend. |
| `1` | Geen site met die naam, de daemon gaf een fout, of de app kon niet starten. |
| `2` | Er is geen naam opgegeven en de huidige map ligt niet in een site. |
| `69` | De daemon draait niet. |
| `74` | Een andere transport- of I/O-fout. |

## `yerd migrate` {#yerd-migrate}

```sh
yerd migrate herd          # macOS only
yerd migrate valet         # macOS only
yerd migrate lerd
yerd migrate flock --yes   # import without asking
```

Importeert elke site die de tool op deze machine kent: parkeert de geparkeerde mappen, koppelt de
gekoppelde sites, schrijft de instellingen van elk project naar een nieuwe `.yerd.toml` en past die
toe, en maakt de proxy's voor hele hosts opnieuw aan (met HTTPS als de tool ze beveiligd
serveerde). De bestanden van de andere tool worden alleen gelezen. Zie
[Importeren uit andere tools](../../guide/importing-from-other-tools) voor wat de import per tool
leest.

Eerst toont het het plan: de geparkeerde mappen, elke site met wat ermee gebeurt (gekoppeld, al een
Yerd-site of geserveerd vanuit de geparkeerde map; en of er een `.yerd.toml` wordt geschreven of de
`.yerd.toml` die al in de map staat wordt toegepast), de proxy's, elk conflict waardoor een item wordt overgeslagen, en
de instellingen die niet worden geïmporteerd. Daarna vraagt het
`N site(s), N geparkeerde map(pen) en N proxy('s) importeren?`. Declareren sites processen, dan
toont het de opdrachten en vraagt `Deze opdrachten laten uitvoeren?` (standaard nee); weiger je,
dan wordt de rest toch geïmporteerd, zonder die processen.

| Optie | Beschrijving |
| --- | --- |
| `--yes` | Importeren zonder te vragen. Processen worden op deze manier nooit toegestaan. |

Zonder terminal en zonder `--yes` toont het het plan en eindigt met
``Proefrun: er is niets gewijzigd.``. Met `--json` wordt het plan als één JSON-object getoond, of
met `--yes` het resultaat van de job zoals bij [`yerd init`](./init#json-output). Tijdens de import
wordt elke regel getoond zodra die gebeurt, met `warning:` voor een overgeslagen item, zoals een
naam die een andere site al gebruikt.

| Code | Betekenis |
| --- | --- |
| `0` | Geïmporteerd (waarschuwingen meegerekend), of een proefrun. |
| `1` | Een item is mislukt, het plan is afgewezen, of de daemon heeft de import geweigerd. |
| `69` | De daemon draait niet. |
| `74` | Een andere transport- of I/O-fout. |
