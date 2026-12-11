### yerd CLI path, node, exec and multi-call shims (keys: cli-shims-*).

cli-shims-dirs-unresolved = kan de yerd-mappen niet herleiden: { $error }
cli-shims-path-bin-dir-fallback = de bin-map van yerd
cli-shims-path-unsupported-platform = `yerd path` wordt nog niet ondersteund op dit platform — voeg { $hint } handmatig toe aan PATH
cli-shims-path-shell-undetected = kan je shell niet detecteren via $SHELL. Voeg dit toe aan het opstartbestand van je shell:
cli-shims-path-home-unset = $HOME is niet ingesteld
cli-shims-path-added-after-tool = { $dir } toegevoegd aan je PATH. Open een nieuwe terminal om geïnstalleerde tools te gebruiken.
cli-shims-path-file-changed = bestand is op schijf gewijzigd sinds het werd gelezen
cli-shims-path-already-configured = PATH is al geconfigureerd — niets te doen.
cli-shims-path-no-block = geen yerd-PATH-blok gevonden — niets te verwijderen.
cli-shims-path-added-to = Toegevoegd aan { $file }
cli-shims-path-removed-from = Verwijderd uit { $file }
cli-shims-path-dirs-joiner = {" "}en{" "}
cli-shims-path-now-on-path = { $count ->
    [one] { $dirs } staat nu in PATH voor nieuwe shells. Open een nieuwe terminal, of voer uit:
   *[other] { $dirs } staan nu in PATH voor nieuwe shells. Open een nieuwe terminal, of voer uit:
}
cli-shims-path-open-new-terminal = Open een nieuwe terminal om de wijziging door te voeren.
cli-shims-node-daemon-unreachable = kan de yerd-daemon niet bereiken om het Node-project te bepalen — draait hij wel?
cli-shims-node-no-site = geen site met de naam '{ $name }' — voer `yerd sites` uit
cli-shims-node-missing-tool = beheerde { $tool } ontbreekt op { $path } — installeer Node { $version } opnieuw
cli-shims-node-exec-failed = kan beheerde { $tool } niet uitvoeren: { $error }
cli-shims-node-list-default = { $version } (standaard)
cli-shims-composer-missing = Composer is niet geïnstalleerd — installeer het via de pagina Tools (of voer `yerd install tool composer` uit)
cli-shims-no-supported-default-php = Geen ondersteunde standaard-PHP-versie. Legacy-versies (7.4 / 8.0 / 8.1) kunnen niet de standaard zijn - installeer een ondersteunde versie (bijv. `yerd install php 8.4`), of roep een legacy-versie expliciet aan, bijv. `php7.4`.
cli-shims-no-php-installed = geen PHP geïnstalleerd - voer `yerd install php <version>` uit
cli-shims-exec-no-site = geen site met de naam '{ $name }' — voer `yerd sites` uit om de geregistreerde sites te zien
cli-shims-exec-daemon-unreachable = kan de yerd-daemon niet bereiken om die site op te zoeken — draait hij wel?
cli-shims-exec-pinned-php-missing = deze site is vastgezet op PHP { $version }, maar die is niet geïnstalleerd — voer `yerd install php { $version }` uit
cli-shims-exec-resolution-failed = taak voor het bepalen van PHP is mislukt: { $error }
cli-shims-php-binary-missing = PHP-binary niet gevonden op { $path } ({ $error }) — installeer opnieuw met `yerd install php`
cli-shims-exec-failed = kan { $path } niet uitvoeren: { $error }
cli-shims-debug-missing-cli-ini = De CLI-php.ini van Yerd ontbreekt. Draait Yerd, herstart het dan (`yerd restart daemon`, of sluit de app en open hem opnieuw); draait het niet, start Yerd dan (open de app, of start de achtergrondservice). Wacht tot het opstarten klaar is en probeer het opnieuw
cli-shims-debug-php-binary-missing = PHP-binary niet gevonden op { $path } ({ $error }) - installeer opnieuw met `yerd install php { $version }`
cli-shims-debug-not-downloaded = Xdebug is nog niet gedownload voor PHP { $version } - voer eenmalig `yerd xdebug on { $version }` uit. Dat schakelt ook webdebugging in en herstart de pool van die versie; voer daarna `yerd xdebug off { $version }` uit als je het alleen voor de CLI wilt (de download blijft bewaard)
cli-shims-debug-not-built = Xdebug is niet gebouwd voor PHP { $version } op dit platform
cli-shims-debug-read-cli-ini-failed = kan de CLI-php.ini van Yerd { $path } niet lezen: { $error }
cli-shims-debug-already-loaded-named = Xdebug is al geladen voor PHP { $version } door een handmatig geregistreerde extensie - verwijder die met `yerd php ext remove { $version } { $name }` of gebruik gewoon `php`
cli-shims-debug-already-loaded = Xdebug is al geladen voor PHP { $version } door een handmatig geregistreerde extensie - verwijder die met `yerd php ext remove { $version } <name>` (zie `yerd php ext list`) of gebruik gewoon `php`
cli-shims-debug-unsafe-ini-path = kan Xdebug niet laden: { $path } is niet veilig als ini-waarde (het moet geldige UTF-8 zijn zonder stuurtekens) - verplaats de datamap van Yerd naar een pad zonder die tekens
cli-shims-write-failed = kan { $path } niet schrijven: { $error }
cli-shims-debug-legacy = Xdebug is niet gebouwd voor legacy-PHP { $version } (< 8.2). Gebruik een ondersteunde PHP-versie.
cli-shims-debug-php-not-installed = PHP { $version } is niet geïnstalleerd - voer `yerd install php { $version }` uit
cli-shims-php-binary-missing-version = PHP-binary niet gevonden op { $path } ({ $error }) — installeer opnieuw met `yerd install php { $version }`
cli-shims-cover-pcov-legacy = pcov is niet gebouwd voor niet meer ondersteunde legacy-PHP { $version } (< 8.2), dus coverage is daar nooit beschikbaar
cli-shims-cover-pcov-missing = pcov is niet geïnstalleerd voor PHP { $version } — installeer PHP opnieuw of wacht op de download op de achtergrond
cli-shims-cover-read-cli-ini-failed = kan de CLI-php.ini van Yerd niet lezen: { $error }
cli-shims-cover-unsafe-ini-path = kan pcov niet inschakelen: { $path } is niet veilig als ini-waarde (geen stuurtekens, `;` of `#`, en het moet geldige UTF-8 zijn) - verplaats de datamap van Yerd naar een pad zonder die tekens
cli-shims-cover-legacy = codecoverage is niet beschikbaar voor PHP { $version }: pcov is niet gebouwd voor niet meer ondersteunde legacy-versies (< 8.2). Gebruik een ondersteunde PHP-versie.
cli-shims-php-not-installed = PHP { $version } is niet geïnstalleerd — voer `yerd install php { $version }` uit
cli-shims-cli-cover-ignored = YERD_COVER=1 genegeerd ({ $reason }); er wordt zonder coverage uitgevoerd
cli-shims-laravel-missing = de Laravel-installer is niet geïnstalleerd — installeer hem via de pagina Tools (of voer `yerd install tool laravel` uit)
cli-shims-wp-cli-missing = WP-CLI is niet geïnstalleerd — installeer het via de pagina Tools (of voer `yerd install tool wp-cli` uit)
cli-shims-wp-prepend-unavailable = de starthulp voor WP-CLI kon niet worden geschreven ({ $error }); subcommando's die WP-CLI opnieuw starten, kunnen mislukken. Werk WP-CLI bij naar 3.0 of nieuwer om dit te voorkomen
cli-shims-tool-not-installed = { $tool } is niet geïnstalleerd
cli-shims-tool-no-node-default = er is geen standaard-Node-versie ingesteld
cli-shims-tool-config-too-new = yerd.toml is geschreven door een nieuwere Yerd (configschema v{ $found }, deze yerd leest v{ $current }); werk Yerd bij zodat de CLI overeenkomt met de daemon
cli-shims-tool-config-unreadable = kan yerd.toml niet lezen: { $error }
cli-shims-tool-unavailable = { $name } is niet beschikbaar ({ $error }) — installeer het opnieuw via de pagina Tools
cli-shims-tool-exec-failed = kan { $path } niet uitvoeren ({ $error }) — installeer { $name } opnieuw via de pagina Tools
cli-shims-service-not-installed = { $service } is niet geïnstalleerd - voer `yerd service install { $id } <version>` uit (zie `yerd service available`)
cli-shims-service-client-missing = `{ $name }` zit niet in de geïnstalleerde { $service } { $version }-build
