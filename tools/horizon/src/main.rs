//! For each city, the terrain skyline at its centre and at eight points 5 km
//! around, from Copernicus GLO-30, and the winter sun it takes away.
//!
//! Points: 0 centre, then E, NE, N, NW, W, SW, S, SE. The result is committed
//! as `docs/horizon.csv`.
//!
//! `cargo run --release --manifest-path tools/horizon/Cargo.toml -- DEM_CACHE`

use abrigo_catalog::{CITIES, City, Climate};
use abrigo_solar::{Horizon, Plane, Utc, perez, sun_position, terrain_elevation};
use std::{f64::consts::PI, path::Path};
use terreno_cog::{Cached, Cog, HttpSource};
use terreno_height::{Grid, LocalPlane, glo30_tile};

const NEAR_M: f64 = 6_000.0;
const FAR_M: f64 = 60_000.0;
/// Directions the skyline is sampled in.
const DIRECTIONS: usize = 180;

type Tile = Cog<Cached<HttpSource>>;

struct Heights {
    grid: Grid,
    cells: Vec<f32>,
}

impl Heights {
    fn load(plane: LocalPlane, half: f64, dx: f64, tiles: &[Tile]) -> Self {
        let n = (2.0 * half / dx) as usize;
        let grid = Grid {
            plane,
            x0: -half,
            y0: -half,
            dx,
            nx: n,
            ny: n,
        };
        let cells = grid.average(tiles).expect("elevation read");
        Self { grid, cells }
    }

    /// Metres above sea level; the sea, which has no tiles, is zero.
    fn at(&self, x: f64, y: f64) -> Option<f64> {
        let i = ((x - self.grid.x0) / self.grid.dx).floor();
        let j = ((y - self.grid.y0) / self.grid.dx).floor();
        if i < 0.0 || j < 0.0 || i as usize >= self.grid.nx || j as usize >= self.grid.ny {
            return None;
        }
        let v = f64::from(self.cells[j as usize * self.grid.nx + i as usize]);
        Some(if v.is_finite() { v } else { 0.0 })
    }
}

fn tiles(plane: LocalPlane, cache: &Path) -> Vec<Tile> {
    let (west, south) = plane.inverse(-FAR_M, -FAR_M);
    let (east, north) = plane.inverse(FAR_M, FAR_M);
    let mut out = Vec::new();
    for lat in south.floor() as i32..=north.floor() as i32 {
        for lon in west.floor() as i32..=east.floor() as i32 {
            let (name, url) = glo30_tile(f64::from(lon) + 0.5, f64::from(lat) + 0.5);
            let source = Cached::new(HttpSource::new(url).expect("url"), cache.join(&name));
            match Cog::open(source) {
                Ok(cog) => out.push(cog),
                Err(e) => eprintln!("no tile {name} (open sea?): {e}"),
            }
        }
    }
    out
}

/// Winter (June to August) beam energy on a plane, kWh/m2, with and without the
/// skyline.
fn winter_beam(climate: &Climate, horizon: &Horizon, plane: Plane) -> (f64, f64) {
    let (mut open, mut seen) = (0.0, 0.0);
    // Rows of the typical year from 1 June to 31 August.
    for row in 151 * 24..243 * 24 {
        let h = climate.hours[row];
        let day = row / 24 - 151;
        let (month, day) = match day {
            0..30 => (6, day + 1),
            30..61 => (7, day - 29),
            _ => (8, day - 60),
        };
        // Radiation is the mean of the hour before the row's time.
        let hour = ((row % 24) as f64 + 23.5) % 24.0;
        let t = Utc {
            year: climate.months_from[month - 1],
            month: month as u8,
            day: day as u8,
            hour,
        };
        let sun = sun_position(climate.site, t);
        let irradiance = abrigo_solar::Irradiance {
            ghi: h.ghi,
            dni: h.dni,
            dhi: h.dhi,
        };
        let on = perez(sun, irradiance, plane, 0.2);
        open += on.beam / 1000.0;
        seen += horizon.shade(on, sun, plane).beam / 1000.0;
    }
    (open, seen)
}

fn report(city: &City, cache: &Path, data: &Path) {
    let plane = LocalPlane::new(city.lon_deg, city.lat_deg);
    let files = tiles(plane, cache);
    let near = Heights::load(plane, NEAR_M + 6_000.0, 60.0, &files);
    let far = Heights::load(plane, FAR_M, 250.0, &files);
    let csv = std::fs::read_to_string(data.join(format!("{}.csv", city.slug))).expect("climate");
    let climate = Climate::parse(&csv).expect("climate");
    let north = Plane {
        tilt: PI / 2.0,
        azimuth: 0.0,
    };
    let roof = Plane {
        tilt: 0.0,
        azimuth: 0.0,
    };
    for (i, (east, up)) in [
        (0, 0),
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
    ]
    .into_iter()
    .enumerate()
    {
        let (x0, y0) = (f64::from(east) * 5_000.0, f64::from(up) * 5_000.0);
        let ground = near.at(x0, y0).expect("inside the grid");
        let height = |x: f64, y: f64| {
            let (x, y) = (x0 + x, y0 + y);
            near.at(x, y).or_else(|| far.at(x, y)).unwrap_or(0.0)
        };
        let horizon = Horizon::sample(DIRECTIONS, |azimuth| {
            terrain_elevation(azimuth, ground + 4.0, 120.0, FAR_M - 8_000.0, &height)
        });
        let towards = |deg: f64| horizon.at(deg.to_radians()).to_degrees();
        let (open_n, seen_n) = winter_beam(&climate, &horizon, north);
        let (open_r, seen_r) = winter_beam(&climate, &horizon, roof);
        println!(
            "{},{i},{ground:.0},{:.1},{:.1},{:.1},{:.1},{:.1}",
            city.slug,
            towards(60.0),
            towards(0.0),
            towards(300.0),
            100.0 * (1.0 - seen_n / open_n),
            100.0 * (1.0 - seen_r / open_r),
        );
    }
}

fn main() {
    let cache = std::env::args()
        .nth(1)
        .expect("usage: horizon DEM_CACHE_DIR");
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/climate");
    println!(
        "city,point,ground_m,skyline_ne_deg,skyline_n_deg,skyline_nw_deg,north_wall_loss_pct,roof_loss_pct"
    );
    for city in &CITIES {
        report(city, Path::new(&cache), &data);
    }
}
