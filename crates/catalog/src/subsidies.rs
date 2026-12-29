//! State money for improving a house's envelope, from the official call only.
//! Nothing here may be added from a secondary source.

use crate::Source;

/// UF in CLP on 2026-12-28 (mindicador.cl, from Banco Central).
pub const UF_CLP: f64 = 41_654.38;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Subsidy {
    pub id: &'static str,
    pub name_es: &'static str,
    pub name_en: &'static str,
    /// Whether one can still apply, as of the source date.
    pub status_es: &'static str,
    pub requirements_es: &'static [&'static str],
    /// Works it pays for, keyed by the measure ids of `abrigo-thermal`, each
    /// with the condition that goes with it. Measures not listed are not in it.
    pub covers: &'static [(&'static str, &'static str)],
    /// Base grant for Santiago (thermal zone D, Región Metropolitana), UF.
    /// Increments on top depend on the household and the house.
    pub santiago_base_uf: u32,
    /// Most it can reach in Santiago with every increment, UF.
    pub santiago_max_uf: u32,
    /// Lowest and highest maximum over all zones, UF.
    pub max_uf: (u32, u32),
    /// What the household must have saved, UF, under and from 60 years old.
    pub savings_uf: (u32, u32),
    pub source: Source,
}

/// DS27 chapter four, "Acondicionamiento Térmico", 2026 call (Res. Exenta 1048).
pub const SUBSIDIES: [Subsidy; 1] = [Subsidy {
    id: "ds27-thermal",
    name_es: "Subsidio de acondicionamiento térmico (DS27, Capítulo IV)",
    name_en: "Thermal retrofit subsidy (DS27, chapter four)",
    status_es: "El llamado 2026 ya no recibe postulaciones: la revisión terminaba el 18 de diciembre de 2026. Pregunta en el Serviu o la municipalidad por el próximo; sus requisitos pueden cambiar.",
    requirements_es: &[
        "Ser dueño o asignatario de la vivienda, en una localidad urbana de más de 5.000 habitantes.",
        "Registro Social de Hogares hasta el 70 % (postulación individual).",
        "Avalúo fiscal de hasta 1.375 UF (1.500 UF en Magallanes).",
        "Recepción final de la obra original y permiso de edificación hasta 2009 (2015 en la zona térmica I), salvo excepciones que se acreditan.",
        "La recepción final debe tener al menos 5 años (salvo regularizaciones de la ley 20.898).",
        "No entran las viviendas en copropiedad tipo A (ley 21.442): pregunta si tu edificio o condominio lo es.",
        "Monto en Santiago: base de 151 UF, más 72 UF hasta el 60 % del Registro Social de Hogares (o 51 UF entre 61 y 70 %). Las 349 UF solo se alcanzan sumando todos los incrementos.",
        "Ahorro de 3 UF (1 UF desde los 60 años).",
        "Postular a través de una Entidad Patrocinante.",
    ],
    covers: &[
        ("ceiling-insulation", "Hasta la norma de tu zona térmica."),
        (
            "wall-insulation",
            "Hasta la norma de tu zona, en principio por fuera.",
        ),
        (
            "floor-insulation",
            "Solo pisos ventilados (separados del suelo).",
        ),
        (
            "double-glazing",
            "Las ventanas tienen exigencia propia solo en algunas zonas, desde la F.",
        ),
        (
            "draughtproofing",
            "Sellos obligatorios dentro del proyecto.",
        ),
        (
            "ventilation",
            "Obligatoria: extractor con higrostato en cocina y baño, más entradas de aire en dormitorios y estar.",
        ),
    ],
    santiago_base_uf: 151,
    santiago_max_uf: 349,
    max_uf: (349, 578),
    savings_uf: (3, 1),
    source: Source {
        name: "MINVU, Res. Exenta 1048 of 14 July 2026, Diario Oficial of 25 July 2026",
        url: "https://www.minvu.gob.cl/wp-content/uploads/2026/07/Publicacion-D.O-Res.-Exta.-N%C2%B01048-Llamado-Cap-4-DS27_2026.pdf",
        date: "2026-12-29",
        assumed: false,
    },
}];
