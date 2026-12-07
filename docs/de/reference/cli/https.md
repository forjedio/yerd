# HTTPS {#https}

`secure` macht aus einer geparkten Site einen verknüpften Eintrag und liefert sie über HTTPS mit der lokalen Zertifizierungsstelle aus; `unsecure` beendet die Auslieferung über HTTPS. Siehe [HTTPS und Zertifikate](../../guide/https).

| Befehl | Beschreibung | Beispiel |
| --- | --- | --- |
| `yerd secure <NAME>` | Eine Site über HTTPS ausliefern (macht aus einer geparkten Site einen verknüpften Eintrag). | `yerd secure blog` |
| `yerd unsecure <NAME>` | Eine Site nicht mehr über HTTPS ausliefern. | `yerd unsecure blog` |

```sh
yerd secure blog      # https://blog.test is now served with a trusted cert
yerd unsecure blog    # back to http only
```

::: tip Tipp
Damit der Browser dem Zertifikat vertraut, muss die lokale CA im Zertifikatsspeicher deines Betriebssystems installiert sein. Führe einmal `sudo yerd elevate trust` aus (siehe [Rechteerhöhung](./elevation)).
:::
