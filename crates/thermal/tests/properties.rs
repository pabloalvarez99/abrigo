//! Properties over random houses, fires and answers. Numbers in the names are
//! those of the ten invariants: 1 the life rule, 2 turning down, 5 sound
//! ranges, 6 insulation never hurts.

#[path = "../fixture/mod.rs"]
#[allow(dead_code)]
mod fixture;
#[path = "../fixture/strategies.rs"]
mod strategies;

use abrigo_catalog::{Fuel, HouseSpec, Layer, materials};
use abrigo_thermal::safety::{Answer, Combustion, Flames, MIN_HEALTHY_C, Measure, review};
use abrigo_thermal::sim::Tune;
use abrigo_thermal::{Assessment, Range, Variant, assess_with, monthly_heating_kwh_with};
use proptest::prelude::*;
use strategies::{check, flames, flued_often, home, measures, weather};

/// Work that may cut air, listed by hand: the rule must not be able to narrow it.
const CLOSING: [Measure; 5] = [
    Measure::CeilingInsulation,
    Measure::WallInsulation,
    Measure::FloorInsulation,
    Measure::DoubleGlazing,
    Measure::Draughtproofing,
];

/// The life rule written again, without using the engine's: whether a plan that
/// closes up the house leaves every fire and the air solved.
fn solved(main: Combustion, flames: Flames, second_in_spec: bool, plan: &[Measure]) -> bool {
    let has = |m| plan.contains(&m);
    let main = if has(Measure::ElectricHeater) || has(Measure::HeatPump) {
        Combustion::None
    } else if has(Measure::FluedHeater) {
        Combustion::Flued
    } else {
        main
    };
    let may = |a: Answer| a != Answer::No;
    let brazier = may(flames.brazier) && !has(Measure::RemoveBrazier);
    let second = (may(flames.other_stove) || second_in_spec) && !has(Measure::RemoveSecondStove);
    let water = may(flames.water_heater) && !has(Measure::WaterHeaterOutside);
    // Today's flue must have been checked; one the plan installs is new.
    let unchecked = main == Combustion::Flued
        && !has(Measure::FluedHeater)
        && flames.flue_checked != Answer::Yes;
    if main == Combustion::Indoors || brazier || second || water || unchecked {
        return false;
    }
    let vented = flames.vents == Answer::Yes;
    let alarmed = flames.co_alarm == Answer::Yes;
    if may(flames.gas_cooker) {
        vented && alarmed
    } else {
        (vented || has(Measure::Ventilation))
            && (main != Combustion::Flued || alarmed || has(Measure::CoAlarm))
    }
}

fn burns(spec: &HouseSpec) -> Combustion {
    if spec.open_stove && spec.heater.fuel == Fuel::Firewood {
        return Combustion::Indoors;
    }
    match (spec.heater.fuel.is_combustion(), spec.heater.flued) {
        (false, _) => Combustion::None,
        (true, true) => Combustion::Flued,
        (true, false) => Combustion::Indoors,
    }
}

/// Whether the closed-up house still burns today's heater through its flue.
fn keeps_flue(main: Combustion, plan: &[Measure]) -> bool {
    main == Combustion::Flued
        && ![
            Measure::ElectricHeater,
            Measure::HeatPump,
            Measure::FluedHeater,
        ]
        .iter()
        .any(|m| plan.contains(m))
}

fn ranges(a: &Assessment) -> Vec<(&'static str, Range)> {
    let mut all = vec![
        ("indoor", a.indoor_c),
        ("indoor before", a.indoor_before_c),
        ("coldest", a.indoor_coldest_c),
        ("coldest before", a.indoor_coldest_before_c),
        ("heating", a.comfort.heating_c),
        ("roof loss", a.loss_w.roof),
        ("wall loss", a.loss_w.walls),
        ("window loss", a.loss_w.windows),
        ("floor loss", a.loss_w.floor),
        ("air loss", a.loss_w.air),
        ("kwh", a.monthly_kwh),
        ("warmer", a.warmer_c),
        ("humidity", a.humidity.indoor_rh),
        ("humidity before", a.humidity_before.indoor_rh),
    ];
    all.extend(a.monthly_clp.map(|r| ("clp", r)));
    all.extend(a.saving_clp.map(|r| ("saving", r)));
    all
}

fn assess(spec: &HouseSpec, flames: Flames, wanted: &[Measure], offset: f64) -> Assessment {
    let climate = weather(fixture::winter(), offset);
    let price = |fuel| {
        Some(if fuel == Fuel::Electricity {
            220.0
        } else {
            80.0
        })
    };
    assess_with(&climate, spec, flames, wanted, &price, Variant::prior(spec))
}

#[test]
fn p1_review_never_closes_a_house_with_a_fire_unsolved() {
    check(
        "p1",
        2000,
        [
            "closing",
            "closing-checked-flue",
            "closing-gas-cooker",
            "turning-down",
        ],
        (
            prop_oneof![
                1 => Just(Combustion::None),
                2 => Just(Combustion::Flued),
                1 => Just(Combustion::Indoors),
            ],
            flames(),
            prop_oneof![
                1 => proptest::option::of(any::<f64>()),
                // Around the healthy minimum, where the thermostat rule turns.
                2 => (10.0..25.0f64).prop_map(Some),
            ],
            prop_oneof![
                1 => proptest::collection::vec(proptest::sample::select(Measure::ALL.to_vec()), 0..30),
                3 => measures(),
            ],
        ),
        |(main, flames, indoor, wanted)| {
            let r = review(main, flames, indoor, &wanted);
            let plan = r.plan.measures();
            let closes = plan.iter().any(|m| CLOSING.contains(m)) || r.plan.leakage_factor() < 1.0;
            if closes {
                prop_assert!(solved(main, flames, false, plan), "{plan:?}");
            }
            if plan.contains(&Measure::LowerThermostat) {
                prop_assert!(indoor.is_some_and(|t| t >= MIN_HEALTHY_C), "{indoor:?}");
                prop_assert_eq!(plan.last(), Some(&Measure::LowerThermostat));
            }
            Ok([
                closes,
                closes && keeps_flue(main, plan),
                closes && flames.gas_cooker != Answer::No,
                plan.contains(&Measure::LowerThermostat),
            ])
        },
    );
}

#[test]
fn p1_assess_never_closes_a_house_with_a_fire_unsolved() {
    check(
        "p1",
        48,
        ["closing", "closing-checked-flue", "closing-gas-cooker"],
        (flued_often(), flames(), measures(), -6.0..8.0f64),
        |(spec, flames, wanted, offset)| {
            let a = assess(&spec, flames, &wanted, offset);
            let closes = a.applied.iter().any(|m| CLOSING.contains(m));
            if closes {
                prop_assert!(
                    solved(burns(&spec), flames, spec.other_indoor_flame, &a.applied),
                    "{:?}",
                    a.applied
                );
            }
            Ok([
                closes,
                closes && keeps_flue(burns(&spec), &a.applied),
                closes && flames.gas_cooker != Answer::No,
            ])
        },
    );
}

#[test]
fn p2_turning_down_is_last_and_never_leaves_a_cold_hour() {
    check(
        "p2",
        48,
        ["turned-down"],
        (home(), measures(), -2.0..12.0f64),
        |(spec, wanted, offset)| {
            let mut wanted = wanted;
            wanted.push(Measure::LowerThermostat);
            let a = assess(
                &spec,
                Flames {
                    brazier: Answer::No,
                    other_stove: Answer::No,
                    gas_cooker: Answer::No,
                    water_heater: Answer::No,
                    vents: Answer::Yes,
                    co_alarm: Answer::Yes,
                    flue_checked: Answer::Yes,
                },
                &wanted,
                offset,
            );
            if a.applied.contains(&Measure::LowerThermostat) {
                prop_assert_eq!(a.applied.last(), Some(&Measure::LowerThermostat));
                prop_assert!(
                    a.indoor_coldest_c.lo >= MIN_HEALTHY_C,
                    "{:?}",
                    a.indoor_coldest_c
                );
            }
            Ok([a.applied.contains(&Measure::LowerThermostat)])
        },
    );
}

#[test]
fn p5_every_range_is_finite_ordered_and_keeps_its_doubt() {
    check(
        "p5",
        48,
        ["something-to-heat"],
        (home(), flames(), measures(), -12.0..14.0f64),
        |(spec, flames, wanted, offset)| {
            let a = assess(&spec, flames, &wanted, offset);
            prop_assert!(a.outdoor_c.is_finite());
            for (name, r) in ranges(&a) {
                prop_assert!(
                    r.lo.is_finite() && r.mid.is_finite() && r.hi.is_finite(),
                    "{name} {r:?}"
                );
                prop_assert!(r.lo <= r.mid && r.mid <= r.hi, "{name} {r:?}");
            }
            // Nobody measured the house: where there is something to heat, the
            // figure may not collapse to one number, even with the heater flat out.
            let kwh = a.monthly_kwh;
            prop_assert!(kwh.mid < 50.0 || kwh.hi > 1.05 * kwh.lo, "{kwh:?}");
            Ok([a.monthly_kwh.mid >= 50.0])
        },
    );
}

#[test]
fn p6_more_insulation_never_needs_more_heat() {
    check(
        "p6",
        48,
        ["heat-to-save"],
        (home(), -10.0..3.0f64, 10.0..150.0f64, 0..3usize),
        |(spec, offset, mm, part)| {
            let climate = weather(fixture::winter(), offset);
            let tune = Tune {
                leakage: 1.0,
                conduction: [1.0; 4],
                setpoint: 0.0,
            };
            let july = |spec: &HouseSpec| {
                monthly_heating_kwh_with(&climate, spec, &tune, abrigo_thermal::Habit::Usual, 7)
            };
            // A flat under another has no ceiling to insulate.
            prop_assume!(part != 0 || spec.roof_exposed);
            let mut better = spec.clone();
            let layer = Layer::new(materials::MINERAL_WOOL, mm);
            match part {
                0 => better.ceiling.push(layer),
                1 => {
                    better.walls.push(layer);
                    for side in better.side_walls.iter_mut().flatten() {
                        side.push(layer);
                    }
                }
                _ => better.glazing.u *= 1.0 - mm / 300.0,
            }
            let (before, after) = (july(&spec), july(&better));
            // Cold months only: on mild ones a sunlit wall gains heat, and insulating
            // it can raise a heating figure of a few kWh. The page rounds to 10 kWh.
            prop_assert!(
                after <= before + 1.0 + 0.002 * before,
                "part {part}: {before} -> {after}"
            );
            Ok([before > 10.0])
        },
    );
}
