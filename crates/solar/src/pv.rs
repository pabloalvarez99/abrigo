//! What a rooftop array delivers: Faiman cell temperature and the PVWatts
//! module and inverter models.
//!
//! Angle-of-incidence and spectral losses are only covered by the flat system
//! loss, so this is a yearly estimate, not a design tool.

/// A grid-tied array.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Array {
    /// Rated DC power at 1000 W/m2 and 25 C, W.
    pub rated_w: f64,
    /// Power change per degree of cell temperature, per K (about -0.0035).
    pub temperature_coefficient: f64,
    /// Wiring, soiling, mismatch and the rest, `0.0..1.0` (PVWatts default 0.1408).
    pub losses: f64,
    /// Rated AC power of the inverter, W.
    pub inverter_w: f64,
}

impl Array {
    /// A typical small roof system of `rated_w` with the PVWatts defaults.
    pub fn typical(rated_w: f64) -> Self {
        Array {
            rated_w,
            temperature_coefficient: -0.0035,
            losses: 0.1408,
            inverter_w: rated_w / 1.2,
        }
    }

    /// DC power before system losses, W.
    pub fn dc(&self, irradiance: f64, cell_c: f64) -> f64 {
        (self.rated_w
            * (irradiance / 1000.0)
            * (1.0 + self.temperature_coefficient * (cell_c - 25.0)))
            .max(0.0)
    }

    /// AC power from DC power after losses, W: the PVWatts inverter curve.
    pub fn inverter(&self, dc_w: f64) -> f64 {
        const NOMINAL: f64 = 0.96;
        const REFERENCE: f64 = 0.9637;
        let load = dc_w / (self.inverter_w / NOMINAL);
        if load <= 0.0 {
            return 0.0;
        }
        let efficiency = NOMINAL / REFERENCE * (-0.0162 * load - 0.0059 / load + 0.9858);
        (dc_w * efficiency).clamp(0.0, self.inverter_w)
    }

    /// AC output, W, for `irradiance` on the modules, air temperature and wind.
    pub fn output(&self, irradiance: f64, air_c: f64, wind_ms: f64) -> f64 {
        let cell = cell_temperature(irradiance, air_c, wind_ms);
        self.inverter(self.dc(irradiance, cell) * (1.0 - self.losses))
    }
}

/// Faiman (2008) with its usual open-rack coefficients.
pub fn cell_temperature(irradiance: f64, air_c: f64, wind_ms: f64) -> f64 {
    air_c + irradiance / (25.0 + 6.84 * wind_ms.max(0.0))
}
