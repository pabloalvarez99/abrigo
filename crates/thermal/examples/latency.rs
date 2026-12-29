//! Time of one `assess` call (what a tap on the page costs) and of one
//! simulated year, single thread. Used by `scripts/scale.sh`.

use abrigo_catalog::{Climate, Fuel, Glazing, Heater, Hour, HouseSpec, Layer, materials};
use abrigo_solar::Site;
use abrigo_thermal::assess;
use abrigo_thermal::safety::Measure;
use std::time::Instant;

fn winter() -> Climate {
    let hours = (0..8760)
        .map(|i| {
            let utc = (i % 24) as f64;
            let day = ((utc - 18.0) / 24.0 * std::f64::consts::TAU).cos();
            let light = (((utc - 17.0) / 10.0 * std::f64::consts::PI).cos()).max(0.0);
            Hour {
                temp_c: 8.0 + 5.0 * day + ((i / 24) % 7) as f64 * 0.3,
                rh_pct: 85.0,
                wind_ms: 3.0,
                wind_dir_deg: 0.0,
                ghi: 300.0 * light,
                dni: 300.0 * light,
                dhi: 120.0 * light,
                sky_ir: 320.0,
                pressure_pa: 101_000.0,
            }
        })
        .collect();
    Climate {
        site: Site {
            lat_deg: -36.8,
            lon_deg: -73.0,
            elevation_m: 20.0,
        },
        hours,
        months_from: [2020; 12],
    }
}

fn house(fuel: Fuel, flued: bool) -> HouseSpec {
    HouseSpec {
        floor_area_m2: 55.0,
        ceiling_height_m: 2.4,
        width_m: 8.0,
        front_azimuth_deg: 0.0,
        walls: vec![
            Layer::new(materials::FIBRE_CEMENT, 6.0),
            Layer::new(materials::AIR_GAP, 90.0),
            Layer::new(materials::GYPSUM_BOARD, 10.0),
        ],
        ceiling: vec![Layer::new(materials::GYPSUM_BOARD, 10.0)],
        roof: vec![Layer::new(materials::METAL_SHEET, 0.5)],
        floor: vec![Layer::new(materials::CONCRETE, 100.0)],
        window_area_m2: [4.0, 1.5, 2.0, 1.5],
        glazing: Glazing { u: 5.8, shgc: 0.8 },
        door_area_m2: 1.8,
        ach50: 15.0,
        ach50_range: (10.0, 22.0),
        occupants: 3.0,
        heater: Heater {
            fuel,
            flued,
            efficiency: 0.9,
            max_w: 3000.0,
        },
    }
}

fn main() {
    let climate = winter();
    let spec = house(Fuel::Lpg, false);
    let mut times: Vec<f64> = (0..15)
        .map(|_| {
            let start = Instant::now();
            let out = assess(&climate, &spec, &[Measure::CeilingInsulation], &|_| {
                Some(120.0)
            });
            std::hint::black_box(out);
            start.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    times.sort_by(f64::total_cmp);
    println!("assess_ms_median {:.1}", times[times.len() / 2]);
}
