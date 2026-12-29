//! The one-room plan for the reference brick house in each city.
//! `cargo run --release -p abrigo-economics --example room`

use abrigo_catalog::{CITIES, Climate, fuel_price, houses, usual_heater};
use abrigo_economics::warm_one_room;
use abrigo_thermal::safety::Flames;

fn main() {
    let brick = houses().remove(0).spec;
    for city in CITIES {
        let path = format!(
            "{}/../../data/climate/{}.csv",
            env!("CARGO_MANIFEST_DIR"),
            city.slug
        );
        let text = std::fs::read_to_string(path).expect("climate file");
        let climate = Climate::parse(&text).expect("climate");
        let mut spec = brick.clone();
        spec.heater = usual_heater(city.slug).heater;
        let price = |f| fuel_price(f, city.slug).map(|p| p.clp_per_kwh());
        let plan = warm_one_room(&climate, &spec, Flames::default(), &price);
        println!(
            "\n{}: first {:?}; unheated {:.1} C",
            city.slug, plan.first, plan.unheated_c.mid
        );
        for o in plan.options {
            println!(
                "  {:5} {:4.1} C on, {:4.1} C coldest, {:7.0} upfront, {:6.0}/month  {:?}",
                o.healthy,
                o.heating_c.mid,
                o.coldest_c.mid,
                o.upfront_clp.mid,
                o.monthly_clp.map_or(f64::NAN, |m| m.mid),
                o.measures
                    .iter()
                    .filter(|m| !plan.first.contains(m))
                    .collect::<Vec<_>>()
            );
        }
    }
}
