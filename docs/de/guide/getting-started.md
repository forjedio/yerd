---
description: Installiere die Yerd-Desktop-App und komm mit dem Onboarding beim ersten Start von einem frischen Rechner zu deiner ersten Site unter https://my-app.test.
---

# Erste Schritte {#getting-started}

Diese Anleitung bringt dich von einem frischen Rechner zu deiner ersten Site unter
`https://my-app.test`, mit der **Yerd-Desktop-App** – dem empfohlenen Weg, Yerd
über die Oberfläche zu betreiben.

Yerd läuft komplett **unter deinem Benutzer**. `sudo` taucht an genau zwei
einmaligen Stellen auf: bei der Installation des Systempakets (üblich für jedes
`.deb`/`.pkg.tar.zst`/`.rpm`) und bei einem einzigen, optionalen, **einmaligen**
privilegierten Einrichtungsschritt, durch den dich die App führt. Im Alltag wird
root nie gebraucht.

::: info Unterstützte Plattformen
Yerd liefert eine einzige Desktop-App für **macOS** (Apple Silicon) und **Linux**
(Debian/Ubuntu-`.deb` für x86-64 und arm64, ein Arch-`.pkg.tar.zst` für x86-64
und ein Fedora-`.rpm` für x86-64 und arm64). Der Daemon, die `yerd`-CLI und der
privilegierte Helfer sind alle darin enthalten – sonst musst du nichts
installieren. PHP selbst ist **nicht** enthalten – Yerd lädt vorgefertigte,
statische PHP-Builds bei Bedarf herunter, sobald du eine Version auswählst. So
bleibt die Installation winzig und schnell.
:::

::: warning Intel-Macs werden nicht unterstützt
Yerd unterstützt nur Macs mit Apple Silicon (arm64). Es gibt keine
macOS-Builds für Intel (x86-64).
:::

::: tip Installation auf einem Server?
Auf einem Rechner, den du nur per SSH erreichst, lässt du die Desktop-App weg und
nutzt die [Headless-Installation](./headless): nur CLI, Daemon und Helfer,
eingerichtet mit einem einzigen `curl | sh`-Befehl, wobei der Daemon beim Booten
startet.
:::

## Installation {#install}

Unter macOS installierst du Yerd mit [Homebrew](https://brew.sh):

```sh
brew install --cask forjedio/tap/yerd
```

Homebrew installiert das neueste stabile Release. Danach aktualisiert sich Yerd
selbst aus der App heraus, genau wie bei einer Installation über die `.dmg`.

Du hast Yerd schon über die `.dmg` installiert? Dann führe stattdessen
`brew install --cask --adopt forjedio/tap/yerd` aus, damit Homebrew die
vorhandene App übernimmt, statt abzubrechen, weil `/Applications/Yerd.app`
schon existiert.

Ohne Homebrew oder unter Linux holst du dir das neueste **stabile Release** von der
[Release-Seite](https://github.com/forjedio/yerd/releases):

| Plattform | Architektur | Download |
|---|---|---|
| macOS | Apple Silicon | `Yerd_MacOS_AppleSilicon_v<ver>.dmg` |
| Debian / Ubuntu | x86-64 | `Yerd_Linux_x86_64_v<ver>.deb` |
| Debian / Ubuntu | arm64 | `Yerd_Linux_Arm64_v<ver>.deb` |
| Arch | x86-64 | `Yerd_Linux_x86_64_v<ver>.pkg.tar.zst` |
| Fedora | x86-64 | `Yerd_Linux_x86_64_v<ver>.rpm` |
| Fedora | arm64 | `Yerd_Linux_Arm64_v<ver>.rpm` |

Installiere es dann. Unter macOS öffnest du die `.dmg` und ziehst Yerd in den
Ordner „Programme“. Unter Linux installierst du das Paket mit deinem
Paketmanager (auf einem arm64-Rechner nimmst du `Arm64` statt `x86_64`):

::: code-group

```sh [Debian / Ubuntu]
sudo apt install ./Yerd_Linux_x86_64_v<ver>.deb
```

```sh [Arch]
sudo pacman -U ./Yerd_Linux_x86_64_v<ver>.pkg.tar.zst
```

```sh [Fedora]
sudo dnf install ./Yerd_Linux_x86_64_v<ver>.rpm
```

:::

::: tip Arch Linux
Entferne zuerst ein übrig gebliebenes `/usr/bin/yerd` aus dem alten v1-Projekt
(Go) – pacman installiert nicht über eine Datei, die ihm nicht gehört – und führe
vor der Installation `pacman -Syu` aus, damit die WebKit/GTK-Bibliotheken der
mitgelieferten Oberfläche zu deinem System passen.

Wenn du von Yerd v2.0.3 oder älter aktualisierst, sieht das In-App-Update dieses
Release nicht. Installiere es deshalb einmal von Hand mit demselben Befehl
`sudo pacman -U ./Yerd_Linux_x86_64_v<ver>.pkg.tar.zst` von der
[Release-Seite](https://github.com/forjedio/yerd/releases). Deine Einstellungen
und Sites bleiben erhalten, da es ein normales Paket-Upgrade ist, und ab dieser
Version funktionieren In-App-Updates wieder.
:::

<ThemedImage light="/images/dmg-install.png" dark="/images/dmg-install.png" alt="macOS-.dmg-Installationsfenster: Yerd in den Ordner „Programme“ ziehen" />

Das Installationsfenster der macOS-`.dmg` – zieh **Yerd** auf **Applications**, um
es zu installieren.

Unter macOS ist die Einrichtung damit ein **einziger Befehl** oder ein
Drag-and-drop mit der `.dmg`: Yerd installieren und starten. Unter Linux legt das Paket `yerd` automatisch in
deinen `PATH`. Alles Weitere unten passiert in der App.

::: tip Lieber im Terminal oder aus dem Quellcode bauen?
Für alles in dieser Anleitung gibt es eine Entsprechung in der `yerd`-CLI – siehe
die [CLI-Referenz](../reference/cli/). Die CLI ist in der App enthalten: Öffne
**Einstellungen → Terminal-CLI** und klicke unter macOS auf **Installieren** (das
Linux-Paket legt sie automatisch in den `PATH`). Wie du Yerd stattdessen aus dem
Quellcode baust und startest, steht unter
[Building from Source](/developer/building).
:::

## Erster Start: das Onboarding {#first-launch-the-onboarding-journey}

Wenn du Yerd zum ersten Mal auf einem frischen Rechner öffnest, begrüßt es dich
mit einem kurzen, geführten **Onboarding**, statt dich direkt ins Dashboard zu
werfen. Es führt dich durch die paar einmaligen Schritte, die aus einer frischen
Installation eine funktionierende `.test`-Umgebung machen: den Daemon starten,
eine PHP-Version installieren, Yerd auf deine Projekte zeigen lassen und die
Betriebssystem-Rechte für HTTPS und die Ports 80/443 erteilen.

Das Onboarding startet in der Sprache deines Systems, sofern Yerd sie spricht
(Englisch, Französisch, Spanisch, Niederländisch, Deutsch oder vereinfachtes Chinesisch), und der erste Bildschirm hat
eine Sprachauswahl, falls du lieber eine andere nutzt. Deine Wahl wird
gespeichert, sobald der Daemon läuft, und die `yerd`-CLI folgt ihr ebenfalls.
Ändern kannst du sie später unter **Einstellungen › Darstellung ›
Sprache** (siehe [`yerd language`](../reference/cli/language)).

Jeder Schritt außer der Daemon-Installation hat ein **Vorerst überspringen**, und
du kannst jederzeit **Zurück** gehen – nichts, was du überspringst, geht
verloren, es liegt einfach auf seiner normalen Seite in der App. Wenn du alles
durchgehst, kommst du in ein paar Minuten von der Installation bis zu laufenden
Sites.

### Schritt 1 – Den Daemon installieren {#step-1-install-the-daemon}

<ThemedImage light="/images/welcome1-light.webp" dark="/images/welcome1-dark.webp" alt="Onboarding Schritt 1: den Yerd-Daemon installieren und starten" />

Das Onboarding beginnt mit **`yerdd`**, dem kleinen Hintergrunddienst, der die
eigentliche Arbeit erledigt – er überwacht PHP-FPM, stellt deine `.test`-Sites
über HTTP/HTTPS bereit, beantwortet DNS und betreibt Datenbanken. Die App ist
nur ein Client davon und **läuft nie als root**.

Klicke auf **Daemon installieren & starten**. Der Button dreht sich, bis der
Daemon tatsächlich verbunden ist, wird dann zu einem grünen **Läuft**-Badge, und
**Weiter** wird freigeschaltet. Das ist der einzige Pflichtschritt – alles danach
kannst du überspringen.

Die Installation des Daemons setzt hier auch sinnvolle Standards für die
Anmeldung: **Daemon und App starten beide bei der Anmeldung**, wobei die **App
minimiert** im Tray startet. Alle drei kannst du später unter
**Einstellungen → Start** ändern.

::: tip Hintergrundfreigabe unter macOS
Unter macOS registriert sich der Daemon als **SMAppService**-Anmeldeobjekt im
Hintergrund (er erscheint als „Yerd“ unter Systemeinstellungen → Anmeldeobjekte).
Falls macOS dich zuerst um Zustimmung bittet, zeigt der Schritt einen Button
**Anmeldeobjekte öffnen**, der dich dorthin bringt. Nach der Zustimmung verbindet
er sich automatisch.
:::

### Schritt 2 – Eine PHP-Version installieren {#step-2-install-a-php-version}

<ThemedImage light="/images/welcome2-light.webp" dark="/images/welcome2-dark.webp" alt="Onboarding Schritt 2: eine PHP-Version installieren" />

Wähle eine PHP-Version zur Installation – die **neueste** ist vorausgewählt, und
die **erste Version, die du installierst, wird automatisch zu deinem Standard**.
Yerd lädt einen vorgefertigten, eigenständigen Build herunter (das kann ein, zwei
Minuten ohne Fortschrittsbalken dauern). Versionen hinzufügen oder wechseln
kannst du später jederzeit auf der [PHP-Seite](./php-versions).

Noch nicht so weit? Klicke auf **Vorerst überspringen** und installiere später
eine.

### Schritt 3 – Einen Projektordner parken {#step-3-park-a-projects-folder}

<ThemedImage light="/images/welcome3-light.webp" dark="/images/welcome3-dark.webp" alt="Onboarding Schritt 3: einen Projektordner parken" />

Zeig Yerd einen Ordner mit Projekten, und jeder Unterordner wird automatisch
unter `<name>.test` bereitgestellt. Klicke auf **Ordner wählen…**, wähle dein
`~/Sites` (oder wo auch immer deine Projekte liegen), und fertig. Das ist der
schnellste Weg zu vielen Sites auf einmal. Einzelne Projekte kannst du später
auch verknüpfen. Den Unterschied zwischen Parken und Verknüpfen erklärt
[Sites](./sites).

Überspringbar – park einen Ordner, wann immer du so weit bist.

### Schritt 4 – Vertrauen &amp; Systemzugriff {#step-4-trust-amp-system-access}

<ThemedImage light="/images/welcome4-light.webp" dark="/images/welcome4-dark.webp" alt="Onboarding Schritt 4: der lokalen CA vertrauen, den .test-Resolver installieren und privilegierte Ports binden" />

Für HTTPS unter `.test` und die Bereitstellung auf den Standardports 80/443
braucht Yerd drei Rechte auf Betriebssystemebene:

- **Der lokalen CA vertrauen**, damit Browser deine `.test`-HTTPS-Zertifikate
  ohne Warnungen akzeptieren.
- **Den `.test`-Resolver installieren**, damit `*.test`-Namen zu Yerd aufgelöst
  werden.
- **Die privilegierten Ports 80/443 binden** (sonst weicht Yerd auf
  `8080`/`8443` aus).

Mit **Alle beheben** erteilst du sie in einem Rutsch – das Betriebssystem fragt
dich nach deinem Passwort. Dieser Schritt ist optional. Du kannst ihn später auf
der [Diagnose-Seite](./diagnostics) erledigen, und bis dahin läuft Yerd auf
hohen Ports. Was genau ausgeführt wird und warum das sicher ist, steht unter
[Rechteerhöhung und Berechtigungen](./elevation).

::: tip Später rückgängig machen
Alles, was du hier erteilst, lässt sich unter Diagnose (oder mit
`sudo yerd unelevate`) rückgängig machen. Details unter
[Rechteerhöhung und Berechtigungen](./elevation).
:::

### Schritt 5 – Alles bereit {#step-5-you-re-all-set}

<ThemedImage light="/images/welcome5-light.webp" dark="/images/welcome5-dark.webp" alt="Onboarding Schritt 5: Einrichtung abgeschlossen" />

Das war's. Klicke auf **Los geht's**, Yerd markiert die Einrichtung als
abgeschlossen und bringt dich zum Dashboard **Übersicht**.

<ThemedImage light="/images/overview-light.webp" dark="/images/overview-dark.webp" alt="Die Yerd-Desktop-App nach dem Onboarding im Übersicht-Dashboard" />

Das Onboarding erscheint auf diesem Rechner nicht noch einmal – beim nächsten Mal
öffnet die App direkt das Dashboard oder, falls der Daemon gerade gestoppt ist,
den Bildschirm **Yerd starten**. Wenn du es noch einmal sehen willst, führe
[`yerd uninstall`](../reference/cli/uninstall) aus, um alles auf einen sauberen
Zustand zurückzusetzen, und öffne die App erneut. Den vollständigen Rundgang
durch alle Seiten bietet die Anleitung [Funktionen](./desktop-app).

## Deine erste Site bereitstellen, absichern und prüfen {#serve-secure-and-check-on-your-first-site}

Was du im Onboarding übersprungen hast, liegt auf seiner normalen Seite in der
App:

- **PHP** – Versionen installieren oder wechseln, einen globalen Standard setzen
  oder einer Site eine Version fest zuweisen.
- **Sites** – einen Ordner parken, ein einzelnes Projekt verknüpfen und HTTPS pro
  Site umschalten.
- **Diagnose** – die Rechte für CA, Resolver und Ports erteilen oder
  zurücknehmen und eine Zustandsprüfung mit Korrekturen per Klick sehen.

Öffne `https://my-app.test`, sobald die Site geparkt oder verknüpft und
abgesichert ist – das war's.

## Deinstallation {#uninstall}

Um Yerd komplett zu entfernen, führe im Terminal den reinen
`uninstall`-Befehl (ohne Unterbefehl) aus. Er fragt nach einer Bestätigung und
entfernt dann den Daemon, den PATH-Eintrag, alle Konfigurationen, Daten und
Downloads sowie die Binärdateien:

```sh
sudo yerd uninstall      # recommended - also reverts the one-time elevate changes
yerd uninstall           # without root - removes everything except the elevate changes
```

Führe ihn mit **`sudo`** aus, damit er auch die Systemänderungen von `elevate`
rückgängig machen kann (die CA in deinem Zertifikatsspeicher, den
`*.test`-Resolver und die Port-Umleitung unter macOS). Dafür braucht es root,
und sobald die Binärdateien weg sind, **lassen** sie sich nicht mehr rückgängig
machen – ohne `sudo` warnt yerd dich deshalb und gibt die genauen Befehle aus,
mit denen du später von Hand aufräumen kannst. Mit `--yes` überspringst du die
Abfrage in Skripten. Eine `.deb`-Installation entfernst du wie gewohnt
(`sudo apt purge yerd`), die macOS-App ziehst du in den Papierkorb. Hast du mit
Homebrew installiert, führst du stattdessen nach `sudo yerd uninstall` den Befehl
`brew uninstall --cask yerd` aus; mit `--zap` entfernst du zusätzlich die
Caches und Einstellungen der App, ihren Daemon-Job im Hintergrund und ihren
Datenordner. `--zap` kann die Systemänderungen nicht rückgängig machen, führ
also zuerst `sudo yerd uninstall` aus. Alle Details
in der [Referenz zur Deinstallation](../reference/cli/uninstall).

## Wie geht es weiter? {#where-to-next}

- [Funktionen](./desktop-app) – ein Rundgang durch jede Seite der App.
- [Sites](./sites) – Parken, Verknüpfen und Site-Einstellungen im Detail.
- [PHP-Versionen](./php-versions) – Pools, ini-Standardwerte und Updates.
- [HTTPS und Zertifikate](./https) und [DNS und .test-Domains](./dns).
- [Rechteerhöhung und Berechtigungen](./elevation) – was genau die einmalige
  Einrichtung erteilt.
- [Headless-Installation](./headless) – Yerd ohne App auf einem Server
  betreiben.
- [CLI-Referenz](../reference/cli/) und
  [Konfigurationsreferenz](../reference/configuration) für den vollen Umfang.
