---
description: Ein Rundgang durch die Yerd-Desktop-App, Bildschirm für Bildschirm – der empfohlene Weg, Yerd zu installieren und zu nutzen, eine schnelle, rootlose Open-Source-Umgebung für lokales PHP auf macOS und Linux.
---

# Funktionen {#features}

Yerd ist eine schnelle, rootlose Open-Source-Umgebung für lokales PHP auf macOS und Linux. Es stellt deine Projekte unter `.test`-Domains per HTTP und HTTPS bereit, betreibt pro Site eine eigene PHP-Version und verwaltet alles über einen kleinen Daemon. Kein Docker, kein `sudo` im Alltag, kein Abo.

Die **Desktop-App** ist der empfohlene Weg, all das zu steuern: ein kleines Fenster mit Fokus auf das Tray, das alles abdeckt, was die CLI kann. Gebaut mit Tauri v2, Vue 3, TypeScript und Tailwind ist sie ein schlanker Client des [Daemons](./daemon), genau wie die `yerd`-CLI – jeder Button entspricht einer IPC-Anfrage an `yerdd`, daher können GUI und CLI nie auseinanderlaufen. Diese Seite zeigt Bildschirm für Bildschirm alles, was sie kann; jeder Abschnitt verlinkt auf die vollständige Anleitung zur jeweiligen Funktion.

Wenn du im Terminal zu Hause bist, ist die [CLI](../reference/cli/) eine vollwertige Alternative. Noch nicht installiert? Siehe [Erste Schritte](./getting-started).

## Das Fenster im Überblick {#the-window-at-a-glance}

Die Fenstersteuerung sitzt oben links in der Seitenleiste, über dem Yerd-Logo, der Version des Daemons und einer Statuszeile, die anzeigt, ob der Daemon läuft. Das Fenster öffnet sich mit 1312×860 oder schrumpft (mit etwas Rand) auf die Bildschirmgröße, wenn das Display kleiner ist. Die Seitenleiste startet auf **Übersicht** und listet die Seiten in einer einzigen Liste:

- **Übersicht** – ein Live-Dashboard dessen, was gerade läuft
- **Sites** · **Proxys** · **PHP** · **Node** · **Werkzeuge** · **Dienste** · **E-Mails** · **Insights**
- **LAN** – Sites für Handys und andere Rechner in deinem Netzwerk bereitstellen ([Referenz](../reference/cli/lan))
- **Teilen** – eine Site unter einer öffentlichen URL veröffentlichen ([Anleitung](./sharing))
- Unten angeheftet: **Diagnose** · **Einstellungen**

Manche Einträge tragen ein Badge: Sites zeigt die Anzahl deiner Sites, PHP und Node verfügbare Updates, E-Mails die Zahl der ungelesenen Nachrichten (ein Klick öffnet den E-Mail-Viewer), Teilen, wie viele Sites geteilt sind, LAN eine „an“-Markierung, solange der LAN-Modus an ist, Insights die offenen Probleme der Sites, die du aufzeichnest, Diagnose einen orangefarbenen Punkt, wenn eine Systemberechtigung erhöht werden muss, und Einstellungen ein Badge, wenn ein Yerd-Update verfügbar ist.

Jede Seite beginnt mit einer Werkzeugleiste: dem Seitentitel, einem Suchfeld, das die [Befehlspalette](#keyboard-shortcuts) öffnet, einem **Doku**-Link und den Aktionen der Seite. Ziehe das Fenster an der Werkzeugleiste oder am oberen Rand der Seitenleiste; ein Doppelklick auf eins von beiden zoomt es.

### Übersicht {#overview}

<ThemedImage light="/images/overview-light.webp" dark="/images/overview-dark.webp" alt="Das Übersicht-Dashboard" />

Das Start-Dashboard. Oben stehen Schnellaktionen: **Neue Site** und **Ordner verknüpfen** öffnen die Sites-Seite mit dem passenden Dialog, **Dienst hinzufügen** macht dasselbe auf der Dienste-Seite, und rechts gibt es **Nach Updates suchen** und einen **GitHub**-Link (in einem schmaleren Fenster nur als Symbole). Findet eine Prüfung eine neue Version, hat ihre Meldung eine Schaltfläche **Update ansehen**, die **Einstellungen › Über Yerd** öffnet, wo du es installierst. Solange der Daemon nicht läuft, sind die Aktionen deaktiviert, außer GitHub.

Darunter zeigt eine Statusleiste, ob Yerd **Aktiv** ist, wie viele `.test`-Sites es bereitstellt, die Version des Daemons, Laufzeit, PID und laufende Dienste sowie Zustandszeilen für die lokale CA, den `.test`-Resolver, den DNS-Port und die Web-Ports (eine Problemzeile verlinkt auf Diagnose oder auf Einstellungen, wenn sich die Web- oder DNS-Ports nicht binden lassen), mit den Buttons **Neu starten** und **Stoppen**, die vorher nachfragen. Eine kurze Einrichtungs-Checkliste (CA vertrauen, PHP installieren, einen Ordner parken) folgt, bis PHP installiert und ein Ordner geparkt oder eine Site verknüpft ist. Antwortet der Daemon, lässt sich sein Status aber nicht lesen (etwa nachdem nur App oder Daemon aktualisiert wurde), zeigt die Leiste den Fehler mit **Erneut versuchen** und **Daemon neu starten**.

Als Nächstes folgen in zwei Spalten (in einem schmaleren Fenster untereinander) links deine Sites-Karte und rechts **Laufzeiten & Dienste** und **Mitwirkende**. Die Sites-Karte hat zwei Tabs. **Angeheftet** listet deine Lieblings-Sites, gruppiert unter ihren [Site-Gruppen](./sites#site-groups) mit der Anzahl der markierten Sites jeder Gruppe, und darunter die Favoriten ohne Gruppe. **Zuletzt hinzugefügt** listet die letzten Sites, die du verknüpft, erstellt oder geparkt hast, die neuesten zuerst; Sites, die schon vor deinem Yerd-Update existierten, erscheinen dort nicht. Jede Zeile zeigt die Domain der Site (ein Klick darauf öffnet die Site im Browser) und ihren Pfad (mit Kopier-Button), die Badges **Geteilt** und **WordPress**, wenn sie zutreffen (ein Klick auf **WordPress** öffnet WP Admin, bei aktivem Auto-Login schon angemeldet), ob die Site abgesichert ist, und ihre PHP-Version (ein Klick darauf stellt die Site auf eine andere installierte Version um), dazu einen Stern zum Markieren als Favorit und einen Stift, der sie auf der Sites-Seite öffnet. **Alle Sites** springt zur Sites-Seite. **Laufzeiten & Dienste** listet jede installierte PHP-Version mit ihrer Patch-Version, ob sie der Standard ist, wie viele Sites sie nutzen, einem Update-Hinweis, wenn eines verfügbar ist, und einem Button **Neu starten**; dazu Node, Bun, Go und Rust, wenn Yerd sie verwaltet oder sie in deinem PATH liegen; deine Dienste mit Version und Port (fahr bei einer Reverb-Instanz pro Site mit der Maus über das **?**, um die Domain ihrer Site zu sehen) und **Starten** oder **Neu starten**; und die E-Mail-Erfassung, solange sie eingeschaltet ist. Der Pfeil in jeder Zeile öffnet die passende Seite. Mitwirkende zeigt die Menschen, die zu Yerd beitragen, nach Commits, und lässt sich über den Pfeil einklappen; Yerd merkt sich, ob du ihn und **Was ist neu** auf- oder zugeklappt gelassen hast.

Ganz unten zeigt **Neuigkeiten** eine einzeilige Zusammenfassung der Version, die du nutzt. Klappe sie auf, um links die neuen Funktionen und Korrekturen dieses Releases zu sehen (lange Listen werden gekürzt, **Vollständige Versionshinweise** öffnet den Rest auf GitHub) und rechts die letzten Releases; klicke auf ein Release, um es zu lesen, oder klicke erneut auf das ausgewählte, um seine Details auszublenden.

<ThemedImage light="/images/overview-whats-new-light.webp" dark="/images/overview-whats-new-dark.webp" alt="Die Übersicht nach unten gescrollt mit aufgeklappten Neuigkeiten: neue Funktionen und Korrekturen links, letzte Releases rechts" />

Versionshinweise und Mitwirkende kommen über den Daemon (und brauchen beim ersten Mal eine Netzwerkverbindung); solange der Daemon nicht läuft, zeigen sie, was bereits geladen war. Läuft der Daemon nicht, ersetzt ein großer **Yerd starten**-Bereich die Statusleiste, die Sites-Karte und Laufzeiten & Dienste. Solange der Daemon läuft, fragt diese Seite ihn alle 5 Sekunden ab, sodass eine Änderung über die CLI oder ein anderes Fenster ohne manuelles Aktualisieren erscheint. Ausgenommen sind die Zeilen für Node, Bun, Go und Rust: Sie werden neu geladen, wenn du die Seite öffnest, der Daemon sich wieder verbindet oder du aktualisierst.

<ThemedImage light="/images/overview-daemon-down-light.webp" dark="/images/overview-daemon-down-dark.webp" alt="Die Übersicht, während der Daemon nicht läuft: der Yerd-starten-Bereich" />

<ThemedImage light="/images/overview-restart-light.webp" dark="/images/overview-restart-dark.webp" alt="Die Bestätigung Daemon neu starten? auf der Übersicht" />

### Einstellungen {#settings}

<ThemedImage light="/images/settings-light.webp" dark="/images/settings-dark.webp" alt="Die Einstellungen-Seite" />

Einstellungen für App und Daemon, in Gruppen in einer scrollbaren Spalte. In einem breiten Fenster stehen die Infos zu Yerd in einer Spalte rechts; in einem schmaleren werden sie zu einer Karte oben. Die Seite bleibt nutzbar, wenn der Daemon nicht läuft: Die Gruppen Anwendungsports und Netzwerk sind dann ausgeblendet, bis er wieder da ist. Starten, Stoppen und Neustarten des Daemons findest du auf der Übersicht und im Tray-Menü.

Warnungen erscheinen oben in der Spalte: auf macOS ein Hinweis, den Daemon oder die App unter Systemeinstellungen › Anmeldeobjekte zu erlauben (mit einem Button **Anmeldeobjekte öffnen**), und, solange der Daemon läuft, ein rotes Banner, wenn er seine Web- oder DNS-Ports nicht binden konnte.

- **Start.** Fünf Schalter: den Yerd-Daemon bei der Anmeldung starten, die Yerd-App bei der Anmeldung öffnen, minimiert starten (unsichtbar im Tray; nur verfügbar, wenn die App bei der Anmeldung öffnet), **Daemon beim Start der Yerd-App starten** (standardmäßig an) und **Daemon beim Beenden der Yerd-App stoppen** (standardmäßig aus). Der Schalter für den Daemon bei der Anmeldung ist deaktiviert, wenn kein benutzerbezogener Dienstmanager verfügbar ist. Ist der Start mit der App aus, lässt das Öffnen der App einen gestoppten Daemon gestoppt und zeigt stattdessen die Schaltfläche **Yerd starten**; ein bereits laufender Daemon wird immer weiterverwendet. Auf macOS kann der erste Start nach einem Update den Daemon trotzdem einmal starten, weil Yerd seine Hintergrundregistrierung erneuert. Ist das Stoppen beim Beenden an, stoppt das Beenden der App auch den Daemon und damit deine lokalen Sites, Dienste und die meisten `yerd`-CLI-Befehle, bis er neu gestartet wird. Diese beiden Schalter sind voneinander und von den Anmelde-Schaltern unabhängig.
- **Darstellung.** Ein **Design**-Schalter System / Hell / Dunkel; eine Auswahl **Tray-Symbol** (Automatisch, Helles Y, Dunkles Y, Volles Symbol) für das Symbol in Menüleiste bzw. System-Tray; und eine Auswahl **Titelleiste** (Automatisch, macOS, Linux, Windows), die unabhängig von der Plattform einen Stil für die Fenstersteuerung erzwingt (die Steuerung sitzt immer links). Alles wirkt sofort und bleibt über Neustarts hinweg erhalten.
- **Externe Anwendungen** (macOS und Linux). Der **Bevorzugte Editor** ist das, was der Button **Editor** einer Site öffnet: Automatisch erkennen, jeder erkannte Editor (VS Code, VSCodium, Cursor, Zed, Sublime Text, PhpStorm, Windsurf und auf macOS Nova) oder **Ordner öffnen** (öffnet ihn in deinem Dateimanager). Automatisch erkennen wählt den am höchsten eingestuften installierten Editor und bevorzugt dabei eine eigene PHP-IDE gegenüber einem allgemeinen Editor. Das **Bevorzugte Terminal** ist das, was die **Terminal**-Buttons und das Schnellpanel öffnen: **Systemstandard** (Terminal auf macOS, das Standard-Terminal deines Desktops unter Linux) oder ein erkanntes Terminal (Terminal, iTerm2, Ghostty, Warp, Kitty und WezTerm auf macOS; GNOME Terminal, Konsole, Xfce Terminal, Kitty, Alacritty, WezTerm und Ghostty unter Linux). Es erscheinen nur Apps, die auf diesem Rechner installiert sind. Mit **App auswählen…** nimmst du jede andere Anwendung: jedes `.app`-Bundle auf macOS oder unter Linux eine installierte Anwendung aus einer durchsuchbaren Liste. Ein eigenes Terminal wird im Site-Ordner geöffnet: Einem Terminal, das Yerd kennt (etwa GNOME Terminal, Kitty oder WezTerm), wird der Ordner zusätzlich ausdrücklich übergeben, wenn sein Starter keine weiteren Optionen hat, und unter Linux halten sich die meisten anderen Terminals an den Startordner, aber nicht alle. **Neu suchen** sucht erneut, wenn du eine App installierst, während Yerd offen ist. Wird eine gewählte App später entfernt, bleibt sie ausgewählt und erscheint als **(nicht installiert)**; beim Öffnen greift dann die nächste Wahl (bei einem Editor der automatisch erkannte Editor, dann dein Dateimanager; bei einem Terminal der Systemstandard), und eine Benachrichtigung nennt die fehlende App. Der Daemon speichert diese Auswahl (die Tabelle [`[external_apps]`](../reference/configuration#external-apps)), daher ist die Gruppe deaktiviert, solange er gestoppt ist, und [`yerd edit` und `yerd term`](../reference/cli/sites#yerd-edit-and-yerd-term) nutzen sie ebenfalls. Ein in einer früheren Version gewählter bevorzugter Editor wird übernommen.
- **Anwendungsports** (solange der Daemon läuft). Bearbeitbare Ports für HTTP/HTTPS (die rootlosen Ausweich-Ports, wenn 80/443 eine Rechteerhöhung brauchen), DNS, E-Mail-Erfassung und Dumps. Ändere einen Wert, und **Speichern & neu starten** fragt nach, prüft, speichert, startet den Daemon neu und prüft erneut. HTTP/HTTPS sind gesperrt, solange die Ports erhöht sind, mit einem Link **Diagnose öffnen**, um die Erhöhung zuerst aufzuheben.
- **Domain-Endung** (solange der Daemon läuft). Die **TLD**, auf der deine Sites bereitgestellt werden. Gib eine neue ein, und **Ändern** lässt sie vom Daemon prüfen, fragt nach und führt die Änderung hinter einer Passwortabfrage des Systems aus; **Auf .test zurücksetzen** stellt den Standard wieder her. Um von `.test` wegzuwechseln, muss zuerst der Resolver installiert sein. Siehe [Die TLD ändern](./dns#changing-the-tld).
- **Integrationen und Sicherheit.** **KI-Agenten (MCP)** schaltet den [MCP-Server](./ai-agents) von Yerd ein; solange er läuft, zeigt **Agent verbinden** den Registrierungsbefehl und die Konfiguration zum Kopieren. **Terminal-CLI** (macOS und Linux) installiert oder entfernt `yerd` – und deine installierten Werkzeuge (`php`, `composer`, ...) – in deinem Shell-`PATH`; bei einer Linux-Paketinstallation liegt `yerd` selbst schon im `PATH`, daher bekommen Linux-Nutzer hierüber vor allem die PHP- und Werkzeug-Shims in den `PATH`. **Symlink-Schutz** blockiert Dateien, die über Symlinks erreicht werden, die aus dem Ordner einer Site herauszeigen; das Ausschalten fragt vorher nach.
- **Netzwerk** (solange der Daemon läuft). Der ausgehende Proxy, den Yerd für Downloads, Updates, Composer, npm, pnpm, Bun, ngrok, zrok, den Laravel-Installer und WP-CLI nutzt: automatisch erkennen, ein manueller HTTP/HTTPS-Proxy oder keiner, dazu eine Ausnahmeliste. **Verbindung testen** prüft die gespeicherten Einstellungen.
- **Site-Prozesse** (solange der Daemon läuft). Die globalen Standards für [Site-Prozesse](./site-processes#global-defaults): Leerlauf-Timeout, Anfrage-Wartezeit, Pause nach Fehlern, Laufzeit-Timeout, Lebenszeichen-Prüfung, Stopp-Frist, Größe für die Log-Rotation und ob Freigaben und LAN-Anfragen Prozesse starten dürfen. Jeder Wert zeigt seinen eingebauten Standard, bis er geändert wird, und hat einen eigenen Reset.
- **Über Yerd.** Die Versionen von App, Daemon und ausgehandeltem IPC-Protokoll. **Updates** zeigt, ob du auf dem neuesten Stand bist und wann Yerd zuletzt geprüft hat (fahre über den Status für die aktuelle, die neueste Stable- und die neueste Edge-Version), einen Schalter für den Release-Kanal Stable / Edge und **Jetzt prüfen**; ist ein Update verfügbar, tritt **Aktualisieren** an seine Stelle, lädt es herunter, prüft und installiert es und startet die App neu. **Links** öffnen yerd.app, das GitHub-Repository, die MIT-Lizenz und mdbin.app (das Markdown-Sharing-Tool von Forjed). **Fehlerbehebung**: **Protokolle** öffnet einen Dialog, der das Sitzungsprotokoll der GUI (`yerd-gui.log`) und das Daemon-Protokoll mitverfolgt, umschaltbar zwischen beiden, mit Buttons zum Aktualisieren und Kopieren; **Diagnosedaten** erstellt einen teilbaren Text-Schnappschuss des Zustands von App und Daemon mit eigenem Kopier-Button – praktisch, wenn du ein Problem meldest.

<ThemedImage light="/images/settings-network-light.webp" dark="/images/settings-network-dark.webp" alt="Die Einstellungen, gescrollt zu Anwendungsports, Integrationen und Sicherheit und der Proxy-Gruppe Netzwerk" />

<ThemedImage light="/images/yerd-logs-light.webp" dark="/images/yerd-logs-dark.webp" alt="Der Protokolle-Dialog, der das Sitzungsprotokoll der GUI mitverfolgt" />

<ThemedImage light="/images/yerd-diagnostics-light.webp" dark="/images/yerd-diagnostics-dark.webp" alt="Der Diagnosedaten-Dialog, ein kopierbarer JSON-Schnappschuss des Zustands von App und Daemon" />

### PHP {#php}

<ThemedImage light="/images/php-light.webp" dark="/images/php-dark.webp" alt="Die PHP-Seite: die Versionsliste mit einem Update-Banner neben dem Inspektor von PHP 8.4 (Einstellungsraster, zusätzliche Erweiterungen, ini-Direktiven und Xdebug)" />

Verwaltet deine installierten [PHP-Versionen](./php-versions):

- Eine Liste deiner Versionen, die neueste zuerst, nach einer Zeile **Gemeinsame Standards**: Jede zeigt einen Chip Standard oder Legacy, ihren Patch-Stand und den Live-Zustand des FPM-Pools, **Xdebug an**, wenn ihr Pool Xdebug lädt, und einen Update-Chip oder ein Tag **angepasst**. In einem schmaleren Fenster wird sie zu einer Tabelle (Spalten für Patch, FPM, Speicher (RSS), Xdebug und Update), und die Details einer Version öffnen sich in einer Schublade.
- **Nach Updates suchen** prüft erneut auf Patch-Updates; ein Banner unter der Liste bietet dann **Aktualisieren** oder **Alle aktualisieren** an. Updates werden nur gemeldet.
- **PHP installieren** (oder **Weitere Version installieren** am Ende der Liste) öffnet eine Liste installierbarer Versionen, unterstützte zuerst und Legacy-Versionen darunter, installierte sind markiert. Wählst du eine Legacy-Version, musst du bestätigen, dass du weißt, dass sie keinen Support mehr hat. Installationen laden einen vorkompilierten statischen Build herunter; der Fortschrittsdialog lässt sich schließen, die Installation läuft im Hintergrund weiter.
- Der Inspektor einer Version zeigt ihren Status, **Pool neu starten** (nur wenn der Pool läuft oder fehlgeschlagen ist) und ein `···`-Menü mit Als Standard festlegen (nicht für Legacy-Versionen), Aktualisieren (nur wenn verfügbar) und Deinstallieren.
- Ihr **Einstellungen**-Raster überschreibt die gemeinsamen Standards für diese Version (leere Felder erben; geänderte Zeilen bekommen einen blauen Punkt, und **Auf Standards zurücksetzen** leert sie), dazu **FPM-Worker** (`pm.max_children`, 1-1024, Standard 16, nur Web-Pool; der Pool arbeitet bei Bedarf, daher kostet eine höhere Obergrenze im Leerlauf nichts) und **FFI in Web-Anfragen**, wenn der Build FFI enthält. **Speichern** in einer unten im Inspektor angehefteten Leiste startet den Pool dieser Version neu. Siehe [Konfiguration pro Version](./php-versions#per-version-configuration) und [Pool-Größe](./php-versions#pool-size).
- **Zusätzliche Erweiterungen** registriert zusätzliche `.so`-Erweiterungen für die Version (geladen in FPM und in die CLI): **Erweiterung hinzufügen** wählt die Datei, vergibt optional einen Namen und schaltet Zend-Erweiterung um. Jede wird vor dem Speichern probeweise geladen, und jede, deren Datei verschwunden ist, wird markiert. **Weitere ini-Direktiven** bearbeitet frei formulierte Direktiven. Siehe [Eigene Erweiterungen](./php-versions#custom-extensions).
- Der Abschnitt **Xdebug** schaltet das [mitgelieferte Xdebug](./xdebug) für die Version ein oder aus (der Schalter wirkt sofort) und wählt seine Modi und ob es bei jeder Anfrage oder nur per Trigger startet (übernommen mit **Anwenden**, das den Schalter nicht verändert). Schaltest du den Schalter ein, während du noch nicht übernommene Änderungen an Modus oder Start hast, werden diese ohne **Anwenden** mitgespeichert; beim Ausschalten bleiben sie vorgemerkt. Das erste Aktivieren kann eine Weile dauern, weil Yerd Xdebug herunterlädt und prüft; der Daemon gibt nach 90 Sekunden auf und ändert nichts. Solange Xdebug an ist, weist die Karte **Weitere ini-Direktiven** darauf hin, dass der Xdebug-Abschnitt `xdebug.mode` und `xdebug.start_with_request` für den Web-Pool verwaltet und dass `opcache.jit` deaktiviert ist. Versionen ohne veröffentlichten Build zeigen es als nicht verfügbar.
- Der Bereich **Gemeinsame Standards** bearbeitet die globalen ini-Standards für alle Versionen: `memory_limit`, `upload_max_filesize`, `post_max_size`, `max_execution_time`, `max_file_uploads`, `max_input_time`, `display_errors` und `error_reporting`. Lass ein Feld leer, um den eingebauten PHP-Standard zu nutzen. Sein Schalter **FFI in Web-Anfragen** setzt `ffi.enable` für Web-Anfragen (standardmäßig aus; ein Hinweis erscheint, wenn libvips nicht installiert ist), und jede Version kann ihn überschreiben, wenn ihr Build FFI enthält. Speichern startet laufende Pools neu, damit die Änderung greift; **Alle Pools neu starten** startet jeden laufenden Pool neu.

### Node {#node}

Verwaltet deine installierten [Node.js-Versionen](./node):

<ThemedImage light="/images/node-versions-light.webp" dark="/images/node-versions-dark.webp" alt="Die Node-Seite: Node 24.11.1 (der Standard) und Node 22.21.0 mit ihren LTS-Codenamen und der Anzahl ihrer Sites, neben Wie eine Site ihr Node wählt und Sites abseits des Standards" />

- **Aktualisieren** und **Installieren** sitzen in der Werkzeugleiste der Seite. Die Tabelle der installierten Versionen zeigt jedes Release mit Chips (ein Stern am globalen Standard, sein LTS-Codename und Current oder EOL, sobald Installieren oder Aktualisieren den Release-Index geladen hat), wie viele Sites es nutzen und jedes ausstehende Update. Das `⋯`-Menü jeder Zeile bietet Aktualisieren, Als Standard festlegen und Deinstallieren. Ausstehende Updates erscheinen als Zähler am Node-Eintrag der Seitenleiste und als Eintrag **Node aktualisieren** im Tray-Menü. Deinstallieren ist deaktiviert, solange es andere Releases gibt, falls der globale Standard danach auf nichts mehr zeigen würde (etwa ein exakter Standard, der genau dieses Release nennt); die Bestätigung listet alle Site-Einstellungen auf, die dabei gelöscht würden.
- Neben der Tabelle (in schmalen Fenstern darunter) zeigt **Wie eine Site ihr Node wählt** die Auflösungsreihenfolge, und **Sites abseits des Standards** listet die Sites, die auf ein anderes Release auflösen, mit der Quelle (`.nvmrc`, `.node-version` oder gespeichert) und einem roten Chip für jede, deren Release nicht installiert ist.
- Installieren öffnet einen Dialog mit einer Auswahlliste der noch nicht installierten Release-Linien, die neueste zuerst, mit LTS-Codenamen und EOL-Badges (Hauptversionen ohne Support nur, wenn **Versionen ohne Support anzeigen** aktiv ist); er installiert den neuesten Patch der gewählten Linie, oder du wechselst zur Eingabe einer exakten Version. Installationen zeigen ein Live-Protokoll; **Ausblenden** schließt es, während sie weiterlaufen.
- Aktualisieren installiert den neuesten Patch und ersetzt den alten; der globale Standard und Site-Einstellungen, die ihn nannten, wandern auf den neuen Patch.
- Ein Banner weist darauf hin, dass `node`, `npm` und `npx` ohne Zusatz immer den globalen Standard nutzen; führe `yerd exec npm …` in einem Projekt aus, um dessen Version zu verwenden.

### Sites {#sites}

<ThemedImage light="/images/sites-light.webp" dark="/images/sites-dark.webp" alt="Die Sites-Seite: Sites in einer Gruppe Client work, ein Ordner ~/Sites und Verknüpft, neben dem Inspektor für acme-shop.test" />

Die Zentrale für die [Verwaltung von Sites](./sites). Fragt den Daemon alle 5 Sekunden ab, solange er läuft, sodass anderswo hinzugefügte oder geänderte Sites ohne manuelles Aktualisieren erscheinen.

Die Werkzeugleiste hat **Ordner parken** (eine native Ordnerauswahl), **Neue Gruppe** und **Neue Site**, die einen zweistufigen Dialog öffnet, **Projekt** und dann **Optionen**, für Laravel (PHP, Rust oder Go), WordPress, Slim, CodeIgniter oder CakePHP, oder einen **Bestehenden Ordner** verknüpft. Es läuft immer nur eine Erstellung: Schließt du den Dialog oder verlässt die Seite, läuft sie weiter (sie erscheint in der Fußzeile der Seitenleiste, und eine Benachrichtigung meldet das Ergebnis), und erneutes Öffnen von **Neue Site** zeigt ihren Fortschritt. Ein Name, den schon eine bestehende Site nutzt, wird abgelehnt. Siehe [Eine neue Site erstellen](./sites#create-a-new-site).

<ThemedImage light="/images/create-laravel-1-light.webp" dark="/images/create-laravel-1-dark.webp" alt="Der Projekt-Schritt des Dialogs Neue Site mit ausgewählter Laravel-Kachel und PHP unter Sprache, dem Projektnamen bookings, dem Speicherort ~/Sites, PHP 8.4 und aktiviertem HTTPS" />

Ein orangefarbener Streifen unter der Werkzeugleiste weist auf belegte oder nicht weitergeleitete Web-Ports und eine nicht vertrauenswürdige lokale CA hin; seine Aktion öffnet die Seite **Diagnose**, wo ein Klick die Korrektur ausführt. Siehe [HTTPS und Zertifikate](./https).

Die Liste ist gruppiert: deine [Gruppen](./sites#site-groups), dann jeder geparkte Ordner (über die Kopfzeile eines Ordners kannst du ihn im Dateimanager zeigen oder das Parken aufheben), dann **Verknüpft**. Jede Zeile zeigt die Domain `name.test`, ihren Pfad, einen Zähler `+N alias`, wenn sie auf weitere Domains antwortet, ein Schloss für HTTPS und ihre PHP-Version (orange, wenn es nicht der Standard ist; ein Klick darauf bietet die anderen installierten Versionen an, der Standard ist markiert). **Filter-Chips** grenzen die Liste nach HTTPS, verknüpft, Framework oder „nicht auf dem Standard-PHP“ ein, und das Filterfeld durchsucht Namen, Pfade und **jede** Domain, auf die eine Site antwortet – die Eingabe `admin.` findet `codestash.test`, wenn ihr einziger Treffer ein hinzugefügtes `admin.codestash.test` ist. Hat die Liste den Fokus, wählen ↑/↓ aus, Return öffnet die Site, ⌘E / Ctrl+E öffnet deinen Editor, ⌘T / Ctrl+T ein Terminal und ⌘C / Ctrl+C kopiert die URL; in der schmalen Tabelle öffnet Leertaste oder → den Inspektor der ausgewählten Site. Diese Tasten ignorieren eine ausgewählte Site, die ein Filter ausblendet.

#### Der Site-Inspektor {#the-site-inspector}

Die Details der ausgewählten Site stehen bei der Standard-Fenstergröße neben der Liste oder gleiten in einem [kleineren Fenster](#smaller-windows) als Schublade von rechts herein, wenn du auf eine Zeile klickst:

- **Aktionen.** **Site öffnen**, ein Stern, der sie zu den Favoriten der Übersicht hinzufügt, der Button **Editor** (macOS und Linux), **Terminal** (öffnet dein bevorzugtes Terminal im Projektverzeichnis) und **Finder** / **Dateien**, dazu die URL der Site mit Kopier-Button.
- **Umgebung.** PHP-Version; **Node** (**Standard** oder ein Release, eine Warnung, wenn eine Projektdatei die gespeicherte Einstellung überschreibt, ein Button **Node X installieren**, wenn die angeforderte Version nicht installiert ist, und ein Tooltip, der dich daran erinnert, `yerd exec node …` / `yerd exec npm …` im Projekt auszuführen, um die Version der Site zu nutzen); der Schalter **HTTPS**; **WordPress-Auto-Login** mit Admin-Auswahl auf WordPress-Sites; das erkannte Framework und wie Anfragen PHP erreichen; und ob die Site geparkt oder verknüpft ist.
- **Domains.** Jede Domain, auf die die Site antwortet, jeweils mit **Zur primären machen**, **Bearbeiten** und **Entfernen**. **Domain hinzufügen** öffnet einen Dialog für neue Aliase, Subdomains und Wildcards, und **Zurücksetzen** kehrt zur reinen Apex-Domain zurück. Siehe [Domains](../reference/cli/domains).
- **Antwort-Header.** Eigene [Antwort-Header](../reference/cli/headers) wie `Access-Control-Allow-Origin`, jeweils mit **Bearbeiten** und **Entfernen**; **Header hinzufügen** öffnet einen Dialog.
- **Prozesse.** Die [On-Demand-Prozesse](./site-processes) der Site (`npm run dev`, Horizon, ein Queue-Worker) mit ihrem Zustand, dazu **Einstellungen** (Leerlauf-Timeout und Aufwecken durch Freigaben und LAN), **Alle starten** und **Alle stoppen**. Jede Zeile hat **Neu starten** für einen laufenden Daemon-Prozess, **Starten** / **Stoppen** für dauerhafte und manuelle Prozesse, **Protokolle**, **Bearbeiten** und **Entfernen**; **Prozess hinzufügen** öffnet einen Dialog mit Vorlagen für gängige Befehle.
- **Parken aufheben…** (beendet die Bereitstellung aller Sites in diesem geparkten Ordner) oder, bei einer verknüpften Site, **Site entfernen…**, in einer unten im Inspektor angehefteten Leiste, jeweils mit Bestätigung. Deine Dateien werden nie gelöscht.

Das **⋯**-Menü enthält den Rest: **URL kopieren**; **Öffentlich teilen…** (ein [Cloudflare Quick Tunnel](#share)); **Im LAN öffnen…**, das der Site einen eigenen [LAN-Port](#lan) gibt und ihre Adresse mit einem QR-Code zeigt; **Web-Root ändern…** (leer heißt automatisch erkennen); **In Gruppe verschieben**, einschließlich **Neue Gruppe…**; **Routing-Regeln…**, mit dem Schalter **Über Front-Controller leiten** (an: alles läuft über `index.php`, wie Laravel und Symfony es erwarten; aus: benannte `.php`-Dateien werden direkt ausgeführt) über den [Routing-Regeln](../reference/cli/routes) pro Präfix, die Ausnahmen von diesem Standard festlegen; **PHP-Protokoll**, ein Live-Mitschnitt des FPM-Logs der PHP-Version der Site (fatale Fehler, Speicherlimits und Timeouts, die nie in Insights landen; siehe [`yerd php logs`](../reference/cli/php#fpm-log)); **Editor**, der Editor für diese Site; **WP Admin** oder **Insights** (öffnet die Insights-Seite für diese Site); und **Parken aufheben** oder **Site entfernen…**.

<ThemedImage light="/images/site-actions-menu-light.webp" dark="/images/site-actions-menu-dark.webp" alt="Das ⋯-Menü des Site-Inspektors geöffnet, mit dem Untermenü In Gruppe verschieben, das Keine Gruppe, Client work und Neue Gruppe… zeigt" />

Das Untermenü **Editor** nutzt standardmäßig den in den [Einstellungen](#settings) gewählten bevorzugten Editor, angezeigt als `Use default (…)`; wähle einen bestimmten Editor, um ihn für diese eine Site zu überschreiben, und die Wahl wird gespeichert. Mit **Andere App auswählen…** nimmst du für diese Site jede andere Anwendung, genauso wie mit **App auswählen…** in den Einstellungen.

### Werkzeuge {#tooling}

<ThemedImage light="/images/tooling-light.webp" dark="/images/tooling-dark.webp" alt="Die Werkzeuge-Seite: installiert sind Composer (Update verfügbar), der Laravel-Installer, WP-CLI, cloudflared, ngrok, zrok und Adminer, verfügbar Bun (extern) und pnpm" />

Installiert eigenständige Entwicklerwerkzeuge – Composer, Bun, pnpm, den Laravel-Installer, WP-CLI, cloudflared (genutzt von [Teilen](#share)) sowie die Tunnel-Agenten von ngrok und zrok – neben PHP in deinen PATH, jeweils von Yerd verwaltet (installieren / aktualisieren / deinstallieren), damit sie nicht mit Systeminstallationen kollidieren. Node.js steht hier nicht: Es hat eine eigene Seite [Node](#node). Siehe [Werkzeuge](./tooling).

### Proxys {#proxies}

<ThemedImage light="/images/proxies-light.webp" dark="/images/proxies-dark.webp" alt="Die Proxys-Seite" />

Setzt eine `.test`-Adresse vor einen Dienst, den Yerd nicht selbst betreibt. Die Liste hat zwei Abschnitte, passend zu den zwei Formen von [Reverse-Proxys](./proxies), und die Chips **Alle / Domains / Pfade** zum Filtern:

- **Domains** – Proxys für eine ganze Domain, `grafana.test` → eine Upstream-URL. Ein Klick darauf öffnet ihren Inspektor: **Öffnen** und **URL kopieren**, eine Karte **Route** mit dem Upstream (sein Button **Bearbeiten** ändert das Ziel des Proxys und behält dessen Domains und HTTPS) und einem Schalter **HTTPS**, sowie eine Karte **Domains** mit der primären Domain, den Wildcard- und Alias-Domains des Proxys. Ihre Zeilen und **Domain hinzufügen** verwalten die zusätzlichen Domains, Subdomains und Wildcards des Proxys genau wie bei einer Site. Eine Karte **Antwort-Header** fügt allem, was der Proxy ausliefert, eigene [Antwort-Header](../reference/cli/headers) wie `Access-Control-Allow-Origin` hinzu, jeweils mit **Bearbeiten** und **Entfernen**. **Proxy entfernen…** in einer unten im Inspektor angehefteten Leiste fragt vor dem Entfernen nach. Proxy-Namen dürfen **Punkte enthalten**, sodass die eigene Adresse eines Proxys eine Subdomain sein kann (`api.account.test`).
- **Pfade auf Sites** – ein Pfad auf einer bestehenden Site, weitergeleitet an einen Dienst (`myapp.test/app` → Reverb), sodass alles auf demselben Origin bleibt. Sein Inspektor zeigt den Upstream mit einem Button **Bearbeiten** und, unten angeheftet, **Pfad entfernen…**. Ein Pfad, der einem Dienst gehört (etwa `/app` von Reverb), zeigt „Verwaltet von“ statt **Bearbeiten**, weil er dem Port des Dienstes folgt. Das HTTPS eines Pfads folgt seiner Site.

**Neuer Proxy** öffnet einen Dialog mit zwei Modi. **Eine ganze Domain** nimmt den Namen (die Endung `.test` wird für dich ergänzt), den Upstream (ohne Schema wird `http://` angenommen) und ob er per HTTPS ausgeliefert werden soll. **Ein Pfad einer Site** nimmt die Site, das Pfad-Präfix (beginnend mit `/`) und den Upstream. Ein Upstream lässt sich nicht direkt bearbeiten: Entferne den Proxy und füge ihn neu hinzu.

In einem schmalen Fenster wird die Liste zu einer Tabelle (Ziel, zusätzliche Domains, TLS), und der Inspektor gleitet als Schublade herein, wenn du auf eine Zeile klickst. Siehe [Reverse-Proxys](./proxies).

### Dienste {#services}

<ThemedImage light="/images/services-light.webp" dark="/images/services-dark.webp" alt="Die Dienste-Seite" />

Die Engines, die Yerd überwacht – MySQL, PostgreSQL, MariaDB, MongoDB, Redis (Valkey), Meilisearch und eine Reverb-Instanz pro Laravel-Site – gruppiert als Datenbanken, Cache & Suche und Pro Site. **Dienst hinzufügen** öffnet einen einstufigen Dialog (wähle eine Kachel, dann Version oder Site, Port und Mit Yerd starten). Ein Klick auf einen Dienst öffnet seinen Inspektor: **Protokolle** (live mitverfolgt, mit Kopieren), Starten / Neu starten / Stoppen, wo sinnvoll, und ein `···`-Menü mit **Deinstallieren** (optional samt gespeicherter Daten) oder **Diese Instanz entfernen**; eine Faktenleiste mit der Adresse und **Port ändern**, der Version und **Ändern** (oder bei Reverb die Site und **Öffnen**; Ändern bringt SQL-Engines nur auf neuere Versionen, eine neue PostgreSQL-Hauptversion startet mit einem leeren Cluster, und eine neue MongoDB-Release-Linie startet mit einem leeren Datenverzeichnis) sowie den Schalter **Mit Yerd starten**. SQL-Engines bekommen eine Karte **Datenbanken** (anlegen, importieren, filtern, Laravel-Testkopien ausblenden und pro Zeile sichern / wiederherstellen / Snapshots / in Verbinden nutzen / löschen, wobei Löschen und Wiederherstellen direkt vor Ort bestätigt werden; Importe und Snapshots zeigen ihren Fortschritt mit Abbrechen). Jede Engine bekommt eine Karte **Laravel-App verbinden** mit dem `.env`-Block und **Für .env kopieren**. In einem schmalen Fenster wird die Liste zu einer Tabelle und der Inspektor zu einer Schublade. Siehe [Dienste und Datenbanken](./services).

Die Karte **Konfig-Überschreibungen** listet die gespeicherten [Konfigurationsüberschreibungen](./services#service-configuration-overrides) der Engine – frei formulierte Direktiven für ihre eigene Konfigurationsdatei, etwa `max_allowed_packet` oder `maxmemory-policy` – mit **Überschreibung hinzufügen** und einem Entfernen-Button pro Eintrag. Wie Port ändern wirkt eine Überschreibung erst beim **nächsten Start oder Neustart**, nicht sofort. Die Karte erscheint nur bei Engines, die eine Konfigurationsdatei zum Überschreiben haben; Meilisearch und Reverb werden über Argumente gesteuert und bekommen sie daher nicht.

### E-Mails {#mail}

<ThemedImage light="/images/mail-light.webp" dark="/images/mail-dark.webp" alt="Die E-Mails-Seite: erfasste E-Mails neben einer HTML-Bestellbestätigung" />

Der eingebaute SMTP-Server für die **E-Mail-Erfassung** – richte den Mailer deiner App auf `127.0.0.1` mit dem angezeigten Port, und jede ausgehende E-Mail wird zur Vorschau erfasst, statt verschickt zu werden. Die Seite ist ein Posteingang: die Nachrichten neben einem Leser mit den Tabs **Vorschau**, **Text** und **Header**, externe Bilder blockiert, bis du sie **Laden** lässt (Bilder von deinen `.test`-Sites laden immer), Anhänge und **Löschen** (in einem schmalen Fenster eine Tabelle und eine Schublade). Ein Menü **Alle Apps** filtert nach sendender App, und der Papierkorb-Button leert das Postfach. Die Werkzeugleiste zeigt, ob die Erfassung läuft; **Einrichtung** schaltet die Erfassung um, verlinkt auf den Port unter Einstellungen ▸ Anwendungsports und liefert die Laravel-`.env`-Mail-Schlüssel (`MAIL_HOST`, `MAIL_PORT`, …) mit bearbeitbarem Absendernamen und -adresse, und der Abdocken-Button öffnet denselben Posteingang im separaten Fenster **E-Mails**. Erfasste E-Mails werden als gelesen/ungelesen geführt: Der Eintrag **E-Mails** in der Seitenleiste zeigt einen Zähler der ungelesenen (ein Klick öffnet das E-Mails-Fenster), und das Öffnen einer Nachricht markiert sie als gelesen. Siehe [E-Mail-Erfassung](./mail).

### Insights {#insights}

Anfrage-Performance und Abfrageprobleme pro Site. Jede Site, die du aufzeichnest oder pausiert hast, bekommt einen Tab unter dem Seitenkopf (Favoriten zuerst; die Leiste scrollt, wenn es viele sind). **+** fügt eine Site hinzu und startet die Aufzeichnung, das **×** eines Tabs beendet die Aufzeichnung und schließt den Tab, und ohne Aufzeichnung verweist dich die Seite auf **Site hinzufügen**. Der Seitenkopf enthält den Zeitraum **5m / 1h / 24h**, **Pausieren** (stoppt die Aufzeichnung der geöffneten Site, behält aber Tab und Daten; erneut drücken setzt sie fort), einen Papierkorb-Button, der die aufgezeichneten Daten der Site löscht, und einen Regler-Button für die **Insights-Einstellungen**: die fünf Schwellenwerte für Probleme, den Schalter **Erfassung über die PHP-Erweiterung**, die Adresse des Dump-Servers mit **Port ändern** (Einstellungen ▸ Anwendungsports), die erfassten Signale und den Status der Erweiterung pro Version. Vier Tabs:

- **Übersicht** – Kennzahl-Kacheln (p50 und p95 warmer Anfragen, Anfragen, Fehler in %, Abfragen pro Anfrage), separat geführte kalte Anfragen und verworfene Stichproben, ein Latenzdiagramm, wohin die Zeit geht, erkannte Probleme und Tabellen für Routen / Anfragen / Abfragen.
- **Anfragen** – eine filterbare Liste (langsamste zuerst oder neueste) mit Detailansicht: Zeitaufschlüsselung, Problemhinweise mit **Editor öffnen** und eine Ereignis-Zeitleiste mit gruppierten N+1-Zeilen (in einem schmalen Fenster eine Tabelle und eine Schublade).
- **Probleme** – N+1, Duplikate, langsame Abfragen, große Lesezugriffe und zu viele Abfragen, filterbar nach Typ, mit **Ausblenden**.
- **Live-Feed** – die `dump()`/`dd()`-Ausgabe der Site, Abfragen, Jobs, Views, Logs, Cache und ausgehendes HTTP, sobald sie eintreffen, mit Kategorie-Chips, einem Ereignisfilter, anklickbaren Aufrufern und **Verlauf behalten**. **Abdocken** öffnet ihn im separaten Fenster **Live-Feed** (mit Immer-im-Vordergrund-Pin), das der in Insights ausgewählten Site folgt.

Siehe [Insights](./laravel-dumps).

### Teilen {#share}

<ThemedImage light="/images/share-light.webp" dark="/images/share-dark.webp" alt="Die Teilen-Seite mit den Anbieter-Karten für Cloudflare, ngrok und zrok, dem Anbieterfilter und acme-shop, geteilt über Cloudflare und ngrok" />

Veröffentlicht eine lokale Site über einen Tunnel-Anbieter im öffentlichen Internet: Cloudflare Tunnel, ngrok oder zrok. Anbieter-Karten oben zeigen, ob jeder Anbieter eingerichtet ist (**Verwalten** öffnet das Anbieter-Panel). Darunter stehen deine Freigaben, jeweils mit Anbieter-Symbol, Anbieter und Art, einem Statuspunkt und ihrer öffentlichen Adresse, dazu ein Filter **Alle / Cloudflare / ngrok / zrok**; eine Site kann gleichzeitig über mehrere Anbieter geteilt werden. Ein Klick auf eine Freigabe zeigt ihre öffentliche URL (**Kopieren**, **Öffnen** und ein QR-Button, der einen Code zum Scannen mit dem Handy zeigt), ihren Anbieter, die lokale Site und ihren Zustand (Verbindet, Läuft, Verbindet neu, Fehlgeschlagen) mit dem letzten Fehler und etwaigen Vorabwarnungen, die anderen Freigaben der Site mit **Auch über … teilen** für die übrigen Anbieter sowie **Freigabe beenden** oder **Von Domain entfernen**. In einem schmaleren Fenster wird die Liste zu einer Tabelle, und die Details öffnen sich in einer Schublade. **Site teilen** wählt eine Site und einen Anbieter (mit **… einrichten** für einen, der noch nicht bereit ist) und bei Cloudflare einen temporären Quick-Link oder deine eigene Domain, bei ngrok dessen statische Domain oder die URL, die ngrok deinem Konto zuweist; **Anbieter** öffnet das Panel Tunnel-Anbieter: Der Cloudflare-Bereich zeigt, welches `cloudflared` genutzt wird (installiere oder aktualisiere es unter [Werkzeuge](#tooling)), verbindet dein Cloudflare-Konto und verwaltet den Tunnel für deine Domain; der ngrok-Bereich speichert einen Authtoken und optional eine statische Domain; der zrok-Bereich aktiviert diesen Rechner mit einem zrok-Konto-Token; und **Standard für neue Freigaben** wählt den Anbieter für neue Freigaben. Ein Schlüssel-Button an jeder Freigabe setzt ein optionales Freigabe-Passwort. Siehe [Sites teilen](./sharing).

### LAN {#lan}

<ThemedImage light="/images/lan-light.webp" dark="/images/lan-dark.webp" alt="Die LAN-Seite mit eingeschaltetem LAN-Modus, LAN-Adresse und lauschender Fernkonfiguration, einem Einrichtungscode mit seinem Befehl und zwei im LAN geöffneten Sites mit ihren QR-Codes" />

Stellt deine Sites Handys und anderen Rechnern im selben Netzwerk bereit. Siehe [`yerd lan`](../reference/cli/lan) und [Eine Site auf einem eigenen Port öffnen](../reference/cli/lan#opening-a-site-on-its-own-port).

- **LAN-Modus.** Ein Schalter, der den LAN-Modus ein- oder ausschaltet. Eine Änderung startet den Daemon neu. Solange er an ist, zeigt die Karte die LAN-Adresse dieses Rechners, ob die Fernkonfiguration lauscht, und Firewall-Hinweise; unter macOS zeigt sie außerdem den Befehl `sudo yerd elevate lan` (mit Kopier-Button), der die Ports 80 und 443 aus dem Netzwerk zu Yerd durchreicht. Schlägt ein Neustart fehl, meldet die Karte, dass die gespeicherte Einstellung und der laufende Daemon nicht übereinstimmen, damit du es erneut versuchen kannst.
- **Einen anderen Rechner einrichten.** **Einrichtungscode erstellen** erzeugt einen Einmalcode und zeigt den Befehl, den du in einem Terminal auf dem anderen Rechner ausführst; danach vertraut dieser dem Zertifikat von Yerd und löst `.test`-Namen auf. Der Code läuft nach wenigen Minuten ab; die Karte zählt herunter und fordert nach Ablauf einen neuen Code an.
- **Sites im LAN.** Wähle eine Site und dann **Im LAN öffnen**, um ihr einen eigenen Port (aus `7400`-`7599`) zu geben, sodass ein Handy sie unter `http://<lan-ip>:<port>` erreicht, ohne `.test`-Namen und ohne dem Zertifikat zu vertrauen. Jede geöffnete Site zeigt ihre Adresse mit einem QR-Code, die Buttons **Kopieren** und **Öffnen**, etwaige Warnungen (eine `.env`-URL auf einem `.test`-Host oder ein Vite-Dev-Server, den das Gerät nicht erreicht) und **Bereitstellung beenden**. Eine Site behält ihren Port, bis du die Bereitstellung beendest.

### Diagnose {#doctor}

<ThemedImage light="/images/doctor-light.webp" dark="/images/doctor-dark.webp" alt="Die Diagnose-Seite" />

Entspricht [`yerd doctor`](./diagnostics):

- **Befunde.** Die Liste gruppiert jeden Befund unter **Probleme**, **Warnungen** und **Info**, jeweils mit Anzahl. Das erste Problem bzw. die erste Warnung ist ausgewählt; das Panel neben der Liste zeigt Schweregrad, das volle Detail und, wo vorhanden, einen Befehl unter **Selbst beheben** mit Kopier-Button. **Sichere Korrekturen ausführen** in der Werkzeugleiste wendet die sicheren Ein-Klick-Reparaturen an, und der Button **Erneut prüfen** führt die Diagnose erneut aus und aktualisiert die Berechtigungen darunter. Gibt es nichts zu beheben, zeigt das Panel **Keine Probleme gefunden**; kann der Daemon keine Diagnose ausführen, zeigt es **Diagnose nicht verfügbar** mit einem Button **Erneut prüfen**.
- **Systemberechtigungen.** Unter den Befunden: Lokale CA vertraut, `.test`-Resolver installiert und privilegierte Ports 80/443. Wähle einen Eintrag, um seinen Zustand zu sehen und, wo er nicht erteilt ist, einen Button **Beheben**, der die privilegierte Aktion ausführt. Sobald eine Berechtigung von Yerd erteilt *ist*, macht **Zurücksetzen** sie rückgängig, nach einem Bestätigungsdialog in der App und der Abfrage des Systems. Müssen zwei oder mehr behoben werden, behebt **Alle beheben** an der Beschriftung Systemberechtigungen sie gemeinsam (auf macOS mit einer einzigen Passwortabfrage für Resolver und Ports). Das Zurücksetzen des `.test`-Resolvers stellt auf macOS deinen vorherigen Resolver wieder her; das Zurücksetzen der privilegierten Ports gibt es nur auf macOS (`setcap` unter Linux lässt sich nicht sauber umkehren, daher wird dort kein Button angezeigt).

<ThemedImage light="/images/doctor-permissions-light.webp" dark="/images/doctor-permissions-dark.webp" alt="Diagnose mit ausgewählter Berechtigung Lokale CA, mit ihrem Beheben-Button und Alle beheben" />

::: info „Beheben“-Aktionen führen die GUI nie als root aus
Die Beheben-Buttons starten den geprüften Helfer `yerd elevate` über eine Systemabfrage; die GUI selbst läuft nie mit erhöhten Rechten. Unter Linux geschieht das über `pkexec`, auf macOS über eine `osascript … with administrator privileges`-Abfrage. Eventuell wirst du nach deinem Passwort gefragt. Siehe [Rechteerhöhung und Berechtigungen](./elevation).

Auf macOS entfernt das Beheben der privilegierten Ports aus der App außerdem ohne Meldung eine `pf`-LAN-Umleitung, die eine ältere Yerd-Version hinterlassen hat. Wenn du den [LAN-Zugriff](../reference/cli/lan) nutzt, führe danach `sudo yerd elevate lan` in einem Terminal aus.
:::

## Kleinere Fenster {#smaller-windows}

Die Seiten sind für die Standard-Fenstergröße ausgelegt. Unter etwa 1280 Pixeln Breite, auf einem kleinen Laptop-Bildschirm oder bei schmaler gezogenem Fenster, wechseln die Listenseiten in ein kompaktes Layout: Die Liste wird zu einer Tabelle über die volle Breite mit mehr Spalten, und der Inspektor, der sonst daneben steht, wird zu einer Schublade, die von rechts hereingleitet, wenn du auf eine Zeile klickst. Escape, der Schließen-Button der Schublade oder ein Klick auf den Hintergrund schließen sie wieder. Ziehst du das Fenster über die Grenze hinaus breiter, kommt das Layout nebeneinander zurück.

Auf der Sites-Seite zeigt die Tabelle für jede Site die Spalten **PHP**, **Node**, **Framework** und **TLS**, weiterhin in denselben Abschnitten, und bei ausgewählter Zeile öffnet **Leertaste** oder **→** ihre Schublade:

<ThemedImage light="/images/sites-compact-light.webp" dark="/images/sites-compact-dark.webp" alt="Die Sites-Seite in einem schmaleren Fenster: Filter-Chips über einer Tabelle der Sites über die volle Breite mit den Spalten PHP, Node, Framework und TLS" />

<ThemedImage light="/images/sites-compact-drawer-light.webp" dark="/images/sites-compact-drawer-dark.webp" alt="Dieselbe schmale Sites-Seite mit dem Inspektor von acme-shop.test als Schublade von rechts über einer abgedunkelten Tabelle" />

Dasselbe gilt für die anderen Listenseiten: **PHP**, **Dienste**, **Proxys**, **E-Mails**, **Insights** und **Teilen**.

## Tastenkürzel {#keyboard-shortcuts}

Das Fenster lässt sich komplett per Tastatur bedienen. Die Kürzel folgen der Konvention der jeweiligen Plattform: Wo macOS **Cmd** (`⌘`) nutzt, verwendet Linux **Ctrl** mit demselben Buchstaben. Zwei davon musst du dir merken – die **Befehlspalette** (`⌘K` / `Ctrl+K`) springt per Eingabe zu jeder Seite oder führt jede Aktion aus, und die Übersicht der **Tastenkürzel** (`⌘/` / `Ctrl+/`) listet alles Folgende direkt in der App.

<ThemedImage light="/images/command-search-light.webp" dark="/images/command-search-dark.webp" alt="Die Befehlspalette mit den Aktionen Gehe zu Seite" />

Die Befehlspalette listet unten auch deine Sites (nach Domain gruppiert): Eine Site im Browser **öffnen** oder sie **absichern / Absicherung aufheben** (HTTPS umschalten), ohne die Tastatur zu verlassen.

<ThemedImage light="/images/keyboard-shortcuts-light.webp" dark="/images/keyboard-shortcuts-dark.webp" alt="Die Übersicht der Tastenkürzel" />

| Aktion | macOS | Linux | Was es tut |
|---|---|---|---|
| Befehlspalette | `⌘K` | `Ctrl+K` | Such- und Ausführungsfenster für jede Seite und Aktion |
| Tastenkürzel | `⌘/` | `Ctrl+/` | Zeigt diese Liste in der App |
| Gehe zu Seite | `⌘1` … `⌘9` | `Ctrl+1` … `Ctrl+9` | Springt direkt zu einer Seite der Seitenleiste (Reihenfolge siehe unten) |
| Einstellungen | `⌘,` | `Ctrl+,` | Öffnet die Einstellungen |
| Suchen | `⌘F` | `Ctrl+F` | Fokussiert das Filterfeld der Seite (Sites, Ereignisfilter im Live-Feed-Fenster) |
| Neu | `⌘N` | `Ctrl+N` | Startet die Hauptaktion der Seite (Site hinzufügen, PHP installieren) |
| Aktualisieren | `⌘R` | `Ctrl+R` | Lädt die Daten der aktuellen Seite neu |
| Daemon neu starten | `⇧⌘R` | `Ctrl+Shift+R` | Startet `yerdd` neu |
| Design umschalten | `⇧⌘L` | `Ctrl+Shift+L` | Wechselt zwischen hell und dunkel (gilt für alle Fenster) |
| E-Mail-Viewer öffnen | `⇧⌘M` | `Ctrl+Shift+M` | Öffnet das eigenständige Fenster der E-Mail-Erfassung |
| Dumps-Viewer öffnen | `⇧⌘D` | `Ctrl+Shift+D` | Öffnet das eigenständige Live-Feed-Fenster für die in Insights ausgewählte Site |
| Site verknüpfen | `⇧⌘N` | `Ctrl+Shift+N` | Öffnet den Dialog zum Verknüpfen auf der Sites-Seite |
| Ordner parken | `⇧⌘P` | `Ctrl+Shift+P` | Öffnet die Ordnerauswahl zum Parken auf der Sites-Seite |
| Dumps-Kategorien durchgehen | `⌃⇥` / `⌃⇧⇥` | `Ctrl+Tab` / `Ctrl+Shift+Tab` | Wechselt zwischen den Kategorie-Chips im Live-Feed-Fenster |
| Fenster schließen | `⌘W` | `Ctrl+W` | Blendet das Fenster ins Tray aus |
| Dialog schließen | `Esc` | `Esc` | Schließt den geöffneten Dialog |

`⌘1`…`⌘9` sind: **1** Übersicht, **2** PHP, **3** Sites, **4** Werkzeuge, **5** Dienste, **6** E-Mails, **7** Insights, **8** Einstellungen, **9** Diagnose. Node, Proxys, Teilen und LAN haben keine Ziffer – erreiche sie über die Seitenleiste oder die Befehlspalette.

::: info App beenden
Es gibt kein Kürzel zum Beenden: Das Schließen des Fensters (`⌘W` / `Ctrl+W`) blendet es ins Tray aus und lässt den Daemon immer laufen. Beende Yerd über das Tray-Menü oder auf macOS mit dem üblichen `⌘Q`. Auch das Beenden lässt den Daemon laufen, außer **Daemon beim Beenden der Yerd-App stoppen** ist unter Einstellungen › Start eingeschaltet; dann stoppt es auch den Daemon, deine lokalen Sites und die meisten `yerd`-CLI-Befehle, bis er neu gestartet wird.
:::

Auf macOS öffnet ein Linksklick auf das Menüleistensymbol ein Schnellpanel, in dem du deine Sites filtern und eine im Browser, in deinem bevorzugten Editor oder in deinem bevorzugten Terminal (aus den [Einstellungen](#settings)) öffnen kannst; ein Rechtsklick öffnet das Tray-Menü. Unter Linux öffnet der Eintrag **Zu Site springen…** im Tray-Menü die App mit geöffneter Befehlspalette.

<ThemedImage light="/images/tray-panel-light.webp" dark="/images/tray-panel-dark.webp" alt="Das Schnellpanel unter macOS: ein Filterfeld, darunter Favoriten, Zuletzt und Sites mit Aktionen für Öffnen, Editor, Terminal, Ordner und Stern, sowie eine Statuszeile mit Dashboard öffnen" width="360" />

## Siehe auch {#related}

- [Erste Schritte](./getting-started) – Yerd installieren und das Onboarding beim ersten Start durchlaufen
- [Der Daemon](./daemon) – was `yerdd` ist und wie er läuft
- [Sites](./sites) · [PHP-Versionen](./php-versions) · [HTTPS und Zertifikate](./https) – die Funktionen, die die GUI zugänglich macht
- [Rechteerhöhung und Berechtigungen](./elevation) – wie „Beheben“-Aktionen ohne root auskommen
- [CLI-Referenz](../reference/cli/) – die `yerd`-Kommandozeile, eine vollwertige Alternative
- [Interna der Desktop-App](/developer/gui) – die Tauri/Vue-Architektur für Mitwirkende
- [Quellcode auf GitHub](https://github.com/forjedio/yerd) – `apps/yerd-gui`
