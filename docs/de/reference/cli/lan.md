# LAN-Freigabe <Badge type="warning" text="Beta" /> {#lan-sharing}

::: info Beta-Funktion
Die LAN-Freigabe ist neu und noch nicht ganz ausgereift. Wenn du auf ein Problem
stößt, [melde es bitte auf GitHub](https://github.com/forjedio/yerd/issues/new)
und gib dein Betriebssystem, die Ausgabe von `yerd lan status` und das an, was
du erwartet hast.
:::

Standardmäßig liefert Yerd deine `.test`-Sites nur an den Rechner aus, auf dem
sie laufen: Jeder Listener bindet an `127.0.0.1`. Mit `yerd lan` machst du sie
**anderen Geräten in deinem lokalen Netzwerk** (einem Smartphone, einem Tablet,
einem anderen Laptop) über dieselben Ports 80/443 zugänglich, und
`yerd remote-setup` richtet ein Gerät so ein, dass es Yerds CA vertraut und
`.test` auflöst.

::: warning Das macht deine Entwicklungs-Sites im Netzwerk sichtbar
Die LAN-Freigabe bindet den Web-Proxy und den DNS-Responder an `0.0.0.0`, sodass
alles, was deinen Rechner erreichen kann, auch deine Sites erreicht (vorbehaltlich
des Peer-Filters und der Firewall deines Rechners). Sie ist optional und
standardmäßig aus. Schalte sie mit `yerd lan disable` aus, wenn du fertig bist.
Aktiviere sie nicht in einem nicht vertrauenswürdigen Netzwerk.
:::

## Befehle {#commands}

| Befehl | Beschreibung |
| --- | --- |
| `yerd lan enable` | `.test`-Sites im LAN zugänglich machen und dann den Daemon neu starten, damit er neu bindet. |
| `yerd lan disable` | Zurück zu nur Loopback und dann den Daemon neu starten. |
| `yerd lan status` | Konfigurierten und wirksamen Zustand, die LAN-IP und den nächsten Schritt anzeigen. |
| `yerd remote-setup` | Einen einmaligen Befehl erzeugen, um ein anderes Gerät einzurichten. |

## Wie es funktioniert {#how-it-works}

- **Der Web-Proxy und der DNS-Responder binden an `0.0.0.0`**, solange der
  LAN-Modus an ist. Ein Peer-Filter verwirft jede Verbindung, deren
  Quelladresse nicht privat ist (RFC 1918 / Link-Local / Loopback). Das
  begrenzt den möglichen Schaden, ist aber **keine** Authentifizierung, daher
  wird eine Firewall auf dem Rechner weiterhin empfohlen.
- **DNS antwortet mit Split-Horizon.** Dein eigener Rechner löst `.test`
  weiterhin zu `127.0.0.1` auf; andere LAN-Geräte erhalten die LAN-IP deines
  Rechners. IPv6 (`AAAA`) wird im LAN-Modus nicht ausgeliefert.
- **Datenbanken, E-Mail-Erfassung, Dumps und der IPC-Socket bleiben auf
  Loopback.** Nur Web, DNS und der Bootstrap-Endpunkt verlassen Loopback.
- Einschalten oder Ausschalten **startet den Daemon neu** (die Bind-Adresse
  eines Listen-Sockets steht fest, wenn er geöffnet wird), sodass die Änderung
  durchgesetzt und nicht nur gespeichert wird.

## Privilegierte Einrichtung für die Ports 80/443 {#privileged-setup-for-ports-80-443}

LAN-Geräte erwarten die bekannten Ports. Sie zu binden braucht einen einmaligen
privilegierten Schritt pro Rechner, mit demselben Mechanismus wie bei der
normalen Nutzung von Yerd:

- **macOS:** Führe `sudo yerd elevate ports` aus (falls noch nicht geschehen)
  **und** `sudo yerd elevate lan`. Das erste installiert die
  Loopback-Portweiterleitung für den Zugriff auf dem Rechner selbst; das zweite
  installiert eine LAN-Portweiterleitung, die eingehenden LAN-Verkehr auf 80/443
  an Yerd auf deiner LAN-IP weiterreicht. Entferne sie später mit
  `sudo yerd unelevate lan`.

  Die LAN-Weiterleitung lauscht auf `0.0.0.0:80`/`443` (eine Wildcard, damit sie
  beim Booten lädt, bevor das Netzwerk steht, und einen Wechsel deiner LAN-IP
  übersteht). Sie verwirft Verbindungen, die auf Loopback zielen, und
  Verbindungen von Adressen außerhalb privater/LAN-Bereiche (`10/8`,
  `172.16/12`, `192.168/16`, `169.254/16`). Sie leitet an Yerd auf deiner
  LAN-IP weiter, sodass LAN-Verbindungen nach `yerd lan disable` abgewiesen
  werden. Wenn du LAN-Zugriff mit einem älteren, `pf`-basierten Yerd genutzt
  hast, führe nach dem Upgrade erneut `sudo yerd elevate ports` und dann
  `sudo yerd elevate lan` aus (jeder der beiden entfernt beide alten
  pf-Umleitungen).
- **Linux:** Führe einmal `sudo yerd elevate ports` aus (es gewährt
  `cap_net_bind_service`, was das Binden an `0.0.0.0` abdeckt). Kein eigener
  LAN-Schritt.

`yerd lan status` sagt dir, ob diese Schritte erledigt sind.

::: info `REMOTE_ADDR` unter macOS
Die macOS-Weiterleitung ist ein TCP-Relay, daher zeigt PHPs `REMOTE_ADDR` bei
Anfragen von einem anderen Gerät die eigene LAN-Adresse deines Macs statt der
des Client-Geräts. Anfragen vom Rechner selbst sind nicht betroffen.
:::

## Firewall {#firewall}

Yerd konfiguriert deine Firewall nicht. Erlaube Folgendes nur aus deinem
LAN-Subnetz:

| Port | Protokoll | Zweck |
| --- | --- | --- |
| 80, 443 | TCP | Web-Proxy |
| 1053 | UDP + TCP | `.test`-DNS-Responder (oder dein konfigurierter `dns_port`) |
| 7073 | TCP | Bootstrap von remote-setup (oder dein konfigurierter `lan_setup_port`) |

Beispiel (`ufw`, ersetze das Subnetz):

```sh
sudo ufw allow from 192.168.1.0/24 to any port 80,443,7073 proto tcp
sudo ufw allow from 192.168.1.0/24 to any port 1053
```

::: info IPv6
Yerd bindet nur IPv4-Listener (`0.0.0.0`), über IPv6 gibt es derzeit also nichts
zu erreichen. Beachte nur, dass IPv4-Firewallregeln IPv6 im Allgemeinen nicht
abdecken.
:::

## Ein Gerät einrichten – `yerd remote-setup` {#provisioning-a-device-—-yerd-remote-setup}

Ein entferntes Gerät braucht zwei Dinge, um deine `.test`-Sites zu nutzen: Es
muss **Yerds CA vertrauen** (für HTTPS) und **`.test` zu deinem Rechner
auflösen**. `yerd remote-setup` gibt einen Befehl aus, der beides erledigt. Er
funktioniert nur, solange der LAN-Modus aktiv ist.

```sh
$ yerd remote-setup
Run this on the OTHER device (needs sudo, curl, and openssl):

  curl -fsS --retry 3 -o yerd-setup.sh 'http://192.168.1.42:7073/remote-setup?code=…' && [ "$(openssl dgst -sha256 -r yerd-setup.sh | cut -d' ' -f1)" = "<sha256>" ] && sudo bash yerd-setup.sh
```

Es ist eine einzige Zeile: das eigenständige Installationsskript herunterladen,
prüfen, ob sein SHA-256 passt, und es dann ausführen. Das Skript enthält Yerds
CA, es muss also nichts weiter geladen werden.

::: danger Der Hash ist der Vertrauensanker: prüfe ihn
Das Installationsskript wird über einfaches HTTP ausgeliefert, seine Integrität
hängt also allein vom **SHA-256 auf deinem Bildschirm** ab. Der eingefügte
Befehl prüft den Download gegen diesen Hash, und bei einer Abweichung stoppt die
`&&`-Kette, bevor `sudo` läuft. Der Hash gelangt über deine Augen zum Gerät,
nicht über das Netzwerk: Das macht das Verfahren sicher. Entferne ihn nicht. Der
Code ist nur einmal gültig und läuft nach 15 Minuten ab.
:::

Unterstützte Geräte: **macOS** und **Linux mit dnsmasq oder NetworkManager**.
Ein Linux-Rechner, der **nur systemd-resolved** nutzt, wird nicht unterstützt
(er kann keine einzelne Domain an einen eigenen Port weiterleiten): Installiere
dnsmasq oder nutze NetworkManager. Unter Linux wird die CA in das
Trust-Anchor-Verzeichnis installiert, das die Distribution bereitstellt
(Debian/Ubuntu, RHEL/Fedora oder Arch), **und** in die NSS-Datenbanken des
Desktop-Benutzers, sodass auch Firefox, Chromium und Brave ihr vertrauen (nach
bestem Bemühen, wenn `certutil` aus `nss` / `libnss3-tools` vorhanden ist).

**Windows-Geräte werden nicht unterstützt.** Windows hat keine eingebaute
Möglichkeit, eine einzelne Domain an einen Nameserver auf einem
Nicht-Standard-Port weiterzuleiten: Seine NRPT-Regeln
(`Add-DnsClientNrptRule`) nehmen eine Serveradresse, aber keinen Port, und die
`hosts`-Datei kann keine Wildcard ausdrücken. Einen Windows-Rechner auf Yerd zu
richten erfordert einen von Hand konfigurierten lokalen DNS-Proxy (etwa
Acrylic), daher gibt es dafür kein Bootstrap-Skript.

### Die Einrichtung auf einem Gerät rückgängig machen {#undoing-it-on-a-device}

Yerd kann ein Gerät, das es nicht steuert, nicht zurücksetzen. Führe auf jedem
eingerichteten Gerät den Deinstallationsmodus des Skripts aus, um die CA
(Systemspeicher und NSS-Datenbanken der Browser) und den Resolver-Eintrag zu
entfernen:

```sh
sudo bash yerd-setup.sh uninstall
```

## Headless- und Dauerbetrieb-Hosts {#headless-always-on-hosts}

Wenn du von einem Rechner aus freigibst, an dem du nicht angemeldet bleibst,
aktiviere eine dauerhafte Benutzersitzung, damit `yerdd` weiterläuft (Linux):

```sh
sudo loginctl enable-linger "$(whoami)"
```

Details findest du in der [Daemon-Anleitung](./daemon).

## Ausschalten {#turning-it-off}

```sh
yerd lan disable
```

Das startet den Daemon wieder nur auf Loopback. Unter macOS ist die
LAN-Portweiterleitung ein separater privilegierter Zustand: `yerd lan status`
markiert sie als Rest, bis du `sudo yerd unelevate lan` ausführst. Ein
vollständiges `yerd uninstall` entfernt sie ebenfalls.
