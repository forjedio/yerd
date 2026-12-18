---
description: Een stappenplan om over te stappen naar Yerd vanaf Laravel Herd, Valet of Lerd - eerst de services van de andere tool stoppen, Yerd verhoogde rechten geven, controleren, en netjes terugschakelen.
---

# Overstappen naar Yerd {#switching-to-yerd}

Yerd, [Laravel Herd](https://herd.laravel.com), [Valet](https://laravel.com/docs/valet) en [Lerd](https://github.com/lerd-env/lerd) doen allemaal hetzelfde werk op OS-niveau voor lokale ontwikkeling, en grijpen daarom allemaal naar **dezelfde drie systeembronnen**:

- **Poorten 80 en 443** - er kan maar één proces tegelijk op elke poort luisteren.
- **De `*.test`-resolver** - één OS-resolverroute per TLD (`/etc/resolver/test` op macOS, of snippets voor systemd-resolved/NetworkManager op Linux).
- **Een vertrouwde lokale CA** - elke tool installeert een eigen CA in de trust store van het systeem.

Omdat die maar één eigenaar kunnen hebben, **kunnen twee tools niet tegelijk draaien** zonder te vechten om poorten en DNS. Overstappen draait dus vooral om die drie dingen netjes overdragen: stop de oude tool, laat Yerd de poorten en de resolver overnemen en (als je ooit teruggaat) geef ze weer terug.

::: tip De enige regel
**Stop de services van de andere tool voordat je `sudo yerd elevate` draait.** De rest is detail.
:::

Twijfel je nog? Bekijk hoe Yerd zich [verhoudt tot Herd, Lerd, Flock en EnvKit](/nl/vs/).

Deze gids is voor het overzetten van *machines die je al gebruikt* voor PHP-ontwikkeling. Op een schone machine valt er niets te migreren - volg dan gewoon [Aan de slag](./getting-started).

## Voordat je begint {#before-you-start}

- **Je projectcode is veilig.** Geen van deze tools is eigenaar van je broncode - ze serveren alleen mappen. Overstappen verandert *wat* `*.test` serveert, niet je bestanden. Je hoeft geen enkel project te verplaatsen of te kopiëren.
- **PHP-versies gaan niet mee.** Yerd installeert zijn eigen [vooraf gebouwde PHP-builds](./php-versions); het hergebruikt geen PHP van Herd, Valet of Homebrew. [Aan de slag](./getting-started) laat zien hoe je de versie(s) installeert die je nodig hebt.
- **Je kunt de oude tool laten staan.** Je hoeft Herd/Valet/Lerd niet te verwijderen om Yerd te proberen - ze kunnen alleen niet allebei tegelijk *serveren*. Laat je hem staan, dan is terugschakelen een fluitje van een cent.
- **Je instellingen per site kunnen mee.** Yerd [importeert](./importing-from-other-tools) de PHP-versie, HTTPS, domeinen en services van elk project uit Herd, Valet, Lerd, Flock en EnvKit in een `.yerd.toml`. Het leest de bestanden van de andere tool alleen, dus voer de import uit voordat je die tool verwijdert.

::: warning Subdomeinen zijn standaard alleen apex
Vertrouwde je erop dat Valet/Herd impliciet *elk* subdomein van een site resolvede (`api.my-app.test`, `admin.my-app.test`, ...), let dan op: in Yerd antwoordt een site standaard alleen op exact de apex `my-app.test`. Registreer de subdomeinen die je nodig hebt expliciet, of zet het oude catch-all-gedrag terug met `yerd domain add my-app '*.my-app.test'`. Zie de [referentie voor domeinen](../reference/cli/domains).
:::

## Stap 1 - De andere tool stoppen {#step-1-stop-the-other-tool}

Stop wat er nu `*.test` serveert, zodat het de poorten 80/443 vrijgeeft en geen `.test`-DNS meer beantwoordt. Kies je tool:

### Vanaf Laravel Herd {#from-laravel-herd}

Herd draait `nginx` + `dnsmasq` als achtergrondservices.

- **Sluit Herd af** (of pauzeer/stop de services in de app), **of** vanuit de terminal:
  ```sh
  herd stop          # stop Herd's nginx/php/dnsmasq services
  ```
- Herd kan zijn services opnieuw starten bij het inloggen. Stap je definitief over, sluit Herd dan volledig af (en overweeg het uit Inlogonderdelen te halen), zodat het bij je volgende herstart niet weer poort 80 inpikt.

### Vanaf Laravel Valet {#from-laravel-valet}

Valet draait `nginx` + `dnsmasq` via Homebrew.

```sh
valet stop         # stop nginx + dnsmasq (releases 80/443 and *.test DNS)
```

Wil je verder gaan en Valet ook zijn eigen DNS- en loopback-hooks laten verwijderen:

```sh
valet uninstall    # removes Valet's nginx/dnsmasq config (keeps your sites list)
```

`valet stop` is genoeg om over te stappen; `valet uninstall` is voor een definitieve verhuizing. Voer
`yerd migrate valet` uit vóór `valet uninstall --force`, want dat verwijdert `~/.config/valet` en
daarmee de sitelijst waaruit Yerd importeert.

### Vanaf Lerd {#from-lerd}

Lerd draait je stack in **rootless Podman-containers**.

```sh
lerd stop          # stop Lerd's containers (frees 80/443)
```

Houdt een achtergebleven container nog een poort vast, stop hem dan direct met `podman stop <name>` (of zoek hem met `podman ps`).

### Elke andere tool {#any-other-tool}

Het principe is hetzelfde: **stop wat er op 80/443 luistert en `*.test` beantwoordt.** Zo vind je wie de poorten bezet houdt:

```sh
# macOS / Linux - who holds 80 and 443?
sudo lsof -nP -iTCP:80 -sTCP:LISTEN
sudo lsof -nP -iTCP:443 -sTCP:LISTEN
```

## Stap 2 - Yerd installeren {#step-2-install-yerd}

Volg, met de andere tool gestopt, **[Aan de slag](./getting-started)** om Yerd te installeren en de onboarding bij de eerste start te doorlopen - die installeert en start de daemon, installeert een PHP-versie en parkeert een projectenmap, allemaal vanuit de app.

Haal daarna je sites over: **Importeren uit…** op de pagina **Sites**, of `yerd migrate herd` (of `valet`, `lerd`, `flock`), parkeert dezelfde mappen, koppelt dezelfde sites en schrijft de instellingen van elk project. Zie [Importeren uit andere tools](./importing-from-other-tools).

Dit kun je allemaal doen **voordat** je verhoogde rechten geeft: zonder verhoging serveert Yerd op de [rootless terugvalpoorten](./elevation#the-rootless-fallback) `8080`/`8443`, zodat je hem kunt controleren (`http://my-app.test:8080`) terwijl de oude tool gestopt is.

## Stap 3 - Yerd verhoogde rechten geven {#step-3-elevate-yerd}

Draag de drie systeemhooks over aan Yerd. In de desktop-app is dat de knop **Diagnose → Alles oplossen**; vanuit de terminal:

```sh
sudo yerd elevate          # trust the CA · route *.test · allow 80/443
```

Dit vertrouwt de lokale CA van Yerd, laat de `*.test`-resolver naar de DNS van Yerd wijzen en laat de daemon serveren op 80/443 (een launchd-poortforwarder op macOS, `setcap` op Linux). Zie [Verhoging en rechten](./elevation) voor wat elke stap precies doet.

::: tip macOS maakt een back-up van je oude resolver
Bestaat er op macOS al een `/etc/resolver/test` (een overblijfsel van Valet/Herd), dan **maakt** `yerd elevate resolver` **een back-up** voordat hij die vervangt - zodat [terugschakelen](#switching-back) je vorige DNS exact kan herstellen. Linux heeft geen back-upmechanisme; de drop-in wordt gewoon toegevoegd of verwijderd.
:::

## Stap 4 - Controleren {#step-4-verify}

```sh
yerd doctor        # checks CA trust, the *.test resolver, ports, PHP, and sites
```

`doctor` is de bron van waarheid voor een schone overstap. Let op:

- **`ForeignWebListener`** - iets *anders dan Yerd* houdt nog steeds 80 of 443 vast. Dat is de oude tool die niet helemaal gestopt is (ga terug naar [Stap 1](#step-1-stop-the-other-tool)). Yerd detecteert dit door op de poort te zoeken naar zijn eigen `Server: yerd`-marker.
- **Poorten teruggevallen op 8080/8443** - de verhoging heeft de geprivilegieerde poorten niet gekregen (vaak dezelfde oorzaak). Stop de andere tool opnieuw en draai `sudo yerd elevate ports` nog een keer.
- **Resolver / CA niet ingesteld** - draai de bijbehorende `sudo yerd elevate <target>` opnieuw.

Open daarna `https://my-app.test` - met slotje en al.

::: warning Leeg de DNS-cache / herstart de browser
Na de resolverwijzigingen kan je besturingssysteem of browser nog het oude antwoord in de cache hebben (of een HSTS/redirect van de vorige tool). Resolvet een `.test`-site niet of zie je een certificaatwaarschuwing:

```sh
# macOS - flush the DNS cache
sudo dscacheutil -flushcache; sudo killall -HUP mDNSResponder
```

Op Linux herlaadt Yerd de gedetecteerde ondersteunde resolvermanager voor je. Herstart de browser als een site blijft hangen op de oude CA of een HTTPS-redirect.
:::

## Naast elkaar draaien (zonder over te stappen) {#running-side-by-side-without-switching}

Wil je Yerd alleen *uitproberen* zonder je huidige tool op te geven, **geef dan geen verhoogde rechten**. Laat de andere tool eigenaar blijven van 80/443 en `*.test`, en bereik de sites van Yerd op de rootless poorten:

- `http://my-app.test:8080` / `https://my-app.test:8443`

Zo voorkom je elk conflict - maar het is een proefmodus, niet de ervaring van "typ gewoon de URL". Om Yerd de standaard te maken, stop je de andere tool en geef je verhoogde rechten.

## Terugschakelen {#switching-back}

Terugschakelen is het omgekeerde: geef de drie hooks terug aan de andere tool.

1. **Trek de verhoging van Yerd in**, zodat hij de resolver, het CA-vertrouwen en de poorten vrijgeeft:
   ```sh
   sudo yerd unelevate        # revert all three
   ```
   - Op **macOS** **zet** `unelevate resolver` **de back-up van de resolver terug** die in Stap 3 is gemaakt (zodat DNS terug is in de staat van vóór Yerd), en verwijdert `unelevate ports` de poortforwarder. Heb je [LAN-toegang](../reference/cli/lan) gebruikt, draai dan ook `sudo yerd unelevate lan`, anders houdt de LAN-forwarder 80/443 vast en kan de andere tool ze niet binden.
   - Op **Linux** verwijdert hij de resolversnippets van de TLD voor systemd-resolved en NetworkManager, en houdt hij de gedeelde NetworkManager-schakelaar zolang een andere Yerd-TLD die nog gebruikt. `setcap` heeft geen nette omkering, dus `unelevate ports` toont alleen de handmatige opdracht (`sudo setcap -r <path-to-yerdd>`) - laten staan kan geen kwaad, maar draai hem als je het weg wilt hebben.

2. **Stop de daemon van Yerd**, zodat hij geen poorten vasthoudt als de andere tool start:
   ```sh
   yerd stop          # or quit the desktop app (which stops the daemon)
   ```

3. **Start de services van de andere tool weer** en laat die de poorten, DNS en de eigen CA terugclaimen:
   ```sh
   valet start        # Valet  (or `valet install` if you uninstalled it)
   # herd start / launch Herd
   # lerd start
   ```

4. **Leeg de DNS-cache** (zie de waarschuwing hierboven) en herstart je browser.

::: tip Beide CA's vertrouwd is prima
Voor terugschakelen *hoef* je de CA van Yerd niet te verwijderen - meer dan één vertrouwde lokale CA in je systeemstore kan geen kwaad (de browser vertrouwt certificaten van elk ervan). `sudo yerd unelevate trust` verwijdert die van Yerd als je een opgeruimde store wilt; de helper verwijdert alleen ooit het certificaat met als subject `Yerd Local CA`, nooit de root van iemand anders.
:::

## Yerd volledig verwijderen {#removing-yerd-entirely}

Kom je niet terug, doe dan een volledige verwijdering - die draait dezelfde `unelevate` (alle drie de doelen) **voordat** de binaries worden verwijderd, zodat de systeemwijzigingen worden teruggedraaid terwijl `yerd-helper` er nog is om dat te doen:

```sh
sudo yerd uninstall        # un-elevates, then removes daemon, config, data, binaries
```

Draai het **met `sudo`** - de wijzigingen aan vertrouwen, resolver en poorten kunnen niet meer ongedaan worden gemaakt zodra de helper weg is. Zie de [referentie voor verwijderen](../reference/cli/uninstall).

## Zie ook {#see-also}

- [Aan de slag](./getting-started) - installatie en eerste site
- [Importeren uit andere tools](./importing-from-other-tools) - de instellingen van elke site meenemen
- [Verhoging en rechten](./elevation) - wat `elevate`/`unelevate` precies wijzigen
- [DNS en .test-domeinen](./dns) - hoe resolven van `*.test` werkt
- [HTTPS en certificaten](./https) - de lokale CA en certificaten per site
- [Diagnose](./diagnostics) - `yerd doctor` en wat hij controleert
