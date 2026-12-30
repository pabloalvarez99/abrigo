//! The life rule, over every combination there is. This test blocks CI.

use abrigo_catalog::Fuel;
use abrigo_thermal::safety::{
    Answer, Combustion, Flames, MIN_HEALTHY_C, Measure, Reason, Warning, home_steps, review,
};

const MAINS: [Combustion; 3] = [Combustion::None, Combustion::Flued, Combustion::Indoors];
const ANSWERS: [Answer; 3] = [Answer::No, Answer::Yes, Answer::Unknown];
/// What the household says about its vents and its alarm.
const PROTECTION: [(Answer, Answer); 5] = [
    (Answer::Unknown, Answer::Unknown),
    (Answer::No, Answer::No),
    (Answer::Yes, Answer::No),
    (Answer::No, Answer::Yes),
    (Answer::Yes, Answer::Yes),
];

fn all_flames() -> impl Iterator<Item = Flames> {
    ANSWERS.into_iter().flat_map(|brazier| {
        ANSWERS.into_iter().flat_map(move |other_stove| {
            ANSWERS.into_iter().flat_map(move |gas_cooker| {
                ANSWERS.into_iter().flat_map(move |water_heater| {
                    PROTECTION.into_iter().flat_map(move |(vents, co_alarm)| {
                        ANSWERS.into_iter().map(move |flue_checked| Flames {
                            brazier,
                            other_stove,
                            gas_cooker,
                            water_heater,
                            vents,
                            co_alarm,
                            flue_checked,
                        })
                    })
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
/// measures: 3 × 81 × 5 × 3 × 32768 cases.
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
                    // Today's flued heater, kept: somebody must have checked it.
                    let kept = !wanted.iter().any(|m| m.replaces_heater_with().is_some());
                    assert!(
                        !(kept && main == Combustion::Flued) || flames.flue_checked == Answer::Yes,
                        "{flames:?} {wanted:?}"
                    );
                    let vented = flames.vents == Answer::Yes;
                    let alarmed = flames.co_alarm == Answer::Yes;
                    if flames.gas_cooker == Answer::No {
                        assert!(vented || has(Measure::Ventilation), "{flames:?} {wanted:?}");
                        assert!(
                            !needs_alarm || alarmed || has(Measure::CoAlarm),
                            "{main:?} {flames:?} {wanted:?}"
                        );
                    } else {
                        // A cooker: promising to fit them is not enough.
                        assert!(vented && alarmed, "{main:?} {flames:?} {wanted:?}");
                    }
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
    assert_eq!(cases, 3 * 81 * 5 * 3 * 32_768);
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
        vents: Answer::Yes,
        co_alarm: Answer::Yes,
        flue_checked: Answer::Yes,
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
        vents: Answer::Yes,
        co_alarm: Answer::Yes,
        flue_checked: Answer::Yes,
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
        vents: Answer::Unknown,
        co_alarm: Answer::Unknown,
        flue_checked: Answer::Yes,
    };
    let cooker = Flames {
        gas_cooker: Answer::Yes,
        vents: Answer::Yes,
        co_alarm: Answer::Yes,
        ..none
    };
    let seal = Measure::Draughtproofing;
    let (vents, alarm) = (Measure::Ventilation, Measure::CoAlarm);
    let run = |main, flames, wanted: &[Measure]| review(main, flames, WARM, wanted);

    // A gas cooker: vents and alarm must already be there. Planning them, not
    // knowing or saying no leaves the works blocked, with the reason.
    for said in [Answer::No, Answer::Unknown] {
        for (vents_there, alarm_there, reason) in [
            (said, said, Reason::NoVentilation),
            (said, Answer::Yes, Reason::NoVentilation),
            (Answer::Yes, said, Reason::NoCoAlarm),
        ] {
            let flames = Flames {
                vents: vents_there,
                co_alarm: alarm_there,
                ..cooker
            };
            let r = run(Combustion::None, flames, &[seal, vents, alarm]);
            assert_eq!(r.blocked, [(seal, reason)]);
        }
    }
    let r = run(Combustion::None, cooker, &[seal]);
    assert_eq!(r.plan.measures(), [seal]);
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

/// Free steps come with their official page and follow what is in the house.
#[test]
fn first_steps_fit_the_house() {
    use abrigo_thermal::safety::first_steps;
    let none = Flames {
        brazier: Answer::No,
        other_stove: Answer::No,
        gas_cooker: Answer::No,
        water_heater: Answer::No,
        vents: Answer::No,
        co_alarm: Answer::No,
        flue_checked: Answer::Yes,
    };
    let ids = |fuel, unflued, flames| -> Vec<&str> {
        first_steps(fuel, unflued, flames)
            .iter()
            .map(|s| s.id)
            .collect()
    };
    assert_eq!(ids(Fuel::Kerosene, true, none)[0], "paraffin-light-outside");
    assert!(ids(Fuel::Lpg, true, none).contains(&"blue-flame"));
    assert!(ids(Fuel::Electricity, false, none).is_empty());
    assert!(ids(Fuel::Kerosene, false, none).is_empty());
    // A question not answered counts as «I do not know», and that as yes.
    let unsaid = |f: Flames| ids(Fuel::Electricity, false, f);
    assert_eq!(
        unsaid(Flames {
            brazier: Answer::Unknown,
            ..none
        }),
        ["room-no-brazier"]
    );
    assert_eq!(
        unsaid(Flames {
            water_heater: Answer::Unknown,
            ..none
        }),
        ["water-heater-room"]
    );
    assert!(
        unsaid(Flames {
            other_stove: Answer::Unknown,
            ..none
        })
        .contains(&"yearly-service")
    );
    let unchecked = Flames {
        flue_checked: Answer::Unknown,
        ..none
    };
    assert!(ids(Fuel::Firewood, false, unchecked).contains(&"yearly-service"));
    for step in first_steps(Fuel::Kerosene, true, Flames::default()) {
        assert!(step.source_url.starts_with("https://") && step.source_url.contains(".cl/"));
        assert!(!step.text_es.is_empty() && !step.text_en.is_empty());
    }
}

/// The subsidy's compulsory extractor is warned about whenever something burns.
#[test]
fn the_subsidy_extractor_is_warned_about_beside_any_fire() {
    use abrigo_thermal::safety::subsidy_caution;
    for main in MAINS {
        for flames in all_flames() {
            let clean = main == Combustion::None
                && [
                    flames.brazier,
                    flames.other_stove,
                    flames.gas_cooker,
                    flames.water_heater,
                ]
                .iter()
                .all(|&a| a == Answer::No);
            assert_eq!(subsidy_caution(main, flames).is_none(), clean);
        }
    }
    for w in [Warning::SubsidyExtractor, Warning::SubsidyExtractorCooker] {
        assert!(w.is_danger() && w.text_es().contains("extractor"));
    }
    assert!(
        !Warning::SubsidyExtractorCooker
            .text_es()
            .contains("saca o resuelve")
    );
}

/// Every heater the page can name, as the engine is told of it.
const HEATERS: [(Fuel, bool); 8] = [
    (Fuel::Kerosene, true),
    (Fuel::Lpg, true),
    (Fuel::Firewood, false),
    (Fuel::Firewood, true),
    (Fuel::Pellet, false),
    (Fuel::Lpg, false),
    (Fuel::Electricity, false),
    (Fuel::Charcoal, true),
];

/// Over every home: an answer of «I do not know» never lists less than «yes», and
/// a heater nobody named never less than any heater somebody did.
#[test]
fn knowing_less_never_lists_fewer_steps() {
    let ids = |(fuel, unflued): (Fuel, bool), unnamed, flames| {
        home_steps(fuel, unflued, unnamed, flames)
            .into_iter()
            .map(|s| s.id)
            .collect::<Vec<_>>()
    };
    let mut checked = 0;
    let mut holds = |more: &[&str], less: &[&str], case: &dyn std::fmt::Debug| {
        for id in less {
            // The line for any paraffin heater says what the two for the main one say.
            let covered = id.starts_with("paraffin-") && more.contains(&"other-paraffin-outside");
            assert!(more.contains(id) || covered, "{case:?} lacks {id}");
        }
        checked += 1;
    };
    type Ask = fn(&mut Flames) -> &mut Answer;
    let questions: [Ask; 4] = [
        |f| &mut f.brazier,
        |f| &mut f.other_stove,
        |f| &mut f.water_heater,
        |f| &mut f.flue_checked,
    ];
    for flames in all_flames() {
        for heater in HEATERS {
            for unnamed in [false, true] {
                for ask in questions {
                    let mut yes = flames;
                    if *ask(&mut yes) != Answer::Unknown {
                        continue;
                    }
                    *ask(&mut yes) = Answer::Yes;
                    let case = (heater, unnamed, flames);
                    holds(
                        &ids(heater, unnamed, flames),
                        &ids(heater, unnamed, yes),
                        &case,
                    );
                }
            }
            // A brazier that heats the home contradicts «there is no brazier».
            if heater.0 != Fuel::Charcoal || flames.brazier != Answer::No {
                let any = ids((Fuel::Kerosene, true), true, flames);
                holds(&any, &ids(heater, false, flames), &(heater, flames));
            }
        }
        // «None of those», then nothing: the page tells the engine of an unchecked wood stove.
        if flames.flue_checked == Answer::Unknown {
            let unsaid = ids((Fuel::Firewood, false), false, flames);
            for rest in [HEATERS[2], HEATERS[4], HEATERS[5], HEATERS[6]] {
                holds(&unsaid, &ids(rest, false, flames), &(rest, flames));
            }
        }
    }
    // Fewer cases than this and the test is not looking at every home.
    assert_eq!(checked, 36_855);
}
