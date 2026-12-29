//! What a unit of each fuel costs, per city, and how much heat it holds.

use crate::{Fuel, Source};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Price {
    /// CLP per sale unit, VAT included.
    pub clp_per_unit: f64,
    pub unit: &'static str,
    /// Lower heating value of one unit.
    pub kwh_per_unit: f64,
    pub source: Source,
}

impl Price {
    pub fn clp_per_kwh(&self) -> f64 {
        self.clp_per_unit / self.kwh_per_unit
    }
}

const fn source(name: &'static str, url: &'static str, assumed: bool) -> Source {
    Source {
        name,
        url,
        date: "2026-12-28",
        assumed,
    }
}

/// Median of the pump prices reported in December 2026, CLP per litre.
const KEROSENE: [(&str, f64); 5] = [
    ("santiago", 1487.0),
    ("concepcion", 1470.0),
    ("temuco", 1492.0),
    ("puerto-montt", 1518.0),
    ("coyhaique", 1578.5),
];

/// BT1 overhead-line energy charge for 180 kWh a month, CLP per kWh with VAT.
/// Concepción uses neighbouring Coronel, the closest tariff the source lists.
const ELECTRICITY: [(&str, f64); 5] = [
    ("santiago", 238.2),
    ("concepcion", 228.6),
    ("temuco", 303.3),
    ("puerto-montt", 256.2),
    ("coyhaique", 287.8),
];

fn of(table: &[(&str, f64); 5], city: &str) -> Option<f64> {
    table.iter().find(|(c, _)| *c == city).map(|&(_, v)| v)
}

/// `city` is a slug of [`crate::CITIES`]; `None` for an unknown one.
pub fn fuel_price(fuel: Fuel, city: &str) -> Option<Price> {
    let electricity = of(&ELECTRICITY, city)?;
    let price = |clp_per_unit, unit, kwh_per_unit, source| Price {
        clp_per_unit,
        unit,
        kwh_per_unit,
        source,
    };
    Some(match fuel {
        Fuel::Kerosene => price(
            of(&KEROSENE, city)?,
            "L",
            9.6,
            source(
                "CNE, Bencina en Línea (median of stations)",
                "https://www.bencinaenlinea.cl/",
                false,
            ),
        ),
        Fuel::Lpg => price(
            28_578.0 / 15.0,
            "kg",
            12.8,
            source(
                "15 kg cylinder, national average of distributor prices reported to CNE, via ValorHoy",
                "https://valorhoy.cl/gas-licuado",
                false,
            ),
        ),
        Fuel::Electricity => price(
            electricity,
            "kWh",
            1.0,
            source(
                "Distributor BT1 tariffs of November-December 2026, via indicadores.cl",
                "https://indicadores.cl/precio-kwh/",
                false,
            ),
        ),
        // Firewood is sold by volume and its moisture varies: an estimate.
        Fuel::Firewood => price(
            130.0,
            "kg",
            4.0,
            source(
                "Estimate from SERNAC firewood surveys, 25 % moisture",
                "https://www.sernac.cl/portal/604/w3-propertyvalue-7725.html",
                true,
            ),
        ),
        Fuel::Pellet => price(
            4990.0 / 15.0,
            "kg",
            4.8,
            source(
                "SERNAC, cheapest 15 kg bag in Coyhaique, June 2026",
                "https://www.sernac.cl/portal/604/w3-propertyvalue-7725.html",
                true,
            ),
        ),
        Fuel::Charcoal => price(
            1500.0,
            "kg",
            8.0,
            source("Estimate", "https://github.com/pabloalvarez99/abrigo", true),
        ),
    })
}
