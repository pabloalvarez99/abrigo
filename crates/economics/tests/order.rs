//! The order must say only what the margins let it say.

#[path = "../../thermal/fixture/mod.rs"]
mod fixture;

use abrigo_catalog::Fuel;
use abrigo_economics::district::{Stock, district};
use abrigo_economics::{Appraisal, Group, appraise, appraise_all, order, surely_ahead};
use abrigo_thermal::safety::{Answer, Flames, Kind, Measure, Reason};
use abrigo_thermal::{Benefit, Range};
use fixture::{house, winter};

/// A small fixed generator, so the test is the same every time.
struct Lcg(u64);

impl Lcg {
    fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn within(&mut self, r: Range) -> f64 {
        r.lo + self.unit() * (r.hi - r.lo)
    }
}

fn exact(v: f64) -> Range {
    Range {
        lo: v,
        mid: v,
        hi: v,
    }
}

fn real() -> Vec<Appraisal> {
    let flames = Flames {
        brazier: Answer::No,
        other_stove: Answer::No,
        gas_cooker: Answer::No,
        water_heater: Answer::No,
        vents: Answer::No,
        co_alarm: Answer::No,
        flue_checked: Answer::Yes,
    };
    let spec = house(Fuel::Electricity, false);
    appraise_all(&winter(), &spec, flames, &|_| Some(200.0))
}

#[test]
fn noise_inside_the_margins_never_reverses_a_sure_order() {
    let appraisals = real();
    for lead in [Benefit::Money, Benefit::Warmth] {
        let base = order(&appraisals, lead);
        let mut random = Lcg(7);
        let mut pairs = 0;
        for _ in 0..2000 {
            // One possible truth: any gain and any price inside the ranges.
            let truth: Vec<f64> = base
                .iter()
                .map(|p| {
                    let a = &p.appraisal;
                    let gain = match (lead, a.saving_clp) {
                        (Benefit::Money, Some(s)) => random.within(s),
                        _ => random.within(a.warmer_c),
                    };
                    gain / random.within(a.cost).max(1_000.0)
                })
                .collect();
            for (i, a) in base.iter().enumerate() {
                for (j, b) in base.iter().enumerate() {
                    if surely_ahead(a, b) {
                        pairs += 1;
                        assert!(truth[i] > truth[j], "{a:?}\n{b:?}");
                    }
                }
                // Its true place in the group stays within the stated places.
                let place = 1 + base
                    .iter()
                    .zip(&truth)
                    .filter(|(o, t)| o.group == a.group && **t > truth[i])
                    .count();
                assert!(a.places.0 <= place && place <= a.places.1);
            }
        }
        assert!(pairs > 0, "the order must still say something");
    }
}

#[test]
fn two_things_the_data_cannot_tell_apart_share_their_places() {
    let like = |measure, saving: (f64, f64, f64)| Appraisal {
        refused_first: None,
        measure,
        kind: Kind::Saving,
        needed: false,
        needs: Vec::new(),
        refused: None,
        cost: exact(100_000.0),
        saving_clp: Some(Range {
            lo: saving.0,
            mid: saving.1,
            hi: saving.2,
        }),
        warmer_c: exact(1.0),
    };
    let out = order(
        &[
            like(Measure::CeilingInsulation, (8000.0, 10_000.0, 12_000.0)),
            like(Measure::WallInsulation, (7000.0, 10_100.0, 13_000.0)),
            like(Measure::Draughtproofing, (1000.0, 2000.0, 3000.0)),
        ],
        Benefit::Money,
    );
    let places: Vec<_> = out
        .iter()
        .map(|p| (p.appraisal.measure, p.places))
        .collect();
    assert_eq!(
        places,
        [
            (Measure::WallInsulation, (1, 2)),
            (Measure::CeilingInsulation, (1, 2)),
            (Measure::Draughtproofing, (3, 3)),
        ]
    );
}

#[test]
fn what_safety_requires_is_priced_in_and_cheap_things_go_apart() {
    let out = order(&real(), Benefit::Warmth);
    let ceiling = out
        .iter()
        .find(|p| p.appraisal.measure == Measure::CeilingInsulation)
        .unwrap();
    assert_eq!(ceiling.appraisal.needs, [Measure::Ventilation]);
    assert!(ceiling.appraisal.refused.is_none());
    assert_eq!(ceiling.group, Group::Investment);
    for p in &out {
        if p.group == Group::NearlyFree {
            assert!(p.appraisal.cost.hi <= abrigo_economics::NEARLY_FREE_CLP);
        }
    }
}

/// Safety is said by the engine, and leads even when it saves nothing.
#[test]
fn dangers_lead_and_are_not_told_by_their_yield() {
    let flames = Flames {
        brazier: Answer::Yes,
        other_stove: Answer::No,
        gas_cooker: Answer::No,
        water_heater: Answer::No,
        vents: Answer::No,
        co_alarm: Answer::No,
        flue_checked: Answer::Yes,
    };
    let spec = house(Fuel::Kerosene, false);
    let out = order(
        &appraise_all(&winter(), &spec, flames, &|_| Some(150.0)),
        Benefit::Money,
    );
    let of = |m| out.iter().find(|p| p.appraisal.measure == m).unwrap();
    for m in [
        Measure::RemoveBrazier,
        Measure::CoAlarm,
        Measure::Ventilation,
        Measure::ElectricHeater,
    ] {
        assert_eq!(of(m).appraisal.kind, Kind::Safety, "{m:?}");
        assert_eq!(of(m).group, Group::Safety, "{m:?}");
    }
    assert_eq!(out[0].group, Group::Safety);
    let costs: Vec<f64> = out
        .iter()
        .filter(|p| p.group == Group::Safety)
        .map(|p| p.appraisal.cost.mid)
        .collect();
    assert!(costs.windows(2).all(|c| c[0] <= c[1]), "{costs:?}");
    // Nothing to remove, nothing to lead with.
    assert_eq!(of(Measure::RemoveSecondStove).group, Group::NotWorth);
    assert_eq!(of(Measure::NightCurtains).appraisal.kind, Kind::Saving);
    // With a flued heater, changing it is about money.
    assert_eq!(Measure::HeatPump.kind(false), Kind::Saving);
    assert_eq!(Kind::Safety.id(), "seguridad");
}

/// Swapping wood for dearer electricity is neither a saving nor warmth for the
/// same money.
#[test]
fn a_dearer_fuel_is_never_offered_as_a_gain() {
    let flames = Flames {
        brazier: Answer::No,
        other_stove: Answer::No,
        gas_cooker: Answer::No,
        water_heater: Answer::No,
        vents: Answer::Yes,
        co_alarm: Answer::Yes,
        flue_checked: Answer::Yes,
    };
    let spec = house(Fuel::Firewood, true);
    let price = |f| Some(if f == Fuel::Electricity { 250.0 } else { 35.0 });
    let all = appraise_all(&winter(), &spec, flames, &price);
    for lead in [Benefit::Money, Benefit::Warmth] {
        let out = order(&all, lead);
        let electric = out
            .iter()
            .find(|p| p.appraisal.measure == Measure::ElectricHeater)
            .unwrap();
        assert!(electric.appraisal.saving_clp.unwrap().hi < 0.0);
        assert!(electric.appraisal.warmer_c.hi < 0.0, "{electric:?}");
        assert_eq!(electric.group, Group::NotWorth);
    }
}

/// With a gas cooker and nobody saying the vents are there, the works are
/// refused with the reason, not offered as «first do this».
#[test]
fn a_cooker_without_confirmed_vents_refuses_the_works() {
    for said in [Answer::No, Answer::Unknown] {
        let flames = Flames {
            brazier: Answer::No,
            other_stove: Answer::No,
            gas_cooker: Answer::Yes,
            water_heater: Answer::No,
            vents: said,
            co_alarm: said,
            flue_checked: Answer::Yes,
        };
        let spec = house(Fuel::Electricity, false);
        let price = |_| Some(200.0);
        let a = appraise(&winter(), &spec, flames, Measure::CeilingInsulation, &price);
        assert_eq!(a.refused, Some(Reason::NoVentilation));
    }
}

/// A neighbourhood's figures add up home by home, and unflued homes wait.
#[test]
fn a_neighbourhood_adds_up_and_leaves_unflued_homes_waiting() {
    let price = |_| Some(150.0);
    let clean = Stock {
        spec: house(Fuel::Electricity, false),
        homes: 100.0,
    };
    let unflued = Stock {
        spec: house(Fuel::Kerosene, false),
        homes: 40.0,
    };
    let of = |stock: &[Stock], m| {
        district(&winter(), stock, &price)
            .into_iter()
            .find(|w| w.measure == m)
            .unwrap()
    };
    let m = Measure::CeilingInsulation;
    let alone = of(std::slice::from_ref(&clean), m);
    let both = of(&[clean.clone(), unflued], m);
    assert_eq!(both.homes, 100.0);
    assert_eq!(both.homes_blocked, 40.0);
    assert_eq!(both.cost, alone.cost);
    let twice = Stock {
        homes: 200.0,
        ..clean.clone()
    };
    let double = of(&[twice], m);
    assert!((double.cost.mid - 2.0 * alone.cost.mid).abs() < 1e-6 * alone.cost.mid);
    assert!((double.per_peso.mid - alone.per_peso.mid).abs() < 1e-12);
    assert!(alone.per_peso.lo <= alone.per_peso.mid && alone.per_peso.mid <= alone.per_peso.hi);
    let all = district(&winter(), &[clean], &price);
    assert!(
        all.windows(2)
            .all(|w| w[0].per_peso.mid >= w[1].per_peso.mid)
    );
}

/// The vents a programme fits cost heat as well as money.
#[test]
fn a_neighbourhood_pays_for_the_heat_its_new_vents_let_out() {
    let price = |_| Some(150.0);
    let mut spec = house(Fuel::Electricity, false);
    // With room to spare: a heater flat out saves nothing either way.
    spec.heater.max_w = 1e4;
    let flames = Flames {
        brazier: Answer::No,
        other_stove: Answer::No,
        gas_cooker: Answer::Yes,
        water_heater: Answer::No,
        vents: Answer::Yes,
        co_alarm: Answer::Yes,
        flue_checked: Answer::Yes,
    };
    let saving = |plan: &[Measure]| {
        abrigo_thermal::assess(&winter(), &spec, flames, plan, &price)
            .saving_clp
            .unwrap()
            .mid
    };
    for m in [Measure::Draughtproofing, Measure::CeilingInsulation] {
        let stock = [Stock {
            spec: spec.clone(),
            homes: 1.0,
        }];
        let work = district(&winter(), &stock, &price)
            .into_iter()
            .find(|w| w.measure == m)
            .unwrap();
        let with_vents = saving(&[Measure::Ventilation, Measure::CoAlarm, m]);
        assert!(
            (work.july_saving_clp.mid - with_vents).abs() < 1e-6,
            "{m:?}"
        );
        assert!(with_vents < saving(&[m]), "{m:?} {with_vents}");
        assert!(work.per_peso.lo <= work.per_peso.mid && work.per_peso.mid <= work.per_peso.hi);
    }
}
