//! Optics of uncoated glazing: Fresnel reflection at each face, Bouguer
//! absorption inside each pane, and the reflections between panes.

/// Refractive index of soda-lime glass.
const INDEX: f64 = 1.526;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pane {
    /// Extinction coefficient, 1/m.
    pub extinction: f64,
    /// Thickness, m.
    pub thickness: f64,
}

/// Fractions of the radiation that reaches the outer face.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Split {
    pub transmitted: f64,
    /// Absorbed by the outer pane.
    pub absorbed_outer: f64,
    /// Absorbed by the inner pane (zero for single glazing).
    pub absorbed_inner: f64,
}

/// Optics of one glazing unit of one or two equal panes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glazing {
    pub pane: Pane,
    pub double: bool,
    /// Multiplies what gets through and in; 1 for clear glass. Lets a catalog
    /// entry with a rated solar heat gain coefficient be reproduced.
    pub scale: f64,
}

impl Glazing {
    /// Transmitted and absorbed fractions for light at `cos_incidence`.
    pub fn split(&self, cos_incidence: f64) -> Split {
        if cos_incidence <= 0.0 {
            return Split::default();
        }
        let cos_i = cos_incidence.min(1.0);
        let sin_r = libm::sqrt(1.0 - cos_i * cos_i) / INDEX;
        let cos_r = libm::sqrt(1.0 - sin_r * sin_r);
        let rs = (cos_i - INDEX * cos_r) / (cos_i + INDEX * cos_r);
        let rp = (INDEX * cos_i - cos_r) / (INDEX * cos_i + cos_r);
        let absorb = libm::exp(-self.pane.extinction * self.pane.thickness / cos_r);
        let mut out = Split::default();
        for r in [rs * rs, rp * rp] {
            let denom = 1.0 - r * r * absorb * absorb;
            let t = (1.0 - r) * (1.0 - r) * absorb / denom;
            let rho = r * (1.0 + absorb * t);
            let a = 1.0 - t - rho;
            let (t2, a1, a2) = if self.double {
                let between = 1.0 - rho * rho;
                (
                    t * t / between,
                    a * (1.0 + t * rho / between),
                    a * t / between,
                )
            } else {
                (t, a, 0.0)
            };
            out.transmitted += 0.5 * t2;
            out.absorbed_outer += 0.5 * a1;
            out.absorbed_inner += 0.5 * a2;
        }
        out.transmitted *= self.scale;
        out.absorbed_outer *= self.scale;
        out.absorbed_inner *= self.scale;
        out
    }

    /// Split for isotropic diffuse light: the angular split weighted by
    /// `sin 2θ` over the hemisphere.
    pub fn diffuse(&self) -> Split {
        const STEPS: u32 = 90;
        let mut sum = Split::default();
        let mut weight = 0.0;
        for i in 0..STEPS {
            let theta = (f64::from(i) + 0.5) / f64::from(STEPS) * std::f64::consts::FRAC_PI_2;
            let w = libm::sin(2.0 * theta);
            let s = self.split(libm::cos(theta));
            sum.transmitted += w * s.transmitted;
            sum.absorbed_outer += w * s.absorbed_outer;
            sum.absorbed_inner += w * s.absorbed_inner;
            weight += w;
        }
        Split {
            transmitted: sum.transmitted / weight,
            absorbed_outer: sum.absorbed_outer / weight,
            absorbed_inner: sum.absorbed_inner / weight,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Table 1-8 of NREL/TP-472-6231: double pane, 3.175 mm, K = 19.6 /m.
    /// The report's table sits above the exact two-polarisation result, more
    /// so towards grazing incidence (its own normal-incidence single-pane value
    /// does not follow from its K and thickness either). The tolerances record
    /// that gap; they are not measurement error.
    #[test]
    fn stays_close_to_the_bestest_transmittance_table() {
        let glazing = Glazing {
            pane: Pane {
                extinction: 19.6,
                thickness: 0.003175,
            },
            double: true,
            scale: 1.0,
        };
        let table = [
            (0.74745, 0.002),
            (0.74682, 0.002),
            (0.74465, 0.002),
            (0.73989, 0.002),
            (0.72983, 0.002),
            (0.70733, 0.003),
            (0.65233, 0.006),
            (0.51675, 0.01),
            (0.26301, 0.025),
        ];
        for (i, (expected, tolerance)) in table.iter().enumerate() {
            let degrees = 10.0 * i as f64;
            let got = glazing.split(libm::cos(degrees.to_radians())).transmitted;
            assert!(
                (got - expected).abs() < *tolerance,
                "{degrees} deg: {got} != {expected}"
            );
        }
    }

    #[test]
    fn never_creates_energy() {
        for double in [false, true] {
            let g = Glazing {
                pane: Pane {
                    extinction: 30.0,
                    thickness: 0.004,
                },
                double,
                scale: 1.0,
            };
            for i in 0..=1000 {
                let s = g.split(f64::from(i) / 1000.0);
                let total = s.transmitted + s.absorbed_outer + s.absorbed_inner;
                assert!((0.0..=1.0).contains(&total), "{total}");
            }
        }
    }
}
