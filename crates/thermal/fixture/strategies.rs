// Generators shared by the property tests. Included with `#[path]` beside
// `fixture/mod.rs`.
// Each crate uses its own part of them.
#![allow(dead_code)]

use abrigo_catalog::{Climate, HEATERS, HouseSpec, houses};
use abrigo_thermal::safety::{Answer, Flames, Measure};
use proptest::prelude::*;
use proptest::test_runner::{FileFailurePersistence, TestCaseError, TestRunner};
use std::cell::Cell;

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

/// Runs a property and says, for each of its checks, in how many cases it really
/// had something to compare. A check that almost never does proves nothing:
/// under one case in twenty it fails.
pub fn check<S: Strategy, const N: usize>(
    test: &str,
    fast: u32,
    names: [&str; N],
    strategy: S,
    case: impl Fn(S::Value) -> Result<[bool; N], TestCaseError>,
) {
    let seen = Cell::new(0u64);
    let hits: [Cell<u64>; N] = std::array::from_fn(|_| Cell::new(0));
    let outcome = TestRunner::new(config(fast)).run(&strategy, |value| {
        let reached = case(value)?;
        seen.set(seen.get() + 1);
        for (hit, yes) in hits.iter().zip(reached) {
            hit.set(hit.get() + u64::from(yes));
        }
        Ok(())
    });
    if let Err(e) = outcome {
        panic!("{e}");
    }
    for (name, hit) in names.iter().zip(&hits) {
        println!("REACH {test} {name} {}/{}", hit.get(), seen.get());
        assert!(
            hit.get() * 20 >= seen.get(),
            "{test}: the check of {name} ran in {} of {} cases",
            hit.get(),
            seen.get()
        );
    }
}

pub fn answer() -> impl Strategy<Value = Answer> {
    prop_oneof![Just(Answer::No), Just(Answer::Yes), Just(Answer::Unknown)]
}

/// Any answers at all, or a house where everything is solved, with or without a
/// gas cooker, and at most one answer changed: each condition of the rule then
/// decides on its own, which uniform answers almost never let it do.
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
    let near = (
        prop_oneof![Just(Answer::No), Just(Answer::Yes), Just(Answer::Unknown)],
        proptest::option::weighted(0.4, (0..7usize, answer())),
    )
        .prop_map(|(gas_cooker, changed)| {
            let mut f = Flames {
                brazier: Answer::No,
                other_stove: Answer::No,
                gas_cooker,
                water_heater: Answer::No,
                vents: Answer::Yes,
                co_alarm: Answer::Yes,
                flue_checked: Answer::Yes,
            };
            if let Some((which, to)) = changed {
                *[
                    &mut f.brazier,
                    &mut f.other_stove,
                    &mut f.gas_cooker,
                    &mut f.water_heater,
                    &mut f.vents,
                    &mut f.co_alarm,
                    &mut f.flue_checked,
                ][which] = to;
            }
            f
        });
    prop_oneof![1 => any, 6 => near]
}

/// The measures that replace today's heater.
pub const REPLACERS: [Measure; 3] = [
    Measure::ElectricHeater,
    Measure::HeatPump,
    Measure::FluedHeater,
];

/// Any selection, or one that keeps today's heater, in any order.
pub fn measures() -> impl Strategy<Value = Vec<Measure>> {
    let kept: Vec<Measure> = Measure::ALL
        .into_iter()
        .filter(|m| !REPLACERS.contains(m))
        .collect();
    let most = kept.len();
    prop_oneof![
        1 => proptest::sample::subsequence(Measure::ALL.to_vec(), 0..=Measure::ALL.len()),
        3 => proptest::sample::subsequence(kept, 0..=most),
    ]
    .prop_shuffle()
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

/// A house from [`home`], half the time burning through a flue today, so that
/// the flue's own condition is reached.
pub fn flued_often() -> impl Strategy<Value = HouseSpec> {
    (home(), any::<bool>()).prop_map(|(mut spec, flue)| {
        if flue && spec.heater.fuel.is_combustion() {
            spec.heater.flued = true;
            spec.open_stove = false;
        }
        spec
    })
}

/// The made-up winter, colder or much milder.
pub fn weather(base: Climate, offset: f64) -> Climate {
    let mut climate = base;
    for h in &mut climate.hours {
        h.temp_c += offset;
    }
    climate
}
