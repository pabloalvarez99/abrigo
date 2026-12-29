//! The heaters Chilean homes actually use (CDT/In-Data 2019, table 61).

use crate::{Fuel, Heater, Source};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeaterKind {
    pub id: &'static str,
    pub name_es: &'static str,
    pub name_en: &'static str,
    pub heater: Heater,
    /// Output and efficiency are our estimates.
    pub source: Source,
}

const fn kind(
    id: &'static str,
    name_es: &'static str,
    name_en: &'static str,
    fuel: Fuel,
    flued: bool,
    efficiency: f64,
    max_w: f64,
) -> HeaterKind {
    HeaterKind {
        id,
        name_es,
        name_en,
        heater: Heater {
            fuel,
            flued,
            efficiency,
            max_w,
        },
        source: Source {
            name: "Typical rating, estimated",
            url: "https://github.com/pabloalvarez99/abrigo",
            date: "2026-12-28",
            assumed: true,
        },
    }
}

/// Most common main heater first (national figures).
#[rustfmt::skip]
pub const HEATERS: [HeaterKind; 7] = [
    // 0.60: a double-chamber stove (CDT/In-Data 2019, p. 281), only until
    // the kind is set from `WOOD_STOVES`, which also covers «I do not know».
    kind("wood", "Estufa a leña con cañón", "Wood stove with flue", Fuel::Firewood, true, 0.60, 8000.0),
    kind("lpg", "Estufa a gas (balón)", "Portable gas heater", Fuel::Lpg, false, 1.0, 4200.0),
    kind("kerosene", "Estufa a parafina", "Portable paraffin heater", Fuel::Kerosene, false, 1.0, 2800.0),
    kind("electric", "Estufa eléctrica", "Electric heater", Fuel::Electricity, false, 1.0, 2000.0),
    kind("pellet", "Estufa a pellet", "Pellet stove", Fuel::Pellet, true, 0.85, 8000.0),
    kind("lpg-flued", "Estufa a gas con salida al exterior", "Flued gas heater", Fuel::Lpg, true, 0.85, 4000.0),
    kind("brazier", "Brasero", "Charcoal brazier", Fuel::Charcoal, false, 1.0, 3000.0),
];

/// The most common main heater where `city` is (CDT table 61, by thermal zone).
pub fn usual_heater(city: &str) -> &'static HeaterKind {
    let id = if city == "santiago" {
        "kerosene"
    } else {
        "wood"
    };
    HEATERS.iter().find(|h| h.id == id).unwrap_or(&HEATERS[0])
}
