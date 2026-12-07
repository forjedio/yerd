# Exec und Which {#exec-and-which}

`yerd exec` führt PHP-Werkzeuge mit der PHP-Version aus, die eine **Site**
nutzt, statt mit der [globalen Standardversion](../../guide/php-versions#the-global-default),
und Node-Werkzeuge (`node`, `npm`, `npx`) mit dem für das Projekt gewählten
Node-Release (siehe [Node-Auflösung](#node-resolution)). `yerd which` meldet,
welche Binärdatei das wäre, ohne etwas auszuführen.

Die Version einer Site bestimmt, wie sie **ausgeliefert** wird, aber die
einfachen Shims `php` und `composer` lösen immer zur globalen Standardversion
auf. In einer Site mit 8.3, während dein Standard 8.5 ist, laufen
`php artisan` und `composer install` daher mit einem anderen PHP als die
Web-Anfragen der Site selbst. Diese beiden Befehle schließen diese Lücke; die
Shims selbst bleiben unverändert.

Wie `coverage`, `path` und `elevate` entspricht keiner der beiden Befehle einer
IPC-Anfrage: `exec` ersetzt sich direkt durch PHP (und übernimmt dein
stdin/stdout/stderr, deine Argumente und den Exit-Code), und `which` gibt nur
einen Pfad aus. (Der Versuch, einen von beiden über IPC zu leiten, ist ein
ausdrücklicher Bedienfehler.) Der einzige Umweg über den Daemon ist das
Nachschlagen der Site im Hintergrund.

```sh
yerd exec [--site <NAME>] <php|composer|node|npm|npx> [ARGS...]
yerd which [--json] [--site <NAME>] <php|node|npm|npx>
```

| Befehl | Beschreibung |
| --- | --- |
| `yerd exec php [ARGS...]` | Die PHP-CLI der Site ausführen und `ARGS` an PHP übergeben. |
| `yerd exec composer [ARGS...]` | Das mitgelieferte Composer-Phar mit dem PHP der Site ausführen. |
| `yerd exec --site <NAME> …` | Die Version der benannten Site statt der des aktuellen Verzeichnisses nutzen. |
| `yerd which php` | Den absoluten Pfad der PHP-Binärdatei ausgeben, die `yerd exec` verwenden würde. |
| `yerd which --json php` | `{path, version, site, source}` für diese Binärdatei ausgeben. |

| Option | Beschreibung |
| --- | --- |
| `--site <NAME>` | Gegen diese Site statt gegen das aktuelle Verzeichnis auflösen. Fällt nie zurück: Ein unbekannter Name ist ein Fehler. |
| `--json` | Nur `which`. Den aufgelösten Pfad samt Version und Herkunft als JSON ausgeben. |

```sh
cd ~/Sites/my-app                # served on 8.3
yerd exec php -v                 # PHP 8.3.x
yerd exec php artisan migrate
yerd exec composer install       # the bundled phar, under 8.3
yerd exec --site blog php -v     # blog's version, from anywhere

yerd which php                   # /…/php/php-8.3/bin/php
yerd --json which php            # {"path":"…","version":"8.3","site":"my-app","source":"site"}
```

`which` nutzt genau denselben Auflösungsweg wie `exec` und kann daher nie einen
Pfad ausgeben, den `exec` nicht tatsächlich ausführen würde.

## Auflösung {#resolution}

| Wo du es ausführst | Welches PHP |
| --- | --- |
| Innerhalb einer registrierten Site | die gespeicherte Version dieser Site |
| Außerhalb aller Sites | die globale Standardversion |
| Mit `--site <NAME>` | die gespeicherte Version dieser Site, von überall |

Verschachtelte Sites lösen zum **spezifischsten** Treffer auf, und der Abgleich
erfolgt über den Projektstamm der Site, nicht über ihren ausgelieferten Stamm.
Eine Laravel-Site, die aus `public/` ausgeliefert wird, löst also weiterhin vom
Projektstamm aus auf, wo `artisan` und `composer.json` liegen.

Jede registrierte Site löst zu einer konkreten Version auf, daher ist `source`
auch bei einer Site `site`, die du nie ausdrücklich festgelegt hast: Einen
Zustand „nicht festgelegt“ gibt es nicht. Eine **verknüpfte** Site übernimmt
beim Verknüpfen eine Momentaufnahme der globalen Standardversion und ändert sich
**nicht**, wenn du den Standard später änderst; eine **geparkte** Site folgt dem
aktuellen Standard, sofern sie nicht festgelegt ist. Unter
[Site-bezogene CLI](../../guide/php-versions#site-aware-cli-yerd-exec-and-yerd-which)
steht, warum, und wie du die Version einer Site gezielt änderst.

Im `--json`-Modus ist `source` gleich `site`, wenn die Version von einer Site
stammt, sonst `default`, wobei `site` dann `null` ist.

## Node-Auflösung {#node-resolution}

Für `node`, `npm` und `npx` gilt bei beiden Befehlen diese Rangfolge:

1. Die nächstgelegene `.nvmrc` oder `.node-version` im aktuellen Verzeichnis
   oder seinen übergeordneten Verzeichnissen, mit Halt am Stamm des
   registrierten Projekts. Im selben Verzeichnis gewinnt `.nvmrc`; ansonsten
   gewinnt das nächstgelegene Verzeichnis.
2. Die gespeicherte Vorgabe aus `yerd node use <version> --site <name>`.
3. Der globale Standard aus `yerd node use <version>`.

Außerhalb registrierter Sites gilt die nächstgelegene Projektdatei in einem
beliebigen übergeordneten Verzeichnis. Mit `--site` beginnt die Suche am
Projektstamm der benannten Site, sodass deren Projektdatei im Stamm aus jedem
aufrufenden Verzeichnis gilt. Verschachtelte registrierte Sites nutzen den
spezifischsten Stamm. Eine Projektdatei in einem Unterverzeichnis überschreibt
eine Datei im Stamm innerhalb ihres Projekts, sodass eine nähere
`.node-version` eine weiter entfernte `.nvmrc` schlägt.

`.nvmrc` und `.node-version` akzeptieren eine einzelne numerische Major-, Minor- oder exakte Version mit
optionalem `v`-Präfix sowie `node` (neuestes installiertes Release), `lts/*`
(neuestes installiertes Release, das als LTS erfasst ist) und `lts/<codename>`
wie `lts/iron` (neuestes installiertes Release dieser LTS-Linie, Codename ohne
Beachtung der Groß-/Kleinschreibung). Führende und nachgestellte Leerzeichen
werden ignoriert. `default`, Kommentare und andere nvm-Syntax werden nicht
unterstützt und schlagen deutlich fehl. Eine alte Einzelversions-Installation
(`{data}/tools/node`) zählt als LTS, da dieser Installer immer nur das neueste
LTS geladen hat, sodass auch `lts/*` sie auswählen kann; sie hat keinen
erfassten Codenamen, daher kann `lts/<codename>` sie nicht auswählen. Die
Aliase funktionieren auch mit `yerd install tool node <alias>` und
`yerd node use <alias>`.

Eine leere, unlesbare, nicht unterstützte oder nicht passende Projektdatei ist
ein Fehler (Exit-Code `2`); es wird nie auf eine Site-Vorgabe oder den Standard
zurückgefallen. Fehlende installierte Versionen schlagen ebenfalls fehl, mit
einem Installationshinweis. Eine fehlende `yerd.toml` zählt als leere
Konfiguration; andere I/O-Fehler bei der Konfiguration enden mit `74`.
Die Auflösung des Node-Projekts braucht die aktuelle Site-Liste des Daemons:
Ein nicht erreichbarer Daemon endet mit `69`, auch außerhalb von Sites. Die
bestehende Warnung und das Zurückfallen auf den Standard bei PHP bleiben
unverändert.

npm und npx führen ihren mitgelieferten Einstiegspunkt über den gewählten
Node-Interpreter aus. Das bin-Verzeichnis des gewählten Release wird dem `PATH`
vorangestellt, sodass gestartete `node`-, `npm`- und `npx`-Prozesse dasselbe
Release nutzen. `which` meldet die node-Binärdatei bzw. den Einstiegspunkt von
npm/npx und mit `--json` eine exakte Version und als `source` `nvmrc`,
`node-version`, `site` oder `default`.

Der Site-Inspektor der Desktop-App setzt dieselbe gespeicherte Vorgabe und
warnt, wenn eine Projektdatei sie überschreibt.

## Durchreichen von Argumenten {#passthrough-behaviour}

Alles nach dem Werkzeug geht direkt an dieses Werkzeug, ein `--`-Trenner ist
also nicht nötig, und yerds eigene Optionen müssen **davor** stehen:

```sh
yerd exec --site blog php -v     # --site is yerd's
yerd exec composer show --json   # --json is Composer's
yerd exec php -r 'echo PHP_VERSION;'
```

- **`-h` / `--help` gehen an das Werkzeug**, sodass `yerd exec composer --help`
  die Hilfe von Composer ausgibt, nicht die von yerd. Nutze `yerd help exec`
  für die Hilfe zu diesem Befehl. Das unterscheidet sich von
  [`coverage`](./coverage), wo ein vorangestelltes `--help` zu yerd gehört.
- Das globale `--json` wird von `yerd exec` **nicht** ausgewertet: Es erreicht
  das Werkzeug, da `yerd exec composer show --json` das JSON von Composer
  liefern muss. Zusammen mit `coverage` ist das eine Ausnahme vom Hinweis
  „`--json` bei jedem Befehl“ in der [Übersicht](./). `yerd which --json` ist
  nicht betroffen: `which` führt nichts aus, also gehört `--json` dort zu yerd.
- `yerd exec` endet mit dem eigenen Exit-Code des Werkzeugs und verhält sich in
  CI daher genau wie der Interpreter, den er umhüllt.

`yerd exec composer` führt dasselbe mitgelieferte Phar aus wie der
`composer`-Shim, nur mit dem PHP der Site, und lässt zusätzlich `PHPRC` auf die
erzeugte CLI-ini dieser Version zeigen.

## Fehlerfälle {#failure-modes}

Beide Befehle schlagen lieber fehl, als stillschweigend das falsche PHP
auszuführen:

- **Eine gespeicherte, aber nicht installierte Version ist ein Fehler**
  (Exit-Code `2`), kein stillschweigendes Zurückfallen auf den Standard: Genau
  diese stille Abweichung sollen diese Befehle verhindern. Installiere sie
  (`yerd install php 8.3`) und versuche es erneut.
- **`--site` fällt nie zurück.** Ein unbekannter Name ist ein Bedienfehler
  (Exit-Code `2`); läuft kein Daemon, um ihn aufzulösen, endet der Befehl mit
  `69`. Eine Site zu benennen ist eine Anweisung, kein Hinweis.
- **Ohne `--site` bedeutet ein nicht erreichbarer Daemon bei PHP (`php`,
  `composer`) einfach „nicht in einer Site“**: Die globale Standardversion wird
  genutzt, mit einer Warnung auf stderr, da dies innerhalb einer Site sonst
  stillschweigend zur falschen Version auflösen würde. Node-Befehle
  (`yerd exec node|npm|npx`, `yerd which node|npm|npx`) brauchen die Site-Liste
  des Daemons und enden stattdessen mit `69`, auch außerhalb einer Site.
- **Nur Unix.** Beide Befehle gibt es unter macOS und Linux.

Die vollständige Tabelle steht unter [Exit-Codes](./#exit-codes).

## Siehe auch {#see-also}

- [Anleitung zu PHP-Versionen](../../guide/php-versions#site-aware-cli-yerd-exec-and-yerd-which) – die erzählende Fassung dieser Seite.
- [PHP](./php) – Versionen installieren, die globale Standardversion und eine Site festlegen.
- [Werkzeuge](./tooling) – der `composer`-Shim und der Rest des Shim-Verzeichnisses.
- [Coverage](./coverage) – der andere Durchreich-Befehl.
