### yerd doctor diagnoses (keys: doctor-*).

doctor-bin-not-on-path-title = De bin-map van Yerd staat niet in je PATH
doctor-bin-not-on-path-detail = Er is een dev-tool geïnstalleerd, maar de commando's ervan werken pas in je shell als de bin-map van Yerd in PATH staat.
doctor-all-good-title = Alle controles geslaagd
doctor-all-good-detail = Daemon, poorten, DNS, CA en PHP zien er gezond uit.

doctor-proxy-unreachable-title = Uitgaande proxy onbereikbaar
doctor-proxy-unreachable-default = de ingestelde proxy
doctor-proxy-unreachable-detail = De downloads en updatecontroles van Yerd lopen via { $proxy }, die geen verbinding accepteerde.
doctor-proxy-pac-title = Automatische proxyconfiguratie is niet bruikbaar
doctor-proxy-pac-detail = Je systeem kiest een proxy via een PAC-script of WPAD, wat Yerd niet kan evalueren, dus maakt Yerd direct verbinding. Stel de proxy handmatig in, of draai een lokale PAC-bewuste proxy zoals px en laat Yerd daarnaar wijzen.

doctor-ca-not-trusted-title = Lokale CA niet vertrouwd
doctor-ca-not-trusted-detail = HTTPS-sites tonen certificaatwaarschuwingen totdat de CA wordt vertrouwd.
doctor-browser-untrusted-title = Browsers vertrouwen de lokale CA niet
doctor-browser-untrusted-detail-macos = Firefox heeft een eigen certificaatopslag, los van de systeemsleutelhanger, en toont dus HTTPS-waarschuwingen op .{ $tld }-sites totdat de CA daar is toegevoegd.
doctor-browser-untrusted-detail-other = Brave, Chrome en Firefox hebben een eigen certificaatopslag, los van die van het systeem, en tonen dus HTTPS-waarschuwingen op .{ $tld }-sites totdat de CA daar is toegevoegd.
doctor-certutil-missing-title = Kan browservertrouwen niet instellen (certutil ontbreekt)
doctor-certutil-missing-detail-macos = Browsers vertrouwen de lokale CA pas als certutil is geïnstalleerd: `brew install nss` (Homebrew) of `sudo port install nss` (MacPorts). Installeer het en voer daarna Vertrouwen opnieuw uit.
doctor-certutil-missing-detail-other = Browsers vertrouwen de lokale CA pas als certutil is geïnstalleerd: libnss3-tools (Debian/Ubuntu/Zorin), nss-tools (Fedora), nss (Arch) of `brew install nss` (macOS). Installeer het en voer daarna Vertrouwen opnieuw uit.
doctor-php-ca-title = PHP vertrouwt de lokale CA niet
doctor-php-ca-detail = HTTPS-aanroepen vanuit PHP naar .{ $tld }-sites mislukken met cURL-fout 60 totdat de CA-bundel opnieuw is opgebouwd. Herstart Yerd als het blijft mislukken.
doctor-resolver-missing-title = Resolver niet geïnstalleerd
doctor-resolver-missing-detail = *.{ $tld } wordt niet naar de DNS-responder van Yerd ({ $addr }) gerouteerd.
doctor-resolver-elsewhere-title = Resolver wijst ergens anders heen
doctor-resolver-elsewhere-detail = *.{ $tld } wordt naar { $actual } gerouteerd, niet naar de DNS-responder van Yerd ({ $addr }).
doctor-stale-resolver-title = Verouderde resolver voor .{ $tld }
doctor-stale-resolver-detail = Er staat nog een Yerd-resolver voor *.{ $tld } in { $path }, maar Yerd serveert nu .{ $current }.
doctor-tld-not-resolving-title = TLD wordt niet naar Yerd opgelost
doctor-tld-not-resolving-detail-macos = { $host } wordt niet naar deze machine opgelost, hoewel de resolver voor *.{ $tld } naar Yerd wijst. macOS geeft misschien nog een antwoord uit de cache, of een VPN of DNS-profiel overschrijft de resolver.
doctor-tld-not-resolving-detail-other = { $host } wordt niet naar deze machine opgelost, hoewel de resolver voor *.{ $tld } naar Yerd wijst. De systeemresolver slaat hem misschien over: /etc/resolv.conf moet de stub van systemd-resolved (127.0.0.53) of de dnsmasq van NetworkManager noemen, en een VPN of eigen DNS-instelling kan hem overschrijven.

doctor-no-php-title = Geen PHP-versies geïnstalleerd
doctor-no-php-detail = Er kan geen site worden geserveerd totdat er een PHP-versie is geïnstalleerd.
doctor-default-php-missing-title = Standaard-PHP niet geïnstalleerd
doctor-default-php-missing-detail = De ingestelde standaard-PHP { $version } is niet geïnstalleerd.
doctor-fpm-failed-title = PHP-FPM-pool is mislukt
doctor-fpm-failed-detail = De FPM-pool van PHP { $version } draait niet.
doctor-fpm-failed-remedy = wordt automatisch opgelost door `yerd doctor fix`, of herstart met `yerd use { $version }`
doctor-service-failed-title = Service is mislukt
doctor-service-failed-detail = De service { $service } draait niet.
doctor-service-failed-remedy = herstart met `yerd service restart { $id }`
doctor-stale-service-title = Achtergebleven service-instellingen
doctor-stale-service-detail = { $service } is niet geïnstalleerd, maar Yerd bewaart nog de instellingen van een eerdere installatie, dus je kunt de service niet opnieuw toevoegen via Service toevoegen. Veilige oplossingen uitvoeren ruimt ze op; de gegevens blijven bewaard.

doctor-override-title = Service-override heeft aandacht nodig
doctor-override-detail-key = { $path } regel { $line }: { $key } - { $problem }
doctor-override-detail = { $path } regel { $line }: { $problem }
doctor-override-remedy = bewerk { $path } (Yerd herschrijft het nooit) en voer daarna `yerd service restart { $id }` uit

doctor-php-update-title = PHP-update beschikbaar
doctor-php-update-detail = PHP { $version } kan worden bijgewerkt naar { $latest }.
doctor-symlink-off-title = Symlinkbeveiliging staat uit
doctor-symlink-off-detail = De proxy serveert voor elke site bestanden die bereikt worden via symlinks die buiten de eigen map van de site uitkomen. In combinatie met een publieke tunnel kan dit bestanden buiten de siteroot blootstellen. Schakel het weer in onder Instellingen > Integraties en beveiliging in de desktop-app.
doctor-no-sites-title = Geen sites ingesteld
doctor-no-sites-detail = Er wordt nog niets geserveerd.
doctor-no-sites-remedy = yerd park <map>  (of  yerd link <naam> <map>)
doctor-resolver-backup-title = Resolverbestand vervangen
doctor-resolver-backup-detail = Bij het installeren van de .{ $tld }-resolver is een bestaand /etc/resolver-bestand vervangen; je vorige bestand is opgeslagen in { $path }. Als je de verhoging van de resolver ongedaan maakt, wordt het automatisch hersteld, of je kunt de back-up verwijderen.

doctor-dns-busy-title = De DNS-poort van Yerd is bezet
doctor-dns-busy-detail = Yerd kan zijn DNS-poort ({ $port }) niet binden — een ander proces houdt hem bezet — dus *.{ $tld }-namen worden niet via Yerd omgezet totdat de poort vrij is of gewijzigd.
doctor-dns-busy-remedy = Maak die poort vrij, of wijzig de DNS-poort van Yerd in Instellingen ▸ Applicatiepoorten en herstart daarna. Als je de poort hebt gewijzigd, voer Vertrouwen dan opnieuw uit zodat de resolver van het besturingssysteem naar de nieuwe poort wijst.
doctor-foreign-listener-title = Een ander proces gebruikt poort 80/443
doctor-foreign-listener-detail = Een ander programma dan Yerd luistert op een geprivilegieerde webpoort (80/443). Yerd kan je .{ $tld }-sites daar pas serveren als dat programma is gestopt.
doctor-foreign-listener-remedy = Stop de andere webserver (bijv. Apache, nginx, Valet) en voer daarna `sudo yerd elevate ports` uit
doctor-web-unbound-title = Er worden geen sites geserveerd
doctor-web-unbound-detail = Yerd kan zijn webpoorten (HTTP { $http }, HTTPS { $https }) niet binden — waarschijnlijk omdat een ander proces ze bezet houdt — dus er worden geen .{ $tld }-sites geserveerd.
doctor-web-unbound-remedy = Maak die poorten vrij, of wijzig de fallbackpoorten van Yerd in Instellingen ▸ Applicatiepoorten en herstart daarna de daemon.
doctor-fallback-title = Geprivilegieerde poorten niet gebonden
doctor-fallback-detail = HTTP { $http_requested }→{ $http_bound }, HTTPS { $https_requested }→{ $https_bound }: 80/443 hebben verhoogde rechten nodig, er wordt geserveerd op de rootless poorten.
doctor-fallback-detail-redirect = { " " }Er is een poortomleiding van Yerd geïnstalleerd (de launchd-poortforwarder, of een oude pf-omleiding van een eerdere Yerd), maar poort 80 bereikt Yerd niet.
doctor-fallback-detail-foreign = { " " }Iets op deze Mac antwoordt op poort 80/443 maar is niet Yerd: ofwel de LAN-forwarder van Yerd (die verbindingen vanaf de Mac zelf weigert), ofwel een andere webserver.
doctor-other-server-remedy = sudo yerd elevate ports; als een andere webserver (Apache, nginx, Valet) 80/443 bezet houdt, stop die en voer daarna opnieuw sudo yerd elevate ports uit
doctor-fallback-remedy-lan = sudo yerd elevate ports  (daarna, voor LAN-apparaten: sudo yerd elevate lan)
doctor-redirect-stale-title = Poortomleiding is verouderd
doctor-redirect-stale-detail = De poortforwarder stuurt 80→{ $http_target } en 443→{ $https_target }, maar Yerd luistert op { $http } en { $https }, dus http/https op deze Mac mislukken, ook al draait de daemon.
doctor-redirect-stale-remedy = herstart de daemon als die onlangs van poort is gewisseld, en voer daarna sudo yerd elevate ports uit; als de LAN-modus aan staat, ook sudo yerd elevate lan
doctor-lan-stale-title = LAN-omleiding is verouderd
doctor-lan-stale-detail = De LAN-poortforwarder stuurt 80→{ $http_target } en 443→{ $https_target }, maar Yerd luistert op { $http } en { $https }, dus andere apparaten in je netwerk komen uit bij een dode poort.
doctor-lan-stale-remedy = sudo yerd elevate lan (en sudo yerd elevate ports als host 80/443 ook verouderd zijn); als de daemon nog een geprivilegieerde poort bezet houdt, herstart hem dan eerst
doctor-legacy-redirect-title = Oude pf-poortomleiding nog geïnstalleerd
doctor-legacy-redirect-detail = Poorten 80/443 lopen nog via de pf-omleiding die een oudere Yerd heeft geïnstalleerd. OrbStack, Docker of Internetdeling kunnen die breken, en ze zorgt dat iCloud Privédoorgifte niet werkt. Voer elevate opnieuw uit om over te stappen op de launchd-poortforwarder.
doctor-shadowed-title = Domein geclaimd door een andere site
doctor-shadowed-detail = Het domein van { $site } wordt ook geclaimd door { $other }, dus het is uit de routering gehaald. Welke site wint kan afhangen van de volgorde waarin mappen worden gescand, dus dat kan veranderen als Yerd herstart.
doctor-shadowed-remedy = maak de domeinen van elke site uniek met `yerd domain remove` of `yerd domain primary`
