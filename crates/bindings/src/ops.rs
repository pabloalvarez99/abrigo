//! `catalog`, `climate` and `simulate`.

use crate::{encode, order};
use abrigo_calibration::{Bill, calibrate};
use abrigo_catalog::HouseSpec;
use abrigo_catalog::{
    CITIES, Climate, Fuel, HEATERS, HeaterKind, Source, fuel_price, houses, measure_cost,
    usual_heated_fraction, usual_heater,
};
use abrigo_economics::appraise_with;
use abrigo_thermal::safety::{Answer, Flames, Measure, Reason};
use abrigo_thermal::{Variant, assess_with};
use serde_json::{Value, json};
use std::{cell::RefCell, collections::BTreeMap};

thread_local! {
    /// Weather handed over by the page, by city.
    static CLIMATES: RefCell<BTreeMap<&'static str, Climate>> = const { RefCell::new(BTreeMap::new()) };
    /// The last fit: it is slow, and every ticked box asks again.
    static FIT: RefCell<Option<(String, Option<[Variant; 3]>)>> = const { RefCell::new(None) };
}

/// Required wording of the weather data's licence.
const CLIMATE_SOURCE: Source = Source {
    name: "Weather data by Open-Meteo.com (ERA5, Copernicus), CC BY 4.0",
    url: "https://open-meteo.com/",
    date: "2026-12-28",
    assumed: false,
};

fn source(s: &Source) -> Value {
    json!({"name": s.name, "url": s.url, "date": s.date, "assumed": s.assumed})
}

pub fn catalog() -> Value {
    json!({
        "ok": true,
        "cities": CITIES.iter().map(|c| json!({
            "id": c.slug, "name": c.name, "usualHeater": usual_heater(c.slug).id,
        })).collect::<Vec<_>>(),
        "houses": houses().iter().map(|h| json!({
            "id": h.id, "name": {"es": h.name_es, "en": h.name_en},
            "note": {"es": h.note_es, "en": h.note_en},
        })).collect::<Vec<_>>(),
        "heaters": HEATERS.iter().map(|h| json!({
            "id": h.id, "name": {"es": h.name_es, "en": h.name_en},
            "combustion": h.heater.fuel.is_combustion(), "vented": h.heater.flued,
        })).collect::<Vec<_>>(),
        "measures": Measure::ALL.iter().map(|m| json!({
            "id": m.id(), "name": {"es": m.name_es(), "en": m.name_en()}, "free": m.is_free(),
        })).collect::<Vec<_>>(),
        "sources": [source(&CLIMATE_SOURCE)],
    })
}

pub fn load_climate(request: &Value) -> Result<Value, &'static str> {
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

fn heater(id: &Value) -> Result<&'static HeaterKind, &'static str> {
    HEATERS
        .iter()
        .find(|h| id.as_str() == Some(h.id))
        .ok_or("unknown_heater")
}

/// What else burns in the house. Anything not said is `Unknown`, which the life
/// rule treats as present; an unreadable answer is an error, never a "no".
fn flames(value: &Value) -> Result<Flames, &'static str> {
    let answer = |key: &str| match &value[key] {
        Value::Null => Ok(Answer::Unknown),
        Value::String(s) if s == "unknown" => Ok(Answer::Unknown),
        Value::String(s) if s == "yes" => Ok(Answer::Yes),
        Value::String(s) if s == "no" => Ok(Answer::No),
        _ => Err("bad_flames"),
    };
    if !(value.is_null() || value.is_object()) {
        return Err("bad_flames");
    }
    Ok(Flames {
        brazier: answer("brazier")?,
        other_stove: answer("otherStove")?,
        gas_cooker: answer("gasCooker")?,
        water_heater: answer("waterHeater")?,
    })
}

/// A list of ids; absent means none.
fn list(value: &Value) -> Result<&[Value], &'static str> {
    match value {
        Value::Null => Ok(&[]),
        Value::Array(items) => Ok(items),
        _ => Err("bad_list"),
    }
}

/// Winter bills, in pesos, as fuel bought at `clp_per_kwh`.
fn bills(value: &Value, clp_per_kwh: Option<f64>) -> Result<Vec<Bill>, &'static str> {
    let items = list(value)?;
    if items.is_empty() {
        return Ok(Vec::new());
    }
    let price = clp_per_kwh.ok_or("no_price")?;
    if items.len() > 12 {
        return Err("bad_bills");
    }
    items
        .iter()
        .map(|b| {
            let month = b["month"]
                .as_u64()
                .and_then(|m| u8::try_from(m).ok())
                .filter(|m| (1..=12).contains(m));
            let clp = b["clp"].as_f64().filter(|c| c.is_finite() && *c >= 0.0);
            match (month, clp) {
                (Some(month), Some(clp)) => Ok(Bill {
                    month,
                    kwh: clp / price,
                }),
                _ => Err("bad_bills"),
            }
        })
        .collect()
}

/// How far the typical bill may sit from what the fit predicts for its month.
/// The calibration tolerates more, but the range shown is about ±10 %: beyond
/// this the page would claim an adjustment that leaves out what was paid.
const PAID_OVER_PREDICTED: std::ops::RangeInclusive<f64> = 0.8..=1.25;

fn close_to_paid(bills: &[Bill], predicted: &[f64]) -> bool {
    let mut ratios: Vec<f64> = bills
        .iter()
        .zip(predicted)
        .map(|(b, p)| b.kwh / p)
        .collect();
    ratios.sort_by(f64::total_cmp);
    let median = (ratios[(ratios.len() - 1) / 2] + ratios[ratios.len() / 2]) / 2.0;
    PAID_OVER_PREDICTED.contains(&median)
}

/// The fitted guesses, or `None` when the model cannot explain the bills: then
/// it has learnt nothing and must not look as if it had.
fn fit(climate: &Climate, spec: &HouseSpec, bills: &[Bill]) -> Option<[Variant; 3]> {
    let key = format!("{:?}{:?}{bills:?}", climate.site, spec);
    FIT.with_borrow_mut(|last| match last {
        Some((k, v)) if *k == key => *v,
        _ => {
            let fit = calibrate(climate, spec, bills);
            let v = (fit.explains && close_to_paid(bills, &fit.predicted)).then(|| fit.variants());
            *last = Some((key, v));
            v
        }
    })
}

/// The house a request describes, with its weather, prices and bills.
struct Home<'a> {
    climate: &'a Climate,
    city: &'a str,
    spec: HouseSpec,
    house: abrigo_catalog::HouseKind,
    main: &'static HeaterKind,
    flames: Flames,
    price: &'a dyn Fn(Fuel) -> Option<f64>,
    fitted: Option<[Variant; 3]>,
    billed: bool,
    gas: Gas,
}

/// A gas cooker: nothing that closes the house is offered until the person says
/// the permanent vents and the monoxide alarm are already there.
#[derive(Clone, Copy, PartialEq)]
enum Gas {
    None,
    Unconfirmed(Reason),
    Confirmed,
}

const CONFIRMED_BY_ANSWERS: [Measure; 2] = [Measure::Ventilation, Measure::CoAlarm];

fn gas(value: &Value, flames: Flames) -> Result<Gas, &'static str> {
    let said = |key: &str| match value[key].as_str() {
        Some("yes") => Ok(true),
        Some("no" | "unknown") => Ok(false),
        None if value[key].is_null() => Ok(false),
        _ => Err("bad_flames"),
    };
    let (vents, alarm) = (said("vents")?, said("coAlarm")?);
    Ok(match (flames.gas_cooker, vents, alarm) {
        (Answer::No, ..) => Gas::None,
        (_, false, _) => Gas::Unconfirmed(Reason::NoVentilation),
        (_, true, false) => Gas::Unconfirmed(Reason::NoCoAlarm),
        _ => Gas::Confirmed,
    })
}

fn why(reason: Reason) -> Value {
    json!({"es": reason.text_es(), "en": reason.text_en()})
}

impl Home<'_> {
    fn guesses(&self) -> [Variant; 3] {
        self.fitted.unwrap_or_else(|| Variant::prior(&self.spec))
    }
}

fn with_home<T>(
    request: &Value,
    then: impl FnOnce(&Home) -> Result<T, &'static str>,
) -> Result<T, &'static str> {
    let house = houses()
        .into_iter()
        .find(|h| request["house"].as_str() == Some(h.id))
        .ok_or("unknown_house")?;
    let main = heater(&request["heater"])?;
    let flames = flames(&request["flames"])?;
    let mut spec = house.spec.clone();
    spec.heater = main.heater;
    // Most homes warm only some rooms; the person can say they heat it all.
    let whole = match request["heats"].as_str() {
        Some("all") => true,
        Some("part") => false,
        None if request["heats"].is_null() => false,
        _ => return Err("bad_heats"),
    };

    CLIMATES.with_borrow(|all| {
        let (city, climate) = request["city"]
            .as_str()
            .and_then(|city| all.get_key_value(city))
            .ok_or("climate_not_loaded")?;
        if !whole {
            spec.heated_fraction = usual_heated_fraction(city).ok_or("unknown_city")?;
        }
        let price = |fuel: Fuel| fuel_price(fuel, city).map(|p| p.clp_per_kwh());
        let bills = bills(&request["bills"], price(main.heater.fuel))?;
        let fitted = if bills.is_empty() {
            None
        } else {
            fit(climate, &spec, &bills)
        };
        let gas = gas(&request["flames"], flames)?;
        then(&Home {
            climate,
            city,
            spec,
            house,
            main,
            flames,
            price: &price,
            fitted,
            billed: !bills.is_empty(),
            gas,
        })
    })
}

fn measure(value: &Value) -> Result<Measure, &'static str> {
    value
        .as_str()
        .and_then(Measure::from_id)
        .ok_or("unknown_measure")
}

/// One improvement tried on its own, as a card of «what to fix first».
pub fn appraise(request: &Value) -> Result<Value, &'static str> {
    let tried = measure(&request["measure"])?;
    with_home(request, |home| {
        let a = appraise_with(
            home.climate,
            &home.spec,
            home.flames,
            tried,
            home.price,
            home.guesses(),
        );
        let mut card = order::card(&a, &home.spec);
        card["reason"] = a.refused.map_or(Value::Null, why);
        match home.gas {
            Gas::Unconfirmed(reason) if tried.may_seal() => {
                card["refused"] = json!(true);
                card["reason"] = why(reason);
                card["needs"] = json!([]);
            }
            // What the person already has is neither to do nor to pay again.
            Gas::Confirmed => {
                order::already_there(&mut card, &a, &home.spec, &CONFIRMED_BY_ANSWERS)
            }
            _ => {}
        }
        Ok(card)
    })
}

pub fn simulate(request: &Value) -> Result<Value, &'static str> {
    let wanted = list(&request["measures"])?
        .iter()
        .map(measure)
        .collect::<Result<Vec<_>, _>>()?;
    with_home(request, |home| {
        let Home {
            city,
            ref spec,
            ref house,
            main,
            fitted,
            ..
        } = *home;
        let mut plan = wanted.clone();
        let mut held = Vec::new();
        match home.gas {
            Gas::Unconfirmed(reason) => {
                plan.retain(|m| !m.may_seal());
                held = wanted
                    .iter()
                    .filter(|m| m.may_seal())
                    .map(|m| json!({"measure": m.id(), "reason": why(reason), "add": null}))
                    .collect();
            }
            Gas::Confirmed if wanted.iter().any(|m| m.may_seal()) => {
                plan.extend(CONFIRMED_BY_ANSWERS.iter().filter(|m| !wanted.contains(m)));
            }
            _ => {}
        }
        let a = assess_with(
            home.climate,
            spec,
            home.flames,
            &plan,
            home.price,
            home.guesses(),
        );
        let mut sources = vec![CLIMATE_SOURCE, house.source, main.source];
        sources.extend(fuel_price(main.heater.fuel, city).map(|p| p.source));
        let mut costs = serde_json::Map::new();
        for m in Measure::ALL {
            if let Some(cost) = measure_cost(m.id(), spec)
                && cost.hi > 0.0
            {
                costs.insert(
                    m.id().into(),
                    json!({"lo": cost.lo, "mid": cost.mid, "hi": cost.hi}),
                );
                sources.push(cost.source);
            }
        }
        // A new heater is paid for with a different fuel.
        for m in &a.applied {
            let fuel = match m {
                Measure::ElectricHeater | Measure::HeatPump => Fuel::Electricity,
                Measure::FluedHeater => Fuel::Lpg,
                _ => continue,
            };
            sources.extend(fuel_price(fuel, city).map(|p| p.source));
        }
        let mut seen = Vec::new();
        sources.retain(|s| {
            let new = !seen.contains(&s.name);
            seen.push(s.name);
            new
        });

        let mut answer = encode::assessment(&a);
        if let Some(blocked) = answer["blocked"].as_array_mut() {
            blocked.extend(held);
        }
        if let Some(applied) = answer["applied"].as_array_mut() {
            // Only what the person ticked is something they are going to do.
            applied.retain(|id| wanted.iter().any(|m| id == m.id()));
        }
        answer["costs"] = Value::Object(costs);
        answer["calibrated"] = json!(fitted.is_some());
        answer["billsUnexplained"] = json!(home.billed && fitted.is_none());
        answer["priceAssumed"] =
            json!(fuel_price(main.heater.fuel, city).is_some_and(|p| p.source.assumed));
        answer["sources"] = sources.iter().map(source).collect();
        Ok(answer)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_not_said_is_unknown_and_nonsense_is_not_a_no() {
        assert_eq!(flames(&Value::Null), Ok(Flames::default()));
        let said = flames(&json!({"brazier": "no", "gasCooker": "yes"})).unwrap();
        assert_eq!(said.brazier, Answer::No);
        assert_eq!(said.gas_cooker, Answer::Yes);
        assert_eq!(said.water_heater, Answer::Unknown);
        for bad in [
            json!({"brazier": false}),
            json!({"brazier": "n"}),
            json!("no"),
        ] {
            assert_eq!(flames(&bad), Err("bad_flames"));
        }
    }
}
