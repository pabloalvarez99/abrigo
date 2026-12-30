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

    /// Water vapour released by burning it, kg per kWh of heat (stoichiometry,
    /// plus the wood's own moisture at 25 %).
    pub const fn water_kg_per_kwh(self) -> f64 {
        match self {
            Fuel::Lpg => 0.125,
            Fuel::Kerosene => 0.11,
            Fuel::Firewood | Fuel::Pellet => 0.12,
            Fuel::Charcoal => 0.05,
            Fuel::Electricity => 0.0,
        }
    }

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
    /// Front, right, back, left: facing `front_azimuth_deg`, then +90, +180 and +270 degrees.
    pub window_area_m2: [f64; 4],
    pub glazing: Glazing,
    pub door_area_m2: f64,
    /// Air changes per hour at 50 Pa.
    pub ach50: f64,
    pub ach50_range: (f64, f64),
    pub occupants: f64,
    pub heater: Heater,
    /// A brazier or unflued stove burning indoors besides the main heater.
    pub other_indoor_flame: bool,
    /// A wood stove that may send smoke back into a closed room, or one nobody
    /// has identified: nothing seals around it.
    pub open_stove: bool,
    /// The heater named has no flue, yet something said of this home points to
    /// one nobody has cleared: nothing seals.
    pub doubtful_flue: bool,
    /// The person does not know which heater they have.
    pub unknown_heater: bool,
    /// The home burns wood in a stove nobody has named.
    pub unnamed_stove: bool,
    /// Share of the floor that is kept warm, `0.0..=1.0` (1.0 is all of it).
    pub heated_fraction: f64,
    /// Walls shared with a heated neighbour, so no heat crosses them. Same
    /// order as `window_area_m2`.
    pub shared_sides: [bool; 4],
    /// False under another home.
    pub roof_exposed: bool,
    /// False over another home.
    pub floor_exposed: bool,
    /// A side built differently from `walls`, as a family's own extension is.
    /// Same order as `window_area_m2`.
    pub side_walls: [Option<Vec<Layer>>; 4],
    /// Floors of the home. `floor_area_m2` is the total, so roof and ground
    /// floor are that divided by this.
    pub storeys: u8,
}
