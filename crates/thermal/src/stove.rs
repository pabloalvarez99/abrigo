//! Which wood stove: what it does to the fuel figures and to what may be
//! advised.

use abrigo_catalog::{Fuel, HouseSpec, WOOD_STOVES, unknown_stove_efficiency, wood_stove_shares};

use crate::Variant;

/// Puts the answer to «which stove do you have?» into the house and the
/// guesses about it. `kind` is an id of [`WOOD_STOVES`]; `None`, or one not in
/// it, is «I do not know»: every kind found in `city` stays possible, the fuel
/// range widens, and nothing seals around it, since it could be an open one.
/// A home that does not burn wood is left alone.
pub fn set_wood_stove(
    spec: &mut HouseSpec,
    variants: &mut [Variant; 3],
    kind: Option<&str>,
    city: &str,
) {
    if spec.heater.fuel != Fuel::Firewood {
        return;
    }
    let known = WOOD_STOVES.iter().find(|s| Some(s.id) == kind);
    let ((low, high), open) = match known {
        Some(s) => (s.efficiency, s.open),
        None => (unknown_stove_efficiency(), true),
    };
    // Fuel goes as 1 / efficiency, so the middle is a harmonic mean: of the
    // city's own mix when nobody knows and it was counted.
    let middle = match (known, wood_stove_shares(city)) {
        (None, Some(shares)) => {
            let fuel: f64 = WOOD_STOVES
                .iter()
                .zip(shares)
                .map(|(s, n)| n * 2.0 / (s.efficiency.0 + s.efficiency.1))
                .sum();
            shares.iter().sum::<f64>() / fuel
        }
        _ => 2.0 / (1.0 / low + 1.0 / high),
    };
    spec.heater.efficiency = middle;
    spec.open_stove = open;
    spec.unnamed_stove = known.is_none();
    // The frugal end burns in the best stove, the costly end in the worst.
    for (v, efficiency) in variants.iter_mut().zip([high, middle, low]) {
        v.efficiency = efficiency / middle;
    }
}
