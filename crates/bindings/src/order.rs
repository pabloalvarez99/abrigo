//! «What to fix first»: the engine's appraisals as JSON and back. The page asks
//! for one improvement at a time, so that it can spread them over workers, and
//! then has `abrigo-economics` put them in order.

use abrigo_catalog::{HouseSpec, measure_cost};
use abrigo_economics::{Appraisal, Group, order};
use abrigo_thermal::safety::{Kind, Measure, Reason};
use abrigo_thermal::{Benefit, Range};
use serde_json::{Value, json};

use crate::encode;

const NOTHING: Range = Range {
    lo: 0.0,
    mid: 0.0,
    hi: 0.0,
};

/// What a card shows. For something that can be done for free, `cost` counts
/// only what safety adds; buying it new is `ifBought`.
pub fn card(a: &Appraisal, spec: &HouseSpec) -> Value {
    let own = measure_cost(a.measure.id(), spec)
        .filter(|c| c.hi > 0.0)
        .map(|c| Range {
            lo: c.lo,
            mid: c.mid,
            hi: c.hi,
        });
    let free = a.measure.is_free();
    let cost = match own {
        Some(own) if free => Range {
            lo: a.cost.lo - own.lo,
            mid: a.cost.mid - own.mid,
            hi: a.cost.hi - own.hi,
        },
        _ => a.cost,
    };
    json!({
        "ok": true,
        "id": a.measure.id(),
        "kind": match a.kind { Kind::Safety => "safety", Kind::Saving => "saving" },
        "needed": a.needed,
        // Nothing to do «first» for what will not be done.
        "needs": a.needs.iter().filter(|_| a.refused.is_none()).map(|m| m.id()).collect::<Vec<_>>(),
        "refused": a.refused.is_some(),
        // A home with others above or below has no roof or floor of its own to insulate.
        "notHere": a.refused == Some(Reason::NotThisHouse),
        "cost": (cost.hi > 0.0).then(|| encode::range(cost)),
        "ifBought": own.filter(|_| free).map(encode::range),
        "saving": a.saving_clp.map(encode::range),
        "warmer": encode::range(a.warmer_c),
    })
}

fn range(v: &Value) -> Option<Range> {
    Some(Range {
        lo: v["lo"].as_f64()?,
        mid: v["mid"].as_f64()?,
        hi: v["hi"].as_f64()?,
    })
}

fn appraisal(item: &Value) -> Option<Appraisal> {
    Some(Appraisal {
        refused_first: None,
        measure: Measure::from_id(item["id"].as_str()?)?,
        kind: match item["kind"].as_str()? {
            "safety" => Kind::Safety,
            "saving" => Kind::Saving,
            _ => return None,
        },
        needed: item["needed"].as_bool()?,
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
    let mut placed = order(&items, lead);
    // Among dangers, what costs nothing comes first, then the cheapest.
    let dangers = placed
        .iter()
        .take_while(|p| p.group == Group::Safety)
        .count();
    placed[..dangers].sort_by(|a, b| a.appraisal.cost.mid.total_cmp(&b.appraisal.cost.mid));
    let placed: Vec<Value> = placed
        .iter()
        .map(|p| {
            json!({
                "id": p.appraisal.measure.id(),
                "worth": matches!(p.group, Group::Safety | Group::NearlyFree | Group::Investment),
                "places": [p.places.0, p.places.1],
            })
        })
        .collect();
    Ok(json!({"ok": true, "order": placed}))
}
