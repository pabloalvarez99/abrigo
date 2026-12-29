//! Why the reference house does not burn what surveyed homes burn: change one
//! thing at a time and see how far simulated / surveyed moves.
//! `cargo run --release -p abrigo-thermal --example gap`

use abrigo_catalog::{
    CITIES, Climate, Fuel, HouseSpec, houses, measured_heating, usual_heated_fraction, usual_heater,
};
use abrigo_thermal::sim::Tune;
use abrigo_thermal::{Habit, Variant, monthly_heating_kwh_with, set_wood_stove};

/// Mean built area of homes in the zone, CDT 2019 table 9, m².
fn surveyed_area(city: &str) -> f64 {
    match city {
        "santiago" => 89.7,
        _ => 80.1,
    }
}

/// The same house, larger: same shape, windows in proportion to the floor.
fn resized(spec: &HouseSpec, area: f64) -> HouseSpec {
    let k = area / spec.floor_area_m2;
    let mut s = spec.clone();
    s.floor_area_m2 = area;
    s.width_m *= k.sqrt();
    s.window_area_m2 = s.window_area_m2.map(|w| w * k);
    s
}

/// Sets the efficiency of a wood stove; other appliances keep theirs.
fn wood(spec: &mut HouseSpec, efficiency: f64) {
    if spec.heater.fuel == Fuel::Firewood {
        spec.heater.efficiency = efficiency;
    }
}

/// Fuel a wetter log needs for the same heat, against a drier one: only the
/// extra water boiled off. Dry wood 19 MJ/kg and 2.44 MJ/kg of water; moisture
/// on a wet basis. A colder, smokier fire is not counted.
fn wetter(dry: f64, wet: f64) -> f64 {
    let heat = |m: f64| 19.0 - 2.44 * m / (1.0 - m);
    heat(dry) / heat(wet)
}

fn annual(climate: &Climate, spec: &HouseSpec, habit: Habit, setpoint_offset: f64) -> f64 {
    let tune = Tune {
        setpoint: setpoint_offset,
        ..Tune::default()
    };
    (1..=12)
        .map(|m| monthly_heating_kwh_with::<f64>(climate, spec, &tune, habit, m))
        .sum()
}

fn main() {
    let root = env!("CARGO_MANIFEST_DIR");
    for slug in ["santiago", "puerto-montt"] {
        let city = CITIES.iter().find(|c| c.slug == slug).expect("known city");
        let path = format!("{root}/../../data/climate/{}.csv", city.slug);
        let text = std::fs::read_to_string(path).expect("climate file");
        let climate = Climate::parse(&text).expect("climate");
        let measured = measured_heating(slug).expect("surveyed");

        let mut base = houses().remove(0).spec;
        base.heater = usual_heater(slug).heater;
        base.heated_fraction = usual_heated_fraction(slug).expect("fraction");
        // The city's own mix of wood stoves.
        let mut unused = Variant::prior(&base);
        set_wood_stove(&mut base, &mut unused, None, slug);
        let timber = {
            let mut t = houses().remove(1).spec;
            t.heater = base.heater;
            t.heated_fraction = base.heated_fraction;
            t
        };
        let warmer = {
            let mut c = climate.clone();
            c.hours.iter_mut().for_each(|h| h.temp_c += 2.0);
            c
        };
        let with = |f: &dyn Fn(&mut HouseSpec)| {
            let mut s = base.clone();
            f(&mut s);
            annual(&climate, &s, Habit::Usual, 0.0)
        };
        let usual = annual(&climate, &base, Habit::Usual, 0.0);
        println!(
            "\n{slug}: one heater {:.0} kWh, whole home {:.0} kWh; simulated {usual:.0} \
             (heated share {:.2}, {:.1} m²)",
            measured.annual_kwh, measured.home_kwh, base.heated_fraction, base.floor_area_m2
        );
        // The survey's own nominal input powers (method A1): kW.
        let nominal = if slug == "santiago" { 3.1 } else { 8.5 };
        println!(
            "surveyed use of the one heater = {:.0} h a year at its {nominal} kW",
            measured.annual_kwh / nominal
        );
        println!("{:34} {:>8} {:>9}", "one change", "/ heater", "/ home");
        let rows: [(&str, f64); 15] = [
            ("none", usual),
            ("whole floor heated", with(&|s| s.heated_fraction = 1.0)),
            ("one room heated (0.2)", with(&|s| s.heated_fraction = 0.2)),
            (
                "thermostat 16 C",
                annual(&climate, &base, Habit::Usual, -3.0),
            ),
            (
                "thermostat 21 C",
                annual(&climate, &base, Habit::Usual, 2.0),
            ),
            (
                "short hours (5 h)",
                annual(&climate, &base, Habit::Short, 0.0),
            ),
            (
                "all day (07-23)",
                annual(&climate, &base, Habit::AllDay, 0.0),
            ),
            (
                "surveyed mean floor area",
                annual(
                    &climate,
                    &resized(&base, surveyed_area(slug)),
                    Habit::Usual,
                    0.0,
                ),
            ),
            ("timber house", annual(&climate, &timber, Habit::Usual, 0.0)),
            (
                "weather 2 K warmer",
                annual(&warmer, &base, Habit::Usual, 0.0),
            ),
            (
                "stove efficiency x 0.75",
                with(&|s| s.heater.efficiency *= 0.75),
            ),
            ("heater twice as strong", with(&|s| s.heater.max_w *= 2.0)),
            // CDT 2019 p. 280: the seasonal efficiencies the survey uses.
            ("wood stove 0.60 (two chambers)", with(&|s| wood(s, 0.60))),
            ("wood stove 0.45 (one chamber)", with(&|s| wood(s, 0.45))),
            ("wood stove 0.32 (salamandra)", with(&|s| wood(s, 0.32))),
        ];
        if base.heater.fuel == Fuel::Firewood {
            for wet in [0.35, 0.50] {
                println!(
                    "wood at {:.0} % instead of 20 %: fuel by volume x {:.3}",
                    100.0 * wet,
                    wetter(0.20, wet)
                );
            }
        }
        for (name, kwh) in rows {
            println!(
                "{name:34} {:8.2} {:9.2}",
                kwh / measured.annual_kwh,
                kwh / measured.home_kwh
            );
        }
    }
}
