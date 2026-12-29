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
            // 200 m2 of wall at 120 000 CLP is 24 million: the two-storey house.
            assert!(cost.hi < 30e6, "{id} {cost:?}");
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
    // CDT/In-Data 2019, "área muros envolvente", p. 300.
    let spec = houses()
        .into_iter()
        .find(|h| h.id == "semi")
        .expect("semi")
        .spec;
    let sides = [spec.width_m, spec.floor_area_m2 / spec.width_m];
    let exposed: f64 = (0..4)
        .filter(|&i| !spec.shared_sides[i])
        .map(|i| sides[i % 2])
        .sum();
    let wall = exposed * spec.ceiling_height_m
        - spec.window_area_m2.iter().sum::<f64>()
        - spec.door_area_m2;
    assert!((wall / 51.0 - 1.0).abs() < 0.03, "{wall}");
}

#[test]
fn a_flat_has_the_surveyed_facade_and_no_roof_or_floor() {
    // CDT/In-Data 2019, p. 302: 5.7 m2 of wall beside 16.3 m2 of window.
    let flats: Vec<_> = houses()
        .into_iter()
        .filter(|h| h.id.starts_with("flat-"))
        .collect();
    assert_eq!(flats.len(), 3);
    for h in flats {
        let s = h.spec;
        assert!(!s.roof_exposed && !s.floor_exposed);
        assert_eq!(s.shared_sides, [false, true, true, true]);
        let wall = s.width_m * s.ceiling_height_m - s.window_area_m2.iter().sum::<f64>();
        assert!((wall - 5.7).abs() < 0.1, "{wall}");
    }
}

#[test]
fn the_subsidy_covers_only_measures_we_know() {
    for (id, condition) in abrigo_catalog::SUBSIDIES[0].covers {
        assert!(MEASURES.contains(id), "{id}");
        assert!(!condition.is_empty(), "{id}");
    }
}

#[test]
fn the_adobe_wall_has_the_surveyed_transmittance() {
    // CDT/In-Data 2019, p. 275: adobe without insulation, 1.4 W/m2K.
    let house = houses()
        .into_iter()
        .find(|h| h.id == "adobe")
        .expect("adobe");
    let layers: f64 = house
        .spec
        .walls
        .iter()
        .map(|l| l.thickness_m / l.material.conductivity)
        .sum();
    // Surface resistances of a vertical wall, ISO 6946: 0.13 inside, 0.04 out.
    let u = 1.0 / (0.17 + layers);
    assert!((u - 1.4).abs() < 0.05, "{u}");
}

#[test]
fn the_two_storey_house_has_the_surveyed_wall() {
    // CDT/In-Data 2019, p. 297: 199.8 m2 of outside wall.
    let s = houses()
        .into_iter()
        .find(|h| h.id == "two-storey")
        .expect("two-storey")
        .spec;
    let ground = s.floor_area_m2 / f64::from(s.storeys);
    let perimeter = 2.0 * (s.width_m + ground / s.width_m);
    let wall = perimeter * s.ceiling_height_m * f64::from(s.storeys)
        - s.window_area_m2.iter().sum::<f64>()
        - s.door_area_m2;
    assert!((wall / 199.8 - 1.0).abs() < 0.03, "{wall}");
}

#[test]
fn the_concrete_flat_has_the_surveyed_wall() {
    // CDT/In-Data 2019, p. 303: 33.2 m2 of outside wall, U 3.8 (p. 275).
    let s = houses()
        .into_iter()
        .find(|h| h.id == "concrete-flat")
        .expect("concrete-flat")
        .spec;
    let outside = s.width_m + s.floor_area_m2 / s.width_m;
    let wall = outside * s.ceiling_height_m - s.window_area_m2.iter().sum::<f64>();
    assert!((wall / 33.2 - 1.0).abs() < 0.03, "{wall}");
    let u = 1.0 / (0.17 + s.walls[0].thickness_m / s.walls[0].material.conductivity);
    assert!((u - 3.8).abs() < 0.1, "{u}");
}

#[test]
fn an_unknown_stove_covers_every_kind_found_in_the_city() {
    for city in ["concepcion", "temuco", "puerto-montt", "coyhaique"] {
        let shares = abrigo_catalog::wood_stove_shares(city).expect(city);
        let (lo, hi) = abrigo_catalog::unknown_stove_efficiency(city);
        for (stove, share) in abrigo_catalog::WOOD_STOVES.iter().zip(shares) {
            if share > 0.0 {
                assert!(
                    lo <= stove.efficiency.0 && stove.efficiency.1 <= hi,
                    "{city} {}",
                    stove.id
                );
            }
        }
    }
    // Where wood is not the usual fuel, every kind counts.
    assert_eq!(
        abrigo_catalog::unknown_stove_efficiency("santiago"),
        (0.12, 0.71)
    );
}
