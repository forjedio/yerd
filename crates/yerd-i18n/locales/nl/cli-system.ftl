### yerd CLI update, uninstall and elevate output (keys: cli-system-*).

## Shared step outcomes

cli-system-step-ok = ok
cli-system-step-failed = mislukt
cli-system-step-skipped = overgeslagen (niet geconfigureerd)
cli-system-step-failed-exit = mislukt (exitcode { $code })
cli-system-step-failed-signal = mislukt (beëindigd door een signaal)
cli-system-helper-exited = yerd-helper is gestopt met { $code }
cli-system-helper-killed = yerd-helper is beëindigd door een signaal
cli-system-helper-exit-short = yerd-helper exitcode { $code }
cli-system-helper-killed-short = yerd-helper is beëindigd

## yerd update --yes

cli-system-update-verification-failed = verificatie van de update is mislukt: { $error }
cli-system-update-unknown-kind = onbekend soort klaargezet artefact van de daemon
cli-system-update-applied-restarting = update toegepast; Yerd wordt herstart
cli-system-update-failed = update is mislukt: { $error }
cli-system-update-kind-headless-daemon = deze yerd hoort bij een andere installatie dan de daemon (een headless installatie); voer in plaats daarvan `yerd update --yes` van de headless installatie uit
cli-system-update-kind-desktop-daemon = deze yerd is een headless installatie, maar de daemon hoort bij de desktop-app; gebruik in plaats daarvan de updater van de desktop-app
cli-system-update-daemon-restart-reported = herstart van de daemon meldde: { $error } (hij start mogelijk vanzelf)
cli-system-update-applied-daemon-restarted = update toegepast; de daemon is herstart met de nieuwe versie
cli-system-update-applied-daemon-stopped = update toegepast; de daemon draait niet en gebruikt de nieuwe versie bij de volgende start
cli-system-update-installed-restart-failed = de update is geïnstalleerd, maar het herstarten van de daemon is mislukt: { $error }. Voer `yerd restart daemon` uit om de nieuwe versie te laden
cli-system-update-daemon-dir-mismatch = de draaiende daemon komt uit { $daemon_dir }, een andere installatie dan deze yerd ({ $own_dir }); voer in plaats daarvan `yerd update --yes` van die installatie uit. Er is niets gewijzigd
cli-system-update-service-dir-mismatch = de daemonservice draait { $yerdd }, uit een andere installatie dan deze yerd ({ $dir }); voer in plaats daarvan `yerd update --yes` van die installatie uit. Er is niets gewijzigd
cli-system-update-port-capability-reset = de update heeft de poort-capability op yerdd gereset; om 80/443 weer te binden, voer `sudo { $dir }/yerd elevate ports` uit en daarna `{ $dir }/yerd restart daemon`
cli-system-update-no-boot-id = de daemon heeft geen boot-id gemeld, dus de herstart kan niet worden bevestigd
cli-system-update-not-in-applications = Yerd moet in /Applications staan om zichzelf bij te werken (het staat in { $path }); verplaats het daar eerst naartoe
cli-system-update-dir-not-writable = { $path } is niet schrijfbaar voor jou; zelf bijwerken met verhoogde rechten is nog niet beschikbaar — installeer opnieuw vanaf de .dmg
cli-system-update-not-package-install = { $path } is geen pakketinstallatie (verwacht onder /usr/bin); er wordt van hieruit geen systeempakket geïnstalleerd. Is dit een headless installatie, installeer die dan opnieuw met het installatiescript
cli-system-update-in-progress = er loopt al een andere update van { $path }; er is niets gewijzigd
cli-system-update-pkexec-failed = installatie met verhoogde rechten (pkexec) is mislukt of geannuleerd

## yerd uninstall

cli-system-uninstall-unix-only = `yerd uninstall` (volledig) wordt alleen ondersteund op Unix (macOS/Linux)
cli-system-uninstall-aborted = afgebroken — er is niets gewijzigd.
cli-system-uninstall-daemon-job-failed = kan de headless daemon-job niet verwijderen: { $error }. Verder is niets verwijderd; los dit op en voer `yerd uninstall` opnieuw uit
cli-system-uninstall-residue-system-changes = systeemwijzigingen van `yerd elevate` (CA-vertrouwen, DNS-resolver, poorten) — zie de handmatige stappen hierboven
cli-system-uninstall-removed-path-entry = PATH-regel verwijderd uit { $path }
cli-system-uninstall-removed = { $path } verwijderd
cli-system-uninstall-removed-symlink = symlink { $path } verwijderd
cli-system-uninstall-no-passwd-entry = kan de aanroepende gebruiker (uid { $uid }) niet herleiden — geen passwd-regel
cli-system-uninstall-no-home = kan je thuismap niet herleiden ($HOME is niet ingesteld)
cli-system-uninstall-no-helper = kan yerd-helper niet vinden om systeemwijzigingen terug te draaien: { $error }
cli-system-uninstall-step-remove-ca = de CA uit de systeemvertrouwensopslag verwijderen
cli-system-uninstall-step-remove-resolver = de DNS-resolverregel voor *.{ $tld } verwijderen
cli-system-uninstall-resolver-scan-failed = kan de resolverbestanden van Yerd niet weergeven, dus alleen de resolver van het ingestelde TLD is verwijderd: { $error }
cli-system-uninstall-step-remove-forwarder = de poortforwarder verwijderen
cli-system-uninstall-step-remove-lan-forwarder = de LAN-poortforwarder verwijderen
cli-system-uninstall-step-remove-daemon-job = de headless daemon-job verwijderen
cli-system-uninstall-residue-ca-unknown = er staat mogelijk nog een yerd-CA in de systeemvertrouwensopslag (het certificaat stond niet op schijf om het te herkennen) — verwijder het handmatig: { $hint }
cli-system-uninstall-system-job-refusal = de daemon is geregistreerd als launchd-systeemjob; voer `sudo { $yerd } uninstall` uit
cli-system-uninstall-linger-note = let op: linger is ingeschakeld gebleven voor { $user }; schakel het uit met `sudo loginctl disable-linger { $user }` als niets anders het nodig heeft
cli-system-uninstall-residue-user-service = de yerd-gebruikersservice stoppen en uitschakelen ({ $error })
cli-system-uninstall-residue-deb = systeembreed geïnstalleerde binaries (een .deb-installatie) — verwijder ze met: sudo apt purge yerd
cli-system-uninstall-residue-system-binaries = binaries in een systeempad — verwijder ze met je pakketbeheerder
cli-system-uninstall-needs-confirmation = verwijderen zonder bevestiging wordt geweigerd — voer opnieuw uit met --yes om niet-interactief door te gaan.
cli-system-uninstall-confirm-prompt = Doorgaan met het verwijderen van yerd? Typ 'ja' om te bevestigen:
cli-system-uninstall-header = Hiermee wordt yerd verwijderd voor gebruiker '{ $user }'. Dit wordt verwijderd:
cli-system-uninstall-item-config = config:  { $path }
cli-system-uninstall-item-data = data:    { $path }  (certificaten, geïnstalleerde PHP-versies, tools, downloads)
cli-system-uninstall-item-cache = cache:   { $path }
cli-system-uninstall-item-path-entry = de yerd-PATH-regel uit de opstartbestanden van je shell
cli-system-uninstall-item-service = de yerd-daemonservice en de binaries yerd / yerdd / yerd-helper / yerd-forward
cli-system-uninstall-item-system = systeemwijzigingen van `yerd elevate` (CA-vertrouwen, DNS-resolver, poorten)
cli-system-uninstall-ca-hint-macos = open Sleutelhangertoegang → Systeem en verwijder het certificaat 'Yerd Local CA'
cli-system-uninstall-ca-hint-linux = verwijder de CA van yerd uit je trust anchors en voer daarna `sudo update-ca-certificates --fresh` (of `update-ca-trust`) uit
cli-system-uninstall-warning-not-root = WAARSCHUWING: niet uitgevoerd als root (sudo).
cli-system-uninstall-warning-body =
    Voor het terugdraaien van de systeemwijzigingen van `yerd elevate` is root nodig, en ze
    kunnen NIET meer worden teruggedraaid nadat yerd is verwijderd (de binary is dan weg).
    Ze blijven dus staan. Breek af en voer het opnieuw uit als `sudo yerd uninstall`,
    of verwijder ze achteraf handmatig:
cli-system-uninstall-manual-ca = CA-vertrouwen: { $hint }
cli-system-uninstall-ca-fingerprint = SHA-256-vingerafdruk van de yerd-CA: { $fingerprint }
cli-system-uninstall-manual-ports-linux = poorten:       de setcap-toekenning verdwijnt automatisch wanneer yerdd wordt verwijderd
cli-system-uninstall-done = yerd is verwijderd.
cli-system-uninstall-done-with-leftovers = yerd is verwijderd, maar een paar restanten moet je handmatig opruimen:
cli-system-uninstall-open-new-terminal = Open een nieuwe terminal zodat de PATH-wijziging van kracht wordt.

## yerd elevate

cli-system-elevate-unix-only = elevate wordt alleen ondersteund op Unix (macOS/Linux)
cli-system-elevate-needs-root = elevate moet als root draaien — probeer: sudo yerd elevate
cli-system-elevate-failed = mislukt: { $error }
cli-system-elevate-browser-trust = Browservertrouwen (Brave / Chrome / Firefox)
cli-system-elevate-certutil-missing = certutil niet gevonden - browsers zijn niet bijgewerkt.
cli-system-elevate-certutil-install = installeer het en voer daarna `sudo yerd elevate trust` opnieuw uit:
cli-system-elevate-browser-removed = verwijderd uit { $succeeded }/{ $attempted } browseropslag(en).
cli-system-elevate-browser-none = nog geen certificaatopslag van een browser gevonden - start je browser één keer en voer daarna `sudo yerd elevate trust` opnieuw uit.
cli-system-elevate-browser-trusted = vertrouwd in { $succeeded }/{ $attempted } browseropslag(en).
cli-system-elevate-browser-unexpected = onverwacht antwoord bij het bijwerken van het browservertrouwen: { $response }
cli-system-elevate-browser-unreachable = kan de daemon niet bereiken om het browservertrouwen bij te werken (draait hij wel?).
cli-system-elevate-caps-not-dropped = capabilities kunnen niet automatisch worden ingetrokken.
cli-system-elevate-caps-manual = voer desgewenst handmatig uit: sudo setcap -r { $yerdd }
cli-system-elevate-restart-for-ports = herstart de yerd-daemon (als je eigen gebruiker) zodat 80/443 van kracht worden.
cli-system-elevate-setcap-reset-note = let op: pakketupgrades resetten setcap — voer dan `elevate ports` opnieuw uit.
cli-system-elevate-forwarder-live = de poortforwarder is nu actief; herstarten van de daemon is niet nodig.
cli-system-elevate-redirects-drop-port = de HTTP→HTTPS-omleidingen van beveiligde sites laten de poort :{ $port } binnen enkele seconden weg.
cli-system-elevate-forwarder-not-reaching = geïnstalleerd, maar poorten 80/443 bereiken Yerd nog niet; als een andere webserver (Apache, nginx, Valet) 80/443 bezet houdt, stop die dan en voer `sudo yerd elevate ports` opnieuw uit; zie `yerd doctor`
cli-system-elevate-lan-forwarder-live = de LAN-poortforwarder is nu actief; andere apparaten kunnen 80/443 bereiken op { $ip }.
cli-system-elevate-your-lan-ip = je LAN-IP
cli-system-elevate-provided = already provided by the system configuration
cli-system-elevate-skipped-unsupported = overgeslagen (niet ondersteund op deze host)
cli-system-elevate-linux-resolver-needs = Voor de resolverconfiguratie op Linux is systemd-resolved nodig, of NetworkManager met dnsmasq en nmcli geïnstalleerd.
cli-system-elevate-helper-exited = yerd-helper is gestopt met status { $code }
cli-system-elevate-helper-signal = yerd-helper is beëindigd door een signaal
cli-system-elevate-dns-health-unknown = kan de DNS-status van Yerd niet controleren voordat de resolver wordt ingesteld: { $error }
cli-system-elevate-dns-unbound = Yerd serveert geen DNS omdat het poort { $port } niet kon binden — maak die poort vrij of wijzig dns_port, en herstart Yerd voordat je de resolver instelt
cli-system-elevate-ports-no-revert = poorten kunnen niet worden teruggedraaid
cli-system-elevate-no-web-ports-fallback = Yerd serveert nog geen webpoorten (het kon ze niet binden) — stel werkende fallback-poorten in en herstart voordat je elevate uitvoert
cli-system-elevate-lan-no-revert = lan hoeft op Linux niet te worden teruggedraaid (setcap blijft; voer `yerd lan disable` uit)
cli-system-elevate-no-web-ports = Yerd serveert nog geen webpoorten — stel werkende poorten in en herstart voordat je elevate uitvoert
cli-system-elevate-lan-ip-unknown = LAN-IP onbekend — voer eerst `yerd lan enable` uit (en controleer `yerd lan status`)
cli-system-elevate-ports-remedy = herstart hem (`yerd restart daemon`) zodat hij zijn rootless poorten bindt, en voer daarna `sudo yerd elevate ports` opnieuw uit; staat LAN-modus aan, voer dan ook `sudo yerd elevate lan` opnieuw uit
cli-system-elevate-lan-remedy = herstart hem (`yerd restart daemon`) zodat hij zijn rootless poorten bindt, en voer daarna `sudo yerd elevate lan` opnieuw uit (en `sudo yerd elevate ports` als de omleiding op de host sinds de herstart niet is vernieuwd)
cli-system-elevate-needs-user-account = voer elevate uit via sudo (of de app) vanuit je eigen gebruikersaccount
cli-system-elevate-declined-trust = yerd-helper weigerde: het wilde geen certificaat verwijderen waarvan niet vaststond dat het van yerd is (of de invoer was ongeldig)
cli-system-elevate-declined = yerd-helper weigerde: het verzoek was ongeldig (zie de melding hierboven)
cli-system-elevate-legacy-ports-removed = de oude pf-poortomleiding is verwijderd; voer `sudo yerd elevate ports` uit om 80/443 op deze Mac te herstellen
cli-system-elevate-legacy-lan-removed = de oude pf-LAN-omleiding is verwijderd; voer `sudo yerd elevate lan` uit om LAN-toegang op 80/443 te herstellen
cli-system-elevate-privileged-port-held = de daemon houdt rechtstreeks een geprivilegieerde poort bezet (http { $http }, https { $https }); { $remedy }
cli-system-elevate-describe-trust = de lokale CA vertrouwen in de systeemopslag
cli-system-elevate-describe-untrust = de lokale CA uit de systeemopslag verwijderen
cli-system-elevate-describe-resolver = *.{ $tld } routeren → { $addr }
cli-system-elevate-describe-resolver-restore = je vorige *.{ $tld }-resolver herstellen (of de route van yerd verwijderen als er geen back-up was)
cli-system-elevate-describe-resolver-remove = de *.{ $tld }-route verwijderen
cli-system-elevate-describe-setcap = cap_net_bind_service toekennen aan yerdd
cli-system-elevate-describe-noop = (geen actie)
cli-system-elevate-describe-forwarder = de launchd-poortforwarder installeren 80→{ $http }, 443→{ $https }
cli-system-elevate-describe-forwarder-remove = de poortforwarder verwijderen
cli-system-elevate-describe-lan-setcap = cap_net_bind_service toekennen aan yerdd (zelfde als ports)
cli-system-elevate-describe-lan-forwarder = de launchd-LAN-poortforwarder installeren 80→{ $http }, 443→{ $https }
cli-system-elevate-describe-lan-forwarder-remove = de LAN-poortforwarder verwijderen
cli-system-elevate-start-daemon-first = start eerst de yerd-daemon en voer het daarna opnieuw uit
cli-system-elevate-no-current-exe = kan het huidige uitvoerbare bestand niet herleiden: { $error }
cli-system-elevate-exe-no-parent = het huidige uitvoerbare bestand heeft geen bovenliggende map
cli-system-elevate-stat-failed = kan stat niet uitvoeren op { $path }: { $error }
cli-system-elevate-run-failed = kan { $path } niet uitvoeren: { $error }
cli-system-elevate-not-owned = { $path } is niet van uid { $uid }; vertrouwen wordt geweigerd
cli-system-elevate-world-writable = { $path } is schrijfbaar voor groep/iedereen; vertrouwen wordt geweigerd

cli-system-tld-needs-root = het TLD wijzigen past systeem-DNS-instellingen aan en moet als root draaien, probeer: sudo yerd tld set <naam>
cli-system-tld-reset-needs-root = het TLD wijzigen past systeem-DNS-instellingen aan en moet als root draaien, probeer: sudo yerd tld reset
cli-system-tld-invalid = ‘{ $tld }’ is geen geldig TLD: gebruik één label van letters, cijfers en koppeltekens
cli-system-tld-public = .{ $tld } is een openbaar topleveldomein; kies een privénaam zoals yerd
cli-system-tld-reserved = .{ $tld } is een naam voor speciaal gebruik die browsers en resolvers niet als een normale TLD behandelen; kies een andere naam
cli-system-tld-numeric = .{ $tld } lijkt op een getal, dus browsers zouden sitenamen eronder als IP-adressen lezen; kies een naam met letters
cli-system-tld-punycode = .{ $tld } is een IDNA-naam (xn--), die Yerd niet ondersteunt; kies een eenvoudige naam zoals yerd
cli-system-tld-checking = controleren of Yerd naar .{ $tld } kan overstappen
cli-system-tld-install = *.{ $tld } naar de DNS-responder van Yerd ({ $addr }) routeren
cli-system-tld-uninstall = de resolver voor *.{ $tld } verwijderen
cli-system-tld-commit = Yerd naar .{ $tld } omzetten en herstarten
cli-system-tld-done = Yerd serveert sites nu op *.{ $tld }. Voer `yerd doctor` uit om de naamresolutie te controleren.
cli-system-tld-restart-unconfirmed = Yerd is overgestapt naar .{ $tld }, maar de herstart is niet bevestigd ({ $cause }); voer `yerd doctor` uit
cli-system-tld-outcome-unknown = de daemon reageerde niet meer na de wijziging, dus het is onbekend of het TLD is gewijzigd; voer `yerd doctor` uit
cli-system-tld-rolling-back = terugdraaien naar .{ $tld }
cli-system-tld-rolled-back = er is niets veranderd: Yerd serveert nog steeds .{ $tld }
cli-system-tld-rollback-incomplete = het terugdraaien is niet volledig gelukt; voer `yerd doctor` uit en daarna `sudo yerd elevate resolver`
cli-system-tld-busy = er loopt al een andere TLD-wijziging; wacht tot die klaar is en probeer het daarna opnieuw
cli-system-tld-lock-failed = kan de vergrendeling voor de TLD-wijziging { $path } niet verkrijgen: { $error }
cli-system-tld-lock-unsafe = de vergrendeling voor de TLD-wijziging { $path } wordt niet gebruikt: het is geen gewoon bestand van root
cli-system-tld-interrupted = onderbroken: de TLD-wijziging wordt afgerond of teruggedraaid, even geduld
cli-system-tld-stage-timeout = de daemon reageerde niet binnen { $seconds } seconden
cli-system-tld-already-switched = de daemon serveert al .{ $tld }, dus er wordt niets teruggedraaid
