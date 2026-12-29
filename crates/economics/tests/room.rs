//! One warm room, for a home that cannot heat more.

#[path = "../../thermal/fixture/mod.rs"]
mod fixture;

use abrigo_catalog::{Fuel, HouseSpec};
use abrigo_economics::{RoomPlan, warm_one_room};
use abrigo_thermal::safety::{Flames, MIN_HEALTHY_C, Measure};
use fixture::{house, winter};

fn plan(spec: &HouseSpec) -> RoomPlan {
    // Nothing answered: every fire is assumed to be there.
    warm_one_room(&winter(), spec, Flames::default(), &|f| {
        Some(if f == Fuel::Electricity { 250.0 } else { 150.0 })
    })
}

#[test]
fn fires_go_first_and_no_option_keeps_one_burning_in_the_room() {
    let out = plan(&house(Fuel::Kerosene, false));
    assert_eq!(
        out.first,
        [Measure::RemoveBrazier, Measure::RemoveSecondStove]
    );
    for o in &out.options {
        for m in &out.first {
            assert!(o.measures.contains(m), "{:?}", o.measures);
        }
        // The unflued paraffin stove is always replaced.
        assert!(
            o.measures
                .iter()
                .any(|m| m.replaces_heater_with().is_some())
        );
        // With every other fire assumed, sealing brings all that it needs.
        if o.measures.iter().any(|m| m.may_seal()) {
            assert!(o.measures.contains(&Measure::WaterHeaterOutside));
            assert!(o.measures.contains(&Measure::Ventilation));
            assert!(o.measures.contains(&Measure::CoAlarm));
        }
    }
}

#[test]
fn healthy_options_come_first_and_cheapest_of_them_leads() {
    let out = plan(&house(Fuel::Electricity, false));
    let best = &out.options[0];
    assert!(best.healthy && best.heating_c.mid >= MIN_HEALTHY_C);
    for pair in out.options.windows(2) {
        assert!(pair[0].healthy >= pair[1].healthy);
        if pair[0].healthy == pair[1].healthy {
            assert!(pair[0].winter_clp.unwrap().mid <= pair[1].winter_clp.unwrap().mid);
        }
    }
    // Without heating the room stays well short.
    assert!(out.unheated_c.hi < MIN_HEALTHY_C - 3.0);
}

/// One room is less to heat than the house.
#[test]
fn a_room_costs_less_to_keep_warm_than_the_house() {
    let spec = house(Fuel::Electricity, false);
    let room = plan(&spec).options;
    let changes = |m: &Measure| {
        m.may_seal() || *m == Measure::NightCurtains || m.replaces_heater_with().is_some()
    };
    let plain = room
        .iter()
        .find(|o| !o.measures.iter().any(changes))
        .unwrap();
    let whole = abrigo_thermal::assess(&winter(), &spec, Flames::default(), &[], &|_| Some(250.0));
    assert!(plain.monthly_clp.unwrap().mid < 0.5 * whole.monthly_clp.unwrap().mid);
}

#[test]
fn the_guide_names_the_fires_and_the_damp_with_official_pages() {
    let out = plan(&house(Fuel::Kerosene, false));
    let ids: Vec<&str> = out.steps.iter().map(|s| s.id).collect();
    for id in [
        "no-bedroom",
        "room-no-brazier",
        "room-symptoms",
        "room-mould",
        "room-air-others",
    ] {
        assert!(ids.contains(&id), "{id} missing from {ids:?}");
    }
    for s in &out.steps {
        let host = s.source_url.split('/').nth(2).unwrap_or("");
        assert!(
            host.ends_with("sec.cl") || host.ends_with(".gob.cl"),
            "{}",
            s.source_url
        );
    }
}

#[test]
fn an_open_stove_is_replaced_and_anything_that_burns_brings_an_alarm() {
    let mut spec = house(Fuel::Firewood, true);
    for open in [false, true] {
        spec.open_stove = open;
        for o in plan(&spec).options {
            let replaced = o
                .measures
                .iter()
                .any(|m| m.replaces_heater_with().is_some());
            assert!(!open || replaced, "{:?}", o.measures);
            let burns = !replaced || o.measures.contains(&Measure::FluedHeater);
            assert!(
                !burns || o.measures.contains(&Measure::CoAlarm),
                "{:?}",
                o.measures
            );
        }
    }
}
