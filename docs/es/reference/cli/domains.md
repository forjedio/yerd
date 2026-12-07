# Dominios {#domains}

Cada sitio responde en su **ápex** `{name}.test` de forma predeterminada. Los comandos
`yerd domain` permiten que un sitio tenga **varios** dominios, use **subdominios** y
**comodines**, y **cambie** cuál es el dominio principal, sin renombrar el
sitio.

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd domain list` | Lista los dominios efectivos de cada sitio (con el principal marcado). | `yerd domain list` |
| `yerd domain list <SITE>` | Lista los dominios de un sitio. | `yerd domain list blog` |
| `yerd domain add <SITE> <FQDN>` | Añade un host exacto o un comodín de una sola etiqueta. | `yerd domain add blog corp.test` |
| `yerd domain remove <SITE> <FQDN>` | Quita un dominio (un sitio debe conservar un dominio exacto). | `yerd domain remove blog blog.test` |
| `yerd domain primary <SITE> <FQDN>` | Define el dominio canónico (se añade si no existe; debe ser exacto). | `yerd domain primary blog corp.test` |
| `yerd domain reset <SITE>` | Devuelve un sitio a su dominio predeterminado, solo el ápex. | `yerd domain reset blog` |

`<SITE>` en `add`, `remove`, `primary` y `reset` también puede nombrar un
[proxy](./proxies) de host completo: un proxy admite dominios adicionales, subdominios y comodines
exactamente igual que un sitio. `yerd domain list` sigue siendo solo para sitios: los dominios de un proxy
los muestra [`yerd proxy list`](./proxies).

```sh
# Give one app several apex domains (multi-tenant: all served from one project)
yerd domain add app acme.test
yerd domain add app globex.test

# A single-label wildcard: every foo.test subdomain (one level) routes to blog
yerd domain add blog '*.blog.test'

# Point a specific subdomain at a *different* site (exact beats wildcard)
yerd link api ~/code/api
yerd domain add api api.blog.test

# Move a site to a new primary domain and drop the old apex
yerd domain add blog corp.test
yerd domain primary blog corp.test
yerd domain remove blog blog.test

# A whole-host proxy takes domains too - pass its name where a site name goes
yerd proxy add account-dev http://127.0.0.1:48087
yerd domain add account-dev custom-domain.test
yerd domain add account-dev '*.account-dev.test'
```

`domain list` marca el dominio principal de cada sitio y añade
`[ápex ocultado por <site>]` a un sitio cuya etiqueta ápex reclama otro
sitio: la misma condición que doctor informa en su comprobación `DomainShadowed`. Con
`--json`, cada sitio es `{name, primary, domains, apex_shadowed_by}`.

## Cómo funciona la resolución {#how-resolution-works}

Para un host entrante, yerd prueba primero una coincidencia de dominio **exacta** y luego un
**comodín de una sola etiqueta** (el host con su etiqueta más a la izquierda sustituida por `*`).
La coincidencia exacta siempre gana.

- `*.blog.test` coincide exactamente con una etiqueta: `api.blog.test`, no
  `x.api.blog.test`. Para enrutar un nivel más profundo, registra también ese comodín:
  `yerd domain add deep '*.api.blog.test'`.
- `blog.test` y `*.blog.test` pueden pertenecer a sitios **distintos**.
- Un dominio solo puede reclamarlo un sitio o proxy; añadir un dominio que ya tiene otro
  falla con un error "ya enruta a".

::: warning Los subdominios ahora son explícitos
Las versiones anteriores enrutaban **todos** los subdominios de un sitio (`anything.blog.test`) a
ese sitio automáticamente. Ese comodín implícito se ha **eliminado**: un sitio
responde solo en su ápex hasta que añades dominios. Si dependías de los subdominios
(p. ej. WordPress multisitio en modo subdominio), vuelve a activarlos de forma explícita:

```sh
yerd domain add blog '*.blog.test'
```
:::

::: details Validación en el cliente
`domain add/remove/primary` validan el nombre del sitio y la forma del dominio
en el cliente (ASCII `[a-z0-9.*-]`, `*` solo como etiqueta más a la izquierda) antes de
conectar: un dominio mal formado falla con un error de uso y el código de salida `2`. El
demonio valida que el dominio esté bajo el TLD configurado.
:::
