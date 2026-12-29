//! Builds `data/climate/<city>.csv` from the raw files of `scripts/fetch-climate.sh`.
//! Usage: cargo run --release -p abrigo-catalog --example build_climate -- RAW_DIR OUT_DIR

use abrigo_catalog::typical::{Year, typical_year};
use abrigo_catalog::{CITIES, Climate, Hour};
use abrigo_solar::Site;
use libm::{log, pow};
use std::error::Error;

/// Downwelling longwave from screen-level weather: Clark & Allen (1978) clear
/// sky with the cloud factor, as in the EnergyPlus Engineering Reference,
/// "Sky radiation modeling". An estimate, not a measurement.
fn sky_ir(temp_c: f64, dew_c: f64, cloud_pct: f64) -> f64 {
    let n = cloud_pct / 10.0;
    let clear = 0.787 + 0.764 * log((dew_c + 273.15) / 273.15);
    let cloudy = 1.0 + 0.0224 * n - 0.0035 * n * n + 0.000_28 * n * n * n;
    clear * cloudy * 5.6697e-8 * pow(temp_c + 273.15, 4.0)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [raw, out] = &args[..] else {
        return Err("usage: build_climate RAW_DIR OUT_DIR".into());
    };
    for city in CITIES {
        let text = std::fs::read_to_string(format!("{raw}/{}.csv", city.slug))?;
        let elevation_m: f64 = text
            .lines()
            .nth(1)
            .and_then(|l| l.split(',').nth(2))
            .ok_or("missing elevation")?
            .parse()?;
        let mut years: Vec<Year> = Vec::new();
        for line in text.lines().skip_while(|l| !l.starts_with("time,")).skip(1) {
            let mut fields = line.split(',');
            let time = fields.next().ok_or("missing time")?;
            let v: Vec<f64> = fields.map(str::parse).collect::<Result<_, _>>()?;
            let [
                temp_c,
                rh_pct,
                dew,
                wind_ms,
                wind_dir_deg,
                hpa,
                cloud,
                ghi,
                dni,
                dhi,
            ] = v[..]
            else {
                return Err(format!("{}: unexpected columns at {time}", city.slug).into());
            };
            if time.get(5..10) == Some("02-29") {
                continue;
            }
            let year: i32 = time.get(..4).ok_or("bad time")?.parse()?;
            if years.last().is_none_or(|y| y.year != year) {
                years.push(Year {
                    year,
                    hours: Vec::with_capacity(8760),
                });
            }
            years.last_mut().ok_or("no year")?.hours.push(Hour {
                temp_c,
                rh_pct,
                wind_ms,
                wind_dir_deg,
                ghi,
                dni,
                dhi,
                sky_ir: sky_ir(temp_c, dew, cloud),
                pressure_pa: hpa * 100.0,
            });
        }
        let (months_from, hours) = typical_year(&years);
        let climate = Climate {
            site: Site {
                lat_deg: city.lat_deg,
                lon_deg: city.lon_deg,
                elevation_m,
            },
            hours,
            months_from,
        };
        std::fs::write(format!("{out}/{}.csv", city.slug), climate.to_csv())?;
        println!(
            "{}: {} years, months from {months_from:?}",
            city.slug,
            years.len()
        );
    }
    Ok(())
}
