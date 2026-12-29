//! Indoor humidity and the risk of mould.
//!
//! One moisture balance per zone: what people, cooking and unflued heaters
//! release, against what outdoor air carries away. Mould grows where a surface
//! stays above 80 % relative humidity (the ISO 13788 criterion), which happens
//! first at corners and behind furniture, colder than the wall's mean.

/// Saturation vapour pressure over water or ice, Pa (Magnus form).
pub fn saturation_pressure(temperature_c: f64) -> f64 {
    let (a, b) = if temperature_c >= 0.0 {
        (17.62, 243.12)
    } else {
        (22.46, 272.62)
    };
    611.2 * libm::exp(a * temperature_c / (b + temperature_c))
}

/// kg of water vapour per kg of dry air.
pub fn humidity_ratio(temperature_c: f64, relative_humidity: f64, pressure_pa: f64) -> f64 {
    let vapour = relative_humidity * saturation_pressure(temperature_c);
    0.622 * vapour / (pressure_pa - vapour)
}

/// Relative humidity (0 to 1, above 1 means condensation) of air with humidity
/// ratio `w` when brought to `temperature_c`.
pub fn relative_humidity(w: f64, temperature_c: f64, pressure_pa: f64) -> f64 {
    pressure_pa * w / (0.622 + w) / saturation_pressure(temperature_c)
}

/// Temperature factor of the worst corner (ISO 13788 `f_Rsi`). An assumption
/// for uninsulated or lightly insulated dwellings.
pub const CORNER_FACTOR: f64 = 0.7;

/// Furnishings and linings take up and give back vapour; to first order that
/// multiplies the moisture capacity of the room air by this. An assumption.
pub const BUFFERING: f64 = 10.0;

/// Advances a zone's humidity ratio by `seconds` (implicit Euler).
pub fn step(
    w: f64,
    outdoor_w: f64,
    air_flow_kg_s: f64,
    release_kg_s: f64,
    air_mass_kg: f64,
    seconds: f64,
) -> f64 {
    let capacity = air_mass_kg * BUFFERING / seconds;
    (capacity * w + air_flow_kg_s * outdoor_w + release_kg_s) / (capacity + air_flow_kg_s)
}

/// Relative humidity at the coldest corner.
pub fn corner_humidity(w: f64, indoor_c: f64, outdoor_c: f64, pressure_pa: f64) -> f64 {
    let corner = outdoor_c + CORNER_FACTOR * (indoor_c - outdoor_c);
    relative_humidity(w, corner.min(indoor_c), pressure_pa)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saturation_matches_steam_tables() {
        // IAPWS values, Pa.
        for (t, p) in [(0.0, 611.2), (10.0, 1228.1), (20.0, 2339.3), (30.0, 4247.0)] {
            let got = saturation_pressure(t);
            assert!((got / p - 1.0).abs() < 0.003, "{t}: {got}");
        }
    }

    #[test]
    fn humidity_settles_where_supply_equals_release() {
        let (outdoor, flow, release) = (0.005, 0.02, 1e-4);
        let mut w = outdoor;
        for _ in 0..24 * 30 {
            w = step(w, outdoor, flow, release, 150.0, 3600.0);
        }
        assert!((w - (outdoor + release / flow)).abs() < 1e-12);
        let rh = relative_humidity(humidity_ratio(20.0, 0.5, 101_325.0), 20.0, 101_325.0);
        assert!((rh - 0.5).abs() < 1e-12);
    }
}
