//! The life rule, over every combination there is. This test blocks CI.

use abrigo_thermal::safety::{
    Answer, Combustion, Flames, MIN_HEALTHY_C, Measure, Reason, Warning, review,
};

const MAINS: [Combustion; 3] = [Combustion::None, Combustion::Flued, Combustion::Indoors];
const ANSWERS: [Answer; 3] = [Answer::No, Answer::Yes, Answer::Unknown];

fn all_flames() -> impl Iterator<Item = Flames> {
    ANSWERS.into_iter().flat_map(|brazier| {
        ANSWERS.into_iter().flat_map(move |other_stove| {
            ANSWERS.into_iter().flat_map(move |gas_cooker| {
                ANSWERS.into_iter().map(move |water_heater| Flames {
                    brazier,
                    other_stove,
                    gas_cooker,
                    water_heater,
                })
            })
        })
    })
}

/// What might cut air, listed here by hand so that nobody can narrow the rule
/// without this test noticing.
const WORK_ON_THE_ENVELOPE: [Measure; 5] = [
    Measure::CeilingInsulation,
    Measure::WallInsulation,
    Measure::FloorInsulation,
    Measure::DoubleGlazing,
    Measure::Draughtproofing,
];

/// A home warm enough not to matter to the flame rule.
const WARM: Option<f64> = Some(21.0);

/// Every main heater × every answer about the other four fires × every set of
/// measures: 3 × 81 × 32768 cases.
#[test]
fn no_combination_seals_a_house_without_solving_combustion_and_air() {
    let subsets: Vec<Vec<Measure>> = (0u32..1 << Measure::ALL.len())
        .map(|bits| {
            Measure::ALL
                .into_iter()
                .enumerate()
                .filter(|(i, _)| bits & (1 << i) != 0)
                .map(|(_, m)| m)
                .collect()
        })
        .collect();
    let (mut cases, mut sealed) = (0u32, 0u32);
    for main in MAINS {
        for flames in all_flames() {
            for wanted in &subsets {
                cases += 1;
                let r = review(main, flames, WARM, wanted);
                let plan = r.plan.measures();
                let has = |m| plan.contains(&m);

                // What burns after the plan, worked out here independently.
                let new_main = if has(Measure::ElectricHeater) || has(Measure::HeatPump) {
                    Combustion::None
                } else if has(Measure::FluedHeater) {
                    Combustion::Flued
                } else {
                    main
                };
                let brazier = flames.brazier != Answer::No && !has(Measure::RemoveBrazier);
                let second = flames.other_stove != Answer::No && !has(Measure::RemoveSecondStove);
                let water = flames.water_heater != Answer::No && !has(Measure::WaterHeaterOutside);
                let unsafe_fire = new_main == Combustion::Indoors || brazier || second || water;
                let needs_alarm = flames.gas_cooker != Answer::No || new_main == Combustion::Flued;

                let works = |m: &Measure| WORK_ON_THE_ENVELOPE.contains(m);
                if plan.iter().any(works) || r.plan.leakage_factor() < 1.0 {
                    sealed += 1;
                    assert!(!unsafe_fire, "{main:?} {flames:?} {wanted:?}");
                    assert!(has(Measure::Ventilation), "{main:?} {flames:?} {wanted:?}");
                    assert!(
                        !needs_alarm || has(Measure::CoAlarm),
                        "{main:?} {flames:?} {wanted:?}"
                    );
                    // Everything that makes it safe comes before any sealing.
                    let first = plan.iter().position(works).unwrap_or(plan.len());
                    assert!(plan[first..].iter().all(|m| works(m)
                        || !(m.replaces_heater_with().is_some()
                            || matches!(
                                m,
                                Measure::RemoveBrazier
                                    | Measure::RemoveSecondStove
                                    | Measure::WaterHeaterOutside
                                    | Measure::Ventilation
                                    | Measure::CoAlarm
                            ))));
                }
                if unsafe_fire {
                    assert!(r.plan.leakage_factor() >= 1.0);
                    assert!(r.plan.warnings().iter().any(|w| w.is_danger()));
                }
                // Anything left burning: no extraction, and say so.
                let burns = new_main != Combustion::None
                    || brazier
                    || second
                    || water
                    || flames.gas_cooker != Answer::No;
                let flue = new_main == Combustion::Flued || water;
                let warnings = r.plan.warnings();
                assert_eq!(
                    warnings.contains(&Warning::NoExtractorFlue),
                    flue,
                    "{main:?} {flames:?} {wanted:?}"
                );
                assert_eq!(warnings.contains(&Warning::NoExtractor), burns && !flue);
                // Nothing is lost or invented.
                assert_eq!(plan.len() + r.blocked.len(), wanted.len());
                assert!(
                    r.blocked
                        .iter()
                        .all(|(m, _)| wanted.contains(m) && !has(*m))
                );
            }
        }
    }
    assert_eq!(cases, 3 * 81 * 32_768);
    // The rule is not satisfied by refusing everything.
    assert!(sealed > 0);
}

#[test]
fn a_household_that_answers_nothing_is_assumed_to_have_every_fire() {
    let wanted = [
        Measure::Draughtproofing,
        Measure::Ventilation,
        Measure::CoAlarm,
    ];
    let r = review(Combustion::None, Flames::default(), WARM, &wanted);
    assert_eq!(r.blocked, [(Measure::Draughtproofing, Reason::Brazier)]);
}

#[test]
fn a_typical_paraffin_house_has_a_way_to_seal() {
    let flames = Flames {
        brazier: Answer::No,
        other_stove: Answer::No,
        gas_cooker: Answer::Yes,
        water_heater: Answer::No,
    };
    let r = review(
        Combustion::Indoors,
        flames,
        WARM,
        &[Measure::Draughtproofing],
    );
    assert_eq!(
        r.blocked,
        [(Measure::Draughtproofing, Reason::BurnsIndoors)]
    );
    let fixed = review(
        Combustion::Indoors,
        flames,
        WARM,
        &[
            Measure::Draughtproofing,
            Measure::Ventilation,
            Measure::CoAlarm,
            Measure::ElectricHeater,
        ],
    );
    assert!(fixed.blocked.is_empty());
    assert_eq!(
        fixed.plan.measures().last(),
        Some(&Measure::Draughtproofing)
    );
}

#[test]
fn every_text_exists_and_ids_round_trip() {
    for m in Measure::ALL {
        assert_eq!(Measure::from_id(m.id()), Some(m));
        assert!(!m.name_es().is_empty() && !m.name_en().is_empty());
    }
}

#[test]
fn insulation_saves_nothing_by_airtightness_yet_is_held_to_the_rule() {
    for m in [
        Measure::CeilingInsulation,
        Measure::WallInsulation,
        Measure::FloorInsulation,
    ] {
        assert_eq!(m.leakage_factor(), 1.0);
        let r = review(Combustion::Indoors, Flames::default(), WARM, &[m]);
        assert_eq!(r.blocked, [(m, Reason::BurnsIndoors)]);
    }
}

#[test]
fn no_text_offers_an_extractor_as_ventilation() {
    let v = Measure::Ventilation;
    assert!(v.name_es().contains("rejillas") && v.name_es().contains("no extractor"));
    assert!(v.name_en().contains("not an extractor"));
    assert!(Reason::NoVentilation.text_es().contains("no extractor"));
    assert!(
        Warning::NoExtractorFlue
            .text_es()
            .contains("No uses extractor")
    );
    assert!(Warning::NoExtractorFlue.text_es().contains("campana"));
    assert!(Warning::NoExtractorFlue.is_danger());
}

/// The cold rule, over every subset of measures and every kind of temperature.
#[test]
fn nobody_in_a_cold_home_is_told_to_turn_the_heating_down() {
    assert_eq!(MIN_HEALTHY_C, 18.0);
    let cold = [None, Some(f64::NAN), Some(-5.0), Some(14.5), Some(17.999)];
    let none = Flames {
        brazier: Answer::No,
        other_stove: Answer::No,
        gas_cooker: Answer::No,
        water_heater: Answer::No,
    };
    for bits in 0..1u32 << Measure::ALL.len() {
        let wanted: Vec<Measure> = Measure::ALL
            .into_iter()
            .enumerate()
            .filter_map(|(i, m)| (bits >> i & 1 == 1).then_some(m))
            .collect();
        let asked = wanted.contains(&Measure::LowerThermostat);
        for t in cold {
            let r = review(Combustion::None, none, t, &wanted);
            assert!(!r.plan.measures().contains(&Measure::LowerThermostat));
            assert_eq!(
                r.blocked
                    .contains(&(Measure::LowerThermostat, Reason::TooCold)),
                asked
            );
        }
        let r = review(Combustion::None, none, Some(18.0), &wanted);
        assert_eq!(r.plan.measures().contains(&Measure::LowerThermostat), asked);
    }
}

/// The orchestrator's cases, one by one.
#[test]
fn each_fire_is_handled_as_decided() {
    let none = Flames {
        brazier: Answer::No,
        other_stove: Answer::No,
        gas_cooker: Answer::No,
        water_heater: Answer::No,
    };
    let cooker = Flames {
        gas_cooker: Answer::Yes,
        ..none
    };
    let seal = Measure::Draughtproofing;
    let (vents, alarm) = (Measure::Ventilation, Measure::CoAlarm);
    let run = |main, flames, wanted: &[Measure]| review(main, flames, WARM, wanted);

    // A gas cooker: vents and alarm are requirements, and they go first.
    for (wanted, reason) in [
        (vec![seal], Reason::NoVentilation),
        (vec![seal, alarm], Reason::NoVentilation),
        (vec![seal, vents], Reason::NoCoAlarm),
    ] {
        let r = run(Combustion::None, cooker, &wanted);
        assert_eq!(r.blocked, [(seal, reason)]);
    }
    let r = run(Combustion::None, cooker, &[seal, vents, alarm]);
    assert_eq!(r.plan.measures(), [alarm, vents, seal]);
    let gas = Warning::GasCooker;
    assert!(r.plan.warnings().contains(&gas));
    assert!(gas.text_es().contains("La cocina nunca se sella"));

    // An unflued stove or a water heater indoors blocks, whatever else is done.
    for (main, flames, reason) in [
        (Combustion::Indoors, none, Reason::BurnsIndoors),
        (
            Combustion::None,
            Flames {
                other_stove: Answer::Yes,
                ..none
            },
            Reason::SecondStove,
        ),
        (
            Combustion::None,
            Flames {
                water_heater: Answer::Yes,
                ..none
            },
            Reason::WaterHeater,
        ),
        (
            Combustion::None,
            Flames {
                brazier: Answer::Yes,
                ..none
            },
            Reason::Brazier,
        ),
    ] {
        for measure in WORK_ON_THE_ENVELOPE {
            let r = run(main, flames, &[measure, vents, alarm]);
            assert_eq!(r.blocked, [(measure, reason)]);
        }
    }
}
