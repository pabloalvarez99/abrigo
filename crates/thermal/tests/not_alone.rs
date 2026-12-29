//! Walks every answer a person can give. The refusal is about what they
//! answered (or that they do not know), never something milder while something
//! graver is there, and one that names a fire never sounds as if dealing with
//! it were enough.

use abrigo_thermal::safety::{
    Answer, Combustion, Flames, Measure, NOT_ALONE, Reason, Todays, Warning, judge,
};

fn names_a_fire(reason: Reason) -> bool {
    match reason {
        Reason::FlueUnchecked
        | Reason::BurnsIndoors
        | Reason::UnknownHeater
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
        Reason::UnknownHeater => [
            ("tiene que decirte cuál es.", ""),
            ("has to tell you which one it is.", ""),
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

#[derive(Clone, Copy)]
struct Home {
    heater: &'static str,
    /// The drawing picked, or `""`.
    stove: &'static str,
}

/// Every heater a person can answer, with every drawing where one is asked.
fn homes() -> Vec<Home> {
    let mut all = Vec::new();
    for heater in [
        "wood",
        "pellet",
        "lpg-flued",
        "electric",
        "kerosene",
        "lpg",
        "brazier",
        "unknown",
    ] {
        let stoves: &[&str] = if matches!(heater, "wood" | "electric") {
            &[
                "",
                "certified",
                "double",
                "single",
                "cooker",
                "salamander",
                "fireplace",
            ]
        } else {
            &[""]
        };
        all.extend(stoves.iter().map(|&stove| Home { heater, stove }));
    }
    all
}

/// How the engine hears it; `assess` does the same from the catalog.
fn heard(home: Home, flue: Answer) -> (Combustion, Todays) {
    let main = match home.heater {
        "wood" | "pellet" | "lpg-flued" => Combustion::Flued,
        "electric" => Combustion::None,
        _ => Combustion::Indoors,
    };
    let doubtful = home.heater == "electric" && (!home.stove.is_empty() || flue != Answer::Yes);
    let drawn_open = matches!(home.stove, "salamander" | "fireplace");
    let todays = Todays {
        brazier: home.heater == "brazier",
        unknown: home.heater == "unknown",
        open_stove: home.heater == "wood" && (drawn_open || home.stove.is_empty())
            || doubtful && drawn_open,
        doubtful_flue: doubtful,
    };
    (main, todays)
}

/// From the answers alone, what the refusal has to be about, gravest first.
fn gravest(home: Home, f: Flames) -> Option<Reason> {
    let (_, todays) = heard(home, f.flue_checked);
    let flued = matches!(home.heater, "wood" | "pellet" | "lpg-flued");
    let unconfirmed = |a: Answer| a != Answer::Yes;
    [
        (home.heater == "brazier", Reason::Brazier),
        (
            matches!(home.heater, "kerosene" | "lpg"),
            Reason::BurnsIndoors,
        ),
        (home.heater == "unknown", Reason::UnknownHeater),
        ((f.brazier != Answer::No), Reason::Brazier),
        ((f.other_stove != Answer::No), Reason::SecondStove),
        ((f.water_heater != Answer::No), Reason::WaterHeater),
        (todays.open_stove, Reason::OpenStove),
        (
            flued && unconfirmed(f.flue_checked) || todays.doubtful_flue,
            Reason::FlueUnchecked,
        ),
        (unconfirmed(f.vents), Reason::NoVentilation),
        (
            unconfirmed(f.co_alarm) && ((f.gas_cooker != Answer::No) || flued),
            Reason::NoCoAlarm,
        ),
    ]
    .into_iter()
    .find_map(|(on, reason)| on.then_some(reason))
}

#[test]
fn every_answer_gets_the_refusal_that_names_it() {
    let all = [Answer::No, Answer::Yes, Answer::Unknown];
    let mut seen = Vec::new();
    let mut walked = 0;
    for home in homes() {
        for n in 0..3_usize.pow(7) {
            let answer = |i: u32| all[n / 3_usize.pow(i) % 3];
            let flames = Flames {
                brazier: answer(0),
                other_stove: answer(1),
                gas_cooker: answer(2),
                water_heater: answer(3),
                vents: answer(4),
                co_alarm: answer(5),
                flue_checked: answer(6),
            };
            let (main, todays) = heard(home, flames.flue_checked);
            let wanted = [Measure::CeilingInsulation];
            let reviewed = judge(main, todays, flames, Some(20.0), &wanted);
            walked += 1;
            let said = reviewed.blocked.first().map(|&(_, reason)| reason);
            let at = format!("{} {:?} {flames:?}", home.heater, home.stove);
            assert_eq!(said, gravest(home, flames), "{at}");
            let warned: String = reviewed
                .plan
                .warnings()
                .into_iter()
                .map(|w| w.text_es())
                .collect();
            if matches!(home.heater, "brazier" | "unknown") {
                assert!(!warned.contains("parafina y a gas"), "{at}");
            }
            // Beside an open stove, no warning says a check settles it.
            if todays.open_stove {
                assert!(
                    !warned.contains("instalador debe revisar la estufa"),
                    "{at}"
                );
            }
            let Some(reason) = said else { continue };
            if names_a_fire(reason) {
                let texts = [reason.text_es(), reason.text_en()];
                for ((text, common), (action, condition)) in
                    texts.into_iter().zip(NOT_ALONE).zip(order(reason))
                {
                    let end = format!("{action} {common}{condition}");
                    assert!(text.ends_with(&end), "{reason:?}: {text}");
                }
                if !seen.contains(&reason) {
                    seen.push(reason);
                }
            }
        }
    }
    assert_eq!(walked, 20 * 2187);
    // Without all of them met, the walk would prove less than it says.
    assert_eq!(seen.len(), 6, "{seen:?}");
}

/// A new flued heater in place of an open stove is still to be checked.
#[test]
fn a_replaced_open_stove_still_asks_for_the_check() {
    let flames = Flames {
        brazier: Answer::No,
        other_stove: Answer::No,
        gas_cooker: Answer::No,
        water_heater: Answer::No,
        vents: Answer::Yes,
        co_alarm: Answer::Yes,
        flue_checked: Answer::No,
    };
    let todays = Todays {
        open_stove: true,
        ..Todays::default()
    };
    let reviewed = judge(
        Combustion::Flued,
        todays,
        flames,
        Some(20.0),
        &[Measure::FluedHeater, Measure::CeilingInsulation],
    );
    assert!(reviewed.plan.warnings().contains(&Warning::FluedFire));
}
