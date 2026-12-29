//! Kinds of wood stove, how much of the wood's heat each gives the house, and
//! how many of each a city has. Sources and limits in `docs/STOVES.md`.

use crate::Source;

/// Seasonal efficiencies in use.
pub const STOVE_EFFICIENCY_SOURCE: Source = Source {
    name: "CDT/In-Data 2019, p. 281; certified: MMA, draft revision of DS 39 (laboratory test)",
    url: "https://planesynormas.mma.gob.cl/archivos/2025/proyectos/75_Res_07923-2024_AP-Artefactos.pdf",
    date: "2026-12-29",
    assumed: false,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WoodStove {
    pub id: &'static str,
    pub name_es: &'static str,
    pub name_en: &'static str,
    /// Lowest and highest efficiency to take for it.
    pub efficiency: (f64, f64),
    /// Smoke may come back into the room if the house is closed: treat as
    /// burning indoors until replaced (our conservative assumption).
    pub open: bool,
    /// What the page must say beside this kind, if anything.
    pub note_es: &'static str,
    pub note_en: &'static str,
}

const fn stove(
    id: &'static str,
    name_es: &'static str,
    name_en: &'static str,
    efficiency: (f64, f64),
    open: bool,
) -> WoodStove {
    WoodStove {
        id,
        name_es,
        name_en,
        efficiency,
        open,
        note_es: "",
        note_en: "",
    }
}

#[rustfmt::skip]
pub const WOOD_STOVES: [WoodStove; 6] = [
    WoodStove {
        note_es: "El 71 % es un valor de laboratorio: en la casa suele rendir menos.",
        note_en: "The 71 % is a laboratory figure: at home it usually gives less.",
        ..stove("certified", "Estufa certificada (con sello SEC)", "Certified stove (SEC seal)", (0.60, 0.71), false)
    },
    stove("double", "Combustión lenta con templador", "Slow combustion with damper plate", (0.60, 0.60), false),
    stove("single", "Combustión lenta sin templador", "Slow combustion without damper plate", (0.45, 0.45), false),
    stove("cooker", "Cocina a leña", "Wood cooker", (0.40, 0.40), false),
    stove("salamander", "Salamandra o estufa hechiza", "Salamander or home-made stove", (0.32, 0.40), true),
    stove("fireplace", "Chimenea abierta", "Open fireplace", (0.12, 0.12), true),
];

/// Share of a city's wood appliances of each kind, in the order of
/// [`WOOD_STOVES`], as published (they need not add up to 100). `None` where
/// wood is not the usual fuel.
#[must_use]
pub fn wood_stove_shares(city: &str) -> Option<[f64; 6]> {
    Some(match city {
        "concepcion" => [0.0, 56.9, 13.8, 11.3, 13.1, 4.4],
        "temuco" => [26.0, 25.7, 9.0, 15.7, 1.5, 1.1],
        "puerto-montt" => [7.5, 27.0, 23.6, 33.1, 0.5, 0.0],
        "coyhaique" => [0.0, 18.6, 37.2, 38.1, 6.2, 0.0],
        _ => return None,
    })
}

/// Efficiency of an unknown stove: from the worst kind to the best, whether or
/// not the city's count found it.
#[must_use]
pub fn unknown_stove_efficiency() -> (f64, f64) {
    WOOD_STOVES
        .iter()
        .fold((f64::INFINITY, 0.0), |(lo, hi), s| {
            (lo.min(s.efficiency.0), f64::max(hi, s.efficiency.1))
        })
}
