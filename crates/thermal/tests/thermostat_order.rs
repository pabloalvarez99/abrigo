//! "Heat one degree less" must not rest on works not done yet: the sheet lists
//! the steps in order, and lowering comes before the insulation it relies on.
use abrigo_catalog::{Climate, HEATERS, houses, usual_heated_fraction};
use abrigo_thermal::safety::{Answer, Combustion, Flames, MIN_HEALTHY_C, Measure, review};
use abrigo_thermal::{Variant, assess_with};

#[test]
fn turning_down_does_not_rest_on_works_not_done_yet() {
    let climate = Climate::parse(include_str!("../../../data/climate/santiago.csv")).unwrap();
    let mut spec = houses()
        .into_iter()
        .find(|h| h.id == "flat-east")
        .unwrap()
        .spec;
    spec.heater = HEATERS.iter().find(|h| h.id == "electric").unwrap().heater;
    spec.heated_fraction = usual_heated_fraction("santiago").unwrap();
    let flames = Flames {
        brazier: Answer::No,
        other_stove: Answer::No,
        gas_cooker: Answer::No,
        water_heater: Answer::No,
        vents: Answer::Yes,
        co_alarm: Answer::Yes,
        flue_checked: Answer::Yes,
    };
    let run = |wanted: &[Measure]| {
        assess_with(
            &climate,
            &spec,
            flames,
            wanted,
            &|_| None,
            Variant::prior(&spec),
        )
    };
    let alone = run(&[Measure::LowerThermostat]);
    assert!(alone.applied.is_empty(), "premise: too cold today");
    let all = run(&[
        Measure::NightCurtains,
        Measure::LowerThermostat,
        Measure::WallInsulation,
        Measure::DoubleGlazing,
        Measure::Draughtproofing,
    ]);
    let Some(step) = all
        .applied
        .iter()
        .position(|&m| m == Measure::LowerThermostat)
    else {
        return;
    };
    // With only the steps listed up to it, lowering must still be allowed.
    let so_far = run(&all.applied[..=step]);
    assert!(
        so_far.applied.contains(&Measure::LowerThermostat),
        "lowering is step {} of {:?} but is only safe after the later ones",
        step + 1,
        all.applied
    );
}

/// Whatever else is asked for, turning down is listed after it.
#[test]
fn turning_down_is_listed_last() {
    let flames = Flames {
        brazier: Answer::No,
        other_stove: Answer::No,
        gas_cooker: Answer::No,
        water_heater: Answer::No,
        vents: Answer::Yes,
        co_alarm: Answer::Yes,
        flue_checked: Answer::Yes,
    };
    let plan = review(
        Combustion::None,
        flames,
        Some(MIN_HEALTHY_C),
        &[
            Measure::LowerThermostat,
            Measure::WallInsulation,
            Measure::DoubleGlazing,
            Measure::NightCurtains,
        ],
    )
    .plan;
    assert_eq!(plan.measures().len(), 4);
    assert_eq!(plan.measures().last(), Some(&Measure::LowerThermostat));
}
