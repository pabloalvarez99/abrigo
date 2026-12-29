//! A typical year of hourly weather, as stored in `data/climate/<city>.csv`.

use abrigo_solar::Site;
use core::fmt;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hour {
    pub temp_c: f64,
    pub rh_pct: f64,
    /// At 10 m.
    pub wind_ms: f64,
    /// Where the wind comes from, degrees from north.
    pub wind_dir_deg: f64,
    pub ghi: f64,
    pub dni: f64,
    pub dhi: f64,
    /// Downwelling longwave from the sky, W/m2.
    pub sky_ir: f64,
    pub pressure_pa: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Climate {
    pub site: Site,
    /// 8760 rows; row 0 is 1 January 00:00 UTC.
    pub hours: Vec<Hour>,
    /// Which real year each month was taken from.
    pub months_from: [i32; 12],
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParseError {
    /// 1-based line of the file, 0 when something is missing altogether.
    pub line: usize,
    pub what: &'static str,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "climate file line {}: {}", self.line, self.what)
    }
}

impl std::error::Error for ParseError {}

const HEADER: &str = "temp_c,rh_pct,wind_ms,wind_dir_deg,ghi,dni,dhi,sky_ir,pressure_hpa";

impl Climate {
    /// Three header lines (`site`, `months`, column names) and 8760 rows.
    pub fn parse(csv: &str) -> Result<Climate, ParseError> {
        let fail = |line, what| ParseError { line, what };
        let mut lines = csv.lines().enumerate().map(|(i, l)| (i + 1, l));

        let site_line = lines.next().ok_or(fail(0, "empty file"))?.1;
        let site: Vec<f64> =
            tagged(site_line, "site").ok_or(fail(1, "expected site,lat,lon,elevation"))?;
        let [lat_deg, lon_deg, elevation_m] = site[..] else {
            return Err(fail(1, "expected site,lat,lon,elevation"));
        };
        let month_line = lines.next().ok_or(fail(0, "missing months"))?.1;
        let months: Vec<i32> =
            tagged(month_line, "months").ok_or(fail(2, "expected months,..."))?;
        let months_from = months
            .try_into()
            .map_err(|_| fail(2, "expected 12 years"))?;
        if lines.next().map(|(_, l)| l) != Some(HEADER) {
            return Err(fail(3, "unexpected column names"));
        }

        let mut hours = Vec::with_capacity(8760);
        for (number, line) in lines {
            let mut fields = line.split(',').map(str::parse::<f64>);
            let mut v = [0.0; 9];
            for slot in &mut v {
                *slot = match fields.next() {
                    Some(Ok(x)) if x.is_finite() => x,
                    _ => return Err(fail(number, "expected nine numbers")),
                };
            }
            if fields.next().is_some() {
                return Err(fail(number, "expected nine numbers"));
            }
            hours.push(Hour {
                temp_c: v[0],
                rh_pct: v[1],
                wind_ms: v[2],
                wind_dir_deg: v[3],
                ghi: v[4],
                dni: v[5],
                dhi: v[6],
                sky_ir: v[7],
                pressure_pa: v[8] * 100.0,
            });
        }
        if hours.len() != 8760 {
            return Err(fail(0, "expected 8760 rows"));
        }
        Ok(Climate {
            site: Site {
                lat_deg,
                lon_deg,
                elevation_m,
            },
            hours,
            months_from,
        })
    }

    pub fn to_csv(&self) -> String {
        use fmt::Write;
        let s = self.site;
        let mut out = format!("site,{},{},{}\nmonths", s.lat_deg, s.lon_deg, s.elevation_m);
        for year in self.months_from {
            let _ = write!(out, ",{year}");
        }
        let _ = write!(out, "\n{HEADER}\n");
        for h in &self.hours {
            let _ = writeln!(
                out,
                "{:.1},{:.0},{:.2},{:.0},{:.0},{:.0},{:.0},{:.0},{:.1}",
                h.temp_c,
                h.rh_pct,
                h.wind_ms,
                h.wind_dir_deg,
                h.ghi,
                h.dni,
                h.dhi,
                h.sky_ir,
                h.pressure_pa / 100.0
            );
        }
        out
    }
}

fn tagged<T: std::str::FromStr>(line: &str, tag: &str) -> Option<Vec<T>> {
    let mut fields = line.split(',');
    (fields.next() == Some(tag))
        .then(|| fields.map(|f| f.parse().ok()).collect::<Option<Vec<T>>>())
        .flatten()
}
