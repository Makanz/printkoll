# printkoll

Kommando­radsverktyg i Rust för att analysera STL-filer och räkna ut volym,
yta, passform mot ett munstycke samt uppskattad vikt och utskriftspris.
Endast Rust **std** används — inga externa crates, bygget fungerar offline.

## Ladda ner

Färdigbyggda binärer för Linux x86_64, macOS arm64/Intel och Windows finns
under [Releases](https://github.com/Makanz/printkoll/releases).

```sh
printkoll --version
printkoll --help   # eller -h
```

## Bygg

```sh
cargo build --release
```

Ger `target/release/printkoll`.

## Användning

```sh
printkoll <fil.stl|katalog> [<fil.stl|katalog> ...] [--nozzle main|aux] \
  [--infill N] [--density G] [--price K] [--flow F] [--layer H] [--power W] \
  [--elpris P] [--warmup S] [--layer-overhead S] [--markup M] [--json]
```

`--help` / `-h` skriver användningen till stdout och avslutar med exit 0.

### Svepläge

Med flera argument, eller när ett argument är en katalog, körs ett svep:

- Flera filer (`printkoll a.stl b.stl`) ger en tabell.
- En katalog (`printkoll <katalog>`) expanderas till alla `.stl` direkt i
  katalogen (ej rekursivt, skiftlägesokänslig ändelse), sorterade alfabetiskt.
- Blandat: filer i angiven ordning, kataloger expanderas där de står.
- **Exakt ett filargument** (och inget katalogargument) ger den oförändrade
  singelutskriften.
- Alla flaggor gäller för varje fil i svepet.

Tabellen på stdout har kolumnerna
`Fil  Volym cm³  Vikt g  Tid  El kr  Total kr  Passar`, en rad per fil och
ingen sammanfattningsrad. `Passar` räknas oberoende av `--nozzle`: `main` om
bbox ryms i 256×256×260, annars `aux` om den ryms i 235.5×256×256, annars `nej`.

Vid `--json` skrivs en array med ett objekt per fil, samma nycklar som
singelkörningen plus `"file"` (basename) först.

### JSON

`--json` skriver ett objekt per analys (array i svepläge). Utöver
kostnads- och tidsfälten finns:

- `"exceeded"` – lista över axlar som överskrider valt munstycke. Tom `[]` när
  delen får plats. Varje post har formen
  `{"axis":"x|y|z","dim_mm":<tal>,"limit_mm":<tal>}`, där `dim_mm` är bbox-måttet
  och `limit_mm` munstyckets gräns på samma axel.
- `"placement"` – `main`, `aux` eller `nej`, samma värde som sveptabellens
  `Passar`-kolumn. Räknas oberoende av `--nozzle`: `main` om bbox ryms i
  256×256×260, annars `aux` om den ryms i 235.5×256×256, annars `nej`.

```json
{"type":"binary","triangles":28,"bbox_mm":[60.00,40.00,25.00],"volume_cm3":16.09,"area_cm2":138.86,"nozzle":"main","fits":true,"exceeded":[],"placement":"main","weight_est_g":4.02,"weight_solid_g":20.11,"price_sek":1.21,"layers":125,"print_seconds":872,"energy_kwh":0.024,"el_cost_sek":0.07,"material_cost_sek":1.21,"markup_pct":0,"total_sek":1.28}
```

En fil som inte går att läsa eller parsa hoppas över: felet skrivs som
`printkoll: <fil>: <fel>` på stderr och övriga filer fortsätter. Exit-koden blir
1 om minst en fil föll (tabellen skrivs ändå), annars 0. En katalog utan `.stl`
ger fel på stderr och exit 1.

| Flagga           | Standard | Beskrivning                              |
|------------------|----------|------------------------------------------|
| `--nozzle`       | `main`   | Munstycke: `main` 256×256×260 mm, `aux` 235.5×256×256 mm |
| `--infill`       | `20`     | Infill i procent (0–100)                 |
| `--density`      | `1.25`   | Materialdensitet i g/cm³                 |
| `--price`        | `0.30`   | Pris i kr/g                              |
| `--flow`         | `10.0`   | Effektiv deponeringshastighet i mm³/s (> 0) |
| `--layer`        | `0.2`    | Lagerhöjd i mm (> 0)                     |
| `--power`        | `100`    | Printereffekt i W (>= 0)                 |
| `--elpris`       | `2.83`   | Elpris i kr/kWh (>= 0)                   |
| `--warmup`       | `300`    | Uppvärmningstid i s (>= 0)               |
| `--layer-overhead` | `2.0`  | Fast tid per lager i s (>= 0)            |
| `--markup`       | `0`      | Påslag i procent (0–100)                 |
| `--json`         | av       | Maskinläsbar JSON på stdout i stället för text |

Ogiltigt värde eller okänd flagga ger exit-kod 1 med fel på stderr.

## Beräkningsmodell

Tid, energi och totalpris är en **uppskattning**, inte en exakt slicer-simulering:

- `layers = ceil(höjd_mm / lagerhöjd)` (höjden är z-axeln)
- `plast_mm3 = volym_cm3 · 1000 · infill/100`
- `print_seconds = plast_mm3 / flöde + lager · tid_per_lager + uppvärmning`
- `energi_kWh = effekt/1000 · print_seconds/3600`
- `elkostnad = energi_kWh · elpris`
- `materialkostnad = vikt_est_g · pris`
- `totalpris = (materialkostnad + elkostnad) · (1 + påslag/100)`

Modellen räknar bara volym/flöde, fast tid per lager och uppvärmning. Den tar
**inte** hänsyn till perimeters, resor eller stöd. Alla beräkningar görs på
oavrundade värden; avrundning sker först vid utskrift.

Standardvärdet `2.83` kr/kWh är en rimlig svensk totalkostnad 2026 (elhandel + elnät). Justera med `--elpris`.

Exempel:

```sh
./target/release/printkoll provbok-60x40x25.stl
./target/release/printkoll provbok-60x40x25.stl --nozzle aux --infill 30 --json
```

Verktyget autodetekterar binär eller ASCII STL. Vid läsfel eller ostödbar
fil skrivs ett felmeddelande på stderr och exit-koden blir 1. En del som inte
får plats rapporteras som `får INTE plats`, men exit-koden är fortfarande 0
eftersom analysen lyckades.

## Tester

```sh
cargo test
```
