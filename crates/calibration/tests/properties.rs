//! Properties 3 and 4: what a household pays never pulls the estimate the other
//! way, and «adjusted to your bills» is only said when the range holds them.

#[path = "../../thermal/fixture/mod.rs"]
#[allow(dead_code)]
mod fixture;
#[path = "../../thermal/fixture/strategies.rs"]
mod strategies;

use abrigo_calibration::{Bill, calibrate};
use abrigo_thermal::monthly_heating_kwh_with;
use abrigo_thermal::sim::Tune;
use proptest::prelude::*;
use strategies::{check, home};

#[test]
fn p3_paying_more_never_estimates_less_and_p4_the_range_holds_what_was_paid() {
    check(
        "p3",
        10,
        ["believed", "both-believed", "not-believed"],
        (
            home(),
            // Mostly near what the model itself expects, so that bills are believed.
            prop_oneof![
                3 => (0.6..1.6f64).prop_map(|times| (true, times)),
                1 => (40.0..2500.0f64).prop_map(|kwh| (false, kwh)),
            ],
            prop_oneof![2 => 1.0..1.3f64, 1 => 1.0..3.0f64],
            proptest::sample::subsequence(vec![6u8, 7, 8], 1..=3),
        ),
        |(spec, (relative, paid), more, months)| {
            let climate = fixture::winter();
            let usual = Tune {
                leakage: 1.0,
                conduction: [1.0; 4],
                setpoint: 0.0,
            };
            // Each month's own bill: what the model expects of this house, or
            // the same figure every month, which it seldom believes.
            let base: Vec<f64> = months
                .iter()
                .map(|&m| {
                    if relative {
                        let habit = abrigo_thermal::Habit::Usual;
                        (paid * monthly_heating_kwh_with(&climate, &spec, &usual, habit, m))
                            .max(1.0)
                    } else {
                        paid
                    }
                })
                .collect();
            let demand = |scale: f64| {
                let bills: Vec<Bill> = months
                    .iter()
                    .zip(&base)
                    .map(|(&month, &kwh)| Bill {
                        month,
                        kwh: scale * kwh,
                    })
                    .collect();
                let fit = calibrate(&climate, &spec, &bills);
                let of = |v: abrigo_thermal::Variant| -> f64 {
                    let tune = Tune {
                        leakage: v.leakage,
                        conduction: [v.conduction; 4],
                        setpoint: v.setpoint_offset,
                    };
                    bills
                        .iter()
                        .map(|b| monthly_heating_kwh_with(&climate, &spec, &tune, v.habit, b.month))
                        .sum()
                };
                // Bills that cannot be explained move nothing: the guesses are the prior.
                if !fit.explains {
                    assert_eq!(fit.variants(), abrigo_thermal::Variant::prior(&spec));
                }
                let [low, mid, high] = fit.variants().map(of);
                let total: f64 = bills.iter().map(|b| b.kwh).sum();
                (fit.explains, low.min(high), mid, low.max(high), total)
            };
            let first = demand(1.0);
            let second = demand(more);
            for (explains, low, _, high, total) in [first, second] {
                if explains {
                    let slack = 0.02 * total + 1.0;
                    prop_assert!(
                        total >= low - slack && total <= high + slack,
                        "paid {total} outside {low}..{high}"
                    );
                }
            }
            // Only two fits that were believed can be compared.
            if first.0 && second.0 {
                prop_assert!(second.2 >= first.2 * 0.98, "{} -> {}", first.2, second.2);
            }
            Ok([
                first.0 || second.0,
                first.0 && second.0,
                !first.0 || !second.0,
            ])
        },
    );
}
