// A made-up Concepcion-like winter and a light house, shared by tests and
// examples so they do not depend on downloaded data. Included with `#[path]`.

use abrigo_catalog::{Climate, Fuel, Glazing, Heater, Hour, HouseSpec, Layer, materials};
use abrigo_solar::Site;

pub fn winter() -> Climate {
    let hours = (0..8760)
        .map(|i| {
            let utc = (i % 24) as f64;
            let day = libm::cos((utc - 18.0) / 24.0 * std::f64::consts::TAU);
            let light = libm::cos((utc - 17.0) / 10.0 * std::f64::consts::PI).max(0.0);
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

pub fn house(fuel: Fuel, flued: bool) -> HouseSpec {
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
        other_indoor_flame: false,
        open_stove: false,
        doubtful_flue: false,
        unknown_heater: false,
        unnamed_stove: false,
        heated_fraction: 1.0,
        shared_sides: [false; 4],
        roof_exposed: true,
        floor_exposed: true,
        side_walls: [None, None, None, None],
        storeys: 1,
    }
}
