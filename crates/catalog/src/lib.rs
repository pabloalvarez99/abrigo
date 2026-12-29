//! What Chilean houses are made of, the weather they stand in and what things cost.
//!
//! Every figure carries a [`Source`]; what could not be read at a source is
//! marked `assumed` and can be edited by the person.

mod city;
mod climate;
mod costs;
mod heaters;
mod house;
mod houses;
mod material;
mod measured;
mod prices;
mod stoves;
mod subsidies;
pub mod typical;

pub use city::{CITIES, City};
pub use climate::{Climate, Hour, ParseError};
pub use costs::{Cost, measure_cost};
pub use heaters::{HEATERS, HeaterKind, usual_heater};
pub use house::{Fuel, Glazing, Heater, HouseSpec};
pub use houses::{HouseKind, houses};
pub use material::{Layer, Material, materials};
pub use measured::{Measured, measured_heating, usual_heated_fraction};
pub use prices::{Price, fuel_price};
pub use stoves::{
    STOVE_EFFICIENCY_SOURCE, WOOD_STOVES, WoodStove, unknown_stove_efficiency, wood_stove_shares,
};
pub use subsidies::{SUBSIDIES, Subsidy, UF_CLP};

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
