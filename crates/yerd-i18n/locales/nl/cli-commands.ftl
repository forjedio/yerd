### yerd CLI daemon, init and processes commands (keys: cli-commands-*).

## yerd daemon

cli-commands-daemon-unsupported-os = `yerd daemon` wordt alleen ondersteund op macOS en Linux
cli-commands-daemon-install-unsupported-os = `yerd daemon install` wordt alleen ondersteund op macOS en Linux
cli-commands-daemon-start-unsupported-os = `yerd daemon start` wordt alleen ondersteund op macOS en Linux
cli-commands-daemon-package-install = deze yerd hoort bij de desktop-app, die de daemon zelf beheert; `yerd daemon install` is bedoeld voor headless installaties
cli-commands-daemon-linux-install-as-root = voer `yerd daemon install` uit als je eigen gebruiker, niet met sudo: het registreert een systemd-gebruikersservice
cli-commands-daemon-systemd-unsafe-path = { $path } bevat witruimte of een van % $ " ' \, die ExecStart= van systemd zou herschrijven; installeer opnieuw in een eenvoudig pad (stel YERD_INSTALL_DIR in voor het installatiescript) en probeer het opnieuw
cli-commands-daemon-linux-desktop-installed = de desktop-app is geïnstalleerd ({ $path }) en beheert de daemon; verwijder eerst een van de twee installaties
cli-commands-daemon-unit-other-install = { $unit } voert al { $exec } uit, van een andere Yerd-installatie (de desktop-app?); verwijder eerst die installatie
cli-commands-daemon-unit-foreign = { $unit } bestaat, maar is niet door Yerd geschreven; verwijder het en probeer het opnieuw
cli-commands-daemon-no-user-manager = er is geen systemd --user-manager bereikbaar voor deze gebruiker, dus de daemon kan niet worden geregistreerd; log in met een volledige sessie (of schakel linger in) en probeer het opnieuw. De draaiende daemon is niet aangeraakt
cli-commands-daemon-unit-not-writable = { $error }; de draaiende daemon is niet aangeraakt
cli-commands-daemon-install-needs-root =
    om de daemon bij het opstarten te laten starten, zijn rootrechten nodig. Voer uit:
    {"  "}sudo { $yerd } daemon install
cli-commands-daemon-install-needs-sudo-uid = voer `yerd daemon install` via sudo uit vanaf het account waaronder de daemon moet draaien
cli-commands-daemon-macos-desktop-installed = de desktop-app is geïnstalleerd (Yerd.app in /Applications of ~/Applications) en beheert de daemon; verwijder eerst een van de twee installaties
cli-commands-daemon-macos-desktop-agent = de daemon van de desktop-app is voor deze gebruiker bij launchd geregistreerd; verwijder eerst de desktop-app
cli-commands-daemon-job-other-account = de daemon-job is geregistreerd voor een ander account ({ $user }, dat { $yerdd } uitvoert); verwijder eerst die installatie
cli-commands-daemon-hand-started-running = er draait een daemon die je handmatig hebt gestart; voer eerst `yerd daemon stop` uit (als jezelf, zonder sudo)
cli-commands-daemon-job-other-install = de geregistreerde daemon-job voert { $yerdd } uit als { $user }, niet deze installatie; start hem met de yerd van die installatie, of registreer opnieuw met `sudo <this yerd> daemon install`
cli-commands-daemon-job-unreadable = de plist van de geregistreerde daemon-job is niet leesbaar als een plist die Yerd heeft geschreven; registreer opnieuw met `sudo <this yerd> daemon install`
cli-commands-daemon-job-not-registered = er is geen headless daemon-job geregistreerd; voer eerst `sudo { $yerd } daemon install` uit
cli-commands-daemon-start-needs-sudo-uid = voer `yerd daemon start` via sudo uit vanaf het account waaronder de daemon draait
cli-commands-daemon-run-as-user = voer `yerd daemon { $verb }` uit als jezelf, zonder sudo: de daemon draait als jouw gebruiker
cli-commands-daemon-start-needs-root =
    de daemon is een launchd-systeemjob, dus voor het starten zijn rootrechten nodig. Voer uit:
    {"  "}sudo { $yerd } daemon start
cli-commands-daemon-linger-hint =
    linger staat uit, dus de daemon draait alleen zolang je bent ingelogd. Om hem bij het opstarten te starten zonder dat iemand is ingelogd, voer je uit:
    {"  "}sudo loginctl enable-linger { $user }
cli-commands-daemon-stopped = daemon gestopt
cli-commands-daemon-still-running = de daemon draait nog steeds na het stopverzoek
cli-commands-daemon-no-unit-dir = kan de map voor systemd-gebruikersunits niet bepalen ($HOME is niet ingesteld)
cli-commands-daemon-cannot-read = kan { $path } niet lezen: { $error }
cli-commands-daemon-yerdd-missing = { $path } ontbreekt; installeer opnieuw met het installatiescript
cli-commands-daemon-old-did-not-exit = de oude daemon is niet afgesloten; stop hem en probeer het opnieuw
cli-commands-daemon-register-failed = registreren van de daemon is mislukt: { $error }
cli-commands-daemon-register-failed-not-restarted = registreren van de daemon is mislukt: { $error }; de daemon kon niet opnieuw worden gestart: { $restart }
cli-commands-daemon-system-unit-other-yerdd = { $unit } draait { $exec }, niet de { $yerdd } van deze installatie, dus `yerd update` hier werkt de draaiende daemon niet bij
cli-commands-daemon-registered-systemd = systemd-gebruikersservice `yerd` geregistreerd ({ $unit }), die { $yerdd } uitvoert
cli-commands-daemon-running = de daemon draait
cli-commands-daemon-linger-on = linger staat aan, dus hij start bij het opstarten zonder login
cli-commands-daemon-start-failed = starten van de daemon is mislukt: { $error }
cli-commands-daemon-started = daemon gestart
cli-commands-daemon-registered-launchd = launchd-systeemjob { $label } geregistreerd ({ $plist }); de daemon draait als { $user } en start bij het opstarten
cli-commands-daemon-already-running = de daemon draait al
cli-commands-daemon-no-parent-dir = { $path } heeft geen bovenliggende map
cli-commands-daemon-cannot-create = kan { $path } niet aanmaken: { $error }
cli-commands-daemon-cannot-write = kan { $path } niet schrijven: { $error }
cli-commands-daemon-cannot-write-to = kan niet naar { $path } schrijven: { $error }
cli-commands-daemon-helper-failed = yerd-helper kon de daemon-job niet registreren (exitcode { $code })
cli-commands-daemon-helper-signalled = yerd-helper is beëindigd door een signaal

## yerd init

cli-commands-init-answer-yes-or-no = antwoord met j of n
cli-commands-init-no-cwd = kan de huidige map niet bepalen: { $error }
cli-commands-init-aborted = afgebroken ({ $error })
cli-commands-init-applying = { $file } toepassen
cli-commands-init-no-file = geen { $file } hier - voer `yerd init` uit in een terminal om er een te maken
cli-commands-init-nothing-written = Niets geschreven.
cli-commands-init-exported = Instellingen van { $site } geëxporteerd naar { $file }
cli-commands-init-export-no-site = geen enkele site serveert deze map, dus er valt niets te exporteren - voer hier eerst `yerd link` of `yerd init` uit
cli-commands-init-unexpected-reading = onverwacht antwoord bij het lezen van { $file }
cli-commands-init-processes-intro =
    { $count ->
        [one] { $file } definieert { $count } opdracht die Yerd voor deze site onder jouw gebruiker uitvoert:
       *[other] { $file } definieert { $count } opdrachten die Yerd voor deze site onder jouw gebruiker uitvoert:
    }
cli-commands-init-site-root = de hoofdmap van de site
cli-commands-init-process-line = { $name } ({ $kind }, { $mode }, in { $cwd })
cli-commands-init-allow-processes = Deze opdrachten voor deze site laten uitvoeren?
cli-commands-init-node-pin-note = { $file } legt Node { $selector } vast; dat gaat voor op een Node-versie die je hier instelt.
cli-commands-init-ask-site-name = Sitenaam
cli-commands-init-invalid-site-name = { $name } is geen geldige sitenaam
cli-commands-init-ask-php = PHP-versie
cli-commands-init-ask-https = Via HTTPS serveren?
cli-commands-init-ask-node = Node-versie (leeg = niet beheerd, `{ $clear }` wist)
cli-commands-init-ask-services = Services (kommalijst van engine[@versie], bijv. mysql@8.4, redis)
cli-commands-init-ask-domains = Extra domeinen zonder de TLD (kommalijst, bijv. admin.acme, *.acme)
cli-commands-init-ask-extensions = Vereiste PHP-extensies (kommalijst, bijv. redis, imagick)
cli-commands-init-confirm-write = { $file } schrijven en toepassen?
cli-commands-init-domain-has-tld = { $domain } eindigt al op .{ $tld }; voer het in zonder de TLD
cli-commands-init-service-listed-twice = { $engine } staat er twee keer in
cli-commands-init-unexpected-starting =
    { $what ->
        [apply] onverwacht antwoord bij het starten van het toepassen
       *[other] onverwacht antwoord bij het starten van het aanmaken
    }
cli-commands-init-unexpected-polling =
    { $what ->
        [apply] onverwacht antwoord bij het volgen van het toepassen
       *[other] onverwacht antwoord bij het volgen van het aanmaken
    }
cli-commands-init-job-cancelled =
    { $what ->
        [apply] toepassen geannuleerd
       *[other] aanmaken geannuleerd
    }
cli-commands-init-cancelling =
    { $what ->
        [apply] toepassen wordt geannuleerd (nogmaals Ctrl-C om te stoppen met wachten)
       *[other] aanmaken wordt geannuleerd (nogmaals Ctrl-C om te stoppen met wachten)
    }
cli-commands-init-cancel-failed =
    { $what ->
        [apply] kan het toepassen niet annuleren: { $problem }
       *[other] kan het aanmaken niet annuleren: { $problem }
    }
cli-commands-init-unexpected-response = onverwacht antwoord

## yerd processes

cli-commands-processes-must-be-positive = moet groter zijn dan nul
cli-commands-processes-not-a-count = { $value } is geen geheel getal en geen `default`
cli-commands-processes-not-a-switch = { $value } is niet on, off of default
cli-commands-processes-not-a-readiness = { $value } is niet tcp:<port>, file:<path>, delay:<secs> of default
cli-commands-processes-tcp-port-zero = tcp-poort moet groter zijn dan nul
cli-commands-processes-not-a-tcp-port = { $value } is geen TCP-poort
cli-commands-processes-file-needs-path = file: vereist een pad
cli-commands-processes-delay-zero = vertraging moet groter zijn dan nul
cli-commands-processes-not-seconds = { $value } is geen aantal seconden
cli-commands-processes-not-a-signal = { $value } is niet term, int of quit
cli-commands-processes-not-a-field = { $value } is niet een van: { $fields }
cli-commands-processes-nothing-to-change = niets te wijzigen: geef minstens één vlag op (zie yerd processes edit --help)
cli-commands-processes-invalid-name = ongeldige procesnaam { $name }: { $error }
cli-commands-processes-invalid-process = ongeldig proces: { $error }
cli-commands-processes-no-such-process = site { $site } heeft geen proces met de naam { $name }
cli-commands-processes-none-for-site = geen processen geconfigureerd voor { $site }
cli-commands-processes-none = geen processen geconfigureerd
cli-commands-processes-origin-site = site
cli-commands-processes-origin-default = standaard
cli-commands-processes-on = aan
cli-commands-processes-off = uit
cli-commands-processes-site-header = { $site }: { $phase }, inactiviteitstime-out { $minutes } min ({ $idle_origin }), wekken via tunnel/LAN { $wake } ({ $wake_origin })
cli-commands-processes-error = fout: { $error }
cli-commands-processes-none-defined = geen processen gedefinieerd
cli-commands-processes-col-name = NAAM
cli-commands-processes-col-kind = SOORT
cli-commands-processes-col-mode = MODUS
cli-commands-processes-col-state = STATUS
cli-commands-processes-col-pid = PID
cli-commands-processes-col-command = OPDRACHT
cli-commands-processes-detail-ready = gereed: { $ready }
cli-commands-processes-detail-cwd = map: { $cwd }
cli-commands-processes-detail-stop = stoppen: { $signal }, daarna kill na { $secs } s
cli-commands-processes-detail-restarts = herstarts: { $count }
cli-commands-processes-detail-exit-code = exitcode: { $code }
cli-commands-processes-phase-cold = koud
cli-commands-processes-phase-warming-up = opwarmen
cli-commands-processes-phase-ready = gereed
cli-commands-processes-phase-failed = mislukt
cli-commands-processes-phase-stopping = stoppen
cli-commands-processes-state-stopped = gestopt
cli-commands-processes-state-starting = starten
cli-commands-processes-state-running = actief
cli-commands-processes-state-exited = afgesloten
cli-commands-processes-state-failed = mislukt
cli-commands-processes-state-stopping = stoppen
cli-commands-processes-defaults-title = Standaardinstellingen voor siteprocessen:
cli-commands-processes-built-in = (ingebouwd)
cli-commands-processes-built-in-was = (ingebouwd: { $value })
cli-commands-processes-no-log-output = geen loguitvoer
cli-commands-processes-starting = processen voor { $site } worden gestart; wachten tot ze gereed zijn...
cli-commands-processes-restarting = { $name } voor { $site } wordt herstart; wachten tot het gereed is...

cli-commands-adminer-open-failed = kan je browser niet openen ({ $error }); open de URL hierboven zelf binnen 30 seconden
cli-commands-adminer-domain-in-use = in gebruik door { $owner }, dus Adminer wordt daar niet geserveerd; wijzig het met `yerd adminer domain <domein>`
cli-commands-adminer-domain-set = Adminer is nu bereikbaar op { $domain }
cli-commands-adminer-domain-saved = Domein opgeslagen: Adminer is bereikbaar op { $domain } zodra het is geïnstalleerd

## Instellingen uit andere tools importeren
cli-commands-link-import-hint = { $path } heeft instellingen van { $tools }. Voer `yerd init` uit in die map om ze te importeren.
cli-commands-park-import-hint = { $count } projecten hier hebben instellingen van { $tools }.
cli-commands-park-import-bulk = `yerd migrate { $tool }` importeert elke site die { $name } op deze machine kent. Wil je maar één project importeren, voer dan `yerd init` uit in de map ervan.
cli-commands-park-import-each = Voer `yerd init` uit in elke projectmap om het project te importeren.
cli-commands-init-no-file-detected = geen { $file } hier, maar deze map heeft instellingen van { $tools } - voer `yerd init` uit in een terminal om ze te importeren, of `yerd migrate <tool>` om elke site te importeren die een tool kent
cli-commands-init-import-found = Deze map heeft instellingen van { $tools }.
cli-commands-init-import-pick = Uit welke tool importeren?
cli-commands-init-import-pick-invalid = Voer een getal van 1 tot { $count } in.
cli-commands-init-import-preview = Ze zouden zo in { $file } komen:
cli-commands-init-import-confirm = Deze instellingen importeren? (nee start de wizard)
cli-commands-migrate-unexpected = onverwacht antwoord op het verzoek om het importplan
cli-commands-migrate-not-found = Geen installatie van { $tool } gevonden op deze machine.
cli-commands-migrate-unreadable = Er is een installatie van { $tool } op deze machine gevonden, maar die kon niet worden gelezen:
cli-commands-migrate-parked-heading = Geparkeerde mappen:
cli-commands-migrate-already-parked = al geparkeerd
cli-commands-migrate-sites-heading = Sites:
cli-commands-migrate-proxies-heading = Proxy's:
cli-commands-migrate-notes-heading = Niet geïmporteerd:
cli-commands-migrate-not-imported = niet geïmporteerd:
cli-commands-migrate-action-link = wordt gekoppeld
cli-commands-migrate-action-already = al een Yerd-site
cli-commands-migrate-action-parked = geserveerd vanuit de geparkeerde map
cli-commands-migrate-writes = schrijft { $file }
cli-commands-migrate-has-file = heeft al een { $file }, ongewijzigd gelaten
cli-commands-migrate-applies-file = heeft een { $file }, die wordt toegepast
cli-commands-migrate-skipped = overgeslagen: { $reason }
cli-commands-migrate-https = HTTPS
cli-commands-migrate-nothing = Niets te importeren.
cli-commands-migrate-confirm = { $sites } site(s), { $parked } geparkeerde map(pen) en { $proxies } proxy('s) importeren?
cli-commands-migrate-processes-intro = { $count } site(s) declareren processen. Yerd voert deze opdrachten voor je uit:
cli-commands-migrate-allow-processes = Deze opdrachten laten uitvoeren?
cli-commands-migrate-declined = Er is niets geïmporteerd.
cli-commands-migrate-dry-run = Proefrun: er is niets gewijzigd. Voer `yerd migrate { $tool }` uit in een terminal om te bevestigen, of voeg `--yes` toe om zonder vragen te importeren.
cli-commands-worktree-needs-value = { $flag } needs a value
cli-commands-worktree-no-site = the current directory is not inside a site; name one with `--site`
cli-commands-worktree-isolate-share = `share` does not isolate the database; use `yerd worktree db share`
cli-commands-worktree-ready = { $path } is ready.
cli-commands-worktree-none = No worktrees.
cli-commands-worktree-col-parent = PARENT
cli-commands-worktree-col-branch = BRANCH
cli-commands-worktree-col-database = DATABASE
cli-commands-worktree-col-path = PATH
cli-commands-worktree-kept = Kept database { $database } (branch { $branch }); add the branch again with `--db reuse` to use it.
cli-commands-worktree-removed = Removed the worktree. Its branch was kept.
cli-commands-worktree-database-kept = Kept the database { $database }.
cli-commands-worktree-database-dropped = Dropped the database { $database }.
cli-commands-worktree-ask-database = Use the kept database (reuse), start it over and lose its data (reset), or use the main site's (share)?
cli-commands-worktree-ask-remove = Remove { $path }? Any SQLite database file in the folder is deleted too.
cli-commands-worktree-ask-drop = Also drop the database { $database }?
cli-commands-worktree-ask-discard = Discard the uncommitted changes and remove it anyway?
