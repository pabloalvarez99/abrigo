//! Where the sun is and how much of it lands on a tilted surface.
//!
//! All transcendental functions come from `libm`, so native and WASM builds
//! produce the same bits.

mod buildings;
mod horizon;
mod perez;
mod pv;
mod sun;

pub use buildings::{Buildings, Wall, prism};
pub use horizon::{Horizon, terrain_elevation};
pub use perez::{Irradiance, OnPlane, Plane, perez};
pub use pv::{Array, cell_temperature};
pub use sun::{Site, Sun, Utc, day_of_year, sun_position};
