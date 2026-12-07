# Status en diagnose {#status-diagnostics}

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd ping` | Controleren of de daemon leeft (print `pong`). | `yerd ping` |
| `yerd status` | Een momentopname tonen van de gezondheid van daemon, proxy, DNS, poorten, CA en PHP. | `yerd status` |
| `yerd doctor` | Veelvoorkomende problemen diagnosticeren en de bevindingen melden. | `yerd doctor` |
| `yerd doctor fix` | Veilige reparaties zonder verhoogde rechten proberen (bijv. een gecrashte FPM-pool herstarten). | `yerd doctor fix` |

```sh
yerd ping            # pong, if the daemon is up
yerd status          # one-screen health snapshot
yerd doctor          # report problems and remedies
yerd doctor fix      # apply safe automatic fixes, then list what still needs you
```

`yerd status` meldt de PID, uptime en RSS van de daemon, de versie, de TLD, de gebonden HTTP-/HTTPS-poorten (met een melding bij een rootless terugval of een actieve poortforwarder op macOS), het adres van de DNS-responder, de vertrouwensstatus en het pad van de CA, de installatiestatus van de resolver, de load average, het aantal sites en een overzicht van de PHP-pools per versie (status, PID, listen-socket, RSS, beschikbare update).

`yerd doctor` print elke bevinding met een ernstteken (`✓` ok, `⚠` waarschuwing, `✗` fout), een regel met details en een `→`-oplossing als die er is. `yerd doctor fix` toont eerst wat het heeft toegepast en daarna wat nog handmatige aandacht nodig heeft.

Een van die bevindingen is `DomainShadowed` (een `Warn`): twee sites claimen hetzelfde domein, waardoor het hoofddomein van de ene site door de andere wordt overschaduwd. De oplossing is het duplicaat te verwijderen met `yerd domain remove`, of de overschaduwde site met `yerd domain primary` op een vrij domein te zetten.

::: info Exitcodes van de diagnose
`yerd doctor` (en `yerd doctor fix`) sluit af met `1` als een bevinding de ernst `Fail` heeft, anders met `0`. Een `Warn` alleen laat de exitcode **niet** falen. Dat geldt zowel in de leesbare modus als met `--json`, dus doctor is veilig te gebruiken als CI-gate.

Is de daemon onbereikbaar, dan krijgt `yerd doctor` een speciale behandeling: in plaats van de algemene fout "daemon draait niet" toont het een synthetische **Fail**-bevinding `Daemon draait niet` en sluit het af met `1`. Zo verschijnt een uitgevallen daemon als doctor-fout, consistent tussen `--json` en de exitcode.
:::

Zie de [gids Diagnose](../../guide/diagnostics) voor uitleg over elke controle.
