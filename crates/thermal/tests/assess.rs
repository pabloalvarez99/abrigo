//! The whole path from a described house to what the page shows, on a made-up
//! winter so it does not depend on downloaded data.

#[path = "../fixture/mod.rs"]
mod fixture;

use abrigo_catalog::{Fuel, HouseSpec};
use abrigo_thermal::safety::{Answer, Flames, Measure, Reason, Warning};
use abrigo_thermal::{Assessment, Benefit, Habit, Reach, Variant, assess, assess_with};
use fixture::{house, winter};

/// A household that has answered: only a gas cooker besides the heater.
const ONLY_A_COOKER: Flames = Flames {
    brazier: Answer::No,
    other_stove: Answer::No,
    gas_cooker: Answer::Yes,
    water_heater: Answer::No,
    vents: Answer::Yes,
    co_alarm: Answer::Yes,
    flue_checked: Answer::Yes,
};

fn run(spec: &HouseSpec, measures: &[Measure]) -> Assessment {
    run_with(spec, ONLY_A_COOKER, measures)
}

fn run_with(spec: &HouseSpec, flames: Flames, measures: &[Measure]) -> Assessment {
    assess(&winter(), spec, flames, measures, &|fuel| {
        Some(if fuel == Fuel::Electricity {
            200.0
        } else {
            120.0
        })
    })
}

#[test]
fn ceiling_insulation_saves_money_or_warms_the_house() {
    // A flued heater, with the vents and alarm the life rule asks for first.
    let spec = house(Fuel::Lpg, true);
    let before = run(&spec, &[]);
    let after = run(
        &spec,
        &[
            Measure::Ventilation,
            Measure::CoAlarm,
            Measure::CeilingInsulation,
        ],
    );
    println!("before {before:#?}\nafter {after:#?}");
    assert!(before.warmer_c.mid.abs() < 0.05, "{:?}", before.warmer_c);
    assert!(before.saving_clp.unwrap().mid.abs() < 1.0);
    // A 3 kW stove in this house runs flat out: little is saved, much is gained.
    assert!(after.saving_clp.unwrap().lo > -1.0);
    assert!(after.saving_clp.unwrap().mid > 0.0);
    assert!(after.warmer_c.lo > 0.3);
    assert!(after.loss_w.roof.mid < 0.5 * before.loss_w.roof.mid);
    assert!(after.blocked.is_empty());
    for r in [after.indoor_c, after.monthly_kwh, after.humidity.indoor_rh] {
        assert!(r.lo <= r.mid && r.mid <= r.hi && r.lo.is_finite() && r.hi.is_finite());
    }
}

#[test]
fn a_blocked_measure_changes_nothing() {
    let spec = house(Fuel::Kerosene, false);
    let plain = run(&spec, &[]);
    let sealed = run(&spec, &[Measure::Draughtproofing]);
    assert_eq!(
        sealed.blocked,
        [(Measure::Draughtproofing, Reason::BurnsIndoors)]
    );
    assert_eq!(sealed.loss_w, plain.loss_w);
    assert!(sealed.warnings.iter().any(|w| w.is_danger()));
}

#[test]
fn same_input_same_output() {
    let spec = house(Fuel::Firewood, true);
    assert_eq!(
        run(&spec, &[Measure::WallInsulation]),
        run(&spec, &[Measure::WallInsulation])
    );
}

#[test]
fn an_unflued_heater_makes_the_house_damper() {
    let gas = run(&house(Fuel::Lpg, false), &[]);
    let electric = run(&house(Fuel::Lpg, false), &[Measure::ElectricHeater]);
    assert!(gas.humidity.indoor_rh.mid > electric.humidity.indoor_rh.mid + 3.0);
}

/// The life rule through the same door the page uses: every answer about the
/// other fires, with a clean main heater and a flued one.
#[test]
fn assess_never_applies_sealing_against_the_rule() {
    let answers = [Answer::No, Answer::Yes, Answer::Unknown];
    let wanted = [
        Measure::Ventilation,
        Measure::CoAlarm,
        Measure::Draughtproofing,
        Measure::DoubleGlazing,
        Measure::CeilingInsulation,
        Measure::WallInsulation,
        Measure::FloorInsulation,
    ];
    for (fuel, flued) in [(Fuel::Electricity, false), (Fuel::Firewood, true)] {
        let spec = house(fuel, flued);
        for brazier in answers {
            for other_stove in answers {
                for gas_cooker in answers {
                    for water_heater in answers {
                        let flames = Flames {
                            brazier,
                            other_stove,
                            gas_cooker,
                            water_heater,
                            vents: Answer::Yes,
                            co_alarm: Answer::Yes,
                            flue_checked: Answer::Yes,
                        };
                        let out = run_with(&spec, flames, &wanted);
                        let may_seal = [brazier, other_stove, water_heater]
                            .iter()
                            .all(|&a| a == Answer::No);
                        assert_eq!(
                            out.applied.iter().any(|m| m.may_seal()),
                            may_seal,
                            "{flames:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn the_houses_own_second_flame_is_never_overruled() {
    let mut spec = house(Fuel::Electricity, false);
    spec.other_indoor_flame = true;
    let out = run(
        &spec,
        &[
            Measure::Ventilation,
            Measure::CoAlarm,
            Measure::Draughtproofing,
        ],
    );
    assert_eq!(
        out.blocked,
        [(Measure::Draughtproofing, Reason::SecondStove)]
    );
}

#[test]
fn heating_one_room_burns_less_and_keeps_the_rest_damp() {
    let whole = house(Fuel::Electricity, false);
    let mut part = whole.clone();
    part.heated_fraction = 0.5;
    let (a, b) = (run(&whole, &[]), run(&part, &[]));
    assert!(b.monthly_kwh.mid < 0.85 * a.monthly_kwh.mid);
    assert!(b.monthly_kwh.mid > 0.35 * a.monthly_kwh.mid);
    // Cold rooms give mould its chance, though their wet glass dries the air.
    assert!(b.humidity.mould_risk >= a.humidity.mould_risk);
}

#[test]
fn a_cold_house_is_warmed_first_and_never_told_to_turn_down() {
    let spec = house(Fuel::Electricity, false);
    let out = run(&spec, &[Measure::LowerThermostat]);
    assert!(out.indoor_before_c.hi < 18.0);
    assert!(out.applied.is_empty());
    assert_eq!(out.blocked, [(Measure::LowerThermostat, Reason::TooCold)]);
    assert!(out.warnings.contains(&Warning::ColdHome));
    assert_eq!(out.lead, Benefit::Warmth);
}

#[test]
fn a_heater_too_small_is_said_and_the_range_stays_wide() {
    let mut spec = house(Fuel::Electricity, false);
    spec.heater.max_w = 1000.0;
    let out = run(&spec, &[]);
    assert_eq!(out.comfort.reaches, Reach::No);
    assert!(out.comfort.heating_c.hi < out.comfort.setpoint_c);
    let kwh = out.monthly_kwh;
    assert!(kwh.hi - kwh.lo > 0.3 * kwh.mid, "{kwh:?}");
    spec.heater.max_w = 20_000.0;
    assert_eq!(run(&spec, &[]).comfort.reaches, Reach::Yes);
}

/// The 18 °C are judged on the night with the measures in, not before.
#[test]
fn turning_down_is_judged_with_the_improvements_applied() {
    let mut mild = winter();
    mild.hours.iter_mut().for_each(|h| h.temp_c += 9.0);
    let spec = house(Fuel::Electricity, false);
    let wanted = [
        Measure::CoAlarm,
        Measure::Ventilation,
        Measure::LowerThermostat,
        Measure::CeilingInsulation,
        Measure::WallInsulation,
        Measure::FloorInsulation,
        Measure::DoubleGlazing,
    ];
    let out = assess(&mild, &spec, ONLY_A_COOKER, &wanted, &|_| None);
    assert!(out.indoor_before_c.lo < 18.0, "{:?}", out.indoor_before_c);
    let lowered = out.applied.contains(&Measure::LowerThermostat);
    // Offered or not, never with a coldest hour under 18.
    assert!(
        !lowered || out.indoor_coldest_c.lo >= 18.0,
        "{:?}",
        out.indoor_coldest_c
    );
    assert!(out.indoor_coldest_c.mid <= out.indoor_c.mid);
}

/// Sealing without vents traps the household's vapour; the page is told even
/// though the life rule already refuses to do it.
#[test]
fn works_that_would_make_the_house_damper_are_flagged() {
    let mut spec = house(Fuel::Electricity, false);
    // A leaky timber-like house has the most air to lose.
    spec.ach50 = 24.0;
    spec.ach50_range = (18.0, 30.0);
    let unconfirmed = Flames {
        vents: Answer::Unknown,
        ..ONLY_A_COOKER
    };
    let out = run_with(&spec, unconfirmed, &[Measure::Draughtproofing]);
    assert!(out.applied.is_empty());
    // With vents already in place the work goes ahead and the warning would be
    // wrong.
    let vented = run(&spec, &[Measure::Draughtproofing]);
    assert!(!vented.applied.is_empty());
    assert!(!vented.warnings.contains(&Warning::DampIfUnvented));
    assert!(out.warnings.contains(&Warning::DampIfUnvented));
    assert!(!out.warnings.contains(&Warning::MoreDamp));
    // Nothing asked, nothing to warn about.
    assert!(!run(&spec, &[]).warnings.contains(&Warning::DampIfUnvented));

    let curtains = run(&spec, &[Measure::NightCurtains]);
    assert!(curtains.warnings.contains(&Warning::CurtainsDamp));
}

/// Less air through the gaps on the same vapour is a damper home.
#[test]
fn works_that_leave_the_home_damper_are_flagged() {
    let mut spec = house(Fuel::Electricity, false);
    spec.ach50 = 30.0;
    spec.ach50_range = (24.0, 36.0);
    let out = assess(
        &winter(),
        &spec,
        ONLY_A_COOKER,
        &[Measure::Draughtproofing],
        &|_| None,
    );
    assert_eq!(out.applied, [Measure::Draughtproofing]);
    assert!(out.humidity.indoor_rh.mid > out.humidity_before.indoor_rh.mid);
    assert!(out.warnings.contains(&Warning::MoreDamp));
}

/// A flat has no roof or floor of its own, and a party wall loses nothing.
#[test]
fn homes_with_neighbours_lose_less_and_are_not_offered_what_they_lack() {
    let alone = house(Fuel::Electricity, false);
    let mut flat = alone.clone();
    flat.shared_sides = [false, true, false, true];
    flat.window_area_m2[1] = 0.0;
    flat.window_area_m2[3] = 0.0;
    flat.roof_exposed = false;
    flat.floor_exposed = false;
    let wanted = [
        Measure::CoAlarm,
        Measure::Ventilation,
        Measure::CeilingInsulation,
        Measure::FloorInsulation,
    ];
    let (a, b) = (run(&alone, &wanted), run(&flat, &wanted));
    assert_eq!(
        b.blocked,
        [
            (Measure::CeilingInsulation, Reason::NotThisHouse),
            (Measure::FloorInsulation, Reason::NotThisHouse)
        ]
    );
    assert!(a.blocked.is_empty());
    let (a, b) = (run(&alone, &[]), run(&flat, &[]));
    assert!(b.loss_w.roof.mid.abs() < 1e-6 && b.loss_w.floor.mid.abs() < 1e-6);
    // The two party walls are 44 % of the perimeter. Compared per degree of
    // difference with outdoors, since the flat is also warmer.
    let per_degree = |o: &Assessment| o.loss_w.walls.mid / (o.indoor_c.mid - o.outdoor_c);
    assert!(per_degree(&b) < 0.75 * per_degree(&a));
    assert!(b.monthly_kwh.mid < a.monthly_kwh.mid);
    assert!(b.indoor_c.mid > a.indoor_c.mid);
}

/// A home that does reach 18 °C may be told to turn down a degree, and never to
/// below that, over a range of winters.
#[test]
fn turning_down_is_offered_only_above_eighteen() {
    let spec = house(Fuel::Electricity, false);
    let (mut offered, mut refused) = (0, 0);
    for warmer in [-6.0, 0.0, 4.0, 8.0, 10.0, 16.0, 20.0] {
        let mut climate = winter();
        for h in &mut climate.hours {
            h.temp_c += warmer;
        }
        let a = assess(
            &climate,
            &spec,
            ONLY_A_COOKER,
            &[Measure::LowerThermostat],
            &|_| Some(200.0),
        );
        if a.applied.contains(&Measure::LowerThermostat) {
            offered += 1;
            assert!(
                a.indoor_coldest_c.lo >= 18.0,
                "{warmer}: {:?}",
                a.indoor_coldest_c
            );
        } else {
            refused += 1;
            assert_eq!(a.blocked, [(Measure::LowerThermostat, Reason::TooCold)]);
        }
    }
    assert!(offered > 0 && refused > 0, "{offered} {refused}");
}

/// Saying when the heating is on narrows the answer around the same middle.
#[test]
fn knowing_the_hours_narrows_the_range() {
    let spec = house(Fuel::Electricity, false);
    let prior = Variant::prior(&spec);
    let told = Variant::heating_at(prior, Habit::Usual);
    let run =
        |v| assess_with(&winter(), &spec, ONLY_A_COOKER, &[], &|_| Some(200.0), v).monthly_kwh;
    let (a, b) = (run(prior), run(told));
    assert!(b.hi - b.lo < a.hi - a.lo, "{a:?} {b:?}");
    assert!(a.lo <= b.lo && b.hi <= a.hi, "{a:?} {b:?}");
    assert!((a.mid - b.mid).abs() < 1e-9);
}

/// Two storeys share the roof and floor; an extension built differently counts
/// by its own wall.
#[test]
fn storeys_and_a_different_side_wall_count() {
    let one = house(Fuel::Electricity, false);
    let mut two = one.clone();
    two.storeys = 2;
    let (a, b) = (run(&one, &[]), run(&two, &[]));
    let per_degree = |o: &Assessment, w: f64| w / (o.indoor_c.mid - o.outdoor_c);
    assert!(per_degree(&b, b.loss_w.roof.mid) < 0.7 * per_degree(&a, a.loss_w.roof.mid));
    assert!(per_degree(&b, b.loss_w.floor.mid) < 0.7 * per_degree(&a, a.loss_w.floor.mid));

    let mut same = one.clone();
    same.side_walls = [(); 4].map(|()| Some(one.walls.clone()));
    assert_eq!(run(&same, &[]), a);
    let mut thin = one.clone();
    thin.side_walls[2] = Some(vec![one.walls[0]]);
    let c = run(&thin, &[]);
    assert!(
        per_degree(&c, c.loss_w.walls.mid) > 1.05 * per_degree(&a, a.loss_w.walls.mid),
        "{:?} {:?}",
        c.loss_w.walls,
        a.loss_w.walls
    );
}

/// A shaded flat can burn much more: its costly end says so, its middle and a
/// house with its own roof do not move.
#[test]
fn a_flats_range_covers_something_standing_in_front_of_it() {
    let house_spec = house(Fuel::Electricity, false);
    assert!(Variant::prior(&house_spec).iter().all(|v| v.sun == 1.0));
    let mut flat = house_spec.clone();
    flat.roof_exposed = false;
    flat.floor_exposed = false;
    flat.heater.max_w = 1e4;
    let shaded = Variant::prior(&flat);
    let mut open = shaded;
    open[2].sun = 1.0;
    let run = |v| assess_with(&winter(), &flat, ONLY_A_COOKER, &[], &|_| None, v).monthly_kwh;
    let (a, b) = (run(open), run(shaded));
    assert!(b.hi > 1.02 * a.hi, "{a:?} {b:?}");
    assert_eq!(a.mid, b.mid);
}
