---
description: Importa los ajustes de cada sitio de Laravel Herd, Laravel Valet, Lerd, Flock y EnvKit a un .yerd.toml, de proyecto en proyecto o todos los sitios a la vez, sin cambiar la otra herramienta.
---

# Importar desde otras herramientas {#importing-from-other-tools}

¿Vienes de [Laravel Herd](https://herd.laravel.com), [Laravel Valet](https://laravel.com/docs/valet),
[Lerd](https://github.com/lerd-env/lerd), Flock o EnvKit?
Yerd lee los ajustes que esas herramientas guardan para cada proyecto (su versión de
PHP, HTTPS, dominios adicionales, servicios y, cuando se corresponden sin ambigüedad, sus procesos),
los escribe en el [`.yerd.toml`](./project-file) del proyecto y luego aplica ese archivo. Los
archivos de la otra herramienta solo se leen: Yerd nunca la modifica, la detiene ni la desinstala,
así que puedes mantenerla instalada mientras pruebas Yerd y volver a ella cuando quieras.

Hay dos formas de hacerlo:

- **De proyecto en proyecto**, desde el diálogo de enlazar, el menú ··· de un sitio o `yerd init`.
- **Todo lo que conoce una herramienta**, con el botón **Importar desde…** de la página **Sitios** o
  `yerd migrate <herd|valet|lerd|flock>`. Esto estaciona las carpetas estacionadas de la herramienta,
  enlaza sus sitios, escribe los ajustes de cada proyecto y vuelve a crear sus proxies.

En ambos casos ves primero una vista previa, y no se escribe nada hasta que la aceptas.

::: tip Importa antes de desinstalar
Ejecuta la importación mientras los archivos de la otra herramienta sigan en el disco. Detener la
herramienta (consulta [Cambiar a Yerd](./switching-to-yerd)) no es problema; borrar su carpeta de
ajustes, sí.
:::

## Qué lee la importación de cada herramienta {#what-each-tool-s-import-reads}

| Herramienta | Por proyecto | En toda la máquina (importación masiva) |
| --- | --- | --- |
| Laravel Herd (macOS) | `herd.yml`, `.valetrc`, `.valetphprc` | La carpeta Valet de Herd: `config.json` (TLD y carpetas estacionadas), sus enlaces de `Sites`, `Certificates`, y los marcadores de PHP aislado y de proxy en `Nginx` |
| Laravel Valet (macOS) | `.valetrc`, `.valetphprc` | `~/.config/valet`: `config.json` (TLD y carpetas estacionadas), sus enlaces de `Sites`, `Certificates`, y los marcadores de PHP aislado y de proxy en `Nginx` |
| Lerd | `.lerd.yaml` con `.lerd.local.yaml` encima, `.php-version` | `config.yaml` (TLD y carpetas estacionadas) y `sites.yaml` (sitios enlazados) |
| Flock | `.flockrc` en la carpeta y sus carpetas superiores | `config.json` (TLD, carpetas estacionadas, sitios y proxies) |
| EnvKit | `envkit.json` con `envkit.local.json` encima | No se lee: EnvKit se importa de proyecto en proyecto |

Yerd encuentra esos archivos donde cada herramienta los guarda por defecto. Los de Lerd respetan
`XDG_CONFIG_HOME` y `XDG_DATA_HOME`, y los de Flock respetan `FLOCK_HOME`, tal como los ve el demonio
de Yerd.

`.valetrc` y `.valetphprc` cuentan para Herd solo cuando Herd conoce la carpeta (un enlace, una
carpeta estacionada o un `herd.yml`); si no, cuentan para Valet. Los registros de máquina de Herd y
de Valet, y por tanto su importación masiva (**Importar desde…** y `yerd migrate`), solo se leen en
macOS. Encontrar un único proyecto a partir de `herd.yml`, `.valetrc` o `.valetphprc` funciona en
cualquier sistema operativo.

### Qué se traslada y qué no {#what-maps-and-what-doesn-t}

Se mantiene la precedencia propia de cada herramienta. En Herd, una versión de PHP aislada tiene
prioridad sobre `herd.yml`, que a su vez la tiene sobre `.valetphprc` y `.valetrc`. En Valet, una
versión de PHP aislada tiene prioridad sobre `.valetphprc`, que a su vez la tiene sobre `.valetrc`.
En Lerd,
`.lerd.yaml` tiene prioridad sobre `.php-version`, que a su vez la tiene sobre `sites.yaml`. Los
dominios pierden el TLD de la otra herramienta y se convierten en [dominios
adicionales](./sites) de Yerd, así que `admin.shop.test` pasa a ser `admin.shop`.

| Herramienta | Se importa | Aparece como no importado |
| --- | --- | --- |
| Herd | Nombre del sitio, PHP, HTTPS, alias y enlaces adicionales, servicios de `herd.yml` | `integrations`, `workspaces`, `app_server` y otras claves de `herd.yml` sin equivalente en Yerd |
| Valet | Nombre del sitio, PHP, HTTPS, enlaces adicionales | Un `LocalValetDriver.php` personalizado |
| Lerd | PHP, Node, HTTPS, dominios, servicios, workers de Laravel `queue`, `schedule` y `horizon`, workers personalizados | Definiciones de servicios personalizados, workers `reverb` y `stripe`, `public_dir`, ajustes de FrankenPHP y de contenedores, `db` (no se crean bases de datos) |
| Flock | PHP, Node, HTTPS, alias y subdominios | Tipos de sitio que no son PHP, `server`, `worker`, `reverb`, `root` |
| EnvKit | PHP, extensiones, dominio y alias, motores de bases de datos como servicios, procesos, el programador de tareas, workers de colas | Valores de `php.ini`, `tasks`, `hooks`, `web_server`, las propias bases de datos, argumentos de cola no seguros |

Cada ajuste que no se importa aparece con su motivo, así que nada desaparece sin avisar. Un
`.nvmrc` o `.node-version` en el proyecto siempre tiene prioridad sobre una versión de Node de otra
herramienta, porque Yerd lee esos archivos por su cuenta.

::: info Un `.yerd.toml` existente siempre tiene prioridad
A una carpeta que ya tiene un `.yerd.toml` nunca se le ofrece una importación. Edita o borra antes
el archivo si quieres reemplazarlo. Una importación masiva aplica en su lugar el archivo existente
tal como está.
:::

## De proyecto en proyecto {#one-project-at-a-time}

### En la app de escritorio {#in-the-desktop-app}

Abre **Nuevo sitio** → **Carpeta existente** (o **Enlazar sitio** en la paleta de comandos) y elige
el proyecto. Cuando otra herramienta tiene ajustes para él, un aviso lo indica, con un interruptor
**Importarlos** activado por defecto. **Ver qué se importa** abre la vista previa: el `.yerd.toml`
que Yerd escribirá y los ajustes que deja fuera. Cuando más de una herramienta conoce la carpeta,
elige primero una. Si desactivas el interruptor, la carpeta se enlaza de la forma habitual.

<ThemedImage light="/images/site-link-import-light.webp" dark="/images/site-link-import-dark.webp" alt="El diálogo de enlazar con un aviso que indica que la carpeta tiene ajustes de Herd, el interruptor Importarlos activado y la vista previa del .yerd.toml que escribirá" />

Un sitio que Yerd ya sirve (una carpeta estacionada, por ejemplo) muestra una pequeña etiqueta
**Importar** en la lista cuando otra herramienta tiene ajustes para él. Su menú ··· ofrece entonces
**Importar ajustes de {tool}…**, que abre la misma vista previa y escribe y aplica el archivo cuando
aceptas.

<ThemedImage light="/images/site-import-settings-light.webp" dark="/images/site-import-settings-dark.webp" alt="El diálogo Importar ajustes de un sitio, con el .yerd.toml traducido desde Lerd y los ajustes que no se importan" />

Después de estacionar una carpeta, un aviso te dice cuántos de sus proyectos conocen otras
herramientas, y ofrece la importación masiva cuando se encontró la configuración de esa herramienta
en esta máquina.

### Desde la terminal {#from-the-terminal}

En una carpeta sin `.yerd.toml`, [`yerd init`](../reference/cli/init) ofrece la importación antes de
su asistente:

```sh
cd ~/code/shop
yerd init
```

Imprime el archivo que escribiría y los ajustes que deja fuera, y luego pregunta. Si respondes que
no, se inicia el asistente habitual. `yerd link` y `yerd park` imprimen una pista de una línea
cuando la carpeta tiene ajustes de otra herramienta.

## Todos los sitios a la vez {#every-site-at-once}

**Importar desde…** en la página **Sitios**, o `yerd migrate`, importa todos los sitios que la
herramienta conoce en esta máquina. Herd y Valet solo se ofrecen en macOS.

```sh
yerd migrate lerd
```

Primero ves el plan:

- **Carpetas estacionadas** que Yerd estacionará (o que ya estaciona).
- **Sitios**, cada uno con lo que le ocurre: enlazado, ya es un sitio o servido desde su carpeta
  estacionada, y si se escribe un `.yerd.toml` o se aplica el que ya hay en la carpeta.
- **Proxies**, recreados como [proxies inversos](./proxies) de Yerd, con HTTPS cuando la herramienta
  lo tenía.
- **Conflictos**, como un nombre que ya usa otro sitio de Yerd. Esos sitios se omiten con un aviso;
  todo lo demás se importa igualmente.

<ThemedImage light="/images/sites-bulk-import-light.webp" dark="/images/sites-bulk-import-dark.webp" alt="El diálogo Importar desde otra herramienta con la carpeta estacionada de Lerd, sus sitios con lo que le ocurre a cada uno, un proxy y el interruptor de procesos" />

No cambia nada hasta que confirmas. Sin una terminal, `yerd migrate` solo imprime el plan; añade
`--yes` para importar sin preguntar. `--json` imprime el plan, o el resultado del trabajo con
`--yes`. Consulta la [referencia del comando](../reference/cli/sites#yerd-migrate).

## Los procesos necesitan tu permiso {#processes-need-your-permission}

Algunos ajustes se convierten en [procesos de sitio](./site-processes), como el worker de colas de
Lerd o el programador de tareas de EnvKit. Yerd ejecuta esos comandos como tú, así que solo se
importan cuando los permites, igual que con un `.yerd.toml` versionado:

- Para un solo proyecto, el diálogo de aprobación de procesos lista cada comando antes de escribir
  nada.
- Para una importación masiva, un único interruptor **Permitir estos procesos** (desactivado por
  defecto) cubre los sitios que los declaran. La CLI pregunta una vez, y la respuesta por defecto
  es no.
- `yerd migrate --yes` nunca permite procesos; el resto de cada sitio se importa igualmente.

Los comandos como los `custom_workers` de Lerd y los `processes` de EnvKit se copian tal como están
escritos. Ninguno se ejecuta hasta que lo apruebes en la solicitud de confianza de procesos.

## Consulta también {#see-also}

- [Cambiar a Yerd](./switching-to-yerd): detén la otra herramienta y cede los puertos a Yerd
- [Archivo de proyecto](./project-file): qué contiene `.yerd.toml` y cómo se mantiene sincronizado
- [Sitios](./sites): sitios estacionados y enlazados
- [`yerd init`](../reference/cli/init) y [`yerd migrate`](../reference/cli/sites#yerd-migrate)
