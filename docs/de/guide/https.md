# HTTPS und Zertifikate {#https-certificates}

Yerd gibt jeder `.test`-Site ein echtes, vertrauenswürdiges HTTPS-Zertifikat,
ganz ohne Handarbeit: kein OpenSSL, kein `mkcert`, kein Herumkopieren von
`.pem`-Dateien. Du vertraust bei der Einrichtung **einmal** einer einzigen
lokalen Zertifizierungsstelle, und ab dann bekommt jede Site, die du absicherst,
genau dann ein frisches, im Browser gültiges Zertifikat, wenn es gebraucht wird.

Diese Seite erklärt, wie das funktioniert, wie du HTTPS pro Site ein- und
ausschaltest und welches kleine Maß an Vertrauen du beim einmaligen Schritt der
Rechteerhöhung gewährst.

## Kurz gesagt {#the-short-version}

```sh
# One-time: trust Yerd's local CA in your OS trust store (run via sudo).
sudo yerd elevate trust

# Per site: turn HTTPS on, then off.
yerd secure my-app      # -> https://my-app.test  (green padlock)
yerd unsecure my-app    # -> back to http://my-app.test only
```

Nach `elevate trust` lädt `https://my-app.test` in deinem Browser mit einem
gültigen Zertifikat: keine Warnungen, keine Ausnahmen zum Wegklicken.

## Wie automatisches HTTPS funktioniert {#how-automatic-https-works}

Yerds TLS steckt im Crate `yerd-tls`, das vollständig auf reinen
Rust-Bibliotheken aufbaut:

- **[rcgen](https://github.com/rustls/rcgen)** erzeugt und signiert Zertifikate.
- **[rustls](https://github.com/rustls/rustls)** terminiert TLS im
  Reverse-Proxy.

Im gesamten Stack gibt es **kein OpenSSL** und keinen Aufruf von `mkcert`.
Das Ausstellen von Zertifikaten ist ein Bibliotheksaufruf, kein externer Prozess.

Es gibt zwei Ebenen von Zertifikaten:

```mermaid
flowchart TD
    CA["Yerd Local CA<br/>(selbstsignierte Root, einmal vertraut)"] -->|signiert| Leaf["Leaf-Zertifikat pro Site<br/>(z. B. my-app.test)"]
    Leaf -->|ausgeliefert von| Proxy["rustls-Reverse-Proxy"]
    Proxy --> Browser["dein Browser (grünes Schloss)"]
```

### 1. Die lokale Zertifizierungsstelle {#_1-the-local-certificate-authority}

Wenn der Daemon (`yerdd`) zum ersten Mal startet, erzeugt er eine einzige lokale
CA, ein selbstsigniertes Root-Zertifikat namens **„Yerd Local CA“**, und legt
Zertifikat und privaten Schlüssel im Datenverzeichnis des Daemons ab. Der
Schlüssel ist auf dein Benutzerkonto beschränkt (`0600`), und das öffentliche
Zertifikat wird für alle lesbar, aber nicht für Gruppe/alle *beschreibbar*
geschrieben, sodass der Vertrauens-Helper eine manipulierte Datei ablehnen kann.

Einige bewusst gewählte Eigenschaften dieser CA:

- Sie nutzt einen **ECDSA-P-256**-Schlüssel (ausdrücklich festgelegt, nicht dem
  Standard einer Bibliothek überlassen).
- Sie ist als CA mit einer **Pfadlängenbeschränkung von 0** markiert, kann also
  nur Leaf-Zertifikate signieren, niemals Zwischen-CAs.
- Ihre Gültigkeit beträgt rund **10 Jahre** ab der Erzeugung.

Die CA stellt einen stabilen **SHA-256-Fingerabdruck** über ihr Zertifikats-DER
bereit. Dieser Fingerabdruck ist die Sicherheitsgrenze überall dort, wo Vertrauen
installiert oder geprüft wird. Der Dateiname auf der Festplatte und jeder
Anzeigewert sind nur menschenlesbare Etiketten.

::: info Eine CA, viele Sites
Du erzeugst nie eine CA pro Site. Es gibt genau eine CA pro Rechner, und jedes
Site-Zertifikat wird von ihr signiert. Deshalb vertraust du nur einmal.
:::

### 2. Leaf-Zertifikate pro Site {#_2-per-site-leaf-certificates}

Yerd stellt **keine** Zertifikate im Voraus für Sites aus, die du noch nicht
aufgerufen hast. Stattdessen stellt der Proxy ein Leaf-Zertifikat **bedarfsweise
bei der ersten HTTPS-Anfrage** für einen Host aus. Im Zertifikatsspeicher des
Daemons läuft das so ab:

1. Ein TLS-Handshake kommt mit einem SNI-Hostnamen an (etwa `my-app.test`).
2. Der Speicher prüft seinen In-Memory-Cache. Bei einem Treffer nutzt er den
   zwischengespeicherten Schlüssel erneut.
3. Bei einem **Fehltreffer** bittet er die CA, ein frisches Leaf für diesen
   Hostnamen auszustellen, speichert Leaf-Zertifikat und Schlüssel als
   PEM-Dateien neben der CA, parst sie in einen rustls-Signaturschlüssel, legt
   ihn im Cache ab und schließt den Handshake ab.

SNI-Hostnamen werden zuerst normalisiert (abschließender Punkt entfernt, in
Kleinbuchstaben), sodass `my-app.test`, `MY-APP.TEST` und `my-app.test.` alle
auf dasselbe zwischengespeicherte Zertifikat führen.

Jedes Leaf ist ein modernes Zertifikat nur mit SANs:

- **Kein Common Name**: Die Identität steckt vollständig in den Subject
  Alternative Names, so wie aktuelle Browser es erwarten.
- **Extended Key Usage: `serverAuth`**, dazu die Key Usages `digitalSignature`
  und `keyEncipherment`.
- Ein **Authority Key Identifier**, der es mit der CA verknüpft.
- Eine kurze Gültigkeit (etwas mehr als ein Jahr) mit einem leicht
  zurückdatierten Beginn, um Uhrabweichungen zu tolerieren.
- Ein eigener, **frisch erzeugter privater Schlüssel**: Leaf-Schlüssel werden
  nie mit der CA oder untereinander geteilt.

### Wildcard-SANs {#wildcard-sans}

Die Ausstellungsschicht akzeptiert **Wildcard-DNS-Namen** wie `*.my-app.test` als
Subject Alternative Names, zusätzlich zum blanken Hostnamen. SAN-Einträge werden
als `IA5String`-DNS-Namen (ASCII) validiert; Namen mit Nicht-ASCII-Zeichen werden
mit einem klaren Fehler abgelehnt, der auf den betroffenen Eintrag zeigt. So kann
ein einziges Zertifikat eine Site und ihre Unter-Hosts abdecken, wo das nötig
ist. Ein Wildcard-Leaf wird ausgestellt, wenn du mit
`yerd domain add <site> '*.<site>.test'` eine Wildcard-Domain für eine Site
registrierst.

::: tip Warum ein Leaf pro Host statt eines großen Zertifikats
Das Ausstellen bei Bedarf beschränkt Zertifikate genau auf die Hostnamen, die du
tatsächlich nutzt, und eine neue Site erfordert nie, erneut etwas zu vertrauen:
Das neue Leaf ist bereits von der CA signiert, der du am ersten Tag vertraut
hast.
:::

## Der CA vertrauen (einmal) {#trusting-the-ca-once}

Einer selbstsignierten CA vertrauen dein Betriebssystem und deine Browser erst,
wenn du sie zu einem Zertifikatsspeicher hinzufügst. Genau das ist der einmalige
Schritt:

```sh
sudo yerd elevate trust
```

Das ist der **einzige** Teil von HTTPS, der Root-Rechte braucht, und er gehört
zur umfassenderen einmaligen Einrichtung. Unter
[Rechteerhöhung und Berechtigungen](./elevation) siehst du das ganze Bild davon,
was mit Rechten läuft und warum.

Intern erledigt `yerd elevate trust` die privilegierte Arbeit nicht selbst. Es
fragt den Daemon nach dem Pfad des CA-Zertifikats, prüft, dass die Datei deinem
Benutzer gehört und nicht für alle beschreibbar ist, und ruft dann das kleine,
prüfbare Programm **`yerd-helper`** auf, das die CA in den Zertifikatsspeicher
des Systems installiert. Der Helper nimmt typisierte Argumente entgegen, startet
nie eine Shell, greift nie aufs Netzwerk zu, erledigt genau eine Aufgabe und
beendet sich.

Wie die CA in den Systemspeicher gelangt, hängt von der Plattform ab:

| Plattform | Was `yerd-helper` tut |
|---|---|
| macOS | `security add-trusted-cert -d -r trustRoot -k /Library/Keychains/System.keychain` (derselbe Ansatz wie bei `mkcert`) |
| Debian / Ubuntu / Alpine | schreibt nach `/usr/local/share/ca-certificates` und führt dann `update-ca-certificates` aus |
| RHEL / Fedora / CentOS | schreibt nach `/etc/pki/ca-trust/source/anchors` und führt dann `update-ca-trust extract` aus |
| Arch | schreibt nach `/etc/ca-certificates/trust-source/anchors` und führt dann `trust extract-compat` aus |

Die Installation ist **idempotent**. Unter macOS liefert `security` einen
harmlosen Exit-Code ungleich null, wenn das Zertifikat bereits vorhanden ist;
Yerd erkennt diesen Fall (indem es bestätigt, dass der Fingerabdruck wirklich im
System-Schlüsselbund liegt) und wertet ihn als Erfolg. Ein echter Fehler, etwa
eine abgebrochene Anmeldeabfrage oder ein gesperrter Schlüsselbund, erscheint
weiterhin als Fehler.

### Firefox und andere NSS-Anwendungen {#firefox-and-other-nss-apps}

Firefox (und einige andere Werkzeuge) **nutzen nicht den Zertifikatsspeicher des
Betriebssystems**. Sie führen pro Profil eine eigene NSS-Zertifikatsdatenbank.
Yerd behandelt das gesondert: Es kann die CA mit `certutil` in jede gefundene
NSS-Datenbank installieren, also in Firefox-Profile und in `~/.pki/nssdb`.

Dieser Schritt erfolgt **nach bestem Bemühen**:

- Ist `certutil` nicht in deinem `PATH`, protokolliert Yerd das und macht weiter,
  statt den ganzen Vorgang scheitern zu lassen. (Installiere die NSS-Werkzeuge
  deiner Distribution, oft `libnss3-tools`, um das Vertrauen in Firefox zu
  aktivieren.)
- Die Ergebnisse werden pro Profil einzeln erfasst, sodass eine fehlende
  Datenbank die anderen nicht blockiert.

::: warning Firefox warnt trotzdem? Installiere certutil
Sind Chrome/Safari grün, Firefox zeigt aber eine Zertifikatswarnung, wurde die
NSS-Installation fast sicher übersprungen, weil `certutil` nicht verfügbar war.
Installiere es und führe den Vertrauensschritt erneut aus.
:::

## PHP und die lokale CA {#php-and-the-local-ca}

Dein Browser und `curl` in der Shell vertrauen `.test`-HTTPS, sobald du
`sudo yerd elevate trust` ausführst, weil sie den Zertifikatsspeicher des
Betriebssystems lesen. Beim **mitgelieferten PHP ist das anders**: Es prüft TLS
gegen sein eigenes OpenSSL-Zertifikatsbündel, nicht gegen den
System-Schlüsselbund. Ohne Hilfe scheitert ein HTTPS-Aufruf aus PHP an eine
abgesicherte `.test`-Site, obwohl der Browser zufrieden ist:

```php
Http::get('https://site-b.test/api/example');
// cURL error 60: SSL certificate problem: unable to get local issuer certificate
```

Yerd behebt das automatisch. Beim Start des Daemons schreibt es ein verwaltetes
Bündel, `cacert.pem`, in sein Datenverzeichnis, bestehend aus den öffentlichen
Root-Zertifikaten deines Hosts **plus** der Yerd-CA, und verweist das
mitgelieferte PHP über `openssl.cafile` und `curl.cainfo` darauf, sowohl für FPM
(ausgelieferte Apps) als auch für die CLI (`artisan`, `tinker`, `composer`).
Laravels `Http`/Guzzle, `file_get_contents('https://…')` und curl prüfen
`.test`-Zertifikate dann genauso wie der Browser.

::: info Öffentliches HTTPS wird nie geopfert
Das verwaltete Bündel enthält immer die öffentlichen Roots deines Hosts, sodass
PHP weiterhin echtes HTTPS aus dem Internet prüft (Composer, externe APIs).
Findet Yerd keine Host-Roots, lässt es den Standard-Zertifikatsspeicher von PHP
bewusst unverändert, statt zu riskieren, öffentliches HTTPS zu beschädigen, und
`yerd doctor` meldet das.
:::

Scheitert ein HTTPS-Aufruf aus PHP an eine `.test`-Site nach einem Yerd-Upgrade
weiterhin mit `cURL error 60`, wurde der Daemon höchstwahrscheinlich noch nicht
neu gestartet (das Bündel wird beim Start geschrieben). Führe `yerd doctor` aus:
Es erkennt ein fehlendes oder veraltetes Bündel und kann es neu erstellen:

```sh
yerd doctor        # reports "PHP doesn't trust the local CA" if wrong
yerd doctor fix    # rebuilds cacert.pem
```

Für direkte `php`-Aufrufe in deiner Shell sorge mit `yerd path install` dafür,
dass Yerds Umgebung eingerichtet ist (das exportiert `PHPRC`, sodass die CLI
Yerds `php.ini` liest).

## HTTPS pro Site ein- und ausschalten {#turning-https-on-and-off-per-site}

HTTPS ist ein Schalter pro Site. Beide Befehle nehmen einen Site-**Namen**
entgegen (keine URL):

```sh
yerd secure my-app      # serve my-app over HTTPS
yerd unsecure my-app    # stop serving my-app over HTTPS
```

| Befehl | Wirkung |
|---|---|
| `yerd secure <site>` | Markiert die Site als HTTPS-fähig. (Eine geparkte Site wird dabei zu einem ausdrücklich verknüpften Eintrag, damit das Flag einen Platz hat.) |
| `yerd unsecure <site>` | Entfernt das HTTPS-Flag; die Site wird nur noch über einfaches HTTP ausgeliefert. |

Beides sind gewöhnliche, **nicht privilegierte** Befehle: schlanke CLI-Aufrufe,
die der Daemon auf seine Site-Konfiguration anwendet. Du brauchst kein `sudo`,
um eine Site abzusichern oder die Absicherung aufzuheben; der einzige
privilegierte Schritt ist das Vertrauen in die CA, und das hast du schon einmal
erledigt.

Welche Sites abgesichert sind, siehst du auf einen Blick:

```sh
yerd sites
```

Die Site-Liste zeigt für jede Site Art, PHP-Version, Document-Root und ob HTTPS
aktiv ist. Für einen vollständigen Schnappschuss des Daemons, einschließlich der
Frage, ob die CA in deinem Systemspeicher vertrauenswürdig ist, nutze:

```sh
yerd status
```

Meldet `yerd status` die CA als nicht vertrauenswürdig, ist das dein Signal,
`sudo yerd elevate trust` auszuführen. Auch Yerds Diagnose verweist dich dorthin:

```sh
yerd doctor
```

::: tip Füge überall --json hinzu
Jeder Befehl akzeptiert `--json` für maschinenlesbare Ausgabe, praktisch, wenn
du die Einrichtung von Sites skriptest oder Yerd in CI einbindest.
:::

## Vertrauen entfernen {#removing-trust}

Willst du die CA wieder aus deinen Zertifikatsspeichern entfernen, nimm die
Rechteerhöhung zurück:

```sh
sudo yerd unelevate trust
```

Auch das ist idempotent: Wird der Fingerabdruck der CA nicht im Systemspeicher
gefunden, gibt es einfach nichts zu entfernen, und der Befehl endet still mit
Erfolg.

## Siehe auch {#see-also}

- [Rechteerhöhung und Berechtigungen](./elevation): das vollständige Modell der
  einmaligen Einrichtung und die Berechtigungsgrenze von `yerd-helper`.
- [Sites](./sites): Parken, Verknüpfen und Verwalten der Sites, die du absicherst.
- [DNS und .test-Domains](./dns): wie `*.test` überhaupt den Proxy erreicht.
- [CLI-Referenz](../reference/cli/): jeder Befehl und jedes Flag.
- Quellcode: [`yerd-tls`](https://github.com/forjedio/yerd/tree/main/crates/yerd-tls)
  und [`yerd-helper`](https://github.com/forjedio/yerd/tree/main/bin/yerd-helper)
  auf GitHub.
