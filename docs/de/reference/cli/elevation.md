# Rechteerhöhung {#elevation}

`elevate` und `unelevate` führen eine einmalige Einrichtung von Rechten auf Systemebene durch und müssen mit `sudo` ausgeführt werden. Anders als jeder andere Befehl entsprechen sie **keiner** einzelnen IPC-Anfrage: Die CLI holt schreibgeschützte Angaben von deinem laufenden Daemon und startet dann für jede privilegierte Operation den geprüften `yerd-helper`. (Der Versuch, sie über IPC zu leiten, ist ein ausdrücklicher Bedienfehler.)

| Befehl | Beschreibung |
| --- | --- |
| `sudo yerd elevate [TARGET]` | yerd Rechte auf Systemebene gewähren. Ohne Ziel = alles gewähren. |
| `sudo yerd unelevate [TARGET]` | Rückgängig machen, was `elevate` eingerichtet hat. Ohne Ziel = alles zurücknehmen. |

## Ziele {#targets}

| Ziel | Beschreibung |
| --- | --- |
| `trust` | Der lokalen CA im Zertifikatsspeicher des Systems vertrauen. |
| `resolver` | `*.<tld>`-Anfragen an den DNS-Responder von yerd leiten. |
| `ports` | Dem Daemon erlauben, die privilegierten Ports 80/443 zu binden. |
| `lan` | 80/443 von **anderen Geräten** im LAN erreichen (siehe [LAN-Freigabe](./lan)). |

```sh
sudo yerd elevate            # grant all three, in order: trust -> resolver -> ports
sudo yerd elevate trust      # just trust the local CA
sudo yerd elevate resolver   # just route *.test to the yerd DNS responder
sudo yerd elevate ports      # just allow binding 80/443
sudo yerd elevate lan        # allow LAN devices to reach 80/443 (after `yerd lan enable`)
sudo yerd unelevate          # revert everything
sudo yerd unelevate trust    # just untrust the CA
sudo yerd unelevate lan      # remove the LAN port forwarder (macOS)
```

Ohne Ziel wenden `elevate`/`unelevate` **nur** die drei Kernziele in der Reihenfolge `trust -> resolver -> ports` an. `lan` ist getrennt und optional: Es gehört **nicht** zum „alles“ ohne Ziel, und du führst es erst nach `yerd lan enable` aus, sodass `unelevate` ohne Ziel die LAN-Umleitung nicht entfernt. Ein vollständiges [`yerd uninstall`](./uninstall) baut zusätzlich auch die LAN-Portweiterleitung ab, sodass nach einer kompletten Deinstallation nichts zurückbleibt.

::: warning Unterschiede zwischen Plattformen
- **Linux:** `ports` ist eine einmalige `setcap cap_net_bind_service`-Berechtigung für `yerdd`. Starte den Daemon danach neu, damit 80/443 wirksam werden. Es gibt keine saubere Umkehroperation, daher gibt `unelevate ports` nur den manuellen `setcap -r`-Befehl aus, statt ihn auszuführen. Paket-Upgrades setzen `setcap` zurück, führe danach also `elevate ports` erneut aus. `lan` nutzt dieselbe `setcap`-Berechtigung (ein Wildcard-Bind braucht dieselbe Capability), daher ist `elevate lan` unter Linux gleichbedeutend mit `elevate ports`. Steht der sysctl `net.ipv4.ip_unprivileged_port_start` bereits auf `80` oder niedriger, führt `ports` kein `setcap` aus und meldet `bereits durch die Systemkonfiguration bereitgestellt`; `trust` und `resolver` tun dasselbe für eine CA im Root-Zertifikatsspeicher des Systems und eine `systemd.dns-delegate(5)`-Datei. Siehe [Deklarative Systeme (NixOS)](../../guide/elevation#declarative-systems-nixos).
- **macOS:** `ports` installiert zwei LaunchDaemons im Besitz von root (`dev.yerd.forward.http` / `dev.yerd.forward.https`), sodass launchd auf `127.0.0.1:80`/`443` lauscht und das Relay `yerd-forward` als dein Benutzer startet, das 80 an den HTTP-Port ohne Root-Rechte des Daemons und 443 an seinen HTTPS-Port weiterreicht. Es wirkt sofort (ohne Daemon-Neustart), übersteht Neustarts, und `unelevate ports` entfernt es. Führe es über `sudo` aus deinem eigenen Konto aus, nicht aus einer root-Anmeldung. Danach prüft es, ob Port 80 Yerd erreicht, und fordert dich andernfalls auf, jeden anderen Webserver (Apache, nginx, Valet) zu stoppen und es erneut auszuführen. `lan` installiert ein **separates** Paar (`dev.yerd.lan.forward.http` / `dev.yerd.lan.forward.https`) auf `0.0.0.0:80`/`443`, damit andere Geräte 80/443 erreichen; es setzt `ports` für den Zugriff auf dem eigenen Rechner voraus, und `unelevate lan` entfernt nur das LAN-Paar.
- **Upgrade unter macOS:** Ältere Versionen nutzten eine `pf`-Umleitung. Jedes `elevate`/`unelevate` von `ports` oder `lan` unter macOS entfernt außerdem diesen alten pf-Zustand (für die Loopback- und die LAN-Umleitung; `elevate` tut das erst, wenn die neuen Forwarder laufen, ein fehlgeschlagenes `elevate` lässt ihn also bestehen), führe also nach dem Upgrade einmal `sudo yerd elevate ports` aus, dazu `sudo yerd elevate lan`, wenn du LAN-Zugriff genutzt hast. Entfernt ein Lauf eine alte Umleitung, die er nicht ersetzt (zum Beispiel entfernt `elevate lan` die alte Loopback-Umleitung), sagt dir die CLI, welcher Befehl sie wiederherstellt. Details und Befehle zum manuellen Entfernen findest du unter [Rechteerhöhung und Berechtigungen](../../guide/elevation#ports).

Auf einem Host, auf dem ein Ziel nicht unterstützt wird (zum Beispiel `resolver` ohne systemd-resolved oder NetworkManager), wird dieser Schritt **übersprungen**, nicht als fehlgeschlagen gewertet, und es werden Hinweise ausgegeben. Die Unterstützung für NetworkManager erfordert `dnsmasq` und `nmcli`.
:::

`sudo yerd uninstall` nimmt alle drei zurück (es führt dasselbe `unelevate` aus), wenn yerd vollständig entfernt wird; siehe [Deinstallation](./uninstall). Beim Entfernen einer CA aus dem Zertifikatsspeicher bestätigt `yerd-helper` zuerst, dass das gefundene Zertifikat Yerds eigenes ist (Subject CN `Yerd Local CA`), und verweigert sonst, sodass ein falscher Fingerabdruck keine fremde vertrauenswürdige Root-CA löschen kann.

## Die TLD ändern {#changing-the-tld}

`yerd tld` ändert die TLD, unter der Yerd Sites bereitstellt. Wie `elevate` muss es mit `sudo` laufen: Es installiert über `yerd-helper` den Resolver für die neue TLD und entfernt den alten, dann lässt es den Daemon die neue TLD speichern und damit neu starten.

| Befehl | Beschreibung |
| --- | --- |
| `sudo yerd tld set <NAME>` | Sites unter `*.<NAME>` statt der aktuellen TLD bereitstellen. |
| `sudo yerd tld reset` | Zur Standard-TLD `.test` zurückkehren. |

```sh
sudo yerd tld set yerd    # serve sites on *.yerd
sudo yerd tld reset       # back to *.test
```

`<NAME>` muss ein einzelnes Label sein und darf weder eine öffentliche TLD (jede ICANN-TLD wie `com` oder `dev`) noch `local`, `localhost`, `onion`, `invalid`, eine Zahl wie `123` oder `0x1f` (Browser würden die Namen als IP-Adressen lesen) oder ein `xn--`-Label (Punycode) sein. Schlägt ein Schritt fehl, nimmt Yerd die vorherigen zurück, damit die alte TLD bleibt. Lässt sich dieses Zurücknehmen oder der abschließende Neustart nicht bestätigen, endet der Befehl mit Code `74`: Führe `yerd doctor` aus, um zu sehen, was zu beheben ist. Es läuft immer nur eine Änderung gleichzeitig, und Strg-C oder ein geschlossenes Terminal bricht sie nicht mittendrin ab. Projekt-URLs und andere Geräte werden nicht angepasst; siehe [Die TLD ändern](../../guide/dns#changing-the-tld).

| Exit-Code | Bedeutung |
| --- | --- |
| `0` | Die TLD wurde geändert und der Daemon damit neu gestartet, auch wenn ein Schritt fehlgeschlagen ist, nachdem ein anderer Lauf den Daemon bereits auf diese TLD umgestellt hatte. |
| `1` | Die Änderung wurde abgelehnt (auch während eine andere TLD-Änderung läuft), oder sie ist fehlgeschlagen und es hat sich nichts geändert oder sie wurde zurückgenommen. |
| `2` | Der Name ist keine gültige TLD. |
| `69` | Der Daemon war nicht erreichbar, oder sein DNS-Zustand konnte nicht gelesen werden. Es wurde nichts geändert. |
| `74` | Das Binary `yerd-helper` wurde nicht gefunden oder die Sperre für die TLD-Änderung konnte nicht gesetzt werden (es wurde nichts geändert), oder das Ergebnis muss geprüft werden: Die Änderung wurde gespeichert, aber der Neustart konnte nicht bestätigt werden, das Ergebnis ist unbekannt, oder das Zurücksetzen wurde nicht vollständig abgeschlossen. Führe `yerd doctor` aus. |
| `77` | Nicht als Root ausgeführt. |

Die [Anleitung zu Rechteerhöhung und Berechtigungen](../../guide/elevation) erklärt das Sicherheitsmodell und die Grenze von `yerd-helper` im Detail.
