use abrigo_catalog::{CITIES, Fuel, HEATERS, fuel_price, houses, measure_cost, usual_heater};

const MEASURES: [&str; 15] = [
    "remove-brazier",
    "remove-second-stove",
    "water-heater-outside",
    "electric-heater",
    "heat-pump",
    "flued-heater",
    "co-alarm",
    "ventilation",
    "night-curtains",
    "lower-thermostat",
    "ceiling-insulation",
    "wall-insulation",
    "floor-insulation",
    "double-glazing",
    "draughtproofing",
];

#[test]
fn every_measure_is_priced_for_every_house_in_order() {
    for house in houses() {
        for id in MEASURES {
            let cost = measure_cost(id, &house.spec).expect(id);
            assert!(
                0.0 <= cost.lo && cost.lo <= cost.mid && cost.mid <= cost.hi,
                "{id} {cost:?}"
            );
            assert!(cost.hi < 20e6, "{id} {cost:?}");
        }
        assert_eq!(measure_cost("seal-everything", &house.spec), None);
    }
}

#[test]
fn every_fuel_has_a_price_in_every_city() {
    for city in CITIES {
        for fuel in Fuel::ALL {
            let per_kwh = fuel_price(fuel, city.slug).expect(city.slug).clp_per_kwh();
            // CLP per kWh of fuel: a unit mistake lands far outside this.
            assert!((20.0..400.0).contains(&per_kwh), "{fuel:?} {per_kwh}");
        }
        assert!(HEATERS.contains(usual_heater(city.slug)));
    }
    assert_eq!(fuel_price(Fuel::Lpg, "atlantis"), None);
}
