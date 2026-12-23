### yerd doctor diagnoses (keys: doctor-*).

doctor-bin-not-on-path-title = Yerd's bin directory isn't on your PATH
doctor-bin-not-on-path-detail = A dev tool is installed, but its commands won't resolve in your shell until Yerd's bin directory is on PATH.
doctor-all-good-title = All checks passed
doctor-all-good-detail = Daemon, ports, DNS, CA, and PHP look healthy.

doctor-proxy-unreachable-title = Outbound proxy unreachable
doctor-proxy-unreachable-default = the configured proxy
doctor-proxy-unreachable-detail = Yerd's downloads and update checks go through { $proxy }, which did not accept a connection.
doctor-proxy-pac-title = Proxy auto-config can't be used
doctor-proxy-pac-detail = Your system uses a PAC script or WPAD to choose a proxy, which Yerd can't evaluate, so it connects directly. Set the proxy manually, or run a local PAC-aware proxy such as px and point Yerd at it.

doctor-ca-not-trusted-title = Local CA not trusted
doctor-ca-not-trusted-detail = HTTPS sites will show certificate warnings until the CA is trusted.
doctor-browser-untrusted-title = Browsers don't trust the local CA
doctor-browser-untrusted-detail-macos = Firefox keeps its own certificate store, separate from the system keychain, so it shows HTTPS warnings on .{ $tld } sites until the CA is added there.
doctor-browser-untrusted-detail-other = Brave, Chrome and Firefox keep their own certificate store, separate from the system store, so they show HTTPS warnings on .{ $tld } sites until the CA is added there.
doctor-certutil-missing-title = Can't establish browser trust (certutil missing)
doctor-certutil-missing-detail-macos = Browsers won't trust the local CA until certutil is installed: `brew install nss` (Homebrew) or `sudo port install nss` (MacPorts). Install it, then run trust again.
doctor-certutil-missing-detail-other = Browsers won't trust the local CA until certutil is installed: libnss3-tools (Debian/Ubuntu/Zorin), nss-tools (Fedora), nss (Arch), or `brew install nss` (macOS). Install it, then run trust again.
doctor-php-ca-title = PHP doesn't trust the local CA
doctor-php-ca-detail = PHP HTTPS calls to .{ $tld } sites fail with cURL error 60 until the CA bundle is rebuilt. If it keeps failing, restart Yerd.
doctor-resolver-missing-title = Resolver not installed
doctor-resolver-missing-detail = *.{ $tld } is not routed to Yerd's DNS responder ({ $addr }).
doctor-resolver-elsewhere-title = Resolver points elsewhere
doctor-resolver-elsewhere-detail = *.{ $tld } is routed to { $actual }, not Yerd's DNS responder ({ $addr }).
doctor-stale-resolver-title = Stale resolver for .{ $tld }
doctor-stale-resolver-detail = A Yerd resolver for *.{ $tld } is still installed at { $path }, but Yerd now serves .{ $current }.
doctor-tld-not-resolving-title = TLD not resolving to Yerd
doctor-tld-not-resolving-detail-macos = { $host } does not resolve to this machine, although the *.{ $tld } resolver points at Yerd. macOS may still be serving a cached answer, or a VPN or DNS profile may be overriding the resolver.
doctor-tld-not-resolving-detail-other = { $host } does not resolve to this machine, although the *.{ $tld } resolver points at Yerd. The system resolver may be bypassing it: /etc/resolv.conf should name systemd-resolved's stub (127.0.0.53) or NetworkManager's dnsmasq, and a VPN or custom DNS setting can override it.

doctor-no-php-title = No PHP versions installed
doctor-no-php-detail = No site can be served until a PHP version is installed.
doctor-default-php-missing-title = Default PHP not installed
doctor-default-php-missing-detail = The configured default PHP { $version } is not installed.
doctor-fpm-failed-title = PHP-FPM pool failed
doctor-fpm-failed-detail = The PHP { $version } FPM pool is not running.
doctor-fpm-failed-remedy = fixed automatically by `yerd doctor fix`, or restart with `yerd use { $version }`
doctor-service-failed-title = Service failed
doctor-service-failed-detail = The { $service } service is not running.
doctor-service-failed-remedy = restart with `yerd service restart { $id }`
doctor-stale-service-title = Leftover service settings
doctor-stale-service-detail = { $service } isn't installed, but Yerd still has its settings from an earlier install, so it can't be added again from Add service. Run safe fixes clears them; its data is kept.

doctor-override-title = Service override needs attention
doctor-override-detail-key = { $path } line { $line }: { $key } - { $problem }
doctor-override-detail = { $path } line { $line }: { $problem }
doctor-override-remedy = edit { $path } (Yerd never rewrites it), then `yerd service restart { $id }`

doctor-php-update-title = PHP update available
doctor-php-update-detail = PHP { $version } can be updated to { $latest }.
doctor-symlink-off-title = Symlink protection is off
doctor-symlink-off-detail = The proxy will serve files reached through symlinks that resolve outside a site's own folder, for every site. Combined with a public tunnel this can expose files beyond the site root. Re-enable it under Settings > Security in the desktop app.
doctor-no-sites-title = No sites configured
doctor-no-sites-detail = Nothing is being served yet.
doctor-no-sites-remedy = yerd park <dir>  (or  yerd link <name> <dir>)
doctor-resolver-backup-title = Resolver file replaced
doctor-resolver-backup-detail = Installing the .{ $tld } resolver replaced an existing /etc/resolver file; your previous one was saved to { $path }. Unelevating the resolver restores it automatically, or you can delete the backup.

doctor-dns-busy-title = Yerd's DNS port is busy
doctor-dns-busy-detail = Yerd couldn't bind its DNS port ({ $port }) — another process holds it — so *.{ $tld } names won't resolve through Yerd until it's freed or changed.
doctor-dns-busy-remedy = Free that port, or change Yerd's DNS port in Settings ▸ Application ports, then restart. If you changed the port, re-run Trust so the OS resolver points at the new one.
doctor-foreign-listener-title = Another process is using port 80/443
doctor-foreign-listener-detail = A program other than Yerd is listening on a privileged web port (80/443). Yerd can't serve your .{ $tld } sites there until it's stopped.
doctor-foreign-listener-remedy = Stop the other web server (e.g. Apache, nginx, Valet), then `sudo yerd elevate ports`
doctor-web-unbound-title = Not serving any sites
doctor-web-unbound-detail = Yerd couldn't bind its web ports (HTTP { $http }, HTTPS { $https }) — likely because another process holds them — so no .{ $tld } sites are being served.
doctor-web-unbound-remedy = Free those ports, or change Yerd's fallback ports in Settings ▸ Application ports, then restart the daemon.
doctor-fallback-title = Privileged ports not bound
doctor-fallback-detail = HTTP { $http_requested }→{ $http_bound }, HTTPS { $https_requested }→{ $https_bound }: 80/443 need elevation, serving on the rootless ports.
doctor-fallback-detail-redirect = { " " }A Yerd port redirect is installed (the launchd port forwarder, or a legacy pf redirect from an older Yerd) but port 80 isn't reaching Yerd.
doctor-fallback-detail-foreign = { " " }Something on this Mac answers on port 80/443 but isn't Yerd: either Yerd's LAN forwarder (which refuses on-Mac connections) or another web server.
doctor-other-server-remedy = sudo yerd elevate ports; if another web server (Apache, nginx, Valet) holds 80/443, stop it, then re-run sudo yerd elevate ports
doctor-fallback-remedy-lan = sudo yerd elevate ports  (then, for LAN devices: sudo yerd elevate lan)
doctor-redirect-stale-title = Port redirect is stale
doctor-redirect-stale-detail = The port forwarder sends 80→{ $http_target } and 443→{ $https_target }, but Yerd is listening on { $http } and { $https }, so http/https on this Mac fail even though the daemon is running.
doctor-redirect-stale-remedy = restart the daemon if it recently changed ports, then sudo yerd elevate ports; if LAN mode is on, also sudo yerd elevate lan
doctor-lan-stale-title = LAN redirect is stale
doctor-lan-stale-detail = The LAN port forwarder sends 80→{ $http_target } and 443→{ $https_target }, but Yerd is listening on { $http } and { $https }, so other devices on your network reach a dead port.
doctor-lan-stale-remedy = sudo yerd elevate lan (and sudo yerd elevate ports if host 80/443 are also stale); if the daemon still holds a privileged port, restart it first
doctor-legacy-redirect-title = Old pf port redirect still installed
doctor-legacy-redirect-detail = Ports 80/443 still go through the pf redirect an older Yerd installed. OrbStack, Docker or Internet Sharing can break it, and it stops iCloud Private Relay from working. Re-run elevate to switch to the launchd port forwarder.
doctor-shadowed-title = Domain claimed by another site
doctor-shadowed-detail = { $site }'s domain is also claimed by { $other }, so it was dropped from routing. Which site wins can depend on directory scan order, so it may change when Yerd restarts.
doctor-shadowed-remedy = make each site's domains unique with `yerd domain remove` or `yerd domain primary`
