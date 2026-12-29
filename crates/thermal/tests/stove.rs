//! A stove that gives little heat must never end with the house closed up more.

#[path = "../fixture/mod.rs"]
mod fixture;

use abrigo_catalog::{Fuel, WOOD_STOVES};
use abrigo_thermal::safety::{Answer, Flames, Measure, Reason};
use abrigo_thermal::{Assessment, Variant, assess_with, set_wood_stove};
use fixture::{house, winter};

const WORKS: [Measure; 5] = [
    Measure::Draughtproofing,
    Measure::CeilingInsulation,
    Measure::WallInsulation,
    Measure::FloorInsulation,
    Measure::DoubleGlazing,
];

fn run(kind: Option<&str>) -> (Assessment, bool) {
    planned(kind, &WORKS)
}

fn planned(kind: Option<&str>, works: &[Measure]) -> (Assessment, bool) {
    let flames = Flames {
        brazier: Answer::No,
        other_stove: Answer::No,
        gas_cooker: Answer::No,
        water_heater: Answer::No,
        vents: Answer::Yes,
        co_alarm: Answer::Yes,
        flue_checked: Answer::Yes,
    };
    let mut spec = house(Fuel::Firewood, true);
    let mut variants = Variant::prior(&spec);
    set_wood_stove(&mut spec, &mut variants, kind, "puerto-montt");
    let out = assess_with(&winter(), &spec, flames, works, &|_| Some(60.0), variants);
    (out, spec.open_stove)
}

#[test]
fn only_an_identified_closed_stove_lets_the_house_be_closed() {
    let best = run(Some("certified")).0.applied;
    assert!(!best.is_empty());
    let unknown = [None, Some("a stove we never heard of")];
    for kind in WOOD_STOVES.iter().map(|s| Some(s.id)).chain(unknown) {
        let (out, open) = run(kind);
        let closing: Vec<Measure> = out
            .applied
            .iter()
            .copied()
            .filter(|m| m.may_seal())
            .collect();
        assert!(closing.iter().all(|m| best.contains(m)), "{kind:?}");
        if open {
            assert!(closing.is_empty(), "{kind:?}: {closing:?}");
            assert!(
                out.blocked.iter().any(|b| b.1 == Reason::OpenStove),
                "{kind:?}"
            );
        } else {
            assert!(!closing.is_empty(), "{kind:?}");
        }
    }
    for id in ["salamander", "fireplace"] {
        assert!(run(Some(id)).1, "{id}");
    }
    assert!(run(None).1);
}

#[test]
fn not_knowing_the_stove_widens_the_fuel_range() {
    let width = |kind| {
        // The house as it is: no works.
        let kwh = planned(kind, &[]).0.monthly_kwh;
        assert!(kwh.lo <= kwh.mid && kwh.mid <= kwh.hi);
        kwh.hi / kwh.lo
    };
    assert!(width(None) > 1.3 * width(Some("single")));
    // A worse stove burns more for the same home.
    let burns = |id| planned(Some(id), &[]).0.monthly_kwh.mid;
    assert!(burns("salamander") > 1.3 * burns("double"));
}
