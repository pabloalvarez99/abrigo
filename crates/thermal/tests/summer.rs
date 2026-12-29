//! The hot half of the year, on a made-up summer and the made-up winter.

#[path = "../fixture/mod.rs"]
mod fixture;

use abrigo_catalog::{Climate, Fuel};
use abrigo_thermal::summer::{Relief, summer};
use fixture::{house, winter};

/// Days swinging between 14 and 32 °C all year round, with the winter
/// fixture's sun.
fn hot() -> Climate {
    let mut c = winter();
    for (row, h) in c.hours.iter_mut().enumerate() {
        // Hottest at 19 UTC, about 15:00 in Chile.
        let turn = (row % 24) as f64 / 24.0 - 19.0 / 24.0;
        h.temp_c = 23.0 + 9.0 * (turn * std::f64::consts::TAU).cos();
    }
    c
}

#[test]
fn shade_and_night_air_cool_a_hot_house() {
    let s = summer(&hot(), &house(Fuel::Electricity, false)).unwrap();
    assert!(s.shut.hot_hours.mid > 200.0, "{:?}", s.shut);
    let of = |wanted: &[Relief]| s.relief.iter().find(|r| r.0 == wanted).unwrap().1;
    use Relief::{CurtainsByDay, NightAir, OutsideShade};
    let curtains = of(&[CurtainsByDay]);
    let outside = of(&[OutsideShade]);
    let air = of(&[NightAir]);
    for one in [curtains, outside, air] {
        assert!(one.hot_hours.mid < s.shut.hot_hours.mid, "{one:?}");
        assert!(one.hot_hours.lo <= one.hot_hours.mid && one.hot_hours.mid <= one.hot_hours.hi);
    }
    // Stopping the sun outside the glass beats stopping it inside.
    assert!(outside.hot_hours.mid < curtains.hot_hours.mid);
    assert!(
        of(&[OutsideShade, NightAir]).hot_hours.mid <= outside.hot_hours.mid.min(air.hot_hours.mid)
    );
}

#[test]
fn a_light_roof_cools_a_little_and_costs_a_little_in_winter() {
    let s = summer(&hot(), &house(Fuel::Electricity, false)).unwrap();
    let of = |r: Relief| s.relief.iter().find(|x| x.0 == [r]).unwrap().1;
    let roof = of(Relief::LightRoof);
    assert!(
        roof.hot_hours.mid < s.shut.hot_hours.mid,
        "{roof:?} {:?}",
        s.shut
    );
    assert!(roof.peak_c.mid < s.shut.peak_c.mid);
    let winter_cost = summer(&winter(), &house(Fuel::Electricity, false))
        .unwrap()
        .light_roof_winter
        .unwrap();
    assert!(winter_cost > 0.0 && winter_cost < 0.3, "{winter_cost}");
    assert!(Relief::LightRoof.caution_es().is_some());
}

/// Shade belongs to summer: left up, winter pays for it.
#[test]
fn shade_left_up_costs_heating() {
    let s = summer(&winter(), &house(Fuel::Electricity, false)).unwrap();
    assert!(s.shade_left_up > 0.01, "{}", s.shade_left_up);
    assert_eq!(s.shut.hot_hours.hi, 0.0);
}

#[test]
fn nothing_is_said_about_the_summer_of_a_flat() {
    let mut flat = house(Fuel::Electricity, false);
    flat.roof_exposed = false;
    flat.floor_exposed = false;
    assert_eq!(summer(&hot(), &flat), None);
}

/// Summer is fire season: opening up is never advised into smoke.
#[test]
fn night_air_waits_for_the_smoke_to_clear() {
    assert!(Relief::NightAir.name_es().contains("y no hay humo"));
    assert!(Relief::NightAir.name_en().contains("and there is no smoke"));
}
