//! What to fix first: every improvement tried on its own, together with what
//! safety requires, and ordered by what it gives for each peso.
//!
//! The figures are ranges, so the order is stated with them. One improvement is
//! **surely** ahead of another only if its worst case beats the other's best
//! case; otherwise the data cannot tell them apart and each is shown with the
//! places it could take. Noise inside the margins cannot reverse a sure pair
//! (tested).

pub mod district;
mod room;

pub use room::{RoomOption, RoomPlan, WINTER_MONTHS, warm_one_room};

use abrigo_catalog::{Climate, Cost, Fuel, HouseSpec, measure_cost};
use abrigo_thermal::safety::{Answer, Flames, Kind, Measure, Reason};
use abrigo_thermal::{Benefit, Range, Variant, assess_with};

/// Up to this much, CLP at the dearest end, it counts as almost free (assumed).
pub const NEARLY_FREE_CLP: f64 = 40_000.0;
/// Below this, per month, a saving is not worth mentioning, CLP (assumed).
const MIN_SAVING_CLP: f64 = 500.0;
/// Below this, a gain in temperature is not worth mentioning, °C (assumed).
const MIN_WARMER_C: f64 = 0.2;
/// Divisor for something that costs nothing, CLP, so that its yield is finite.
const FREE_CLP: f64 = 1_000.0;

/// One improvement tried on one house.
#[derive(Clone, Debug, PartialEq)]
pub struct Appraisal {
    pub measure: Measure,
    /// Safety or saving, decided by the engine.
    pub kind: Kind,
    /// For a safety measure: this house has, or may have, what it guards
    /// against.
    pub needed: bool,
    /// What the life rule obliges to do first; part of the price and the effect.
    pub needs: Vec<Measure>,
    /// Why it cannot be offered as things are.
    pub refused: Option<Reason>,
    /// An earlier reason that also stands, such as the missing vents of a home
    /// whose stove is not identified either.
    pub refused_first: Option<Reason>,
    pub cost: Range,
    /// CLP saved in July at the same comfort, where the fuel has a price.
    pub saving_clp: Option<Range>,
    /// Degrees gained on the reference night burning the same fuel.
    pub warmer_c: Range,
}

/// Tries `measure` on the house, adding the vents and the alarm if the life rule
/// asks for them. Independent of the other measures, so callers may spread the
/// calls over workers.
///
/// # Panics
/// As [`assess_with`].
pub fn appraise(
    climate: &Climate,
    spec: &HouseSpec,
    flames: Flames,
    measure: Measure,
    price: &dyn Fn(Fuel) -> Option<f64>,
) -> Appraisal {
    let variants = Variant::prior(spec);
    appraise_with(climate, spec, flames, measure, price, variants)
}

/// [`appraise`] with the guesses about the house that calibration narrowed
/// after reading the bills.
///
/// # Panics
/// As [`assess_with`].
pub fn appraise_with(
    climate: &Climate,
    spec: &HouseSpec,
    flames: Flames,
    measure: Measure,
    price: &dyn Fn(Fuel) -> Option<f64>,
    variants: [Variant; 3],
) -> Appraisal {
    let mut plan = vec![measure];
    let mut first = None;
    let (result, refused) = loop {
        let result = assess_with(climate, spec, flames, &plan, price, variants);
        let reason = result
            .blocked
            .iter()
            .find(|(m, _)| *m == measure)
            .map(|&(_, r)| r);
        first = first.or(reason);
        let add = match reason {
            Some(Reason::NoVentilation) => Measure::Ventilation,
            Some(Reason::NoCoAlarm) => Measure::CoAlarm,
            _ => break (result, reason),
        };
        if plan.contains(&add) {
            break (result, reason);
        }
        plan.push(add);
    };
    let mut cost = Range {
        lo: 0.0,
        mid: 0.0,
        hi: 0.0,
    };
    for m in &plan {
        if let Some(Cost { lo, mid, hi, .. }) = measure_cost(m.id(), spec) {
            cost = Range {
                lo: cost.lo + lo,
                mid: cost.mid + mid,
                hi: cost.hi + hi,
            };
        }
    }
    plan.remove(0);
    let vents_indoors = spec.heater.vents_indoors() || spec.open_stove;
    let there = |a: Answer| a != Answer::No;
    let brazier = there(flames.brazier);
    let second = there(flames.other_stove) || spec.other_indoor_flame;
    let water = there(flames.water_heater);
    let burns =
        spec.heater.fuel.is_combustion() || brazier || second || water || there(flames.gas_cooker);
    let kind = measure.kind(vents_indoors);
    let needed = kind == Kind::Safety
        && match measure {
            Measure::RemoveBrazier => brazier,
            Measure::RemoveSecondStove => second,
            Measure::WaterHeaterOutside => water,
            Measure::CoAlarm => burns && flames.co_alarm != Answer::Yes,
            Measure::Ventilation => flames.vents != Answer::Yes,
            // Heaters only need replacing if unflued.
            _ => true,
        };
    Appraisal {
        measure,
        kind,
        needed,
        needs: plan,
        refused,
        // What the home lacks as it is, when meeting it would not be enough.
        refused_first: refused
            .and(lacking(spec, flames, refused).or(first))
            .filter(|&f| Some(f) != refused),
        cost,
        saving_clp: result.saving_clp,
        warmer_c: result.warmer_c,
    }
}

/// A refusal about the stove or its flue comes first, and the card still says
/// which protection the home lacks besides.
fn lacking(spec: &HouseSpec, flames: Flames, refused: Option<Reason>) -> Option<Reason> {
    if !matches!(refused, Some(Reason::OpenStove | Reason::FlueUnchecked)) {
        return None;
    }
    let burns_beside = flames.gas_cooker != Answer::No || spec.heater.flued;
    if flames.vents != Answer::Yes {
        Some(Reason::NoVentilation)
    } else {
        (burns_beside && flames.co_alarm != Answer::Yes).then_some(Reason::NoCoAlarm)
    }
}

/// [`appraise`] over every measure.
///
/// # Panics
/// As [`assess_with`].
pub fn appraise_all(
    climate: &Climate,
    spec: &HouseSpec,
    flames: Flames,
    price: &dyn Fn(Fuel) -> Option<f64>,
) -> Vec<Appraisal> {
    Measure::ALL
        .into_iter()
        .map(|m| appraise(climate, spec, flames, m, price))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// Removes a danger this house has. First, whatever it costs or saves.
    Safety,
    /// Costs next to nothing and helps.
    NearlyFree,
    /// Costs money and helps.
    Investment,
    /// Does not help this house noticeably.
    NotWorth,
    /// Cannot be done safely as things are.
    Refused,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub appraisal: Appraisal,
    pub group: Group,
    /// Gain per peso: pesos a month, or degrees, depending on what leads.
    pub per_peso: Range,
    /// Best and worst place inside its group, from 1, that the margins allow.
    pub places: (usize, usize),
}

fn gain(a: &Appraisal, lead: Benefit) -> (Range, f64) {
    match (lead, a.saving_clp) {
        (Benefit::Money, Some(saving)) => (saving, MIN_SAVING_CLP),
        _ => (a.warmer_c, MIN_WARMER_C),
    }
}

fn per_peso(gain: Range, cost: Range) -> Range {
    let by = |g: f64, c: f64| g / c.max(FREE_CLP);
    // A dearer price shrinks a gain and also shrinks a loss towards zero.
    let ends = [
        by(gain.lo, cost.lo),
        by(gain.lo, cost.hi),
        by(gain.hi, cost.lo),
        by(gain.hi, cost.hi),
    ];
    Range {
        lo: ends.into_iter().fold(f64::INFINITY, f64::min),
        mid: by(gain.mid, cost.mid),
        hi: ends.into_iter().fold(f64::NEG_INFINITY, f64::max),
    }
}

/// Whether `a` beats `b` whatever the truth inside both margins.
pub fn surely_ahead(a: &Placed, b: &Placed) -> bool {
    // Dangers are not traded against each other for savings.
    a.group == b.group && a.group != Group::Safety && a.per_peso.lo > b.per_peso.hi
}

/// Groups the appraisals and orders each group by its central yield, saying
/// which places the margins allow. `lead` is what this household needs first:
/// money, or warmth in a home that is too cold.
pub fn order(appraisals: &[Appraisal], lead: Benefit) -> Vec<Placed> {
    let mut placed: Vec<Placed> = appraisals
        .iter()
        .map(|a| {
            let (value, least) = gain(a, lead);
            let warms = a.warmer_c.mid >= MIN_WARMER_C;
            // Whatever the truth, running it costs more than today.
            let dearer = a.saving_clp.is_some_and(|s| s.hi < 0.0);
            let group = if a.refused.is_some() {
                Group::Refused
            } else if a.kind == Kind::Safety && a.needed {
                Group::Safety
            // A safety measure with no danger to remove is not worth ranking.
            } else if a.kind == Kind::Safety || dearer || (value.mid < least && !warms) {
                Group::NotWorth
            } else if a.cost.hi <= NEARLY_FREE_CLP {
                Group::NearlyFree
            } else {
                Group::Investment
            };
            Placed {
                group,
                per_peso: per_peso(value, a.cost),
                places: (1, 1),
                appraisal: a.clone(),
            }
        })
        .collect();
    placed.sort_by(|a, b| {
        (a.group as u8)
            .cmp(&(b.group as u8))
            // Against a danger, the cheap thing goes first.
            .then(if a.group == Group::Safety {
                a.appraisal.cost.mid.total_cmp(&b.appraisal.cost.mid)
            } else {
                b.per_peso.mid.total_cmp(&a.per_peso.mid)
            })
            .then(a.appraisal.measure.cmp(&b.appraisal.measure))
    });
    let all = placed.clone();
    for p in &mut placed {
        let peers = all.iter().filter(|o| o.group == p.group);
        let size = peers.clone().count();
        let above = peers.clone().filter(|o| surely_ahead(o, p)).count();
        let below = peers.filter(|o| surely_ahead(p, o)).count();
        p.places = (above + 1, size - below);
    }
    placed
}
