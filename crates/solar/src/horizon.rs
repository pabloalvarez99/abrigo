//! How high the skyline stands in every direction, and what it takes away.

use crate::{OnPlane, Plane, Sun};
use core::f64::consts::{FRAC_PI_2, TAU};
use libm::{atan, cos, sin, tan};

/// Skyline elevation by azimuth, on evenly spaced directions from north clockwise.
#[derive(Clone, Debug, PartialEq)]
pub struct Horizon {
    /// Radians above the horizontal, one per direction; never empty.
    elevation: Vec<f64>,
}

impl Horizon {
    /// Samples `elevation(azimuth)` on `n` directions. Negative values are
    /// raised to zero: below the horizontal there is ground, not sky.
    ///
    /// # Panics
    /// If `n` is zero.
    pub fn sample(n: usize, mut elevation: impl FnMut(f64) -> f64) -> Self {
        assert!(n > 0, "a horizon needs at least one direction");
        Horizon {
            elevation: (0..n)
                .map(|i| elevation(TAU * i as f64 / n as f64).max(0.0))
                .collect(),
        }
    }

    pub fn flat() -> Self {
        Horizon {
            elevation: vec![0.0],
        }
    }

    /// The higher of two skylines, e.g. hills and the house next door.
    pub fn merge(&self, other: &Horizon) -> Horizon {
        let n = self.elevation.len().max(other.elevation.len());
        Horizon::sample(n, |a| self.at(a).max(other.at(a)))
    }

    /// Linear interpolation between sampled directions.
    pub fn at(&self, azimuth: f64) -> f64 {
        let n = self.elevation.len();
        let x = azimuth.rem_euclid(TAU) / TAU * n as f64;
        let i = x.floor();
        let w = x - i;
        let i = i as usize % n;
        self.elevation[i] * (1.0 - w) + self.elevation[(i + 1) % n] * w
    }

    pub fn hides(&self, sun: Sun) -> bool {
        sun.altitude <= self.at(sun.azimuth)
    }

    /// Share of the isotropic sky radiation the plane would get without any
    /// skyline that it still gets with it, `0.0..=1.0`.
    pub fn sky_share(&self, plane: Plane) -> f64 {
        let open = (1.0 + cos(plane.tilt)) / 2.0;
        if open < 1e-9 {
            return 0.0;
        }
        (self.view_factor(plane) / open).clamp(0.0, 1.0)
    }

    /// View factor from the plane to the sky above the skyline.
    fn view_factor(&self, plane: Plane) -> f64 {
        const AZIMUTHS: usize = 720;
        let (ct, st) = (cos(plane.tilt), sin(plane.tilt));
        let mut sum = 0.0;
        for i in 0..AZIMUTHS {
            let a = TAU * (i as f64 + 0.5) / AZIMUTHS as f64;
            // Towards this azimuth the plane sees cos(incidence) =
            // ct sin(h) + c cos(h): the sky counts where that is positive.
            let c = st * cos(a - plane.azimuth);
            let (mut from, mut to) = (self.at(a), FRAC_PI_2);
            if ct > 1e-12 {
                from = from.max(if c < 0.0 { atan(-c / ct) } else { 0.0 });
            } else if ct < -1e-12 {
                // Leaning past vertical: only the low sky in front.
                to = if c > 0.0 { atan(-c / ct) } else { 0.0 };
            } else if c <= 0.0 {
                to = 0.0;
            }
            if to > from {
                // Antiderivative of (ct sin h + c cos h) cos h.
                let f = |h: f64| (ct * sin(h) * sin(h) + c * (h + sin(h) * cos(h))) / 2.0;
                sum += f(to) - f(from);
            }
        }
        sum * (TAU / AZIMUTHS as f64) / (TAU / 2.0)
    }

    /// Removes the hidden sun and the hidden part of the sky from an unshaded
    /// result. Ground reflection is left as it was.
    pub fn shade(&self, on: OnPlane, sun: Sun, plane: Plane) -> OnPlane {
        OnPlane {
            beam: if self.hides(sun) { 0.0 } else { on.beam },
            sky_diffuse: on.sky_diffuse * self.sky_share(plane),
            ..on
        }
    }
}

/// Elevation of the terrain skyline towards `azimuth`, radians (may be negative).
///
/// `height(east_m, north_m)` is the terrain in metres above sea level around the
/// observer, who stands at `(0, 0)` with their eyes at `eye_m` above sea level.
/// The Earth's curvature is included, with standard refraction (k = 0.13).
pub fn terrain_elevation(
    azimuth: f64,
    eye_m: f64,
    first_step_m: f64,
    reach_m: f64,
    height: &impl Fn(f64, f64) -> f64,
) -> f64 {
    const EFFECTIVE_RADIUS: f64 = 6_371_000.0 / (1.0 - 0.13);
    let (east, north) = (sin(azimuth), cos(azimuth));
    let mut highest = -tan(1.5);
    let mut d = first_step_m;
    while d <= reach_m {
        let rise = height(east * d, north * d) - eye_m;
        highest = f64::max(highest, rise / d - d / (2.0 * EFFECTIVE_RADIUS));
        // Fine near the observer, 1 % of the distance far away.
        d += first_step_m.max(d * 0.01);
    }
    atan(highest)
}
