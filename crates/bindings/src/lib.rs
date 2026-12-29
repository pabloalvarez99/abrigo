//! WebAssembly interface: one JSON request in, one JSON answer out.
//!
//! The contract is `CONTRATO.md` ("Web <-> engine"). The engine is not wired yet, so
//! `catalog` and `simulate` answer `engine_not_ready` instead of made-up numbers.

mod abi;
// Wired to `simulate` when the catalog of houses lands.
#[allow(dead_code)]
mod encode;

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
        Some("catalog" | "simulate") => Err("engine_not_ready"),
        _ => Err("unknown_op"),
    }
}

#[cfg(test)]
mod tests {
    use super::handle;

    #[test]
    fn bad_requests_answer_with_a_code() {
        for (request, code) in [
            (&b"{"[..], "bad_json"),
            (&[0xff, 0xfe], "bad_json"),
            (br#"{"v":2,"op":"catalog"}"#, "bad_version"),
            (br#"{"v":1,"op":"nope"}"#, "unknown_op"),
            (br#"{"v":1,"op":"simulate"}"#, "engine_not_ready"),
        ] {
            assert_eq!(
                handle(request),
                format!(r#"{{"error":"{code}","ok":false}}"#)
            );
        }
    }
}
