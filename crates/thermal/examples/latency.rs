//! Time of one `assess` call (what a tap on the page costs) and of one
//! simulated year, single thread. Used by `scripts/scale.sh`.

#[path = "../fixture/mod.rs"]
mod fixture;

use abrigo_catalog::Fuel;
use abrigo_thermal::assess;
use abrigo_thermal::safety::{Flames, Measure};
use fixture::{house, winter};
use std::time::Instant;

fn main() {
    let climate = winter();
    let mut spec = house(Fuel::Lpg, false);
    // The slower case: a house heated only in part has one zone more.
    spec.heated_fraction = 0.46;
    let mut times: Vec<f64> = (0..15)
        .map(|_| {
            let start = Instant::now();
            let out = assess(
                &climate,
                &spec,
                Flames::default(),
                &[Measure::CeilingInsulation],
                &|_| Some(120.0),
            );
            std::hint::black_box(out);
            start.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    times.sort_by(f64::total_cmp);
    println!("assess_ms_median {:.1}", times[times.len() / 2]);
}
