//! Which three questions to the person narrow the answer most.
//!
//! Everything a household might not have told us varies at once (the levels
//! below; those marked assumed are ours, not survey figures). The width is the
//! 5th to 95th percentile of annual heating over a fixed pseudo-random sample,
//! as a share of the median. Answering a question keeps only the samples that
//! agree with the answer; the width shown is the average over answers.
//! `cargo run --release -p abrigo-thermal --example questions`

use abrigo_catalog::{CITIES, Climate, HouseSpec, Layer, houses, materials, usual_heater};
use abrigo_thermal::sim::Tune;
use abrigo_thermal::{Habit, monthly_heating_kwh_with};

/// Question, number of answers.
const QUESTIONS: [(&str, usize); 10] = [
    ("how big is the home", 3),
    ("how much of it do you heat", 3),
    ("at what hours", 3),
    ("how warm do you keep it", 3),
    ("do you feel draughts", 3),
    ("how good are walls and roof", 3),
    ("brick or timber", 2),
    ("single or double glass", 2),
    ("is there attic insulation", 2),
    ("how many live there", 3),
];
const SAMPLES: usize = 1500;

fn sample(mut state: u64) -> [usize; 10] {
    QUESTIONS.map(|(_, n)| {
        // SplitMix64: fixed, so every run reads the same sample.
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    })
}

fn annual(climate: &Climate, city: &str, a: [usize; 10]) -> f64 {
    let mut spec: HouseSpec = houses().swap_remove(a[6]).spec;
    // Assumed levels.
    let k: f64 = [0.7, 1.0, 1.4][a[0]];
    spec.floor_area_m2 *= k;
    spec.width_m *= k.sqrt();
    spec.window_area_m2 = spec.window_area_m2.map(|w| w * k);
    spec.heated_fraction = [0.2, 0.6, 1.0][a[1]];
    let habit = [Habit::Short, Habit::Usual, Habit::Long][a[2]];
    let tune = Tune {
        setpoint: [-2.0, 0.0, 2.0][a[3]],
        leakage: [0.7, 1.0, 1.4][a[4]],
        conduction: [[0.8, 1.0, 1.25][a[5]]; 4],
    };
    if a[7] == 1 {
        spec.glazing.u = 2.8;
        spec.glazing.shgc = spec.glazing.shgc.min(0.7);
    }
    if a[8] == 1 {
        spec.ceiling
            .insert(0, Layer::new(materials::MINERAL_WOOL, 100.0));
    }
    spec.occupants = [1.0, 3.0, 5.0][a[9]];
    spec.heater = usual_heater(city).heater;
    (1..=12)
        .map(|m| monthly_heating_kwh_with::<f64>(climate, &spec, &tune, habit, m))
        .sum()
}

fn width(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let at = |p: f64| values[((values.len() - 1) as f64 * p).round() as usize];
    (at(0.95) - at(0.05)) / at(0.5)
}

/// Mean width over the answers to `asked`.
fn after(runs: &[([usize; 10], f64)], asked: &[usize]) -> f64 {
    let mut groups = std::collections::BTreeMap::<Vec<usize>, Vec<f64>>::new();
    for (a, v) in runs {
        let key = asked.iter().map(|&q| a[q]).collect();
        groups.entry(key).or_default().push(*v);
    }
    groups
        .into_values()
        .map(|g| g.len() as f64 * width(g))
        .sum::<f64>()
        / runs.len() as f64
}

fn main() {
    let root = env!("CARGO_MANIFEST_DIR");
    let cities: Vec<Vec<([usize; 10], f64)>> = std::thread::scope(|scope| {
        let handles: Vec<_> = CITIES
            .iter()
            .map(|city| {
                scope.spawn(move || {
                    let path = format!("{root}/../../data/climate/{}.csv", city.slug);
                    let text = std::fs::read_to_string(&path).expect(&path);
                    let climate = Climate::parse(&text).expect(&path);
                    (0..SAMPLES as u64)
                        .map(|i| {
                            let a = sample(i << 20);
                            (a, annual(&climate, city.slug, a))
                        })
                        .collect()
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("run"))
            .collect()
    });
    let mean =
        |asked: &[usize]| cities.iter().map(|r| after(r, asked)).sum::<f64>() / cities.len() as f64;
    println!("nothing asked: width {:.0} %", 100.0 * mean(&[]));
    for (i, (q, _)) in QUESTIONS.iter().enumerate() {
        println!("only «{q}»: {:.0} %", 100.0 * mean(&[i]));
    }
    let mut chosen = Vec::new();
    for _ in 0..3 {
        let best = (0..QUESTIONS.len())
            .filter(|q| !chosen.contains(q))
            .min_by(|&a, &b| {
                let with = |q| mean(&[chosen.as_slice(), &[q]].concat());
                with(a).total_cmp(&with(b))
            })
            .expect("a question left");
        chosen.push(best);
        println!(
            "then ask «{}»: {:.0} %",
            QUESTIONS[best].0,
            100.0 * mean(&chosen)
        );
    }
}
