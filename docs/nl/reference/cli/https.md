# HTTPS {#https}

`secure` maakt van een geparkeerde site een gekoppelde site en serveert die via HTTPS met de lokale certificaatautoriteit; `unsecure` stopt met het serveren via HTTPS. Zie [HTTPS en certificaten](../../guide/https).

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd secure <NAME>` | Een site via HTTPS serveren (maakt van een geparkeerde site een gekoppelde site). | `yerd secure blog` |
| `yerd unsecure <NAME>` | Stoppen met het serveren van een site via HTTPS. | `yerd unsecure blog` |

```sh
yerd secure blog      # https://blog.test is now served with a trusted cert
yerd unsecure blog    # back to http only
```

::: tip Tip
Je browser vertrouwt het certificaat alleen als de lokale CA in de trust store van je besturingssysteem staat. Voer daarvoor eenmalig `sudo yerd elevate trust` uit (zie [Verhoging](./elevation)).
:::
