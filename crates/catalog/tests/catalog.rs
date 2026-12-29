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

#[test]
fn the_outside_wall_is_the_surveyed_one() {
    // CDT/In-Data 2019, "área muros envolvente", p. 300 and 302.
    for (id, surveyed) in [("semi", 51.0), ("flat", 5.7)] {
        let spec = houses().into_iter().find(|h| h.id == id).expect(id).spec;
        let sides = [spec.width_m, spec.floor_area_m2 / spec.width_m];
        let exposed: f64 = (0..4)
            .filter(|&i| !spec.shared_sides[i])
            .map(|i| sides[i % 2])
            .sum();
        let wall = exposed * spec.ceiling_height_m
            - spec.window_area_m2.iter().sum::<f64>()
            - spec.door_area_m2;
        assert!((wall / surveyed - 1.0).abs() < 0.03, "{id} {wall}");
    }
}
