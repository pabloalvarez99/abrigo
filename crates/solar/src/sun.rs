//! Solar position after Meeus, *Astronomical Algorithms* (the low-accuracy
//! series also used by NOAA), good to about 0.01 degrees for 1950-2050.
//! Geometric altitude: no refraction.

use core::f64::consts::{PI, TAU};
use libm::{asin, atan2, cos, sin, tan};

/// A place on Earth. East and north are positive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub elevation_m: f64,
}

/// A moment in Coordinated Universal Time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Utc {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    /// Hour of the day with fraction, `0.0..24.0`.
    pub hour: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sun {
    /// Radians above the horizon; negative at night.
    pub altitude: f64,
    /// Radians from north, clockwise (east is +pi/2).
    pub azimuth: f64,
    pub day_of_year: u16,
}

/// 1 for the first of January.
pub fn day_of_year(year: i32, month: u8, day: u8) -> u16 {
    const BEFORE: [u16; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let index = usize::from(month.clamp(1, 12) - 1);
    BEFORE[index] + u16::from(day) + u16::from(leap && month > 2)
}

/// Days since 2000-01-01 12:00 UTC.
fn days_since_j2000(t: Utc) -> f64 {
    let (mut y, mut m) = (i64::from(t.year), i64::from(t.month));
    if m <= 2 {
        y -= 1;
        m += 12;
    }
    let gregorian = 2 - y.div_euclid(100) + y.div_euclid(400);
    let julian_day = (1461 * (y + 4716)).div_euclid(4)
        + (306001 * (m + 1)).div_euclid(10000)
        + i64::from(t.day)
        + gregorian
        - 1524;
    // `julian_day` is the Julian date at noon.
    (julian_day - 2_451_545) as f64 + (t.hour - 12.0) / 24.0
}

pub fn sun_position(site: Site, t: Utc) -> Sun {
    let d = days_since_j2000(t);
    let c = d / 36525.0;
    let rad = PI / 180.0;

    let mean_longitude = 280.466_46 + c * (36_000.769_83 + c * 0.000_303_2);
    let anomaly = (357.529_11 + c * (35_999.050_29 - c * 0.000_153_7)) * rad;
    let center = sin(anomaly) * (1.914_602 - c * (0.004_817 + c * 0.000_014))
        + sin(2.0 * anomaly) * (0.019_993 - c * 0.000_101)
        + sin(3.0 * anomaly) * 0.000_289;
    let node = (125.04 - 1934.136 * c) * rad;
    let longitude = (mean_longitude + center - 0.005_69 - 0.004_78 * sin(node)) * rad;
    let mean_obliquity =
        23.0 + (26.0 + (21.448 - c * (46.815 + c * (0.000_59 - c * 0.001_813))) / 60.0) / 60.0;
    let obliquity = (mean_obliquity + 0.002_56 * cos(node)) * rad;

    let declination = asin(sin(obliquity) * sin(longitude));
    let right_ascension = atan2(cos(obliquity) * sin(longitude), cos(longitude));
    let sidereal = 280.460_618_37 + 360.985_647_366_29 * d + c * c * 0.000_387_933;
    let hour_angle = (sidereal + site.lon_deg) * rad - right_ascension;

    let lat = site.lat_deg * rad;
    let altitude = asin(
        (sin(lat) * sin(declination) + cos(lat) * cos(declination) * cos(hour_angle))
            .clamp(-1.0, 1.0),
    );
    let from_south = atan2(
        sin(hour_angle),
        cos(hour_angle) * sin(lat) - tan(declination) * cos(lat),
    );
    Sun {
        altitude,
        azimuth: (from_south + PI).rem_euclid(TAU),
        day_of_year: day_of_year(t.year, t.month, t.day),
    }
}
