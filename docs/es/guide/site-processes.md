# Procesos de sitio {#site-processes}

La mayoría de los proyectos necesitan algo más que PHP para funcionar en el navegador: un servidor
de desarrollo de Vite para el frontend, un worker de Horizon o de colas para las tareas, quizá un programador. Los
procesos de sitio dejan que Yerd ejecute esos comandos por ti. Cada uno pertenece a un sitio, se inicia
cuando abres ese sitio y se vuelve a detener cuando lo has dejado sin usar un
rato, así que un proyecto en el que no estás trabajando no consume memoria ni CPU.

Un sitio de [Laravel Rust](./laravel-rust) recibe automáticamente su proceso de servidor, `laravel-rust`,
y un sitio de [Laravel Go](./laravel-go) recibe `laravel-go`; no
tienes que añadirlos aquí.

```sh
yerd processes add acme-shop vite "npm run dev" --ready file:public/hot
yerd processes add acme-shop horizon "php artisan horizon"
```

Abre `https://acme-shop.test` y Yerd inicia ambos, espera a que estén listos
y luego sirve la página. Quince minutos después de la última petición, los detiene.

## Cómo funciona {#how-it-works}

Cada proceso tiene un **modo** que indica cuándo se ejecuta:

| Modo | Se inicia | Se detiene |
| --- | --- | --- |
| **Bajo demanda** (el predeterminado) | Con la primera petición al sitio. | Cuando el sitio lleva inactivo el tiempo de inactividad (15 minutos por defecto). |
| **Siempre** | Cuando arranca Yerd. | Solo cuando lo detienes o se detiene Yerd. Nunca se detiene por inactividad. |
| **Manual** | Solo cuando lo inicias tú (`yerd processes start`, o el botón de reproducir). | Cuando lo detienes, o cuando se detiene Yerd. |

Y un **tipo** que indica a qué espera Yerd:

- Un **demonio** (el predeterminado) es un comando de larga duración como `npm run dev` o
  `php artisan horizon`. Cuenta como listo cuando pasa su comprobación de disponibilidad, y
  Yerd lo reinicia si falla. Uno que falla una y otra vez se marca como fallido.
- Un proceso de **ejecución única** es un paso como `php artisan migrate --force`. Debe
  terminar con código de salida 0 antes de que se sirva el sitio. Los procesos de ejecución única van primero,
  de uno en uno y en el orden en que los añadiste, y los demonios se inician juntos
  después.

### La primera petición {#the-first-request}

Cuando un sitio bajo demanda está en frío, la primera carga de página en el navegador inicia sus
procesos y muestra una página de carga hasta que están listos. La página consulta discretamente
en segundo plano y pasa a tu página por sí sola, así que no hay nada que
pulsar.

**Show output** en la página despliega una vista en directo de lo que han impreso los procesos
bajo demanda del sitio desde que se iniciaron (las últimas 200 líneas de cada uno, etiquetadas
con el nombre del proceso cuando hay varios). Sigue la línea más reciente a medida que
llega, salvo que te desplaces hacia arriba para leer algo. El panel solo aparece en esta
máquina: los dispositivos de la LAN y los visitantes de un enlace compartido nunca ven la salida de los procesos.

<ThemedImage light="/images/site-process-loading-light.png" dark="/images/site-process-loading-dark.png" alt="La página de carga de acme-shop.test: el logotipo de Yerd dentro de un anillo giratorio, 'Starting acme-shop.test', una píldora de estado 'Starting processes 0:04' y una sección 'Why am I seeing this?' que explica que los procesos del sitio se inician con la primera petición y se detienen cuando está inactivo" />

Las peticiones que no son cargas de página (llamadas `fetch()`, clientes de API, envíos de formularios, peticiones
de recursos) nunca reciben la página de carga. Yerd las retiene hasta que los procesos están
listos, durante como mucho el tiempo de espera (30 segundos por defecto). Si después de eso siguen
iniciándose, la petición recibe un `503` con un encabezado `Retry-After` y el
texto `Site processes are starting, retry shortly.`

### Cuando un proceso falla {#when-a-process-fails}

Si un proceso de ejecución única sale con un código distinto de cero, o un demonio sale o nunca
llega a estar listo, el sitio muestra en su lugar una página de error. Nombra el proceso, muestra
el final de su registro y ofrece un botón **Try again** en cuanto ha pasado la pausa tras
fallo (10 segundos por defecto).

<ThemedImage light="/images/site-process-failed-light.png" dark="/images/site-process-failed-dark.png" alt="La página de error: 'acme-shop.test couldn't start', 'The vite process failed: vite exited (exit 1)', las últimas 11 líneas del registro de vite que terminan en 'Cannot find module @vitejs/plugin-vue', un botón 'Try again in 7s', el comando para mostrar el registro completo y una explicación de por qué se muestra la página" />

El registro suele decir qué ha ido mal: falta un `npm install`, un puerto ya está en
uso, una errata en el comando. Corrígelo y vuelve a intentarlo.

Los visitantes que llegan a través de un [enlace compartido](./sharing) o desde otro dispositivo de tu
[red](./localhost-access) ven en su lugar una página sencilla de "no disponible", sin
nombre de proceso, comando ni registro, así que nada sobre tu máquina sale de ella.

## Gestionar procesos en la app de escritorio {#managing-processes-in-the-desktop-app}

Abre **Sitios**, selecciona el sitio y desplázate hasta **Procesos** en el inspector.

<ThemedImage light="/images/site-processes-light.png" dark="/images/site-processes-dark.png" alt="La tarjeta Procesos de acme-shop.test con el sitio en ejecución: migrate (Ejecución única, Bajo demanda, salió con 0), vite (Demonio, Bajo demanda, En ejecución, listo con el archivo public/hot), horizon (Demonio, Bajo demanda, En ejecución) y schedule (Demonio, Manual, Detenido), cada uno con botones de registro, edición y eliminación, además de Ajustes, Iniciar todo y Detener todo en la cabecera" />

- **Iniciar todo** y **Detener todo** en la cabecera inician o detienen todo el sitio.
  Los procesos bajo demanda siempre se inician y se detienen juntos, porque el sitio los necesita
  todos para servir.
- **Reiniciar** (la flecha circular) reinicia un solo demonio en ejecución y
  deja el resto funcionando. Es útil para Horizon o un worker de colas, que
  cargan tu código una vez y no ven los cambios posteriores hasta que se reinician.
- **Iniciar** y **Detener** en una fila solo aparecen para los procesos de modo siempre y manual,
  que se ejecutan por su cuenta.
- **Registros**, **Editar** y **Quitar** están en todas las filas.

### Añadir un proceso {#adding-a-process}

**Añadir proceso** abre un diálogo. **Partir de** rellena un comando habitual, que
luego puedes cambiar: Vite, Horizon, Worker de colas, Programador, Reverb o
Migraciones. Una plantilla que el sitio ya usa aparece atenuada.

<ThemedImage light="/images/site-process-add-light.png" dark="/images/site-process-add-dark.png" alt="El diálogo Añadir proceso con la plantilla Worker de colas seleccionada: nombre 'queue', tipo Demonio, comando 'php artisan queue:work', directorio de trabajo en la raíz del sitio, Se inicia en Bajo demanda, Listo cuando 'Sigue activo tras unos segundos', señal de parada SIGTERM y un margen de parada de 70 segundos" />

| Campo | Significado |
| --- | --- |
| **Nombre** | Letras minúsculas, dígitos, `-` y `_`, hasta 32 caracteres, único dentro del sitio. |
| **Demonio / Ejecución única** | El tipo, descrito más arriba. |
| **Comando** | La línea de comandos, que se ejecuta mediante tu shell de inicio de sesión (consulta [El entorno](#the-environment)). |
| **Directorio de trabajo** | Relativo a la carpeta raíz del sitio. Déjalo vacío para usar la raíz. |
| **Se inicia** | El modo: Bajo demanda, Siempre o Manual. |
| **Listo cuando** | Cómo demuestra un demonio que está listo (consulta [Comprobaciones de disponibilidad](#readiness-checks)). |
| **Señal de parada** | Lo que envía Yerd para detenerlo: `SIGTERM`, `SIGINT` o `SIGQUIT`. |
| **Margen de parada** | Segundos de espera tras la señal de parada antes de matarlo. Vacío usa el valor predeterminado global. |

::: tip Workers de colas y Horizon
Horizon y `queue:work` interpretan `SIGTERM` como "termina la tarea actual y luego sal".
Horizon espera para ello hasta el `timeout` más largo de sus supervisores, 60 segundos por
defecto, así que las plantillas Horizon y Worker de colas fijan un margen de parada de 70 segundos
en lugar de matar una tarea a medias. Un worker inactivo sigue saliendo al instante.
Si subes el `timeout` de una cola, sube el margen de parada para que coincida.
:::

### Registros {#logs}

**Registros** en una fila muestra las últimas 200 líneas de la salida de ese proceso. **Actualizar**
las vuelve a cargar.

<ThemedImage light="/images/site-process-logs-light.png" dark="/images/site-process-logs-dark.png" alt="El diálogo de registros de vite mostrando el banner de inicio de Vite, la URL local, la línea APP_URL del plugin de Laravel y tres actualizaciones de recarga de módulos en caliente" />

Los registros se guardan en el directorio de estado de Yerd, en `site-processes/<site>/<name>.log`. Cuando
uno alcanza el tamaño de rotación de registros (10 MB por defecto), se mueve a
`<name>.log.1`, sustituyendo al anterior, y empieza un registro nuevo.

### Ajustes del sitio {#site-settings}

**Ajustes** en la cabecera de la tarjeta contiene los dos valores que un sitio puede cambiar:

<ThemedImage light="/images/site-process-settings-light.png" dark="/images/site-process-settings-dark.png" alt="El diálogo Ajustes de procesos: 'Detener tras inactividad (minutos)' mostrando 15 (predeterminado), y 'Despertar con enlaces compartidos y LAN' en Predeterminado (activado)" />

- **Detener tras inactividad** es el tiempo de inactividad del sitio en minutos. Déjalo vacío para
  seguir el valor predeterminado global.
- **Despertar con enlaces compartidos y LAN** decide si una petición a través de un enlace compartido o desde
  otro dispositivo puede iniciar procesos detenidos. Cuando está desactivado, esas peticiones se
  sirven sin iniciar nada, así que inicia tú los procesos antes de
  compartir el sitio.

### Valores predeterminados globales {#global-defaults}

**Ajustes → General → Procesos de sitios** fija los valores predeterminados que usa cada sitio salvo que
los cambie. Cada campo muestra su valor integrado hasta que lo cambias.

<ThemedImage light="/images/site-process-defaults-light.png" dark="/images/site-process-defaults-dark.png" alt="La tarjeta Procesos de sitios en los ajustes generales con todos los campos en su valor predeterminado: tiempo de inactividad 15 minutos, espera de petición 30 s, pausa tras fallo 10 s, límite de ejecución 600 s, comprobación de actividad 3 s, margen de parada 10 s, rotación de registros 10 MB, y Despertar con enlaces compartidos y LAN activado" />

| Ajuste | Predeterminado | Significado |
| --- | --- | --- |
| Tiempo de inactividad | 15 min | Cuánto tiempo puede pasar un sitio sin peticiones antes de que se detengan sus procesos bajo demanda. |
| Espera de petición | 30 s | Cuánto espera una petición que no es de página a que se inicien los procesos antes de recibir un `503`. |
| Pausa tras fallo | 10 s | Cuánto tiempo se muestra un fallo antes de que la siguiente petición lo vuelva a intentar. |
| Límite de ejecución | 600 s | Cuánto puede tardar un proceso de ejecución única antes de contar como fallido. |
| Comprobación de actividad | 3 s | Cuánto debe seguir en marcha un demonio sin otra comprobación de disponibilidad para contar como listo. |
| Margen de parada | 10 s | Segundos entre la señal de parada y la terminación forzada. |
| Rotación de registros | 10 MB | El tamaño a partir del cual se rota el registro de un proceso. |
| Despertar con enlaces compartidos y LAN | Activado | Si las peticiones compartidas y de la LAN pueden iniciar procesos. |

Los cambios se aplican a partir del siguiente inicio o parada; los procesos en ejecución no se reinician.

## Comprobaciones de disponibilidad {#readiness-checks}

Yerd solo sirve el sitio cuando todos los demonios están listos. Elige la comprobación que encaje con
lo que hace el comando:

| Comprobación | CLI | Listo cuando |
| --- | --- | --- |
| Predeterminada | `--ready default` | El proceso sigue en marcha tras la comprobación de actividad (3 segundos). Sirve para workers como Horizon. |
| Puerto | `--ready tcp:5173` | Algo acepta conexiones en ese puerto local. |
| Archivo | `--ready file:public/hot` | El archivo existe, relativo al directorio de trabajo. El plugin de Vite para Laravel escribe `public/hot` en cuanto el servidor de desarrollo está en marcha, lo que la convierte en la mejor comprobación para Vite. |
| Retardo | `--ready delay:5` | Han pasado esos segundos y el proceso sigue en marcha. |

## El entorno {#the-environment}

Cada comando se ejecuta como tu usuario, mediante tu shell de inicio de sesión, así que ve el mismo `PATH`
y las mismas variables que vería una terminal. Los shims propios de Yerd `php`, `composer`, `node`, `npm`
y las demás [herramientas](./tooling) van primero en el `PATH`, así que `php artisan`
usa la versión de PHP del sitio y `npm` usa la [versión de Node](./node) del sitio.
Los ajustes del [proxy de salida](./corporate-networks) también se transmiten.

Cada proceso se ejecuta en su propio grupo de procesos. Detenerlo envía la señal de parada a
todo el grupo, espera el margen de parada y luego mata lo que quede, así que los procesos
hijos como esbuild no se quedan colgados.

## Compartir procesos con tu equipo {#sharing-processes-with-your-team}

El [`.yerd.toml`](./project-file) de un proyecto puede declarar sus procesos para que
`yerd init` los configure para todos:

```toml
idle_timeout = 30

[[processes]]
name = "migrate"
command = "php artisan migrate --force"
kind = "run"

[[processes]]
name = "vite"
command = "npm run dev"
ready = { file = "public/hot" }

[[processes]]
name = "horizon"
command = "php artisan horizon"
```

Como son comandos que Yerd ejecutará en tu máquina, `yerd init` los muestra
todos completos y pregunta antes de importarlos. La app de escritorio pregunta
de la misma forma. Yerd recuerda exactamente lo que aprobaste; si los procesos del archivo
cambian más adelante, vuelve a preguntar. Si los rechazas, o ejecutas `yerd init` sin una
terminal, se aplica el resto del archivo y los procesos se omiten con una
advertencia. Consulta la [referencia del archivo de proyecto](../reference/project-file#processes)
para todas las claves.

## Desde la línea de comandos {#from-the-command-line}

Todo lo anterior está disponible mediante [`yerd processes`](../reference/cli/processes):

```sh
yerd processes list                       # every site's processes and state
yerd processes start acme-shop            # warm the site up now
yerd processes restart acme-shop horizon  # pick up code changes
yerd processes logs acme-shop vite -n 50  # last 50 lines
yerd processes settings acme-shop --idle-timeout 60
yerd processes defaults --idle-minutes 30
```
