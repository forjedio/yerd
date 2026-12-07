# HTTPS {#https}

`secure` promeut un site parqué en entrée liée et le sert en HTTPS grâce à l'autorité de certification locale ; `unsecure` arrête de le servir en HTTPS. Voir [HTTPS et certificats](../../guide/https).

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd secure <NAME>` | Servir un site en HTTPS (promeut un site parqué en entrée liée). | `yerd secure blog` |
| `yerd unsecure <NAME>` | Arrêter de servir un site en HTTPS. | `yerd unsecure blog` |

```sh
yerd secure blog      # https://blog.test is now served with a trusted cert
yerd unsecure blog    # back to http only
```

::: tip Astuce
Pour que le navigateur fasse confiance au certificat, l'autorité de certification locale doit être installée dans le magasin de confiance de votre système. Exécutez `sudo yerd elevate trust` une fois (voir [Élévation](./elevation)).
:::
