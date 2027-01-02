# MCP {#mcp}

`yerd mcp` sirve las herramientas de Yerd a agentes de IA mediante el [Model
Context Protocol](https://modelcontextprotocol.io). La [guía de agentes de
IA](../../guide/ai-agents) explica cómo activarlo y registrarlo en tu agente; esta
página es la referencia de comandos.

::: info No lo ejecutas a mano
Un agente lanza `yerd mcp` y se comunica con él a través de la tubería. Si lo
ejecutas en una terminal, se queda esperando JSON-RPC por stdin; solo es útil
para depurar.
:::

## Comandos {#commands}

| Comando | Descripción |
| --- | --- |
| `yerd mcp` | Sirve una sesión MCP por stdin/stdout hasta que el cliente se desconecta. |

Regístralo una vez en lugar de ejecutarlo:

```sh
claude mcp add --scope user yerd -- yerd mcp
```

## `yerd mcp` {#yerd-mcp}

No acepta argumentos.

Habla MCP por **stdio**: JSON-RPC 2.0 delimitado por saltos de línea de entrada
por stdin y un mensaje por línea de salida por stdout. Cada llamada a una
herramienta se reenvía al [demonio `yerdd`](../../guide/daemon) por el mismo
socket IPC que usa el resto de la CLI, así que un agente ve exactamente el mismo
estado que ven `yerd` y la aplicación.

- **stdout solo transporta el protocolo.** Cada línea de registro y cada
  diagnóstico van a stderr, para que nunca corrompan el flujo.
- **El código de salida es `0`** en una desconexión limpia (EOF en stdin), que es
  la forma normal en que termina una sesión cuando el agente se cierra.
- **No hace falta que el demonio esté en ejecución** cuando empieza la sesión.
  Las llamadas a herramientas hechas mientras está detenido devuelven resultados
  fallidos que explican que hay que iniciar Yerd, en lugar de terminar la sesión.

### Activación {#gating}

Las herramientas solo se sirven cuando **Agentes de IA (MCP)** está activado en
**Ajustes › Integraciones y seguridad** de Yerd (la clave de configuración `mcp_enabled`). El interruptor se
lee del demonio, no directamente del archivo de configuración:

- **Activado**: las herramientas se ejecutan.
- **Desactivado**: la sesión se conecta igualmente y lista sus herramientas, y
  cada llamada devuelve un resultado fallido que le dice al agente que te pida
  activarlo. El handshake tiene éxito a propósito: un servidor que no consiguiera
  arrancar parecería averiado en lugar de apagado.
- **Desconocido** (no se pudo contactar con el demonio al inicio): la sesión
  informa de que no pudo comprobarlo, en lugar de afirmar que la función está
  desactivada.

Mientras una sesión no está activada, vuelve a comprobar el ajuste en cada
llamada a una herramienta, así que encender el interruptor llega de inmediato a
un agente en ejecución. Una vez que una sesión está sirviendo, deja de
comprobarlo: apagar el interruptor no interrumpe el trabajo en curso y se aplica
a las sesiones que empiecen después.

### Herramientas de worktrees {#worktree-tools}

| Herramienta | Qué hace |
| --- | --- |
| `list_worktrees` | Los worktrees con su sitio, dirección, rama, estado y base de datos, y las bases de datos conservadas de los que se quitaron. |
| `add_worktree` | Crea un worktree y lo configura. Por defecto espera a la configuración, hasta `timeout_seconds` (300 si no se indica, 1800 como máximo). |
| `wait_worktree` | Espera a una configuración que está en curso. |
| `isolate_worktree_database` | Da a un worktree su propia base de datos, `empty` por defecto. Devuelve un `job_id` que consultar. |
| `share_worktree_database` | Vuelve a usar la base de datos del sitio principal. La propia del worktree se conserva. Devuelve un `job_id` que consultar. |
| `remove_worktree` | Quita un worktree creado por Yerd. |

Quedarse sin tiempo es un resultado normal, no un error: `provisioned` o `ready`
sigue siendo false, y el agente puede llamar a `wait_worktree`.

`remove_worktree` es la **única herramienta destructiva**: borra la carpeta del
worktree. Rechaza un worktree que Yerd no creó, y los cambios sin confirmar salvo
que el agente pase `force`. Conserva la rama, y conserva la base de datos salvo
que el agente pase `drop_database`. Un archivo SQLite de la carpeta se borra con
ella.

Los modos de base de datos `reset` y `reseed`, que sustituyen una base de datos
existente, se rechazan por MCP. Cuando se conservó una base de datos para la
rama, al agente se le ofrece `reuse` o `share`.

### Compatibilidad del protocolo {#protocol-support}

| Elemento | Valor |
| --- | --- |
| Transporte | stdio (JSON-RPC 2.0 delimitado por saltos de línea) |
| Revisiones del protocolo | `2025-11-25` (ofrecida), `2025-06-18`, `2025-03-26`, `2024-11-05` |
| Capacidades | `tools` |
| Métodos | `initialize`, `ping`, `tools/list`, `tools/call` |

La revisión que pide el cliente se devuelve tal cual cuando Yerd la admite; si
no, Yerd ofrece la más reciente y el cliente decide si continuar. Las peticiones
por lotes (array JSON) se rechazan: los lotes se eliminaron de MCP en
`2025-06-18` y ningún cliente stdio los envía.

## Consulta también {#see-also}

- [Agentes de IA](../../guide/ai-agents): activar el servidor, la lista de herramientas y solución de problemas.
- [Worktrees](./worktree): las mismas acciones desde una terminal.
- [Control del demonio](./daemon): el demonio al que se reenvía cada llamada a una herramienta.
