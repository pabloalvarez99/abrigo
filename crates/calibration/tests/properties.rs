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
use strategies::{config, home};

proptest! {
    #![proptest_config(config(10))]

    #[test]
    fn p3_paying_more_never_estimates_less_and_p4_the_range_holds_what_was_paid(
        spec in home(),
        paid in 40.0..2500.0f64,
        more in 1.0..3.0f64,
        months in proptest::sample::subsequence(vec![6u8, 7, 8], 1..=3),
    ) {
        let climate = fixture::winter();
        let demand = |kwh: f64| {
            let bills: Vec<Bill> = months.iter().map(|&month| Bill { month, kwh }).collect();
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
            let total = kwh * bills.len() as f64;
            (fit.explains, low.min(high), mid, low.max(high), total)
        };
        let first = demand(paid);
        let second = demand(paid * more);
        for (explains, low, _, high, total) in [first, second] {
            if explains {
                let slack = 0.02 * total + 1.0;
                prop_assert!(total >= low - slack && total <= high + slack,
                    "paid {total} outside {low}..{high}");
            }
        }
        // Only two fits that were believed can be compared.
        if first.0 && second.0 {
            prop_assert!(second.2 >= first.2 * 0.98, "{} -> {}", first.2, second.2);
        }
    }
}
