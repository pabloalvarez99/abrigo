//! The places with a typical year in `data/climate`.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct City {
    /// File name of its climate, without extension.
    pub slug: &'static str,
    pub name: &'static str,
    pub lat_deg: f64,
    pub lon_deg: f64,
}

const fn city(slug: &'static str, name: &'static str, lat_deg: f64, lon_deg: f64) -> City {
    City {
        slug,
        name,
        lat_deg,
        lon_deg,
    }
}

pub const CITIES: [City; 5] = [
    city("santiago", "Santiago", -33.450, -70.660),
    city("concepcion", "Concepción", -36.827, -73.050),
    city("temuco", "Temuco", -38.739, -72.598),
    city("puerto-montt", "Puerto Montt", -41.469, -72.942),
    city("coyhaique", "Coyhaique", -45.571, -72.068),
];
