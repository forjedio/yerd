---
description: Importeer instellingen per site uit Laravel Herd, Laravel Valet, Lerd, Flock en EnvKit in een .yerd.toml, één project tegelijk of alle sites in één keer, zonder de andere tool te wijzigen.
---

# Importeren uit andere tools {#importing-from-other-tools}

Stap je over van [Laravel Herd](https://herd.laravel.com), [Laravel Valet](https://laravel.com/docs/valet),
[Lerd](https://github.com/lerd-env/lerd), Flock of EnvKit?
Yerd leest de instellingen die deze tools per project bijhouden (de PHP-versie,
HTTPS, extra domeinen, services en, waar ze netjes te vertalen zijn, de processen), schrijft ze naar
de [`.yerd.toml`](./project-file) van het project en past dat bestand daarna toe. De bestanden van
de andere tool worden alleen gelezen: Yerd wijzigt, stopt of verwijdert die tool nooit. Je kunt hem
dus geïnstalleerd laten terwijl je Yerd uitprobeert, en op elk moment terugschakelen.

Er zijn twee manieren:

- **Eén project tegelijk**, via het koppelvenster, het ···-menu van een site of `yerd init`.
- **Alles wat een tool kent**, met de knop **Importeren uit…** op de pagina **Sites** of
  `yerd migrate <herd|valet|lerd|flock>`. Dit parkeert de geparkeerde mappen van de tool, koppelt de
  sites, schrijft de instellingen van elk project en maakt de proxy's opnieuw aan.

In beide gevallen zie je eerst een voorbeeld, en er wordt niets geschreven tot je het accepteert.

::: tip Importeer voordat je verwijdert
Voer de import uit zolang de bestanden van de andere tool nog op schijf staan. De tool stoppen (zie
[Overstappen naar Yerd](./switching-to-yerd)) is prima; de map met instellingen verwijderen niet.
:::

## Wat de import per tool leest {#what-each-tool-s-import-reads}

| Tool | Per project | Machinebreed (bulkimport) |
| --- | --- | --- |
| Laravel Herd (macOS) | `herd.yml`, `.valetrc`, `.valetphprc` | De Valet-map van Herd: `config.json` (TLD en geparkeerde mappen), de koppelingen in `Sites`, `Certificates`, en de markeringen voor geïsoleerde PHP en proxy's in `Nginx` |
| Laravel Valet (macOS) | `.valetrc`, `.valetphprc` | `~/.config/valet`: `config.json` (TLD en geparkeerde mappen), de koppelingen in `Sites`, `Certificates`, en de markeringen voor geïsoleerde PHP en proxy's in `Nginx` |
| Lerd | `.lerd.yaml` met `.lerd.local.yaml` daaroverheen, `.php-version` | `config.yaml` (TLD en geparkeerde mappen) en `sites.yaml` (gekoppelde sites) |
| Flock | `.flockrc` in de map en de bovenliggende mappen | `config.json` (TLD, geparkeerde mappen, sites en proxy's) |
| EnvKit | `envkit.json` met `envkit.local.json` daaroverheen | Niet gelezen: EnvKit importeer je één project tegelijk |

Yerd vindt deze bestanden op de plek waar elke tool ze standaard bewaart. Die van Lerd volgen
`XDG_CONFIG_HOME` en `XDG_DATA_HOME`, en die van Flock volgen `FLOCK_HOME`, zoals de Yerd-daemon
die ziet.

`.valetrc` en `.valetphprc` tellen alleen voor Herd als Herd de map kent (een koppeling, een
geparkeerde map of een `herd.yml`); anders tellen ze voor Valet. De machineregisters van Herd en
Valet, en dus hun bulkimport (**Importeren uit…** en `yerd migrate`), worden alleen op macOS
gelezen. Eén project vinden aan de hand van `herd.yml`, `.valetrc` of `.valetphprc` werkt op elk
besturingssysteem.

### Wat wordt overgenomen en wat niet {#what-maps-and-what-doesn-t}

De eigen voorrangsregels van elke tool blijven behouden. Bij Herd gaat een geïsoleerde PHP-versie
voor op `herd.yml`, dat weer voorgaat op `.valetphprc` en `.valetrc`. Bij Valet gaat een geïsoleerde
PHP-versie voor op `.valetphprc`, dat weer voorgaat op `.valetrc`. Bij Lerd gaat `.lerd.yaml`
voor op `.php-version`, dat weer voorgaat op `sites.yaml`. Domeinen verliezen de TLD van de andere
tool en worden [extra domeinen](./sites) in Yerd, dus `admin.shop.test` wordt `admin.shop`.

| Tool | Geïmporteerd | Vermeld als niet geïmporteerd |
| --- | --- | --- |
| Herd | Sitenaam, PHP, HTTPS, aliassen en extra koppelingen, services uit `herd.yml` | `integrations`, `workspaces`, `app_server` en andere `herd.yml`-sleutels waar Yerd geen tegenhanger voor heeft |
| Valet | Sitenaam, PHP, HTTPS, extra koppelingen | Een eigen `LocalValetDriver.php` |
| Lerd | PHP, Node, HTTPS, domeinen, services, Laravel-workers `queue`, `schedule` en `horizon`, eigen workers | Eigen servicedefinities, de workers `reverb` en `stripe`, `public_dir`, FrankenPHP- en containerinstellingen, `db` (databases worden niet aangemaakt) |
| Flock | PHP, Node, HTTPS, aliassen en subdomeinen | Sitetypes die geen PHP zijn, `server`, `worker`, `reverb`, `root` |
| EnvKit | PHP, extensies, domein en aliassen, database-engines als services, processen, de scheduler, queue-workers | Waarden uit `php.ini`, `tasks`, `hooks`, `web_server`, de databases zelf, onveilige queue-argumenten |

Elke instelling die niet wordt geïmporteerd, staat er met de reden bij, zodat er niets stilletjes
verdwijnt. Een `.nvmrc` of `.node-version` in het project gaat altijd voor op een Node-versie uit
een andere tool, omdat Yerd die bestanden zelf leest.

::: info Een bestaande `.yerd.toml` gaat altijd voor
Een map die al een `.yerd.toml` heeft, krijgt nooit een import aangeboden. Pas het bestand eerst aan
of verwijder het als je het wilt vervangen. Een bulkimport past in plaats daarvan het bestaande
bestand toe zoals het is.
:::

## Eén project tegelijk {#one-project-at-a-time}

### In de desktop-app {#in-the-desktop-app}

Open **Nieuwe site** → **Bestaande map** (of **Site koppelen** in het opdrachtpalet) en kies het
project. Heeft een andere tool er instellingen voor, dan meldt een banner dat, met een schakelaar
**Importeren** die standaard aan staat. **Bekijk wat er wordt geïmporteerd** opent het voorbeeld: de
`.yerd.toml` die Yerd gaat schrijven en de instellingen die het weglaat. Kennen meerdere tools de
map, kies er dan eerst één. Zet je de schakelaar uit, dan wordt de map op de gewone manier
gekoppeld.

<ThemedImage light="/images/site-link-import-light.webp" dark="/images/site-link-import-dark.webp" alt="Het koppelvenster met een banner die meldt dat de map instellingen van Herd heeft, de schakelaar Importeren aan en het voorbeeld van de .yerd.toml die wordt geschreven" />

Een site die Yerd al serveert (bijvoorbeeld uit een geparkeerde map) krijgt in de lijst een klein
label **Importeren** als een andere tool er instellingen voor heeft. Het ···-menu bevat dan
**Instellingen uit {tool} importeren…**, dat hetzelfde voorbeeld opent en het bestand schrijft en
toepast als je accepteert.

<ThemedImage light="/images/site-import-settings-light.webp" dark="/images/site-import-settings-dark.webp" alt="Het venster Instellingen importeren voor een site, met de .yerd.toml die uit Lerd is vertaald en de instellingen die niet worden geïmporteerd" />

Nadat je een map hebt geparkeerd, meldt een bericht hoeveel van de projecten erin bij andere tools
bekend zijn, en biedt het de bulkimport aan als de installatie van die tool op deze machine is
gevonden.

### Vanuit de terminal {#from-the-terminal}

In een map zonder `.yerd.toml` biedt [`yerd init`](../reference/cli/init) de import aan vóór de
wizard:

```sh
cd ~/code/shop
yerd init
```

Het toont het bestand dat het zou schrijven en de instellingen die het weglaat, en vraagt het
daarna. Antwoord je nee, dan start in plaats daarvan de gewone wizard. `yerd link` en `yerd park`
tonen een hint van één regel als de map instellingen van een andere tool heeft.

## Alle sites in één keer {#every-site-at-once}

**Importeren uit…** op de pagina **Sites**, of `yerd migrate`, importeert elke site die de tool op
deze machine kent. Herd en Valet worden alleen op macOS aangeboden.

```sh
yerd migrate lerd
```

Je ziet eerst het plan:

- **Geparkeerde mappen** die Yerd gaat parkeren (of al parkeert).
- **Sites**, elk met wat ermee gebeurt: gekoppeld, al een site, of geserveerd vanuit de geparkeerde
  map, en of er een `.yerd.toml` wordt geschreven of de `.yerd.toml` die al in de map staat wordt
  toegepast.
- **Proxy's**, opnieuw aangemaakt als [reverse proxy's](./proxies) in Yerd, met HTTPS als de tool
  dat had.
- **Conflicten**, zoals een naam die een andere Yerd-site al gebruikt. Die sites worden met een
  waarschuwing overgeslagen; al het andere gaat gewoon door.

<ThemedImage light="/images/sites-bulk-import-light.webp" dark="/images/sites-bulk-import-dark.webp" alt="Het venster Importeren uit een andere tool met de geparkeerde map van Lerd, de sites met wat er met elk gebeurt, een proxy en de schakelaar voor processen" />

Er verandert niets tot je bevestigt. Zonder terminal toont `yerd migrate` alleen het plan; voeg
`--yes` toe om zonder vragen te importeren. `--json` toont het plan, of met `--yes` het resultaat
van de job. Zie de [commandoreferentie](../reference/cli/sites#yerd-migrate).

## Processen hebben je toestemming nodig {#processes-need-your-permission}

Sommige instellingen worden [siteprocessen](./site-processes), zoals de queue-worker van Lerd of de
scheduler van EnvKit. Yerd voert die opdrachten uit als jou, dus ze worden alleen geïmporteerd als je
ze toestaat, net als bij een gecommitte `.yerd.toml`:

- Bij één project toont het goedkeuringsvenster voor processen elke opdracht voordat er iets wordt
  geschreven.
- Bij een bulkimport geldt één schakelaar **Deze processen toestaan** (standaard uit) voor alle
  sites die ze declareren. De CLI vraagt het één keer, met nee als standaard.
- `yerd migrate --yes` staat nooit processen toe; de rest van elke site wordt wel geïmporteerd.

Opdrachten zoals de `custom_workers` van Lerd en de `processes` van EnvKit worden letterlijk
overgenomen. Geen ervan draait voordat je hem goedkeurt via de vertrouwensvraag voor processen.

## Zie ook {#see-also}

- [Overstappen naar Yerd](./switching-to-yerd) - stop de andere tool en geef Yerd de poorten
- [Projectbestand](./project-file) - wat `.yerd.toml` bevat en waar je lokale wijzigingen terechtkomen
- [Sites](./sites) - geparkeerde en gekoppelde sites
- [`yerd init`](../reference/cli/init) en [`yerd migrate`](../reference/cli/sites#yerd-migrate)
