---
description: Schritt für Schritt von Laravel Herd, Valet oder Lerd zu Yerd wechseln – zuerst die Dienste des anderen Tools stoppen, Yerd die Rechte erteilen, prüfen und sauber zurückwechseln.
---

# Umstieg auf Yerd {#switching-to-yerd}

Yerd, [Laravel Herd](https://herd.laravel.com), [Valet](https://laravel.com/docs/valet) und [Lerd](https://github.com/lerd-env/lerd) erledigen für die lokale Entwicklung alle dieselbe Aufgabe auf Betriebssystemebene, und damit greifen sie alle auf **dieselben drei Systemressourcen** zu:

- **Ports 80 und 443** – auf jedem kann immer nur ein Prozess lauschen.
- **Der `*.test`-Resolver** – eine Resolver-Route des Betriebssystems pro TLD (`/etc/resolver/test` unter macOS, Snippets für systemd-resolved/NetworkManager unter Linux).
- **Eine vertrauenswürdige lokale CA** – jedes Tool installiert seine eigene in den Zertifikatsspeicher des Systems.

Weil jede dieser Ressourcen nur einen Besitzer haben kann, **können zwei Tools nicht gleichzeitig laufen**, ohne sich um Ports und DNS zu streiten. Beim Umstieg geht es deshalb vor allem darum, diese drei Dinge sauber zu übergeben: das alte Tool stoppen, Yerd die Ports und den Resolver übernehmen lassen und sie (falls du je zurückwechselst) wieder zurückgeben.

::: tip Die eine Regel
**Stoppe die Dienste des anderen Tools, bevor du `sudo yerd elevate` ausführst.** Alles andere sind Details.
:::

Noch unentschlossen? Sieh dir an, wie sich Yerd [mit Herd, Lerd, Flock und EnvKit vergleicht](/de/vs/).

Diese Anleitung ist für den Umstieg auf *Rechnern, die du schon* für PHP-Entwicklung nutzt. Auf einem frischen Rechner gibt es nichts zu migrieren – folge einfach [Erste Schritte](./getting-started).

## Bevor du anfängst {#before-you-start}

- **Dein Projektcode ist sicher.** Keinem dieser Tools gehört dein Quellcode – sie stellen nur Ordner bereit. Der Umstieg ändert, *was* `*.test` *bereitstellt*, nicht deine Dateien. Du musst kein Projekt verschieben oder kopieren.
- **PHP-Versionen werden nicht übernommen.** Yerd installiert seine eigenen [vorgefertigten PHP-Builds](./php-versions); es nutzt kein PHP von Herd, Valet oder Homebrew. [Erste Schritte](./getting-started) zeigt dir, wie du die benötigten Versionen installierst.
- **Du kannst das alte Tool installiert lassen.** Um Yerd auszuprobieren, musst du Herd/Valet/Lerd nicht deinstallieren – nur können nicht beide gleichzeitig *bereitstellen*. Bleibt es installiert, ist der Rückweg ein Kinderspiel.
- **Deine Einstellungen pro Site können mitkommen.** Yerd [importiert](./importing-from-other-tools) die PHP-Version, HTTPS, Domains und Dienste jedes Projekts aus Herd, Valet, Lerd, Flock und EnvKit in eine `.yerd.toml`. Es liest die Dateien des anderen Tools nur, also führe den Import aus, bevor du dieses Tool deinstallierst.

::: warning Subdomains standardmäßig nur für die Apex-Domain
Wenn du dich darauf verlassen hast, dass Valet/Herd *jede* Subdomain einer Site (`api.my-app.test`, `admin.my-app.test`, ...) implizit auflöst: In Yerd antwortet eine Site standardmäßig nur auf ihre exakte Apex-Domain `my-app.test`. Registriere die benötigten Subdomains explizit oder hol dir das alte Catch-all-Verhalten mit `yerd domain add my-app '*.my-app.test'` zurück. Siehe die [Domains-Referenz](../reference/cli/domains).
:::

## Schritt 1 – Das andere Tool stoppen {#step-1-stop-the-other-tool}

Stoppe, was auch immer gerade `*.test` bereitstellt, damit es die Ports 80/443 freigibt und keine `.test`-DNS-Anfragen mehr beantwortet. Wähle dein Tool:

### Von Laravel Herd {#from-laravel-herd}

Herd betreibt `nginx` + `dnsmasq` als Hintergrunddienste.

- **Beende Herd** (oder pausiere/stoppe in der App seine Dienste) **oder** im Terminal:
  ```sh
  herd stop          # stop Herd's nginx/php/dnsmasq services
  ```
- Herd startet seine Dienste bei der Anmeldung eventuell neu. Wenn du endgültig umsteigst, beende Herd vollständig (und entferne es am besten aus den Anmeldeobjekten), damit es sich nach dem nächsten Neustart nicht wieder Port 80 schnappt.

### Von Laravel Valet {#from-laravel-valet}

Valet betreibt `nginx` + `dnsmasq` über Homebrew.

```sh
valet stop         # stop nginx + dnsmasq (releases 80/443 and *.test DNS)
```

Wenn du weitergehen und Valet auch seine eigenen DNS- und Loopback-Hooks entfernen lassen willst:

```sh
valet uninstall    # removes Valet's nginx/dnsmasq config (keeps your sites list)
```

`valet stop` reicht für den Umstieg; `valet uninstall` ist für einen endgültigen Wechsel. Führe
`yerd migrate valet` vor `valet uninstall --force` aus, denn das löscht `~/.config/valet` und
damit die Site-Liste, aus der Yerd importiert.

### Von Lerd {#from-lerd}

Lerd betreibt deinen Stack in **rootlosen Podman-Containern**.

```sh
lerd stop          # stop Lerd's containers (frees 80/443)
```

Hält ein verirrter Container noch einen Port belegt, stoppe ihn direkt mit `podman stop <name>` (oder finde ihn mit `podman ps`).

### Jedes andere Tool {#any-other-tool}

Das Prinzip ist dasselbe: **Stoppe alles, was auf 80/443 lauscht und `*.test` beantwortet.** So findest du, wer die Ports besetzt:

```sh
# macOS / Linux - who holds 80 and 443?
sudo lsof -nP -iTCP:80 -sTCP:LISTEN
sudo lsof -nP -iTCP:443 -sTCP:LISTEN
```

## Schritt 2 – Yerd installieren {#step-2-install-yerd}

Wenn das andere Tool gestoppt ist, folge **[Erste Schritte](./getting-started)**, um Yerd zu installieren und das Onboarding beim ersten Start zu durchlaufen – es installiert und startet den Daemon, installiert eine PHP-Version und parkt einen Projektordner, alles aus der App heraus.

Hol dann deine Sites rüber: **Importieren aus…** auf der Seite **Sites** oder `yerd migrate herd` (oder `valet`, `lerd`, `flock`) parkt dieselben Ordner, verknüpft dieselben Sites und schreibt die Einstellungen jedes Projekts. Siehe [Aus anderen Tools importieren](./importing-from-other-tools).

Das alles kannst du **vor** der Rechteerhöhung erledigen: Ohne Rechteerhöhung stellt Yerd auf den [rootlosen Ausweich-Ports](./elevation#the-rootless-fallback) `8080`/`8443` bereit, sodass du es prüfen kannst (`http://my-app.test:8080`), während das alte Tool gestoppt ist.

## Schritt 3 – Yerd die Rechte erteilen {#step-3-elevate-yerd}

Übergib Yerd die drei System-Hooks. In der Desktop-App ist das der Button **Diagnose → Alle beheben**, im Terminal:

```sh
sudo yerd elevate          # trust the CA · route *.test · allow 80/443
```

Das lässt das System der lokalen CA von Yerd vertrauen, richtet den `*.test`-Resolver auf das DNS von Yerd aus und lässt den Daemon auf 80/443 bereitstellen (über einen launchd-Port-Forwarder unter macOS, `setcap` unter Linux). Was jeder Schritt genau tut, steht unter [Rechteerhöhung und Berechtigungen](./elevation).

::: tip macOS sichert deinen alten Resolver
Existiert unter macOS bereits ein `/etc/resolver/test` (ein Überbleibsel von Valet/Herd), **legt** `yerd elevate resolver` vor dem Ersetzen **ein Backup an** – so kann [der Rückwechsel](#switching-back) dein vorheriges DNS exakt wiederherstellen. Linux hat keinen Backup-Mechanismus; das Drop-in wird einfach hinzugefügt bzw. entfernt.
:::

## Schritt 4 – Prüfen {#step-4-verify}

```sh
yerd doctor        # checks CA trust, the *.test resolver, ports, PHP, and sites
```

`doctor` ist die maßgebliche Instanz für einen sauberen Umstieg. Achte auf:

- **`ForeignWebListener`** – etwas *anderes als Yerd* hält noch 80 oder 443 belegt. Das alte Tool ist nicht vollständig gestoppt (zurück zu [Schritt 1](#step-1-stop-the-other-tool)). Yerd erkennt das, indem es auf dem Port nach seiner eigenen Kennung `Server: yerd` sucht.
- **Ports sind auf 8080/8443 zurückgefallen** – die Rechteerhöhung hat die privilegierten Ports nicht bekommen (oft aus demselben Grund). Stoppe das andere Tool erneut und führe `sudo yerd elevate ports` noch einmal aus.
- **Resolver / CA nicht eingerichtet** – führe das passende `sudo yerd elevate <target>` erneut aus.

Öffne dann `https://my-app.test` – samt Schloss.

::: warning DNS leeren / Browser neu starten
Nach den Resolver-Änderungen haben Betriebssystem oder Browser eventuell noch die alte Antwort im Cache (oder eine HSTS-Regel/Weiterleitung des vorherigen Tools). Wenn eine `.test`-Site nicht aufgelöst wird oder eine Zertifikatswarnung zeigt:

```sh
# macOS - flush the DNS cache
sudo dscacheutil -flushcache; sudo killall -HUP mDNSResponder
```

Unter Linux lädt Yerd den erkannten, unterstützten Resolver-Manager für dich neu. Starte den Browser neu, wenn eine Site an der alten CA oder einer HTTPS-Weiterleitung hängt.
:::

## Parallel betreiben (ohne Umstieg) {#running-side-by-side-without-switching}

Wenn du Yerd nur *ausprobieren* willst, ohne dein aktuelles Tool aufzugeben, **erteile keine Rechte**. Lass 80/443 und `*.test` beim anderen Tool und erreiche die Sites von Yerd stattdessen über seine rootlosen Ports:

- `http://my-app.test:8080` / `https://my-app.test:8443`

So gibt es keine Konflikte – aber das ist ein Testmodus, nicht das „einfach die URL eintippen“-Erlebnis. Um Yerd zum Standard zu machen, stoppe das andere Tool und erteile die Rechte.

## Zurückwechseln {#switching-back}

Der Rückwechsel ist der umgekehrte Weg: Gib die drei Hooks an das andere Tool zurück.

1. **Nimm Yerd die Rechte**, damit es Resolver, CA-Vertrauen und Ports freigibt:
   ```sh
   sudo yerd unelevate        # revert all three
   ```
   - Unter **macOS** **stellt** `unelevate resolver` **das in Schritt 3 angelegte Resolver-Backup wieder her** (und versetzt DNS in den Zustand vor Yerd zurück), und `unelevate ports` entfernt den Port-Forwarder. Wenn du den [LAN-Zugriff](../reference/cli/lan) genutzt hast, führe auch `sudo yerd unelevate lan` aus, sonst hält der LAN-Forwarder 80/443 weiter belegt und das andere Tool kann sie nicht binden.
   - Unter **Linux** entfernt es die Resolver-Snippets der TLD für systemd-resolved und NetworkManager und behält den gemeinsamen NetworkManager-Schalter, solange eine andere Yerd-TLD ihn noch nutzt. `setcap` lässt sich nicht sauber umkehren, daher gibt `unelevate ports` nur den manuellen Befehl aus (`sudo setcap -r <path-to-yerdd>`) – es schadet nicht, das stehen zu lassen, aber führe ihn aus, wenn du es loswerden willst.

2. **Stoppe den Daemon von Yerd**, damit er keine Ports belegt, wenn das andere Tool startet:
   ```sh
   yerd stop          # or quit the desktop app (which stops the daemon)
   ```

3. **Starte die Dienste des anderen Tools wieder** und lass es sich Ports, DNS und seine eigene CA zurückholen:
   ```sh
   valet start        # Valet  (or `valet install` if you uninstalled it)
   # herd start / launch Herd
   # lerd start
   ```

4. **Leere den DNS-Cache** (siehe die Warnung oben) und starte deinen Browser neu.

::: tip Beide CAs vertraut ist in Ordnung
Der Rückwechsel *erfordert* nicht, die CA von Yerd zu entfernen – mehr als eine vertrauenswürdige lokale CA im Systemspeicher schadet nicht (der Browser vertraut Zertifikaten jeder von ihnen). `sudo yerd unelevate trust` entfernt die von Yerd, wenn du einen aufgeräumten Speicher willst; der Helfer entfernt immer nur das Zertifikat mit dem Subject `Yerd Local CA`, nie die Root-CA von jemand anderem.
:::

## Yerd komplett entfernen {#removing-yerd-entirely}

Wenn du nicht zurückkommst, führe eine vollständige Deinstallation durch – sie führt dasselbe `unelevate` (alle drei Ziele) aus, **bevor** sie die Binärdateien löscht, damit die Systemänderungen rückgängig gemacht werden, solange `yerd-helper` noch existiert:

```sh
sudo yerd uninstall        # un-elevates, then removes daemon, config, data, binaries
```

Führe sie **mit `sudo`** aus – die Änderungen an Vertrauen, Resolver und Ports lassen sich nicht mehr rückgängig machen, sobald der Helfer weg ist. Siehe die [Referenz zur Deinstallation](../reference/cli/uninstall).

## Siehe auch {#see-also}

- [Erste Schritte](./getting-started) – Installation und erste Site
- [Aus anderen Tools importieren](./importing-from-other-tools) – die Einstellungen jeder Site übernehmen
- [Rechteerhöhung und Berechtigungen](./elevation) – was `elevate`/`unelevate` genau ändern
- [DNS und .test-Domains](./dns) – wie die Auflösung von `*.test` funktioniert
- [HTTPS und Zertifikate](./https) – die lokale CA und die Zertifikate pro Site
- [Diagnose](./diagnostics) – `yerd doctor` und was es prüft
