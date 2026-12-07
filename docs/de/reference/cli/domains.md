# Domains {#domains}

Jede Site antwortet standardmäßig auf ihrer **Apex-Domain** `{name}.test`. Mit
den Befehlen `yerd domain` kann eine Site **mehrere** Domains tragen,
**Subdomains** und **Wildcards** nutzen und **ändern**, welche Domain primär
ist, ohne die Site umzubenennen.

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd domain list` | Die wirksamen Domains aller Sites auflisten (die primäre ist markiert). | `yerd domain list` |
| `yerd domain list <SITE>` | Die Domains einer Site auflisten. | `yerd domain list blog` |
| `yerd domain add <SITE> <FQDN>` | Einen exakten Host oder eine Wildcard für eine Ebene hinzufügen. | `yerd domain add blog corp.test` |
| `yerd domain remove <SITE> <FQDN>` | Eine Domain entfernen (eine Site muss eine exakte Domain behalten). | `yerd domain remove blog blog.test` |
| `yerd domain primary <SITE> <FQDN>` | Die kanonische Domain festlegen (wird hinzugefügt, falls sie fehlt; muss exakt sein). | `yerd domain primary blog corp.test` |
| `yerd domain reset <SITE>` | Eine Site auf ihre Standarddomain zurücksetzen, nur die Apex-Domain. | `yerd domain reset blog` |

`<SITE>` kann bei `add`, `remove`, `primary` und `reset` auch einen
[Host-Proxy](./proxies) benennen: Ein Proxy trägt zusätzliche
Domains, Subdomains und Wildcards genau wie eine Site. `yerd domain list` zeigt
weiterhin nur Sites; die Domains eines Proxys zeigt
[`yerd proxy list`](./proxies).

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

`domain list` markiert die primäre Domain jeder Site und hängt
`[Apex verdeckt durch <site>]` an eine Site an, deren Apex-Label von einer
anderen Site beansprucht wird: dieselbe Bedingung, die doctor mit seiner
Prüfung `DomainShadowed` meldet. Mit `--json` ist jede Site
`{name, primary, domains, apex_shadowed_by}`.

## Wie die Auflösung funktioniert {#how-resolution-works}

Für einen eingehenden Host versucht yerd zuerst einen **exakten**
Domain-Treffer, dann eine **Wildcard für eine Ebene** (der Host, dessen am
weitesten links stehendes Label durch `*` ersetzt ist). Exakt gewinnt immer.

- `*.blog.test` passt auf genau ein Label: `api.blog.test`, nicht
  `x.api.blog.test`. Um eine tiefere Ebene zu routen, registriere auch diese
  Wildcard: `yerd domain add deep '*.api.blog.test'`.
- `blog.test` und `*.blog.test` können zu **verschiedenen** Sites gehören.
- Eine Domain kann nur von einer Site oder einem Proxy beansprucht werden; das
  Hinzufügen einer Domain, die bereits ein anderer hält, schlägt mit einem
  Fehler „leitet bereits zu … weiter“ fehl.

::: warning Subdomains sind jetzt explizit
Frühere Versionen leiteten **jede** Subdomain einer Site (`anything.blog.test`)
automatisch an diese Site. Dieses implizite Catch-all wurde **entfernt**: Eine
Site antwortet nur auf ihrer Apex-Domain, bis du Domains hinzufügst. Wenn du dich
auf Subdomains verlassen hast (z. B. WordPress-Multisite im Subdomain-Modus),
aktiviere sie ausdrücklich wieder:

```sh
yerd domain add blog '*.blog.test'
```
:::

::: details Validierung auf Client-Seite
`domain add/remove/primary` prüfen den Site-Namen und die Form der Domain auf
Client-Seite (ASCII `[a-z0-9.*-]`, `*` nur als am weitesten links stehendes
Label), bevor sie sich verbinden: Eine fehlerhafte Domain schlägt mit einem
Bedienfehler und Exit-Code `2` fehl. Der Daemon prüft, dass die Domain unter der
konfigurierten TLD liegt.
:::
