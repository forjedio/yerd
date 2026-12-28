# Uitgaande proxy {#outbound-proxy}

Op een bedrijfsnetwerk moet internetverkeer vaak via een HTTP-proxy lopen. Yerd
doet zelf uitgaande requests (PHP, Node, pnpm, Bun, Composer, service-engines,
cloudflared, ngrok en zrok downloaden, op updates controleren, sites aanmaken)
en kan die allemaal via een proxy sturen.

## Modi {#modes}

| Modus | Wat Yerd doet |
| --- | --- |
| **Systeem** (standaard) | Detecteert de proxy automatisch (zie hieronder). |
| **Handmatig** | Gebruikt de proxy-URL's die je invult. |
| **Uit** | Maakt direct verbinding en negeert alle proxy-omgevingsvariabelen. |

Wissel van modus via **Instellingen ▸ Netwerk** in de desktop-app, of met de
CLI:

```sh
yerd network proxy status                          # mode, proxy in use, where it came from
yerd network proxy set http://proxy.corp:3128      # manual proxy for HTTP and HTTPS
yerd network proxy set http://a:3128 --https http://b:3129 --no-proxy corp.com,10.0.0.0/8
yerd network proxy system                          # back to automatic detection
yerd network proxy off                             # direct connections only
yerd network proxy test                            # fetch Yerd's release manifest through the proxy
```

## Hoe de modus Systeem de proxy detecteert {#how-system-mode-detects-the-proxy}

Yerd controleert deze bronnen op volgorde en gebruikt de eerste die een proxy
opgeeft:

1. **De eigen omgeving van de daemon**: `http_proxy`, `https_proxy`, `all_proxy`
   en `no_proxy`, in kleine letters of hoofdletters (kleine letters winnen).
   `all_proxy` vult alleen een schema in dat nergens anders is ingesteld.
2. **De instellingen van het besturingssysteem**: op macOS **Systeeminstellingen ▸
   Netwerk ▸ Proxy's** (Webproxy en Beveiligde webproxy, plus de lijst met
   uitzonderingen), of op Linux de proxy-instellingen van GNOME
   (`gsettings org.gnome.system.proxy`).
3. **Je loginshell**: de `*_proxy`-variabelen die de opstartbestanden van je
   shell exporteren (`~/.zshrc`, `~/.bashrc`, `~/.config/fish/config.fish`, ...).

De bron die gewonnen heeft, zie je in `yerd network proxy status` en in de kaart
Netwerk, bijvoorbeeld `http://proxy.corp:8080 (macOS System Settings)`.

De omgeving en de OS-instellingen worden hooguit eens per minuut opnieuw
gelezen, dus een VPN die de systeemproxy omzet, wordt binnen ongeveer een minuut
opgepikt. Je loginshell wordt alleen gelezen als Yerd start, als je de
netwerkinstellingen opslaat en als je een verbindingstest uitvoert.

::: tip Proxy-exports in je shell gewijzigd?
Druk na het aanpassen van de proxyvariabelen in de opstartbestanden van je shell
op **Verbinding testen** in de kaart Netwerk (of voer `yerd network proxy test`
uit), of herstart Yerd, zodat ze opnieuw worden ingelezen.
:::

KDE-proxy-instellingen worden niet gelezen; stel de proxy in dat geval handmatig in.

## Wat via de proxy loopt {#what-goes-through-the-proxy}

- Elke download en updatecontrole van de daemon: PHP (inclusief legacy-builds en
  extensies), Node, pnpm, Bun, Composer, service-engines (inclusief MongoDB en
  `mongosh` van de eigen servers en feeds van MongoDB, en ClickHouse uit de
  GitHub-releases: `api.github.com`, `github.com` en
  `release-assets.githubusercontent.com`, en Elasticsearch van Elastic:
  `artifacts-api.elastic.co` en `artifacts.elastic.co`), cloudflared, ngrok, zrok,
  de lijst met WordPress-versies, de self-update van Yerd zelf en de
  Cloudflare-API-calls achter benoemde tunnels.
- De tools die de daemon uitvoert bij het aanmaken van sites of het installeren
  van tools: Composer, de Laravel-installer, WP-CLI, npm, pnpm, Bun en git
  krijgen `HTTP_PROXY`, `HTTPS_PROXY`, `NO_PROXY` (in beide schrijfwijzen) en
  `NODE_USE_ENV_PROXY=1`.
- De commando's in de bin-map van Yerd (`php`, `composer`, `laravel`, `wp`,
  `node`, `npm`, `npx`, `pnpm`, `pnpx`, `bun`, `bunx`, `ngrok`, `zrok2` en
  `mongosh`) als je ze zelf uitvoert. Yerd schrijft de gevonden proxy naar
  `network.env` in zijn datamap en deze commando's vullen hem in, **maar alleen
  als je shell zelf geen proxy opgeeft**. Staat een van `http_proxy`,
  `https_proxy` of `all_proxy` (in welke schrijfwijze ook) in je omgeving, dan
  voegt Yerd niets toe en winnen jouw instellingen. Stel je alleen `no_proxy` in,
  dan voegt Yerd zijn proxy toch toe en zet het zowel `no_proxy` als `NO_PROXY`
  op jouw items gevolgd door die van Yerd zelf (loopback en `.test`), zodat je
  lijst met uitzonderingen behouden blijft.

De ngrok-agent via een proxy laten lopen is een betaalde ngrok-functie: met een
gratis abonnement weigert `ngrok` te starten (`ERR_NGROK_9009`) zodra Yerd een
proxy invult. Het gratis abonnement heeft een directe verbinding met ngrok nodig:
zet de proxymodus op Uit op een netwerk dat ngrok zonder proxy naar buiten laat.
Zelf proxyvariabelen in de shell zetten helpt niet, omdat ngrok dan nog steeds
via een proxy loopt.

De PHP-code van je sites zelf (requests die de app doet die je aan het
ontwikkelen bent) blijft ongewijzigd.

## Uitzonderingen {#bypass-list}

Sommige hosts worden altijd direct benaderd: `localhost`, `127.0.0.1`,
`127.0.0.0/8`, `::1` en elke site op je Yerd-TLD (`.test`). Je eigen
uitzonderingen komen daarbij, samen met die van de gedetecteerde bron
(bijvoorbeeld de macOS-lijst "Negeer proxyinstellingen voor deze hosts en
domeinen").

Items worden omgezet naar een vorm die curl, Node en Composer allemaal begrijpen:

| Jij vult in | Yerd gebruikt |
| --- | --- |
| `corp.com` | `corp.com` (het domein en elk subdomein) |
| `*.corp.com` | `.corp.com` (het domein en elk subdomein) |
| `.corp.com` | `.corp.com` (ongewijzigd) |
| `intranet` | `intranet` |
| `169.254/16` | `169.254.0.0/16` |
| `host.corp:8080` | `host.corp` (poorten vervallen) |

Het macOS-vinkje **Sluit eenvoudige hostnamen uit** wordt niet toegepast; zet die
namen in de lijst met uitzonderingen als je ze nodig hebt.

## Inloggegevens {#credentials}

Proxy's met **Basic**-authenticatie werken door de gebruikersnaam en het
wachtwoord in de URL te zetten:

```sh
yerd network proxy set http://alice:s3cret@proxy.corp:3128
```

Gebruik percent-encoding voor speciale tekens in het wachtwoord (`@` als `%40`,
`:` als `%3A`, `/` als `%2F`). De URL wordt opgeslagen in `yerd.toml`, dat Yerd
alleen leesbaar maakt voor jouw gebruiker. Overal elders (`status`, de
desktop-app, logs, foutmeldingen) wordt het wachtwoord getoond als `***`.

Als je de instellingen in de app bewerkt, blijft het wachtwoordveld `***` tonen;
sla je op zonder de host te wijzigen, dan blijft het opgeslagen wachtwoord
behouden. Wijzig je het schema, de gebruiker, de host of de poort, vul het
wachtwoord dan opnieuw in.

Inloggegevens uit de macOS-systeeminstellingen (bewaard in de sleutelhanger) en
uit GNOME worden niet gelezen. Heeft je proxy een wachtwoord nodig, gebruik dan
de modus Handmatig.

## PAC-bestanden, NTLM en Kerberos {#pac-files-ntlm-and-kerberos}

Yerd voert geen proxy-auto-config-scripts (PAC) of WPAD uit en ondersteunt geen
NTLM-, Kerberos- of Negotiate-authenticatie. Draai in die situaties een kleine
lokale proxy die dat wel kan, en laat Yerd daarnaar wijzen:

- [px](https://github.com/genotrance/px) ondersteunt PAC en NTLM/Kerberos en
  luistert standaard op `127.0.0.1:3128`.
- [cntlm](https://cntlm.sourceforge.net/) ondersteunt NTLM.

```sh
yerd network proxy set http://127.0.0.1:3128
```

Vindt de modus Systeem een PAC-script of WPAD maar geen vaste proxy, dan meldt
`yerd doctor` `OutboundProxyPacUnsupported`.

SOCKS-proxy's worden niet ondersteund.

## Bedrijfscertificaten {#corporate-certificates}

Veel bedrijfsproxy's inspecteren HTTPS met een eigen rootcertificaat. Yerd
vertrouwt de certificaten die je besturingssysteem vertrouwt, dus zodra IT dat
rootcertificaat in de systeemopslag heeft gezet, werken downloads via de proxy
zonder extra configuratie.

## Cloudflare-tunnels {#cloudflare-tunnels}

Een site delen met `yerd tunnel` gebruikt cloudflared, waarvan de verbinding met
de edge van Cloudflare nooit via een HTTP-proxy loopt. Tunnels hebben dus directe
uitgaande toegang nodig. De beheercommando's van cloudflared (`tunnel login`,
`tunnel create`, `tunnel route`) krijgen de proxy-instellingen ook nog niet mee.
Het downloaden van cloudflared en de Cloudflare-API-lookups die Yerd zelf doet,
gebruiken de proxy wel.

## Problemen oplossen {#troubleshooting}

- `yerd network proxy test` detecteert de proxy opnieuw en haalt het
  release-manifest van Yerd erdoorheen op. Het toont de HTTP-status en de route
  die is gevolgd, en sluit bij een fout af met status 1.
- `yerd doctor` waarschuwt met `OutboundProxyUnreachable` als de proxy die in
  gebruik is geen verbindingen accepteert.
- `yerd network proxy off` zet de functie direct uit als een gedetecteerde proxy
  niet klopt.
