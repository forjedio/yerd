### yerd CLI output (keys: cli-*).

cli-language-current = Taal: { $name } ({ $code })
cli-language-set = Taal ingesteld op { $name } ({ $code }).

cli-prompt-hint-default-yes = J/n
cli-prompt-hint-default-no = j/N

## Client errors (error.rs)

cli-error-daemon-not-running = daemon draait niet: start `yerdd` ({ $cause })
cli-error-ipc = ipc: { $cause }
cli-error-platform = platform: { $cause }
cli-error-fingerprint = ongeldige CA-vingerafdruk: verwacht 64 hexadecimale tekens in kleine letters

## Top-level dispatch (lib.rs, main.rs)

cli-main-runtime-failed = kan de tokio-runtime niet opbouwen: { $cause }
cli-lib-unix-only = { $command } is alleen beschikbaar op macOS en Linux
cli-lib-service-saved = opgeslagen - herstart om toe te passen: yerd service restart { $service }
cli-lib-update-channel-preview = het { $channel }-kanaal wordt getoond; je opgeslagen voorkeur blijft ongewijzigd - voeg --yes toe om over te schakelen
cli-lib-unexpected-response = onverwacht antwoord: { $response }
cli-lib-unexpected-status-response = onverwacht antwoord op Status: { $response }
cli-lib-unexpected-daemon-response = onverwacht antwoord van de daemon
cli-lib-restart-timeout = time-out bij het wachten tot de daemon weer draait
cli-lib-lan-enable-restart-unconfirmed = LAN inschakelen is opgeslagen, maar de herstart van de daemon kon niet worden bevestigd: { $cause }
cli-lib-lan-disable-restart-unconfirmed = LAN uitschakelen is opgeslagen, maar de herstart van de daemon kon niet worden bevestigd: { $cause }
cli-lib-lan-restart-manually = herstart hem handmatig zodat de wijziging van kracht wordt.
cli-lib-lan-enabled = LAN-toegang ingeschakeld en de daemon is herstart.
cli-lib-lan-next-macos = Volgende stap: installeer de LAN-omleiding (eenmalig, vereist root):
cli-lib-lan-next-macos-ports = (hiervoor is ook `sudo yerd elevate ports` nodig — voer dat eerst uit als je dat nog niet hebt gedaan).
cli-lib-lan-next-linux =
    Zorg dat `sudo yerd elevate ports` is uitgevoerd zodat 80/443 kunnen binden, en open
    80/443/1053 voor je LAN in de firewall van de host (zie `yerd lan status`).
cli-lib-lan-provision = Richt daarna een apparaat in met:  yerd remote-setup
cli-lib-lan-check = Controleer de toegang op elk moment met:  yerd lan status
cli-lib-lan-disabled = LAN-toegang uitgeschakeld en de daemon is herstart (listeners staan weer op loopback).
cli-lib-lan-forwarder-remove = De macOS-LAN-poortforwarder is aparte geprivilegieerde status — verwijder hem met:
cli-lib-lan-forwarder-residual = Tot je dat doet, markeert `yerd lan status` hem als restant.
cli-lib-lan-status-off = LAN-toegang: UIT (sites worden alleen op loopback geserveerd).
cli-lib-lan-status-enable-hint = Schakel het in met:  yerd lan enable
cli-lib-lan-status-residual-note = Let op: als je eerder `sudo yerd elevate lan` hebt uitgevoerd, verwijder dan de overgebleven LAN-forwarder met `sudo yerd unelevate lan`.
cli-lib-lan-status-on = LAN-toegang: AAN (geconfigureerd).
cli-lib-lan-status-address = {"  "}LAN-adres:        { $ip }
cli-lib-lan-status-address-unknown = {"  "}LAN-adres:        <detectie mislukt — antwoorden vallen terug op loopback>
cli-lib-lan-status-bootstrap-listening = {"  "}Bootstrap:        luistert (voer `yerd remote-setup` uit om een apparaat in te richten)
cli-lib-lan-status-bootstrap-unbound = {"  "}Bootstrap:        NIET gebonden (poort bezet? controleer `lan_setup_port`)
cli-lib-lan-status-macos-redirect = {"  "}macOS-omleiding:  voer `sudo yerd elevate lan` (en `elevate ports`) uit als 80/443 nog niet bereikbaar zijn vanaf het LAN.
cli-lib-lan-status-linux-firewall = {"  "}Linux:            zorg dat `sudo yerd elevate ports` is toegepast en dat de firewall van de host vanaf je LAN TCP-poort 80/443, poort 1053 (UDP en TCP), de poort voor installatie op afstand (`lan_setup_port`, standaard TCP 7073) en de poorten van de geopende sites (TCP 7400-7599) toestaat.

## Sites geopend op het lokale netwerk (lan_cmd.rs)

cli-lan-open-url = { $site } is geopend op het lokale netwerk op { $url }
cli-lan-open-scan = Scan dit met een telefoon op hetzelfde netwerk:
cli-lan-open-inactive = { $site } heeft LAN-poort { $port }, maar wordt nog niet geserveerd: de LAN-modus staat uit, of het LAN-adres van deze computer is niet gevonden. Voer `yerd lan status` uit om te zien welke van de twee.
cli-lan-open-unbound = { $site } heeft LAN-poort { $port }, maar de poort kon niet worden geopend. Maak de poort vrij en voer daarna `yerd lan open { $site }` opnieuw uit.
cli-lan-closed = { $site } wordt niet meer geserveerd op het lokale netwerk.
cli-lan-status-sites = {"  "}Open sites:
cli-lan-status-sites-none = {"  "}Open sites:       geen (open er een met `yerd lan open <site>`)
cli-lan-status-site-idle = {"    "}{ $site }  poort { $port } (wordt nu niet geserveerd)
cli-lan-warning-env-url = Waarschuwing: { $key } in .env wijst naar een .{ $tld }-host, dus links of assets die daarmee worden gemaakt laden niet op het apparaat.
cli-lan-warning-vite = Let op: de site gebruikt Vite, waarvan de dev-server op deze machine blijft, dus live reload bereikt het apparaat niet. Stop de dev-server (`npm run dev`) en voer `npm run build` uit om gebouwde assets te serveren.
cli-lib-update-json-unsupported = --json wordt niet ondersteund met `update --yes` (toepassen); gebruik het voor de controle-only `yerd update`
cli-lib-update-channel-set = updatekanaal ingesteld op { $channel }
cli-lib-unexpected-setting-channel = onverwacht antwoord bij het instellen van het updatekanaal
cli-lib-unexpected-checking-updates = onverwacht antwoord bij het controleren op updates
cli-lib-unexpected-staging-update = onverwacht antwoord bij het klaarzetten van de update
cli-lib-unexpected-starting-install = onverwacht antwoord bij het starten van de installatie
cli-lib-unexpected-polling-install = onverwacht antwoord bij het opvragen van de installatiestatus
cli-lib-unexpected-starting-login = onverwacht antwoord bij het starten van de login
cli-lib-unexpected-polling-login = onverwacht antwoord bij het opvragen van de loginstatus
cli-lib-update-stable-unknown = onbekend
cli-lib-update-prerelease-force = je gebruikt pre-release { $current } (nieuwer dan stable { $stable }); automatisch downgraden wordt nog niet ondersteund - installeer de stable build handmatig opnieuw
cli-lib-update-prerelease = op pre-release { $current }, nieuwer dan stable { $stable } - er verandert niets (gebruik --force om te downgraden zodra dat wordt ondersteund)
cli-lib-update-up-to-date = al up-to-date ({ $current })
cli-lib-update-unverified = kon de update-informatie niet controleren: de gegevens van de updateserver kwamen niet overeen met de handtekening. Probeer het over een paar minuten opnieuw.
cli-lib-update-the-update = de update
cli-lib-update-downloading = { $target } downloaden en verifiëren…
cli-lib-update-applier-failed = taak voor het toepassen is mislukt: { $cause }
cli-lib-install-cancelled = installatie geannuleerd
cli-tinker-no-site-here = de huidige map ligt niet in een Yerd-site; geef de site op, bijv. `yerd tinker my-app -e 'User::count()'`
cli-tinker-read-stdin-failed = kon de code niet van stdin lezen: { $error }
cli-tinker-cancelling = uitvoering wordt geannuleerd (druk nogmaals op Ctrl-C om niet langer te wachten)
cli-tinker-cancelled = uitvoering geannuleerd
cli-tinker-unexpected = onverwacht antwoord van de daemon
cli-open-unknown-site = geen site met de naam '{ $site }' — voer `yerd sites` uit om de geregistreerde sites te zien
cli-open-no-site-here = de huidige map ligt niet in een Yerd-site; geef de site op, bijv. `yerd edit my-app`
cli-open-opened = { $site } geopend in { $app }
cli-open-opened-system-editor = { $site } geopend met de standaardapp van het systeem
cli-open-opened-system-terminal = { $site } geopend in de standaardterminal
cli-open-system-default = de standaardapp van het systeem
cli-open-fell-back = { $missing } is niet geïnstalleerd, dus is { $app } gebruikt; kies een andere app in Instellingen
cli-open-unexpected = onverwacht antwoord van de daemon
cli-lib-login-cancelled = login geannuleerd
cli-lib-backup-unreadable = kan back-upbestand { $path } niet lezen: { $cause }
cli-lib-backup-not-file = kan back-upbestand { $path } niet lezen: geen bestand
cli-lib-db-restore-needs-yes = vervangen van de database zonder bevestiging wordt geweigerd; voer opnieuw uit met --yes om niet-interactief door te gaan
cli-lib-db-restore-confirm = Database { $name } vervangen? Als de database bestaat, wordt de huidige staat eerst als snapshot opgeslagen, daarna wordt ze vóór het herstel verwijderd en opnieuw aangemaakt. Typ 'ja' om te bevestigen:
cli-lib-db-restore-confirm-no-snapshot = Database { $name } vervangen? Die wordt vóór het herstel verwijderd en opnieuw aangemaakt, zonder snapshot van de huidige staat. Typ 'ja' om te bevestigen:
cli-lib-db-drop-needs-yes = verwijderen van de database zonder bevestiging wordt geweigerd; voer opnieuw uit met --yes om niet-interactief door te gaan
cli-lib-db-drop-confirm = Database { $name } verwijderen? Dit kan niet ongedaan worden gemaakt. Typ 'ja' om te bevestigen:
cli-lib-db-snapshot-delete-needs-yes = verwijderen van de snapshot zonder bevestiging wordt geweigerd; voer opnieuw uit met --yes om niet-interactief door te gaan
cli-lib-db-snapshot-delete-confirm = Snapshot { $id } van database { $name } verwijderen? Dit kan niet ongedaan worden gemaakt. Typ 'ja' om te bevestigen:
cli-lib-s3-drop-bucket-needs-yes = verwijderen van de bucket zonder bevestiging wordt geweigerd; voer opnieuw uit met --yes om niet-interactief door te gaan
cli-lib-s3-drop-bucket-confirm = Bucket { $name } en alle objecten erin verwijderen? Dit kan niet ongedaan worden gemaakt. Typ 'ja' om te bevestigen:
cli-lib-db-snapshot-keep-saved = opgeslagen - vanaf de volgende snapshot worden { $count } naamloze snapshot(s) per database bewaard
cli-lib-path-unresolvable = kan { $path } niet herleiden: { $cause }
cli-lib-cwd-unresolvable = kan de huidige map niet herleiden: { $cause }
cli-lib-creating-app = { $name } aanmaken in { $path }
cli-lib-link-no-name = kan geen sitenaam afleiden uit '{ $path }'; voer `yerd link <name> { $path }` uit om er zelf een in te stellen
cli-lib-doctor-daemon-down-title = Daemon draait niet
cli-lib-doctor-daemon-down-detail = Kan de yerd-daemon niet bereiken via zijn IPC-socket.
cli-lib-doctor-daemon-down-remedy = start de daemon: yerdd
cli-lib-php-path-hint = → zorg dat { $path } in je PATH staat voor het `php`-commando
cli-lib-php-path-provides = {"  "}(levert ook `php<ver>` en `phpcover`/`php<ver>cover` voor pcov-coverage)
cli-lib-php-path-shadowed = {"  "}let op: `php` verwijst nu naar { $existing } - zet { $path } eerder in PATH om dat te overschrijven

## Site scoping and secrets (site_scope.rs, secret.rs)

cli-scope-daemon-unavailable = kan de yerd-daemon niet bereiken om te controleren of een site aan een PHP-versie is vastgezet — de globale standaard wordt gebruikt
cli-secret-stdin-unreadable = kan het token niet van stdin lezen: { $cause }
cli-secret-missing = geen token opgegeven - geef het mee als argument of via stdin
