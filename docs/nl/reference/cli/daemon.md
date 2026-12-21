# Daemonbeheer {#daemon-control}

| Commando | Beschrijving | Voorbeeld |
| --- | --- | --- |
| `yerd restart daemon` | De daemon zelf herstarten. | `yerd restart daemon` |
| `yerd daemon install` | De daemon registreren om bij het opstarten te starten en hem nu starten (alleen [installaties zonder interface](../../guide/headless)). | `yerd daemon install` |
| `yerd daemon start` | De geregistreerde daemon starten. | `yerd daemon start` |
| `yerd daemon stop` | De draaiende daemon stoppen. | `yerd daemon stop` |

## `restart daemon` {#restart-daemon}

```sh
yerd restart daemon
```

::: warning Waarschuwing
`yerd restart daemon` onderbreekt kort alle sites, en ook dit commando zelf, omdat het een client is van de daemon die het herstart.
:::

`yerd update --yes` (zie [Automatisch bijwerken](./update)) herstart de daemon ook, als laatste stap bij het installeren van een nieuwe Yerd-versie. Die herstart loopt via dezelfde OS-servicemechanismen als `restart daemon`, niet via een nieuw `yerdd`-proces dat van nul af aan wordt gestart.

## `daemon install|start|stop` {#daemon-install-start-stop}

Met de desktop-app registreert en beheert de app de daemon (zie [De daemon](../../guide/daemon) voor hoe `yerdd` wordt gestart en bewaakt, en de [pagina over de yerdd-binary](/developer/binaries/yerdd) voor de interne werking). Een [installatie zonder interface](../../guide/headless) heeft geen app, dus doen deze drie lokale commando's hetzelfde werk. Ze praten niet met de daemon, dus ze werken ook als die gestopt is.

```sh
# Linux: as your user, never with sudo
yerd daemon install
yerd daemon stop
yerd daemon start

# macOS: install and start need root (the job is a system LaunchDaemon)
sudo ~/.yerd/bin/yerd daemon install
yerd daemon stop
sudo ~/.yerd/bin/yerd daemon start
```

| Werkwoord | Linux | macOS |
| --- | --- | --- |
| `install` | Schrijft de systemd-gebruikersunit `yerd.service` (onder `$XDG_CONFIG_HOME/systemd/user`, of `~/.config/systemd/user`), voert `systemctl --user enable --now yerd` uit en schakelt lingering in, zodat hij bij het opstarten start zonder dat iemand ingelogd is. Stopt eerst een met de hand gestarte `yerdd`, en start die opnieuw als het registreren van de unit mislukt. Weigert onder `sudo`. Als de systeemconfiguratie `/etc/systemd/user/yerd.service` levert, schrijft het geen gebruikersunit: het verwijdert een unit die Yerd eerder schreef en schakelt de systeemunit in en start die. Een unit die je hebt aangepast blijft staan, en omdat die de systeemunit overschaduwt, wordt die ingeschakeld en gestart (zie [Een unit uit de systeemconfiguratie](../../guide/daemon#a-unit-from-the-system-configuration)). | Uitvoeren met `sudo`. Laat `yerd-helper` `/Library/LaunchDaemons/dev.yerd.daemon.plist` schrijven (eigendom van root, `UserName` = jij) en laden, zodat hij nu en bij het opstarten als jouw gebruiker start. Weigert zolang er een met de hand gestarte `yerdd` draait. |
| `start` | Start de `yerd`-gebruikersservice. | Uitvoeren met `sudo`: laadt de LaunchDaemon opnieuw, wat hem start. Weigert als de geregistreerde job een andere `yerdd` of een ander account draait, in plaats van die over te nemen. Zonder `sudo` en vóór `install` weigert het en verwijst het je naar `sudo <path>/yerd daemon install`. |
| `stop` | Stopt de daemon. Hij blijft uit tot hij gestart wordt of tot de volgende keer opstarten. | Hetzelfde. Uitvoeren zonder `sudo`. |

Gebruik met `sudo` het absolute pad: de `secure_path` daarvan bevat `~/.yerd/bin` niet.

`yerd daemon install` werkt alleen vanuit een installatie zonder interface (een met een `yerd-install-receipt` naast de binaries). Het weigert, zonder iets te veranderen, als:

- de `yerd` die je uitvoerde bij de desktop-app hoort, die de daemon zelf beheert;
- de desktop-app (in `/Applications` of `~/Applications`) of de daemonregistratie ervan (een geladen launchd-agent of de plist ervan) aanwezig is;
- op macOS de LaunchDaemon al voor een ander account geregistreerd is;
- op Linux `yerd.service` al in je unitmap bestaat en een andere `yerdd` draait, of niet door Yerd is geschreven (een unit die Yerd schreef, wordt in plaats daarvan verwijderd als de systeemconfiguratie de unit levert);
- op Linux het installatiepad witruimte, `%`, `$`, aanhalingstekens of backslashes bevat (systemd's `ExecStart=` zou het herschrijven); installeer dan opnieuw met `YERD_INSTALL_DIR` ingesteld op een eenvoudig pad;
- op Linux geen systemd-gebruikersmanager bereikbaar is of de unitmap niet beschrijfbaar is. Dit wordt gecontroleerd voordat een draaiende daemon wordt gestopt, dus die blijft draaien.

Er is geen `daemon uninstall`: [`yerd uninstall`](./uninstall) verwijdert de registratie samen met al het andere.

| Exitcode | Betekenis |
| --- | --- |
| `0` | Klaar. |
| `1` | De servicemanager faalde. Een fout van `yerd-helper` (macOS) sluit af met de eigen code van de helper. |
| `64` | `stop` (of `start` op Linux) werd onder `sudo` uitgevoerd. |
| `75` | De daemon stopte niet op tijd (`stop`, of de met de hand gestarte daemon die `install` op Linux stopt). |
| `77` | Root nodig (`install`/`start` op macOS zonder `sudo`), of mag geen root zijn (`install` op Linux onder `sudo`). |
| `78` | Geen installatie zonder interface, een installatie of registratie van de desktop-app zit in de weg, de macOS-job hoort bij een andere installatie of een ander account, er is nog geen job geregistreerd (`start` op macOS), of de registratie op Linux kan niet doorgaan (een niet-ondersteund teken in het pad, geen systemd-gebruikersmanager, unitmap niet beschrijfbaar). |
