//! A whole neighbourhood: which work saves most for each peso spent across it,
//! from how many homes there are of each kind.
//!
//! The life rule holds home by home. Works that close up a house are costed
//! with vents and a carbon monoxide alarm, assumed fitted as part of them, in
//! homes that cook with gas and burn nothing else (our assumption: nobody knows
//! each home's fires from a census, so **every home must be checked before any
//! work**). Homes whose heater burns into the room are counted apart and get no
//! work until the heater is replaced.

use abrigo_catalog::{Climate, Fuel, HouseSpec, measure_cost};
use abrigo_thermal::Range;
use abrigo_thermal::safety::{Answer, Flames, Measure};

use crate::appraise;

/// Homes alike.
#[derive(Clone, Debug)]
pub struct Stock {
    pub spec: HouseSpec,
    pub homes: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Work {
    pub measure: Measure,
    /// Homes where it can be done, and where the life rule or the home itself
    /// stops it.
    pub homes: f64,
    pub homes_blocked: f64,
    /// All of them together, CLP, vents and alarm included where needed.
    pub cost: Range,
    /// What they stop spending on heating in July, together, CLP.
    pub july_saving_clp: Range,
    /// July CLP saved for each peso spent.
    pub per_peso: Range,
    /// Mean warming of a home that gets it, at the same spend, K.
    pub warmer_c: f64,
}

/// The works a neighbourhood programme can carry out on the envelope.
pub const WORKS: [Measure; 6] = [
    Measure::NightCurtains,
    Measure::CeilingInsulation,
    Measure::WallInsulation,
    Measure::FloorInsulation,
    Measure::DoubleGlazing,
    Measure::Draughtproofing,
];

fn zero() -> Range {
    Range {
        lo: 0.0,
        mid: 0.0,
        hi: 0.0,
    }
}

/// Works ordered by central yield, best first. Works no home can take are last.
///
/// # Panics
/// As [`abrigo_thermal::assess_with`].
pub fn district(
    climate: &Climate,
    stock: &[Stock],
    price: &dyn Fn(Fuel) -> Option<f64>,
) -> Vec<Work> {
    let flames = Flames {
        brazier: Answer::No,
        other_stove: Answer::No,
        gas_cooker: Answer::Yes,
        water_heater: Answer::No,
        vents: Answer::Yes,
        co_alarm: Answer::Yes,
    };
    let mut works: Vec<Work> = WORKS
        .into_iter()
        .map(|measure| {
            let mut work = Work {
                measure,
                homes: 0.0,
                homes_blocked: 0.0,
                cost: zero(),
                july_saving_clp: zero(),
                per_peso: zero(),
                warmer_c: 0.0,
            };
            for group in stock {
                let a = appraise(climate, &group.spec, flames, measure, price);
                let Some(saving) = a.saving_clp.filter(|_| a.refused.is_none()) else {
                    work.homes_blocked += group.homes;
                    continue;
                };
                let mut cost = a.cost;
                if measure.may_seal() {
                    for needed in [Measure::Ventilation, Measure::CoAlarm] {
                        let c = measure_cost(needed.id(), &group.spec).expect("priced");
                        cost.lo += c.lo;
                        cost.mid += c.mid;
                        cost.hi += c.hi;
                    }
                }
                let n = group.homes;
                work.homes += n;
                work.cost.lo += n * cost.lo;
                work.cost.mid += n * cost.mid;
                work.cost.hi += n * cost.hi;
                work.july_saving_clp.lo += n * saving.lo;
                work.july_saving_clp.mid += n * saving.mid;
                work.july_saving_clp.hi += n * saving.hi;
                work.warmer_c += n * a.warmer_c.mid;
            }
            if work.homes > 0.0 {
                work.warmer_c /= work.homes;
                let (saved, cost) = (work.july_saving_clp, work.cost);
                work.per_peso = Range {
                    lo: saved.lo / cost.hi,
                    mid: saved.mid / cost.mid,
                    hi: saved.hi / cost.lo,
                };
            }
            work
        })
        .collect();
    works.sort_by(|a, b| {
        (a.homes == 0.0)
            .cmp(&(b.homes == 0.0))
            .then(b.per_peso.mid.total_cmp(&a.per_peso.mid))
            .then(a.measure.cmp(&b.measure))
    });
    works
}
