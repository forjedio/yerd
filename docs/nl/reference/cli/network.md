# Netwerk {#network}

`yerd network proxy` regelt de uitgaande HTTP-proxy die Yerd gebruikt voor zijn
eigen downloads, updatecontroles en de tools die het draait. Zie de
[gids Uitgaande proxy](/nl/guide/corporate-networks) voor hoe detectie, de
bypasslijst en inloggegevens werken.

## Commando's {#commands}

| Commando | Beschrijving |
| --- | --- |
| `yerd network proxy status` | De modus tonen, de gebruikte proxy (wachtwoord verborgen) en waar die vandaan komt, plus de bypasslijst. |
| `yerd network proxy set <URL> [--https <URL>] [--no-proxy <HOSTS>]` | Een handmatige proxy gebruiken. HTTPS gebruikt dezelfde proxy, tenzij je `--https` opgeeft. `--no-proxy` neemt een kommagescheiden lijst en vervangt je bypassvermeldingen. |
| `yerd network proxy system` | De proxy automatisch detecteren (de standaard). Opgeslagen handmatige URL's blijven bewaard. |
| `yerd network proxy off` | Direct verbinden en proxy-omgevingsvariabelen negeren. Opgeslagen handmatige URL's blijven bewaard. |
| `yerd network proxy test` | De proxy opnieuw detecteren (ook via je login-shell) en `https://files.yerd.app/latest.json` erdoorheen ophalen. Sluit af met `1` bij een fout. |

Alle commando's accepteren `--json`, dat het antwoord van de daemon als JSON print.

## Voorbeelden {#examples}

```sh
yerd network proxy set http://proxy.corp:3128 --no-proxy corp.com,10.0.0.0/8
yerd network proxy set http://alice:s3cret@proxy.corp:3128
yerd network proxy set http://127.0.0.1:3128      # a local px or cntlm
yerd network proxy status
yerd network proxy test
```

`URL` is `http://` of `https://`, met een optionele `user:password@` en poort.
Het schema is standaard `http` en de poort 80 of 443. Paden, query's en
SOCKS-URL's worden geweigerd.
