//! Properties 1 and 8 at the door the page uses: whatever JSON arrives, the
//! engine answers, never takes junk or silence for «no», and no figure that is
//! not a number reaches the advice.

#[path = "../../thermal/fixture/strategies.rs"]
mod strategies;

use abrigo_bindings::handle;
use proptest::prelude::*;
use serde_json::{Map, Value, json};
use strategies::config;

const KEYS: [&str; 7] = [
    "brazier",
    "otherStove",
    "gasCooker",
    "waterHeater",
    "vents",
    "coAlarm",
    "flueChecked",
];
const CLOSING: [&str; 5] = [
    "ceiling-insulation",
    "wall-insulation",
    "floor-insulation",
    "double-glazing",
    "draughtproofing",
];
const MEASURES: [&str; 15] = [
    "remove-brazier",
    "remove-second-stove",
    "water-heater-outside",
    "ventilation",
    "co-alarm",
    "electric-heater",
    "heat-pump",
    "flued-heater",
    "ceiling-insulation",
    "wall-insulation",
    "floor-insulation",
    "double-glazing",
    "draughtproofing",
    "night-curtains",
    "lower-thermostat",
];
const HEATERS: [&str; 7] = [
    "wood",
    "lpg",
    "kerosene",
    "electric",
    "pellet",
    "lpg-flued",
    "brazier",
];
const HOUSES: [&str; 3] = ["timber", "brick", "adobe"];

// Boxed: unboxed, these overflow a test thread's stack in a debug build.
fn junk() -> BoxedStrategy<Value> {
    prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::from),
        any::<i64>().prop_map(Value::from),
        any::<f64>().prop_map(|f| json!(f)),
        prop_oneof![
            Just("no"),
            Just("NO"),
            Just("No"),
            Just(""),
            Just("n"),
            Just("false"),
            Just("unknown")
        ]
        .prop_map(Value::from),
        ".{0,12}".prop_map(Value::from),
        Just(json!([])),
        Just(json!({})),
        Just(json!(["no"])),
    ]
    .boxed()
}

/// What a household says about one fire: a clear answer, nothing, or junk.
fn said() -> BoxedStrategy<Option<Value>> {
    prop_oneof![
        4 => Just(Some(json!("no"))),
        2 => Just(Some(json!("yes"))),
        1 => Just(Some(json!("unknown"))),
        1 => Just(None),
        1 => junk().prop_map(Some),
    ]
    .boxed()
}

fn flames() -> BoxedStrategy<Value> {
    let object = [said(), said(), said(), said(), said(), said(), said()].prop_map(|answers| {
        let map: Map<String, Value> = KEYS
            .iter()
            .zip(answers)
            .filter_map(|(k, a)| a.map(|a| ((*k).to_owned(), a)))
            .collect();
        Value::Object(map)
    });
    // Now and then everything is answered well, so the allowed side is tried.
    let clear = json!({"brazier":"no","otherStove":"no","gasCooker":"no","waterHeater":"no",
        "vents":"yes","coAlarm":"yes","flueChecked":"yes"});
    prop_oneof![8 => object, 2 => Just(clear), 1 => Just(Value::Null), 1 => junk()].boxed()
}

fn bills() -> BoxedStrategy<Value> {
    let clp = prop_oneof![
        (0.0..400_000.0f64).prop_map(|c| json!(c)),
        Just(json!(0)),
        Just(json!(1e300)),
        Just(json!(f64::MAX)),
        Just(json!(-1)),
        junk(),
    ];
    let bill = (0u64..14, clp).prop_map(|(month, clp)| json!({"month": month, "clp": clp}));
    prop_oneof![
        6 => Just(json!([])),
        2 => proptest::collection::vec(bill, 1..4).prop_map(Value::from),
        1 => junk(),
    ]
    .boxed()
}

fn load() {
    let csv = include_str!("../../../data/climate/concepcion.csv");
    ask(&json!({"v":1,"op":"climate","city":"concepcion","csv":csv}));
}

fn ask(request: &Value) -> Value {
    serde_json::from_str(&handle(request.to_string().as_bytes())).expect("JSON answer")
}

/// Every `{lo, mid, hi}` in an answer holds numbers, in order. serde writes
/// NaN and infinity as null, so a null here is one of them.
fn sound(value: &Value) -> Result<(), String> {
    match value {
        Value::Object(map) => {
            if map.contains_key("lo") || map.contains_key("hi") {
                let n = |k| {
                    value[k]
                        .as_f64()
                        .ok_or_else(|| format!("not a number: {value}"))
                };
                let (lo, mid, hi) = (n("lo")?, n("mid")?, n("hi")?);
                if !(lo <= mid && mid <= hi) {
                    return Err(format!("out of order: {value}"));
                }
            }
            map.values().try_for_each(sound)
        }
        Value::Array(items) => items.iter().try_for_each(sound),
        _ => Ok(()),
    }
}

/// Whether the request itself says in so many words that closing up is safe.
fn says_safe(flames: &Value, heater: &str, stove: &Value, plan: &[&str]) -> bool {
    let has = |m| plan.contains(&m);
    let is = |key: &str, what: &str| flames[key].as_str() == Some(what);
    let gone = |key: &str, measure| is(key, "no") || has(measure);
    let unflued = matches!(heater, "lpg" | "kerosene" | "brazier")
        && !has("electric-heater")
        && !has("heat-pump")
        && !has("flued-heater");
    let flued = has("flued-heater")
        || (matches!(heater, "wood" | "pellet" | "lpg-flued")
            && !has("electric-heater")
            && !has("heat-pump"));
    let fires = gone("brazier", "remove-brazier")
        && gone("otherStove", "remove-second-stove")
        && gone("waterHeater", "water-heater-outside");
    let air = if is("gasCooker", "no") {
        (is("vents", "yes") || has("ventilation"))
            && (!flued || is("coAlarm", "yes") || has("co-alarm"))
    } else {
        is("vents", "yes") && is("coAlarm", "yes")
    };
    // Today's wood, pellet or flued gas heater: its flue checked, and a wood
    // stove named as one of the closed kinds.
    let todays = matches!(heater, "wood" | "pellet" | "lpg-flued")
        && !has("electric-heater")
        && !has("heat-pump")
        && !has("flued-heater");
    let closed = matches!(
        stove.as_str(),
        Some("certified" | "double" | "single" | "cooker")
    );
    let unchecked = todays && (!is("flueChecked", "yes") || (heater == "wood" && !closed));
    !unflued && !unchecked && fires && air
}

proptest! {
    #![proptest_config(config(64))]

    #[test]
    fn p1_p8_silence_and_junk_are_never_no_and_every_figure_is_a_number(
        flames in flames(),
        heater in proptest::sample::select(HEATERS.to_vec()),
        house in proptest::sample::select(HOUSES.to_vec()),
        wanted in proptest::sample::subsequence(MEASURES.to_vec(), 0..=15),
        bills in bills(),
        stove in prop_oneof![
            5 => proptest::sample::select(vec![
                "certified", "double", "single", "cooker", "salamander", "fireplace",
            ]).prop_map(Value::from),
            2 => Just(Value::Null),
            1 => junk(),
        ],
        heats in prop_oneof![8 => Just(Value::Null), 1 => junk()],
    ) {
        load();
        let mut request = json!({"v":1,"op":"simulate","city":"concepcion","house":house,
            "heater":heater,"measures":wanted,"bills":bills,"heats":heats,"woodStove":stove});
        if !flames.is_null() {
            request["flames"] = flames.clone();
        }
        let out = ask(&request);
        prop_assert!(out["ok"].is_boolean(), "{out}");
        if out["ok"] == false {
            prop_assert!(out["error"].is_string(), "{out}");
            return Ok(());
        }
        sound(&out).map_err(TestCaseError::fail)?;
        let applied: Vec<&str> = out["applied"]
            .as_array().expect("applied").iter().filter_map(Value::as_str).collect();
        if applied.iter().any(|m| CLOSING.contains(m)) {
            prop_assert!(says_safe(&flames, heater, &stove, &applied), "{flames} {heater} {stove} {applied:?}");
        }
    }

    #[test]
    fn p8_any_request_gets_an_answer(
        op in prop_oneof![Just("catalog"), Just("climate"), Just("appraise"), Just("order"), Just("simulate")],
        fields in proptest::collection::vec(
            (proptest::sample::select(vec![
                "city", "house", "heater", "heats", "flames", "bills", "measures", "measure",
                "lead", "items", "csv", "v", "woodStove",
            ]), junk()),
            0..6,
        ),
        bytes in proptest::collection::vec(any::<u8>(), 0..64),
    ) {
        load();
        let mut request = json!({"v":1,"op":op,"city":"concepcion","house":"timber","heater":"wood",
            "measure":"draughtproofing","measures":[],"lead":"money","items":[]});
        for (key, value) in fields {
            request[key] = value;
        }
        let out = ask(&request);
        prop_assert!(out["ok"].is_boolean(), "{out}");
        sound(&out).map_err(TestCaseError::fail)?;
        let raw: Value = serde_json::from_str(&handle(&bytes)).expect("JSON answer");
        prop_assert_eq!(&raw["ok"], &json!(false));
    }
}
