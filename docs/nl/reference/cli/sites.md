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
