//! Median time to fit a house to three bills, ms.

#[path = "../../thermal/fixture/mod.rs"]
mod fixture;

use abrigo_calibration::{Bill, calibrate};
use abrigo_catalog::Fuel;
use std::time::Instant;

fn main() {
    let climate = fixture::winter();
    let spec = fixture::house(Fuel::Lpg, false);
    let bills = [(6, 120.0), (7, 160.0), (8, 130.0)].map(|(month, kwh)| Bill { month, kwh });
    let mut times: Vec<f64> = (0..7)
        .map(|_| {
            let start = Instant::now();
            std::hint::black_box(calibrate(&climate, &spec, &bills));
            start.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    times.sort_by(f64::total_cmp);
    println!("calibrate_ms_median {:.0}", times[times.len() / 2]);
}
