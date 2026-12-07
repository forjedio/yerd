# Status und Diagnose {#status-diagnostics}

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd ping` | Prüfen, ob der Daemon läuft (gibt `pong` aus). | `yerd ping` |
| `yerd status` | Eine Momentaufnahme des Zustands von Daemon, Proxy, DNS, Ports, CA und PHP anzeigen. | `yerd status` |
| `yerd doctor` | Häufige Probleme diagnostizieren und die Befunde melden. | `yerd doctor` |
| `yerd doctor fix` | Sichere Reparaturen ohne Rechteerhöhung versuchen (z. B. einen abgestürzten FPM-Pool neu starten). | `yerd doctor fix` |

```sh
yerd ping            # pong, if the daemon is up
yerd status          # one-screen health snapshot
yerd doctor          # report problems and remedies
yerd doctor fix      # apply safe automatic fixes, then list what still needs you
```

`yerd status` meldet PID, Laufzeit und RSS des Daemons, die Version, die TLD, die gebundenen HTTP/HTTPS-Ports (mit Hinweis auf einen Fallback ohne Root-Rechte oder eine aktive macOS-Portweiterleitung), die Adresse des DNS-Responders, Vertrauensstatus und Pfad der CA, den Installationsstatus des Resolvers, die Systemlast, die Anzahl der Sites und eine Liste der PHP-Pools pro Version (Zustand, PID, Listen-Socket, RSS, verfügbares Update).

`yerd doctor` gibt jeden Befund mit einem Schweregrad-Zeichen (`✓` ok, `⚠` Warnung, `✗` Fehler), einer Detailzeile und, wo vorhanden, einer `→`-Abhilfe aus. `yerd doctor fix` listet zuerst auf, was es angewendet hat, und dann, was noch manuelles Eingreifen braucht.

Ein solcher Befund ist `DomainShadowed` (ein `Warn`): Zwei Sites beanspruchen dieselbe Domain, sodass die Apex-Domain der einen Site von der anderen verdeckt wird. Die Abhilfe ist, das Duplikat mit `yerd domain remove` zu entfernen oder die verdeckte Site mit `yerd domain primary` auf eine freie Domain zu legen.

::: info Exit-Codes der Diagnose
`yerd doctor` (und `yerd doctor fix`) enden mit `1`, wenn ein Befund den Schweregrad `Fail` hat, sonst mit `0`. Ein `Warn` allein lässt den Exit-Code **nicht** fehlschlagen. Das gilt im Textmodus wie im `--json`-Modus, sodass doctor sich gefahrlos als CI-Prüfung einsetzen lässt.

Ist der Daemon nicht erreichbar, wird `yerd doctor` gesondert behandelt: Statt des allgemeinen Fehlers „Daemon nicht erreichbar“ zeigt er einen synthetischen **Fail**-Befund `Daemon läuft nicht` und endet mit `1`, sodass ein ausgefallener Daemon als doctor-Fehler erscheint, einheitlich in `--json` und im Exit-Code.
:::

Eine Erklärung jeder Prüfung findest du in der [Anleitung zur Diagnose](../../guide/diagnostics).
