# Data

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

## Test references

`crates/solar/tests/pvlib_reference.csv` is output of pvlib 0.16.2 (BSD-3-Clause) on random inputs, written by `scripts/solar_reference.py`. No pvlib code is included.
