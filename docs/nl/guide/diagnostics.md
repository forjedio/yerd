# Diagnose {#diagnostics}

Twee commando's dekken bijna alles:

- **`yerd status`**: een live momentopname van de daemon: poorten, DNS, CA, PHP-pools (PID en geheugen) en belasting.
- **`yerd doctor`**: voert elke gezondheidscontrole uit, sorteert de bevindingen op ernst en toont per bevinding het exacte commando om het op te lossen. **`yerd doctor fix`** herstelt daarna automatisch de veilige gevallen die geen rechten nodig hebben.

Beide lezen uit de daemon, die alle runtime-state beheert. De CLI is een dunne client, dus `status`, `doctor` en de desktop-app zijn het nooit oneens over wat er draait.

## In de desktop-app {#in-the-desktop-app}

De pagina **Diagnose** (vast onderaan de zijbalk) toont dezelfde diagnose als de CLI, als lijst met een detailpaneel ernaast. De lijst groepeert elke bevinding onder **Problemen**, **Waarschuwingen** en **Info**; selecteer er een om alle details en een kopieerbaar herstelcommando te zien. **Veilige oplossingen uitvoeren** in de werkbalk voert de veilige herstelacties met één klik uit (een vastgelopen PHP-FPM-pool herstarten, of de achtergebleven instellingen van een service opruimen), en **Opnieuw controleren** voert de diagnose opnieuw uit. Op een gezonde machine toont het paneel **Geen problemen gevonden**; kan de daemon geen diagnose uitvoeren, dan toont het **Gezondheidscontrole niet beschikbaar** met een knop **Opnieuw controleren**.

<ThemedImage light="/images/doctor-light.webp" dark="/images/doctor-dark.webp" alt="De pagina Diagnose in de Yerd-desktop-app, met een PHP-updatewaarschuwing geselecteerd en het commando om het op te lossen" />

Onder de bevindingen toont **Systeemmachtigingen** de toestand op OS-niveau, elk met een actie van één klik achter een OS-prompt (de GUI draait nooit als root):

- **Lokale CA vertrouwd**: of HTTPS-sites worden vertrouwd in de systeemopslag.
- **`.<tld>`-resolver geïnstalleerd**: of het OS `*.<tld>` naar de DNS van Yerd routeert, waarbij `<tld>` het TLD is waarop je je sites serveert (standaard `.test`).
- **Geprivilegieerde poorten 80/443**: of de daemon de standaardpoorten kan binden.

Selecteer een machtiging die niet is verleend en **Oplossen** voert de actie met verhoogde rechten uit; heeft Yerd de machtiging verleend, dan maakt **Terugdraaien** het ongedaan na een bevestiging in de app en de OS-prompt. **Alles oplossen** bij het label Systeemmachtigingen verschijnt als er twee of meer moeten worden opgelost. Terugdraaien van de resolver zet op macOS je vorige resolver terug; poorten terugdraaien kan alleen op macOS.

<ThemedImage light="/images/doctor-permissions-light.webp" dark="/images/doctor-permissions-dark.webp" alt="Diagnose met twee problemen en twee waarschuwingen, met de machtiging Lokale CA geselecteerd en de knop Oplossen" />

Zie [Functies](./desktop-app#doctor) voor de rest van de GUI.

### Als de daemon niet wil starten {#when-the-daemon-won-t-start}

Lukt het de app niet om de daemon te starten, dan toont hij een diagnostiekpaneel met hints uit de eigen logs van de daemon, plus de laatste regels van het zelfherstelspoor op macOS (`yerd-gui-repair.log`, zie [De daemon](./daemon#autostart)). Eén geval herkent hij: een draaiende daemon waarvan het configuratieschema nieuwer is dan de daemonbuild begrijpt (een upgrade die niet volledig is doorgevoerd). Het paneel benoemt dat expliciet en stelt voor om het inlogonderdeel van de daemon in Instellingen uit en weer aan te zetten om een nieuwe registratie te forceren, of achtergebleven oude kopieën van `Yerd.app` te verwijderen.

<ThemedImage light="/images/overview-start-failed-light.webp" dark="/images/overview-start-failed-dark.webp" alt="Het Overzicht na een mislukte start van de daemon: de hint, het fragment uit de startlog en Diagnostiek kopiëren" />

"Diagnostiek kopiëren" in dat paneel bundelt het einde van de daemonlog, het einde van de herstellog en de gevonden hints, zodat je alles voor een bugmelding in één keer kunt plakken.

## Vanaf de opdrachtregel {#from-the-command-line}

::: tip Tip
Voeg `--json` toe aan een van beide commando's voor machineleesbare uitvoer. Ook exitcodes tellen: `yerd doctor` sluit af met `1` bij elke harde fout, anders met `0`.
:::

### `yerd status` {#yerd-status}

Een momentopname die alleen leest, weergegeven als één blok. Geen flags behalve de globale `--json`.

```sh
yerd status
```

Een gezonde machine ziet er ongeveer zo uit:

```text
daemon    running (pid 4821, up 2h 13m, rss 6.2 MB)
version   2.0.2
tld       .test
http      80
https     443
dns       127.0.0.1:1053
ca        trusted: yes  (/Users/you/Library/Application Support/io.yerd.Yerd/ca/ca.cert.pem)
resolver  installed: yes
load      0.42 0.51 0.48
sites     3 parked, 1 linked, 2 secured

php
  8.5 (default)  running  pid 4830  /run/user/501/yerd/fpm-8.5.sock  rss 18.4 MB
  8.3            running  pid 4844  /run/user/501/yerd/fpm-8.3.sock  rss 17.1 MB
```

### Wat elke regel betekent {#what-each-line-means}

| Regel | Toelichting |
|---|---|
| `daemon` | PID, uptime, RSS. De reverse proxy en de DNS-responder draaien binnen de daemon, dus één RSS-waarde dekt alle drie. Ontbreekt als hij niet kan worden gelezen (niet-Linux of een tijdelijke fout). |
| `version` | De versie van de draaiende daemon. Toont `unknown` voor daemons van vóór de versierapportage. |
| `tld` | De geserveerde TLD, bijv. `.test`. |
| `http` / `https` | De gebonden poort. Een terugval vanaf een geprivilegieerde poort toont `80 → 8080 (fallback)`; een actieve omleiding op macOS toont `80 → 8080 (redirected)`. In beide gevallen bereikbaar op de gevraagde poort. Kon noch de geprivilegieerde poort noch zijn terugval worden gebonden, dan staat er `not serving - couldn't bind 8080 (run yerd doctor)`: de daemon draait, maar serveert geen sites. Zie `WebPortsUnbound` bij `doctor`. |
| `ports` (conflict) | Alleen zichtbaar als een proces **dat niet van Yerd is** 80/443 bezet. Yerd controleert of de omleiding echt bij *zijn* proxy uitkomt (via een `Server: yerd`-markering), zodat een vreemde webserver als conflict wordt gemeld en niet voor een werkende omleiding wordt aangezien. Voer `yerd doctor` uit. |
| `dns` | Het adres waarop de ingebouwde DNS-responder is gebonden, of `not resolving - couldn't bind port 1053 (run yerd doctor)` als iets anders die poort al bezet. Dit is een zachte fout: de daemon draait nog steeds (proxy, PHP-pools, IPC), alleen zonder naamresolutie voor `.test`. Zie `DnsPortUnbound` bij `doctor`. |
| `ca` | `trusted: yes / no / unknown`, plus het pad naar het CA-certificaat. `unknown` betekent dat de controle het niet kon vaststellen; dat wordt niet als niet-vertrouwd behandeld. |
| `resolver` | Of de OS-resolver `*.<tld>` naar Yerd routeert. Drie toestanden (`yes` / `no` / `unknown`). |
| `load` | Gemiddelde belasting over 1/5/15 minuten. Ontbreekt als die niet beschikbaar is. |
| `sites` | Aantallen geparkeerde, gekoppelde en beveiligde (HTTPS) sites. |
| `php` | Eén regel per geïnstalleerde versie: toestand (`running` / `stopped` / `failed`), `pid` van de FPM-master, listen-socket, RSS en `update→<patch>` als er een nieuwere patch is. De standaardversie is gemarkeerd met `(default)`. |

::: info Waarom poorten "fallback" tonen
Voor het binden van 80 en 443 zijn verhoogde rechten nodig. Zonder die rechten valt de daemon terug op de rootless poorten `8080`/`8443`. Op macOS installeert `sudo yerd elevate ports` een launchd-poortforwarder, zodat 80/443 de rootless listener toch bereiken; `status` toont dan `(redirected)` en `doctor` beschouwt het als in orde. Zie [Verhoging en rechten](./elevation) en [HTTPS en certificaten](./https).
:::

### `yerd doctor` {#yerd-doctor}

Voert alle controles uit en toont elke bevinding met een ernstteken, een uitleg en waar van toepassing het commando om het op te lossen.

```sh
yerd doctor
```

```text
⚠ Local CA not trusted
    HTTPS sites will show certificate warnings until the CA is trusted.
    → sudo yerd elevate trust
✗ PHP-FPM pool failed
    The PHP 8.5 FPM pool is not running.
    → fixed automatically by `yerd doctor fix`, or restart with `yerd use 8.5`
```

Als er niets mis is:

```text
✓ All checks passed
    Daemon, ports, DNS, CA, and PHP look healthy.
```

#### Ernstniveaus {#severities}

| Teken | Ernst | Betekenis |
|---|---|---|
| `✓` | `Ok` | Informatief of gezond. Heeft nooit invloed op de exitcode. |
| `⚠` | `Warn` | Een niet-fataal probleem dat aandacht verdient (bijv. CA niet vertrouwd). |
| `✗` | `Fail` | Verstoort het verwachte gedrag (bijv. geen PHP, een dode pool). Elke `Fail` geeft exitcode `1`. |

#### Wat doctor controleert {#what-doctor-checks}

| Code | Ernst | Betekenis | Oplossing |
|---|---|---|---|
| `DaemonDown` | `Fail` | De CLI kon de daemon niet via IPC bereiken. | `yerdd` |
| `WebPortsUnbound` | `Fail` | Noch de geprivilegieerde webpoorten noch hun rootless terugval konden worden gebonden (iets anders bezet ze allebei): de daemon draait, maar serveert geen sites. Vervangt `PortFallback`. | Maak de poorten vrij of wijzig de terugvalpoorten in Instellingen ▸ Applicatiepoorten en herstart daarna de daemon |
| `PortFallback` | `Warn` | Een geprivilegieerde poort (onder 1024) is teruggevallen op een rootless poort en is niet bereikbaar op de gevraagde poort. Op macOS valt hier ook een Yerd-poortforwarder onder (of een oude pf-omleiding van een eerdere Yerd) die is geïnstalleerd maar Yerd niet bereikt; dat betekent meestal dat een andere webserver 80/443 bezet. | `sudo yerd elevate ports` |
| `ForeignWebListener` | `Warn` | Een proces **dat niet van Yerd is** luistert op 80/443 (bevestigd via de `Server`-markering van de proxy, zodat Yerd nooit voor de bezetter wordt aangezien). Op alle platforms. Vervangt `PortFallback` (tenzij er een Yerd-poortforwarder is geïnstalleerd): verhoogde rechten kunnen geen poort binden die van een ander is. | Stop de andere webserver en voer daarna `sudo yerd elevate ports` uit |
| `PortRedirectStale` | `Warn` | macOS: de geïnstalleerde poortforwarder stuurt 80/443 naar poorten waarop Yerd niet meer luistert, dus `.test`-sites op deze Mac werken niet, ook al draait de daemon. | Herstart de daemon als die onlangs van poort is gewisseld, en voer daarna `sudo yerd elevate ports` uit (en `sudo yerd elevate lan` als LAN-modus aan staat) |
| `LanRedirectStale` | `Warn` | macOS, LAN-modus aan: de LAN-poortforwarder stuurt 80/443 naar poorten waarop Yerd niet meer luistert, dus andere apparaten komen uit bij een dode poort. | `sudo yerd elevate lan` |
| `LegacyPortRedirect` | `Warn` | macOS: poort 80/443 loopt nog via de pf-omleiding die een oudere Yerd heeft geïnstalleerd. Die kan nog werken, maar OrbStack, Docker of Internetdeling kunnen hem breken, en hij zorgt ervoor dat iCloud Privédoorgifte niet werkt. | `sudo yerd elevate ports` (daarna `sudo yerd elevate lan` als LAN-modus aan staat) |
| `DnsPortUnbound` | `Warn` | De DNS-poort (`dns_port`) wordt door een ander proces bezet. De daemon draait nog, alleen zonder resolutie van `*.test`. Dit staat los van de webpoortcontroles hierboven, dus het verschijnt ook naast `WebPortsUnbound`. | Maak die poort vrij of wijzig hem in Instellingen ▸ Applicatiepoorten en herstart daarna. Voer `sudo yerd elevate resolver` opnieuw uit als de poort is gewijzigd |
| `CaNotTrusted` | `Warn` | De lokale CA staat niet in de vertrouwensopslag van het systeem, dus HTTPS toont waarschuwingen. | `sudo yerd elevate trust` |
| `PhpCaNotTrusted` | `Warn` | De CA-bundle van de meegeleverde PHP (`cacert.pem`) ontbreekt of is verouderd, dus HTTPS-requests van PHP naar `.test` mislukken met cURL-fout 60. **Automatisch op te lossen.** | `yerd doctor fix` (bouwt de bundle opnieuw op; herstart Yerd als het probleem blijft) |
| `ResolverNotInstalled` | `Warn` | De OS-resolver routeert `*.<tld>` niet naar de DNS van Yerd. | `sudo yerd elevate resolver` |
| `ResolverPointsElsewhere` | `Warn` | Er is een resolver voor `*.<tld>` geïnstalleerd, maar die stuurt verzoeken naar een ander adres dan de DNS van Yerd (bijvoorbeeld een overblijfsel van Valet of Herd op poort 53). Wordt gemeld in plaats van `ResolverNotInstalled`. | `sudo yerd elevate resolver` |
| `StaleResolver` | `Warn` | Er is nog een Yerd-resolver geïnstalleerd voor een TLD die je niet meer gebruikt, meestal achtergebleven na een TLD-wijziging die hem niet kon verwijderen. Eén bevinding per bestand, met het pad. | De bevinding toont het precieze commando: `sudo rm <pad>`, plus een herlaad van systemd-resolved of NetworkManager waar het bestand dat nodig heeft. Bij NetworkManager verwijdert het ook de dnsmasq-schakelaar van Yerd als geen enkele Yerd-TLD die nog nodig heeft |
| `TldNotResolving` | `Warn` | De resolver voor je TLD wijst naar Yerd, maar een testnaam daaronder wordt nog steeds niet naar deze machine opgelost. De resolver opnieuw installeren helpt niet: op macOS is de oorzaak meestal een antwoord uit de cache of een VPN of DNS-profiel; op Linux een systeemresolver die systemd-resolved (`/etc/resolv.conf` moet `127.0.0.53` noemen) of de dnsmasq van NetworkManager overslaat, of een VPN of eigen DNS-instelling. | macOS: `sudo dscacheutil -flushcache; sudo killall -HUP mDNSResponder`. Linux: controleer `cat /etc/resolv.conf` |
| `NoPhpInstalled` | `Fail` | Er zijn geen PHP-versies geïnstalleerd. | `yerd install php <default>` |
| `DefaultPhpNotInstalled` | `Fail` | De standaard-PHP-versie is niet geïnstalleerd (andere wel). | `yerd install php <default>` |
| `FpmPoolFailed` | `Fail` | Een bewaakte FPM-master is gestopt. **Automatisch op te lossen.** | `yerd doctor fix`, of `yerd use <version>` |
| `PhpUpdateAvailable` | `Ok` | Er is een nieuwere patch (alleen een melding; Yerd werkt nooit stilletjes bij). | `yerd update php <version>` |
| `ResolverBackupSaved` | `Ok` | Bij het installeren van de resolver is een bestaand `/etc/resolver/<tld>` vervangen (bijv. een overblijfsel van Valet/Herd); er is een back-up met tijdstempel bewaard. `sudo yerd unelevate resolver` zet die automatisch terug. | _(geen)_ |
| `NoSites` | `Ok` | Er zijn nog geen sites geconfigureerd. | `yerd park <dir>` of `yerd link <name> <dir>` |
| `DomainShadowed` | `Warn` | Twee sites claimen hetzelfde domein, dus een van beide is uit de routering gehaald. Welke site wint, kan afhangen van de volgorde waarin mappen worden gescand en kan dus bij een herstart veranderen (meestal het gevolg van een met de hand bewerkte configuratie). | Maak de domeinen van elke site uniek met `yerd domain remove` of `yerd domain primary` |
| `ServiceOverrideInvalid` | `Warn` | Een regel in het met de hand bewerkte bestand `conf.d/50-local.<ext>` van een service noemt een directive die Yerd zelf beheert, of is helemaal geen directive. Eén bevinding per foute regel, met bestandsnaam en regelnummer. | Bewerk het bestand (Yerd herschrijft het nooit) en voer daarna `yerd service restart <SVC>` uit |
| `StaleServiceEntry` | `Warn` | Een service heeft geen geïnstalleerde versie, maar Yerd bewaart nog de instellingen, meestal achtergebleven na een verwijdering in een oudere Yerd, dus Service toevoegen weigert hem. **Automatisch op te lossen**; de gegevens blijven bewaard. | `yerd doctor fix` |
| `OutboundProxyUnreachable` | `Warn` | De uitgaande proxy die Yerd gebruikt (handmatig of gedetecteerd) accepteerde geen TCP-verbinding, dus downloads en updatecontroles mislukken. De melding noemt de proxy (wachtwoord verborgen) en waar die vandaan komt. | `yerd network proxy test`, en repareer daarna de proxy of voer `yerd network proxy off` uit |
| `OutboundProxyPacUnsupported` | `Warn` | De modus Systeem vond een PAC-script of WPAD en geen vaste proxy. Yerd kan PAC niet uitvoeren en maakt dus direct verbinding. Zie [Uitgaande proxy](./corporate-networks). | Stel de proxy handmatig in, of draai een lokale proxy die PAC begrijpt, zoals px: `yerd network proxy set http://127.0.0.1:3128` |
| `AllGood` | `Ok` | Verder is er niets mis. | _(geen)_ |

::: tip Geen vals alarm
Verschillende controles kennen drie toestanden. CA-vertrouwen en de resolverinstallatie worden alleen gemeld als de daemon zeker weet dat ze ontbreken; een `unknown`-resultaat blijft stil. Zo onderdrukt `NoPhpInstalled` ook `DefaultPhpNotInstalled`, onderdrukt een actieve poortomleiding op macOS `PortFallback`, en onderdrukt een `ForeignWebListener`-conflict eveneens `PortFallback` (de waarschuwing over het vreemde proces is de juiste bevinding waar je iets mee kunt; verhoogde rechten helpen niet zolang een ander proces de poort bezet).
:::

### `yerd doctor fix` {#yerd-doctor-fix}

Voert de veilige herstelacties uit die geen rechten nodig hebben, diagnosticeert daarna opnieuw en toont wat nog jouw aandacht nodig heeft.

```sh
yerd doctor fix
```

```text
applied fixes:
  ✓ restarted PHP 8.5 FPM pool

still needs attention:
  ⚠ Local CA not trusted
      → sudo yerd elevate trust
```

Als er niets automatisch op te lossen was:

```text
no automatic fixes were applicable
```

#### Automatische oplossingen zijn alleen de veilige {#auto-fixes-are-safe-only}

`doctor fix` voert zelf alleen snelle, idempotente herstelacties zonder rechten uit: **een vastgelopen PHP-FPM-pool herstarten**, **de CA-bundle van de meegeleverde PHP opnieuw opbouwen** (`cacert.pem`) als die ontbreekt of verouderd is, en **de achtergebleven instellingen van een service opruimen** (de gegevens blijven bewaard). Alles waarvoor rechten nodig zijn of wat gevolgen heeft, laat hij aan jou over. Dat verschijnt onder "still needs attention" met het exacte commando:

- De CA vertrouwen (`sudo yerd elevate trust`)
- De DNS-resolver installeren (`sudo yerd elevate resolver`)
- De poortcapability / -omleiding toekennen (`sudo yerd elevate ports`)
- PHP installeren of bijwerken (`yerd install php …`, `yerd update php …`)

::: warning Waarschuwing
`yerd doctor fix` voert geen `sudo` voor je uit. Voor oplossingen met verhoogde rechten moet je het voorgestelde `sudo yerd elevate …`-commando altijd zelf uitvoeren. Zie [Verhoging en rechten](./elevation).
:::

#### Hoe fix werkt {#how-fix-works}

```text
1. daemon builds a StatusReport
2. plan_auto_fixes(report)  ->  failed FPM pools become RestartFpm; a stale PHP CA bundle becomes RebuildPhpCaBundle; a stale service entry becomes ClearStaleServiceEntry
3. daemon performs each restart, recording success/failure  ->  "applied fixes"
4. daemon re-builds a fresh StatusReport and re-diagnoses
5. remaining Warn/Fail findings  ->  "still needs attention"
```

Stap 4 diagnosticeert opnieuw tegen de situatie na het herstel, dus een succesvol herstarte pool komt niet terug; een mislukte herstart toont `✗` onder "applied fixes" en de bevinding blijft staan. De exitcode volgt wat overblijft: `1` alleen als er nog een `Fail` staat.

### Alles bij elkaar {#putting-it-together}

Een typische cyclus bij het oplossen van problemen:

```sh
yerd status          # what's the daemon doing now?
yerd doctor          # what's wrong and how do I fix it?
yerd doctor fix      # repair the safe stuff
sudo yerd elevate trust   # run any privileged command doctor surfaced
yerd doctor          # confirm everything is green
```

## Zie ook {#related}

- [De daemon](./daemon): wat `yerdd` bewaakt en hoe `status` wordt samengesteld.
- [Verhoging en rechten](./elevation): de oplossingen met verhoogde rechten die doctor voorstelt.
- [PHP-versies](./php-versions): installeren, de standaardversie en FPM-pools.
- [HTTPS en certificaten](./https) en [DNS en .test-domeinen](./dns): de controles op CA-vertrouwen en de resolver.
- [CLI-referentie](../reference/cli/): elk commando en elke flag.
- Voor de diagnoselogica, zie de [yerd-doctor-crate](/developer/crates/yerd-doctor) en de [broncode op GitHub](https://github.com/forjedio/yerd).
