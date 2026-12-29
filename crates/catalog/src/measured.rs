//! What surveyed households really burn, to hold the simulation against.

use crate::{Fuel, Source};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured {
    pub fuel: Fuel,
    /// Mean fuel energy used by one heater of that fuel in a year, kWh.
    pub annual_kwh: f64,
    /// Mean heating energy of a heating home in the zone, all its appliances
    /// together. Many burn a second fuel, so `annual_kwh` alone falls short of
    /// what one heater doing all the work would use.
    pub home_kwh: f64,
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

/// Table 75 by zone (ZT3 to ZT7): share of heating homes using each appliance
/// and its mean kWh a year. Order: LPG, natural gas, kerosene, firewood,
/// electric, pellet, central. Cells the survey leaves empty (under 30 cases)
/// count as zero, so the sums err low.
const USE: [[(f64, f64); 7]; 5] = [
    [
        (0.540, 1269.0),
        (0.069, 1368.0),
        (0.354, 942.0),
        (0.112, 3532.0),
        (0.241, 552.0),
        (0.001, 0.0),
        (0.033, 0.0),
    ],
    [
        (0.201, 1061.0),
        (0.001, 0.0),
        (0.104, 1561.0),
        (0.636, 7217.0),
        (0.099, 580.0),
        (0.009, 6430.0),
        (0.011, 0.0),
    ],
    [
        (0.077, 963.0),
        (0.003, 0.0),
        (0.103, 1470.0),
        (0.865, 12_456.0),
        (0.114, 533.0),
        (0.059, 6430.0),
        (0.022, 0.0),
    ],
    [
        (0.068, 1358.0),
        (0.0, 0.0),
        (0.050, 4526.0),
        (0.903, 21_405.0),
        (0.053, 0.0),
        (0.021, 6430.0),
        (0.015, 0.0),
    ],
    [
        (0.066, 3200.0),
        (0.430, 27_849.0),
        (0.039, 9356.0),
        (0.439, 17_429.0),
        (0.023, 0.0),
        (0.016, 6430.0),
        (0.122, 38_014.0),
    ],
];

/// For the usual heater of a city of [`crate::CITIES`]. Surveyed homes are of
/// all sizes and ages, not the reference house.
pub fn measured_heating(city: &str) -> Option<Measured> {
    let (zone, fuel, annual_kwh, rooms_only) = match city {
        "santiago" => (0, Fuel::Kerosene, 942.0, 0.903),
        "concepcion" => (1, Fuel::Firewood, 7217.0, 0.369),
        "temuco" => (2, Fuel::Firewood, 12_456.0, 0.239),
        "puerto-montt" => (3, Fuel::Firewood, 21_405.0, 0.169),
        "coyhaique" => (4, Fuel::Firewood, 17_429.0, 0.285),
        _ => return None,
    };
    Some(Measured {
        fuel,
        annual_kwh,
        home_kwh: USE[zone].iter().map(|(share, kwh)| share * kwh).sum(),
        rooms_only,
        source: SOURCE,
    })
}

/// Share of the floor a room-only household keeps warm (our assumption: the
/// living room and one bedroom).
const ROOMS_SHARE: f64 = 0.4;

/// Mean share of the floor heated in the zone of `city`, for
/// [`crate::HouseSpec::heated_fraction`]; `None` for an unknown city.
pub fn usual_heated_fraction(city: &str) -> Option<f64> {
    let rooms_only = measured_heating(city)?.rooms_only;
    Some(1.0 - rooms_only * (1.0 - ROOMS_SHARE))
}
