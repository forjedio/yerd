# AI-agents {#ai-agents}

Yerd levert een [MCP](https://modelcontextprotocol.io)-server mee, zodat
AI-codeeragents (Claude Code, Cursor, VS Code Copilot en alles wat het protocol
spreekt) je lokale omgeving direct kunnen aansturen: sites tonen en aanmaken,
PHP-versies instellen, proxy's koppelen, databases aanmaken, en de mail en dumps
lezen die je apps produceren.

Het staat **standaard uit**. Er wordt niets blootgesteld totdat je het aanzet.

## Inschakelen {#enable-it}

Open Yerd → **Instellingen** → **Integraties en beveiliging** → **AI-agents (MCP)** en zet
de schakelaar aan.

De schakelaar schrijft `mcp_enabled` naar je config; de daemon van Yerd draait er
geen server voor. Elke agentsessie start een kortlevend `yerd mcp`-proces dat de
instelling leest en tools aanbiedt via zijn eigen stdin/stdout.

Dat betekent:

- **Aanzetten** werkt meteen voor agentsessies die al draaien: hun volgende
  toolaanroep gaat door. Herstarten is niet nodig.
- **Uitzetten** geldt voor sessies die daarna starten. Een sessie die Yerd al
  gebruikt, blijft werken totdat hij herstart.

::: warning Geen beveiligingsgrens
De schakelaar is een gemaksinstelling, geen sandbox. Elk programma dat als jouw
gebruiker draait, kan al via de socket met de daemon van Yerd praten: zo werkt
de `yerd`-CLI ook. Uitzetten voorkomt dat agents de tools van Yerd *ontdekken*;
het schermt Yerd niet af van lokale software.
:::

## Yerd registreren bij je agent {#register-yerd-with-your-agent}

Dit doe je maar één keer. De `yerd`-binary moet op je `PATH` staan; gebruik op
macOS Instellingen → Integraties en beveiliging → **Terminal-CLI** → Installeren
om hem daar te zetten.
Zolang de MCP-server aan staat, toont **Agent koppelen** in dezelfde rij de
onderstaande commando's met kopieerknoppen.

Voor Claude Code:

```sh
claude mcp add --scope user yerd -- yerd mcp
```

Voor agents met een JSON-configbestand (Cursor, VS Code en de meeste andere):

```json
{
  "mcpServers": {
    "yerd": {
      "command": "yerd",
      "args": ["mcp"]
    }
  }
}
```

De kaart in de GUI toont beide, met een kopieerknop, zodra de server is
ingeschakeld.

Om in Claude Code te controleren of het werkt, voer je `/mcp` uit: `yerd` hoort
als verbonden in de lijst te staan, met zijn tools beschikbaar.

## Wat agents kunnen {#what-agents-can-do}

| Gebied | Tools |
| --- | --- |
| Sites | `list_sites`, `create_site`, `link_site`, `park_directory`, `list_parked`, `set_site_php`, `set_site_secure` |
| Domeinen | `add_domain`, `remove_domain` |
| Proxy's | `add_proxy`, `remove_proxy`, `add_proxy_rule`, `remove_proxy_rule`, `list_proxies` (upstreams moeten lokaal zijn) |
| PHP | `list_php`, `list_available_php`, `install_php`, `set_default_php`, `set_php_setting`, `set_xdebug` (zet Xdebug aan/uit voor een versie, met optionele modi en een start bij elk request of met een trigger; laat `enabled` weg om alleen de modi of de start te wijzigen en de huidige aan/uit-stand te houden; minstens een van `enabled`, `modes` of `start` is vereist) |
| Services | `list_services`, `list_databases`, `create_database`, `snapshot_database` (sla een [snapshot](../reference/cli/db#snapshots) op in Yerds eigen snapshotmap), `start_service`, `restart_service` |
| Siteprocessen | `list_site_processes`, `start_site_processes`, `restart_site_process` |
| Worktrees | `list_worktrees`, `add_worktree`, `wait_worktree`, `isolate_worktree_database`, `share_worktree_database`, `remove_worktree` (zie [Git-worktrees](./worktrees)) |
| Logs | `read_logs` (het einde van de log van een service, een siteproces of het [FPM-logboek](../reference/cli/php#fpm-log) van een PHP-versie; tot 500 regels) |
| Mail | `set_mail_enabled`, `list_mails`, `get_mail` |
| Dumps | `set_dumps_enabled` (zet het opvangen via de extensie globaal aan of uit; opnemen per site schakel je in via [Insights](./laravel-dumps)), `dumps_status`, `list_dumps` |
| Insights | `insights_requests` (opgenomen requests van een site, nieuwste of traagste eerst), `get_insights_request` (de queries, dumps en logs van één request) |
| Gezondheid | `status`, `diagnose`, `job_status` |

### Wat agents niet kunnen {#what-agents-cannot-do}

Er is **één destructieve tool**, `remove_worktree`, die hieronder wordt
beschreven. Verder kan een agent aanmaken en configureren, maar
kan hij geen database droppen, PHP of een service verwijderen, een site ontkoppelen
of niet meer parkeren, je opgevangen mail, dumps of Insights-gegevens wissen, of
een site publiek delen via een tunnel. Een agent kan services en siteprocessen
starten en herstarten, maar niet stoppen, en de `manual`-processen van een site
kan hij niet starten of herstarten: die draaien alleen als jij ze start.

`remove_worktree` bestaat zodat een agent de checkouts kan opruimen waarin hij
werkt. De tool verwijdert alleen een [git-worktree](./worktrees) die Yerd heeft
aangemaakt, nooit je hoofdcheckout of een worktree die je met git hebt gemaakt.
Hij verwijdert de map van de worktree, inclusief een SQLite-databasebestand dat
erin staat, en bewaart de branch. Niet-gecommitte wijzigingen houden hem tegen
tenzij de agent vraagt ze weg te gooien, en de eigen database van de worktree
blijft bewaard tenzij de agent vraagt hem te droppen. Een agent kan de bestaande
database van een worktree niet resetten of opnieuw seeden. De tool is
gemarkeerd als een tool die dingen wijzigt, zodat je client het je eerst kan
vragen.

Een agent kan een snapshot van een database maken, maar geen snapshot
terugzetten, verwijderen of een naam geven, en geen back-up maken naar een pad
dat hij zelf kiest. Zijn snapshots hebben nooit een naam, dus ze tellen mee voor
het bewaaraantal per database, en zodra dat bereikt is, wordt de oudste naamloze
snapshot verwijderd; je snapshots met een naam worden nooit verwijderd.

Elke tool draagt MCP-annotaties (alleen lezen of niet, destructief of niet, en
of hij het internet op gaat), zodat een client leesacties zonder vragen kan uitvoeren en vóór een
wijziging toch vraagt.

**Op één uitzondering na stuurt niets wat een agent kan doen je data van je machine af.**
De uitzondering is `add_worktree`: die draait zonder te vragen de Composer- en
npm-scripts van de branch, zoals het [opzetten van een worktree](./worktrees)
altijd doet, en een script kan met elke server contact maken. Proxy-upstreams
zijn beperkt tot deze machine (`localhost`, `127.0.0.0/8`, `::1`), ook al
accepteert `yerd proxy add` zelf elke host. Een proxyregel die een `.test`-site
naar een externe server laat wijzen, zou je browser de cookies en tokens van die
site aan die server laten geven, via een origin die je systeem al vertrouwt. Een
agent mag er daarom geen aanmaken, om dezelfde reden dat hij geen tunnel mag
openen.

Beide grenzen bestaan omdat een agent handelt naar wat hij leest, en wat hij
leest kan fout of kwaadwillig zijn. Gebruik `yerd` of de app voor alles op deze
lijsten: als mens, bewust.

## Langlopend werk {#long-running-work}

`create_site`, `install_php`, `snapshot_database` en de twee databasetools voor worktrees duren veel langer dan één aanroep, dus ze starten
een achtergrondtaak en geven meteen een `job_id` terug. De agent vraagt daarna
`job_status` op met dat id (en geeft bij elke aanroep de `next_cursor` van de
vorige mee om alleen nieuwe logregels te krijgen) totdat `state` de waarde
`succeeded`, `failed` of `cancelled` heeft. Yerd vertelt de agent dit in de eigen
beschrijving van de tool, dus de agent regelt het verloop zelf.

`set_xdebug` antwoordt in één aanroep: Xdebug
aanzetten kan eerst een paar MB downloaden, dus die aanroep mag tot twee minuten
duren in plaats van de gebruikelijke tien seconden. Een service of siteproces
starten of herstarten antwoordt ook in één aanroep en mag tot tweeënhalve minuut
duren, omdat de eerste start van een database traag kan zijn; Insights-opvragingen
krijgen dertig seconden.

`add_worktree` wacht zelf op het opzetten, hoogstens vijf minuten tenzij de
agent om een andere limiet vraagt. Is dat niet genoeg, dan gaat het opzetten
door en roept de agent `wait_worktree` aan.

Taken worden in het geheugen bijgehouden. Herstart de daemon midden in een taak,
dan is het id weg: de agent krijgt dat te horen en wordt gevraagd de uitkomst
direct te controleren (met `list_sites` of `list_php`) in plaats van aan te nemen
dat de taak is mislukt.

## Problemen oplossen {#troubleshooting}

**De server staat als verbonden, maar elke tool zegt dat hij uitgeschakeld is.**
De schakelaar staat uit. Zet hem aan in Instellingen → Integraties en
beveiliging; de lopende sessie pikt dat bij de volgende aanroep op.

**De server start niet / staat op rood.** De agent kon `yerd mcp` niet uitvoeren.
Bijna altijd staat `yerd` dan niet op het `PATH` dat de agent erft. Installeer de
Terminal-CLI (Instellingen → Integraties en beveiliging) en herstart daarna de
agent zodat hij het nieuwe `PATH` oppikt.

**Tools melden dat de daemon niet draait.** Yerd zelf is gestopt. Open de
Yerd-app (of voer `yerdd` uit) en probeer het opnieuw.

## Zie ook {#see-also}

- [`yerd mcp`](../reference/cli/mcp) - de commandoreferentie en het stdio-contract.
- [Git-worktrees](./worktrees) - wat de worktree-tools opzetten.
- [Mail opvangen](./mail) en [Insights](./laravel-dumps) - de functies
  achter de mail- en dumptools.
- [De daemon](./daemon) - waar agents eigenlijk mee praten.
