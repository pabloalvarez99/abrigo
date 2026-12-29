//! Irradiance on a tilted plane, Perez et al. 1990 (all-sites composite):
//! R. Perez, P. Ineichen, R. Seals, J. Michalsky, R. Stewart, "Modeling
//! daylight availability and irradiance components from direct and global
//! irradiance", Solar Energy 44(5), 271-289.

use crate::Sun;
use core::f64::consts::{FRAC_PI_2, TAU};
use libm::{cos, pow, sin};

/// W/m2.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Irradiance {
    /// Global, on the horizontal.
    pub ghi: f64,
    /// Beam, on a plane facing the sun.
    pub dni: f64,
    /// Diffuse, on the horizontal.
    pub dhi: f64,
}

/// Orientation of a surface, radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane {
    /// 0 faces up, pi/2 is a vertical wall.
    pub tilt: f64,
    /// Where the outward normal points: from north, clockwise.
    pub azimuth: f64,
}

/// W/m2 arriving on the plane.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OnPlane {
    pub beam: f64,
    pub sky_diffuse: f64,
    pub ground: f64,
    /// Cosine of the angle between the sun and the outward normal; may be negative.
    pub cos_incidence: f64,
}

impl OnPlane {
    pub fn total(&self) -> f64 {
        self.beam + self.sky_diffuse + self.ground
    }
}

/// Upper edge of each sky-clearness bin.
const BINS: [f64; 7] = [1.065, 1.230, 1.500, 1.950, 2.800, 4.500, 6.200];

/// F11, F12, F13, F21, F22, F23 per bin.
const F: [[f64; 6]; 8] = [
    [-0.008, 0.588, -0.062, -0.060, 0.072, -0.022],
    [0.130, 0.683, -0.151, -0.019, 0.066, -0.029],
    [0.330, 0.487, -0.221, 0.055, -0.064, -0.026],
    [0.568, 0.187, -0.295, 0.109, -0.152, -0.014],
    [0.873, -0.392, -0.362, 0.226, -0.462, 0.001],
    [1.132, -1.237, -0.412, 0.288, -0.823, 0.056],
    [1.060, -1.600, -0.359, 0.264, -1.127, 0.131],
    [0.678, -0.327, -0.250, 0.156, -1.377, 0.251],
];

pub fn perez(sun: Sun, irr: Irradiance, plane: Plane, albedo: f64) -> OnPlane {
    let zenith = FRAC_PI_2 - sun.altitude;
    let (cos_tilt, sin_tilt) = (cos(plane.tilt), sin(plane.tilt));
    let cos_incidence =
        cos(zenith) * cos_tilt + sin(zenith) * sin_tilt * cos(sun.azimuth - plane.azimuth);
    let ground = albedo * irr.ghi.max(0.0) * (1.0 - cos_tilt) / 2.0;
    let dhi = irr.dhi.max(0.0);
    let sky_view = (1.0 + cos_tilt) / 2.0;
    let up = sun.altitude > 0.0;
    let beam = if up {
        irr.dni.max(0.0) * cos_incidence.max(0.0)
    } else {
        0.0
    };

    let sky_diffuse = if !up || dhi <= 0.0 {
        dhi * sky_view
    } else {
        let zenith_deg = zenith.to_degrees();
        // Kasten & Young 1989 relative air mass.
        let air_mass = 1.0 / (cos(zenith) + 0.505_72 * pow(96.079_95 - zenith_deg, -1.636_4));
        let extraterrestrial =
            1367.0 * (1.0 + 0.033 * cos(TAU * f64::from(sun.day_of_year) / 365.0));
        let k = 1.041 * zenith * zenith * zenith;
        let clearness = ((dhi + irr.dni.max(0.0)) / dhi + k) / (1.0 + k);
        let brightness = dhi * air_mass / extraterrestrial;
        let f = &F[BINS.iter().take_while(|&&edge| clearness >= edge).count()];
        let circumsolar = (f[0] + f[1] * brightness + f[2] * zenith).max(0.0);
        let horizon = f[3] + f[4] * brightness + f[5] * zenith;
        let a = cos_incidence.max(0.0);
        let b = cos(zenith).max(cos(85f64.to_radians()));
        (dhi * ((1.0 - circumsolar) * sky_view + circumsolar * a / b + horizon * sin_tilt)).max(0.0)
    };

    OnPlane {
        beam,
        sky_diffuse,
        ground,
        cos_incidence,
    }
}
