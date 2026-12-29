//! What two or three bills say about a house.
//!
//! Unknown: how leaky the house is, how well it conducts heat compared with its
//! description, how warm the household keeps it and for how many hours. Each
//! starts from a wide prior; the fit is the most probable value given the bills
//! (Levenberg-Marquardt with exact derivatives from the simulator, from several
//! starts and for each habit of hours) and its spread comes from the curvature
//! there (Laplace).
//!
//! Bills are compared as logarithms. A higher bill can then never lower the
//! fitted demand: at the global minimum the estimate is monotone in the data.
//!
//! A heater running flat out, or bills no version of the house can produce,
//! leave [`Fit::explains`] false; the ranges then stay as wide as before.

use abrigo_catalog::{Climate, HouseSpec};
use abrigo_thermal::scalar::{Dual, Scalar};
use abrigo_thermal::sim::Tune;
use abrigo_thermal::{Habit, Variant, monthly_heating_kwh_with};

/// Fuel or electricity bought for heating in one month.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bill {
    /// 1 to 12.
    pub month: u8,
    pub kwh: f64,
}

/// Prior standard deviations of: ln leakage, ln conduction, setpoint offset (K).
/// Assumed.
pub const PRIOR_SD: [f64; 3] = [0.35, 0.2, 1.5];

/// Standard deviation of a bill's logarithm about the model's: the month was not
/// the typical one, the stove was used unevenly, the reading is rough. Assumed.
const BILL_SD: f64 = 0.15;
/// Added to both sides before the logarithm so that a month without heating
/// still has one, kWh.
const FLOOR_KWH: f64 = 30.0;
/// What it costs to believe in hours other than the usual: one standard
/// deviation (assumed).
const HABIT_PENALTY: f64 = 0.5;
const HABITS: [Habit; 3] = [Habit::Short, Habit::Usual, Habit::Long];

#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    /// ln leakage multiplier, ln conduction multiplier, setpoint offset (K).
    pub mean: [f64; 3],
    pub covariance: [[f64; 3]; 3],
    /// Modelled kWh for each bill at the fitted values.
    pub predicted: Vec<f64>,
    /// The hours that fit best.
    pub habit: Habit,
    /// Whether every bill is within two standard deviations of the fit and their
    /// total falls inside what [`Fit::variants`] predicts for those months.
    /// Single months may differ: the typical year is not the year billed. When
    /// false, do not say the estimate was adjusted to the bills.
    pub explains: bool,
    /// How much the low and high guesses are pushed apart so that their range
    /// carries the noise of a bill and not only the doubt about the house.
    stretch: f64,
    prior: [Variant; 3],
}

impl Fit {
    pub fn standard_deviation(&self, i: usize) -> f64 {
        libm::sqrt(self.covariance[i][i])
    }

    fn variant(theta: [f64; 3], habit: Habit) -> Variant {
        Variant {
            habit,
            leakage: libm::exp(theta[0]),
            conduction: libm::exp(theta[1]),
            setpoint_offset: theta[2],
            sun: 1.0,
            efficiency: 1.0,
        }
    }

    /// The low, central and high guesses to hand to `assess_with`: one standard
    /// deviation either side along the direction that changes heating demand,
    /// respecting how the three estimates are correlated. When the bills are
    /// not explained they are not believed: these are the guesses made before
    /// reading them.
    pub fn variants(&self) -> [Variant; 3] {
        if !self.explains {
            return self.prior;
        }
        // Heating demand rises with all three; weigh each by its prior spread.
        let direction = [1.0 / PRIOR_SD[0], 1.0 / PRIOR_SD[1], 1.0 / PRIOR_SD[2]];
        let spread: [f64; 3] = std::array::from_fn(|i| {
            (0..3)
                .map(|j| self.covariance[i][j] * direction[j])
                .sum::<f64>()
        });
        let variance: f64 = (0..3).map(|i| direction[i] * spread[i]).sum();
        let step: [f64; 3] =
            std::array::from_fn(|i| self.stretch * spread[i] / libm::sqrt(variance));
        let at = |k: f64, habit| {
            Self::variant(std::array::from_fn(|i| self.mean[i] + k * step[i]), habit)
        };
        [
            at(-1.0, self.habit),
            at(0.0, self.habit),
            at(1.0, self.habit),
        ]
    }
}

/// Inverse of a symmetric positive definite 3×3 matrix.
fn invert(m: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let cofactor = |r: usize, c: usize| {
        let (r1, r2) = ((r + 1) % 3, (r + 2) % 3);
        let (c1, c2) = ((c + 1) % 3, (c + 2) % 3);
        m[r1][c1] * m[r2][c2] - m[r1][c2] * m[r2][c1]
    };
    let det: f64 = (0..3).map(|c| m[0][c] * cofactor(0, c)).sum();
    std::array::from_fn(|r| std::array::from_fn(|c| cofactor(c, r) / det))
}

fn tune<S: Scalar>(leakage: S, conduction: S, setpoint: S) -> Tune<S> {
    Tune {
        leakage,
        conduction: [conduction; 4],
        setpoint,
    }
}

/// Predicted kWh and its gradient for one month.
fn predict(
    climate: &Climate,
    spec: &HouseSpec,
    theta: [f64; 3],
    habit: Habit,
    month: u8,
) -> Dual<3> {
    let exp = |i: usize| {
        let v = libm::exp(theta[i]);
        let mut d = [0.0; 3];
        d[i] = v;
        Dual { v, d }
    };
    let tune = tune(exp(0), exp(1), Dual::parameter(theta[2], 2));
    monthly_heating_kwh_with(climate, spec, &tune, habit, month)
}

/// How far a bill is from a prediction, as logarithms.
fn miss(predicted: f64, bill: Bill) -> f64 {
    libm::log((predicted + FLOOR_KWH) / (bill.kwh + FLOOR_KWH))
}

fn prior_cost(theta: [f64; 3], habit: Habit) -> f64 {
    let spread: f64 = (0..3)
        .map(|i| 0.5 * libm::pow(theta[i] / PRIOR_SD[i], 2.0))
        .sum();
    spread
        + if habit == Habit::Usual {
            0.0
        } else {
            HABIT_PENALTY
        }
}

/// Negative log posterior (up to a constant), its gradient and Gauss-Newton
/// curvature.
struct Local {
    cost: f64,
    gradient: [f64; 3],
    curvature: [[f64; 3]; 3],
    predicted: Vec<f64>,
}

fn local(
    climate: &Climate,
    spec: &HouseSpec,
    bills: &[Bill],
    theta: [f64; 3],
    habit: Habit,
) -> Local {
    let mut out = Local {
        cost: prior_cost(theta, habit),
        gradient: [0.0; 3],
        curvature: [[0.0; 3]; 3],
        predicted: Vec::with_capacity(bills.len()),
    };
    for i in 0..3 {
        let w = 1.0 / (PRIOR_SD[i] * PRIOR_SD[i]);
        out.gradient[i] = w * theta[i];
        out.curvature[i][i] = w;
    }
    let w = 1.0 / (BILL_SD * BILL_SD);
    for &bill in bills {
        let p = predict(climate, spec, theta, habit, bill.month);
        let r = miss(p.value(), bill);
        let slope = p.d.map(|d| d / (p.value() + FLOOR_KWH));
        out.cost += 0.5 * w * r * r;
        for i in 0..3 {
            out.gradient[i] += w * r * slope[i];
            for j in 0..3 {
                out.curvature[i][j] += w * slope[i] * slope[j];
            }
        }
        out.predicted.push(p.value());
    }
    out
}

/// Cost alone, to choose where to start descending.
fn cost(climate: &Climate, spec: &HouseSpec, bills: &[Bill], theta: [f64; 3], habit: Habit) -> f64 {
    let tune = tune(libm::exp(theta[0]), libm::exp(theta[1]), theta[2]);
    bills.iter().fold(prior_cost(theta, habit), |sum, &bill| {
        let p = monthly_heating_kwh_with(climate, spec, &tune, habit, bill.month);
        sum + 0.5 * libm::pow(miss(p, bill) / BILL_SD, 2.0)
    })
}

/// Levenberg-Marquardt: damp while a full step does not improve.
fn descend(
    climate: &Climate,
    spec: &HouseSpec,
    bills: &[Bill],
    start: [f64; 3],
    habit: Habit,
) -> ([f64; 3], Local) {
    let mut theta = start;
    let mut here = local(climate, spec, bills, theta, habit);
    let mut damping = 1e-3;
    for _ in 0..12 {
        let mut system = here.curvature;
        for (i, row) in system.iter_mut().enumerate() {
            row[i] *= 1.0 + damping;
        }
        let inverse = invert(system);
        let step: [f64; 3] = std::array::from_fn(|i| {
            -(0..3)
                .map(|j| inverse[i][j] * here.gradient[j])
                .sum::<f64>()
        });
        // Never leave the region the priors make sense in.
        let next: [f64; 3] = std::array::from_fn(|i| {
            (theta[i] + step[i]).clamp(-3.0 * PRIOR_SD[i], 3.0 * PRIOR_SD[i])
        });
        if (0..3).all(|i| (next[i] - theta[i]).abs() < 5e-3) {
            break;
        }
        let there = local(climate, spec, bills, next, habit);
        if there.cost < here.cost {
            (theta, here) = (next, there);
            damping *= 0.3;
        } else {
            damping = damping * 10.0 + 1e-3;
            if damping > 1e5 {
                break;
            }
        }
    }
    (theta, here)
}

/// Fits the house to the bills. With no bills, returns the prior.
///
/// # Panics
/// If the climate does not hold a full year, a month is not 1-12 or a bill is
/// not a finite, non-negative number.
pub fn calibrate(climate: &Climate, spec: &HouseSpec, bills: &[Bill]) -> Fit {
    assert!(bills.iter().all(|b| b.kwh.is_finite() && b.kwh >= 0.0));
    let prior_covariance: [[f64; 3]; 3] = std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            if i == j {
                PRIOR_SD[i] * PRIOR_SD[i]
            } else {
                0.0
            }
        })
    });
    if bills.is_empty() {
        return Fit {
            mean: [0.0; 3],
            covariance: prior_covariance,
            predicted: Vec::new(),
            habit: Habit::Usual,
            explains: false,
            stretch: 1.0,
            prior: Variant::prior(spec),
        };
    }
    // Look cheaply at every habit from three starts, then descend only from the
    // two most promising.
    let mut starts: Vec<(f64, [f64; 3], Habit)> = HABITS
        .iter()
        .map(|&habit| {
            [-1.5, 0.0, 1.5]
                .map(|k: f64| {
                    let theta: [f64; 3] = std::array::from_fn(|i| k * PRIOR_SD[i]);
                    (cost(climate, spec, bills, theta, habit), theta, habit)
                })
                .into_iter()
                .fold((f64::INFINITY, [0.0; 3], habit), |a, b| {
                    if b.0 < a.0 { b } else { a }
                })
        })
        .collect();
    starts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut found = starts[..2].iter().map(|&(_, start, habit)| {
        let (mean, here) = descend(climate, spec, bills, start, habit);
        (mean, here, habit)
    });
    let mut best = found.next().unwrap_or_else(|| unreachable!("two starts"));
    for other in found {
        if other.1.cost < best.1.cost {
            best = other;
        }
    }
    let (mean, here, habit) = best;
    let mut fit = Fit {
        mean,
        covariance: prior_covariance,
        predicted: here.predicted,
        habit,
        explains: false,
        stretch: 1.0,
        prior: Variant::prior(spec),
    };
    let near = fit
        .predicted
        .iter()
        .zip(bills)
        .all(|(&p, &bill)| miss(p, bill).abs() <= 2.0 * BILL_SD);
    if !near {
        return fit;
    }
    let adjusted = Fit {
        covariance: invert(here.curvature),
        stretch: stretch(climate, spec, bills, mean, habit, invert(here.curvature)),
        explains: true,
        ..fit.clone()
    };
    if covers(climate, spec, bills, &adjusted.variants()) {
        adjusted
    } else {
        fit.predicted = adjusted.predicted;
        fit
    }
}

/// Makes the spread of the logarithm of demand carry the bill noise too.
fn stretch(
    climate: &Climate,
    spec: &HouseSpec,
    bills: &[Bill],
    theta: [f64; 3],
    habit: Habit,
    covariance: [[f64; 3]; 3],
) -> f64 {
    let mut slope = [0.0; 3];
    for &bill in bills {
        let p = predict(climate, spec, theta, habit, bill.month);
        for (total, d) in slope.iter_mut().zip(p.d) {
            *total += d / (p.value() + FLOOR_KWH) / bills.len() as f64;
        }
    }
    let variance: f64 = (0..3)
        .flat_map(|i| (0..3).map(move |j| (i, j)))
        .map(|(i, j)| slope[i] * covariance[i][j] * slope[j])
        .sum();
    // A flat-out heater leaves demand insensitive: no stretch can widen it.
    if variance < 1e-6 {
        1.0
    } else {
        libm::sqrt(1.0 + BILL_SD * BILL_SD / variance).min(4.0)
    }
}

/// Whether what was paid in all lies between the lowest and highest prediction.
fn covers(climate: &Climate, spec: &HouseSpec, bills: &[Bill], variants: &[Variant; 3]) -> bool {
    let total = |v: Variant| {
        let tune = tune(v.leakage, v.conduction, v.setpoint_offset);
        bills
            .iter()
            .map(|b| monthly_heating_kwh_with(climate, spec, &tune, v.habit, b.month))
            .sum::<f64>()
    };
    let (a, b) = (total(variants[0]), total(variants[2]));
    let paid: f64 = bills.iter().map(|b| b.kwh).sum();
    let slack = 0.02 * paid + 1.0;
    paid >= a.min(b) - slack && paid <= a.max(b) + slack
}

#[cfg(test)]
mod tests {
    use super::invert;

    #[test]
    fn inverts() {
        let m = [[4.0, 1.0, 0.5], [1.0, 3.0, 0.2], [0.5, 0.2, 2.0]];
        let i = invert(m);
        for (r, row) in m.iter().enumerate() {
            for c in 0..3 {
                let p: f64 = row.iter().zip(&i).map(|(x, col)| x * col[c]).sum();
                assert!((p - f64::from(u8::from(r == c))).abs() < 1e-12);
            }
        }
    }
}
