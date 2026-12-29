//! Transient multi-zone building physics.
//!
//! Every transcendental function goes through `libm`, so native and WASM
//! builds produce the same bits.

mod assess;
pub mod model;
pub mod moisture;
pub mod optics;
pub mod safety;
pub mod scalar;
pub mod sim;
mod stove;
pub mod summer;

pub use assess::{
    Assessment, Benefit, Comfort, Habit, Humidity, Loss, MouldRisk, ONE_ROOM, Range, Reach,
    Variant, annual_heating_kwh, assess, assess_one_room, assess_with, monthly_heating_kwh,
    monthly_heating_kwh_with,
};
pub use stove::set_wood_stove;

/// Whether BESTEST cases 600 and 900 fall inside the published ranges. No money
/// figure may be shown while this is false; `tests/bestest.rs` holds it to the
/// truth.
pub const VALIDATED: bool = true;
