// One number that depends on every bit of a set of assessments. Included by
// the native and WASM determinism examples.

#[path = "../../fixture/mod.rs"]
mod fixture;

use abrigo_catalog::Fuel;
use abrigo_thermal::assess;
use abrigo_thermal::safety::{Flames, Measure};

/// How many assessments the number covers.
pub const CASES: usize = 3;

pub fn digest() -> u64 {
    let climate = fixture::winter();
    let cases: [(Fuel, bool, &[Measure]); CASES] = [
        (Fuel::Lpg, false, &[Measure::CeilingInsulation]),
        (Fuel::Firewood, true, &[Measure::WallInsulation]),
        (
            Fuel::Kerosene,
            false,
            &[
                Measure::HeatPump,
                Measure::Ventilation,
                Measure::Draughtproofing,
            ],
        ),
    ];
    // FNV-1a over the debug text, which prints every f64 exactly.
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for (fuel, flued, measures) in cases {
        let mut spec = fixture::house(fuel, flued);
        if flued {
            spec.heated_fraction = 0.46;
        }
        let out = assess(&climate, &spec, Flames::default(), measures, &|_| {
            Some(100.0)
        });
        for byte in format!("{out:?}").bytes() {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
        }
    }
    hash
}
