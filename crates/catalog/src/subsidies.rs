//! State money for improving a house's envelope.

use crate::Source;

/// UF in CLP on 2026-12-28 (mindicador.cl, from Banco Central).
pub const UF_CLP: f64 = 41_654.38;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Subsidy {
    pub id: &'static str,
    pub name_es: &'static str,
    pub name_en: &'static str,
    /// Most the state pays, UF.
    pub max_uf: f64,
    /// What the household must have saved, UF.
    pub savings_uf: f64,
    /// Who can apply, as published; the official page decides.
    pub requirements_es: &'static str,
    pub requirements_en: &'static str,
    /// Measure ids of `abrigo-thermal` it can pay for.
    pub covers: &'static [&'static str],
    pub source: Source,
}

/// Calls open on their own dates: none of this means one is open today.
pub const SUBSIDIES: [Subsidy; 1] = [Subsidy {
    id: "ds27-thermal",
    name_es: "Subsidio de acondicionamiento térmico (DS27)",
    name_en: "Thermal retrofit subsidy (DS27)",
    max_uf: 120.0,
    savings_uf: 3.0,
    requirements_es: "Vivienda social de hasta 950 UF de avalúo o entregada con subsidio MINVU o por Serviu; Registro Social de Hogares hasta el 60 %; con entidad patrocinante. Solo se puede postular cuando hay llamado abierto. Las zonas con plan de descontaminación tienen condiciones propias.",
    requirements_en: "Social housing valued up to 950 UF, or delivered with a MINVU subsidy or by Serviu; Social Household Registry up to 60 %; with a sponsoring entity. Applications only during an open call. Areas under an air-decontamination plan have their own terms.",
    covers: &[
        "ceiling-insulation",
        "wall-insulation",
        "floor-insulation",
        "double-glazing",
        "ventilation",
    ],
    source: Source {
        name: "MINVU, Programa de Mejoramiento de Viviendas y Barrios",
        url: "https://www.minvu.gob.cl/beneficio/vivienda/programa-de-mejoramiento-de-viviendas-y-barrios-proyectos-eficiencia-energetica-e-hidrica-para-la-vivienda/",
        date: "2026-12-28",
        assumed: false,
    },
}];
