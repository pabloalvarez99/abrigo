//! Where the sun is and how much of it lands on a tilted surface.
//!
//! All transcendental functions come from `libm`, so native and WASM builds
//! produce the same bits.

mod perez;
mod sun;

pub use perez::{Irradiance, OnPlane, Plane, perez};
pub use sun::{Site, Sun, Utc, day_of_year, sun_position};
