# Rechteerhöhung und Berechtigungen {#elevation-privileges}

Yerd kommt grundsätzlich ohne Root-Rechte aus. Der Daemon (`yerdd`), die CLI (`yerd`) und die Desktop-App laufen alle als dein normaler Benutzer. Nur ein Schritt braucht Administratorrechte: eine einmalige Einrichtung, die Yerd mit drei Teilsystemen des Betriebssystems verbindet, an die dein Konto allein nicht herankommt. Alles danach (Sites parken, PHP wechseln, eine Site absichern, einen Pool neu starten) läuft ohne besondere Rechte.

## Warum eine Rechteerhöhung nötig ist {#why-elevation-is-needed}

Drei Dinge kann ein nicht privilegierter Benutzer auf keinem Betriebssystem erledigen:

1. **Der lokalen CA vertrauen.** Yerd stellt Zertifikate pro Site über eine lokale CA aus. Damit der Browser ein Schloss anzeigt, muss diese CA in den Zertifikatsspeicher des Systems, der root gehört.
2. **Den System-Resolver konfigurieren.** `*.test` an Yerds DNS-Responder zu leiten heißt, die Resolver-Konfiguration des Betriebssystems unter `/etc` zu bearbeiten (`/etc/resolver/<tld>` unter macOS oder Yerds eigene Snippets für systemd-resolved/NetworkManager unter Linux).
3. **Die Ports 80 und 443 binden.** Das sind privilegierte Ports; ein nicht privilegierter Prozess kann sie ohne Hilfe nicht binden.

Herd und Valet verlangen aus denselben Gründen dieselben Admin-Schritte.

::: tip Du musst keine Rechte erhöhen
Überspringst du die Einrichtung, funktioniert Yerd trotzdem: Es weicht auf die [Ports `8080`/`8443` ohne Root-Rechte](#the-rootless-fallback) aus und liefert über `http://...:8080` aus (oder du vertraust der CA selbst). Die Rechteerhöhung bringt dir das Erlebnis „einfach die URL eintippen“, nicht die Grundfunktionen.
:::

## Der eine Befehl {#the-one-command}

Führe ihn einmal aus, um alles einzurichten. Es ist der einzige Yerd-Befehl, für den du Root-Rechte brauchst (eine [Headless-Installation](./headless) unter macOS führt außerdem einmal `yerd daemon install` mit `sudo` aus):

```sh
sudo yerd elevate
```

Ohne Unterbefehl erledigt `elevate` alle drei Schritte der Reihe nach (trust, resolver, ports). Jeder läuft unabhängig, sodass ein Fehler oder ein übersprungener Schritt die übrigen nicht abbricht.

Du kannst auch einzelne Teile ausführen:

```sh
sudo yerd elevate trust       # add the local CA to the system trust store
sudo yerd elevate resolver    # route *.test to yerd's DNS responder
sudo yerd elevate ports       # allow the daemon to serve on 80/443
```

::: tip Headless-Installationen: Nutze den absoluten Pfad
`sudo` setzt `PATH` auf einen festen `secure_path` zurück, der das `~/.yerd/bin` einer [Headless-Installation](./headless) nicht enthält, daher meldet `sudo yerd ...` dann `command not found`. Gib stattdessen bei jedem `sudo`-Befehl auf dieser Seite den vollständigen Pfad an:

```sh
sudo ~/.yerd/bin/yerd elevate
```
:::

Die Rechteerhöhung für den Resolver prüft zuerst den DNS-Zustand des Daemons.
Konnte Yerd seinen konfigurierten DNS-Port nicht binden, bricht der Befehl ab,
bevor er Resolver-Dateien des Betriebssystems ändert, und nennt den Port, den du
freigeben (oder ändern) musst; starte Yerd nach der Korrektur neu und versuche es
dann erneut.

| Ziel | Was es konfiguriert |
|---|---|
| `trust` | Fügt Yerds lokale CA zum Zertifikatsspeicher des Betriebssystems hinzu. |
| `resolver` | Leitet `*.<tld>`-Anfragen (z. B. `*.test`) an Yerds DNS-Responder. |
| `ports` | Erlaubt dem Daemon, auf den privilegierten Ports 80/443 auszuliefern. |

::: tip Oder nutze die GUI
Die Seite **Diagnose** der Desktop-App bildet das genau ab: Eine Schaltfläche
**Beheben** pro Zeile (CA-Vertrauen, `.test`-Resolver, privilegierte Ports)
führt denselben `yerd elevate`-Helper hinter einer Abfrage des Betriebssystems
aus, und sobald eine Zeile eingerichtet ist, nimmt eine Schaltfläche
**Zurücksetzen** sie wieder zurück.
:::

<ThemedImage light="/images/doctor-permissions-light.webp" dark="/images/doctor-permissions-dark.webp" alt="Die Systemberechtigungen auf der Seite Diagnose: lokale CA und .test-Resolver noch nicht eingerichtet, mit Beheben und Alle beheben" />

Mit `unelevate` und denselben Zielen nimmst du alles wieder zurück:

```sh
sudo yerd unelevate           # revert everything elevate configured
sudo yerd unelevate trust     # remove the CA from the system trust store
sudo yerd unelevate resolver  # restore the prior resolver (macOS) / remove the route
```

::: tip Unelevate stellt deinen vorherigen Resolver wieder her
Hat `elevate resolver` unter macOS eine bereits vorhandene `/etc/resolver/<tld>` ersetzt (ein Überbleibsel von Valet/Herd), wurde eine Sicherung angelegt. `unelevate resolver` **stellt diese Sicherung wieder her**, bringt DNS also in den Zustand vor Yerd zurück, und löscht dann die gespeicherten Sicherungen; ohne Sicherung entfernt es nur Yerds Datei. Unter Linux entfernt es die Snippets der TLD für systemd-resolved und NetworkManager und behält den gemeinsamen NetworkManager-Schalter, solange eine andere Yerd-TLD ihn noch nutzt. `unelevate ports` lässt sich nur unter macOS umkehren (siehe [Ports](#ports)).
:::

::: tip Yerd vollständig entfernen
`sudo yerd uninstall` führt dasselbe `unelevate` (alle drei Ziele) im Rahmen einer vollständigen Entfernung aus und löscht danach Daemon, Konfiguration, Daten und Programme. Führe es **mit `sudo`** aus, damit die Änderungen an Vertrauen, Resolver und Ports zurückgenommen werden: Ist das Programm `yerd-helper` erst weg, lassen sie sich nicht mehr rückgängig machen. Siehe die [Referenz zur Deinstallation](../reference/cli/uninstall).
:::

::: info Der Helper entfernt nur seine eigene CA
`unelevate trust` (und die vollständige Deinstallation) bitten `yerd-helper`, eine CA **anhand ihres Fingerabdrucks** aus dem Zertifikatsspeicher des Systems zu entfernen. Vor dem Löschen bestätigt der Helper, dass das gefundene Zertifikat wirklich Yerds eigenes ist (sein Subject CN lautet `Yerd Local CA`). So kann ein verirrter oder falscher Fingerabdruck den privilegierten Helper nie dazu bringen, eine fremde vertrauenswürdige Root-CA zu löschen. Kann er die Zugehörigkeit nicht bestätigen, verweigert er und lässt das Zertifikat, wo es ist.
:::

::: warning Starte zuerst den Daemon
`elevate` liest Angaben über den benutzereigenen Socket von deinem laufenden Daemon (CA-Pfad und Fingerabdruck, TLD, DNS-Adresse, Ports ohne Root-Rechte). Läuft er nicht, siehst du `starte zuerst den yerd-Daemon und versuche es dann erneut`. Starte `yerdd` als dein Benutzer und führe dann `sudo yerd elevate` erneut aus.
:::

## Was jedes Ziel je Betriebssystem tut {#what-each-target-does-per-os}

Die Mechanik unterscheidet sich je nach Plattform, die Absicht ist dieselbe.

### Vertrauen {#trust}

Das CA-Zertifikat wird zum Systemspeicher hinzugefügt, danach wird der Speicher aktualisiert:

- **macOS:** wird als vertrauenswürdige Root in `/Library/Keychains/System.keychain` aufgenommen (`security add-trusted-cert ... -r trustRoot`).
- **Linux:** wird in das Anchor-Verzeichnis der Distribution kopiert, und der Speicher wird neu aufgebaut:
  - `/usr/local/share/ca-certificates`, dann `update-ca-certificates` (Debian/Ubuntu)
  - `/etc/pki/ca-trust/source/anchors`, dann `update-ca-trust extract` (RHEL/Fedora)
  - `/etc/ca-certificates/trust-source/anchors`, dann `trust extract-compat` (Arch)

`elevate trust` aktualisiert danach auch deine **Browser**. Unter Linux (und für
Firefox unter macOS) führen Browser der Chromium-Familie (Brave, Chrome,
Chromium, Edge) und Firefox einen **eigenen** Zertifikatsspeicher pro Benutzer
(NSS) und ignorieren den oben genannten Systemspeicher, daher reicht der Schritt
für den Systemspeicher allein für sie nicht aus. Yerd fügt die CA zu
`~/.pki/nssdb` (von der Chromium-Familie gemeinsam genutzt) und zu jedem
Firefox-Profil hinzu, auch zu Snap- und Flatpak-Kopien. Das läuft ohne
besondere Rechte als dein Benutzer, sodass die Browser-Speicher dir gehören.

::: warning Browser brauchen `certutil`
Zum Aktualisieren der Browser-Speicher wird `certutil` benötigt, das auf vielen
Distributionen **nicht standardmäßig installiert** ist. Meldet Yerd, dass es
fehlt (und `yerd doctor` warnt mit `CaNotTrustedByBrowsers`), installiere es und
führe `sudo yerd elevate trust` erneut aus:

- Debian/Ubuntu/Zorin: `sudo apt install libnss3-tools`
- Fedora: `sudo dnf install nss-tools`
- Arch: `sudo pacman -S nss`
- macOS (nur für Firefox nötig; Safari/Chrome/Brave nutzen den Schlüsselbund): `brew install nss`

Ein frisch installierter Browser, der noch nie gestartet wurde, hat noch keinen
Speicher; starte ihn einmal und führe dann `sudo yerd elevate trust` erneut aus.
:::

Wie die CA und die Leaf-Zertifikate erzeugt werden, steht unter [HTTPS und Zertifikate](./https).

### Resolver {#resolver}

- **macOS:** schreibt `/etc/resolver/<tld>` mit Verweis auf Yerds DNS-Adresse; die Datei wird bei der nächsten Anfrage übernommen (ohne Neustart). Eine vorhandene Datei wird zuerst gesichert, und `unelevate resolver` stellt diese Sicherung wieder her.
- **Linux:** bevorzugt ein Drop-in für `systemd-resolved`. Weist `/etc/resolv.conf` eindeutig NetworkManager als Erzeuger aus, kann Yerd stattdessen das dnsmasq-Plugin von NetworkManager aktivieren und eine Weiterleitungsregel pro TLD hinzufügen; dafür werden `dnsmasq` und `nmcli` benötigt. Andere Resolver-Konstellationen werden übersprungen, und Yerd bearbeitet `/etc/resolv.conf` nie direkt.

Das Auflösungsmodell beschreibt [DNS und .test-Domains](./dns).

### Ports {#ports}

Hier gehen die Plattformen am weitesten auseinander.

- **Linux:** gewährt dem Programm `yerdd` `cap_net_bind_service=+ep` (`setcap`). Der nicht privilegierte Daemon kann 80/443 dann direkt binden. Starte den Daemon (als dein Benutzer) neu, damit es wirksam wird.

  ::: warning Upgrades setzen setcap zurück
  Die Capability hängt an der Programmdatei, daher löscht ein Ersetzen dieser Datei (ein Paket-Upgrade) sie. Die Linux-Pakete setzen sie bei jedem Upgrade erneut (das Post-Install-Skript des `.deb` und das `.install`-Scriptlet des Arch-Pakets); bei anderen Installationsarten musst du nach dem Upgrade erneut `sudo yerd elevate ports` ausführen. Das gilt auch für eine [Headless-Installation](./headless): `yerd update --yes` spielt ohne Root-Rechte ein neues `yerdd` ein, sodass der Daemon auf `8080`/`8443` zurückfällt, bis du erneut `sudo ~/.yerd/bin/yerd elevate ports` ausführst (der Updater gibt den Befehl aus). Ist `/home` mit `nosuid` eingehängt, ignoriert der Kernel die Capability ganz; siehe die Seite zur Headless-Installation. Es gibt keine saubere Umkehrung, daher gibt `sudo yerd unelevate ports` nur den manuellen Befehl aus (`sudo setcap -r <path-to-yerdd>`).
  :::

- **macOS:** kein `setcap`. Der Helper installiert zwei LaunchDaemons im Besitz von root in `/Library/LaunchDaemons`, `dev.yerd.forward.http` und `dev.yerd.forward.https`, deren Sockets **launchd** auf `127.0.0.1:80` und `127.0.0.1:443` lauschen lassen. Bei der ersten Verbindung startet launchd `yerd-forward` (eine winzige Weiterleitung, die in `Yerd.app/Contents/MacOS/` neben `yerd-helper` mitgeliefert wird) **als dein Benutzer, nie als root** und übergibt ihr den lauschenden Socket. Die Weiterleitung reicht jede Verbindung an die Ports ohne Root-Rechte weiter, die der Daemon bereits gebunden hat (standardmäßig `8080`/`8443`). Der Daemon behält seine hohen Ports; die Weiterleitung übernimmt die privilegierten. launchd lädt die Jobs beim Systemstart, sodass die Einrichtung einen Neustart übersteht. Sie wirkt sofort (ohne Neustart) und lässt sich mit `sudo yerd unelevate ports` vollständig zurücknehmen. Der Daemon prüft außerdem alle paar Sekunden, ob die Umleitung besteht, sodass die Weiterleitung `http://` → `https://` einer abgesicherten Site kurz nach der Rechteerhöhung den Port im Stil von `:8443` aus der URL weglässt (und ihn nach `unelevate` wieder hinzufügt), auch dafür ohne Neustart.

  Nach der Installation prüft `elevate ports`, ob Port 80 tatsächlich Yerd erreicht. Ist das nicht der Fall, gibt es `installiert, aber die Ports 80/443 erreichen Yerd noch nicht` aus: Wahrscheinlich belegt ein anderer Webserver (Apache, nginx, Valet) 80/443. Stoppe ihn, führe `sudo yerd elevate ports` erneut aus und sieh dir `yerd doctor` an.

  ::: warning Was die Weiterleitung unter macOS stoppt
  - Führe `sudo yerd elevate ports` mit `sudo` aus deinem eigenen Konto aus, nicht aus einer root-Anmeldung: Die Weiterleitung läuft als der Benutzer, der `sudo` aufgerufen hat.
  - Die Forwarder-Jobs erscheinen unter Systemeinstellungen ▸ Allgemein ▸ Anmeldeobjekte ▸ Im Hintergrund erlauben als „Yerd“. Schaltest du das aus, werden die Jobs womöglich nicht geladen. (Forwarder, die Yerd 2.1.1 oder älter installiert hat, können unter dem Namen eines Entwicklers erscheinen, bis du `sudo yerd elevate ports` und, falls du den LAN-Zugriff nutzt, `sudo yerd elevate lan` erneut ausführst.)
  - Verschiebst oder löschst du `Yerd.app`, zeigen die Jobs auf eine fehlende Weiterleitung: Anfragen an 80/443 hängen, statt zu scheitern, und `yerd doctor` meldet, dass die Umleitung installiert ist, Yerd aber nicht erreicht. Führe `sudo yerd elevate ports` vom neuen Ort der App aus erneut aus.
  :::

  ::: info Upgrade von einem Yerd mit pf
  Ältere Yerd-Versionen nutzten eine `pf`-Umleitung (Anchors `dev.yerd` und `dev.yerd.lan` plus die Boot-Jobs `dev.yerd.pf.plist` / `dev.yerd.lan.pf.plist`). Sie konnte brechen, wenn OrbStack, Docker oder die Internetfreigabe pf neu luden, und das Aktivieren von pf störte iCloud Privat-Relay. Yerd nutzt pf nicht mehr. Führe nach dem Upgrade einmal `sudo yerd elevate ports` aus (und `sudo yerd elevate lan`, wenn du den [LAN-Zugriff](../reference/cli/lan) genutzt hast). Bis dahin zeigt `yerd doctor` (und die Diagnose der App) eine `LegacyPortRedirect`-Warnung.

  Jedes `elevate` / `unelevate` unter macOS (ports oder lan) und `sudo yerd uninstall` entfernen außerdem in einem Zug den gesamten alten pf-Zustand (`elevate` tut das erst, wenn die neuen Forwarder laufen; ein fehlgeschlagenes `elevate` lässt ihn also bestehen, bis ein späterer Lauf gelingt): die alten Boot-Jobs, Yerds Zeilen in `/etc/pf.conf`, die geladenen Anchors (das stellt Privat-Relay ohne Neustart wieder her) und die Anchor-Dateien. Yerd schaltet pf nie mit `pfctl -d` ab; es gibt nur die über `pfctl` genommenen Aktivierungsreferenzen frei, und das nur, wenn der verbleibende pf-Zustand ausschließlich aus Apples Standards besteht (sodass nichts anderes, etwa ein VPN-Kill-Switch oder die Internetfreigabe, auf pf angewiesen ist). Andernfalls gibt es `pf may stay enabled until the next reboot` aus. `sudo pfctl -s info` kann pf danach weiterhin als aktiviert anzeigen, weil macOS es für eigene Zwecke aktiviert (eine von `pfd` gehaltene Referenz); das ist normal und betrifft Yerd nicht.

  Da diese Bereinigung beide alten Umleitungen entfernt, erinnert dich das Ausführen nur eines der beiden Befehle daran, den anderen auszuführen: `elevate ports` erinnert dich an `sudo yerd elevate lan`, und `elevate lan` erinnert dich an `sudo yerd elevate ports`. Die Schaltfläche **Beheben** der Desktop-App zeigt keinen solchen Hinweis. Hast du den LAN-Zugriff genutzt, führe also nach dem Beheben der Ports in der App `sudo yerd elevate lan` im Terminal aus.
  :::

  So entfernst du die Weiterleitung von Hand (zum Beispiel vor einem Downgrade auf ein Yerd mit pf):

  ```sh
  sudo launchctl bootout system/dev.yerd.forward.http
  sudo launchctl bootout system/dev.yerd.forward.https
  sudo launchctl bootout system/dev.yerd.lan.forward.http
  sudo launchctl bootout system/dev.yerd.lan.forward.https
  sudo rm -f /Library/LaunchDaemons/dev.yerd.forward.http.plist /Library/LaunchDaemons/dev.yerd.forward.https.plist \
    /Library/LaunchDaemons/dev.yerd.lan.forward.http.plist /Library/LaunchDaemons/dev.yerd.lan.forward.https.plist
  sudo launchctl bootout system/dev.yerd.ports.http
  sudo launchctl bootout system/dev.yerd.ports.https
  sudo launchctl bootout system/dev.yerd.lan.ports.http
  sudo launchctl bootout system/dev.yerd.lan.ports.https
  sudo rm -f /Library/LaunchDaemons/dev.yerd.ports.http.plist /Library/LaunchDaemons/dev.yerd.ports.https.plist \
    /Library/LaunchDaemons/dev.yerd.lan.ports.http.plist /Library/LaunchDaemons/dev.yerd.lan.ports.https.plist
  ```

## Deklarative Systeme (NixOS) {#declarative-systems-nixos}

Manche Linux-Systeme erzeugen `/etc` aus einer Konfiguration und halten Programme in einem schreibgeschützten Store, sodass `yerd-helper` nirgends schreiben kann. Lass auf einem solchen System die Konfiguration dieselben drei Dinge bereitstellen:

| Ziel | Was das System bereitstellt |
|---|---|
| `trust` | Yerds CA-Zertifikat (`ca.cert.pem` im [Datenverzeichnis](./daemon#where-the-daemon-keeps-its-files)) im Root-Zertifikatsspeicher des Systems. Zählt nur, wenn keines der [Anchor-Verzeichnisse](#trust) existiert. |
| `resolver` | Eine [`systemd.dns-delegate`](https://www.freedesktop.org/software/systemd/man/latest/systemd.dns-delegate.html)-Datei, `/etc/systemd/dns-delegate.d/yerd-<tld>.dns-delegate`, die `~<tld>` an Yerds DNS-Adresse schickt. |
| `ports` | Der sysctl `net.ipv4.ip_unprivileged_port_start`, gesetzt auf `80` oder niedriger. |

Yerd erkennt jedes davon. `yerd status` und `yerd doctor` melden es dann als eingerichtet, und `sudo yerd elevate` gibt dafür `bereits durch die Systemkonfiguration bereitgestellt` aus, statt den Helper auszuführen. `elevate trust` aktualisiert trotzdem deine Browser.

Unter NixOS lauten die Einstellungen:

```nix
{
  security.pki.certificateFiles = [ ./yerd-ca.cert.pem ];
  services.resolved = {
    enable = true;
    dnsDelegates.yerd-test.Delegate = {
      DNS = "127.0.0.1:1053";
      Domains = [ "~test" ];
    };
  };
  boot.kernel.sysctl."net.ipv4.ip_unprivileged_port_start" = 80;
}
```

`unelevate` kann Einstellungen aus der Systemkonfiguration nicht rückgängig machen. Entferne sie dort. Die passende systemd-Unit findest du unter [Der Daemon](./daemon#a-unit-from-the-system-configuration).

## Der Ausweichmodus ohne Root-Rechte {#the-rootless-fallback}

Führst du `elevate ports` nie aus (oder lässt es sich nicht anwenden), weicht der Daemon auf hohe Ports aus. Scheitert das Binden des gewünschten Paars mit einem behebbaren Fehler (`PermissionDenied`, `AddrInUse` oder `AddrNotAvailable`), verwirft er jeden teilweise eingerichteten Listener und versucht es mit dem Ausweichpaar:

| Dienst | Privilegiert | Ausweich-Port ohne Root-Rechte |
|---|---|---|
| HTTP | 80 | 8080 |
| HTTPS | 443 | 8443 |

Ohne Rechteerhöhung erreichst du Sites also unter `http://my-app.test:8080`, **sofern** der Resolver installiert ist.

::: tip Du kannst den Resolver gar nicht installieren?
Hast du keine Adminrechte, um `.test` zu routen, lösen diese Namen nirgends auf. Yerd liefert trotzdem jede Site über ein einfaches `localhost` aus: Öffne `http://localhost:8080/~my-app.test` oder einfach `http://localhost:8080/` und wähle aus der Liste. Alles Weitere (den `/~`-Umschalter, die Auswahlliste, den API-Header `X-Yerd-Site` und die Einschränkungen) findest du unter [Localhost-Zugriff](./localhost-access).
:::

Führe [`yerd doctor`](./diagnostics) aus, um zu sehen, welche Ports aktiv sind und was zu tun ist.

::: warning Wenn selbst der Ausweichmodus nicht binden kann
Selten, aber möglich, wenn etwas anderes auch die Ports ohne Root-Rechte schon belegt: Der Daemon startet dann ganz ohne Web-Listener. `yerd status` meldet für beide Ports „liefert nicht aus“, und `yerd doctor` meldet einen harten `WebPortsUnbound`-Fehler. In diesem Zustand **verweigert** `sudo yerd elevate ports` unter macOS: Die Port-Weiterleitung braucht einen aktiv gebundenen Port als Ziel, und es gibt keinen. Gib einen Port frei oder ändere das Ausweichpaar unter Einstellungen ▸ Anwendungsports und starte dann den Daemon neu, bevor du die Rechte erhöhst. Siehe [Diagnose](./diagnostics).
:::

::: info Port-Status unter macOS
Der Daemon unter macOS bindet immer seine hohen Ports (die launchd-Port-Weiterleitung übernimmt 80/443), daher prüft Yerd die Erreichbarkeit, statt sich darauf zu verlassen, dass eine Konfigurationsdatei existiert. Die Prüfung **bestätigt außerdem, dass sie Yerds eigenen Proxy erreicht**: Sie spricht HTTP mit `127.0.0.1:80` und sucht nach der Markierung `Server: yerd` des Proxys. Eine abgebaute Umleitung (oder ein fremder Webserver, der den Port besetzt) wird so korrekt als *nicht* umgeleitet gemeldet. Belegt etwas anderes als Yerd 80/443, meldet `doctor` eine [`ForeignWebListener`](./diagnostics)-Warnung; ist eine Yerd-Weiterleitung installiert, erreicht Port 80 Yerd aber trotzdem nicht, meldet es stattdessen `PortFallback`.
:::

## Das Sicherheitsmodell {#the-security-model}

Die Rechteerhöhung ist winzig und eng begrenzt. Yerd besteht aus drei Programmen mit unterschiedlichen Rechten (plus, unter macOS, einer winzigen Port-Weiterleitung):

```mermaid
flowchart LR
    CLI["yerd (CLI, dein Benutzer)"] -->|IPC-Socket| D["yerdd (Daemon, dein Benutzer)"]
    Elev["sudo yerd elevate"] -->|"startet, einmal pro Ziel"| H["yerd-helper (root, einmalig)"]
```

- **`yerdd`** besitzt den gesamten Laufzeitzustand, den Proxy, DNS und die PHP-FPM-Pools. Läuft nie als root.
- **`yerd`** ist ein schlanker Client. Unter `sudo yerd elevate` läuft es nur zum Koordinieren als root; die privilegierte Operation führt es nie selbst aus.
- **`yerd-helper`** ist ein striktes Einmal-Programm. Jeder Aufruf führt genau eine validierte Operation aus und endet mit einem Exit-Code im Stil von `sysexits.h`.
- **`yerd-forward`** (nur macOS) ist das kleine TCP-Relay, das launchd für die [Port-Weiterleitung](#ports) startet. Es läuft als dein Benutzer, verweigert den Start als root und kopiert nur Bytes zwischen 80/443 und den Ports des Daemons ohne Root-Rechte.

Auch die Desktop-App ist nur ein Client des Daemons und läuft nie als root; ihre Aktionen „Beheben“ rufen `sudo yerd elevate ...` auf, genau wie du es tun würdest, und die passenden Schaltflächen **Zurücksetzen** rufen `sudo yerd unelevate ...` auf (nach einer Bestätigung in der App und der Abfrage des Betriebssystems). Siehe [Funktionen](./desktop-app).

### Was `yerd-helper` sicher macht {#what-makes-yerd-helper-safe}

Der Helper vertraut keinem Aufrufer, nicht einmal dem Daemon:

- **Prüfung der effektiven UID.** Verweigert den Start, wenn seine effektive UID nicht 0 ist (Linux liest `/proc/self/status`; macOS ruft `/usr/bin/id` über den absoluten Pfad auf). Fehlt `/proc`, meldet er „nicht root“, statt Rechte anzunehmen.
- **Eingefrorener, typisierter argv-Vertrag.** Die CLI übergibt ihm genau eine typisierte Operation (`install-ca`, `uninstall-ca`, `install-resolver`, `uninstall-resolver`, `setcap`, `install-port-redirect`, `uninstall-port-redirect`, `install-lan-port-redirect`, `uninstall-lan-port-redirect` und bei einer Headless-Installation unter macOS `install-daemon-job`, `uninstall-daemon-job`), sonst nichts.
- **Erneute Validierung.** Jedes Argument wird vor jedem Seiteneffekt neu geparst: Pfade müssen absolut sein und existieren, die TLD durchläuft den `Tld`-Typ von `yerd-core`, `setcap` wird für jedes Programm verweigert, dessen Basisname nicht `yerdd` ist, und die Operationen für Port-Weiterleitung und Daemon-Job nehmen die UID des aufrufenden Benutzers entgegen (nie `0`), sodass weder `yerd-forward` noch `yerdd` jemals als root laufen.
- **CA-Installation mit festem Fingerabdruck.** Der Helper liest die PEM-Datei, verlangt genau einen `CERTIFICATE`-Block und prüft, dass dessen SHA-256 dem per argv übergebenen Fingerabdruck entspricht. Das verhindert das Unterschieben einer anderen PEM-Datei.
- **Gehärtete Unterprozesse.** Jedes Werkzeug, das er ausführt (`security`, `launchctl`, `update-ca-certificates`, `systemctl`, ...), wird mit `env_clear()` und einem festen `PATH` (`/usr/sbin:/usr/bin:/sbin:/bin`) gestartet, mit `/` als Arbeitsverzeichnis. Er greift nie aufs Netzwerk zu.
- **Atomare Schreibvorgänge.** Dateien werden in eine temporäre Nachbardatei geschrieben, mit `fsync` gesichert und per `rename(2)` an ihren Platz gebracht, mit bereits beim Anlegen gesetztem Modus, sodass es keine Race Condition zwischen Anlegen und chmod gibt.

Auf der Koordinationsseite fügt `sudo yerd elevate` zwei Schutzmaßnahmen hinzu:

- Es leitet die Pfade von `yerd-helper` und `yerdd` aus seinen eigenen vertrauenswürdigen Geschwisterdateien neben `current_exe` ab, nie aus Angaben des Daemons, sodass ein gefälschter Daemon das `setcap` von root nicht auf ein beliebiges Programm richten kann.
- Bevor es dem CA-Pfad des Daemons vertraut, prüft es, dass der Pfad dem aufrufenden Benutzer gehört (über `SUDO_UID`) und nicht für Gruppe/alle beschreibbar ist.

::: tip Den Quellcode lesen
Siehe [`bin/yerd/src/elevate.rs`](https://github.com/forjedio/yerd/blob/main/bin/yerd/src/elevate.rs) und den Helper unter [`bin/yerd-helper/src`](https://github.com/forjedio/yerd/tree/main/bin/yerd-helper/src). Die Aufschlüsselung für Entwickler findest du unter [yerd-helper (privilegiert)](/developer/binaries/yerd-helper) und im [Cross-Platform Model](/developer/cross-platform).
:::

## Die Ausgabe lesen {#reading-the-output}

`elevate` beschreibt jeden Schritt. Ein vollständiger Lauf sieht so aus:

```
==> trust: trusting the local CA in the system store
    ok
==> resolver: routing *.test → 127.0.0.1:1053
    ok
==> ports: granting cap_net_bind_service to yerdd
    ok
    restart the yerd daemon (as your user) for 80/443 to take effect.
```

Ergebnisse:

- **`ok`**: erfolgreich (die Operationen sind idempotent, ein erneuter Lauf ist also sicher).
- **`bereits durch die Systemkonfiguration bereitgestellt`**: Es gab nichts zu installieren (siehe [Deklarative Systeme](#declarative-systems-nixos)).
- **`übersprungen (auf diesem Host nicht unterstützt)`**: Das Ziel gilt hier nicht (z. B. `resolver` unter Linux ohne eindeutig erkannten, unterstützten Manager). Der Lauf geht weiter.
- **`failed: ...`**: ein echter Fehler; der Exit-Status dieses Ziels wird gemeldet und der Befehl endet mit einem Code ungleich null, die anderen Ziele laufen aber trotzdem.

## Siehe auch {#see-also}

- [HTTPS und Zertifikate](./https): die lokale CA und die Zertifikate pro Site
- [DNS und .test-Domains](./dns): wie die `*.test`-Auflösung funktioniert
- [Diagnose](./diagnostics): `yerd doctor` und was es prüft
- [CLI-Referenz](../reference/cli/): die vollständige Syntax von `elevate` / `unelevate`
- [yerd-helper (privilegiert)](/developer/binaries/yerd-helper): das Innenleben des Helpers
