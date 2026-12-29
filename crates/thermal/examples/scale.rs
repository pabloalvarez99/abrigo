//! Time and peak memory to simulate one year of N different houses, on one
//! thread. Used by `scripts/scale.sh`.

#[path = "../fixture/mod.rs"]
mod fixture;

use abrigo_catalog::Fuel;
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

fn main() {
    let houses: usize = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .expect("usage: scale HOUSES");
    let climate = fixture::winter();
    let start = Instant::now();
    let mut total = 0.0;
    for i in 0..houses {
        let mut spec = fixture::house(Fuel::Lpg, false);
        spec.floor_area_m2 = 35.0 + (i % 60) as f64;
        total += annual_heating_kwh(&climate, &spec);
    }
    let seconds = start.elapsed().as_secs_f64();
    println!(
        "{houses},{seconds:.3},{:.2},{:.1},{:.0}",
        1e3 * seconds / houses as f64,
        peak_mib(),
        total / houses as f64
    );
}
