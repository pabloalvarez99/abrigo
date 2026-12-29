//! One heavy function of the engine, once, for `scripts/speed.py` to count its instructions.
//! `speed <name> 1` runs it; `speed <name> 0` only prepares its inputs.

#[path = "../../thermal/fixture/mod.rs"]
mod fixture;

use abrigo_catalog::Fuel;
use abrigo_economics::district::{Stock, district};
use abrigo_economics::{appraise_all, warm_one_room};
use abrigo_thermal::safety::{Flames, Measure};
use abrigo_thermal::{annual_heating_kwh, assess};
use std::hint::black_box;

fn main() {
    let mut args = std::env::args().skip(1);
    let name = args.next().expect("function name");
    let run = args.next().as_deref() == Some("1");
    let climate = black_box(fixture::winter());
    let mut spec = black_box(fixture::house(Fuel::Lpg, false));
    // The slower case: a house heated only in part has one zone more.
    spec.heated_fraction = 0.46;
    let price = |_| Some(120.0);
    let stock = [Stock {
        spec: spec.clone(),
        homes: 100.0,
    }];
    macro_rules! measured {
        ($work:expr) => {
            if run {
                black_box($work);
            }
        };
    }
    match name.as_str() {
        "annual_heating_kwh" => measured!(annual_heating_kwh(&climate, &spec)),
        "assess" => measured!(assess(
            &climate,
            &spec,
            Flames::default(),
            &[Measure::CeilingInsulation],
            &price
        )),
        "appraise_all" => measured!(appraise_all(&climate, &spec, Flames::default(), &price)),
        "warm_one_room" => measured!(warm_one_room(&climate, &spec, Flames::default(), &price)),
        "district" => measured!(district(&climate, &stock, &price)),
        other => panic!("no function {other}"),
    }
}
