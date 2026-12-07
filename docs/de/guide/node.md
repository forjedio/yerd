# Node.js {#node-js}

Yerd installiert [Node.js](https://nodejs.org) (mit `npm` und `npx`) als
eigenständige Releases in seinem eigenen Datenverzeichnis, nebeneinander, damit
verschiedene Projekte verschiedene Versionen nutzen können, ohne `nvm`,
Homebrew oder eine Systeminstallation. Ein Release ist der **globale Standard**;
ein Projekt kann mit einer `.nvmrc`- oder `.node-version`-Datei oder einer
gespeicherten Präferenz pro Site ein anderes anfordern.

## In der Desktop-App {#in-the-desktop-app}

Öffne die Seite **Node** in der Seitenleiste (unter **Umgebung**):

<ThemedImage light="/images/node-versions-light.png" dark="/images/node-versions-dark.png" alt="Die Node-Seite: Node 24.11.1 (der Standard, LTS Krypton, von 7 Sites genutzt) und Node 22.21.0 (LTS Jod, 2 Sites), die Karte Wie eine Site ihr Node wählt und Sites abseits des Standards mit api.test und crm.test auf Node 22 sowie legacy-app.test mit fehlendem Node 18" />

- **Aktualisieren** und **Installieren** sitzen in der Werkzeugleiste der Seite.
  Ein Hinweisbanner erinnert daran, dass `node`, `npm` und `npx` ohne Präfix
  immer den globalen Standard nutzen.
- **Installierte Versionen** listet jedes Release mit Chips: einen Stern am
  globalen Standard, seinen LTS-Codenamen und **Aktuell** oder **EOL**, sobald
  der Release-Index in dieser Sitzung geladen wurde (über **Installieren** oder
  **Aktualisieren**). **Genutzt von** zählt die Sites, die zu diesem Release
  aufgelöst werden, und **Aktualisieren** zeigt einen ausstehenden neueren
  Patch dieser Major-Version an. Das `⋯`-Menü jeder Zeile bietet **Auf …
  aktualisieren**, **Als Standard** und **Deinstallieren…**. Der Daemon sucht
  alle 12 Stunden zusammen mit der PHP-Updateprüfung nach neueren Patches (nur
  solange ein Node-Release installiert ist; nur eine Benachrichtigung, außer
  dem Release-Index wird nichts heruntergeladen). Ausstehende Updates erscheinen
  als Zähler am Eintrag **Node** in der Seitenleiste, als roter Punkt am
  Tray-Symbol und als Tray-Eintrag **Node aktualisieren**, der diese Seite
  öffnet. **Aktualisieren** prüft sofort.
- **Wie eine Site ihr Node wählt** zeigt die Auflösungsreihenfolge (`.nvmrc`,
  `.node-version`, die gespeicherte Präferenz, dann der globale Standard), und
  **Sites abseits des Standards** listet jede Site, deren Node vom Standard
  abweicht, samt Herkunft. Sites, deren Datei oder Präferenz ein nicht
  installiertes Release nennt, erscheinen mit einem roten Chip.
- **Installieren** öffnet einen Dialog mit einer Auswahlliste der
  Release-Linien, die du noch nicht hast, die neueste zuerst, jeweils mit ihrem
  neuesten Patch, LTS-Codenamen und einem **EOL**-Badge für Major-Versionen am
  Ende ihres Lebenszyklus; das neueste unterstützte LTS ist vorausgewählt.
  Major-Versionen ohne Support sind ausgeblendet, solange du nicht **Versionen
  ohne Support anzeigen** einschaltest. Mit einem Schalter im Dialog kannst du
  stattdessen eine exakte Version eintippen. Major-Versionen unter 9 werden
  nicht angeboten. Kann der Release-Zeitplan nicht abgerufen werden, lädt die
  Liste trotzdem, nur ohne EOL-Badges.

<ThemedImage light="/images/node-install-light.png" dark="/images/node-install-dark.png" alt="Der Dialog Node-Version installieren mit den Schaltern für exakte Version und Versionen ohne Support und vorausgewähltem Node 26 (LTS Lithium)" />

- Installationen laufen im Hintergrund mit einem Live-Protokoll; **Ausblenden**
  schließt es, während die Installation weiterläuft, und die
  Vorgangsanzeige verfolgt sie weiter. Andere Versionsaktionen sind
  deaktiviert, bis die Installation fertig ist. Die erste Installation wird der
  globale Standard.
- **Aktualisieren** installiert den neuesten Patch dieser Major-Version und
  ersetzt den alten: Der globale Standard und gespeicherte Site-Präferenzen, die
  die alte Version nannten, wechseln auf den neuen Patch, dann wird der alte
  Patch deinstalliert. Eine `.nvmrc` oder `.node-version` im Projekt, die die
  alte exakte Version festlegt, zeigt den üblichen Installationshinweis. Beim
  ersten Start nach einem Upgrade behält Yerd nur den neuesten installierten
  Patch jeder Major-Version und entfernt jeden älteren Patch daneben (nicht nur
  die, die frühere Updates hinterlassen haben); gespeicherte Präferenzen, die
  einen entfernten Patch nannten, wechseln auf den behaltenen.
- **Deinstallieren** entfernt ein einzelnes Release. Solange andere Releases
  installiert sind, lässt sich ein Release nicht entfernen, wenn der globale
  Standard danach auf nichts mehr aufgelöst würde (zum Beispiel ein exakter
  Standard, der genau dieses nennt) – lege zuerst einen anderen Standard fest.
  Das letzte Release zu entfernen ist erlaubt und löscht den Standard.
  Gespeicherte Site-Präferenzen, die nur auf das entfernte Release aufgelöst
  werden, werden gelöscht; die Bestätigung listet sie vorher auf, und diese
  Sites fallen auf ihre Projektdatei oder den globalen Standard zurück.

## Versionen pro Site {#per-site-versions}

Der Inspektor jeder Site auf der Sites-Seite hat in seiner Karte Umgebung eine
Zeile **Node-Version**: Wähle eine gespeicherte Präferenz oder **Standard**, um
sie zu löschen (dann entscheiden die Projektdatei und danach der globale
Standard). Die Zeile darunter sagt, welches Release Builds nutzen und warum,
und eine Warnung erscheint, wenn eine Projektdatei Vorrang vor der
gespeicherten Präferenz hat.
Eine eingecheckte [`.yerd.toml`](./project-file#node-precedence) kann diese
Präferenz ebenfalls setzen, über ihren Schlüssel `node`.
`node` und `npm` in deinem PATH nutzen weiterhin den globalen Standard; führe im
Projektordner `yerd exec node …` oder `yerd exec npm …` aus, um die Version der
Site zu nutzen. Nichts wird automatisch installiert: Wenn die Projektdatei oder
die gespeicherte Präferenz eine nicht installierte Version nennt, zeigt die
Zeile den Fehler mit einer Schaltfläche **Node X installieren**, die sie direkt
dort installiert (mit Live-Fortschritt), und einen Link zur Node-Seite.

<ThemedImage light="/images/node-site-selectversion-light.png" dark="/images/node-site-selectversion-dark.png" alt="Der Inspektor für api.test: Node-Version 24 als Präferenz gespeichert, mit einer Warnung, dass die .nvmrc des Projekts (22) Vorrang hat" />

Wenn du eine Laravel-Site über **Neue Site** anlegst, hat ihr Schritt Optionen
eine Auswahl **Node-Version**, sobald zwei oder mehr Releases installiert sind:
Der Build nutzt dieses Release, und es wird als Präferenz der neuen Site
gespeichert.

<ThemedImage light="/images/node-newsite-version-light.png" dark="/images/node-newsite-version-dark.png" alt="Der Schritt Optionen für eine neue Laravel-Site mit Node 22.21.0 als gewählter Node-Version" />

## Über die Kommandozeile {#from-the-command-line}

Node-Releases lassen sich nebeneinander installieren und über die CLI auswählen:

```sh
yerd install tool node 24
yerd install tool node lts/iron
yerd node use 24
yerd node use 22 --site blog
yerd node unset --site blog
yerd node uninstall 22.9.0
yerd exec npm install
```

`yerd exec node`, `npm` und `npx` beachten die `.nvmrc` oder `.node-version`
eines Projekts (einschließlich `lts/*` und `lts/<codename>` wie `lts/iron`),
dann seine gespeicherte Präferenz, dann den globalen Standard. `node`, `npm`
und `npx` ohne Präfix in deinem `PATH` nutzen immer den globalen Standard;
führe `yerd exec npm …` in einem Projekt aus, um dessen Version zu nutzen.
Installationen über die CLI streamen ihren Fortschritt und behalten einen
vorhandenen Standard bei. `yerd uninstall tool node` entfernt jedes Release und
löscht den Standard sowie alle Site-Präferenzen. Siehe
[Befehle für Node-Versionen](../reference/cli/tooling#node-versions) und
[Auflösungsregeln](../reference/cli/exec#node-resolution).

## Wo was liegt {#where-things-live}

| Pfad | Inhalt |
|---|---|
| `{data}/tools/node-versions/<version>/` | Ein entpacktes Node-Release (nebeneinander). |
| `{data}/tools/node/node-<ver>-<os>-<arch>/` | Eine ältere Node-Installation mit nur einer Version, weiterhin nutzbar. |
| `{data}/bin/{node,npm,npx}` | Die `PATH`-Shims, die auf den globalen Standard zeigen. |

Downloads werden vor dem Entpacken gegen die `SHASUMS256.txt` des Releases
geprüft. `{data}` ist Yerds Datenverzeichnis pro Benutzer (`yerd status` zeigt
es an); nimm `{data}/bin` in deinen `PATH` auf, wie unter
[Werkzeuge](./tooling#put-yerd-s-bin-directory-on-your-path) beschrieben.

## Siehe auch {#see-also}

- [Befehle für Node-Versionen](../reference/cli/tooling#node-versions) – die CLI-Oberfläche.
- [Node-Auflösung](../reference/cli/exec#node-resolution) – wie `yerd exec` eine Version wählt.
- [Konfiguration: Node-Präferenzen](../reference/configuration#node-preferences).
- [Werkzeuge](./tooling) – Composer, Bun, pnpm, der Laravel-Installer und WP-CLI.
