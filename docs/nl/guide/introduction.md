# Wat is Yerd? {#what-is-yerd}

Yerd is een snelle, open-source lokale PHP-ontwikkelomgeving die zonder rootrechten draait. Het serveert je projecten op `.test`-domeinen via HTTP en HTTPS, draait per site een andere PHP-versie en beheert alles vanuit één kleine daemon op de achtergrond. Geen Docker, geen `sudo` voor dagelijks werk, geen abonnement.

Heb je [Laravel Herd](https://herd.laravel.com) gebruikt, dan ken je de aantrekkingskracht: je opent `https://my-app.test` en het werkt gewoon - de juiste PHP-versie, een vertrouwd certificaat, geen gedoe. Yerd doet hetzelfde, op macOS en Linux, en is volledig open-source.

<ThemedImage light="/images/overview-light.webp" dark="/images/overview-dark.webp" alt="Het Overzicht-dashboard van de Yerd-desktop-app" />

## Waarom Yerd? {#why-yerd}

Lokaal PHP op de traditionele manier opzetten betekent een webserver, een DNS-tool, een certificaatworkflow en een manier om PHP-versies te jongleren aan elkaar knopen. Docker verbergt die bedrading, maar ruilt die in voor image-pulls en een VM waar je niet om vroeg. Yerd geeft je hetzelfde resultaat met gewone, native processen:

- **Sites zonder configuratie.** Zet een project in een geparkeerde map en het staat direct live op `<name>.test` - geen configuratiebestanden, geen virtual hosts. [Sites →](./sites)
- **HTTPS dat gewoon werkt.** Yerd geeft op verzoek een vertrouwd certificaat uit voor elke site: een groen slotje, geen browserwaarschuwingen, geen gedoe met `mkcert`. [HTTPS →](./https)
- **Elke PHP-versie, per site.** Installeer zoveel versies als je nodig hebt en wijs elk project de versie toe die het wil. [PHP-versies →](./php-versions)
- **Bewust zonder root.** Na één eenmalige setup draait niets meer als beheerder - de daemon, de CLI en de app draaien allemaal als jou. [Verhoging →](./elevation)
- **Klein en native.** Eén kleine daemon (onder 32 MB), geen containers, geen VM, geen Electron. PHP-builds worden pas gedownload als je erom vraagt.
- **Alles inbegrepen.** Databases, caches en zoeken (MySQL, MariaDB, PostgreSQL, MongoDB, Redis via Valkey, Meilisearch), mail opvangen, live streamen van Laravel-dumps en publiek [delen](./sharing) met één klik via Cloudflare Tunnel zitten ingebouwd - geen losse add-ons.
- **Ook Laravel Rust-apps.** Een [Laravel Rust](./laravel-rust)-project krijgt hetzelfde `.test`-domein en dezelfde HTTPS. Yerd bouwt en draait de eigen server van de app zodra je de site opent, zonder setup. [Laravel Rust →](./laravel-rust) [Laravel Go](./laravel-go)-apps worden op dezelfde manier geserveerd.
- **Diagnosticeert zichzelf.** Ingebouwde health checks laten zien wat er mis is en repareren de veilige problemen voor je. [Diagnose →](./diagnostics)

## Eén tool, twee manieren om hem te bedienen {#one-tool-two-ways-to-drive-it}

Onder de motorkap is Yerd één daemon op de achtergrond die alles beheert - je sites, PHP, HTTPS en DNS. Je bedient hem zoals je wilt:

- de **[desktop-app](./desktop-app)** - een native app in de systeembalk (hierboven te zien), of
- de **[`yerd`-opdrachtregel](../reference/cli/)** - volwaardig en volledig scriptbaar.

Beide zijn gewoon clients van dezelfde daemon, dus een wijziging in de een verschijnt direct in de ander - ze kunnen het nooit oneens zijn over wat er draait.

## Hoe het werkt {#how-it-works}

Als je `https://my-app.test` opent:

1. De ingebouwde DNS van Yerd beantwoordt `*.test` met je eigen machine (`127.0.0.1`).
2. De reverse proxy koppelt het adres aan een site en geeft het verzoek door aan de juiste PHP-versie.
3. Voor beveiligde sites serveert hij HTTPS met een certificaat van Yerds eigen lokale certificaatautoriteit - één keer vertrouwd, overal geldig.

Dat is het hele pad, en het zit allemaal in die ene daemon. Benieuwd naar de binnenkant? Bekijk het overzicht van de [architectuur](/developer/architecture).

## Een voorproefje {#a-quick-taste}

```sh
yerd install php 8.5          # grab a PHP version
yerd park ~/Sites             # serve every project in a folder
yerd secure my-app            # turn on trusted HTTPS
# open https://my-app.test - done
```

De gids [Aan de slag](./getting-started) loopt het stap voor stap door vanaf een schone machine.

## Voor wie Yerd is {#who-yerd-is-for}

- **PHP- en Laravel-ontwikkelaars** die `.test`-sites in Herd-stijl en vertrouwde HTTPS willen op macOS of Linux.
- **Iedereen die met meerdere PHP-versies jongleert** en per project een specifieke versie nodig heeft.
- **Mensen die liever geen Docker draaien** voor lokale ontwikkeling en lichte, native processen verkiezen.
- **Open-source-gezinde ontwikkelaars** die een tool willen die ze kunnen lezen, auditen en waaraan ze kunnen bijdragen.

## Volgende stappen {#next-steps}

- [Aan de slag](./getting-started) - installeer Yerd en serveer je eerste site.
- [Functies](./desktop-app) - een rondleiding langs alles wat Yerd kan, scherm voor scherm.
- [Vergelijken](/nl/vs/) - hoe Yerd zich verhoudt tot [Laravel Herd](/nl/vs/laravel-herd), [Lerd](/nl/vs/lerd), [Flock](/nl/vs/flock) en [EnvKit](/nl/vs/envkit).
