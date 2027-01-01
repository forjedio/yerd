# Referentie voor het projectbestand (.yerd.toml) {#project-file-reference-yerd-toml}

`.yerd.toml` is het gecommitte projectbestand dat [`yerd init`](./cli/init) en
de desktop-app lezen. Het staat in de hoofdmap van het project (de map die je
koppelt, niet de webroot `public/`). Deze pagina beschrijft elke sleutel en
regel; de [gids over het projectbestand](../guide/project-file) legt de werkwijze uit.

::: tip Niet hetzelfde als `yerd.toml`
[`yerd.toml`](./configuration) is de eigen status van Yerd per gebruiker, beheerd
door de daemon. `.yerd.toml` is een klein projectbestand dat je commit. Toepassen
schrijft naar de status van de site in `yerd.toml`; verzoeken worden altijd
geserveerd vanuit `yerd.toml`, nooit vanuit het projectbestand.
:::

## Voorbeeld {#example}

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

[[processes]]
name = "vite"
command = "npm run dev"
ready = { file = "public/hot" }
```

## Velden {#fields}

Elke sleutel is optioneel. Een leeg bestand is geldig en koppelt de map onder
de eigen mapnaam.

| Sleutel | Type | Validatie | Bij toepassen | Opgeslagen in het lokale bestand door |
| --- | --- | --- | --- | --- |
| `name` | string | Een [sitenaam](../guide/sites#site-name-rules). Die wordt genormaliseerd zoals de naam van een geparkeerde map (kleine letters, andere tekens worden koppeltekens), en een naam waar niets geldigs van overblijft, wordt geweigerd. | Koppelt een nieuwe map onder deze naam; zonder deze sleutel geldt de mapnaam. Een geparkeerde map met een andere naam wordt onder deze naam gekoppeld. Een map die al onder een andere naam gekoppeld is, blijft zoals hij is, met een waarschuwing. | Nooit. Je kunt hem niet lokaal instellen; exporteren vult hem alleen in als hij ontbreekt. |
| `php` | string | Een PHP-versie, `"major.minor"` (bijvoorbeeld `"8.3"`). | Installeert de versie als die ontbreekt (geen legacy-versies) en stelt hem daarna in op de site. Zonder deze sleutel blijft de PHP-versie van de site ongemoeid. | `yerd use` |
| `secure` | boolean | | Zet HTTPS aan of uit. Zonder deze sleutel blijft het zoals het is. | `yerd secure` / `yerd unsecure` |
| `node` | string | Een Node-selector: een major (`"22"`), een minor of volledige versie (`"22.12.0"`), `"node"` (nieuwste), `"lts/*"` of `"lts/<codename>"`. | Installeert een passende release als er nog geen is, en slaat die op als Node-voorkeur van de site. Zonder deze sleutel beheert Yerd Node niet voor het project. | `yerd node use <v> --site` stelt hem in; `yerd node unset --site` verwijdert hem. |
| `domains` | array van strings | Domeinen **zonder de TLD**: `"admin.acme"`, `"*.acme"`, `"acme-api"`. Dubbele worden weggelaten. Een domein dat op je TLD eindigt (`"admin.acme.test"`), wordt geweigerd voordat er iets wordt toegepast. | Elk domein wordt aan de site toegevoegd met je TLD erachter. Een domein dat een andere site serveert, geeft een waarschuwing. | `yerd domain add` / `remove` / `reset`; `yerd domain primary` voegt een nieuw domein toe (welk domein primair is, wordt niet opgeslagen) |
| `extensions` | array van strings | PHP-modulenamen in kleine letters, cijfers en `_`. Dubbele worden weggelaten. | Alleen gecontroleerd, tegen de PHP-versie van de site. Een ontbrekende extensie geeft een waarschuwing. | Niet opgeslagen. |
| `[headers]` | tabel, naam = waarde | Elke header moet een geldige [response-header](./cli/headers#validation) zijn; twee namen die alleen in hoofdletters verschillen, worden geweigerd. | Elke header wordt op de site ingesteld en vervangt een header met dezelfde naam. | `yerd header set` / `remove` |
| `[proxy_rules]` | tabel, padprefix = URL | Een padprefix dat met `/` begint en een `http://`- of `https://`-upstream, zoals bij [`yerd proxy add`](./cli/proxies). Twee regels kunnen geen prefix delen. | Elke regel wordt toegevoegd; een prefix dat de site al heeft met een andere upstream, wordt omgezet. | `yerd proxy add` / `edit` / `remove` op een padregel |
| `[services]` | tabel, engine = versie | De engine is een van `mysql`, `mariadb`, `postgres`, `mongodb`, `clickhouse`, `redis`, `meilisearch`, `elasticsearch`. De versie is `"*"` of een prefix met punten zoals `"8.4"`. | Zie [Serviceversies](#service-versions). | Niet opgeslagen. |
| `idle_timeout` | integer | Minuten, minimaal 1. | Stelt de inactiviteitstimeout van de [processen](../guide/site-processes) van de site in. Zonder deze sleutel blijft die ongemoeid. | `yerd processes settings --idle-timeout <MINUTES>` stelt hem in; `--idle-timeout default` verwijdert hem. |
| `[[processes]]` | array van tabellen | Zie [Processen](#processes). | Voegt elk proces toe of werkt het bij nadat je de commando's hebt bevestigd, en zet ze daarna in de volgorde van het bestand, omdat `run`-processen in die volgorde draaien. Processen die de site heeft maar het bestand niet, blijven ongemoeid en komen erna. | Niet opgeslagen. Exporteren behoudt de processen die al in het bestand staan en voegt die van de site zelf niet toe. |
| `[worktrees]` | tabel | Zie [Worktrees](#worktrees). | Niet toegepast. Yerd leest het uit de hoofdcheckout als het een git-worktree van het project inricht. | Niet opgeslagen. |

De laatste kolom noemt de commando's (of dezelfde wijziging in de desktop-app) die
de sleutel opslaan in [`.yerd.local.toml`](#local-overrides). Ze wijzigen
`.yerd.toml` zelf nooit.

Elke andere sleutel geeft een fout met de naam van die sleutel, dus een typfout
zoals `phpp` valt direct op in plaats van genegeerd te worden. Er is geen
sleutel voor een schemaversie.

### Serviceversies {#service-versions}

Een versie wordt **deel voor deel** vergeleken met de exacte gepubliceerde labels
(`8.4.9`, `17.10`):

| Waarde | Matcht | Matcht niet |
| --- | --- | --- |
| `"8.4"` | `8.4.0`, `8.4.9` | `8.40.1`, `8.3.2` |
| `"8"` | `8.0.2`, `8.4.9` | `9.0.0` |
| `"*"` | alles | |

Bij toepassen geldt per service:

- er is een passende versie geïnstalleerd: die wordt gestart als hij niet draait;
- er is niets geïnstalleerd: de nieuwste beschikbare versie die bij de waarde
  past, wordt geïnstalleerd en gestart;
- er zijn alleen niet-passende versies geïnstalleerd: een waarschuwing met het
  commando `yerd service change-version <engine> <version>`, en er verandert niets;
- de service is ingesteld op een versie die niet past: dezelfde waarschuwing, ook
  als er ook een passende versie op schijf staat (alleen de versie die draait telt);
- er is niets geïnstalleerd en er is geen passende beschikbare versie: het item mislukt.

Van MongoDB zijn alleen de actuele patches van elke releaselijn beschikbaar (zie
[MongoDB](../guide/services#mongodb)). Leg daarom een major of minor vast (`"8"`,
`"8.0"`), die uitkomt op de nieuwste passende versie, in plaats van een volledige
patch, die niet meer nieuw te installeren is zodra MongoDB de volgende uitbrengt.
Een passende versie die al geïnstalleerd is, voldoet nog steeds, want
geïnstalleerde versies worden vóór de feed gecontroleerd. Bij het installeren
van MongoDB komt de SSPL-licentiemelding in de uitvoer van het toepassen.

Ook ClickHouse biedt alleen de nieuwste patch aan van elke releaselijn die het vermeldt
(zie [ClickHouse](../guide/services#clickhouse-versions)), dus leg een releaselijn
vast, zoals `clickhouse = "26.8"`.

Elasticsearch biedt alleen de nieuwste gepubliceerde 9.x en 8.19.x aan (zie
[Elasticsearch](../guide/services#elasticsearch-versions)), dus leg een major of
de 8.19-lijn vast: `elasticsearch = "9"` of `elasticsearch = "8.19"`. Als je
Elasticsearch installeert, komt de licentiemelding voor de Elastic License 2.0 in
de uitvoer van het toepassen.

### Processen {#processes}

Elke `[[processes]]`-tabel is één [siteproces](../guide/site-processes), met
dezelfde velden als [`yerd processes add`](./cli/processes#add-and-edit):

| Sleutel | Type | Verplicht | Betekenis |
| --- | --- | --- | --- |
| `name` | string | ja | `[a-z0-9][a-z0-9_-]*`, maximaal 32 tekens, uniek in het bestand. |
| `command` | string | ja | De opdrachtregel, uitgevoerd via de loginshell van de gebruiker. |
| `cwd` | string | | Werkmap relatief aan de projectroot. Moet daarbinnen blijven. |
| `kind` | string | | `"daemon"` (standaard) of `"run"`. |
| `mode` | string | | `"on_request"` (standaard), `"always"` of `"manual"`. |
| `ready` | inline-tabel | | `{ tcp = 5173 }`, `{ file = "public/hot" }` of `{ delay = 5 }`. Zonder deze sleutel: draait nog na de globale alive-check. |
| `stop_signal` | string | | `"term"` (standaard), `"int"` of `"quit"`. |
| `stop_grace` | integer | | Seconden tussen het stopsignaal en een geforceerde kill. Zonder deze sleutel geldt de globale standaard. |

```toml
idle_timeout = 30

[[processes]]
name = "migrate"
command = "php artisan migrate --force"
kind = "run"

[[processes]]
name = "horizon"
command = "php artisan horizon"
stop_grace = 70
```

Elke andere sleutel in een procestabel geeft een fout.

**Bevestiging.** De processen in een projectbestand zijn commando's die draaien
op de machine van degene die het toepast, dus ze worden nooit stilletjes
geïmporteerd. `yerd init` toont elk proces volledig (naam, soort, modus, werkmap
en het hele commando) en vraagt eerst om bevestiging; de desktop-app toont
dezelfde lijst. Yerd slaat een digest op van het blok dat je hebt goedgekeurd,
dus bij een latere toepassing van dezelfde processen wordt niet opnieuw gevraagd,
en bij elke wijziging (een commando, een flag, de volgorde) wel. Weiger je, of
voer je `yerd init` uit zonder terminal, dan wordt de rest van het bestand
toegepast en worden de processen met een waarschuwing overgeslagen.

### Worktrees {#worktrees}

`[worktrees]` zegt wat een nieuwe git-worktree van het project krijgt naast zijn
eigen checkout. Yerd leest het alleen uit de `.yerd.toml` van de hoofdcheckout.

```toml
[worktrees]
include = ["auth.json", "storage/keys"]

[worktrees.env]
SESSION_DOMAIN = ".{{domain}}"
```

| Sleutel | Type | Validatie | Betekenis |
| --- | --- | --- | --- |
| `include` | array van strings | Paden relatief aan de hoofdmap van het project die erbinnen blijven, en niet `.git`, `vendor` of `node_modules`. | Bestanden en mappen die git negeert en die uit de hoofdcheckout worden gekopieerd. |
| `[worktrees.env]` | tabel, variabele = waarde | Een geldige variabelenaam, en een waarde van één regel zonder andere placeholders dan die hieronder. | Waarden die in de `.env` van de worktree worden geschreven. |

Waarden kunnen deze placeholders gebruiken, hier getoond voor de branch `feature/a` van `shop.test`:

| Placeholder | Wordt | Voorbeeld |
| --- | --- | --- |
| <code v-pre>{{domain}}</code> | Het domein van de worktree. | `feature-a.shop.test` |
| <code v-pre>{{scheme}}</code> | `http` of `https`. | `https` |
| <code v-pre>{{branch}}</code> | De branch zoals hij in het domein staat. | `feature-a` |
| <code v-pre>{{parent}}</code> | De naam van de hoofdsite. | `shop` |
| <code v-pre>{{site}}</code> | Het domein van de worktree met `_` tussen de delen, veilig in een databasenaam. | `feature_a_shop_test` |

Een `.yerd.toml` in een worktree geldt daar ook, behalve `name`, `domains` en
`processes`, die bij de hoofdsite horen.

### Extensies {#extensions}

Modulenamen worden hoofdletterongevoelig vergeleken, met spaties als `_` en
zonder een `zend_` aan het begin, dus `opcache` matcht `Zend OPcache` van PHP.
Een extensie geldt als beschikbaar als ze in de PHP-build van de site is
meegecompileerd, een voor die versie geregistreerde [eigen extensie](./cli/php)
is, `xdebug` is met Xdebug ingeschakeld voor die versie, of `pcov` is met de
meegeleverde pcov van Yerd aanwezig voor die versie. pcov is alleen voor de CLI:
het laadt via de commando's `phpcover` / `php<version>cover`, niet in `php` of
PHP-FPM, en het toepassen meldt dat. Extensies die op een andere manier worden
geladen (een `extension=`-regel die je zelf aan een `php.ini` hebt toegevoegd),
worden niet gedetecteerd, omdat de controle PHP zonder ini-bestanden draait.
Anders waarschuwt het toepassen met de oplossing:
`yerd xdebug on <version>` voor `xdebug`, of `yerd php ext add <version> <path-to.so>`.

## Lokale instellingen {#local-overrides}

`.yerd.local.toml`, in dezelfde map, bevat wat op deze machine afwijkt van
`.yerd.toml`. Yerd maakt het aan als je de site wijzigt terwijl het project al een
`.yerd.toml` heeft, en je kunt het met de hand bewerken. Houd het buiten
versiebeheer: voeg `.yerd.local.toml` toe aan je `.gitignore`.

Dit voorbeeld toont elke sleutel. Een echt bestand bevat alleen wat afwijkt, en
nooit zowel `php` als `removed.php`:

```toml
# Yerd local overrides for this machine. Add .yerd.local.toml to .gitignore; do not commit it.
# These win over .yerd.toml. Reference: https://yerd.app/reference/project-file#local-overrides

db_isolated = true

php = "8.3"
secure = false
node = "20"
domains = ["api.acme"]
idle_timeout = 60

[headers]
X-Debug = "1"

[proxy_rules]
"/app" = "http://127.0.0.1:4000"

[removed]
php = true
node = true
domains = ["admin.acme"]
idle_timeout = true
headers = ["X-Frame-Options"]
proxy_rules = ["/ws"]
```

Voor de waarden gelden dezelfde syntaxis en validatie als in `.yerd.toml`. Bij het
toepassen van het project worden de twee bestanden samengevoegd, met `.yerd.toml`
als uitgangspunt:

| Sleutel | Ingesteld in het lokale bestand | Alleen vermeld onder `[removed]` |
| --- | --- | --- |
| `php`, `node`, `idle_timeout` | De lokale waarde wordt gebruikt. | Genegeerd, dus toepassen laat de waarde van de site ongemoeid. |
| `secure` | De lokale waarde wordt gebruikt. | Kan niet worden verwijderd. |
| `domains` | Toegevoegd aan de gecommitte domeinen. | Weggelaten. |
| `db_isolated` | De checkout is een git-worktree met een eigen database. Yerd schrijft dit; stel het niet met de hand in. | Kan niet worden verwijderd. |
| `[headers]` | Toegevoegd, of vervangt de gecommitte header met die naam (hoofdletters maken niet uit). | Weggelaten. |
| `[proxy_rules]` | Toegevoegd, of vervangt de gecommitte regel voor die prefix. | Weggelaten. |

- Een onderdeel dat zowel is ingesteld als onder `[removed]` staat, telt als
  ingesteld.
- Een vermelding onder `[removed]` die met niets in `.yerd.toml` overeenkomt,
  heeft geen effect en blijft staan. Ze geldt dus nog steeds als het onderdeel
  terugkomt, bijvoorbeeld als je van branch wisselt.
- Een vermelding onder `[removed]` voorkomt dat toepassen het onderdeel toevoegt.
  Ze haalt het niet van een site af die het al heeft.

Elke andere sleutel is een fout die de sleutel noemt, zowel op het hoogste niveau
als onder `[removed]`. Dat geldt ook voor `name`, `extensions`, `services`,
`processes` en `worktrees`, die alleen `.yerd.toml` kan instellen. Het lokale
bestand kan dus geen [proces](#processes) toevoegen of wijzigen, en het heeft geen
invloed op de bevestiging.

Een `.yerd.local.toml` zonder `.yerd.toml` doet niets: `yerd init` behandelt de map
alsof er geen projectbestand is.

## Hoe Yerd de bestanden schrijft {#how-yerd-writes-the-files}

Yerd schrijft `.yerd.toml` alleen als je erom vraagt: als de wizard van `yerd init`
of een [import](../guide/importing-from-other-tools) het aanmaakt, en als je een
site exporteert met [`yerd init --export`](./cli/init#exporting-a-site) of vanuit de
desktop-app. Elke keer wordt het hele bestand op dezelfde manier opgebouwd:

- de headercommentaar van twee regels;
- `name`, `php`, `secure`, `node`, `domains`, `extensions`, `idle_timeout`, in
  die volgorde;
- daarna de tabellen `[headers]`, `[proxy_rules]`, `[services]` en `[worktrees]`, en als laatste
  de `[[processes]]`-tabellen, in hun opgegeven volgorde;
- arrays en tabelsleutels gesorteerd, en lege sleutels en tabellen weggelaten.

`.yerd.local.toml` wordt op dezelfde manier opgebouwd, met een eigen
commentaarkop en `[removed]` als laatste. Yerd schrijft het als een wijziging aan
een site de geparste inhoud verandert, en alleen als er een `.yerd.toml` is. Een
wijziging die alles terugzet naar de gecommitte waarden, laat van een bestaand
lokaal bestand alleen de commentaarkop over. Exporteren verwijdert het lokale
bestand zodra `.yerd.toml` is geschreven.

Je eigen commentaar en opmaak blijven in geen van beide bestanden behouden. De
bestanden worden atomair geschreven (een tijdelijk bestand in dezelfde map, daarna
een rename) met mode `0644`.

## Geweigerde bestanden {#refused-files}

Yerd leest of schrijft geen `.yerd.toml` of `.yerd.local.toml` die:

- een symlink is of iets anders dan een gewoon bestand;
- groter is dan 64 KiB;
- niet geparsed of gevalideerd kan worden.

`yerd init` en de desktop-app melden zo'n bestand als ongeldig, met de reden. Een
geweigerde `.yerd.local.toml` houdt zowel toepassen als exporteren tegen voordat er
iets verandert, en zolang een van beide bestanden wordt geweigerd, worden
wijzigingen aan de site niet in het lokale bestand opgeslagen.

## Zie ook {#see-also}

- [Gids over het projectbestand](../guide/project-file) - werkwijze, lokale wijzigingen en beperkingen.
- [`yerd init`](./cli/init) - het commando.
- [Configuratiebestand](./configuration) - de eigen `yerd.toml` van Yerd.
