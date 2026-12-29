//! The whole path from a described house to what the page shows, on a made-up
//! winter so it does not depend on downloaded data.

use abrigo_catalog::{Climate, Fuel, Glazing, Heater, Hour, HouseSpec, Layer, materials};
use abrigo_solar::Site;
use abrigo_thermal::safety::{Measure, Reason};
use abrigo_thermal::{Assessment, assess};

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

fn run(spec: &HouseSpec, measures: &[Measure]) -> Assessment {
    assess(&winter(), spec, measures, &|fuel| {
        Some(if fuel == Fuel::Electricity {
            200.0
        } else {
            120.0
        })
    })
}

#[test]
fn ceiling_insulation_saves_money_or_warms_the_house() {
    let spec = house(Fuel::Lpg, false);
    let before = run(&spec, &[]);
    let after = run(&spec, &[Measure::CeilingInsulation]);
    println!("before {before:#?}\nafter {after:#?}");
    assert!(before.warmer_c.mid.abs() < 0.05, "{:?}", before.warmer_c);
    assert!(before.saving_clp.unwrap().mid.abs() < 1.0);
    // A 3 kW stove in this house runs flat out: little is saved, much is gained.
    assert!(after.saving_clp.unwrap().lo > -1.0);
    assert!(after.saving_clp.unwrap().mid > 0.0);
    assert!(after.warmer_c.lo > 0.3);
    assert!(after.loss_w.roof.mid < 0.5 * before.loss_w.roof.mid);
    assert!(after.blocked.is_empty());
    for r in [after.indoor_c, after.monthly_kwh, after.humidity.indoor_rh] {
        assert!(r.lo <= r.mid && r.mid <= r.hi && r.lo.is_finite() && r.hi.is_finite());
    }
}

#[test]
fn a_blocked_measure_changes_nothing() {
    let spec = house(Fuel::Kerosene, false);
    let plain = run(&spec, &[]);
    let sealed = run(&spec, &[Measure::Draughtproofing]);
    assert_eq!(
        sealed.blocked,
        [(Measure::Draughtproofing, Reason::BurnsIndoors)]
    );
    assert_eq!(sealed.loss_w, plain.loss_w);
    assert!(sealed.warnings.iter().any(|w| w.is_danger()));
}

#[test]
fn same_input_same_output() {
    let spec = house(Fuel::Firewood, true);
    assert_eq!(
        run(&spec, &[Measure::WallInsulation]),
        run(&spec, &[Measure::WallInsulation])
    );
}

#[test]
fn an_unflued_heater_makes_the_house_damper() {
    let gas = run(&house(Fuel::Lpg, false), &[]);
    let electric = run(&house(Fuel::Lpg, false), &[Measure::ElectricHeater]);
    assert!(gas.humidity.indoor_rh.mid > electric.humidity.indoor_rh.mid + 3.0);
}
