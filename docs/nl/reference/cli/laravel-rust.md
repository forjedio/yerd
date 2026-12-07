# Laravel Rust {#laravel-rust}

`yerd laravel-rust` maakt [Laravel Rust](../../guide/laravel-rust)-sites aan en
bepaalt hoe Yerd ze serveert: of Yerd de devserver van de app voor je draait, en
hoe de poort en de opzet van de site eruitzien. Yerd draait hem standaard voor elke
gedetecteerde site, dus `off` heb je alleen nodig als je de app zelf wilt draaien.

## Synopsis {#synopsis}

```sh
yerd laravel-rust new <NAME> [--path DIR] [--database sqlite|postgres|mysql] [--secure]
yerd laravel-rust on <SITE>
yerd laravel-rust off <SITE>
yerd laravel-rust status <SITE>
```

| Commando | Beschrijving |
| --- | --- |
| `yerd laravel-rust new <NAME>` | Een nieuwe Laravel Rust-app maken met de officiële Laravel CLI en die serveren. Zie [Een site maken](#create-a-site). |
| `yerd laravel-rust on <SITE>` | Het `laravel-rust`-proces van de site terugzetten. Dat voert bij het eerste verzoek in de sitemap `npm install` uit als `node_modules` ontbreekt, en daarna `SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev`. Brengt ook een actieve `APP_URL=` in de `.env` van de site in lijn. |
| `yerd laravel-rust off <SITE>` | Het `laravel-rust`-proces verwijderen (en stoppen) en het uitgeschakeld houden bij nieuwe scans en herstarts. Daarna draai je de app zelf. |
| `yerd laravel-rust status <SITE>` | De poort van de site tonen, of Yerd de app draait, het handmatige commando, en een waarschuwing als `src/app.rs` geen aanroep van `trust_proxies` bevat. |

`on` vervangt een bestaand `laravel-rust`-proces door een met de huidige poort,
dus door het opnieuw uit te voeren herstel je een definitie waarvan de poort met
de hand is aangepast. `off` op een site zonder het proces slaagt en verandert niets.

```sh
$ yerd laravel-rust status my-app
my-app: Laravel Rust app on 127.0.0.1:8100
Yerd does not run it. Start it in the site folder with:
  SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev
or let Yerd run it: yerd laravel-rust on my-app

warning: src/app.rs has no trust_proxies call, so the app will not trust Yerd's X-Forwarded-* headers (HTTPS and host). Add:
  middleware.trust_proxies(["127.0.0.1", "::1"]);
```

`--json` toont het antwoord van de daemon: `on` en `off` antwoorden `{"type":"ok"}`,
en `status` antwoordt

```json
{
  "type": "laravel_rust_status",
  "status": {
    "site": "my-app",
    "port": 8100,
    "managed": false,
    "manual_command": "SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev",
    "trust_proxies_hint": "middleware.trust_proxies([\"127.0.0.1\", \"::1\"]);"
  }
}
```

`trust_proxies_hint` ontbreekt als `src/app.rs` `trust_proxies` aanroept of niet
gelezen kan worden.

## Een site maken {#create-a-site}

`yerd laravel-rust new <NAME>` voert `laravel new <NAME> --rust` uit in de doelmap,
koppelt de app aan de gekozen database, voert `laravel migrate` uit en registreert
de site. Het log van de job wordt tijdens het uitvoeren getoond. `<NAME>` is de
naam van de app en de site: een letter, gevolgd door letters, cijfers of `-`; de
naam wordt omgezet naar kleine letters, dus `Blog` maakt `blog`. De build- en
migratiestap krijgen elk maximaal een uur.

| Optie | Standaard | Beschrijving |
| --- | --- | --- |
| `--path <DIR>` | de huidige map | De map waarin het project wordt gemaakt. Een geparkeerde map serveert het automatisch; elke andere map koppelt het. |
| `--database <DB>` | `sqlite` | `sqlite`, `postgres` of `mysql`. `postgres` en `mysql` installeren en starten zo nodig de service van Yerd en maken een database met de naam van de site. |
| `--secure` | uit | De nieuwe site via HTTPS serveren. |

```sh
$ yerd laravel-rust new storefront --path ~/Sites --database postgres
Creating storefront in /Users/me/Sites
$ laravel new storefront --rust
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
registreert de site toch en stelt `APP_URL` in, houdt de map en database, en het
commando stopt met `0`. Een tweede Ctrl-C stopt het wachten (exit `130`); het
aanmaken gaat in beide gevallen op de achtergrond door.

## Fouten {#errors}

| Situatie | Fout |
| --- | --- |
| De site bestaat niet of is geen Laravel Rust-site | `not_found` - "`<site>` is not a Laravel Rust site". |
| `on` terwijl een ander proces van de site al op zijn poort wacht | `invalid_path` - "proces `<name>` wacht al op poort `<port>`; verwijder het of geef het weer de naam laravel-rust". |
| Een ongeldige sitenaam | Gebruiksfout (exitcode `2`), voordat de daemon wordt benaderd. |
| `new` met een naam die niet met een letter begint, of andere tekens gebruikt dan letters, cijfers en `-` | Gebruiksfout (exitcode `2`), voordat de daemon wordt benaderd: "Laravel Rust app names must start with a letter ...". |
| `new` terwijl Rust ontbreekt of ouder is dan 1.99 | "Laravel Rust heeft Rust 1.99 of nieuwer nodig (gevonden: `<version>`): werk het bij met Bijwerken op de rustup-rij in Tools, of voer `yerd install tool rustup` uit; als je standaard-toolchain vastgezet is, voer daarna `rustup default stable` uit" (of hoe je rustup installeert). |
| `new` terwijl `rustc` aanwezig is maar niet draait (rustup zonder standaard-toolchain, of een vastgezette toolchain die niet is geïnstalleerd) | "rustc draaide niet (`<rustc's message>`): stel de stabiele toolchain in met de rustup-rij in Tools of `yerd install tool rustup`, of installeer de toolchain die genoemd wordt". |
| `new` met `postgres`/`mysql` terwijl er al een database met de naam van de site bestaat | De databasefout; er wordt niets gemaakt. |
| `new` met een naam die een site al gebruikt, of een doelmap die niet leeg is | "er bestaat al een site met de naam ..." of "... bestaat al en is niet leeg". |

## Zie ook {#see-also}

- [Gids over Laravel Rust](../../guide/laravel-rust) - detectie, de poort, rebuilds en `APP_URL`.
- [Processen](./processes) - `yerd processes logs <SITE> laravel-rust` voor de build-uitvoer.
- [Configuratiebestand](../configuration#laravel-rust) - de tabel `[laravel_rust]`.
