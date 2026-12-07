# Laravel Go {#laravel-go}

`yerd laravel-go` maakt [Laravel Go](../../guide/laravel-go)-sites aan en
bepaalt hoe Yerd ze serveert: of Yerd de devserver van de app voor je draait, en
hoe de poort, de opzet en Go van de site eruitzien. Yerd draait hem standaard
voor elke gedetecteerde site, dus `off` heb je alleen nodig als je de app zelf
wilt draaien.

## Synopsis {#synopsis}

```sh
yerd laravel-go new <NAME> [--path DIR] [--database sqlite|postgres|mysql] [--secure]
yerd laravel-go on <SITE>
yerd laravel-go off <SITE>
yerd laravel-go status <SITE>
```

| Commando | Beschrijving |
| --- | --- |
| `yerd laravel-go new <NAME>` | Een nieuwe Laravel Go-app maken met de officiële Laravel CLI en die serveren. Zie [Een site maken](#create-a-site). |
| `yerd laravel-go on <SITE>` | Het `laravel-go`-proces van de site terugzetten. Dat voert bij het eerste verzoek in de sitemap `npm install` uit als `node_modules` ontbreekt, en daarna `SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev`. Brengt ook een actieve `APP_URL=` in de `.env` van de site in lijn. |
| `yerd laravel-go off <SITE>` | Het `laravel-go`-proces verwijderen (en stoppen) en het uitgeschakeld houden bij nieuwe scans en herstarts. Daarna draai je de app zelf. |
| `yerd laravel-go status <SITE>` | De poort van de site tonen, of Yerd de app draait, het handmatige commando, een regel als Go ontbreekt, te oud is of niet gecontroleerd kan worden, en een waarschuwing als `bootstrap/app.go` geen regel `m.Proxies` bevat. |

`on` vervangt een bestaand `laravel-go`-proces door een met de huidige poort.
`off` op een site zonder het proces slaagt en verandert niets.

```sh
$ yerd laravel-go status shop
shop: Laravel Go app on 127.0.0.1:8101
Go needs attention: Go 1.26.1 installed at /usr/local/go/bin/go, needs 1.27 or newer. Run `yerd install tool go`, or click Install Go on the Go card in Yerd's Tooling; Yerd's Go goes ahead of it on the PATH.

Yerd runs `npm run dev` on the first request (process laravel-go), after a one-time `npm install` when node_modules is missing. Run it yourself instead: yerd laravel-go off shop

warning: bootstrap/app.go doesn't set m.Proxies, so the app ignores Yerd's X-Forwarded-* headers and builds http:// URLs on HTTPS. Add inside the Middleware func:
  m.Proxies = []string{"127.0.0.1", "::1"}
```

`status` voert dezelfde Go-controle uit die Yerd doet voordat het proces start;
zie [Go 1.27](../../guide/laravel-go#go-1-27) voor alle meldingen.

`--json` toont het antwoord van de daemon: `on` en `off` antwoorden `{"type":"ok"}`,
en `status` antwoordt

```json
{
  "type": "laravel_go_status",
  "status": {
    "site": "shop",
    "port": 8101,
    "managed": true,
    "manual_command": "SERVER_HOST=127.0.0.1 SERVER_PORT=8101 npm run dev",
    "trust_proxies_hint": "m.Proxies = []string{\"127.0.0.1\", \"::1\"}",
    "go_problem": "Go 1.26.1 installed at /usr/local/go/bin/go, needs 1.27 or newer. ..."
  }
}
```

`trust_proxies_hint` ontbreekt als `bootstrap/app.go` `m.Proxies` instelt of niet
gelezen kan worden, en `go_problem` ontbreekt als Go in orde is.

## Een site maken {#create-a-site}

`yerd laravel-go new <NAME>` voert `laravel new <NAME> --go` uit in de doelmap,
koppelt de app aan de gekozen database, voert `laravel migrate` uit en registreert
de site. Het log van de job wordt tijdens het uitvoeren getoond. `<NAME>` is de
naam van de app en de site: een letter, gevolgd door letters, cijfers of `-`; de
naam wordt omgezet naar kleine letters, dus `Shop` maakt `shop`. Er is Go 1.27 of
nieuwer nodig en, zodra die geïnstalleerd is, Laravel CLI 0.5.0 of nieuwer; de
nieuwste Laravel CLI wordt bij het eerste gebruik gedownload.

| Optie | Standaard | Beschrijving |
| --- | --- | --- |
| `--path <DIR>` | de huidige map | De map waarin het project wordt gemaakt. Een geparkeerde map serveert het automatisch; elke andere map koppelt het. |
| `--database <DB>` | `sqlite` | `sqlite`, `postgres` of `mysql`. `postgres` en `mysql` installeren en starten zo nodig de service van Yerd en maken een database met de naam van de site. `sqlite` en `mysql` zetten de driver om in `bootstrap/app.go` en voeren `go mod tidy` uit. |
| `--secure` | uit | De nieuwe site via HTTPS serveren. |

```sh
$ yerd laravel-go new storefront --path ~/Sites --database mysql
Creating storefront in /Users/me/Sites
$ laravel new storefront --go
...
$ go mod tidy
...
$ laravel migrate --no-interaction
...
serving http://storefront.test
```

`--json` toont één object, `{"state", "log", "error"}`, als de job klaar is, en
hetzelfde object als de naam ongeldig is of de map niet kan worden bepaald. Het
commando stopt met `0` als de site is gemaakt, met `1` als de job mislukt of wordt
geannuleerd, en met `2` als de naam ongeldig is of de map niet kan worden bepaald.

Met Ctrl-C vraag je Yerd het aanmaken te annuleren, en het commando blijft het
volgen. Wordt er geannuleerd voordat `laravel migrate` klaar is, dan stopt het
aanmaken en worden de nieuwe map en een eventueel aangemaakte database verwijderd
(exit `1`). Is het migreren al klaar, dan komt het annuleren te laat: Yerd
registreert de site toch en stelt `APP_URL` in, en het commando stopt met `0`.
Een tweede Ctrl-C stopt het wachten (exit `130`); het aanmaken gaat in beide
gevallen op de achtergrond door.

## Fouten {#errors}

| Situatie | Fout |
| --- | --- |
| De site bestaat niet of is geen Laravel Go-site | `not_found` - "`<site>` is not a Laravel Go site". |
| `on` terwijl een ander proces van de site al op zijn poort wacht | `invalid_path` - "proces `<name>` wacht al op poort `<port>`; verwijder het of geef het weer de naam laravel-go". |
| Een ongeldige sitenaam | Gebruiksfout (exitcode `2`), voordat de daemon wordt benaderd. |
| `new` met een naam die niet met een letter begint, of andere tekens gebruikt dan letters, cijfers en `-` | Gebruiksfout (exitcode `2`), voordat de daemon wordt benaderd: "Laravel Go app names must start with a letter ...". |
| `new` terwijl Go ontbreekt | "Go is niet geïnstalleerd. Laravel Go heeft Go 1.27 of nieuwer nodig: klik op Go installeren in Nieuwe site of op de Go-kaart in Tools, of voer `yerd install tool go` uit." |
| `new` met Go ouder dan 1.27 | "Go `<version>` geïnstalleerd, 1.27 of nieuwer is nodig: ..." met een verwijzing naar Go bijwerken (de Go van Yerd) of Go installeren (je eigen Go) en `yerd install tool go`. Een onbekende Go-versie of een onleesbare `PATH` van de loginshell wordt op dezelfde manier geweigerd. |
| `new` met een Laravel CLI ouder dan 0.5.0 | "Laravel CLI `<version>` geïnstalleerd, 0.5.0 of nieuwer is nodig voor Laravel Go: klik op Laravel CLI bijwerken in Nieuwe site, of voer `yerd install tool laravel-cli` uit (of gebruik Bijwerken op de Laravel CLI-rij in Tools van Yerd zodra daar een update verschijnt)." |
| `new` met `postgres`/`mysql` terwijl er al een database met de naam van de site bestaat | De databasefout; er wordt niets gemaakt. |
| `new` met een naam die een site al gebruikt, of een doelmap die niet leeg is | "er bestaat al een site met de naam ..." of "... bestaat al en is niet leeg". |

## Zie ook {#see-also}

- [Gids over Laravel Go](../../guide/laravel-go) - detectie, de poort, Go 1.27 en `APP_URL`.
- [Processen](./processes) - `yerd processes logs <SITE> laravel-go` voor de build-uitvoer.
- [Tools](./tooling) - `yerd install tool go` en `yerd install tool laravel-cli`.
- [Configuratiebestand](../configuration#laravel-go) - de tabel `[laravel_go]`.
