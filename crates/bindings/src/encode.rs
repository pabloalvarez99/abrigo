//! The engine's answer as the contract's JSON.

use abrigo_thermal::safety::Reason;
use abrigo_thermal::{Assessment, Benefit, MouldRisk, Range, Reach, VALIDATED};
use serde_json::{Value, json};

/// A missing or non-finite figure is `null`, never zero.
pub fn range(r: Range) -> Value {
    if [r.lo, r.mid, r.hi].iter().all(|v| v.is_finite()) {
        json!({"lo": r.lo, "mid": r.mid, "hi": r.hi})
    } else {
        Value::Null
    }
}

pub fn assessment(a: &Assessment) -> Value {
    let loss = a.loss_w;
    let risk = match a.humidity.mould_risk {
        MouldRisk::Low => "low",
        MouldRisk::Medium => "medium",
        MouldRisk::High => "high",
    };
    json!({
        "ok": true,
        "night": {"outdoorC": a.outdoor_c, "indoorC": range(a.indoor_c),
            "coldestC": range(a.indoor_coldest_c)},
        "lossW": {
            "roof": range(loss.roof), "walls": range(loss.walls), "windows": range(loss.windows),
            "floor": range(loss.floor), "air": range(loss.air),
        },
        "lead": match a.lead {
            Benefit::Warmth => "warmth",
            Benefit::Money => "money",
        },
        "comfort": {
            "setpointC": a.comfort.setpoint_c,
            "reaches": match a.comfort.reaches {
                Reach::Yes => "yes",
                Reach::Sometimes => "sometimes",
                Reach::No => "no",
            },
        },
        "monthlyKwh": range(a.monthly_kwh),
        "monthlyClp": a.monthly_clp.map(range),
        "savingClp": a.saving_clp.map(range),
        "warmerC": range(a.warmer_c),
        "humidity": {"mouldRisk": risk, "indoorRh": range(a.humidity.indoor_rh)},
        "applied": a.applied.iter().map(|m| m.id()).collect::<Vec<_>>(),
        "blocked": a.blocked.iter().map(|(m, why)| json!({
            "measure": m.id(), "reason": {"es": why.text_es(), "en": why.text_en()},
            "add": match why {
                Reason::NoVentilation => Some("ventilation"),
                Reason::NoCoAlarm => Some("co-alarm"),
                _ => None,
            },
        })).collect::<Vec<_>>(),
        "warnings": a.warnings.iter().map(|w| json!({
            "code": w.code(),
            "url": w.source_url(),
            "severity": if w.is_danger() { "danger" } else { "info" },
            "text": {"es": w.text_es(), "en": w.text_en()},
        })).collect::<Vec<_>>(),
        "validated": VALIDATED,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_figure_that_is_not_a_number_is_null() {
        let r = |mid| Range {
            lo: 0.0,
            mid,
            hi: 2.0,
        };
        assert_eq!(range(r(1.0)), json!({"lo": 0.0, "mid": 1.0, "hi": 2.0}));
        assert_eq!(range(r(f64::NAN)), Value::Null);
    }
}
