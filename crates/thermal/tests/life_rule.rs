//! The life rule, over every combination there is. This test blocks CI.

use abrigo_thermal::safety::{Combustion, Measure, Reason, review};

const STATES: [Combustion; 3] = [Combustion::None, Combustion::Flued, Combustion::Indoors];

fn subsets() -> impl Iterator<Item = Vec<Measure>> {
    (0u32..1 << Measure::ALL.len()).map(|bits| {
        Measure::ALL
            .into_iter()
            .enumerate()
            .filter(|(i, _)| bits & (1 << i) != 0)
            .map(|(_, m)| m)
            .collect()
    })
}

/// Every main heater × every second appliance (or none) × every set of
/// measures: 3 × 4 × 4096 cases.
#[test]
fn no_combination_seals_a_house_without_solving_combustion_and_air() {
    let seconds: [&[Combustion]; 4] = [
        &[],
        &[Combustion::None],
        &[Combustion::Flued],
        &[Combustion::Indoors],
    ];
    let mut cases = 0u32;
    let mut sealed = 0u32;
    for main in STATES {
        for others in seconds {
            for wanted in subsets() {
                cases += 1;
                let r = review(main, others, &wanted);
                let plan = r.plan.measures();

                // What burns after the plan, worked out here independently.
                let new_main = if plan.contains(&Measure::ElectricHeater)
                    || plan.contains(&Measure::HeatPump)
                {
                    Combustion::None
                } else if plan.contains(&Measure::FluedHeater) {
                    Combustion::Flued
                } else {
                    main
                };
                let burning: Vec<Combustion> = others.iter().copied().chain([new_main]).collect();

                if plan.iter().any(|m| m.seals()) || r.plan.leakage_factor() < 1.0 {
                    sealed += 1;
                    assert!(
                        !burning.contains(&Combustion::Indoors),
                        "{main:?} {wanted:?}"
                    );
                    assert!(plan.contains(&Measure::Ventilation), "{main:?} {wanted:?}");
                    if burning.contains(&Combustion::Flued) {
                        assert!(plan.contains(&Measure::CoAlarm), "{main:?} {wanted:?}");
                    }
                }
                if burning.contains(&Combustion::Indoors) {
                    assert!(r.plan.warnings().iter().any(|w| w.is_danger()));
                    assert!(r.plan.leakage_factor() >= 1.0);
                }
                // Ventilation and combustion come before any sealing.
                if let Some(first_seal) = plan.iter().position(|m| m.seals()) {
                    for (i, m) in plan.iter().enumerate() {
                        if m.replaces_heater_with().is_some()
                            || matches!(m, Measure::Ventilation | Measure::CoAlarm)
                        {
                            assert!(i < first_seal, "{plan:?}");
                        }
                    }
                }
                // Nothing is lost or invented, and refusals are explained.
                assert_eq!(plan.len() + r.blocked.len(), wanted.len());
                for (m, reason) in &r.blocked {
                    assert!(wanted.contains(m) && !plan.contains(m));
                    assert!(!reason.text_es().is_empty() && !reason.text_en().is_empty());
                }
            }
        }
    }
    assert_eq!(cases, 3 * 4 * 4096);
    // The rule is not satisfied by refusing everything.
    assert!(sealed > 0);
}

#[test]
fn the_typical_paraffin_house_is_told_why_it_cannot_seal() {
    let r = review(
        Combustion::Indoors,
        &[],
        &[Measure::Draughtproofing, Measure::CeilingInsulation],
    );
    assert_eq!(r.plan.measures(), [Measure::CeilingInsulation]);
    assert_eq!(
        r.blocked,
        [(Measure::Draughtproofing, Reason::BurnsIndoors)]
    );
    let fixed = review(
        Combustion::Indoors,
        &[],
        &[
            Measure::Draughtproofing,
            Measure::Ventilation,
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
fn ids_round_trip() {
    for m in Measure::ALL {
        assert_eq!(Measure::from_id(m.id()), Some(m));
    }
}
