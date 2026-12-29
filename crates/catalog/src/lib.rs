//! What Chilean houses are made of, the weather they stand in and what things cost.
//!
//! Every figure carries a [`Source`]; what could not be read at a source is
//! marked `assumed` and can be edited by the person.

mod city;
mod climate;
mod house;
mod material;
pub mod typical;

pub use city::{CITIES, City};
pub use climate::{Climate, Hour, ParseError};
pub use house::{Fuel, Glazing, Heater, HouseSpec};
pub use material::{Layer, Material, materials};

/// Where a figure comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source {
    pub name: &'static str,
    pub url: &'static str,
    /// Date the figure was read, `YYYY-MM-DD`.
    pub date: &'static str,
    /// True when it is our estimate rather than a published figure.
    pub assumed: bool,
}
