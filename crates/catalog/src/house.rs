//! Plain description of a house, SI units.

use crate::Layer;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glazing {
    /// Window including frame, W/m2K.
    pub u: f64,
    /// Solar heat gain coefficient of the whole window.
    pub shgc: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fuel {
    Lpg,
    Kerosene,
    Firewood,
    Pellet,
    Electricity,
    Charcoal,
}

impl Fuel {
    pub const ALL: [Fuel; 6] = [
        Fuel::Lpg,
        Fuel::Kerosene,
        Fuel::Firewood,
        Fuel::Pellet,
        Fuel::Electricity,
        Fuel::Charcoal,
    ];

    pub const fn is_combustion(self) -> bool {
        !matches!(self, Fuel::Electricity)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heater {
    pub fuel: Fuel,
    /// True when combustion gases leave the house through a flue.
    pub flued: bool,
    /// Share of the fuel's energy that ends up in the room.
    pub efficiency: f64,
    /// Most heat it can give, W.
    pub max_w: f64,
}

impl Heater {
    /// Combustion products stay indoors.
    pub const fn vents_indoors(&self) -> bool {
        self.fuel.is_combustion() && !self.flued
    }
}

/// One storey, rectangular plan. Layers are ordered from the cold side to the room side.
#[derive(Clone, Debug, PartialEq)]
pub struct HouseSpec {
    pub floor_area_m2: f64,
    pub ceiling_height_m: f64,
    /// Length of the front and back walls; the depth is `floor_area_m2 / width_m`.
    pub width_m: f64,
    /// Where the front wall faces: degrees from north, clockwise.
    pub front_azimuth_deg: f64,
    pub walls: Vec<Layer>,
    /// Between the rooms and the attic.
    pub ceiling: Vec<Layer>,
    /// Between the ventilated attic and the sky.
    pub roof: Vec<Layer>,
    pub floor: Vec<Layer>,
    /// Front, right, back, left.
    pub window_area_m2: [f64; 4],
    pub glazing: Glazing,
    pub door_area_m2: f64,
    /// Air changes per hour at 50 Pa.
    pub ach50: f64,
    pub ach50_range: (f64, f64),
    pub occupants: f64,
    pub heater: Heater,
}
