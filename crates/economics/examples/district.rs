//! Which envelope work saves most per peso in a whole comuna, from the Census
//! 2024 counts of `data/census/heating.csv`.
//! `cargo run --release -p abrigo-economics --example district`
//!
//! Every home is taken as the catalog house that matches its walls, heating the
//! usual share of the city. Homes that match no house, or no heater (they do
//! not heat, did not say, or use something we do not model), are counted apart
//! and get no figures. The Census does not say which way a flat looks: a third
//! is put each way, and the margins also cover all of them looking one way.

use abrigo_catalog::{
    CITIES, Climate, HEATERS, WOOD_STOVES, fuel_price, houses, usual_heated_fraction,
    wood_stove_shares,
};
use abrigo_economics::district::{Stock, Work, district};
use abrigo_thermal::{Variant, set_wood_stove};
use std::collections::BTreeMap;

const FLATS: [&str; 3] = ["flat-east", "flat-west", "flat-south"];

fn main() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
    let census = std::fs::read_to_string(format!("{root}/census/heating.csv")).expect("census");
    for city in CITIES {
        let path = format!("{root}/climate/{}.csv", city.slug);
        let climate = Climate::parse(&std::fs::read_to_string(&path).expect(&path)).expect(&path);
        let mut groups = BTreeMap::<(String, String), f64>::new();
        let (mut all, mut no_house, mut no_heater) = (0.0, 0.0, 0.0);
        for line in census.lines().skip(1) {
            let f: Vec<&str> = line.split(',').collect();
            if f[0] != city.slug {
                continue;
            }
            let homes: f64 = f[7].parse().expect("count");
            all += homes;
            if f[5].is_empty() {
                no_house += homes;
            } else if f[6].is_empty() {
                no_heater += homes;
            } else {
                *groups.entry((f[5].into(), f[6].into())).or_default() += homes;
            }
        }
        // `flats` says which orientations share the flats.
        let stock = |flats: &[&str]| -> Vec<Stock> {
            let mut out = Vec::new();
            for ((house, heater), homes) in &groups {
                let heater = heater.as_str();
                let ids: Vec<&str> = if house == "flat" {
                    flats.to_vec()
                } else {
                    vec![house]
                };
                for id in &ids {
                    let mut spec = houses()
                        .into_iter()
                        .find(|h| h.id == *id)
                        .unwrap_or_else(|| panic!("no house {id}"))
                        .spec;
                    spec.heater = HEATERS
                        .iter()
                        .find(|h| h.id == heater)
                        .unwrap_or_else(|| panic!("no heater {heater}"))
                        .heater;
                    spec.heated_fraction = usual_heated_fraction(city.slug).expect("share");
                    let each = homes / ids.len() as f64;
                    // Wood homes are split by the city's stoves, so that the
                    // open ones are not closed up and each burns what it burns.
                    match wood_stove_shares(city.slug).filter(|_| heater == "wood") {
                        Some(shares) => {
                            let counted: f64 = shares.iter().sum();
                            for (stove, share) in WOOD_STOVES.iter().zip(shares) {
                                if share > 0.0 {
                                    let mut spec = spec.clone();
                                    let kind = Some(stove.id);
                                    let mut unused = Variant::prior(&spec);
                                    set_wood_stove(&mut spec, &mut unused, kind, city.slug);
                                    out.push(Stock {
                                        spec,
                                        homes: each * share / counted,
                                    });
                                }
                            }
                        }
                        None => out.push(Stock { spec, homes: each }),
                    }
                }
            }
            out
        };
        let price = |fuel| fuel_price(fuel, city.slug).map(|p| p.clp_per_kwh());
        let works = district(&climate, &stock(&FLATS), &price);
        let turned: Vec<Vec<Work>> = FLATS
            .iter()
            .map(|one| district(&climate, &stock(&[one]), &price))
            .collect();
        println!(
            "\n{}: {all:.0} homes; no matching house {no_house:.0}; no modelled heater {no_heater:.0}",
            city.slug
        );
        println!(
            "work,homes,homes_waiting,cost_clp,july_saving_clp,per_1000_lo,per_1000_mid,per_1000_hi,warmer_c"
        );
        for w in &works {
            let same = turned
                .iter()
                .map(|t| t.iter().find(|x| x.measure == w.measure).expect("work"));
            let lo = same
                .clone()
                .map(|x| x.per_peso.lo)
                .fold(w.per_peso.lo, f64::min);
            let hi = same.map(|x| x.per_peso.hi).fold(w.per_peso.hi, f64::max);
            println!(
                "{},{:.0},{:.0},{:.0},{:.0},{:.2},{:.2},{:.2},{:.2}",
                w.measure.id(),
                w.homes,
                w.homes_blocked,
                w.cost.mid,
                w.july_saving_clp.mid,
                1000.0 * lo,
                1000.0 * w.per_peso.mid,
                1000.0 * hi,
                w.warmer_c
            );
        }
    }
}
