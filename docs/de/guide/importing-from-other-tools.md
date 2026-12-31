---
description: Übernimm die Einstellungen pro Site aus Laravel Herd, Laravel Valet, Lerd, Flock und EnvKit in eine .yerd.toml, ein Projekt nach dem anderen oder alle Sites auf einmal, ohne das andere Tool zu verändern.
---

# Aus anderen Tools importieren {#importing-from-other-tools}

Du kommst von [Laravel Herd](https://herd.laravel.com), [Laravel Valet](https://laravel.com/docs/valet),
[Lerd](https://github.com/lerd-env/lerd), Flock oder EnvKit?
Yerd liest die Einstellungen, die diese Tools für jedes Projekt speichern (seine
PHP-Version, HTTPS, zusätzliche Domains, Dienste und, wo sie sich sauber übertragen lassen, seine
Prozesse), schreibt sie in die [`.yerd.toml`](./project-file) des Projekts und wendet diese Datei
dann an. Die Dateien des anderen Tools werden nur gelesen: Yerd ändert, stoppt oder deinstalliert es
nie. Du kannst es also installiert lassen, während du Yerd ausprobierst, und jederzeit zurückwechseln.

Es gibt zwei Wege:

- **Ein Projekt nach dem anderen**, über den Verknüpfen-Dialog, das ···-Menü einer Site oder `yerd init`.
- **Alles, was ein Tool kennt**, mit der Schaltfläche **Importieren aus…** auf der Seite **Sites**
  oder `yerd migrate <herd|valet|lerd|flock>`. Das parkt die geparkten Ordner des Tools, verknüpft seine
  Sites, schreibt die Einstellungen jedes Projekts und legt seine Proxys neu an.

In beiden Fällen siehst du zuerst eine Vorschau, und nichts wird geschrieben, bevor du sie annimmst.

::: tip Vor dem Deinstallieren importieren
Führe den Import aus, solange die Dateien des anderen Tools noch auf der Festplatte liegen. Das Tool
zu stoppen (siehe [Umstieg auf Yerd](./switching-to-yerd)) ist kein Problem; seinen
Einstellungsordner zu löschen schon.
:::

## Was der Import der einzelnen Tools liest {#what-each-tool-s-import-reads}

| Tool | Pro Projekt | Rechnerweit (Sammelimport) |
| --- | --- | --- |
| Laravel Herd (macOS) | `herd.yml`, `.valetrc`, `.valetphprc` | Herds Valet-Ordner: `config.json` (TLD und geparkte Ordner), seine `Sites`-Links, `Certificates` sowie die Markierungen für isoliertes PHP und Proxys in `Nginx` |
| Laravel Valet (macOS) | `.valetrc`, `.valetphprc` | `~/.config/valet`: `config.json` (TLD und geparkte Ordner), seine `Sites`-Links, `Certificates` sowie die Markierungen für isoliertes PHP und Proxys in `Nginx` |
| Lerd | `.lerd.yaml` mit `.lerd.local.yaml` darüber, `.php-version` | `config.yaml` (TLD und geparkte Ordner) und `sites.yaml` (verknüpfte Sites) |
| Flock | `.flockrc` im Ordner und in seinen übergeordneten Ordnern | `config.json` (TLD, geparkte Ordner, Sites und Proxys) |
| EnvKit | `envkit.json` mit `envkit.local.json` darüber | Nicht gelesen: EnvKit wird ein Projekt nach dem anderen importiert |

Yerd findet diese Dateien dort, wo jedes Tool sie standardmäßig ablegt. Die von Lerd beachten
`XDG_CONFIG_HOME` und `XDG_DATA_HOME`, die von Flock beachten `FLOCK_HOME`, so wie der Yerd-Daemon
sie sieht.

`.valetrc` und `.valetphprc` zählen nur dann für Herd, wenn Herd den Ordner kennt (ein Link, ein
geparkter Ordner oder eine `herd.yml`); sonst zählen sie für Valet. Die rechnerweiten Register von
Herd und Valet und damit ihr Sammelimport (**Importieren aus…** und `yerd migrate`) werden nur
unter macOS gelesen. Ein einzelnes Projekt über `herd.yml`, `.valetrc` oder `.valetphprc` zu
finden, funktioniert auf jedem Betriebssystem.

### Was übernommen wird und was nicht {#what-maps-and-what-doesn-t}

Die Rangfolge jedes Tools bleibt erhalten. Bei Herd hat eine isolierte PHP-Version Vorrang vor
`herd.yml`, das wiederum Vorrang vor `.valetphprc` und `.valetrc` hat. Bei Valet hat eine isolierte
PHP-Version Vorrang vor `.valetphprc`, das wiederum Vorrang vor `.valetrc` hat. Bei Lerd hat `.lerd.yaml`
Vorrang vor `.php-version`, das wiederum Vorrang vor `sites.yaml` hat. Domains verlieren die TLD des
anderen Tools und werden zu [zusätzlichen Domains](./sites) in Yerd, aus `admin.shop.test` wird also
`admin.shop`.

| Tool | Importiert | Als nicht importiert aufgeführt |
| --- | --- | --- |
| Herd | Site-Name, PHP, HTTPS, Aliase und zusätzliche Links, Dienste aus `herd.yml` | `integrations`, `workspaces`, `app_server` und andere `herd.yml`-Schlüssel, für die Yerd keine Entsprechung hat |
| Valet | Site-Name, PHP, HTTPS, zusätzliche Links | Ein eigener `LocalValetDriver.php` |
| Lerd | PHP, Node, HTTPS, Domains, Dienste, die Laravel-Worker `queue`, `schedule` und `horizon`, eigene Worker | Eigene Dienstdefinitionen, die Worker `reverb` und `stripe`, `public_dir`, FrankenPHP- und Container-Einstellungen, `db` (Datenbanken werden nicht angelegt) |
| Flock | PHP, Node, HTTPS, Aliase und Subdomains | Site-Typen ohne PHP, `server`, `worker`, `reverb`, `root` |
| EnvKit | PHP, Erweiterungen, Domain und Aliase, Datenbank-Engines als Dienste, Prozesse, der Scheduler, Queue-Worker | Werte aus `php.ini`, `tasks`, `hooks`, `web_server`, die Datenbanken selbst, unsichere Queue-Argumente |

Jede Einstellung, die nicht importiert wird, steht mit ihrem Grund in der Liste, damit nichts
stillschweigend verschwindet. Eine `.nvmrc` oder `.node-version` im Projekt hat immer Vorrang vor
einer Node-Version aus einem anderen Tool, weil Yerd diese Dateien selbst liest.

::: info Eine vorhandene `.yerd.toml` hat immer Vorrang
Für einen Ordner, der bereits eine `.yerd.toml` hat, wird nie ein Import angeboten. Bearbeite oder
lösche die Datei zuerst, wenn du sie ersetzen willst. Ein Sammelimport wendet stattdessen die
vorhandene Datei so an, wie sie ist.
:::

## Ein Projekt nach dem anderen {#one-project-at-a-time}

### In der Desktop-App {#in-the-desktop-app}

Öffne **Neue Site** → **Ordner nutzen** (oder **Site verknüpfen** in der Befehlspalette) und wähle
das Projekt. Hat ein anderes Tool Einstellungen dafür, weist ein Banner darauf hin, mit einem
Schalter **Importieren**, der standardmäßig an ist. **Anzeigen, was importiert wird** öffnet die
Vorschau: die `.yerd.toml`, die Yerd schreiben wird, und die Einstellungen, die es auslässt. Kennen
mehrere Tools den Ordner, wählst du zuerst eines aus. Schaltest du den Schalter aus, wird der Ordner
wie gewohnt verknüpft.

<ThemedImage light="/images/site-link-import-light.webp" dark="/images/site-link-import-dark.webp" alt="Der Verknüpfen-Dialog mit einem Banner, laut dem der Ordner Einstellungen von Herd hat, dem eingeschalteten Schalter Importieren und der Vorschau der .yerd.toml, die geschrieben wird" />

Eine Site, die Yerd schon ausliefert (etwa aus einem geparkten Ordner), zeigt in der Liste ein
kleines Etikett **Importieren**, wenn ein anderes Tool Einstellungen für sie hat. Ihr ···-Menü
bietet dann **Einstellungen aus {tool} importieren…**, das dieselbe Vorschau öffnet und die Datei
schreibt und anwendet, wenn du zustimmst.

<ThemedImage light="/images/site-import-settings-light.webp" dark="/images/site-import-settings-dark.webp" alt="Der Dialog „Einstellungen importieren“ für eine Site mit der aus Lerd übersetzten .yerd.toml und den Einstellungen, die nicht importiert werden" />

Nachdem du einen Ordner geparkt hast, sagt dir ein Hinweis, wie viele seiner Projekte andere Tools
kennen, und bietet den Sammelimport an, wenn die Installation dieses Tools auf diesem Rechner
gefunden wurde.

### Im Terminal {#from-the-terminal}

In einem Ordner ohne `.yerd.toml` bietet [`yerd init`](../reference/cli/init) den Import vor seinem
Assistenten an:

```sh
cd ~/code/shop
yerd init
```

Es gibt die Datei aus, die es schreiben würde, und die Einstellungen, die es auslässt, und fragt
dann nach. Antwortest du mit Nein, startet stattdessen der gewohnte Assistent. `yerd link` und
`yerd park` geben einen einzeiligen Hinweis aus, wenn der Ordner Einstellungen eines anderen Tools
hat.

## Alle Sites auf einmal {#every-site-at-once}

**Importieren aus…** auf der Seite **Sites** oder `yerd migrate` importiert jede Site, die das Tool
auf diesem Rechner kennt. Herd und Valet werden nur unter macOS angeboten.

```sh
yerd migrate lerd
```

Zuerst siehst du den Plan:

- **Geparkte Ordner**, die Yerd parken wird (oder schon parkt).
- **Sites**, jeweils mit dem, was mit ihnen passiert: verknüpft, bereits eine Site oder aus ihrem
  geparkten Ordner ausgeliefert, und ob eine `.yerd.toml` geschrieben oder die bereits im Ordner
  vorhandene angewendet wird.
- **Proxys**, neu angelegt als [Reverse-Proxys](./proxies) in Yerd, mit HTTPS, wenn das Tool es
  hatte.
- **Konflikte**, etwa ein Name, den schon eine andere Yerd-Site verwendet. Diese Sites werden mit
  einer Warnung übersprungen; alles andere läuft trotzdem.

<ThemedImage light="/images/sites-bulk-import-light.webp" dark="/images/sites-bulk-import-dark.webp" alt="Der Dialog „Aus einem anderen Tool importieren“ mit dem geparkten Ordner von Lerd, seinen Sites und dem, was mit jeder passiert, einem Proxy und dem Schalter für Prozesse" />

Nichts ändert sich, bevor du bestätigst. Ohne Terminal gibt `yerd migrate` nur den Plan aus; hänge
`--yes` an, um ohne Nachfrage zu importieren. `--json` gibt den Plan aus, mit `--yes` das Ergebnis
des Jobs. Siehe die [Befehlsreferenz](../reference/cli/sites#yerd-migrate).

## Prozesse brauchen deine Erlaubnis {#processes-need-your-permission}

Manche Einstellungen werden zu [Site-Prozessen](./site-processes), etwa der Queue-Worker von Lerd
oder der Scheduler von EnvKit. Yerd führt diese Befehle als du aus, daher werden sie nur importiert,
wenn du sie erlaubst, genau wie bei einer eingecheckten `.yerd.toml`:

- Bei einem einzelnen Projekt listet der Freigabedialog für Prozesse jeden Befehl auf, bevor
  irgendetwas geschrieben wird.
- Bei einem Sammelimport gilt ein einziger Schalter **Diese Prozesse erlauben** (standardmäßig aus)
  für alle Sites, die welche deklarieren. Die CLI fragt einmal, mit Nein als Standard.
- `yerd migrate --yes` erlaubt nie Prozesse; der Rest jeder Site wird trotzdem importiert.

Befehle wie die `custom_workers` von Lerd und die `processes` von EnvKit werden unverändert
übernommen. Keiner davon läuft, bevor du ihn über die Vertrauensabfrage für Prozesse freigibst.

## Siehe auch {#see-also}

- [Umstieg auf Yerd](./switching-to-yerd) – das andere Tool stoppen und Yerd die Ports überlassen
- [Projektdatei](./project-file) – was `.yerd.toml` enthält und wo deine lokalen Änderungen landen
- [Sites](./sites) – geparkte und verknüpfte Sites
- [`yerd init`](../reference/cli/init) und [`yerd migrate`](../reference/cli/sites#yerd-migrate)
