//! What each improvement costs for a given house, CLP with a range.
//!
//! Keys are the measure ids of `abrigo-thermal`. Quantities follow the build-ups
//! that crate simulates: 120 mm glass wool above the ceiling, 50 mm EPS on the
//! walls or floor, double glazing in place of the windows.

use crate::{HouseSpec, Source, UF_CLP as UF};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cost {
    pub lo: f64,
    pub mid: f64,
    pub hi: f64,
    pub source: Source,
}

// Every range mixes a published figure with quantities or ends of our own, so
// all of them are marked assumed; the name says where the unit price is from.
const MINVU: Source = Source {
    name: "Unit prices: MINVU DS27, Región Metropolitana 2025; quantities and range ours",
    url: "https://www.minvu.gob.cl/wp-content/uploads/2025/03/TABLA-DE-PRECIOS-REFERENCIALES-DS-27-REGION-METROPOLITANA.pdf",
    date: "2026-12-28",
    assumed: true,
};

const MARKET: Source = Source {
    name: "Installed prices: Jobbing 2026 and MINVU DS27; middle value ours",
    url: "https://www.jobbing.cl/precios/aislar-termicamente-casa-precio",
    date: "2026-12-28",
    assumed: true,
};

const GUESS: Source = Source {
    name: "Estimate: get a quote",
    url: "https://github.com/pabloalvarez99/abrigo",
    date: "2026-12-28",
    assumed: true,
};

fn times(quantity: f64, lo: f64, mid: f64, hi: f64, source: Source) -> Cost {
    Cost {
        lo: quantity * lo,
        mid: quantity * mid,
        hi: quantity * hi,
        source,
    }
}

/// `None` for an id this catalog does not price.
pub fn measure_cost(id: &str, spec: &HouseSpec) -> Option<Cost> {
    let storeys = f64::from(spec.storeys.max(1));
    // What roof and ground floor each cover.
    let area = spec.floor_area_m2 / storeys;
    let windows: f64 = spec.window_area_m2.iter().sum();
    // Front, right, back, left: party walls are not insulated.
    let sides = [
        spec.width_m,
        area / spec.width_m,
        spec.width_m,
        area / spec.width_m,
    ];
    let exposed: f64 = sides
        .iter()
        .zip(spec.shared_sides)
        .filter(|&(_, shared)| !shared)
        .map(|(length, _)| length)
        .sum();
    let walls = (exposed * spec.ceiling_height_m * storeys - windows - spec.door_area_m2).max(0.0);
    // Metres of seal around windows and door, at 3 m of joint per m2 of window.
    let joints = 3.0 * windows + 6.0;
    Some(match id {
        "lower-thermostat" => times(1.0, 0.0, 0.0, 0.0, GUESS),
        "ceiling-insulation" => times(area, 0.16 * UF, 12_000.0, 24_000.0, MARKET),
        "wall-insulation" => times(walls, 1.2666 * UF, 60_000.0, 120_000.0, MINVU),
        // Insulation plus battens (lo), plus a new floor finish (mid).
        "floor-insulation" => times(area, 0.2226 * UF, 0.525 * UF, 30_000.0, MINVU),
        "double-glazing" => times(windows, 3.5876 * UF, 3.6891 * UF, 224_000.0, MINVU),
        "draughtproofing" => times(joints, 0.0523 * UF, 0.19 * UF, 0.28 * UF, MINVU),
        // Permanent wall vents, never a fan: two to five of them (count assumed).
        "ventilation" => times(1.0067 * UF, 2.0, 3.0, 5.0, MINVU),
        // Stopping a fire indoors costs nothing to buy.
        "remove-brazier" | "remove-second-stove" => times(1.0, 0.0, 0.0, 0.0, GUESS),
        // Moving the water heater outdoors needs a licensed installer.
        "water-heater-outside" => times(1.0, 80_000.0, 200_000.0, 400_000.0, GUESS),
        "night-curtains" => times(windows, 8_000.0, 15_000.0, 30_000.0, GUESS),
        "co-alarm" => times(1.0, 15_000.0, 22_000.0, 35_000.0, GUESS),
        "electric-heater" => times(1.0, 29_000.0, 60_000.0, 150_000.0, GUESS),
        "heat-pump" => times(1.0, 450_000.0, 650_000.0, 900_000.0, GUESS),
        "flued-heater" => times(1.0, 350_000.0, 500_000.0, 750_000.0, GUESS),
        _ => return None,
    })
}
