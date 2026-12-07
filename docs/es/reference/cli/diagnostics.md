# Estado y diagnóstico {#status-diagnostics}

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd ping` | Comprueba que el demonio está vivo (imprime `pong`). | `yerd ping` |
| `yerd status` | Muestra una instantánea del estado del demonio, el proxy, el DNS, los puertos, la CA y PHP. | `yerd status` |
| `yerd doctor` | Diagnostica problemas habituales e informa de lo que encuentra. | `yerd doctor` |
| `yerd doctor fix` | Intenta reparaciones seguras y sin privilegios (p. ej. reiniciar un pool de FPM caído). | `yerd doctor fix` |

```sh
yerd ping            # pong, if the daemon is up
yerd status          # one-screen health snapshot
yerd doctor          # report problems and remedies
yerd doctor fix      # apply safe automatic fixes, then list what still needs you
```

`yerd status` informa del PID, el tiempo en marcha y la RSS del demonio, la versión, el TLD, los puertos HTTP/HTTPS enlazados (señalando la alternativa sin root o un reenviador de puertos de macOS activo), la dirección del resolvedor DNS, el estado y la ruta de confianza de la CA, el estado de instalación del resolvedor, la carga media, el número de sitios y una lista de pools de PHP por versión (estado, PID, socket de escucha, RSS, actualización disponible).

`yerd doctor` imprime cada hallazgo con una marca de gravedad (`✓` correcto, `⚠` aviso, `✗` fallo), una línea de detalle y una solución con `→` cuando existe. `yerd doctor fix` lista primero lo que ha aplicado y después lo que todavía necesita atención manual.

Uno de esos hallazgos es `DomainShadowed` (de gravedad `Warn`): dos sitios reclaman el mismo dominio, así que el ápex de uno queda ocultado por el otro. La solución es quitar el duplicado con `yerd domain remove` o mover el sitio ocultado a un dominio libre con `yerd domain primary`.

::: info Códigos de salida del diagnóstico
`yerd doctor` (y `yerd doctor fix`) sale con `1` si algún hallazgo tiene gravedad `Fail` y con `0` en caso contrario. Un `Warn` por sí solo **no** hace fallar el código de salida. Esto vale tanto en modo legible como en modo `--json`, así que doctor se puede usar sin problemas como puerta en CI.

Si no se puede contactar con el demonio, `yerd doctor` lo trata de forma especial: en lugar del error genérico de demonio inaccesible, muestra un hallazgo sintético `El demonio no está en ejecución` de gravedad **Fail** y sale con `1`, de modo que un demonio caído aparece como un fallo de doctor, de forma coherente en `--json` y en el código de salida.
:::

Consulta la [guía de diagnóstico](../../guide/diagnostics) para ver una explicación de cada comprobación.
