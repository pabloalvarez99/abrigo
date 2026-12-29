//! Where the width of the consumption range comes from: how much narrower it
//! gets if one thing is known. Widths are (high − low) / mid of annual heating,
//! averaged over the cities' usual heater, over the brick and timber houses.
//! `cargo run --release -p abrigo-thermal --example width`

use abrigo_catalog::{CITIES, Climate, HouseSpec, houses, usual_heated_fraction, usual_heater};
use abrigo_thermal::sim::Tune;
use abrigo_thermal::{Variant, monthly_heating_kwh_with};

fn annual(climate: &Climate, spec: &HouseSpec, v: Variant) -> f64 {
    let tune = Tune {
        leakage: v.leakage,
        conduction: [v.conduction; 4],
        setpoint: v.setpoint_offset,
    };
    (1..=12)
        .map(|m| monthly_heating_kwh_with::<f64>(climate, spec, &tune, v.habit, m))
        .sum()
}

/// What is left unknown after an answer: each variant keeps the named part of
/// the middle guess.
fn known(v: [Variant; 3], what: &str) -> [Variant; 3] {
    let mid = v[1];
    v.map(|mut x| {
        match what {
            "hours" => x.habit = mid.habit,
            "temperature" => x.setpoint_offset = mid.setpoint_offset,
            "drafts" => x.leakage = mid.leakage,
            "insulation" => x.conduction = mid.conduction,
            _ => {}
        }
        x
    })
}

fn main() {
    let root = env!("CARGO_MANIFEST_DIR");
    let cases = [
        "nothing",
        "house",
        "hours",
        "temperature",
        "drafts",
        "insulation",
    ];
    let mut widths = vec![0.0; cases.len()];
    let mut count = 0.0;
    for city in CITIES {
        let path = format!("{root}/../../data/climate/{}.csv", city.slug);
        let climate = Climate::parse(&std::fs::read_to_string(&path).expect(&path)).expect(&path);
        let runs: Vec<Vec<[f64; 3]>> = houses()
            .iter()
            .take(2)
            .map(|house| {
                let mut spec = house.spec.clone();
                spec.heater = usual_heater(city.slug).heater;
                spec.heated_fraction = usual_heated_fraction(city.slug).expect("share");
                cases
                    .iter()
                    .map(|what| {
                        known(Variant::prior(&spec), what).map(|v| annual(&climate, &spec, v))
                    })
                    .collect()
            })
            .collect();
        for (i, what) in cases.iter().enumerate() {
            let width = |all: &[[f64; 3]]| {
                let values = all.iter().flatten().copied();
                let low = values.clone().fold(f64::MAX, f64::min);
                let high = values.fold(f64::MIN, f64::max);
                let mid = all.iter().map(|r| r[1]).sum::<f64>() / all.len() as f64;
                (high - low) / mid
            };
            widths[i] += if *what == "house" {
                // Knowing which of the two it is.
                (width(&[runs[0][i]]) + width(&[runs[1][i]])) / 2.0
            } else {
                width(&[runs[0][i], runs[1][i]])
            };
        }
        count += 1.0;
    }
    for (what, w) in cases.iter().zip(widths) {
        println!("knowing {what:12} width {:.0} %", 100.0 * w / count);
    }
}
