//! Shading against geometry that has a closed form, and the hierarchy against
//! looking at every wall.

use abrigo_solar::{Buildings, Horizon, Plane, Wall, prism, terrain_elevation};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const FLAT: Plane = Plane {
    tilt: 0.0,
    azimuth: 0.0,
};

#[test]
fn a_long_wall_to_the_north() {
    let wall = Wall {
        from: [-1e6, 10.0],
        to: [1e6, 10.0],
        top_m: 6.0,
    };
    let b = Buildings::new([wall]);
    for degrees in [-80.0f64, -45.0, 0.0, 30.0, 75.0] {
        let a = degrees.to_radians();
        // At azimuth a from the normal the wall is d / cos(a) away.
        let expected = 0.6 * a.cos();
        assert!(
            (b.slope([0.0, 0.0, 0.0], a) - expected).abs() < 1e-12,
            "{degrees}"
        );
    }
    assert_eq!(b.slope([0.0, 0.0, 0.0], PI), 0.0);
    assert_eq!(
        b.slope([0.0, 0.0, 6.0], 0.0),
        0.0,
        "eyes level with the top"
    );
}

#[test]
fn a_uniform_skyline_hides_sine_squared_of_the_sky() {
    for degrees in [0.0f64, 10.0, 30.0, 60.0, 89.0] {
        let alpha = degrees.to_radians();
        let share = Horizon::sample(36, |_| alpha).sky_share(FLAT);
        assert!(
            (share - alpha.cos().powi(2)).abs() < 1e-9,
            "{degrees} {share}"
        );
    }
}

#[test]
fn an_open_sky_is_whole_for_any_tilt() {
    for tilt in [0.0, 0.4, 1.0, FRAC_PI_2, 2.5] {
        let share = Horizon::flat().sky_share(Plane { tilt, azimuth: 1.0 });
        assert!((share - 1.0).abs() < 1e-5, "{tilt} {share}");
    }
}

/// A wall of uniform elevation all round, seen by a vertical surface: the view
/// factor above elevation a is (pi/2 - a - sin a cos a) / pi.
#[test]
fn vertical_surface_under_a_uniform_skyline() {
    let alpha = 0.5f64;
    let wall = Plane {
        tilt: FRAC_PI_2,
        azimuth: 2.0,
    };
    let share = Horizon::sample(36, |_| alpha).sky_share(wall);
    let expected = (FRAC_PI_2 - alpha - alpha.sin() * alpha.cos()) / FRAC_PI_2;
    assert!((share - expected).abs() < 1e-5, "{share} {expected}");
}

#[test]
fn hierarchy_matches_looking_at_every_wall() {
    // A fixed linear congruential sequence: the same town every run.
    let mut state = 12345u64;
    let mut random = move |span: f64| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        ((state >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * span
    };
    let walls: Vec<Wall> = (0..500)
        .flat_map(|_| {
            let (x, y, w, d) = (
                random(400.0),
                random(400.0),
                4.0 + random(6.0),
                4.0 + random(6.0),
            );
            let top = 4.0 + random(6.0);
            prism(&[[x, y], [x + w, y], [x + w, y + d], [x, y + d]], top).collect::<Vec<_>>()
        })
        .collect();
    let tree = Buildings::new(walls.iter().copied());
    let single: Vec<Buildings> = walls.iter().map(|&w| Buildings::new([w])).collect();
    let eye = [0.3, -0.7, 2.0];
    let mut hits = 0;
    for i in 0..360 {
        let a = TAU * f64::from(i) / 360.0;
        let brute = single.iter().map(|b| b.slope(eye, a)).fold(0.0, f64::max);
        assert_eq!(tree.slope(eye, a), brute, "azimuth {i}");
        hits += u32::from(brute > 0.0);
    }
    assert!(hits > 180, "{hits}");
}

#[test]
fn terrain_on_a_ramp_and_on_the_sea() {
    // Ground rising 1 in 10 towards the east.
    let ramp = |east: f64, _: f64| 0.1 * east.max(0.0);
    let east = terrain_elevation(FRAC_PI_2, 0.0, 10.0, 1000.0, &ramp);
    assert!((east.tan() - 0.1).abs() < 2e-5, "{east}");
    // A flat sea seen from 100 m: the dip is sqrt(2 h / R).
    let sea = terrain_elevation(0.0, 100.0, 10.0, 100_000.0, &|_, _| 0.0);
    let dip = (2.0 * 100.0 / (6_371_000.0 / 0.87f64)).sqrt();
    assert!((sea + dip).abs() < 1e-4, "{sea} {dip}");
}
