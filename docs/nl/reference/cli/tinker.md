# Tinker

`yerd tinker` voert PHP-code één keer uit in de applicatiecontext van een
Laravel-site, dezelfde context die `php artisan tinker` je geeft, en toont het
resultaat. De desktopapp heeft dezelfde runner: open het `···`-menu van een
Laravel-site en kies **Tinker**.

<ThemedImage light="/images/site-tinker-light.webp" dark="/images/site-tinker-dark.webp" alt="Het Tinker-dialoogvenster voor acme-shop: een Order-query gegroepeerd op status in de editor, met daaronder het resultaat, een collectie met paid 18, pending 4 en refunded 1" />

```sh
yerd tinker [SITE] -e <CODE>
```

| Argument / optie | Beschrijving |
| --- | --- |
| `SITE` | Sitenaam. Standaard de site waarvan het project de huidige map bevat. |
| `-e`, `--execute <CODE>` | De uit te voeren code, zonder `<?php`. Geef `-` op om hem van stdin te lezen. |

```sh
cd ~/Sites/my-app
yerd tinker -e 'User::count()'
# 42

yerd tinker my-app -e 'config("app.env")'
# "local"

yerd tinker -e - < scripts/backfill.php
```

## Wat er wordt getoond {#what-gets-printed}

- Alles wat de code zelf afdrukt (`echo`, `dump()`, `print_r`).
- De waarde van de **laatste expressie**, zoals de Tinker-REPL die toont, in het
  `dump()`-formaat van Laravel. `User::count()` toont `42` zonder `dump()`. Is
  de laatste opdracht geen expressie, zoals een `foreach`, dan wordt er geen
  waarde getoond.

Een exception, een parse-fout, een PHP-fout of een `exit(n)` met een `n` anders
dan nul beëindigt de uitvoering met exitcode 1, en een eventuele melding wordt
getoond. Ctrl-C annuleert de uitvoering; druk nogmaals om niet langer te
wachten.

Met [`--json`](./#json-output) wordt er niets gestreamd: `yerd` wacht tot de
uitvoering klaar is en toont het laatste `job_progress`-antwoord, met de
verzamelde uitvoer in `log`. De daemon bewaart de laatste 5.000 regels van een
uitvoering; komt er tussen twee peilingen meer uit, dan gaan de eerste regels
verloren. De exitcode is dezelfde als zonder `--json`.

## Hoe het wordt uitgevoerd {#how-it-runs}

De daemon draait `php artisan tinker` in de projectmap van de site, met de
**PHP-versie van de site** en de CLI-instellingen daarvan. De code gaat via
stdin naar PHP, dus het PHP-proces heeft hem nooit in zijn argumenten. Met
`-e '<code>'` staat hij tijdens de uitvoering wel in de argumenten van het
`yerd`-proces zelf; gebruik `-e -` en geef de code via een pipe door als hij
niet in de proceslijst mag verschijnen. Een uitvoering wordt na 5 minuten
gestopt, en code is beperkt tot 256 KB.

Het project heeft `laravel/tinker` nodig, dat nieuwe Laravel-apps al bevatten.
Ontbreekt het, dan wordt de uitvoering geweigerd met de hint
`composer require laravel/tinker`.

::: info Niet beschikbaar voor AI-agents
Tinker wordt niet via [MCP](./mcp) aangeboden: agents hebben al een shell, en
code uitvoeren via Yerd zou een nieuwe ingang zijn. De uitvoer kan ook
configuratiewaarden of gebruikersgegevens bevatten, daarom verbergt de daemon
Tinker-runs ook voor de `job_status`-tool van agents.
:::

De desktopapp bewaart per site de laatste 20 snippets in zijn eigen opslag,
zodat je er een opnieuw kunt uitvoeren via **Geschiedenis**. Snippets worden
als platte tekst opgeslagen, plak er dus geen geheimen in die je niet bewaard
wilt hebben. De CLI houdt geen
geschiedenis bij; je shell heeft die al.

<ThemedImage light="/images/site-tinker-history-light.webp" dark="/images/site-tinker-history-dark.webp" alt="Het geopende Geschiedenis-menu van het Tinker-dialoogvenster, met de zes meest recente snippets voor acme-shop, de nieuwste bovenaan" />
