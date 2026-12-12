# Taal {#language}

`yerd language` toont of wijzigt de taal van de interface. Eén instelling, door
de daemon opgeslagen in [`yerd.toml`](../configuration#language), bepaalt de taal
van de `yerd`-CLI, de desktop-app (vensters, tray en menu's) en de eigen
berichten van de daemon.

## Commando's {#commands}

| Commando | Beschrijving |
| --- | --- |
| `yerd language` | De huidige taal printen. Werkt ook als de daemon gestopt is. |
| `yerd language <en\|fr\|es\|nl\|de\|zh>` | Overschakelen naar Engels, Frans, Spaans, Nederlands, Duits of vereenvoudigd Chinees. De daemon moet draaien. |

Beide accepteren `--json`, dat `{"language":"fr"}` print.

## Voorbeelden {#examples}

```sh
yerd language          # Language: English (en)
yerd language fr       # Langue définie sur Français (fr).
yerd language es       # Idioma cambiado a Español (es).
yerd language nl       # Taal ingesteld op Nederlands (nl).
yerd language de       # Sprache auf Deutsch (de) gesetzt.
yerd language zh       # 已将语言设为简体中文（zh）。
```

De bevestiging wordt in de nieuwe taal geprint. De desktop-app volgt binnen een
paar seconden; het volgende `yerd`-commando gebruikt de nieuwe taal meteen.

## Hoe de taal wordt gekozen {#how-the-language-is-chosen}

- **Opgeslagen taal.** De instelling `language` in `yerd.toml` heeft voorrang.
- **Automatische herkenning.** Bij de eerste start slaat de daemon de
  systeemtaal op als Yerd die ondersteunt. Zo kiest Yerd bij `fr_CA` voor
  Frans. Op macOS gebruikt Yerd de systeemtaal als je shell `LANG=C` of
  `LC_ALL=C` instelt.
- **Chinese locales.** Een expliciet schrift heeft voorrang op de regio.
  `Hans` kiest vereenvoudigd Chinees (zelfs bij `zh-Hans-TW`) en `Hant` staat
  voor traditioneel Chinees (zelfs bij `zh-Hant-CN`). Als het schrift
  ontbreekt, kiest Yerd alleen bij `zh`, `zh-CN` (ook `zh_CN.UTF-8`), `zh-SG`
  en `zh-MY` voor vereenvoudigd Chinees. Bij traditioneel Chinees (ook
  `zh-TW`, `zh-HK` en `zh-MO`) en andere niet-ondersteunde locales gebruikt
  Yerd Engels en blijft `language` leeg, zodat Yerd bij een latere start een
  ondersteunde taal kan overnemen.
- **Upgraden vanaf een release zonder talen:** Yerd blijft in het Engels.
  Wijzig de taal met `yerd language` of in Instellingen.
- **Commando's met verhoogde rechten** (`sudo yerd …`, `pkexec yerd …`) lezen de
  instelling van de gebruiker die ze aanroept, niet die van root.

Je kunt de taal ook wijzigen in de desktop-app onder **Instellingen › Weergave
› Taal**, of op het eerste scherm van de onboarding bij de eerste
start, voordat de daemon draait (de keuze wordt opgeslagen zodra hij start).

## Wat Engels blijft {#what-stays-english}

Vertaalde tekst is voor mensen, dus alles wat een script zou kunnen parsen blijft
zoals het is: `--json`-uitvoer, foutcodes (`code`), namen van MCP-tools,
logbestanden, de prefixen `warning:` / `failed:` / `error:` in de uitvoer van
jobs, en de kolomkoppen en statuswaarden van tabgescheiden lijsten zoals
`yerd sites` en `yerd services` (vrije-tekstnotities in die lijsten worden wel
vertaald). Uitvoer van andere tools die Yerd draait (Composer, npm, PHP,
cloudflared, …) wordt niet vertaald, en technische oorzaken die in een bericht
worden geciteerd (zoals een OS-fout) blijven Engels. De eigen beschrijvingen van
`--help`-flags van `clap`, de labels `[possible values: …]` en fouten bij het
parsen van argumenten blijven ook Engels.
