use abrigo_thermal::model::{Building, Element, Layer, Leakage, Mixing, Outside, Surface, Zone};
use abrigo_thermal::sim::{HourResult, Options, Tune, ZoneHour, simulate};

fn one_hour(settings: [(f64, f64); 2]) -> HourResult<f64> {
    hour(15.0, |zone, i| {
        let (setpoint, limit) = settings[i];
        *zone = ZoneHour {
            heat_setpoint: Some(setpoint),
            heat_max_w: limit,
            ..ZoneHour::default()
        };
    })
}

/// One hour in two identical coupled rooms that start at the outdoor air.
fn hour(outdoors: f64, set: impl Fn(&mut ZoneHour, usize)) -> HourResult<f64> {
    let zone = Zone {
        volume: 60.0,
        furniture: 0.0,
        leakage: Leakage::Constant(1.0),
        buffer: false,
    };
    // One adiabatic, massless surface per zone supplies the radiant equation
    // without contributing any heat loss or storage.
    let surfaces = (0..2)
        .map(|zone| {
            let mut wall = Surface::opaque(Element::Wall, 1.0, vec![Layer::resistance(1.0)]);
            wall.zone = zone;
            wall.outside = Outside::Adiabatic;
            wall
        })
        .collect();
    let building = Building {
        zones: vec![zone; 2],
        surfaces,
        elevation: 0.0,
        mixing: vec![Mixing {
            zones: (0, 1),
            flow: 1.0 / 30.0,
        }],
    };
    simulate(
        &building,
        &Tune::default(),
        Options {
            substeps: 1,
            warmup_days: 0,
            ..Options::default()
        },
        1,
        |_, hour| {
            hour.outdoor_c = outdoors;
            for (i, zone) in hour.zones.iter_mut().enumerate() {
                set(zone, i);
            }
        },
    )
    .pop()
    .unwrap()
}

fn check(out: &HourResult<f64>, air: [f64; 2], heating: f64) {
    assert!(
        out.air_c
            .iter()
            .zip(air)
            .all(|(got, want)| (got - want).abs() < 1e-8)
            && (out.heating_w - heating).abs() < 1e-8
            && out.cooling_w.abs() < 1e-8,
        "expected {air:?} °C, {heating} W heating and 0 W cooling; got {:?} °C, {} W heating and {} W cooling",
        out.air_c,
        out.heating_w,
        out.cooling_w
    );
}

#[test]
fn heat_only_thermostat_releases_zone_warmed_by_its_neighbour() {
    // Storage + infiltration = 40.2 W/K per room for this step.
    // Mixing also gives 40.2 W/K. In temperature rises x above 15 °C,
    // q_i = 40.2 * (2*x_i - x_j). Holding zone 0 at 20 °C and turning
    // zone 1's heater off gives x_1 = 5/2, above its 16 °C heat setpoint.
    check(
        &one_hour([(20.0, 500.0), (16.0, 500.0)]),
        [20.0, 17.5],
        301.5,
    );
}

#[test]
fn heating_limit_still_holds_after_neighbour_saturates() {
    // At the two setpoints the heater loads would be 281.4 W and 40.2 W.
    // Capping the first at 100 W increases the second's load beyond 100 W.
    // Both must saturate, hence each rises by 100 / 40.2 K and no heat is mixed.
    let air = 15.0 + 100.0 / 40.2;
    check(&one_hour([(20.0, 100.0), (18.0, 100.0)]), [air; 2], 200.0);
}

/// Many mixtures of equipment, setpoints and weather in two coupled rooms: the
/// thermostats always settle, never give more than the equipment has and never
/// cool without a cooler.
#[test]
fn any_two_thermostats_settle_within_their_equipment() {
    let mut seed = 1_u64;
    let mut pick = |choices: &[f64]| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        choices[(seed >> 33) as usize % choices.len()]
    };
    for _ in 0..4000 {
        let outdoor = pick(&[-5.0, 8.0, 15.0, 22.0, 35.0]);
        let mut settings = [(None, 0.0, None, 0.0); 2];
        for s in &mut settings {
            let heat = pick(&[0.0, 12.0, 18.0, 21.0]);
            let cool = pick(&[0.0, 24.0, 27.0]);
            *s = (
                (heat > 0.0).then_some(heat),
                pick(&[0.0, 50.0, 200.0, 2000.0]),
                (cool > 0.0).then_some(cool),
                pick(&[0.0, 50.0, 200.0, 2000.0]),
            );
        }
        let out = hour(outdoor, |zone, i| {
            let (heat_setpoint, heat_max_w, cool_setpoint, cool_max_w) = settings[i];
            *zone = ZoneHour {
                heat_setpoint,
                heat_max_w,
                cool_setpoint,
                cool_max_w,
                ..ZoneHour::default()
            };
        });
        let most = |f: fn(&(Option<f64>, f64, Option<f64>, f64)) -> f64| -> f64 {
            settings.iter().map(f).sum()
        };
        let heat = most(|s| if s.0.is_some() { s.1 } else { 0.0 });
        let cool = most(|s| if s.2.is_some() { s.3 } else { 0.0 });
        assert!(
            out.heating_w >= -1e-6 && out.heating_w <= heat + 1e-6,
            "{settings:?} {outdoor}: {} W of {heat}",
            out.heating_w
        );
        assert!(
            out.cooling_w >= -1e-6 && out.cooling_w <= cool + 1e-6,
            "{settings:?} {outdoor}: {} W of {cool}",
            out.cooling_w
        );
    }
}
