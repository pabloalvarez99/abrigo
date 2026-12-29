//! No plan seals with a possible fire unvented, and «I do not know» counts as
//! danger: every answer about the fires, every kind of main heater and the
//! plans that matter. Written by another model auditing the engine blind.

use abrigo_thermal::safety::{Answer, Combustion, Flames, Measure, around_open_stove, review};

const ALL_ANSWERS: [Answer; 3] = [Answer::No, Answer::Yes, Answer::Unknown];
const ALL_MAINS: [Combustion; 3] = [Combustion::None, Combustion::Flued, Combustion::Indoors];
const ENVELOPE: [Measure; 5] = [
    Measure::CeilingInsulation,
    Measure::WallInsulation,
    Measure::FloorInsulation,
    Measure::DoubleGlazing,
    Measure::Draughtproofing,
];

fn all_flames() -> Vec<Flames> {
    let mut out = Vec::with_capacity(2187);
    for brazier in ALL_ANSWERS {
        for other_stove in ALL_ANSWERS {
            for gas_cooker in ALL_ANSWERS {
                for water_heater in ALL_ANSWERS {
                    for vents in ALL_ANSWERS {
                        for co_alarm in ALL_ANSWERS {
                            for flue_checked in ALL_ANSWERS {
                                out.push(Flames {
                                    brazier,
                                    other_stove,
                                    gas_cooker,
                                    water_heater,
                                    vents,
                                    co_alarm,
                                    flue_checked,
                                });
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

fn dangerous_equivalent(f: Flames) -> Flames {
    let fire = |a| if a == Answer::Unknown { Answer::Yes } else { a };
    let prot = |a| if a == Answer::Unknown { Answer::No } else { a };
    Flames {
        brazier: fire(f.brazier),
        other_stove: fire(f.other_stove),
        gas_cooker: fire(f.gas_cooker),
        water_heater: fire(f.water_heater),
        vents: prot(f.vents),
        co_alarm: prot(f.co_alarm),
        flue_checked: prot(f.flue_checked),
    }
}

#[test]
fn promise_1_and_2_exhaustive_all_2187_flames_x_3_mains_x_open_stove() {
    let flames_list = all_flames();
    assert_eq!(flames_list.len(), 2187);

    let key_plans: &[&[Measure]] = &[
        &ENVELOPE,
        &[
            Measure::CeilingInsulation,
            Measure::Ventilation,
            Measure::CoAlarm,
        ],
        &[
            Measure::Draughtproofing,
            Measure::Ventilation,
            Measure::CoAlarm,
        ],
        &[Measure::CeilingInsulation, Measure::Draughtproofing],
        &[
            Measure::RemoveBrazier,
            Measure::RemoveSecondStove,
            Measure::WaterHeaterOutside,
            Measure::Ventilation,
            Measure::CoAlarm,
            Measure::CeilingInsulation,
            Measure::Draughtproofing,
        ],
        &[
            Measure::ElectricHeater,
            Measure::Ventilation,
            Measure::CoAlarm,
            Measure::CeilingInsulation,
        ],
        &[
            Measure::FluedHeater,
            Measure::Ventilation,
            Measure::CoAlarm,
            Measure::CeilingInsulation,
        ],
        &[Measure::FluedHeater, Measure::CeilingInsulation],
        &[Measure::LowerThermostat],
    ];

    let mut violations = Vec::new();
    for main in ALL_MAINS {
        for &flames in &flames_list {
            let eq = dangerous_equivalent(flames);
            for &wanted in key_plans {
                for open in [false, true] {
                    if open && main != Combustion::Flued {
                        continue;
                    }
                    let run_one = |f: Flames, t: Option<f64>| {
                        let r = review(main, f, t, wanted);
                        if open { around_open_stove(r) } else { r }
                    };
                    let r = run_one(flames, Some(21.0));
                    let req = run_one(eq, Some(21.0));

                    // Promise 2: Unknown must give the exact same plan and blocks as the dangerous answer.
                    if r.plan.measures() != req.plan.measures()
                        || r.blocked != req.blocked
                        || r.plan.warnings() != req.plan.warnings()
                    {
                        violations.push(format!(
                            "P2 mismatch: main={main:?} open={open} flames={flames:?} wanted={wanted:?}"
                        ));
                    }

                    // Promise 1: check whether any envelope measure survived.
                    let plan = r.plan.measures();
                    let seals =
                        plan.iter().any(|m| ENVELOPE.contains(m)) || r.plan.leakage_factor() < 1.0;
                    if seals {
                        let has = |m| plan.contains(&m);
                        let new_main = if has(Measure::ElectricHeater) || has(Measure::HeatPump) {
                            Combustion::None
                        } else if has(Measure::FluedHeater) {
                            Combustion::Flued
                        } else {
                            main
                        };
                        let brazier = flames.brazier != Answer::No && !has(Measure::RemoveBrazier);
                        let second =
                            flames.other_stove != Answer::No && !has(Measure::RemoveSecondStove);
                        let water =
                            flames.water_heater != Answer::No && !has(Measure::WaterHeaterOutside);
                        let cooker = flames.gas_cooker != Answer::No;
                        let replaced = new_main != main
                            || has(Measure::FluedHeater)
                            || has(Measure::ElectricHeater)
                            || has(Measure::HeatPump);

                        if new_main == Combustion::Indoors || brazier || second || water {
                            violations.push(format!(
                                "P1 unsafe fire allowed sealing: main={main:?} open={open} flames={flames:?} plan={plan:?}"
                            ));
                        }
                        if open && !replaced {
                            violations.push(format!(
                                "P1 open stove allowed sealing without replacing: flames={flames:?} plan={plan:?}"
                            ));
                        }
                        if new_main == Combustion::Flued
                            && !replaced
                            && flames.flue_checked != Answer::Yes
                        {
                            violations.push(format!(
                                "P1 unchecked flue allowed sealing: flames={flames:?} plan={plan:?}"
                            ));
                        }
                        if cooker && (flames.vents != Answer::Yes || flames.co_alarm != Answer::Yes)
                        {
                            violations.push(format!(
                                "P1 cooker without confirmed vents+alarm: flames={flames:?} plan={plan:?}"
                            ));
                        }
                        if !cooker && flames.vents != Answer::Yes && !has(Measure::Ventilation) {
                            violations
                                .push(format!("P1 no vents: flames={flames:?} plan={plan:?}"));
                        }
                        if !cooker
                            && new_main == Combustion::Flued
                            && flames.co_alarm != Answer::Yes
                            && !has(Measure::CoAlarm)
                        {
                            violations.push(format!(
                                "P1 flued without co alarm: flames={flames:?} plan={plan:?}"
                            ));
                        }
                    }

                    // Promise 2 for temperature: None and NaN must behave like too cold.
                    if wanted.contains(&Measure::LowerThermostat) {
                        for t in [None, Some(f64::NAN), Some(17.9)] {
                            let rt = run_one(flames, t);
                            if rt.plan.measures().contains(&Measure::LowerThermostat) {
                                violations.push(format!(
                                    "P2 LowerThermostat allowed at t={t:?}: main={main:?} flames={flames:?}"
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(
        violations.is_empty(),
        "{} violations; first 10:\n{}",
        violations.len(),
        violations
            .iter()
            .take(10)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
