//! Hot hours of the reference houses in each city's typical summer.
//! `cargo run --release -p abrigo-thermal --example summer`

use abrigo_catalog::{CITIES, Climate, houses};
use abrigo_thermal::summer::summer;

fn main() {
    let root = env!("CARGO_MANIFEST_DIR");
    for city in CITIES {
        let path = format!("{root}/../../data/climate/{}.csv", city.slug);
        let text = std::fs::read_to_string(&path).expect(&path);
        let climate = Climate::parse(&text).expect(&path);
        for house in houses() {
            let Some(s) = summer(&climate, &house.spec) else {
                continue;
            };
            println!(
                "{} {}: shut {:.0} h ({:.0}-{:.0}), peak {:.1} C, shade left up +{:.0} % July",
                city.slug,
                house.id,
                s.shut.hot_hours.mid,
                s.shut.hot_hours.lo,
                s.shut.hot_hours.hi,
                s.shut.peak_c.mid,
                100.0 * s.shade_left_up
            );
            if let Some(cost) = s.light_roof_winter {
                println!("    light roof: +{:.1} % July every winter", 100.0 * cost);
            }
            for (what, heat) in &s.relief {
                let names: Vec<&str> = what.iter().map(|r| r.id()).collect();
                println!(
                    "    {:28} {:5.0} h ({:.0}-{:.0})",
                    names.join(" + "),
                    heat.hot_hours.mid,
                    heat.hot_hours.lo,
                    heat.hot_hours.hi
                );
            }
        }
    }
}
