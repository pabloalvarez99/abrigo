//! WebAssembly interface: one JSON request in, one JSON answer out.
//!
//! The contract is `CONTRATO.md` ("Web <-> engine").

mod abi;
mod encode;
mod ops;
mod order;

use serde_json::{Value, json};

const VERSION: u64 = 1;

/// Answers one request. Never panics on bad input.
pub fn handle(request: &[u8]) -> String {
    answer(request)
        .unwrap_or_else(|code| json!({"ok": false, "error": code}))
        .to_string()
}

fn answer(request: &[u8]) -> Result<Value, &'static str> {
    let request: Value = serde_json::from_slice(request).map_err(|_| "bad_json")?;
    if request["v"].as_u64() != Some(VERSION) {
        return Err("bad_version");
    }
    match request["op"].as_str() {
        Some("catalog") => Ok(ops::catalog()),
        Some("climate") => ops::load_climate(&request),
        Some("appraise") => ops::appraise(&request),
        Some("order") => order::handle(&request),
        Some("simulate") => ops::simulate(&request),
        _ => Err("unknown_op"),
    }
}

#[cfg(test)]
mod refusals;

#[cfg(test)]
mod tests {
    use super::handle;
    use serde_json::{Value, json};

    #[test]
    fn takes_every_city_s_committed_climate() {
        for city in abrigo_catalog::CITIES {
            let path = format!(
                "{}/../../data/climate/{}.csv",
                env!("CARGO_MANIFEST_DIR"),
                city.slug
            );
            let csv = std::fs::read_to_string(path).unwrap();
            let request = serde_json::json!({"v":1,"op":"climate","city":city.slug,"csv":csv});
            assert_eq!(handle(request.to_string().as_bytes()), r#"{"ok":true}"#);
        }
    }

    /// Concepción end to end, with the committed weather.
    #[test]
    fn simulates_a_house_in_concepcion() {
        let ask = |request: Value| -> Value {
            serde_json::from_str(&handle(request.to_string().as_bytes())).unwrap()
        };
        let csv = include_str!("../../../data/climate/concepcion.csv");
        ask(json!({"v":1,"op":"climate","city":"concepcion","csv":csv}));
        let none = json!({"brazier":"no","otherStove":"no","gasCooker":"no","waterHeater":"no"});
        let run = |measures: &[&str], flames: &Value| {
            ask(
                json!({"v":1,"op":"simulate","city":"concepcion","house":"timber",
                "heater":"electric","flames":flames,"measures":measures}),
            )
        };
        let before = run(&[], &none);
        let after = run(&["ventilation", "ceiling-insulation"], &none);
        let mid = |a: &Value, path: &str| a.pointer(path).unwrap().as_f64().unwrap();
        assert!(mid(&after, "/lossW/roof/mid") < 0.5 * mid(&before, "/lossW/roof/mid"));
        assert!(mid(&after, "/warmerC/mid") > 0.3);
        assert!(mid(&before, "/monthlyClp/lo") > 0.0);
        assert!(mid(&before, "/costs/ceiling-insulation/lo") > 0.0);

        // Nothing answered: neither sealing nor insulating gets through.
        let unknown = run(
            &["ventilation", "ceiling-insulation", "draughtproofing"],
            &Value::Null,
        );
        assert_eq!(unknown["blocked"].as_array().unwrap().len(), 2);
        assert_eq!(unknown["applied"], json!(["ventilation"]));
        let no_vents = run(&["ceiling-insulation"], &none);
        assert_eq!(no_vents["blocked"][0]["add"], "ventilation");

        // A low bill pulls the estimate down and narrows it. A wood stove, so the
        // heater is not flat out and there is a range to narrow.
        let billed = |bills: Value| {
            ask(
                json!({"v":1,"op":"simulate","city":"concepcion","house":"timber",
                "heater":"wood","flames":none,"measures":[],"bills":bills}),
            )
        };
        let prior = billed(json!([]));
        let lean = billed(json!([{"month":6,"clp":30000},{"month":7,"clp":35000}]));
        assert_eq!(lean["calibrated"], true);
        assert!(mid(&lean, "/monthlyKwh/mid") < mid(&prior, "/monthlyKwh/mid"));
        let width = |a: &Value| mid(a, "/monthlyKwh/hi") - mid(a, "/monthlyKwh/lo");
        assert!(width(&lean) < width(&prior), "{lean} {prior}");
        // Bills no house like this could produce teach nothing and narrow nothing.
        for clp in [150_000, 900_000] {
            let wild = billed(json!([{"month":7,"clp":clp}]));
            assert_eq!(wild["billsUnexplained"], true, "{clp}");
            assert_eq!(wild["calibrated"], false);
            assert_eq!(wild["monthlyKwh"], prior["monthlyKwh"]);
        }
        // Whatever is said to be adjusted stays near what was paid.
        for tenths in 4..=25 {
            let clp = prior["monthlyClp"]["mid"].as_f64().unwrap() * f64::from(tenths) / 10.0;
            let r = billed(json!([{"month":7,"clp":clp}]));
            if r["calibrated"] == true {
                let range = &r["monthlyClp"];
                assert!(clp >= range["lo"].as_f64().unwrap() * 0.75, "{clp} {range}");
                assert!(clp <= range["hi"].as_f64().unwrap() * 1.25, "{clp} {range}");
            }
        }
        // Gas cooker: vents and alarm are requirements, not advice beside the card.
        let cooking_with = |measures: &[&str], water_heater: &str, there: &str| {
            ask(
                json!({"v":1,"op":"simulate","city":"concepcion","house":"timber","heater":"electric",
                "flames":{"brazier":"no","otherStove":"no","gasCooker":"yes","waterHeater":water_heater,
                    "vents":there,"coAlarm":there},
                "measures":measures}),
            )
        };
        let cooking =
            |measures: &[&str], water_heater: &str| cooking_with(measures, water_heater, "yes");
        let offered = |a: &Value| {
            a["applied"]
                .as_array()
                .unwrap()
                .contains(&json!("ceiling-insulation"))
        };
        // Planning them is not enough: saying no, or not knowing, blocks.
        let all = ["ventilation", "co-alarm", "ceiling-insulation"];
        for there in ["no", "unknown"] {
            assert!(!offered(&cooking_with(&all, "no", there)));
        }
        assert!(offered(&cooking(&["ceiling-insulation"], "no")));
        // A water heater indoors blocks sealing and insulating whatever else is done.
        assert!(!offered(&cooking(&all, "yes")));
        assert_eq!(billed(json!([{"month":13,"clp":1}]))["error"], "bad_bills");
        assert_eq!(billed(json!([{"month":7,"clp":-1}]))["error"], "bad_bills");
    }

    /// The stove the person picks reaches the rule; leaving it out is not
    /// taken for a closed one.
    #[test]
    fn a_wood_home_is_closed_up_only_around_a_stove_it_has_named() {
        let ask = |request: Value| -> Value {
            serde_json::from_str(&handle(request.to_string().as_bytes())).unwrap()
        };
        let csv = include_str!("../../../data/climate/concepcion.csv");
        ask(json!({"v":1,"op":"climate","city":"concepcion","csv":csv}));
        let run = |stove: Value| {
            ask(
                json!({"v":1,"op":"simulate","city":"concepcion","house":"timber",
                "heater":"wood","woodStove":stove,"measures":["ceiling-insulation"],
                "flames":{"brazier":"no","otherStove":"no","gasCooker":"no",
                    "waterHeater":"no","vents":"yes","coAlarm":"yes","flueChecked":"yes"}}),
            )
        };
        for stove in [Value::Null, json!("salamander"), json!("fireplace")] {
            assert_eq!(run(stove.clone())["applied"], json!([]), "{stove}");
        }
        for stove in ["certified", "double", "single", "cooker"] {
            assert_eq!(
                run(json!(stove))["applied"],
                json!(["ceiling-insulation"]),
                "{stove}"
            );
        }
        assert_eq!(run(json!("toaster"))["error"], "unknown_stove");

        // A named stove that nobody has said was checked closes nothing, and a
        // brazier as the main heater is warned about as a brazier.
        let unchecked = ask(
            json!({"v":1,"op":"simulate","city":"concepcion","house":"timber",
            "heater":"wood","woodStove":"double","measures":["ceiling-insulation"],
            "flames":{"brazier":"no","otherStove":"no","gasCooker":"no",
                "waterHeater":"no","vents":"yes","coAlarm":"yes"}}),
        );
        assert_eq!(unchecked["applied"], json!([]));
        let brazier = ask(
            json!({"v":1,"op":"simulate","city":"concepcion","house":"timber",
            "heater":"brazier","flames":{"brazier":"no"}}),
        );
        let codes: Vec<&str> = brazier["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|w| w["code"].as_str())
            .collect();
        assert!(
            codes.contains(&"co-brazier") && !codes.contains(&"co-indoors"),
            "{codes:?}"
        );

        // The card of a home with no vents still says so when its stove is not
        // named either: meeting one reason would not be enough.
        let card = ask(
            json!({"v":1,"op":"appraise","city":"concepcion","house":"timber",
            "heater":"wood","measure":"ceiling-insulation",
            "flames":{"brazier":"no","otherStove":"no","gasCooker":"no","waterHeater":"no"}}),
        );
        let reason = card["reason"]["es"].as_str().unwrap();
        assert!(reason.contains("sin rejillas de ventilación"), "{reason}");
        assert!(reason.contains("eligiendo su dibujo"), "{reason}");
    }

    /// Santiago, «none of those»: the page deduced an electric heater without
    /// ruling out a stove with a flue.
    #[test]
    fn electric_beside_a_stove_or_an_uncleared_flue_closes_nothing() {
        let ask = |request: Value| -> Value {
            serde_json::from_str(&handle(request.to_string().as_bytes())).unwrap()
        };
        let csv = include_str!("../../../data/climate/santiago.csv");
        ask(json!({"v":1,"op":"climate","city":"santiago","csv":csv}));
        let seals = |stove: Value, flue: Value| {
            let request = json!({"v":1,"city":"santiago","house":"timber","heater":"electric",
                "woodStove":stove,"flames":{"brazier":"no","otherStove":"no","gasCooker":"no",
                "waterHeater":"no","vents":"yes","coAlarm":"yes","flueChecked":flue}});
            let with = |op: &str, extra: (&str, Value)| {
                let mut r = request.clone();
                r["op"] = json!(op);
                r[extra.0] = extra.1;
                ask(r)
            };
            let sim = with("simulate", ("measures", json!(["ceiling-insulation"])));
            let card = with("appraise", ("measure", json!("ceiling-insulation")));
            let applied = sim["applied"] == json!(["ceiling-insulation"]);
            assert_eq!(card["refused"], json!(!applied), "{card}");
            applied
        };
        for flue in ["unknown", "no"] {
            assert!(!seals(Value::Null, json!(flue)), "{flue}");
        }
        for stove in [
            "certified",
            "double",
            "single",
            "cooker",
            "salamander",
            "fireplace",
        ] {
            for flue in [json!("yes"), Value::Null] {
                assert!(!seals(json!(stove), flue), "{stove}");
            }
        }
        // The control: nothing points to a flue.
        assert!(seals(Value::Null, Value::Null));
        assert!(seals(Value::Null, json!("yes")));
    }

    #[test]
    fn bad_requests_answer_with_a_code() {
        for (request, code) in [
            (&b"{"[..], "bad_json"),
            (&[0xff, 0xfe], "bad_json"),
            (br#"{"v":2,"op":"catalog"}"#, "bad_version"),
            (br#"{"v":1,"op":"nope"}"#, "unknown_op"),
            (br#"{"v":1,"op":"simulate"}"#, "unknown_house"),
            (
                br#"{"v":1,"op":"simulate","house":"timber","heater":"wood","flames":"no"}"#,
                "bad_flames",
            ),
            (
                br#"{"v":1,"op":"climate","city":"atlantis"}"#,
                "unknown_city",
            ),
            (
                br#"{"v":1,"op":"climate","city":"temuco","csv":"a,b"}"#,
                "bad_climate",
            ),
        ] {
            assert_eq!(
                handle(request),
                format!(r#"{{"error":"{code}","ok":false}}"#)
            );
        }
    }
}
