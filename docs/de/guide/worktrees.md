# Git-Worktrees {#git-worktrees}

Ein [Git-Worktree](https://git-scm.com/docs/git-worktree) ist ein zweiter Checkout
desselben Repositorys, in einem eigenen Ordner und auf einem eigenen Branch. Yerd
liefert jeden Worktree einer **Laravel**-Site als eigene Site aus, sodass du
mehrere Branches gleichzeitig im Browser offen haben kannst, und richtet ein, was
einem frischen Checkout fehlt: die `.env`, die Abhängigkeiten, die Datenbank und
den Frontend-Build.

```sh
cd ~/code/shop
yerd worktree add feature/a
# → https://feature-a.shop.test
```

Das funktioniert auch mit Worktrees, die auf anderem Weg entstehen. Führe
`git worktree add` von Hand aus oder überlasse es einem Editor oder einem
KI-Agenten, und Yerd bemerkt den neuen Ordner, liefert ihn aus und richtet ihn
ein.

::: info Was nicht dazugehört
Yerd fasst deine Arbeit mit Git nicht an. Es gibt kein Diff, kein Stagen, kein
Committen, kein Pushen und keinen Branch-Wechsel: Ein Worktree ist ein
gewöhnlicher Checkout, nutze also die Werkzeuge, die du ohnehin benutzt.
:::

## Voraussetzungen {#requirements}

- Die Site ist eine Laravel-App, und ihr Wurzelordner ist der **Haupt-Checkout**
  des Repositorys. Eine Laravel-App in einem Unterverzeichnis ihres Repositorys
  und ein Bare-Repository mit Worktrees daneben werden nicht erkannt.
- `git` ist installiert.

## Adressen {#addresses}

Ein Worktree wird unter `<branch>.<site>.test` ausgeliefert. Der Branch wird zu
einem einzigen Label in Kleinbuchstaben, in dem alles, was kein Buchstabe und
keine Ziffer ist, zu `-` wird:

| Branch | Adresse |
| --- | --- |
| `feature/a` | `feature-a.shop.test` |
| `JIRA-123_Fix` | `jira-123-fix.shop.test` |

Ist der Name vergeben, wird eine Zahl angehängt (`feature-a-2`). Ein Branch-Name,
der für ein Label zu lang ist, wird gekürzt und bekommt einen kurzen Hash. Die
Adresse steht fest, sobald Yerd den Worktree zum ersten Mal ausliefert: Sie
ändert sich nicht, wenn du den Branch darin wechselst oder umbenennst.

Der Worktree startet mit der PHP-Version, der Node.js-Version, der
HTTPS-Einstellung und dem Web-Ordner der Hauptsite. Danach ist er eine Site wie
jede andere, und du kannst sie ändern.

Ein Worktree-Ordner, der **schon eine eigene Site war** (du hast ihn verknüpft,
oder er liegt in einem geparkten Ordner und du hast seine Einstellungen geändert),
behält seinen Namen, seine Einstellungen und seine Prozesse. Er bekommt nur die
zusätzliche Adresse.

## Einen Worktree hinzufügen {#add-a-worktree}

::: code-group

```text [App]
Sites → the site's menu → Add worktree…
```

```sh [Terminal]
yerd worktree add feature/a                # check out the branch, or create it
yerd worktree add feature/a develop        # create it from develop
yerd worktree add feature/a --db clone-main
```

:::

<ThemedImage light="/images/worktrees-add-light.webp" dark="/images/worktrees-add-dark.webp" alt="Der Dialog Worktree zu acme-shop hinzufügen mit dem Branch feature/reports, der Basis develop, der Datenbank auf einer Kopie der Datenbank der Haupt-Site und dem Build auf Automatisch" />

Yerd checkt den Branch aus oder legt ihn an, wenn es ihn noch nicht gibt, und
dann:

1. liefert es den Ordner unter seiner Adresse aus,
2. kopiert es die `.env` der Hauptsite und ändert, was sich unterscheiden muss,
3. bereitet es die [Datenbank](#databases) vor,
4. installiert es die Composer- und JavaScript-Abhängigkeiten (die für JavaScript
   nur, wenn das Projekt eine Lockdatei hat),
5. führt es die Migrationen aus, wenn der Worktree eine eigene Datenbank hat,
6. baut es das Frontend.

<ThemedImage light="/images/worktrees-add-progress-light.webp" dark="/images/worktrees-add-progress-dark.webp" alt="Die Fortschrittsansicht feature/reports wird eingerichtet: Worktree erstellen, Registrierung, Dateien kopieren, Konfiguration und Datenbank vorbereiten sind erledigt, die Abhängigkeiten werden installiert, Migrationen und Build stehen noch aus, darunter das Protokoll" />

In der App stehen Worktrees unter ihrer Hauptsite, mit Branch und Zustand.

<ThemedImage light="/images/worktrees-sites-light.webp" dark="/images/worktrees-sites-dark.webp" alt="Die Seite Sites mit drei Worktrees, eingerückt unter acme-shop.test, jeweils mit Branch und Status: Einrichtung nötig, Bereit und Einrichtung fehlgeschlagen" />

Der Build ist **Automatisch**, solange du nichts anderes wählst: nichts, wenn der
Worktree einen Vite-Prozess hat, der von selbst startet, sonst das Skript `build`,
wenn es eines gibt. Du kannst ihn auch überspringen, eines der Skripte `build`,
`prod`, `build:prod`, `build-prod` oder `production` wählen oder stattdessen einen
der Prozesse des Worktrees starten.

::: warning Die Einrichtung führt die Skripte des Branches aus
Das Installieren der Abhängigkeiten führt die Composer- und npm-Skripte des
ausgecheckten Branches aus, so als würdest du dort `composer install` ausführen.
Das passiert auch bei einem Worktree, den Yerd von selbst bemerkt, checke also nur
Branches aus, denen du vertraust.
:::

### Wo Worktrees landen {#where-worktrees-go}

Standardmäßig landet ein neuer Worktree **im** Projekt, unter
`shop/shop-feature-a`. Yerd trägt den Ordner in `.git/info/exclude` ein, sodass er
nie in `git status` auftaucht. Um Worktrees stattdessen **neben** das Projekt zu
legen, unter `shop-feature-a` neben `shop`, ändere **Einstellungen →
Git-Worktrees** oder führe Folgendes aus:

```sh
yerd worktree location sibling
```

<ThemedImage light="/images/worktrees-location-light.webp" dark="/images/worktrees-location-dark.webp" alt="Die Gruppe Git-Worktrees in den Einstellungen, mit Speicherort neuer Worktrees auf Im Projekt" />

Worktrees, die du schon hast, bleiben, wo sie sind.

### Die `.env`-Datei {#the-env-file}

Hat der Worktree keine `.env`, kopiert Yerd die der Hauptsite. Danach setzt es
`APP_URL` auf die Adresse des Worktrees und gibt `REDIS_PREFIX` und
`HORIZON_PREFIX` eigene Werte, damit sich die beiden Sites in Redis weder
Cache-Einträge noch Queues teilen.

Eine `.env`, die schon da ist, behält ihren Inhalt. Geändert werden nur `APP_URL`,
falls es noch die Adresse der Hauptsite enthält, die beiden Präfixe und, wenn du
eine Datenbank wählst, `DB_DATABASE`.

Eine `.env`, die **von Git verfolgt** wird, wird nie bearbeitet. Der Worktree
nutzt dann die Datenbank, die diese Datei nennt, und kann keine eigene bekommen.

## Datenbanken {#databases}

Mit MySQL, MariaDB und PostgreSQL **teilt** sich ein Worktree die Datenbank der
Hauptsite, solange du nichts anderes verlangst. Eine Migration, die du im Worktree
ausführst, ändert dann auch die Datenbank der Hauptsite, gib einem Branch mit
neuen Migrationen also eine eigene.

| Auswahl | CLI | Was du bekommst |
| --- | --- | --- |
| Geteilt | `share` | Die Datenbank der Hauptsite. |
| Automatisch | `auto` | Yerd vergleicht die Migrationen beider Checkouts und wählt geteilt, eine Kopie oder eine leere Datenbank. |
| Leer | `empty` | Eine neue Datenbank, migriert. |
| Mit Seed-Daten | `reseed` | Eine neue Datenbank, migriert und mit Seed-Daten gefüllt. Ersetzt die vorhandene des Worktrees. |
| Kopie der Hauptsite | `clone-main` | Eine Kopie mit allen Daten, danach migriert. |
| Kopie eines anderen Worktrees | `clone-<branch>` | Dasselbe, von diesem Worktree. |
| Behaltene | `reuse` | Die Datenbank, die von einem früheren Worktree dieses Branches behalten wurde. |
| Neu anfangen | `reset` | Die Datenbank des Worktrees, oder die behaltene, wird gelöscht und neu angelegt, danach migriert. Ihre Daten gehen verloren. |

Später kannst du dich umentscheiden:

```sh
yerd worktree db isolate --db clone-main   # its own database
yerd worktree db share                     # back to the main site's
```

<ThemedImage light="/images/worktrees-inspector-light.webp" dark="/images/worktrees-inspector-dark.webp" alt="Der Inspektor von feature-checkout.acme-shop.test mit dem Branch feature/checkout, Worktree von acme-shop, der eigenen Datenbank acme_shop_feature_checkout und dem Status Bereit" />

Wenn du wieder teilst, bleibt die eigene Datenbank des Worktrees erhalten. Nur
`reset` und `reseed` ersetzen eine Datenbank, die der Worktree oder sein Branch
schon hat. Bei jeder anderen Auswahl, die das täte, hält Yerd an und lässt dich
wählen, ob du sie verwendest, zurücksetzt oder teilst.

<ThemedImage light="/images/worktrees-add-kept-light.webp" dark="/images/worktrees-add-kept-dark.webp" alt="Der Dialog zum Hinzufügen eines Worktrees für den Branch feature/search mit dem Hinweis, dass die Datenbank acme_shop_feature_search von einem früheren Worktree behalten wurde, und der Auswahl Behaltene Datenbank verwenden" />

Das funktioniert für Datenbanken auf Yerds eigenen [Diensten](./services). Kurz
vor dem Migrieren liest Yerd die `.env` des Worktrees noch einmal und hält an,
wenn sie nicht auf die eigene Datenbank des Worktrees zeigt.

### SQLite {#sqlite}

Die Datenbank ist eine Datei im Checkout, standardmäßig gibt es also nichts zu
teilen:

- Ohne Auswahl und mit `auto`, `clone-main`, `clone-<branch>` oder `reuse` bekommt
  der Worktree eine **Kopie** der Datei, sofern er nicht schon eine hat. Auf einer
  Kopie werden **keine** Migrationen ausgeführt. Führe `php artisan migrate`
  selbst aus, wenn der Branch es braucht.
- `share` lässt den Worktree auf die Datei der Hauptsite zeigen.
- `empty`, `reseed` und `reset` beginnen mit einer neuen Datei und führen die
  Migrationen aus.

Eine Datenbankdatei, die **außerhalb** des Projektordners liegt, bleibt geteilt,
und `empty`, `reseed` und `reset` werden abgelehnt.

Hat die Hauptsite geschrieben, während die Datei kopiert wurde, kann die Kopie
beschädigt sein. Lösche sie und kopiere erneut:

```sh
rm database/database.sqlite
yerd worktree setup --db clone-main
```

## Vite, Queues und andere Prozesse {#vite-queues-and-other-processes}

Ein Worktree bekommt Kopien der [Prozesse](./site-processes) der Hauptsite, aus
den Definitionen, die du dort bereits bestätigt hast. Prozesse, die nur die
`.yerd.toml` des Branches definiert, werden nie gestartet.

- **Vite** bekommt einen eigenen Port zwischen 5200 und 5999, sodass die Hauptsite
  und beliebig viele Worktrees es gleichzeitig ausführen können.
- **Queue-Worker, Horizon, der Scheduler** und alles andere werden als `manual`
  kopiert, es startet also nichts, bis du es startest. Dazu gehören
  `composer run dev` und Vite, das in ein anderes Werkzeug verpackt ist, weil Yerd
  diesen keinen Port geben kann. Das Einrichtungsprotokoll sagt es, wenn das
  passiert.
- **Reverb** wird nicht kopiert. Der Worktree nutzt den, der für die Hauptsite
  läuft.

Starte einen, wenn du ihn brauchst, oder lass ihn mit der Site starten:

```sh
yerd processes start shop-feature-a horizon
yerd processes edit shop-feature-a horizon --mode on-request
```

::: warning Queues auf einer geteilten Datenbank
Mit dem Queue-Treiber `database` und einer geteilten Datenbank nimmt ein Worker im
Worktree auch die Jobs der Hauptsite an. Gib dem Worktree eine eigene Datenbank,
bevor du einen startest.
:::

## Teilen {#sharing}

Ein Worktree ist eine Site, [Tunnel](./sharing) und das
[Teilen im LAN](../reference/cli/lan) funktionieren also wie bei jeder anderen.

## Projekteinstellungen {#project-settings}

Zwei Schlüssel in der [`.yerd.toml`](../reference/project-file#worktrees) des
Projekts legen fest, was ein neuer Worktree sonst noch braucht: von Git ignorierte
Dateien, die kopiert werden, und Werte für seine `.env`.

```toml
[worktrees]
include = ["auth.json", "storage/keys"]

[worktrees.env]
SESSION_DOMAIN = ".{{domain}}"
```

Werte können <code v-pre>{{domain}}</code>, <code v-pre>{{scheme}}</code>,
<code v-pre>{{branch}}</code>, <code v-pre>{{parent}}</code> und
<code v-pre>{{site}}</code> verwenden. Yerd liest diese Schlüssel nur aus dem
Haupt-Checkout, ein Branch kann sie also nicht ändern. Solange der Worktree eine
eigene Datenbank hat, wird ein `DB_DATABASE` hier ignoriert.

Der Rest der eigenen `.yerd.toml` des Worktrees gilt für ihn wie üblich, außer
`name`, `domains` und `processes`. Proxy-Regeln werden so angewendet, wie sie
dastehen, sie zeigen also auf dasselbe Ziel wie die der Hauptsite.

## Wenn die Einrichtung nicht fertig wird {#when-setup-doesn-t-finish}

Eine Einrichtung, die fehlschlägt oder abgebrochen wird, lässt den Worktree
bestehen und ausgeliefert, als fehlgeschlagen markiert. Behebe die Ursache und
mach dann mit **Einrichten** in der App weiter, oder mit:

```sh
yerd worktree setup
```

Der Befehl merkt sich, was du verlangt hast, und kopiert oder befüllt eine fertige
Datenbank nicht noch einmal. Nutze denselben Befehl für einen Worktree, der mit
**Einrichtung nötig** markiert ist.

::: warning Worktrees, die schon da waren
Worktrees, die es schon gibt, wenn Yerd **ein Projekt zum ersten Mal scannt**,
werden ausgeliefert, aber nicht eingerichtet: Yerd fasst ihre Dateien,
Abhängigkeiten und ihre Datenbank nicht an. Sie sind als einzurichten markiert,
bis du `setup` für sie ausführst. Das gilt nach dem Update auf die erste
Yerd-Version mit Worktrees und wenn du ein Projekt verknüpfst oder parkst, das
schon welche hat.
:::

<ThemedImage light="/images/worktrees-needs-setup-light.webp" dark="/images/worktrees-needs-setup-dark.webp" alt="Der Inspektor eines Worktrees, den Yerd nicht erstellt hat, markiert mit Einrichtung nötig und einer Schaltfläche Einrichten, sowie ein Hinweis mit dem Befehl git worktree remove, der stattdessen auszuführen ist" />

Häufige Ursachen:

- **Die Konfiguration ist gecacht.** Laravel ignoriert `.env`, solange
  `bootstrap/cache/config.php` existiert, deshalb weigert sich Yerd, die Datenbank
  zu ändern. Führe `php artisan config:clear` im Worktree aus.
- **Der Datenbankbenutzer hat keinen Zugriff.** Nutzt `.env` einen anderen
  Datenbankbenutzer als den Standardbenutzer des Dienstes, darf dieser die neue
  Datenbank womöglich nicht öffnen, und die Migrationen scheitern mit der Meldung
  der Engine. Gib ihm Zugriff und führe `setup` dann erneut aus.

Wenn ein fehlgeschlagenes oder abgebrochenes `add` gar keinen Worktree
hinterlässt, kann trotzdem ein neuer Branch angelegt worden sein. Ein erneutes
`add` checkt ihn aus.

## Einen Worktree entfernen {#remove-a-worktree}

Wähle in der App **Worktree entfernen…**. Im Terminal:

```sh
yerd worktree remove
```

Das löscht den Ordner und entfernt die Site mit ihren Einstellungen. Der **Branch
bleibt erhalten**, ebenso eine Datenbank, die Yerd angelegt hat; sie wird dir
wieder angeboten, wenn du das nächste Mal einen Worktree dieses Branches
hinzufügst. Zwei Optionen, beide aus, solange du sie nicht einschaltest:

- **Nicht committete Änderungen verwerfen.** Ohne sie wird ein Worktree mit
  Änderungen nicht entfernt.
- **Auch die Datenbank löschen.** Wird nur für eine angeboten, die Yerd angelegt
  hat.

<ThemedImage light="/images/worktrees-remove-light.webp" dark="/images/worktrees-remove-dark.webp" alt="Der Dialog feature-checkout.acme-shop.test entfernen? mit den Schaltern Nicht committete Änderungen verwerfen und Auch die Datenbank acme_shop_feature_checkout löschen, beide aus" />

::: danger SQLite-Dateien verschwinden mit dem Ordner
Eine SQLite-Datenbank im Worktree ist eine Datei in seinem Ordner, das Entfernen
des Worktrees löscht sie also. Sie lässt sich nicht behalten.
:::

Yerd entfernt nur Worktrees, die **es selbst angelegt hat**. Für einen, den du mit
Git angelegt hast, führe im Projekt den Befehl aus, den Yerd dir zeigt:

```sh
git worktree remove /path/to/shop-feature-a
```

Yerd bemerkt das und nimmt die Site weg.

Fehlt der Ordner eines Worktrees nur, weil du ihn von Hand gelöscht hast oder ein
Laufwerk nicht angeschlossen ist, liefert Yerd ihn nicht mehr aus, behält aber
seine Einstellungen. Er wird wieder ausgeliefert, sobald der Ordner zurück ist.
`yerd worktree list` zeigt ihn als fehlend an.

## Einschränkungen {#limits}

- **Eine Datenbank, die du selbst neu anlegst, wird nicht bemerkt.** Wenn du die
  Datenbank eines Worktrees in einem externen Client löschst und eine andere mit
  demselben Namen anlegst, hält Yerd sie womöglich weiterhin für seine eigene.
  `reset` oder die Option, die Datenbank zu löschen, würde dann deine löschen. Die
  App und die CLI nennen die Datenbank, wenn sie nachfragen, prüfe also, ob es die
  ist, die du meinst.
- **`git worktree move` wird nicht nachvollzogen.** Der verschobene Ordner gilt
  als neuer Worktree, den Yerd nicht angelegt hat.
- **Neue Worktrees eines Projekts, das du gerade erst verknüpft hast,** können bis
  zu einer Minute brauchen, bis sie erscheinen.

## Siehe auch {#see-also}

- [`yerd worktree`](../reference/cli/worktree): jeder Befehl und jedes Flag.
- [KI-Agenten](./ai-agents): die Worktree-Werkzeuge für Agenten.
- [Site-Prozesse](./site-processes)
- [Projektdatei](../reference/project-file#worktrees)
