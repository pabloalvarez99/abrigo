//! What two or three bills say about a house.
//!
//! Three things nobody knows are estimated: how leaky the house is, how well it
//! conducts heat compared with its description, and how warm the household
//! keeps it. Each starts from a wide prior; the fit is the most probable value
//! given the bills (Gauss-Newton with exact derivatives from the simulator) and
//! its spread comes from the curvature there (Laplace). Bills cannot separate
//! everything: what they do not inform stays as wide as it was.

use abrigo_catalog::{Climate, HouseSpec};
use abrigo_thermal::scalar::{Dual, Scalar};
use abrigo_thermal::sim::Tune;
use abrigo_thermal::{Variant, monthly_heating_kwh};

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

/// Standard deviation of a bill about what the model predicts: the month was
/// not the typical one, the stove was used unevenly, the reading is rough.
/// Assumed.
fn bill_sd(kwh: f64) -> f64 {
    (0.15 * kwh).max(30.0)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    /// ln leakage multiplier, ln conduction multiplier, setpoint offset (K).
    pub mean: [f64; 3],
    pub covariance: [[f64; 3]; 3],
    /// Modelled kWh for each bill at the fitted values.
    pub predicted: Vec<f64>,
}

impl Fit {
    pub fn standard_deviation(&self, i: usize) -> f64 {
        libm::sqrt(self.covariance[i][i])
    }

    fn variant(theta: [f64; 3]) -> Variant {
        Variant {
            // Bills are read assuming the usual hours.
            habit: abrigo_thermal::Habit::Usual,
            leakage: libm::exp(theta[0]),
            conduction: libm::exp(theta[1]),
            setpoint_offset: theta[2],
        }
    }

    /// The low, central and high guesses to hand to `assess_with`: one standard
    /// deviation either side along the direction that changes heating demand,
    /// respecting how the three estimates are correlated.
    pub fn variants(&self) -> [Variant; 3] {
        // Heating demand rises with all three; weigh each by its prior spread.
        let direction = [1.0 / PRIOR_SD[0], 1.0 / PRIOR_SD[1], 1.0 / PRIOR_SD[2]];
        let spread: [f64; 3] = std::array::from_fn(|i| {
            (0..3)
                .map(|j| self.covariance[i][j] * direction[j])
                .sum::<f64>()
        });
        let variance: f64 = (0..3).map(|i| direction[i] * spread[i]).sum();
        let step: [f64; 3] = std::array::from_fn(|i| spread[i] / libm::sqrt(variance));
        let at = |k: f64| Self::variant(std::array::from_fn(|i| self.mean[i] + k * step[i]));
        [at(-1.0), at(0.0), at(1.0)]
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

/// Predicted kWh and its gradient for one month.
fn predict(climate: &Climate, spec: &HouseSpec, theta: [f64; 3], month: u8) -> Dual<3> {
    let exp = |i: usize| {
        let v = libm::exp(theta[i]);
        let mut d = [0.0; 3];
        d[i] = v;
        Dual { v, d }
    };
    let tune = Tune {
        leakage: exp(0),
        conduction: [exp(1); 4],
        setpoint: Dual::parameter(theta[2], 2),
    };
    monthly_heating_kwh(climate, spec, &tune, month)
}

/// Negative log posterior (up to a constant), its gradient and Gauss-Newton
/// curvature.
struct Local {
    cost: f64,
    gradient: [f64; 3],
    curvature: [[f64; 3]; 3],
    predicted: Vec<f64>,
}

fn local(climate: &Climate, spec: &HouseSpec, bills: &[Bill], theta: [f64; 3]) -> Local {
    let mut out = Local {
        cost: 0.0,
        gradient: [0.0; 3],
        curvature: [[0.0; 3]; 3],
        predicted: Vec::with_capacity(bills.len()),
    };
    for i in 0..3 {
        let w = 1.0 / (PRIOR_SD[i] * PRIOR_SD[i]);
        out.cost += 0.5 * w * theta[i] * theta[i];
        out.gradient[i] = w * theta[i];
        out.curvature[i][i] = w;
    }
    for bill in bills {
        let p = predict(climate, spec, theta, bill.month);
        let w = 1.0 / libm::pow(bill_sd(bill.kwh), 2.0);
        let miss = p.value() - bill.kwh;
        out.cost += 0.5 * w * miss * miss;
        for i in 0..3 {
            out.gradient[i] += w * miss * p.d[i];
            for j in 0..3 {
                out.curvature[i][j] += w * p.d[i] * p.d[j];
            }
        }
        out.predicted.push(p.value());
    }
    out
}

/// Fits the house to the bills. With no bills, returns the prior.
///
/// # Panics
/// If the climate does not hold a full year, a month is not 1-12 or a bill is
/// not a finite, non-negative number.
pub fn calibrate(climate: &Climate, spec: &HouseSpec, bills: &[Bill]) -> Fit {
    assert!(bills.iter().all(|b| b.kwh.is_finite() && b.kwh >= 0.0));
    let mut theta = [0.0; 3];
    let mut here = local(climate, spec, bills, theta);
    // Levenberg-Marquardt: damp while a full step does not improve.
    let mut damping = 1e-3;
    for _ in 0..30 {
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
        if step.iter().all(|s| s.abs() < 1e-4) {
            break;
        }
        // Never leave the region the priors make sense in.
        let next: [f64; 3] = std::array::from_fn(|i| {
            (theta[i] + step[i]).clamp(-3.0 * PRIOR_SD[i], 3.0 * PRIOR_SD[i])
        });
        let there = local(climate, spec, bills, next);
        if there.cost < here.cost {
            (theta, here) = (next, there);
            damping *= 0.3;
        } else {
            damping = damping * 10.0 + 1e-3;
            if damping > 1e6 {
                break;
            }
        }
    }
    Fit {
        mean: theta,
        covariance: invert(here.curvature),
        predicted: here.predicted,
    }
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
