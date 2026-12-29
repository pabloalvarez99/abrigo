//! Property 7: what to do first survives the margins, a dearer fuel is never a
//! gain, and a neighbourhood is costed like its homes.

#[path = "../../thermal/fixture/mod.rs"]
#[allow(dead_code)]
mod fixture;
#[path = "../../thermal/fixture/strategies.rs"]
mod strategies;

use abrigo_catalog::Fuel;
use abrigo_economics::district::{Stock, district};
use abrigo_economics::{Appraisal, Group, appraise, order, surely_ahead};
use abrigo_thermal::safety::{Answer, Flames, Kind, Measure, Reason};
use abrigo_thermal::{Benefit, Range, assess};
use proptest::prelude::*;
use strategies::{check, flames, home};

fn range(low: f64, high: f64) -> impl Strategy<Value = Range> {
    [low..high, low..high, low..high].prop_map(|mut v| {
        v.sort_by(f64::total_cmp);
        Range {
            lo: v[0],
            mid: v[1],
            hi: v[2],
        }
    })
}

fn appraisal() -> impl Strategy<Value = Appraisal> {
    (
        proptest::sample::select(Measure::ALL.to_vec()),
        any::<bool>(),
        any::<bool>(),
        proptest::bool::weighted(0.2),
        range(0.0, 3e6),
        proptest::option::of(range(-60_000.0, 60_000.0)),
        range(-3.0, 8.0),
    )
        .prop_map(
            |(measure, safety, needed, refused, cost, saving_clp, warmer_c)| Appraisal {
                measure,
                kind: if safety { Kind::Safety } else { Kind::Saving },
                needed,
                needs: Vec::new(),
                refused_first: None,
                refused: refused.then_some(Reason::NoVentilation),
                cost,
                saving_clp,
                warmer_c,
            },
        )
}

#[test]
fn p7_the_order_holds_whatever_the_truth_inside_the_margins() {
    check(
        "p7",
        512,
        ["beaten-for-certain", "dearer-for-certain"],
        (proptest::collection::vec(appraisal(), 0..12), any::<bool>()),
        |(list, money)| {
            let lead = if money {
                Benefit::Money
            } else {
                Benefit::Warmth
            };
            let placed = order(&list, lead);
            prop_assert_eq!(placed.len(), list.len());
            let (mut beaten, mut losing) = (false, false);
            for (i, p) in placed.iter().enumerate() {
                let a = &p.appraisal;
                prop_assert_eq!(p.group == Group::Refused, a.refused.is_some());
                if a.refused.is_none() && a.kind == Kind::Safety && a.needed {
                    prop_assert_eq!(p.group, Group::Safety);
                }
                // Dearer to run for certain: never offered as a gain.
                beaten |= placed.iter().any(|other| surely_ahead(other, p));
                if a.saving_clp.is_some_and(|s| s.hi < 0.0) {
                    losing = true;
                    prop_assert!(
                        !matches!(p.group, Group::NearlyFree | Group::Investment),
                        "{a:?}"
                    );
                }
                // What beats another for certain is listed before it.
                for later in &placed[i + 1..] {
                    prop_assert!(!surely_ahead(later, p), "{later:?} behind {p:?}");
                }
                let first = placed.iter().position(|o| o.group == p.group).unwrap_or(0);
                if p.group != Group::Safety {
                    let place = i - first + 1;
                    prop_assert!(
                        p.places.0 <= place && place <= p.places.1,
                        "{p:?} at {place}"
                    );
                }
            }
            Ok([beaten, losing])
        },
    );
}

fn dry(fuel: Fuel, electricity: f64) -> Option<f64> {
    Some(if fuel == Fuel::Electricity {
        electricity
    } else {
        80.0
    })
}

#[test]
fn p7_dearer_electricity_never_makes_an_electric_heater_look_better() {
    check(
        "p7",
        16,
        ["savings-compared", "flued"],
        (
            home(),
            flames(),
            60.0..300.0f64,
            1.2..4.0f64,
            any::<bool>(),
            any::<bool>(),
        ),
        |(spec, flames, price, more, pump, sound_flue)| {
            prop_assume!(spec.heater.fuel != Fuel::Electricity);
            let mut spec = spec;
            if sound_flue {
                spec.heater.flued = true;
                spec.open_stove = false;
            }
            let measure = if pump {
                Measure::HeatPump
            } else {
                Measure::ElectricHeater
            };
            let climate = fixture::winter();
            let at = |p: f64| appraise(&climate, &spec, flames, measure, &|f| dry(f, p));
            let (cheap, dear) = (at(price), at(price * more));
            prop_assert!(
                dear.warmer_c.mid <= cheap.warmer_c.mid + 1e-6,
                "{:?} -> {:?}",
                cheap.warmer_c,
                dear.warmer_c
            );
            // With the money spent today, a price several times higher cannot warm
            // as much unless the room was already at the thermostat.
            if let (Some(a), Some(b)) = (cheap.saving_clp, dear.saving_clp) {
                prop_assert!(b.mid <= a.mid + 1.0, "{a:?} -> {b:?}");
            }
            // Fuel nobody can afford buys no heat: the same money warms nothing.
            let never = at(1e12);
            prop_assert!(never.warmer_c.mid <= 0.05, "{:?}", never.warmer_c);
            // A heater with a flue is not a danger to remove.
            if !spec.heater.vents_indoors() && !spec.open_stove {
                prop_assert_eq!(dear.kind, Kind::Saving);
            }
            Ok([
                cheap.saving_clp.is_some() && dear.saving_clp.is_some(),
                !spec.heater.vents_indoors() && !spec.open_stove,
            ])
        },
    );
}

#[test]
fn p7_a_neighbourhood_saves_what_its_homes_save_vents_included() {
    check(
        "p7",
        16,
        ["works-compared", "sealing-compared"],
        (home(), 1.0..5000.0f64),
        |(spec, homes)| {
            let climate = fixture::winter();
            let price = |f| dry(f, 220.0);
            let flames = Flames {
                brazier: Answer::No,
                other_stove: Answer::No,
                gas_cooker: Answer::Yes,
                water_heater: Answer::No,
                vents: Answer::Yes,
                co_alarm: Answer::Yes,
                flue_checked: Answer::Yes,
            };
            let stock = [Stock {
                spec: spec.clone(),
                homes,
            }];
            let (mut compared, mut sealing) = (false, false);
            for work in district(&climate, &stock, &price) {
                if work.homes == 0.0 {
                    continue;
                }
                let plan = if work.measure.may_seal() {
                    vec![Measure::Ventilation, Measure::CoAlarm, work.measure]
                } else {
                    vec![work.measure]
                };
                // Said to be already there, so ask for them to be counted.
                let mut bare = flames;
                if work.measure.may_seal() {
                    bare.gas_cooker = Answer::Yes;
                }
                let one = assess(&climate, &spec, bare, &plan, &price);
                if let Some(saving) = one.saving_clp {
                    compared = true;
                    sealing |= work.measure.may_seal();
                    let expected = saving.mid * homes;
                    prop_assert!(
                        (work.july_saving_clp.mid - expected).abs() <= 1e-6 * expected.abs() + 1.0,
                        "{:?}: {} against {expected}",
                        work.measure,
                        work.july_saving_clp.mid
                    );
                    prop_assert!(
                        !work.measure.may_seal() || one.applied.contains(&Measure::Ventilation)
                    );
                }
            }
            Ok([compared, sealing])
        },
    );
}
