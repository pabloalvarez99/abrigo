//! Calibration against houses whose truth we chose.

use abrigo_calibration::{Bill, PRIOR_SD, calibrate};
use abrigo_catalog::{Climate, Fuel, Glazing, Heater, Hour, HouseSpec, Layer, materials};
use abrigo_solar::Site;
use abrigo_thermal::monthly_heating_kwh;
use abrigo_thermal::sim::Tune;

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

/// A heater with room to spare, so that bills carry information.
fn roomy() -> HouseSpec {
    let mut spec = house(Fuel::Electricity, false);
    spec.heater.max_w = 12_000.0;
    spec.heater.efficiency = 1.0;
    spec
}

/// Bills for May, July and September of a house that is really `truth`.
fn bills(spec: &HouseSpec, truth: [f64; 3], error: [f64; 3]) -> Vec<Bill> {
    let tune = Tune {
        leakage: truth[0].exp(),
        conduction: [truth[1].exp(); 4],
        setpoint: truth[2],
    };
    [5, 7, 9]
        .into_iter()
        .zip(error)
        .map(|(month, e)| Bill {
            month,
            kwh: monthly_heating_kwh::<f64>(&winter(), spec, &tune, month) * (1.0 + e),
        })
        .collect()
}

#[test]
fn without_bills_the_prior_comes_back() {
    let fit = calibrate(&winter(), &roomy(), &[]);
    assert_eq!(fit.mean, [0.0; 3]);
    for (i, sd) in PRIOR_SD.iter().enumerate() {
        assert!((fit.standard_deviation(i) - sd).abs() < 1e-12);
    }
}

#[test]
fn bills_recover_the_demand_of_the_house_that_made_them() {
    let spec = roomy();
    let climate = winter();
    for truth in [[0.4, 0.15, 1.0], [-0.3, -0.2, -1.0], [0.3, -0.1, 0.0]] {
        let observed = bills(&spec, truth, [0.05, -0.04, 0.02]);
        let fit = calibrate(&climate, &spec, &observed);
        for (p, b) in fit.predicted.iter().zip(&observed) {
            assert!((p / b.kwh - 1.0).abs() < 0.1, "{truth:?}: {p} vs {}", b.kwh);
        }
        // Every parameter's truth is within two standard deviations.
        for (i, value) in truth.iter().enumerate() {
            let off = (fit.mean[i] - value).abs() / fit.standard_deviation(i);
            assert!(off < 2.0, "{truth:?} parameter {i}: {off} sd, {fit:?}");
        }
        // Bills narrow what is known.
        assert!((0..3).any(|i| fit.standard_deviation(i) < 0.8 * PRIOR_SD[i]));
        // A month the fit never saw.
        let tune = Tune {
            leakage: truth[0].exp(),
            conduction: [truth[1].exp(); 4],
            setpoint: truth[2],
        };
        let real = monthly_heating_kwh::<f64>(&climate, &spec, &tune, 6);
        let [low, mid, high] = fit.variants().map(|v| {
            let tune = Tune {
                leakage: v.leakage,
                conduction: [v.conduction; 4],
                setpoint: v.setpoint_offset,
            };
            monthly_heating_kwh::<f64>(&climate, &spec, &tune, 6)
        });
        assert!(
            (mid / real - 1.0).abs() < 0.08,
            "{truth:?}: {mid} vs {real}"
        );
        assert!(low < mid && mid < high);
    }
}
