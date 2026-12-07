# Localhost-Zugriff {#localhost-access}

Yerds Erlebnis „einfach `app.test` eintippen“ setzt voraus, dass der Resolver des Betriebssystems auf Yerds DNS verweist (`sudo yerd elevate resolver`). Auf einem abgeschotteten Rechner, auf dem du das **nicht** kannst, lösen `*.test`-Namen überhaupt nicht auf, und normalerweise säßest du fest.

Diese Seite zeigt den Ausweg. Yerd liefert **jede** Site über ein einfaches `http://localhost` aus und lässt dich wählen, welche, sodass du ganz ohne Adminrechte weiterarbeiten kannst.

## Kurz gesagt {#the-short-version}

- `*.test` löst nicht auf? Öffne **`http://localhost:8080/~app.test`**: Yerd bindet diesen Origin an `app.test`, und du bist drin.
- Keine URL im Kopf? Öffne **`http://localhost:8080/`** und wähle eine Site aus der Liste.
- An die falsche Site gebunden? Öffne **`http://localhost:8080/~`**, um die Bindung aufzuheben und wieder die Auswahl zu sehen.
- Du skriptest dagegen? Sende **`X-Yerd-Site: app.test`** und spar dir das Hin und Her mit Cookies.
- Es gilt **nur für HTTP** und **eine Site pro Browser gleichzeitig** (siehe [die Einschränkungen](#the-caveats)).

::: tip Das ist der Ausweichweg, nicht der Standard
Kannst du den Resolver installieren, tu es: Das `.test`-Erlebnis ist angenehmer. Diese Seite ist für den Fall, dass du es wirklich nicht kannst. (`8080` ist der *HTTP-Port ohne Root-Rechte*; er ist der Standard, aber [konfigurierbar](../reference/configuration), setze also überall deinen tatsächlichen Port ein.)
:::

## Wofür du das brauchst {#why-you-d-need-it}

Um `app.test` zu erreichen, braucht es zwei Änderungen auf Systemebene, die beide einmal `sudo` erfordern: `.test` an Yerds DNS leiten und (optional) die Ports 80/443 binden. Siehe [Rechteerhöhung und Berechtigungen](./elevation). Kannst du `sudo yerd elevate resolver` nicht ausführen, etwa auf einem verwalteten Laptop, einer CI-Maschine oder in einem Container, dann gilt:

- Der Browser kann `app.test` nicht auflösen, die Adresszeile ist also eine Sackgasse.
- Der Proxy des Daemons lauscht aber **sehr wohl** auf `127.0.0.1:8080` (dem [Port ohne Root-Rechte](./elevation#the-rootless-fallback)).
- Eine Anfrage an `http://localhost:8080` kommt mit `Host: localhost` an, was zu keiner Site passt. Yerd braucht also einen anderen Weg, um zu erfahren, *welche* Site du meinst.

Dieser „andere Weg“ sind die drei folgenden Mechanismen.

## Drei Wege zu einer Site {#three-ways-to-reach-a-site}

### 1. Die Umschalt-URL `/~` (empfohlen) {#_1-the-switch-url-recommended}

Öffne:

```
http://localhost:8080/~app.test
```

Yerd erkennt das Präfix `/~<domain>`, **bindet** den Origin `localhost:8080` (per Cookie) an `app.test` und leitet dich zu `/` weiter. Ab dann wird jede Anfrage an `http://localhost:8080/...` von `app.test` beantwortet, einschließlich der eigenen absoluten Links und Assets der App (`/css/app.css`, `redirect('/dashboard')`), denn der Origin des Browsers *ist* tatsächlich `localhost:8080`.

Um zu einer anderen Site zu **wechseln**, öffne einfach deren `/~`-URL (`http://localhost:8080/~blog.test`); die Bindung wandert mit. Ein Pfad nach der Domain bleibt bei der Weiterleitung erhalten, sodass dich `…/~app.test/orders/42` auf `/orders/42` von `app.test` bringt.

```mermaid
sequenceDiagram
    participant B as Browser
    participant P as Proxy von yerdd (127.0.0.1:8080)
    B->>P: GET /~app.test/orders/42
    P-->>B: 303 → /orders/42  (Set-Cookie: yerd-site=app)
    B->>P: GET /orders/42  (Cookie: yerd-site=app)
    P-->>B: 200  (ausgeliefert von app.test)
```

Ein **blankes Label** funktioniert auch: `http://localhost:8080/~app` bindet `app` genau wie `/~app.test`.

**Zurück zur Auswahl:** Öffne `http://localhost:8080/~` (ohne Domain), um die Bindung aufzuheben und zu `/` weitergeleitet zu werden, wo wieder die Auswahl erscheint.

### 2. Die Site-Auswahl {#_2-the-site-picker}

Du weißt den Namen nicht mehr? Öffne den blanken Origin (oder einen beliebigen Pfad) im Browser:

```
http://localhost:8080/
```

Ist noch keine Site gebunden, liefert Yerd eine kleine **Auswahlseite** mit deinen Sites. Klicke auf eine, und Yerd bindet sie und leitet dich zum ursprünglich angefragten Pfad weiter. Die Auswahl ist eine normale Browserseite: Sie erscheint nur bei Navigationen (HTML-Anfragen) und kommt Assets oder API-Aufrufen daher nie in die Quere.

### 3. Der Header `X-Yerd-Site` (für API-Clients) {#_3-the-x-yerd-site-header-for-api-clients}

Skripte und API-Clients sollten keinen Weiterleitungen folgen und keine Cookies mitschleppen müssen. Sende stattdessen einen Header:

```sh
curl -H 'X-Yerd-Site: app.test' http://localhost:8080/api/orders
```

Diese Anfrage, und nur diese, wird von `app.test` beantwortet. Keine Weiterleitung, kein Cookie, kein Zustand. Ein blankes Label (`X-Yerd-Site: app`) und der Alias ohne Bindestrich `X-Yerdsite` funktionieren ebenfalls.

## In der Desktop-App und der CLI {#in-the-desktop-app-cli}

Diese URLs tippst du selten von Hand. Ist der Resolver nicht installiert, zeigt Yerd automatisch die passenden Links an:

- Die Schaltflächen „Öffnen“ der **Desktop-App** (Sites, Übersicht und der Assistent zum Anlegen einer Site) zeigen auf `http://localhost:8080/~<name>.test` statt auf `https://<name>.test`, und ihre Tooltips weisen auf die Einschränkung „nur HTTP“ hin.
- **`yerd status`** gibt eine Hinweiszeile aus: `Sites sind unter http://localhost:8080/~<name>.test erreichbar`.

Die Schaltflächen funktionieren also einfach; die Mechanik oben brauchst du nur, wenn du von Hand oder per Skript arbeitest.

## Die Einschränkungen {#the-caveats}

::: warning Nur HTTP
Für `localhost` gibt es kein TLS-Zertifikat (Yerds Zertifikate gelten pro `.test`-Site), daher ist dieser Weg nur einfaches `http://`. Der Proxy leitet eine abgesicherte Site hier nicht auf HTTPS um.

Apps, die **ihr eigenes Schema oder ihren eigenen Host festlegen**, können sich trotzdem danebenbenehmen:

- `URL::forceScheme('https')` oder eine Middleware, die HTTPS erzwingt, schickt dich auf ein `https://localhost`, auf dem niemand lauscht.
- Ein festes `APP_URL=http://app.test` (für URL-Erzeugung, E-Mails usw.) oder in einer Datenbank gespeicherte absolute URLs (WordPress) zeigen von `localhost` weg.

Die Lösung: Richte diese für die Dauer auf den localhost-Origin aus (z. B. `APP_URL=http://localhost:8080`) oder installiere den Resolver.
:::

::: warning Eine Site pro Browser gleichzeitig
Die Bindung ist ein Cookie auf dem Origin `localhost`, daher liefert ein Browser jeweils **eine** gebundene Site aus. Wechseln ist ein Klick (ein anderer `/~`-Link oder die Auswahl); `http://localhost:8080/~` hebt die Bindung ganz auf und schickt dich zurück zur Auswahl. Mehrere Sites gleichzeitig bedeuten verschiedene Browser/Profile oder eben den Resolver zu installieren. API-Clients mit `X-Yerd-Site` sind nicht betroffen; jede Anfrage steht für sich.
:::

::: info Es wird nichts ausgeliefert?
Meldet `yerd doctor`, dass der Daemon seine Web-Ports überhaupt nicht binden konnte (ein anderer Prozess besetzt sie), gibt es keinen Origin zum Erreichen, und diese Links helfen nicht. Gib zuerst den Port frei oder ändere Yerds [konfigurierten Port](../reference/configuration). Siehe [Diagnose](./diagnostics).
:::

## Siehe auch {#see-also}

- [DNS und .test-Domains](./dns): wie die `.test`-Auflösung funktioniert, wenn du die Rechte *erhöhen* kannst
- [Rechteerhöhung und Berechtigungen](./elevation): die einmalige Einrichtung mit `sudo` und der Ausweich-Port ohne Root-Rechte
- [HTTPS und Zertifikate](./https): warum es kein Zertifikat für `localhost` gibt
- [Diagnose](./diagnostics): `yerd doctor` und der Port-Status
