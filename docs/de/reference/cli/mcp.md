# MCP {#mcp}

`yerd mcp` stellt KI-Agenten die Werkzeuge von Yerd über das [Model Context
Protocol](https://modelcontextprotocol.io) bereit. Die [Anleitung zu
KI-Agenten](../../guide/ai-agents) erklärt, wie du es aktivierst und bei deinem
Agenten registrierst; diese Seite ist die Befehlsreferenz.

::: info Das startest du nicht von Hand
Ein Agent startet `yerd mcp` und spricht über die Pipe mit ihm. Startest du es
in einem Terminal, wartet es einfach auf JSON-RPC über stdin; das ist nur zum
Debuggen nützlich.
:::

## Befehle {#commands}

| Befehl | Beschreibung |
| --- | --- |
| `yerd mcp` | Eine MCP-Sitzung über stdin/stdout bereitstellen, bis der Client die Verbindung trennt. |

Registriere es einmal, statt es auszuführen:

```sh
claude mcp add --scope user yerd -- yerd mcp
```

## `yerd mcp` {#yerd-mcp}

Nimmt keine Argumente.

Spricht MCP über **stdio**: zeilengetrenntes JSON-RPC 2.0 kommt über stdin
herein, eine Nachricht pro Zeile geht über stdout hinaus. Jeder Werkzeugaufruf
wird über denselben IPC-Socket, den auch die übrige CLI nutzt, an den [Daemon
`yerdd`](../../guide/daemon) weitergeleitet. Ein Agent sieht also genau den
Zustand, den auch `yerd` und die App sehen.

- **stdout transportiert nur das Protokoll.** Jede Protokollzeile und jede
  Diagnose geht nach stderr, damit der Datenstrom nie beschädigt wird.
- **Der Exit-Code ist `0`** bei einer sauberen Trennung (EOF auf stdin). So
  endet eine Sitzung normalerweise, wenn der Agent beendet wird.
- **Der Daemon muss beim Start der Sitzung nicht laufen.** Werkzeugaufrufe,
  während er nicht läuft, liefern fehlgeschlagene Werkzeugergebnisse mit dem
  Hinweis, dass Yerd gestartet werden muss, statt die Sitzung zu beenden.

### Freischaltung {#gating}

Werkzeuge werden nur bereitgestellt, wenn **KI-Agenten (MCP)** in Yerds
**Einstellungen › Integrationen und Sicherheit** aktiviert ist (der Konfigurationsschlüssel
`mcp_enabled`). Der Schalter wird vom Daemon gelesen, nicht direkt aus der
Konfigurationsdatei:

- **Aktiviert**: Die Werkzeuge laufen.
- **Deaktiviert**: Die Sitzung verbindet sich trotzdem und listet ihre
  Werkzeuge auf, und jeder Aufruf liefert ein fehlgeschlagenes Ergebnis, das
  den Agenten bittet, dich um die Aktivierung zu bitten. Der Handshake gelingt
  absichtlich: Ein Server, der nicht startet, sähe kaputt aus statt
  abgeschaltet.
- **Unbekannt** (der Daemon war beim Start nicht erreichbar): Die Sitzung
  meldet, dass sie es nicht prüfen konnte, statt zu behaupten, die Funktion sei
  aus.

Solange eine Sitzung nicht freigeschaltet ist, prüft sie die Einstellung bei
jedem Werkzeugaufruf erneut, sodass das Einschalten einen laufenden Agenten
sofort erreicht. Sobald eine Sitzung Werkzeuge bereitstellt, prüft sie nicht
mehr: Das Ausschalten unterbricht laufende Arbeit nicht und gilt für danach
gestartete Sitzungen.

### Protokollunterstützung {#protocol-support}

| Eintrag | Wert |
| --- | --- |
| Transport | stdio (zeilengetrenntes JSON-RPC 2.0) |
| Protokollrevisionen | `2025-11-25` (angeboten), `2025-06-18`, `2025-03-26`, `2024-11-05` |
| Fähigkeiten | `tools` |
| Methoden | `initialize`, `ping`, `tools/list`, `tools/call` |

Die vom Client angefragte Revision wird zurückgegeben, wenn Yerd sie
unterstützt; andernfalls bietet Yerd seine neueste an, und der Client
entscheidet, ob er fortfährt. Gebündelte Anfragen (JSON-Array) werden
abgelehnt: Bündelung wurde in `2025-06-18` aus MCP entfernt, und kein
stdio-Client sendet sie.

## Siehe auch {#see-also}

- [KI-Agenten](../../guide/ai-agents): den Server aktivieren, die Werkzeugliste und Fehlerbehebung.
- [Daemon-Steuerung](./daemon): der Daemon, an den jeder Werkzeugaufruf weitergeleitet wird.
