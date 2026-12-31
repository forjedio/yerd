# Init {#init}

`yerd init` past de [`.yerd.toml`](../project-file) van de huidige map toe, of
maakt er een aan met een korte wizard en past die daarna toe. Met `--export`
schrijft het in plaats daarvan de huidige instellingen van de site naar dat bestand. De
[gids over het projectbestand](../../guide/project-file) beschrijft de werkwijze; deze pagina is
de commandoreferentie.

## Commando's {#commands}

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd init` | `./.yerd.toml` toepassen, of de wizard starten om het aan te maken als het er niet is. | `cd ~/code/shop && yerd init` |
| `yerd init --export` | De huidige instellingen van de site naar `./.yerd.toml` schrijven en `./.yerd.local.toml` verwijderen. | `yerd init --export` |

```sh
# A teammate's clone: the file is committed, so this just applies it
git clone git@github.com:acme/shop.git && cd shop
yerd init

# Run it again at any time; anything already in place is "unchanged"
yerd init

# In CI or a script: apply and get one JSON object back
yerd --json init

# Share this machine's settings: write them to .yerd.toml, then commit it
yerd init --export
```

## `yerd init` {#yerd-init}

Werkt altijd op de huidige map. De daemon leest,
schrijft en past het bestand toe, dus het resultaat is hetzelfde als bij toepassen
vanuit de desktop-app.

### Met een `.yerd.toml` {#with-a-yerd-toml}

Past het bestand toe met daarbovenop de
[lokale instellingen](../project-file#local-overrides) van deze machine uit
`.yerd.local.toml`; het lokale bestand gaat voor waar ze overlappen.

Toont `<path> toepassen` en daarna één regel per item terwijl de daemon het toepast:

| Prefix | Betekenis |
| --- | --- |
| `toegepast:` | Het item is aangepast zodat het overeenkomt met het bestand (inclusief `<name> gekoppeld`). |
| `geïnstalleerd:` | Een ontbrekende PHP-versie, Node-release of service-engine is geïnstalleerd. |
| `gestart:` | Een geïnstalleerde service is gestart. |
| `ongewijzigd:` | Het item kwam al overeen. |
| `warning:` | Het item is ongemoeid gelaten, bijvoorbeeld een domein dat een andere site serveert (`...; overgeslagen`), een service die in een andere versie is geïnstalleerd, of een ontbrekende extensie. Het commando slaagt toch. |
| `failed:` | Het item kon niet worden toegepast, bijvoorbeeld door een mislukte download. De andere items lopen gewoon door. |

De laatste regel is een samenvatting zoals
`klaar: 3 toegepast, 5 ongewijzigd, 1 waarschuwing(en), 0 mislukt`. Elk
`failed:`-item beëindigt de run met `yerd: N items konden niet worden toegepast`
en exitcode `1`. Veel regels bevatten het commando dat het probleem oplost, zoals
`yerd install php 8.1 --legacy`, `yerd service change-version mysql <version>`,
`yerd xdebug on 8.4` of `yerd php ext add 8.4 <path-to.so>`.

Een `.yerd.toml` of `.yerd.local.toml` die ongeldig is, een symlink is of groter is
dan 64 KiB, wordt geweigerd voordat er iets wordt toegepast, met de reden erbij
(exitcode `1`).

### Zonder `.yerd.toml` {#without-a-yerd-toml}

Start een wizard in de terminal. Elke vraag toont de standaardwaarde tussen
haken; druk op Enter om die te houden. De standaardwaarden komen van de site die
de map al serveert, of voor een nieuwe site van de mapnaam en je standaard-PHP-versie.

| Vraag | Accepteert |
| --- | --- |
| `Sitenaam` | Een sitenaam; die wordt genormaliseerd zoals de naam van een geparkeerde map. |
| `PHP-versie` | `major.minor`, zoals `8.4`. |
| `Via HTTPS serveren?` | `j` of `n`. |
| ``Node-versie (leeg = niet beheerd, `none` wist)`` | Een Node-selector zoals `22` of `lts/*`. Leeg houdt de standaard; `none` laat Node onbeheerd. |
| `Services (kommalijst van engine[@versie], bijv. mysql@8.4, redis)` | Engines met een optionele versie; zonder versie betekent elke versie (`*`). |
| `Extra domeinen zonder de TLD (kommalijst, bijv. admin.acme, *.acme)` | Domeinen, subdomeinen en wildcards zonder `.test`; een antwoord dat op je TLD eindigt, wordt opnieuw gevraagd. |
| `Vereiste PHP-extensies (kommalijst, bijv. redis, imagick)` | Modulenamen. |

Bij elke lijst wist `none` de vooraf ingevulde waarde. Bij een ongeldig antwoord
wordt de reden getoond en de vraag opnieuw gesteld. Als de map een `.nvmrc` of
`.node-version` heeft, meldt een notitie vóór de Node-vraag dat die voorgaat op
een versie die je hier instelt. De bestaande response-headers, padproxyregels
en inactiviteitstimeout van de site worden zonder vraag meegenomen.

De wizard toont daarna het bestand en vraagt `.yerd.toml schrijven en toepassen? [J/n]`.
Antwoord je ja, dan wordt het bestand geschreven en toegepast zoals hierboven.
Antwoord je nee, dan verschijnt `Niets geschreven.` en stopt het commando met `1`.

Een `.yerd.local.toml` die al in de map staat, blijft behouden, en de instellingen
daaruit gaan na de wizard of een import nog steeds voor op het nieuwe bestand.

### Instellingen van een andere tool importeren {#importing-another-tool-s-settings}

Heeft de map geen `.yerd.toml`, maar wel instellingen van Herd, Valet, Lerd, Flock of EnvKit, dan biedt
`yerd init` aan om die vóór de wizard te importeren. Passen er meerdere tools, dan vraagt het eerst
welke. Daarna toont het de `.yerd.toml` waarin de instellingen worden vertaald en de instellingen
die niet worden geïmporteerd, en vraagt `Deze instellingen importeren? (nee start de wizard)`. Bij
ja wordt het bestand geschreven en toegepast zoals hierboven, nadat eerst is gevraagd naar de
processen die het declareert; bij nee start de wizard. Zie
[Importeren uit andere tools](../../guide/importing-from-other-tools).

Zonder terminal, of met `--json`, toont het
``yerd: geen .yerd.toml hier, maar deze map heeft instellingen van <tools> - voer `yerd init` uit in een terminal om ze te importeren, of `yerd migrate <tool>` om elke site te importeren die een tool kent``
en stopt het met `2`.

### Zonder terminal {#without-a-terminal}

De wizard heeft een interactieve terminal nodig. Is stdin geen terminal, of
gebruik je `--json`, dan toont `yerd init` in een map zonder `.yerd.toml`
``yerd: geen .yerd.toml hier - voer `yerd init` uit in een terminal om er een te maken``
op stderr en stopt met `2` (met `--json` wordt het foutobject hieronder ook op
stdout getoond). Als je de invoer vroegtijdig beëindigt (Ctrl-D), wordt er
afgebroken zonder iets te schrijven.

### Een site exporteren {#exporting-a-site}

`yerd init --export` schrijft de huidige instellingen van de site die de huidige map
serveert naar `.yerd.toml`: de PHP-versie, HTTPS, domeinen, headers, padregels,
Node-voorkeur en inactiviteitstimeout, die wordt weggelaten als de site er zelf
geen heeft. Het maakt het bestand aan als het er niet is, en behoudt `name`,
`services`, `extensions` en `[[processes]]` van een bestaand bestand. Daarna
verwijdert het `.yerd.local.toml`, stelt het geen vragen en toont het één regel:

```text
$ yerd init --export
Exported the settings of shop to /Users/me/Code/shop/.yerd.toml
```

Het eindigt met `1` als geen enkele site de map serveert, of als een van beide
bestanden wordt geweigerd; in beide gevallen verandert er niets. Als `.yerd.toml` is
geschreven maar `.yerd.local.toml` niet kan worden verwijderd, eindigt het ook met
`1` en noemt het het lokale bestand. Je kunt het veilig opnieuw uitvoeren.

### JSON-uitvoer {#json-output}

`yerd --json init` (alleen met een bestaand bestand) toont niets tijdens het
uitvoeren, en daarna één object als de job klaar is:

```json
{
  "state": "succeeded",
  "log": [
    "unchanged: site shop",
    "unchanged: PHP 8.4",
    "done: 0 applied, 2 unchanged, 0 warning(s), 0 failed"
  ],
  "error": null
}
```

`state` is `succeeded`, `failed` of `cancelled`; `error` is de foutmelding van
de job of `null`. Elke andere fout toont ook precies één object, met `state`
`failed`, de reden in `error` en in `log` alle regels die vóór de fout zijn
ontvangen (leeg als het toepassen nooit is begonnen), en stopt daarna met de
code hieronder. Dat geldt voor het lezen van het bestand (een ongeldige
`.yerd.toml` of een map die niet bestaat), een daemon die niet draait of een
verbroken verbinding, geen `.yerd.toml` in de map, en een daemon die weigert het
toepassen te starten of te volgen. Dezelfde reden verschijnt ook op stderr als
`yerd: <reason>`.

```json
{ "state": "failed", "log": [], "error": "<reason>" }
```

`yerd --json init --export` toont hetzelfde object, met de ene succesregel in `log`:

```json
{
  "state": "succeeded",
  "log": ["Exported the settings of shop to /Users/me/Code/shop/.yerd.toml"],
  "error": null
}
```

### Exitcodes {#exit-codes}

| Code | Betekenis |
| --- | --- |
| `0` | Het bestand is toegepast (waarschuwingen meegerekend) of geëxporteerd. |
| `1` | Een item is mislukt, de job is geannuleerd, de daemon heeft een bestand geweigerd (ook bij een ongeldige `.yerd.toml` of `.yerd.local.toml`), de wizard is afgewezen of afgebroken, of een export is mislukt of vond geen site voor de map. |
| `2` | Geen `.yerd.toml` en geen terminal om de wizard of de import te draaien (of `--json`). |
| `69` | De daemon draait niet. |
| `74` | Een andere transport- of I/O-fout. |

## Zie ook {#see-also}

- [Gids over het projectbestand](../../guide/project-file) - werkwijze, lokale wijzigingen en beperkingen.
- [Referentie voor `.yerd.toml`](../project-file) - elke sleutel en regel.
- [Sites](./sites) - `yerd link` en verwante commando's.
