# Correo {#mail}

Los comandos `yerd mail` inspeccionan los correos capturados por el servidor SMTP
de captura de correo integrado en Yerd. El servidor se ejecuta dentro del
[demonio `yerdd`](../../guide/daemon), activado por defecto en `127.0.0.1:2525`;
apunta el mailer de una aplicación a él y cada mensaje que envíe se guarda
localmente para que lo inspecciones. La [guía de captura de
correo](../../guide/mail) cubre el modelo y cómo conectar una aplicación; esta
página es la referencia de comandos.

::: info El correo capturado es solo local
El servidor de captura es un sumidero, no un relé: nunca se reenvía nada. El
correo guardado se puede seguir listando y borrando aunque la captura esté
desactivada, así que estos comandos funcionan tanto si el listener está enlazado
en ese momento como si no.
:::

## Comandos {#commands}

| Comando | Descripción |
| --- | --- |
| `yerd mail list` | Lista los correos capturados (los más recientes primero). |
| `yerd mail show <ID>` | Muestra los encabezados y el cuerpo de un correo capturado. |
| `yerd mail clear` | Borra todos los correos capturados. |

```sh
yerd mail list
yerd mail show 000003
yerd mail clear
```

## `yerd mail list` {#yerd-mail-list}

Imprime una tabla separada por tabuladores con todos los correos capturados, **los
más recientes primero**, con tres columnas: `ID`, `FROM` y `SUBJECT`.

```sh
yerd mail list
# ID      FROM                        SUBJECT
# 000003  Example <hi@example.com>    Password Reset
# 000002  shop@acme.test              Your order shipped
# 000001  no-reply@acme.test          Welcome
```

- El `ID` es un contador monótono rellenado con ceros (la raíz del nombre del
  archivo `<id>.eml` en disco). Los ids nunca se reutilizan, ni siquiera después
  de `clear`, así que un id siempre se refiere al mismo mensaje mientras se
  conserve.
- Un mensaje sin asunto se muestra como `(sin asunto)`.
- Los tabuladores, retornos de carro y saltos de línea dentro de un encabezado se
  convierten en espacios, para que un encabezado plegado o de varias líneas no
  rompa la tabla.
- Cuando no se ha capturado nada, el comando imprime `no hay correos capturados`.

## `yerd mail show <ID>` {#yerd-mail-show-id}

Muestra un correo capturado por su id. El `<ID>` es el valor de la columna `ID`
de `yerd mail list`.

```sh
yerd mail show 000003
# From:    Example <hi@example.com>
# To:      you@app.test
# Subject: Password Reset
#
# Your OTP is 416063.
```

La salida son los encabezados `De:`, `Para:` y `Asunto:`, una línea en blanco y
después el **cuerpo de texto** decodificado del mensaje. Los cuerpos ya vienen
decodificados de MIME (se gestionan el charset y la codificación de
transferencia).

| Contenido del mensaje | Lo que imprime `show` |
| --- | --- |
| Tiene un cuerpo de texto plano | El cuerpo de texto decodificado. |
| Solo HTML (sin parte de texto) | `(mensaje solo HTML - ábrelo en el visor de la interfaz gráfica)` |
| Ningún cuerpo | `(mensaje vacío)` |

::: tip Los cuerpos HTML se muestran en la aplicación de escritorio
La CLI no vuelca HTML sin procesar a propósito. Para leer un mensaje solo HTML,
con sus imágenes en línea y todo, ábrelo en la vista **Correo** de la [aplicación
de escritorio](../../guide/desktop-app), que lo muestra en un visor aislado.
:::

## `yerd mail clear` {#yerd-mail-clear}

Borra **todos** los correos capturados e imprime `ok`.

```sh
yerd mail clear
```

Esto elimina todos los archivos `.eml` guardados. El contador de ids **no** se
reinicia, así que una captura posterior nunca reutiliza el id de un mensaje
borrado.

::: warning No se pueden borrar mensajes sueltos desde la CLI
`yerd mail clear` es todo o nada. Para eliminar mensajes individuales, usa la
vista **Correo** de la [aplicación de escritorio](../../guide/desktop-app).
:::

## Salida JSON {#json-output}

Todos los comandos aceptan la opción global `--json` para obtener una salida
legible por máquinas:

```sh
yerd mail list --json          # {"type":"mails","mails":[ ... ]}
yerd mail show 000003 --json   # {"type":"mail","mail":{ ... }}
```

`yerd mail list --json` imprime el sobre de respuesta IPC
`{"type":"mails","mails":[ ... ]}`, donde cada elemento de `mails` son los
metadatos de un correo capturado (`id`, `from`, `to`, `subject`, `date_epoch`,
`read`). `yerd mail show <id> --json` imprime `{"type":"mail","mail":{ ... }}`,
donde `mail` es el mensaje completo decodificado, con todos los `headers`, tanto
`html_body` como `text_body` (los que tenga el mensaje) y `attachments` cuando el
mensaje tiene partes de archivo que no van en línea (se omite si está vacío).
`date_epoch` es el `Date:` del mensaje en segundos de época Unix, o `0` cuando
falta o no se puede interpretar.

## Consulta también {#see-also}

- [Guía de captura de correo](../../guide/mail): qué es la captura y cómo apuntar una aplicación a ella
- [Referencia de configuración](../configuration): la tabla `[mail]` (`enabled`, `port`)
- [yerd-mail](/developer/crates/yerd-mail): el crate que hay detrás de estos comandos
