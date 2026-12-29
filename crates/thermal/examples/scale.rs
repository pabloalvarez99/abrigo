//! Time and peak memory to simulate one year of N different houses on T
//! threads: the unit of work for a whole comuna. Used by `scripts/scale.sh`.
//! The mean printed must not depend on the thread count.

#[path = "../fixture/mod.rs"]
mod fixture;

use abrigo_catalog::{Climate, Fuel};
use abrigo_thermal::annual_heating_kwh;
use std::time::Instant;

/// Peak resident set of this process, MiB (Linux).
fn peak_mib() -> f64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    status
        .lines()
        .find_map(|l| l.strip_prefix("VmHWM:"))
        .and_then(|l| l.split_whitespace().next()?.parse::<f64>().ok())
        .map_or(f64::NAN, |kib| kib / 1024.0)
}

/// House `i`: a mix of sizes, and two in three heated only in part.
fn one(climate: &Climate, i: usize) -> f64 {
    let mut spec = fixture::house(Fuel::Lpg, false);
    spec.floor_area_m2 = 35.0 + (i % 60) as f64;
    spec.heated_fraction = [1.0, 0.64, 0.46][i % 3];
    annual_heating_kwh(climate, &spec)
}

fn main() {
    let mut args = std::env::args().skip(1).filter_map(|a| a.parse().ok());
    let (Some(houses), Some(threads)) = (args.next(), args.next()) else {
        panic!("usage: scale HOUSES THREADS");
    };
    let houses: usize = houses;
    let climate = fixture::winter();
    let start = Instant::now();
    // Every thread takes every T-th house; results go back to their places so
    // that the sum is taken in the same order whatever T is.
    let mut kwh = vec![0.0; houses];
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|t| {
                let climate = &climate;
                scope.spawn(move || {
                    (t..houses)
                        .step_by(threads)
                        .map(|i| (i, one(climate, i)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        for worker in workers {
            for (i, value) in worker.join().expect("worker") {
                kwh[i] = value;
            }
        }
    });
    let seconds = start.elapsed().as_secs_f64();
    println!(
        "{houses},{threads},{seconds:.3},{:.1},{:.1},{}",
        houses as f64 / seconds,
        peak_mib(),
        kwh.iter().sum::<f64>() / houses as f64
    );
}
