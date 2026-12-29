//! A refusal that names a fire never sounds as if dealing with it were enough.
//!
//! Walks the engine's table of refusals (`motor`'s 832 homes with the flue
//! checked, «I do not know» counting as yes) and the same homes with it
//! unchecked, where the flue's own refusal appears.

use abrigo_thermal::safety::{
    Answer, Combustion, Flames, Measure, NOT_ALONE, Reason, around_open_stove, review,
};

/// Today's heater, and whether it is an open or unidentified wood stove.
const HOMES: [(Combustion, bool); 13] = [
    // Wood: four closed stoves, salamander, open fireplace, not said.
    (Combustion::Flued, false),
    (Combustion::Flued, false),
    (Combustion::Flued, false),
    (Combustion::Flued, false),
    (Combustion::Flued, true),
    (Combustion::Flued, true),
    (Combustion::Flued, true),
    // Pellet and flued gas.
    (Combustion::Flued, false),
    (Combustion::Flued, false),
    // Electric; paraffin, unflued gas, brazier.
    (Combustion::None, false),
    (Combustion::Indoors, false),
    (Combustion::Indoors, false),
    (Combustion::Indoors, false),
];

fn names_a_fire(reason: Reason) -> bool {
    match reason {
        Reason::FlueUnchecked
        | Reason::BurnsIndoors
        | Reason::Brazier
        | Reason::SecondStove
        | Reason::WaterHeater => true,
        Reason::OpenStove
        | Reason::NoVentilation
        | Reason::NoCoAlarm
        | Reason::OtherHeaterChosen
        | Reason::NotThisHouse
        | Reason::TooCold => false,
    }
}

/// What each asks for, and what may close it after the common sentence: its
/// condition, which names the thing. Spanish, then English.
fn order(reason: Reason) -> [(&'static str, &'static str); 2] {
    match reason {
        Reason::FlueUnchecked => [
            (
                "devuelve monóxido a una casa cerrada.",
                " Si no sabes si se revisó, cuenta como que no.",
            ),
            (
                "back into a closed house.",
                " Not knowing whether it was checked counts as no.",
            ),
        ],
        Reason::BurnsIndoors => [
            ("hay que cambiar esa estufa.", ""),
            ("that heater has to be replaced.", ""),
        ],
        Reason::Brazier => [
            ("Primero sácalo.", " Si no tienes brasero, respóndelo."),
            ("Take it out first.", " If you have no brazier, say so."),
        ],
        Reason::SecondStove => [
            (
                "Primero deja de usarla.",
                " Si no tienes otra estufa, respóndelo.",
            ),
            (
                "Stop using it first.",
                " If you have no other stove, say so.",
            ),
        ],
        Reason::WaterHeater => [
            ("debe sacarlo afuera.", " Si no tienes calefón, respóndelo."),
            (
                "must move it outside.",
                " If you have no water heater, say so.",
            ),
        ],
        _ => unreachable!("{reason:?} names no fire"),
    }
}

#[test]
fn every_refusal_that_names_a_fire_says_it_is_not_enough() {
    let fire = [Answer::No, Answer::Yes];
    let present = [Answer::Yes, Answer::Unknown];
    let mut seen = Vec::new();
    for flue_checked in [Answer::Yes, Answer::Unknown] {
        let (mut rows, mut refused) = (0, 0);
        for (main, open) in HOMES {
            for n in 0..64 {
                let bit = |i: usize| (n >> i) & 1;
                let flames = Flames {
                    brazier: fire[bit(0)],
                    other_stove: fire[bit(1)],
                    gas_cooker: fire[bit(2)],
                    water_heater: fire[bit(3)],
                    vents: present[bit(4)],
                    co_alarm: present[bit(5)],
                    flue_checked,
                };
                let wanted = [Measure::CeilingInsulation, Measure::Draughtproofing];
                let reviewed = review(main, flames, Some(20.0), &wanted);
                let reviewed = if open {
                    around_open_stove(reviewed)
                } else {
                    reviewed
                };
                rows += 1;
                refused += usize::from(
                    !reviewed
                        .plan
                        .measures()
                        .contains(&Measure::CeilingInsulation),
                );
                for (_, reason) in &reviewed.blocked {
                    if names_a_fire(*reason) {
                        let texts = [reason.text_es(), reason.text_en()];
                        for ((text, common), (action, condition)) in
                            texts.into_iter().zip(NOT_ALONE).zip(order(*reason))
                        {
                            let end = format!("{action} {common}{condition}");
                            assert!(text.ends_with(&end), "{reason:?}: {text}");
                        }
                        if !seen.contains(reason) {
                            seen.push(*reason);
                        }
                    }
                }
                // Beside an open stove, no warning says a check settles it.
                for warning in reviewed.plan.warnings().into_iter().filter(|_| open) {
                    assert!(
                        !warning
                            .text_es()
                            .contains("instalador debe revisar la estufa")
                    );
                    assert!(!warning.text_en().contains("installer check the stove"));
                }
            }
        }
        assert_eq!(rows, 832);
        if flue_checked == Answer::Yes {
            assert_eq!(refused, 817);
        }
    }
    // Without all five met, the walk would prove less than it says.
    assert_eq!(seen.len(), 5, "{seen:?}");
}
