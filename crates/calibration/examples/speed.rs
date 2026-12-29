//! Fitting a house to three bills, once, for `scripts/speed.py` (see the economics example).

#[path = "../../thermal/fixture/mod.rs"]
mod fixture;

use abrigo_calibration::{Bill, calibrate};
use abrigo_catalog::Fuel;
use std::hint::black_box;

fn main() {
    let mut args = std::env::args().skip(1);
    let name = args.next().expect("function name");
    assert_eq!(name, "calibrate");
    let run = args.next().as_deref() == Some("1");
    let climate = black_box(fixture::winter());
    let spec = black_box(fixture::house(Fuel::Lpg, false));
    let bills =
        black_box([(6, 120.0), (7, 160.0), (8, 130.0)].map(|(month, kwh)| Bill { month, kwh }));
    if run {
        black_box(calibrate(&climate, &spec, &bills));
    }
}
