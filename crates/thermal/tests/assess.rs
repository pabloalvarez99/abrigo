//! The whole path from a described house to what the page shows, on a made-up
//! winter so it does not depend on downloaded data.

#[path = "../fixture/mod.rs"]
mod fixture;

use abrigo_catalog::{Fuel, HouseSpec};
use abrigo_thermal::safety::{Measure, Reason};
use abrigo_thermal::{Assessment, assess};
use fixture::{house, winter};

fn run(spec: &HouseSpec, measures: &[Measure]) -> Assessment {
    assess(&winter(), spec, measures, &|fuel| {
        Some(if fuel == Fuel::Electricity {
            200.0
        } else {
            120.0
        })
    })
}

#[test]
fn ceiling_insulation_saves_money_or_warms_the_house() {
    let spec = house(Fuel::Lpg, false);
    let before = run(&spec, &[]);
    let after = run(&spec, &[Measure::CeilingInsulation]);
    println!("before {before:#?}\nafter {after:#?}");
    assert!(before.warmer_c.mid.abs() < 0.05, "{:?}", before.warmer_c);
    assert!(before.saving_clp.unwrap().mid.abs() < 1.0);
    // A 3 kW stove in this house runs flat out: little is saved, much is gained.
    assert!(after.saving_clp.unwrap().lo > -1.0);
    assert!(after.saving_clp.unwrap().mid > 0.0);
    assert!(after.warmer_c.lo > 0.3);
    assert!(after.loss_w.roof.mid < 0.5 * before.loss_w.roof.mid);
    assert!(after.blocked.is_empty());
    for r in [after.indoor_c, after.monthly_kwh, after.humidity.indoor_rh] {
        assert!(r.lo <= r.mid && r.mid <= r.hi && r.lo.is_finite() && r.hi.is_finite());
    }
}

#[test]
fn a_blocked_measure_changes_nothing() {
    let spec = house(Fuel::Kerosene, false);
    let plain = run(&spec, &[]);
    let sealed = run(&spec, &[Measure::Draughtproofing]);
    assert_eq!(
        sealed.blocked,
        [(Measure::Draughtproofing, Reason::BurnsIndoors)]
    );
    assert_eq!(sealed.loss_w, plain.loss_w);
    assert!(sealed.warnings.iter().any(|w| w.is_danger()));
}

#[test]
fn same_input_same_output() {
    let spec = house(Fuel::Firewood, true);
    assert_eq!(
        run(&spec, &[Measure::WallInsulation]),
        run(&spec, &[Measure::WallInsulation])
    );
}

#[test]
fn an_unflued_heater_makes_the_house_damper() {
    let gas = run(&house(Fuel::Lpg, false), &[]);
    let electric = run(&house(Fuel::Lpg, false), &[Measure::ElectricHeater]);
    assert!(gas.humidity.indoor_rh.mid > electric.humidity.indoor_rh.mid + 3.0);
}
