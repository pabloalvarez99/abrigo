//! What surveyed households really burn, to hold the simulation against.

use crate::{Fuel, Source};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured {
    pub fuel: Fuel,
    /// Mean fuel energy used by one heater of that fuel in a year, kWh.
    pub annual_kwh: f64,
    /// Share of the zone's homes that heat only some rooms, not the whole house.
    pub rooms_only: f64,
    pub source: Source,
}

const SOURCE: Source = Source {
    name: "CDT/In-Data 2019, tables 75 and 76 (survey of 2018, by thermal zone)",
    url: "https://www.energia.gob.cl/sites/default/files/documentos/informe_final_caracterizacion_residencial_2018.pdf",
    date: "2026-12-28",
    assumed: false,
};

/// For the usual heater of a city of [`crate::CITIES`]. Surveyed homes are of
/// all sizes and ages, not the reference house.
pub fn measured_heating(city: &str) -> Option<Measured> {
    let (fuel, annual_kwh, rooms_only) = match city {
        "santiago" => (Fuel::Kerosene, 942.0, 0.903),
        "concepcion" => (Fuel::Firewood, 7217.0, 0.369),
        "temuco" => (Fuel::Firewood, 12_456.0, 0.239),
        "puerto-montt" => (Fuel::Firewood, 21_405.0, 0.169),
        "coyhaique" => (Fuel::Firewood, 17_429.0, 0.285),
        _ => return None,
    };
    Some(Measured {
        fuel,
        annual_kwh,
        rooms_only,
        source: SOURCE,
    })
}
