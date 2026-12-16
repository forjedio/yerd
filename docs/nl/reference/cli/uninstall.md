# Verwijderen {#uninstall}

`uninstall` heeft twee vormen: één **onderdeel** verwijderen, of **yerd zelf** verwijderen.

| Commando | Beschrijving |
| --- | --- |
| `yerd uninstall php <VERSION>` | Een PHP-versie verwijderen (verwijdert de bestanden; geblokkeerd als een site hem gebruikt). Zie [PHP](./php). |
| `yerd uninstall tool <ID>` | Een dev-tool verwijderen (`composer`, `node`, `bun`, `pnpm`, `laravel`, `wp-cli`, `cloudflared`, `ngrok`, `zrok`). `cloudflared` wordt geweigerd zolang er een tunnel draait, en je Cloudflare-login en tunnels blijven bewaard. Zie [Tools](./tooling). |
| `yerd uninstall` | **Volledig verwijderen**: yerd helemaal van deze machine halen. |
| `yerd uninstall --yes`, `-y` | Volledig verwijderen zonder bevestigingsvraag (voor scripts / de desktop-app). |

De vormen voor onderdelen (`php` / `tool`) lopen via de daemon en staan op hun eigen pagina's beschreven. De rest van deze pagina gaat over de **kale `yerd uninstall`**: het volledig verwijderen van yerd zelf.

## Volledig verwijderen {#full-uninstall}

`yerd uninstall` zonder subcommando verwijdert alles wat yerd op de machine heeft gezet. Het is **lokaal** (het gaat niet via de daemon, maar stopt de daemon als onderdeel van het opruimen) en het **vraagt om bevestiging** voordat het iets aanraakt.

```sh
sudo yerd uninstall          # recommended: also reverts the elevate system changes
yerd uninstall               # without root: removes everything except the elevate changes
yerd uninstall --yes         # skip the prompt (non-interactive)
```

Het verwijdert, in deze volgorde:

1. **Systeemwijzigingen van [`elevate`](./elevation)**: de CA in de systeemtrust store, elke DNS-resolververmelding van Yerd (die van de ingestelde TLD, plus eventuele achtergebleven vermeldingen voor een eerdere TLD) en (macOS) de launchd-poortforwarders, plus een eventuele oude `pf`-omleiding van een oudere Yerd. **Alleen als root**; zie [Voer het uit met `sudo`](#run-it-with-sudo).
2. **De daemon**: stopt en deactiveert de service per gebruiker (systemd `--user` / launchd) en ruimt de draaiende `yerdd` op (die op zijn beurt de PHP-FPM-pools en alle beheerde services stopt).
3. **De PATH-vermelding**: haalt het yerd-blok uit de opstartbestanden van je shell (hetzelfde blok dat [`yerd path`](./tooling) beheert).
4. **Config, data en cache**: de config `yerd.toml`, geïnstalleerde PHP-versies, dev-tools, downloads, de lokale CA en de map met de runtime-socket.
5. **De binaries**: `yerd`, `yerdd`, `yerd-helper` en (macOS) `yerd-forward`. Een pakketinstallatie wordt aan je pakketbeheerder overgelaten (`sudo apt purge yerd` op Debian/Ubuntu, `sudo pacman -R yerd` op Arch, `sudo dnf remove yerd` op Fedora): yerd haalt nooit met `rm` bestanden weg die door een pakketbeheerder beheerd worden.

Wat niet automatisch verwijderd kan worden, wordt aan het eind vermeld als restant dat je zelf moet opruimen.

## Installaties zonder interface {#headless-installs}

Voer het bij een [installatie zonder interface](../../guide/headless) uit met het absolute pad, omdat `sudo` `~/.yerd/bin` niet op zijn `PATH` heeft:

```sh
sudo ~/.yerd/bin/yerd uninstall
```

Bovenop de stappen hierboven:

- **macOS:** onder `sudo` verwijdert de helper eerst de LaunchDaemon voor het opstarten die `yerd daemon install` heeft geregistreerd (`system/dev.yerd.daemon`, `/Library/LaunchDaemons/dev.yerd.daemon.plist`). Mislukt dat, dan stopt het verwijderen daar (exitcode `1`) zonder iets anders te verwijderen, zodat de helper er nog is om het opnieuw te proberen. Zonder root kan het de job niet verwijderen en zou launchd een gestopte daemon weer starten, dus weigert `yerd uninstall` meteen (exitcode `77`, niets veranderd) en vraagt het je `sudo <path>/yerd uninstall` uit te voeren.
- **Linux:** de `yerd`-systemd-gebruikersunit wordt gestopt, gedeactiveerd en verwijderd, net als die van de desktop-app, van de plek waar systemd hem heeft geladen (dat wordt gevraagd voordat hij wordt gedeactiveerd, zodat ook een aangepaste `$XDG_CONFIG_HOME` onder `sudo` wordt gevonden), uit `$XDG_CONFIG_HOME/systemd/user` (als die is ingesteld) en uit `~/.config/systemd/user`. Een unitbestand dat niet verwijderd kan worden, staat in de samenvatting. Lingering blijft ingeschakeld, omdat andere gebruikersservices erop kunnen leunen; het commando herinnert je daaraan, en `sudo loginctl disable-linger <user>` zet het uit.
- De `yerd-install-receipt` wordt samen met de binaries verwijderd, net als elk ander `yerd-*`-bestand dat een latere update daar heeft toegevoegd, en ook de installatiemap (`~/.yerd/bin`) zodra die leeg is. Bestanden zonder het prefix `yerd-` blijven staan, zodat een gedeelde `YERD_INSTALL_DIR` je eigen bestanden behoudt.

## Voer het uit met `sudo` {#run-it-with-sudo}

Voor het terugdraaien van de `elevate`-wijzigingen (trust store, resolver, poorten) is root nodig, en ze **kunnen niet meer worden teruggedraaid nadat yerd verwijderd is**, omdat de `yerd-helper`-binary dan weg is. Dus:

- **`sudo yerd uninstall`** draait die systeemwijzigingen terug en verwijdert daarna al het andere (bepaald voor je echte gebruiker, ook onder `sudo`).
- **`yerd uninstall`** (zonder root) print een duidelijke waarschuwing, toont de exacte handmatige commando's om de systeemwijzigingen later ongedaan te maken, en verwijdert daarna al het andere.

::: tip Draai eerst de verhoging terug, of gebruik gewoon sudo
Ben je zonder root begonnen, dan is `sudo yerd uninstall` de eenvoudigste weg: dan worden de wijzigingen aan trust store, resolver en poorten automatisch opgeruimd. Volg anders de geprinte handmatige stappen (die bevatten je TLD en de vingerafdruk van de CA, zodat de achtergebleven CA herkenbaar blijft). Zie [Verhoging en rechten](../../guide/elevation).
:::

## Bevestiging en niet-interactief gebruik {#confirmation-non-interactive-use}

Je wordt om bevestiging gevraagd voordat er iets wordt verwijderd. Geef `--yes` (`-y`) mee om de vraag in scripts over te slaan. Zonder TTY en zonder `--yes` weigert het commando, in plaats van stilletjes iets te vernietigen.

## Platformondersteuning {#platform-support}

Volledig verwijderen wordt ondersteund op **macOS** en **Linux**. De desktop-app zelf (de `.app` / `.deb` / `.pkg.tar.zst` / `.rpm`) verwijder je op de gebruikelijke manier voor je platform: naar de prullenmand slepen op macOS, of `sudo apt purge yerd` (Debian/Ubuntu) / `sudo pacman -R yerd` (Arch) / `sudo dnf remove yerd` (Fedora) op Linux.

## Zie ook {#see-also}

- [Verhoging](./elevation): de `elevate`- / `unelevate`-wijzigingen die het volledig verwijderen onder `sudo` terugdraait.
- [PHP](./php) en [Tools](./tooling): de vormen `uninstall php` / `uninstall tool` voor onderdelen.
- [Aan de slag → Verwijderen](../../guide/getting-started#uninstall).
