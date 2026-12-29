//! «What to fix first»: the page appraises each improvement (so that bills and
//! workers stay in its hands) and `abrigo-economics` puts them in order.

use abrigo_economics::{Appraisal, Group, order};
use abrigo_thermal::safety::{Measure, Reason};
use abrigo_thermal::{Benefit, Range};
use serde_json::{Value, json};

fn range(v: &Value) -> Option<Range> {
    Some(Range {
        lo: v["lo"].as_f64()?,
        mid: v["mid"].as_f64()?,
        hi: v["hi"].as_f64()?,
    })
}

const NOTHING: Range = Range {
    lo: 0.0,
    mid: 0.0,
    hi: 0.0,
};

fn appraisal(item: &Value) -> Option<Appraisal> {
    Some(Appraisal {
        measure: Measure::from_id(item["id"].as_str()?)?,
        needs: Vec::new(),
        // Only whether it is refused matters to the order.
        refused: item["refused"].as_bool()?.then_some(Reason::NoVentilation),
        cost: range(&item["cost"]).unwrap_or(NOTHING),
        saving_clp: range(&item["saving"]),
        warmer_c: range(&item["warmer"]).unwrap_or(NOTHING),
    })
}

pub fn handle(request: &Value) -> Result<Value, &'static str> {
    let lead = match request["lead"].as_str() {
        Some("warmth") => Benefit::Warmth,
        Some("money") => Benefit::Money,
        _ => return Err("bad_request"),
    };
    let items = request["items"]
        .as_array()
        .and_then(|items| items.iter().map(appraisal).collect::<Option<Vec<_>>>())
        .ok_or("bad_request")?;
    let placed: Vec<Value> = order(&items, lead)
        .iter()
        .map(|p| {
            // Degrees bought with a dearer bill are not «fix this first».
            let dearer = p.appraisal.saving_clp.is_some_and(|s| s.hi < 0.0);
            json!({
                "id": p.appraisal.measure.id(),
                "worth": !dearer && matches!(p.group, Group::NearlyFree | Group::Investment),
                "places": [p.places.0, p.places.1],
            })
        })
        .collect();
    Ok(json!({"ok": true, "order": placed}))
}
