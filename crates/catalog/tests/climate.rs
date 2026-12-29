//! The committed climate files: readable, physically possible, and consistent
//! with a sun position computed independently of the weather service.

use abrigo_catalog::typical::{Year, typical_year};
use abrigo_catalog::{CITIES, Climate, Hour};
use abrigo_solar::{Utc, sun_position};

fn load(slug: &str) -> Climate {
    let path = format!(
        "{}/../../data/climate/{slug}.csv",
        env!("CARGO_MANIFEST_DIR")
    );
    Climate::parse(&std::fs::read_to_string(path).expect(slug)).expect(slug)
}

#[test]
fn every_city_has_a_plausible_year_that_round_trips() {
    for city in CITIES {
        let c = load(city.slug);
        assert_eq!(Climate::parse(&c.to_csv()).unwrap(), c);
        for h in &c.hours {
            assert!((-30.0..45.0).contains(&h.temp_c), "{} {h:?}", city.slug);
            assert!((0.0..=100.0).contains(&h.rh_pct));
            assert!((0.0..1200.0).contains(&h.ghi) && (0.0..1200.0).contains(&h.dni));
            assert!((150.0..500.0).contains(&h.sky_ir), "{}", h.sky_ir);
        }
    }
}

/// GHI = DNI cos(zenith) + DHI must hold hour by hour. The weather service
/// derived DNI with its own solar geometry, so a wrong sun or a shifted time
/// stamp on our side shows up here.
#[test]
fn radiation_closes_with_our_sun() {
    let month_days = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    for city in CITIES {
        let c = load(city.slug);
        let mut row = 0;
        let (mut error, mut total) = (0.0, 0.0);
        for (month, days) in month_days.iter().enumerate() {
            for day in 1..=*days {
                for hour in 0..24 {
                    let h = c.hours[row];
                    row += 1;
                    let t = Utc {
                        year: c.months_from[month],
                        month: month as u8 + 1,
                        day,
                        hour: f64::from(hour),
                    };
                    let sun = sun_position(c.site, t);
                    // Low sun: DNI = beam / cos(zenith) is ill-conditioned.
                    if sun.altitude > 0.17 {
                        error += (h.ghi - h.dni * sun.altitude.sin() - h.dhi).abs();
                        total += h.ghi;
                    }
                }
            }
        }
        let relative = error / total;
        eprintln!("{}: closure {:.2} %", city.slug, 100.0 * relative);
        assert!(relative < 0.02, "{} {relative}", city.slug);
    }
}

#[test]
fn typical_year_picks_the_ordinary_one() {
    let year = |year, offset: f64| Year {
        year,
        hours: (0..8760)
            .map(|i| Hour {
                temp_c: offset + f64::from(i / 24 % 10),
                ..Hour::default()
            })
            .collect(),
    };
    let (months, hours) = typical_year(&[year(2001, -6.0), year(2002, 0.0), year(2003, 6.0)]);
    assert_eq!(months, [2002; 12]);
    assert_eq!(hours.len(), 8760);
}
