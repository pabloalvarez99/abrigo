//! Blind predictions for the cases in `contraste/casas.csv`, fixed before the
//! measured figures are seen. The rule, the same for every case:
//!
//! * every reference house of the catalog, scaled to the floor area if one is
//!   given (same shape, windows in proportion);
//! * the city's typical weather year, not the surveyed year;
//! * the usual heated share for the city unless the case gives one;
//! * the three prior guesses (hours, leakage, conduction, temperature);
//! * low and high are the extremes over houses and guesses, mid is the mean of
//!   the central guesses. Heating only: cooking on a wood stove is not modelled.
//!
//! `cargo run --release -p abrigo-thermal --example blind -- casas.csv`

use abrigo_catalog::{CITIES, Climate, Fuel, HEATERS, HouseSpec, houses, usual_heated_fraction};
use abrigo_thermal::sim::Tune;
use abrigo_thermal::{Variant, monthly_heating_kwh_with};

fn scaled(spec: &HouseSpec, area: f64) -> HouseSpec {
    let k = area / spec.floor_area_m2;
    let mut s = spec.clone();
    s.floor_area_m2 = area;
    s.width_m *= k.sqrt();
    s.window_area_m2 = s.window_area_m2.map(|w| w * k);
    s
}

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

fn main() {
    let path = std::env::args().nth(1).expect("cases file");
    let text = std::fs::read_to_string(&path).expect("cases file");
    let root = env!("CARGO_MANIFEST_DIR");
    println!("id,low_kwh,mid_kwh,high_kwh");
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.splitn(8, ',').collect();
        let (id, slug, area, heater, share) = (f[0], f[1], f[2], f[4], f[5]);
        let city = CITIES.iter().find(|c| c.slug == slug).expect("city");
        let file = format!("{root}/../../data/climate/{slug}.csv");
        let climate =
            Climate::parse(&std::fs::read_to_string(file).expect("climate")).expect("climate");
        let kind = HEATERS
            .iter()
            .find(|h| h.id == heater)
            .unwrap_or_else(|| panic!("no heater {heater}"));
        let (mut low, mut high, mut mids) = (f64::MAX, f64::MIN, Vec::new());
        for house in houses() {
            let mut spec = house.spec.clone();
            if !area.is_empty() {
                spec = scaled(&spec, area.parse().expect("area"));
            }
            spec.heater = kind.heater;
            // The record of what was predicted before the figures were seen
            // used 0.65 for wood stoves: it is not rewritten.
            if spec.heater.fuel == Fuel::Firewood {
                spec.heater.efficiency = 0.65;
            }
            spec.heated_fraction = if share.is_empty() {
                usual_heated_fraction(city.slug).expect("share")
            } else {
                share.parse().expect("share")
            };
            let [a, b, c] = Variant::prior(&spec).map(|v| annual(&climate, &spec, v));
            low = low.min(a).min(b).min(c);
            high = high.max(a).max(b).max(c);
            mids.push(b);
        }
        let mid = mids.iter().sum::<f64>() / mids.len() as f64;
        println!("{id},{low:.0},{mid:.0},{high:.0}");
    }
}
