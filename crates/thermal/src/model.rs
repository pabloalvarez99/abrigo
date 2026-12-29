//! Geometry and materials of a building, in SI units.

use crate::optics::Glazing;

/// One layer of a construction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub thickness: f64,
    pub conductivity: f64,
    pub density: f64,
    pub specific_heat: f64,
}

impl Layer {
    /// A layer that only resists heat: an air gap, or glass seen as a whole.
    pub fn resistance(r: f64) -> Self {
        Self {
            thickness: r,
            conductivity: 1.0,
            density: 0.0,
            specific_heat: 0.0,
        }
    }
}

/// What a surface is, used to report where the heat goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Element {
    Wall,
    Roof,
    Floor,
    Window,
    Door,
    Interior,
}

/// What the outer face of a surface touches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outside {
    /// Outdoor air, sun and sky.
    Air,
    /// A temperature held fixed, °C.
    Fixed(f64),
    /// Another zone.
    Zone(usize),
    Adiabatic,
}

/// Exterior convection class (ASHRAE 1981 surface roughness correlations).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finish {
    Rough,
    Glass,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Surface {
    pub element: Element,
    pub zone: usize,
    pub outside: Outside,
    /// m².
    pub area: f64,
    /// Radians; 0 faces up, π/2 is a wall, π faces down.
    pub tilt: f64,
    /// Radians clockwise from north.
    pub azimuth: f64,
    /// Ordered from outside to inside.
    pub layers: Vec<Layer>,
    pub absorptance_out: f64,
    pub absorptance_in: f64,
    pub emissivity_out: f64,
    pub emissivity_in: f64,
    pub finish: Finish,
    pub glazing: Option<Glazing>,
}

impl Surface {
    /// An opaque surface with ordinary paint: absorptance 0.6, emissivity 0.9.
    pub fn opaque(element: Element, area: f64, layers: Vec<Layer>) -> Self {
        let tilt = match element {
            Element::Roof => 0.0,
            Element::Floor => std::f64::consts::PI,
            _ => std::f64::consts::FRAC_PI_2,
        };
        Self {
            element,
            zone: 0,
            outside: Outside::Air,
            area,
            tilt,
            azimuth: 0.0,
            layers,
            absorptance_out: 0.6,
            absorptance_in: 0.6,
            emissivity_out: 0.9,
            emissivity_in: 0.9,
            finish: Finish::Rough,
            glazing: None,
        }
    }

    /// A window with whole-unit U-value `u` (W/m²K, including the standard
    /// films 21 outside and 8.29 inside).
    pub fn window(area: f64, u: f64, glazing: Glazing) -> Self {
        let core = (1.0 / u - 1.0 / 21.0 - 1.0 / 8.29).max(1e-3);
        Self {
            emissivity_out: 0.84,
            emissivity_in: 0.84,
            finish: Finish::Glass,
            glazing: Some(glazing),
            ..Self::opaque(Element::Window, area, vec![Layer::resistance(core)])
        }
    }
}

/// Air exchange with outdoors through the envelope.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Leakage {
    /// Fixed air changes per hour.
    Constant(f64),
    /// Sherman-Grimsrud: flow (L/s) = `ela_cm2` · √(`cs`·ΔT + `cw`·v²).
    Ela { ela_cm2: f64, cs: f64, cw: f64 },
}

impl Leakage {
    /// From a blower-door result (air changes at 50 Pa), for a one-storey
    /// house with suburban shelter (ASHRAE stack and wind coefficients).
    pub fn from_ach50(ach50: f64, volume: f64) -> Self {
        let q50 = ach50 * volume / 3600.0;
        let q4 = q50 * libm::pow(4.0 / 50.0, 0.65);
        let ela_m2 = q4 / libm::sqrt(2.0 * 4.0 / 1.2);
        Leakage::Ela {
            ela_cm2: ela_m2 * 1e4,
            cs: 0.000_145,
            cw: 0.000_104,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zone {
    /// m³.
    pub volume: f64,
    /// Heat capacity of furniture and contents, J/K.
    pub furniture: f64,
    pub leakage: Leakage,
    /// An unused space such as an attic: its heat flows are not reported as
    /// losses of the house.
    pub buffer: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Building {
    pub zones: Vec<Zone>,
    pub surfaces: Vec<Surface>,
    /// Sets air density, m above sea level.
    pub elevation: f64,
    /// Air circulating between zones, such as through an open door.
    pub mixing: Vec<Mixing>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mixing {
    pub zones: (usize, usize),
    /// Flow each way, m³/s.
    pub flow: f64,
}

impl Building {
    /// kg/m³ near 20 °C at this elevation.
    pub fn air_density(&self) -> f64 {
        1.2 * libm::exp(-self.elevation / 8434.0)
    }
}
