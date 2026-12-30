### Daemon (yerdd) sites messages (keys: daemon-*).

## Site, proxy, rule, domain and group mutations (mutate.rs).

daemon-mutate-no-site = geen site met de naam { $name }
daemon-mutate-no-site-is-proxy = geen site met de naam { $name } ({ $name } is een proxy - deze opdracht geldt alleen voor sites)
daemon-mutate-unsupported-request = niet-ondersteund verzoek
daemon-mutate-park-needs-path = parkeren vereist een pad
daemon-mutate-parked = { $path } geparkeerd
daemon-mutate-already-parked = { $path } is al geparkeerd
daemon-mutate-link-needs-path = koppelen vereist een pad
daemon-mutate-invalid-site-name = ongeldige sitenaam: { $error }
daemon-mutate-already-linked = site is al gekoppeld: { $name }
daemon-mutate-linked = { $name } gekoppeld
daemon-mutate-unparked = parkeren van { $path } opgeheven
daemon-mutate-not-parked = { $path } was niet geparkeerd
daemon-mutate-unlink-parked = { $name } is een geparkeerde site, geen gekoppelde; hef in plaats daarvan het parkeren van de map op
daemon-mutate-unlinked = koppeling van { $name } verwijderd
daemon-mutate-lan-opened = { $name } geopend op het lokale netwerk op poort { $port }
daemon-mutate-lan-closed = { $name } gesloten op het lokale netwerk
daemon-mutate-lan-no-free-port = geen vrije LAN-poort meer (7400-7599); sluit eerst een site op het lokale netwerk
daemon-mutate-uses-php = { $name } gebruikt nu PHP { $version }
daemon-mutate-proxy-loop = proxydoel mag geen .{ $tld }-host zijn (routeringslus)
daemon-mutate-invalid-proxy-target = ongeldig proxydoel: { $error }
daemon-mutate-name-taken = er bestaat al een site of proxy met de naam { $name }
daemon-mutate-domain-routed = { $domain } verwijst al naar { $owner }
daemon-mutate-proxy-added = proxy { $name } -> { $url } toegevoegd
daemon-mutate-no-proxy = geen proxy met de naam { $name }
daemon-mutate-proxy-removed = proxy { $name } verwijderd
daemon-mutate-proxy-updated = proxy { $name } -> { $url } bijgewerkt
daemon-mutate-invalid-rule-prefix = ongeldig regelprefix: { $error }
daemon-mutate-proxy-rule-exists = site { $name } heeft al een proxyregel voor { $prefix }
daemon-mutate-proxy-rule-added = proxyregel { $name }{ $prefix } -> { $url } toegevoegd
daemon-mutate-no-proxy-rule = site { $name } heeft geen proxyregel voor { $prefix }
daemon-mutate-rule-managed = { $name }{ $prefix } wordt beheerd door de { $service }-service; wijzig in plaats daarvan de poort van de service (yerd service set-port { $id } <port>)
daemon-mutate-proxy-rule-updated = proxyregel { $name }{ $prefix } -> { $url } bijgewerkt
daemon-mutate-proxy-rule-removed = proxyregel { $name }{ $prefix } verwijderd
daemon-mutate-invalid-route-rule = ongeldige routeringsregel: { $error }
daemon-mutate-route-rule-exists = site { $name } heeft al een routeringsregel voor { $prefix }
daemon-mutate-route-added = route { $name }{ $prefix } -> { $target } toegevoegd
daemon-mutate-no-route-rule = site { $name } heeft geen routeringsregel voor { $prefix }
daemon-mutate-route-removed = route { $name }{ $prefix } verwijderd
daemon-mutate-invalid-process = ongeldig proces: { $error }
daemon-mutate-invalid-processes = ongeldige processen: { $error }
daemon-mutate-process-exists = site { $name } heeft al een proces met de naam { $process }
daemon-mutate-process-added = proces { $process } toegevoegd aan { $name }
daemon-mutate-no-process = site { $name } heeft geen proces met de naam { $process }
daemon-mutate-process-updated = proces { $process } van { $name } bijgewerkt
daemon-mutate-process-removed = proces { $process } verwijderd uit { $name }
daemon-mutate-not-framework-site = { $name } is geen { $framework }-site
daemon-mutate-port-taken-by-process = proces { $process } wacht al op poort { $port }; verwijder het of geef het weer de naam { $server }
daemon-mutate-app-server-on = Yerd serveert { $name } nu op poort { $port }
daemon-mutate-app-server-off = Yerd serveert { $name } niet meer
daemon-mutate-invalid-process-settings = ongeldige procesinstellingen: { $error }
daemon-mutate-process-settings-updated = procesinstellingen voor { $name } bijgewerkt
daemon-mutate-invalid-process-defaults = ongeldige standaardinstellingen voor siteprocessen: { $error }
daemon-mutate-process-defaults-updated = standaardinstellingen voor siteprocessen bijgewerkt
daemon-mutate-no-site-or-proxy = geen site of proxy met de naam { $name }
daemon-mutate-invalid-header = ongeldige response-header: { $error }
daemon-mutate-header-replaced = header { $header } op { $name } vervangen
daemon-mutate-header-set = header { $header } op { $name } ingesteld
daemon-mutate-no-header = { $name } heeft geen header { $header }
daemon-mutate-header-removed = header { $header } verwijderd van { $name }
daemon-mutate-invalid-domain = ongeldig domein: { $error }
daemon-mutate-domain-added = { $domain } toegevoegd aan { $name }
daemon-mutate-not-a-domain = { $domain } is geen domein van { $name }
daemon-mutate-keep-one-domain = { $name } moet ten minste één exact domein houden
daemon-mutate-domain-removed = { $domain } verwijderd uit { $name }
daemon-mutate-primary-wildcard = een primair domein moet exact zijn, geen wildcard
daemon-mutate-primary-set = primair domein van { $name } is { $domain }
daemon-mutate-domains-reset = domeinen van { $name } teruggezet naar standaard
daemon-mutate-group-name-empty = groepsnaam mag niet leeg zijn
daemon-mutate-group-reserved = "{ $name }" is een gereserveerde groepsnaam
daemon-mutate-group-exists = groep bestaat al: { $name }
daemon-mutate-group-created = groep { $name } aangemaakt
daemon-mutate-group-deleted = groep { $name } verwijderd
daemon-mutate-not-a-group = { $name } was geen groep
daemon-mutate-group-order-invalid = groepsvolgorde moet een permutatie van de bestaande groepen zijn
daemon-mutate-groups-reordered = groepen opnieuw gerangschikt
daemon-mutate-no-group = geen groep met de naam { $name }
daemon-mutate-site-grouped = { $site } toegevoegd aan { $group }
daemon-mutate-site-ungrouped = { $site } uit groep gehaald
daemon-mutate-site-name-empty = sitenaam mag niet leeg zijn
daemon-mutate-site-starred = { $site } met ster gemarkeerd
daemon-mutate-site-unstarred = ster van { $site } verwijderd
daemon-mutate-external-app-invalid = ongeldige app-keuze: { $error }
daemon-mutate-external-app-terminal-global = de terminalvoorkeur is globaal en kan niet per site worden ingesteld
daemon-mutate-external-app-set = { $kind }-voorkeur bijgewerkt voor { $slot }
daemon-mutate-group-renamed = groep { $from } hernoemd naar { $to }

## Project file (.yerd.toml) export and apply jobs (project_file.rs).

daemon-project-no-site-at = geen site op { $path }
daemon-project-belongs-to-site = { $path } hoort bij site { $site }; exporteer in plaats daarvan die site
daemon-project-no-site-named = geen site met de naam '{ $name }'
daemon-project-site-moved = site { $site } serveert { $path } niet meer; exporteer hem opnieuw
daemon-project-file-exists = { $path } bestaat al; voer `yerd init` opnieuw uit om het toe te passen
daemon-project-no-file = geen { $file } in { $path }
daemon-project-no-name = kan geen sitenaam afleiden uit { $path }; stel `name` in in { $file }
daemon-project-name-busy = er wordt al een site met de naam "{ $name }" aangemaakt of toegepast
daemon-project-items-failed = { $count ->
    [one] { $count } item kon niet worden toegepast
   *[other] { $count } items konden niet worden toegepast
}
daemon-project-cancelled = geannuleerd
daemon-project-done = klaar: { $applied } toegepast, { $unchanged } ongewijzigd, { $warnings } waarschuwing(en), { $failed } mislukt
daemon-project-verb-applied = toegepast
daemon-project-verb-installed = geïnstalleerd
daemon-project-verb-started = gestart
daemon-project-verb-unchanged = ongewijzigd
daemon-project-skipped = { $label }: { $message }; overgeslagen
daemon-project-linked = { $name } gekoppeld
daemon-project-linked-as = deze map is gekoppeld als { $site }, dus `name = "{ $declared }"` wordt niet toegepast
daemon-project-site = site { $name }
daemon-project-link-as-failed = koppelen als { $name }: { $message }
daemon-project-not-routed = { $path } is gekoppeld maar wordt niet gerouteerd
daemon-project-kept-from-parked = { $what } (behouden van de geparkeerde site)
daemon-project-web-root = webroot { $path }
daemon-project-domain = domein { $domain }
daemon-project-header = header { $name }
daemon-project-proxy-rule = proxyregel { $prefix } -> { $target }
daemon-project-idle-timeout = inactiviteitstime-out { $minutes } min
daemon-project-process = proces { $name }
daemon-project-process-order = procesvolgorde
daemon-project-processes-unconfirmed = { $count ->
    [one] { $count } proces uit { $file } overgeslagen: niet bevestigd (voer yerd init uit in een terminal of pas het toe vanuit de Yerd-app om de opdrachten te controleren)
   *[other] { $count } processen uit { $file } overgeslagen: niet bevestigd (voer yerd init uit in een terminal of pas ze toe vanuit de Yerd-app om de opdrachten te controleren)
}
daemon-project-process-trust-failed = procesvertrouwen: { $message }
daemon-project-legacy-php = { $label } is een legacy-versie en is niet geïnstalleerd; voer `yerd install php { $version } --legacy` uit en daarna opnieuw `yerd init`
daemon-project-install = { $what } installeren
daemon-project-install-failed = { $what } installeren: { $message }
daemon-project-unexpected-reply = { $what }: onverwacht antwoord { $reply }
daemon-project-unexpected = onverwacht antwoord { $reply }
daemon-project-node-pinned = { $file } legt Node { $pinned } vast, wat voorgaat op node = "{ $selector }"
daemon-project-start = { $engine } starten
daemon-project-start-failed = { $engine } starten: { $message }
daemon-project-service-mismatch = { $engine } { $current } is geïnstalleerd, maar { $file } vraagt om { $prefix }; wissel met `yerd service change-version { $engine } <version>`
daemon-project-service-unavailable = er is geen { $engine }-versie die overeenkomt met { $prefix } beschikbaar voor dit platform
daemon-project-ext-php-missing = kan extensies niet controleren: PHP { $php } is niet geïnstalleerd
daemon-project-ext-no-modules = kan extensies niet controleren: PHP { $php } heeft zijn modules niet opgesomd
daemon-project-ext = extensie { $name }
daemon-project-ext-pcov = extensie { $name } (alleen CLI: voer tests uit met `phpcover`)
daemon-project-ext-xdebug-off = extensie xdebug staat uit voor PHP { $php }; zet het aan met `yerd xdebug on { $php }`
daemon-project-ext-missing = extensie { $name } is niet beschikbaar in PHP { $php }; voeg het toe met `yerd php ext add { $php } <path-to.so>`
daemon-project-https-on = HTTPS aan
daemon-project-https-off = HTTPS uit

## Site processes (site_processes/).

daemon-processes-stopped-early = { $name } is gestopt voordat het klaar was
daemon-processes-none = site { $site } heeft geen processen
daemon-processes-shutting-down = Yerd wordt afgesloten
daemon-processes-site-stopped-early = de processen van { $site } zijn gestopt voordat ze klaar waren
daemon-processes-gone = de processen van { $site } zijn verdwenen
daemon-processes-a-process = een proces
daemon-processes-still-starting = nog steeds bezig met starten na { $seconds } s ({ $running } draait); controleer yerd processes list
daemon-processes-still-stopping = site { $site }: nog steeds bezig met stoppen na { $seconds } s: { $names }
daemon-processes-runs-once = { $name } draait eenmalig, dus er valt niets te herstarten
daemon-processes-manual-refused = { $process } is een handmatig proces, dus AI-agents kunnen het niet starten of herstarten. Start het zelf vanuit Yerd of met `yerd processes start`
daemon-processes-all-manual-refused = Alle processen van { $site } zijn handmatige processen, dus AI-agents kunnen er geen starten. Start ze zelf vanuit Yerd of met `yerd processes start`
daemon-processes-busy = de processen van { $site } worden gestart of gestopt; herstart { $name } zodra ze draaien
daemon-processes-name-still-starting = { $name } is na { $seconds } s nog steeds bezig met starten; controleer yerd processes list
daemon-processes-config-invalid = configuratie valideren is mislukt: { $error }
daemon-processes-config-save-failed = configuratie opslaan is mislukt: { $error }
daemon-processes-pidfile-unreadable = { $name } kon niet starten: het pidfile van een eerdere run is onleesbaar ({ $message }); herstel de leestoegang ervan en start { $name } opnieuw, en verwijder het pas als je zeker weet dat de processen van die run weg zijn
daemon-processes-old-group-stuck = { $name } kon niet starten: processen van een eerdere run (procesgroep { $pgid }) draaien na { $seconds } s nog steeds; stop ze en start { $name } opnieuw
daemon-processes-read-failed = kan { $path } niet lezen: { $error }
daemon-processes-no-launch-env = er is nog geen startomgeving beschikbaar
daemon-processes-build-failed = kan de opdracht niet opbouwen: { $error }
daemon-processes-log-failed = kan het logbestand niet openen: { $error }
daemon-processes-spawn-failed = kan niet starten: { $error }
daemon-processes-strays-survived = { $name } liet processen achter die SIGKILL hebben overleefd
daemon-processes-failed = { $name } is mislukt ({ $reason })
daemon-processes-run-timeout = { $name } is niet binnen { $seconds } s klaar
daemon-processes-not-ready = niet klaar binnen { $seconds } s
daemon-processes-kept-failing = { $name } bleef mislukken
daemon-processes-restart-strays = { $name } kon niet worden herstart: de oude processen hebben SIGKILL overleefd
daemon-processes-exited = { $name } is afgesloten ({ $reason })
daemon-processes-failed-to-start = siteprocessen konden niet starten

## Insights, dumps and Xdebug (insights.rs, dump_server.rs, xdebug.rs).

daemon-insights-site-empty = sitenaam is leeg
daemon-insights-save-failed = configuratie opslaan is mislukt: { $error }
daemon-insights-thresholds-invalid = drempels moeten minstens 1 zijn, en het minimum voor duplicaten minstens 2
daemon-insights-no-request = geen vastgelegd verzoek { $id }
daemon-insights-read-failed = Insights lezen is mislukt: { $error }
daemon-insights-read-task-failed = taak voor Insights lezen is mislukt: { $error }
daemon-insights-invalid-key = ongeldige probleemsleutel `{ $key }`
daemon-insights-clear-failed = Insights wissen is mislukt: { $error }
daemon-insights-clear-task-failed = taak voor Insights wissen is mislukt: { $error }
daemon-dumps-unknown-feature = onbekende dumpfunctie: { $feature }
daemon-dumps-port-zero = poort van de dumpserver mag niet nul zijn
daemon-dumps-port-bind-failed = kan poort { $port } van de dumpserver niet binden: { $error }
daemon-xdebug-legacy = Xdebug is niet beschikbaar voor legacy-PHP { $version }
daemon-xdebug-not-built = Xdebug is niet gebouwd voor PHP { $version } op { $os }/{ $arch }
daemon-xdebug-stage-timeout = time-out bij het downloaden of testen van Xdebug voor PHP { $version } na { $seconds }s; er is niets gewijzigd
daemon-xdebug-download-failed = kan Xdebug voor PHP { $version } niet downloaden: { $error }
daemon-xdebug-load-failed = Xdebug laden in PHP { $version } is mislukt: { $error }
daemon-xdebug-shutting-down = de daemon wordt afgesloten; er is niets gewijzigd
daemon-xdebug-php-missing = PHP { $version } is niet geïnstalleerd - voer `yerd install php { $version }` uit
daemon-xdebug-install-failed = kan Xdebug voor PHP { $version } niet installeren: { $error }
daemon-xdebug-library-missing = de Xdebug-bibliotheek voor PHP { $version } ontbreekt; er is niets gewijzigd, probeer het opnieuw om hem opnieuw te downloaden
daemon-xdebug-restart-failed = Xdebug-instellingen opgeslagen, maar PHP { $version } herstarten is mislukt: { $error }. Herlaad een site die PHP { $version } gebruikt om het met de nieuwe instellingen te starten, of voer `yerd restart php { $version }` uit om het opnieuw te proberen
daemon-xdebug-output-dir-failed = kan de Xdebug-uitvoermap { $path } niet aanmaken: { $error }. Profile-, trace- en gcstats-bestanden worden daar weggeschreven; zorg dat hij als map kan worden aangemaakt (verwijder bijvoorbeeld een bestand op dat pad) en probeer het opnieuw. Er is niets gewijzigd
daemon-xdebug-hand-registered = er is een handmatig geregistreerde Xdebug (`{ $name }`) geladen voor PHP { $version }; verwijder die eerst met `yerd php ext remove { $version } { $name }`

## WordPress and Laravel app sites (wordpress_*.rs, laravel_app.rs).

daemon-wp-no-site = geen site met de naam "{ $site }"
daemon-wp-not-wordpress = "{ $site }" is geen WordPress-site
daemon-wp-cli-missing = WP-CLI is niet geïnstalleerd
daemon-wp-php-missing = PHP { $version } is niet geïnstalleerd
daemon-tinker-no-site = geen site met de naam "{ $site }"
daemon-tinker-empty = er is geen code om uit te voeren
daemon-tinker-too-large = de code is groter dan { $max } KB
daemon-tinker-not-laravel = "{ $site }" is geen Laravel-site (geen artisan-bestand in de projectmap)
daemon-tinker-not-installed = Tinker is niet geïnstalleerd in "{ $site }"; voer `composer require laravel/tinker` uit in het project
daemon-wp-list-users-failed = kan de WordPress-beheerders niet ophalen: { $error }
daemon-wp-auto-login-off = automatisch inloggen bij WordPress is niet ingeschakeld voor "{ $site }"
daemon-wp-login-unavailable = inloggen met één klik bij WordPress is niet beschikbaar tijdens deze opstart
daemon-app-route-rules-unsupported = { $name } is een { $framework }-site; de eigen server regelt de routering, dus routeringsregels zijn niet van toepassing

## Instellingen uit andere tools importeren
daemon-migrate-reason-not-in-project-file = .yerd.toml heeft hier geen instelling voor
daemon-migrate-reason-whole-host-proxy = een proxy voor een hele host; de bulkimport maakt die opnieuw aan als Yerd-proxy
daemon-migrate-reason-database-not-created = Yerd declareert de dienst, maar maakt de database niet aan
daemon-migrate-reason-service-unsupported = Yerd draait deze dienst niet
daemon-migrate-reason-runtime-unsupported = Yerd biedt deze runtime niet aan
daemon-migrate-reason-process-field-ignored = Yerd-processen hebben geen equivalent voor dit veld
daemon-migrate-reason-unsafe-value = de waarde kwam niet door een veiligheidscontrole
daemon-migrate-reason-invalid-value = de waarde is niet geldig in Yerd
daemon-migrate-reason-claimed = al in gebruik door "{ $by }"
daemon-migrate-reason-pin-file-wins = het Node-versiebestand van het project noemt een andere versie, en Yerd volgt dat bestand
daemon-migrate-reason-conflicting = botst met een andere instelling
daemon-migrate-reason-parked-alias = een link naar de geparkeerde map "{ $folder }", die Yerd alleen onder zijn eigen naam serveert, dus deze naam wordt niet opnieuw aangemaakt
daemon-migrate-reason-unreadable = kon niet worden gelezen: { $message }
daemon-migrate-read-too-large = het bestand is te groot
daemon-migrate-read-refused = het bestand staat buiten zijn map of is geen gewoon bestand
daemon-migrate-conflict-name-taken = de naam is al in gebruik door "{ $by }"
daemon-migrate-conflict-folder-missing = de map bestaat niet meer
daemon-migrate-conflict-invalid-name = de naam is geen geldige Yerd-naam
daemon-migrate-conflict-invalid-upstream = het doel is geen http(s)://host[:poort]-adres
daemon-migrate-conflict-linked-elsewhere = een link met deze naam wijst naar een andere map
daemon-migrate-no-registry = { $tool } heeft geen sitelijst om uit te importeren; importeer de instellingen per project
daemon-migrate-source-missing = Er is geen installatie van { $tool } op deze machine gevonden, of die kon niet worden gelezen
daemon-migrate-parked = { $path } geparkeerd
daemon-migrate-linked = gekoppeld
daemon-migrate-skipped-conflict = overgeslagen: { $reason }
daemon-migrate-skipped-park-failed = overgeslagen: de geparkeerde map kon niet worden geregistreerd
daemon-migrate-has-project-file = heeft al een { $file }, ongewijzigd gelaten
daemon-migrate-proxy-added = proxy toegevoegd naar { $url }
daemon-migrate-done = klaar: { $sites } site(s) en { $proxies } proxy('s) geïmporteerd, { $warnings } waarschuwing(en), { $failed } mislukt
