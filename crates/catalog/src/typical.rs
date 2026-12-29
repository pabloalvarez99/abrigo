//! A typical meteorological year from several real ones.
//!
//! For every calendar month, pick the year whose daily values are distributed
//! most like that month across all years (Finkelstein-Schafer statistic, as in
//! the Sandia method, with the NSRDB TMY3 weights), and keep that month whole. The Sandia persistence filter
//! is not applied, and months are joined without smoothing.

use crate::Hour;

/// One real, non-leap-adjusted year: 8760 rows (29 February removed).
pub struct Year {
    pub year: i32,
    pub hours: Vec<Hour>,
}

const MONTH_DAYS: [usize; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

/// Daily index and its weight in twentieths: the NSRDB TMY3 weights, with
/// relative humidity standing in for dew point.
type Daily = fn(&[Hour]) -> f64;

const INDICES: [(Daily, f64); 10] = [
    (|d| fold(d, |h| h.temp_c, f64::max), 1.0),
    (|d| fold(d, |h| h.temp_c, f64::min), 1.0),
    (|d| mean(d, |h| h.temp_c), 2.0),
    (|d| fold(d, |h| h.rh_pct, f64::max), 1.0),
    (|d| fold(d, |h| h.rh_pct, f64::min), 1.0),
    (|d| mean(d, |h| h.rh_pct), 2.0),
    (|d| fold(d, |h| h.wind_ms, f64::max), 1.0),
    (|d| mean(d, |h| h.wind_ms), 1.0),
    (|d| mean(d, |h| h.ghi), 5.0),
    (|d| mean(d, |h| h.dni), 5.0),
];

fn mean(day: &[Hour], f: fn(&Hour) -> f64) -> f64 {
    day.iter().map(f).sum::<f64>() / day.len() as f64
}

fn fold(day: &[Hour], f: fn(&Hour) -> f64, pick: fn(f64, f64) -> f64) -> f64 {
    day.iter().map(f).reduce(pick).unwrap_or(0.0)
}

/// Mean gap between the cumulative distribution of `sample` and that of `all`
/// (sorted), evaluated at the sample points.
fn finkelstein_schafer(mut sample: Vec<f64>, all: &[f64]) -> f64 {
    sample.sort_by(f64::total_cmp);
    let n = sample.len() as f64;
    sample
        .iter()
        .enumerate()
        .map(|(i, &x)| {
            let long_term = all.partition_point(|&a| a <= x) as f64 / all.len() as f64;
            (long_term - (i as f64 + 0.5) / n).abs()
        })
        .sum::<f64>()
        / n
}

/// The chosen year for each month and the 8760 hours that result.
///
/// # Panics
/// If `years` is empty or any year does not hold 8760 hours.
pub fn typical_year(years: &[Year]) -> ([i32; 12], Vec<Hour>) {
    assert!(!years.is_empty() && years.iter().all(|y| y.hours.len() == 8760));
    let mut months_from = [0; 12];
    let mut out = Vec::with_capacity(8760);
    let mut start = 0;
    for (month, days) in MONTH_DAYS.iter().enumerate() {
        let span = start..start + days * 24;
        start = span.end;
        let daily = |y: &Year, index: Daily| -> Vec<f64> {
            y.hours[span.clone()].chunks(24).map(index).collect()
        };
        let mut scores = vec![0.0; years.len()];
        for (index, weight) in INDICES {
            let mut all: Vec<f64> = years.iter().flat_map(|y| daily(y, index)).collect();
            all.sort_by(f64::total_cmp);
            for (score, year) in scores.iter_mut().zip(years) {
                *score += weight * finkelstein_schafer(daily(year, index), &all);
            }
        }
        let best = (0..years.len())
            .min_by(|&a, &b| scores[a].total_cmp(&scores[b]))
            .expect("at least one year");
        months_from[month] = years[best].year;
        out.extend_from_slice(&years[best].hours[span]);
    }
    (months_from, out)
}
