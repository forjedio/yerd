### yerd doctor diagnoses (keys: doctor-*).

doctor-bin-not-on-path-title = La carpeta bin de Yerd no está en tu PATH
doctor-bin-not-on-path-detail = Hay una herramienta de desarrollo instalada, pero tu shell no encontrará sus comandos hasta que la carpeta bin de Yerd esté en el PATH.
doctor-all-good-title = Todas las comprobaciones son correctas
doctor-all-good-detail = El demonio, los puertos, el DNS, la autoridad de certificación y PHP parecen estar en buen estado.

doctor-proxy-unreachable-title = Proxy de salida inaccesible
doctor-proxy-unreachable-default = el proxy configurado
doctor-proxy-unreachable-detail = Las descargas y las búsquedas de actualizaciones de Yerd pasan por { $proxy }, que no aceptó la conexión.
doctor-proxy-pac-title = No se puede usar la configuración automática del proxy
doctor-proxy-pac-detail = Tu sistema usa un script PAC o WPAD para elegir un proxy, que Yerd no puede evaluar, así que se conecta directamente. Configura el proxy manualmente, o ejecuta un proxy local compatible con PAC como px y apunta Yerd hacia él.

doctor-ca-not-trusted-title = La autoridad de certificación local no es de confianza
doctor-ca-not-trusted-detail = Los sitios HTTPS mostrarán advertencias de certificado hasta que la autoridad de certificación sea de confianza.
doctor-browser-untrusted-title = Los navegadores no confían en la autoridad de certificación local
doctor-browser-untrusted-detail-macos = Firefox tiene su propio almacén de certificados, separado del llavero del sistema, así que muestra advertencias HTTPS en los sitios .{ $tld } hasta que la autoridad de certificación se añada allí.
doctor-browser-untrusted-detail-other = Brave, Chrome y Firefox tienen su propio almacén de certificados, separado del del sistema, así que muestran advertencias HTTPS en los sitios .{ $tld } hasta que la autoridad de certificación se añada allí.
doctor-certutil-missing-title = No se puede establecer la confianza de los navegadores (falta certutil)
doctor-certutil-missing-detail-macos = Los navegadores no confiarán en la autoridad de certificación local hasta que instales certutil: `brew install nss` (Homebrew) o `sudo port install nss` (MacPorts). Instálalo y vuelve a ejecutar trust.
doctor-certutil-missing-detail-other = Los navegadores no confiarán en la autoridad de certificación local hasta que instales certutil: libnss3-tools (Debian/Ubuntu/Zorin), nss-tools (Fedora), nss (Arch) o `brew install nss` (macOS). Instálalo y vuelve a ejecutar trust.
doctor-php-ca-title = PHP no confía en la autoridad de certificación local
doctor-php-ca-detail = Las llamadas HTTPS de PHP a los sitios .{ $tld } fallan con el error 60 de cURL hasta que se reconstruya el paquete de certificados. Si sigue fallando, reinicia Yerd.
doctor-resolver-missing-title = Resolvedor no instalado
doctor-resolver-missing-detail = *.{ $tld } no se dirige al servidor DNS de Yerd ({ $addr }).
doctor-resolver-elsewhere-title = El resolvedor apunta a otro sitio
doctor-resolver-elsewhere-detail = *.{ $tld } se dirige a { $actual }, no al servidor DNS de Yerd ({ $addr }).
doctor-stale-resolver-title = Resolvedor obsoleto para .{ $tld }
doctor-stale-resolver-detail = Todavía hay un resolvedor de Yerd para *.{ $tld } instalado en { $path }, pero Yerd ahora sirve .{ $current }.
doctor-tld-not-resolving-title = El TLD no se resuelve hacia Yerd
doctor-tld-not-resolving-detail-macos = { $host } no se resuelve hacia este equipo, aunque el resolvedor de *.{ $tld } apunta a Yerd. Puede que macOS siga sirviendo una respuesta en caché, o que una VPN o un perfil DNS esté sustituyendo al resolvedor.
doctor-tld-not-resolving-detail-other = { $host } no se resuelve hacia este equipo, aunque el resolvedor de *.{ $tld } apunta a Yerd. Puede que el resolvedor del sistema lo esté omitiendo: /etc/resolv.conf debe indicar el stub de systemd-resolved (127.0.0.53) o el dnsmasq de NetworkManager, y una VPN o una configuración DNS personalizada puede sustituirlo.

doctor-no-php-title = No hay ninguna versión de PHP instalada
doctor-no-php-detail = No se puede servir ningún sitio hasta que instales una versión de PHP.
doctor-default-php-missing-title = El PHP predeterminado no está instalado
doctor-default-php-missing-detail = El PHP predeterminado configurado ({ $version }) no está instalado.
doctor-fpm-failed-title = Falló el pool de PHP-FPM
doctor-fpm-failed-detail = El pool FPM de PHP { $version } no está en ejecución.
doctor-fpm-failed-remedy = se corrige automáticamente con `yerd doctor fix`, o reinícialo con `yerd use { $version }`
doctor-service-failed-title = Falló el servicio
doctor-service-failed-detail = El servicio { $service } no está en ejecución.
doctor-service-failed-remedy = reinícialo con `yerd service restart { $id }`
doctor-stale-service-title = Ajustes de servicio sobrantes
doctor-stale-service-detail = { $service } no está instalado, pero Yerd aún guarda sus ajustes de una instalación anterior, así que no se puede volver a añadir desde Añadir servicio. Aplicar correcciones seguras los elimina; sus datos se conservan.

doctor-override-title = Una sobrescritura de servicio requiere atención
doctor-override-detail-key = { $path } línea { $line }: { $key } - { $problem }
doctor-override-detail = { $path } línea { $line }: { $problem }
doctor-override-remedy = edita { $path } (Yerd nunca lo reescribe) y luego ejecuta `yerd service restart { $id }`

doctor-php-update-title = Actualización de PHP disponible
doctor-php-update-detail = PHP { $version } se puede actualizar a { $latest }.
doctor-symlink-off-title = La protección de enlaces simbólicos está desactivada
doctor-symlink-off-detail = El proxy servirá, en todos los sitios, archivos alcanzados mediante enlaces simbólicos que apuntan fuera de la carpeta del propio sitio. Junto con un túnel público, esto puede exponer archivos más allá de la raíz del sitio. Vuelve a activarla en Ajustes > Seguridad de la aplicación de escritorio.
doctor-no-sites-title = No hay sitios configurados
doctor-no-sites-detail = Todavía no se está sirviendo nada.
doctor-no-sites-remedy = yerd park <carpeta>  (o  yerd link <nombre> <carpeta>)
doctor-resolver-backup-title = Archivo del resolvedor reemplazado
doctor-resolver-backup-detail = Al instalar el resolvedor .{ $tld } se reemplazó un archivo /etc/resolver existente; el anterior se guardó en { $path }. Quitar la elevación del resolvedor lo restaura automáticamente, o puedes borrar la copia de seguridad.

doctor-dns-busy-title = El puerto DNS de Yerd está ocupado
doctor-dns-busy-detail = Yerd no pudo usar su puerto DNS ({ $port }) porque otro proceso lo ocupa, así que los nombres *.{ $tld } no se resolverán a través de Yerd hasta que se libere o se cambie.
doctor-dns-busy-remedy = Libera ese puerto, o cambia el puerto DNS de Yerd en Ajustes ▸ Puertos de la aplicación y reinicia. Si cambiaste el puerto, vuelve a ejecutar Trust para que el resolvedor del sistema apunte al nuevo.
doctor-foreign-listener-title = Otro proceso está usando el puerto 80/443
doctor-foreign-listener-detail = Un programa distinto de Yerd está escuchando en un puerto web privilegiado (80/443). Yerd no puede servir allí tus sitios .{ $tld } hasta que se detenga.
doctor-foreign-listener-remedy = Detén el otro servidor web (p. ej. Apache, nginx, Valet) y luego ejecuta `sudo yerd elevate ports`
doctor-web-unbound-title = No se está sirviendo ningún sitio
doctor-web-unbound-detail = Yerd no pudo usar sus puertos web (HTTP { $http }, HTTPS { $https }), probablemente porque otro proceso los ocupa, así que no se está sirviendo ningún sitio .{ $tld }.
doctor-web-unbound-remedy = Libera esos puertos, o cambia los puertos alternativos de Yerd en Ajustes ▸ Puertos de la aplicación y reinicia el demonio.
doctor-fallback-title = Yerd no escucha en los puertos privilegiados
doctor-fallback-detail = HTTP { $http_requested }→{ $http_bound }, HTTPS { $https_requested }→{ $https_bound }: 80/443 necesitan elevación, se sirve en los puertos sin privilegios.
doctor-fallback-detail-redirect = { " " }Hay una redirección de puertos de Yerd instalada (el redireccionador de puertos de launchd, o una redirección pf heredada de una versión anterior de Yerd), pero el puerto 80 no llega a Yerd.
doctor-fallback-detail-foreign = { " " }Algo en este Mac responde en el puerto 80/443 pero no es Yerd: o bien el redireccionador LAN de Yerd (que rechaza las conexiones desde este Mac) o bien otro servidor web.
doctor-other-server-remedy = sudo yerd elevate ports; si otro servidor web (Apache, nginx, Valet) ocupa 80/443, detenlo y vuelve a ejecutar sudo yerd elevate ports
doctor-fallback-remedy-lan = sudo yerd elevate ports  (luego, para los dispositivos de la red local: sudo yerd elevate lan)
doctor-redirect-stale-title = La redirección de puertos está desactualizada
doctor-redirect-stale-detail = El redireccionador de puertos envía 80→{ $http_target } y 443→{ $https_target }, pero Yerd escucha en { $http } y { $https }, así que http/https fallan en este Mac aunque el demonio esté en ejecución.
doctor-redirect-stale-remedy = reinicia el demonio si cambió de puertos recientemente y luego ejecuta sudo yerd elevate ports; si el modo LAN está activado, ejecuta también sudo yerd elevate lan
doctor-lan-stale-title = La redirección LAN está desactualizada
doctor-lan-stale-detail = El redireccionador de puertos LAN envía 80→{ $http_target } y 443→{ $https_target }, pero Yerd escucha en { $http } y { $https }, así que los demás dispositivos de tu red llegan a un puerto muerto.
doctor-lan-stale-remedy = sudo yerd elevate lan (y sudo yerd elevate ports si los puertos 80/443 del equipo también están desactualizados); si el demonio aún ocupa un puerto privilegiado, reinícialo primero
doctor-legacy-redirect-title = Sigue instalada una redirección de puertos pf antigua
doctor-legacy-redirect-detail = Los puertos 80/443 todavía pasan por la redirección pf que instaló una versión anterior de Yerd. OrbStack, Docker o Compartir Internet pueden romperla, e impide que funcione la Retransmisión privada de iCloud. Vuelve a ejecutar elevate para cambiar al redireccionador de puertos de launchd.
doctor-shadowed-title = Dominio reclamado por otro sitio
doctor-shadowed-detail = El dominio de { $site } también lo reclama { $other }, así que se quitó del enrutamiento. El sitio que gana puede depender del orden en que se recorren las carpetas, por lo que puede cambiar cuando Yerd se reinicie.
doctor-shadowed-remedy = haz que los dominios de cada sitio sean únicos con `yerd domain remove` o `yerd domain primary`
