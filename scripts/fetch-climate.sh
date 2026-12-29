#!/usr/bin/env bash
# Downloads the raw ERA5 hourly series (via Open-Meteo) used to build the typical years.
# Cached: a city already on disk is not requested again. Usage: fetch-climate.sh RAW_DIR
set -euo pipefail
raw=${1:?usage: fetch-climate.sh RAW_DIR}
mkdir -p "$raw"
vars=temperature_2m,relative_humidity_2m,dew_point_2m,wind_speed_10m,wind_direction_10m,surface_pressure,cloud_cover,shortwave_radiation_instant,direct_normal_irradiance_instant,diffuse_radiation_instant
while read -r slug lat lon; do
  out=$raw/$slug.csv
  [ -s "$out" ] && continue
  url="https://archive-api.open-meteo.com/v1/archive?latitude=$lat&longitude=$lon&start_date=2015-01-01&end_date=2024-12-31&hourly=$vars&wind_speed_unit=ms&timezone=GMT&format=csv"
  curl -sS --fail -m 300 -o "$out.part" "$url"
  mv "$out.part" "$out"
  date -u +%F >"$raw/$slug.fetched"
  sleep 20 # stay well under the free tier's rate limit
done <<'CITIES'
santiago -33.450 -70.660
concepcion -36.827 -73.050
temuco -38.739 -72.598
puerto-montt -41.469 -72.942
coyhaique -45.571 -72.068
CITIES
