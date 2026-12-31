# Projectbestand (.yerd.toml) {#project-file-yerd-toml}

Een `.yerd.toml` in de root van een project beschrijft hoe Yerd dat project
moet serveren: de sitenaam, PHP-versie, HTTPS, een optionele Node-versie, extra
domeinen, response-headers, padregels voor proxy's, de services die het nodig
heeft en de PHP-extensies die het verwacht. Commit het bestand, en een teamgenoot
heeft met twee opdrachten een werkende site:

```sh
git clone git@github.com:acme/shop.git && cd shop
yerd init
```

`yerd init` leest het bestand, koppelt de map, installeert de gevraagde PHP- en
Node-versies als ze ontbreken, installeert en start de services, en meldt elk
onderdeel terwijl het bezig is. Draai je het opnieuw, dan verandert er niets aan
wat al klopt.

```toml
# Yerd project file. Commit it, then teammates run `yerd init`.
# Reference: https://yerd.app/reference/project-file

name = "acme"
php = "8.4"
secure = true
node = "22"
domains = ["*.acme", "admin.acme"]
extensions = ["imagick", "redis"]

[headers]
Access-Control-Allow-Origin = "*"

[proxy_rules]
"/app" = "http://127.0.0.1:3000"

[services]
mysql = "8.4"
redis = "*"
```

Elke sleutel is optioneel. Zie de [`.yerd.toml`-referentie](../reference/project-file)
voor elk veld, de validatie en hoe het wordt weggeschreven.

::: tip `.yerd.toml` is niet `yerd.toml`
[`yerd.toml`](../reference/configuration) is het eigen statusbestand van Yerd per
gebruiker, beheerd door de daemon. `.yerd.toml` (met de punt ervoor) is een klein
bestand dat je in een project commit. Yerd leest het alleen als je het toepast;
het wordt nooit geraadpleegd bij het afhandelen van verzoeken.
:::

## Er een maken {#creating-one}

Draai `yerd init` in een projectmap zonder `.yerd.toml`. Een korte wizard
vraagt naar de sitenaam, PHP-versie, HTTPS, Node-versie, services, extra
domeinen en vereiste PHP-extensies, elk vooraf ingevuld op basis van de site die
de map al serveert (of op basis van de mapnaam en je standaard-PHP bij een nieuwe
site). Daarna toont hij het bestand dat hij gaat schrijven en vraagt hij of dat mag:

```text
$ yerd init
Site name [shop]:
PHP version [8.4]:
Serve over HTTPS? [y/N]: y
Node version (blank = not managed, `none` clears): 22
Services (comma list of engine[@version], e.g. mysql@8.4, redis): mysql@8.4, redis
Extra domains without the TLD (comma list, e.g. admin.acme, *.acme): admin.shop
Required PHP extensions (comma list, e.g. redis, imagick): redis

# Yerd project file. Commit it, then teammates run `yerd init`.
...
Write .yerd.toml and apply it? [Y/n]:
```

De bestaande response-headers, padregels voor proxy's en inactiviteitstimeout van
de site gaan zonder vraag mee in het bestand. De daemon schrijft het bestand en
past het meteen toe. De wizard heeft een terminal nodig: zonder terminal (of met
`--json`) stopt `yerd init` in een map zonder bestand met een gebruiksfout.

Om het bestand zonder vragen vanuit de huidige instellingen van een site te
schrijven, voer je `yerd init --export` uit of gebruik je **Exporteren naar
.yerd.toml** in de desktop-app (zie [hieronder](#sharing-your-changes)).

## Er een toepassen {#applying-one}

Als er een `.yerd.toml` is, past `yerd init` die toe, samen met eventuele
[lokale wijzigingen](#local-changes), en toont het één regel per onderdeel. De enige vraag die het stelt, is of de
[`[[processes]]`](./site-processes#sharing-processes-with-your-team) uit het
bestand mogen draaien, en alleen als die opdrachten bevatten die je nog niet hebt
goedgekeurd:

```text
$ yerd init
Applying /Users/me/Code/shop/.yerd.toml
applied: linked shop
installed: PHP 8.4
applied: PHP 8.4
applied: HTTPS on
applied: domain admin.shop.test
installed: Node 22
applied: Node 22
installed: mysql 8.4.9
unchanged: redis *
unchanged: extension redis
done: 8 applied, 2 unchanged, 0 warning(s), 0 failed
```

Elke regel begint met wat er gebeurde: `applied:`, `installed:`, `started:`,
`unchanged:`, `warning:` of `failed:`. De taak draait in de daemon, dus de
desktop-app en de CLI passen een bestand op precies dezelfde manier toe.

Wat toepassen doet, in volgorde:

1. **Site.** Een map die nog geen site is, wordt gekoppeld onder `name` (of
   onder de mapnaam als `name` ontbreekt, dezelfde regel als bij `yerd link`).
   Een map die al gekoppeld is, houdt zijn naam. Een geparkeerde map waarvan de
   naam afwijkt van `name` wordt gekoppeld onder `name`; de geparkeerde
   PHP-versie en HTTPS-instelling gaan mee, tenzij het bestand ze instelt, en
   dat geldt ook voor een webroot die je met de hand hebt ingesteld (anders
   detecteert de gekoppelde site die automatisch).
2. **PHP, HTTPS, domeinen, headers en padregels.** Elke opgegeven waarde wordt
   op de site ingesteld. Domeinen krijgen je TLD erachter, dus `admin.acme`
   wordt `admin.acme.test`. Een padregel waarvan de site het prefix al heeft met
   een andere upstream, wordt omgezet naar de nieuwe.
3. **Node.** De `node`-selector wordt de opgeslagen Node-voorkeur van de site.
4. **Processen.** Elke `[[processes]]`-regel wordt aan de site toegevoegd, of
   vervangt het proces met dezelfde naam; daarna worden de processen van de site
   in de volgorde van het bestand gezet (processen die je lokaal hebt
   toegevoegd, komen erachter), en wordt `idle_timeout` ingesteld. Omdat dit opdrachten
   zijn die op jouw machine draaien, toont toepassen ze eerst allemaal volledig
   en vraagt het om bevestiging; zie [Siteprocessen](./site-processes#sharing-processes-with-your-team).
5. **Services.** Elke service wordt waar nodig geïnstalleerd en gestart.
6. **Extensies.** Elke extensie wordt gecontroleerd tegen de PHP-versie van de site.

Toepassen **voegt alleen toe en werkt bij**. Niets wat in het bestand ontbreekt,
wordt verwijderd: een domein, header of padregel die je lokaal hebt toegevoegd,
blijft staan.

### Installaties {#installs}

Toepassen installeert wat het bestand nodig heeft en jij nog niet hebt: een
PHP-versie, een Node-release die overeenkomt met `node`, en service-engines. Elke
installatie krijgt een eigen `installed:`-regel, en gebeurt alleen als je
`yerd init` draait of het bestand vanuit de app toepast. Legacy PHP-versies (ouder
dan 8.2) worden nooit op deze manier geïnstalleerd: dat onderdeel mislukt met de
opdracht `yerd install php <version> --legacy` die je eerst moet draaien.

### Waarschuwingen en fouten {#warnings-and-failures}

Toepassen overschrijft nooit iets wat elders thuishoort. Dit wordt gemeld als
`warning:`-regels, en de taak slaagt toch:

- een domein dat een andere site al serveert (`...; skipped`);
- een map die onder een andere naam dan `name` is gekoppeld;
- een service die alleen is geïnstalleerd in een versie buiten de opgegeven
  versie (met de opdracht `yerd service change-version` om over te stappen);
- een vereiste extensie die niet beschikbaar is (met de opdracht `yerd xdebug on`
  of `yerd php ext add` om het op te lossen);
- een `.nvmrc` of `.node-version` die een andere Node-versie vastzet.

Een `failed:`-regel is een onderdeel dat niet kon worden toegepast, zoals een
download die offline mislukte of een legacy PHP-versie die niet is geïnstalleerd.
De andere onderdelen draaien gewoon door, de site blijft gekoppeld, en de taak
eindigt als mislukt met "N items konden niet worden toegepast". `yerd init` sluit
dan af met `1`. Los de oorzaak op en draai `yerd init` opnieuw.

## Services en versieprefixen {#services-and-version-prefixes}

De waarde van een service is een versie-**prefix**, die deel voor deel wordt
vergeleken: `"8.4"` komt overeen met `8.4.9` maar niet met `8.40.1`, `"8"` komt
overeen met elke `8.x`, en `"*"` met elke versie.

- Er is een passende versie geïnstalleerd: die wordt gestart als hij niet draait.
- Er is niets geïnstalleerd: de nieuwste beschikbare versie die bij het prefix
  past, wordt geïnstalleerd en gestart.
- Er zijn alleen andere versies geïnstalleerd, of de service is ingesteld op een
  versie die niet past: een waarschuwing, en er wordt niets omgezet.

De engines zijn `mysql`, `mariadb`, `postgres`, `mongodb`, `clickhouse`, `redis`,
`meilisearch` en `elasticsearch`. Zet voor `mongodb` een major- of minorversie vast (`mongodb = "8"`):
MongoDB biedt alleen de huidige patch van elke releaselijn aan, dus een volledige
patchversie kan niet meer nieuw worden geïnstalleerd zodra de volgende uitkomt.
Een passende versie die al is geïnstalleerd, voldoet nog steeds, omdat
geïnstalleerde versies eerst worden gecontroleerd. Zet voor `clickhouse` een
releaselijn vast (`clickhouse = "26.8"`): ClickHouse biedt alleen de nieuwste patch
aan van elke lijn die het vermeldt. Zet voor `elasticsearch` een major of de
8.19-lijn vast (`elasticsearch = "9"` of `"8.19"`): Elasticsearch biedt alleen de
nieuwste gepubliceerde 9.x en 8.19.x aan. Toepassen maakt geen databases
aan; gebruik daarvoor [`yerd db create`](../reference/cli/db).

## Lokale wijzigingen {#local-changes}

`.yerd.toml` bevat wat het team deelt. Zodra een project er een heeft, blijft dat
bestand ongemoeid als je de site wijzigt met de gebruikelijke opdrachten of in de
desktop-app. De wijziging wordt ernaast opgeslagen, in `.yerd.local.toml`:

| Wijziging | Opgeslagen in `.yerd.local.toml` als |
| --- | --- |
| `yerd use`, de PHP-kiezer | `php` |
| `yerd secure` / `unsecure`, de HTTPS-schakelaar | `secure` |
| `yerd domain add` / `remove` / `primary` / `reset` | `domains` |
| `yerd header set` / `remove` | `[headers]` |
| `yerd proxy add` / `edit` / `remove` voor een padregel | `[proxy_rules]` |
| `yerd node use <v> --site`, `yerd node unset --site` | `node` |
| `yerd processes settings <SITE> --idle-timeout`, **Stoppen na inactiviteit van** in de app | `idle_timeout` |

Het lokale bestand hoort alleen bij jouw machine. Yerd past je `.gitignore` niet
aan, dus voeg het bestand daar één keer aan toe:

```txt
.yerd.local.toml
```

Het bevat alleen wat afwijkt van `.yerd.toml`, dus al het andere blijft het
gecommitte bestand volgen. Zet je een waarde terug naar de gecommitte, dan
verdwijnt die uit het lokale bestand. Bij het toepassen van het project
(`yerd init`, of **.yerd.toml toepassen** in de app) worden beide bestanden
gelezen, en het lokale bestand gaat voor waar ze overlappen.

Yerd maakt het lokale bestand alleen aan in een map met een `.yerd.toml`. Een
nieuw domein primair maken voegt het toe aan `domains` (welk domein primair is,
wordt niet opgeslagen). Wijzigingen aan services, extensies en processen worden
in geen van beide bestanden opgeslagen.

### Verwijderde onderdelen {#removals}

Verwijder je iets dat in `.yerd.toml` staat, zoals een domein of een header, dan
zet het lokale bestand het onder `[removed]`, zodat het project opnieuw toepassen
het niet terugbrengt. Voeg je het weer toe, dan verdwijnt die vermelding.

Een vermelding onder `[removed]` voorkomt alleen dat toepassen het onderdeel
toevoegt. Toepassen haalt nooit iets van een site af, dus een onderdeel dat je
zelf onder `[removed]` zet, blijft op een site die het al heeft totdat je het daar
ook verwijdert.

### Je wijzigingen delen {#sharing-your-changes}

Wil je de huidige instellingen van de site de instellingen van het team maken,
exporteer ze dan: kies **Exporteren naar .yerd.toml** in de desktop-app, of voer
dit uit in de projectmap:

```sh
yerd init --export
```

Exporteren schrijft de instellingen naar `.yerd.toml` en verwijdert daarna
`.yerd.local.toml`. Kan het lokale bestand niet worden verwijderd, dan meldt het
exporteren een fout, maar `.yerd.toml` is dan al geschreven; je kunt veilig
opnieuw exporteren.

Alleen exporteren verwijdert het lokale bestand. Staat er al een in de map als de
wizard van `yerd init` of een [import](./importing-from-other-tools) `.yerd.toml`
aanmaakt, dan blijft het staan en gaat het nog steeds voor op het nieuwe bestand.

::: warning Opmerkingen blijven niet behouden
Als Yerd een van beide bestanden schrijft, bouwt het dat opnieuw op: sleutels in
een vaste volgorde, arrays en tabellen gesorteerd, en bovenaan een opmerking van
twee regels. Bij exporteren gaan je eigen opmerkingen en opmaak in `.yerd.toml`
verloren; een latere lokale wijziging doet hetzelfde in `.yerd.local.toml`.
:::

Is een van beide bestanden een symlink, groter dan 64 KiB of ongeldig, dan weigert
`yerd init` het project toe te passen, en worden latere wijzigingen aan de site
niet opgeslagen totdat je dat hebt opgelost. Zie de
[referentie voor lokale instellingen](../reference/project-file#local-overrides)
voor alle sleutels.

## Node-voorrang {#node-precedence}

De sleutel `node` stelt de **opgeslagen Node-voorkeur** van de site in, dezelfde
die `yerd node use <version> --site` instelt. De gebruikelijke volgorde van Node
blijft gelden:

1. de dichtstbijzijnde `.nvmrc` of `.node-version`, gezocht in de huidige map
   en daarna in elke bovenliggende map tot aan de projectmap (in een map met
   beide wint `.nvmrc`; een bestand dichter bij de huidige map wint van een
   bestand verder omhoog, van welk type ook),
2. dan de opgeslagen voorkeur (wat `node` instelt),
3. dan de globale standaard.

Een `.nvmrc` met een andere versie wint dus van `node`; toepassen waarschuwt
daarvoor en de wizard noemt het vóór de vraag over Node. Laat `node` weg als Yerd
Node voor het project helemaal niet moet beheren. Zie [Node.js](./node#per-site-versions).

## In de desktop-app {#in-the-desktop-app}

- **Bestaande map koppelen** zoekt naar een `.yerd.toml` zodra je een map kiest
  of het pad typt. Is er een, dan toont het **Deze map bevat een .yerd.toml.**
  met een schakelaar **Toepassen na koppelen**, die standaard aan staat. De
  sitenaam komt dan uit het bestand en de PHP- en HTTPS-velden zijn verborgen;
  **Site koppelen** past het bestand toe, en een melding toont het resultaat met
  het aantal waarschuwingen. Zet de schakelaar uit om de map te koppelen onder een
  naam die je zelf kiest, met de standaard-PHP-versie en HTTPS uit; de PHP- en
  HTTPS-velden blijven verborgen, en latere wijzigingen aan een van beide worden
  opgeslagen in `.yerd.local.toml`. Een ongeldig bestand wordt in het
  dialoogvenster gemeld, en je kunt dan nog gewoon koppelen. Klik je op
  **Site koppelen** voordat het zoeken klaar is en wordt er een bestand gevonden,
  dan wordt er nog niets gekoppeld: het dialoogvenster toont het bestand en wacht
  op een tweede klik.
- Het **···**-menu van een site bevat **.yerd.toml toepassen**, dat het bestand
  in de map van de site toepast (handig voor geparkeerde sites, die nooit door het
  koppeldialoogvenster gaan), en **Exporteren naar .yerd.toml**, dat de huidige
  PHP, HTTPS, domeinen, headers, padregels, Node-voorkeur en inactiviteitstimeout
  van de site naar het bestand schrijft en daarna `.yerd.local.toml` verwijdert.
  De inactiviteitstimeout wordt weggelaten als de site de globale standaard volgt.
  Exporteren behoudt `name`, `[services]`, `extensions` en `[[processes]]` uit het
  bestand, en een `node`-selector die bij de opgeslagen voorkeur past (dus
  `node = "22"` blijft staan nadat een nieuwere 22.x is geïnstalleerd).
  Het voegt geen processen toe die niet al in het bestand staan. Als een
  geparkeerde map ook onder een andere naam is gekoppeld, hoort het bestand bij de
  gekoppelde site: exporteren van de geparkeerde site wordt geweigerd met een fout
  die de gekoppelde site noemt die je in plaats daarvan moet exporteren.

## Beperkingen {#limitations}

- **Geparkeerde mappen houden ook hun geparkeerde naam.** Een bestand toepassen
  waarvan de `name` afwijkt van de naam van een geparkeerde map, koppelt de map
  onder `name`, maar de geparkeerde hostnaam blijft er ook naartoe routeren totdat
  je het parkeren van de bovenliggende map opheft of de map hernoemt.
- **Hostproxy's worden niet ondersteund.** `[proxy_rules]` dekt
  padregels op de site, inclusief het Reverb-geval; hostproxy's zijn
  globale namen die niet aan een project vastzitten, dus voeg die toe met
  [`yerd proxy add`](../reference/cli/proxies).
- **Extensies worden alleen gecontroleerd.** Xdebug, FFI en eigen extensies gelden
  voor elke site op een PHP-versie, en een eigen extensie is een pad op één
  machine, dus toepassen meldt wat ontbreekt en verandert ze nooit. Het herkent
  extensies die in PHP zijn meegecompileerd, geregistreerde eigen extensies, Xdebug
  als die aan staat, en de meegeleverde pcov, die alleen voor de CLI is (gebruik
  `phpcover`).
- **Alleen Node.** Bun is in Yerd één globale tool zonder versie per site, dus die
  kun je niet opgeven.
- **Geen services per site.** De Reverb-service van een site (`reverb:<site>`) en
  andere services per site maken geen deel uit van het bestand.
- **Primaire domeinen** en onderdrukte standaarddomeinen worden niet vastgelegd.
- **Symlinks worden geweigerd.** Een `.yerd.toml` of `.yerd.local.toml` die een
  symlink is, wordt niet gelezen, toegepast of herschreven.
- **Opmerkingen gaan verloren** als Yerd een van beide bestanden herschrijft (zie
  hierboven).

## Zie ook {#see-also}

- [`.yerd.toml`-referentie](../reference/project-file) - elk veld en elke regel.
- [`yerd init`](../reference/cli/init) - de opdracht, de uitvoer en de exitcodes.
- [Sites](./sites) - parkeren, koppelen en domeinen.
- [Services en databases](./services) - engines installeren en draaien.
