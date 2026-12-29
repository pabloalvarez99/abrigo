//! `catalog`, `climate` and `simulate`.

use crate::encode;
use abrigo_catalog::{
    CITIES, Climate, Fuel, HEATERS, HeaterKind, Source, fuel_price, houses, measure_cost,
    usual_heater,
};
use abrigo_thermal::assess;
use abrigo_thermal::safety::{Combustion, Measure, Review, review};
use serde_json::{Value, json};
use std::{cell::RefCell, collections::BTreeMap};

thread_local! {
    /// Weather handed over by the page, by city.
    static CLIMATES: RefCell<BTreeMap<&'static str, Climate>> = const { RefCell::new(BTreeMap::new()) };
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

fn combustion(h: &HeaterKind) -> Combustion {
    if h.heater.vents_indoors() {
        Combustion::Indoors
    } else if h.heater.fuel.is_combustion() {
        Combustion::Flued
    } else {
        Combustion::None
    }
}

/// What else burns in the house besides the main heater.
fn second(value: &Value) -> Result<Option<Combustion>, &'static str> {
    match value.as_str() {
        None if value.is_null() => Ok(None),
        Some("none") => Ok(None),
        Some("flame") => Ok(Some(Combustion::Indoors)),
        Some("flued") => Ok(Some(Combustion::Flued)),
        _ => Err("bad_second"),
    }
}

/// The life rule over everything that burns in the house. `assess` only knows
/// the main heater, so what this refuses never reaches it.
fn gate(main: &HeaterKind, second: Option<Combustion>, wanted: &[Measure]) -> Review {
    review(combustion(main), second.as_slice(), wanted)
}

/// A list of ids; absent means none.
fn list(value: &Value) -> Result<&[Value], &'static str> {
    match value {
        Value::Null => Ok(&[]),
        Value::Array(items) => Ok(items),
        _ => Err("bad_list"),
    }
}

pub fn simulate(request: &Value) -> Result<Value, &'static str> {
    let house = houses()
        .into_iter()
        .find(|h| request["house"].as_str() == Some(h.id))
        .ok_or("unknown_house")?;
    let main = heater(&request["heater"])?;
    let other = second(&request["second"])?;
    let wanted = list(&request["measures"])?
        .iter()
        .map(|m| {
            m.as_str()
                .and_then(Measure::from_id)
                .ok_or("unknown_measure")
        })
        .collect::<Result<Vec<_>, _>>()?;
    let reviewed = gate(main, other, &wanted);
    let mut spec = house.spec;
    spec.heater = main.heater;
    spec.other_indoor_flame = other == Some(Combustion::Indoors);

    CLIMATES.with_borrow(|all| {
        let (city, climate) = request["city"]
            .as_str()
            .and_then(|city| all.get_key_value(city))
            .ok_or("climate_not_loaded")?;
        let price = |fuel: Fuel| fuel_price(fuel, city).map(|p| p.clp_per_kwh());
        let mut a = assess(climate, &spec, reviewed.plan.measures(), &price);
        a.blocked = reviewed.blocked.clone();
        a.warnings = reviewed.plan.warnings();

        let mut sources = vec![CLIMATE_SOURCE, house.source, main.source];
        sources.extend(fuel_price(main.heater.fuel, city).map(|p| p.source));
        let mut costs = serde_json::Map::new();
        for m in Measure::ALL {
            if let Some(cost) = measure_cost(m.id(), &spec)
                && !m.is_free()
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
        answer["costs"] = Value::Object(costs);
        answer["sources"] = sources.iter().map(source).collect();
        Ok(answer)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every main heater × second appliance × set of measures.
    #[test]
    fn nothing_seals_a_house_with_a_flame_in_the_room() {
        let mut sealed = 0;
        for main in &HEATERS {
            for other in [None, Some(Combustion::Flued), Some(Combustion::Indoors)] {
                for bits in 0u32..1 << Measure::ALL.len() {
                    let wanted: Vec<Measure> = Measure::ALL
                        .into_iter()
                        .enumerate()
                        .filter_map(|(i, m)| (bits & (1 << i) != 0).then_some(m))
                        .collect();
                    let plan = gate(main, other, &wanted).plan;
                    if !plan.measures().iter().any(|m| m.seals()) {
                        continue;
                    }
                    sealed += 1;
                    let replaced = plan
                        .measures()
                        .iter()
                        .find_map(|m| m.replaces_heater_with());
                    assert_ne!(replaced.unwrap_or(combustion(main)), Combustion::Indoors);
                    assert_ne!(other, Some(Combustion::Indoors));
                    assert!(plan.measures().contains(&Measure::Ventilation));
                }
            }
        }
        assert!(sealed > 0);
    }
}
