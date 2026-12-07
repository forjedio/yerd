# Domeinen {#domains}

Elke site reageert standaard op zijn **apex-domein** `{name}.test`. Met de
commando's `yerd domain` kan een site **meerdere** domeinen hebben,
**subdomeinen** en **wildcards** gebruiken, en kun je **wijzigen** welk domein
primair is, zonder de site te hernoemen.

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd domain list` | De effectieve domeinen van elke site tonen (primair gemarkeerd). | `yerd domain list` |
| `yerd domain list <SITE>` | De domeinen van één site tonen. | `yerd domain list blog` |
| `yerd domain add <SITE> <FQDN>` | Een exacte host of een wildcard van één label toevoegen. | `yerd domain add blog corp.test` |
| `yerd domain remove <SITE> <FQDN>` | Een domein verwijderen (een site moet één exact domein houden). | `yerd domain remove blog blog.test` |
| `yerd domain primary <SITE> <FQDN>` | Het canonieke domein instellen (wordt toegevoegd als het ontbreekt; moet exact zijn). | `yerd domain primary blog corp.test` |
| `yerd domain reset <SITE>` | Een site terugzetten naar alleen het standaard apex-domein. | `yerd domain reset blog` |

`<SITE>` in `add`, `remove`, `primary` en `reset` kan ook een [hostproxy](./proxies) aanduiden: een
proxy krijgt extra domeinen, subdomeinen en wildcards precies zoals een site. `yerd domain list`
toont alleen sites; de domeinen van een proxy zie je met [`yerd proxy list`](./proxies).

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

`domain list` markeert het primaire domein van elke site en voegt
`[apex overschaduwd door <site>]` toe aan een site waarvan het apex-label door
een andere site wordt geclaimd, dezelfde situatie die doctor meldt met de check
`DomainShadowed`. Met `--json` is elke site `{name, primary, domains, apex_shadowed_by}`.

## Hoe resolutie werkt {#how-resolution-works}

Voor een binnenkomende host probeert yerd eerst een **exacte** domeinmatch, en
daarna een **wildcard van één label** (de host met het meest linkse label
vervangen door `*`). Exact wint altijd.

- `*.blog.test` matcht precies één label: `api.blog.test`, niet
  `x.api.blog.test`. Wil je een dieper niveau routeren, registreer dan ook die
  wildcard: `yerd domain add deep '*.api.blog.test'`.
- `blog.test` en `*.blog.test` kunnen bij **verschillende** sites horen.
- Een domein kan maar door één site of proxy worden geclaimd; een domein
  toevoegen dat een ander al heeft, mislukt met de fout "verwijst al naar".

::: warning Subdomeinen zijn nu expliciet
Eerdere versies stuurden **elk** subdomein van een site (`anything.blog.test`)
automatisch naar die site. Die impliciete catch-all is **verwijderd**: een site
reageert alleen op zijn apex-domein totdat je domeinen toevoegt. Vertrouwde je op
subdomeinen (bijvoorbeeld WordPress multisite in subdomeinmodus), zet ze dan
expliciet weer aan:

```sh
yerd domain add blog '*.blog.test'
```
:::

::: details Validatie aan de clientkant
`domain add/remove/primary` valideren de sitenaam en de vorm van het domein aan
de clientkant (ASCII `[a-z0-9.*-]`, `*` alleen als meest linkse label) voordat
ze verbinding maken; een misvormd domein faalt met een gebruiksfout en exitcode
`2`. De daemon controleert of het domein onder de ingestelde TLD valt.
:::
