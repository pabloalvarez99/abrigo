//! BESTEST cases 600 and 900 (NREL/TP-472-6231, 1995): the published ranges
//! of eight reference programs on the DRYCOLD weather year. Specification in
//! Part I of the report; ranges from the tables of Part III.

use abrigo_solar::{Irradiance, Plane, Sun, perez};
use abrigo_thermal::model::{Building, Element, Layer, Leakage, Outside, Surface, Zone};
use abrigo_thermal::optics::{Glazing, Pane};
use abrigo_thermal::sim::{Hour, HourResult, Incident, Options, Tune, ZoneHour, simulate};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const LATITUDE_DEG: f64 = 39.8;

struct Weather {
    dry_bulb: f64,
    wind: f64,
    sky_ir: f64,
    light: Irradiance,
}

fn weather() -> Vec<Weather> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.cache/DRYCOLD.mos");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}. Run scripts/fetch-bestest.sh", path.display()));
    let hours: Vec<Weather> = text
        .lines()
        .filter_map(|line| {
            let c: Vec<f64> = line
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<_, _>>()
                .ok()?;
            (c.len() == 30).then(|| Weather {
                dry_bulb: c[1],
                sky_ir: c[7],
                light: Irradiance {
                    ghi: c[8],
                    dni: c[9],
                    dhi: c[10],
                },
                wind: c[16],
            })
        })
        .collect();
    assert_eq!(hours.len(), 8760);
    hours
}

/// The report's times are solar time, so the hour angle follows directly.
fn sun(hour_index: usize) -> Sun {
    let day = (hour_index / 24 + 1) as f64;
    let solar_hour = (hour_index % 24) as f64 + 0.5;
    let latitude = LATITUDE_DEG.to_radians();
    let declination = 23.45f64.to_radians() * (TAU * (284.0 + day) / 365.0).sin();
    let h = 15.0f64.to_radians() * (solar_hour - 12.0);
    let altitude =
        (latitude.sin() * declination.sin() + latitude.cos() * declination.cos() * h.cos()).asin();
    // From north, clockwise.
    let azimuth = PI
        + h.sin()
            .atan2(h.cos() * latitude.sin() - declination.tan() * latitude.cos());
    Sun {
        altitude,
        azimuth,
        day_of_year: day as u16,
    }
}

const fn layer(thickness: f64, conductivity: f64, density: f64, specific_heat: f64) -> Layer {
    Layer {
        thickness,
        conductivity,
        density,
        specific_heat,
    }
}

fn case(heavy: bool) -> Building {
    let siding = layer(0.009, 0.14, 530.0, 900.0);
    let plasterboard = layer(0.012, 0.16, 950.0, 840.0);
    let wall = if heavy {
        vec![
            siding,
            layer(0.0615, 0.04, 10.0, 1400.0),
            layer(0.100, 0.51, 1400.0, 1000.0),
        ]
    } else {
        vec![siding, layer(0.066, 0.04, 12.0, 840.0), plasterboard]
    };
    let roof = vec![
        layer(0.019, 0.14, 530.0, 900.0),
        layer(0.1118, 0.04, 12.0, 840.0),
        layer(0.010, 0.16, 950.0, 840.0),
    ];
    let floor = if heavy {
        vec![
            Layer::resistance(1.007 / 0.04),
            layer(0.080, 1.13, 1400.0, 1000.0),
        ]
    } else {
        vec![
            Layer::resistance(1.003 / 0.04),
            layer(0.025, 0.14, 650.0, 1200.0),
        ]
    };

    let mut surfaces = Vec::new();
    for (azimuth, area) in [(0.0, 21.6), (0.5 * PI, 16.2), (PI, 9.6), (1.5 * PI, 16.2)] {
        let mut s = Surface::opaque(Element::Wall, area, wall.clone());
        s.azimuth = azimuth;
        surfaces.push(s);
    }
    surfaces.push(Surface::opaque(Element::Roof, 48.0, roof));
    let mut ground = Surface::opaque(Element::Floor, 48.0, floor);
    ground.outside = Outside::Fixed(10.0);
    surfaces.push(ground);
    let glass = Glazing {
        pane: Pane {
            extinction: 19.6,
            thickness: 0.003175,
        },
        double: true,
        scale: 1.0,
    };
    let mut window = Surface::window(12.0, 3.0, glass);
    window.azimuth = PI;
    surfaces.push(window);

    Building {
        zones: vec![Zone {
            volume: 129.6,
            furniture: 0.0,
            leakage: Leakage::Constant(0.5),
            buffer: false,
        }],
        surfaces,
        elevation: 1609.0,
        mixing: Vec::new(),
    }
}

fn run(building: &Building, thermostat: bool) -> Vec<HourResult<f64>> {
    run_under(building, thermostat, true)
}

/// `cold_sky` false makes the sky as warm as the air, to see what it weighs.
fn run_under(building: &Building, thermostat: bool, cold_sky: bool) -> Vec<HourResult<f64>> {
    let weather = weather();
    let planes: Vec<Plane> = building
        .surfaces
        .iter()
        .map(|s| Plane {
            tilt: s.tilt,
            azimuth: s.azimuth,
        })
        .collect();
    assert_eq!(planes[0].tilt, FRAC_PI_2);
    simulate(
        building,
        &Tune::default(),
        Options {
            substeps: 4,
            warmup_days: 30,
        },
        8760,
        |i, hour: &mut Hour| {
            let w = &weather[i];
            hour.outdoor_c = w.dry_bulb;
            hour.wind_ms = w.wind;
            hour.sky_ir = if cold_sky {
                w.sky_ir
            } else {
                5.6704e-8 * (w.dry_bulb + 273.15).powi(4)
            };
            let sun = sun(i);
            for (light, plane) in hour.incident.iter_mut().zip(&planes) {
                let on = perez(sun, w.light, *plane, 0.2);
                *light = Incident {
                    beam: on.beam,
                    diffuse: on.sky_diffuse + on.ground,
                    cos_incidence: on.cos_incidence,
                };
            }
            hour.zones[0] = ZoneHour {
                convective_w: 80.0,
                radiant_w: 120.0,
                heat_setpoint: thermostat.then_some(20.0),
                cool_setpoint: thermostat.then_some(27.0),
                heat_max_w: 1e6,
                cool_max_w: 1e6,
                ..ZoneHour::default()
            };
        },
    )
}

/// Prints every figure beside its range and returns the ones outside.
fn check(results: &[(&str, f64, f64, f64)]) -> Vec<String> {
    results
        .iter()
        .filter_map(|&(name, got, lo, hi)| {
            let verdict = if (lo..=hi).contains(&got) {
                "ok"
            } else {
                "OUTSIDE"
            };
            let line = format!("{name:28} {got:8.3}  [{lo:7.3}, {hi:7.3}]  {verdict}");
            println!("{line}");
            (verdict != "ok").then_some(line)
        })
        .collect()
}

fn loads(out: &[HourResult<f64>]) -> [f64; 4] {
    let heat: f64 = out.iter().map(|h| h.heating_w).sum();
    let cool: f64 = out.iter().map(|h| h.cooling_w).sum();
    let peak_heat = out.iter().map(|h| h.heating_w).fold(0.0, f64::max);
    let peak_cool = out.iter().map(|h| h.cooling_w).fold(0.0, f64::max);
    [heat / 1e6, cool / 1e6, peak_heat / 1e3, peak_cool / 1e3]
}

fn temperatures(out: &[HourResult<f64>]) -> [f64; 3] {
    let t = || out.iter().map(|h| h.air_c[0]);
    [
        t().fold(f64::INFINITY, f64::min),
        t().fold(f64::NEG_INFINITY, f64::max),
        t().sum::<f64>() / out.len() as f64,
    ]
}

#[test]
fn case_600_light_construction() {
    let [h, c, ph, pc] = loads(&run(&case(false), true));
    let [min, max, mean] = temperatures(&run(&case(false), false));
    let outside = check(&[
        ("600 heating MWh", h, 4.296, 5.709),
        ("600 cooling MWh", c, 6.137, 7.964),
        ("600 peak heating kW", ph, 3.437, 4.354),
        ("600 peak cooling kW", pc, 5.965, 6.812),
        ("600FF minimum °C", min, -18.8, -10.0),
        ("600FF maximum °C", max, 64.9, 69.8),
        ("600FF mean °C", mean, 24.2, 25.9),
    ]);
    assert!(outside.is_empty(), "{outside:#?}");
    const { assert!(abrigo_thermal::VALIDATED) };
}

#[test]
fn case_900_heavy_construction() {
    let [h, c, ph, pc] = loads(&run(&case(true), true));
    let [min, max, mean] = temperatures(&run(&case(true), false));
    let outside = check(&[
        ("900 heating MWh", h, 1.170, 2.041),
        ("900 cooling MWh", c, 2.132, 3.415),
        ("900 peak heating kW", ph, 2.850, 3.797),
        ("900 peak cooling kW", pc, 2.888, 3.567),
        ("900FF minimum °C", min, -6.4, -1.6),
        ("900FF maximum °C", max, 41.8, 44.8),
        ("900FF mean °C", mean, 24.5, 25.9),
    ]);
    assert!(outside.is_empty(), "{outside:#?}");
    const { assert!(abrigo_thermal::VALIDATED) };
}

/// Why 600FF bottoms out near the cold end of the published range: longwave
/// loss to the clear sky accounts for about a kelvin of it.
#[test]
fn the_cold_sky_weighs_about_a_kelvin_on_the_coldest_hour() {
    let with = temperatures(&run(&case(false), false))[0];
    let without = temperatures(&run_under(&case(false), false, false))[0];
    println!("600FF minimum: {with:.2} with the sky, {without:.2} without");
    assert!((0.8..1.7).contains(&(without - with)));
}
