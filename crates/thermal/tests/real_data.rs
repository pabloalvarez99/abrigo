//! The reference brick house against what surveyed homes burn in a year.
//!
//! This is not a fit: nothing was tuned to these numbers. The bands pin where
//! the model stands today, including two known gaps, so that a change which
//! moves it is noticed.

use abrigo_catalog::{
    CITIES, Climate, houses, measured_heating, usual_heated_fraction, usual_heater,
};
use abrigo_thermal::annual_heating_kwh;

#[test]
fn yearly_fuel_against_the_national_survey() {
    let brick = houses().remove(0).spec;
    for city in CITIES {
        let path = format!(
            "{}/../../data/climate/{}.csv",
            env!("CARGO_MANIFEST_DIR"),
            city.slug
        );
        let climate = Climate::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
        let mut spec = brick.clone();
        spec.heater = usual_heater(city.slug).heater;
        spec.heated_fraction = usual_heated_fraction(city.slug).unwrap();
        let measured = measured_heating(city.slug).unwrap();
        assert_eq!(measured.fuel, spec.heater.fuel);
        let ratio = annual_heating_kwh(&climate, &spec) / measured.annual_kwh;
        eprintln!("{}: simulated / surveyed = {ratio:.2}", city.slug);
        let band = match city.slug {
            // Most homes there heat one room. With part of the floor heated the
            // gap fell from 2.19 to this; the rest is unexplained.
            "santiago" => 1.2..1.9,
            // Stoves there tend to burn all day; we heat mornings and evenings.
            "puerto-montt" => 0.45..0.75,
            _ => 0.75..1.25,
        };
        assert!(band.contains(&ratio), "{} {ratio:.2}", city.slug);
    }
}
