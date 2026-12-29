//! From the request a page sends to the words the person reads: each way of
//! heating, with nothing else going on and with one answer at a time changed.
//! `thermal/tests/not_alone.rs` walks every combination of the rule itself.

use super::handle;
use serde_json::{Value, json};
use std::collections::BTreeMap;

const BRAZIER: &str = "Un brasero adentro";
const PARAFFIN: &str = "parafina y a gas sin cañón";
const UNKNOWN: &str = "No sabes qué estufa tienes";
const SECOND: &str = "otra estufa botando";
const WATER: &str = "un calefón";
const OPEN: &str = "salamandra, una estufa hechiza o una chimenea";
const FLUE: &str = "revisar tu estufa y su cañón";
const VENTS: &str = "rejillas de ventilación";
const ALARM: &str = "detector de monóxido";

const HEATERS: [&str; 8] = [
    "wood",
    "pellet",
    "lpg-flued",
    "electric",
    "kerosene",
    "lpg",
    "brazier",
    "unknown",
];
/// The drawings, and `""` for none picked.
const STOVES: [&str; 7] = [
    "",
    "certified",
    "double",
    "single",
    "cooker",
    "salamander",
    "fireplace",
];

struct Answers {
    heater: &'static str,
    stove: &'static str,
    brazier: &'static str,
    second: &'static str,
    cooker: &'static str,
    water: &'static str,
    vents: &'static str,
    alarm: &'static str,
    flue: &'static str,
}

/// From the answers alone, what the refusal has to speak of, gravest first.
fn gravest(a: &Answers) -> Option<&'static str> {
    let electric = a.heater == "electric";
    let flued = matches!(a.heater, "wood" | "pellet" | "lpg-flued");
    let open =
        matches!(a.stove, "salamander" | "fireplace") || a.heater == "wood" && a.stove.is_empty();
    let doubtful = electric && (!a.stove.is_empty() || a.flue != "yes");
    [
        // Today's heater first; the last sentence covers the other flames.
        (a.heater == "brazier", BRAZIER),
        (matches!(a.heater, "kerosene" | "lpg"), PARAFFIN),
        (a.heater == "unknown", UNKNOWN),
        (a.brazier != "no", BRAZIER),
        (a.second != "no", SECOND),
        (a.water != "no", WATER),
        (open && (a.heater == "wood" || electric), OPEN),
        (flued && a.flue != "yes" || doubtful, FLUE),
        (a.vents != "yes", VENTS),
        (a.alarm != "yes" && (a.cooker != "no" || flued), ALARM),
    ]
    .into_iter()
    .find_map(|(on, name)| on.then_some(name))
}

fn ask(request: &Value) -> Value {
    serde_json::from_str(&handle(request.to_string().as_bytes())).unwrap()
}

fn simulate(a: &Answers, measures: &[&str]) -> Value {
    let stove = (!a.stove.is_empty()).then_some(a.stove);
    ask(
        &json!({"v":1,"op":"simulate","city":"concepcion","house":"timber",
        "heater":a.heater,"woodStove":stove,"measures":measures,
        "flames":{"brazier":a.brazier,"otherStove":a.second,"gasCooker":a.cooker,
            "waterHeater":a.water,"vents":a.vents,"coAlarm":a.alarm,"flueChecked":a.flue}}),
    )
}

fn warnings(reply: &Value) -> String {
    reply["warnings"]
        .as_array()
        .map_or_else(String::new, |all| {
            all.iter()
                .map(|w| w["text"]["es"].as_str().unwrap_or_default())
                .collect()
        })
}

#[test]
fn every_answer_gets_the_refusal_that_names_it() {
    let csv = include_str!("../../../data/climate/concepcion.csv");
    ask(&json!({"v":1,"op":"climate","city":"concepcion","csv":csv}));
    // Brazier, second stove, cooker, water heater, vents, alarm, flue.
    let quiet = ["no", "no", "no", "no", "yes", "yes", "yes"];
    let changes = [
        None,
        Some((0, "yes")),
        Some((1, "unknown")),
        Some((3, "yes")),
        Some((4, "unknown")),
        Some((5, "unknown")),
        Some((6, "unknown")),
    ];
    // Each kind of failure, with the first home that showed it.
    let mut wrong: BTreeMap<String, String> = BTreeMap::new();
    let mut walked = 0;
    for heater in HEATERS {
        let stoves: &[&str] = if matches!(heater, "wood" | "electric") {
            &STOVES
        } else {
            &STOVES[..1]
        };
        for &stove in stoves {
            for change in changes {
                let mut said = quiet;
                if let Some((i, value)) = change {
                    said[i] = value;
                }
                let [brazier, second, cooker, water, vents, alarm, flue] = said;
                let a = Answers {
                    heater,
                    stove,
                    brazier,
                    second,
                    cooker,
                    water,
                    vents,
                    alarm,
                    flue,
                };
                walked += 1;
                let home = format!(
                    "{heater} {stove:?} brazier={} second={} cooker={} water={} vents={} alarm={} flue={}",
                    a.brazier, a.second, a.cooker, a.water, a.vents, a.alarm, a.flue
                );
                let reply = simulate(&a, &["ceiling-insulation"]);
                let refusal = reply["blocked"][0]["reason"]["es"].as_str();
                let expected = gravest(&a);
                let named = match (refusal, expected) {
                    (Some(text), Some(name)) => text.contains(name),
                    (None, None) => reply["error"].is_null(),
                    _ => false,
                };
                if !named {
                    let got = refusal.map(str::to_string).unwrap_or(reply.to_string());
                    wrong
                        .entry(format!("{heater}: wants {expected:?}"))
                        .or_insert_with(|| format!("{home} -> {got}"));
                }
                let said = warnings(&reply);
                if matches!(heater, "brazier" | "unknown") && said.contains(PARAFFIN) {
                    wrong.insert(format!("{heater}: warned as paraffin"), home.clone());
                }
                if gravest(&a) == Some(OPEN) && said.contains("instalador debe revisar la estufa") {
                    wrong.insert(format!("{heater}: a check offered"), home);
                }
            }
        }
    }
    assert_eq!(walked, 20 * 7);
    assert!(wrong.is_empty(), "{wrong:#?}");
}
