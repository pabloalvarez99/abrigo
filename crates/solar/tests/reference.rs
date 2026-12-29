//! Against pvlib (NREL SPA and its own Perez), see `scripts/solar_reference.py`,
//! and against the worked example of the NREL SPA report.

use abrigo_solar::{Irradiance, Plane, Site, Utc, perez, sun_position};

fn angle_gap(a: f64, b: f64) -> f64 {
    ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs()
}

#[test]
fn nrel_spa_report_example() {
    // Reda & Andreas, NREL/TP-560-34302, table A5.1: 2003-10-17 12:30:30 UTC-7.
    // Their zenith 50.111622 includes refraction and parallax; both are under 0.02 degrees here.
    let site = Site {
        lat_deg: 39.742_476,
        lon_deg: -105.178_6,
        elevation_m: 1830.14,
    };
    let t = Utc {
        year: 2003,
        month: 10,
        day: 17,
        hour: 19.0 + 30.5 / 60.0,
    };
    let sun = sun_position(site, t);
    assert!((90.0 - sun.altitude.to_degrees() - 50.111_62).abs() < 0.03);
    assert!(angle_gap(sun.azimuth.to_degrees(), 194.340_24) < 0.02);
}

#[test]
fn agrees_with_pvlib() {
    let mut rows = 0;
    let (mut worst_angle, mut worst_sky): (f64, f64) = (0.0, 0.0);
    for line in include_str!("pvlib_reference.csv").lines().skip(1) {
        let v: Vec<f64> = line
            .split(',')
            .map(|f| f.parse().unwrap_or(f64::NAN))
            .collect();
        let site = Site {
            lat_deg: v[0],
            lon_deg: v[1],
            elevation_m: 0.0,
        };
        let t = Utc {
            year: v[2] as i32,
            month: v[3] as u8,
            day: v[4] as u8,
            hour: v[5],
        };
        let sun = sun_position(site, t);
        let altitude = sun.altitude.to_degrees();
        worst_angle = worst_angle.max((altitude - v[6]).abs());
        // Azimuth loses meaning next to the zenith.
        if v[6].abs() < 85.0 {
            worst_angle = worst_angle.max(angle_gap(sun.azimuth.to_degrees(), v[7]));
        }
        if v[13].is_finite() {
            let irr = Irradiance {
                ghi: v[8],
                dni: v[9],
                dhi: v[10],
            };
            let plane = Plane {
                tilt: v[11].to_radians(),
                azimuth: v[12].to_radians(),
            };
            let sky = perez(sun, irr, plane, 0.2).sky_diffuse;
            worst_sky = worst_sky.max((sky - v[13]).abs());
        }
        rows += 1;
    }
    eprintln!(
        "{rows} rows: worst angle {worst_angle:.4} deg, worst sky diffuse {worst_sky:.3} W/m2"
    );
    assert_eq!(rows, 400);
    assert!(worst_angle < 0.05, "{worst_angle}");
    assert!(worst_sky < 1.0, "{worst_sky}");
}

#[test]
fn horizontal_plane_gets_the_diffuse_it_was_given() {
    let site = Site {
        lat_deg: -36.8,
        lon_deg: -73.0,
        elevation_m: 0.0,
    };
    let sun = sun_position(
        site,
        Utc {
            year: 2021,
            month: 6,
            day: 21,
            hour: 16.0,
        },
    );
    let flat = Plane {
        tilt: 0.0,
        azimuth: 0.0,
    };
    let on = perez(
        sun,
        Irradiance {
            ghi: 300.0,
            dni: 400.0,
            dhi: 100.0,
        },
        flat,
        0.2,
    );
    assert!((on.sky_diffuse - 100.0).abs() < 1e-9);
    assert!(on.ground.abs() < 1e-12);
    assert!((on.beam - 400.0 * sun.altitude.sin()).abs() < 1e-9);
}
