# MCP {#mcp}

`yerd mcp` biedt de tools van Yerd aan AI-agents aan via het [Model Context
Protocol](https://modelcontextprotocol.io). De [gids AI-agents](../../guide/ai-agents)
behandelt hoe je het inschakelt en bij je agent registreert; deze pagina is de
commandoreferentie.

::: info Je draait dit niet zelf
Een agent start `yerd mcp` en praat ermee via de pipe. Draai je het in een terminal,
dan blijft het gewoon wachten op JSON-RPC op stdin; dat is alleen handig om te debuggen.
:::

## Commando's {#commands}

| Commando | Beschrijving |
| --- | --- |
| `yerd mcp` | Bedien één MCP-sessie op stdin/stdout tot de client de verbinding verbreekt. |

Registreer het één keer, in plaats van het te draaien:

```sh
claude mcp add --scope user yerd -- yerd mcp
```

## `yerd mcp` {#yerd-mcp}

Heeft geen argumenten.

Spreekt MCP via **stdio**: JSON-RPC 2.0 gescheiden door regeleinden in via stdin, één
bericht per regel uit via stdout. Elke toolaanroep wordt doorgestuurd naar de
[`yerdd`-daemon](../../guide/daemon) via dezelfde IPC-socket die de rest van de CLI
gebruikt, dus een agent ziet precies dezelfde status als `yerd` en de app.

- **stdout bevat alleen het protocol.** Elke logregel en diagnose gaat naar
  stderr, zodat de stream nooit beschadigd raakt.
- **De exitcode is `0`** bij een nette verbreking (EOF op stdin), wat de normale
  manier is waarop een sessie eindigt als de agent afsluit.
- **De daemon hoeft niet te draaien** als de sessie begint. Toolaanroepen
  die worden gedaan terwijl hij niet draait, komen terug als mislukte toolresultaten met de uitleg dat Yerd
  gestart moet worden, in plaats van dat de sessie wordt afgebroken.

### Toegang {#gating}

Tools worden alleen aangeboden als **AI-agents (MCP)** is ingeschakeld in **Instellingen › Integraties en beveiliging** van Yerd
(de configuratiesleutel `mcp_enabled`). Deze toegang wordt uit de daemon gelezen, niet
rechtstreeks uit het configuratiebestand:

- **Ingeschakeld** - tools draaien.
- **Uitgeschakeld** - de sessie maakt nog steeds verbinding en toont haar tools, en elke aanroep
  geeft een mislukt resultaat dat de agent vertelt jou te vragen het in te schakelen. De
  handshake slaagt bewust: een server die niet kon starten zou er
  kapot uitzien in plaats van uitgeschakeld.
- **Onbekend** (de daemon was onbereikbaar bij het starten) - de sessie meldt dat
  ze het niet kon controleren, in plaats van te beweren dat de functie uit staat.

Zolang een sessie niet is ingeschakeld, controleert ze de instelling bij elke toolaanroep opnieuw, dus
de schakelaar aanzetten bereikt een draaiende agent direct. Zodra een sessie
tools aanbiedt, stopt ze met controleren: de schakelaar uitzetten onderbreekt geen lopend
werk, en geldt voor sessies die daarna starten.

### Worktree-tools {#worktree-tools}

| Tool | Wat hij doet |
| --- | --- |
| `list_worktrees` | Worktrees met hun site, adres, branch, status en database, en de databases die van verwijderde worktrees zijn bewaard. |
| `add_worktree` | Een worktree aanmaken en opzetten. Wacht standaard op het opzetten, hoogstens `timeout_seconds` (300 tenzij opgegeven, maximaal 1800). |
| `wait_worktree` | Wachten op opzetten dat loopt. |
| `isolate_worktree_database` | Een worktree een eigen database geven, standaard `empty`. Geeft een `job_id` terug om op te vragen. |
| `share_worktree_database` | De database van de hoofdsite weer gebruiken. De eigen database van de worktree blijft bewaard. Geeft een `job_id` terug om op te vragen. |
| `remove_worktree` | Een worktree verwijderen die Yerd heeft aangemaakt. |

Dat de tijd om is, is een normaal resultaat en geen fout: `provisioned` of
`ready` is dan nog false, en de agent kan `wait_worktree` aanroepen.

`remove_worktree` is de **enige destructieve tool**: hij verwijdert de map van de
worktree. Hij weigert een worktree die Yerd niet heeft aangemaakt, en niet-gecommitte
wijzigingen tenzij de agent `force` meegeeft. Hij bewaart de branch, en bewaart
de database tenzij de agent `drop_database` meegeeft. Een SQLite-bestand in de
map wordt mee verwijderd.

De databasemodi `reset` en `reseed`, die een bestaande database vervangen,
worden via MCP geweigerd. Is er voor de branch een database bewaard, dan krijgt
de agent `reuse` of `share` aangeboden.

### Protocolondersteuning {#protocol-support}

| Onderdeel | Waarde |
| --- | --- |
| Transport | stdio (JSON-RPC 2.0 gescheiden door regeleinden) |
| Protocolrevisies | `2025-11-25` (aangeboden), `2025-06-18`, `2025-03-26`, `2024-11-05` |
| Capabilities | `tools` |
| Methoden | `initialize`, `ping`, `tools/list`, `tools/call` |

De revisie die de client vraagt, wordt teruggegeven als Yerd die ondersteunt; anders
biedt Yerd zijn nieuwste aan en beslist de client of hij doorgaat. Gebundelde
requests (JSON-array) worden geweigerd: bundelen is in `2025-06-18` uit MCP
verwijderd, en geen enkele stdio-client stuurt ze.

## Zie ook {#see-also}

- [AI-agents](../../guide/ai-agents) - de server inschakelen, de lijst met tools en problemen oplossen.
- [Worktrees](./worktree) - dezelfde acties vanuit een terminal.
- [Daemonbeheer](./daemon) - de daemon waarnaar elke toolaanroep wordt doorgestuurd.
