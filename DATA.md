# Data

## Files

Every data file in the repository, or fetched by it. `THIRD_PARTY.md` copies the table below.

| File | Origin | Date | Licence | Redistribution | Required attribution |
|---|---|---|---|---|---|
| `data/climate/*.csv` | Open-Meteo historical weather API (ERA5, ERA5-Land), years 2015-2024 | fetched 2026-12-28 | CC BY 4.0 | Allowed | "Weather data by Open-Meteo.com (ERA5, Copernicus), CC BY 4.0" |
| `crates/solar/tests/pvlib_reference.csv`, `pvlib_pv.csv` | Outputs of pvlib 0.16.2 on random inputs (`scripts/solar_reference.py`, `scripts/pv_reference.py`) | 2026-12-28 | pvlib is BSD-3-Clause; no pvlib code is included | Allowed | None |
| `docs/scale.csv` | Measured here by `scripts/scale.sh` | 2026-12-28 | MIT, as the code | Allowed | None |
| `data/census/heating.csv` | INE, Censo 2024 microdata (published 4-12-2025), counted by `scripts/census.py` from the copy at [huggingface.co/datasets/diegocaro/censo2024](https://huggingface.co/datasets/diegocaro/censo2024); national totals checked against INE tables V2.4 and H1.4 | 2026-12-29 | [INE terms of use and open data licence](https://www.ine.gob.cl/terminos-de-uso-y-licencia-de-datos-abiertos): [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) | Allowed under the same licence, with the credit and saying that it was modified. Only counts per comuna; no record of any home or person | "Fuente: INE, Censo de Población y Vivienda 2024" |
| `docs/horizon.csv` | Measured here by `tools/horizon` from Copernicus DEM GLO-30 (public S3 bucket; tiles are cached outside the repository) | 2026-12-29 | [Copernicus WorldDEM-30 licence](https://documentation.dataspace.copernicus.eu/APIs/SentinelHub/Data/DEM/resources/license/License-COPDEM-30.pdf) | Allowed with the notices | Both notices below |
| `crates/terreno/**/tests/data` | Test rasters of the vendored `terreno` library; see `crates/terreno/DATA.md` | 2026-12-28 | As listed there | As listed there | As listed there |
| `.cache/DRYCOLD.mos` (not committed) | BESTEST weather year as converted by the [Modelica Buildings Library](https://github.com/lbl-srg/modelica-buildings), fetched by `scripts/fetch-bestest.sh` | pinned by SHA-256 | [Modified BSD](https://github.com/lbl-srg/modelica-buildings/blob/master/Buildings/legal.html) | Allowed with the notice; we only download it | Library copyright notice, if redistributed |
| Figures typed into `crates/catalog/src` and tests | Official surveys, tariffs, price lists and reports, listed below | read 2026-12-28 | The publishers state no open licence | Only individual figures, cited; no file or page is copied | Name the source next to the figure |
| `.cache/DENVER-TMY3.mos` (not committed) | Denver TMY3 weather as converted by the [Modelica Buildings Library](https://github.com/lbl-srg/modelica-buildings), fetched by `scripts/fetch-bestest.sh` | pinned by SHA-256 | [Modified BSD](https://github.com/lbl-srg/modelica-buildings/blob/master/Buildings/legal.html) | Allowed with the notice; we only download it | Library copyright notice, if redistributed |
| BESTEST acceptance ranges in `crates/thermal/tests/bestest.rs` | NREL/TP-472-6231 (1995) | 1995 | U.S. Department of Energy report | Figures, cited | Name the report |

The page loads only the climate files. No personal data is collected or shipped.

## Weather: `data/climate/<city>.csv`

A typical year per city, built from ten real years (2015-2024).

| | |
|---|---|
| Source | [Open-Meteo historical weather API](https://open-meteo.com/en/docs/historical-weather-api), ERA5 / ERA5-Land reanalysis |
| Fetched | 2026-12-28, `scripts/fetch-climate.sh` |
| Licence | Data under [CC BY 4.0](https://open-meteo.com/en/licence); contains modified Copernicus Climate Change Service information |
| Redistribution | Allowed with attribution |
| Built with | `cargo run --release -p abrigo-catalog --example build_climate -- RAW_DIR data/climate` |

Attribution to show wherever the data is used: "Weather data by Open-Meteo.com (ERA5, Copernicus), CC BY 4.0".

What it is and is not:

- Reanalysis on a grid of roughly 10-25 km, not a station in your street.
- Each month is a whole real month, chosen by the Finkelstein-Schafer statistic; months are joined without smoothing.
- Sky longwave radiation is not in the source. It is estimated from temperature, dew point and cloud cover (Clark & Allen).
- Global, direct and diffuse radiation close against our own sun position within 0.2 % (`crates/catalog/tests/climate.rs`).

PVGIS was the first choice and was offline until 2027-01-04.

## Prices, houses and costs (read 2026-12-28)

Figures are typed into `crates/catalog/src` with their source and an `assumed` flag. No raw page or file of these sources is redistributed.

| What | Source | Measured or assumed |
|---|---|---|
| Paraffin, CLP/L per city | [CNE Bencina en Línea](https://www.bencinaenlinea.cl/), median of stations, December 2026 | Published |
| LPG 15 kg cylinder | Distributor prices reported to CNE, national average, via [ValorHoy](https://valorhoy.cl/gas-licuado) | Published (secondary) |
| Electricity | BT1 tariffs of November-December 2026 via [indicadores.cl](https://indicadores.cl/precio-kwh/); Concepción uses Coronel | Published (secondary) |
| Firewood, pellet, charcoal | [SERNAC surveys](https://www.sernac.cl/portal/604/w3-propertyvalue-7725.html) and estimates | Assumed |
| Reference house areas, heater use by zone | [CDT/In-Data 2019](https://www.energia.gob.cl/sites/default/files/documentos/informe_final_caracterizacion_residencial_2018.pdf), p. 296 and table 61 | Published; layers and width assumed |
| Semi-detached house | Same report, "tipología 5" (p. 300): floor and window areas, outside wall | Areas published; shape, layers and air leakage assumed |
| Flat (east, west, south) | Same report, "tipología 7" (p. 302) | Areas published; orientation chosen by the person; slabs, shape and air leakage assumed. No north-facing flat: without shade or open windows the model holds it at 25 C on a winter night, which we do not believe |
| Wood stove kinds: efficiency and share by city (`stoves.rs`) | CDT/In-Data 2019 p. 281; MMA draft DS 39; city inventories and surveys listed in `docs/STOVES.md` | Shares as published; which kinds count as open is assumed |
| Concrete flat | CDT/In-Data 2019: "tipología 8" (p. 303); concrete wall U 3.8 (p. 275) | Areas published; leakage and shared sides assumed |
| Two-storey and extended houses | CDT/In-Data 2019: "tipología 2" (p. 297); wall types p. 275 | Areas published; shape, leakage and which side is extended assumed |
| Adobe house | U 1.4 W/m²K for uninsulated adobe: CDT/In-Data 2019, p. 275. Conductivity 1.10 W/mK: [Catálogo de Elementos Constructivos del CTE](https://www.codigotecnico.org/pdf/Programas/CEC/CAT-EC-v06.3_marzo_10.pdf) (Spain), read 29-12-2026 | Published; thickness (the one that gives that U), heat capacity and air leakage assumed |
| Thermal subsidy (`crates/catalog/src/subsidies.rs`) | [MINVU Res. Exenta 1048, 14-07-2026](https://www.minvu.gob.cl/wp-content/uploads/2026/07/Publicacion-D.O-Res.-Exta.-N%C2%B01048-Llamado-Cap-4-DS27_2026.pdf), Diario Oficial of 25-07-2026, read 29-12-2026 | Official; the 2026 call is closed |
| Air leakage (n50 11.8 brick, 24.6 timber) | UBB / DECON UC, quoted in [this UC study](https://madera.uc.cl/images/recursos/estudio-guia-de-recomendaciones-para-hermeticidad-al-paso-del-aire.pdf) | Published mean; range assumed |
| Improvement costs | [MINVU DS27 unit prices](https://www.minvu.gob.cl/wp-content/uploads/2025/03/TABLA-DE-PRECIOS-REFERENCIALES-DS-27-REGION-METROPOLITANA.pdf), [Jobbing](https://www.jobbing.cl/precios/aislar-termicamente-casa-precio) | Ranges; some assumed |
| UF 41,654.38 CLP | mindicador.cl, 2026-12-28 | Published (secondary) |

Thermal limits for new houses (art. 4.1.10 OGUC, in force since 2025-11-28), roof / wall / raised floor in W/m2K, from the [MINVU presentation](https://www.minvu.gob.cl/wp-content/uploads/2025/11/Actualizacion-RT_DITEC.pdf): Santiago (D) 0.38 / 0.80 / 0.60, Concepción (E) 0.33 / 0.60 / 0.60, Temuco (F) 0.28 / 0.45 / 0.50, Puerto Montt (G) 0.28 / 0.40 / 0.39, Coyhaique (I) 0.25 / 0.35 / 0.32.

## Building footprints (not used yet)

No OpenStreetMap data is in this repository or on the page. If footprints are used for neighbours' shadows, OSM is under the [ODbL](https://www.openstreetmap.org/copyright):

- show "© OpenStreetMap contributors" with a link to that page wherever the data is used;
- any altered or derived database we distribute (for example a file of pre-cut footprints) must be offered under ODbL too, apart from the MIT code;
- fetching footprints sends the person's approximate location to a server, which the promise "your location stays on the phone" forbids. They would have to be downloaded by whole comuna, or not at all.

## Test references

`crates/solar/tests/pvlib_*.csv` are outputs of pvlib 0.16.2 (BSD-3-Clause) on random inputs, written by `scripts/solar_reference.py` and `scripts/pv_reference.py`. No pvlib code is included.

## Surveyed heating energy

CDT/In-Data 2019, table 75, counts energy per appliance type, main or secondary, so a home with two fuels appears twice (in ZT3, Santiago, the shares add up to 135 %). `Measured` carries both the usual heater's own figure and the zone's mean for a whole heating home, the sum of share × energy. The simulated home does everything with one heater and should fall between them:

| City (zone) | Model / that heater | Model / whole home |
|---|---|---|
| Santiago (ZT3) | 1.52 | 0.87 |
| Concepción (ZT4) | 1.35 | 1.91 |
| Temuco (ZT5) | 1.06 | 1.15 |
| Puerto Montt (ZT6) | 0.81 | 0.88 |
| Coyhaique (ZT7) | 1.43 | 1.00 |

Reproduce with `cargo test -p abrigo-thermal --release --test real_data -- --nocapture`. Limits: the survey does not publish homes that use a single appliance; its homes include flats and all sizes, the model is one detached house; the ZT7 mean is dominated by gas-network homes in Magallanes, which Coyhaique does not have. Wood burns in each city's mix of stoves (`docs/STOVES.md`). Concepción is far above and unexplained.

## Terrain skyline (`docs/horizon.csv`)

Notices required by article 6 of the Copernicus DEM licence:

> produced using Copernicus WorldDEM-30 © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018 provided under COPERNICUS by the European Union and ESA; all rights reserved

> The organisations in charge of the Copernicus programme by law or by delegation do not incur any liability for any use of the Copernicus WorldDEM-30

The table gives, for nine points within 7 km of each city centre, the skyline towards NE, N and NW and the share of June-August beam radiation the terrain takes from a north wall and a flat roof. Regenerate with `cargo run --release --manifest-path tools/horizon/Cargo.toml -- DEM_CACHE_DIR > docs/horizon.csv` (about 140 MB of downloads).

What it says: at most city points the terrain takes under 5 % of a north wall's winter beam, but in the foothills it can take much more (40 % at one point in Coyhaique, against 1 % at its centre). The skyline changes within a few kilometres, so one value per city would be wrong, and the page applies none. Neighbouring buildings and trees are not measured; GLO-30 is a surface model, so roofs and canopy around a point can raise its skyline.
