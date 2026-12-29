//! The reference brick house against what surveyed homes burn in a year.
//!
//! This is not a fit: nothing was tuned to these numbers. Wood burns in each
//! city's own mix of stoves (`docs/STOVES.md`). One band for every city, and
//! the cities outside it are listed, so that a change which moves one is
//! noticed. Concepción is outside, above, and nobody knows yet why.

use abrigo_catalog::{
    CITIES, Climate, houses, measured_heating, usual_heated_fraction, usual_heater,
};
use abrigo_thermal::{Variant, annual_heating_kwh, set_wood_stove};

#[test]
fn yearly_fuel_against_the_national_survey() {
    let brick = houses().remove(0).spec;
    let mut outside = Vec::new();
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
        // Nobody's stove in particular: the city's mix.
        let mut guesses = Variant::prior(&spec);
        set_wood_stove(&mut spec, &mut guesses, None, city.slug);
        let measured = measured_heating(city.slug).unwrap();
        assert_eq!(measured.fuel, spec.heater.fuel);
        // Two published yardsticks: what the usual heater alone burns, and what
        // a whole home of the zone burns. A home heated by that one appliance
        // should land between them, give or take our one reference house.
        let kwh = annual_heating_kwh(&climate, &spec);
        let (one, home) = (kwh / measured.annual_kwh, kwh / measured.home_kwh);
        eprintln!(
            "{}: simulated / one heater = {one:.2}, / whole home = {home:.2}",
            city.slug
        );
        let lo = measured.annual_kwh.min(measured.home_kwh);
        let hi = measured.annual_kwh.max(measured.home_kwh);
        let ratio = kwh / kwh.clamp(lo, hi);
        if !(0.75..1.25).contains(&ratio) {
            outside.push(format!("{} {ratio:.2}", city.slug));
        }
    }
    // Against the nearer of the two yardsticks; against a whole home it is 1.91.
    assert_eq!(outside, ["concepcion 1.35"]);
}
