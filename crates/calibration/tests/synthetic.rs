//! Calibration against houses whose truth we chose.

#[path = "../../thermal/fixture/mod.rs"]
mod fixture;

use abrigo_calibration::{Bill, PRIOR_SD, calibrate};
use abrigo_catalog::{Fuel, HouseSpec};
use abrigo_thermal::sim::Tune;
use abrigo_thermal::{Variant, monthly_heating_kwh, monthly_heating_kwh_with};
use fixture::{house, winter};

/// A heater with room to spare, so that bills carry information.
fn roomy() -> HouseSpec {
    let mut spec = house(Fuel::Electricity, false);
    spec.heater.max_w = 12_000.0;
    spec.heater.efficiency = 1.0;
    spec
}

/// Bills for May, July and September of a house that is really `truth`.
fn bills(spec: &HouseSpec, truth: [f64; 3], error: [f64; 3]) -> Vec<Bill> {
    let tune = Tune {
        leakage: truth[0].exp(),
        conduction: [truth[1].exp(); 4],
        setpoint: truth[2],
    };
    [5, 7, 9]
        .into_iter()
        .zip(error)
        .map(|(month, e)| Bill {
            month,
            kwh: monthly_heating_kwh::<f64>(&winter(), spec, &tune, month) * (1.0 + e),
        })
        .collect()
}

#[test]
fn without_bills_the_prior_comes_back() {
    let fit = calibrate(&winter(), &roomy(), &[]);
    assert_eq!(fit.mean, [0.0; 3]);
    for (i, sd) in PRIOR_SD.iter().enumerate() {
        assert!((fit.standard_deviation(i) - sd).abs() < 1e-12);
    }
}

#[test]
fn bills_recover_the_demand_of_the_house_that_made_them() {
    let spec = roomy();
    let climate = winter();
    for truth in [[0.4, 0.15, 1.0], [-0.3, -0.2, -1.0], [0.3, -0.1, 0.0]] {
        let observed = bills(&spec, truth, [0.05, -0.04, 0.02]);
        let fit = calibrate(&climate, &spec, &observed);
        for (p, b) in fit.predicted.iter().zip(&observed) {
            assert!((p / b.kwh - 1.0).abs() < 0.1, "{truth:?}: {p} vs {}", b.kwh);
        }
        // Every parameter's truth is within two standard deviations.
        for (i, value) in truth.iter().enumerate() {
            let off = (fit.mean[i] - value).abs() / fit.standard_deviation(i);
            assert!(off < 2.0, "{truth:?} parameter {i}: {off} sd, {fit:?}");
        }
        // Bills narrow what is known.
        assert!((0..3).any(|i| fit.standard_deviation(i) < 0.8 * PRIOR_SD[i]));
        // A month the fit never saw.
        let tune = Tune {
            leakage: truth[0].exp(),
            conduction: [truth[1].exp(); 4],
            setpoint: truth[2],
        };
        let real = monthly_heating_kwh::<f64>(&climate, &spec, &tune, 6);
        let [low, mid, high] = fit.variants().map(|v| {
            let tune = Tune {
                leakage: v.leakage,
                conduction: [v.conduction; 4],
                setpoint: v.setpoint_offset,
            };
            monthly_heating_kwh::<f64>(&climate, &spec, &tune, 6)
        });
        assert!(
            (mid / real - 1.0).abs() < 0.08,
            "{truth:?}: {mid} vs {real}"
        );
        assert!(low < mid && mid < high);
    }
}

/// What the estimate itself says July burns, and whether it is believed.
fn july(spec: &HouseSpec, bills: &[Bill]) -> (f64, bool) {
    let fit = calibrate(&winter(), spec, bills);
    let tune = Tune {
        leakage: fit.mean[0].exp(),
        conduction: [fit.mean[1].exp(); 4],
        setpoint: fit.mean[2],
    };
    let kwh = monthly_heating_kwh_with::<f64>(&winter(), spec, &tune, fit.habit, 7);
    if !fit.explains {
        assert_eq!(fit.variants(), Variant::prior(spec));
    }
    (kwh, fit.explains)
}

/// Paying more can never make the house look like it burns less, also with a
/// heater that runs flat out.
#[test]
fn a_bigger_bill_never_means_less_heat() {
    let mut small = roomy();
    small.heater.max_w = 1500.0;
    for spec in [roomy(), small] {
        let usual = bills(&spec, [0.0; 3], [0.0; 3]);
        let mut last = 0.0;
        for factor in [0.0, 0.2, 0.5, 0.8, 1.0, 1.15, 1.3, 1.6, 2.0, 3.0, 6.0, 20.0] {
            let paid: Vec<Bill> = usual
                .iter()
                .map(|b| Bill {
                    kwh: b.kwh * factor,
                    ..*b
                })
                .collect();
            let (kwh, explains) = july(&spec, &paid);
            assert!(kwh >= last * 0.995, "factor {factor}: {kwh} after {last}");
            if factor == 1.0 {
                assert!(explains);
            }
            // What it claims to explain, its range must contain.
            if explains {
                let range = calibrate(&winter(), &spec, &paid).variants();
                let [lo, hi] = [range[0], range[2]].map(|v| {
                    let tune = Tune {
                        leakage: v.leakage,
                        conduction: [v.conduction; 4],
                        setpoint: v.setpoint_offset,
                    };
                    paid.iter()
                        .map(|b| {
                            monthly_heating_kwh_with::<f64>(
                                &winter(),
                                &spec,
                                &tune,
                                v.habit,
                                b.month,
                            )
                        })
                        .sum::<f64>()
                });
                let total: f64 = paid.iter().map(|b| b.kwh).sum();
                assert!(
                    lo * 0.97 - 1.0 <= total && total <= hi * 1.03 + 1.0,
                    "factor {factor}: paid {total} outside {lo}-{hi}"
                );
            }
            last = kwh;
        }
    }
}

/// People pay the same every month; the model's months differ.
#[test]
fn three_equal_bills_at_a_usual_level_are_explained() {
    let spec = roomy();
    let usual = bills(&spec, [0.0; 3], [0.0; 3]);
    let level = usual.iter().map(|b| b.kwh).sum::<f64>() / 3.0;
    let same: Vec<Bill> = usual.iter().map(|b| Bill { kwh: level, ..*b }).collect();
    assert!(calibrate(&winter(), &spec, &same).explains);
}
