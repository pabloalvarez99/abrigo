//! WebAssembly interface: one JSON request in, one JSON answer out.
//!
//! The contract is `CONTRATO.md` ("Web <-> engine"). The engine is not wired yet, so
//! `catalog` and `simulate` answer `engine_not_ready` instead of made-up numbers.

mod abi;
// Wired to `simulate` when the catalog of houses lands.
#[allow(dead_code)]
mod encode;

use abrigo_catalog::{CITIES, Climate};
use serde_json::{Value, json};
use std::{cell::RefCell, collections::BTreeMap};

thread_local! {
    /// Weather handed over by the page, by city.
    static CLIMATES: RefCell<BTreeMap<&'static str, Climate>> = const { RefCell::new(BTreeMap::new()) };
}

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
        Some("climate") => load_climate(&request),
        Some("catalog" | "simulate") => Err("engine_not_ready"),
        _ => Err("unknown_op"),
    }
}

fn load_climate(request: &Value) -> Result<Value, &'static str> {
    let city = CITIES
        .iter()
        .find(|c| request["city"].as_str() == Some(c.slug))
        .ok_or("unknown_city")?;
    let csv = request["csv"].as_str().ok_or("bad_climate")?;
    let climate = Climate::parse(csv).map_err(|_| "bad_climate")?;
    // `assess` needs a whole year.
    if climate.hours.len() != 8760 {
        return Err("bad_climate");
    }
    CLIMATES.with_borrow_mut(|all| all.insert(city.slug, climate));
    Ok(json!({"ok": true}))
}

#[cfg(test)]
mod tests {
    use super::handle;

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

    #[test]
    fn bad_requests_answer_with_a_code() {
        for (request, code) in [
            (&b"{"[..], "bad_json"),
            (&[0xff, 0xfe], "bad_json"),
            (br#"{"v":2,"op":"catalog"}"#, "bad_version"),
            (br#"{"v":1,"op":"nope"}"#, "unknown_op"),
            (br#"{"v":1,"op":"simulate"}"#, "engine_not_ready"),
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
