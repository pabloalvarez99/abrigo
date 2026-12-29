//! State help for the works, from the official call only. Nothing here may be
//! added from a secondary source.

use crate::Source;

/// DS27 chapter four, "Acondicionamiento Térmico", 2026 call (Res. Exenta 1048).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Programme {
    pub name_es: &'static str,
    /// Whether one can still apply, as of the source date.
    pub status_es: &'static str,
    pub requirements_es: &'static [&'static str],
    /// Works it pays for, keyed by the measure ids of `abrigo-thermal`, each
    /// with the condition that goes with it. Measures not listed are not in it.
    pub covers: &'static [(&'static str, &'static str)],
    /// Maximum grant for Santiago (thermal zone D, Región Metropolitana), UF.
    pub santiago_max_uf: u32,
    /// Lowest and highest maximum over all zones, UF.
    pub max_uf: (u32, u32),
    pub source: Source,
}

pub const DS27_2026: Programme = Programme {
    name_es: "Subsidio de acondicionamiento térmico (DS27, Capítulo IV)",
    status_es: "El llamado 2026 ya no recibe postulaciones: la revisión terminaba el 18 de diciembre de 2026. Pregunta en el Serviu o la municipalidad por el próximo; sus requisitos pueden cambiar.",
    requirements_es: &[
        "Ser dueño o asignatario de la vivienda, en una localidad urbana de más de 5.000 habitantes.",
        "Registro Social de Hogares hasta el 70 % (postulación individual).",
        "Avalúo fiscal de hasta 1.375 UF (1.500 UF en Magallanes).",
        "Recepción final de la obra original y permiso de edificación hasta 2009 (2015 en la zona térmica I), salvo excepciones que se acreditan.",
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
    santiago_max_uf: 349,
    max_uf: (349, 578),
    source: Source {
        name: "MINVU, Res. Exenta 1048 of 14 July 2026, Diario Oficial of 25 July 2026",
        url: "https://www.minvu.gob.cl/wp-content/uploads/2026/07/Publicacion-D.O-Res.-Exta.-N%C2%B01048-Llamado-Cap-4-DS27_2026.pdf",
        date: "2026-12-29",
        assumed: false,
    },
};
