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
                "devuelve monóxido a la casa.",
                " Si no sabes si se revisó, cuenta como que no.",
            ),
            (
                "carbon monoxide back indoors.",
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
            (
                "Si ya estaba apagado y frío, sácalo solo si no hay alarma, síntomas ni sospecha de monóxido.",
                " Si no tienes brasero, respóndelo.",
            ),
            (
                "If it was already dead and cold, take it out only if there is no alarm, no symptoms and no suspicion of monoxide.",
                " If you have no brazier, say so.",
            ),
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
            (
                "debe sacarlo afuera, apagado y frío.",
                " Si no tienes calefón, respóndelo.",
            ),
            (
                "must move it outside, off and cold.",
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

/// How the engine hears it; `assess` does the same from the catalog. No
/// drawing here is «I do not know which», said out loud: an electric heater with
/// nothing said of a stove at all is the bindings' control, not a home of this
/// walk.
fn heard(home: Home) -> (Combustion, Todays) {
    let main = match home.heater {
        "wood" | "pellet" | "lpg-flued" => Combustion::Flued,
        "electric" => Combustion::None,
        _ => Combustion::Indoors,
    };
    let doubtful = home.heater == "electric";
    let drawn_open = matches!(home.stove, "salamander" | "fireplace");
    let todays = Todays {
        brazier: home.heater == "brazier",
        unknown: home.heater == "unknown",
        open_stove: (home.heater == "wood" || doubtful) && (drawn_open || home.stove.is_empty()),
        unnamed_stove: home.heater == "wood" && home.stove.is_empty(),
        doubtful_flue: doubtful,
    };
    (main, todays)
}

/// From the answers alone, what the refusal has to be about, gravest first.
fn gravest(home: Home, f: Flames) -> Option<Reason> {
    let (_, todays) = heard(home);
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

/// An unchecked flue hides the refusal about the alarm: the sentence they share
/// has to name it, or the check and the vents would sound like all there is.
#[test]
fn a_refusal_that_names_a_fire_also_asks_for_the_alarm() {
    assert!(NOT_ALONE[0].contains("permanentes, un detector de monóxido y resolver"));
    assert!(NOT_ALONE[1].contains("and a carbon monoxide alarm are needed too"));
}

/// New window frames close gaps as sealing does.
#[test]
fn new_windows_leave_out_the_kitchen_as_sealing_does() {
    for m in [Measure::DoubleGlazing, Measure::Draughtproofing] {
        assert!(
            m.name_es()
                .ends_with(", menos en la cocina y donde haya un calefón"),
            "{}",
            m.name_es()
        );
        assert!(
            m.name_en()
                .ends_with(", except in the kitchen or where there is a water heater"),
            "{}",
            m.name_en()
        );
    }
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
            let (main, todays) = heard(home);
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

/// «I do not know which stove» holds beside a new heater, as «I do not know
/// which heater» does; a stove that was named and replaced does not.
#[test]
fn an_unnamed_stove_closes_nothing_even_when_replaced() {
    let flames = Flames {
        brazier: Answer::No,
        other_stove: Answer::No,
        gas_cooker: Answer::No,
        water_heater: Answer::No,
        vents: Answer::Yes,
        co_alarm: Answer::Yes,
        flue_checked: Answer::Yes,
    };
    for new in [
        Measure::ElectricHeater,
        Measure::HeatPump,
        Measure::FluedHeater,
    ] {
        for (stove, refused) in [("", true), ("salamander", false), ("certified", false)] {
            let (main, todays) = heard(Home {
                heater: "wood",
                stove,
            });
            let wanted = [new, Measure::CeilingInsulation, Measure::Draughtproofing];
            let reviewed = judge(main, todays, flames, Some(20.0), &wanted);
            let closes = reviewed.plan.measures().iter().any(|m| m.may_seal());
            assert_eq!(closes, !refused, "{stove:?} {new:?}");
            let named = reviewed.blocked.iter().all(|b| b.1 == Reason::OpenStove);
            assert!(named, "{:?}", reviewed.blocked);
        }
    }
}

/// What a refusal over a fire asks for is never the last thing the house needs.
#[test]
fn a_refusal_over_a_fire_also_names_the_vents() {
    let [es, en] = NOT_ALONE;
    assert!(es.contains("rejillas de ventilación permanentes"), "{es}");
    assert!(en.contains("permanent air vents"), "{en}");
}

/// The kitchen is never sealed, and neither is a room with a water heater: the
/// measure says so by its own name, wherever the name is shown.
#[test]
fn sealing_gaps_leaves_out_the_rooms_that_need_air() {
    let sealing = Measure::Draughtproofing;
    for word in ["menos en la cocina", "calefón"] {
        assert!(sealing.name_es().contains(word), "{}", sealing.name_es());
    }
    for word in ["except in the kitchen", "water heater"] {
        assert!(sealing.name_en().contains(word), "{}", sealing.name_en());
    }
}

/// What a warning protects against: the two extractor warnings forbid the same
/// thing.
fn protects(warning: Warning) -> &'static str {
    match warning {
        Warning::NoExtractorFlue => "no-extractor",
        other => other.code(),
    }
}

type Field = fn(&mut Flames) -> &mut Answer;

/// Every home one answer away from this one, that answer now «I do not know».
fn less_sure(home: Home, flames: Flames) -> Vec<(&'static str, Home, Flames)> {
    let mut all = Vec::new();
    if home.heater != "unknown" {
        let unknown = Home {
            heater: "unknown",
            ..home
        };
        all.push(("heater", unknown, flames));
    }
    if !home.stove.is_empty() {
        all.push(("stove", Home { stove: "", ..home }, flames));
    }
    let fields: [(&str, Field); 7] = [
        ("brazier", |f| &mut f.brazier),
        ("other_stove", |f| &mut f.other_stove),
        ("gas_cooker", |f| &mut f.gas_cooker),
        ("water_heater", |f| &mut f.water_heater),
        ("vents", |f| &mut f.vents),
        ("co_alarm", |f| &mut f.co_alarm),
        ("flue_checked", |f| &mut f.flue_checked),
    ];
    for (name, field) in fields {
        let mut changed = flames;
        if *field(&mut changed) != Answer::Unknown {
            *field(&mut changed) = Answer::Unknown;
            all.push((name, home, changed));
        }
    }
    all
}

/// Saying «I do not know» to one answer never takes away a warning that
/// protects life, nor turns a refusal to seal into a permission.
#[test]
fn not_knowing_never_leaves_anyone_less_protected() {
    use Measure::*;
    let plans: [&[Measure]; 3] = [
        &[CeilingInsulation, Draughtproofing],
        &[
            RemoveBrazier,
            RemoveSecondStove,
            WaterHeaterOutside,
            Ventilation,
            CoAlarm,
            CeilingInsulation,
        ],
        &[ElectricHeater, CeilingInsulation],
    ];
    let all = [Answer::No, Answer::Yes, Answer::Unknown];
    let review_of = |home: Home, flames: Flames, wanted: &[Measure]| {
        let (main, todays) = heard(home);
        judge(main, todays, flames, Some(20.0), wanted)
    };
    let mut compared = 0_u64;
    // Each kind of failure: how often, and the first home that showed it.
    let mut wrong = std::collections::BTreeMap::<String, (u64, String)>::new();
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
            for wanted in plans {
                let sure = review_of(home, flames, wanted);
                for (changed, other, unsure_flames) in less_sure(home, flames) {
                    let unsure = review_of(other, unsure_flames, wanted);
                    compared += 1;
                    let mut fail = |kind: String| {
                        wrong
                            .entry(kind)
                            .or_insert_with(|| {
                                let at = format!(
                                    "{} {:?} {flames:?} wanted={wanted:?}",
                                    home.heater, home.stove
                                );
                                (0, at)
                            })
                            .0 += 1;
                    };
                    let still: Vec<&str> =
                        unsure.plan.warnings().into_iter().map(protects).collect();
                    for warning in sure.plan.warnings() {
                        // The one exception, by name. Cleaning the flue and
                        // having an installer check it presume there is a flue,
                        // and someone who does not know their heater cannot be
                        // told there is one: the refusal already sends an
                        // installer to say which it is. The alarm that warning
                        // also asks for has to stay.
                        let flue_care = changed == "heater"
                            && protects(warning) == "flued-fire"
                            && still.contains(&"co-alarm");
                        if !flue_care && !still.contains(&protects(warning)) {
                            let was = if changed == "heater" { home.heater } else { "" };
                            fail(format!("{changed} {was}: loses {}", protects(warning)));
                        }
                    }
                    for &measure in unsure.plan.measures() {
                        if measure.may_seal() && !sure.plan.measures().contains(&measure) {
                            fail(format!(
                                "{changed} on {}: permits {}",
                                home.heater,
                                measure.id()
                            ));
                        }
                    }
                }
            }
        }
    }
    println!("compared {compared} pairs");
    assert!(wrong.is_empty(), "compared {compared}\n{wrong:#?}");
}
