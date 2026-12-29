// Generators shared by the property tests. Included with `#[path]` beside
// `fixture/mod.rs`.
// Each crate uses its own part of them.
#![allow(dead_code)]

use abrigo_catalog::{Climate, HEATERS, HouseSpec, houses};
use abrigo_thermal::safety::{Answer, Flames, Measure};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

/// `fast` cases in the everyday suite; `PROPTEST_CASES` asks for more
/// (`scripts/properties-long.sh`). Failing seeds are kept in the repository.
pub fn config(fast: u32) -> ProptestConfig {
    let times: u32 = std::env::var("PROPERTIES_TIMES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    ProptestConfig {
        cases: fast * times,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/properties.proptest-regressions",
        ))),
        ..ProptestConfig::default()
    }
}

pub fn answer() -> impl Strategy<Value = Answer> {
    prop_oneof![Just(Answer::No), Just(Answer::Yes), Just(Answer::Unknown)]
}

/// Half the time nothing else burns and vents and alarm are there, so that the
/// allowed side of the rule is exercised too.
pub fn flames() -> impl Strategy<Value = Flames> {
    let any = (
        answer(),
        answer(),
        answer(),
        answer(),
        answer(),
        answer(),
        answer(),
    )
        .prop_map(
            |(brazier, other_stove, gas_cooker, water_heater, vents, co_alarm, flue_checked)| {
                Flames {
                    flue_checked,
                    brazier,
                    other_stove,
                    gas_cooker,
                    water_heater,
                    vents,
                    co_alarm,
                }
            },
        );
    let clear = Flames {
        brazier: Answer::No,
        other_stove: Answer::No,
        gas_cooker: Answer::No,
        water_heater: Answer::No,
        vents: Answer::Yes,
        co_alarm: Answer::Yes,
        flue_checked: Answer::Yes,
    };
    // And all solved but the flue, which alone must be enough to close nothing.
    let flue = answer().prop_map(move |flue_checked| Flames {
        flue_checked,
        ..clear
    });
    prop_oneof![2 => any, 1 => Just(clear), 1 => flue]
}

pub fn measures() -> impl Strategy<Value = Vec<Measure>> {
    proptest::sample::subsequence(Measure::ALL.to_vec(), 0..=Measure::ALL.len()).prop_shuffle()
}

/// A catalog house with any catalog heater (or an odd one) and other sizes,
/// leakiness, power and heated share.
pub fn home() -> impl Strategy<Value = HouseSpec> {
    (
        0..houses().len(),
        0..HEATERS.len(),
        0.6..1.8f64,
        0.5..1.8f64,
        0.2..=1.0f64,
        0.4..2.5f64,
        (
            any::<bool>(),
            proptest::bool::weighted(0.15),
            proptest::bool::weighted(0.15),
        ),
    )
        .prop_map(
            |(house, heater, size, leak, heated, power, (flip, second, open))| {
                let mut spec = houses()[house].spec.clone();
                spec.heater = HEATERS[heater].heater;
                spec.heater.max_w *= power;
                if flip {
                    spec.heater.flued = !spec.heater.flued;
                }
                spec.floor_area_m2 *= size;
                spec.ach50 *= leak;
                spec.ach50_range = (spec.ach50_range.0 * leak, spec.ach50_range.1 * leak);
                spec.heated_fraction = heated;
                spec.other_indoor_flame = second;
                // A salamander or an open fireplace.
                spec.open_stove = open;
                spec
            },
        )
}

/// The made-up winter, colder or much milder.
pub fn weather(base: Climate, offset: f64) -> Climate {
    let mut climate = base;
    for h in &mut climate.hours {
        h.temp_c += offset;
    }
    climate
}
