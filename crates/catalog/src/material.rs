//! Thermal properties of building materials.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub name: &'static str,
    /// W/mK.
    pub conductivity: f64,
    /// kg/m3.
    pub density: f64,
    /// J/kgK.
    pub specific_heat: f64,
    /// Water vapour resistance relative to still air (mu).
    pub vapour_resistance: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub material: Material,
    pub thickness_m: f64,
}

impl Layer {
    /// `thickness_mm` in millimetres.
    pub const fn new(material: Material, thickness_mm: f64) -> Self {
        Layer {
            material,
            thickness_m: thickness_mm / 1000.0,
        }
    }
}

/// Design values in the style of ISO 10456 / NCh853.
pub mod materials {
    use super::Material;

    const fn m(name: &'static str, k: f64, rho: f64, c: f64, mu: f64) -> Material {
        Material {
            name,
            conductivity: k,
            density: rho,
            specific_heat: c,
            vapour_resistance: mu,
        }
    }

    /// Conductivity from the Spanish Catálogo de Elementos Constructivos
    /// (1770-2000 kg/m3); heat capacity and vapour resistance assumed.
    pub const ADOBE: Material = m("adobe", 1.1, 1885.0, 1000.0, 10.0);
    pub const BRICK: Material = m("brick", 0.6, 1400.0, 840.0, 10.0);
    pub const CONCRETE: Material = m("concrete", 1.63, 2400.0, 1000.0, 80.0);
    pub const CEMENT_PLASTER: Material = m("cement plaster", 1.4, 2000.0, 1000.0, 25.0);
    pub const TIMBER: Material = m("pine timber", 0.104, 410.0, 1600.0, 50.0);
    pub const PLYWOOD_OSB: Material = m("wood panel", 0.13, 650.0, 1700.0, 50.0);
    pub const FIBRE_CEMENT: Material = m("fibre cement", 0.23, 1000.0, 1000.0, 50.0);
    pub const GYPSUM_BOARD: Material = m("gypsum board", 0.26, 870.0, 840.0, 10.0);
    pub const MINERAL_WOOL: Material = m("glass wool", 0.041, 14.0, 840.0, 1.0);
    pub const EPS: Material = m("expanded polystyrene", 0.043, 10.0, 1400.0, 60.0);
    pub const METAL_SHEET: Material = m("steel roofing sheet", 50.0, 7800.0, 450.0, 100_000.0);
    /// Unventilated cavity of about 90 mm, as an equivalent solid (R = 0.16 m2K/W).
    pub const AIR_GAP: Material = m("air gap", 0.56, 1.2, 1005.0, 1.0);
}
