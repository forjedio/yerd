# Upgradegids {#upgrade-guide}

Kom je van de oorspronkelijke, in Go geschreven Yerd (`LumoSolutions/yerd`, "v1")? Deze pagina behandelt wat er is veranderd en hoe je je lokale sites naar v2 verhuist.

::: warning Dit is een vervanging, geen upgrade ter plekke.
Yerd v2 (`forjedio/yerd`) is een volledige herschrijving in Rust. Andere binaries, een andere indeling op schijf, een incompatibel configuratieformaat en een opnieuw ontworpen set opdrachten. Er is geen automatische migratie. Je verwijdert v1 en zet v2 vers op.
:::

## Wat er is veranderd {#what-changed}

| Onderdeel | v1 (Go) | v2 (Rust) |
|---|---|---|
| Rechten | leunde voor de meeste bewerkingen op `sudo` | zonder root; krijgt één keer verhoogde rechten en draait daarna als jouw gebruiker |
| PHP | gebouwd vanaf de broncode | vooraf gebouwde, ondertekende statische builds die op aanvraag worden gedownload |
| Platforms | - | nu macOS + Linux (Windows staat op de [roadmap](./services)) |
| Configuratie en indeling | het formaat van v1 | nieuwe, incompatibele TOML-configuratie en indeling |
| Opdrachten | de namen van v1 | opnieuw ontworpen; ga er niet van uit dat namen hetzelfde blijven |

v2 installeert dus klein en snel (geen compiler nodig voor PHP), vraagt niet elke keer om je wachtwoord als je een site aanraakt en gedraagt zich op elk besturingssysteem hetzelfde.

::: info Bewust zonder root
`sudo` komt maar op twee plekken voor: bij het installeren van het systeempakket (normaal voor elke `.deb`/`.pkg.tar.zst`) en bij de eenmalige `sudo yerd elevate`. Daarna komt dagelijks gebruik nooit meer aan root. Zie [Verhoging en rechten](./elevation).
:::

## Wat niet meegaat {#what-does-not-carry-over}

- **De v1-configuratie wordt niet gelezen.** v2 gebruikt een eigen TOML-configuratie; zie de [configuratiereferentie](../reference/configuration).
- **PHP-versies worden niet hergebruikt.** Installeer de versies die je nodig hebt opnieuw (snel, zonder compileren).
- **Sites worden niet gemigreerd.** Parkeer en koppel ze opnieuw met de v2-opdrachten hieronder.
- **Opdrachtnamen kunnen verschillen.** Gebruik de [CLI-referentie](../reference/cli/) of `yerd --help`.
- **De lokale CA wordt opnieuw gegenereerd.** Je vertrouwt de nieuwe CA één keer tijdens de setup.

## Migratie, stap voor stap {#migration-step-by-step}

### 1. De v1-installatie stoppen en verwijderen {#_1-stop-and-remove-the-v1-install}

Sluit alles af wat v1 draait, zodat het niet met v2 kan vechten om de poorten 80/443, de DNS-resolver of je `.test`-domeinen. Stop de daemon/service en verwijder daarna de Go-binary en zijn bestanden.

Heeft v1 je DNS-resolver van het systeem aangepast of een CA in je trust store geïnstalleerd, maak dat dan ook ongedaan (de eigen uninstall van v1 is daar het juiste gereedschap voor). Een achtergebleven resolver of vertrouwde CA is de meest voorkomende oorzaak van "het werkt half"-symptomen na de overstap.

::: tip Tip
Herstart na het verwijderen van v1 of leeg de DNS-cache, zodat het besturingssysteem de resolver van v1 vergeet voordat v2 zijn eigen resolver installeert.
:::

### 2. Yerd v2 installeren {#_2-install-yerd-v2}

Volg **[Aan de slag](./getting-started)** om de app te installeren en de onboarding bij de eerste start te doorlopen - die installeert en start de daemon voor je. Je kunt daar ook een PHP-versie installeren en een projectenmap parkeren, of daarmee wachten en het expliciet doen in de migratiestappen hieronder.

### 3. De eenmalige setup met verhoogde rechten draaien {#_3-run-the-one-time-privileged-setup}

De enige opdracht die bij normaal gebruik root gebruikt. Hij vertrouwt de lokale CA, stuurt `*.test` naar de DNS-responder van Yerd en laat de daemon de poorten 80/443 binden:

```sh
sudo yerd elevate
```

Je kunt de onderdelen ook los toekennen:

```sh
sudo yerd elevate trust       # trust the local CA in the system store
sudo yerd elevate resolver    # route *.test queries to Yerd's DNS responder
sudo yerd elevate ports       # allow the daemon to bind ports 80/443
```

Draai elk ervan terug met `sudo yerd unelevate` (optioneel met `trust`, `resolver` of `ports`). Zie [Verhoging en rechten](./elevation).

::: tip Poorten zonder verhoging
Sla je `sudo yerd elevate ports` over, dan valt de daemon terug op `8080`/`8443`. `yerd doctor` meldt wat er van kracht is.
:::

### 4. De PHP-versies die je nodig hebt opnieuw installeren {#_4-reinstall-the-php-versions-you-need}

Deze downloaden vooraf gebouwde statische builds, dus het gaat snel:

```sh
yerd install php 8.5
yerd install php 8.3
```

Stel een globale standaard in (die stuurt de `php`-shim in de terminal en de terugval per site aan):

```sh
yerd use 8.5
```

Bekijk wat er geïnstalleerd is en welke updates er beschikbaar zijn:

```sh
yerd list php                 # installed versions + the global default
yerd list php --available     # versions installable from the distribution
yerd list php --check         # refresh "update available" status (polls now)
```

Zie [PHP-versies](./php-versions) voor installeren, bijwerken en PHP-versies per site vastzetten.

### 5. Je sites opnieuw parkeren en koppelen {#_5-re-park-and-re-link-your-sites}

Wil je van een map waarvan elke submap een `.test`-site moet worden gebruikmaken, **parkeer** hem dan:

```sh
yerd park ~/Sites
#   ~/Sites/blog  ->  http://blog.test
```

Voor één project dat onder een zelfgekozen naam wordt geserveerd, **koppel** je het:

```sh
yerd link my-app ~/code/my-app
#   ->  http://my-app.test
```

Controleren:

```sh
yerd sites                    # every parked or linked site
yerd list parked              # the registered parked directory roots
```

Later verwijdert `yerd unlink <name>` een gekoppelde site en haalt `yerd unpark <path>` een map uit de parkering. Zie [Sites](./sites).

### 6. HTTPS per site weer aanzetten {#_6-turn-https-back-on-per-site}

HTTPS staat niet standaard aan. Zet het aan voor de sites die het nodig hebben:

```sh
yerd secure my-app
#   ->  https://my-app.test  (trusted, via the local CA)
```

Gebruik `yerd unsecure <name>` om het uit te zetten. Omdat de CA in stap 3 is vertrouwd, krijgen beveiligde sites een groen slotje zonder browserwaarschuwingen. Zie [HTTPS en certificaten](./https).

### 7. PHP-versies per site vastzetten (optioneel) {#_7-pin-per-site-php-versions-optional}

De vorm van `yerd use` met twee argumenten is gericht op één site:

```sh
yerd use my-app 8.3
```

### 8. Controleren of alles gezond is {#_8-confirm-everything-is-healthy}

```sh
yerd status                   # daemon, proxy, DNS, ports, CA, PHP health
yerd doctor                   # diagnose common problems
yerd doctor fix               # attempt safe, unprivileged repairs
```

`yerd doctor` is het nuttigst direct na het migreren: hij signaleert een achtergebleven v1-resolver, een poortconflict of een niet-vertrouwde CA en vertelt je wat je moet doen. Voeg `--json` toe voor machineleesbare uitvoer. Zie [Diagnose](./diagnostics).

## Overzicht van opdrachten {#command-map}

De opdrachten die je tijdens het migreren het meest gebruikt. Voor de rest, zie `yerd --help` en de [CLI-referentie](../reference/cli/).

| Taak | v2-opdracht |
|---|---|
| Een map met projecten parkeren | `yerd park <dir>` |
| Eén project koppelen als site met een naam | `yerd link <name> <dir>` |
| Een gekoppelde site verwijderen | `yerd unlink <name>` |
| Een map uit de parkering halen | `yerd unpark <dir>` |
| Sites weergeven | `yerd sites` |
| Geparkeerde mappen weergeven | `yerd list parked` |
| Een PHP-versie installeren | `yerd install php <version>` |
| De globale PHP-standaard instellen | `yerd use <version>` |
| De PHP-versie van een site vastzetten | `yerd use <site> <version>` |
| PHP weergeven / bijwerken | `yerd list php` · `yerd update php [<version>]` |
| HTTPS aan / uit | `yerd secure <site>` · `yerd unsecure <site>` |
| De domeinen van een site beheren | `yerd domain list\|add\|remove\|primary\|reset <site>` |
| Eenmalige setup met verhoogde rechten | `sudo yerd elevate [trust\|resolver\|ports]` |
| Setup terugdraaien | `sudo yerd unelevate [...]` |
| Gezondheid en reparatie | `yerd status` · `yerd doctor` · `yerd doctor fix` |

Met v2 kan een site antwoorden op meerdere domeinen, subdomeinen en wildcards via `yerd domain` (zie de [referentie voor domeinen](../reference/cli/domains)). Anders dan bij sommige setups zijn subdomeinen expliciet: een site antwoordt alleen op exact de apex tot je er meer toevoegt.

::: details Afkomst
Yerd v2 is een volledige herschrijving van ons eigen v1-pakket ([`LumoSolutions/yerd`](https://github.com/LumoSolutions/yerd)). v1 dient alleen als referentie: er is geen compatibiliteit in opdrachten of configuratieformaat. Het volledige project staat op [github.com/forjedio/yerd](https://github.com/forjedio/yerd).
:::

## Hoe nu verder {#where-to-go-next}

- Nieuw met de concepten? Zie de [Introductie](./introduction) en [Functies](./desktop-app).
- Van nul af aan opzetten: [Aan de slag](./getting-started).
- De volledige lijst met opdrachten: [CLI-referentie](../reference/cli/).
- Het nieuwe configuratieformaat en de indeling: [configuratiereferentie](../reference/configuration).
