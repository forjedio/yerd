# HTTPS {#https}

`secure` convierte un sitio estacionado en una entrada enlazada y lo sirve por HTTPS con la autoridad de certificación local; `unsecure` deja de servirlo por HTTPS. Consulta [HTTPS y certificados](../../guide/https).

| Comando | Descripción | Ejemplo |
| --- | --- | --- |
| `yerd secure <NAME>` | Sirve un sitio por HTTPS (convierte un sitio estacionado en una entrada enlazada). | `yerd secure blog` |
| `yerd unsecure <NAME>` | Deja de servir un sitio por HTTPS. | `yerd unsecure blog` |

```sh
yerd secure blog      # https://blog.test is now served with a trusted cert
yerd unsecure blog    # back to http only
```

::: tip Consejo
Para que el navegador confíe en el certificado, la CA local debe estar instalada en el almacén de confianza de tu sistema operativo. Ejecuta `sudo yerd elevate trust` una vez (consulta [Elevación](./elevation)).
:::
