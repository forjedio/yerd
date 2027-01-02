# Agentes de IA {#ai-agents}

Yerd incluye un servidor [MCP](https://modelcontextprotocol.io), así que los agentes de código de IA
(Claude Code, Cursor, VS Code Copilot y cualquier otro que hable el
protocolo) pueden controlar tu entorno local directamente: listar y crear sitios, fijar
versiones de PHP, configurar proxies, crear bases de datos y leer el correo y los dumps que producen
tus apps.

Está **desactivado por defecto**. No se expone nada hasta que lo activas.

## Activarlo {#enable-it}

Abre Yerd → **Ajustes** → **Integraciones y seguridad** → **Agentes de IA (MCP)** y activa
el interruptor.

El interruptor escribe `mcp_enabled` en tu configuración; el demonio de Yerd no ejecuta ningún
servidor para ello. Cada sesión de agente ejecuta un proceso `yerd mcp` de corta duración que
lee el ajuste y sirve herramientas por su propia stdin/stdout.

Eso significa que:

- **Activarlo** llega a las sesiones de agente que ya están en marcha: su próxima
  llamada a una herramienta funciona. No hace falta reiniciar.
- **Desactivarlo** se aplica a las sesiones que se inicien después. Una sesión que ya
  usa Yerd sigue funcionando hasta que se reinicia.

::: warning No es una barrera de seguridad
El interruptor es un control de comodidad, no un sandbox. Cualquier programa que se ejecute con tu
usuario ya puede hablar con el demonio de Yerd a través de su socket: así es como funciona la CLI
`yerd`. Desactivarlo impide que los agentes *descubran* las herramientas de Yerd;
no aísla a Yerd del software local.
:::

## Registrar Yerd en tu agente {#register-yerd-with-your-agent}

Solo lo haces una vez. El binario `yerd` debe estar en tu `PATH`: en macOS usa
Ajustes → Integraciones y seguridad → **CLI de terminal** → Instalar para ponerlo ahí.
Mientras el servidor MCP está activado, **Conectar un agente** en la misma fila muestra los
comandos de abajo con botones para copiar.

Para Claude Code:

```sh
claude mcp add --scope user yerd -- yerd mcp
```

Para agentes que usan un archivo de configuración JSON (Cursor, VS Code y la mayoría de los demás):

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

La tarjeta de la interfaz gráfica muestra ambos, con un botón para copiar, una vez activado el servidor.

Para comprobar que ha funcionado en Claude Code, ejecuta `/mcp`: `yerd` debería aparecer como
conectado, con sus herramientas disponibles.

## Qué pueden hacer los agentes {#what-agents-can-do}

| Área | Herramientas |
| --- | --- |
| Sitios | `list_sites`, `create_site`, `link_site`, `park_directory`, `list_parked`, `set_site_php`, `set_site_secure` |
| Dominios | `add_domain`, `remove_domain` |
| Proxies | `add_proxy`, `remove_proxy`, `add_proxy_rule`, `remove_proxy_rule`, `list_proxies` (los destinos deben ser locales) |
| PHP | `list_php`, `list_available_php`, `install_php`, `set_default_php`, `set_php_setting`, `set_xdebug` (activa o desactiva Xdebug para una versión, con modos opcionales e inicio siempre o por disparador; omite `enabled` para cambiar solo los modos o el inicio y mantener el estado actual; se requiere al menos uno de `enabled`, `modes` o `start`) |
| Servicios | `list_services`, `list_databases`, `create_database`, `snapshot_database` (guarda una [instantánea](../reference/cli/db#snapshots) en la carpeta de instantáneas propia de Yerd), `start_service`, `restart_service` |
| Procesos del sitio | `list_site_processes`, `start_site_processes`, `restart_site_process` |
| Worktrees | `list_worktrees`, `add_worktree`, `wait_worktree`, `isolate_worktree_database`, `share_worktree_database`, `remove_worktree` (consulta [Worktrees de Git](./worktrees)) |
| Registros | `read_logs` (el final del registro de un servicio, de un proceso del sitio o del [registro de FPM](../reference/cli/php#fpm-log) de una versión de PHP; hasta 500 líneas) |
| Correo | `set_mail_enabled`, `list_mails`, `get_mail` |
| Dumps | `set_dumps_enabled` (activa o desactiva la captura de la extensión de forma global; la grabación por sitio se activa en [Insights](./laravel-dumps)), `dumps_status`, `list_dumps` |
| Insights | `insights_requests` (peticiones grabadas de un sitio, las más recientes o las más lentas primero), `get_insights_request` (consultas, dumps y logs de una petición) |
| Estado | `status`, `diagnose`, `job_status` |

### Qué no pueden hacer los agentes {#what-agents-cannot-do}

Hay **una sola herramienta destructiva**, `remove_worktree`, descrita más abajo. Aparte de
esa, un agente puede crear y configurar, pero no puede eliminar una base de datos, desinstalar PHP o un servicio, desenlazar o desestacionar un sitio,
borrar tu correo capturado, tus dumps o los datos de Insights, ni compartir un sitio públicamente mediante un túnel.
Puede iniciar y reiniciar servicios y procesos del sitio, pero no detenerlos,
ni iniciar o reiniciar los procesos `manual` de un sitio: esos solo se ejecutan
cuando los inicias tú.

`remove_worktree` existe para que un agente pueda limpiar los checkouts en los
que trabaja. Solo quita un [worktree de git](./worktrees) creado por Yerd, nunca
tu checkout principal ni un worktree que hiciste con git. Borra la carpeta del
worktree, incluido cualquier archivo de base de datos SQLite que haya en ella, y
conserva la rama. Los cambios sin confirmar la detienen salvo que el agente pida
descartarlos, y la base de datos propia del worktree se conserva salvo que el
agente pida eliminarla. Un agente no puede restablecer una base de datos
existente de un worktree ni volver a ejecutar en ella los seeders. La herramienta
está etiquetada como una que cambia cosas, así que tu cliente puede preguntarte
antes.

Un agente puede crear una instantánea de una base de datos, pero no restaurarla,
eliminarla ni ponerle nombre, ni hacer una copia de seguridad en una ruta que él
elija. Sus instantáneas nunca tienen nombre, así que cuentan para el número a
conservar por base de datos y, al alcanzarlo, se elimina la instantánea sin
nombre más antigua; tus instantáneas con nombre nunca se eliminan.

Cada herramienta lleva anotaciones MCP (si solo lee, si es destructiva y si accede a Internet), así
que un cliente puede ejecutar las lecturas sin preguntar y seguir preguntando
antes de un cambio.

**Con una excepción, nada de lo que puede hacer un agente envía tus datos fuera de la máquina.**
La excepción es `add_worktree`: ejecuta sin preguntar los scripts de Composer y de
npm de la rama, como hace siempre la [configuración de un worktree](./worktrees), y
un script puede contactar con cualquier servidor. Los destinos de los proxies
están restringidos a esta máquina (`localhost`, `127.0.0.0/8`, `::1`), aunque
`yerd proxy add` en sí acepta cualquier host. Una regla de proxy que apunte un sitio `.test` a
un servidor remoto haría que tu navegador entregara a ese servidor las cookies y los
tokens del sitio, sobre un origen en el que tu sistema ya confía, así que un agente no puede crear
una, por el mismo motivo por el que no puede abrir un túnel.

Ambos límites existen porque un agente actúa según lo que lee, y lo que lee puede
ser erróneo u hostil. Usa `yerd` o la app para cualquier cosa de estas listas: como
persona, de forma deliberada.

## Trabajo de larga duración {#long-running-work}

`create_site`, `install_php`, `snapshot_database` y las dos herramientas de base de datos de worktrees tardan mucho más que una sola llamada, así que inician
un job en segundo plano y devuelven un `job_id` al instante. El agente consulta entonces
`job_status` con ese id (pasando el `next_cursor` de cada consulta para obtener solo las
líneas de registro nuevas) hasta que `state` indica `succeeded`, `failed` o `cancelled`. Yerd
se lo explica al agente en la propia descripción de la herramienta, así que gestiona el flujo
por sí mismo.

`set_xdebug` responde en una sola llamada: activar Xdebug
puede requerir antes descargar unos pocos MB, así que esa llamada tiene hasta dos minutos
en lugar de los diez segundos habituales. Iniciar o reiniciar un servicio o un
proceso de sitio también responde en una sola llamada y puede tardar hasta dos
minutos y medio, porque el primer arranque de una base de datos puede ser lento;
las lecturas de Insights tienen treinta segundos.

`add_worktree` espera a la configuración en sí, hasta cinco minutos salvo que el
agente pida otro límite. Si no basta, la configuración continúa y el agente llama
a `wait_worktree`.

Los jobs se guardan en memoria. Si el demonio se reinicia a mitad de un job, el id desaparece: al
agente se le informa de ello y se le pide que compruebe el resultado directamente (con
`list_sites` o `list_php`) en lugar de suponer que falló.

## Solución de problemas {#troubleshooting}

**El servidor aparece como conectado, pero todas las herramientas dicen que está desactivado.** El interruptor
está desactivado. Actívalo en Ajustes → Integraciones y seguridad; la sesión en curso lo detecta en su
próxima llamada.

**El servidor no arranca / aparece en rojo.** El agente no pudo ejecutar `yerd mcp`:
casi siempre porque `yerd` no está en el `PATH` que hereda el agente. Instala la
CLI de terminal (Ajustes → Integraciones y seguridad) y reinicia el agente para que tome el nuevo
`PATH`.

**Las herramientas indican que el demonio no está en ejecución.** Yerd está detenido. Abre la
app de Yerd (o ejecuta `yerdd`) y vuelve a intentarlo.

## Consulta también {#see-also}

- [`yerd mcp`](../reference/cli/mcp) - la referencia del comando y su contrato stdio.
- [Worktrees de Git](./worktrees) - lo que configuran las herramientas de worktrees.
- [Captura de correo](./mail) e [Insights](./laravel-dumps) - las funciones
  que hay detrás de las herramientas de correo y de dumps.
- [El demonio](./daemon) - con qué hablan realmente los agentes.
